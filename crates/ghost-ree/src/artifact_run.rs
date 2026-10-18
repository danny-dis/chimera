use super::{parse, same_path, summarize_artifact, ArtifactOperation, ArtifactReport};
use crate::evidence::sha256;
use crate::provider::{capture, node_script_path, runtime_supported};
use crate::scope::{atomic_write, inventory, output_path, validate_config};
use crate::{Config, Request};
use anyhow::{ensure, Context, Result};
use serde_json::json;
use std::fs;
use std::io::{Read, Seek, SeekFrom};
use std::path::{Component, Path, PathBuf};
use std::time::Instant;

// Resolve only after rejecting link/reparse ancestry and ambiguous path components.
pub(crate) fn checked_path(path: &Path) -> Result<PathBuf> {
    ensure!(
        path.is_absolute(),
        "explicit absolute artifact paths required"
    );
    let mut prefix = PathBuf::new();
    for component in path.components() {
        ensure!(
            !matches!(component, Component::ParentDir | Component::CurDir),
            "ambiguous artifact path"
        );
        if let Component::Normal(name) = component {
            #[cfg(windows)]
            ensure!(
                !name.to_string_lossy().contains(':'),
                "alternate streams are unsupported"
            );
            #[cfg(not(windows))]
            let _ = name;
        }
        prefix.push(component);
        // A drive/verbatim prefix alone is not an addressable file on Windows.
        // Root markers are syntax, not link-bearing directory entries.
        if !matches!(component, Component::Normal(_)) {
            continue;
        }
        let meta = fs::symlink_metadata(&prefix).with_context(|| {
            format!(
                "cannot inspect artifact path component {}",
                prefix.display()
            )
        })?;
        ensure!(
            !meta.file_type().is_symlink(),
            "artifact path has a symlink"
        );
        #[cfg(windows)]
        {
            use std::os::windows::fs::MetadataExt;
            ensure!(
                meta.file_attributes() & 0x400 == 0,
                "artifact path has a reparse point"
            );
        }
    }
    Ok(fs::canonicalize(path)?)
}
fn passive_file(target: &Path) -> Result<()> {
    if !target.is_file() {
        return Ok(());
    }
    ensure!(
        !target
            .extension()
            .is_some_and(|s| s.eq_ignore_ascii_case("dmg")),
        "DMG mounting is not authorized by this passive profile"
    );
    let mut reader = fs::File::open(target)?;
    if reader.metadata()?.len() >= 512 {
        reader.seek(SeekFrom::End(-512))?;
        let mut magic = [0; 4];
        reader.read_exact(&mut magic)?;
        ensure!(
            &magic != b"koly",
            "DMG mounting is not authorized by this passive profile"
        );
    }
    Ok(())
}

/// Static operator inspection with fixed operations, scoped inputs and retained evidence.
/// Trusted-local parsing is not an OS sandbox or behavioral reconstruction.
pub async fn inspect_artifact(
    config: &Config,
    request: &Request,
    operation: ArtifactOperation,
) -> Result<ArtifactReport> {
    ensure!(
        request.trusted_local,
        "explicit trusted-local authorization required"
    );
    validate_config(config)?;
    ensure!(
        operation != ArtifactOperation::PeResources || config.max_input_bytes >= 64,
        "PE resource input budget must be at least 64 bytes"
    );
    let root = checked_path(&request.allowed_root)?;
    let target = checked_path(&request.target)?;
    let node = checked_path(&config.node)?;
    let dispatcher = checked_path(&config.dispatcher)?;
    ensure!(
        root.is_dir() && target.starts_with(&root),
        "artifact must be beneath allowed root"
    );
    ensure!(
        target.is_file() || (operation == ArtifactOperation::Inventory && target.is_dir()),
        "selected artifact operation requires a file"
    );
    ensure!(
        !node.starts_with(&target) && !dispatcher.starts_with(&target),
        "runtime/provider must be outside artifact target"
    );
    passive_file(&target)?;
    let before = inventory(&target, config)?;
    let output_parent = checked_path(request.output.parent().context("output parent missing")?)?;
    let output_name = request
        .output
        .file_name()
        .context("output filename missing")?;
    ensure!(
        Path::new(output_name)
            .components()
            .all(|c| matches!(c, Component::Normal(_))),
        "invalid output name"
    );
    let output = output_path(&output_parent.join(output_name), &target)?;
    fs::create_dir(&output).context("cannot reserve unique artifact output")?;
    let start = Instant::now();
    let mut manifest = json!({"schema":"ghost-ree-artifact-investigation-v1","state":"started","config":config,"operation":operation.operation(),"target":target,"allowed_root":root,"input_inventory":before,"trust_mode":"trusted-local-not-sandboxed","cleanup":"guarded-not-independently-verified","target_execution_authorized":false,"reconstruction_authorized":false});
    atomic_write(
        &output,
        "manifest.json",
        &serde_json::to_vec_pretty(&manifest)?,
    )?;
    let result: Result<ArtifactReport> = async {
        let dispatcher_hash = crate::workflows::file_hash(&dispatcher, 1024 * 1024)?;
        let node_size = fs::metadata(&node)?.len();
        manifest["dispatcher_sha256"] = json!(dispatcher_hash);
        manifest["node_bytes"] = json!(node_size);
        let version = capture(
            config,
            &output,
            "node-version",
            &["-p".into(), "process.versions.node".into()],
        )
        .await?;
        let version = std::str::from_utf8(&version)?.trim();
        ensure!(
            runtime_supported(version),
            "unsupported Node runtime {version}"
        );
        manifest["node_version"] = json!(version);
        let launcher = node_script_path(&dispatcher)?;
        let version = capture(
            config,
            &output,
            "rea-version",
            &[launcher.clone(), "--version".into()],
        )
        .await?;
        ensure!(
            std::str::from_utf8(&version)?.trim() == config.expected_version,
            "REA package version mismatch"
        );
        manifest["rea_version"] = json!(config.expected_version);
        let help = capture(
            config,
            &output,
            "readiness",
            &[
                launcher.clone(),
                operation.command().into(),
                "--help".into(),
            ],
        )
        .await?;
        ensure!(
            std::str::from_utf8(&help)?.contains(operation.command()),
            "configured REA lacks selected artifact command"
        );
        let mut args = vec![
            launcher,
            operation.command().into(),
            node_script_path(&target)?,
        ];
        match operation {
            ArtifactOperation::Inventory => {
                args.extend(["--integrity-policy".into(), "fail".into()])
            }
            ArtifactOperation::PeResources => args.extend([
                "--max-file-bytes".into(),
                config.max_input_bytes.to_string(),
                "--max-entries".into(),
                config.max_files.to_string(),
            ]),
            _ => {}
        }
        args.push("--json".into());
        manifest["arguments"] = json!(args);
        let bytes = capture(config, &output, "analysis", &args).await?;
        let value = parse(&bytes)?;
        if operation == ArtifactOperation::PeResources {
            let params = &value["parameters"];
            ensure!(
                same_path(
                    params["path"].as_str().context("missing resource path")?,
                    &target
                ) && params["max_file_bytes"].as_u64() == Some(config.max_input_bytes)
                    && params["max_entries"].as_u64() == Some(config.max_files as u64),
                "returned resource request differs from admission"
            );
        }
        let expected_hash = if target.is_file() {
            before.first().and_then(|f| f.sha256.as_deref())
        } else {
            None
        };
        let report = summarize_artifact(&bytes, &target, operation, expected_hash)?;
        ensure!(
            before == inventory(&target, config)?,
            "artifact input changed during inspection"
        );
        ensure!(
            dispatcher_hash == crate::workflows::file_hash(&dispatcher, 1024 * 1024)?
                && fs::metadata(&node)?.len() == node_size,
            "runtime/provider identity changed during inspection"
        );
        let persisted = fs::read(output.join("analysis.stdout"))?;
        ensure!(
            persisted == bytes,
            "saved artifact evidence changed before publication"
        );
        let report_bytes = serde_json::to_vec_pretty(&report)?;
        atomic_write(&output, "report.json", &report_bytes)?;
        manifest["input_unchanged"] = json!(true);
        manifest["report_sha256"] = json!(sha256(&report_bytes));
        manifest["analysis_sha256"] = json!(report.raw_sha256);
        manifest["evidence_id"] = json!(report.evidence_id);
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
