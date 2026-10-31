use ghost_core::error::Error;
use ghost_engine::workflow::FinalCorrectionLimits;
use serde_json::{json, Value};

fn limits(
    max_repairs: u32,
    max_worker_calls: u32,
    final_timeout_secs: u64,
) -> FinalCorrectionLimits {
    FinalCorrectionLimits {
        max_repairs,
        max_worker_calls,
        final_timeout_secs,
    }
}

fn assert_invalid(value: FinalCorrectionLimits, field: &str) {
    match value.validate() {
        Err(Error::Validation(message)) => assert!(message.contains(field), "{message}"),
        other => panic!("expected validation error for {field}, got {other:?}"),
    }
}

fn reject_scalar(scalar: &str) {
    for index in 0..3 {
        let mut values = ["1", "1", "1"];
        values[index] = scalar;
        let input = format!(
            r#"{{"max_repairs":{},"max_worker_calls":{},"final_timeout_secs":{}}}"#,
            values[0], values[1], values[2]
        );
        assert!(
            serde_json::from_str::<FinalCorrectionLimits>(&input).is_err(),
            "accepted scalar {scalar} at field index {index}"
        );
    }
}

#[test]
fn minimum_limits_validate() {
    assert!(limits(0, 1, 1).validate().is_ok());
}

#[test]
fn maximum_limits_validate() {
    assert!(limits(2, 64, 600).validate().is_ok());
}

#[test]
fn zero_repairs_remains_valid_with_maximum_other_limits() {
    assert!(limits(0, 64, 600).validate().is_ok());
}

#[test]
fn one_repair_is_valid() {
    assert!(limits(1, 32, 300).validate().is_ok());
}

#[test]
fn repairs_above_two_are_rejected() {
    assert_invalid(limits(3, 1, 1), "max_repairs");
}

#[test]
fn zero_worker_calls_are_rejected() {
    assert_invalid(limits(0, 0, 1), "max_worker_calls");
}

#[test]
fn worker_calls_above_sixty_four_are_rejected() {
    assert_invalid(limits(0, 65, 1), "max_worker_calls");
}

#[test]
fn zero_timeout_is_rejected() {
    assert_invalid(limits(0, 1, 0), "final_timeout_secs");
}

#[test]
fn timeout_above_six_hundred_is_rejected() {
    assert_invalid(limits(0, 1, 601), "final_timeout_secs");
}

#[test]
fn integer_type_maxima_do_not_bypass_policy_caps() {
    assert_invalid(limits(u32::MAX, 1, 1), "max_repairs");
    assert_invalid(limits(0, u32::MAX, 1), "max_worker_calls");
    assert_invalid(limits(0, 1, u64::MAX), "final_timeout_secs");
}

#[test]
fn unknown_fields_are_rejected() {
    let input = r#"{"max_repairs":0,"max_worker_calls":1,"final_timeout_secs":1,"extra":0}"#;
    assert!(serde_json::from_str::<FinalCorrectionLimits>(input).is_err());
}

#[test]
fn every_field_is_required() {
    for field in ["max_repairs", "max_worker_calls", "final_timeout_secs"] {
        let mut input = json!({"max_repairs":0,"max_worker_calls":1,"final_timeout_secs":1});
        input.as_object_mut().unwrap().remove(field);
        assert!(
            serde_json::from_value::<FinalCorrectionLimits>(input).is_err(),
            "accepted missing field {field}"
        );
    }
}

#[test]
fn boolean_scalars_are_rejected() {
    reject_scalar("true");
    reject_scalar("false");
}

#[test]
fn floating_point_scalars_are_rejected() {
    reject_scalar("1.0");
    reject_scalar("1.5");
    reject_scalar("1e0");
}

#[test]
fn negative_scalars_are_rejected() {
    reject_scalar("-1");
}

#[test]
fn numeric_string_scalars_are_rejected() {
    reject_scalar(r#""1""#);
}

#[test]
fn null_scalars_are_rejected() {
    reject_scalar("null");
}

#[test]
fn scalars_above_unsigned_type_ranges_are_rejected() {
    reject_scalar("18446744073709551616");
    for field in ["max_repairs", "max_worker_calls"] {
        let mut input = json!({"max_repairs":0,"max_worker_calls":1,"final_timeout_secs":1});
        input[field] = json!(4294967296_u64);
        assert!(serde_json::from_value::<FinalCorrectionLimits>(input).is_err());
    }
}

#[test]
fn json_roundtrip_preserves_all_fields_and_validity() {
    for original in [limits(0, 1, 1), limits(1, 32, 300), limits(2, 64, 600)] {
        let encoded = serde_json::to_string(&original).unwrap();
        let decoded: FinalCorrectionLimits = serde_json::from_str(&encoded).unwrap();
        let value: Value = serde_json::from_str(&encoded).unwrap();
        assert_eq!(decoded, original);
        assert!(decoded.validate().is_ok());
        assert_eq!(
            value,
            json!({
                "max_repairs": original.max_repairs,
                "max_worker_calls": original.max_worker_calls,
                "final_timeout_secs": original.final_timeout_secs
            })
        );
    }
}
