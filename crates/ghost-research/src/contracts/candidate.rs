use super::{
    validation::{id, require},
    Digest,
};
use crate::error::Result;

validated_struct!(CandidateConfig {
    pub case_sensitive: bool,
    pub path_weight: u32,
    pub body_weight: u32,
    pub min_match_score: u32,
    pub chunk_bytes: u32,
    pub overlap_bytes: u32,
});

impl CandidateConfig {
    pub fn validate(&self) -> Result<()> {
        require(
            self.path_weight <= 16 && self.body_weight <= 16,
            "candidate weights must be in 0..=16",
        )?;
        require(
            self.path_weight != 0 || self.body_weight != 0,
            "at least one candidate weight must be nonzero",
        )?;
        require(
            self.min_match_score <= 1_000_000,
            "min_match_score must be in 0..=1000000",
        )?;
        require(
            (16..=65_536).contains(&self.chunk_bytes),
            "chunk_bytes must be in 16..=65536",
        )?;
        require(
            self.overlap_bytes < self.chunk_bytes,
            "overlap_bytes must be smaller than chunk_bytes",
        )
    }
}

validated_struct!(CandidateSearchSpace {
    pub candidates: Vec<CandidateConfig>,
});

impl CandidateSearchSpace {
    pub fn validate(&self) -> Result<()> {
        require(
            !self.candidates.is_empty(),
            "candidate search space must not be empty",
        )?;
        let mut seen = std::collections::HashSet::new();
        for candidate in &self.candidates {
            candidate.validate()?;
            let key = (
                candidate.case_sensitive,
                candidate.path_weight,
                candidate.body_weight,
                candidate.min_match_score,
                candidate.chunk_bytes,
                candidate.overlap_bytes,
            );
            require(
                seen.insert(key),
                "duplicate configuration in candidate search space",
            )?;
        }
        Ok(())
    }
}

validated_struct!(CandidateArtifact {
    pub candidate_id: String,
    pub config: CandidateConfig,
    pub artifact_digest: Digest,
});

impl CandidateArtifact {
    pub fn validate(&self) -> Result<()> {
        id(&self.candidate_id)?;
        self.config.validate()
    }
}
