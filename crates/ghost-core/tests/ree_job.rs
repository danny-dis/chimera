use ghost_core::job::JobType;
#[test]
fn static_inspection_has_distinct_nonbuilder_job_type() {
    let kind:JobType="inspect_static".parse().expect("static inspections must not masquerade as builder jobs");
    assert_eq!(kind.to_string(),"inspect_static");
    assert_eq!(serde_json::to_string(&kind).unwrap(),"\"inspect_static\"");
}
