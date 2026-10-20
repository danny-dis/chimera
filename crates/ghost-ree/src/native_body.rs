use super::{array, text};
use anyhow::{ensure, Context, Result};
use serde_json::Value;
use std::collections::{BTreeMap, BTreeSet};

pub(super) fn coordinate(value: &str) -> Result<(&str, u64)> {
    let (space, digits) = if let Some((space, digits)) = value.rsplit_once(":0x") {
        ensure!(!space.is_empty(), "empty native address space");
        let bytes = space.as_bytes();
        let mut index = 0;
        while index < bytes.len() {
            let byte = bytes[index];
            if byte == b'%' {
                ensure!(
                    index + 2 < bytes.len()
                        && bytes[index + 1..index + 3]
                            .iter()
                            .all(|c| c.is_ascii_digit() || (b'A'..=b'F').contains(c)),
                    "invalid encoded address space"
                );
                index += 3;
            } else {
                ensure!(
                    byte.is_ascii_alphanumeric() || b"._~-".contains(&byte),
                    "invalid native address space"
                );
                index += 1;
            }
        }
        (space, digits)
    } else {
        (
            "",
            value
                .strip_prefix("0x")
                .context("native address requires canonical 0x prefix")?,
        )
    };
    ensure!(
        !digits.is_empty()
            && digits
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)),
        "noncanonical native address"
    );
    Ok((
        space,
        u64::from_str_radix(digits, 16)
            .context("native PE address exceeds supported 64-bit space")?,
    ))
}

pub(super) fn validate_body(body: &Value, entry: &str, external: bool) -> Result<()> {
    let (entry_space, entry_offset) = coordinate(entry)?;
    let ranges = array(body, "ranges")?;
    let mut bounds = BTreeMap::<&str, (u64, u64)>::new();
    let mut closed = BTreeSet::new();
    let mut previous_space = None;
    let mut total = 0_u64;
    let mut contains = false;
    for range in ranges {
        let (space, start) = coordinate(text(range, "start")?)?;
        let (end_space, end) = coordinate(text(range, "end")?)?;
        ensure!(
            space == end_space && end >= start,
            "invalid inclusive native body range"
        );
        if let Some(previous) = previous_space {
            if previous != space {
                closed.insert(previous);
            }
        }
        ensure!(
            !closed.contains(space),
            "native body address space reopened"
        );
        if let Some((_, previous_end)) = bounds.get(space) {
            ensure!(
                previous_end.checked_add(1).is_some_and(|next| start > next),
                "native body ranges overlap, are unordered or are not maximal"
            );
        }
        let length = (end - start)
            .checked_add(1)
            .context("native body range size overflow")?;
        total = total
            .checked_add(length)
            .context("native body byte total overflow")?;
        let first = bounds.get(space).map_or(start, |(first, _)| *first);
        bounds.insert(space, (first, end));
        previous_space = Some(space);
        contains |= space == entry_space && start <= entry_offset && entry_offset <= end;
    }
    let span = match bounds.len() {
        0 => Some(0),
        1 => {
            let (start, end) = bounds
                .values()
                .next()
                .context("native body bounds missing")?;
            Some(
                (end - start)
                    .checked_add(1)
                    .context("native body span overflow")?,
            )
        }
        _ => None,
    };
    ensure!(
        total <= 9007199254740991 && body["total_bytes"].as_u64() == Some(total),
        "native body byte count disagrees with ranges"
    );
    ensure!(
        body.get("span_bytes").is_some_and(|value| match span {
            Some(n) => value.as_u64() == Some(n),
            None => value.is_null(),
        }),
        "native body span disagrees with ranges"
    );
    ensure!(
        body["non_contiguous"].as_bool() == Some(ranges.len() > 1),
        "native body contiguity disagrees with ranges"
    );
    ensure!(
        body["contains_entry"].as_bool() == Some(contains) && (external || contains),
        "native body entry membership disagrees with ranges/classification"
    );
    Ok(())
}
