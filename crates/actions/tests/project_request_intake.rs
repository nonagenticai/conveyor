//! S4 unit 4.1 — the backend intake lifecycle on `project_request` (D91, migration 0224/0225).
//!
//! Covers create/update/get round-trip of the intake fields, the approve preconditions and
//! typed 422 refusals, reject's `declined` stage, promotion to a project (autonomy ceiling +
//! deliverables), promotion to a programme (autonomy ceiling, outputs stay), and the
//! `project_request.clarify` approval lifecycle whose answer updates the request.
//!
//! Every call runs through the real HTTP action surface on a fresh Postgres 19 database; the
//! assertions read the database on the superuser pool where RLS would hide a leak.

use crate::support;

use conveyor_store::begin_scoped;
use serde_json::{Value, json};
use uuid::Uuid;

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

fn error_fields(body: &Value) -> Vec<String> {
    body["errors"]
        .as_array()
        .map(|items| {
            items
                .iter()
                .filter_map(|error| error["field"].as_str().map(str::to_owned))
                .collect()
        })
        .unwrap_or_default()
}

fn assert_field_error(body: &Value, field: &str) {
    let fields = error_fields(body);
    assert!(
        fields.iter().any(|name| name == field),
        "expected a 422 naming {field:?}; body was {body}"
    );
}

/// A fresh database with the online catalogue (promotion builds a board from it), the dev
/// principal `dev:alice` (+ `dev:reviewer`) and the served router.
async fn fixture() -> (support::Pg, support::Running, support::Seeded) {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    conveyor_actions::board::matrix::clear_cache();
    let running = support::Running::start(&pg).await;
    (pg, running, seeded)
}

/// A create input that satisfies every approve precondition at `stage = proposed`.
fn base_create(external_ref: &str) -> Value {
    json!({
        "external_ref": external_ref,
        "external_origin": "control-plane",
        "payload": {"title": "Intake"},
        "objective": "Deliver the customer portal",
        "size_estimate": "m",
        "complexity": "moderate",
        "autonomy": "approval",
        "outputs": ["Business case", {"title": "Delivery plan", "note": "phase one"}],
        "stage": "proposed",
    })
}

async fn create(running: &support::Running, input: Value) -> (u16, Value) {
    running
        .invoke(
            "project_requests.create",
            "dev:alice",
            input,
            None,
            None,
            None,
        )
        .await
}

async fn create_ok(running: &support::Running, input: Value) -> Value {
    let (status, body) = create(running, input).await;
    assert_eq!(status, 201, "{body}");
    output(&body).clone()
}

async fn approve(running: &support::Running, id: &str) -> (u16, Value) {
    running
        .invoke(
            "project_requests.approve",
            "dev:alice",
            json!({ "id": id }),
            None,
            None,
            None,
        )
        .await
}

async fn create_and_approve(running: &support::Running, input: Value) -> Value {
    let created = create_ok(running, input).await;
    let id = created["id"].as_str().expect("request id").to_owned();
    let (status, body) = approve(running, &id).await;
    assert_eq!(status, 200, "approve {id}: {body}");
    assert_eq!(output(&body)["status"], "approved");
    assert_eq!(output(&body)["stage"], "accepted");
    output(&body).clone()
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn intake_fields_round_trip_through_create_update_get_and_list() {
    let (pg, running, seeded) = fixture().await;
    let conversation_id: Uuid = sqlx::query_scalar(
        "INSERT INTO conversation (tenant_id, user_id, title)
         VALUES ($1, $2, 'Intake conversation') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(seeded.user_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert a conversation");

    let mut input = base_create("intake-round-trip");
    input["objective"] = json!("Build the customer portal");
    input["size_estimate"] = json!("l");
    input["complexity"] = json!("high");
    input["autonomy"] = json!("assist");
    input["outputs"] = json!(["Business case", {"title": "Delivery plan", "note": "phase one"}]);
    input["stage"] = json!("scoping");
    input["conversation_id"] = json!(conversation_id);
    input["requested_by"] = json!(seeded.user_id);
    input["scope_kind"] = json!("project");

    let created = create_ok(&running, input).await;
    let id = created["id"].as_str().expect("request id").to_owned();
    assert_eq!(created["objective"], "Build the customer portal");
    assert_eq!(created["size_estimate"], "l");
    assert_eq!(created["complexity"], "high");
    assert_eq!(created["autonomy"], "assist");
    assert_eq!(
        created["outputs"],
        json!([
            {"title": "Business case", "note": ""},
            {"title": "Delivery plan", "note": "phase one"}
        ]),
        "outputs are normalised to {{title, note}} objects"
    );
    assert_eq!(created["stage"], "scoping");
    assert_eq!(created["conversation_id"], conversation_id.to_string());
    assert_eq!(created["requested_by"], seeded.user_id.to_string());
    assert_eq!(created["scope_kind"], "project");
    assert!(
        created["scope_id"].is_null(),
        "scope_id is stamped only by promote: {created}"
    );
    assert_eq!(created["version"], 1);

    let (status, body) = running
        .invoke(
            "project_requests.update",
            "dev:alice",
            json!({
                "id": id,
                "objective": "Build the customer portal v2",
                "size_estimate": "xl",
                "complexity": "unknown",
                "autonomy": "automatic",
                "outputs": [{"title": "Business case", "note": "updated"}],
                "stage": "proposed",
                "scope_kind": "programme",
            }),
            Some("\"1\""),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let updated = output(&body);
    assert_eq!(updated["version"], 2);
    assert_eq!(updated["objective"], "Build the customer portal v2");
    assert_eq!(updated["size_estimate"], "xl");
    assert_eq!(updated["complexity"], "unknown");
    assert_eq!(updated["autonomy"], "automatic");
    assert_eq!(
        updated["outputs"],
        json!([{"title": "Business case", "note": "updated"}])
    );
    assert_eq!(updated["stage"], "proposed");
    assert_eq!(updated["scope_kind"], "programme");
    assert!(updated["scope_id"].is_null());

    let (status, body) = running
        .invoke(
            "project_requests.get",
            "dev:alice",
            json!({ "id": id }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let fetched = output(&body);
    assert_eq!(fetched["objective"], "Build the customer portal v2");
    assert_eq!(fetched["stage"], "proposed");
    assert_eq!(fetched["size_estimate"], "xl");
    assert_eq!(fetched["scope_kind"], "programme");
    assert!(fetched["scope_id"].is_null());
    assert_eq!(fetched["conversation_id"], conversation_id.to_string());

    let (status, body) = running
        .invoke(
            "project_requests.list",
            "dev:alice",
            json!({"status": "draft"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let items = output(&body)["items"].as_array().expect("items");
    let row = items
        .iter()
        .find(|row| row["id"] == id.as_str())
        .unwrap_or_else(|| panic!("the request is in the list: {body}"));
    assert_eq!(row["objective"], "Build the customer portal v2");
    assert_eq!(row["stage"], "proposed");
    assert_eq!(row["autonomy"], "automatic");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn intake_validation_refuses_bad_vocabularies_pair_and_references() {
    let (pg, running, seeded) = fixture().await;

    // A missing conversation id in this tenant is a 422 naming conversation_id.
    let mut input = base_create("bad-conversation");
    input["conversation_id"] = json!(Uuid::now_v7());
    let (status, body) = create(&running, input).await;
    assert_eq!(status, 422, "{body}");
    assert_field_error(&body, "conversation_id");

    // A missing requested_by user is a 422 naming requested_by.
    let mut input = base_create("bad-requested-by");
    input["requested_by"] = json!(Uuid::now_v7());
    let (status, body) = create(&running, input).await;
    assert_eq!(status, 422, "{body}");
    assert_field_error(&body, "requested_by");

    // Vocabularies are typed field errors.
    for (field, value) in [
        ("size_estimate", json!("huge")),
        ("complexity", json!("extreme")),
        ("autonomy", json!("full")),
        ("stage", json!("finished")),
        ("scope_kind", json!("portfolio")),
    ] {
        let mut input = base_create(&format!("bad-{field}"));
        input[field] = value;
        let (status, body) = create(&running, input).await;
        assert_eq!(status, 422, "{field}: {body}");
        assert_field_error(&body, field);
    }

    // `scope_kind` is accepted without `scope_id` (the promote target kind); `scope_id` is
    // output-only and a caller-supplied value is refused on both create and update.
    let mut input = base_create("bad-scope-id-create");
    input["scope_kind"] = json!("project");
    input["scope_id"] = json!(Uuid::now_v7());
    let (status, body) = create(&running, input).await;
    assert_eq!(status, 422, "{body}");
    assert_field_error(&body, "scope_id");

    let created = create_ok(&running, base_create("scope-id-update")).await;
    let scope_update_id = created["id"].as_str().expect("request id").to_owned();
    let (status, body) = running
        .invoke(
            "project_requests.update",
            "dev:alice",
            json!({"id": scope_update_id, "scope_id": Uuid::now_v7()}),
            Some("\"1\""),
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_field_error(&body, "scope_id");

    // Outputs must be an array with unique, non-blank titles.
    let mut input = base_create("bad-outputs-dup");
    input["outputs"] = json!(["Business case", "business case"]);
    let (status, body) = create(&running, input).await;
    assert_eq!(status, 422, "{body}");
    assert_field_error(&body, "outputs");
    let mut input = base_create("bad-outputs-shape");
    input["outputs"] = json!("not-an-array");
    let (status, body) = create(&running, input).await;
    assert_eq!(status, 422, "{body}");
    assert_field_error(&body, "outputs");

    // Nothing was written by a refused create.
    let rows: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM project_request WHERE tenant_id = $1 AND external_ref LIKE 'bad-%'",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count refused rows");
    assert_eq!(rows, 0, "a refused create writes no row");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn approve_refuses_missing_intake_fields_and_succeeds_at_proposed() {
    let (_pg, running, _seeded) = fixture().await;

    // A bare draft misses every approve precondition; the 422 names each field.
    let created = create_ok(
        &running,
        json!({
            "external_ref": "approve-empty",
            "external_origin": "control-plane",
        }),
    )
    .await;
    let id = created["id"].as_str().expect("request id").to_owned();
    let (status, body) = approve(&running, &id).await;
    assert_eq!(status, 422, "{body}");
    let fields = error_fields(&body);
    for expected in [
        "objective",
        "outputs",
        "size_estimate",
        "complexity",
        "autonomy",
        "stage",
    ] {
        assert!(
            fields.iter().any(|field| field == expected),
            "the 422 names {expected:?}: {body}"
        );
    }

    // A blank objective and an empty outputs array are refused even at stage proposed.
    let mut input = base_create("approve-blank-objective");
    input["objective"] = json!("   ");
    input["outputs"] = json!([]);
    let created = create_ok(&running, input).await;
    let id = created["id"].as_str().expect("request id").to_owned();
    let (status, body) = approve(&running, &id).await;
    assert_eq!(status, 422, "{body}");
    assert_field_error(&body, "objective");
    assert_field_error(&body, "outputs");

    // Missing size, complexity and autonomy each name their own field.
    for (field, external_ref) in [
        ("size_estimate", "approve-no-size"),
        ("complexity", "approve-no-complexity"),
        ("autonomy", "approve-no-autonomy"),
    ] {
        let mut input = base_create(external_ref);
        input[field] = Value::Null;
        let created = create_ok(&running, input).await;
        let id = created["id"].as_str().expect("request id").to_owned();
        let (status, body) = approve(&running, &id).await;
        assert_eq!(status, 422, "{field}: {body}");
        assert_field_error(&body, field);
    }

    // Not at stage proposed is refused, then an update to proposed lets approve land.
    let mut input = base_create("approve-wrong-stage");
    input["stage"] = json!("scoping");
    let created = create_ok(&running, input).await;
    let id = created["id"].as_str().expect("request id").to_owned();
    let (status, body) = approve(&running, &id).await;
    assert_eq!(status, 422, "{body}");
    assert_field_error(&body, "stage");

    let (status, body) = running
        .invoke(
            "project_requests.update",
            "dev:alice",
            json!({"id": id, "stage": "proposed"}),
            Some("\"1\""),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["version"], 2);

    let (status, body) = approve(&running, &id).await;
    assert_eq!(status, 200, "{body}");
    let approved = output(&body);
    assert_eq!(approved["status"], "approved");
    assert_eq!(approved["stage"], "accepted");
    assert_eq!(approved["version"], 3);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn reject_sets_status_rejected_and_stage_declined() {
    let (pg, running, seeded) = fixture().await;
    let created = create_ok(&running, base_create("reject-me")).await;
    let id = created["id"].as_str().expect("request id").to_owned();

    let (status, body) = running
        .invoke(
            "project_requests.reject",
            "dev:alice",
            json!({"id": id, "reason": "not a fit"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let rejected = output(&body);
    assert_eq!(rejected["status"], "rejected");
    assert_eq!(rejected["stage"], "declined");
    assert_eq!(rejected["version"], 2);

    let types: Vec<String> = sqlx::query_scalar(
        "SELECT type FROM event WHERE tenant_id = $1 AND aggregate_id = $2 ORDER BY seq",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(&id).expect("uuid"))
    .fetch_all(&pg.super_pool)
    .await
    .expect("read the request events");
    assert_eq!(
        types,
        vec!["project_request.created", "project_request.rejected"]
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn promote_to_project_sets_ceiling_creates_deliverables_and_stamps_scope() {
    let (pg, running, seeded) = fixture().await;
    let mut input = base_create("promote-project");
    input["scope_kind"] = json!("project");
    let approved = create_and_approve(&running, input).await;
    let id = approved["id"].as_str().expect("request id").to_owned();
    assert!(approved["scope_id"].is_null(), "{approved}");

    // The requested scope_kind chooses the project target; promote stamps scope_id.
    let (status, body) = running
        .invoke(
            "project_requests.promote",
            "dev:alice",
            json!({
                "id": id,
                "title": "Promoted project",
                "key": "INTAKE-PROJ",
                "project_type_code": "delivery",
                "board_template_code": "standard",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let promoted = output(&body);
    let project_id = promoted["project_id"]
        .as_str()
        .expect("project id")
        .to_owned();
    assert_eq!(promoted["scope_kind"], "project");
    assert_eq!(promoted["scope_id"], project_id);
    assert_eq!(promoted["project_key"], "INTAKE-PROJ");
    assert_eq!(promoted["request"]["status"], "promoted");
    assert_eq!(promoted["request"]["stage"], "accepted");
    assert_eq!(promoted["request"]["project_id"], project_id);
    assert_eq!(promoted["request"]["scope_kind"], "project");
    assert_eq!(promoted["request"]["scope_id"], project_id);
    assert_eq!(promoted["request"]["autonomy"], "approval");

    let project_uuid = Uuid::parse_str(&project_id).expect("project uuid");
    let ceiling: Option<String> =
        sqlx::query_scalar("SELECT autonomy_ceiling FROM project WHERE tenant_id = $1 AND id = $2")
            .bind(seeded.tenant_id)
            .bind(project_uuid)
            .fetch_one(&pg.super_pool)
            .await
            .expect("read the project's autonomy ceiling");
    assert_eq!(ceiling.as_deref(), Some("approval"));

    let deliverables: Vec<(String, String, String, String)> = sqlx::query_as(
        "SELECT name, kind, status, description
           FROM project_deliverable
          WHERE tenant_id = $1 AND project_id = $2
          ORDER BY name",
    )
    .bind(seeded.tenant_id)
    .bind(project_uuid)
    .fetch_all(&pg.super_pool)
    .await
    .expect("read the deliverables");
    assert_eq!(
        deliverables,
        vec![
            (
                "Business case".to_owned(),
                "output".to_owned(),
                "planned".to_owned(),
                String::new()
            ),
            (
                "Delivery plan".to_owned(),
                "output".to_owned(),
                "planned".to_owned(),
                "phase one".to_owned()
            ),
        ]
    );

    let payload: Value = sqlx::query_scalar(
        "SELECT payload FROM event
          WHERE tenant_id = $1 AND type = 'project_request.promoted' AND aggregate_id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(&id).expect("uuid"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("read the promoted event");
    assert_eq!(payload["scope_kind"], "project");
    assert_eq!(payload["scope_id"], project_id);
    assert_eq!(payload["project_id"], project_id);

    // Replaying the promoted external_ref with an invalid intake is still the 409 conflict
    // naming the scope, not a 422 from intake validation.
    let mut replay = base_create("promote-project");
    replay["size_estimate"] = json!("huge");
    let (status, body) = create(&running, replay).await;
    assert_eq!(status, 409, "{body}");
    let detail = body["detail"].as_str().unwrap_or_default();
    assert!(detail.contains("project"), "{detail}");
    assert!(detail.contains(&project_id), "{detail}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn promote_to_programme_sets_ceiling_and_keeps_outputs_on_the_request() {
    let (pg, running, seeded) = fixture().await;
    let mut input = base_create("promote-programme");
    input["autonomy"] = json!("assist");
    input["outputs"] = json!(["Roadmap"]);
    input["scope_kind"] = json!("programme");
    let approved = create_and_approve(&running, input).await;
    let id = approved["id"].as_str().expect("request id").to_owned();
    assert!(approved["scope_id"].is_null(), "{approved}");

    let (status, body) = running
        .invoke(
            "project_requests.promote",
            "dev:alice",
            json!({"id": id, "title": "Intake Programme"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let promoted = output(&body);
    let programme_id = promoted["scope_id"].as_str().expect("scope id").to_owned();
    assert_eq!(promoted["scope_kind"], "programme");
    assert!(promoted["project_id"].is_null(), "{promoted}");
    assert!(promoted["project_key"].is_null(), "{promoted}");
    assert_eq!(promoted["request"]["status"], "promoted");
    assert_eq!(promoted["request"]["stage"], "accepted");
    assert_eq!(promoted["request"]["scope_kind"], "programme");
    assert_eq!(promoted["request"]["scope_id"], programme_id);
    assert!(promoted["request"]["project_id"].is_null());
    assert_eq!(
        promoted["request"]["outputs"],
        json!([{"title": "Roadmap", "note": ""}]),
        "a programme's outputs stay on the request"
    );

    let programme_uuid = Uuid::parse_str(&programme_id).expect("programme uuid");
    let (name, ceiling): (String, Option<String>) = sqlx::query_as(
        "SELECT name, autonomy_ceiling FROM programme WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(programme_uuid)
    .fetch_one(&pg.super_pool)
    .await
    .expect("read the programme");
    assert_eq!(name, "Intake Programme");
    assert_eq!(ceiling.as_deref(), Some("assist"));

    let deliverables: i64 =
        sqlx::query_scalar("SELECT count(*) FROM project_deliverable WHERE tenant_id = $1")
            .bind(seeded.tenant_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("count deliverables");
    assert_eq!(
        deliverables, 0,
        "programme promotion writes no deliverables"
    );
    let projects: i64 = sqlx::query_scalar("SELECT count(*) FROM project WHERE tenant_id = $1")
        .bind(seeded.tenant_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("count projects");
    assert_eq!(projects, 0, "programme promotion writes no project");

    let payload: Value = sqlx::query_scalar(
        "SELECT payload FROM event
          WHERE tenant_id = $1 AND type = 'project_request.promoted' AND aggregate_id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(&id).expect("uuid"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("read the promoted event");
    assert_eq!(payload["scope_kind"], "programme");
    assert_eq!(payload["scope_id"], programme_id);
    assert!(payload["project_id"].is_null());

    // A re-post of the promoted programme request names the programme scope and id.
    let created = create(
        &running,
        json!({
            "external_ref": "promote-programme",
            "external_origin": "control-plane",
        }),
    )
    .await;
    assert_eq!(created.0, 409, "{}", created.1);
    let detail = created.1["detail"].as_str().unwrap_or_default();
    assert!(detail.contains("programme"), "{detail}");
    assert!(detail.contains(&programme_id), "{detail}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn promote_refuses_a_scope_kind_that_disagrees_with_the_request() {
    let (_pg, running, _seeded) = fixture().await;
    let mut input = base_create("scope-mismatch");
    input["scope_kind"] = json!("project");
    let approved = create_and_approve(&running, input).await;
    let id = approved["id"].as_str().expect("request id").to_owned();

    let (status, body) = running
        .invoke(
            "project_requests.promote",
            "dev:alice",
            json!({"id": id, "scope_kind": "programme", "title": "Wrong target"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_field_error(&body, "scope_kind");
    let (status, body) = running
        .invoke(
            "project_requests.get",
            "dev:alice",
            json!({"id": id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["status"], "approved");
    assert_eq!(output(&body)["scope_kind"], "project");
    assert!(output(&body)["scope_id"].is_null());
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn clarification_approval_names_missing_fields_and_its_answer_updates_the_request() {
    let (pg, running, seeded) = fixture().await;
    let created = create_ok(
        &running,
        json!({
            "external_ref": "clarify-me",
            "external_origin": "control-plane",
            "payload": {"title": "Clarify me"},
            "stage": "clarifying",
        }),
    )
    .await;
    let id = created["id"].as_str().expect("request id").to_owned();
    let request_id = Uuid::parse_str(&id).expect("request uuid");

    let approval_id = {
        let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
            .await
            .expect("scoped transaction");
        let record = conveyor_store::project_request::get_project_request_tx(
            &mut tx,
            seeded.tenant,
            request_id,
        )
        .await
        .expect("read the request")
        .expect("the request exists");
        let missing: Vec<String> = conveyor_store::project_request::missing_for_approval(&record)
            .into_iter()
            .map(str::to_owned)
            .collect();
        assert_eq!(
            missing,
            vec![
                "objective",
                "outputs",
                "size_estimate",
                "complexity",
                "autonomy",
                "stage"
            ],
            "every unmet approve field is named"
        );
        let approval = conveyor_store::project_request::open_project_request_clarification_tx(
            &mut tx,
            seeded.tenant,
            request_id,
            Some(seeded.user_id),
            &missing,
            Some("What should this request achieve?"),
        )
        .await
        .expect("open the clarification approval");
        tx.commit().await.expect("commit");
        approval.id
    };

    let (kind, gate, status, meta): (String, String, String, Value) = sqlx::query_as(
        "SELECT kind, gate, status, meta FROM approval WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(approval_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("read the clarification approval");
    assert_eq!(kind, "project_request.clarify");
    assert_eq!(gate, "project_request.clarify");
    assert_eq!(status, "pending");
    assert_eq!(meta["requires_answer"], json!(true));
    assert_eq!(meta["project_request_id"], json!(id.clone()));
    assert_eq!(
        meta["missing_fields"],
        json!([
            "objective",
            "outputs",
            "size_estimate",
            "complexity",
            "autonomy",
            "stage"
        ])
    );
    assert_eq!(meta["description"], "What should this request achieve?");
    assert_eq!(meta["target"], format!("project_request:{id}"));

    // An empty note is refused: the approval requires an answer.
    let (status, body) = running
        .invoke(
            "approvals.decide",
            "dev:reviewer",
            json!({"approval_id": approval_id, "decision": "approve"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_field_error(&body, "note");

    // The reviewer answers: the note is the objective, item_decisions carry the rest. The
    // real `approvals.decide` applies the answer to the request in the same transaction, with
    // no manual helper call.
    let (status, body) = running
        .invoke(
            "approvals.decide",
            "dev:reviewer",
            json!({
                "approval_id": approval_id,
                "decision": "approve",
                "note": "Deliver the customer portal",
                "item_decisions": {
                    "size_estimate": "m",
                    "complexity": "moderate",
                    "autonomy": "approval",
                    "outputs": ["Business case"],
                    "stage": "proposed",
                },
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["status"], "approved", "{body}");

    let read_request = |request_id: Uuid| {
        let pool = pg.runtime.clone();
        let tenant = seeded.tenant;
        async move {
            let mut tx = begin_scoped(&pool, tenant)
                .await
                .expect("scoped transaction");
            let record = conveyor_store::project_request::get_project_request_tx(
                &mut tx, tenant, request_id,
            )
            .await
            .expect("read the request")
            .expect("the request exists");
            tx.commit().await.expect("commit");
            record
        }
    };
    let updated = read_request(request_id).await;
    assert_eq!(
        updated.objective.as_deref(),
        Some("Deliver the customer portal"),
        "the decision note answers the missing objective"
    );
    assert_eq!(updated.size_estimate.as_deref(), Some("m"));
    assert_eq!(updated.complexity.as_deref(), Some("moderate"));
    assert_eq!(updated.autonomy.as_deref(), Some("approval"));
    assert_eq!(
        updated.outputs,
        json!([{"title": "Business case", "note": ""}])
    );
    assert_eq!(updated.stage, "proposed");
    assert_eq!(updated.version.get(), 2, "the answer bumped the request");

    // A repeated decide on the resolved gate is refused before apply; the request keeps the
    // first answer and does not bump again.
    let (status, body) = running
        .invoke(
            "approvals.decide",
            "dev:reviewer2",
            json!({
                "approval_id": approval_id,
                "decision": "approve",
                "note": "Overwrite the answer",
                "item_decisions": {"objective": "Overwritten", "stage": "scoping"},
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{body}");
    let unchanged = read_request(request_id).await;
    assert_eq!(
        unchanged.objective.as_deref(),
        Some("Deliver the customer portal")
    );
    assert_eq!(unchanged.stage, "proposed");
    assert_eq!(unchanged.version.get(), 2, "a replay applies nothing");

    let (status, body) = approve(&running, &id).await;
    assert_eq!(status, 200, "approve after clarification: {body}");
    assert_eq!(output(&body)["status"], "approved");
    assert_eq!(output(&body)["stage"], "accepted");

    // A reject decision records normally but never applies the item_decisions.
    let rejected_created = create_ok(
        &running,
        json!({
            "external_ref": "clarify-reject",
            "external_origin": "control-plane",
            "payload": {"title": "Clarify reject"},
            "stage": "clarifying",
        }),
    )
    .await;
    let reject_id = rejected_created["id"]
        .as_str()
        .expect("request id")
        .to_owned();
    let reject_request_id = Uuid::parse_str(&reject_id).expect("request uuid");
    let reject_approval_id = open_clarification(&pg, &seeded, reject_request_id).await;
    let (status, body) = running
        .invoke(
            "approvals.decide",
            "dev:reviewer",
            json!({
                "approval_id": reject_approval_id,
                "decision": "reject",
                "note": "Not enough information yet",
                "item_decisions": {"objective": "Must not apply", "stage": "proposed"},
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["status"], "rejected", "{body}");
    let unchanged = read_request(reject_request_id).await;
    assert_eq!(unchanged.objective, None, "a reject applies nothing");
    assert_eq!(unchanged.outputs, json!([]));
    assert_eq!(unchanged.stage, "clarifying");
    assert_eq!(unchanged.version.get(), 1);

    // A malformed answer fails the apply and rolls the decision transaction back.
    let bad_created = create_ok(
        &running,
        json!({
            "external_ref": "clarify-bad-answer",
            "external_origin": "control-plane",
            "payload": {"title": "Clarify bad answer"},
            "stage": "clarifying",
        }),
    )
    .await;
    let bad_id = bad_created["id"].as_str().expect("request id").to_owned();
    let bad_request_id = Uuid::parse_str(&bad_id).expect("request uuid");
    let bad_approval_id = open_clarification(&pg, &seeded, bad_request_id).await;
    let (status, body) = running
        .invoke(
            "approvals.decide",
            "dev:reviewer",
            json!({
                "approval_id": bad_approval_id,
                "decision": "approve",
                "note": "This answer has an invalid size",
                "item_decisions": {"size_estimate": "huge", "stage": "proposed"},
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_field_error(&body, "size_estimate");
    let (approval_status, decisions): (String, i64) = sqlx::query_as(
        "SELECT a.status,
                (SELECT count(*) FROM approval_decision d WHERE d.approval_id = a.id)
           FROM approval a
          WHERE a.tenant_id = $1 AND a.id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(bad_approval_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("read the clarification approval after the refused apply");
    assert_eq!(
        approval_status, "pending",
        "the refused apply rolled the decision back"
    );
    assert_eq!(decisions, 0, "no decision row survived the rollback");
    let unchanged = read_request(bad_request_id).await;
    assert_eq!(unchanged.objective, None);
    assert_eq!(unchanged.stage, "clarifying");
    assert_eq!(unchanged.version.get(), 1);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn clarify_action_opens_the_question_approval_and_its_answer_updates_the_request() {
    let (pg, running, seeded) = fixture().await;
    let created = create_ok(
        &running,
        json!({
            "external_ref": "clarify-action",
            "external_origin": "control-plane",
            "payload": {"title": "Clarify action"},
            "stage": "clarifying",
        }),
    )
    .await;
    let id = created["id"].as_str().expect("request id").to_owned();
    let request_id = Uuid::parse_str(&id).expect("request uuid");
    let missing = [
        "objective",
        "outputs",
        "size_estimate",
        "complexity",
        "autonomy",
        "stage",
    ];

    let (status, body) = running
        .invoke(
            "project_requests.clarify",
            "dev:alice",
            json!({
                "id": id,
                "missing_fields": missing,
                "question": "What should this request achieve?",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let approval = output(&body);
    let approval_id = approval["id"].as_str().expect("approval id").to_owned();
    assert_eq!(approval["gate"], "project_request.clarify");
    assert_eq!(approval["kind"], "project_request.clarify");
    assert_eq!(approval["status"], "pending");
    assert_eq!(approval["requires_answer"], true);
    assert_eq!(approval["target"], format!("project_request:{id}"));
    assert_eq!(approval["description"], "What should this request achieve?");
    assert_eq!(
        approval["requested_by"],
        seeded.user_id.to_string(),
        "the caller raising the question is the approval requester"
    );

    let approval_uuid = Uuid::parse_str(&approval_id).expect("approval uuid");
    let (kind, gate, status_col, meta): (String, String, String, Value) = sqlx::query_as(
        "SELECT kind, gate, status, meta FROM approval WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(approval_uuid)
    .fetch_one(&pg.super_pool)
    .await
    .expect("read the clarification approval");
    assert_eq!(kind, "project_request.clarify");
    assert_eq!(gate, "project_request.clarify");
    assert_eq!(status_col, "pending");
    assert_eq!(meta["requires_answer"], json!(true));
    assert_eq!(meta["project_request_id"], json!(id.clone()));
    assert_eq!(meta["missing_fields"], json!(missing));
    assert_eq!(meta["description"], "What should this request achieve?");
    assert_eq!(meta["target"], format!("project_request:{id}"));

    let (event_type, payload): (String, Value) = sqlx::query_as(
        "SELECT type, payload FROM event
          WHERE tenant_id = $1 AND aggregate_type = 'project_request'
            AND aggregate_id = $2 AND type = 'project_request.clarify_requested'",
    )
    .bind(seeded.tenant_id)
    .bind(request_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("read the clarify_requested event");
    assert_eq!(event_type, "project_request.clarify_requested");
    assert_eq!(payload["id"], json!(id.clone()));
    assert_eq!(payload["approval_id"], json!(approval_id.clone()));
    assert_eq!(payload["missing_fields"], json!(missing));

    // The answer through approvals.decide applies the item_decisions and the note objective to
    // the request in the same transaction.
    let (status, body) = running
        .invoke(
            "approvals.decide",
            "dev:reviewer",
            json!({
                "approval_id": approval_id,
                "decision": "approve",
                "note": "Deliver the customer portal",
                "item_decisions": {
                    "size_estimate": "m",
                    "complexity": "moderate",
                    "autonomy": "approval",
                    "outputs": ["Business case"],
                    "stage": "proposed",
                },
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["status"], "approved", "{body}");

    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scoped transaction");
    let updated =
        conveyor_store::project_request::get_project_request_tx(&mut tx, seeded.tenant, request_id)
            .await
            .expect("read the request")
            .expect("the request exists");
    tx.commit().await.expect("commit");
    assert_eq!(
        updated.objective.as_deref(),
        Some("Deliver the customer portal"),
        "the decision note answers the missing objective"
    );
    assert_eq!(updated.size_estimate.as_deref(), Some("m"));
    assert_eq!(updated.complexity.as_deref(), Some("moderate"));
    assert_eq!(updated.autonomy.as_deref(), Some("approval"));
    assert_eq!(
        updated.outputs,
        json!([{"title": "Business case", "note": ""}])
    );
    assert_eq!(updated.stage, "proposed");
    assert_eq!(updated.version.get(), 2, "the answer bumped the request");

    // The approval's requester is the principal who raised the question, never the request's
    // owner: the owner is the intended answerer and the separation rule refuses the approval
    // requester from deciding it.
    let reviewer_id = support::reviewer_id(&pg).await;
    let owned = create_ok(
        &running,
        json!({
            "external_ref": "clarify-requested-by",
            "external_origin": "control-plane",
            "payload": {"title": "Named requester"},
            "requested_by": seeded.user_id,
        }),
    )
    .await;
    let owned_id = owned["id"].as_str().expect("request id").to_owned();
    let (status, body) = running
        .invoke(
            "project_requests.clarify",
            "dev:reviewer",
            json!({"id": owned_id, "missing_fields": ["objective"]}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(
        output(&body)["requested_by"],
        reviewer_id.to_string(),
        "the caller who raised the question is the approval's requester, not the request owner"
    );
    assert_eq!(
        output(&body)["description"],
        "Clarify the project request: the approval is missing objective",
        "a default description names the missing fields"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn clarify_action_refuses_bad_fields_unknown_requests_and_non_editable_statuses() {
    let (pg, running, seeded) = fixture().await;
    let created = create_ok(
        &running,
        json!({
            "external_ref": "clarify-refusals",
            "external_origin": "control-plane",
            "payload": {"title": "Refusals"},
            "stage": "clarifying",
        }),
    )
    .await;
    let id = created["id"].as_str().expect("request id").to_owned();

    // A missing field outside the approve vocabulary is a 422 naming missing_fields.
    let (status, body) = running
        .invoke(
            "project_requests.clarify",
            "dev:alice",
            json!({"id": id, "missing_fields": ["not_a_field"]}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_field_error(&body, "missing_fields");

    // At least one missing field is required.
    let (status, body) = running
        .invoke(
            "project_requests.clarify",
            "dev:alice",
            json!({"id": id, "missing_fields": []}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_field_error(&body, "missing_fields");

    // Unknown request -> 404.
    let (status, body) = running
        .invoke(
            "project_requests.clarify",
            "dev:alice",
            json!({"id": Uuid::now_v7(), "missing_fields": ["objective"]}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 404, "{body}");
    assert_eq!(body["type"], "not_found", "{body}");

    // An approved request is no longer editable.
    let approved = create_and_approve(&running, base_create("clarify-approved")).await;
    let approved_id = approved["id"].as_str().expect("approved id").to_owned();
    let (status, body) = running
        .invoke(
            "project_requests.clarify",
            "dev:alice",
            json!({"id": approved_id, "missing_fields": ["objective"]}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "conflict", "{body}");

    // The store helper itself refuses a request that left the editable statuses, even when a
    // direct store caller bypasses the action's pre-check.
    let store_refusal = {
        let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
            .await
            .expect("scoped transaction");
        let approved_uuid = Uuid::parse_str(&approved_id).expect("approved uuid");
        let refused = conveyor_store::project_request::ensure_project_request_clarification_tx(
            &mut tx,
            seeded.tenant,
            approved_uuid,
            Some(seeded.user_id),
            &["objective".to_owned()],
            None,
        )
        .await;
        tx.rollback().await.expect("rollback");
        refused
    };
    match store_refusal {
        Err(conveyor_store::project_request::ClarificationOpenError::Store(
            conveyor_store::project_request::ProjectRequestStoreError::Locked { status },
        )) => assert_eq!(status, "approved"),
        other => panic!("the store helper must refuse an approved request, got {other:?}"),
    }

    // A promoted request is refused too.
    let mut promoted_input = base_create("clarify-promoted");
    promoted_input["scope_kind"] = json!("project");
    let promoted = create_and_approve(&running, promoted_input).await;
    let promoted_id = promoted["id"].as_str().expect("promoted id").to_owned();
    let (status, body) = running
        .invoke(
            "project_requests.promote",
            "dev:alice",
            json!({
                "id": promoted_id,
                "title": "Promoted clarification target",
                "key": "CLARIFY-PROMOTED",
                "project_type_code": "delivery",
                "board_template_code": "standard",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let (status, body) = running
        .invoke(
            "project_requests.clarify",
            "dev:alice",
            json!({"id": promoted_id, "missing_fields": ["objective"]}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "conflict", "{body}");

    // An expired request is refused as well.
    sqlx::query("UPDATE project_request SET status = 'expired' WHERE tenant_id = $1 AND id = $2")
        .bind(seeded.tenant_id)
        .bind(Uuid::parse_str(&id).expect("request uuid"))
        .execute(&pg.super_pool)
        .await
        .expect("expire the request");
    let (status, body) = running
        .invoke(
            "project_requests.clarify",
            "dev:alice",
            json!({"id": id, "missing_fields": ["objective"]}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "conflict", "{body}");

    // None of the refused calls wrote an approval row.
    let approvals: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM approval WHERE tenant_id = $1 AND kind = 'project_request.clarify'",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count clarification approvals");
    assert_eq!(approvals, 0, "a refused clarify writes no approval");

    // A rejected request stays editable and accepts a clarification question.
    let rejected = create_ok(
        &running,
        json!({
            "external_ref": "clarify-rejected-ok",
            "external_origin": "control-plane",
            "payload": {"title": "Rejected then clarified"},
            "stage": "clarifying",
        }),
    )
    .await;
    let rejected_id = rejected["id"].as_str().expect("request id").to_owned();
    let (status, body) = running
        .invoke(
            "project_requests.reject",
            "dev:alice",
            json!({"id": rejected_id, "reason": "needs clarification"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let (status, body) = running
        .invoke(
            "project_requests.clarify",
            "dev:alice",
            json!({"id": rejected_id, "missing_fields": ["objective"]}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["status"], "pending");
}

/// Open one clarification approval for `request_id` over all unmet approve fields, as the
/// intake flow does, and return its id.
async fn open_clarification(pg: &support::Pg, seeded: &support::Seeded, request_id: Uuid) -> Uuid {
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scoped transaction");
    let record =
        conveyor_store::project_request::get_project_request_tx(&mut tx, seeded.tenant, request_id)
            .await
            .expect("read the request")
            .expect("the request exists");
    let missing: Vec<String> = conveyor_store::project_request::missing_for_approval(&record)
        .into_iter()
        .map(str::to_owned)
        .collect();
    let approval = conveyor_store::project_request::open_project_request_clarification_tx(
        &mut tx,
        seeded.tenant,
        request_id,
        Some(seeded.user_id),
        &missing,
        Some("Clarify the request"),
    )
    .await
    .expect("open the clarification approval");
    tx.commit().await.expect("commit");
    approval.id
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn update_refuses_non_editable_statuses_before_the_version_check() {
    let (pg, running, seeded) = fixture().await;

    // A draft edits with its current version and refuses a stale one with 412 (unchanged).
    let draft = create_ok(&running, base_create("update-guard-draft")).await;
    let draft_id = draft["id"].as_str().expect("request id").to_owned();
    let (status, body) = running
        .invoke(
            "project_requests.update",
            "dev:alice",
            json!({"id": draft_id, "objective": "Edited draft"}),
            Some("\"1\""),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["version"], 2);
    assert_eq!(output(&body)["objective"], "Edited draft");
    let (status, body) = running
        .invoke(
            "project_requests.update",
            "dev:alice",
            json!({"id": draft_id, "objective": "Stale draft edit"}),
            Some("\"1\""),
            None,
            None,
        )
        .await;
    assert_eq!(status, 412, "{body}");
    assert_eq!(body["type"], "precondition-failed", "{body}");
    assert_eq!(body["current"]["version"], 2, "{body}");

    // A rejected request stays editable.
    let rejected = create_ok(&running, base_create("update-guard-rejected")).await;
    let rejected_id = rejected["id"].as_str().expect("request id").to_owned();
    let (status, body) = running
        .invoke(
            "project_requests.reject",
            "dev:alice",
            json!({"id": rejected_id, "reason": "needs work"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let rejected_version = output(&body)["version"].as_i64().expect("rejected version");
    let rejected_etag = format!("\"{rejected_version}\"");
    let (status, body) = running
        .invoke(
            "project_requests.update",
            "dev:alice",
            json!({"id": rejected_id, "objective": "Edited rejection"}),
            Some(rejected_etag.as_str()),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["objective"], "Edited rejection");

    // An approved request refuses edits at the current version, a stale version and with no
    // If-Match at all: the status refusal wins over the version comparison.
    let approved = create_and_approve(&running, base_create("update-guard-approved")).await;
    let approved_id = approved["id"].as_str().expect("request id").to_owned();
    let approved_version = approved["version"].as_i64().expect("approved version");
    let approved_uuid = Uuid::parse_str(&approved_id).expect("approved uuid");
    for if_match in [
        Some(format!("\"{approved_version}\"")),
        Some("\"1\"".to_owned()),
        None,
    ] {
        let (status, body) = running
            .invoke(
                "project_requests.update",
                "dev:alice",
                json!({"id": approved_id, "objective": "Should not stick"}),
                if_match.as_deref(),
                None,
                None,
            )
            .await;
        assert_eq!(status, 409, "{if_match:?}: {body}");
        assert_eq!(body["type"], "request_not_editable", "{if_match:?}: {body}");
        assert!(
            body["detail"]
                .as_str()
                .unwrap_or_default()
                .contains("approved"),
            "the refusal names the stored status: {body}"
        );
    }

    // A promoted request refuses edits at the current and a stale version.
    let mut promoted_input = base_create("update-guard-promoted");
    promoted_input["scope_kind"] = json!("project");
    let approved_for_promote = create_and_approve(&running, promoted_input).await;
    let promote_id = approved_for_promote["id"]
        .as_str()
        .expect("request id")
        .to_owned();
    let (status, body) = running
        .invoke(
            "project_requests.promote",
            "dev:alice",
            json!({
                "id": promote_id,
                "title": "Update guard project",
                "key": "UPDATE-GUARD",
                "project_type_code": "delivery",
                "board_template_code": "standard",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let promoted_version = output(&body)["request"]["version"]
        .as_i64()
        .expect("promoted version");
    for if_match in [
        Some(format!("\"{promoted_version}\"")),
        Some("\"1\"".to_owned()),
    ] {
        let (status, body) = running
            .invoke(
                "project_requests.update",
                "dev:alice",
                json!({"id": promote_id, "objective": "Should not stick"}),
                if_match.as_deref(),
                None,
                None,
            )
            .await;
        assert_eq!(status, 409, "{if_match:?}: {body}");
        assert_eq!(body["type"], "request_not_editable", "{if_match:?}: {body}");
        assert!(
            body["detail"]
                .as_str()
                .unwrap_or_default()
                .contains("promoted"),
            "the refusal names the stored status: {body}"
        );
    }

    // An expired request refuses edits at the current and a stale version.
    let expired = create_ok(&running, base_create("update-guard-expired")).await;
    let expired_id = expired["id"].as_str().expect("request id").to_owned();
    let expired_uuid = Uuid::parse_str(&expired_id).expect("expired uuid");
    sqlx::query(
        "UPDATE project_request SET status = 'expired', version = version + 1
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(expired_uuid)
    .execute(&pg.super_pool)
    .await
    .expect("expire the request");
    for if_match in [Some("\"2\"".to_owned()), Some("\"1\"".to_owned())] {
        let (status, body) = running
            .invoke(
                "project_requests.update",
                "dev:alice",
                json!({"id": expired_id, "objective": "Should not stick"}),
                if_match.as_deref(),
                None,
                None,
            )
            .await;
        assert_eq!(status, 409, "{if_match:?}: {body}");
        assert_eq!(body["type"], "request_not_editable", "{if_match:?}: {body}");
        assert!(
            body["detail"]
                .as_str()
                .unwrap_or_default()
                .contains("expired"),
            "the refusal names the stored status: {body}"
        );
    }

    // Every refused edit left the approved row untouched and announced nothing.
    let (objective, version): (Option<String>, i64) = sqlx::query_as(
        "SELECT objective, version FROM project_request WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(approved_uuid)
    .fetch_one(&pg.super_pool)
    .await
    .expect("read the approved request");
    assert_eq!(objective.as_deref(), Some("Deliver the customer portal"));
    assert_eq!(version, approved_version);
    let updated_events: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM event
          WHERE tenant_id = $1 AND aggregate_id = $2 AND type = 'project_request.updated'",
    )
    .bind(seeded.tenant_id)
    .bind(approved_uuid)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count update events for the locked request");
    assert_eq!(updated_events, 0, "a refused edit emits no event");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn store_update_guard_refuses_locked_rows_and_allows_editable_statuses() {
    let (pg, running, seeded) = fixture().await;
    let patch = conveyor_store::project_request::ProjectRequestUpdate {
        objective: Some(Some("Edited through the store".to_owned())),
        ..Default::default()
    };

    // A draft row is editable through the store directly.
    let draft = create_ok(&running, base_create("store-update-draft")).await;
    let draft_id = Uuid::parse_str(draft["id"].as_str().expect("request id")).expect("uuid");
    let draft_updated = {
        let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
            .await
            .expect("scoped transaction");
        let record = conveyor_store::project_request::get_project_request_tx(
            &mut tx,
            seeded.tenant,
            draft_id,
        )
        .await
        .expect("read the draft")
        .expect("the draft exists");
        assert_eq!(record.status, "draft");
        let updated = conveyor_store::project_request::update_project_request_tx(
            &mut tx,
            seeded.tenant,
            draft_id,
            &patch,
            record.version,
        )
        .await
        .expect("a draft update succeeds");
        tx.commit().await.expect("commit");
        updated.expect("the fresh version applies")
    };
    assert_eq!(
        draft_updated.objective.as_deref(),
        Some("Edited through the store")
    );
    assert_eq!(draft_updated.version.get(), 2);

    // A rejected row is editable through the store directly too.
    let rejected = create_ok(&running, base_create("store-update-rejected")).await;
    let rejected_id = Uuid::parse_str(rejected["id"].as_str().expect("request id")).expect("uuid");
    let (status, body) = running
        .invoke(
            "project_requests.reject",
            "dev:alice",
            json!({"id": rejected_id.to_string(), "reason": "needs work"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let rejected_updated = {
        let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
            .await
            .expect("scoped transaction");
        let record = conveyor_store::project_request::get_project_request_tx(
            &mut tx,
            seeded.tenant,
            rejected_id,
        )
        .await
        .expect("read the rejected request")
        .expect("the rejected request exists");
        assert_eq!(record.status, "rejected");
        let updated = conveyor_store::project_request::update_project_request_tx(
            &mut tx,
            seeded.tenant,
            rejected_id,
            &patch,
            record.version,
        )
        .await
        .expect("a rejected update succeeds");
        tx.commit().await.expect("commit");
        updated.expect("the fresh version applies")
    };
    assert_eq!(
        rejected_updated.objective.as_deref(),
        Some("Edited through the store")
    );

    // An approved row is refused by the store's own status guard, at the current version and
    // at a stale one — independent of the action's pre-check.
    let approved = create_and_approve(&running, base_create("store-update-approved")).await;
    let approved_id = Uuid::parse_str(approved["id"].as_str().expect("request id")).expect("uuid");
    {
        let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
            .await
            .expect("scoped transaction");
        let record = conveyor_store::project_request::get_project_request_tx(
            &mut tx,
            seeded.tenant,
            approved_id,
        )
        .await
        .expect("read the approved request")
        .expect("the approved request exists");
        assert_eq!(record.status, "approved");
        for expected in [record.version, conveyor_domain::Version::INITIAL] {
            let refused = conveyor_store::project_request::update_project_request_tx(
                &mut tx,
                seeded.tenant,
                approved_id,
                &patch,
                expected,
            )
            .await;
            match refused {
                Err(conveyor_store::project_request::ProjectRequestStoreError::Locked {
                    status,
                }) => assert_eq!(status, "approved"),
                other => {
                    panic!("an approved row must be Locked through the store, got {other:?}")
                }
            }
        }
        tx.rollback().await.expect("rollback");
    }

    // A promoted row is refused the same way.
    let mut promoted_input = base_create("store-update-promoted");
    promoted_input["scope_kind"] = json!("project");
    let approved_for_promote = create_and_approve(&running, promoted_input).await;
    let promote_id =
        Uuid::parse_str(approved_for_promote["id"].as_str().expect("request id")).expect("uuid");
    let (status, body) = running
        .invoke(
            "project_requests.promote",
            "dev:alice",
            json!({
                "id": promote_id.to_string(),
                "title": "Store update guard project",
                "key": "STORE-UPDATE-GUARD",
                "project_type_code": "delivery",
                "board_template_code": "standard",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    {
        let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
            .await
            .expect("scoped transaction");
        let record = conveyor_store::project_request::get_project_request_tx(
            &mut tx,
            seeded.tenant,
            promote_id,
        )
        .await
        .expect("read the promoted request")
        .expect("the promoted request exists");
        assert_eq!(record.status, "promoted");
        let refused = conveyor_store::project_request::update_project_request_tx(
            &mut tx,
            seeded.tenant,
            promote_id,
            &patch,
            record.version,
        )
        .await;
        match refused {
            Err(conveyor_store::project_request::ProjectRequestStoreError::Locked { status }) => {
                assert_eq!(status, "promoted");
            }
            other => panic!("a promoted row must be Locked through the store, got {other:?}"),
        }
        tx.rollback().await.expect("rollback");
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn clarify_action_reuses_a_pending_default_question_when_fields_are_reordered() {
    let (pg, running, seeded) = fixture().await;
    let created = create_ok(
        &running,
        json!({
            "external_ref": "clarify-reordered",
            "external_origin": "control-plane",
            "payload": {"title": "Reordered clarify"},
            "stage": "clarifying",
        }),
    )
    .await;
    let id = created["id"].as_str().expect("request id").to_owned();
    let request_id = Uuid::parse_str(&id).expect("request uuid");

    let (status, body) = running
        .invoke(
            "project_requests.clarify",
            "dev:alice",
            json!({"id": id, "missing_fields": ["objective", "outputs"]}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let first_id = output(&body)["id"]
        .as_str()
        .expect("approval id")
        .to_owned();
    assert_eq!(output(&body)["status"], "pending", "{body}");

    // The same field set in a different order produces the same default question and reuses
    // the pending approval: no second row and no second event.
    let (status, body) = running
        .invoke(
            "project_requests.clarify",
            "dev:alice",
            json!({"id": id, "missing_fields": ["outputs", "objective"]}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["id"], first_id, "{body}");
    assert_eq!(output(&body)["status"], "pending", "{body}");

    let approvals: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM approval
          WHERE tenant_id = $1 AND kind = 'project_request.clarify'
            AND meta->>'project_request_id' = $2",
    )
    .bind(seeded.tenant_id)
    .bind(request_id.to_string())
    .fetch_one(&pg.super_pool)
    .await
    .expect("count clarification approvals");
    assert_eq!(
        approvals, 1,
        "a reordered repeat inserts no second approval"
    );
    let events: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM event
          WHERE tenant_id = $1 AND aggregate_type = 'project_request'
            AND aggregate_id = $2 AND type = 'project_request.clarify_requested'",
    )
    .bind(seeded.tenant_id)
    .bind(request_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count clarify_requested events");
    assert_eq!(events, 1, "a reordered repeat emits no second event");

    // A different field set is still a conflict naming the pending approval.
    let (status, body) = running
        .invoke(
            "project_requests.clarify",
            "dev:alice",
            json!({"id": id, "missing_fields": ["objective", "size_estimate"]}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "conflict", "{body}");
    assert!(
        body["detail"]
            .as_str()
            .unwrap_or_default()
            .contains(&first_id),
        "the conflict names the pending approval: {body}"
    );

    // An explicit question is still different content from the pending default question.
    let (status, body) = running
        .invoke(
            "project_requests.clarify",
            "dev:alice",
            json!({
                "id": id,
                "missing_fields": ["objective", "outputs"],
                "question": "Which objective and outputs?",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "conflict", "{body}");
    assert!(
        body["detail"]
            .as_str()
            .unwrap_or_default()
            .contains(&first_id),
        "the conflict names the pending approval: {body}"
    );
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn clarify_action_dedupes_a_pending_question_and_reopens_after_a_decision() {
    let (pg, running, seeded) = fixture().await;
    let created = create_ok(
        &running,
        json!({
            "external_ref": "clarify-idempotent",
            "external_origin": "control-plane",
            "payload": {"title": "Idempotent clarify"},
            "stage": "clarifying",
        }),
    )
    .await;
    let id = created["id"].as_str().expect("request id").to_owned();
    let request_id = Uuid::parse_str(&id).expect("request uuid");
    let question = "What should this request achieve and by when?";

    let (status, body) = running
        .invoke(
            "project_requests.clarify",
            "dev:alice",
            json!({
                "id": id,
                "missing_fields": ["objective", "outputs"],
                "question": question,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let first_id = output(&body)["id"]
        .as_str()
        .expect("approval id")
        .to_owned();
    assert_eq!(output(&body)["status"], "pending", "{body}");

    let count_approvals = |request_id: Uuid| {
        let pool = pg.super_pool.clone();
        let tenant = seeded.tenant_id;
        async move {
            sqlx::query_scalar::<_, i64>(
                "SELECT count(*) FROM approval
                  WHERE tenant_id = $1 AND kind = 'project_request.clarify'
                    AND meta->>'project_request_id' = $2",
            )
            .bind(tenant)
            .bind(request_id.to_string())
            .fetch_one(&pool)
            .await
            .expect("count clarification approvals")
        }
    };
    let count_events = |request_id: Uuid| {
        let pool = pg.super_pool.clone();
        let tenant = seeded.tenant_id;
        async move {
            sqlx::query_scalar::<_, i64>(
                "SELECT count(*) FROM event
                  WHERE tenant_id = $1 AND aggregate_type = 'project_request'
                    AND aggregate_id = $2 AND type = 'project_request.clarify_requested'",
            )
            .bind(tenant)
            .bind(request_id)
            .fetch_one(&pool)
            .await
            .expect("count clarify_requested events")
        }
    };

    // Identical repeat: the same pending approval, with no new row and no new event.
    let (status, body) = running
        .invoke(
            "project_requests.clarify",
            "dev:alice",
            json!({
                "id": id,
                "missing_fields": ["objective", "outputs"],
                "question": question,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["id"], first_id, "{body}");
    assert_eq!(output(&body)["status"], "pending", "{body}");
    assert_eq!(
        count_approvals(request_id).await,
        1,
        "an identical repeat inserts no second approval"
    );
    assert_eq!(
        count_events(request_id).await,
        1,
        "an identical repeat emits no second event"
    );

    // A differing question while the first is pending is a 409 naming the pending approval.
    let (status, body) = running
        .invoke(
            "project_requests.clarify",
            "dev:alice",
            json!({
                "id": id,
                "missing_fields": ["objective", "outputs"],
                "question": "A different question entirely?",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "conflict", "{body}");
    assert!(
        body["detail"]
            .as_str()
            .unwrap_or_default()
            .contains(&first_id),
        "the conflict names the pending approval: {body}"
    );
    assert_eq!(count_approvals(request_id).await, 1);
    assert_eq!(count_events(request_id).await, 1);

    // Differing missing_fields with the same question is refused the same way.
    let (status, body) = running
        .invoke(
            "project_requests.clarify",
            "dev:alice",
            json!({
                "id": id,
                "missing_fields": ["objective", "size_estimate"],
                "question": question,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "conflict", "{body}");
    assert!(
        body["detail"]
            .as_str()
            .unwrap_or_default()
            .contains(&first_id),
        "the conflict names the pending approval: {body}"
    );
    assert_eq!(count_approvals(request_id).await, 1);

    // Once the pending approval is decided (a terminal status), a fresh question may open.
    let (status, body) = running
        .invoke(
            "approvals.decide",
            "dev:reviewer",
            json!({
                "approval_id": first_id,
                "decision": "reject",
                "note": "Not enough information yet",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["status"], "rejected", "{body}");

    let (status, body) = running
        .invoke(
            "project_requests.clarify",
            "dev:alice",
            json!({
                "id": id,
                "missing_fields": ["objective", "outputs"],
                "question": question,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let second_id = output(&body)["id"]
        .as_str()
        .expect("approval id")
        .to_owned();
    assert_ne!(
        second_id, first_id,
        "a terminal approval does not block a fresh question"
    );
    assert_eq!(output(&body)["status"], "pending", "{body}");
    assert_eq!(count_approvals(request_id).await, 2);
    assert_eq!(count_events(request_id).await, 2);
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn store_clarification_open_reuses_an_identical_pending_approval() {
    let (pg, running, seeded) = fixture().await;
    let created = create_ok(
        &running,
        json!({
            "external_ref": "clarify-store-dedupe",
            "external_origin": "control-plane",
            "payload": {"title": "Store clarify dedupe"},
            "stage": "clarifying",
        }),
    )
    .await;
    let request_id = Uuid::parse_str(created["id"].as_str().expect("request id")).expect("uuid");
    let missing = vec!["objective".to_owned(), "outputs".to_owned()];

    let first = {
        let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
            .await
            .expect("scoped transaction");
        let opened = conveyor_store::project_request::ensure_project_request_clarification_tx(
            &mut tx,
            seeded.tenant,
            request_id,
            Some(seeded.user_id),
            &missing,
            Some("What is the objective?"),
        )
        .await
        .expect("open the clarification approval");
        tx.commit().await.expect("commit");
        assert!(opened.created, "the first call inserts the approval");
        opened.approval.id
    };
    {
        let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
            .await
            .expect("scoped transaction");
        let opened = conveyor_store::project_request::ensure_project_request_clarification_tx(
            &mut tx,
            seeded.tenant,
            request_id,
            Some(seeded.user_id),
            &missing,
            Some("What is the objective?"),
        )
        .await
        .expect("reuse the clarification approval");
        tx.commit().await.expect("commit");
        assert!(!opened.created, "the identical repeat reuses the row");
        assert_eq!(opened.approval.id, first);
    }
    {
        let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
            .await
            .expect("scoped transaction");
        let refused = conveyor_store::project_request::open_project_request_clarification_tx(
            &mut tx,
            seeded.tenant,
            request_id,
            Some(seeded.user_id),
            &missing,
            Some("A different question?"),
        )
        .await;
        assert!(
            matches!(
                refused,
                Err(conveyor_store::project_request::ClarificationOpenError::Conflict {
                    approval_id,
                }) if approval_id == first
            ),
            "differing content is a conflict naming the pending approval"
        );
        tx.rollback().await.expect("rollback");
    }
    let approvals: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM approval
          WHERE tenant_id = $1 AND kind = 'project_request.clarify'
            AND meta->>'project_request_id' = $2",
    )
    .bind(seeded.tenant_id)
    .bind(request_id.to_string())
    .fetch_one(&pg.super_pool)
    .await
    .expect("count clarification approvals");
    assert_eq!(approvals, 1, "the store helper opened exactly one approval");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn clarify_requester_is_the_raiser_and_the_request_owner_answers_it() {
    let (pg, running, seeded) = fixture().await;
    let reviewer_id = support::reviewer_id(&pg).await;
    let created = create_ok(
        &running,
        json!({
            "external_ref": "clarify-owner-answers",
            "external_origin": "control-plane",
            "payload": {"title": "Owner answers"},
            "requested_by": seeded.user_id,
            "stage": "clarifying",
        }),
    )
    .await;
    let id = created["id"].as_str().expect("request id").to_owned();
    let request_id = Uuid::parse_str(&id).expect("request uuid");

    // The approval's requested_by is the principal who raised the question, never the request
    // owner: the owner is the intended answerer.
    let (status, body) = running
        .invoke(
            "project_requests.clarify",
            "dev:reviewer",
            json!({
                "id": id,
                "missing_fields": [
                    "objective",
                    "outputs",
                    "size_estimate",
                    "complexity",
                    "autonomy",
                    "stage",
                ],
                "question": "What should this request achieve?",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let approval = output(&body);
    let approval_id = approval["id"].as_str().expect("approval id").to_owned();
    assert_eq!(
        approval["requested_by"],
        reviewer_id.to_string(),
        "the raiser is the approval requester, not the request owner: {approval}"
    );
    let approval_uuid = Uuid::parse_str(&approval_id).expect("approval uuid");
    let stored_requested_by: Option<Uuid> =
        sqlx::query_scalar("SELECT requested_by FROM approval WHERE tenant_id = $1 AND id = $2")
            .bind(seeded.tenant_id)
            .bind(approval_uuid)
            .fetch_one(&pg.super_pool)
            .await
            .expect("read the approval requester");
    assert_eq!(stored_requested_by, Some(reviewer_id));
    let request_owner: Option<Uuid> = sqlx::query_scalar(
        "SELECT requested_by FROM project_request WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(request_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("read the request owner");
    assert_eq!(
        request_owner,
        Some(seeded.user_id),
        "the request owner stays on the request row"
    );

    // The request owner (a different principal from the raiser) decides the question: the
    // separation rule does not block the intended answerer and the answer updates the request.
    let (status, body) = running
        .invoke(
            "approvals.decide",
            "dev:alice",
            json!({
                "approval_id": approval_id,
                "decision": "approve",
                "note": "Deliver the customer portal",
                "item_decisions": {
                    "size_estimate": "m",
                    "complexity": "moderate",
                    "autonomy": "approval",
                    "outputs": ["Business case"],
                    "stage": "proposed",
                },
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["status"], "approved", "{body}");

    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scoped transaction");
    let updated =
        conveyor_store::project_request::get_project_request_tx(&mut tx, seeded.tenant, request_id)
            .await
            .expect("read the request")
            .expect("the request exists");
    tx.commit().await.expect("commit");
    assert_eq!(
        updated.objective.as_deref(),
        Some("Deliver the customer portal"),
        "the decision note answers the missing objective"
    );
    assert_eq!(updated.size_estimate.as_deref(), Some("m"));
    assert_eq!(updated.complexity.as_deref(), Some("moderate"));
    assert_eq!(updated.autonomy.as_deref(), Some("approval"));
    assert_eq!(
        updated.outputs,
        json!([{"title": "Business case", "note": ""}])
    );
    assert_eq!(updated.stage, "proposed");
    assert_eq!(updated.version.get(), 2, "the answer bumped the request");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn clarify_raised_by_the_request_owner_is_refused_as_a_self_decision() {
    let (pg, running, seeded) = fixture().await;
    let created = create_ok(
        &running,
        json!({
            "external_ref": "clarify-self-raised",
            "external_origin": "control-plane",
            "payload": {"title": "Self raised question"},
            "requested_by": seeded.user_id,
            "stage": "clarifying",
        }),
    )
    .await;
    let id = created["id"].as_str().expect("request id").to_owned();
    let request_id = Uuid::parse_str(&id).expect("request uuid");

    // The request owner raises the question herself, so she is the approval's requester.
    let (status, body) = running
        .invoke(
            "project_requests.clarify",
            "dev:alice",
            json!({
                "id": id,
                "missing_fields": ["objective"],
                "question": "What should this request achieve?",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let approval_id = output(&body)["id"]
        .as_str()
        .expect("approval id")
        .to_owned();
    assert_eq!(
        output(&body)["requested_by"],
        seeded.user_id.to_string(),
        "the owner raised the question, so the owner is its requester"
    );
    let approval_uuid = Uuid::parse_str(&approval_id).expect("approval uuid");

    // Separation refuses the requester deciding her own question; nothing is written.
    let (status, body) = running
        .invoke(
            "approvals.decide",
            "dev:alice",
            json!({
                "approval_id": approval_id,
                "decision": "approve",
                "note": "Answering my own question",
                "item_decisions": {"stage": "proposed"},
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "conflict", "{body}");
    assert_eq!(
        body["detail"], "the requester cannot decide their own gate",
        "the refusal must be the store's RequesterCannotDecide mapping: {body}"
    );
    let decisions: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM approval_decision
          WHERE tenant_id = $1 AND approval_id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(approval_uuid)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count decision rows");
    assert_eq!(
        decisions, 0,
        "a refused self-decision writes no decision row"
    );
    let approval_status: String =
        sqlx::query_scalar("SELECT status FROM approval WHERE tenant_id = $1 AND id = $2")
            .bind(seeded.tenant_id)
            .bind(approval_uuid)
            .fetch_one(&pg.super_pool)
            .await
            .expect("read the approval status");
    assert_eq!(approval_status, "pending", "the gate stays pending");
    let (objective, version): (Option<String>, i64) = sqlx::query_as(
        "SELECT objective, version FROM project_request WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(request_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("read the unchanged request");
    assert!(objective.is_none(), "the refused decision applies nothing");
    assert_eq!(version, 1, "the refused decision does not bump the request");

    // A distinct principal can still decide the pending question.
    let (status, body) = running
        .invoke(
            "approvals.decide",
            "dev:reviewer",
            json!({
                "approval_id": approval_id,
                "decision": "approve",
                "note": "Answered by the reviewer",
                "item_decisions": {"stage": "proposed"},
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["status"], "approved", "{body}");
}

/// Request classification is seeded open/handover. When `laya.classify` leaves no completed
/// exchange (no sealed `decision_model.token`), `ladder.evaluate` refuses the unverified call
/// key `422 laya_call_unverified` and writes no decision row; the caller applies the fail
/// policy, so the intake still opens for a human to classify.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn create_applies_the_open_handover_policy_when_no_laya_call_completed() {
    let (pg, running, seeded) = fixture().await;
    conveyor_store::seed_ladder::seed_decision_policies(&pg.owner, Some("dev-a"))
        .await
        .expect("seed the default decision policies");
    // Deliberately no `decision_model.token`: `laya.classify` answers 503 and leaves no call.

    let (status, body) = create(
        &running,
        json!({
            "external_ref": "no-classify-exchange",
            "external_origin": "control-plane",
            "payload": {"title": "Intake"},
        }),
    )
    .await;
    assert_eq!(status, 201, "{body}");
    assert_eq!(
        output(&body)["external_ref"],
        "no-classify-exchange",
        "{body}"
    );

    let count: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM decision WHERE tenant_id = $1 AND kind = 'request.classify'",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count request.classify decisions");
    assert_eq!(count, 0, "an unrecorded outage writes no decision row");
}
