//! #1749 M5V W8 — the export half (§5.2 rows 13/15, §6.1, §6.6).
//!
//! `studio.render_start` derives the whole `studio.render-plan/1` plan in the action layer,
//! stores it as a document, and enqueues `media.render_timeline` at `quality:"final"`.
//! `studio.render_finalize` turns a succeeded job into the segment attachments, the `export`
//! render document, the `studio.render-report/1` report and the `conveyor.delivery/1` manifest,
//! idempotently, and records `meta.studio.last_render` on the timeline as a new revision.
//!
//! The plan assertions use the executor's own `Plan::parse`/`Plan::segment_key`, so the action's
//! emitted plan must be the schema authority's plan, not merely its own JSON.
//!
//! `cargo test -p conveyor-actions --test studio_render -- --nocapture`.

use crate::support;

use base64::Engine as _;
use conveyor_actions::{Authority, InvokeRequest, invoke, registry};
use conveyor_auth::Role;
use conveyor_domain::TenantId;
use conveyor_media::timeline::plan::{CaptionMode, Plan};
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

fn uuid_of(body: &Value, field: &str) -> Uuid {
    body["output"][field]
        .as_str()
        .unwrap_or_else(|| panic!("{field} is not a string in {body}"))
        .parse()
        .expect("a uuid")
}

async fn invoke_as(
    fx: &Fixture,
    actor: &support::Seeded,
    action: &str,
    input: Value,
) -> Result<conveyor_actions::InvokeOutcome, conveyor_actions::ActionError> {
    invoke(
        &fx.pg.runtime,
        registry(),
        actor.tenant,
        request(actor, action, input),
    )
    .await
}

fn tiny_mp4() -> Vec<u8> {
    let mut bytes = vec![0x00, 0x00, 0x00, 0x18];
    bytes.extend_from_slice(b"ftypisom");
    bytes.extend_from_slice(&[0x00, 0x00, 0x02, 0x00]);
    bytes
}

fn base64(bytes: &[u8]) -> String {
    base64::engine::general_purpose::STANDARD.encode(bytes)
}

/// One document row, as the finalize contract reads it.
struct StoredDocument {
    kind: String,
    card_id: Option<Uuid>,
    object_key: Option<String>,
    content_hash: Option<String>,
    body: Option<String>,
    meta: Value,
    category: Option<String>,
}

/// The `document` row `stored_document` reads, named so the query's annotation stays one alias
/// (`clippy::type_complexity` is denied by the repo's `-D warnings`).
type StoredDocumentRow = (
    String,
    Option<Uuid>,
    Option<String>,
    Option<String>,
    Option<String>,
    Value,
    Option<String>,
);

/// The `render-segment` document row the cache assertions read, named for the same reason.
type SegmentDocumentRow = (
    Uuid,
    String,
    Value,
    Option<String>,
    Option<String>,
    Option<String>,
);

async fn stored_document(pg: &support::Pg, tenant: TenantId, id: Uuid) -> StoredDocument {
    let mut tx = begin_scoped(&pg.runtime, tenant)
        .await
        .expect("scope the document read");
    let (kind, card_id, object_key, content_hash, body, meta, category): StoredDocumentRow =
        sqlx::query_as(
            "SELECT kind, card_id, object_key, content_hash, body, meta, category
           FROM document WHERE tenant_id = $1 AND id = $2",
        )
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_one(&mut *tx)
        .await
        .expect("read the document row");
    tx.commit().await.expect("commit the document read");
    StoredDocument {
        kind,
        card_id,
        object_key,
        content_hash,
        body,
        meta,
        category,
    }
}

async fn job_row(pg: &support::Pg, tenant: TenantId, id: Uuid) -> (String, String, Value) {
    let mut tx = begin_scoped(&pg.runtime, tenant)
        .await
        .expect("scope the job");
    let (kind, status, payload): (String, String, Value) =
        sqlx::query_as("SELECT kind, status, payload FROM job WHERE tenant_id = $1 AND id = $2")
            .bind(tenant.as_uuid())
            .bind(id)
            .fetch_one(&mut *tx)
            .await
            .expect("read the job row");
    tx.commit().await.expect("commit the job read");
    (kind, status, payload)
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
        "studio_render_test",
    )
    .await
    .expect("fetch the plan bytes");
    tx.commit().await.expect("commit the plan read");
    loaded.bytes
}

async fn timeline_state(pg: &support::Pg, tenant: TenantId, id: Uuid) -> (u64, Value, i64) {
    let mut tx = begin_scoped(&pg.runtime, tenant)
        .await
        .expect("scope the timeline read");
    let (version, meta): (i64, Value) =
        sqlx::query_as("SELECT version, meta FROM document WHERE tenant_id = $1 AND id = $2")
            .bind(tenant.as_uuid())
            .bind(id)
            .fetch_one(&mut *tx)
            .await
            .expect("read the timeline row");
    let revisions: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM revision
          WHERE tenant_id = $1 AND entity_type = 'document' AND entity_id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(id)
    .fetch_one(&mut *tx)
    .await
    .expect("count the timeline revisions");
    tx.commit().await.expect("commit the timeline read");
    (u64::try_from(version).unwrap_or_default(), meta, revisions)
}

async fn latest_revision_label(pg: &support::Pg, tenant: TenantId, id: Uuid) -> String {
    let mut tx = begin_scoped(&pg.runtime, tenant)
        .await
        .expect("scope the revision read");
    let label: String = sqlx::query_scalar(
        "SELECT label FROM revision
          WHERE tenant_id = $1 AND entity_type = 'document' AND entity_id = $2
          ORDER BY seq DESC LIMIT 1",
    )
    .bind(tenant.as_uuid())
    .bind(id)
    .fetch_one(&mut *tx)
    .await
    .expect("read the latest revision");
    tx.commit().await.expect("commit the revision read");
    label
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

async fn job_document_count(
    pg: &support::Pg,
    tenant: TenantId,
    card_id: Uuid,
    job_id: Uuid,
) -> i64 {
    let mut tx = begin_scoped(&pg.runtime, tenant)
        .await
        .expect("scope the document count");
    let count: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM document
          WHERE tenant_id = $1 AND card_id = $2 AND meta -> 'studio' ->> 'job_id' = $3",
    )
    .bind(tenant.as_uuid())
    .bind(card_id)
    .bind(job_id.to_string())
    .fetch_one(&mut *tx)
    .await
    .expect("count the finalize documents");
    tx.commit().await.expect("commit the document count");
    count
}

/// The whole export half: stale version refused, plan derived and parsed by the executor's own
/// schema, a queued job refused by finalize, then the succeeded job finalized into export +
/// report + manifest with the timeline's `last_render` recorded on a new revision; a second
/// finalize returns the same ids and writes nothing.
#[tokio::test(flavor = "multi_thread")]
async fn the_export_half_starts_and_finalizes_a_final_render_idempotently() {
    let fx = fixture().await;
    let tenant = fx.alice.tenant;
    let created = invoke_as(
        &fx,
        &fx.alice,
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

    // One stored, hash-resolved video source on the timeline's base track.
    let source = invoke_as(
        &fx,
        &fx.alice,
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
    let source_id_text = source_id.to_string();
    let source_hash = source.body["output"]["content_hash"]
        .as_str()
        .expect("the source is hashed")
        .to_owned();
    let applied = invoke_as(
        &fx,
        &fx.alice,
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
    assert_eq!(applied.body["output"]["version"], 2);
    let timeline_version = 2_u64;

    // (1) A stale expected_version is refused exactly as studio.preview_render refuses one.
    let stale = invoke_as(
        &fx,
        &fx.alice,
        "studio.render_start",
        json!({"document_id": timeline_id, "expected_version": 1}),
    )
    .await
    .expect_err("a stale render_start is refused");
    assert_eq!(stale.status, 409, "{stale:?}");
    assert_eq!(stale.code, "version_mismatch", "{stale:?}");

    // (2) The plan is derived, stored and enqueued as one final render.
    let started = invoke_as(
        &fx,
        &fx.alice,
        "studio.render_start",
        json!({
            "document_id": timeline_id,
            "expected_version": timeline_version,
            "range": {"start_ticks": 0, "end_ticks": 30_000},
        }),
    )
    .await
    .expect("studio.render_start succeeds");
    let job_id = uuid_of(&started.body, "job_id");
    let plan_id = uuid_of(&started.body, "plan_document_id");
    let plan_id_text = plan_id.to_string();

    let bytes = plan_bytes(&fx.pg, tenant, plan_id).await;
    let plan = Plan::parse(&bytes).expect("the action's plan parses as studio.render-plan/1");
    assert_eq!(plan.schema.as_deref(), Some("studio.render-plan/1"));
    assert_eq!(plan.settings.width, 1920);
    assert_eq!(plan.settings.height, 1080);
    assert_eq!(plan.settings.fps, 30);
    assert_eq!(plan.settings.sample_rate, 48_000);
    assert_eq!(plan.sources.len(), 1);
    assert_eq!(plan.sources[0].name, "inputs/source-0.mp4");
    assert_eq!(
        plan.sources[0].document_id.as_deref(),
        Some(source_id_text.as_str())
    );
    assert_eq!(
        plan.sources[0].sha256.as_deref(),
        Some(source_hash.as_str())
    );
    assert_eq!(plan.segments.len(), 1, "a 90 000-tick cut is one segment");
    for segment in &plan.segments {
        let recomputed =
            Plan::segment_key(&plan.settings, &segment.edl).expect("the segment key recomputes");
        assert_eq!(
            recomputed, segment.key,
            "segment {} key must recompute equal",
            segment.index
        );
    }
    assert_eq!(plan.segments[0].start_ticks, 0);
    assert_eq!(plan.segments[0].end_ticks, 90_000);
    let clips = plan.segments[0].edl.video_clips();
    assert_eq!(clips.len(), 1);
    assert_eq!(clips[0].source, "inputs/source-0.mp4");
    assert_eq!(clips[0].source_in_ticks, 0);
    assert_eq!(clips[0].source_out_ticks, Some(90_000));

    // The caption mode is `cue` when the project card selects none, and the card's
    // `studio.captions.mode` rides into a later plan's settings (§6.1).
    assert_eq!(plan.settings.caption_mode, CaptionMode::Cue);
    sqlx::query(
        "UPDATE card SET meta = jsonb_set(meta, '{studio,captions,mode}', '\"word\"')
         WHERE tenant_id = $1 AND id = $2",
    )
    .bind(fx.alice.tenant_id)
    .bind(card_id)
    .execute(&fx.pg.super_pool)
    .await
    .expect("select the word caption mode on the project card");
    let worded = invoke_as(
        &fx,
        &fx.alice,
        "studio.render_start",
        json!({"document_id": timeline_id, "expected_version": timeline_version}),
    )
    .await
    .expect("a render still starts with a caption mode on the project card");
    let worded_plan_id = uuid_of(&worded.body, "plan_document_id");
    let worded_plan = Plan::parse(&plan_bytes(&fx.pg, tenant, worded_plan_id).await)
        .expect("the word-mode plan parses");
    assert_eq!(worded_plan.settings.caption_mode, CaptionMode::Word);
    // Restore the project's settings so the rest of the case sees the card it created.
    sqlx::query(
        "UPDATE card SET meta = meta #- '{studio,captions}' WHERE tenant_id = $1 AND id = $2",
    )
    .bind(fx.alice.tenant_id)
    .bind(card_id)
    .execute(&fx.pg.super_pool)
    .await
    .expect("restore the project card's settings");

    let (kind, status, payload) = job_row(&fx.pg, tenant, job_id).await;
    assert_eq!(kind, "media.render_timeline");
    assert_eq!(status, "pending");
    assert_eq!(payload["params"]["quality"], "final");
    assert_eq!(payload["params"]["plan"]["document_id"], plan_id_text);
    assert_eq!(
        payload["params"]["plan"]["sha256"].as_str().map(str::len),
        Some(64)
    );
    assert_eq!(payload["params"]["settings"]["fps"], 30);
    assert_eq!(payload["params"]["range"]["start_ticks"], 0);
    assert_eq!(payload["params"]["range"]["end_ticks"], 30_000);
    let inputs = payload["inputs"]
        .as_array()
        .unwrap_or_else(|| panic!("the job declares inputs: {payload}"));
    assert!(
        inputs
            .iter()
            .any(|input| input["name"] == "plan" && input["document_id"] == plan_id_text),
        "the plan document is the reserved `plan` input: {inputs:?}"
    );
    assert!(
        inputs
            .iter()
            .any(|input| input["name"] == "source-0.mp4" && input["document_id"] == source_id_text),
        "the source document is a declared input: {inputs:?}"
    );
    let outputs = payload["outputs"]
        .as_array()
        .unwrap_or_else(|| panic!("the job declares outputs: {payload}"));
    let output_names: Vec<&str> = outputs
        .iter()
        .filter_map(|output| output["name"].as_str())
        .collect();
    assert_eq!(
        output_names,
        vec!["render.mp4", "segment-0.mp4"],
        "the final render and one artefact per plan segment are declared"
    );
    assert_eq!(outputs[0]["content_type"], "video/mp4");
    assert_eq!(outputs[1]["content_type"], "video/mp4");

    // (3) A queued job is not ready to finalize.
    let early = invoke_as(
        &fx,
        &fx.alice,
        "studio.render_finalize",
        json!({"job_id": job_id}),
    )
    .await
    .expect_err("a queued render is refused");
    assert_eq!(early.status, 409, "{early:?}");
    assert_eq!(early.code, "render_not_ready", "{early:?}");

    // (4) Simulate the runner's success through the store's own attempt path: an output document
    // with the bytes, the attempt, its artefact row, the result, and the job's success finish.
    let output = invoke_as(
        &fx,
        &fx.alice,
        "documents.create",
        json!({
            "title": "Rendered launch film",
            "content_type": "video/mp4",
            "content_base64": base64(&tiny_mp4()),
        }),
    )
    .await
    .expect("documents.create succeeds");
    let bytes_document = uuid_of(&output.body, "id");
    let output_hash = output.body["output"]["content_hash"]
        .as_str()
        .expect("the render is hashed")
        .to_owned();
    let output_row = stored_document(&fx.pg, tenant, bytes_document).await;
    let object_key = output_row
        .object_key
        .clone()
        .expect("the rendered bytes are stored");
    let rendered_len = tiny_mp4().len() as i64;

    // The executor also wrote one segment artefact; give it distinct bytes so the segment
    // document's stored object and hash are provably the artefact's, not the final render's.
    let mut segment_bytes = tiny_mp4();
    segment_bytes.push(0);
    let segment_output = invoke_as(
        &fx,
        &fx.alice,
        "documents.create",
        json!({
            "title": "Rendered segment 0",
            "content_type": "video/mp4",
            "content_base64": base64(&segment_bytes),
        }),
    )
    .await
    .expect("documents.create succeeds");
    let segment_bytes_document = uuid_of(&segment_output.body, "id");
    let segment_hash = segment_output.body["output"]["content_hash"]
        .as_str()
        .expect("the segment is hashed")
        .to_owned();
    let segment_row = stored_document(&fx.pg, tenant, segment_bytes_document).await;
    let segment_object_key = segment_row
        .object_key
        .clone()
        .expect("the segment bytes are stored");
    let segment_len = segment_bytes.len() as i64;

    let run = conveyor_store::runner::begin(
        &fx.pg.runtime,
        tenant,
        &NewRun {
            job_id,
            attempt: 1,
            image: "conveyor-media-ffmpeg:test",
            namespace: "conveyor-test",
            job_name: "render-timeline-test",
            instruction: json!({}),
        },
    )
    .await
    .expect("begin the attempt")
    .expect("a fresh attempt row");
    let inserted = conveyor_store::runner::insert_artefact(
        &fx.pg.runtime,
        tenant,
        run.id,
        &ArtefactRow {
            name: "render.mp4".to_owned(),
            sha256: output_hash.clone(),
            bytes: rendered_len,
            content_type: "video/mp4".to_owned(),
            object_key: object_key.clone(),
        },
    )
    .await
    .expect("record the artefact");
    assert_eq!(inserted, Inserted::New);
    let inserted = conveyor_store::runner::insert_artefact(
        &fx.pg.runtime,
        tenant,
        run.id,
        &ArtefactRow {
            name: "segment-0.mp4".to_owned(),
            sha256: segment_hash.clone(),
            bytes: segment_len,
            content_type: "video/mp4".to_owned(),
            object_key: segment_object_key.clone(),
        },
    )
    .await
    .expect("record the segment artefact");
    assert_eq!(inserted, Inserted::New);

    let segment_reports: Vec<Value> = plan
        .segments
        .iter()
        .map(|segment| json!({"index": segment.index, "key": segment.key, "reused": false}))
        .collect();
    conveyor_store::jobs::record_result(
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
    conveyor_store::runner::finish(&fx.pg.runtime, tenant, run.id, "succeeded")
        .await
        .expect("finish the attempt");

    let lease = Uuid::now_v7();
    sqlx::query(
        "UPDATE job SET status = 'running', lease_token = $3,
                        lease_until = now() + interval '5 minutes'
          WHERE id = $1 AND tenant_id = $2",
    )
    .bind(job_id)
    .bind(tenant.as_uuid())
    .bind(lease)
    .execute(&fx.pg.super_pool)
    .await
    .expect("mark the job running");
    assert!(
        conveyor_store::jobs::finish_succeeded(&fx.pg.runtime, tenant, job_id, lease)
            .await
            .expect("finish the job")
    );

    let (_, _, revisions_before) = timeline_state(&fx.pg, tenant, timeline_id).await;

    let finalized = invoke_as(
        &fx,
        &fx.alice,
        "studio.render_finalize",
        json!({"job_id": job_id}),
    )
    .await
    .expect("studio.render_finalize succeeds");
    assert_eq!(finalized.status, 200, "{:?}", finalized.body);
    let export_id = uuid_of(&finalized.body, "output_document_id");
    let manifest_id = uuid_of(&finalized.body, "manifest_document_id");
    let export_id_text = export_id.to_string();
    let manifest_id_text = manifest_id.to_string();

    // The export render document over the artefact's bytes.
    let export = stored_document(&fx.pg, tenant, export_id).await;
    assert_eq!(export.kind, "export");
    assert_eq!(export.card_id, Some(card_id));
    assert_eq!(export.object_key.as_deref(), Some(object_key.as_str()));
    assert_eq!(export.content_hash.as_deref(), Some(output_hash.as_str()));
    assert_eq!(export.category.as_deref(), Some("render"));
    assert_eq!(export.meta["studio"]["role"], "render");
    assert_eq!(export.meta["studio"]["plan_document_id"], plan_id_text);
    assert_eq!(
        export.meta["studio"]["timeline_document_id"],
        timeline_id.to_string()
    );
    assert_eq!(export.meta["studio"]["timeline_version"], 2);
    assert_eq!(export.meta["studio"]["caption_mode"], "none");
    assert_eq!(export.meta["studio"]["loudness"]["integrated_lufs"], -14.0);

    // One attachment document per plan segment, parented to the plan, and carrying the segment
    // ARTEFACT (object key, hash and size from the runner), not the EDL body.
    let mut tx = begin_scoped(&fx.pg.runtime, tenant)
        .await
        .expect("scope the segment read");
    let segment_rows: Vec<SegmentDocumentRow> = sqlx::query_as(
        "SELECT id, kind, meta, body, object_key, content_hash FROM document
              WHERE tenant_id = $1 AND parent_document_id = $2 AND category = 'render-segment'
              ORDER BY title",
    )
    .bind(tenant.as_uuid())
    .bind(plan_id)
    .fetch_all(&mut *tx)
    .await
    .expect("read the segment documents");
    tx.commit().await.expect("commit the segment read");
    assert_eq!(segment_rows.len(), plan.segments.len());
    for (position, (_, kind, meta, body, object_key, content_hash)) in
        segment_rows.iter().enumerate()
    {
        assert_eq!(kind, "attachment");
        assert_eq!(meta["studio"]["role"], "segment");
        assert_eq!(meta["studio"]["plan_document_id"], plan_id_text);
        assert_eq!(meta["studio"]["segment_key"], plan.segments[position].key);
        assert_eq!(meta["content_type"], "video/mp4");
        assert_eq!(meta["size_bytes"], segment_len);
        assert!(
            body.is_none(),
            "the segment document carries the artefact, not the EDL body"
        );
        assert_eq!(object_key.as_deref(), Some(segment_object_key.as_str()));
        assert_eq!(content_hash.as_deref(), Some(segment_hash.as_str()));
    }
    let segment_document_id = segment_rows[0].0;

    // The render report names the plan, the segments, the captions, the loudness and the hashes.
    let report_id = document_in_category(&fx.pg, tenant, card_id, "render-report").await;
    let report = stored_document(&fx.pg, tenant, report_id).await;
    assert_eq!(report.kind, "report");
    assert_eq!(report.meta["studio"]["role"], "render-report");
    let report_body: Value =
        serde_json::from_str(report.body.as_deref().expect("the report has a body"))
            .expect("the report body parses");
    assert_eq!(report_body["schema"], "studio.render-report/1");
    assert_eq!(report_body["plan"]["document_id"], plan_id_text);
    assert_eq!(
        report_body["plan"]["sha256"],
        payload["params"]["plan"]["sha256"]
    );
    assert_eq!(
        report_body["timeline"]["document_id"],
        timeline_id.to_string()
    );
    assert_eq!(report_body["timeline"]["version"], 2);
    assert_eq!(report_body["output"]["document_id"], export_id_text);
    assert_eq!(report_body["output"]["sha256"], output_hash);
    assert_eq!(report_body["caption_mode"], "none");
    assert_eq!(
        report_body["segments"].as_array().map(Vec::len),
        Some(plan.segments.len())
    );

    // The delivery manifest is built over the export and the segment documents.
    let manifest = stored_document(&fx.pg, tenant, manifest_id).await;
    assert_eq!(manifest.kind, "export");
    assert_eq!(manifest.category.as_deref(), Some("delivery-manifest"));
    assert_eq!(manifest.meta["studio"]["role"], "manifest");
    assert_eq!(manifest.meta["schema"], "conveyor.delivery/1");
    let manifest_body: Value =
        serde_json::from_str(manifest.body.as_deref().expect("the manifest has a body"))
            .expect("the manifest body parses");
    assert_eq!(manifest_body["schema"], "conveyor.delivery/1");
    assert!(manifest_body["source_hash"].is_string());
    let entries = manifest_body["entries"]
        .as_array()
        .unwrap_or_else(|| panic!("the manifest carries entries: {manifest_body}"));
    assert_eq!(entries.len(), 1 + plan.segments.len());
    assert_eq!(entries[0]["document_id"], export_id_text);
    assert_eq!(entries[0]["content_hash"], output_hash);
    assert_eq!(entries[1]["document_id"], segment_document_id.to_string());
    assert_eq!(entries[1]["content_hash"], segment_hash);
    assert_eq!(entries[1]["content_type"], "video/mp4");
    assert_eq!(entries[1]["size_bytes"], segment_len);

    // (6) The timeline gained `last_render` on a new revision labelled `render finalize`.
    let (timeline_version_after, timeline_meta, revisions_after) =
        timeline_state(&fx.pg, tenant, timeline_id).await;
    assert_eq!(timeline_version_after, 3);
    assert_eq!(revisions_after, revisions_before + 1);
    assert_eq!(
        timeline_meta["studio"]["last_render"]["document_id"],
        export_id_text
    );
    assert_eq!(
        timeline_meta["studio"]["last_render"]["manifest_document_id"],
        manifest_id_text
    );
    assert_eq!(
        timeline_meta["studio"]["last_render"]["plan_document_id"],
        plan_id_text
    );
    assert_eq!(
        latest_revision_label(&fx.pg, tenant, timeline_id).await,
        "render finalize"
    );

    // (5) A second finalize returns the same ids and creates no duplicate document.
    let documents_before = job_document_count(&fx.pg, tenant, card_id, job_id).await;
    let again = invoke_as(
        &fx,
        &fx.alice,
        "studio.render_finalize",
        json!({"job_id": job_id}),
    )
    .await
    .expect("a second studio.render_finalize succeeds");
    assert_eq!(again.status, 200, "{:?}", again.body);
    assert_eq!(uuid_of(&again.body, "output_document_id"), export_id);
    assert_eq!(uuid_of(&again.body, "manifest_document_id"), manifest_id);
    let documents_after = job_document_count(&fx.pg, tenant, card_id, job_id).await;
    assert_eq!(
        documents_before, documents_after,
        "a second finalize writes no document"
    );
    let (timeline_version_final, _, revisions_final) =
        timeline_state(&fx.pg, tenant, timeline_id).await;
    assert_eq!(
        timeline_version_final, 3,
        "a second finalize writes no revision"
    );
    assert_eq!(revisions_final, revisions_after);

    // (7) The next render_start offers the stored segment artefact as a cached input (§6.2): the
    // plan segment names `cached-<key>.mp4`, and the job's inputs carry the segment document the
    // finalize just wrote, so an unchanged segment is a cache hit instead of a re-render.
    let restarted = invoke_as(
        &fx,
        &fx.alice,
        "studio.render_start",
        json!({"document_id": timeline_id, "expected_version": timeline_version_final}),
    )
    .await
    .expect("a second studio.render_start succeeds");
    let second_job_id = uuid_of(&restarted.body, "job_id");
    let second_plan_id = uuid_of(&restarted.body, "plan_document_id");
    let second_plan_bytes = plan_bytes(&fx.pg, tenant, second_plan_id).await;
    let second_plan =
        Plan::parse(&second_plan_bytes).expect("the second plan parses as studio.render-plan/1");
    let cached_name = format!("cached-{}.mp4", second_plan.segments[0].key);
    assert_eq!(
        second_plan.segments[0].cached_input.as_deref(),
        Some(cached_name.as_str()),
        "the plan segment names the cached artefact for its key"
    );
    let (_, _, second_payload) = job_row(&fx.pg, tenant, second_job_id).await;
    let second_inputs = second_payload["inputs"]
        .as_array()
        .unwrap_or_else(|| panic!("the second job declares inputs: {second_payload}"));
    assert!(
        second_inputs.iter().any(|input| {
            input["name"] == cached_name.as_str()
                && input["document_id"] == segment_document_id.to_string()
        }),
        "the stored segment document is the cached input: {second_inputs:?}"
    );
    let second_outputs = second_payload["outputs"]
        .as_array()
        .unwrap_or_else(|| panic!("the second job declares outputs: {second_payload}"));
    assert_eq!(
        second_outputs
            .iter()
            .filter_map(|output| output["name"].as_str())
            .collect::<Vec<_>>(),
        vec!["render.mp4", "segment-0.mp4"]
    );
}

/// The final render carries what it can (an adjacent clip's `transition_out` as the next clip's
/// `transition_in`, and the standard cue style's text/timing) into the EDL and the cache key,
/// and typed-refuses clip effects, keyframes and non-standard cue styles at edit and render time
/// instead of silently dropping them.
#[tokio::test(flavor = "multi_thread")]
async fn unsupported_effects_keyframes_and_styles_are_refused_and_transitions_reach_the_edl() {
    let fx = fixture().await;
    let tenant = fx.alice.tenant;
    let created = invoke_as(
        &fx,
        &fx.alice,
        "studio.project_create",
        json!({"board_id": fx.board_id, "list_id": fx.list_id, "name": "Render support"}),
    )
    .await
    .expect("studio.project_create succeeds");
    let timeline_id = uuid_of(&created.body, "timeline_document_id");
    let source = invoke_as(
        &fx,
        &fx.alice,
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

    let clip = |id: &str, start: u64| {
        json!({
            "id": id,
            "media_document_id": source_id,
            "media_hash": source_hash.clone(),
            "source_in_ticks": 0,
            "source_out_ticks": 90_000,
            "start_ticks": start,
            "speed": {"num": 1, "den": 1},
            "fit": "cover",
        })
    };

    // (1) Clip effects and keyframes are refused at edit time, by field, writing no revision.
    let mut with_grade = clip("clip_1", 0);
    with_grade["effects"] = json!([{
        "kind": "grade",
        "lut": "neutral",
        "exposure": 0.1,
        "contrast": 1.0,
        "saturation": 1.0,
        "temperature": 0.0
    }]);
    let error = invoke_as(
        &fx,
        &fx.alice,
        "studio.timeline_apply",
        json!({
            "document_id": timeline_id,
            "expected_version": 1,
            "patch": [{"op": "add", "path": "/tracks/0/clips/-", "value": with_grade}],
        }),
    )
    .await
    .expect_err("effects are refused before a job exists");
    assert_eq!(error.status, 422, "{error:?}");
    assert_eq!(error.errors[0].field, "tracks[0].clips[0].effects");
    assert_eq!(error.errors[0].code, "effects_unsupported");

    let mut with_keyframes = clip("clip_1", 0);
    with_keyframes["keyframes"] =
        json!([{"property": "opacity", "at_ticks": 0, "value": 0.5, "easing": "linear"}]);
    let error = invoke_as(
        &fx,
        &fx.alice,
        "studio.timeline_apply",
        json!({
            "document_id": timeline_id,
            "expected_version": 1,
            "patch": [{"op": "add", "path": "/tracks/0/clips/-", "value": with_keyframes}],
        }),
    )
    .await
    .expect_err("keyframes are refused before a job exists");
    assert_eq!(error.status, 422, "{error:?}");
    assert_eq!(error.errors[0].field, "tracks[0].clips[0].keyframes");
    assert_eq!(error.errors[0].code, "keyframes_unsupported");

    // (2) A cue style the executor's fixed burn-in cannot apply is refused by field.
    let head = invoke_as(
        &fx,
        &fx.alice,
        "studio.timeline_get",
        json!({"document_id": timeline_id}),
    )
    .await
    .expect("studio.timeline_get succeeds");
    let caption_track_index = head.body["output"]["body"]["tracks"]
        .as_array()
        .expect("the track array")
        .iter()
        .position(|track| track["kind"] == json!("caption"))
        .expect("the standard preset's caption track");
    let custom_cue = json!({
        "id": "cue_1",
        "start_ticks": 0,
        "end_ticks": 90_000,
        "text": "Hello",
        "style": {
            "font": "Inter",
            "size_pt": 72.0,
            "color": "#FF0000",
            "background": "#00000099",
            "position": "top",
            "max_chars_per_line": 42
        }
    });
    let error = invoke_as(
        &fx,
        &fx.alice,
        "studio.timeline_apply",
        json!({
            "document_id": timeline_id,
            "expected_version": 1,
            // An empty captions array is omitted by serialization (skip_serializing_if), so the
            // first cue adds the whole captions member rather than appending to it.
            "patch": [{
                "op": "add",
                "path": format!("/tracks/{caption_track_index}/captions"),
                "value": [custom_cue],
            }],
        }),
    )
    .await
    .expect_err("a non-standard cue style is refused before a job exists");
    assert_eq!(error.status, 422, "{error:?}");
    assert_eq!(
        error.errors[0].field,
        format!("tracks[{caption_track_index}].captions[0].style")
    );
    assert_eq!(error.errors[0].code, "caption_style_unsupported");

    // (3) A valid two-clip timeline: clip 1's transition_out fade lands on clip 2's EDL as
    // transition_in, a standard-style cue is carried, and the cache key changes with the
    // transition instead of colliding with the no-transition segment.
    let mut first_clip = clip("clip_1", 0);
    first_clip["transition_out"] =
        json!({"kind": "fade", "duration_ticks": 30_000, "alignment": "center"});
    let second_clip = clip("clip_2", 90_000);
    let standard_cue = json!({
        "id": "cue_1",
        "start_ticks": 0,
        "end_ticks": 90_000,
        "text": "Hello",
        "style": {
            "font": "Inter",
            "size_pt": 48.0,
            "color": "#FFFFFF",
            "background": "#00000099",
            "position": "bottom",
            "max_chars_per_line": 42
        }
    });
    let applied = invoke_as(
        &fx,
        &fx.alice,
        "studio.timeline_apply",
        json!({
            "document_id": timeline_id,
            "expected_version": 1,
            "patch": [
                {"op": "add", "path": "/tracks/0/clips/-", "value": first_clip},
                {"op": "add", "path": "/tracks/0/clips/-", "value": second_clip},
                // The empty captions member is omitted by serialization, so the first cue
                // adds the whole array.
                {
                    "op": "add",
                    "path": format!("/tracks/{caption_track_index}/captions"),
                    "value": [standard_cue],
                }
            ],
        }),
    )
    .await
    .expect("the transitioned timeline applies");
    assert_eq!(applied.body["output"]["version"], 2);

    let started = invoke_as(
        &fx,
        &fx.alice,
        "studio.render_start",
        json!({"document_id": timeline_id, "expected_version": 2}),
    )
    .await
    .expect("studio.render_start succeeds");
    let plan_id = uuid_of(&started.body, "plan_document_id");
    let plan = Plan::parse(&plan_bytes(&fx.pg, tenant, plan_id).await)
        .expect("the plan parses as studio.render-plan/1");
    assert_eq!(plan.segments.len(), 2, "{plan:?}");
    let second_clips = plan.segments[1].edl.video_clips();
    assert_eq!(second_clips.len(), 1);
    let transition = second_clips[0]
        .transition_in
        .as_ref()
        .expect("the previous clip's transition_out reached the next clip's EDL");
    assert_eq!(transition.kind, "fade");
    assert_eq!(transition.duration_ticks, 30_000);
    assert_eq!(
        plan.segments[0].edl.captions[0].text, "Hello",
        "the standard-style cue is carried into the EDL"
    );
    let mut without_transition = plan.segments[1].edl.clone();
    for track in &mut without_transition.tracks {
        for clip in &mut track.clips {
            clip.transition_in = None;
        }
    }
    let without_key =
        Plan::segment_key(&plan.settings, &without_transition).expect("the key recomputes");
    assert_ne!(
        without_key, plan.segments[1].key,
        "the cache key includes the carried transition"
    );

    // (4) A transition_out with no adjacent next clip cannot be carried by the executor and is
    // refused at render time by field, with no plan document or job written.
    let single = invoke_as(
        &fx,
        &fx.alice,
        "studio.project_create",
        json!({"board_id": fx.board_id, "list_id": fx.list_id, "name": "Render single"}),
    )
    .await
    .expect("a second project creates");
    let single_timeline = uuid_of(&single.body, "timeline_document_id");
    let mut lone_clip = clip("clip_1", 0);
    lone_clip["transition_out"] =
        json!({"kind": "fade", "duration_ticks": 30_000, "alignment": "center"});
    let applied = invoke_as(
        &fx,
        &fx.alice,
        "studio.timeline_apply",
        json!({
            "document_id": single_timeline,
            "expected_version": 1,
            "patch": [{"op": "add", "path": "/tracks/0/clips/-", "value": lone_clip}],
        }),
    )
    .await
    .expect("the unadjacent transition_out may be stored before its neighbour is added");
    assert_eq!(applied.body["output"]["version"], 2);
    let error = invoke_as(
        &fx,
        &fx.alice,
        "studio.render_start",
        json!({"document_id": single_timeline, "expected_version": 2}),
    )
    .await
    .expect_err("a transition_out with no adjacent next clip is refused at render time");
    assert_eq!(error.status, 422, "{error:?}");
    assert_eq!(error.errors[0].field, "tracks[0].clips[0].transition_out");
    assert_eq!(error.errors[0].code, "transition_out_unsupported");
    let jobs: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM job WHERE tenant_id = $1 AND kind = 'media.render_timeline'",
    )
    .bind(tenant.as_uuid())
    .fetch_one(&fx.pg.super_pool)
    .await
    .expect("count the jobs");
    assert_eq!(
        jobs, 1,
        "only the earlier valid render enqueued a job; the refused render enqueued none"
    );
    let plan_docs: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM document
          WHERE tenant_id = $1 AND meta ->> 'action' = 'studio.render_start'
            AND meta -> 'studio' ->> 'timeline_document_id' = $2",
    )
    .bind(tenant.as_uuid())
    .bind(single_timeline.to_string())
    .fetch_one(&fx.pg.super_pool)
    .await
    .expect("count the refused render's plan documents");
    assert_eq!(plan_docs, 0, "a refused render stores no plan document");
}
