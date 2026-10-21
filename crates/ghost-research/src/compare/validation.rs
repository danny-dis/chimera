use super::CaseIdentity;
use crate::pilot::wire::Scores;
use std::collections::BTreeMap;

type Coverage = BTreeMap<String, (String, usize)>;

pub(super) struct Validated {
    pub coverage: Coverage,
    pub recall: f64,
    pub obligations: usize,
    pub false_positives: usize,
    pub cohorts: BTreeMap<String, f64>,
}

pub(super) fn coverage(cases: &[CaseIdentity]) -> Option<Coverage> {
    if cases.is_empty() || cases.len() > 256 {
        return None;
    }
    let mut result = BTreeMap::new();
    let mut positive = false;
    let mut negative = false;
    for case in cases {
        if case.query_id.is_empty()
            || case.cohort.is_empty()
            || case.obligations_total > 256
            || result
                .insert(
                    case.query_id.clone(),
                    (case.cohort.clone(), case.obligations_total),
                )
                .is_some()
        {
            return None;
        }
        positive |= case.obligations_total > 0;
        negative |= case.obligations_total == 0;
    }
    (positive && negative).then_some(result)
}

fn same(actual: f64, expected: f64) -> bool {
    actual.is_finite() && (0.0..=1.0).contains(&actual) && (actual - expected).abs() <= 1e-12
}

/// Recompute in query-ID order so input row order cannot affect selection.
/// The wire's numeric tolerance only admits serialization roundoff; comparisons
/// below use the recomputed values rather than tolerance-close reported scores.
pub(super) fn scores(value: &Scores) -> Option<Validated> {
    if value.schema_version != 1 {
        return None;
    }
    let coverage = coverage(
        &value
            .query_results
            .iter()
            .map(|row| CaseIdentity {
                query_id: row.query_id.clone(),
                cohort: row.cohort.clone(),
                obligations_total: row.obligations_total,
            })
            .collect::<Vec<_>>(),
    )?;
    let rows: BTreeMap<_, _> = value
        .query_results
        .iter()
        .map(|row| (&row.query_id, row))
        .collect();
    let mut recall = 0.0;
    let mut positive = 0usize;
    let mut negative = 0usize;
    let mut obligations = 0usize;
    let mut false_positives = 0usize;
    let mut cohorts: BTreeMap<String, (f64, usize)> = BTreeMap::new();
    for row in rows.values() {
        if row.obligations_satisfied > row.obligations_total {
            return None;
        }
        if row.obligations_total == 0 {
            if row.recall.is_some() || row.obligations_satisfied != 0 {
                return None;
            }
            negative += 1;
            false_positives += usize::from(row.false_positive);
        } else {
            let fraction = row.obligations_satisfied as f64 / row.obligations_total as f64;
            if row.false_positive || !row.recall.is_some_and(|value| same(value, fraction)) {
                return None;
            }
            positive += 1;
            recall += fraction;
            obligations = obligations.checked_add(row.obligations_satisfied)?;
            let entry = cohorts.entry(row.cohort.clone()).or_default();
            entry.0 += fraction;
            entry.1 += 1;
        }
    }
    recall /= positive as f64;
    let cohorts: BTreeMap<_, _> = cohorts
        .into_iter()
        .map(|(name, (sum, count))| (name, sum / count as f64))
        .collect();
    let summary = &value.summary;
    if !same(summary.macro_obligation_recall, recall)
        || summary.positive_queries != positive
        || summary.negative_queries != negative
        || summary.fully_satisfied_obligations != obligations
        || summary.negative_false_positive_count != false_positives
        || summary.cohort_recalls.len() != cohorts.len()
        || cohorts.iter().any(|(name, expected)| {
            !summary
                .cohort_recalls
                .get(name)
                .is_some_and(|actual| same(*actual, *expected))
        })
    {
        return None;
    }
    Some(Validated {
        coverage,
        recall,
        obligations,
        false_positives,
        cohorts,
    })
}
