//! Inventory shape checks do not prove discovery completeness or semantics.
use super::{array, body::coordinate, count, text};
use anyhow::{ensure, Context, Result};
use serde_json::Value;
use std::collections::BTreeSet;

// Compare encoded space bytes only; never rewrite the provider's literal evidence.
// Call after coordinate() has validated ASCII spelling and each percent escape.
fn space_identity(space: &str) -> Result<Vec<u8>> {
    let mut result = Vec::with_capacity(space.len());
    let mut index = 0;
    while index < space.len() {
        if space.as_bytes()[index] == b'%' {
            result.push(u8::from_str_radix(&space[index + 1..index + 3], 16)?);
            index += 3;
        } else {
            result.push(space.as_bytes()[index]);
            index += 1;
        }
    }
    Ok(result)
}

pub(super) fn procedures(value: &Value) -> Result<()> {
    let mut identities = BTreeSet::new();
    for item in value
        .as_array()
        .context("invalid procedure search result")?
    {
        let address = text(item, "address")?;
        let (space, offset) = coordinate(address)?;
        ensure!(
            !text(item, "value")?.is_empty(),
            "empty discovered procedure name"
        );
        ensure!(
            identities.insert((space_identity(space)?, offset)),
            "duplicate discovered procedure address"
        );
    }
    Ok(())
}

pub(super) fn overview(value: &Value) -> Result<()> {
    ensure!(value.is_object(), "invalid native overview");
    ensure!(
        !text(value, "document")?.is_empty(),
        "empty overview document"
    );
    for key in ["segment_count", "procedure_count", "string_count"] {
        count(value, key)?;
        ensure!(
            value[key].as_u64().unwrap() <= 9007199254740991,
            "unsafe overview count"
        );
    }
    let segments = array(value, "segments")?;
    ensure!(
        value["segment_count"].as_u64() == Some(segments.len() as u64),
        "overview segment count mismatch"
    );
    for segment in segments {
        text(segment, "name")?;
        let (space, start) = coordinate(text(segment, "start")?)?;
        let (end_space, end) = coordinate(text(segment, "end")?)?;
        ensure!(
            space_identity(space)? == space_identity(end_space)? && end >= start,
            "invalid overview segment range"
        );
        ensure!(
            segment["length"].as_u64() == Some(end - start),
            "overview segment length mismatch"
        );
    }
    Ok(())
}
