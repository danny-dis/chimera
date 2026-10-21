use anyhow::{ensure, Context, Result};
use serde_json::Value;

// Pinned REA applicationCoverageSchema, not the unrelated relationship coverage type.
pub(crate) fn validate_coverage(coverage: &Value) -> Result<()> {
    let object = coverage.as_object().context("coverage must be an object")?;
    ensure!(
        object.len() == 4
            && ["status", "truncated", "omitted_count", "limits"]
                .iter()
                .all(|k| object.contains_key(*k)),
        "coverage field mismatch"
    );
    let status = coverage["status"]
        .as_str()
        .context("missing coverage status")?;
    let truncated = coverage["truncated"]
        .as_bool()
        .context("missing truncation flag")?;
    let omitted = &coverage["omitted_count"];
    let count = omitted.as_u64();
    ensure!(
        omitted.is_null() || count.is_some_and(|x| x <= 9007199254740991),
        "invalid omitted count"
    );
    let limits = coverage["limits"]
        .as_array()
        .context("coverage limits must be an array")?;
    for limit in limits {
        let entry = limit
            .as_object()
            .context("coverage limit must be a typed record")?;
        ensure!(
            entry.len() == 3
                && ["name", "value", "unit"]
                    .iter()
                    .all(|k| entry.contains_key(*k)),
            "coverage limit fields mismatch"
        );
        ensure!(
            limit["name"].as_str().is_some_and(|x| !x.is_empty()),
            "invalid limit name"
        );
        ensure!(
            limit["value"]
                .as_u64()
                .is_some_and(|x| x <= 9007199254740991),
            "invalid limit value"
        );
        ensure!(
            limit["unit"].as_str().is_some_and(|x| matches!(
                x,
                "items"
                    | "bytes"
                    | "milliseconds"
                    | "depth"
                    | "characters"
                    | "instructions"
                    | "other"
            )),
            "invalid limit unit"
        );
    }
    let valid = match status {
        "complete" => !truncated && count == Some(0),
        "partial" if truncated => {
            (omitted.is_null() || count.is_some_and(|x| x > 0)) && !limits.is_empty()
        }
        "partial" => true,
        "unknown" | "unavailable" => !truncated && omitted.is_null(),
        _ => false,
    };
    ensure!(valid, "contradictory coverage status/truncation/omission");
    Ok(())
}
