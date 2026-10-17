use ghost_core::error::{Error, Result};
use serde::{Deserialize, Serialize};
use std::{io::Write, path::Path};

#[derive(Clone, Copy)]
pub(crate) struct ScopedRepair<'a> {
    pub policy: &'a RepairPolicy,
    pub owns: &'a [String],
}

impl ScopedRepair<'_> {
    pub(crate) fn persist(&self, log: &Path) -> Result<()> {
        save(
            &log.with_extension("repair.json"),
            &serde_json::to_vec_pretty(&serde_json::json!({
                "schema_version": 1, "policy": self.policy, "owns": self.owns,
            }))?,
        )
    }

    pub(crate) async fn archive(
        &self,
        workspace: &Path,
        log: &Path,
        attempt: u32,
        stage: &str,
    ) -> Result<()> {
        let patch = super::shell::git(
            workspace,
            &[
                "diff",
                "--cached",
                "--binary",
                "--full-index",
                "--no-ext-diff",
                "--no-textconv",
            ],
        )
        .await?;
        let tree = super::shell::git(workspace, &["write-tree"]).await?;
        if !patch.status.success() || !tree.status.success() {
            return Err(Error::Repository("repair snapshot capture failed".into()));
        }
        save(
            &log.with_extension(format!("attempt-{attempt}.{stage}.patch")),
            &patch.stdout,
        )?;
        save(
            &log.with_extension(format!("attempt-{attempt}.{stage}.tree")),
            &tree.stdout,
        )
    }

    pub(crate) fn prompt(&self, mut prompt: String) -> String {
        prompt.push_str(&format!(
            "\nApproved file ownership (all attempts): {}. Do not change tests, evaluators or the frozen spec/check plan.\n",
            self.owns.join(", ")
        ));
        prompt
    }

    pub(crate) async fn scope_violation(&self, workspace: &Path) -> Result<Option<String>> {
        let changed = super::shell::git(
            workspace,
            &["diff", "--cached", "--no-renames", "--name-only", "-z"],
        )
        .await?;
        if !changed.status.success() {
            return Err(Error::Repository("repair ownership diff failed".into()));
        }
        for path in changed.stdout.split(|b| *b == 0).filter(|b| !b.is_empty()) {
            let path = std::str::from_utf8(path)
                .map_err(|_| Error::Validation("non-UTF8 candidate path".into()))?;
            if !self
                .owns
                .iter()
                .any(|owned| owned == path || (owned.ends_with('/') && path.starts_with(owned)))
            {
                return Ok(Some(format!("repair attempt changed unowned path {path}")));
            }
        }
        Ok(None)
    }
}

fn save(path: &Path, bytes: &[u8]) -> Result<()> {
    let mut file = std::fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)?;
    file.write_all(bytes)?;
    file.sync_all()?;
    Ok(())
}

pub(crate) fn validate_archive(log: &Path, expected: &serde_json::Value) -> Result<()> {
    let events = std::fs::read_to_string(log)?;
    let first: serde_json::Value = serde_json::from_str(events.lines().next().unwrap_or_default())?;
    if first["kind"] == "integration_requalification" {
        return Ok(());
    }
    let policy = read_json(&log.with_extension("repair.json"))?;
    let report = read_json(&log.with_extension("acceptance.json"))?;
    let count = report["attempt"].as_u64().unwrap_or(0);
    let max_repairs = expected["max_repairs"].as_u64().unwrap_or(u64::MAX);
    if first["kind"] != "run_created"
        || policy["schema_version"] != 1
        || policy["policy"] != *expected
        || max_repairs > 2
        || count == 0
        || count > 1 + max_repairs
        || report["status"] != "passed"
    {
        return Err(Error::Validation(
            "repair policy/acceptance history changed".into(),
        ));
    }
    let tree = report["evidence"]["candidate_tree"]
        .as_str()
        .ok_or_else(|| Error::Validation("repair acceptance has no tree".into()))?;
    validate_attempts(log, count as u32, tree)
}

pub(crate) fn validate_attempts(log: &Path, count: u32, final_tree: &str) -> Result<()> {
    validate_history(log, count, final_tree, true)
}

pub(crate) fn validate_failed_attempts(log: &Path, count: u32, final_tree: &str) -> Result<()> {
    validate_history(log, count, final_tree, false)
}

fn validate_history(log: &Path, count: u32, final_tree: &str, accepted: bool) -> Result<()> {
    if !(1..=3).contains(&count) {
        return Err(Error::Validation("invalid repair attempt count".into()));
    }
    for attempt in 1..=count {
        let report = read_json(&log.with_extension(format!("attempt-{attempt}.acceptance.json")))?;
        let worker =
            std::fs::read_to_string(log.with_extension(format!("attempt-{attempt}.worker.tree")))?;
        let verified = std::fs::read_to_string(
            log.with_extension(format!("attempt-{attempt}.verification.tree")),
        )?;
        if report["attempt"] != attempt
            || report["status"]
                != if accepted && attempt == count {
                    "passed"
                } else {
                    "failed"
                }
            || report["evidence"]["candidate_tree"] != worker.trim()
            || worker.trim() != verified.trim()
            || (attempt == count && worker.trim() != final_tree)
        {
            return Err(Error::Validation(
                "repair attempt tree/report changed".into(),
            ));
        }
        for stage in ["worker", "verification"] {
            if std::fs::read(log.with_extension(format!("attempt-{attempt}.{stage}.patch")))?
                .is_empty()
            {
                return Err(Error::Validation(
                    "repair candidate patch disappeared".into(),
                ));
            }
        }
        std::fs::read(log.with_extension(format!("attempt-{attempt}.regression.txt")))?;
        let checks = report["checks"]
            .as_array()
            .filter(|checks| !checks.is_empty())
            .ok_or_else(|| Error::Validation("repair check evidence disappeared".into()))?;
        for check in checks {
            let path = check["output_ref"]
                .as_str()
                .ok_or_else(|| Error::Validation("repair output reference disappeared".into()))?;
            if !Path::new(path).is_file() {
                return Err(Error::Validation(
                    "repair criterion output disappeared".into(),
                ));
            }
        }
    }
    Ok(())
}

fn read_json(path: &Path) -> Result<serde_json::Value> {
    Ok(serde_json::from_slice(&std::fs::read(path)?)?)
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct RepairPolicy {
    pub max_repairs: u32,
}

impl RepairPolicy {
    pub(crate) fn validate(&self) -> Result<()> {
        if self.max_repairs > 2 {
            return Err(Error::Validation("max_repairs must be 0, 1 or 2".into()));
        }
        Ok(())
    }
}
