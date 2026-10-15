//! Bounded selected derived-Evidence checks, not full upstream authentication.
use anyhow::{ensure, Context, Result};
use serde::{
    de::{self, DeserializeSeed, MapAccess, SeqAccess, Visitor},
    Deserializer,
};
use serde_json::{Map, Value};
use std::{fmt, io::Read, path::Path};

// One shared budget, including discarded values. String limits are post-token
// limits; this is a retained-allocation bound, not a zero-allocation tokenizer.
struct Budget {
    items: usize,
    bytes: usize,
    collections: std::collections::BTreeMap<String, u64>,
}
impl Budget {
    fn charge<E: de::Error>(&mut self, bytes: usize) -> std::result::Result<(), E> {
        self.items = self
            .items
            .checked_sub(1)
            .ok_or_else(|| E::custom("aggregate item quota exceeded"))?;
        self.bytes = self
            .bytes
            .checked_sub(bytes)
            .ok_or_else(|| E::custom("aggregate allocation quota exceeded"))?;
        Ok(())
    }
}
#[derive(Clone, Copy, PartialEq)]
enum Mode {
    Root,
    Normalized,
    Keep,
    Skip,
    CountArray,
}
struct Selected<'a> {
    budget: &'a mut Budget,
    depth: usize,
    mode: Mode,
}
impl<'de> DeserializeSeed<'de> for Selected<'_> {
    type Value = Value;
    fn deserialize<D: Deserializer<'de>>(self, d: D) -> std::result::Result<Value, D::Error> {
        if self.depth > 64 {
            return Err(de::Error::custom("JSON depth quota exceeded"));
        }
        self.budget
            .charge::<D::Error>(if matches!(self.mode, Mode::Skip | Mode::CountArray) {
                0
            } else {
                64
            })?;
        if self.mode == Mode::CountArray {
            d.deserialize_seq(self)
        } else {
            d.deserialize_any(self)
        }
    }
}
impl<'de> Visitor<'de> for Selected<'_> {
    type Value = Value;
    fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("bounded selected JSON")
    }
    fn visit_bool<E: de::Error>(self, v: bool) -> std::result::Result<Value, E> {
        Ok(Value::Bool(v))
    }
    fn visit_i64<E: de::Error>(self, v: i64) -> std::result::Result<Value, E> {
        Ok(v.into())
    }
    fn visit_u64<E: de::Error>(self, v: u64) -> std::result::Result<Value, E> {
        Ok(v.into())
    }
    fn visit_f64<E: de::Error>(self, v: f64) -> std::result::Result<Value, E> {
        serde_json::Number::from_f64(v)
            .map(Value::Number)
            .ok_or_else(|| E::custom("nonfinite number"))
    }
    fn visit_unit<E: de::Error>(self) -> std::result::Result<Value, E> {
        Ok(Value::Null)
    }
    fn visit_str<E: de::Error>(self, v: &str) -> std::result::Result<Value, E> {
        if self.mode == Mode::Skip {
            return Ok(Value::Null);
        }
        if v.len() > 1048576 {
            return Err(E::custom("selected string exceeds post-token quota"));
        }
        self.budget.charge::<E>(v.len())?;
        Ok(Value::String(v.into()))
    }
    fn visit_string<E: de::Error>(self, v: String) -> std::result::Result<Value, E> {
        self.visit_str(&v)
    }
    fn visit_seq<S: SeqAccess<'de>>(self, mut seq: S) -> std::result::Result<Value, S::Error> {
        let mut out = Vec::new();
        let mut count = 0u64;
        while let Some(v) = seq.next_element_seed(Selected {
            budget: self.budget,
            depth: self.depth + 1,
            mode: if matches!(self.mode, Mode::Skip | Mode::CountArray) {
                Mode::Skip
            } else {
                Mode::Keep
            },
        })? {
            count += 1;
            if !matches!(self.mode, Mode::Skip | Mode::CountArray) {
                out.push(v);
            }
        }
        if self.mode == Mode::CountArray {
            Ok(count.into())
        } else {
            Ok(Value::Array(out))
        }
    }
    fn visit_map<M: MapAccess<'de>>(self, mut map: M) -> std::result::Result<Value, M::Error> {
        let mut out = Map::new();
        let mut seen = std::collections::BTreeSet::new();
        while let Some(key) = map.next_key::<String>()? {
            if key.len() > 65536 {
                return Err(de::Error::custom("oversized object key"));
            }
            self.budget.charge::<M::Error>(if self.mode == Mode::Skip {
                0
            } else {
                key.len() + 96
            })?;
            if self.mode != Mode::Skip && !seen.insert(key.clone()) {
                return Err(de::Error::custom("duplicate selected object key"));
            }
            let discard = self.mode == Mode::Skip
                || (self.mode == Mode::Root && matches!(key.as_str(), "raw_result" | "locations"))
                || (self.mode == Mode::Normalized
                    && matches!(
                        key.as_str(),
                        "graph"
                            | "paths"
                            | "seed_matches"
                            | "native_handoffs"
                            | "nodes"
                            | "relations"
                            | "unknowns"
                            | "items"
                            | "changes"
                            | "property_inventories"
                            | "evidence_contexts"
                            | "seed_node_ids"
                            | "expected_match_node_ids"
                    ));
            let mode = if discard && self.mode == Mode::Normalized && key != "graph" {
                Mode::CountArray
            } else if discard {
                Mode::Skip
            } else if self.mode == Mode::Root && key == "normalized_result" {
                Mode::Normalized
            } else {
                Mode::Keep
            };
            let v = map.next_value_seed(Selected {
                budget: self.budget,
                depth: self.depth + 1,
                mode,
            })?;
            if self.mode == Mode::Root && key == "raw_result" {
                out.insert(key, Value::Null);
            } else if self.mode == Mode::Root && key == "locations" {
                if !v.is_array() {
                    return Err(de::Error::custom("locations must be an array"));
                }
                out.insert(key, v);
            } else if discard {
                if self.mode == Mode::Normalized && key != "graph" {
                    self.budget.collections.insert(
                        key,
                        v.as_u64().ok_or_else(|| {
                            de::Error::custom("discarded result collection must be an array")
                        })?,
                    );
                }
            } else {
                out.insert(key, v);
            }
        }
        Ok(Value::Object(out))
    }
}
fn digest(s: &str) -> bool {
    s.len() == 64
        && s.bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}
fn evidence_id(v: &Value) -> bool {
    v.as_str()
        .is_some_and(|s| s.strip_prefix("ev_").is_some_and(digest))
}
fn text<'a>(v: &'a Value, key: &str) -> Result<&'a str> {
    v.get(key)
        .and_then(Value::as_str)
        .context(format!("missing string {key}"))
}
fn strings(v: &Value, key: &str) -> Result<()> {
    ensure!(
        v.get(key)
            .and_then(Value::as_array)
            .is_some_and(|a| a.iter().all(Value::is_string)),
        "invalid string array {key}"
    );
    Ok(())
}
fn links(v: &Value, parents: &[String]) -> Result<()> {
    let links = v
        .get("evidence_links")
        .and_then(Value::as_array)
        .context("missing evidence_links")?;
    ensure!(
        links.iter().all(evidence_id)
            && parents
                .iter()
                .all(|id| links.iter().any(|v| v.as_str() == Some(id))),
        "invalid or unbound evidence links"
    );
    Ok(())
}
fn counters(v: &Value, keys: &[&str]) -> Result<()> {
    ensure!(v.is_object(), "counter object missing");
    for key in keys {
        ensure!(
            v[*key].as_u64().is_some(),
            "invalid nonnegative integer counter {key}"
        );
    }
    Ok(())
}
fn choice(v: &Value, key: &str, choices: &[&str]) -> Result<()> {
    ensure!(choices.contains(&text(v, key)?), "invalid {key}");
    Ok(())
}
fn nullable_counter(v: &Value, key: &str) -> Result<()> {
    ensure!(
        v.get(key)
            .is_some_and(|n| n.is_null() || n.as_u64().is_some()),
        "invalid nullable counter {key}"
    );
    Ok(())
}
fn graph_status(v: &Value, key: &str) -> Result<()> {
    choice(v, key, &["complete", "partial", "unknown", "unavailable"])
}

fn collection_matches(budget: &Budget, collection: &str, expected: &Value) -> Result<()> {
    ensure!(
        expected.as_u64().is_some()
            && budget.collections.get(collection).copied() == expected.as_u64(),
        "collection count contradicts summary: {collection}"
    );
    Ok(())
}

fn summary_total(summary: &Value, keys: &[&str]) -> Result<u64> {
    keys.iter().try_fold(0u64, |total, key| {
        total
            .checked_add(summary[*key].as_u64().context("invalid summary counter")?)
            .context("aggregate summary counter overflow")
    })
}

fn view_coverage(n: &Value, budget: &Budget) -> Result<()> {
    let c = &n["coverage"];
    choice(c, "status", &["complete-within-view", "page", "empty"])?;
    counters(c, &["examined", "total"])?;
    nullable_counter(c, "next_offset")?;
    let examined = c["examined"].as_u64().unwrap();
    let total = c["total"].as_u64().unwrap();
    ensure!(
        examined <= total && c["exhausted"].is_boolean(),
        "invalid view coverage"
    );
    let view = &n["view"];
    crate::workflows::prepare_workflow(
        crate::workflows::Workflow::View,
        &serde_json::json!({"view":view}),
        1,
    )?;
    ensure!(n["kind"] == view["kind"], "view kind mismatch");
    if view["kind"] == "page" {
        let offset = view["offset"].as_u64().unwrap();
        let limit = view["limit"].as_u64().unwrap();
        let remaining = total.saturating_sub(offset);
        ensure!(
            examined == limit.min(remaining),
            "view page count contradicts selection"
        );
        collection_matches(budget, "items", &c["examined"])?;
        let exhausted = examined >= remaining;
        ensure!(
            c["exhausted"] == exhausted
                && c["status"] == if examined == 0 { "empty" } else { "page" },
            "view status/exhaustion contradiction"
        );
        let next = if exhausted {
            Value::Null
        } else {
            Value::from(
                offset
                    .checked_add(examined)
                    .context("view offset overflow")?,
            )
        };
        ensure!(c["next_offset"] == next, "view next offset contradiction");
    } else {
        ensure!(
            c["status"] == "complete-within-view"
                && c["exhausted"] == true
                && c["next_offset"].is_null(),
            "incomplete selected view"
        );
        if view["kind"] == "item" {
            ensure!(examined == 1, "item view must examine one item");
        }
    }
    Ok(())
}

pub(crate) fn validate(
    path: &Path,
    operation: &str,
    predicate: &str,
    parents: &[String],
    max_bytes: u64,
) -> Result<Value> {
    ensure!(
        (1..=64 * 1024 * 1024).contains(&max_bytes),
        "derived evidence quota out of range"
    );
    let before = crate::workflows::file_hash(path, max_bytes)?;
    let mut de = serde_json::Deserializer::from_reader(std::io::BufReader::new(
        std::fs::File::open(path)?.take(max_bytes + 1),
    ));
    let mut budget = Budget {
        items: 1_000_000,
        bytes: 8 * 1024 * 1024,
        collections: Default::default(),
    };
    let value = Selected {
        budget: &mut budget,
        depth: 0,
        mode: Mode::Root,
    }
    .deserialize(&mut de)?;
    de.end()?;
    ensure!(
        crate::workflows::file_hash(path, max_bytes)? == before,
        "derived evidence changed during validation"
    );
    ensure!(
        text(&value, "operation")? == operation && text(&value, "predicate_type")? == predicate,
        "operation/predicate mismatch"
    );
    ensure!(evidence_id(&value["evidence_id"]), "invalid evidence ID");
    let provider = &value["provider"];
    ensure!(
        !text(provider, "id")?.is_empty() && !text(provider, "name")?.is_empty(),
        "invalid provider identity"
    );
    ensure!(
        provider
            .get("version")
            .is_some_and(|v| v.is_null() || v.is_string()),
        "missing provider version"
    );
    choice(&value, "confidence", &["observed", "derived", "inferred"])?;
    choice(
        &value,
        "authority",
        &[
            "shipped-artifact",
            "controlled-replay",
            "historical-reference",
            "external-service",
            "analyst-inference",
        ],
    )?;
    let subject = value.get("subject").context("missing subject")?;
    if !subject.is_null() {
        ensure!(
            subject.is_object()
                && !text(subject, "name")?.is_empty()
                && !text(subject, "format")?.is_empty()
                && subject.get("architecture").is_some()
                && subject.get("local_path").is_some_and(Value::is_string)
                && subject
                    .pointer("/digest/sha256")
                    .and_then(Value::as_str)
                    .is_some_and(digest),
            "invalid subject metadata"
        );
    }
    ensure!(
        value.get("parameters").is_some_and(Value::is_object) && value.get("raw_result").is_some(),
        "missing parameters/raw_result"
    );
    let profile = value
        .get("analysis_profile")
        .context("missing analysis_profile")?;
    if !profile.is_null() {
        ensure!(
            profile.is_object()
                && profile["provider"].is_object()
                && profile["parameters"].is_object()
                && profile["digest"].as_str().is_some_and(digest),
            "invalid analysis profile"
        );
    }
    let environment = value.get("environment").context("missing environment")?;
    if !environment.is_null() {
        for field in ["id", "platform", "architecture"] {
            ensure!(!text(environment, field)?.is_empty(), "invalid environment");
        }
        choice(
            environment,
            "isolation",
            &["none", "process", "container", "virtual-machine"],
        )?;
    }
    ensure!(
        value.get("locations").is_some_and(Value::is_array),
        "missing locations"
    );
    strings(&value, "limitations")?;
    links(&value, parents)?;
    let n = value
        .get("normalized_result")
        .context("missing normalized_result")?;
    ensure!(
        n.as_object().is_some_and(|o| !o.is_empty()),
        "empty or invalid normalized result"
    );
    let c = &n["coverage"];
    ensure!(c.is_object(), "missing typed coverage");
    match operation {
        "trace_application_feature" => {
            ensure!(
                parents.len() == 1 && n["source_evidence_id"].as_str() == Some(parents[0].as_str()),
                "trace parent mismatch"
            );
            links(n, parents)?;
            counters(
                &n["summary"],
                &[
                    "matched_seeds",
                    "traced_nodes",
                    "traced_edges",
                    "terminal_paths",
                    "native_handoffs",
                    "observed_facts",
                    "inferred_facts",
                    "unknown_facts",
                    "unavailable_facts",
                ],
            )?;
            choice(
                c,
                "status",
                &["complete-within-source", "partial", "no-match"],
            )?;
            graph_status(c, "source_graph_status")?;
            counters(c, &["total_seed_matches"])?;
            ensure!(
                c["total_seed_matches"] == n["summary"]["matched_seeds"],
                "seed count contradiction"
            );
            if c["status"] == "no-match" {
                ensure!(c["total_seed_matches"] == 0, "no-match has seeds");
            }
            if c["status"] == "complete-within-source" {
                ensure!(
                    c["source_graph_status"] == "complete",
                    "incomplete source marked complete"
                );
            }
            for (collection, counter) in [
                ("seed_matches", "matched_seeds"),
                ("paths", "terminal_paths"),
                ("native_handoffs", "native_handoffs"),
            ] {
                collection_matches(&budget, collection, &n["summary"][counter])?;
            }
        }
        "trace_javascript_semantics" => {
            // The CLI emits the Evidence-linked trace wrapper, not the pure query result.
            ensure!(
                parents.len() == 1 && n["source_evidence_id"] == parents[0],
                "semantic parent mismatch"
            );
            links(n, parents)?;
            counters(
                &n["summary"],
                &[
                    "total_seed_matches",
                    "traversed_nodes",
                    "traversed_relations",
                    "traversed_functions",
                    "traversed_modules",
                    "relevant_unknowns",
                ],
            )?;
            for (collection, counter) in [
                ("seed_node_ids", "total_seed_matches"),
                ("nodes", "traversed_nodes"),
                ("relations", "traversed_relations"),
                ("unknowns", "relevant_unknowns"),
            ] {
                collection_matches(&budget, collection, &n["summary"][counter])?;
            }
            choice(c, "status", &["complete", "partial", "unavailable"])?;
            choice(
                n,
                "status",
                &["found", "no-match", "ambiguous", "partial", "unsupported"],
            )?;
            ensure!(
                (c["status"] == "unavailable") == (n["status"] == "unsupported"),
                "semantic availability/status contradiction"
            );
            if n["summary"]["relevant_unknowns"].as_u64().unwrap() > 0
                && c["status"] != "unavailable"
            {
                ensure!(
                    c["status"] == "partial",
                    "semantic unknowns marked complete"
                );
            }
            if n["status"] == "partial" {
                ensure!(
                    c["status"] == "partial",
                    "partial semantic result marked complete"
                );
            }
            if n["status"] == "no-match" {
                // No expected sink can be reached even when initial seeds match.
                // REA only asserts absence when the selected traversal is complete.
                ensure!(
                    c["status"] == "complete",
                    "incomplete semantic absence claim"
                );
            }
            ensure!(
                n["query_id"]
                    .as_str()
                    .is_some_and(|s| s.strip_prefix("jsrq_").is_some_and(digest))
                    && n["source_graph_id"]
                        .as_str()
                        .is_some_and(|s| s.strip_prefix("jsrg_").is_some_and(digest)),
                "invalid semantic identities"
            );
        }
        "compare_application_versions" | "compare_javascript_export_shapes" => {
            ensure!(
                parents.len() == 2
                    && n["left"]["evidence_id"].as_str() == Some(parents[0].as_str())
                    && n["right"]["evidence_id"].as_str() == Some(parents[1].as_str()),
                "comparison parent mismatch"
            );
            links(n, parents)?;
            counters(&n["summary"], &["added", "removed", "changed", "unknown"])?;
            choice(
                c,
                "status",
                &["complete-within-inputs", "partial", "truncated"],
            )?;
            graph_status(c, "left_graph_status")?;
            graph_status(c, "right_graph_status")?;
            if c["status"] == "complete-within-inputs" {
                ensure!(
                    c["left_graph_status"] == "complete" && c["right_graph_status"] == "complete",
                    "comparison completeness contradicts sources"
                );
            }
            if operation == "compare_application_versions" {
                counters(&n["summary"], &["unchanged"])?;
                let source_complete =
                    c["left_graph_status"] == "complete" && c["right_graph_status"] == "complete";
                ensure!(
                    (c["status"] == "complete-within-inputs") == source_complete,
                    "version coverage does not match source completeness"
                );
                collection_matches(
                    &budget,
                    "items",
                    &summary_total(
                        &n["summary"],
                        &["added", "removed", "changed", "unknown", "unchanged"],
                    )?
                    .into(),
                )?;
                nullable_counter(c, "left_graph_omitted_count")?;
                nullable_counter(c, "right_graph_omitted_count")?;
                if c["status"] == "complete-within-inputs" {
                    ensure!(
                        c["left_graph_omitted_count"] == 0 && c["right_graph_omitted_count"] == 0,
                        "complete comparison omits input items"
                    );
                }
            } else {
                counters(
                    c,
                    &[
                        "paired_variants",
                        "unpaired_left_variants",
                        "unpaired_right_variants",
                        "omitted_left_variants",
                        "omitted_right_variants",
                        "left_omitted_fields",
                        "right_omitted_fields",
                        "left_omitted_property_coverage",
                        "right_omitted_property_coverage",
                        "omitted_candidates",
                        "omitted_changes",
                    ],
                )?;
                for key in [
                    "left_source_omitted_variants",
                    "right_source_omitted_variants",
                ] {
                    nullable_counter(c, key)?;
                }
                let total =
                    summary_total(&n["summary"], &["added", "removed", "changed", "unknown"])?;
                let retained = total
                    .checked_sub(c["omitted_changes"].as_u64().unwrap())
                    .context("omitted changes exceed comparison summary")?;
                collection_matches(&budget, "changes", &retained.into())?;
                let explicit_truncation = [
                    "omitted_left_variants",
                    "omitted_right_variants",
                    "left_omitted_fields",
                    "right_omitted_fields",
                    "left_omitted_property_coverage",
                    "right_omitted_property_coverage",
                    "omitted_candidates",
                    "omitted_changes",
                ]
                .iter()
                .any(|key| c[*key].as_u64().is_some_and(|n| n > 0));
                ensure!(
                    !explicit_truncation || c["status"] == "truncated",
                    "explicit export omissions must be marked truncated"
                );
                if c["status"] == "complete-within-inputs" {
                    ensure!(
                        n["summary"]["unknown"] == 0
                            && c["unpaired_left_variants"] == 0
                            && c["unpaired_right_variants"] == 0
                            && n["left"]["status"] == "selected"
                            && n["right"]["status"] == "selected",
                        "complete export comparison hides unknown/unselected variants"
                    );
                    for key in [
                        "omitted_left_variants",
                        "omitted_right_variants",
                        "left_source_omitted_variants",
                        "right_source_omitted_variants",
                        "left_omitted_fields",
                        "right_omitted_fields",
                        "left_omitted_property_coverage",
                        "right_omitted_property_coverage",
                        "omitted_candidates",
                        "omitted_changes",
                    ] {
                        ensure!(
                            c[key] == 0,
                            "complete export comparison has omissions: {key}"
                        );
                    }
                }
            }
        }
        "inspect_analysis_view" => {
            ensure!(
                parents.len() == 1
                    && n["parent_evidence_id"].as_str() == Some(parents[0].as_str())
                    && n["parent_digest"].as_str() == parents[0].strip_prefix("ev_")
                    && n["view"].is_object()
                    && n["view_digest"].as_str().is_some_and(digest),
                "invalid/unbound analysis view"
            );
            view_coverage(n, &budget)?;
        }
        _ => anyhow::bail!("derived operation not admitted"),
    }
    Ok(value)
}
