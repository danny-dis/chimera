use std::io::Write;
use std::process::Command;

fn binary() -> Command {
    Command::new(env!("CARGO_BIN_EXE_ghost-research"))
}

#[test]
fn capabilities_do_not_claim_unimplemented_milestones() {
    let output = binary().arg("capabilities").output().unwrap();
    assert!(output.status.success());
    let data: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    for key in [
        "full_m0_accepted",
        "autonomous_model_research",
        "hostile_code_isolation",
        "automatic_adoption",
    ] {
        assert_eq!(data[key], false, "{key}");
    }
    assert_eq!(data["confirmation_registry"], true);
    assert_eq!(data["network_or_model_calls"], true);
    assert_eq!(data["model_transport"]["default_enabled"], false);
}

#[test]
fn valid_candidate_validation_has_no_execution_side_effects() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("candidate.json");
    let bytes = br#"{"case_sensitive":false,"path_weight":1,"body_weight":2,"min_match_score":1,"chunk_bytes":256,"overlap_bytes":0}"#;
    std::fs::write(&path, bytes).unwrap();
    let output = binary()
        .args(["check-candidate", "--config"])
        .arg(&path)
        .current_dir(dir.path())
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let data: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(data["valid"], true);
    assert_eq!(data["executed"], false);
    assert_eq!(std::fs::read(&path).unwrap(), bytes);
    assert_eq!(std::fs::read_dir(dir.path()).unwrap().count(), 1);
}

#[test]
fn unknown_executable_field_fails_closed() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("candidate.json");
    std::fs::write(&path, br#"{"case_sensitive":false,"path_weight":1,"body_weight":2,"min_match_score":1,"chunk_bytes":256,"overlap_bytes":0,"executable":"not-approved"}"#).unwrap();
    let output = binary()
        .args(["check-candidate", "--config"])
        .arg(&path)
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("unknown field"));
}

#[test]
fn duplicate_keys_and_oversize_files_fail_closed() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("candidate.json");
    std::fs::write(&path, br#"{"case_sensitive":false,"case_sensitive":true}"#).unwrap();
    let output = binary()
        .args(["check-candidate", "--config"])
        .arg(&path)
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("duplicate"));
    let mut file = std::fs::File::create(&path).unwrap();
    file.write_all(&vec![b' '; 1024 * 1024 + 1]).unwrap();
    drop(file);
    let output = binary()
        .args(["check-candidate", "--config"])
        .arg(&path)
        .output()
        .unwrap();
    assert_eq!(output.status.code(), Some(2));
    assert!(String::from_utf8_lossy(&output.stderr).contains("limit"));
}
