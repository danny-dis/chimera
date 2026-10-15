use ghost_core::ids::JobId;
use ghost_ree::{
    factory::{inspect_in_factory_with_id, verify_investigation, FactoryRequest},
    Config,
};
#[tokio::test]
async fn scheduler_id_binds_failed_inspection_and_cannot_overwrite_existing_record() {
    let temp = tempfile::tempdir().unwrap();
    let root = std::fs::canonicalize(temp.path()).unwrap();
    std::fs::create_dir(root.join("factory")).unwrap();
    std::fs::create_dir(root.join("target")).unwrap();
    std::fs::write(root.join("rea.cjs"), "// fixture").unwrap();
    let config = Config {
        node: root.join("missing-node.exe"),
        dispatcher: root.join("rea.cjs"),
        expected_version: "6.4.0".into(),
        deadline_ms: 1000,
        stdout_bytes: 1048576,
        stderr_bytes: 65536,
        heap_mb: 128,
        max_files: 64,
        max_input_bytes: 1048576,
    };
    let request = FactoryRequest {
        repo: root.join("factory"),
        allowed_root: root.clone(),
        target: root.join("target"),
        trusted_local: true,
    };
    let id = JobId::new();
    assert!(
        inspect_in_factory_with_id(&config, &request, Box::pin(std::future::pending()), id)
            .await
            .is_err()
    );
    let receipt = verify_investigation(&request.repo, id).unwrap();
    assert_eq!(receipt.investigation_id, id);
    assert_eq!(serde_json::to_value(&receipt).unwrap()["state"], "failed");
    let original = std::fs::read(&receipt.run_log).unwrap();
    assert!(
        inspect_in_factory_with_id(&config, &request, Box::pin(std::future::pending()), id)
            .await
            .is_err()
    );
    assert_eq!(std::fs::read(receipt.run_log).unwrap(), original);
}
