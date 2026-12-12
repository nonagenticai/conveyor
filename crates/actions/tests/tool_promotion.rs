//! T13 — a promotion's response carries a stamped platform version, not `requested` alone.
//!
//! @verify=TOOL.9
//! Scenario: a promotion stamps the platform version
//!
//! The row-readback half of this scenario (the promotion row carries the stamped version) is
//! proved against the deployed build by `crates/api/tests/tool_promotion.rs`, which is the
//! scenario's declared `Verify:` target and is owned by the integration slice. This test is the
//! action-surface contract the crate owns: the promoted response's schema declares the integer
//! `platform_version`, so a regression that drops the stamp fails here.

#[test]
fn a_promotion_stamps_the_platform_version() {
    let spec = conveyor_actions::registry::registry()
        .get("tool_authoring.promote")
        .expect("the promotion action is registered");
    let schema = spec.output_schema();
    let properties = schema
        .get("properties")
        .and_then(|value| value.as_object())
        .expect("the promotion output is an object schema");
    assert!(
        properties.contains_key("platform_version"),
        "the promotion response declares platform_version: {schema}"
    );
    assert_eq!(
        properties["platform_version"]["type"], "integer",
        "the stamped platform version is an integer: {schema}"
    );
}
