//! Reader projection; canonical evidence is never replaced by the projection.
use crate::{summarize, workflows::file_hash, Report};
use anyhow::{ensure, Result};
use serde::de::{self, DeserializeSeed, IgnoredAny, MapAccess, SeqAccess, Visitor};
use serde_json::{json, Map, Value};
use std::{
    collections::{BTreeSet, HashSet},
    fmt,
    io::Read,
    path::Path,
};

const ITEM_BUDGET: usize = 1024 * 1024;
const PATH_LIMIT: usize = 4096;
#[derive(Default)]
struct Counts {
    nodes: usize,
    edges: usize,
    unknown: Option<usize>,
    paths: BTreeSet<String>,
}
#[derive(Clone, Copy)]
enum Level {
    Root,
    Normalized,
    Graph,
    Semantic,
}
struct Projection<'a> {
    level: Level,
    counts: &'a mut Counts,
}
impl<'de> DeserializeSeed<'de> for Projection<'_> {
    type Value = Value;
    fn deserialize<D: de::Deserializer<'de>>(self, d: D) -> std::result::Result<Value, D::Error> {
        d.deserialize_map(self)
    }
}
impl<'de> Visitor<'de> for Projection<'_> {
    type Value = Value;
    fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("selected evidence object")
    }
    fn visit_map<M: MapAccess<'de>>(self, mut map: M) -> std::result::Result<Value, M::Error> {
        let mut result = Map::new();
        let mut seen = HashSet::new();
        while let Some(key) = map.next_key::<String>()? {
            if key.len() > 256 || !seen.insert(key.clone()) || seen.len() > 256 {
                return Err(de::Error::custom(
                    "duplicate or oversized evidence object key",
                ));
            }
            let value = match (self.level, key.as_str()) {
                (Level::Root, "normalized_result") => map.next_value_seed(Projection {
                    level: Level::Normalized,
                    counts: self.counts,
                })?,
                (Level::Normalized, "graph") => map.next_value_seed(Projection {
                    level: Level::Graph,
                    counts: self.counts,
                })?,
                (Level::Normalized, "semantic_graph") => map.next_value_seed(Projection {
                    level: Level::Semantic,
                    counts: self.counts,
                })?,
                (Level::Graph, "nodes") => {
                    map.next_value_seed(Items {
                        kind: 0,
                        counts: self.counts,
                    })?;
                    Value::Array(vec![])
                }
                (Level::Graph, "edges") => {
                    map.next_value_seed(Items {
                        kind: 1,
                        counts: self.counts,
                    })?;
                    Value::Array(vec![])
                }
                (Level::Semantic, "evidence_contexts") => {
                    self.counts.unknown = Some(0);
                    map.next_value_seed(Items {
                        kind: 2,
                        counts: self.counts,
                    })?;
                    Value::Array(vec![])
                }
                (Level::Root, "raw_result" | "analysis_profile") => {
                    map.next_value::<IgnoredAny>()?;
                    Value::Null
                }
                (
                    Level::Root,
                    "evidence_id" | "operation" | "predicate_type" | "provider" | "confidence"
                    | "authority" | "subject" | "limitations",
                )
                | (
                    Level::Normalized,
                    "input_path"
                    | "format"
                    | "root_artifact_sha256"
                    | "integrity_contradictions"
                    | "limitations",
                )
                | (Level::Graph, "schema" | "coverage") => {
                    let mut budget = ITEM_BUDGET;
                    map.next_value_seed(Bounded {
                        budget: &mut budget,
                        depth: 0,
                    })?
                }
                _ => {
                    map.next_value::<IgnoredAny>()?;
                    continue;
                }
            };
            result.insert(key, value);
        }
        Ok(Value::Object(result))
    }
}
struct Items<'a> {
    kind: u8,
    counts: &'a mut Counts,
}
impl<'de> DeserializeSeed<'de> for Items<'_> {
    type Value = ();
    fn deserialize<D: de::Deserializer<'de>>(self, d: D) -> std::result::Result<(), D::Error> {
        d.deserialize_seq(self)
    }
}
impl<'de> Visitor<'de> for Items<'_> {
    type Value = ();
    fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("graph array")
    }
    fn visit_seq<S: SeqAccess<'de>>(self, mut seq: S) -> std::result::Result<(), S::Error> {
        let mut items = 0usize;
        loop {
            if self.kind == 1 {
                if seq.next_element::<IgnoredAny>()?.is_none() {
                    break;
                }
                self.counts.edges += 1;
            } else {
                let mut budget = ITEM_BUDGET;
                let Some(value) = seq.next_element_seed(Bounded {
                    budget: &mut budget,
                    depth: 0,
                })?
                else {
                    break;
                };
                if self.kind == 0 {
                    self.counts.nodes += 1;
                    if value["kind"] == "javascript-module" {
                        let obs = value["observations"]
                            .as_array()
                            .ok_or_else(|| de::Error::custom("missing module observations"))?;
                        for o in obs {
                            if o.pointer("/properties/semantic_role")
                                .and_then(Value::as_str)
                                == Some("source-module")
                            {
                                if let Some(path) =
                                    o.pointer("/properties/path").and_then(Value::as_str)
                                {
                                    if path.len() > 4096 {
                                        return Err(de::Error::custom("module path exceeds quota"));
                                    }
                                    self.counts.paths.insert(path.into());
                                    if self.counts.paths.len() > PATH_LIMIT {
                                        return Err(de::Error::custom(
                                            "unique module path quota exceeded",
                                        ));
                                    }
                                }
                            }
                        }
                    }
                } else if value["state"] == "unknown" || value["state"] == "unavailable" {
                    *self.counts.unknown.as_mut().unwrap() += 1;
                }
            }
            items += 1;
            if items > 2_000_000 {
                return Err(de::Error::custom("graph item quota exceeded"));
            }
        }
        Ok(())
    }
}

struct Bounded<'a> {
    budget: &'a mut usize,
    depth: usize,
}
impl Bounded<'_> {
    fn charge<E: de::Error>(&mut self, n: usize) -> std::result::Result<(), E> {
        if n > *self.budget {
            return Err(E::custom("selected metadata/item quota exceeded"));
        }
        *self.budget -= n;
        Ok(())
    }
}
impl<'de> DeserializeSeed<'de> for Bounded<'_> {
    type Value = Value;
    fn deserialize<D: de::Deserializer<'de>>(
        mut self,
        d: D,
    ) -> std::result::Result<Value, D::Error> {
        self.charge::<D::Error>(16)?;
        if self.depth > 64 {
            return Err(de::Error::custom("selected item depth exceeded"));
        }
        d.deserialize_any(self)
    }
}
impl<'de> Visitor<'de> for Bounded<'_> {
    type Value = Value;
    fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("bounded JSON value")
    }
    fn visit_bool<E: de::Error>(self, v: bool) -> std::result::Result<Value, E> {
        Ok(json!(v))
    }
    fn visit_i64<E: de::Error>(self, v: i64) -> std::result::Result<Value, E> {
        Ok(json!(v))
    }
    fn visit_u64<E: de::Error>(self, v: u64) -> std::result::Result<Value, E> {
        Ok(json!(v))
    }
    fn visit_f64<E: de::Error>(self, v: f64) -> std::result::Result<Value, E> {
        Ok(json!(v))
    }
    fn visit_unit<E: de::Error>(self) -> std::result::Result<Value, E> {
        Ok(Value::Null)
    }
    fn visit_str<E: de::Error>(mut self, v: &str) -> std::result::Result<Value, E> {
        self.charge::<E>(v.len())?;
        if v.len() > 65536 {
            return Err(E::custom("selected string quota exceeded"));
        }
        Ok(json!(v))
    }
    fn visit_string<E: de::Error>(self, v: String) -> std::result::Result<Value, E> {
        self.visit_str(&v)
    }
    fn visit_seq<S: SeqAccess<'de>>(self, mut seq: S) -> std::result::Result<Value, S::Error> {
        let mut out = Vec::new();
        while let Some(v) = seq.next_element_seed(Bounded {
            budget: self.budget,
            depth: self.depth + 1,
        })? {
            out.push(v);
        }
        Ok(Value::Array(out))
    }
    fn visit_map<M: MapAccess<'de>>(mut self, mut map: M) -> std::result::Result<Value, M::Error> {
        let mut out = Map::new();
        while let Some(key) = map.next_key::<String>()? {
            self.charge::<M::Error>(key.len())?;
            if key.len() > 256 || out.contains_key(&key) {
                return Err(de::Error::custom("duplicate or oversized selected key"));
            }
            let value = map.next_value_seed(Bounded {
                budget: self.budget,
                depth: self.depth + 1,
            })?;
            out.insert(key, value);
        }
        Ok(Value::Object(out))
    }
}

fn project(path: &Path, target: &Path, max_bytes: u64) -> Result<(Report, Vec<String>)> {
    ensure!(
        (1..=64 * 1024 * 1024).contains(&max_bytes),
        "evidence byte quota out of range"
    );
    let before = file_hash(path, max_bytes)?;
    let file = std::fs::File::open(path)?;
    let mut de =
        serde_json::Deserializer::from_reader(std::io::BufReader::new(file.take(max_bytes + 1)));
    let mut counts = Counts::default();
    let mut compact = Projection {
        level: Level::Root,
        counts: &mut counts,
    }
    .deserialize(&mut de)?;
    de.end()?;
    let all_paths: Vec<_> = counts.paths.into_iter().collect();
    // Feed the existing selected contract validator a faithful module-only projection.
    // Independent complete counts are restored below; this is never canonical evidence.
    if compact.pointer("/normalized_result/graph/nodes").is_some() {
        compact["normalized_result"]["graph"]["nodes"]=json!(all_paths.iter().take(33).map(|p|json!({"kind":"javascript-module","observations":[{"properties":{"semantic_role":"source-module","path":p}}]})).collect::<Vec<_>>());
    }
    let mut report = summarize(&serde_json::to_vec(&compact)?, target)?;
    report.node_count = counts.nodes;
    report.edge_count = counts.edges;
    report.module_count = all_paths.len();
    report.projection_limited |= all_paths.len() > 32;
    report.unknown_evidence_contexts = counts.unknown;
    report.raw_sha256 = before.clone();
    ensure!(
        file_hash(path, max_bytes)? == before,
        "evidence changed during projection"
    );
    Ok((report, all_paths))
}
pub fn summarize_file(path: &Path, target: &Path, max_bytes: u64) -> Result<Report> {
    Ok(project(path, target, max_bytes)?.0)
}
#[derive(serde::Serialize, Debug)]
pub struct ModulePage {
    pub evidence_id: String,
    pub raw_sha256: String,
    pub module_count: usize,
    pub module_paths: Vec<String>,
    pub offset: usize,
    pub has_more: bool,
}
pub fn page_modules(
    path: &Path,
    target: &Path,
    offset: usize,
    limit: usize,
    max_bytes: u64,
) -> Result<ModulePage> {
    ensure!((1..=32).contains(&limit), "page limit must be 1..32");
    let (report, paths) = project(path, target, max_bytes)?;
    let page: Vec<_> = paths.into_iter().skip(offset).take(limit).collect();
    let has_more = offset.saturating_add(page.len()) < report.module_count;
    Ok(ModulePage {
        evidence_id: report.evidence_id,
        raw_sha256: report.raw_sha256,
        module_count: report.module_count,
        module_paths: page,
        offset,
        has_more,
    })
}
