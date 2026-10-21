use std::process::Command;

#[test]
fn cli_help_exposes_explicit_authorization_and_provider_configuration() {
    let result = Command::new(env!("CARGO_BIN_EXE_ghost-ree"))
        .arg("--help")
        .output()
        .unwrap();
    assert!(result.status.success());
    let help = String::from_utf8(result.stdout).unwrap();
    for required in [
        "--trusted-local",
        "--allowed-root",
        "--target",
        "--output",
        "--node",
        "--rea",
        "--deadline-ms",
    ] {
        assert!(help.contains(required), "{required}");
    }
}
#[test]
fn missing_provider_configuration_is_not_a_successful_run() {
    let result = Command::new(env!("CARGO_BIN_EXE_ghost-ree"))
        .output()
        .unwrap();
    assert_eq!(result.status.code(), Some(2));
}
