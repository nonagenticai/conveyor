//! #1822 U4 — timecoded annotations on run stages, through the action surface.
//!
//! `cargo test -p conveyor-actions --test annotations`.
//!
//! @verify=annotation-1 `create_list_tenant_scoped`: an annotation created on a video stage
//! returns its id, author, stage and open state, and lists against that stage.
//! @verify=annotation-2 `create_list_tenant_scoped`: another tenant lists nothing for that stage
//! and a direct read of its id is refused.
//! @verify=annotation-3 `update_body`: the author's edit returns the new body with the original
//! `created_at`; a non-author is refused.
//! @verify=annotation-4 `timecode_validation`: a timecode inside the run's probed 90 s duration
//! is stored and returned.
//! @verify=annotation-5 `timecode_validation`: an out-of-range timecode, an unprobed video stage
//! and a timecode on a non-video stage are each refused by name.
//! @verify=annotation-6 `lifecycle_transitions`: an open annotation applies with a resolution
//! reference, and a second apply is refused.
//! @verify=annotation-7 `lifecycle_transitions`: a dismissal requires a reason and is terminal;
//! a later apply is refused.
//! annotation-8 is the web e2e in `apps/web/e2e/studio.spec.ts`, which tags it; this file binds
//! the seven action-surface scenarios above and no eighth tag.

#[path = "support/mod.rs"]
mod support;

use conveyor_auth::Role;
use serde_json::{Value, json};
use uuid::Uuid;

/// The action surface as one actor in one tenant; the outcome or the refusal.
async fn invoke_as(
    pg: &support::Pg,
    tenant: conveyor_domain::TenantId,
    actor_id: Uuid,
    action: &str,
    input: Value,
) -> Result<conveyor_actions::InvokeOutcome, conveyor_actions::ActionError> {
    conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        tenant,
        conveyor_actions::InvokeRequest {
            credential_alias: None,
            action: action.to_owned(),
            input,
            precondition: None,
            idempotency_key: None,
            approval_id: None,
            actor_id,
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
}

/// A 200/201 action call; the output body or a panic naming the refusal.
async fn call(pg: &support::Pg, seeded: &support::Seeded, action: &str, input: Value) -> Value {
    let outcome = invoke_as(pg, seeded.tenant, seeded.user_id, action, input)
        .await
        .unwrap_or_else(|error| panic!("{action}: {error:?}"));
    assert!(
        matches!(outcome.status, 200 | 201),
        "{action}: {}",
        outcome.body
    );
    outcome.body["output"].clone()
}

/// An action call that must be refused; the refusal or a panic naming the success.
async fn refused(
    pg: &support::Pg,
    seeded: &support::Seeded,
    action: &str,
    input: Value,
) -> conveyor_actions::ActionError {
    refused_as(pg, seeded.tenant, seeded.user_id, action, input).await
}

/// The same, for an actor named explicitly (a second tenant or the reviewer seat).
async fn refused_as(
    pg: &support::Pg,
    tenant: conveyor_domain::TenantId,
    actor_id: Uuid,
    action: &str,
    input: Value,
) -> conveyor_actions::ActionError {
    invoke_as(pg, tenant, actor_id, action, input)
        .await
        .err()
        .unwrap_or_else(|| panic!("{action} unexpectedly succeeded"))
}

struct Fixture {
    pg: support::Pg,
    seeded: support::Seeded,
    video_step: Uuid,
    text_step: Uuid,
    unprobed_step: Uuid,
}

async fn insert_step(
    pg: &support::Pg,
    tenant_id: Uuid,
    run_id: Uuid,
    position: i32,
    action: &str,
    status: &str,
    output: Value,
) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO run_step (tenant_id, run_id, position, action, status, output)
         VALUES ($1, $2, $3, $4, $5, $6)
         RETURNING id",
    )
    .bind(tenant_id)
    .bind(run_id)
    .bind(position)
    .bind(action)
    .bind(status)
    .bind(output)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert a run step")
}

async fn insert_run(pg: &support::Pg, tenant_id: Uuid, project_id: Uuid) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO run (tenant_id, project_id, status) VALUES ($1, $2, 'succeeded')
         RETURNING id",
    )
    .bind(tenant_id)
    .bind(project_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert a run")
}

async fn fixture() -> Fixture {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let project: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name)
         VALUES ($1, 'ANNOT', 'Annotations fixture') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert a project");
    let run = insert_run(&pg, seeded.tenant_id, project).await;
    let video_step = insert_step(
        &pg,
        seeded.tenant_id,
        run,
        1,
        "media.produce_video",
        "succeeded",
        json!({}),
    )
    .await;
    insert_step(
        &pg,
        seeded.tenant_id,
        run,
        2,
        "media.probe_video",
        "succeeded",
        json!({"duration_seconds": 90.0}),
    )
    .await;
    let text_step = insert_step(
        &pg,
        seeded.tenant_id,
        run,
        3,
        "documents.compose",
        "succeeded",
        json!({}),
    )
    .await;
    // A second run with a video stage but no successful probe: a timecode cannot be validated.
    let unprobed_run = insert_run(&pg, seeded.tenant_id, project).await;
    let unprobed_step = insert_step(
        &pg,
        seeded.tenant_id,
        unprobed_run,
        1,
        "media.produce_video",
        "succeeded",
        json!({}),
    )
    .await;
    Fixture {
        pg,
        seeded,
        video_step,
        text_step,
        unprobed_step,
    }
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn create_list_tenant_scoped() {
    let f = fixture().await;
    let created = call(
        &f.pg,
        &f.seeded,
        "annotations.create",
        json!({"run_step_id": f.video_step, "body": "the cut lands too early", "timecode_ms": 42500}),
    )
    .await;
    assert_eq!(created["state"], "open");
    assert_eq!(created["author_id"], f.seeded.user_id.to_string());
    assert_eq!(created["run_step_id"], f.video_step.to_string());
    assert_eq!(created["timecode_ms"], 42500);
    let id = created["id"].as_str().expect("an id").to_owned();

    let listed = call(
        &f.pg,
        &f.seeded,
        "annotations.list",
        json!({"run_step_id": f.video_step}),
    )
    .await;
    let ids: Vec<String> = listed["items"]
        .as_array()
        .expect("items")
        .iter()
        .filter_map(|row| row["id"].as_str().map(str::to_owned))
        .collect();
    assert_eq!(ids, vec![id.clone()]);

    // A second tenant's list is empty, and a direct read of the id is refused.
    let other = support::seed(&f.pg, "dev-b", "bob", "Bob").await;
    let other_list = call(
        &f.pg,
        &other,
        "annotations.list",
        json!({"run_step_id": f.video_step}),
    )
    .await;
    assert!(
        other_list["items"].as_array().expect("items").is_empty(),
        "another tenant must list nothing: {other_list}"
    );
    let error = refused_as(
        &f.pg,
        other.tenant,
        other.user_id,
        "annotations.update",
        json!({"id": id, "body": "cross-tenant edit"}),
    )
    .await;
    assert_eq!(error.status, 404, "{error:?}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn update_body() {
    let f = fixture().await;
    let created = call(
        &f.pg,
        &f.seeded,
        "annotations.create",
        json!({"run_step_id": f.video_step, "body": "first note"}),
    )
    .await;
    let id = created["id"].as_str().expect("an id").to_owned();
    let created_at = created["created_at"].clone();
    let updated = call(
        &f.pg,
        &f.seeded,
        "annotations.update",
        json!({"id": id, "body": "a clearer note"}),
    )
    .await;
    assert_eq!(updated["body"], "a clearer note");
    assert_eq!(updated["created_at"], created_at);
    assert_eq!(updated["state"], "open");

    // The tenant's other admin is not the author.
    let reviewer: Uuid =
        sqlx::query_scalar("SELECT id FROM app_user WHERE oidc_subject = 'dev:reviewer'")
            .fetch_one(&f.pg.super_pool)
            .await
            .expect("the reviewer fixture");
    let error = refused_as(
        &f.pg,
        f.seeded.tenant,
        reviewer,
        "annotations.update",
        json!({"id": id, "body": "not mine to edit"}),
    )
    .await;
    assert_eq!(error.status, 409, "{error:?}");
    assert_eq!(error.code, "annotation_not_author", "{error:?}");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn timecode_validation() {
    let f = fixture().await;
    let stored = call(
        &f.pg,
        &f.seeded,
        "annotations.create",
        json!({"run_step_id": f.video_step, "body": "in range", "timecode_ms": 42500}),
    )
    .await;
    assert_eq!(stored["timecode_ms"], 42500);

    let error = refused(
        &f.pg,
        &f.seeded,
        "annotations.create",
        json!({"run_step_id": f.video_step, "body": "past the end", "timecode_ms": 120000}),
    )
    .await;
    assert_eq!(error.status, 422, "{error:?}");
    assert_eq!(error.errors[0].code, "out_of_range", "{error:?}");

    let error = refused(
        &f.pg,
        &f.seeded,
        "annotations.create",
        json!({"run_step_id": f.unprobed_step, "body": "no probe", "timecode_ms": 1000}),
    )
    .await;
    assert_eq!(error.status, 422, "{error:?}");
    assert_eq!(error.errors[0].code, "requires_probe", "{error:?}");

    let error = refused(
        &f.pg,
        &f.seeded,
        "annotations.create",
        json!({"run_step_id": f.text_step, "body": "not a video", "timecode_ms": 1000}),
    )
    .await;
    assert_eq!(error.status, 422, "{error:?}");
    assert_eq!(error.errors[0].code, "requires_video_stage", "{error:?}");
}

/// MEM-2 — an annotation detached by `run.prune` still decodes through the action surface and
/// serialises both run links as `null`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn detached_annotation_decodes_through_the_action() {
    let f = fixture().await;
    let created = call(
        &f.pg,
        &f.seeded,
        "annotations.create",
        json!({"run_step_id": f.video_step, "body": "survives the run"}),
    )
    .await;
    let id = created["id"].as_str().expect("an id").to_owned();
    let annotation = Uuid::parse_str(&id).expect("uuid");
    sqlx::query("UPDATE run_annotation SET run_id = NULL, run_step_id = NULL WHERE id = $1")
        .bind(annotation)
        .execute(&f.pg.super_pool)
        .await
        .expect("detach the annotation as run.prune does");
    let updated = call(
        &f.pg,
        &f.seeded,
        "annotations.update",
        json!({"id": id, "body": "still editable when detached"}),
    )
    .await;
    assert_eq!(updated["body"], "still editable when detached");
    assert!(updated["run_id"].is_null(), "detached run_id is null");
    assert!(
        updated["run_step_id"].is_null(),
        "detached run_step_id is null"
    );
}

/// MEM-2 follow-up: a detached annotation (both run links NULL after `run.prune`) still applies
/// and dismisses through the action surface, returning terminal state with null links.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn detached_annotations_apply_and_dismiss() {
    let f = fixture().await;
    let applied = call(
        &f.pg,
        &f.seeded,
        "annotations.create",
        json!({"run_step_id": f.video_step, "body": "survives prune and applies"}),
    )
    .await;
    let applied_id = applied["id"].as_str().expect("an id").to_owned();
    let applied_uuid = Uuid::parse_str(&applied_id).expect("uuid");
    sqlx::query("UPDATE run_annotation SET run_id = NULL, run_step_id = NULL WHERE id = $1")
        .bind(applied_uuid)
        .execute(&f.pg.super_pool)
        .await
        .expect("detach the annotation as run.prune does");
    let done = call(
        &f.pg,
        &f.seeded,
        "annotations.apply",
        json!({"id": applied_id, "resolution_ref": "edit/99"}),
    )
    .await;
    assert_eq!(done["state"], "applied");
    assert_eq!(done["resolution_ref"], "edit/99");
    assert!(done["run_id"].is_null(), "detached run_id is null: {done}");
    assert!(
        done["run_step_id"].is_null(),
        "detached run_step_id is null: {done}"
    );

    let dismissed = call(
        &f.pg,
        &f.seeded,
        "annotations.create",
        json!({"run_step_id": f.video_step, "body": "survives prune and dismisses"}),
    )
    .await;
    let dismissed_id = dismissed["id"].as_str().expect("an id").to_owned();
    let dismissed_uuid = Uuid::parse_str(&dismissed_id).expect("uuid");
    sqlx::query("UPDATE run_annotation SET run_id = NULL, run_step_id = NULL WHERE id = $1")
        .bind(dismissed_uuid)
        .execute(&f.pg.super_pool)
        .await
        .expect("detach the annotation as run.prune does");
    let closed = call(
        &f.pg,
        &f.seeded,
        "annotations.dismiss",
        json!({"id": dismissed_id, "reason": "out of scope after prune"}),
    )
    .await;
    assert_eq!(closed["state"], "dismissed");
    assert_eq!(closed["dismiss_reason"], "out of scope after prune");
    assert!(
        closed["run_id"].is_null(),
        "detached run_id is null: {closed}"
    );
    assert!(
        closed["run_step_id"].is_null(),
        "detached run_step_id is null: {closed}"
    );
}

// @verify=M5A-ST-3.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn lifecycle_transitions() {
    let f = fixture().await;
    let applied = call(
        &f.pg,
        &f.seeded,
        "annotations.create",
        json!({"run_step_id": f.video_step, "body": "trim the intro"}),
    )
    .await;
    let applied_id = applied["id"].as_str().expect("an id").to_owned();
    let done = call(
        &f.pg,
        &f.seeded,
        "annotations.apply",
        json!({"id": applied_id, "resolution_ref": "edit/42"}),
    )
    .await;
    assert_eq!(done["state"], "applied");
    assert_eq!(done["resolution_ref"], "edit/42");
    let error = refused(
        &f.pg,
        &f.seeded,
        "annotations.apply",
        json!({"id": applied_id, "resolution_ref": "edit/43"}),
    )
    .await;
    assert_eq!(error.status, 409, "{error:?}");
    assert_eq!(error.code, "annotation_not_open", "{error:?}");

    let dismissed = call(
        &f.pg,
        &f.seeded,
        "annotations.create",
        json!({"run_step_id": f.video_step, "body": "cut this"}),
    )
    .await;
    let dismissed_id = dismissed["id"].as_str().expect("an id").to_owned();
    let error = refused(
        &f.pg,
        &f.seeded,
        "annotations.dismiss",
        json!({"id": dismissed_id, "reason": ""}),
    )
    .await;
    assert_eq!(error.status, 422, "{error:?}");
    assert_eq!(error.errors[0].code, "required", "{error:?}");
    let closed = call(
        &f.pg,
        &f.seeded,
        "annotations.dismiss",
        json!({"id": dismissed_id, "reason": "out of scope for this cut"}),
    )
    .await;
    assert_eq!(closed["state"], "dismissed");
    assert_eq!(closed["dismiss_reason"], "out of scope for this cut");
    let error = refused(
        &f.pg,
        &f.seeded,
        "annotations.apply",
        json!({"id": dismissed_id, "resolution_ref": "edit/44"}),
    )
    .await;
    assert_eq!(error.status, 409, "{error:?}");
    assert_eq!(error.code, "annotation_not_open", "{error:?}");
}
