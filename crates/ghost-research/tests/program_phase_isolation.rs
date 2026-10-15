// Exercise the actual private trial implementation without widening the library API.
use ghost_research::program::{bundle, now_ms, ProgramResult, MAX_BYTES, SNAPSHOT_BYTES};
pub use ghost_research::{
    adapters, contracts, evidence, identity, parse_strict, pilot, ports, state,
};
#[path = "../src/program/control.rs"]
mod control;
mod execution {
    include!("../src/program/execution.rs");

    pub fn verify_frozen(trial: &Trial<'_>, frozen: &std::path::Path) -> super::ProgramResult<()> {
        trial.verify(frozen)
    }
}

use adapters::artifact_store::FileArtifactStore;
use execution::Trial;
use identity::artifact_digest;
use ports::ArtifactStore;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::time::Duration;

const DATASETS: [&str; 3] = ["benchmark.json", "exploration.json", "confirmation.json"];
const SCRIPTS: [&str; 3] = ["ranker.py", "evaluator.py", "protocol.py"];

struct Fixture {
    _root: tempfile::TempDir,
    store: PathBuf,
    bundle: bundle::Bundle,
}
impl Fixture {
    fn new() -> Self {
        let root = tempfile::tempdir().unwrap();
        let original =
            Path::new(env!("CARGO_MANIFEST_DIR")).join("../../research/context-selection");
        let mut roots = Vec::new();
        for phase in ["benchmark", "exploration", "confirmation"] {
            let path = root.path().join(phase);
            std::fs::create_dir(&path).unwrap();
            for name in SCRIPTS
                .into_iter()
                .chain(["baseline.json", "search-space.json"])
            {
                std::fs::copy(original.join(name), path.join(name)).unwrap();
            }
            let text = format!("{phase} exclusive evidence token\n");
            let benchmark = serde_json::json!({
                "schema_version": 1, "context_byte_budget": 512,
                "sources": [{"id": phase, "path": format!("{phase}.txt"),
                    "text": text, "digest": artifact_digest(text.as_bytes())}],
                "queries": [
                    {"id": format!("{phase}-positive"), "family": format!("{phase}-family"),
                     "cohort": "positive", "query": phase,
                     "obligations": [{"source_id": phase, "start_byte": 0, "end_byte": text.len()}]},
                    {"id": format!("{phase}-negative"), "family": format!("{phase}-negative-family"),
                     "cohort": "negative", "query": "absent", "obligations": []}
                ]
            });
            std::fs::write(
                path.join("benchmark.json"),
                serde_json::to_vec(&benchmark).unwrap(),
            )
            .unwrap();
            roots.push(path);
        }
        let python = Command::new("python")
            .args(["-c", "import sys;print(sys.executable)"])
            .output()
            .unwrap();
        assert!(python.status.success());
        let store = root.path().join("store");
        bundle::init(bundle::InitOptions {
            store: store.clone(),
            study_id: "phase-isolation".into(),
            benchmark_root: roots[0].clone(),
            exploration_root: Some(roots[1].clone()),
            confirmation_root: Some(roots[2].clone()),
            python: String::from_utf8(python.stdout).unwrap().trim().into(),
        })
        .unwrap();
        let (_, bundle) = bundle::load(&store, "phase-isolation").unwrap();
        let digests: BTreeSet<_> = DATASETS
            .iter()
            .map(|name| bundle.files[*name].digest.clone())
            .collect();
        assert_eq!(
            digests.len(),
            3,
            "fixtures must have distinct captured bytes"
        );
        Self {
            _root: root,
            store,
            bundle,
        }
    }

    fn trial<'a>(&'a self, directory: &'a Path, dataset: &'a str) -> Trial<'a> {
        Trial {
            root: &self.store,
            study_id: "phase-isolation",
            directory,
            bundle: &self.bundle,
            config: &self.bundle.baseline,
            dataset,
            deadline: Duration::from_secs(20),
            nonce: "phase-isolation-attempt",
        }
    }
}

#[tokio::test]
async fn each_real_trial_materializes_only_its_authorized_captured_dataset() {
    let fixture = Fixture::new();
    let artifacts = FileArtifactStore::open(fixture.store.join("artifacts"), MAX_BYTES).unwrap();
    for dataset in DATASETS {
        let directory = fixture.store.join(format!("trial-{dataset}"));
        let observation = fixture.trial(&directory, dataset).execute().await.unwrap();
        assert!(
            observation.scores.is_some(),
            "actual ranker/evaluator failed for {dataset}"
        );
        assert!(!observation.unknown_effect);
        assert!(observation.elapsed_ms <= 20_000);
        assert!(!observation.artifacts.is_empty());
        for process in ["ranker", "evaluator"] {
            let receipt: serde_json::Value = serde_json::from_slice(
                &std::fs::read(directory.join(format!("{process}-process.json"))).unwrap(),
            )
            .unwrap();
            assert_eq!(receipt["termination"], "Exited");
            assert_eq!(receipt["exit_code"], 0);
        }
        let frozen = directory.join("bundle");
        let actual: BTreeSet<_> = std::fs::read_dir(&frozen)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .collect();
        let expected: BTreeSet<_> = SCRIPTS
            .into_iter()
            .chain([dataset])
            .map(str::to_owned)
            .collect();
        assert_eq!(
            actual, expected,
            "{dataset} leaked a different phase's fixture"
        );
        for name in SCRIPTS.into_iter().chain([dataset]) {
            assert_eq!(
                std::fs::read(frozen.join(name)).unwrap(),
                artifacts.read(&fixture.bundle.files[name]).unwrap()
            );
        }
        let input = std::fs::read_to_string(directory.join("ranker-input.json")).unwrap();
        for other in DATASETS.into_iter().filter(|other| *other != dataset) {
            assert!(!input.contains(other.trim_end_matches(".json")));
            assert!(!frozen.join(other).exists());
        }
    }
}

#[tokio::test]
async fn trial_rejects_non_dataset_traversal_and_unknown_dataset_names_before_spawn() {
    let fixture = Fixture::new();
    for (index, dataset) in [
        "ranker.py",
        "protocol.py",
        "unknown.json",
        "../benchmark.json",
        "bundle/../benchmark.json",
        "..\\benchmark.json",
        "/benchmark.json",
        "C:\\benchmark.json",
    ]
    .into_iter()
    .enumerate()
    {
        let directory = fixture.store.join(format!("invalid-{index}"));
        let observation = fixture.trial(&directory, dataset).execute().await.unwrap();
        assert!(observation.scores.is_none());
        assert!(!directory.join("ranker-birth.json").exists());
        assert!(
            !directory.join("bundle").exists(),
            "invalid authorization materialized input: {dataset}"
        );
    }
}

#[tokio::test]
async fn trial_rejects_unknown_bundle_members_before_materialization() {
    let mut fixture = Fixture::new();
    let reference = fixture.bundle.files["benchmark.json"].clone();
    fixture
        .bundle
        .files
        .insert("../escaped.json".into(), reference);
    let directory = fixture.store.join("unknown-member");
    let observation = fixture
        .trial(&directory, "benchmark.json")
        .execute()
        .await
        .unwrap();
    assert!(observation.scores.is_none());
    assert!(
        !directory.join("bundle").exists(),
        "invalid bundle partially materialized"
    );
    assert!(!directory.join("escaped.json").exists());
    assert!(!directory.join("ranker-birth.json").exists());
}

#[tokio::test]
async fn selected_artifact_digest_tampering_is_rejected_before_spawn() {
    let fixture = Fixture::new();
    let reference = &fixture.bundle.files["exploration.json"];
    let path = fixture
        .store
        .join("artifacts")
        .join(format!("{}.json", &reference.digest.as_str()[7..]));
    let mut bytes = std::fs::read(&path).unwrap();
    bytes[0] ^= 1;
    std::fs::write(path, bytes).unwrap();
    let directory = fixture.store.join("tampered-artifact");
    let observation = fixture
        .trial(&directory, "exploration.json")
        .execute()
        .await
        .unwrap();
    assert!(
        observation.scores.is_none(),
        "tampered digest admitted scores"
    );
    assert!(!directory.join("ranker-birth.json").exists());
}

#[tokio::test]
async fn frozen_verification_checks_exact_membership_and_every_allowed_digest() {
    let fixture = Fixture::new();
    let directory = fixture.store.join("verify");
    let trial = fixture.trial(&directory, "benchmark.json");
    assert!(trial.execute().await.unwrap().scores.is_some());
    let frozen = directory.join("bundle");
    for name in SCRIPTS.into_iter().chain(["benchmark.json"]) {
        let path = frozen.join(name);
        let original = std::fs::read(&path).unwrap();
        let mut changed = original.clone();
        changed[0] ^= 1;
        std::fs::write(&path, changed).unwrap();
        assert!(
            execution::verify_frozen(&trial, &frozen).is_err(),
            "accepted changed {name}"
        );
        std::fs::write(path, original).unwrap();
    }
    for name in ["exploration.json", "confirmation.json", "unknown.json"] {
        let path = frozen.join(name);
        std::fs::write(&path, b"unauthorized").unwrap();
        assert!(
            execution::verify_frozen(&trial, &frozen).is_err(),
            "accepted extra {name}"
        );
        std::fs::remove_file(path).unwrap();
    }
    let nested = frozen.join("unexpected-directory");
    std::fs::create_dir(&nested).unwrap();
    assert!(execution::verify_frozen(&trial, &frozen).is_err());
    std::fs::remove_dir(nested).unwrap();
    assert!(execution::verify_frozen(&trial, &frozen).is_ok());
}
