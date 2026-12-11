//! @verify=TURNCEIL.3 — the served capability views advertise the 32-turn ceiling.

use conveyor_actions::capability::views::{AgentCreateIn, AgentOut, AgentUpdateIn};

fn schema<T: schemars::JsonSchema>() -> String {
    serde_json::to_string(&schemars::schema_for!(T)).expect("the view schema serialises")
}

#[test]
fn the_served_views_advertise_the_32_turn_ceiling() {
    for (name, schema) in [
        ("AgentOut", schema::<AgentOut>()),
        ("AgentCreateIn", schema::<AgentCreateIn>()),
    ] {
        assert!(
            schema.contains("1..=32"),
            "{name} must advertise the 1..=32 ceiling: {schema}"
        );
    }
    let update = schema::<AgentUpdateIn>();
    assert!(
        !update.contains("1..=20"),
        "AgentUpdateIn carries a stale 20-turn description: {update}"
    );
}
