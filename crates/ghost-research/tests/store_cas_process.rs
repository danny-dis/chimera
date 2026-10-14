#[path = "support/child.rs"]
mod child;
mod support;

use ghost_research::adapters::file_store::{FileStudyStore, StoreError};
use ghost_research::state::StudyEvent;
use std::io::Write;
use std::process::Command;
use std::time::Duration;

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
        let mut command = Command::new(std::env::current_exe().unwrap());
        command
            .args(["--exact", "child_cas_probe", "--nocapture"])
            .env("GHOST_RESEARCH_CAS_ROOT", root.path());
        let mut child = child::OwnedChild::spawn(&mut command, Duration::from_secs(15)).unwrap();
        child.wait_for_line("ready").unwrap();
        children.push(child);
    }
    for child in &mut children {
        child.release().unwrap();
    }
    let mut winners = 0;
    let mut stale = 0;
    for mut child in children {
        let (status, text) = child.finish().unwrap();
        assert!(status.success(), "{text}");
        winners += usize::from(text.contains("cas-winner"));
        stale += usize::from(text.contains("cas-stale"));
    }
    assert_eq!((winners, stale), (1, 1));
    assert_eq!(store.load(&id).unwrap().revision(), 2);
}
