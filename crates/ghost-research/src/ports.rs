use crate::evidence::ArtifactRef;

pub trait ArtifactStore {
    fn put(&self, bytes: &[u8]) -> std::io::Result<ArtifactRef>;
    fn read(&self, reference: &ArtifactRef) -> std::io::Result<Vec<u8>>;
}
