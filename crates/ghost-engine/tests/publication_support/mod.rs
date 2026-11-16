use crate::workflow_support::{Fixture, Writer};
use ghost_core::ids::JobId;
use ghost_engine::workflow::{step, NodeState, WorkflowState};
use serde_json::{json, Value};
use sha2::{Digest, Sha256};
use std::{
    collections::BTreeMap,
    path::{Path, PathBuf},
    sync::Arc,
};

pub fn fixture(mode: &str) -> Fixture {
    let f = Fixture::new();
    let python = PathBuf::from(
        "C:/Users/pc/AppData/Roaming/uv/python/cpython-3.11.15-windows-x86_64-none/python.exe",
    );
    assert!(python.is_file(), "qualified fixture interpreter missing");
    let script = f.dir.path().join("publisher.py");
    std::fs::write(
        &script,
        format!(
            "MODE = {mode:?}\n{}",
            include_str!("../fixtures/native_publication_fixture.py")
        ),
    )
    .unwrap();
    let pin = |path: &Path| json!({"path":path,"sha256":format!("{:x}", Sha256::digest(std::fs::read(path).unwrap()))});
    let counter = f
        .dir
        .path()
        .join("final-calls")
        .to_string_lossy()
        .replace('\\', "/");
    f.edit(|value| {
        value["nodes"] = json!([value["nodes"][0].clone()]);
        value["final_command"] = format!("printf x >> '{counter}'; test -f first.txt").into();
        value["publication"] = json!({"program":pin(&python),"script":pin(&script),"args":[],"inputs":[],
            "target":"zoey-bots/native-runtime-fixture","ref_name":"refs/heads/main","timeout_secs":10});
    });
    f
}
pub fn document(path: impl AsRef<Path>) -> Value {
    serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap()
}
pub fn ledger(f: &Fixture) -> Value {
    document(f.options.state_dir.join("publication-state.json"))
}
pub fn attempt_dir(f: &Fixture) -> PathBuf {
    PathBuf::from(
        document(f.options.state_dir.join("publication-request.json"))["attempt_dir"]
            .as_str()
            .unwrap(),
    )
}
pub fn marker(f: &Fixture) -> PathBuf {
    let common = crate::workflow_support::git(&f.options.repo, &["rev-parse", "--git-common-dir"]);
    f.options
        .repo
        .join(common)
        .join("ghost-workflow-pending.json")
}
pub fn save_state(f: &Fixture, state: &WorkflowState) {
    std::fs::write(
        f.options.state_dir.join("state.json"),
        serde_json::to_vec_pretty(state).unwrap(),
    )
    .unwrap();
}
pub fn snapshot(root: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    let mut files = BTreeMap::new();
    for entry in std::fs::read_dir(root).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            files.extend(snapshot(&path));
        } else {
            files.insert(path.clone(), std::fs::read(path).unwrap());
        }
    }
    files
}
pub async fn completed_unaccepted(f: &Fixture, worker: Arc<Writer>) -> WorkflowState {
    let mut state = step(&f.plan(), &f.options, worker).await.unwrap();
    assert!(!state.accepted);
    let root = f.options.state_dir.canonicalize().unwrap();
    std::fs::write(
        root.join("final.stdout"),
        "retained completed final fixture",
    )
    .unwrap();
    std::fs::write(root.join("final.stderr"), "").unwrap();
    state.final_state = NodeState::Accepted {
        attempt: JobId::new(),
        commit: state.current_commit.clone(),
        repo: state.current_repo.clone(),
        run_log: root.join("final.stdout"),
    };
    save_state(f, &state);
    state
}
