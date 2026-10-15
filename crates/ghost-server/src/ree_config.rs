//! Strict, server-owned trusted-local REA configuration.
//!
//! No configuration means disabled. Every field in an opt-in file is explicit:
//! there is no PATH lookup, implicit filesystem scope, or silently defaulted budget.
use anyhow::{ensure, Context, Result};
use serde::Deserialize;
use std::{io::Read, path::{Path, PathBuf}, sync::Arc};

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FileConfig {
    node: PathBuf,
    dispatcher: PathBuf,
    allowed_root: PathBuf,
    record_root: PathBuf,
    deadline_ms: u64,
    stdout_bytes: usize,
    stderr_bytes: usize,
    heap_mb: u32,
    max_files: usize,
    max_input_bytes: u64,
    expected_version: String,
}

/// Read and validate before constructing the job store, workspace, or authority.
/// This does not execute the provider, inventory the allowed tree, or write files.
/// Actual target inventory/admission uses ghost_ree::validate_input_scope in the API.
pub(crate) fn load(path: Option<&Path>, trusted_local: bool) -> Result<Option<Arc<ghost_api::ree::ReeConfig>>> {
    let Some(path) = path else { return Ok(None); };
    ensure!(trusted_local, "GHOST_REE_CONFIG requires GHOST_ALLOW_TRUSTED_LOCAL=1 (or true/yes)");
    ensure!(path.is_absolute(), "GHOST_REE_CONFIG must name an absolute JSON file");
    let file = std::fs::File::open(path).context("cannot open GHOST_REE_CONFIG")?;
    ensure!(file.metadata()?.is_file(), "GHOST_REE_CONFIG must be a regular file");
    let mut bytes = Vec::new();
    file.take(65537).read_to_end(&mut bytes).context("cannot read GHOST_REE_CONFIG")?;
    ensure!(bytes.len() <= 65536, "GHOST_REE_CONFIG exceeds 65536 bytes");
    let input: FileConfig = serde_json::from_slice(&bytes).context("invalid GHOST_REE_CONFIG JSON: every field is required and unknown fields are forbidden")?;

    // Keep these admission bounds aligned with ghost_ree's execution validation.
    // Do not validate by inventorying allowed_root: it may contain many distinct
    // bounded job targets and must not be scanned during server startup.
    ensure!(input.expected_version == "6.4.0", "GHOST_REE_CONFIG requires pinned REA 6.4.0");
    ensure!((1..=300000).contains(&input.deadline_ms), "GHOST_REE_CONFIG deadline_ms out of range");
    ensure!((1..=64 * 1024 * 1024).contains(&input.stdout_bytes), "GHOST_REE_CONFIG stdout_bytes out of range");
    ensure!((1..=8 * 1024 * 1024).contains(&input.stderr_bytes), "GHOST_REE_CONFIG stderr_bytes out of range");
    ensure!((64..=1024).contains(&input.heap_mb), "GHOST_REE_CONFIG heap_mb out of range");
    ensure!((1..=4096).contains(&input.max_files), "GHOST_REE_CONFIG max_files out of range");
    ensure!((1..=64 * 1024 * 1024).contains(&input.max_input_bytes), "GHOST_REE_CONFIG max_input_bytes out of range");

    let node = existing_path(&input.node, "node", false)?;
    let dispatcher = existing_path(&input.dispatcher, "dispatcher", false)?;
    let allowed_root = existing_path(&input.allowed_root, "allowed_root", true)?;
    let record_root = existing_path(&input.record_root, "record_root", true)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        ensure!(std::fs::metadata(&node)?.permissions().mode() & 0o111 != 0, "GHOST_REE_CONFIG node must be executable");
    }
    #[cfg(windows)]
    ensure!(node.extension().and_then(|s| s.to_str()).map(|s| s.eq_ignore_ascii_case("exe") || s.eq_ignore_ascii_case("com")).unwrap_or(false), "GHOST_REE_CONFIG node must be an executable (.exe or .com)");

    Ok(Some(Arc::new(ghost_api::ree::ReeConfig {
        provider: Arc::new(ghost_ree::Config {
            node, dispatcher,
            expected_version: input.expected_version,
            deadline_ms: input.deadline_ms,
            stdout_bytes: input.stdout_bytes,
            stderr_bytes: input.stderr_bytes,
            heap_mb: input.heap_mb,
            max_files: input.max_files,
            max_input_bytes: input.max_input_bytes,
        }),
        allowed_root, record_root,
    })))
}

fn existing_path(path: &Path, name: &str, directory: bool) -> Result<PathBuf> {
    ensure!(path.is_absolute(), "GHOST_REE_CONFIG {name} must be absolute");
    let resolved = std::fs::canonicalize(path).with_context(|| format!("GHOST_REE_CONFIG {name} must exist"))?;
    let metadata = std::fs::metadata(&resolved)?;
    ensure!(if directory { metadata.is_dir() } else { metadata.is_file() }, "GHOST_REE_CONFIG {name} has the wrong file type");
    Ok(resolved)
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::{json, Value};
    use std::path::{Path, PathBuf};
    use std::sync::atomic::{AtomicU64, Ordering};

    static NEXT: AtomicU64 = AtomicU64::new(0);
    struct Fixture(PathBuf);
    impl Fixture {
        fn new() -> Self {
            let path = std::env::temp_dir().join(format!("ghost-server-ree-{}-{}", std::process::id(), NEXT.fetch_add(1, Ordering::Relaxed)));
            std::fs::create_dir_all(path.join("allowed")).unwrap();
            std::fs::create_dir_all(path.join("records")).unwrap();
            std::fs::write(path.join("dispatcher.mjs"), "// configuration fixture; never executed").unwrap();
            Self(path)
        }
        fn value(&self) -> Value {
            json!({
                "node": std::env::current_exe().unwrap(),
                "dispatcher": self.0.join("dispatcher.mjs"),
                "allowed_root": self.0.join("allowed"),
                "record_root": self.0.join("records"),
                "deadline_ms": 30000,
                "stdout_bytes": 1048576,
                "stderr_bytes": 262144,
                "heap_mb": 256,
                "max_files": 1024,
                "max_input_bytes": 16777216,
                "expected_version": "6.4.0"
            })
        }
        fn load(&self, value: &Value) -> anyhow::Result<Option<std::sync::Arc<ghost_api::ree::ReeConfig>>> {
            let file = self.0.join("config.json");
            std::fs::write(&file, serde_json::to_vec(value).unwrap()).unwrap();
            load(Some(&file), true)
        }
    }
    impl Drop for Fixture {
        fn drop(&mut self) { let _ = std::fs::remove_dir_all(&self.0); }
    }

    #[test]
    fn absent_config_keeps_static_execution_disabled() {
        assert!(load(None, false).unwrap().is_none());
        assert!(load(None, true).unwrap().is_none());
    }

    #[test]
    fn configured_execution_requires_trusted_local_ack_before_reading() {
        let error = load(Some(Path::new("missing.json")), false).unwrap_err();
        assert!(error.to_string().contains("GHOST_ALLOW_TRUSTED_LOCAL"));
    }

    #[test]
    fn complete_config_preserves_explicit_provider_budgets() {
        let f = Fixture::new();
        let cfg = f.load(&f.value()).unwrap().unwrap();
        assert_eq!(cfg.provider.expected_version, "6.4.0");
        assert_eq!(cfg.provider.deadline_ms, 30000);
        assert_eq!(cfg.provider.stdout_bytes, 1048576);
        assert_eq!(cfg.provider.stderr_bytes, 262144);
        assert_eq!(cfg.provider.heap_mb, 256);
        assert_eq!(cfg.provider.max_files, 1024);
        assert_eq!(cfg.provider.max_input_bytes, 16777216);
        assert_eq!(cfg.allowed_root, std::fs::canonicalize(f.0.join("allowed")).unwrap());
    }

    #[test]
    fn unknown_fields_and_every_partial_config_are_rejected() {
        let f = Fixture::new();
        let mut unknown = f.value();
        unknown["command"] = json!("do not execute");
        assert!(f.load(&unknown).is_err());
        let original = f.value();
        for key in original.as_object().unwrap().keys() {
            let mut partial = original.clone();
            partial.as_object_mut().unwrap().remove(key);
            assert!(f.load(&partial).is_err(), "missing {key} accepted");
        }
    }

    #[test]
    fn provider_limits_and_version_are_validated_at_startup() {
        let f = Fixture::new();
        for (key, invalid) in [
            ("deadline_ms", json!(0)), ("deadline_ms", json!(300001)),
            ("stdout_bytes", json!(0)), ("stdout_bytes", json!(67108865)),
            ("stderr_bytes", json!(0)), ("stderr_bytes", json!(8388609)),
            ("heap_mb", json!(63)), ("heap_mb", json!(1025)),
            ("max_files", json!(0)), ("max_files", json!(4097)),
            ("max_input_bytes", json!(0)), ("max_input_bytes", json!(67108865)),
            ("expected_version", json!("6.4.1")), ("deadline_ms", json!(-1)),
            ("heap_mb", json!("256")),
        ] {
            let mut value = f.value();
            value[key] = invalid;
            assert!(f.load(&value).is_err(), "invalid {key} accepted");
        }
    }

    #[test]
    fn every_configured_path_must_be_absolute_existing_and_correct_kind() {
        let f = Fixture::new();
        for key in ["node", "dispatcher", "allowed_root", "record_root"] {
            for bad in [PathBuf::from("relative"), f.0.join("missing")] {
                let mut value = f.value();
                value[key] = json!(bad);
                assert!(f.load(&value).is_err(), "invalid {key} accepted");
            }
            let mut value = f.value();
            value[key] = if key.ends_with("root") { json!(f.0.join("dispatcher.mjs")) } else { json!(f.0.join("allowed")) };
            assert!(f.load(&value).is_err(), "wrong kind for {key} accepted");
        }
    }

    #[test]
    fn malformed_relative_missing_and_oversized_config_files_are_rejected() {
        let f = Fixture::new();
        assert!(load(Some(Path::new("relative.json")), true).is_err());
        assert!(load(Some(&f.0.join("missing.json")), true).is_err());
        assert!(load(Some(&f.0), true).is_err());
        let path = f.0.join("bad.json");
        std::fs::write(&path, b"{invalid").unwrap();
        assert!(load(Some(&path), true).is_err());
        std::fs::write(&path, vec![b' '; 65537]).unwrap();
        assert!(load(Some(&path), true).is_err());
    }

    #[test]
    fn startup_does_not_inventory_allowed_root_or_create_records() {
        let f = Fixture::new();
        std::fs::write(f.0.join("allowed/oversized"), vec![0; 128]).unwrap();
        let mut value = f.value();
        value["max_files"] = json!(1);
        value["max_input_bytes"] = json!(1);
        f.load(&value).unwrap().unwrap();
        assert_eq!(std::fs::read_dir(f.0.join("records")).unwrap().count(), 0);
    }
}
