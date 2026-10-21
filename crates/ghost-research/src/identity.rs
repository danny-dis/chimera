use crate::contracts::Digest;
use sha2::{Digest as _, Sha256};

pub fn artifact_digest(bytes: &[u8]) -> Digest {
    Digest::parse(format!("sha256:{:x}", Sha256::digest(bytes)))
        .expect("SHA-256 output is canonical")
}
