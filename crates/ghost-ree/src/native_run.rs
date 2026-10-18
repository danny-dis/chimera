use super::{summarize_native, NativeEngine, NativeQuery, NativeReport};
#[path = "native_admission.rs"]
mod admission;
use crate::scope::{atomic_write, inventory};
use crate::{Config, Request};
use anyhow::{ensure, Context, Result};
use serde_json::{json, Value};
use std::{
    fs,
    io::Read,
    path::Path,
    time::{Duration, Instant},
};

/// Run an explicitly approved analysis engine, never the target executable.
/// Windows Ghidra uses private authenticated loopback IPC; this is not a sandbox.
pub async fn inspect_native(
    config: &Config,
    request: &Request,
    query: &NativeQuery,
    engine: &NativeEngine,
) -> Result<NativeReport> {
    let admitted = admission::admit(config, request, query, engine)?;
    fs::create_dir(&admitted.output).context("cannot reserve unique native investigation")?;
    let start = Instant::now();
    let mut manifest = json!({
        "schema":"ghost-ree-native-investigation-v1", "state":"started",
        "config":config, "query":query, "engine":engine,
        "target":admitted.target, "allowed_root":request.allowed_root,
        "input_inventory":admitted.inputs, "selected_tool_identities":admitted.identities,
        "trust_mode":"trusted-local-not-sandboxed", "target_execution_authorized":false,
        "engine_execution_authorized":true, "loopback_ipc_authorized":true,
        "cleanup":"owned-process-guard-not-independent-descendant-proof",
        "reconstruction_authorized":false
    });
    save_manifest(&admitted.output, &manifest)?;
    let result: Result<NativeReport> = async {
        let version = capture(
            config,
            engine,
            &admitted,
            "node-version",
            &["-p".into(), "process.versions.node".into()],
        )
        .await?;
        ensure!(
            crate::provider::runtime_supported(std::str::from_utf8(&version)?.trim()),
            "unsupported native Node runtime"
        );
        let launcher = crate::provider::node_script_path(&config.dispatcher)?;
        let version = capture(
            config,
            engine,
            &admitted,
            "rea-version",
            &[launcher.clone(), "--version".into()],
        )
        .await?;
        ensure!(
            std::str::from_utf8(&version)?.trim() == config.expected_version,
            "native REA version mismatch"
        );
        let mut args = vec![launcher];
        args.extend(query.arguments(&crate::provider::node_script_path(&admitted.target)?));
        manifest["arguments"] = json!(args);
        save_manifest(&admitted.output, &manifest)?;
        let bytes = capture(config, engine, &admitted, "analysis", &args).await?;
        let digest = admitted
            .inputs
            .first()
            .and_then(|file| file.sha256.as_deref())
            .context("native input digest missing")?;
        let report = summarize_native(&bytes, &admitted.target, query, digest)?;
        ensure!(
            admitted.inputs == inventory(&admitted.target, config)?,
            "native input changed during analysis"
        );
        for (path, expected) in &admitted.identities {
            ensure!(
                *expected == crate::workflows::file_hash(path, 128 * 1024 * 1024)?,
                "selected native tool identity changed: {}",
                path.display()
            );
        }
        let report_bytes = serde_json::to_vec_pretty(&report)?;
        atomic_write(&admitted.output, "report.json", &report_bytes)?;
        manifest["state"] = json!("complete");
        manifest["raw_sha256"] = json!(report.raw_sha256);
        manifest["report_sha256"] = json!(crate::evidence::sha256(&report_bytes));
        manifest["input_unchanged"] = json!(true);
        manifest["selected_tools_unchanged"] = json!(true);
        Ok(report)
    }
    .await;
    if let Err(error) = &result {
        manifest["state"] = json!("failed");
        manifest["error"] = json!(format!("{error:#}"));
    }
    manifest["elapsed_ms"] = json!(start.elapsed().as_millis() as u64);
    save_manifest(&admitted.output, &manifest)?;
    result
}

fn save_manifest(output: &Path, manifest: &Value) -> Result<()> {
    atomic_write(
        output,
        "manifest.json",
        &serde_json::to_vec_pretty(manifest)?,
    )
}

async fn capture(
    config: &Config,
    engine: &NativeEngine,
    admitted: &admission::Admission,
    stage: &str,
    args: &[String],
) -> Result<Vec<u8>> {
    let mut command = crate::provider::command(config, &admitted.output)?;
    command
        .args(args)
        .env(
            "GHIDRA_INSTALL_DIR",
            crate::provider::node_script_path(&admitted.ghidra)?,
        )
        .env(
            "JAVA_HOME",
            crate::provider::node_script_path(&admitted.java)?,
        )
        .env("REA_ANALYSIS_PROVIDER", "ghidra")
        .env("GHIDRA_HEADLESS_MAXMEM", format!("{}M", engine.heap_mb))
        .env(
            "REA_GHIDRA_STARTUP_TIMEOUT_MS",
            config.deadline_ms.to_string(),
        );
    let stdout = admitted.output.join(format!("{stage}.stdout"));
    let stderr = admitted.output.join(format!("{stage}.stderr"));
    let result = ghost_process::output_to_files(
        &mut command,
        Duration::from_millis(config.deadline_ms),
        ghost_process::OutputLimits {
            stdout_bytes: config.stdout_bytes,
            stderr_bytes: config.stderr_bytes,
        },
        &stdout,
        &stderr,
    )
    .await
    .context(format!(
        "{stage}: incomplete capture; retained partial streams are not acceptance"
    ))?;
    let stdout_hash = crate::workflows::file_hash(&stdout, config.stdout_bytes as u64)?;
    let stderr_hash = crate::workflows::file_hash(&stderr, config.stderr_bytes as u64)?;
    atomic_write(
        &admitted.output,
        &format!("{stage}.json"),
        &serde_json::to_vec_pretty(&json!({
            "exit_code":result.status.code(), "stdout_bytes":result.stdout_bytes,
            "stderr_bytes":result.stderr_bytes, "stdout_sha256":stdout_hash,
            "stderr_sha256":stderr_hash, "capture":"file-streamed"
        }))?,
    )?;
    ensure!(
        result.status.success(),
        "{stage}: native provider failed; see retained diagnostics"
    );
    let mut bytes = Vec::new();
    fs::File::open(stdout)?
        .take(config.stdout_bytes as u64 + 1)
        .read_to_end(&mut bytes)?;
    ensure!(
        bytes.len() <= config.stdout_bytes,
        "native output grew beyond bound"
    );
    ensure!(
        crate::evidence::sha256(&bytes) == stdout_hash,
        "native output changed before validation"
    );
    Ok(bytes)
}
