//! #1388 (U9) P2 — the runbook marker and its read (`runbooks.mark`/`runbooks.list`, SPEC_V2 §9.2).
//!
//! The incident triage selects a `runbook_procedure_id`, so the desk needs to answer which
//! published procedures are runbooks. Every test drives the real handler through the registry
//! against a real Postgres: a steward marks a published procedure and the read returns it; a
//! marked draft stays invisible until it publishes, and the cursor pages the published set; a
//! role whose policy withholds either scope is refused before the handler runs.

#[path = "support/mod.rs"]
mod support;

use std::collections::BTreeMap;

use serde_json::{Value, json};
use uuid::Uuid;

use conveyor_actions::{InvokeRequest, invoke, registry};
use conveyor_auth::Role;

const TOKEN: &str = "dev:alice";

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

/// A SOP that may publish: criteria, a deterministic judge and one declared output.
fn judgeable() -> Value {
    json!({
        "acceptance_criteria": ["the result is non-empty"],
        "inspection": {"kind": "checker", "rule": "non_empty"},
        "outputs": ["result"]
    })
}

async fn create(running: &support::Running, key: &str) -> String {
    let mut input = judgeable();
    input["key"] = json!(key);
    input["title"] = json!(format!("Runbook {key}"));
    let (status, _headers, body) = running
        .invoke_full("procedures.create", TOKEN, input, None, None, None)
        .await;
    assert_eq!(status, 201, "{body}");
    output(&body)["id"]
        .as_str()
        .expect("the procedure id")
        .to_owned()
}

async fn publish(running: &support::Running, id: &str) {
    let (status, body) = running
        .invoke(
            "procedures.publish",
            TOKEN,
            json!({"procedure_id": id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
}

async fn mark(
    running: &support::Running,
    id: &str,
    runbook: bool,
) -> (u16, std::collections::HashMap<String, String>, Value) {
    running
        .invoke_full(
            "runbooks.mark",
            TOKEN,
            json!({"procedure_id": id, "runbook": runbook}),
            None,
            None,
            None,
        )
        .await
}

async fn list(running: &support::Running, input: Value) -> (u16, Value) {
    running
        .invoke("runbooks.list", TOKEN, input, None, None, None)
        .await
}

fn ids(body: &Value) -> Vec<String> {
    output(body)["items"]
        .as_array()
        .expect("items")
        .iter()
        .map(|row| row["id"].as_str().expect("id").to_owned())
        .collect()
}

fn request(
    action: &str,
    input: Value,
    role: Role,
    policy: conveyor_auth::ScopePolicy,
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
        role,
        policy,
        authority: conveyor_actions::Authority::Role,
        request_id: Some("rid-runbooks".to_owned()),
        trace_id: Some("trace-runbooks".to_owned()),
        depth: 0,
        app_key: "conveyor-test".to_owned(),
        usage: None::<conveyor_actions::UsageContext>,
    }
}

/// P2.1 — a steward marks a published procedure; the output and the read carry the marker.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_steward_marks_a_published_procedure_a_runbook() {
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;
    let id = create(&running, "rb-marked").await;
    publish(&running, &id).await;

    let (status, headers, body) = mark(&running, &id, true).await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(
        output(&body)["runbook"],
        json!(true),
        "the marked row's output carries the marker: {body}"
    );
    let etag = headers
        .get("etag")
        .cloned()
        .expect("a marked row carries its lock version as the ETag");

    // Marking again with the value the row already carries changes nothing: the row is
    // idempotent in effect, not just in retry, so its ETag does not move.
    let (status, headers, _body) = mark(&running, &id, true).await;
    assert_eq!(status, 200);
    assert_eq!(
        headers.get("etag").cloned(),
        Some(etag),
        "a repeated mark must not bump lock_version"
    );

    let (status, body) = list(&running, json!({"limit": 10})).await;
    assert_eq!(status, 200, "{body}");
    let items = output(&body)["items"].as_array().expect("items");
    assert_eq!(items.len(), 1, "the published runbook is listed: {body}");
    assert_eq!(items[0]["id"], json!(id));
    assert_eq!(items[0]["runbook"], json!(true));
}

/// P2.2 — only published runbooks are listed; a marked draft appears after its publish; the
/// cursor pages the published set.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn only_published_runbooks_are_listed_and_the_cursor_pages() {
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let draft = create(&running, "rb-draft").await;
    let (status, _headers, body) = mark(&running, &draft, true).await;
    assert_eq!(status, 200, "a draft may be marked: {body}");
    assert_eq!(output(&body)["runbook"], json!(true));

    let (status, body) = list(&running, json!({"limit": 10})).await;
    assert_eq!(status, 200, "{body}");
    assert!(
        ids(&body).is_empty(),
        "a marked draft is not a runbook the triage may select: {body}"
    );

    publish(&running, &draft).await;
    let (status, body) = list(&running, json!({"limit": 10})).await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(
        ids(&body),
        vec![draft.clone()],
        "publishing the marked draft makes it a runbook: {body}"
    );

    // A second published runbook, then two one-row pages: the union is both rows and the
    // cursor is the [created_at, id] pair the first page handed back.
    let second = create(&running, "rb-second").await;
    publish(&running, &second).await;
    let (status, _headers, _body) = mark(&running, &second, true).await;
    assert_eq!(status, 200);

    let (status, body) = list(&running, json!({"limit": 1})).await;
    assert_eq!(status, 200, "{body}");
    let first_page = ids(&body);
    assert_eq!(first_page.len(), 1);
    let cursor = output(&body)["next_cursor"]
        .as_str()
        .expect("a next cursor")
        .to_owned();
    let (status, body) = list(&running, json!({"limit": 1, "cursor": cursor})).await;
    assert_eq!(status, 200, "{body}");
    let second_page = ids(&body);
    assert_eq!(
        second_page.len(),
        1,
        "the second page holds the other row: {body}"
    );
    let mut seen = first_page;
    seen.extend(second_page);
    seen.sort();
    let mut expected = vec![draft, second];
    expected.sort();
    assert_eq!(seen, expected, "both published runbooks are reachable");
}

/// P2.3 — each scope's withdrawal refuses its action before the handler runs.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_marker_and_the_read_are_refused_without_their_scope() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    // A member holds both scopes by default; the tenant's policy row withdraws one.
    let mut write = BTreeMap::new();
    write.insert("processes:write".to_owned(), false);
    let error = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            "runbooks.mark",
            json!({}),
            Role::Member,
            conveyor_auth::ScopePolicy::new(write),
        ),
    )
    .await
    .expect_err("processes:write was withdrawn");
    assert_eq!(error.status, 403, "{}", error.detail);
    assert_eq!(error.code, "action-forbidden");

    let mut read = BTreeMap::new();
    read.insert("processes:read".to_owned(), false);
    let error = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            "runbooks.list",
            json!({"limit": 10}),
            Role::Member,
            conveyor_auth::ScopePolicy::new(read),
        ),
    )
    .await
    .expect_err("processes:read was withdrawn");
    assert_eq!(error.status, 403, "{}", error.detail);
    assert_eq!(error.code, "action-forbidden");
}
