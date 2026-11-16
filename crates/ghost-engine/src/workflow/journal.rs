use ghost_core::{
    error::{Error, Result},
    ids::JobId,
};
use serde::{Deserialize, Serialize};
use std::{
    collections::BTreeMap,
    fs::{File, OpenOptions},
    io::Write,
    path::{Path, PathBuf},
};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
#[serde(tag = "status", rename_all = "snake_case", deny_unknown_fields)]
pub enum NodeState {
    Pending,
    Running {
        attempt: JobId,
    },
    Accepted {
        attempt: JobId,
        commit: String,
        repo: PathBuf,
        run_log: PathBuf,
    },
    Failed {
        attempt: JobId,
        reason: String,
    },
    Unknown {
        attempt: JobId,
        reason: String,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct WorkflowState {
    pub schema_version: u32,
    pub contract: serde_json::Value,
    pub origin_repo: PathBuf,
    pub base_commit: String,
    pub current_repo: PathBuf,
    pub current_commit: String,
    pub nodes: BTreeMap<String, NodeState>,
    pub final_state: NodeState,
    pub accepted: bool,
    pub aborted: Option<String>,
}

pub(super) struct Journal {
    pub root: PathBuf,
    marker: PathBuf,
    _owner: File,
    _state_owner: File,
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct EffectMarker {
    state_dir: PathBuf,
    attempt: JobId,
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    siblings: Vec<JobId>,
}

impl Journal {
    pub fn open(root: &Path, common: &Path) -> Result<Self> {
        std::fs::create_dir_all(root)?;
        let root = root.canonicalize()?;
        let owner = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(common.join("ghost-workflow.lock"))?;
        owner
            .try_lock()
            .map_err(|e| Error::Execution(format!("workflow execution authority is held: {e}")))?;
        let state_owner = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .truncate(false)
            .open(root.join("owner.lock"))?;
        state_owner
            .try_lock()
            .map_err(|e| Error::Execution(format!("workflow state authority is held: {e}")))?;
        let marker = common.join("ghost-workflow-pending.json");
        if marker.exists() {
            let active: EffectMarker = serde_json::from_slice(&std::fs::read(&marker)?)?;
            if active.state_dir != root {
                return Err(Error::Execution(format!(
                    "unresolved workflow effects under {}; reconcile that workflow first",
                    active.state_dir.display()
                )));
            }
        }
        Ok(Self {
            root,
            marker,
            _owner: owner,
            _state_owner: state_owner,
        })
    }

    pub fn load(&self) -> Result<Option<WorkflowState>> {
        match std::fs::read(self.root.join("state.json")) {
            Ok(bytes) => {
                if bytes.len() > 64 * 1024 * 1024 {
                    return Err(Error::Validation("workflow state exceeds 64 MiB".into()));
                }
                Ok(Some(serde_json::from_slice(&bytes)?))
            }
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                if self.marker.exists() {
                    return Err(Error::Execution("unresolved workflow has no state; preserve evidence and reconcile manually".into()));
                }
                Ok(None)
            }
            Err(e) => Err(e.into()),
        }
    }

    pub fn save(&self, state: &WorkflowState) -> Result<()> {
        atomic_write(
            &self.root.join("state.json"),
            &serde_json::to_vec_pretty(state)?,
        )
    }

    pub fn begin_effect(&self, attempt: JobId) -> Result<()> {
        self.begin_effects(&[attempt])
    }

    pub fn begin_effects(&self, attempts: &[JobId]) -> Result<()> {
        let (&attempt, siblings) = attempts
            .split_first()
            .ok_or_else(|| Error::Validation("empty effect wave".into()))?;
        if self.marker.exists() {
            return Err(Error::Execution(
                "cannot replace unresolved workflow effects".into(),
            ));
        }
        atomic_write(
            &self.marker,
            &serde_json::to_vec(&EffectMarker {
                state_dir: self.root.clone(),
                attempt,
                siblings: siblings.to_vec(),
            })?,
        )
    }

    pub fn checkpoint(&self, state: &WorkflowState) -> Result<()> {
        if self.marker.exists() {
            let marker: EffectMarker = serde_json::from_slice(&std::fs::read(&self.marker)?)?;
            let concluded = std::iter::once(&marker.attempt).chain(marker.siblings.iter()).all(|expected| {
                state.nodes.values().chain(std::iter::once(&state.final_state)).any(|status| {
                    matches!(status, NodeState::Accepted { attempt, .. } | NodeState::Failed { attempt, .. } if attempt == expected)
                })
            });
            if marker.state_dir != self.root || (!concluded && state.aborted.is_none()) {
                return Err(Error::Execution("unresolved attempt marker does not match a concluded checkpoint; stale state cannot release authority".into()));
            }
        }
        match std::fs::remove_file(&self.marker) {
            Ok(()) => Ok(()),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
            Err(e) => Err(e.into()),
        }
    }
}

pub(super) fn atomic_write(path: &Path, bytes: &[u8]) -> Result<()> {
    let tmp = path.with_extension(format!("{}.tmp", JobId::new()));
    let mut file = OpenOptions::new().write(true).create_new(true).open(&tmp)?;
    let result = (|| -> std::io::Result<()> {
        file.write_all(bytes)?;
        file.sync_all()?;
        drop(file);
        std::fs::rename(&tmp, path)?;
        if let Ok(dir) = File::open(path.parent().unwrap()) {
            let _ = dir.sync_all();
        }
        Ok(())
    })();
    if result.is_err() {
        let _ = std::fs::remove_file(&tmp);
    }
    result.map_err(Error::from)
}
