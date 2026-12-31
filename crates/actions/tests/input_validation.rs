//! What a request gets when the places for large validations are taken.

use conveyor_actions::spec::LargeValidations;
use serde_json::{Value, json};

/// @verify=REQMEM.19
#[test]
fn a_large_request_without_a_place_is_refused_for_a_retry() {
    // More values than a validation checks on the thread that asked for it.
    let mut items = vec![json!("a"); 300_000];
    items.push(json!(1));
    let (schema, large) = (json!({"items": {"type": "string"}}), Value::Array(items));

    let validations = LargeValidations::idle();
    let places = validations.hold_places().expect("all places are free");
    let error = validations.validate_request(&schema, &large).unwrap_err();
    assert_eq!((error.status, error.code), (503, "validation_busy"));
    assert_eq!(error.retry_after_secs, Some(5));
    let small = validations.validate_request(&json!({"type": "string"}), &json!(1));
    assert_eq!(small.unwrap().len(), 1);

    drop(places);
    assert_eq!(
        validations.validate_request(&schema, &large).unwrap().len(),
        1
    );
    let _all = validations.hold_places().expect("its place is free again");
}
