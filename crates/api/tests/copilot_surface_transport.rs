// @verify=SURFACE-CAPS.2.1 — missing_or_malformed_action_timestamp_is_refused
// @verify=SURFACE-CAPS.2.2 — stale_or_future_action_timestamp_is_refused
// @verify=SURFACE-CAPS.3.1 — undeclared_context_key_is_refused
// @verify=SURFACE-CAPS.3.2 — context_values_are_bounded_and_redacted
// @verify=SURFACE-CAPS.5.1 — replayed_action_nonce_is_refused
// @verify=SURFACE-CAPS.5.2 — distinct_action_nonces_pass_and_expired_are_pruned
// @verify=SURFACE-CAPS.6.1 — undeclared_context_key_refused_in_every_dispatch_branch
// @verify=SURFACE-CAPS.6.2 — context_values_are_bounded_and_redacted_everywhere
// @verify=SURFACE-CAPS.6.3 — context_refusal_is_audited_without_raw_value
// @verify=SURFACE-CAPS.7.2 — openapi_documents_409_and_required_timestamp
// @verify=SURFACE-CAPS.8.1 — concurrent_same_nonce_dispatches_once_and_cross_tenant_is_isolated
// @verify=SURFACE-CAPS.8.2 — retried_nonce_after_committed_decision_invokes_once_and_audits
// @verify=SURFACE-CAPS.9.1 — context_over_total_size_or_depth_is_refused_before_hydration
// @verify=SURFACE-CAPS.9.2 — ownerless_conversation_surface_action_requires_explicit_policy
// @verify=SURFACE-CAPS.9.3 — feedback_turn_body_uses_declared_keys_only
//! S2 2.2 — the conversation surface transport.
//!
//! Proves the pointer-not-snapshot rule end to end: a turn whose scripted model calls
//! `surfaces.show` stores only the `SurfaceRef` pointer in the assistant turn's meta (no
//! components, no data model), `GET /api/copilot/conversations/{id}/surface` re-emits the A2UI
//! document from the live rows (a row edit between two GETs changes the document), a forged
//! event or component id is refused `422 unknown_surface_action` with no effect, each declared
//! event dispatches through the static `(kind, event)` table (`intake.submit` invokes
//! `project_requests.update` for the surface's subject, `open` returns the server-emitted route,
//! `approve`/`reject`/`answer` invoke `approvals.decide` as the signed-in principal), and
//! `surfaces.show` itself validates its
//! vocabulary and the subject row.
//!
//! `cargo test -p conveyor-api --test copilot_surface_transport`.

use crate::copilot;

use std::collections::BTreeSet;

use reqwest::Method;
use serde_json::{Value, json};
use uuid::Uuid;

use conveyor_domain::TenantId;

use copilot::support;

const TOKEN: &str = "dev:alice";

async fn insert_project_request(pg: &support::Pg, tenant: Uuid, objective: &str) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO project_request
             (tenant_id, external_ref, external_origin, payload, objective, size_estimate,
              complexity, autonomy, outputs, stage)
         VALUES ($1, $2, 'test', '{}'::jsonb, $3, 'm', 'moderate', 'approval', $4, 'clarifying')
         RETURNING id",
    )
    .bind(tenant)
    .bind(format!("REQ-{}", Uuid::now_v7().simple()))
    .bind(objective)
    .bind(json!([
        {"title": "Business case", "note": "one page"},
        "Delivery plan"
    ]))
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert project_request")
}

async fn insert_project(pg: &support::Pg, tenant: Uuid, name: &str) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name, description)
         VALUES ($1, $2, $3, 'A project the surface renders')
         RETURNING id",
    )
    .bind(tenant)
    .bind(format!("PRJ-{}", Uuid::now_v7().simple()))
    .bind(name)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert project")
}

async fn insert_programme(pg: &support::Pg, tenant: Uuid, name: &str, status: &str) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO programme (tenant_id, name, status) VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(tenant)
    .bind(name)
    .bind(status)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert programme")
}

async fn insert_programme_project(
    pg: &support::Pg,
    tenant: Uuid,
    programme_id: Uuid,
    name: &str,
    status: &str,
) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name, description, programme_id, status)
         VALUES ($1, $2, $3, 'A project of the programme', $4, $5)
         RETURNING id",
    )
    .bind(tenant)
    .bind(format!("PRJ-{}", Uuid::now_v7().simple()))
    .bind(name)
    .bind(programme_id)
    .bind(status)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert programme project")
}

async fn insert_linked_project_request(
    pg: &support::Pg,
    tenant: Uuid,
    objective: &str,
    project_id: Uuid,
) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO project_request
             (tenant_id, external_ref, external_origin, payload, objective, size_estimate,
              complexity, autonomy, outputs, stage, project_id)
         VALUES ($1, $2, 'test', '{}'::jsonb, $3, 'm', 'moderate', 'approval', '[]'::jsonb,
                 'clarifying', $4)
         RETURNING id",
    )
    .bind(tenant)
    .bind(format!("REQ-{}", Uuid::now_v7().simple()))
    .bind(objective)
    .bind(project_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert linked project_request")
}

async fn insert_governed_asset(
    pg: &support::Pg,
    tenant: Uuid,
    title: &str,
    project_id: Option<Uuid>,
    request_id: Option<Uuid>,
) -> Uuid {
    let links = match request_id {
        Some(request_id) => json!({"project_request_id": request_id.to_string()}),
        None => json!({}),
    };
    sqlx::query_scalar(
        "INSERT INTO governed_asset (tenant_id, kind, key, title, body, status, project_id, links)
         VALUES ($1, 'charter', $2, $3, 'Asset body', 'approved', $4, $5)
         RETURNING id",
    )
    .bind(tenant)
    .bind(format!("asset-{}", Uuid::now_v7().simple()))
    .bind(title)
    .bind(project_id)
    .bind(links)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert governed asset")
}

async fn insert_approval(pg: &support::Pg, tenant: Uuid, meta: Value) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO approval (tenant_id, gate, kind, status, required_decisions, meta)
         VALUES ($1, 'portal.definition', 'project_request.definition', 'pending', 1, $2)
         RETURNING id",
    )
    .bind(tenant)
    .bind(meta)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert approval")
}

async fn insert_clarify_approval(
    pg: &support::Pg,
    tenant: Uuid,
    request_id: Uuid,
    missing_fields: Value,
    description: &str,
) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO approval (tenant_id, gate, kind, status, required_decisions, meta)
         VALUES ($1, 'project_request.clarify', 'project_request.clarify', 'pending', 1, $2)
         RETURNING id",
    )
    .bind(tenant)
    .bind(json!({
        "requires_answer": true,
        "project_request_id": request_id.to_string(),
        "missing_fields": missing_fields,
        "description": description,
        "target": format!("project_request:{request_id}"),
    }))
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert clarification approval")
}

async fn conversation_with_subject(
    running: &support::Running,
    token: &str,
    subject_kind: &str,
    subject_id: Uuid,
) -> Uuid {
    let (status, body) = running
        .http(
            Method::POST,
            "/api/copilot/conversations",
            Some(token),
            &[],
            Some(json!({ "subject_kind": subject_kind, "subject_id": subject_id })),
        )
        .await;
    assert_eq!(status, 201, "create conversation: {body}");
    Uuid::parse_str(body["id"].as_str().expect("id")).expect("uuid")
}

/// Run a turn whose model calls `surfaces.show` for `(kind, subject_kind, subject_id)` and then
/// answers with text. Returns the terminal turn response and the expected surface id.
async fn show_surface(
    running: &support::Running,
    model: &copilot::Model,
    token: &str,
    conversation: Uuid,
    kind: &str,
    subject_kind: &str,
    subject_id: Uuid,
) -> (Value, String) {
    model.tool_call(
        "surfaces_show",
        json!({"kind": kind, "subject_kind": subject_kind, "subject_id": subject_id}),
    );
    model.text("Here is the surface.");
    let (status, body) = copilot::turn(running, token, conversation, "show it").await;
    assert_eq!(status, 201, "turn showing the surface: {body}");
    assert_eq!(body["turn"]["meta"]["status"], "completed", "{body}");
    let surface_id = format!("{kind}:{subject_kind}:{subject_id}");
    (body, surface_id)
}

async fn get_surface(running: &support::Running, token: &str, conversation: Uuid) -> (u16, Value) {
    running
        .http(
            Method::GET,
            &format!("/api/copilot/conversations/{conversation}/surface"),
            Some(token),
            &[],
            None,
        )
        .await
}

/// A fresh UTC ISO-8601 timestamp for a surface action payload.
fn fresh_timestamp() -> String {
    chrono::Utc::now().to_rfc3339_opts(chrono::SecondsFormat::Millis, true)
}

/// A timestamp offset from now by `seconds` (negative for the past).
fn timestamp_offset(seconds: i64) -> String {
    (chrono::Utc::now() + chrono::Duration::seconds(seconds))
        .to_rfc3339_opts(chrono::SecondsFormat::Millis, true)
}

/// POST a surface action, injecting a fresh timestamp when the test payload omits one (the
/// timestamp-refusal tests use [`post_action_exact`] so they can omit or corrupt it).
async fn post_action(
    running: &support::Running,
    token: &str,
    conversation: Uuid,
    mut body: Value,
) -> (u16, Value) {
    if let Some(object) = body.as_object_mut()
        && !object.contains_key("timestamp")
    {
        object.insert("timestamp".to_owned(), Value::String(fresh_timestamp()));
    }
    post_action_exact(running, token, conversation, body).await
}

/// POST a surface action body verbatim (no timestamp injection).
async fn post_action_exact(
    running: &support::Running,
    token: &str,
    conversation: Uuid,
    body: Value,
) -> (u16, Value) {
    running
        .http(
            Method::POST,
            &format!("/api/copilot/conversations/{conversation}/surface/actions"),
            Some(token),
            &[],
            Some(body),
        )
        .await
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_surfaces_show_turn_stores_only_the_pointer_and_hydrates_live_rows() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let model = copilot::Model::start().await;
    let running = copilot::boot(&pg, &model).await;

    let request_id =
        insert_project_request(&pg, seeded.tenant_id, "Launch the customer portal").await;
    let conversation =
        conversation_with_subject(&running, TOKEN, "project_request", request_id).await;
    let (turn, surface_id) = show_surface(
        &running,
        &model,
        TOKEN,
        conversation,
        "intake",
        "project_request",
        request_id,
    )
    .await;

    // (a) the terminal meta stores the pointer only.
    let meta = &turn["turn"]["meta"];
    assert_eq!(
        meta["surface"],
        json!({
            "surface_id": surface_id,
            "kind": "intake",
            "subject_kind": "project_request",
            "subject_id": request_id,
        }),
        "the terminal meta records the pointer: {meta}"
    );
    let meta_text = meta.to_string();
    assert!(
        !meta_text.contains("createSurface"),
        "the document is never stored on the turn: {meta}"
    );
    assert!(
        !meta_text.contains("components"),
        "no components in the turn meta: {meta}"
    );
    assert!(
        !meta_text.contains("dataModel"),
        "no data model in the turn meta: {meta}"
    );
    let tool_calls = meta["tool_calls"].as_array().expect("tool calls");
    assert!(
        tool_calls
            .iter()
            .any(|call| call["action"] == "surfaces.show" && call["outcome"] == "ok"),
        "{tool_calls:?}"
    );
    assert_eq!(
        copilot::invocations(&pg, seeded.tenant_id, "surfaces.show").await,
        1
    );

    // GET hydrates from the live project_request row.
    let (status, surface) = get_surface(&running, TOKEN, conversation).await;
    assert_eq!(status, 200, "{surface}");
    assert_eq!(surface["surface"]["surface_id"], surface_id, "{surface}");
    assert_eq!(surface["surface"]["kind"], "intake", "{surface}");
    assert_eq!(
        surface["surface"]["subject_kind"], "project_request",
        "{surface}"
    );
    assert_eq!(
        surface["surface"]["subject_id"],
        json!(request_id),
        "{surface}"
    );
    let document = &surface["surface"]["document"];
    assert_eq!(
        document["createSurface"]["surfaceId"], surface_id,
        "{document}"
    );
    assert_eq!(
        document["createSurface"]["dataModel"]["objective"], "Launch the customer portal",
        "{document}"
    );
    assert_eq!(
        document["createSurface"]["dataModel"]["stage"], "clarifying",
        "{document}"
    );
    assert_eq!(
        document["createSurface"]["dataModel"]["size_estimate"],
        json!(["m"]),
        "{document}"
    );
    assert_eq!(
        document["createSurface"]["dataModel"]["outputs"][0]["name"], "Business case",
        "{document}"
    );
    let components = document["createSurface"]["components"]
        .as_array()
        .expect("components");
    assert!(
        components
            .iter()
            .any(|c| c["id"] == "submit" && c["component"] == "Button"),
        "{components:?}"
    );

    // (b) a live row edit between two GETs changes the hydrated document.
    sqlx::query("UPDATE project_request SET objective = $2, stage = 'scoping' WHERE id = $1")
        .bind(request_id)
        .bind("Launch the customer portal v2")
        .execute(&pg.super_pool)
        .await
        .expect("edit the project request");
    let (status, changed) = get_surface(&running, TOKEN, conversation).await;
    assert_eq!(status, 200, "{changed}");
    let changed_document = &changed["surface"]["document"];
    assert_eq!(
        changed_document["createSurface"]["dataModel"]["objective"],
        "Launch the customer portal v2",
        "{changed_document}"
    );
    assert_eq!(
        changed_document["createSurface"]["dataModel"]["stage"], "scoping",
        "{changed_document}"
    );
    assert_ne!(
        changed["surface"]["document"], surface["surface"]["document"],
        "the document follows the live rows, not a stored snapshot"
    );

    // Another user's conversation is the same 404 as a missing one.
    copilot::member(&pg, seeded.tenant_id, "dave", "admin").await;
    let (status, other) = get_surface(&running, "dev:dave", conversation).await;
    assert_eq!(status, 404, "another user's conversation is a 404: {other}");

    // A conversation that showed no surface answers `{"surface": null}` (200).
    let empty = copilot::conversation(&running, TOKEN).await;
    let (status, none) = get_surface(&running, TOKEN, empty).await;
    assert_eq!(status, 200, "{none}");
    assert!(
        none["surface"].is_null(),
        "no surface yet is null, not an error: {none}"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_forged_surface_event_is_refused_without_effect() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let model = copilot::Model::start().await;
    let running = copilot::boot(&pg, &model).await;

    let request_id = insert_project_request(&pg, seeded.tenant_id, "Launch the portal").await;
    let conversation =
        conversation_with_subject(&running, TOKEN, "project_request", request_id).await;
    let (_turn, surface_id) = show_surface(
        &running,
        &model,
        TOKEN,
        conversation,
        "intake",
        "project_request",
        request_id,
    )
    .await;

    let turns_before = copilot::turns(&running, TOKEN, conversation).await["items"]
        .as_array()
        .expect("items")
        .len();
    let hits_before = model.hits();

    // An undeclared event name on a real button.
    let (status, body) = post_action(
        &running,
        TOKEN,
        conversation,
        json!({
            "surface_id": surface_id,
            "name": "delete",
            "source_component_id": "submit",
            "context": {}
        }),
    )
    .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], "unknown_surface_action", "{body}");

    // A declared event name on a component that does not exist.
    let (status, body) = post_action(
        &running,
        TOKEN,
        conversation,
        json!({
            "surface_id": surface_id,
            "name": "submit",
            "source_component_id": "nope",
            "context": {}
        }),
    )
    .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], "unknown_surface_action", "{body}");

    // A declared event name on a non-Button component.
    let (status, body) = post_action(
        &running,
        TOKEN,
        conversation,
        json!({
            "surface_id": surface_id,
            "name": "submit",
            "source_component_id": "objective",
            "context": {}
        }),
    )
    .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], "unknown_surface_action", "{body}");

    // The right button id but the wrong event name.
    let (status, body) = post_action(
        &running,
        TOKEN,
        conversation,
        json!({
            "surface_id": surface_id,
            "name": "approve",
            "source_component_id": "submit",
            "context": {}
        }),
    )
    .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], "unknown_surface_action", "{body}");

    // A stale/foreign surface id.
    let (status, body) = post_action(
        &running,
        TOKEN,
        conversation,
        json!({
            "surface_id": format!("intake:project_request:{}", Uuid::now_v7()),
            "name": "submit",
            "source_component_id": "submit",
            "context": {}
        }),
    )
    .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], "surface_mismatch", "{body}");

    // A non-object context.
    let (status, body) = post_action(
        &running,
        TOKEN,
        conversation,
        json!({
            "surface_id": surface_id,
            "name": "submit",
            "source_component_id": "submit",
            "context": []
        }),
    )
    .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], "invalid_context", "{body}");

    // No effect: no turn appended, no model call, no approval decision.
    let turns_after = copilot::turns(&running, TOKEN, conversation).await["items"]
        .as_array()
        .expect("items")
        .len();
    assert_eq!(turns_after, turns_before, "a refused event appends no turn");
    assert_eq!(model.hits(), hits_before, "a refused event calls no model");
    assert_eq!(
        copilot::invocations(&pg, seeded.tenant_id, "approvals.decide").await,
        0
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_valid_submit_action_updates_the_request_without_a_turn() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let model = copilot::Model::start().await;
    let running = copilot::boot(&pg, &model).await;

    let request_id = insert_project_request(&pg, seeded.tenant_id, "Launch the portal").await;
    let conversation =
        conversation_with_subject(&running, TOKEN, "project_request", request_id).await;
    let (_turn, surface_id) = show_surface(
        &running,
        &model,
        TOKEN,
        conversation,
        "intake",
        "project_request",
        request_id,
    )
    .await;

    let turns_before = copilot::turns(&running, TOKEN, conversation).await["items"]
        .as_array()
        .expect("items")
        .len();
    let hits_before = model.hits();

    let (status, body) = post_action(
        &running,
        TOKEN,
        conversation,
        json!({
            "surface_id": surface_id,
            "name": "submit",
            "source_component_id": "submit",
            "context": {
                "objective": "Launch the portal v2",
                "size_estimate": ["l"],
                "complexity": ["moderate"],
                "autonomy": ["approval"],
                "outputs": [{"name": "Business case", "selected": true}],
                "stage": "clarifying"
            }
        }),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["result"], "decision", "{body}");
    assert_eq!(body["action"], "submit", "{body}");
    let updated = &body["project_request"];
    assert_eq!(updated["id"], request_id.to_string(), "{body}");
    assert_eq!(updated["objective"], "Launch the portal v2", "{body}");
    assert_eq!(updated["size_estimate"], "l", "{body}");
    assert_eq!(updated["complexity"], "moderate", "{body}");
    assert_eq!(updated["autonomy"], "approval", "{body}");
    assert_eq!(updated["stage"], "proposed", "{body}");
    assert_eq!(
        updated["outputs"],
        json!([{"title": "Business case", "note": "one page"}]),
        "the submit keeps the note the live output already held: {body}"
    );

    // The submit is a `project_requests.update` invocation, not a chat turn: no turn is
    // appended and the model is never called.
    let page = copilot::turns(&running, TOKEN, conversation).await;
    let items = page["items"].as_array().expect("items");
    assert_eq!(
        items.len(),
        turns_before,
        "the submit action appends no user turn: {page}"
    );
    assert_eq!(
        model.hits(),
        hits_before,
        "the submit action calls no model"
    );

    // The surface re-hydrates from the live row, not a snapshot.
    let (status, surface) = get_surface(&running, TOKEN, conversation).await;
    assert_eq!(status, 200, "{surface}");
    let document = surface["surface"]["document"].to_string();
    assert!(
        document.contains("Launch the portal v2"),
        "the hydrated intake carries the updated objective: {surface}"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_stale_intake_submit_is_refused_412_and_keeps_the_concurrent_edit() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let model = copilot::Model::start().await;
    let running = copilot::boot(&pg, &model).await;

    let request_id = insert_project_request(&pg, seeded.tenant_id, "Launch the portal").await;
    let conversation =
        conversation_with_subject(&running, TOKEN, "project_request", request_id).await;
    let (_turn, surface_id) = show_surface(
        &running,
        &model,
        TOKEN,
        conversation,
        "intake",
        "project_request",
        request_id,
    )
    .await;
    let hits_before = model.hits();
    let turns_before = copilot::turns(&running, TOKEN, conversation).await["items"]
        .as_array()
        .expect("items")
        .len();

    // A concurrent writer holds the row updated (uncommitted): the action's surface dispatch
    // reads the live row at version 1, and `project_requests.update` blocks on the row before
    // its `WHERE version = 1` re-check sees the committed version 2.
    let mut lock_tx = pg
        .super_pool
        .begin()
        .await
        .expect("begin the lock transaction");
    sqlx::query(
        "UPDATE project_request SET objective = $3, version = version + 1
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(request_id)
    .bind("Concurrent edit")
    .execute(&mut *lock_tx)
    .await
    .expect("hold the row lock and stage the concurrent edit");

    let url = format!(
        "{}/api/copilot/conversations/{conversation}/surface/actions",
        running.base()
    );
    let timestamp = fresh_timestamp();
    let action = tokio::spawn(async move {
        let response = reqwest::Client::new()
            .post(url)
            .header("authorization", format!("Bearer {TOKEN}"))
            .header("accept", "application/json")
            .json(&json!({
                "surface_id": surface_id,
                "name": "submit",
                "source_component_id": "submit",
                "context": {
                    "objective": "Stale submit",
                    "size_estimate": ["l"],
                    "complexity": ["moderate"],
                    "autonomy": ["approval"],
                    "outputs": [{"name": "Business case", "selected": true}],
                    "stage": "clarifying"
                },
                "timestamp": timestamp
            }))
            .send()
            .await
            .expect("post the surface action");
        let status = response.status().as_u16();
        let bytes = response.bytes().await.expect("response body");
        let body: Value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
        (status, body)
    });

    // Bounded wait until the action's UPDATE is visibly blocked behind the held row lock (scoped
    // to this test database so parallel test databases cannot satisfy the probe).
    let mut blocked = false;
    for _ in 0..1000 {
        let waiting: i64 = sqlx::query_scalar(
            "SELECT count(*)
               FROM pg_locks l
               JOIN pg_stat_activity a ON a.pid = l.pid
              WHERE NOT l.granted
                AND a.datname = current_database()",
        )
        .fetch_one(&pg.super_pool)
        .await
        .expect("inspect pg_locks");
        if waiting > 0 {
            blocked = true;
            break;
        }
        tokio::time::sleep(std::time::Duration::from_millis(10)).await;
    }
    assert!(
        blocked,
        "the submit's update should block behind the held row lock"
    );

    lock_tx.commit().await.expect("commit the concurrent edit");
    let (status, body) = action.await.expect("join the surface action");
    assert_eq!(status, 412, "{body}");
    assert_eq!(body["type"], "precondition-failed", "{body}");
    assert!(
        body["detail"]
            .as_str()
            .unwrap_or_default()
            .contains("version 2"),
        "the refusal names the version the row moved to: {body}"
    );

    // The stale submit wrote nothing, appended no turn and called no model.
    let (objective, version): (Option<String>, i64) = sqlx::query_as(
        "SELECT objective, version FROM project_request WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(request_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("read the request after the stale submit");
    assert_eq!(objective.as_deref(), Some("Concurrent edit"));
    assert_eq!(
        version, 2,
        "the stale submit did not bump the version again"
    );
    let turns_after = copilot::turns(&running, TOKEN, conversation).await["items"]
        .as_array()
        .expect("items")
        .len();
    assert_eq!(
        turns_after, turns_before,
        "a stale surface action appends no turn"
    );
    assert_eq!(model.hits(), hits_before, "a stale action calls no model");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_open_action_returns_the_server_emitted_route() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let model = copilot::Model::start().await;
    let running = copilot::boot(&pg, &model).await;

    let project_id = insert_project(&pg, seeded.tenant_id, "Portal").await;
    let conversation = conversation_with_subject(&running, TOKEN, "project", project_id).await;
    let (_turn, surface_id) = show_surface(
        &running,
        &model,
        TOKEN,
        conversation,
        "progress",
        "project",
        project_id,
    )
    .await;

    let expected_route = format!("/projects/{project_id}");
    let (status, body) = post_action(
        &running,
        TOKEN,
        conversation,
        json!({
            "surface_id": surface_id,
            "name": "open",
            "source_component_id": "open",
            "context": {}
        }),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["result"], "route", "{body}");
    assert_eq!(body["route"], expected_route, "{body}");

    // A client-supplied url that is neither a relative route nor https is refused...
    let (status, body) = post_action(
        &running,
        TOKEN,
        conversation,
        json!({
            "surface_id": surface_id,
            "name": "open",
            "source_component_id": "open",
            "context": {"url": "javascript:alert(1)"}
        }),
    )
    .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], "invalid_context", "{body}");

    // The backslash variant `/\host` browsers normalise to `//host` is refused too.
    let (status, body) = post_action(
        &running,
        TOKEN,
        conversation,
        json!({
            "surface_id": surface_id,
            "name": "open",
            "source_component_id": "open",
            "context": {"url": "/\\evil.example/x"}
        }),
    )
    .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], "invalid_context", "{body}");

    // ... and the route returned is always the server-emitted button's, never the client's.
    let (status, body) = post_action(
        &running,
        TOKEN,
        conversation,
        json!({
            "surface_id": surface_id,
            "name": "open",
            "source_component_id": "open",
            "context": {"url": "/somewhere/else"}
        }),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["route"], expected_route, "{body}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn approve_reject_and_answer_surface_actions_decide_through_approvals_decide() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let model = copilot::Model::start().await;
    let running = copilot::boot(&pg, &model).await;

    // approve
    let approval_id = insert_approval(
        &pg,
        seeded.tenant_id,
        json!({"description": "Approve the portal definition"}),
    )
    .await;
    let conversation = conversation_with_subject(&running, TOKEN, "approval", approval_id).await;
    let (turn, surface_id) = show_surface(
        &running,
        &model,
        TOKEN,
        conversation,
        "approval",
        "approval",
        approval_id,
    )
    .await;
    assert_eq!(
        turn["turn"]["meta"]["surface"]["surface_id"], surface_id,
        "{turn}"
    );
    let (status, hydrated) = get_surface(&running, TOKEN, conversation).await;
    assert_eq!(status, 200, "{hydrated}");
    assert!(
        hydrated["surface"]["document"]
            .to_string()
            .contains("Approve the portal definition"),
        "{hydrated}"
    );

    // A malformed approval id is refused before any invocation.
    let (status, body) = post_action(
        &running,
        TOKEN,
        conversation,
        json!({
            "surface_id": surface_id,
            "name": "approve",
            "source_component_id": "approve",
            "context": {"approval_id": "not-a-uuid"}
        }),
    )
    .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], "invalid_context", "{body}");

    // A client-supplied approval id that differs from the approval the surface displays is
    // refused too: the server takes the id from the re-emitted button's declared context.
    let (status, body) = post_action(
        &running,
        TOKEN,
        conversation,
        json!({
            "surface_id": surface_id,
            "name": "approve",
            "source_component_id": "approve",
            "context": {"approval_id": Uuid::now_v7().to_string()}
        }),
    )
    .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], "invalid_context", "{body}");
    assert_eq!(
        copilot::invocations(&pg, seeded.tenant_id, "approvals.decide").await,
        0
    );
    let still_pending: String = sqlx::query_scalar("SELECT status FROM approval WHERE id = $1")
        .bind(approval_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("approval status");
    assert_eq!(
        still_pending, "pending",
        "a refused mismatch decides nothing"
    );

    let (status, body) = post_action(
        &running,
        TOKEN,
        conversation,
        json!({
            "surface_id": surface_id,
            "name": "approve",
            "source_component_id": "approve",
            "context": {
                "approval_id": approval_id.to_string(),
                "kind": "project_request.definition"
            }
        }),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["result"], "decision", "{body}");
    assert_eq!(
        body["approval"]["id"],
        json!(approval_id.to_string()),
        "{body}"
    );
    assert_eq!(body["approval"]["status"], "approved", "{body}");
    let db_status: String = sqlx::query_scalar("SELECT status FROM approval WHERE id = $1")
        .bind(approval_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("approval status");
    assert_eq!(db_status, "approved");
    let approver: Uuid =
        sqlx::query_scalar("SELECT approver_id FROM approval_decision WHERE approval_id = $1")
            .bind(approval_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("approval decision");
    assert_eq!(
        approver, seeded.user_id,
        "decided as the signed-in principal"
    );
    assert_eq!(
        copilot::invocations(&pg, seeded.tenant_id, "approvals.decide").await,
        1
    );

    // reject
    let rejected_id = insert_approval(
        &pg,
        seeded.tenant_id,
        json!({"description": "Approve the alternate scope"}),
    )
    .await;
    let rejected_conversation =
        conversation_with_subject(&running, TOKEN, "approval", rejected_id).await;
    let (_turn, rejected_surface) = show_surface(
        &running,
        &model,
        TOKEN,
        rejected_conversation,
        "approval",
        "approval",
        rejected_id,
    )
    .await;
    let (status, body) = post_action(
        &running,
        TOKEN,
        rejected_conversation,
        json!({
            "surface_id": rejected_surface,
            "name": "reject",
            "source_component_id": "reject",
            // No client approval_id: the server uses the approval the button declares.
            "context": {}
        }),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["result"], "decision", "{body}");
    assert_eq!(body["approval"]["status"], "rejected", "{body}");

    // question answer -> approvals.decide with the answer as the note
    let question_id = insert_approval(
        &pg,
        seeded.tenant_id,
        json!({
            "description": "What is the approved budget?",
            "requires_answer": true
        }),
    )
    .await;
    let question_conversation =
        conversation_with_subject(&running, TOKEN, "approval", question_id).await;
    let (_turn, question_surface) = show_surface(
        &running,
        &model,
        TOKEN,
        question_conversation,
        "question",
        "approval",
        question_id,
    )
    .await;
    let (status, hydrated) = get_surface(&running, TOKEN, question_conversation).await;
    assert_eq!(status, 200, "{hydrated}");
    assert!(
        hydrated["surface"]["document"]
            .to_string()
            .contains("What is the approved budget?"),
        "{hydrated}"
    );
    let (status, body) = post_action(
        &running,
        TOKEN,
        question_conversation,
        json!({
            "surface_id": question_surface,
            "name": "answer",
            "source_component_id": "answer",
            "context": {"answer": "500k"}
        }),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["result"], "decision", "{body}");
    assert_eq!(body["approval"]["status"], "approved", "{body}");
    let note: String =
        sqlx::query_scalar("SELECT note FROM approval_decision WHERE approval_id = $1")
            .bind(question_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("decision note");
    assert_eq!(note, "500k");
    assert_eq!(
        copilot::invocations(&pg, seeded.tenant_id, "approvals.decide").await,
        3
    );
}

/// Anchor #4725: an approved change covers the ids its question names, so the canvas does not offer
/// a pending `change` gate without that question. It says why, and names a new gate only where one
/// helps: a new gate does not resume a waiting run.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_change_gate_without_its_question_is_not_offered_on_the_canvas() {
    const MISSING: &str = "The question of this gate is missing, so it cannot be decided here.";
    const NEXT: &str = "Request a new gate for the same change with a description.";
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let model = copilot::Model::start().await;
    let running = copilot::boot(&pg, &model).await;
    let project = insert_project(&pg, seeded.tenant_id, "Gated project").await;
    let run: Uuid = sqlx::query_scalar(
        "INSERT INTO run (tenant_id, project_id, status)
         VALUES ($1, $2, 'waiting_approval') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(project)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the waiting run");

    let asked = json!({"description": "Approve the scope move."});
    for (surface, gate, run_id, meta, offered, next) in [
        ("approval", "change", None, json!({}), false, true),
        (
            "approval",
            "change",
            Some(run),
            json!({"description": " \n"}),
            false,
            false,
        ),
        ("question", "change", None, json!({}), false, true),
        ("approval", "change", None, asked.clone(), true, false),
        ("question", "change", None, asked, true, false),
        ("approval", "charter", None, json!({}), true, false),
    ] {
        let case = format!("{surface} card, {gate} gate, run {run_id:?}, {meta}");
        let approval_id: Uuid = sqlx::query_scalar(
            "INSERT INTO approval
                 (tenant_id, project_id, run_id, gate, kind, status, required_decisions, meta)
             VALUES ($1, $2, $3, $4, 'pm', 'pending', 1, $5)
             RETURNING id",
        )
        .bind(seeded.tenant_id)
        .bind(project)
        .bind(run_id)
        .bind(gate)
        .bind(&meta)
        .fetch_one(&pg.super_pool)
        .await
        .expect("insert the gate");
        let conversation =
            conversation_with_subject(&running, TOKEN, "approval", approval_id).await;
        let (_turn, surface_id) = show_surface(
            &running,
            &model,
            TOKEN,
            conversation,
            surface,
            "approval",
            approval_id,
        )
        .await;
        let (status, hydrated) = get_surface(&running, TOKEN, conversation).await;
        assert_eq!(status, 200, "{case}: {hydrated}");
        let document = &hydrated["surface"]["document"];
        let shown = document.to_string();
        assert_eq!(shown.contains(MISSING), !offered, "{case}: {shown}");
        assert_eq!(shown.contains(NEXT), next, "{case}: {shown}");
        let events: Vec<&str> = document["createSurface"]["components"]
            .as_array()
            .expect("components")
            .iter()
            .filter_map(|component| component["action"]["event"]["name"].as_str())
            .collect();
        let declared: &[&str] = match (offered, surface) {
            (false, _) => &[],
            (true, "question") => &["answer"],
            (true, _) => &["approve", "reject"],
        };
        assert_eq!(events, declared, "{case}: {shown}");
        if offered {
            continue;
        }

        // The control the card withholds is refused when it is sent all the same.
        for event in ["approve", "reject", "answer"] {
            let (status, body) = post_action(
                &running,
                TOKEN,
                conversation,
                json!({
                    "surface_id": surface_id,
                    "name": event,
                    "source_component_id": event,
                    "context": {"approval_id": approval_id.to_string(), "answer": "yes"}
                }),
            )
            .await;
            assert_eq!(status, 422, "{case}, {event}: {body}");
            assert_eq!(
                body["type"], "unknown_surface_action",
                "{case}, {event}: {body}"
            );
        }
        let stored: String = sqlx::query_scalar("SELECT status FROM approval WHERE id = $1")
            .bind(approval_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("approval status");
        assert_eq!(stored, "pending", "{case}");
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_project_request_clarification_question_answers_multiple_fields() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let model = copilot::Model::start().await;
    let running = copilot::boot(&pg, &model).await;

    let request_id = insert_project_request(&pg, seeded.tenant_id, "Launch the portal").await;
    let clarify_id = insert_clarify_approval(
        &pg,
        seeded.tenant_id,
        request_id,
        json!(["objective", "size_estimate"]),
        "What is the objective and size?",
    )
    .await;
    let conversation =
        conversation_with_subject(&running, TOKEN, "project_request", request_id).await;
    let (_turn, surface_id) = show_surface(
        &running,
        &model,
        TOKEN,
        conversation,
        "question",
        "project_request",
        request_id,
    )
    .await;
    let (status, hydrated) = get_surface(&running, TOKEN, conversation).await;
    assert_eq!(status, 200, "{hydrated}");
    let document = &hydrated["surface"]["document"];
    assert!(
        document
            .to_string()
            .contains("What is the objective and size?"),
        "{document}"
    );
    let answer_button = document["createSurface"]["components"]
        .as_array()
        .expect("components")
        .iter()
        .find(|component| component["id"] == "answer")
        .expect("answer button");
    assert_eq!(
        answer_button
            .pointer("/action/event/context/approval_id")
            .cloned(),
        Some(json!(clarify_id.to_string())),
        "the answer button declares the clarification approval id: {answer_button}"
    );
    assert_eq!(
        answer_button
            .pointer("/action/event/context/objective")
            .cloned(),
        Some(json!({"@path": "/objective"})),
        "{answer_button}"
    );
    assert_eq!(
        answer_button
            .pointer("/action/event/context/size_estimate")
            .cloned(),
        Some(json!({"@path": "/size_estimate"})),
        "{answer_button}"
    );

    // A client approval_id that differs from the displayed approval is refused.
    let (status, body) = post_action(
        &running,
        TOKEN,
        conversation,
        json!({
            "surface_id": surface_id,
            "name": "answer",
            "source_component_id": "answer",
            "context": {
                "approval_id": Uuid::now_v7().to_string(),
                "objective": "Ship the portal",
                "size_estimate": "l"
            }
        }),
    )
    .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], "invalid_context", "{body}");
    assert_eq!(
        copilot::invocations(&pg, seeded.tenant_id, "approvals.decide").await,
        0
    );

    // The valid multi-field answer decides the declared approval and carries item_decisions.
    let (status, body) = post_action(
        &running,
        TOKEN,
        conversation,
        json!({
            "surface_id": surface_id,
            "name": "answer",
            "source_component_id": "answer",
            "context": {"objective": "Ship the portal", "size_estimate": "l"}
        }),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["result"], "decision", "{body}");
    assert_eq!(
        body["approval"]["id"],
        json!(clarify_id.to_string()),
        "{body}"
    );
    assert_eq!(body["approval"]["status"], "approved", "{body}");

    let (note, item_decisions): (String, Option<Value>) =
        sqlx::query_as("SELECT note, item_decisions FROM approval_decision WHERE approval_id = $1")
            .bind(clarify_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("clarification decision");
    assert_eq!(
        note, "Ship the portal",
        "the objective text is the decision note"
    );
    assert_eq!(
        item_decisions,
        Some(json!({"objective": "Ship the portal", "size_estimate": "l"})),
        "one item decision per declared question field"
    );

    // The clarification answer was applied to the request by approvals.decide.
    let (objective, size_estimate): (Option<String>, Option<String>) =
        sqlx::query_as("SELECT objective, size_estimate FROM project_request WHERE id = $1")
            .bind(request_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("updated project request");
    assert_eq!(objective.as_deref(), Some("Ship the portal"));
    assert_eq!(size_estimate.as_deref(), Some("l"));
    assert_eq!(
        copilot::invocations(&pg, seeded.tenant_id, "approvals.decide").await,
        1
    );

    // Without a pending clarification the question stays a valid surface without an approval
    // id, so answering it is refused rather than deciding the wrong row.
    let bare_request = insert_project_request(&pg, seeded.tenant_id, "No clarification yet").await;
    let bare_conversation =
        conversation_with_subject(&running, TOKEN, "project_request", bare_request).await;
    let (_turn, bare_surface) = show_surface(
        &running,
        &model,
        TOKEN,
        bare_conversation,
        "question",
        "project_request",
        bare_request,
    )
    .await;
    let (status, hydrated) = get_surface(&running, TOKEN, bare_conversation).await;
    assert_eq!(status, 200, "{hydrated}");
    let answer_button = hydrated["surface"]["document"]["createSurface"]["components"]
        .as_array()
        .expect("components")
        .iter()
        .find(|component| component["id"] == "answer")
        .expect("answer button");
    assert!(
        answer_button
            .pointer("/action/event/context/approval_id")
            .is_none(),
        "no approval exists to answer: {answer_button}"
    );
    let (status, body) = post_action(
        &running,
        TOKEN,
        bare_conversation,
        json!({
            "surface_id": bare_surface,
            "name": "answer",
            "source_component_id": "answer",
            "context": {"answer": "anything"}
        }),
    )
    .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], "invalid_context", "{body}");
    assert_eq!(
        copilot::invocations(&pg, seeded.tenant_id, "approvals.decide").await,
        1,
        "the unanswerable question decides nothing"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn surfaces_show_validates_its_vocabulary_and_the_subject_row() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let model = copilot::Model::start().await;
    let running = copilot::boot(&pg, &model).await;

    let project_id = insert_project(&pg, seeded.tenant_id, "Portal").await;

    let (status, body) = running
        .invoke(
            "surfaces.show",
            TOKEN,
            json!({"kind": "progress", "subject_kind": "project", "subject_id": project_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(
        body["output"]["surface_id"],
        format!("progress:project:{project_id}"),
        "{body}"
    );
    assert_eq!(body["output"]["kind"], "progress", "{body}");
    assert_eq!(body["output"]["subject_kind"], "project", "{body}");
    assert_eq!(body["output"]["subject_id"], json!(project_id), "{body}");

    let (status, body) = running
        .invoke(
            "surfaces.show",
            TOKEN,
            json!({"kind": "bogus", "subject_kind": "project", "subject_id": project_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], "action-invalid-input", "{body}");
    assert_eq!(body["errors"][0]["field"], "kind", "{body}");

    let (status, body) = running
        .invoke(
            "surfaces.show",
            TOKEN,
            json!({"kind": "progress", "subject_kind": "bogus", "subject_id": project_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], "action-invalid-input", "{body}");
    assert_eq!(body["errors"][0]["field"], "subject_kind", "{body}");

    let (status, body) = running
        .invoke(
            "surfaces.show",
            TOKEN,
            json!({"kind": "progress", "subject_kind": "project", "subject_id": Uuid::now_v7()}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 404, "{body}");
    assert_eq!(body["type"], "subject_not_found", "{body}");

    // `surfaces.show` is offered on the copilot surface: `conversations:read` is an open read.
    let (status, actions) = running
        .http(Method::GET, "/api/copilot/actions", Some(TOKEN), &[], None)
        .await;
    assert_eq!(status, 200, "{actions}");
    assert!(
        actions["actions"]
            .as_array()
            .expect("actions")
            .iter()
            .any(|action| action["name"] == "surfaces.show"),
        "surfaces.show is offered: {actions}"
    );
}

/// A `required_decisions = 2` gate on the approval surface: the first decision leaves the gate
/// pending and announces nothing, the second distinct approver completes the quorum and emits
/// one `approval.approved`, and any further decision is refused `409 conflict`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_quorum_two_approval_surface_waits_for_the_second_decision_and_refuses_further() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let model = copilot::Model::start().await;
    let running = copilot::boot(&pg, &model).await;

    // Dual control: one pending gate that needs two independent approve decisions.
    let approval_id: Uuid = sqlx::query_scalar(
        "INSERT INTO approval (tenant_id, gate, kind, status, required_decisions, meta)
         VALUES ($1, 'portal.definition', 'project_request.definition', 'pending', 2, $2)
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(json!({"description": "Approve the portal definition (two approvers)"}))
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the quorum approval");

    let conversation = conversation_with_subject(&running, TOKEN, "approval", approval_id).await;
    let (_turn, surface_id) = show_surface(
        &running,
        &model,
        TOKEN,
        conversation,
        "approval",
        "approval",
        approval_id,
    )
    .await;
    let (status, hydrated) = get_surface(&running, TOKEN, conversation).await;
    assert_eq!(status, 200, "{hydrated}");
    assert!(
        hydrated["surface"]["document"]
            .to_string()
            .contains("Approve the portal definition (two approvers)"),
        "{hydrated}"
    );

    let approve_action = json!({
        "surface_id": surface_id,
        "name": "approve",
        "source_component_id": "approve",
        "context": {
            "approval_id": approval_id.to_string(),
            "kind": "project_request.definition"
        }
    });

    // First decision: recorded, but the gate stays pending at 1 of 2 and announces nothing.
    let (status, body) = post_action(&running, TOKEN, conversation, approve_action.clone()).await;
    assert_eq!(status, 200, "the first quorum decision: {body}");
    assert_eq!(body["result"], "decision", "{body}");
    assert_eq!(
        body["approval"]["id"],
        json!(approval_id.to_string()),
        "{body}"
    );
    assert_eq!(
        body["approval"]["status"], "pending",
        "one of two decisions leaves the gate pending: {body}"
    );
    assert_eq!(body["approval"]["required_decisions"], 2, "{body}");
    assert_eq!(body["approval"]["approvals"], 1, "{body}");
    let db_status: String = sqlx::query_scalar("SELECT status FROM approval WHERE id = $1")
        .bind(approval_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("approval status after the first decision");
    assert_eq!(db_status, "pending");
    let decisions: i64 =
        sqlx::query_scalar("SELECT count(*) FROM approval_decision WHERE approval_id = $1")
            .bind(approval_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("decision count after the first decision");
    assert_eq!(decisions, 1);
    let approved_events: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM event
          WHERE tenant_id = $1 AND type = 'approval.approved' AND aggregate_id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(approval_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count approval.approved events after the first decision");
    assert_eq!(approved_events, 0, "a pending quorum announces nothing");

    // The same approver cannot satisfy the quorum twice.
    let (status, body) = post_action(&running, TOKEN, conversation, approve_action).await;
    assert_eq!(status, 409, "the same approver deciding twice: {body}");
    assert_eq!(body["type"], "conflict", "{body}");
    let decisions: i64 =
        sqlx::query_scalar("SELECT count(*) FROM approval_decision WHERE approval_id = $1")
            .bind(approval_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("decision count after the duplicate approver");
    assert_eq!(
        decisions, 1,
        "a duplicate decision by the same approver writes no row"
    );

    // The second distinct approver completes the quorum.
    let (status, body) = running
        .invoke(
            "approvals.decide",
            "dev:reviewer",
            json!({
                "approval_id": approval_id.to_string(),
                "decision": "approve",
                "note": "Second approver completes the quorum",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "the second quorum decision: {body}");
    assert_eq!(
        body["output"]["id"],
        json!(approval_id.to_string()),
        "{body}"
    );
    assert_eq!(body["output"]["status"], "approved", "{body}");
    assert_eq!(body["output"]["approvals"], 2, "{body}");
    let db_status: String = sqlx::query_scalar("SELECT status FROM approval WHERE id = $1")
        .bind(approval_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("approval status after the second decision");
    assert_eq!(db_status, "approved");
    let decisions: i64 =
        sqlx::query_scalar("SELECT count(*) FROM approval_decision WHERE approval_id = $1")
            .bind(approval_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("decision count after the second decision");
    assert_eq!(decisions, 2);
    let approved_events: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM event
          WHERE tenant_id = $1 AND type = 'approval.approved' AND aggregate_id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(approval_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count approval.approved events after the second decision");
    assert_eq!(
        approved_events, 1,
        "the gate announces approval.approved once, when the quorum is reached"
    );

    // A further decision on the resolved gate is refused.
    let (status, body) = running
        .invoke(
            "approvals.decide",
            "dev:reviewer2",
            json!({
                "approval_id": approval_id.to_string(),
                "decision": "approve",
                "note": "A third approver after the quorum",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "a decision on the resolved gate: {body}");
    assert_eq!(body["type"], "conflict", "{body}");
    let decisions: i64 =
        sqlx::query_scalar("SELECT count(*) FROM approval_decision WHERE approval_id = $1")
            .bind(approval_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("decision count after the refused further decision");
    assert_eq!(decisions, 2, "the refused further decision writes no row");
    let approved_events: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM event
          WHERE tenant_id = $1 AND type = 'approval.approved' AND aggregate_id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(approval_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count approval.approved events after the refused decision");
    assert_eq!(approved_events, 1, "no second approval.approved event");
}

/// A voided or expired approval is still readable as a surface (`status: voided` / `status:
/// expired`) and deciding it is refused `409 conflict` — the real API answer, never a 200
/// carrying the terminal status.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_voided_or_expired_approval_surface_refuses_decision_states_with_409() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let model = copilot::Model::start().await;
    let running = copilot::boot(&pg, &model).await;

    for state in ["voided", "expired"] {
        let approval_id: Uuid = sqlx::query_scalar(
            "INSERT INTO approval (tenant_id, gate, kind, status, required_decisions, meta)
             VALUES ($1, 'portal.definition', 'project_request.definition', $2, 1, $3)
             RETURNING id",
        )
        .bind(seeded.tenant_id)
        .bind(state)
        .bind(json!({"description": format!("A {state} gate")}))
        .fetch_one(&pg.super_pool)
        .await
        .expect("insert the stale approval");

        let conversation =
            conversation_with_subject(&running, TOKEN, "approval", approval_id).await;
        let (_turn, surface_id) = show_surface(
            &running,
            &model,
            TOKEN,
            conversation,
            "approval",
            "approval",
            approval_id,
        )
        .await;
        let (status, hydrated) = get_surface(&running, TOKEN, conversation).await;
        assert_eq!(status, 200, "{state}: {hydrated}");
        assert!(
            hydrated["surface"]["document"]
                .to_string()
                .contains(&format!("status: {state}")),
            "the approval surface reports the {state} status: {hydrated}"
        );

        let (status, body) = post_action(
            &running,
            TOKEN,
            conversation,
            json!({
                "surface_id": surface_id,
                "name": "approve",
                "source_component_id": "approve",
                "context": {
                    "approval_id": approval_id.to_string(),
                    "kind": "project_request.definition"
                }
            }),
        )
        .await;
        assert_eq!(status, 409, "deciding a {state} approval: {body}");
        assert_eq!(body["type"], "conflict", "{state}: {body}");
        assert!(
            body["detail"].as_str().unwrap_or_default().contains(state),
            "the refusal names the stored status: {state}: {body}"
        );
        let decisions: i64 =
            sqlx::query_scalar("SELECT count(*) FROM approval_decision WHERE approval_id = $1")
                .bind(approval_id)
                .fetch_one(&pg.super_pool)
                .await
                .expect("count decisions on the stale approval");
        assert_eq!(decisions, 0, "a refused {state} decision writes no row");
        let status_col: String = sqlx::query_scalar("SELECT status FROM approval WHERE id = $1")
            .bind(approval_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("approval status after the refusal");
        assert_eq!(status_col, state, "the stored {state} status is unchanged");
    }
}

/// CD-6.3: a `progress` surface over a `programme` subject lists the programme's projects as its
/// work items, titles the surface with the programme name and opens `/portfolio/{programme_id}`
/// (the `/portfolio/:programme_id` web route).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_programme_progress_surface_lists_its_projects_and_open_route() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let model = copilot::Model::start().await;
    let running = copilot::boot(&pg, &model).await;

    let programme_id = insert_programme(&pg, seeded.tenant_id, "Transformation", "active").await;
    insert_programme_project(
        &pg,
        seeded.tenant_id,
        programme_id,
        "Customer portal",
        "active",
    )
    .await;
    insert_programme_project(&pg, seeded.tenant_id, programme_id, "Billing", "paused").await;

    let conversation = conversation_with_subject(&running, TOKEN, "programme", programme_id).await;
    let (_turn, surface_id) = show_surface(
        &running,
        &model,
        TOKEN,
        conversation,
        "progress",
        "programme",
        programme_id,
    )
    .await;
    let (status, hydrated) = get_surface(&running, TOKEN, conversation).await;
    assert_eq!(status, 200, "{hydrated}");
    assert_eq!(hydrated["surface"]["surface_id"], surface_id, "{hydrated}");
    assert_eq!(hydrated["surface"]["kind"], "progress", "{hydrated}");
    assert_eq!(
        hydrated["surface"]["subject_kind"], "programme",
        "{hydrated}"
    );
    let document = &hydrated["surface"]["document"];
    let text = document.to_string();
    assert!(
        text.contains("Transformation"),
        "the surface is titled with the programme name: {document}"
    );
    assert!(
        text.contains("Customer portal"),
        "the programme's projects are its work items: {document}"
    );
    assert!(
        text.contains("Billing"),
        "every project of the programme is listed: {document}"
    );
    assert!(
        text.contains("Status: active") && text.contains("Status: paused"),
        "each item carries its project status: {document}"
    );
    assert!(
        !text.contains("Current phase"),
        "a programme with projects uses the richer items, not the fallback: {document}"
    );

    let components = document["createSurface"]["components"]
        .as_array()
        .expect("components");
    let open_button = components
        .iter()
        .find(|component| component["id"] == "open")
        .expect("open button");
    assert_eq!(
        open_button
            .pointer("/action/event/name")
            .and_then(Value::as_str),
        Some("open"),
        "{open_button}"
    );
    assert_eq!(
        open_button.pointer("/action/event/context/url").cloned(),
        Some(json!(format!("/portfolio/{programme_id}"))),
        "the open button carries the programme detail route: {open_button}"
    );

    let (status, body) = post_action(
        &running,
        TOKEN,
        conversation,
        json!({
            "surface_id": surface_id,
            "name": "open",
            "source_component_id": "open",
            "context": {}
        }),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["result"], "route", "{body}");
    assert_eq!(
        body["route"],
        format!("/portfolio/{programme_id}"),
        "{body}"
    );
}

/// A programme with no projects falls back to the project arm's shape (one `Current phase` item
/// carrying the programme status). An absent programme is a 404 from `surfaces.show` and a
/// `{"surface": null}` from the GET when its row has vanished.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_programme_progress_surface_falls_back_and_an_absent_programme_is_none() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let model = copilot::Model::start().await;
    let running = copilot::boot(&pg, &model).await;

    let programme_id = insert_programme(&pg, seeded.tenant_id, "Empty programme", "active").await;
    let conversation = conversation_with_subject(&running, TOKEN, "programme", programme_id).await;
    let (_turn, _surface_id) = show_surface(
        &running,
        &model,
        TOKEN,
        conversation,
        "progress",
        "programme",
        programme_id,
    )
    .await;
    let (status, hydrated) = get_surface(&running, TOKEN, conversation).await;
    assert_eq!(status, 200, "{hydrated}");
    let document = &hydrated["surface"]["document"];
    let text = document.to_string();
    assert!(
        text.contains("Empty programme"),
        "the surface is titled with the programme name: {document}"
    );
    assert!(
        text.contains("Current phase"),
        "a programme with no projects falls back to Current phase: {document}"
    );
    assert!(
        text.contains("Status: active"),
        "the fallback item carries the programme status: {document}"
    );

    // A vanished subject row is the documented `{"surface": null}` (200).
    sqlx::query("DELETE FROM programme WHERE tenant_id = $1 AND id = $2")
        .bind(seeded.tenant_id)
        .bind(programme_id)
        .execute(&pg.super_pool)
        .await
        .expect("delete the programme");
    let (status, gone) = get_surface(&running, TOKEN, conversation).await;
    assert_eq!(status, 200, "{gone}");
    assert!(
        gone["surface"].is_null(),
        "an absent programme hydrates to null: {gone}"
    );

    // `surfaces.show` refuses a programme that does not exist with 404.
    let (status, body) = running
        .invoke(
            "surfaces.show",
            TOKEN,
            json!({
                "kind": "progress",
                "subject_kind": "programme",
                "subject_id": Uuid::now_v7()
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 404, "{body}");
    assert_eq!(body["type"], "subject_not_found", "{body}");
}

/// A pointer whose subject row still exists but whose `(kind, subject_kind)` pair has no
/// renderable document is refused explicitly (`422 surface_unavailable`), never a silent null.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_unsupported_surface_pair_is_refused_explicitly() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let model = copilot::Model::start().await;
    let running = copilot::boot(&pg, &model).await;

    let project_id = insert_project(&pg, seeded.tenant_id, "Portal").await;
    let conversation = conversation_with_subject(&running, TOKEN, "project", project_id).await;
    // `surfaces.show` accepts the vocabulary and the existing subject; the `meeting` surface has
    // no reader for a `project` subject.
    let (_turn, _surface_id) = show_surface(
        &running,
        &model,
        TOKEN,
        conversation,
        "meeting",
        "project",
        project_id,
    )
    .await;

    let (status, body) = get_surface(&running, TOKEN, conversation).await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], "surface_unavailable", "{body}");
    let detail = body["detail"].as_str().unwrap_or_default();
    assert!(
        detail.contains("meeting") && detail.contains("project"),
        "the refusal names the surface kind and the subject kind: {body}"
    );
}

/// A `project_request`-subject definition surface lists only the governed assets linked to that
/// request. A sibling request linked to the same project must not leak its assets onto this
/// request-scoped surface (its assets share the `project_id` column).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_request_definition_surface_lists_only_the_assets_linked_to_that_request() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let model = copilot::Model::start().await;
    let running = copilot::boot(&pg, &model).await;

    let project_id = insert_project(&pg, seeded.tenant_id, "Shared project").await;
    let first =
        insert_linked_project_request(&pg, seeded.tenant_id, "First request objective", project_id)
            .await;
    let second = insert_linked_project_request(
        &pg,
        seeded.tenant_id,
        "Second request objective",
        project_id,
    )
    .await;
    insert_governed_asset(
        &pg,
        seeded.tenant_id,
        "First request charter",
        Some(project_id),
        Some(first),
    )
    .await;
    insert_governed_asset(
        &pg,
        seeded.tenant_id,
        "Second request charter",
        Some(project_id),
        Some(second),
    )
    .await;

    let conversation = conversation_with_subject(&running, TOKEN, "project_request", first).await;
    let (_turn, _surface_id) = show_surface(
        &running,
        &model,
        TOKEN,
        conversation,
        "definition",
        "project_request",
        first,
    )
    .await;
    let (status, hydrated) = get_surface(&running, TOKEN, conversation).await;
    assert_eq!(status, 200, "{hydrated}");
    let text = hydrated["surface"]["document"].to_string();
    assert!(
        text.contains("First request charter"),
        "the request surface lists the asset linked to it: {hydrated}"
    );
    assert!(
        !text.contains("Second request charter"),
        "a sibling request's asset never appears on this request-scoped surface: {hydrated}"
    );
}

// ── #3766 surface action hardening (SURFACE-CAPS.2–9) ────────────────────────────────────

/// SURFACE-CAPS.2.1 — a missing or malformed timestamp is refused before dispatch.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn missing_or_malformed_action_timestamp_is_refused() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let model = copilot::Model::start().await;
    let running = copilot::boot(&pg, &model).await;

    let approval_id = insert_approval(
        &pg,
        seeded.tenant_id,
        json!({"description": "Approve the portal definition"}),
    )
    .await;
    let conversation = conversation_with_subject(&running, TOKEN, "approval", approval_id).await;
    let (_turn, surface_id) = show_surface(
        &running,
        &model,
        TOKEN,
        conversation,
        "approval",
        "approval",
        approval_id,
    )
    .await;

    let turns_before = copilot::turns(&running, TOKEN, conversation).await["items"]
        .as_array()
        .expect("items")
        .len();
    let hits_before = model.hits();
    let base = json!({
        "surface_id": surface_id,
        "name": "approve",
        "source_component_id": "approve",
        "context": {
            "kind": "project_request.definition",
            "approval_id": approval_id.to_string()
        }
    });

    // Missing timestamp.
    let (status, body) = post_action_exact(&running, TOKEN, conversation, base.clone()).await;
    assert_eq!(status, 422, "missing timestamp: {body}");
    assert_eq!(body["type"], "surface_action_timestamp_invalid", "{body}");

    // Non-ISO-8601 timestamp.
    let mut malformed = base.clone();
    malformed["timestamp"] = json!("not-an-iso-8601-timestamp");
    let (status, body) = post_action_exact(&running, TOKEN, conversation, malformed).await;
    assert_eq!(status, 422, "malformed timestamp: {body}");
    assert_eq!(body["type"], "surface_action_timestamp_invalid", "{body}");

    // No dispatch: no turn, no approval decision, no model call.
    assert_eq!(
        copilot::invocations(&pg, seeded.tenant_id, "approvals.decide").await,
        0
    );
    let decisions: i64 =
        sqlx::query_scalar("SELECT count(*) FROM approval_decision WHERE approval_id = $1")
            .bind(approval_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("decision count");
    assert_eq!(decisions, 0);
    let status_col: String = sqlx::query_scalar("SELECT status FROM approval WHERE id = $1")
        .bind(approval_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("approval status");
    assert_eq!(status_col, "pending");
    let turns_after = copilot::turns(&running, TOKEN, conversation).await["items"]
        .as_array()
        .expect("items")
        .len();
    assert_eq!(
        turns_after, turns_before,
        "a refused timestamp appends no turn"
    );
    assert_eq!(
        model.hits(),
        hits_before,
        "a refused timestamp calls no model"
    );
}

/// SURFACE-CAPS.2.2 — a stale or future-dated timestamp is refused and changes nothing.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn stale_or_future_action_timestamp_is_refused() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let model = copilot::Model::start().await;
    let running = copilot::boot(&pg, &model).await;

    let approval_id = insert_approval(
        &pg,
        seeded.tenant_id,
        json!({"description": "Approve the portal definition"}),
    )
    .await;
    let conversation = conversation_with_subject(&running, TOKEN, "approval", approval_id).await;
    let (_turn, surface_id) = show_surface(
        &running,
        &model,
        TOKEN,
        conversation,
        "approval",
        "approval",
        approval_id,
    )
    .await;
    let (status, before) = get_surface(&running, TOKEN, conversation).await;
    assert_eq!(status, 200, "{before}");

    for offset in [-20 * 60, 10 * 60] {
        let body = json!({
            "surface_id": surface_id,
            "name": "approve",
            "source_component_id": "approve",
            "context": {
                "kind": "project_request.definition",
                "approval_id": approval_id.to_string()
            },
            "timestamp": timestamp_offset(offset)
        });
        let (status, response) = post_action_exact(&running, TOKEN, conversation, body).await;
        assert_eq!(status, 422, "offset {offset}s: {response}");
        assert_eq!(
            response["type"], "surface_action_stale",
            "offset {offset}s: {response}"
        );
    }

    let (status, after) = get_surface(&running, TOKEN, conversation).await;
    assert_eq!(status, 200, "{after}");
    assert_eq!(
        after["surface"], before["surface"],
        "the surface is unchanged"
    );
    let status_col: String = sqlx::query_scalar("SELECT status FROM approval WHERE id = $1")
        .bind(approval_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("approval status");
    assert_eq!(status_col, "pending", "the pending approval is unchanged");
    let decisions: i64 =
        sqlx::query_scalar("SELECT count(*) FROM approval_decision WHERE approval_id = $1")
            .bind(approval_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("decision count");
    assert_eq!(decisions, 0);
    assert_eq!(
        copilot::invocations(&pg, seeded.tenant_id, "approvals.decide").await,
        0
    );
}

/// SURFACE-CAPS.3.1 — an undeclared client context key is refused.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn undeclared_context_key_is_refused() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let model = copilot::Model::start().await;
    let running = copilot::boot(&pg, &model).await;

    let approval_id = insert_approval(
        &pg,
        seeded.tenant_id,
        json!({"description": "Approve the portal definition"}),
    )
    .await;
    let conversation = conversation_with_subject(&running, TOKEN, "approval", approval_id).await;
    let (_turn, surface_id) = show_surface(
        &running,
        &model,
        TOKEN,
        conversation,
        "approval",
        "approval",
        approval_id,
    )
    .await;

    let (status, body) = post_action(
        &running,
        TOKEN,
        conversation,
        json!({
            "surface_id": surface_id,
            "name": "approve",
            "source_component_id": "approve",
            "context": {
                "kind": "project_request.definition",
                "approval_id": approval_id.to_string(),
                "task_id": "t-1"
            }
        }),
    )
    .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], "undeclared_context_key", "{body}");
    assert!(
        body["detail"]
            .as_str()
            .unwrap_or_default()
            .contains("task_id"),
        "the refusal names the undeclared key: {body}"
    );
    let status_col: String = sqlx::query_scalar("SELECT status FROM approval WHERE id = $1")
        .bind(approval_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("approval status");
    assert_eq!(status_col, "pending");
    let decisions: i64 =
        sqlx::query_scalar("SELECT count(*) FROM approval_decision WHERE approval_id = $1")
            .bind(approval_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("decision count");
    assert_eq!(decisions, 0, "no decision is recorded");
    assert_eq!(
        copilot::invocations(&pg, seeded.tenant_id, "approvals.decide").await,
        0
    );
}

/// SURFACE-CAPS.3.2 — oversized, control-character and PAN-bearing context values are bounded
/// or redacted.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn context_values_are_bounded_and_redacted() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let model = copilot::Model::start().await;
    let running = copilot::boot(&pg, &model).await;

    let approval_id = insert_approval(
        &pg,
        seeded.tenant_id,
        json!({
            "description": "What is the approved budget?",
            "requires_answer": true
        }),
    )
    .await;
    let conversation = conversation_with_subject(&running, TOKEN, "approval", approval_id).await;
    let (_turn, surface_id) = show_surface(
        &running,
        &model,
        TOKEN,
        conversation,
        "question",
        "approval",
        approval_id,
    )
    .await;

    // Over 2,000 characters.
    let (status, body) = post_action(
        &running,
        TOKEN,
        conversation,
        json!({
            "surface_id": surface_id,
            "name": "answer",
            "source_component_id": "answer",
            "context": {"note": "x".repeat(2_001)}
        }),
    )
    .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], "context_value_invalid", "{body}");

    // Control character.
    let (status, body) = post_action(
        &running,
        TOKEN,
        conversation,
        json!({
            "surface_id": surface_id,
            "name": "answer",
            "source_component_id": "answer",
            "context": {"note": "hello\u{0007}world"}
        }),
    )
    .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], "context_value_invalid", "{body}");

    // A 16-digit card-like run is recorded redacted.
    let (status, body) = post_action(
        &running,
        TOKEN,
        conversation,
        json!({
            "surface_id": surface_id,
            "name": "answer",
            "source_component_id": "answer",
            "context": {"note": "Card 4111111111111111 exp 12/29"}
        }),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["result"], "decision", "{body}");
    let note: String =
        sqlx::query_scalar("SELECT note FROM approval_decision WHERE approval_id = $1")
            .bind(approval_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("decision note");
    assert!(
        note.contains("[REDACTED]"),
        "the card-like run is replaced by a redaction marker: {note:?}"
    );
    assert!(
        !note.contains("4111111111111111"),
        "the raw card-like run is not stored: {note:?}"
    );
    assert!(
        note.contains("Card ") && note.contains("exp 12/29"),
        "the surrounding note text is preserved: {note:?}"
    );
}

/// SURFACE-CAPS.5.1 — a replayed action nonce is refused before dispatch.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn replayed_action_nonce_is_refused() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let model = copilot::Model::start().await;
    let running = copilot::boot(&pg, &model).await;

    let approval_id = insert_approval(
        &pg,
        seeded.tenant_id,
        json!({"description": "Approve the portal definition"}),
    )
    .await;
    let conversation = conversation_with_subject(&running, TOKEN, "approval", approval_id).await;
    let (_turn, surface_id) = show_surface(
        &running,
        &model,
        TOKEN,
        conversation,
        "approval",
        "approval",
        approval_id,
    )
    .await;
    let body = json!({
        "surface_id": surface_id,
        "name": "approve",
        "source_component_id": "approve",
        "context": {
            "kind": "project_request.definition",
            "approval_id": approval_id.to_string()
        },
        "action_nonce": "n-1"
    });

    let (status, first) = post_action(&running, TOKEN, conversation, body.clone()).await;
    assert_eq!(status, 200, "the first submission: {first}");
    assert_eq!(first["result"], "decision", "{first}");
    assert_eq!(
        copilot::invocations(&pg, seeded.tenant_id, "approvals.decide").await,
        1
    );

    let (status, replay) = post_action(&running, TOKEN, conversation, body).await;
    assert_eq!(status, 409, "the replayed nonce: {replay}");
    assert_eq!(replay["type"], "surface_action_replayed", "{replay}");
    assert_eq!(
        copilot::invocations(&pg, seeded.tenant_id, "approvals.decide").await,
        1,
        "the replay invokes nothing"
    );
    let decisions: i64 =
        sqlx::query_scalar("SELECT count(*) FROM approval_decision WHERE approval_id = $1")
            .bind(approval_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("decision count");
    assert_eq!(decisions, 1, "the replay records no second decision");
}

/// SURFACE-CAPS.5.2 — distinct nonces pass and an expired nonce is pruned and accepted again.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn distinct_action_nonces_pass_and_expired_are_pruned() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let model = copilot::Model::start().await;
    let running = copilot::boot(&pg, &model).await;

    let project_id = insert_project(&pg, seeded.tenant_id, "Portal").await;
    let conversation = conversation_with_subject(&running, TOKEN, "project", project_id).await;
    let (_turn, surface_id) = show_surface(
        &running,
        &model,
        TOKEN,
        conversation,
        "progress",
        "project",
        project_id,
    )
    .await;

    for nonce in ["n-2", "n-3"] {
        let (status, body) = post_action(
            &running,
            TOKEN,
            conversation,
            json!({
                "surface_id": surface_id,
                "name": "open",
                "source_component_id": "open",
                "context": {},
                "action_nonce": nonce
            }),
        )
        .await;
        assert_eq!(status, 200, "nonce {nonce}: {body}");
        assert_eq!(body["result"], "route", "{body}");
    }
    let stored: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM surface_action_nonce
          WHERE tenant_id = $1 AND conversation_id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(conversation)
    .fetch_one(&pg.super_pool)
    .await
    .expect("nonce row count");
    assert_eq!(stored, 2, "both distinct nonces are stored");

    // Age the n-2 row past the 15-minute freshness window; the next action prunes it and then
    // admits the same nonce again.
    sqlx::query(
        "UPDATE surface_action_nonce
            SET created_at = now() - interval '20 minutes'
          WHERE tenant_id = $1 AND conversation_id = $2 AND nonce = 'n-2'",
    )
    .bind(seeded.tenant_id)
    .bind(conversation)
    .execute(&pg.super_pool)
    .await
    .expect("age the stored nonce");

    let (status, body) = post_action(
        &running,
        TOKEN,
        conversation,
        json!({
            "surface_id": surface_id,
            "name": "open",
            "source_component_id": "open",
            "context": {},
            "action_nonce": "n-2"
        }),
    )
    .await;
    assert_eq!(
        status, 200,
        "the expired nonce is accepted again after pruning: {body}"
    );
    assert_eq!(body["result"], "route", "{body}");

    // n-3 is still inside the window and is still refused as a replay.
    let (status, replay) = post_action(
        &running,
        TOKEN,
        conversation,
        json!({
            "surface_id": surface_id,
            "name": "open",
            "source_component_id": "open",
            "context": {},
            "action_nonce": "n-3"
        }),
    )
    .await;
    assert_eq!(status, 409, "{replay}");
    assert_eq!(replay["type"], "surface_action_replayed", "{replay}");
}

/// SURFACE-CAPS.6.1 — an undeclared context key is refused in every dispatch branch.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn undeclared_context_key_refused_in_every_dispatch_branch() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let model = copilot::Model::start().await;
    let running = copilot::boot(&pg, &model).await;

    // decide — approval.approve
    let approval_id = insert_approval(
        &pg,
        seeded.tenant_id,
        json!({"description": "Approve the portal definition"}),
    )
    .await;
    let approval_conversation =
        conversation_with_subject(&running, TOKEN, "approval", approval_id).await;
    let (_turn, approval_surface) = show_surface(
        &running,
        &model,
        TOKEN,
        approval_conversation,
        "approval",
        "approval",
        approval_id,
    )
    .await;
    let (status, body) = post_action(
        &running,
        TOKEN,
        approval_conversation,
        json!({
            "surface_id": approval_surface,
            "name": "approve",
            "source_component_id": "approve",
            "context": {
                "kind": "project_request.definition",
                "approval_id": approval_id.to_string(),
                "task_id": "t-decide"
            }
        }),
    )
    .await;
    assert_eq!(status, 422, "decide branch: {body}");
    assert_eq!(
        body["type"], "undeclared_context_key",
        "decide branch: {body}"
    );

    // request — intake.submit
    let request_id = insert_project_request(&pg, seeded.tenant_id, "Launch the portal").await;
    let request_conversation =
        conversation_with_subject(&running, TOKEN, "project_request", request_id).await;
    let (_turn, intake_surface) = show_surface(
        &running,
        &model,
        TOKEN,
        request_conversation,
        "intake",
        "project_request",
        request_id,
    )
    .await;
    let (status, body) = post_action(
        &running,
        TOKEN,
        request_conversation,
        json!({
            "surface_id": intake_surface,
            "name": "submit",
            "source_component_id": "submit",
            "context": {
                "objective": "Launch the portal v2",
                "size_estimate": ["l"],
                "complexity": ["moderate"],
                "autonomy": ["approval"],
                "outputs": [{"name": "Business case", "selected": true}],
                "stage": "clarifying",
                "task_id": "t-request"
            }
        }),
    )
    .await;
    assert_eq!(status, 422, "request branch: {body}");
    assert_eq!(
        body["type"], "undeclared_context_key",
        "request branch: {body}"
    );

    // open — progress.open
    let project_id = insert_project(&pg, seeded.tenant_id, "Portal").await;
    let project_conversation =
        conversation_with_subject(&running, TOKEN, "project", project_id).await;
    let (_turn, progress_surface) = show_surface(
        &running,
        &model,
        TOKEN,
        project_conversation,
        "progress",
        "project",
        project_id,
    )
    .await;
    let (status, body) = post_action(
        &running,
        TOKEN,
        project_conversation,
        json!({
            "surface_id": progress_surface,
            "name": "open",
            "source_component_id": "open",
            "context": {
                "url": format!("/projects/{project_id}"),
                "task_id": "t-open"
            }
        }),
    )
    .await;
    assert_eq!(status, 422, "open branch: {body}");
    assert_eq!(
        body["type"], "undeclared_context_key",
        "open branch: {body}"
    );

    // feedback — definition.feedback
    let (_turn, definition_surface) = show_surface(
        &running,
        &model,
        TOKEN,
        request_conversation,
        "definition",
        "project_request",
        request_id,
    )
    .await;
    let turns_before = copilot::turns(&running, TOKEN, request_conversation).await["items"]
        .as_array()
        .expect("items")
        .len();
    let hits_before = model.hits();
    let (status, body) = post_action(
        &running,
        TOKEN,
        request_conversation,
        json!({
            "surface_id": definition_surface,
            "name": "feedback",
            "source_component_id": "feedback-send",
            "context": {"feedback": "hello", "task_id": "t-feedback"}
        }),
    )
    .await;
    assert_eq!(status, 422, "feedback branch: {body}");
    assert_eq!(
        body["type"], "undeclared_context_key",
        "feedback branch: {body}"
    );
    let turns_after = copilot::turns(&running, TOKEN, request_conversation).await["items"]
        .as_array()
        .expect("items")
        .len();
    assert_eq!(
        turns_after, turns_before,
        "the refused feedback appends no turn"
    );
    assert_eq!(
        model.hits(),
        hits_before,
        "the refused feedback calls no model"
    );

    // No branch dispatched anything.
    assert_eq!(
        copilot::invocations(&pg, seeded.tenant_id, "approvals.decide").await,
        0
    );
    assert_eq!(
        copilot::invocations(&pg, seeded.tenant_id, "project_requests.update").await,
        0
    );
    let objective: Option<String> =
        sqlx::query_scalar("SELECT objective FROM project_request WHERE id = $1")
            .bind(request_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("request objective");
    assert_eq!(objective.as_deref(), Some("Launch the portal"));
    let approval_status: String = sqlx::query_scalar("SELECT status FROM approval WHERE id = $1")
        .bind(approval_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("approval status");
    assert_eq!(approval_status, "pending");
}

/// SURFACE-CAPS.6.2 — value bounds, control characters and PAN redaction apply to every
/// string value (note, text, answer, feedback).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn context_values_are_bounded_and_redacted_everywhere() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let model = copilot::Model::start().await;
    let running = copilot::boot(&pg, &model).await;

    // note and text on approval decisions
    for (key, description, card) in [
        ("note", "Approve the note gate", "4111111111111111"),
        ("text", "Approve the text gate", "4111 1111 1111 1111"),
    ] {
        let approval_id =
            insert_approval(&pg, seeded.tenant_id, json!({"description": description})).await;
        let conversation =
            conversation_with_subject(&running, TOKEN, "approval", approval_id).await;
        let (_turn, surface_id) = show_surface(
            &running,
            &model,
            TOKEN,
            conversation,
            "approval",
            "approval",
            approval_id,
        )
        .await;
        let mut context = serde_json::Map::new();
        context.insert(key.to_owned(), Value::String("x".repeat(2_001)));
        let (status, body) = post_action(
            &running,
            TOKEN,
            conversation,
            json!({
                "surface_id": surface_id,
                "name": "approve",
                "source_component_id": "approve",
                "context": Value::Object(context)
            }),
        )
        .await;
        assert_eq!(status, 422, "{key} over bound: {body}");
        assert_eq!(body["type"], "context_value_invalid", "{key}: {body}");

        let mut control_context = serde_json::Map::new();
        control_context.insert(key.to_owned(), Value::String("bad\u{0008}value".to_owned()));
        let (status, body) = post_action(
            &running,
            TOKEN,
            conversation,
            json!({
                "surface_id": surface_id,
                "name": "approve",
                "source_component_id": "approve",
                "context": Value::Object(control_context)
            }),
        )
        .await;
        assert_eq!(status, 422, "{key} control char: {body}");
        assert_eq!(body["type"], "context_value_invalid", "{key}: {body}");

        let mut card_context = serde_json::Map::new();
        card_context.insert(key.to_owned(), Value::String(format!("card {card} ok")));
        let (status, body) = post_action(
            &running,
            TOKEN,
            conversation,
            json!({
                "surface_id": surface_id,
                "name": "approve",
                "source_component_id": "approve",
                "context": Value::Object(card_context)
            }),
        )
        .await;
        assert_eq!(status, 200, "{key} redacted: {body}");
        let note: String =
            sqlx::query_scalar("SELECT note FROM approval_decision WHERE approval_id = $1")
                .bind(approval_id)
                .fetch_one(&pg.super_pool)
                .await
                .expect("decision note");
        assert!(note.contains("[REDACTED]"), "{key}: {note:?}");
        assert!(!note.contains(card), "{key} keeps no digit run: {note:?}");
    }

    // answer on a question decision
    let question_id = insert_approval(
        &pg,
        seeded.tenant_id,
        json!({"description": "What is the approved budget?", "requires_answer": true}),
    )
    .await;
    let question_conversation =
        conversation_with_subject(&running, TOKEN, "approval", question_id).await;
    let (_turn, question_surface) = show_surface(
        &running,
        &model,
        TOKEN,
        question_conversation,
        "question",
        "approval",
        question_id,
    )
    .await;
    for invalid in ["x".repeat(2_001), "bad\u{0009}value".to_owned()] {
        let (status, body) = post_action(
            &running,
            TOKEN,
            question_conversation,
            json!({
                "surface_id": question_surface,
                "name": "answer",
                "source_component_id": "answer",
                "context": {"answer": invalid}
            }),
        )
        .await;
        assert_eq!(status, 422, "answer invalid: {body}");
        assert_eq!(body["type"], "context_value_invalid", "{body}");
    }
    let (status, body) = post_action(
        &running,
        TOKEN,
        question_conversation,
        json!({
            "surface_id": question_surface,
            "name": "answer",
            "source_component_id": "answer",
            "context": {"answer": "card 4111-1111-1111-1111 ok"}
        }),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    let answer_note: String =
        sqlx::query_scalar("SELECT note FROM approval_decision WHERE approval_id = $1")
            .bind(question_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("answer note");
    assert!(answer_note.contains("[REDACTED]"), "{answer_note:?}");
    assert!(
        !answer_note.contains("4111-1111-1111-1111"),
        "{answer_note:?}"
    );

    // feedback on a definition turn
    let request_id = insert_project_request(&pg, seeded.tenant_id, "Launch the portal").await;
    let request_conversation =
        conversation_with_subject(&running, TOKEN, "project_request", request_id).await;
    let (_turn, definition_surface) = show_surface(
        &running,
        &model,
        TOKEN,
        request_conversation,
        "definition",
        "project_request",
        request_id,
    )
    .await;
    for invalid in ["x".repeat(2_001), "bad\u{0001}value".to_owned()] {
        let (status, body) = post_action(
            &running,
            TOKEN,
            request_conversation,
            json!({
                "surface_id": definition_surface,
                "name": "feedback",
                "source_component_id": "feedback-send",
                "context": {"feedback": invalid}
            }),
        )
        .await;
        assert_eq!(status, 422, "feedback invalid: {body}");
        assert_eq!(body["type"], "context_value_invalid", "{body}");
    }
    model.text("Feedback received.");
    let (status, body) = post_action(
        &running,
        TOKEN,
        request_conversation,
        json!({
            "surface_id": definition_surface,
            "name": "feedback",
            "source_component_id": "feedback-send",
            "context": {"feedback": "card 4111111111111111 ok"}
        }),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    let turn_body: String = sqlx::query_scalar(
        "SELECT body FROM conversation_turn
          WHERE tenant_id = $1 AND conversation_id = $2 AND role = 'user'
          ORDER BY seq DESC LIMIT 1",
    )
    .bind(seeded.tenant_id)
    .bind(request_conversation)
    .fetch_one(&pg.super_pool)
    .await
    .expect("user turn body");
    assert!(turn_body.contains("[REDACTED]"), "{turn_body}");
    assert!(!turn_body.contains("4111111111111111"), "{turn_body}");
}

/// SURFACE-CAPS.6.3 — a context refusal is audited without the raw value.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn context_refusal_is_audited_without_raw_value() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let model = copilot::Model::start().await;
    let running = copilot::boot(&pg, &model).await;

    let approval_id = insert_approval(
        &pg,
        seeded.tenant_id,
        json!({"description": "Approve the portal definition"}),
    )
    .await;
    let conversation = conversation_with_subject(&running, TOKEN, "approval", approval_id).await;
    let (_turn, surface_id) = show_surface(
        &running,
        &model,
        TOKEN,
        conversation,
        "approval",
        "approval",
        approval_id,
    )
    .await;

    let raw_note = "card 4111111111111111 secret-note-value";
    let (status, body) = post_action(
        &running,
        TOKEN,
        conversation,
        json!({
            "surface_id": surface_id,
            "name": "approve",
            "source_component_id": "approve",
            "context": {
                "kind": "project_request.definition",
                "approval_id": approval_id.to_string(),
                "task_id": "the-refusal",
                "note": raw_note
            }
        }),
    )
    .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], "undeclared_context_key", "{body}");

    let rows: Vec<(String, Value, Option<String>, Option<Uuid>)> = sqlx::query_as(
        "SELECT status, details, resource_type, resource_id FROM audit_event
          WHERE tenant_id = $1 AND action = 'surface.action' AND resource_id = $2
          ORDER BY created_at DESC, id DESC",
    )
    .bind(seeded.tenant_id)
    .bind(conversation)
    .fetch_all(&pg.super_pool)
    .await
    .expect("audit rows");
    let refusal = rows
        .iter()
        .find(|row| {
            row.0.as_str() == "refused"
                && row.1.get("code").and_then(Value::as_str) == Some("undeclared_context_key")
        })
        .expect("a refusal audit row exists");
    let details = &refusal.1;
    let conversation_text = conversation.to_string();
    assert!(
        details.get("conversation_id").and_then(Value::as_str) == Some(conversation_text.as_str()),
        "the audit row names the conversation: {details}"
    );
    assert_eq!(
        details.get("surface_id").and_then(Value::as_str),
        Some(surface_id.as_str()),
        "the audit row names the surface"
    );
    assert_eq!(
        details.get("code").and_then(Value::as_str),
        Some("undeclared_context_key"),
        "the refusal code is recorded"
    );
    assert_eq!(refusal.2.as_deref(), Some("conversation"));
    assert_eq!(refusal.3, Some(conversation));

    let text = details.to_string();
    assert!(
        !text.contains("4111111111111111"),
        "no PAN digit run in the audit row: {text}"
    );
    assert!(
        !text.contains("secret-note-value"),
        "no raw note in the audit row: {text}"
    );
    assert!(
        !text.contains("the-refusal"),
        "no raw context value in the audit row: {text}"
    );
}

/// SURFACE-CAPS.7.2 — the route OpenAPI documents 409, the refusal codes and the required
/// timestamp.
#[test]
fn openapi_documents_409_and_required_timestamp() {
    let spec = conveyor_api::openapi();
    let path = "/api/copilot/conversations/{id}/surface/actions";
    let encoded = path.replace('~', "~0").replace('/', "~1");
    let post = spec
        .pointer(&format!("/paths/{encoded}/post"))
        .expect("the surface action route is in the OpenAPI document");
    let responses = post
        .get("responses")
        .and_then(Value::as_object)
        .expect("the route has responses");
    assert!(
        responses.contains_key("409"),
        "409 is documented: {responses:?}"
    );
    assert!(
        responses
            .get("403")
            .and_then(|response| response.get("description"))
            .and_then(Value::as_str)
            .is_some_and(|description| description.contains("surface_action_forbidden")),
        "403 documents surface_action_forbidden"
    );

    let schema = spec
        .pointer("/components/schemas/SurfaceActionIn")
        .expect("SurfaceActionIn schema");
    let required: BTreeSet<&str> = schema
        .get("required")
        .and_then(Value::as_array)
        .expect("required list")
        .iter()
        .filter_map(Value::as_str)
        .collect();
    assert!(
        required.contains("timestamp"),
        "timestamp is required in the schema: {required:?}"
    );
    let properties = schema
        .get("properties")
        .and_then(Value::as_object)
        .expect("schema properties");
    assert!(properties.contains_key("timestamp"));
    assert!(properties.contains_key("action_nonce"));

    let description = responses
        .get("422")
        .and_then(|response| response.get("description"))
        .and_then(Value::as_str)
        .expect("422 description");
    let marker = "Refusal codes: ";
    let start = description
        .find(marker)
        .unwrap_or_else(|| panic!("the 422 description lists refusal codes: {description}"))
        + marker.len();
    let listed: BTreeSet<&str> = description[start..]
        .split(',')
        .map(str::trim)
        .filter(|code| !code.is_empty())
        .collect();
    let documented: BTreeSet<&str> = conveyor_api::copilot::surface::SURFACE_ACTION_REFUSAL_CODES
        .into_iter()
        .collect();
    assert_eq!(
        listed, documented,
        "the documented refusal codes equal the codes the handler can return"
    );
    for code in [
        "surface_action_timestamp_invalid",
        "surface_action_stale",
        "surface_action_replayed",
        "context_value_invalid",
        "undeclared_context_key",
    ] {
        assert!(
            documented.contains(code),
            "the new code {code} is documented"
        );
    }
}

/// SURFACE-CAPS.8.1 — concurrent same-nonce submits dispatch once and cross-tenant rows are
/// isolated.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn concurrent_same_nonce_dispatches_once_and_cross_tenant_is_isolated() {
    let pg = support::Pg::fresh().await;
    let seeded_a = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let seeded_b = support::seed(&pg, "dev-b", "bob", "Bob").await;
    let model = copilot::Model::start().await;
    let running = copilot::boot(&pg, &model).await;
    support::register_service_endpoint(
        &pg,
        TenantId::from_uuid(seeded_b.tenant_id).expect("non-nil tenant"),
        "llm_medium",
        &model.base,
        None,
    )
    .await;

    let approval_a = insert_approval(
        &pg,
        seeded_a.tenant_id,
        json!({"description": "Approve the first tenant definition"}),
    )
    .await;
    let conversation_a = conversation_with_subject(&running, TOKEN, "approval", approval_a).await;
    let (_turn, surface_a) = show_surface(
        &running,
        &model,
        TOKEN,
        conversation_a,
        "approval",
        "approval",
        approval_a,
    )
    .await;

    let approval_b = insert_approval(
        &pg,
        seeded_b.tenant_id,
        json!({"description": "Approve the second tenant definition"}),
    )
    .await;
    let conversation_b =
        conversation_with_subject(&running, "dev:bob", "approval", approval_b).await;
    let (_turn, surface_b) = show_surface(
        &running,
        &model,
        "dev:bob",
        conversation_b,
        "approval",
        "approval",
        approval_b,
    )
    .await;

    let body = json!({
        "surface_id": surface_a,
        "name": "approve",
        "source_component_id": "approve",
        "context": {
            "kind": "project_request.definition",
            "approval_id": approval_a.to_string()
        },
        "timestamp": fresh_timestamp(),
        "action_nonce": "shared-nonce-1"
    });
    let url = format!(
        "{}/api/copilot/conversations/{conversation_a}/surface/actions",
        running.base()
    );
    let mut handles = Vec::new();
    for _ in 0..2 {
        let url = url.clone();
        let body = body.clone();
        handles.push(tokio::spawn(async move {
            let response = reqwest::Client::new()
                .post(url)
                .header("authorization", format!("Bearer {TOKEN}"))
                .header("accept", "application/json")
                .json(&body)
                .send()
                .await
                .expect("post the concurrent surface action");
            let status = response.status().as_u16();
            let bytes = response.bytes().await.expect("response body");
            let value: Value = serde_json::from_slice(&bytes).unwrap_or(Value::Null);
            (status, value)
        }));
    }
    let mut results = Vec::new();
    for handle in handles {
        results.push(handle.await.expect("join the concurrent action"));
    }
    let admitted = results.iter().filter(|item| item.0 == 200).count();
    let replayed = results
        .iter()
        .find(|item| item.0 == 409)
        .expect("the other concurrent submit loses as a replay");
    assert_eq!(
        admitted, 1,
        "exactly one concurrent submit dispatches: {results:?}"
    );
    assert_eq!(
        results.iter().filter(|item| item.0 == 409).count(),
        1,
        "the other loses as a replay: {results:?}"
    );
    assert_eq!(
        replayed.1.get("type").and_then(Value::as_str),
        Some("surface_action_replayed"),
        "{replayed:?}"
    );
    assert_eq!(
        copilot::invocations(&pg, seeded_a.tenant_id, "approvals.decide").await,
        1,
        "one dispatch happens"
    );
    let decisions: i64 =
        sqlx::query_scalar("SELECT count(*) FROM approval_decision WHERE approval_id = $1")
            .bind(approval_a)
            .fetch_one(&pg.super_pool)
            .await
            .expect("decision count");
    assert_eq!(decisions, 1);
    let status_a: String = sqlx::query_scalar("SELECT status FROM approval WHERE id = $1")
        .bind(approval_a)
        .fetch_one(&pg.super_pool)
        .await
        .expect("approval status");
    assert_eq!(status_a, "approved");

    // The second tenant holding the same nonce value is unaffected.
    let (status, body_b) = post_action(
        &running,
        "dev:bob",
        conversation_b,
        json!({
            "surface_id": surface_b,
            "name": "approve",
            "source_component_id": "approve",
            "context": {
                "kind": "project_request.definition",
                "approval_id": approval_b.to_string()
            },
            "action_nonce": "shared-nonce-1"
        }),
    )
    .await;
    assert_eq!(
        status, 200,
        "the second tenant's same nonce is admitted: {body_b}"
    );
    assert_eq!(body_b["result"], "decision", "{body_b}");
    let status_b: String = sqlx::query_scalar("SELECT status FROM approval WHERE id = $1")
        .bind(approval_b)
        .fetch_one(&pg.super_pool)
        .await
        .expect("approval status b");
    assert_eq!(status_b, "approved");
    let tenant_rows: Vec<(Uuid, i64)> = sqlx::query_as(
        "SELECT tenant_id, count(*) FROM surface_action_nonce
          WHERE nonce = 'shared-nonce-1'
          GROUP BY tenant_id ORDER BY tenant_id",
    )
    .fetch_all(&pg.super_pool)
    .await
    .expect("nonce rows per tenant");
    assert_eq!(
        tenant_rows.len(),
        2,
        "one nonce row per tenant: {tenant_rows:?}"
    );
    assert!(tenant_rows.iter().all(|(_, count)| *count == 1));
}

/// SURFACE-CAPS.8.2 — a retried nonce after a committed decision invokes once and audits every
/// outcome.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn retried_nonce_after_committed_decision_invokes_once_and_audits() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let model = copilot::Model::start().await;
    let running = copilot::boot(&pg, &model).await;

    let approval_id = insert_approval(
        &pg,
        seeded.tenant_id,
        json!({"description": "Approve the portal definition"}),
    )
    .await;
    let conversation = conversation_with_subject(&running, TOKEN, "approval", approval_id).await;
    let (_turn, surface_id) = show_surface(
        &running,
        &model,
        TOKEN,
        conversation,
        "approval",
        "approval",
        approval_id,
    )
    .await;

    let body = json!({
        "surface_id": surface_id,
        "name": "approve",
        "source_component_id": "approve",
        "context": {
            "kind": "project_request.definition",
            "approval_id": approval_id.to_string()
        },
        "action_nonce": "n-1"
    });
    let (status, first) = post_action(&running, TOKEN, conversation, body.clone()).await;
    assert_eq!(status, 200, "{first}");
    assert_eq!(first["result"], "decision", "{first}");

    // The committed decision is not invoked or recorded a second time.
    let (status, retry) = post_action(&running, TOKEN, conversation, body).await;
    assert_eq!(status, 409, "{retry}");
    assert_eq!(retry["type"], "surface_action_replayed", "{retry}");
    assert_eq!(
        copilot::invocations(&pg, seeded.tenant_id, "approvals.decide").await,
        1
    );
    let decisions: i64 =
        sqlx::query_scalar("SELECT count(*) FROM approval_decision WHERE approval_id = $1")
            .bind(approval_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("decision count");
    assert_eq!(decisions, 1);

    // A separate invalid action is refused (undeclared context key).
    let (status, refused) = post_action(
        &running,
        TOKEN,
        conversation,
        json!({
            "surface_id": surface_id,
            "name": "approve",
            "source_component_id": "approve",
            "context": {
                "kind": "project_request.definition",
                "approval_id": approval_id.to_string(),
                "task_id": "raw-context-secret-42"
            },
            "action_nonce": "n-refused"
        }),
    )
    .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(refused["type"], "undeclared_context_key", "{refused}");

    let rows: Vec<(String, Value)> = sqlx::query_as(
        "SELECT status, details FROM audit_event
          WHERE tenant_id = $1 AND action = 'surface.action' AND resource_id = $2
          ORDER BY created_at, id",
    )
    .bind(seeded.tenant_id)
    .bind(conversation)
    .fetch_all(&pg.super_pool)
    .await
    .expect("surface action audit rows");
    let has = |status: &str, code: &str| {
        rows.iter().any(|(row_status, details)| {
            row_status.as_str() == status
                && details.get("code").and_then(Value::as_str) == Some(code)
        })
    };
    assert!(
        has("ok", "admitted"),
        "admitted outcome is audited: {rows:?}"
    );
    assert!(
        has("refused", "surface_action_replayed"),
        "replayed outcome is audited: {rows:?}"
    );
    assert!(
        has("refused", "undeclared_context_key"),
        "refused outcome is audited: {rows:?}"
    );
    for (_, details) in &rows {
        let text = details.to_string();
        assert!(
            !text.contains("raw-context-secret-42"),
            "no raw context value in an audit row: {text}"
        );
        assert!(
            details.get("context").is_none(),
            "no context object is persisted in the audit row: {details}"
        );
    }
}

/// SURFACE-CAPS.9.1 — context over total size, key count or depth is refused before hydration.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn context_over_total_size_or_depth_is_refused_before_hydration() {
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let model = copilot::Model::start().await;
    let running = copilot::boot(&pg, &model).await;

    let conversation = copilot::conversation(&running, TOKEN).await;
    let hits_before = model.hits();
    let turns_before = copilot::turns(&running, TOKEN, conversation).await["items"]
        .as_array()
        .expect("items")
        .len();

    // > 16 KiB serialized; the bogus surface_id would be surface_mismatch if hydration ran
    // first — the refusal must be context_value_invalid, proving the bound runs first.
    let (status, body) = post_action(
        &running,
        TOKEN,
        conversation,
        json!({
            "surface_id": "not-a-real-surface",
            "name": "submit",
            "source_component_id": "submit",
            "context": {"note": "x".repeat(17 * 1024)}
        }),
    )
    .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], "context_value_invalid", "{body}");

    // Nesting deeper than 8 levels.
    let mut nested = json!("leaf");
    for _ in 0..10 {
        nested = json!({"a": nested});
    }
    let (status, body) = post_action(
        &running,
        TOKEN,
        conversation,
        json!({
            "surface_id": "not-a-real-surface",
            "name": "submit",
            "source_component_id": "submit",
            "context": nested
        }),
    )
    .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], "context_value_invalid", "{body}");

    // More than 64 total keys.
    let mut many = serde_json::Map::new();
    for index in 0..65 {
        many.insert(format!("k{index}"), Value::from(1));
    }
    let (status, body) = post_action(
        &running,
        TOKEN,
        conversation,
        json!({
            "surface_id": "not-a-real-surface",
            "name": "submit",
            "source_component_id": "submit",
            "context": Value::Object(many)
        }),
    )
    .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], "context_value_invalid", "{body}");

    let turns_after = copilot::turns(&running, TOKEN, conversation).await["items"]
        .as_array()
        .expect("items")
        .len();
    assert_eq!(turns_after, turns_before, "no turn is recorded");
    assert_eq!(model.hits(), hits_before, "no model call is made");
}

/// SURFACE-CAPS.9.2 — an ownerless conversation surface action requires a tenant admin.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn ownerless_conversation_surface_action_requires_explicit_policy() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let model = copilot::Model::start().await;
    let running = copilot::boot(&pg, &model).await;

    let request_id = insert_project_request(&pg, seeded.tenant_id, "Launch the portal").await;
    let conversation =
        conversation_with_subject(&running, TOKEN, "project_request", request_id).await;
    let (_turn, surface_id) = show_surface(
        &running,
        &model,
        TOKEN,
        conversation,
        "intake",
        "project_request",
        request_id,
    )
    .await;
    sqlx::query("UPDATE conversation SET user_id = NULL WHERE id = $1")
        .bind(conversation)
        .execute(&pg.super_pool)
        .await
        .expect("make the conversation ownerless");
    copilot::member(&pg, seeded.tenant_id, "member1", "member").await;

    let (status, body) = post_action(
        &running,
        "dev:member1",
        conversation,
        json!({
            "surface_id": surface_id,
            "name": "submit",
            "source_component_id": "submit",
            "context": {
                "objective": "Member edit",
                "size_estimate": ["l"],
                "complexity": ["moderate"],
                "autonomy": ["approval"],
                "outputs": [{"name": "Business case", "selected": true}],
                "stage": "proposed"
            }
        }),
    )
    .await;
    assert_eq!(status, 403, "non-admin on ownerless conversation: {body}");
    assert_eq!(body["type"], "surface_action_forbidden", "{body}");
    let objective: Option<String> =
        sqlx::query_scalar("SELECT objective FROM project_request WHERE id = $1")
            .bind(request_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("request objective");
    assert_eq!(objective.as_deref(), Some("Launch the portal"));
    assert_eq!(
        copilot::invocations(&pg, seeded.tenant_id, "project_requests.update").await,
        0
    );

    // A tenant admin satisfies the explicit policy and is admitted.
    let (status, body) = post_action(
        &running,
        TOKEN,
        conversation,
        json!({
            "surface_id": surface_id,
            "name": "submit",
            "source_component_id": "submit",
            "context": {
                "objective": "Admin edit",
                "size_estimate": ["l"],
                "complexity": ["moderate"],
                "autonomy": ["approval"],
                "outputs": [{"name": "Business case", "selected": true}],
                "stage": "proposed"
            }
        }),
    )
    .await;
    assert_eq!(
        status, 200,
        "tenant admin on ownerless conversation: {body}"
    );
    let objective: Option<String> =
        sqlx::query_scalar("SELECT objective FROM project_request WHERE id = $1")
            .bind(request_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("request objective after admin edit");
    assert_eq!(objective.as_deref(), Some("Admin edit"));
}

/// SURFACE-CAPS.9.3 — a feedback turn body carries only the button's declared keys, bounded and
/// sanitised.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn feedback_turn_body_uses_declared_keys_only() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let model = copilot::Model::start().await;
    let running = copilot::boot(&pg, &model).await;

    let request_id = insert_project_request(&pg, seeded.tenant_id, "Launch the portal").await;
    let conversation =
        conversation_with_subject(&running, TOKEN, "project_request", request_id).await;
    let (_turn, surface_id) = show_surface(
        &running,
        &model,
        TOKEN,
        conversation,
        "definition",
        "project_request",
        request_id,
    )
    .await;
    let (status, hydrated) = get_surface(&running, TOKEN, conversation).await;
    assert_eq!(status, 200, "{hydrated}");
    let feedback_button = hydrated["surface"]["document"]["createSurface"]["components"]
        .as_array()
        .expect("components")
        .iter()
        .find(|component| component["id"] == "feedback-send")
        .expect("the feedback button");
    let declared: BTreeSet<&str> = feedback_button["action"]["event"]["context"]
        .as_object()
        .expect("declared context")
        .keys()
        .map(String::as_str)
        .collect();
    assert!(
        declared.contains("feedback"),
        "the definition feedback button declares feedback: {feedback_button}"
    );

    model.text("Feedback received.");
    let (status, body) = post_action(
        &running,
        TOKEN,
        conversation,
        json!({
            "surface_id": surface_id,
            "name": "feedback",
            "source_component_id": "feedback-send",
            "context": {
                "feedback": "Card 4111111111111111 please review",
                // `note` is a documented-but-undeclared key: it is admitted by the whitelist
                // exception yet must never reach the turn body.
                "note": "UNDECLARED-NOTE-VALUE"
            }
        }),
    )
    .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["result"], "turn", "{body}");

    let turn_body: String = sqlx::query_scalar(
        "SELECT body FROM conversation_turn
          WHERE tenant_id = $1 AND conversation_id = $2 AND role = 'user'
          ORDER BY seq DESC LIMIT 1",
    )
    .bind(seeded.tenant_id)
    .bind(conversation)
    .fetch_one(&pg.super_pool)
    .await
    .expect("user turn body");
    assert!(
        turn_body.contains("feedback"),
        "declared key present: {turn_body}"
    );
    assert!(
        turn_body.contains("[REDACTED]"),
        "the card-like run is redacted: {turn_body}"
    );
    assert!(
        !turn_body.contains("4111111111111111"),
        "no raw card-like run reaches the turn: {turn_body}"
    );
    assert!(
        !turn_body.contains("UNDECLARED-NOTE-VALUE") && !turn_body.contains("\"note\""),
        "no undeclared value reaches the turn: {turn_body}"
    );
}
