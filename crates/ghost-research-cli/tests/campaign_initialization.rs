use ghost_research::adapters::{artifact_store::FileArtifactStore, file_store::FileStudyStore};
use ghost_research::campaign::{project, CampaignEvent};
use ghost_research::ports::ArtifactStore;
use ghost_research::program::{self, bundle};
use ghost_research::state::{StudyEvent, StudyStatus};
use std::fs::{self, File};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Output, Stdio};
use std::time::{Duration, Instant};

struct ChildGuard(Child);
impl Drop for ChildGuard {
    fn drop(&mut self) {
        if matches!(self.0.try_wait(), Ok(Some(_))) {
            return;
        }
        let _ = self.0.kill();
        let deadline = Instant::now() + Duration::from_secs(5);
        while Instant::now() < deadline {
            if matches!(self.0.try_wait(), Ok(Some(_))) {
                return;
            }
            std::thread::sleep(Duration::from_millis(10));
        }
        eprintln!("child {} did not reap within cleanup deadline", self.0.id());
    }
}

fn bounded_child(command: &mut Command, logs: &Path, label: &str) -> Output {
    let stdout = logs.join(format!("{label}.stdout"));
    let stderr = logs.join(format!("{label}.stderr"));
    command
        .stdin(Stdio::null())
        .stdout(File::create_new(&stdout).unwrap())
        .stderr(File::create_new(&stderr).unwrap());
    let mut child = ChildGuard(command.spawn().unwrap());
    let deadline = Instant::now() + Duration::from_secs(300);
    loop {
        if let Some(status) = child.0.try_wait().unwrap() {
            return Output {
                status,
                stdout: fs::read(&stdout).unwrap(),
                stderr: fs::read(&stderr).unwrap(),
            };
        }
        assert!(
            Instant::now() < deadline,
            "child timed out; stdout={}, stderr={}",
            stdout.display(),
            stderr.display()
        );
        std::thread::sleep(Duration::from_millis(10));
    }
}

fn cli(root: &Path, command: &str, id: &str) -> Command {
    let mut child = Command::new(env!("CARGO_BIN_EXE_ghost-research"));
    child
        .env_remove("GHOST_RESEARCH_TEST_FAILPOINT")
        .args([command, "--store"])
        .arg(root)
        .args(["--study-id", id]);
    child
}

fn success(output: Output) -> serde_json::Value {
    assert!(
        output.status.success(),
        "exit={:?}\nstdout={}\nstderr={}",
        output.status.code(),
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
    serde_json::from_slice(&output.stdout).unwrap()
}

struct Fixture {
    _directory: tempfile::TempDir,
    root: PathBuf,
    logs: PathBuf,
    benchmark: PathBuf,
    python: PathBuf,
}
impl Fixture {
    fn new() -> Self {
        let directory = tempfile::tempdir().unwrap();
        let logs = directory.path().join("logs");
        fs::create_dir(&logs).unwrap();
        let output = bounded_child(
            Command::new("python").args(["-c", "import sys;print(sys.executable)"]),
            &logs,
            "python-discovery",
        );
        assert!(output.status.success());
        let python = PathBuf::from(String::from_utf8(output.stdout).unwrap().trim());
        let root = directory.path().join("store");
        let benchmark = Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../research/context-selection")
            .canonicalize()
            .unwrap();
        Self {
            _directory: directory,
            root,
            logs,
            benchmark,
            python,
        }
    }

    fn init_command(&self, id: &str) -> Command {
        let mut command = cli(&self.root, "init", id);
        command
            .arg("--benchmark-root")
            .arg(&self.benchmark)
            .arg("--python")
            .arg(&self.python);
        command
    }

    fn initialize(&self, id: &str) {
        bundle::init(bundle::InitOptions {
            store: self.root.clone(),
            study_id: id.into(),
            benchmark_root: self.benchmark.clone(),
            python: self.python.clone(),
            exploration_root: None,
            confirmation_root: None,
        })
        .unwrap();
    }

    fn terminal_parent(&self) -> Vec<u8> {
        self.initialize("parent");
        let store = FileStudyStore::open(&self.root, program::SNAPSHOT_BYTES).unwrap();
        let owner = store.try_own("parent").unwrap();
        let snapshot = store.load("parent").unwrap();
        let snapshot = store
            .apply(&owner, snapshot.revision(), StudyEvent::Begin)
            .unwrap();
        let artifacts =
            FileArtifactStore::open(self.root.join("artifacts"), program::MAX_BYTES).unwrap();
        let report = artifacts.put(br#"{"study_id":"parent","status":"completed","finding":{"decision":"defer","adoption_eligible":false}}"#).unwrap();
        let snapshot = store
            .apply(
                &owner,
                snapshot.revision(),
                StudyEvent::Campaign {
                    event: CampaignEvent::Conclude { report },
                },
            )
            .unwrap();
        assert_eq!(snapshot.status(), StudyStatus::Completed);
        assert!(project(&snapshot).unwrap().report.is_some());
        fs::read(self.root.join("parent.json")).unwrap()
    }

    fn reproduce_command(&self) -> Command {
        let mut command = cli(&self.root, "reproduce", "parent");
        command.args(["--replication-id", "replica", "--allow-trusted-local"]);
        command
    }

    fn assert_created(&self, id: &str, parent: Option<&str>) {
        let (snapshot, frozen) = bundle::load(&self.root, id).unwrap();
        assert_eq!(snapshot.status(), StudyStatus::Created);
        assert_eq!(snapshot.revision(), 1);
        assert!(matches!(
            snapshot.events(),
            [StudyEvent::Campaign {
                event: CampaignEvent::ConfigureScheduled { .. }
            }]
        ));
        assert_eq!(frozen.parent_study.as_deref(), parent);
        let ledger = project(&snapshot).unwrap();
        assert!(ledger.schedule_required);
        assert!(ledger.manifest.is_some());
        assert!(ledger.attempts.is_empty());
        assert!(ledger.report.is_none());
        let status = success(bounded_child(
            &mut cli(&self.root, "status", id),
            &self.logs,
            "created-status",
        ));
        assert_eq!(status["status"], "created");
        assert_eq!(status["revision"], 1);
    }

    fn assert_runnable(&self, id: &str) {
        let mut command = cli(&self.root, "run", id);
        command.arg("--allow-trusted-local");
        let report = success(bounded_child(&mut command, &self.logs, "recovery-run"));
        assert_eq!(report["status"], "completed");
        assert_eq!(report["reproduction"]["matches"], true);
        let snapshot = FileStudyStore::open(&self.root, program::SNAPSHOT_BYTES)
            .unwrap()
            .load(id)
            .unwrap();
        assert_eq!(snapshot.status(), StudyStatus::Completed);
        let reference = project(&snapshot).unwrap().report.unwrap();
        let artifacts =
            FileArtifactStore::open(self.root.join("artifacts"), program::MAX_BYTES).unwrap();
        let persisted: serde_json::Value =
            serde_json::from_slice(&artifacts.read(&reference).unwrap()).unwrap();
        assert_eq!(persisted, report);
    }
}

fn crash(command: &mut Command, fixture: &Fixture, label: &str, failpoint: &str) {
    command.env("GHOST_RESEARCH_TEST_FAILPOINT", failpoint);
    let output = bounded_child(command, &fixture.logs, label);
    assert_eq!(
        output.status.code(),
        Some(86),
        "failpoint={failpoint}\nstdout={}\nstderr={}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

fn records(root: &Path) -> Vec<String> {
    let mut names = fs::read_dir(root)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .filter(|path| {
            path.extension()
                .is_some_and(|extension| extension == "json")
        })
        .map(|path| path.file_name().unwrap().to_str().unwrap().to_owned())
        .collect::<Vec<_>>();
    names.sort();
    names
}

#[test]
fn init_crash_before_publication_leaves_no_study_snapshot() {
    let fixture = Fixture::new();
    crash(
        &mut fixture.init_command("study"),
        &fixture,
        "init-before",
        "before_init_publication",
    );
    assert!(records(&fixture.root).is_empty());
    assert!(!fixture.root.join("study.json").exists());
}

#[test]
fn init_crash_after_publication_leaves_configured_runnable_snapshot() {
    let fixture = Fixture::new();
    crash(
        &mut fixture.init_command("study"),
        &fixture,
        "init-after",
        "after_init_publication",
    );
    assert_eq!(records(&fixture.root), ["study.json"]);
    fixture.assert_created("study", None);
    fixture.assert_runnable("study");
}

#[test]
fn replication_crash_before_publication_preserves_parent_and_creates_no_snapshot() {
    let fixture = Fixture::new();
    let parent = fixture.terminal_parent();
    crash(
        &mut fixture.reproduce_command(),
        &fixture,
        "replication-before",
        "before_replication_publication",
    );
    assert_eq!(records(&fixture.root), ["parent.json"]);
    assert!(!fixture.root.join("replica.json").exists());
    assert_eq!(fs::read(fixture.root.join("parent.json")).unwrap(), parent);
    let (snapshot, _) = bundle::load(&fixture.root, "parent").unwrap();
    assert_eq!(snapshot.status(), StudyStatus::Completed);
}

#[test]
fn replication_crash_after_publication_leaves_linked_runnable_snapshot() {
    let fixture = Fixture::new();
    let parent = fixture.terminal_parent();
    crash(
        &mut fixture.reproduce_command(),
        &fixture,
        "replication-after",
        "after_replication_publication",
    );
    assert_eq!(records(&fixture.root), ["parent.json", "replica.json"]);
    fixture.assert_created("replica", Some("parent"));
    assert_eq!(fs::read(fixture.root.join("parent.json")).unwrap(), parent);
    fixture.assert_runnable("replica");
    assert_eq!(fs::read(fixture.root.join("parent.json")).unwrap(), parent);
}

#[test]
fn busy_replication_creates_no_snapshot_and_preserves_parent() {
    let fixture = Fixture::new();
    let parent = fixture.terminal_parent();
    fixture.initialize("owner");
    let owner_bytes = fs::read(fixture.root.join("owner.json")).unwrap();
    let store = FileStudyStore::open(&fixture.root, program::SNAPSHOT_BYTES).unwrap();
    let _owner = store.try_own("owner").unwrap();
    let output = bounded_child(
        &mut fixture.reproduce_command(),
        &fixture.logs,
        "replication-busy",
    );
    assert_eq!(
        output.status.code(),
        Some(2),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(records(&fixture.root), ["owner.json", "parent.json"]);
    assert!(!fixture.root.join("replica.json").exists());
    assert_eq!(fs::read(fixture.root.join("parent.json")).unwrap(), parent);
    assert_eq!(
        fs::read(fixture.root.join("owner.json")).unwrap(),
        owner_bytes
    );
    let (snapshot, _) = bundle::load(&fixture.root, "parent").unwrap();
    assert_eq!(snapshot.status(), StudyStatus::Completed);
}

#[test]
fn busy_init_creates_no_snapshot_and_preserves_owner() {
    let fixture = Fixture::new();
    fixture.initialize("owner");
    let owner_bytes = fs::read(fixture.root.join("owner.json")).unwrap();
    let store = FileStudyStore::open(&fixture.root, program::SNAPSHOT_BYTES).unwrap();
    let _owner = store.try_own("owner").unwrap();
    let output = bounded_child(
        &mut fixture.init_command("study"),
        &fixture.logs,
        "init-busy",
    );
    assert_eq!(
        output.status.code(),
        Some(2),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    assert_eq!(records(&fixture.root), ["owner.json"]);
    assert!(!fixture.root.join("study.json").exists());
    assert_eq!(
        fs::read(fixture.root.join("owner.json")).unwrap(),
        owner_bytes
    );
}
