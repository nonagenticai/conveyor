//! #2377 U3 — `site.plan` is deterministic and validates the snapshot.
//!
//! @verify=U3-SITE-PLAN.1 same snapshot yields the same plan and `plan_sha`; routes and targets
//! are ordered deterministically and section order is preserved.
//! @verify=U3-SITE-PLAN.2 a changed prop changes `plan_sha`.
//! @verify=U3-SITE-PLAN.3 an invalid snapshot is refused `422` with a field error.

mod support;

use conveyor_actions::{ActionError, InvokeRequest, invoke, registry};
use conveyor_auth::Role;
use serde_json::{Value, json};

async fn call(
    pg: &support::Pg,
    seeded: &support::Seeded,
    action: &str,
    input: Value,
) -> Result<Value, ActionError> {
    invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        InvokeRequest {
            credential_alias: None,
            action: action.to_owned(),
            input,
            precondition: None,
            idempotency_key: None,
            approval_id: None,
            actor_id: seeded.user_id,
            actor_kind: "user".to_owned(),
            role: Role::Admin,
            policy: Default::default(),
            authority: conveyor_actions::Authority::Role,
            request_id: Some(format!("rid-{action}")),
            trace_id: None,
            depth: 0,
            app_key: "conveyor-test".to_owned(),
            usage: None,
        },
    )
    .await
    .map(|outcome| {
        assert!(
            matches!(outcome.status, 200 | 201),
            "{action}: {}",
            outcome.body
        );
        outcome.body["output"].clone()
    })
}

fn snapshot() -> Value {
    json!({
        "site": "care-bus",
        "pages": [
            {
                "path": "/",
                "sections": [
                    {
                        "kind": "hero",
                        "props": {"headline": {"type": "text", "value": "Care, connected."}}
                    },
                    {"kind": "faq"}
                ],
                "locales": [
                    {"locale": "nl", "title": "Start"},
                    {"locale": "en", "title": "Home"}
                ]
            },
            {
                "path": "/about",
                "sections": [{"kind": "prose"}],
                "locales": [{"locale": "en", "title": "About"}]
            }
        ]
    })
}

/// @verify=U3-SITE-PLAN.1
#[tokio::test]
async fn the_same_snapshot_yields_the_same_plan_and_hash() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    let first = call(&pg, &seeded, "site.plan", snapshot())
        .await
        .expect("site.plan");
    let second = call(&pg, &seeded, "site.plan", snapshot())
        .await
        .expect("site.plan again");
    assert_eq!(first["plan_sha"], second["plan_sha"]);
    assert_eq!(first["pages"], second["pages"]);
    assert_eq!(first["site"], json!("care-bus"));

    let pages = first["pages"].as_array().expect("pages");
    let routes: Vec<&str> = pages
        .iter()
        .map(|page| page["path"].as_str().expect("path"))
        .collect();
    assert_eq!(routes, vec!["/", "/about"]);
    assert_eq!(
        pages[0]["section_order"],
        json!(["hero", "faq"]),
        "authored section order is semantic"
    );
    let targets: Vec<&str> = pages[0]["targets"]
        .as_array()
        .expect("targets")
        .iter()
        .map(|target| target["path"].as_str().expect("target path"))
        .collect();
    assert_eq!(targets, vec!["en/index.html", "nl/index.html"]);
}

/// @verify=U3-SITE-PLAN.2
#[tokio::test]
async fn a_changed_prop_changes_the_hash() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    let base = call(&pg, &seeded, "site.plan", snapshot())
        .await
        .expect("site.plan");
    let mut changed = snapshot();
    changed["pages"][0]["sections"][0]["props"]["headline"]["value"] = json!("Care, reconnected.");
    let other = call(&pg, &seeded, "site.plan", changed)
        .await
        .expect("site.plan changed");
    assert_ne!(base["plan_sha"], other["plan_sha"]);
}

/// @verify=U3-SITE-PLAN.3
#[tokio::test]
async fn an_invalid_snapshot_is_refused_with_field_errors() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    let mut input = snapshot();
    input["pages"][1]["path"] = json!("/");
    let error = call(&pg, &seeded, "site.plan", input)
        .await
        .expect_err("a duplicate route is refused");
    assert_eq!(error.status, 422);
    assert_eq!(error.code, "action-invalid-input");
    assert_eq!(error.errors.len(), 1);
    assert_eq!(error.errors[0].code, "duplicate_path");
    assert_eq!(error.errors[0].field, "pages[1].path");
}
