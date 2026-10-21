use super::Fixture;
use serde_json::json;

#[test]
fn native_body_rejects_contradictory_ranges_counts_and_entry_membership() {
    let cases = [
        (
            "ranges",
            json!([{"start":"0x140001001","end":"0x140001000"}]),
        ),
        (
            "ranges",
            json!([{"start":"0x140001000","end":"0x140001002"},{"start":"0x140001001","end":"0x140001003"}]),
        ),
        (
            "ranges",
            json!([{"start":"0x140001000","end":"0x140001000"},{"start":"0x140001001","end":"0x140001001"}]),
        ),
        ("total_bytes", json!(2)),
        ("span_bytes", json!(2)),
        ("contains_entry", json!(false)),
        ("non_contiguous", json!(true)),
    ];
    for (key, value) in cases {
        let mut f = Fixture::new(false);
        f.value["normalized_result"]["procedure"]["body"][key] = value;
        assert!(f.project().is_err(), "accepted contradictory body {key}");
    }
    let mut f = Fixture::new(false);
    f.value["normalized_result"]["procedure"]["address"] = json!("0x140002000");
    assert!(
        f.project().is_err(),
        "accepted entry outside a nonexternal body"
    );
}

#[test]
fn native_body_keeps_valid_empty_external_bodies() {
    let mut f = Fixture::new(false);
    let procedure = &mut f.value["normalized_result"]["procedure"];
    procedure["classification"]["external"] = json!(true);
    procedure["body"] = json!({"available":true,"provenance":"ghidra-function-body-address-set",
        "ranges":[],"total_bytes":0,"span_bytes":0,"non_contiguous":false,"contains_entry":false});
    assert!(f.project().is_ok());
}

#[test]
fn native_dossier_requires_provider_and_indirect_call_uncertainty() {
    for limitations in [
        json!([]),
        json!(["provider observation only"]),
        json!(["indirect calls remain unknown"]),
    ] {
        let mut f = Fixture::new(false);
        f.value["normalized_result"]["limitations"] = limitations;
        assert!(f.project().is_err(), "accepted stripped uncertainty");
    }
}
