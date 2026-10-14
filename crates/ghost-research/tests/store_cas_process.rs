mod support;

use ghost_research::adapters::file_store::{FileStudyStore, StoreError};
use ghost_research::state::StudyEvent;
use std::io::{BufRead, BufReader, Write};
use std::process::{Command, Stdio};

#[test]
fn child_cas_probe() {
    let Some(root) = std::env::var_os("GHOST_RESEARCH_CAS_ROOT") else {
        return;
    };
    let store = FileStudyStore::open(root, 1_000_000).unwrap();
    println!("ready");
    std::io::stdout().flush().unwrap();
    let mut line = String::new();
    std::io::stdin().read_line(&mut line).unwrap();
    let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
    loop {
        assert!(
            std::time::Instant::now() < deadline,
            "CAS lock remained busy"
        );
        match store.cancel(&support::plan().study_id, 1) {
            Ok(_) => {
                println!("cas-winner");
                break;
            }
            Err(StoreError::Conflict {
                expected: 1,
                actual: 2,
            }) => {
                println!("cas-stale");
                break;
            }
            Err(StoreError::Io(error)) if error.kind() == std::io::ErrorKind::WouldBlock => {
                std::thread::yield_now()
            }
            other => panic!("unexpected CAS outcome {other:?}"),
        }
    }
}

#[test]
fn independent_writers_cannot_both_commit_the_same_revision() {
    let root = tempfile::tempdir().unwrap();
    let store = FileStudyStore::open(root.path(), 1_000_000).unwrap();
    let plan = support::plan();
    let id = plan.study_id.clone();
    store.create(plan).unwrap();
    let owner = store.try_own(&id).unwrap();
    store.apply(&owner, 0, StudyEvent::Begin).unwrap();
    let mut children = Vec::new();
    for _ in 0..2 {
        let mut child = Command::new(std::env::current_exe().unwrap())
            .args(["--exact", "child_cas_probe", "--nocapture"])
            .env("GHOST_RESEARCH_CAS_ROOT", root.path())
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()
            .unwrap();
        let mut stdout = BufReader::new(child.stdout.take().unwrap());
        loop {
            let mut line = String::new();
            assert!(stdout.read_line(&mut line).unwrap() > 0);
            if line.trim() == "ready" {
                break;
            }
        }
        children.push((child, stdout));
    }
    for (child, _) in &mut children {
        child.stdin.take().unwrap().write_all(b"go\n").unwrap();
    }
    let mut winners = 0;
    let mut stale = 0;
    for (mut child, mut stdout) in children {
        let mut text = String::new();
        std::io::Read::read_to_string(&mut stdout, &mut text).unwrap();
        assert!(child.wait().unwrap().success(), "{text}");
        winners += usize::from(text.contains("cas-winner"));
        stale += usize::from(text.contains("cas-stale"));
    }
    assert_eq!((winners, stale), (1, 1));
    assert_eq!(store.load(&id).unwrap().revision(), 2);
}
