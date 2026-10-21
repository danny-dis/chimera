mod support;
use ghost_research::campaign::{disk, CampaignEvent, CampaignProjection};
use ghost_research::evidence::ArtifactRef;
use ghost_research::identity::artifact_digest;
use ghost_research::program::materialization::inventory;

fn configure(bytes: u64, limit: u64) -> CampaignEvent {
    CampaignEvent::ConfigureScheduled {
        manifest: ArtifactRef {
            digest: artifact_digest(b"manifest"),
            byte_len: 8,
        },
        started_ms: 100,
        evidence_limit: limit,
        bundle_bytes: bytes,
        confirmation_dataset: None,
    }
}

#[test]
fn scheduled_initial_capacity_accepts_exact_boundary_and_rejects_one_byte_short() {
    let plan = support::plan();
    let required = 100 + disk::METADATA_CAPACITY + plan.budgets.max_output_bytes;
    let mut cx = CampaignProjection::default();
    assert!(cx.apply(&plan, &configure(100, required - 1)).is_err());
    assert!(cx.manifest.is_none(), "failed admission must be atomic");
    cx.apply(&plan, &configure(100, required)).unwrap();
    assert_eq!(
        cx.reserved_bytes(),
        required - plan.budgets.max_output_bytes
    );
}

#[test]
fn scheduled_metadata_addition_rejects_overflow_without_publication() {
    let plan = support::plan();
    let mut cx = CampaignProjection::default();
    assert!(cx.apply(&plan, &configure(u64::MAX, u64::MAX)).is_err());
    assert!(cx.manifest.is_none());
    assert_eq!(cx.reserved_bytes(), 0);
}

#[test]
fn inventory_includes_nested_partial_and_unreferenced_payloads() {
    let root = tempfile::tempdir().unwrap();
    std::fs::create_dir_all(root.path().join("runs/partial")).unwrap();
    std::fs::create_dir_all(root.path().join(".materialization")).unwrap();
    std::fs::write(root.path().join("runs/partial/output.tmp"), [1; 17]).unwrap();
    std::fs::write(root.path().join(".materialization/admission.json"), [2; 13]).unwrap();
    std::fs::write(root.path().join("orphan-blob"), [3; 11]).unwrap();
    let result = inventory(root.path()).unwrap();
    assert_eq!(result.files, 3);
    assert_eq!(result.payload_bytes, 41);
}

#[test]
fn inventory_rejects_excessive_directory_depth() {
    let root = tempfile::tempdir().unwrap();
    let mut path = root.path().to_path_buf();
    for _ in 0..34 {
        path.push("d");
    }
    std::fs::create_dir_all(path).unwrap();
    assert!(inventory(root.path())
        .unwrap_err()
        .to_string()
        .contains("depth bound"));
}
