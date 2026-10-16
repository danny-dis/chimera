use super::{Node, NodeState, WorkflowState};
use crate::slice::shell;
use ghost_core::{
    acceptance::{AcceptanceContract, CriterionEvidence},
    error::{Error, Result},
};
use std::path::{Path, PathBuf};

pub(super) async fn git(repo: &Path, args: &[&str]) -> Result<String> {
    let out = shell::git(repo, args).await?;
    if !out.status.success() {
        return Err(Error::Repository(format!(
            "workflow git {args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        )));
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim().into())
}

pub(super) async fn common(repo: &Path) -> Result<PathBuf> {
    let prefix = git(repo, &["rev-parse", "--show-prefix"]).await?;
    if !prefix.is_empty() {
        return Err(Error::Validation(
            "workflow requires repository root".into(),
        ));
    }
    Ok(PathBuf::from(
        git(
            repo,
            &["rev-parse", "--path-format=absolute", "--git-common-dir"],
        )
        .await?,
    )
    .canonicalize()?)
}

pub(super) async fn unchanged(repo: &Path, commit: &str) -> Result<()> {
    if git(repo, &["rev-parse", "HEAD"]).await? != commit
        || !git(repo, &["status", "--porcelain", "--untracked-files=all"])
            .await?
            .is_empty()
    {
        return Err(Error::Repository(
            "workflow candidate changed outside accepted checkpoint".into(),
        ));
    }
    Ok(())
}

pub(super) async fn accepted(
    node: &Node,
    attempt: ghost_core::ids::JobId,
    log: &Path,
    base: &str,
) -> Result<NodeState> {
    let events = std::fs::read_to_string(log)?;
    let mut repo = None;
    for line in events.lines() {
        let value: serde_json::Value = serde_json::from_str(line)?;
        if value["kind"] == "worktree_created" {
            repo = value["path"].as_str().map(PathBuf::from);
        }
    }
    let repo =
        repo.ok_or_else(|| Error::Validation("accepted run has no candidate worktree".into()))?;
    let commit = git(&repo, &["rev-parse", "HEAD"]).await?;
    unchanged(&repo, &commit).await?;
    if git(&repo, &["rev-parse", "HEAD^@"]).await? != base {
        return Err(Error::Repository(
            "candidate does not extend canonical parent".into(),
        ));
    }
    let tree = git(&repo, &["rev-parse", "HEAD^{tree}"]).await?;
    let report: serde_json::Value =
        serde_json::from_slice(&std::fs::read(log.with_extension("acceptance.json"))?)?;
    if report["status"] != "passed" || report["evidence"]["candidate_tree"] != tree {
        return Err(Error::Validation(
            "candidate lacks exact-tree criterion acceptance".into(),
        ));
    }
    let changed = shell::git(
        &repo,
        &["diff", "--no-renames", "--name-only", "-z", base, &commit],
    )
    .await?;
    if !changed.status.success() {
        return Err(Error::Repository("candidate ownership diff failed".into()));
    }
    for path in changed.stdout.split(|b| *b == 0).filter(|b| !b.is_empty()) {
        let path = std::str::from_utf8(path)
            .map_err(|_| Error::Validation("non-UTF8 candidate path".into()))?;
        if !node
            .owns
            .iter()
            .any(|owned| owned == path || (owned.ends_with('/') && path.starts_with(owned)))
        {
            return Err(Error::Validation(format!(
                "node {} changed unowned path {path}",
                node.id
            )));
        }
    }
    Ok(NodeState::Accepted {
        attempt,
        commit,
        repo,
        run_log: log.into(),
    })
}

pub(super) async fn validate_checkpoints(state: &WorkflowState) -> Result<()> {
    unchanged(&state.origin_repo, &state.base_commit).await?;
    unchanged(&state.current_repo, &state.current_commit).await?;
    for status in state.nodes.values() {
        if let NodeState::Accepted {
            commit,
            repo,
            run_log,
            ..
        } = status
        {
            unchanged(repo, commit).await?;
            let report: serde_json::Value =
                serde_json::from_slice(&std::fs::read(run_log.with_extension("acceptance.json"))?)?;
            if report["status"] != "passed"
                || report["evidence"]["candidate_tree"]
                    != git(repo, &["rev-parse", "HEAD^{tree}"]).await?
            {
                return Err(Error::Validation(
                    "accepted checkpoint evidence changed".into(),
                ));
            }
            let contract: AcceptanceContract =
                serde_json::from_slice(&std::fs::read(run_log.with_extension("contract.json"))?)?;
            let evidence: CriterionEvidence = serde_json::from_value(report["evidence"].clone())?;
            let tree = git(repo, &["rev-parse", "HEAD^{tree}"]).await?;
            contract
                .validate_evidence(&evidence, &tree)
                .map_err(|e| Error::Validation(e.to_string()))?;
            if evidence
                .results()
                .iter()
                .flat_map(|result| result.evidence_refs())
                .any(|path| !Path::new(path).is_file())
            {
                return Err(Error::Validation(
                    "accepted checkpoint criterion output disappeared".into(),
                ));
            }
        }
    }
    if let NodeState::Accepted {
        repo,
        commit,
        run_log,
        ..
    } = &state.final_state
    {
        if repo != &state.current_repo
            || commit != &state.current_commit
            || !run_log.is_file()
            || !run_log.with_file_name("final.stderr").is_file()
        {
            return Err(Error::Validation(
                "whole-artifact evidence missing or changed".into(),
            ));
        }
    }
    Ok(())
}
