use serde::{Deserialize, Serialize};

use crate::contracts::Digest;

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ArtifactRef {
    pub digest: Digest,
    pub byte_len: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct TrialArtifacts {
    pub stdout: ArtifactRef,
    pub stderr: ArtifactRef,
    pub output: Option<ArtifactRef>,
}
