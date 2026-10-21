use std::collections::HashSet;

use crate::error::{ResearchError, Result};

pub(super) fn require(condition: bool, message: impl Into<String>) -> Result<()> {
    if condition {
        Ok(())
    } else {
        Err(ResearchError::Validation(message.into()))
    }
}

pub(super) fn version(version: u32) -> Result<()> {
    if version == 1 {
        Ok(())
    } else {
        Err(ResearchError::UnsupportedVersion(version))
    }
}

pub(super) fn id(value: &str) -> Result<()> {
    let bytes = value.as_bytes();
    require(
        !bytes.is_empty()
            && bytes.len() <= 64
            && bytes[0].is_ascii_alphanumeric()
            && bytes
                .iter()
                .all(|b| b.is_ascii_alphanumeric() || *b == b'_' || *b == b'-'),
        "IDs must be 1..=64 safe ASCII characters, starting with an alphanumeric",
    )
}

pub(super) fn text(value: &str, label: &str) -> Result<()> {
    require(
        !value.trim().is_empty(),
        format!("{label} must not be empty"),
    )
}

pub(super) fn ids(values: &[String], label: &str, allow_empty: bool) -> Result<()> {
    require(
        allow_empty || !values.is_empty(),
        format!("{label} must not be empty"),
    )?;
    let mut seen = HashSet::new();
    for value in values {
        id(value)?;
        require(
            seen.insert(value),
            format!("duplicate ID in {label}: {value}"),
        )?;
    }
    Ok(())
}
