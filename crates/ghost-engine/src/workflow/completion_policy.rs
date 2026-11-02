use ghost_core::error::{Error, Result};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::{
    fs::{self, File},
    io::Read,
    path::{Path, PathBuf},
};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct InputPin {
    pub path: PathBuf,
    pub sha256: String,
}

/// Declared trusted Python inputs, not interpreter authenticity or a full host closure.
/// Execution must use the pinned program with `-I -B`, the pinned script, then args.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PublicationPolicy {
    pub program: InputPin,
    pub script: InputPin,
    pub args: Vec<String>,
    pub inputs: Vec<InputPin>,
    pub target: String,
    pub ref_name: String,
    pub timeout_secs: u64,
}

impl PublicationPolicy {
    /// All pins must be absolute; base is reserved for the plan-admission interface.
    pub fn freeze(&mut self, _base: &Path) -> Result<()> {
        self.validate()?;
        self.program.freeze()?;
        self.script.freeze()?;
        for pin in &mut self.inputs {
            pin.freeze()?;
        }
        Ok(())
    }

    pub fn ensure_unchanged(&self) -> Result<()> {
        self.validate()?;
        for pin in self.pins() {
            pin.ensure_unchanged()?;
        }
        Ok(())
    }

    /// Call against every candidate repository before publication execution.
    pub fn ensure_disjoint(&self, repo: &Path) -> Result<()> {
        self.validate()?;
        let repo = repo.canonicalize()?;
        for pin in self.pins() {
            pin.validate()?;
            unlinked(&pin.path)?;
            let path = pin.path.canonicalize()?;
            #[cfg(windows)]
            let contained = PathBuf::from(path.to_string_lossy().to_lowercase())
                .starts_with(PathBuf::from(repo.to_string_lossy().to_lowercase()));
            #[cfg(not(windows))]
            let contained = path.starts_with(&repo);
            if contained {
                return Err(Error::Validation(format!(
                    "publication input is candidate-owned: {}",
                    pin.path.display()
                )));
            }
        }
        Ok(())
    }

    fn pins(&self) -> impl Iterator<Item = &InputPin> {
        [&self.program, &self.script]
            .into_iter()
            .chain(&self.inputs)
    }

    fn validate(&self) -> Result<()> {
        let repo = self.target.strip_prefix("zoey-bots/").unwrap_or("");
        if repo.is_empty()
            || repo.len() > 100
            || matches!(repo, "." | "..")
            || !repo
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b))
        {
            return Err(Error::Validation(
                "publication target must be zoey-bots/<safe repository name>".into(),
            ));
        }
        let branch = self.ref_name.strip_prefix("refs/heads/").unwrap_or("");
        if branch.is_empty()
            || self.ref_name.len() > 255
            || branch.contains("..")
            || !branch
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"._-/".contains(&b))
            || branch.split('/').any(|part| {
                part.is_empty()
                    || part.starts_with('.')
                    || part.ends_with('.')
                    || part.ends_with(".lock")
            })
        {
            return Err(Error::Validation(
                "publication ref must be refs/heads/<safe branch name>".into(),
            ));
        }
        if !(1..=3600).contains(&self.timeout_secs)
            || self.args.len() > 128
            || self.inputs.len() > 128
            || self.args.iter().any(|arg| arg.contains('\0'))
            || self
                .args
                .iter()
                .map(|arg| arg.chars().count())
                .sum::<usize>()
                > 32768
        {
            return Err(Error::Validation(
                "publication requires timeout 1..=3600, at most 128 args/inputs and 32768 argument characters without NUL".into(),
            ));
        }
        Ok(())
    }
}

impl InputPin {
    fn freeze(&mut self) -> Result<()> {
        self.validate()?;
        unlinked(&self.path)?;
        self.path = self.path.canonicalize()?;
        self.ensure_unchanged()
    }

    fn validate(&self) -> Result<()> {
        if !self.path.is_absolute()
            || self.sha256.len() != 64
            || !self
                .sha256
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
        {
            return Err(Error::Validation(
                "publication pins require absolute paths and exact lowercase SHA-256".into(),
            ));
        }
        Ok(())
    }

    fn ensure_unchanged(&self) -> Result<()> {
        self.validate()?;
        unlinked(&self.path)?;
        let mut file = File::open(&self.path)?;
        if !file.metadata()?.is_file() {
            return Err(Error::Validation(
                "publication input must be a regular file".into(),
            ));
        }
        let mut hash = Sha256::new();
        let mut buffer = [0; 65536];
        loop {
            let count = file.read(&mut buffer)?;
            if count == 0 {
                break;
            }
            hash.update(&buffer[..count]);
        }
        if format!("{:x}", hash.finalize()) != self.sha256 {
            return Err(Error::Validation(format!(
                "frozen publication input changed: {}",
                self.path.display()
            )));
        }
        Ok(())
    }
}

fn unlinked(path: &Path) -> Result<()> {
    for ancestor in path.ancestors() {
        let metadata = fs::symlink_metadata(ancestor)?;
        #[cfg(windows)]
        let reparse = {
            use std::os::windows::fs::MetadataExt;
            metadata.file_attributes() & 0x400 != 0
        };
        #[cfg(not(windows))]
        let reparse = false;
        if metadata.file_type().is_symlink() || reparse {
            return Err(Error::Validation(
                "publication input paths must not contain links or reparse points".into(),
            ));
        }
        if ancestor == path && !metadata.is_file() {
            return Err(Error::Validation(
                "publication input must be a regular file".into(),
            ));
        }
    }
    Ok(())
}
