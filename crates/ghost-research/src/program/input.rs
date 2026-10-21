use super::{ProgramResult, MAX_BYTES};
use crate::pilot::wire::Benchmark;
use std::collections::BTreeSet;
pub(super) fn benchmark(bytes: &[u8]) -> ProgramResult<Benchmark> {
    let value: serde_json::Value = crate::parse_strict(bytes, MAX_BYTES)?;
    let mut pending = vec![(&value, 1usize)];
    let mut nodes = 0usize;
    while let Some((value, depth)) = pending.pop() {
        nodes += 1;
        if depth > 16 || nodes > 100_000 {
            return Err("registered adapter JSON envelope exceeded".into());
        }
        match value {
            serde_json::Value::Object(map) => {
                for (key, item) in map {
                    if key.len() > 4096 {
                        return Err("JSON key exceeds adapter limit".into());
                    }
                    pending.push((item, depth + 1));
                }
            }
            serde_json::Value::Array(items) => {
                pending.extend(items.iter().map(|item| (item, depth + 1)))
            }
            serde_json::Value::String(text) if text.len() > 1024 * 1024 => {
                return Err("adapter string limit exceeded".into())
            }
            serde_json::Value::Number(n) if n.is_f64() => {
                return Err("adapter benchmark requires integer fields".into())
            }
            _ => (),
        }
    }
    let b: Benchmark = crate::parse_strict(bytes, MAX_BYTES)?;
    b.validate()?;
    if b.context_byte_budget != 512 || b.queries.len() > 128 {
        return Err("unsupported registered benchmark budget/cardinality".into());
    }
    for s in &b.sources {
        if s.text.len() > 1024 * 1024 || s.path.is_empty() || s.path.len() > 4096 {
            return Err("unsupported adapter source".into());
        }
    }
    for q in &b.queries {
        if q.id.len() > 128
            || q.family.len() > 128
            || q.cohort.len() > 128
            || q.query.is_empty()
            || q.query.len() > 4096
            || q.obligations.len() > 128
        {
            return Err("unsupported adapter query".into());
        }
        let unique = q
            .obligations
            .iter()
            .map(|o| (&o.source_id, o.start_byte, o.end_byte))
            .collect::<BTreeSet<_>>();
        if unique.len() != q.obligations.len() {
            return Err("duplicate benchmark obligation".into());
        }
    }
    Ok(b)
}
