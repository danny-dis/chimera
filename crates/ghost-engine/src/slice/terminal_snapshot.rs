use crate::slice::shell;
use ghost_core::error::{Error, Result};
use std::io::Write;
use std::path::{Path, PathBuf};

fn write(path: &Path, bytes: &[u8]) -> Result<()> {
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create(true)
        .truncate(true)
        .open(path)?;
    file.write_all(bytes)?;
    file.sync_all()?;
    Ok(())
}

fn metadata(log: &Path, value: serde_json::Value) -> Result<()> {
    write(
        &log.with_extension("terminal.json"),
        &serde_json::to_vec_pretty(&value)?,
    )
}

fn native(path: &Path) -> Result<PathBuf> {
    let canonical = path.canonicalize()?;
    let text = canonical.to_string_lossy();
    Ok(PathBuf::from(text.strip_prefix(r"\\?\").unwrap_or(&text)))
}

async fn git(worktree: &Path, index: &str, args: &[&str]) -> Result<Vec<u8>> {
    let result = shell::git_env(
        worktree,
        args,
        &[("GIT_INDEX_FILE", index), ("GIT_TERMINAL_PROMPT", "0")],
    )
    .await?;
    if !result.status.success() {
        return Err(Error::Execution(format!(
            "terminal capture failed: {}",
            String::from_utf8_lossy(&result.stderr).trim()
        )));
    }
    Ok(result.stdout)
}

pub(crate) fn worktree(log: &Path) -> Result<PathBuf> {
    for line in std::fs::read_to_string(log)?.lines() {
        let event: serde_json::Value = serde_json::from_str(line)?;
        if event["kind"] == "worktree_created" {
            if let Some(path) = event["path"].as_str() {
                return Ok(PathBuf::from(path));
            }
        }
    }
    Err(Error::Execution(
        "no retained candidate worktree exists".into(),
    ))
}

pub(crate) async fn capture(log: &Path, base: &str) -> Result<usize> {
    let worktree = worktree(log)?;
    let parent = native(
        log.parent()
            .ok_or_else(|| Error::Execution("run log has no parent".into()))?,
    )?;
    let name = log
        .with_extension("terminal.index")
        .file_name()
        .ok_or_else(|| Error::Execution("run log has no filename".into()))?
        .to_owned();
    let index = parent.join(name).to_string_lossy().into_owned();
    git(&worktree, &index, &["read-tree", base]).await?;
    git(&worktree, &index, &["add", "-A"]).await?;
    let patch = git(&worktree, &index, &["diff", "--cached", "--binary", base]).await?;
    let stats = git(&worktree, &index, &["diff", "--cached", "--numstat", base]).await?;
    let count = String::from_utf8_lossy(&stats).lines().count();
    write(&log.with_extension("patch"), &patch)?;
    metadata(
        log,
        serde_json::json!({"status":"captured", "base_head":base, "worktree":worktree, "files_changed":count}),
    )?;
    Ok(count)
}

pub(crate) fn failed(log: &Path, base: &str, error: &str) -> Result<()> {
    let patch = log.with_extension("patch");
    let quarantine_error = if patch.exists() {
        let mut suffix = 0;
        loop {
            let archived = log.with_extension(format!("previous-{suffix}.patch"));
            if !archived.exists() {
                break std::fs::rename(&patch, archived)
                    .err()
                    .map(|error| error.to_string());
            }
            suffix += 1;
        }
    } else {
        None
    };
    let publication = metadata(
        log,
        serde_json::json!({"status":"capture_failed", "base_head":base,
        "worktree":worktree(log).ok(), "capture_error":error,
        "quarantine_error":quarantine_error.as_deref()}),
    );
    match (quarantine_error, publication) {
        (Some(quarantine), Err(publication)) => Err(Error::Execution(format!(
            "patch quarantine failed: {quarantine}; status publication failed: {publication}"
        ))),
        (Some(quarantine), Ok(())) => Err(Error::Execution(format!(
            "patch quarantine failed: {quarantine}"
        ))),
        (None, publication) => publication,
    }
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;
    use std::os::windows::fs::OpenOptionsExt;

    #[test]
    fn quarantine_publication_failure_is_recorded() {
        let dir = tempfile::tempdir().unwrap();
        let log = dir.path().join("fixture.jsonl");
        std::fs::write(&log, "").unwrap();
        let patch = log.with_extension("patch");
        std::fs::write(&patch, "obsolete patch").unwrap();
        let _held = std::fs::OpenOptions::new()
            .read(true)
            .share_mode(1)
            .open(&patch)
            .unwrap();
        assert!(failed(&log, "fixture-base", "original capture failure").is_err());
        let metadata: serde_json::Value = serde_json::from_slice(
            &std::fs::read(log.with_extension("terminal.json"))
                .expect("quarantine failure omitted status metadata"),
        )
        .unwrap();
        assert_eq!(metadata["status"], "capture_failed");
        assert_eq!(metadata["capture_error"], "original capture failure");
        assert!(metadata["quarantine_error"]
            .as_str()
            .is_some_and(|error| !error.is_empty()));
        assert_eq!(std::fs::read_to_string(patch).unwrap(), "obsolete patch");
    }
}
