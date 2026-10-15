mod paths;
mod types;
mod validation;

pub use types::*;

use std::io;
use std::path::{Path, PathBuf};

use crate::contracts::Digest;
use ghost_storage::{read_record, stage_record, RecordKey, StableLock};

pub type Result<T> = io::Result<T>;

fn invalid(message: impl Into<String>) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, message.into())
}

#[derive(Debug)]
pub struct Registry {
    directory: PathBuf,
    max_bytes: usize,
    read_only: bool,
}

impl Registry {
    pub fn open(root: impl AsRef<Path>, max_bytes: usize) -> Result<Self> {
        Self::open_mode(root.as_ref(), max_bytes, false)
    }

    pub fn open_read_only(root: impl AsRef<Path>, max_bytes: usize) -> Result<Self> {
        Self::open_mode(root.as_ref(), max_bytes, true)
    }

    fn open_mode(root: &Path, max_bytes: usize, read_only: bool) -> Result<Self> {
        if max_bytes == 0 {
            return Err(invalid("registry byte limit must be positive"));
        }
        paths::directory(root)?;
        let registry = Self {
            directory: std::path::absolute(root)?.join("confirmation-registry"),
            max_bytes,
            read_only,
        };
        registry.check_paths()?;
        if !read_only {
            std::fs::create_dir_all(&registry.directory)?;
            registry.check_paths()?;
        }
        registry.status()?;
        Ok(registry)
    }

    fn check_paths(&self) -> Result<()> {
        paths::directory(&self.directory)?;
        paths::record(&self.directory.join("registry.json"))?;
        paths::record(&self.directory.join(".registry.lock"))
    }

    pub fn status(&self) -> Result<RegistryStatus> {
        self.check_paths()?;
        let bytes = match read_record(
            &self.directory,
            &RecordKey::parse("registry")?,
            self.max_bytes,
        ) {
            Ok(bytes) => bytes,
            Err(error) if error.kind() == io::ErrorKind::NotFound => {
                return Ok(RegistryStatus::default());
            }
            Err(error) => return Err(error),
        };
        let status: RegistryStatus = crate::parse_strict(&bytes, self.max_bytes)
            .map_err(|_| invalid("invalid registry JSON"))?;
        status.validate()?;
        Ok(status)
    }

    fn update<T>(&self, change: impl FnOnce(&mut RegistryStatus) -> Result<T>) -> Result<T> {
        if self.read_only {
            return Err(io::Error::new(
                io::ErrorKind::PermissionDenied,
                "read-only registry",
            ));
        }
        self.check_paths()?;
        let _lock = StableLock::try_acquire(&self.directory.join(".registry.lock"))?;
        let mut status = self.status()?;
        let result = change(&mut status)?;
        status.validate()?;
        let bytes = serde_json::to_vec(&status).map_err(|_| invalid("cannot encode registry"))?;
        self.check_paths()?;
        let staged = stage_record(
            &self.directory,
            &RecordKey::parse("registry")?,
            &bytes,
            self.max_bytes,
        )?;
        self.check_paths()?;
        staged.publish()?;
        Ok(result)
    }

    pub fn reserve(&self, manifest: AdmissionManifest, session: FrozenSession) -> Result<()> {
        let manifest_digest = manifest.digest()?;
        let session_digest = session.digest()?;
        let attempts = vec![AttemptState::Pending; session.schedule.len()];
        let entry = RegistryEntry {
            manifest,
            manifest_digest,
            session: Some(session),
            session_digest: Some(session_digest),
            consumed: true,
            exposed: false,
            human_exposed: false,
            phase: None,
            attempts,
        };
        entry.validate()?;
        self.update(move |status| {
            status.entries.push(entry);
            Ok(())
        })
    }

    pub fn begin_access(
        &self,
        campaign_id: &str,
        session_digest: &Digest,
        attempt_id: &str,
        candidate_digest: &Digest,
        phase: AccessPhase,
    ) -> Result<AccessGrant> {
        self.update(|status| {
            let entry = Self::entry(status, campaign_id, session_digest)?;
            let session = entry
                .session
                .as_ref()
                .ok_or_else(|| invalid("missing session"))?;
            let index = entry
                .attempts
                .iter()
                .position(|state| *state != AttemptState::Succeeded)
                .ok_or_else(|| invalid("confirmation schedule exhausted"))?;
            let scheduled = &session.schedule[index];
            if entry.attempts[index] != AttemptState::Pending
                || scheduled.attempt_id != attempt_id
                || scheduled.phase != phase
                || session.candidate(scheduled.role) != candidate_digest
            {
                return Err(invalid("access does not match next frozen attempt"));
            }
            let grant = AccessGrant {
                campaign_id: session.campaign_id.clone(),
                session_digest: session_digest.clone(),
                manifest_digest: entry.manifest_digest.clone(),
                benchmark_digest: entry.manifest.benchmark_digest.clone(),
                bundle_digest: entry.manifest.bundle_digest.clone(),
                split_digest: entry.manifest.confirmation.split_digest.clone(),
                candidate_digest: candidate_digest.clone(),
                phase,
                scientific_evidence_eligible: entry.manifest.scientific_evidence_eligible(),
            };
            entry.attempts[index] = AttemptState::Started;
            entry.exposed = true;
            entry.phase = Some(phase);
            Ok(grant)
        })
    }

    pub fn finish_access(
        &self,
        campaign_id: &str,
        session_digest: &Digest,
        attempt_id: &str,
        success: bool,
    ) -> Result<()> {
        self.update(|status| {
            let entry = Self::entry(status, campaign_id, session_digest)?;
            let session = entry
                .session
                .as_ref()
                .ok_or_else(|| invalid("missing session"))?;
            let index = session
                .schedule
                .iter()
                .position(|attempt| attempt.attempt_id == attempt_id)
                .ok_or_else(|| invalid("unknown frozen attempt"))?;
            if entry.attempts[index] != AttemptState::Started {
                return Err(invalid("only a started attempt can finish"));
            }
            entry.attempts[index] = if success {
                AttemptState::Succeeded
            } else {
                AttemptState::Failed
            };
            Ok(())
        })
    }

    pub fn record_human_exposure(&self, manifest: AdmissionManifest) -> Result<()> {
        let manifest_digest = manifest.digest()?;
        let entry = RegistryEntry {
            manifest,
            manifest_digest,
            session: None,
            session_digest: None,
            consumed: true,
            exposed: true,
            human_exposed: true,
            phase: None,
            attempts: Vec::new(),
        };
        entry.validate()?;
        self.update(move |status| {
            status.entries.push(entry);
            Ok(())
        })
    }

    fn entry<'a>(
        status: &'a mut RegistryStatus,
        campaign_id: &str,
        session_digest: &Digest,
    ) -> Result<&'a mut RegistryEntry> {
        let entry = status
            .entries
            .iter_mut()
            .find(|entry| {
                entry
                    .session
                    .as_ref()
                    .is_some_and(|session| session.campaign_id == campaign_id)
            })
            .ok_or_else(|| invalid("unknown confirmation campaign"))?;
        if entry.session_digest.as_ref() != Some(session_digest) {
            return Err(invalid("frozen session digest mismatch"));
        }
        Ok(entry)
    }
}
