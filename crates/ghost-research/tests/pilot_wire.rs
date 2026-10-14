use ghost_research::pilot::{
    improves,
    wire::{Benchmark, Scores},
};
use ghost_research::{identity::artifact_digest, parse_strict};
use serde_json::{json, Value};

fn fixtures() -> (Benchmark, ghost_research::contracts::Digest, Value) {
    let source = "answer";
    let benchmark = json!({"schema_version":1,"context_byte_budget":32,
        "sources":[{"id":"source-a","path":"a.rs","text":source,"digest":artifact_digest(source.as_bytes())}],
        "queries":[{"id":"positive-a","family":"family-a","cohort":"positive","query":"answer",
            "obligations":[{"source_id":"source-a","start_byte":0,"end_byte":6}]},
            {"id":"negative-a","family":"family-b","cohort":"negative","query":"absent","obligations":[]}]});
    let bytes = serde_json::to_vec(&benchmark).unwrap();
    let digest = artifact_digest(&bytes);
    let benchmark: Benchmark = parse_strict(&bytes, 4096).unwrap();
    benchmark.validate().unwrap();
    let scores = json!({"schema_version":1,"benchmark_digest":digest,
        "query_results":[{"query_id":"positive-a","cohort":"positive","obligations_total":1,"obligations_satisfied":1,"recall":1.0,"false_positive":false},
            {"query_id":"negative-a","cohort":"negative","obligations_total":0,"obligations_satisfied":0,"recall":null,"false_positive":false}],
        "summary":{"macro_obligation_recall":1.0,"negative_false_positive_count":0,"positive_queries":1,"negative_queries":1,"fully_satisfied_obligations":1,"cohort_recalls":{"positive":1.0}}});
    (benchmark, digest, scores)
}

#[test]
fn score_manifest_is_complete_and_bound_to_captured_benchmark() {
    let (benchmark, digest, scores) = fixtures();
    Scores::checked(&serde_json::to_vec(&scores).unwrap(), &benchmark, &digest).unwrap();
    let mut unknown = scores.clone();
    unknown["query_results"][0]["query_id"] = json!("unknown");
    assert!(Scores::checked(&serde_json::to_vec(&unknown).unwrap(), &benchmark, &digest).is_err());
    let mut omitted = scores.clone();
    omitted["query_results"].as_array_mut().unwrap().pop();
    assert!(Scores::checked(&serde_json::to_vec(&omitted).unwrap(), &benchmark, &digest).is_err());
    let mut duplicated = scores;
    duplicated["query_results"][1] = duplicated["query_results"][0].clone();
    assert!(Scores::checked(
        &serde_json::to_vec(&duplicated).unwrap(),
        &benchmark,
        &digest
    )
    .is_err());
}

#[test]
fn fabricated_aggregates_and_denominators_are_refused() {
    let (benchmark, digest, scores) = fixtures();
    for name in [
        "macro_obligation_recall",
        "positive_queries",
        "negative_queries",
        "fully_satisfied_obligations",
    ] {
        let mut wrong = scores.clone();
        wrong["summary"][name] = json!(0);
        assert!(
            Scores::checked(&serde_json::to_vec(&wrong).unwrap(), &benchmark, &digest).is_err(),
            "{name}"
        );
    }
    let mut wrong = scores;
    wrong["query_results"][0]["obligations_total"] = json!(2);
    assert!(Scores::checked(&serde_json::to_vec(&wrong).unwrap(), &benchmark, &digest).is_err());
}

#[test]
fn negative_queries_cannot_inflate_primary_recall() {
    let (benchmark, digest, mut scores) = fixtures();
    scores["query_results"][1]["recall"] = json!(1.0);
    assert!(Scores::checked(&serde_json::to_vec(&scores).unwrap(), &benchmark, &digest).is_err());
}

#[test]
fn exact_tie_is_not_an_improvement_and_false_positive_regression_is_not_traded() {
    let (benchmark, digest, mut value) = fixtures();
    let candidate =
        Scores::checked(&serde_json::to_vec(&value).unwrap(), &benchmark, &digest).unwrap();
    assert!(!improves(&candidate, &candidate));
    value["query_results"][0]["obligations_satisfied"] = json!(0);
    value["query_results"][0]["recall"] = json!(0.0);
    value["summary"]["macro_obligation_recall"] = json!(0.0);
    value["summary"]["fully_satisfied_obligations"] = json!(0);
    value["summary"]["cohort_recalls"]["positive"] = json!(0.0);
    let baseline =
        Scores::checked(&serde_json::to_vec(&value).unwrap(), &benchmark, &digest).unwrap();
    assert!(improves(&baseline, &candidate));
    let mut regressed = candidate.clone();
    regressed.summary.negative_false_positive_count = 1;
    assert!(!improves(&baseline, &regressed));
}

#[test]
fn bad_source_digest_and_utf8_obligation_are_refused() {
    let (mut benchmark, _, _) = fixtures();
    benchmark.sources[0].text = "different".into();
    assert!(benchmark.validate().is_err());
    benchmark.sources[0].text = "é".into();
    benchmark.sources[0].digest = artifact_digest("é".as_bytes());
    benchmark.queries[0].obligations[0].start_byte = 1;
    benchmark.queries[0].obligations[0].end_byte = 2;
    assert!(benchmark.validate().is_err());
}
