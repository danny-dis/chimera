//! Pending deterministic lifecycle seam; see rec-review-red-ready.json.
//! Include this module from tests/reconstruction.rs once the parent provides
//! the API below. Not active yet: do not count these as executed RED evidence.
use super::*;
use ghost_ree::reconstruction::{verify_with_test_hooks, VerificationTestHooks};
use std::sync::{atomic::{AtomicBool, AtomicU64, Ordering}, Arc};

#[tokio::test]
async fn publication_budget_expiry_never_returns_or_retains_passed() {
    let c = Case::new("equivalent.cjs");
    let offset = Arc::new(AtomicU64::new(0));
    let callback_offset = Arc::clone(&offset);
    let called = Arc::new(AtomicBool::new(false));
    let callback_called = Arc::clone(&called);
    let expired_ms = c.config.total_deadline_ms + 1;
    let published_path = c.request.work_dir.join("receipt.json");
    let hooks = VerificationTestHooks {
        elapsed_offset_ms: offset,
        after_work_dir_created: None,
        after_receipt_published: Some(Box::new(move || {
            // Advance the same clock used for deadline checks only AFTER real
            // initial publication. No wall-clock races, sleeps, or slow storage.
            let bytes = std::fs::read(&published_path).unwrap();
            let published: Value = serde_json::from_slice(&bytes).unwrap();
            assert!(published["state"].is_string());
            callback_called.store(true, Ordering::SeqCst);
            callback_offset.store(expired_ms, Ordering::SeqCst);
        })),
    };
    let receipt = verify_with_test_hooks(&c.config, &c.request, hooks).await.unwrap();
    assert!(called.load(Ordering::SeqCst), "must reach actual receipt publication");
    assert_eq!(receipt.scenarios.len(), 4);
    assert!(receipt.scenarios.iter().all(|row|
        row.original_matches == Some(true) && row.candidate_matches == Some(true)),
        "execution must succeed before the injected finalization expiry: {receipt:?}");
    assert!(receipt.integrity_verified);
    assert_eq!(receipt.state, VerificationState::Inconclusive);
    assert!(receipt.error.as_deref().is_some_and(|error| error.contains("deadline")));
    let durable: Value = serde_json::from_slice(
        &std::fs::read(c.request.work_dir.join("receipt.json")).unwrap()).unwrap();
    assert_eq!(durable["state"], "inconclusive", "no stale durable success after expiry");
    assert_eq!(durable, serde_json::to_value(&receipt).unwrap());
}

#[tokio::test]
async fn post_create_integrity_failure_publishes_durable_terminal_receipt() {
    let c = Case::new("equivalent.cjs");
    let work = c.request.work_dir.clone();
    let target = c.request.original_root.join("main.cjs");
    let called = Arc::new(AtomicBool::new(false));
    let callback_called = Arc::clone(&called);
    let hooks = VerificationTestHooks {
        elapsed_offset_ms: Arc::new(AtomicU64::new(0)),
        after_work_dir_created: Some(Box::new(move || {
            assert!(work.is_dir(), "inject only after exclusive creation");
            assert!(!work.join("receipt.json").exists());
            // Only mutate this test's own authored fixture, never user sources.
            std::fs::write(&target, "throw Error('must not execute after failed integrity');").unwrap();
            callback_called.store(true, Ordering::SeqCst);
        })),
        after_receipt_published: None,
    };
    let receipt = verify_with_test_hooks(&c.config, &c.request, hooks).await.unwrap();
    assert!(called.load(Ordering::SeqCst));
    assert_eq!(receipt.state, VerificationState::Inconclusive);
    assert!(!receipt.integrity_verified);
    assert_ne!(receipt.before.original_source_sha256, receipt.after.original_source_sha256);
    assert!(receipt.scenarios.is_empty(), "integrity failed before any process launch");
    assert!(receipt.error.as_deref().is_some_and(|error| error.contains("integrity")));
    let durable: Value = serde_json::from_slice(
        &std::fs::read(c.request.work_dir.join("receipt.json"))
            .expect("every post-create terminal path must publish a durable explanation")).unwrap();
    assert_eq!(durable["state"], "inconclusive");
    assert_eq!(durable, serde_json::to_value(&receipt).unwrap());
    assert!(verify(&c.config, &c.request).await.is_err(), "existing work directory remains exclusive");
}
