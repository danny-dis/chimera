//! Pinned Ghidra byte-read result schema; honest incomplete reads stay incomplete.
use super::{text, xref_coordinate};
use anyhow::{ensure, Context, Result};
use serde_json::Value;

pub(super) fn read_bytes(value: &Value) -> Result<()> {
    const KEYS: &[&str] = &[
        "address",
        "requested_bytes",
        "returned_bytes",
        "bytes_hex",
        "complete",
    ];
    let fields = value.as_object().context("invalid native byte result")?;
    ensure!(
        fields.len() == KEYS.len() && KEYS.iter().all(|key| fields.contains_key(*key)),
        "invalid native byte result fields"
    );
    ensure!(
        xref_coordinate(text(value, "address")?),
        "invalid native byte coordinate"
    );
    let requested = value["requested_bytes"]
        .as_u64()
        .context("invalid requested byte count")?;
    let returned = value["returned_bytes"]
        .as_u64()
        .context("invalid returned byte count")?;
    let encoded = text(value, "bytes_hex")?;
    ensure!(
        (1..=65536).contains(&requested) && returned <= requested,
        "native byte counts exceed request bounds"
    );
    ensure!(
        encoded.len() as u64 == returned * 2
            && encoded
                .bytes()
                .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte))
            && value["complete"].as_bool() == Some(returned == requested),
        "native byte payload, counts and completeness disagree"
    );
    Ok(())
}
