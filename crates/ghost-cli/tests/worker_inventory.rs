use std::process::Command;

#[test]
fn inventory_is_local_and_reports_missing_tools_without_readiness_claims() {
    let dir = tempfile::tempdir().unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_ghost-cli"))
        .args(["--server", "not-a-url", "workers", "list", "--search-dir"])
        .arg(dir.path())
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["schema_version"], 1);
    assert_eq!(report["probed"], false);
    let workers = report["workers"].as_array().unwrap();
    assert_eq!(workers.len(), 16);
    assert_eq!(workers[0]["id"], "opencode");
    assert_eq!(workers[1]["id"], "hermes");
    for worker in workers {
        assert_eq!(worker["status"], "not_found");
        assert_eq!(worker["readiness"], "unprobed");
        assert!(worker["version"].is_null());
        assert!(worker["candidates"].as_array().unwrap().is_empty());
    }
    assert!(std::fs::read_dir(dir.path()).unwrap().next().is_none());
}

#[test]
fn relative_explicit_roots_are_rejected_before_discovery() {
    let output = Command::new(env!("CARGO_BIN_EXE_ghost-cli"))
        .args(["workers", "list", "--search-dir", "."])
        .output()
        .unwrap();
    assert!(!output.status.success(), "relative root was accepted");
    assert!(output.stdout.is_empty());
    assert!(String::from_utf8_lossy(&output.stderr).contains("absolute local directory"));
}

#[test]
fn oversized_discovery_inputs_are_rejected_before_filesystem_lookup() {
    let dir = tempfile::tempdir().unwrap();
    let too_many = vec![dir.path().to_path_buf(); 129];
    let long_path = if cfg!(windows) {
        format!("C:/{}", "x".repeat(32768))
    } else {
        format!("/{}", "x".repeat(32768))
    };
    for roots in [too_many, vec![std::path::PathBuf::from(long_path)]] {
        let error = ghost_runtime::worker::discovery::inventory(&roots)
            .expect_err("oversized input was accepted");
        assert_eq!(error.kind(), std::io::ErrorKind::InvalidInput);
        assert!(error.to_string().contains("discovery input limit"));
    }
}

#[test]
fn exact_candidates_preserve_precedence_and_deduplicate_without_recursing() {
    let dir = tempfile::tempdir().unwrap();
    let first = dir.path().join("first with spaces");
    let second = dir.path().join("second");
    std::fs::create_dir_all(first.join("nested")).unwrap();
    std::fs::create_dir(&second).unwrap();
    let name = if cfg!(windows) {
        "opencode.exe"
    } else {
        "opencode"
    };
    for root in [&first, &second] {
        let file = root.join(name);
        std::fs::write(&file, "not a real agent").unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o700)).unwrap();
        }
    }
    let hermes = if cfg!(windows) {
        "hermes.exe"
    } else {
        "hermes"
    };
    std::fs::write(
        first.join("nested").join(hermes),
        "nested must not be found",
    )
    .unwrap();
    std::fs::create_dir(second.join(hermes)).unwrap();
    std::fs::write(first.join("opencode.js"), "wrong suffix").unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_ghost-cli"))
        .args(["workers", "list", "--search-dir"])
        .arg(&first)
        .arg("--search-dir")
        .arg(&first)
        .arg("--search-dir")
        .arg(&second)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    let candidates = report["workers"][0]["candidates"].as_array().unwrap();
    assert_eq!(candidates.len(), 2);
    for (candidate, root) in candidates.iter().zip([&first, &second]) {
        assert_eq!(candidate["path"], root.join(name).to_str().unwrap());
        assert_eq!(
            candidate["resolved_path"],
            std::fs::canonicalize(root.join(name))
                .unwrap()
                .to_str()
                .unwrap()
        );
        assert_eq!(candidate["source"], "explicit");
        assert_eq!(candidate["kind"], "native");
    }
    assert_eq!(report["workers"][0]["status"], "discovered");
    assert_eq!(report["workers"][0]["adapter_status"], "not_qualified");
    assert!(report["workers"][0]["version"].is_null());
    assert_eq!(report["workers"][1]["status"], "not_found");
}

#[test]
fn network_and_device_roots_are_rejected_without_lookup() {
    for root in [r"\\server\share", r"\\?\C:\tools", "//server/share"] {
        let output = Command::new(env!("CARGO_BIN_EXE_ghost-cli"))
            .args(["workers", "list", "--search-dir", root])
            .output()
            .unwrap();
        assert!(!output.status.success());
        assert!(output.stdout.is_empty());
        assert!(String::from_utf8_lossy(&output.stderr).contains("absolute local directory"));
    }
}

#[cfg(windows)]
#[test]
fn windows_shims_are_identified_but_never_executed() {
    let dir = tempfile::tempdir().unwrap();
    let marker = dir.path().join("was-executed.txt");
    std::fs::write(
        dir.path().join("opencode.cmd"),
        format!("@echo off\necho executed > \"{}\"\n", marker.display()),
    )
    .unwrap();
    std::fs::write(
        dir.path().join("hermes.bat"),
        format!("@echo off\necho executed > \"{}\"\n", marker.display()),
    )
    .unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_ghost-cli"))
        .args(["workers", "list", "--search-dir"])
        .arg(dir.path())
        .output()
        .unwrap();
    assert!(output.status.success());
    let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["workers"][0]["candidates"][0]["kind"], "cmd_shim");
    assert_eq!(report["workers"][1]["candidates"][0]["kind"], "bat_shim");
    assert!(!marker.exists());
    assert_eq!(report["probed"], false);
}

#[cfg(unix)]
#[test]
fn unix_nonexecutable_names_are_not_candidates() {
    use std::os::unix::fs::PermissionsExt;
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("opencode");
    std::fs::write(&file, "not executable").unwrap();
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o600)).unwrap();
    let report = ghost_runtime::worker::discovery::inventory(&[dir.path().to_path_buf()]).unwrap();
    assert!(report.workers[0].candidates.is_empty());
}

#[test]
fn default_inventory_finds_known_installations_without_path() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().join("home");
    let appdata = dir.path().join("appdata");
    let local = dir.path().join("local");
    #[cfg(windows)]
    let (open_root, hermes_root, open_name, hermes_name) = (
        appdata.join("npm/node_modules/opencode-ai/bin"),
        local.join("hermes/hermes-agent/venv/Scripts"),
        "opencode.exe",
        "hermes.exe",
    );
    #[cfg(not(windows))]
    let (open_root, hermes_root, open_name, hermes_name) = (
        home.join(".opencode/bin"),
        home.join(".local/bin"),
        "opencode",
        "hermes",
    );
    for (root, name) in [(&open_root, open_name), (&hermes_root, hermes_name)] {
        std::fs::create_dir_all(root).unwrap();
        let file = root.join(name);
        std::fs::write(&file, "metadata-only fixture").unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o700)).unwrap();
        }
    }
    let output = Command::new(env!("CARGO_BIN_EXE_ghost-cli"))
        .args(["workers", "list"])
        .env("PATH", "")
        .env("HOME", &home)
        .env("USERPROFILE", &home)
        .env("APPDATA", &appdata)
        .env("LOCALAPPDATA", &local)
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    for (worker, root, name) in [
        (&report["workers"][0], &open_root, open_name),
        (&report["workers"][1], &hermes_root, hermes_name),
    ] {
        assert_eq!(worker["status"], "discovered");
        assert_eq!(worker["candidates"].as_array().unwrap().len(), 1);
        assert_eq!(
            worker["candidates"][0]["path"],
            root.join(name).to_str().unwrap()
        );
        assert_eq!(worker["candidates"][0]["source"], "known_installation");
        assert_eq!(worker["readiness"], "unprobed");
    }
    assert_eq!(report["probed"], false);
}

#[test]
fn implicit_path_uses_platform_splitting_and_never_searches_cwd() {
    let dir = tempfile::tempdir().unwrap();
    let tools = dir.path().join("tools with spaces");
    let cwd = dir.path().join("cwd");
    std::fs::create_dir(&tools).unwrap();
    std::fs::create_dir(&cwd).unwrap();
    let (open_name, hermes_name) = if cfg!(windows) {
        ("opencode.exe", "hermes.exe")
    } else {
        ("opencode", "hermes")
    };
    for file in [tools.join(open_name), cwd.join(hermes_name)] {
        std::fs::write(&file, "metadata-only").unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o700)).unwrap();
        }
    }
    let path = if cfg!(windows) {
        format!("\"{}\";.;", tools.display())
    } else {
        format!("{}:.:", tools.display())
    };
    let output = Command::new(env!("CARGO_BIN_EXE_ghost-cli"))
        .args(["workers", "list"])
        .current_dir(&cwd)
        .env("PATH", path)
        .env("HOME", ".")
        .env("USERPROFILE", ".")
        .env("APPDATA", ".")
        .env("LOCALAPPDATA", ".")
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(
        report["workers"][0]["candidates"].as_array().unwrap().len(),
        1
    );
    assert_eq!(report["workers"][0]["candidates"][0]["source"], "path");
    assert_eq!(report["workers"][1]["status"], "not_found");
}

#[test]
fn missing_path_and_installation_locations_are_honest_empty_inventory() {
    let output = Command::new(env!("CARGO_BIN_EXE_ghost-cli"))
        .args(["workers", "list"])
        .env_remove("PATH")
        .env_remove("HOME")
        .env_remove("USERPROFILE")
        .env_remove("APPDATA")
        .env_remove("LOCALAPPDATA")
        .output()
        .unwrap();
    assert!(output.status.success());
    let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert!(report["workers"]
        .as_array()
        .unwrap()
        .iter()
        .all(|w| w["status"] == "not_found"));
}

#[test]
fn oversized_implicit_path_is_rejected_without_partial_inventory() {
    let dir = tempfile::tempdir().unwrap();
    let path = std::env::join_paths(vec![dir.path(); 129]).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_ghost-cli"))
        .args(["workers", "list"])
        .env("PATH", path)
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(output.stdout.is_empty());
    assert!(String::from_utf8_lossy(&output.stderr).contains("discovery input limit"));
}

#[test]
fn a_file_as_search_directory_cannot_report_success() {
    let dir = tempfile::tempdir().unwrap();
    let file = dir.path().join("not-a-directory");
    std::fs::write(&file, "file").unwrap();
    assert!(ghost_runtime::worker::discovery::inventory(&[file]).is_err());
}

#[cfg(windows)]
#[test]
fn case_aliases_do_not_duplicate_windows_candidates() {
    let dir = tempfile::tempdir().unwrap();
    std::fs::write(dir.path().join("opencode.exe"), "metadata-only").unwrap();
    let alias = std::path::PathBuf::from(dir.path().to_str().unwrap().to_uppercase());
    let report =
        ghost_runtime::worker::discovery::inventory(&[dir.path().to_path_buf(), alias]).unwrap();
    assert_eq!(report.workers[0].candidates.len(), 1);
}

#[cfg(windows)]
#[test]
fn native_and_shim_candidates_coexist_without_selecting_or_using_pathext() {
    let dir = tempfile::tempdir().unwrap();
    for name in ["opencode.exe", "opencode.cmd", "opencode.foo"] {
        std::fs::write(dir.path().join(name), "metadata-only").unwrap();
    }
    let output = Command::new(env!("CARGO_BIN_EXE_ghost-cli"))
        .args(["workers", "list", "--search-dir"])
        .arg(dir.path())
        .env("PATHEXT", ".FOO")
        .output()
        .unwrap();
    assert!(output.status.success());
    let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    let candidates = report["workers"][0]["candidates"].as_array().unwrap();
    assert_eq!(candidates.len(), 2);
    assert_eq!(candidates[0]["kind"], "native");
    assert_eq!(candidates[1]["kind"], "cmd_shim");
    assert!(report["workers"][0].get("selected").is_none());
    assert_eq!(report["workers"][0]["adapter_status"], "not_qualified");
}

#[cfg(unix)]
#[test]
fn symlink_aliases_do_not_duplicate_unix_candidates() {
    use std::os::unix::fs::{symlink, PermissionsExt};
    let dir = tempfile::tempdir().unwrap();
    let first = dir.path().join("first");
    let second = dir.path().join("second");
    std::fs::create_dir(&first).unwrap();
    std::fs::create_dir(&second).unwrap();
    let file = first.join("opencode");
    std::fs::write(&file, "metadata-only").unwrap();
    std::fs::set_permissions(&file, std::fs::Permissions::from_mode(0o700)).unwrap();
    symlink(&file, second.join("opencode")).unwrap();
    let report = ghost_runtime::worker::discovery::inventory(&[first, second]).unwrap();
    assert_eq!(report.workers[0].candidates.len(), 1);
}
