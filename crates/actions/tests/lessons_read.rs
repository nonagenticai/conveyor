//! #1308 (U10) P2 — the lesson reads (`lessons.list`, `lessons.get`; SPEC_V2 §7.6, §10.3).
//!
//! The list filters by state and returns the row's evidence and version; the get returns one
//! lesson by id. Another tenant's id is absent, and a role whose policy withholds
//! `lessons:read` is refused before the handler runs.

#[path = "support/mod.rs"]
mod support;

use std::collections::BTreeMap;

use conveyor_store::begin_scoped;
use serde_json::{Value, json};
use uuid::Uuid;

use conveyor_actions::{InvokeRequest, invoke, registry};
use conveyor_auth::Role;

const TOKEN: &str = "dev:alice";

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

/// One lesson row, written the way a retro writes it. A promoted lesson must name the source
/// draft promotion created and hold two independent refs (`lesson_promoted_is_sourced`), so the
/// helper inserts the governed asset too.
async fn lesson(pg: &support::Pg, seeded: &support::Seeded, statement: &str, state: &str) -> Uuid {
    let mut tx = begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scoped tx");
    let promoted = state == "promoted";
    let independent: i32 = if promoted { 2 } else { 0 };
    let asset: Option<Uuid> = if promoted {
        Some(
            sqlx::query_scalar(
                "INSERT INTO governed_asset (tenant_id, kind, key, title)
                 VALUES ($1, 'lesson_source', $2, $3) RETURNING id",
            )
            .bind(seeded.tenant_id)
            .bind(format!("lesson-{}", Uuid::now_v7().simple()))
            .bind(statement.to_owned())
            .fetch_one(&mut *tx)
            .await
            .expect("the source draft"),
        )
    } else {
        None
    };
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO lesson (tenant_id, statement, evidence, independent_count, state, source,
                             promoted_asset_id, promoted_at)
         VALUES ($1, $2, $3, $4, $5, 'propose', $6, $7) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(statement.to_owned())
    .bind(json!([{"kind": "card", "id": Uuid::now_v7()}]))
    .bind(independent)
    .bind(state.to_owned())
    .bind(asset)
    .bind(asset.map(|_| chrono::Utc::now()))
    .fetch_one(&mut *tx)
    .await
    .expect("the lesson");
    tx.commit().await.expect("commit the lesson");
    id
}

fn request(
    action: &str,
    tenant_role: Role,
    policy: conveyor_auth::ScopePolicy,
    input: Value,
) -> InvokeRequest {
    InvokeRequest {
        credential_alias: None,
        action: action.to_owned(),
        input,
        precondition: None,
        idempotency_key: None,
        approval_id: None,
        actor_id: Uuid::now_v7(),
        actor_kind: "user".to_owned(),
        role: tenant_role,
        policy,
        authority: conveyor_actions::Authority::Role,
        request_id: Some("rid-lessons".to_owned()),
        trace_id: Some("trace-lessons".to_owned()),
        depth: 0,
        app_key: "conveyor-test".to_owned(),
        usage: None::<conveyor_actions::UsageContext>,
    }
}

/// P2.1 — the list filters by state; the get returns the row with its evidence and version.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_list_filters_by_state_and_the_get_returns_the_lesson() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let promoted = lesson(&pg, &seeded, "a promoted lesson", "promoted").await;
    lesson(&pg, &seeded, "a proposed lesson", "proposed").await;
    let running = support::Running::start(&pg).await;

    let (status, body) = running
        .invoke(
            "lessons.list",
            TOKEN,
            json!({"state": "promoted", "limit": 10}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let items = output(&body)["items"].as_array().expect("items");
    assert_eq!(items.len(), 1, "only the promoted lesson: {body}");
    assert_eq!(items[0]["statement"], "a promoted lesson");
    assert_eq!(items[0]["state"], "promoted");
    assert!(
        items[0]["evidence"].is_array(),
        "the evidence travels: {body}"
    );

    let (status, body) = running
        .invoke(
            "lessons.get",
            TOKEN,
            json!({"lesson_id": promoted}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["statement"], "a promoted lesson");
    assert_eq!(output(&body)["version"], 1);
}

/// P2.2 — another tenant's id is not found, and a withheld `lessons:read` is refused.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn another_tenants_lesson_is_absent_and_a_withheld_scope_refuses() {
    let pg = support::Pg::fresh().await;
    let first = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let second = support::seed(&pg, "dev-b", "bob", "Bob").await;
    let foreign = lesson(&pg, &second, "another tenant's lesson", "promoted").await;

    let running = support::Running::start(&pg).await;
    let (status, body) = running
        .invoke(
            "lessons.get",
            TOKEN,
            json!({"lesson_id": foreign}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 404, "{body}");
    assert_eq!(body["type"], "lesson_not_found", "{body}");

    let mut overrides = BTreeMap::new();
    overrides.insert("lessons:read".to_owned(), false);
    let error = invoke(
        &pg.runtime,
        registry(),
        first.tenant,
        request(
            "lessons.list",
            Role::Viewer,
            conveyor_auth::ScopePolicy::new(overrides),
            json!({"limit": 10}),
        ),
    )
    .await
    .expect_err("the scope was withdrawn");
    assert_eq!(error.status, 403, "{}", error.detail);
    assert_eq!(error.code, "action-forbidden");
}
