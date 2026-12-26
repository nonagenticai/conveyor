//! R20-A of the research capability (conveyor#3423; S1): the rights grant and (action ×
//! use_basis) check actions.
//!
//! `cargo test -p conveyor-actions --test integration research_rights`.
//!
//! @verify=R20.1 `research.rights_set` records an append-only grant, `research.rights_get`
//!          lists it and `research.rights_check` evaluates each use on its own basis with
//!          territory, attribution, expiry and link-only honoured.

use crate::support;

use serde_json::{Value, json};
use uuid::Uuid;

const TOKEN: &str = "dev:alice";

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

struct Fixture {
    pg: support::Pg,
    seeded: support::Seeded,
    running: support::Running,
}

impl Fixture {
    async fn new(slug: &str) -> Fixture {
        let pg = support::Pg::fresh().await;
        let seeded = support::seed(&pg, slug, "alice", "Alice").await;
        let running = support::Running::start(&pg).await;
        Fixture {
            pg,
            seeded,
            running,
        }
    }

    async fn invoke(&self, action: &str, input: Value) -> (u16, Value) {
        self.running
            .invoke(action, TOKEN, input, None, None, None)
            .await
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_rights_check_action_evaluates_each_use_basis() {
    let fixture = Fixture::new("research-r20a-check").await;
    let snapshot = json!({
        "store": true,
        "display": true,
        "provider_send": false,
        "model_inference": false,
        "attribution_required": true,
        "attribution": "© Trial"
    });

    // store is allowed without attribution; display needs it, and territory binds where set.
    let (status, body) = fixture
        .invoke(
            "research.rights_check",
            json!({"rights": snapshot, "use_basis": "store"}),
        )
        .await;
    assert_eq!(status, 200, "store check: {body}");
    assert_eq!(output(&body)["allowed"], true);

    let (status, body) = fixture
        .invoke(
            "research.rights_check",
            json!({"rights": snapshot, "use_basis": "provider_send"}),
        )
        .await;
    assert_eq!(status, 200, "provider_send check: {body}");
    assert_eq!(output(&body)["allowed"], false);
    assert_eq!(output(&body)["reason"], "denied");

    let (status, body) = fixture
        .invoke(
            "research.rights_check",
            json!({
                "rights": snapshot,
                "use_basis": "display",
                "territory": "NL",
                "attribution": "© Trial"
            }),
        )
        .await;
    assert_eq!(status, 200, "display check: {body}");
    assert_eq!(output(&body)["allowed"], true);
    assert_eq!(output(&body)["attribution_required"], true);

    let (status, body) = fixture
        .invoke(
            "research.rights_check",
            json!({"rights": snapshot, "use_basis": "display", "territory": "NL"}),
        )
        .await;
    assert_eq!(status, 200, "display without attribution: {body}");
    assert_eq!(output(&body)["allowed"], false);
    assert_eq!(output(&body)["reason"], "attribution_required");

    let (status, body) = fixture
        .invoke(
            "research.rights_check",
            json!({
                "rights": {
                    "display": true,
                    "territories": ["NL", "EU"]
                },
                "use_basis": "display",
                "territory": "US",
                "attribution": "© Trial"
            }),
        )
        .await;
    assert_eq!(status, 200, "display outside territory: {body}");
    assert_eq!(output(&body)["allowed"], false);
    assert_eq!(output(&body)["reason"], "territory");

    let (status, body) = fixture
        .invoke(
            "research.rights_check",
            json!({
                "rights": {"store": true, "expires_at": "2026-12-01T00:00:00Z"},
                "use_basis": "store",
                "at": "2026-12-02T00:00:00Z"
            }),
        )
        .await;
    assert_eq!(status, 200, "expired check: {body}");
    assert_eq!(output(&body)["allowed"], false);
    assert_eq!(output(&body)["reason"], "expired");

    let (status, body) = fixture
        .invoke(
            "research.rights_check",
            json!({
                "rights": {"zone": "link_only"},
                "use_basis": "store"
            }),
        )
        .await;
    assert_eq!(status, 200, "link-only check: {body}");
    assert_eq!(output(&body)["allowed"], false);
    assert_eq!(output(&body)["reason"], "link_only");
    assert_eq!(output(&body)["link_only"], true);

    let (status, body) = fixture
        .invoke(
            "research.rights_check",
            json!({"rights": {}, "use_basis": "telepathy"}),
        )
        .await;
    assert_eq!(status, 200, "unknown basis check: {body}");
    assert_eq!(output(&body)["allowed"], false);
    assert_eq!(output(&body)["reason"], "unknown_use_basis");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_subject_grant_overrides_the_snapshot_and_is_listed_back() {
    let fixture = Fixture::new("research-r20a-grant").await;
    let hash = "ab".repeat(32);
    let source_id: Uuid = sqlx::query_scalar(
        "INSERT INTO research_source (tenant_id, kind, title, rights, content_hash)
         VALUES ($1, 'report', 'Licensed source', $2, $3) RETURNING id",
    )
    .bind(fixture.seeded.tenant_id)
    .bind(json!({"store": true, "display": true}))
    .bind(&hash)
    .fetch_one(&fixture.pg.super_pool)
    .await
    .expect("seed research source");

    let (status, body) = fixture
        .invoke(
            "research.rights_set",
            json!({
                "subject_kind": "source",
                "subject_id": source_id,
                "action": "research.extract_propose",
                "use_basis": "provider_send",
                "allowed": true,
                "territory": ["NL"],
                "attribution": "© Trial",
                "expires_at": "2030-01-01T00:00:00Z"
            }),
        )
        .await;
    assert_eq!(status, 200, "record the source grant: {body}");
    assert_eq!(output(&body)["allowed"], true);

    // The grant overrides the snapshot's provider_send:false for that action.
    let (status, body) = fixture
        .invoke(
            "research.rights_check",
            json!({
                "subject_kind": "source",
                "subject_id": source_id,
                "rights": {"provider_send": false},
                "action": "research.extract_propose",
                "use_basis": "provider_send",
                "territory": "NL",
                "attribution": "© Trial"
            }),
        )
        .await;
    assert_eq!(status, 200, "subject check: {body}");
    assert_eq!(output(&body)["allowed"], true);

    let (status, body) = fixture
        .invoke(
            "research.rights_check",
            json!({
                "subject_kind": "source",
                "subject_id": source_id,
                "rights": {"provider_send": false},
                "action": "research.extract_propose",
                "use_basis": "provider_send",
                "territory": "NL"
            }),
        )
        .await;
    assert_eq!(status, 200, "subject check without attribution: {body}");
    assert_eq!(output(&body)["allowed"], false);
    assert_eq!(output(&body)["reason"], "attribution_required");

    // Another action still reads the snapshot refusal.
    let (status, body) = fixture
        .invoke(
            "research.rights_check",
            json!({
                "subject_kind": "source",
                "subject_id": source_id,
                "rights": {"provider_send": false},
                "action": "research.appraise_draft",
                "use_basis": "provider_send",
                "territory": "NL",
                "attribution": "© Trial"
            }),
        )
        .await;
    assert_eq!(status, 200, "other action check: {body}");
    assert_eq!(output(&body)["allowed"], false);
    assert_eq!(output(&body)["reason"], "denied");

    let (status, body) = fixture
        .invoke(
            "research.rights_get",
            json!({"subject_kind": "source", "subject_id": source_id}),
        )
        .await;
    assert_eq!(status, 200, "list grants: {body}");
    let grants = output(&body)["grants"].as_array().expect("grants array");
    assert_eq!(grants.len(), 1);
    assert_eq!(grants[0]["use_basis"], "provider_send");
    assert_eq!(grants[0]["action"], "research.extract_propose");

    let (status, body) = fixture
        .invoke(
            "research.rights_set",
            json!({"use_basis": "telepathy", "allowed": true}),
        )
        .await;
    assert_eq!(status, 422, "an unknown basis is refused: {body}");

    let (status, body) = fixture
        .invoke(
            "research.rights_set",
            json!({
                "subject_kind": "evidence",
                "subject_id": Uuid::now_v7(),
                "use_basis": "store",
                "allowed": true
            }),
        )
        .await;
    assert_eq!(status, 404, "an unknown subject is not found: {body}");
}
