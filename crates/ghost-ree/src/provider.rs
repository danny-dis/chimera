use crate::evidence::sha256;
use crate::scope::{atomic_write, inventory, output_path, validate_config};
use crate::Report;
use anyhow::{ensure, Context, Result};
use serde::Serialize;
use serde_json::json;
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};
use tokio::process::Command;

#[derive(Debug, Serialize)]
pub struct Config {
    pub node: PathBuf,
    pub dispatcher: PathBuf,
    pub expected_version: String,
    pub deadline_ms: u64,
    pub stdout_bytes: usize,
    pub stderr_bytes: usize,
    pub heap_mb: u32,
    pub max_files: usize,
    pub max_input_bytes: u64,
}
#[derive(Debug)]
pub struct Request {
    pub allowed_root: PathBuf,
    pub target: PathBuf,
    pub output: PathBuf,
    pub trusted_local: bool,
}

pub(crate) fn command(config: &Config, output: &Path) -> Result<Command> {
    // Process identity remains canonical in receipts. Node's script resolver
    // requires the equivalent ordinary Win32 spelling of verbatim paths.
    let runtime = output.join("runtime");
    for path in [
        runtime.join("home"),
        runtime.join("tmp"),
        runtime.join("appdata"),
    ] {
        std::fs::create_dir_all(path)?;
    }
    let mut cmd = Command::new(&config.node);
    cmd.arg(format!("--max-old-space-size={}", config.heap_mb))
        .env_clear()
        .current_dir(&runtime);
    for key in ["SystemRoot", "WINDIR", "SystemDrive", "ComSpec", "PATHEXT"] {
        if let Some(value) = std::env::var_os(key) {
            cmd.env(key, value);
        }
    }
    let mut paths = vec![config
        .node
        .parent()
        .context("Node parent missing")?
        .to_path_buf()];
    if let Some(root) = std::env::var_os("SystemRoot") {
        paths.push(PathBuf::from(root).join("System32"));
    }
    cmd.env("PATH", std::env::join_paths(paths)?);
    for key in ["HOME", "USERPROFILE"] {
        cmd.env(key, runtime.join("home"));
    }
    for key in ["TMP", "TEMP", "TMPDIR"] {
        cmd.env(key, runtime.join("tmp"));
    }
    for key in [
        "APPDATA",
        "LOCALAPPDATA",
        "XDG_CACHE_HOME",
        "XDG_CONFIG_HOME",
    ] {
        cmd.env(key, runtime.join("appdata"));
    }
    cmd.env("NO_COLOR", "1");
    Ok(cmd)
}

pub(crate) async fn capture(
    config: &Config,
    output: &Path,
    stage: &str,
    args: &[String],
) -> Result<Vec<u8>> {
    let mut cmd = command(config, output)?;
    cmd.args(args);
    let result = ghost_process::output_with_limits(
        &mut cmd,
        Duration::from_millis(config.deadline_ms),
        ghost_process::OutputLimits {
            stdout_bytes: config.stdout_bytes,
            stderr_bytes: config.stderr_bytes,
        },
    )
    .await
    .context(format!(
        "{stage}: process failed; partial capture unavailable"
    ))?;
    atomic_write(output, &format!("{stage}.stdout"), &result.stdout)?;
    atomic_write(output, &format!("{stage}.stderr"), &result.stderr)?;
    atomic_write(
        output,
        &format!("{stage}.json"),
        &serde_json::to_vec_pretty(
            &json!({"exit_code":result.status.code(),"stdout_bytes":result.stdout.len(),"stderr_bytes":result.stderr.len(),"stdout_sha256":sha256(&result.stdout),"stderr_sha256":sha256(&result.stderr)}),
        )?,
    )?;
    ensure!(
        result.status.success(),
        "{stage}: provider exited unsuccessfully; see retained diagnostics"
    );
    Ok(result.stdout)
}
async fn capture_analysis(config: &Config, output: &Path, args: &[String]) -> Result<()> {
    let mut cmd = command(config, output)?;
    cmd.args(args);
    let stdout = output.join("analysis.stdout");
    let stderr = output.join("analysis.stderr");
    let result = ghost_process::output_to_files(
        &mut cmd,
        Duration::from_millis(config.deadline_ms),
        ghost_process::OutputLimits {
            stdout_bytes: config.stdout_bytes,
            stderr_bytes: config.stderr_bytes,
        },
        &stdout,
        &stderr,
    )
    .await
    .context("analysis: capture failed; partial files are not complete evidence")?;
    let stdout_sha256 = crate::workflows::file_hash(&stdout, config.stdout_bytes as u64)?;
    let stderr_sha256 = crate::workflows::file_hash(&stderr, config.stderr_bytes as u64)?;
    atomic_write(
        output,
        "analysis.json",
        &serde_json::to_vec_pretty(
            &json!({"exit_code":result.status.code(),"stdout_bytes":result.stdout_bytes,"stderr_bytes":result.stderr_bytes,"stdout_sha256":stdout_sha256,"stderr_sha256":stderr_sha256,"capture":"file-streamed"}),
        )?,
    )?;
    ensure!(
        result.status.success(),
        "analysis: provider exited unsuccessfully; see retained diagnostics"
    );
    Ok(())
}

pub(crate) fn node_script_path(path: &Path) -> Result<String> {
    let text = path.to_str().context("Node script path must be UTF-8")?;
    #[cfg(windows)] {
        if let Some(rest) = text.strip_prefix(r"\\?\UNC\") { return Ok(format!(r"\\{}", rest)); }
        if let Some(rest) = text.strip_prefix(r"\\?\") { return Ok(rest.to_owned()); }
    }
    Ok(text.to_owned())
}

pub(crate) fn runtime_supported(version: &str) -> bool {
    let parts: Vec<_> = version.trim().split('.').collect();
    if parts.len() != 3 {
        return false;
    }
    let (Ok(major), Ok(minor), Ok(_patch)) = (
        parts[0].parse::<u32>(),
        parts[1].parse::<u32>(),
        parts[2].parse::<u32>(),
    ) else {
        return false;
    };
    major >= 26 || (major == 24 && minor >= 11) || (major == 22 && minor >= 19)
}

/// Operator-triggered trusted-local inspection; no sandbox or behavioral-equivalence claim.
pub async fn inspect(config: &Config, request: &Request) -> Result<Report> {
    validate_config(config)?;
    ensure!(
        request.trusted_local,
        "explicit trusted-local authorization required"
    );
    let root = std::fs::canonicalize(&request.allowed_root).context("allowed root unavailable")?;
    let target = std::fs::canonicalize(&request.target).context("target unavailable")?;
    ensure!(
        root.is_dir() && target.is_dir() && target.starts_with(&root),
        "target must be a directory beneath allowed root"
    );
    let before = inventory(&target, config)?;
    let output = output_path(&request.output, &target)?;
    std::fs::create_dir(&output).context("cannot reserve unique output directory")?;
    let start = Instant::now();
    let mut manifest = json!({"schema":"ghost-ree-investigation-v1","state":"started","analysis_capture":"file-streamed","config":config,"target":target,"allowed_root":root,"input_inventory":before,"cleanup":"guarded-not-independently-verified","trust_mode":"trusted-local-not-sandboxed"});
    atomic_write(
        &output,
        "manifest.json",
        &serde_json::to_vec_pretty(&manifest)?,
    )?;
    let result: Result<Report> = async {
        manifest["dispatcher_sha256"] = json!(sha256(
            &std::fs::read(&config.dispatcher).context("configured REA dispatcher unavailable")?
        ));
        // Full executable hashing belongs to provisioning/qualification, not each operation.
        // Version/path/size are local provenance, not independent supply-chain attestation.
        manifest["node_bytes"] = json!(std::fs::metadata(&config.node)
            .context("configured Node unavailable")?
            .len());
        let node = capture(
            config,
            &output,
            "node-version",
            &["-p".into(), "process.versions.node".into()],
        )
        .await?;
        let node = std::str::from_utf8(&node)?.trim();
        ensure!(runtime_supported(node), "unsupported Node runtime {node}");
        manifest["node_version"] = json!(node);
        let launcher = node_script_path(&config.dispatcher)?;
        let version = capture(
            config,
            &output,
            "rea-version",
            &[launcher.clone(), "--version".into()],
        )
        .await?;
        let version = std::str::from_utf8(&version)?.trim();
        ensure!(
            version == config.expected_version,
            "REA package version mismatch: expected {} got {version}",
            config.expected_version
        );
        manifest["rea_version"] = json!(version);
        let readiness = capture(
            config,
            &output,
            "readiness",
            &[
                launcher.clone(),
                "analyze-javascript-application".into(),
                "--help".into(),
            ],
        )
        .await?;
        let readiness = std::str::from_utf8(&readiness)?;
        for token in [
            "analyze-javascript-application",
            "--max-heap-mb",
            "--analysis-timeout-ms",
            "--integrity-policy",
            "--artifact-format",
        ] {
            ensure!(
                readiness.contains(token),
                "required CLI contract missing {token}"
            );
        }
        capture_analysis(
            config,
            &output,
            &[
                launcher,
                "analyze-javascript-application".into(),
                target.to_string_lossy().to_string(),
                "--artifact-format".into(),
                "directory".into(),
                "--integrity-policy".into(),
                "fail".into(),
                "--max-heap-mb".into(),
                config.heap_mb.to_string(),
                "--analysis-timeout-ms".into(),
                config.deadline_ms.to_string(),
                "--json".into(),
            ],
        )
        .await?;
        let report = crate::streaming::summarize_file(
            &output.join("analysis.stdout"),
            &target,
            config.stdout_bytes as u64,
        )?;
        let after = inventory(&target, config)?;
        ensure!(before == after, "target changed during analysis");
        manifest["target_unchanged"] = json!(true);
        atomic_write(&output, "report.json", &serde_json::to_vec_pretty(&report)?)?;
        manifest["evidence_id"] = json!(report.evidence_id);
        manifest["raw_sha256"] = json!(report.raw_sha256);
        Ok(report)
    }
    .await;
    manifest["elapsed_ms"] = json!(start.elapsed().as_millis());
    manifest["state"] = json!(if result.is_ok() { "complete" } else { "failed" });
    if let Err(error) = &result {
        manifest["error"] = json!(format!("{error:#}"));
    }
    atomic_write(
        &output,
        "manifest.json",
        &serde_json::to_vec_pretty(&manifest)?,
    )?;
    result
}
