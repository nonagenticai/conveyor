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

#[path = "copilot/mod.rs"]
mod copilot;

use reqwest::Method;
use serde_json::{Value, json};
use uuid::Uuid;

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

async fn post_action(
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
                }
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
