//! The coding CLI catalog is inventory, never authorization to run an agent.
use std::process::Command;

const CATALOG: &[(&str, &[&str])] = &[
    ("opencode", &["opencode"]),
    ("hermes", &["hermes"]),
    ("claude", &["claude"]),
    ("codex", &["codex"]),
    ("pi", &["pi"]),
    ("openclaw", &["openclaw"]),
    ("cursor", &["cursor-agent", "agent"]),
    ("grok", &["grok"]),
    ("gemini", &["gemini"]),
    ("aider", &["aider"]),
    ("goose", &["goose"]),
    ("continue", &["cn"]),
    ("amp", &["amp"]),
    ("qwen", &["qwen"]),
    ("copilot", &["copilot"]),
    ("cline", &["cline"]),
];

#[test]
fn common_coding_clis_are_listed_without_inventing_adapters_or_readiness() {
    let dir = tempfile::tempdir().unwrap();
    for (_, aliases) in CATALOG {
        for alias in *aliases {
            let name = if cfg!(windows) {
                format!("{alias}.exe")
            } else {
                alias.to_string()
            };
            let path = dir.path().join(name);
            std::fs::write(&path, "metadata fixture, deliberately not a runnable agent").unwrap();
            #[cfg(unix)]
            {
                use std::os::unix::fs::PermissionsExt;
                std::fs::set_permissions(path, std::fs::Permissions::from_mode(0o700)).unwrap();
            }
        }
    }
    // The editor launcher is NOT the Cursor coding agent.
    std::fs::write(
        dir.path().join(if cfg!(windows) {
            "cursor.exe"
        } else {
            "cursor"
        }),
        "editor only",
    )
    .unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_ghost-cli"))
        .args(["--server", "invalid-url", "workers", "list", "--search-dir"])
        .arg(dir.path())
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(report["probed"], false);
    let workers = report["workers"].as_array().unwrap();
    assert_eq!(
        workers.len(),
        CATALOG.len(),
        "incomplete coding-agent catalog"
    );
    for (worker, (id, aliases)) in workers.iter().zip(CATALOG) {
        assert_eq!(worker["id"], *id);
        assert_eq!(worker["status"], "discovered");
        assert_eq!(worker["readiness"], "unprobed");
        assert_eq!(worker["adapter_status"], "not_qualified");
        assert!(worker["version"].is_null());
        assert!(worker.get("selected").is_none());
        let candidates = worker["candidates"].as_array().unwrap();
        assert_eq!(candidates.len(), aliases.len(), "wrong aliases for {id}");
        for (candidate, alias) in candidates.iter().zip(*aliases) {
            let name = if cfg!(windows) {
                format!("{alias}.exe")
            } else {
                alias.to_string()
            };
            assert_eq!(candidate["path"], dir.path().join(name).to_str().unwrap());
            assert_eq!(candidate["source"], "explicit");
        }
        if !["opencode", "hermes"].contains(id) {
            assert!(
                worker["adapter_hint"].is_null(),
                "{id} has no implemented Ghost adapter"
            );
        }
    }
}

#[test]
fn generic_agent_names_are_ambiguous_and_editor_launchers_are_not_agents() {
    let dir = tempfile::tempdir().unwrap();
    let name = if cfg!(windows) { "agent.exe" } else { "agent" };
    let path = dir.path().join(name);
    std::fs::write(&path, "could be Grok, Cursor, or an unrelated program").unwrap();
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o700)).unwrap();
    }
    std::fs::write(
        dir.path().join(if cfg!(windows) {
            "cursor.exe"
        } else {
            "cursor"
        }),
        "editor",
    )
    .unwrap();
    let report = ghost_runtime::worker::discovery::inventory(&[dir.path().to_path_buf()]).unwrap();
    let cursor = report.workers.iter().find(|w| w.id == "cursor").unwrap();
    assert_eq!(
        cursor.status, "ambiguous",
        "generic agent cannot prove Cursor identity"
    );
    let json = serde_json::to_value(cursor).unwrap();
    assert_eq!(json["candidates"].as_array().unwrap().len(), 1);
    assert_eq!(json["candidates"][0]["name_match"], "ambiguous");
    assert_eq!(cursor.readiness, "unprobed");
    assert!(cursor.adapter_hint.is_none());
}

#[test]
fn common_home_layouts_and_windows_wrapper_variants_are_nonexecuting_inventory() {
    let dir = tempfile::tempdir().unwrap();
    let home = dir.path().join("home");
    let bin = home.join(".local/bin");
    let grok = home.join(".grok/bin");
    let claw = home.join(".openclaw/bin");
    for root in [&bin, &grok, &claw] {
        std::fs::create_dir_all(root).unwrap();
    }
    let marker = home.join("was-executed.txt");
    let name = |stem: &str| {
        if cfg!(windows) {
            format!("{stem}.exe")
        } else {
            stem.to_string()
        }
    };
    let mut paths = vec![
        bin.join(name("claude")),
        grok.join(name("grok")),
        claw.join(name("openclaw")),
    ];
    #[cfg(windows)]
    paths.extend(
        ["codex.exe", "codex.cmd", "codex.bat", "codex.ps1", "codex"]
            .iter()
            .map(|name| bin.join(name)),
    );
    #[cfg(not(windows))]
    paths.push(bin.join("codex"));
    for path in paths {
        std::fs::write(&path, format!("echo executed > {}\n", marker.display())).unwrap();
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&path, std::fs::Permissions::from_mode(0o700)).unwrap();
        }
    }
    let output = Command::new(env!("CARGO_BIN_EXE_ghost-cli"))
        .args(["workers", "list"])
        .env("PATH", "")
        .env("HOME", &home)
        .env("USERPROFILE", &home)
        .env("APPDATA", dir.path().join("appdata"))
        .env("LOCALAPPDATA", dir.path().join("local"))
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let report: serde_json::Value = serde_json::from_slice(&output.stdout).unwrap();
    for id in ["claude", "codex", "grok", "openclaw"] {
        let worker = report["workers"]
            .as_array()
            .unwrap()
            .iter()
            .find(|w| w["id"] == id)
            .unwrap();
        assert_eq!(worker["status"], "discovered", "missing known layout: {id}");
        assert_eq!(worker["readiness"], "unprobed");
        assert!(worker["adapter_hint"].is_null());
        assert!(worker["candidates"]
            .as_array()
            .unwrap()
            .iter()
            .all(|c| c["source"] == "known_installation"));
        if id == "codex" && cfg!(windows) {
            let kinds: Vec<_> = worker["candidates"]
                .as_array()
                .unwrap()
                .iter()
                .map(|c| c["kind"].as_str().unwrap())
                .collect();
            assert_eq!(
                kinds,
                [
                    "native",
                    "cmd_shim",
                    "bat_shim",
                    "powershell_shim",
                    "shell_shim"
                ]
            );
        }
    }
    assert!(!marker.exists());
    let explicit = dir.path().join("approved-empty");
    std::fs::create_dir(&explicit).unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_ghost-cli"))
        .args(["workers", "list", "--search-dir"])
        .arg(&explicit)
        .env("USERPROFILE", &home)
        .env("HOME", &home)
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

#[cfg(windows)]
#[test]
fn windows_generic_agent_wrappers_are_all_ambiguous() {
    let dir = tempfile::tempdir().unwrap();
    for name in ["agent.exe", "agent.cmd", "agent.bat", "agent.ps1", "agent"] {
        std::fs::write(dir.path().join(name), "not an authenticated product").unwrap();
    }
    let report = ghost_runtime::worker::discovery::inventory(&[dir.path().to_path_buf()]).unwrap();
    let cursor = report.workers.iter().find(|w| w.id == "cursor").unwrap();
    assert_eq!(cursor.status, "ambiguous");
    assert_eq!(cursor.candidates.len(), 5);
    let json = serde_json::to_value(cursor).unwrap();
    assert!(json["candidates"]
        .as_array()
        .unwrap()
        .iter()
        .all(|c| c["name_match"] == "ambiguous"));
}
