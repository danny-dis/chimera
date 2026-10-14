//! Non-executing inventory. A filename is not proof of adapter support or readiness.

use serde::Serialize;
use std::collections::HashSet;
use std::io;
use std::path::PathBuf;

#[derive(Debug, Serialize)]
pub struct WorkerInventory {
    pub schema_version: u32,
    pub probed: bool,
    pub workers: Vec<DiscoveredWorker>,
}

#[derive(Debug, Serialize)]
pub struct DiscoveredWorker {
    pub id: &'static str,
    pub adapter_hint: Option<&'static str>,
    pub adapter_status: &'static str,
    pub status: &'static str,
    pub readiness: &'static str,
    pub version: Option<String>,
    pub candidates: Vec<WorkerCandidate>,
}

#[derive(Debug, Serialize)]
pub struct WorkerCandidate {
    pub path: PathBuf,
    pub resolved_path: PathBuf,
    pub source: &'static str,
    pub kind: &'static str,
    /// A generic `agent` filename is shared by Cursor, Grok and unrelated programs.
    pub name_match: &'static str,
}

/// Explicit roots replace PATH. No executable, shell, API or model is invoked.
pub fn inventory(search_dirs: &[PathBuf]) -> io::Result<WorkerInventory> {
    const MAX_ROOTS: usize = 128;
    const MAX_INPUT_BYTES: usize = 32768;
    let limit_error = || {
        io::Error::new(
            io::ErrorKind::InvalidInput,
            "discovery input limit exceeded (128 roots / 32768 encoded bytes)",
        )
    };
    if search_dirs.len() > MAX_ROOTS
        || search_dirs.iter().fold(0usize, |size, path| {
            size.saturating_add(path.as_os_str().len())
        }) > MAX_INPUT_BYTES
    {
        return Err(limit_error());
    }
    let local_absolute = |path: &PathBuf| {
        let text = path.as_os_str().to_string_lossy();
        path.is_absolute() && !text.starts_with("\\\\") && !text.starts_with("//")
    };
    if search_dirs.iter().any(|path| !local_absolute(path)) {
        return Err(io::Error::new(
            io::ErrorKind::InvalidInput,
            "search root must be an absolute local directory (no network/device roots)",
        ));
    }
    // Rust's parser handles Windows semicolons/quoting and Unix colons.
    // https://doc.rust-lang.org/std/env/fn.split_paths.html
    let mut roots: Vec<(PathBuf, &str)> = if search_dirs.is_empty() {
        match std::env::var_os("PATH") {
            Some(value) => {
                if value.len() > MAX_INPUT_BYTES {
                    return Err(limit_error());
                }
                let paths: Vec<_> = std::env::split_paths(&value).take(MAX_ROOTS + 1).collect();
                if paths.len() > MAX_ROOTS {
                    return Err(limit_error());
                }
                paths
                    .into_iter()
                    .filter(&local_absolute)
                    .map(|path| (path, "path"))
                    .collect()
            }
            None => Vec::new(),
        }
    } else {
        search_dirs
            .iter()
            .cloned()
            .map(|path| (path, "explicit"))
            .collect()
    };
    if search_dirs.is_empty() {
        #[cfg(windows)]
        let layouts = [
            ("APPDATA", "npm"),
            ("APPDATA", "npm/node_modules/opencode-ai/bin"),
            ("LOCALAPPDATA", "hermes/hermes-agent/venv/Scripts"),
            ("USERPROFILE", ".local/bin"),
            ("USERPROFILE", ".grok/bin"),
            ("USERPROFILE", ".openclaw/bin"),
        ];
        #[cfg(not(windows))]
        let layouts = [
            ("HOME", ".local/bin"),
            ("HOME", ".opencode/bin"),
            ("HOME", ".hermes/hermes-agent/venv/bin"),
            ("HOME", ".grok/bin"),
            ("HOME", ".openclaw/bin"),
        ];
        for (variable, suffix) in layouts {
            if let Some(value) = std::env::var_os(variable) {
                if value.len() > MAX_INPUT_BYTES {
                    return Err(limit_error());
                }
                let base = PathBuf::from(value);
                if local_absolute(&base) {
                    roots.push((base.join(suffix), "known_installation"));
                }
            }
        }
    }
    if roots.len() > MAX_ROOTS
        || roots.iter().fold(0usize, |size, (path, _)| {
            size.saturating_add(path.as_os_str().len())
        }) > MAX_INPUT_BYTES
    {
        return Err(limit_error());
    }
    let mut directory_roots = Vec::new();
    for (root, source) in roots {
        match std::fs::metadata(&root) {
            Ok(metadata) if metadata.is_dir() => directory_roots.push((root, source)),
            Ok(_) => {
                return Err(io::Error::new(
                    io::ErrorKind::InvalidInput,
                    "search root must be an absolute local directory, not a file",
                ));
            }
            Err(error) if error.kind() == io::ErrorKind::NotFound => {}
            Err(error) => return Err(error),
        }
    }
    // Exact documented command names only. Hints exist only for implemented connections.
    let catalog: &[(&str, Option<&str>, &[&str])] = &[
        ("opencode", Some("custom:opencode"), &["opencode"]),
        ("hermes", Some("custom:hermes"), &["hermes"]),
        ("claude", None, &["claude"]),
        ("codex", None, &["codex"]),
        ("pi", None, &["pi"]),
        ("openclaw", None, &["openclaw"]),
        ("cursor", None, &["cursor-agent", "agent"]),
        ("grok", None, &["grok"]),
        ("gemini", None, &["gemini"]),
        ("aider", None, &["aider"]),
        ("goose", None, &["goose"]),
        ("continue", None, &["cn"]),
        ("amp", None, &["amp"]),
        ("qwen", None, &["qwen"]),
        ("copilot", None, &["copilot"]),
        ("cline", None, &["cline"]),
    ];
    let mut workers = Vec::new();
    for &(id, adapter_hint, aliases) in catalog {
        let mut seen = HashSet::new();
        let mut candidates = Vec::new();
        #[cfg(windows)]
        let names: Vec<_> = aliases
            .iter()
            .flat_map(|name| {
                [
                    (format!("{name}.exe"), "native"),
                    (format!("{name}.cmd"), "cmd_shim"),
                    (format!("{name}.bat"), "bat_shim"),
                    (format!("{name}.ps1"), "powershell_shim"),
                    (name.to_string(), "shell_shim"),
                ]
            })
            .collect();
        #[cfg(not(windows))]
        let names: Vec<_> = aliases
            .iter()
            .map(|name| (name.to_string(), "native"))
            .collect();
        for (root, source) in &directory_roots {
            for (name, kind) in &names {
                let path = root.join(name);
                let metadata = match std::fs::metadata(&path) {
                    Ok(metadata) => metadata,
                    Err(error) if error.kind() == io::ErrorKind::NotFound => continue,
                    Err(error) => return Err(error),
                };
                if !metadata.is_file() {
                    continue;
                }
                #[cfg(unix)]
                {
                    use std::os::unix::fs::PermissionsExt;
                    if metadata.permissions().mode() & 0o111 == 0 {
                        continue;
                    }
                }
                // https://doc.rust-lang.org/std/fs/fn.canonicalize.html
                let resolved_path = std::fs::canonicalize(&path)?;
                if seen.insert(resolved_path.clone()) {
                    candidates.push(WorkerCandidate {
                        path,
                        resolved_path,
                        source,
                        kind,
                        name_match: if id == "cursor"
                            && matches!(
                                name.as_str(),
                                "agent" | "agent.exe" | "agent.cmd" | "agent.bat" | "agent.ps1"
                            ) {
                            "ambiguous"
                        } else {
                            "catalog_name"
                        },
                    });
                }
            }
        }
        workers.push(DiscoveredWorker {
            id,
            adapter_hint,
            adapter_status: "not_qualified",
            status: if candidates.is_empty() {
                "not_found"
            } else if candidates
                .iter()
                .all(|candidate| candidate.name_match == "ambiguous")
            {
                "ambiguous"
            } else {
                "discovered"
            },
            readiness: "unprobed",
            version: None,
            candidates,
        });
    }
    Ok(WorkerInventory {
        schema_version: 1,
        probed: false,
        workers,
    })
}
