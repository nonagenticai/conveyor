//! conveyor#3766 SURFACE-CAPS.7.1 — a built surface action carries a fresh timestamp and nonce.
// @verify=SURFACE-CAPS.7.1

use conveyor_web::surface::actions::build_action;
use serde_json::json;

#[test]
fn surface_action_payload_carries_timestamp_and_nonce() {
    let component = json!({
        "id": "submit",
        "component": "Button",
        "child": "submit-label",
        "action": {"event": {"name": "submit", "context": {"objective": {"@path": "/objective"}}}},
    });
    let data_model = json!({"objective": "Ship the portal"});
    let first = build_action("surface-intake-1", "submit", &component, &data_model)
        .expect("first click builds an action");
    let second = build_action("surface-intake-1", "submit", &component, &data_model)
        .expect("second click builds an action");
    for action in [&first, &second] {
        let parsed =
            chrono::DateTime::parse_from_rfc3339(&action.timestamp).expect("UTC RFC3339 timestamp");
        assert_eq!(parsed.offset().local_minus_utc(), 0, "timestamp is UTC");
        assert!(
            chrono::Utc::now() - parsed.with_timezone(&chrono::Utc) < chrono::Duration::minutes(5),
            "timestamp is fresh"
        );
        assert!(
            !action.action_nonce.is_empty() && action.action_nonce.len() <= 128,
            "nonce is bounded"
        );
    }
    assert_ne!(
        first.action_nonce, second.action_nonce,
        "two clicks carry distinct nonces"
    );
}
