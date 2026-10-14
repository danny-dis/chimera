use crate::{contracts::Digest, identity::artifact_digest, parse_strict};
use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};

pub type PilotResult<T> = Result<T, Box<dyn std::error::Error + Send + Sync>>;
pub const MAX_BYTES: usize = 4 * 1024 * 1024;

#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Source {
    pub id: String,
    pub path: String,
    pub text: String,
    pub digest: Digest,
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Obligation {
    pub source_id: String,
    pub start_byte: usize,
    pub end_byte: usize,
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Query {
    pub id: String,
    pub family: String,
    pub cohort: String,
    pub query: String,
    pub obligations: Vec<Obligation>,
}

#[derive(Clone, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Benchmark {
    pub schema_version: u32,
    pub context_byte_budget: usize,
    pub sources: Vec<Source>,
    pub queries: Vec<Query>,
}

impl Benchmark {
    pub fn validate(&self) -> PilotResult<()> {
        if self.schema_version != 1
            || !(1..=65536).contains(&self.context_byte_budget)
            || self.sources.is_empty()
            || self.sources.len() > 256
            || self.queries.is_empty()
            || self.queries.len() > 256
        {
            return Err("unsupported benchmark version/cardinality/budget".into());
        }
        let mut sources = BTreeMap::new();
        for source in &self.sources {
            if source.id.is_empty()
                || source.id.len() > 128
                || source.text.len() > MAX_BYTES
                || sources.insert(&source.id, source).is_some()
                || artifact_digest(source.text.as_bytes()) != source.digest
            {
                return Err("invalid source identity/digest".into());
            }
        }
        let mut ids = BTreeSet::new();
        let mut positives = 0;
        let mut negatives = 0;
        for query in &self.queries {
            if query.id.is_empty()
                || query.family.is_empty()
                || query.cohort.is_empty()
                || query.query.len() > 8192
                || !ids.insert(&query.id)
                || query.obligations.len() > 256
            {
                return Err("invalid or duplicate query".into());
            }
            if query.obligations.is_empty() {
                negatives += 1;
            } else {
                positives += 1;
            }
            for obligation in &query.obligations {
                let source = sources
                    .get(&obligation.source_id)
                    .ok_or("unknown obligation source")?;
                if obligation.start_byte >= obligation.end_byte
                    || obligation.end_byte > source.text.len()
                    || !source.text.is_char_boundary(obligation.start_byte)
                    || !source.text.is_char_boundary(obligation.end_byte)
                {
                    return Err("invalid obligation byte interval".into());
                }
            }
        }
        if positives == 0 || negatives == 0 {
            return Err("benchmark needs positive and negative cases".into());
        }
        Ok(())
    }

    pub fn ranker_input(&self) -> serde_json::Value {
        serde_json::json!({"schema_version":1,"context_byte_budget":self.context_byte_budget,
            "sources":self.sources,"queries":self.queries.iter().map(|q| serde_json::json!({
                "id":q.id,"family":q.family,"cohort":q.cohort,"query":q.query})).collect::<Vec<_>>()})
    }
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct QueryScore {
    pub query_id: String,
    pub cohort: String,
    pub obligations_total: usize,
    pub obligations_satisfied: usize,
    pub recall: Option<f64>,
    pub false_positive: bool,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Summary {
    pub macro_obligation_recall: f64,
    pub negative_false_positive_count: usize,
    pub positive_queries: usize,
    pub negative_queries: usize,
    pub fully_satisfied_obligations: usize,
    pub cohort_recalls: BTreeMap<String, f64>,
}

#[derive(Clone, Debug, Deserialize, Serialize)]
#[serde(deny_unknown_fields)]
pub struct Scores {
    pub schema_version: u32,
    pub benchmark_digest: Digest,
    pub query_results: Vec<QueryScore>,
    pub summary: Summary,
}

impl Scores {
    pub fn checked(bytes: &[u8], benchmark: &Benchmark, digest: &Digest) -> PilotResult<Self> {
        let scores: Self = parse_strict(bytes, MAX_BYTES)?;
        if scores.schema_version != 1
            || &scores.benchmark_digest != digest
            || scores.query_results.len() != benchmark.queries.len()
        {
            return Err("scorer identity or case coverage mismatch".into());
        }
        let expected: BTreeMap<_, _> = benchmark.queries.iter().map(|q| (&q.id, q)).collect();
        let mut seen = BTreeSet::new();
        let mut recall_sum = 0.0;
        let mut positives = 0;
        let mut negatives = 0;
        let mut fp = 0;
        let mut satisfied = 0;
        let mut cohorts: BTreeMap<String, (f64, usize)> = BTreeMap::new();
        for row in &scores.query_results {
            let query = expected.get(&row.query_id).ok_or("unknown scorer query")?;
            if !seen.insert(&row.query_id)
                || row.cohort != query.cohort
                || row.obligations_total != query.obligations.len()
                || row.obligations_satisfied > row.obligations_total
            {
                return Err("invalid query score identity/denominator".into());
            }
            if row.obligations_total == 0 {
                if row.recall.is_some() || row.obligations_satisfied != 0 {
                    return Err("negative case cannot claim recall".into());
                }
                negatives += 1;
                fp += usize::from(row.false_positive);
            } else {
                let recall = row.obligations_satisfied as f64 / row.obligations_total as f64;
                if row
                    .recall
                    .is_none_or(|r| !r.is_finite() || (r - recall).abs() > 1e-12)
                    || row.false_positive
                {
                    return Err("incorrect positive recall".into());
                }
                positives += 1;
                recall_sum += recall;
                satisfied += row.obligations_satisfied;
                let cohort = cohorts.entry(row.cohort.clone()).or_default();
                cohort.0 += recall;
                cohort.1 += 1;
            }
        }
        let summary = &scores.summary;
        if !summary.macro_obligation_recall.is_finite()
            || (summary.macro_obligation_recall - recall_sum / positives as f64).abs() > 1e-12
            || summary.positive_queries != positives
            || summary.negative_queries != negatives
            || summary.negative_false_positive_count != fp
            || summary.fully_satisfied_obligations != satisfied
            || summary.cohort_recalls.len() != cohorts.len()
        {
            return Err("scorer aggregate/denominator mismatch".into());
        }
        for (name, (sum, count)) in cohorts {
            if summary
                .cohort_recalls
                .get(&name)
                .is_none_or(|r| !r.is_finite() || (*r - sum / count as f64).abs() > 1e-12)
            {
                return Err("scorer cohort aggregate mismatch".into());
            }
        }
        Ok(scores)
    }
}
