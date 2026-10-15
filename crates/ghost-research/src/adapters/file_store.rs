use std::io;
use std::path::{Path, PathBuf};

use ghost_storage::{read_record, stage_record, RecordKey, StableLock};
use thiserror::Error;

use super::artifact_store::FileArtifactStore;
use super::paths::validate_path;
use crate::contracts::StudyPlan;
use crate::ports::ArtifactStore;
use crate::state::{StudyEvent, StudySnapshot, StudyStatus};
use crate::{parse_strict, ResearchError};

#[derive(Debug, Error)]
pub enum StoreError {
    #[error("study storage: {0}")]
    Io(#[from] io::Error),
    #[error(transparent)]
    Contract(#[from] ResearchError),
    #[error("study already exists")]
    AlreadyExists,
    #[error("stale study revision: expected {expected}, actual {actual}")]
    Conflict { expected: u64, actual: u64 },
    #[error("campaign ownership does not match this store")]
    OwnershipMismatch,
    #[error("snapshot identity does not match its record key")]
    IdentityMismatch,
    #[error("terminal study cannot acquire execution ownership")]
    Terminal,
}

type Result<T> = std::result::Result<T, StoreError>;

#[derive(Debug)]
pub struct CampaignGuard {
    root: PathBuf,
    key: RecordKey,
    _lock: StableLock,
}

#[derive(Debug)]
pub struct FileStudyStore {
    root: PathBuf,
    max_bytes: usize,
}

impl FileStudyStore {
    pub fn open(root: impl AsRef<Path>, max_bytes: usize) -> Result<Self> {
        if max_bytes == 0 {
            return Err(io::Error::new(io::ErrorKind::InvalidInput, "zero snapshot limit").into());
        }
        let root = std::path::absolute(root.as_ref())?;
        validate_path(&root)?;
        std::fs::create_dir_all(&root)?;
        validate_path(&root)?;
        let root = root.canonicalize()?;
        if !root.is_dir() {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "store root is not a directory",
            )
            .into());
        }
        Ok(Self { root, max_bytes })
    }

    pub fn create(&self, plan: StudyPlan) -> Result<StudySnapshot> {
        let key = RecordKey::parse(&plan.study_id)?;
        let snapshot = StudySnapshot::new(plan)?;
        let _lock = self.record_lock(&key)?;
        match std::fs::symlink_metadata(self.root.join(format!("{}.json", key.as_str()))) {
            Ok(_) => return Err(StoreError::AlreadyExists),
            Err(error) if error.kind() == io::ErrorKind::NotFound => (),
            Err(error) => return Err(error.into()),
        }
        self.publish(&key, &snapshot)?;
        Ok(snapshot)
    }

    pub fn load(&self, study_id: &str) -> Result<StudySnapshot> {
        let key = RecordKey::parse(study_id)?;
        let _lock = self.record_lock(&key)?;
        self.read(&key)
    }

    pub fn try_own(&self, study_id: &str) -> Result<CampaignGuard> {
        let key = RecordKey::parse(study_id)?;
        validate_path(&self.root)?;
        let lock = StableLock::try_acquire(&self.root.join(".campaign.lock"))?;
        let snapshot = self.load(study_id)?;
        if matches!(
            snapshot.status(),
            StudyStatus::Cancelled | StudyStatus::Deferred | StudyStatus::Completed
        ) {
            return Err(StoreError::Terminal);
        }
        Ok(CampaignGuard {
            root: self.root.clone(),
            key,
            _lock: lock,
        })
    }

    pub fn apply(
        &self,
        owner: &CampaignGuard,
        expected: u64,
        event: StudyEvent,
    ) -> Result<StudySnapshot> {
        if owner.root != self.root {
            return Err(StoreError::OwnershipMismatch);
        }
        self.update(&owner.key, expected, event)
    }

    pub fn cancel(&self, study_id: &str, expected: u64) -> Result<StudySnapshot> {
        self.update(&RecordKey::parse(study_id)?, expected, StudyEvent::Cancel)
    }

    fn update(&self, key: &RecordKey, expected: u64, event: StudyEvent) -> Result<StudySnapshot> {
        let _lock = self.record_lock(key)?;
        let current = self.read(key)?;
        if current.revision() != expected {
            return Err(StoreError::Conflict {
                expected,
                actual: current.revision(),
            });
        }
        let next = current.apply(event)?;
        self.publish(key, &next)?;
        Ok(next)
    }

    fn record_lock(&self, key: &RecordKey) -> Result<StableLock> {
        validate_path(&self.root)?;
        Ok(StableLock::try_acquire(
            &self.root.join(format!(".{}.lock", key.as_str())),
        )?)
    }

    fn read(&self, key: &RecordKey) -> Result<StudySnapshot> {
        let bytes = read_record(&self.root, key, self.max_bytes)?;
        let snapshot: StudySnapshot = parse_strict(&bytes, self.max_bytes)?;
        snapshot.validate()?;
        self.encode_fittable(&snapshot)?;
        if snapshot.plan().study_id != key.as_str() {
            return Err(StoreError::IdentityMismatch);
        }
        self.validate_artifacts(&snapshot)?;
        Ok(snapshot)
    }

    fn publish(&self, key: &RecordKey, snapshot: &StudySnapshot) -> Result<()> {
        snapshot.validate()?;
        let bytes = self.encode_fittable(snapshot)?;
        self.validate_artifacts(snapshot)?;
        let staged = stage_record(&self.root, key, &bytes, self.max_bytes)?;
        staged.publish()?;
        Ok(())
    }

    fn validate_artifacts(&self, snapshot: &StudySnapshot) -> Result<()> {
        let mut store = None;
        for event in snapshot.events() {
            if let StudyEvent::Campaign { event } = event {
                let artifacts = FileArtifactStore::open(
                    self.root.join("artifacts"),
                    usize::try_from(snapshot.plan().budgets.max_output_bytes).map_err(|_| {
                        io::Error::new(io::ErrorKind::InvalidInput, "artifact limit overflow")
                    })?,
                )?;
                for reference in event.artifacts() {
                    artifacts.read(reference)?;
                }
            }
            if let StudyEvent::RecordedWithArtifacts { artifacts, .. } = event {
                if store.is_none() {
                    let limit = usize::try_from(snapshot.plan().budgets.max_output_bytes).map_err(
                        |_| io::Error::new(io::ErrorKind::InvalidInput, "artifact limit overflow"),
                    )?;
                    store = Some(FileArtifactStore::open(self.root.join("artifacts"), limit)?);
                }
                let store = store.as_ref().expect("artifact store initialized");
                for reference in [&artifacts.stdout, &artifacts.stderr]
                    .into_iter()
                    .chain(artifacts.output.iter())
                {
                    store.read(reference)?;
                }
            }
        }
        Ok(())
    }

    fn encode_fittable(&self, snapshot: &StudySnapshot) -> Result<Vec<u8>> {
        let bytes = serde_json::to_vec(snapshot).map_err(ResearchError::from)?;
        let required = if matches!(
            snapshot.status(),
            StudyStatus::Created | StudyStatus::Running
        ) {
            serde_json::to_vec(&snapshot.apply(StudyEvent::Cancel)?)
                .map_err(ResearchError::from)?
                .len()
        } else {
            bytes.len()
        };
        if required > self.max_bytes {
            return Err(io::Error::new(
                io::ErrorKind::InvalidInput,
                "snapshot limit must leave room for cancellation",
            )
            .into());
        }
        Ok(bytes)
    }
}
