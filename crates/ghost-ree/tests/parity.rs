// Catalogue tests are not live-provider receipts. Parent exports the module.
use ghost_ree::parity;

#[test]
fn catalogue_is_complete_but_does_not_qualify_operations() {
    let catalog = parity::catalog().unwrap();
    assert_eq!(catalog.operations.len(), 170);
    let coverage = catalog.coverage(&[], "windows", &"a".repeat(64), &"b".repeat(64));
    assert_eq!(coverage.qualified_operations, 0);
    assert!(!coverage.parity_qualified);
}

#[test]
fn qualification_rejects_missing_failed_stale_duplicate_and_wrong_receipts() {
    let catalog = parity::catalog().unwrap();
    let source = "a".repeat(64);
    let binary = "b".repeat(64);
    let mut receipts: Vec<_> = catalog
        .operations
        .iter()
        .map(|op| parity::QualificationReceipt {
            operation: op.name.clone(),
            upstream_commit: parity::PIN.into(),
            upstream_version: "6.4.0".into(),
            platform: "windows".into(),
            factory_source_sha256: source.clone(),
            factory_binary_sha256: binary.clone(),
            receipt_sha256: "c".repeat(64),
            evidence_sha256: "d".repeat(64),
            outcome: "passed".into(),
            independently_verified: true,
            operational_exposure: true,
            prerequisites_verified: true,
            equivalent_evidence_verified: true,
            uncertainty_preserved: true,
            failure_paths_verified: true,
        })
        .collect();
    // Source-only commands and CLI-only workflows lack qualification even when
    // all installed tool receipt assertions are present.
    let covered = catalog.coverage(&receipts, "windows", &source, &binary);
    assert_eq!(covered.qualified_operations, 170);
    assert!(!covered.parity_qualified);
    receipts[0].outcome = "failed".into();
    assert_eq!(
        catalog
            .coverage(&receipts, "windows", &source, &binary)
            .qualified_operations,
        169
    );
    receipts[0].outcome = "passed".into();
    receipts[0].factory_source_sha256 = "e".repeat(64);
    assert_eq!(
        catalog
            .coverage(&receipts, "windows", &source, &binary)
            .qualified_operations,
        169
    );
    receipts[0].factory_source_sha256 = source.clone();
    receipts.push(receipts[0].clone());
    assert_eq!(
        catalog
            .coverage(&receipts, "windows", &source, &binary)
            .qualified_operations,
        169
    );
    assert_eq!(
        catalog
            .coverage(&receipts, "linux", &source, &binary)
            .qualified_operations,
        0
    );
}
