use super::{array, bools, count, nullable_text, records, strings, text};
use crate::native::NativeOperation;
use anyhow::{ensure, Context, Result};
use serde_json::Value;
#[path = "native_body.rs"]
mod body;
#[path = "native_byte_shape.rs"]
mod bytes;
#[path = "native_discovery_shape.rs"]
mod discovery;

fn procedure(v: &Value, dossier: bool) -> Result<()> {
    ensure!(v.is_object(), "missing procedure");
    ensure!(
        !text(v, "address")?.is_empty() && !text(v, "name")?.is_empty(),
        "empty procedure identity"
    );
    let c = &v["classification"];
    bools(c, &["external", "thunk"])?;
    nullable_text(c, "thunk_target")?;
    ensure!(
        text(c, "provenance")? == "ghidra-function-manager",
        "invalid classification provenance"
    );
    let b = &v["body"];
    ensure!(
        b["available"] == true && text(b, "provenance")? == "ghidra-function-body-address-set",
        "missing complete Ghidra body observation"
    );
    records(b, "ranges", &["start", "end"])?;
    count(b, "total_bytes")?;
    ensure!(
        b.get("span_bytes")
            .is_some_and(|x| x.is_null() || x.as_u64().is_some()),
        "invalid body span"
    );
    bools(b, &["non_contiguous", "contains_entry"])?;
    body::validate_body(b, text(v, "address")?, c["external"] == true)?;
    if dossier {
        nullable_text(v, "signature")?;
        records(v, "locals", &["description", "provenance"])?;
    }
    Ok(())
}
fn available_fact(v: &Value) -> Result<()> {
    ensure!(
        v.is_object() && v["available"].is_boolean(),
        "invalid native fact"
    );
    if v["available"] == false {
        text(v, "reason")?;
    } else {
        ensure!(
            v.as_object().is_some_and(|o| o.len() > 1),
            "empty available native fact"
        );
    }
    Ok(())
}
fn references(v: &Value, key: &str) -> Result<()> {
    records(v, key, &["source_address", "target_address"])?;
    for edge in array(v, key)? {
        for field in ["source_procedure", "target_procedure"] {
            let p = edge.get(field).context("missing reference procedure")?;
            if !p.is_null() {
                procedure(p, false)?;
            }
        }
        let k = &edge["kind"];
        available_fact(k)?;
        if k["available"] == true {
            ensure!(
                text(k, "provenance")? == "ghidra-reference-manager",
                "invalid reference provenance"
            );
            text(k, "type")?;
            ensure!(
                k["operand_index"].as_i64().is_some(),
                "invalid operand index"
            );
            bools(
                k,
                &[
                    "flow",
                    "call",
                    "jump",
                    "data",
                    "read",
                    "write",
                    "indirect",
                    "computed",
                    "conditional",
                    "terminal",
                    "primary",
                    "external",
                ],
            )?;
        }
    }
    Ok(())
}
// Pinned Ghidra canonical string grammar; no numeric resolution or u64 cap.
fn xref_coordinate(value: &str) -> bool {
    let offset = if let Some((space, offset)) = value.split_once(':') {
        if space.is_empty() {
            return false;
        }
        let mut bytes = space.bytes();
        while let Some(byte) = bytes.next() {
            if byte == b'%' {
                for _ in 0..2 {
                    if !bytes
                        .next()
                        .is_some_and(|b| b.is_ascii_digit() || (b'A'..=b'F').contains(&b))
                    {
                        return false;
                    }
                }
            } else if !byte.is_ascii_alphanumeric() && !b"._~-".contains(&byte) {
                return false;
            }
        }
        offset
    } else {
        value
    };
    offset.strip_prefix("0x").is_some_and(|hex| {
        !hex.is_empty()
            && hex
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
    })
}

pub(super) fn normalized(v: &Value, operation: &NativeOperation) -> Result<()> {
    if *operation == NativeOperation::ReadBytes {
        return bytes::read_bytes(v);
    }
    if *operation == NativeOperation::Xrefs {
        for value in v.as_array().context("invalid native xrefs result")? {
            let coordinate = value.as_str().context("non-string native xref")?;
            ensure!(
                xref_coordinate(coordinate),
                "invalid native xref coordinate"
            );
        }
        return Ok(());
    }
    if *operation == NativeOperation::SearchProcedures {
        return discovery::procedures(v);
    }
    if *operation == NativeOperation::Overview {
        return discovery::overview(v);
    }
    ensure!(v.is_object(), "invalid normalized result");
    let limitations = strings(v, "limitations")?;
    match operation {
        NativeOperation::SearchProcedures | NativeOperation::Overview | NativeOperation::Xrefs => {
            unreachable!("handled above")
        }
        NativeOperation::Instructions => {
            procedure(&v["procedure"], false)?;
            strings(v, "instructions")?;
        }
        NativeOperation::ReadBytes => unreachable!("handled above"),
        NativeOperation::Function => {
            ensure!(
                limitations
                    .iter()
                    .any(|item| item.contains("indirect") || item.contains("computed"))
                    && limitations.iter().any(|item| item.contains("provider")
                        || item.contains("Ghidra")
                        || item.contains("Hopper")),
                "Ghidra dossier omitted required uncertainty limitations"
            );
            procedure(&v["procedure"], true)?;
            text(v, "pseudocode")?;
            strings(v, "assembly")?;
            records(v, "comments", &["address", "kind", "text"])?;
            for comment in array(v, "comments")? {
                ensure!(
                    matches!(text(comment, "kind")?, "comment" | "inline"),
                    "invalid comment kind"
                );
            }
            for key in ["callers", "callees"] {
                for p in array(v, key)? {
                    procedure(p, false)?;
                }
            }
            for key in ["incoming_references", "outgoing_references"] {
                references(v, key)?;
            }
            if v.get("unresolved_calls").is_some() {
                records(v, "unresolved_calls", &["address", "reason"])?;
            }
            records(
                v,
                "referenced_strings",
                &["address", "value", "source_address"],
            )?;
            records(
                v,
                "referenced_names",
                &["address", "value", "source_address"],
            )?;
            records(v, "basic_blocks", &["start", "end"])?;
            for block in array(v, "basic_blocks")? {
                strings(block, "successors")?;
            }
            for key in ["native_api", "native_value_flow"] {
                let fact = v.get(key).context("missing nullable native fact")?;
                if !fact.is_null() {
                    available_fact(fact)?;
                }
            }
        }
    }
    Ok(())
}
