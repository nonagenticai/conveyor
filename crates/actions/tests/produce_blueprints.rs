//! conveyor#2064 P1 — `produce.blueprints`: the sixteen committed production blueprints, served
//! from the compiled manifest and validated against the registry this build actually carries.
//!
//! One property per acceptance criterion: the set is the sixteen keys of plan 04 §2 with their
//! ordered phases; every phase names a registered action; the pinned unresolved list is empty; and
//! the catalogue agrees with the loader the crate's own tests pin, so a client cannot be told a
//! sequence the build does not hold.
//!
//! `cargo test -p conveyor-actions --test produce_blueprints`.

#[path = "support/mod.rs"]
mod support;

use conveyor_auth::Role;
use serde_json::{Value, json};
use uuid::Uuid;

/// The sixteen keys of plan 04 §2, sorted (the same set `crates/produce/tests/manifest.rs` pins).
const SIXTEEN: [&str; 16] = [
    "action_reel",
    "app_review",
    "audiobook",
    "audit_video",
    "course",
    "cro_audit",
    "demo_video",
    "generic",
    "growth_bundle",
    "lesson",
    "marketing_scorecard",
    "promo",
    "seo_audit",
    "web_design",
    "web_design_v2",
    "website_review",
];

fn request(action: &str, actor: Uuid, input: Value) -> conveyor_actions::InvokeRequest {
    conveyor_actions::InvokeRequest {
        credential_alias: None,
        action: action.to_owned(),
        input,
        precondition: None,
        idempotency_key: None,
        approval_id: None,
        actor_id: actor,
        actor_kind: "user".to_owned(),
        role: Role::Admin,
        policy: Default::default(),
        authority: conveyor_actions::Authority::Role,
        request_id: Some(format!("rid-{action}")),
        trace_id: Some("trace-blueprints".to_owned()),
        depth: 0,
        app_key: "conveyor-test".to_owned(),
        usage: None,
    }
}

/// The catalogue as a client reads it.
async fn blueprints(pg: &support::Pg, seeded: &support::Seeded) -> Value {
    let outcome = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        request("produce.blueprints", seeded.user_id, json!({})),
    )
    .await
    .expect("produce.blueprints");
    assert_eq!(outcome.status, 200, "{}", outcome.body);
    outcome.body["output"].clone()
}

/// PRB.1.1 — the sixteen blueprints, their ordered phases and an empty unresolved list.
// @verify=PRB.1.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_sixteen_blueprints_are_served() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let output = blueprints(&pg, &seeded).await;

    let rows = output["blueprints"]
        .as_array()
        .expect("the blueprints array");
    let keys: Vec<&str> = rows
        .iter()
        .map(|row| row["key"].as_str().expect("a blueprint key"))
        .collect();
    assert_eq!(keys, SIXTEEN, "the committed set is plan 04 §2's sixteen");

    let known: std::collections::BTreeSet<&str> =
        conveyor_actions::registry().names().into_iter().collect();
    let mut production = 0;
    for row in rows {
        let family = row["family"].as_str().expect("a family");
        assert!(matches!(family, "analysis" | "production"), "{family}");
        if family == "production" {
            production += 1;
        }
        let phases = row["phases"].as_array().expect("an ordered phase list");
        assert!(!phases.is_empty(), "{} has no phases", row["key"]);
        for phase in phases {
            let action = phase["action"].as_str().expect("a phase action");
            assert!(
                known.contains(action),
                "blueprint {} phase {} names {action}, which this build does not register",
                row["key"],
                phase["id"]
            );
            assert!(
                phase.get("params").is_some(),
                "every phase carries its params verbatim, even when empty"
            );
        }
    }
    assert_eq!(
        production, 7,
        "plan 04 §2 names seven production blueprints"
    );
    assert_eq!(
        output["unresolved"]
            .as_array()
            .expect("the unresolved list")
            .len(),
        0,
        "every committed phase resolves at this build"
    );

    // The catalogue is the loader's answer, not a second copy: `course` is the register's §2 row 9
    // and its first phase is the script the flow starts with.
    let course = rows
        .iter()
        .find(|row| row["key"] == json!("course"))
        .expect("course is in the catalogue");
    assert_eq!(course["phases"][0]["id"], json!("outline"));
    assert_eq!(course["phases"][0]["action"], json!("produce.script"));
}
