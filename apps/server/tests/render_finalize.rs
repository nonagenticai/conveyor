//! #1749 M5V §5.2 action 15 / §6.6 step 5 — the runner result path finalizes a successful
//! `media.render_timeline` job automatically.
//!
//! Three properties:
//!
//! 1. **A succeeded render is finalized for its own job and tenant.** The render is started
//!    through the real `studio.render_start`, played by the pod's own store writes (attempt,
//!    artefact, result), then the worker's success arm — fenced finish, then the follow-up —
//!    writes the §6.6 documents, every one of them naming that job and owned by that tenant.
//! 2. **A finalize failure never reopens the job.** A succeeded render whose finalize has nothing
//!    to verify is refused by the action; the row stays `succeeded`, the invocation is recorded,
//!    the follow-up can run again, and the worker's ordinary dispatch still processes a job.
//! 3. **No other kind reaches the hook.**
//!
//! `cargo-guard.py test -p conveyor-server --test render_finalize`.

#[path = "../../../crates/actions/tests/support/mod.rs"]
mod support;

use conveyor_actions::{Authority, InvokeRequest, invoke, registry};
use conveyor_api::Config;
use conveyor_auth::Role;
use conveyor_domain::TenantId;
use conveyor_server::worker;
use conveyor_store as store;
use conveyor_store::begin_scoped;
use conveyor_store::runner::{ArtefactRow, Inserted, NewRun};
use serde_json::{Value, json};
use uuid::Uuid;

struct Fixture {
    pg: support::Pg,
    alice: support::Seeded,
    board_id: Uuid,
    list_id: Uuid,
}

async fn fixture() -> Fixture {
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let project: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name) VALUES ($1, 'M5V', 'M5V')
         RETURNING id",
    )
    .bind(alice.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the project");
    let board_id: Uuid = sqlx::query_scalar(
        "INSERT INTO board (tenant_id, project_id, name, position)
         VALUES ($1, $2, 'Board', 0) RETURNING id",
    )
    .bind(alice.tenant_id)
    .bind(project)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the board");
    let list_id: Uuid = sqlx::query_scalar(
        "INSERT INTO list (tenant_id, board_id, name, position, kind)
         VALUES ($1, $2, 'Active', 0, 'active') RETURNING id",
    )
    .bind(alice.tenant_id)
    .bind(board_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the lane");
    Fixture {
        pg,
        alice,
        board_id,
        list_id,
    }
}

/// One action invoked by the seeded tenant admin, through the real engine (never raw SQL).
fn request(seeded: &support::Seeded, action: &str, input: Value) -> InvokeRequest {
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
        authority: Authority::Role,
        request_id: Some(format!("rid-{action}")),
        trace_id: Some(format!("trace-{action}")),
        depth: 0,
        app_key: "conveyor-test".to_owned(),
        usage: None,
    }
}

async fn invoke_as(
    fx: &Fixture,
    action: &str,
    input: Value,
) -> Result<conveyor_actions::InvokeOutcome, conveyor_actions::ActionError> {
    invoke(
        &fx.pg.runtime,
        registry(),
        fx.alice.tenant,
        request(&fx.alice, action, input),
    )
    .await
}

fn uuid_of(body: &Value, field: &str) -> Uuid {
    body["output"][field]
        .as_str()
        .unwrap_or_else(|| panic!("{field} is not a string in {body}"))
        .parse()
        .expect("a uuid")
}

fn tiny_mp4() -> Vec<u8> {
    let mut bytes = vec![0x00, 0x00, 0x00, 0x18];
    bytes.extend_from_slice(b"ftypisom");
    bytes.extend_from_slice(&[0x00, 0x00, 0x02, 0x00]);
    bytes
}

/// The standard alphabet, so the test owes the `base64` crate nothing (not a dev-dependency of
/// this crate).
fn base64(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::new();
    for chunk in bytes.chunks(3) {
        let first = u32::from(chunk[0]);
        let second = chunk.get(1).copied().map(u32::from);
        let third = chunk.get(2).copied().map(u32::from);
        let value = (first << 16) | (second.unwrap_or(0) << 8) | third.unwrap_or(0);
        out.push(ALPHABET[((value >> 18) & 63) as usize] as char);
        out.push(ALPHABET[((value >> 12) & 63) as usize] as char);
        out.push(if second.is_some() {
            ALPHABET[((value >> 6) & 63) as usize] as char
        } else {
            '='
        });
        out.push(if third.is_some() {
            ALPHABET[(value & 63) as usize] as char
        } else {
            '='
        });
    }
    out
}

/// The plan document's exact bytes, through the document byte path the executor's input route
/// uses.
async fn plan_bytes(pg: &support::Pg, tenant: TenantId, id: Uuid) -> Vec<u8> {
    let mut tx = begin_scoped(&pg.runtime, tenant)
        .await
        .expect("scope the plan read");
    let loaded = conveyor_actions::documents::actions::fetch_bytes(
        &mut tx,
        tenant,
        id,
        "render_finalize_test",
    )
    .await
    .expect("fetch the plan bytes");
    tx.commit().await.expect("commit the plan read");
    loaded.bytes
}

async fn job_status(pg: &support::Pg, tenant: TenantId, id: Uuid) -> String {
    let mut tx = begin_scoped(&pg.runtime, tenant)
        .await
        .expect("scope the job read");
    let status: String =
        sqlx::query_scalar("SELECT status FROM job WHERE tenant_id = $1 AND id = $2")
            .bind(tenant.as_uuid())
            .bind(id)
            .fetch_one(&mut *tx)
            .await
            .expect("read the job row");
    tx.commit().await.expect("commit the job read");
    status
}

/// One finalize document's `meta`, as the §6.6 contract writes it.
async fn document_meta(pg: &support::Pg, tenant: TenantId, id: Uuid) -> Value {
    let mut tx = begin_scoped(&pg.runtime, tenant)
        .await
        .expect("scope the document read");
    let meta: Value =
        sqlx::query_scalar("SELECT meta FROM document WHERE tenant_id = $1 AND id = $2")
            .bind(tenant.as_uuid())
            .bind(id)
            .fetch_one(&mut *tx)
            .await
            .expect("read the document row");
    tx.commit().await.expect("commit the document read");
    meta
}

async fn document_in_category(
    pg: &support::Pg,
    tenant: TenantId,
    card_id: Uuid,
    category: &str,
) -> Uuid {
    let mut tx = begin_scoped(&pg.runtime, tenant)
        .await
        .expect("scope the category read");
    let id: Uuid = sqlx::query_scalar(
        "SELECT id FROM document
          WHERE tenant_id = $1 AND card_id = $2 AND category = $3 AND status = 'active'
          ORDER BY created_at DESC LIMIT 1",
    )
    .bind(tenant.as_uuid())
    .bind(card_id)
    .bind(category)
    .fetch_one(&mut *tx)
    .await
    .expect("read the category document");
    tx.commit().await.expect("commit the category read");
    id
}

async fn finalize_invocations(pg: &support::Pg, tenant: TenantId, job_id: Uuid) -> Vec<String> {
    sqlx::query_scalar(
        "SELECT outcome FROM action_invocation
          WHERE tenant_id = $1 AND action = 'studio.render_finalize' AND trace_id = $2
          ORDER BY created_at",
    )
    .bind(tenant.as_uuid())
    .bind(job_id.to_string())
    .fetch_all(&pg.super_pool)
    .await
    .expect("the finalize invocation rows")
}

/// Start a real final render through the action layer and return the card, job and plan.
///
/// The timeline carries one hash-resolved video source; `studio.render_start` derives and stores
/// the `studio.render-plan/1` document and enqueues the `media.render_timeline` row.
async fn start_a_render(fx: &Fixture) -> (Uuid, Uuid, Value) {
    let created = invoke_as(
        fx,
        "studio.project_create",
        json!({
            "board_id": fx.board_id,
            "list_id": fx.list_id,
            "name": "Launch film",
        }),
    )
    .await
    .expect("studio.project_create succeeds");
    let card_id = uuid_of(&created.body, "card_id");
    let timeline_id = uuid_of(&created.body, "timeline_document_id");

    let source = invoke_as(
        fx,
        "documents.create",
        json!({
            "title": "Camera A",
            "content_type": "video/mp4",
            "content_base64": base64(&tiny_mp4()),
        }),
    )
    .await
    .expect("documents.create succeeds");
    let source_id = uuid_of(&source.body, "id");
    let source_hash = source.body["output"]["content_hash"]
        .as_str()
        .expect("the source is hashed")
        .to_owned();
    invoke_as(
        fx,
        "studio.timeline_apply",
        json!({
            "document_id": timeline_id,
            "expected_version": 1,
            "patch": [{
                "op": "add",
                "path": "/tracks/0/clips/-",
                "value": {
                    "id": "clip_1",
                    "media_document_id": source_id,
                    "media_hash": source_hash,
                    "source_in_ticks": 0,
                    "source_out_ticks": 90_000,
                    "start_ticks": 0,
                    "speed": {"num": 1, "den": 1},
                    "fit": "cover",
                }
            }],
        }),
    )
    .await
    .expect("studio.timeline_apply succeeds");

    let started = invoke_as(
        fx,
        "studio.render_start",
        json!({
            "document_id": timeline_id,
            "expected_version": 2,
            "range": {"start_ticks": 0, "end_ticks": 30_000},
        }),
    )
    .await
    .expect("studio.render_start succeeds");
    let job_id = uuid_of(&started.body, "job_id");
    let plan_id = uuid_of(&started.body, "plan_document_id");
    let plan: Value = serde_json::from_slice(&plan_bytes(&fx.pg, fx.alice.tenant, plan_id).await)
        .expect("the plan is JSON");
    (card_id, job_id, plan)
}

/// Simulate the pod's half through the store's own attempt path: an output document with the
/// bytes, the attempt, its artefact row, the result document — then claim the row, exactly as
/// the worker's claim does.
async fn a_rendered_job(fx: &Fixture, job_id: Uuid, plan: &Value) -> store::jobs::Job {
    let tenant = fx.alice.tenant;
    let output = invoke_as(
        fx,
        "documents.create",
        json!({
            "title": "Rendered launch film",
            "content_type": "video/mp4",
            "content_base64": base64(&tiny_mp4()),
        }),
    )
    .await
    .expect("documents.create succeeds");
    let output_hash = output.body["output"]["content_hash"]
        .as_str()
        .expect("the render is hashed")
        .to_owned();
    let output_id = uuid_of(&output.body, "id");
    let object_key: Option<String> =
        sqlx::query_scalar("SELECT object_key FROM document WHERE tenant_id = $1 AND id = $2")
            .bind(tenant.as_uuid())
            .bind(output_id)
            .fetch_one(&fx.pg.super_pool)
            .await
            .expect("read the rendered bytes' key");
    let object_key = object_key.expect("the rendered bytes are stored");
    let rendered_len = tiny_mp4().len() as i64;

    // The executor also wrote one `segment-<index>.mp4` per plan segment (one here); the job
    // declares it, so the attempt stores it too.
    let mut segment_bytes = tiny_mp4();
    segment_bytes.push(0);
    let segment_output = invoke_as(
        fx,
        "documents.create",
        json!({
            "title": "Rendered segment 0",
            "content_type": "video/mp4",
            "content_base64": base64(&segment_bytes),
        }),
    )
    .await
    .expect("documents.create succeeds");
    let segment_hash = segment_output.body["output"]["content_hash"]
        .as_str()
        .expect("the segment is hashed")
        .to_owned();
    let segment_id = uuid_of(&segment_output.body, "id");
    let segment_key: Option<String> =
        sqlx::query_scalar("SELECT object_key FROM document WHERE tenant_id = $1 AND id = $2")
            .bind(tenant.as_uuid())
            .bind(segment_id)
            .fetch_one(&fx.pg.super_pool)
            .await
            .expect("read the segment bytes' key");
    let segment_key = segment_key.expect("the segment bytes are stored");
    let segment_len = segment_bytes.len() as i64;

    let claimed = store::jobs::claim(&fx.pg.runtime, tenant, 60)
        .await
        .expect("claim")
        .expect("the render job is due");
    assert_eq!(
        claimed.id, job_id,
        "the render job is the only claimable row"
    );

    let run = store::runner::begin(
        &fx.pg.runtime,
        tenant,
        &NewRun {
            job_id,
            attempt: claimed.attempts,
            image: "conveyor-media-ffmpeg:test",
            namespace: "conveyor-test",
            job_name: "render-timeline-test",
            instruction: json!({}),
        },
    )
    .await
    .expect("begin the attempt")
    .expect("a fresh attempt row");
    let inserted = store::runner::insert_artefact(
        &fx.pg.runtime,
        tenant,
        run.id,
        &ArtefactRow {
            name: "render.mp4".to_owned(),
            sha256: output_hash.clone(),
            bytes: rendered_len,
            content_type: "video/mp4".to_owned(),
            object_key,
        },
    )
    .await
    .expect("record the artefact");
    assert_eq!(inserted, Inserted::New);
    let inserted = store::runner::insert_artefact(
        &fx.pg.runtime,
        tenant,
        run.id,
        &ArtefactRow {
            name: "segment-0.mp4".to_owned(),
            sha256: segment_hash,
            bytes: segment_len,
            content_type: "video/mp4".to_owned(),
            object_key: segment_key,
        },
    )
    .await
    .expect("record the segment artefact");
    assert_eq!(inserted, Inserted::New);

    let segments = plan["segments"]
        .as_array()
        .unwrap_or_else(|| panic!("the plan carries segments: {plan}"));
    let segment_reports: Vec<Value> = segments
        .iter()
        .map(|segment| {
            json!({
                "index": segment["index"],
                "key": segment["key"],
                "reused": false,
            })
        })
        .collect();
    store::jobs::record_result(
        &fx.pg.runtime,
        tenant,
        job_id,
        json!({
            "status": "completed",
            "output": "render.mp4",
            "content_type": "video/mp4",
            "bytes": rendered_len,
            "sha256": output_hash,
            "width": 1920,
            "height": 1080,
            "fps": 30,
            "duration_seconds": 1.0,
            "quality": "final",
            "segments": segment_reports,
            "reused": [],
            "rendered": [0],
            "loudness": {"integrated_lufs": -14.0, "true_peak_db": -1.0},
        }),
    )
    .await
    .expect("record the result");
    store::runner::finish(&fx.pg.runtime, tenant, run.id, "succeeded")
        .await
        .expect("finish the attempt");
    claimed
}

#[tokio::test(flavor = "multi_thread")]
async fn a_succeeded_timeline_render_is_finalized_for_its_job_and_tenant() {
    let fx = fixture().await;
    let tenant = fx.alice.tenant;
    let (card_id, job_id, plan) = start_a_render(&fx).await;
    let claimed = a_rendered_job(&fx, job_id, &plan).await;

    // The worker's success arm, exactly as the runner result path runs it: fenced finish, then
    // the follow-up. The lease token is the claim's, so the finish is the real one.
    worker::finish_succeeded_with_follow_up(
        &fx.pg.runtime,
        "conveyor-test",
        tenant,
        &claimed,
        claimed.lease_token().expect("the claimed lease"),
    )
    .await;

    assert_eq!(
        job_status(&fx.pg, tenant, job_id).await,
        "succeeded",
        "the job is finished before the follow-up runs"
    );

    // Proven: finalize ran for THIS job, and every document it wrote is owned by THIS tenant.
    let tenants: Vec<Uuid> = sqlx::query_scalar(
        "SELECT DISTINCT tenant_id FROM document WHERE meta -> 'studio' ->> 'job_id' = $1",
    )
    .bind(job_id.to_string())
    .fetch_all(&fx.pg.super_pool)
    .await
    .expect("the finalize documents");
    assert!(!tenants.is_empty(), "finalize wrote its §6.6 documents");
    assert_eq!(
        tenants,
        vec![tenant.as_uuid()],
        "every finalize document belongs to the job's tenant"
    );

    // The export render document and the delivery manifest name this job and its plan.
    let export = document_in_category(&fx.pg, tenant, card_id, "render").await;
    let export_meta = document_meta(&fx.pg, tenant, export).await;
    assert_eq!(export_meta["studio"]["role"], "render");
    assert_eq!(export_meta["studio"]["job_id"], job_id.to_string());
    let manifest = document_in_category(&fx.pg, tenant, card_id, "delivery-manifest").await;
    let manifest_meta = document_meta(&fx.pg, tenant, manifest).await;
    assert_eq!(manifest_meta["studio"]["role"], "manifest");
    assert_eq!(manifest_meta["studio"]["job_id"], job_id.to_string());

    // And the engine recorded exactly one finalize invocation, traced to the job.
    assert_eq!(
        finalize_invocations(&fx.pg, tenant, job_id).await,
        vec!["ok".to_owned()],
        "the runner result path invoked studio.render_finalize once for this job"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_finalize_error_leaves_the_job_succeeded_and_the_worker_healthy() {
    let fx = fixture().await;
    let tenant = fx.alice.tenant;
    let (_, job_id, _) = start_a_render(&fx).await;

    // The pod never reported: there is no attempt, no artefact and no result to verify, so the
    // finalize action refuses — but only AFTER the success has already been written.
    let claimed = store::jobs::claim(&fx.pg.runtime, tenant, 60)
        .await
        .expect("claim")
        .expect("the render job is due");
    assert_eq!(claimed.id, job_id);
    let token = claimed.lease_token().expect("the claimed lease");
    worker::finish_succeeded_with_follow_up(
        &fx.pg.runtime,
        "conveyor-test",
        tenant,
        &claimed,
        token,
    )
    .await;

    // The refusal is recorded, and the job is still `succeeded`.
    assert_eq!(
        finalize_invocations(&fx.pg, tenant, job_id).await,
        vec!["refused".to_owned()],
        "the follow-up reached the action, which refused with nothing to verify"
    );
    assert_eq!(
        job_status(&fx.pg, tenant, job_id).await,
        "succeeded",
        "a finalize failure never reopens the job"
    );

    // An explicit retry remains possible: the same follow-up runs again and moves nothing.
    worker::finalize_succeeded_render(&fx.pg.runtime, "conveyor-test", tenant, &claimed).await;
    assert_eq!(job_status(&fx.pg, tenant, job_id).await, "succeeded");

    // The worker is healthy: its ordinary dispatch still processes a job after the failure.
    let config = Config::from_lookup(|key| match key {
        "CONVEYOR_DEV_AUTH" => Some("1".into()),
        "APP_KEY" => Some("conveyor".into()),
        _ => None,
    })
    .expect("test config");
    worker::run_kind(
        &fx.pg.runtime,
        &config,
        None,
        tenant,
        "event.prune",
        &json!({}),
    )
    .await
    .expect("the worker still processes an ordinary kind");
}

#[tokio::test(flavor = "multi_thread")]
async fn the_follow_up_never_runs_for_another_kind() {
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let tenant = alice.tenant;
    store::jobs::enqueue(
        &pg.runtime,
        tenant,
        "media.compile",
        &format!("compile-{}", Uuid::now_v7()),
        json!({}),
        None,
        2,
    )
    .await
    .expect("enqueue")
    .expect("a fresh dedupe key");
    let claimed = store::jobs::claim(&pg.runtime, tenant, 60)
        .await
        .expect("claim")
        .expect("the compile job is due");
    worker::finish_succeeded_with_follow_up(
        &pg.runtime,
        "conveyor-test",
        tenant,
        &claimed,
        claimed.lease_token().expect("the claimed lease"),
    )
    .await;

    assert_eq!(job_status(&pg, tenant, claimed.id).await, "succeeded");
    let invoked: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM action_invocation
          WHERE tenant_id = $1 AND action = 'studio.render_finalize'",
    )
    .bind(tenant.as_uuid())
    .fetch_one(&pg.super_pool)
    .await
    .expect("count the finalize invocations");
    assert_eq!(
        invoked, 0,
        "another kind never reaches the finalize follow-up"
    );
}
