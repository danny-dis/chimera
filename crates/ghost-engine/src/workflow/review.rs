use super::{candidate, NodeState, Plan, WorkflowState};
#[path = "review_evidence.rs"]
mod evidence;
use crate::slice::shell;
use ghost_core::error::{Error, Result};
use serde::Serialize;
use std::{
    collections::BTreeMap,
    fs::File,
    io::Read,
    path::{Path, PathBuf},
};

#[derive(Debug, Serialize)]
pub struct ReviewPacket {
    pub schema_version: u32,
    pub kind: &'static str,
    pub human_review_required: bool,
    pub verification_rerun: bool,
    pub origin_repo: PathBuf,
    pub base_commit: String,
    pub base_tree: String,
    pub candidate_repo: PathBuf,
    pub candidate_commit: String,
    pub candidate_tree: String,
    pub changed_paths: Vec<String>,
    pub patch_bytes: Vec<u8>,
    pub node_evidence: BTreeMap<String, NodeState>,
    pub final_evidence: NodeState,
}

/// Inspect recorded trusted-local acceptance; never execute work or approve integration.
pub async fn review(plan: &Plan, repo: &Path, state_dir: &Path) -> Result<ReviewPacket> {
    plan.ensure_unchanged()?;
    let repo = repo.canonicalize()?;
    let root = state_dir.canonicalize()?;
    if root.starts_with(&repo) {
        return Err(Error::Validation(
            "review state must be outside the origin repository".into(),
        ));
    }
    let common = candidate::common(&repo).await?;
    let _owner = lock_existing(&common.join("ghost-workflow.lock"))?;
    let _state_owner = lock_existing(&root.join("owner.lock"))?;
    reject_pending(&common)?;
    let state_path = root.join("state.json");
    let bytes = state_bytes(&state_path)?;
    let state: WorkflowState = serde_json::from_slice(&bytes)?;
    validate_state(plan, &repo, &root, &state)?;
    if candidate::common(&state.current_repo).await? != common {
        return Err(Error::Validation(
            "candidate belongs to another Git repository".into(),
        ));
    }
    evidence::validate(plan, &state).await?;
    candidate::validate_checkpoints(&state).await?;
    let base_tree = tree(&state.current_repo, &state.base_commit).await?;
    let candidate_tree = tree(&state.current_repo, &state.current_commit).await?;
    let ancestor = git(
        &state.current_repo,
        &[
            "merge-base",
            "--is-ancestor",
            &state.base_commit,
            &state.current_commit,
        ],
    )
    .await?;
    if !ancestor.status.success() {
        return Err(Error::Validation(
            "candidate does not descend from the recorded base".into(),
        ));
    }
    let changes = checked_git(
        &state.current_repo,
        &[
            "diff",
            "--no-ext-diff",
            "--no-textconv",
            "--no-renames",
            "--name-only",
            "--ignore-submodules=none",
            "-z",
            &state.base_commit,
            &state.current_commit,
            "--",
        ],
    )
    .await?;
    let changed_paths = changes
        .split(|b| *b == 0)
        .filter(|b| !b.is_empty())
        .map(|path| {
            String::from_utf8(path.to_vec())
                .map_err(|_| Error::Validation("non-UTF8 changed path is not supported".into()))
        })
        .collect::<Result<Vec<_>>>()?;
    let patch_bytes = checked_git(
        &state.current_repo,
        &[
            "-c",
            "diff.noprefix=false",
            "diff",
            "--no-ext-diff",
            "--no-textconv",
            "--no-color",
            "--no-renames",
            "--binary",
            "--full-index",
            "--ignore-submodules=none",
            "--submodule=short",
            "--src-prefix=a/",
            "--dst-prefix=b/",
            &state.base_commit,
            &state.current_commit,
            "--",
        ],
    )
    .await?;
    plan.ensure_unchanged()?;
    evidence::validate(plan, &state).await?;
    candidate::validate_checkpoints(&state).await?;
    reject_pending(&common)?;
    if state_bytes(&state_path)? != bytes {
        return Err(Error::Validation(
            "workflow state changed during review".into(),
        ));
    }
    Ok(ReviewPacket {
        schema_version: 1,
        kind: "trusted-local-recorded-acceptance-review",
        human_review_required: true,
        verification_rerun: false,
        origin_repo: state.origin_repo,
        base_commit: state.base_commit,
        base_tree,
        candidate_repo: state.current_repo,
        candidate_commit: state.current_commit,
        candidate_tree,
        changed_paths,
        patch_bytes,
        node_evidence: state.nodes,
        final_evidence: state.final_state,
    })
}

fn lock_existing(path: &Path) -> Result<File> {
    let file = File::options().read(true).write(true).open(path)?;
    file.try_lock()
        .map_err(|e| Error::Execution(format!("workflow review authority is held: {e}")))?;
    Ok(file)
}

fn reject_pending(common: &Path) -> Result<()> {
    match std::fs::symlink_metadata(common.join("ghost-workflow-pending.json")) {
        Ok(_) => Err(Error::Execution(
            "unresolved workflow effects block review".into(),
        )),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(e.into()),
    }
}

fn state_bytes(path: &Path) -> Result<Vec<u8>> {
    let mut bytes = Vec::new();
    File::open(path)?
        .take(64 * 1024 * 1024 + 1)
        .read_to_end(&mut bytes)?;
    if bytes.len() > 64 * 1024 * 1024 {
        return Err(Error::Validation("workflow state exceeds 64 MiB".into()));
    }
    Ok(bytes)
}

fn validate_state(plan: &Plan, repo: &Path, root: &Path, state: &WorkflowState) -> Result<()> {
    let mut contract = serde_json::to_value(plan)?;
    if !state.contract["execution"].is_null() {
        contract["execution"] = serde_json::json!({"max_workers": 2, "integration_checks": 1});
    }
    let accepted_final = matches!(&state.final_state, NodeState::Accepted { run_log, .. } if run_log == &root.join("final.stdout"));
    if state.schema_version != 1
        || state.contract != contract
        || state.origin_repo != repo
        || !state.accepted
        || state.aborted.is_some()
        || !accepted_final
        || state.nodes.len() != plan.nodes.len()
        || plan
            .nodes
            .iter()
            .any(|n| !matches!(state.nodes.get(&n.id), Some(NodeState::Accepted { .. })))
    {
        return Err(Error::Validation(
            "review requires a complete accepted workflow matching the approved plan and origin"
                .into(),
        ));
    }
    for id in [&state.base_commit, &state.current_commit] {
        if !matches!(id.len(), 40 | 64)
            || !id
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        {
            return Err(Error::Validation(
                "review requires exact lowercase Git object IDs".into(),
            ));
        }
    }
    Ok(())
}

async fn git(repo: &Path, args: &[&str]) -> Result<std::process::Output> {
    shell::git_env(
        repo,
        args,
        &[
            ("GIT_OPTIONAL_LOCKS", "0"),
            ("GIT_NO_REPLACE_OBJECTS", "1"),
            ("GIT_NO_LAZY_FETCH", "1"),
        ],
    )
    .await
}

async fn checked_git(repo: &Path, args: &[&str]) -> Result<Vec<u8>> {
    let out = git(repo, args).await?;
    if !out.status.success() {
        return Err(Error::Repository(format!(
            "review Git command failed: {}",
            String::from_utf8_lossy(&out.stderr)
        )));
    }
    Ok(out.stdout)
}

async fn tree(repo: &Path, commit: &str) -> Result<String> {
    let expression = format!("{commit}^{{tree}}");
    let bytes = checked_git(
        repo,
        &["rev-parse", "--verify", "--end-of-options", &expression],
    )
    .await?;
    Ok(String::from_utf8(bytes)
        .map_err(|_| Error::Validation("invalid Git tree identity".into()))?
        .trim()
        .into())
}
