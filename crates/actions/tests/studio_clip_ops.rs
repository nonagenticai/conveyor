//! #2418 — the three per-clip operations: `@verify=STU.P1.1`–`STU.P3.2`
//! (`docs/plans/merqi/M5V/video-editor-design.md` §4.3, §5.2, §5.4, §6.5;
//! `docs/plans/merqi/M2/orchestration-design.md` §2).
//!
//! A defective shot is fixed in the timeline, not by re-running the whole production:
//!
//! * `studio.clip_regenerate` re-runs the generation for exactly one clip and lands the
//!   replacement as one revisioned edit, leaving every other clip untouched (P1);
//! * `studio.clip_renarrate` re-synthesises one narration clip through `produce.speech`, carrying
//!   the clip's exact text, voice and speed, and rebinds only that clip (P2);
//! * `studio.clip_voiceover` binds an imported, probed voice-over to one narration clip, carrying
//!   the probe's `audio_seconds` on the revision's operation record (P3).
//!
//! The generation stub is the tenant's registered destination, so the tests exercise the real
//! transports; the probe half records the result document on the `media.probe_video` job row the
//! runner writes, which is what `studio.clip_voiceover` reads.
//!
//! `cargo test -p conveyor-actions --test studio_clip_ops -- --nocapture`.

use crate::support;

use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use axum::extract::State;
use axum::http::HeaderMap;
use conveyor_actions::{ActionError, Authority, InvokeOutcome, InvokeRequest, invoke, registry};
use conveyor_auth::Role;
use conveyor_store::begin_scoped;
use conveyor_store::document::NewDocument;
use serde_json::{Value, json};
use uuid::Uuid;

/// The tenant credentials the stub records but never needs to validate.
const IMAGE_TOKEN: &str = "image-token-4c1f9a7e";
const SPEECH_TOKEN: &str = "speech-token-9b2d4c6f";

/// A PNG with a per-call tail byte, so two generations never hash equally.
fn tiny_png(call: usize) -> Vec<u8> {
    let mut bytes = vec![0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];
    bytes.extend_from_slice(&(call as u32).to_le_bytes());
    bytes
}

/// A 16-byte ISO-BMFF header; the `ftyp` box is what a `video/mp4` is verified by.
fn tiny_mp4() -> Vec<u8> {
    let mut bytes = vec![0x00, 0x00, 0x00, 0x18];
    bytes.extend_from_slice(b"ftypisom");
    bytes.extend_from_slice(&[0x00, 0x00, 0x02, 0x00]);
    bytes
}

/// A canonical 16-bit mono 8 kHz PCM WAV lasting exactly `seconds`.
fn wav(seconds: u32) -> Vec<u8> {
    let sample_rate: u32 = 8_000;
    let byte_rate: u32 = sample_rate * 2; // 16-bit mono
    let data_len: u32 = byte_rate * seconds;
    let mut bytes = Vec::with_capacity(44 + data_len as usize);
    bytes.extend_from_slice(b"RIFF");
    bytes.extend_from_slice(&(36 + data_len).to_le_bytes());
    bytes.extend_from_slice(b"WAVE");
    bytes.extend_from_slice(b"fmt ");
    bytes.extend_from_slice(&16u32.to_le_bytes());
    bytes.extend_from_slice(&1u16.to_le_bytes()); // PCM
    bytes.extend_from_slice(&1u16.to_le_bytes()); // mono
    bytes.extend_from_slice(&sample_rate.to_le_bytes());
    bytes.extend_from_slice(&byte_rate.to_le_bytes());
    bytes.extend_from_slice(&2u16.to_le_bytes()); // block align
    bytes.extend_from_slice(&16u16.to_le_bytes()); // bits per sample
    bytes.extend_from_slice(b"data");
    bytes.extend_from_slice(&data_len.to_le_bytes());
    bytes.resize(44 + data_len as usize, 0);
    bytes
}

fn base64(bytes: &[u8]) -> String {
    use base64::Engine as _;
    base64::engine::general_purpose::STANDARD.encode(bytes)
}

fn bearer(headers: &HeaderMap) -> Option<String> {
    headers
        .get(axum::http::header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned)
}

/// What the two provider routes recorded.
#[derive(Default)]
struct Recorder {
    image_hits: AtomicUsize,
    speech_hits: AtomicUsize,
    image_bodies: Mutex<Vec<Value>>,
    speech_bodies: Mutex<Vec<Value>>,
    speech_auth: Mutex<Option<String>>,
    speech_tenant: Mutex<Option<String>>,
}

/// The tenant's image and narration hosts behind one local stub.
struct Providers {
    base: String,
    recorder: Arc<Recorder>,
    task: tokio::task::JoinHandle<()>,
}

impl Providers {
    async fn start() -> Providers {
        let recorder = Arc::new(Recorder::default());
        let app = axum::Router::new()
            .route("/v1/images/generations", axum::routing::post(image))
            .route("/api/tts/synthesize", axum::routing::post(speech))
            .with_state(recorder.clone());
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind the providers stub");
        let addr = listener.local_addr().expect("providers stub address");
        let task = tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        Providers {
            base: format!("http://{addr}"),
            recorder,
            task,
        }
    }

    fn image_hits(&self) -> usize {
        self.recorder.image_hits.load(Ordering::SeqCst)
    }

    fn speech_hits(&self) -> usize {
        self.recorder.speech_hits.load(Ordering::SeqCst)
    }

    fn image_body(&self, nth: usize) -> Value {
        self.recorder
            .image_bodies
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .get(nth.saturating_sub(1))
            .cloned()
            .unwrap_or(Value::Null)
    }

    fn speech_body(&self, nth: usize) -> Value {
        self.recorder
            .speech_bodies
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .get(nth.saturating_sub(1))
            .cloned()
            .unwrap_or(Value::Null)
    }

    fn speech_auth(&self) -> Option<String> {
        self.recorder
            .speech_auth
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .clone()
    }

    fn speech_tenant(&self) -> Option<String> {
        self.recorder
            .speech_tenant
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .clone()
    }
}

impl Drop for Providers {
    fn drop(&mut self) {
        self.task.abort();
    }
}

/// `POST /v1/images/generations` — the mlx_inference artefact envelope, different bytes per call.
async fn image(
    State(recorder): State<Arc<Recorder>>,
    axum::Json(body): axum::Json<Value>,
) -> axum::Json<Value> {
    let call = recorder.image_hits.fetch_add(1, Ordering::SeqCst) + 1;
    recorder
        .image_bodies
        .lock()
        .unwrap_or_else(|poison| poison.into_inner())
        .push(body);
    axum::Json(json!({
        "data": [{"b64_json": base64(&tiny_png(call))}],
        "created": call,
        "size": "512x512",
    }))
}

/// `POST /api/tts/synthesize` — the narration envelope with a real two-second WAV.
async fn speech(
    State(recorder): State<Arc<Recorder>>,
    headers: HeaderMap,
    axum::Json(body): axum::Json<Value>,
) -> axum::Json<Value> {
    recorder.speech_hits.fetch_add(1, Ordering::SeqCst);
    *recorder
        .speech_auth
        .lock()
        .unwrap_or_else(|poison| poison.into_inner()) = bearer(&headers);
    *recorder
        .speech_tenant
        .lock()
        .unwrap_or_else(|poison| poison.into_inner()) = headers
        .get("x-tenant-id")
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned);
    recorder
        .speech_bodies
        .lock()
        .unwrap_or_else(|poison| poison.into_inner())
        .push(body);
    axum::Json(json!({"audio_base64": base64(&wav(2)), "duration_seconds": 2.0}))
}

struct Fixture {
    pg: support::Pg,
    alice: support::Seeded,
    board_id: Uuid,
    list_id: Uuid,
    providers: Providers,
}

async fn fixture() -> Fixture {
    // The tenant rows are the only destination; an environment fallback must not win.
    for key in [
        "CONVEYOR_EXTERNAL_IMAGE_GEN_URL",
        "CONVEYOR_EXTERNAL_TTS_URL",
        "CONVEYOR_EXTERNAL_VIDEO_GEN_URL",
        "CONVEYOR_VIDEO_POLL_BUDGET_MS",
        "CONVEYOR_VIDEO_POLL_INTERVAL_MS",
    ] {
        support::unset_env(key);
    }
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let project: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name) VALUES ($1, 'M5V', 'M5V') RETURNING id",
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
        providers: Providers::start().await,
    }
}

impl Fixture {
    /// Register the tenant's image and narration destinations at the stub.
    async fn register_destinations(&self) {
        sqlx::query(
            "ALTER TABLE tenant_service_endpoint
             DROP CONSTRAINT IF EXISTS tenant_service_endpoint_url_shape",
        )
        .execute(&self.pg.super_pool)
        .await
        .expect("drop the https-only shape for the loopback stub rows");
        for service in ["image_gen", "tts"] {
            sqlx::query(
                "INSERT INTO tenant_service_endpoint (tenant_id, service, destination_url)
                 VALUES ($1, $2, $3)
                 ON CONFLICT (tenant_id, service) DO UPDATE
                    SET destination_url = excluded.destination_url",
            )
            .bind(self.alice.tenant_id)
            .bind(service)
            .bind(&self.providers.base)
            .execute(&self.pg.super_pool)
            .await
            .expect("register the tenant destination");
        }
    }

    /// Seal the tenant's credentials.
    async fn seal_tokens(&self) {
        for (name, value) in [
            ("image_gen.token", IMAGE_TOKEN),
            ("tts.token", SPEECH_TOKEN),
        ] {
            let mut tx = begin_scoped(&self.pg.runtime, self.alice.tenant)
                .await
                .expect("scope the secret write");
            conveyor_store::secret::create_secret_tx(
                &mut tx,
                self.alice.tenant,
                name,
                value.as_bytes(),
                "tenant",
            )
            .await
            .expect("seal the credential");
            tx.commit().await.expect("commit the credential");
        }
    }

    async fn invoke(&self, action: &str, input: Value) -> Result<InvokeOutcome, ActionError> {
        invoke(
            &self.pg.runtime,
            registry(),
            self.alice.tenant,
            InvokeRequest {
                credential_alias: None,
                action: action.to_owned(),
                input,
                precondition: None,
                idempotency_key: None,
                approval_id: None,
                actor_id: self.alice.user_id,
                actor_kind: "user".to_owned(),
                role: Role::Admin,
                policy: Default::default(),
                authority: Authority::Role,
                request_id: Some(format!("rid-{action}")),
                trace_id: Some(format!("trace-{action}")),
                depth: 0,
                app_key: "conveyor-test".to_owned(),
                usage: None,
            },
        )
        .await
    }

    /// A project with its revision-1 timeline.
    async fn project(&self) -> (Uuid, Uuid) {
        let created = self
            .invoke(
                "studio.project_create",
                json!({
                    "board_id": self.board_id,
                    "list_id": self.list_id,
                    "name": "Per-clip operations",
                }),
            )
            .await
            .expect("studio.project_create succeeds");
        assert_eq!(created.status, 201, "{:?}", created.body);
        let card_id = uuid_of(&created.body, "card_id");
        let timeline_id = uuid_of(&created.body, "timeline_document_id");
        (card_id, timeline_id)
    }
}

fn uuid_of(body: &Value, field: &str) -> Uuid {
    body["output"][field]
        .as_str()
        .unwrap_or_else(|| panic!("{field} is not a string in {body}"))
        .parse()
        .expect("a uuid")
}

/// A committed active media document with the given content hash.
async fn media(fx: &Fixture, hash: &str, title: &str) -> Uuid {
    let mut tx = begin_scoped(&fx.pg.owner, fx.alice.tenant)
        .await
        .expect("scope the media insert");
    let record = conveyor_store::document::create_document_tx(
        &mut tx,
        fx.alice.tenant,
        &NewDocument {
            id: Uuid::now_v7(),
            project_id: None,
            card_id: None,
            parent_document_id: None,
            kind: "document".to_owned(),
            title: title.to_owned(),
            status: "active".to_owned(),
            object_key: None,
            content_hash: Some(hash.to_owned()),
            body: None,
            external_ref: None,
            meta: json!({"studio": {"role": "media"}}),
            publishable: false,
            category: None,
            unit: None,
            created_by: Some(fx.alice.user_id),
            updated_by: Some(fx.alice.user_id),
        },
    )
    .await
    .expect("create the media document");
    tx.commit().await.expect("commit the media document");
    record.id
}

/// A valid `studio.timeline/1` clip referencing a media document.
fn clip(
    id: &str,
    media_document_id: Uuid,
    media_hash: &str,
    start: u64,
    source_in: u64,
    source_out: u64,
) -> Value {
    json!({
        "id": id,
        "media_document_id": media_document_id,
        "media_hash": media_hash,
        "source_in_ticks": source_in,
        "source_out_ticks": source_out,
        "start_ticks": start,
        "speed": {"num": 1, "den": 1},
        "fit": "cover",
        "volume": 1.0,
    })
}

async fn add_clip(
    fx: &Fixture,
    document_id: Uuid,
    expected_version: u64,
    track: usize,
    value: Value,
) -> InvokeOutcome {
    let outcome = fx
        .invoke(
            "studio.timeline_apply",
            json!({
                "document_id": document_id,
                "expected_version": expected_version,
                "patch": [{"op": "add", "path": format!("/tracks/{track}/clips/-"), "value": value}],
            }),
        )
        .await
        .expect("studio.timeline_apply succeeds");
    assert_eq!(outcome.status, 200, "{:?}", outcome.body);
    outcome
}

async fn timeline(fx: &Fixture, document_id: Uuid) -> Value {
    fx.invoke("studio.timeline_get", json!({"document_id": document_id}))
        .await
        .expect("studio.timeline_get succeeds")
        .body["output"]
        .clone()
}

async fn document_hash(fx: &Fixture, document_id: Uuid) -> String {
    let mut tx = begin_scoped(&fx.pg.owner, fx.alice.tenant)
        .await
        .expect("scope the document read");
    let hash: Option<String> =
        sqlx::query_scalar("SELECT content_hash FROM document WHERE tenant_id = $1 AND id = $2")
            .bind(fx.alice.tenant_id)
            .bind(document_id)
            .fetch_one(&mut *tx)
            .await
            .expect("read the document hash");
    tx.commit().await.expect("commit the document read");
    hash.expect("the document carries a content hash")
}

/// The revision rows for one document, ascending by seq.
async fn revisions(fx: &Fixture, document_id: Uuid) -> Vec<i32> {
    let mut tx = begin_scoped(&fx.pg.owner, fx.alice.tenant)
        .await
        .expect("scope the revision read");
    let rows: Vec<(i32,)> = sqlx::query_as(
        "SELECT seq FROM revision
          WHERE tenant_id = $1 AND entity_type = 'document' AND entity_id = $2
          ORDER BY seq",
    )
    .bind(fx.alice.tenant_id)
    .bind(document_id)
    .fetch_all(&mut *tx)
    .await
    .expect("read the revisions");
    tx.commit().await.expect("commit the revision read");
    rows.into_iter().map(|(seq,)| seq).collect()
}

/// One revision's stored post-image, including `meta.studio.last_operation`.
async fn revision_content(fx: &Fixture, document_id: Uuid, seq: i32) -> Value {
    let mut tx = begin_scoped(&fx.pg.owner, fx.alice.tenant)
        .await
        .expect("scope the revision read");
    let content: Value = sqlx::query_scalar(
        "SELECT content FROM revision
          WHERE tenant_id = $1 AND entity_type = 'document' AND entity_id = $2 AND seq = $3",
    )
    .bind(fx.alice.tenant_id)
    .bind(document_id)
    .bind(seq)
    .fetch_one(&mut *tx)
    .await
    .expect("read the revision content");
    tx.commit().await.expect("commit the revision read");
    content
}

/// Record the probe document the runner writes on a succeeded `media.probe_video` job.
async fn succeed_probe(fx: &Fixture, job_id: Uuid, result: Value) {
    sqlx::query(
        "UPDATE job
            SET status = 'succeeded',
                payload = payload || jsonb_build_object('result', $2::jsonb),
                updated_at = now()
          WHERE tenant_id = $1 AND id = $3",
    )
    .bind(fx.alice.tenant_id)
    .bind(result)
    .bind(job_id)
    .execute(&fx.pg.super_pool)
    .await
    .expect("record the probe result on the job row");
}

/// A clip's media binding, as the timeline reads it.
fn binding(timeline: &Value, track: usize, index: usize) -> (String, String, u64, u64) {
    let clip = &timeline["body"]["tracks"][track]["clips"][index];
    (
        clip["media_document_id"]
            .as_str()
            .expect("the clip names a media document")
            .to_owned(),
        clip["media_hash"]
            .as_str()
            .expect("the clip pins a media hash")
            .to_owned(),
        clip["source_in_ticks"]
            .as_u64()
            .expect("the clip has a source in"),
        clip["source_out_ticks"]
            .as_u64()
            .expect("the clip has a source out"),
    )
}

// ── P1 — regenerate one clip ─────────────────────────────────────────────────────────────

/// `@verify=STU.P1.1` — the named clip is regenerated and the rest of the timeline is untouched.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn regenerate_replaces_only_the_named_clip() {
    let fx = fixture().await;
    fx.register_destinations().await;
    fx.seal_tokens().await;
    let (card_id, timeline_id) = fx.project().await;

    // The clip's media is a real generation through the tenant's registered image host.
    let still = fx
        .invoke(
            "studio.media_generate",
            json!({"card_id": card_id, "kind": "image", "prompt": "first light"}),
        )
        .await
        .expect("studio.media_generate renders the still");
    assert_eq!(still.status, 201, "{:?}", still.body);
    let still_id = uuid_of(&still.body, "document_id");
    let still_hash = document_hash(&fx, still_id).await;
    assert_eq!(fx.providers.image_hits(), 1);

    // A second, imported asset so "every other clip" has something to compare.
    let plain_hash = "b".repeat(64);
    let plain_id = media(&fx, &plain_hash, "B-roll").await;

    add_clip(
        &fx,
        timeline_id,
        1,
        0,
        clip("clip_a", still_id, &still_hash, 0, 0, 1_500_000),
    )
    .await;
    add_clip(
        &fx,
        timeline_id,
        2,
        0,
        clip("clip_b", plain_id, &plain_hash, 1_500_000, 0, 900_000),
    )
    .await;
    let before = timeline(&fx, timeline_id).await;
    assert_eq!(before["version"], 3, "{before:?}");
    let other_before = before["body"]["tracks"][0]["clips"][1].clone();
    let duration_before = before["body"]["duration_ticks"].clone();

    let regenerated = fx
        .invoke(
            "studio.clip_regenerate",
            json!({
                "document_id": timeline_id,
                "expected_version": 3,
                "clip_id": "clip_a",
                "prompt": "second light",
            }),
        )
        .await
        .expect("studio.clip_regenerate succeeds");
    assert_eq!(regenerated.status, 200, "{:?}", regenerated.body);
    let output = &regenerated.body["output"];
    assert_eq!(output["version"], 4);
    assert_eq!(output["revision_seq"], 4);
    assert_eq!(output["clip_id"], "clip_a");
    assert_eq!(fx.providers.image_hits(), 2, "exactly one more generation");
    assert_eq!(
        crate::studio_ledger::media_purchases(&fx.pg, fx.alice.tenant_id).await,
        vec![("image_gen".to_owned(), "image".to_owned(), Some(1.0)); 2],
        "the first generation and the regeneration are both ledgered"
    );
    assert_eq!(
        fx.providers.image_body(2)["prompt"],
        json!("second light"),
        "the generation carried this clip's source parameters"
    );
    let replacement: Uuid = output["media_document_id"]
        .as_str()
        .expect("the replacement document")
        .parse()
        .expect("a uuid");
    assert_ne!(replacement, still_id, "a new document replaces the old one");
    let replacement_hash = document_hash(&fx, replacement).await;
    assert_eq!(output["media_hash"], json!(replacement_hash));
    assert!(
        output["provider_job_id"].is_null(),
        "an image generation has no provider job id"
    );

    // Only the addressed clip moved; every other clip and the timeline's duration are equal.
    let after = timeline(&fx, timeline_id).await;
    assert_eq!(after["version"], 4);
    assert_eq!(after["body"]["tracks"][0]["clips"][1], other_before);
    assert_eq!(after["body"]["duration_ticks"], duration_before);
    assert_eq!(after["body"]["tracks"].as_array().map(Vec::len), Some(5));
    let (document_id, hash, _, _) = binding(&after, 0, 0);
    assert_eq!(document_id, replacement.to_string());
    assert_eq!(hash, replacement_hash);

    // One revision, carrying the operation and its clip id.
    assert_eq!(revisions(&fx, timeline_id).await, vec![1, 2, 3, 4]);
    let record = revision_content(&fx, timeline_id, 4).await;
    assert_eq!(
        record["meta"]["studio"]["last_operation"]["kind"],
        "clip_regenerate"
    );
    assert_eq!(
        record["meta"]["studio"]["last_operation"]["clip_id"],
        "clip_a"
    );
}

/// `@verify=STU.P1.2` — an unknown clip or a stale version writes nothing.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn regenerate_with_an_unknown_clip_or_stale_version_writes_nothing() {
    let fx = fixture().await;
    fx.register_destinations().await;
    fx.seal_tokens().await;
    let (card_id, timeline_id) = fx.project().await;

    let still = fx
        .invoke(
            "studio.media_generate",
            json!({"card_id": card_id, "kind": "image", "prompt": "first light"}),
        )
        .await
        .expect("studio.media_generate renders the still");
    let still_id = uuid_of(&still.body, "document_id");
    let still_hash = document_hash(&fx, still_id).await;
    add_clip(
        &fx,
        timeline_id,
        1,
        0,
        clip("clip_a", still_id, &still_hash, 0, 0, 1_500_000),
    )
    .await;

    let hits_before = fx.providers.image_hits();
    let revisions_before = revisions(&fx, timeline_id).await;

    let unknown = fx
        .invoke(
            "studio.clip_regenerate",
            json!({
                "document_id": timeline_id,
                "expected_version": 2,
                "clip_id": "clip_nope",
                "prompt": "anything",
            }),
        )
        .await
        .expect_err("an unknown clip is refused");
    assert_eq!(unknown.status, 422, "{unknown:?}");
    assert_eq!(unknown.code, "timeline_invalid", "{unknown:?}");
    assert_eq!(
        fx.providers.image_hits(),
        hits_before,
        "no generation is issued"
    );

    let stale = fx
        .invoke(
            "studio.clip_regenerate",
            json!({
                "document_id": timeline_id,
                "expected_version": 1,
                "clip_id": "clip_a",
                "prompt": "anything",
            }),
        )
        .await
        .expect_err("a stale version is refused");
    assert_eq!(stale.status, 409, "{stale:?}");
    assert_eq!(stale.code, "version_mismatch", "{stale:?}");
    assert_eq!(
        fx.providers.image_hits(),
        hits_before,
        "no generation is issued"
    );
    assert_eq!(
        revisions(&fx, timeline_id).await,
        revisions_before,
        "no revision is written"
    );
    assert_eq!(timeline(&fx, timeline_id).await["version"], 2);
}

// ── P2 — re-narrate one clip ─────────────────────────────────────────────────────────────

/// `@verify=STU.P2.1` — one shot's narration is re-synthesised and rebound.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn renarrate_rebinds_only_the_named_clip_with_probed_seconds() {
    let fx = fixture().await;
    fx.register_destinations().await;
    fx.seal_tokens().await;
    let (_card_id, timeline_id) = fx.project().await;

    let old_hash = "c".repeat(64);
    let old_audio = media(&fx, &old_hash, "Old narration").await;
    add_clip(
        &fx,
        timeline_id,
        1,
        2,
        clip("clip_voice", old_audio, &old_hash, 0, 0, 30_000),
    )
    .await;
    let picture_hash = "d".repeat(64);
    let picture = media(&fx, &picture_hash, "A-roll").await;
    add_clip(
        &fx,
        timeline_id,
        2,
        0,
        clip("clip_picture", picture, &picture_hash, 0, 0, 45_000),
    )
    .await;
    let before = timeline(&fx, timeline_id).await;
    let other_before = before["body"]["tracks"][0]["clips"][0].clone();

    let renarrated = fx
        .invoke(
            "studio.clip_renarrate",
            json!({
                "document_id": timeline_id,
                "expected_version": 3,
                "clip_id": "clip_voice",
                "text": "The tide comes in at dusk.",
                "voice": "af_heart",
                "speed": 1.25,
            }),
        )
        .await
        .expect("studio.clip_renarrate succeeds");
    assert_eq!(renarrated.status, 200, "{:?}", renarrated.body);
    let output = &renarrated.body["output"];
    assert_eq!(output["version"], 4);
    assert_eq!(output["audio_seconds"], json!(2.0));
    assert_eq!(fx.providers.speech_hits(), 1, "one synthesis request");
    assert_eq!(
        crate::studio_ledger::media_purchases(&fx.pg, fx.alice.tenant_id).await,
        [("tts".to_owned(), "character".to_owned(), Some(26.0))],
        "the narration is ledgered by its characters"
    );
    assert_eq!(
        fx.providers.speech_body(1),
        json!({
            "text": "The tide comes in at dusk.",
            "voice": "af_heart",
            "speed": 1.25,
        }),
        "the synthesis carried the clip's exact text, voice and speed"
    );
    assert_eq!(
        fx.providers.speech_auth(),
        Some(format!("Bearer {SPEECH_TOKEN}")),
        "the tenant's sealed tts.token is the bearer"
    );
    assert_eq!(
        fx.providers.speech_tenant(),
        Some(format!("Bearer {SPEECH_TOKEN}")),
        "the licence gate reads X-Tenant-Id"
    );

    let new_audio: Uuid = output["media_document_id"]
        .as_str()
        .expect("the new narration document")
        .parse()
        .expect("a uuid");
    assert_ne!(new_audio, old_audio);
    let new_hash = document_hash(&fx, new_audio).await;
    assert_eq!(output["media_hash"], json!(new_hash));

    let after = timeline(&fx, timeline_id).await;
    assert_eq!(after["body"]["tracks"][0]["clips"][0], other_before);
    let (document_id, hash, source_in, source_out) = binding(&after, 2, 0);
    assert_eq!(document_id, new_audio.to_string());
    assert_eq!(hash, new_hash);
    assert_eq!(
        source_in, 0,
        "the narration starts at the head of the new audio"
    );
    assert_eq!(source_out, 180_000, "two seconds at 90 kHz");
    // The new audio is now the longest content; the duration is derived and frame-rounded.
    assert_eq!(after["body"]["duration_ticks"], 180_180);

    assert_eq!(revisions(&fx, timeline_id).await, vec![1, 2, 3, 4]);
    let record = revision_content(&fx, timeline_id, 4).await;
    assert_eq!(
        record["meta"]["studio"]["last_operation"]["kind"],
        "clip_renarrate"
    );
    assert_eq!(
        record["meta"]["studio"]["last_operation"]["clip_id"],
        "clip_voice"
    );
    assert_eq!(
        record["meta"]["studio"]["last_operation"]["audio_seconds"],
        json!(2.0)
    );
}

/// `@verify=STU.P2.2` — a clip with no narration is refused before synthesis.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn renarrate_without_narration_text_is_refused() {
    let fx = fixture().await;
    fx.register_destinations().await;
    fx.seal_tokens().await;
    let (_card_id, timeline_id) = fx.project().await;

    let old_hash = "e".repeat(64);
    let old_audio = media(&fx, &old_hash, "Old narration").await;
    add_clip(
        &fx,
        timeline_id,
        1,
        2,
        clip("clip_voice", old_audio, &old_hash, 0, 0, 30_000),
    )
    .await;
    let revisions_before = revisions(&fx, timeline_id).await;

    let refused = fx
        .invoke(
            "studio.clip_renarrate",
            json!({
                "document_id": timeline_id,
                "expected_version": 2,
                "clip_id": "clip_voice",
            }),
        )
        .await
        .expect_err("a clip with no narration text is refused");
    assert_eq!(refused.status, 422, "{refused:?}");
    assert_eq!(refused.code, "action-invalid-input", "{refused:?}");
    assert!(
        refused.errors.iter().any(|error| {
            error.field == "text" && error.code == "required" && error.detail.contains("narration")
        }),
        "the refusal names the missing narration: {:?}",
        refused.errors
    );
    assert_eq!(fx.providers.speech_hits(), 0, "no synthesis is issued");
    assert_eq!(
        revisions(&fx, timeline_id).await,
        revisions_before,
        "no revision is written"
    );
}

// ── P3 — uploaded voice-over ─────────────────────────────────────────────────────────────

/// `@verify=STU.P3.1` — the probed duration is carried with the new narration binding.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn voiceover_attach_records_probed_audio_seconds() {
    let fx = fixture().await;
    fx.register_destinations().await;
    fx.seal_tokens().await;
    let (card_id, timeline_id) = fx.project().await;

    let old_hash = "f".repeat(64);
    let old_audio = media(&fx, &old_hash, "Old narration").await;
    add_clip(
        &fx,
        timeline_id,
        1,
        2,
        clip("clip_voice", old_audio, &old_hash, 0, 0, 30_000),
    )
    .await;
    let picture_hash = "1".repeat(64);
    let picture = media(&fx, &picture_hash, "A-roll").await;
    add_clip(
        &fx,
        timeline_id,
        2,
        0,
        clip("clip_picture", picture, &picture_hash, 0, 0, 45_000),
    )
    .await;
    let before = timeline(&fx, timeline_id).await;
    let other_before = before["body"]["tracks"][0]["clips"][0].clone();

    // The voice-over is an uploaded WAV imported through studio.media_import; its probe job is
    // the one the runner measures.
    let wav_bytes = wav(2);
    let source = fx
        .invoke(
            "documents.create",
            json!({
                "title": "Voice-over",
                "content_type": "audio/wav",
                "content_base64": base64(&wav_bytes),
            }),
        )
        .await
        .expect("documents.create stores the upload");
    assert_eq!(source.status, 201, "{:?}", source.body);
    let source_id = uuid_of(&source.body, "id");
    let imported = fx
        .invoke(
            "studio.media_import",
            json!({
                "card_id": card_id,
                "source": {"document_id": source_id},
                "title": "Voice-over",
                "role": "media",
            }),
        )
        .await
        .expect("studio.media_import accepts the upload");
    assert_eq!(imported.status, 201, "{:?}", imported.body);
    let audio_id = uuid_of(&imported.body, "document_id");
    let probe_job: Uuid = imported.body["output"]["probe"]["job_id"]
        .as_str()
        .expect("the import names its probe job")
        .parse()
        .expect("a uuid");
    assert_eq!(
        imported.body["output"]["probe"]["kind"],
        "media.probe_video"
    );
    assert_eq!(
        document_hash(&fx, audio_id).await,
        source.body["output"]["content_hash"]
            .as_str()
            .expect("the upload was hashed")
    );
    succeed_probe(
        &fx,
        probe_job,
        json!({
            "duration_seconds": 2.0,
            "size_bytes": wav_bytes.len(),
            "format_name": "wav",
            "streams": [{
                "index": 0,
                "codec_type": "audio",
                "codec_name": "pcm_s16le",
                "sample_rate": "8000",
                "channels": 1,
            }],
        }),
    )
    .await;
    let audio_hash = document_hash(&fx, audio_id).await;

    let attached = fx
        .invoke(
            "studio.clip_voiceover",
            json!({
                "document_id": timeline_id,
                "expected_version": 3,
                "clip_id": "clip_voice",
                "audio_document_id": audio_id,
            }),
        )
        .await
        .expect("studio.clip_voiceover succeeds");
    assert_eq!(attached.status, 200, "{:?}", attached.body);
    let output = &attached.body["output"];
    assert_eq!(output["version"], 4);
    assert_eq!(output["audio_seconds"], json!(2.0));
    assert_eq!(output["media_document_id"], json!(audio_id.to_string()));
    assert_eq!(output["media_hash"], json!(audio_hash));

    let after = timeline(&fx, timeline_id).await;
    assert_eq!(after["body"]["tracks"][0]["clips"][0], other_before);
    let (document_id, hash, source_in, source_out) = binding(&after, 2, 0);
    assert_eq!(document_id, audio_id.to_string());
    assert_eq!(hash, audio_hash);
    assert_eq!(source_in, 0);
    assert_eq!(source_out, 180_000);
    // The timeline validates and its duration reconciles with the probed audio.
    assert_eq!(after["body"]["duration_ticks"], 180_180);

    assert_eq!(revisions(&fx, timeline_id).await, vec![1, 2, 3, 4]);
    let record = revision_content(&fx, timeline_id, 4).await;
    assert_eq!(
        record["meta"]["studio"]["last_operation"]["kind"],
        "clip_voiceover"
    );
    assert_eq!(
        record["meta"]["studio"]["last_operation"]["clip_id"],
        "clip_voice"
    );
    assert_eq!(
        record["meta"]["studio"]["last_operation"]["audio_seconds"],
        json!(2.0),
        "the revision carries the probe's audio_seconds"
    );
}

/// `@verify=STU.P3.2` — a source with no audio stream is refused before any write.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn voiceover_of_a_non_audio_source_is_refused() {
    let fx = fixture().await;
    fx.register_destinations().await;
    fx.seal_tokens().await;
    let (card_id, timeline_id) = fx.project().await;

    let old_hash = "2".repeat(64);
    let old_audio = media(&fx, &old_hash, "Old narration").await;
    add_clip(
        &fx,
        timeline_id,
        1,
        2,
        clip("clip_voice", old_audio, &old_hash, 0, 0, 30_000),
    )
    .await;
    let revisions_before = revisions(&fx, timeline_id).await;

    let source = fx
        .invoke(
            "documents.create",
            json!({
                "title": "A clip",
                "content_type": "video/mp4",
                "content_base64": base64(&tiny_mp4()),
            }),
        )
        .await
        .expect("documents.create stores the clip");
    let source_id = uuid_of(&source.body, "id");
    let imported = fx
        .invoke(
            "studio.media_import",
            json!({
                "card_id": card_id,
                "source": {"document_id": source_id},
                "title": "A clip",
                "role": "media",
            }),
        )
        .await
        .expect("studio.media_import accepts the clip");
    let video_id = uuid_of(&imported.body, "document_id");
    let probe_job: Uuid = imported.body["output"]["probe"]["job_id"]
        .as_str()
        .expect("the import names its probe job")
        .parse()
        .expect("a uuid");
    succeed_probe(
        &fx,
        probe_job,
        json!({
            "duration_seconds": 1.0,
            "streams": [{"index": 0, "codec_type": "video", "codec_name": "h264"}],
        }),
    )
    .await;

    let refused = fx
        .invoke(
            "studio.clip_voiceover",
            json!({
                "document_id": timeline_id,
                "expected_version": 2,
                "clip_id": "clip_voice",
                "audio_document_id": video_id,
            }),
        )
        .await
        .expect_err("a source with no audio stream is refused");
    assert_eq!(refused.status, 422, "{refused:?}");
    assert_eq!(refused.code, "not_audio", "{refused:?}");
    assert!(
        refused.detail.contains("no audio stream"),
        "the refusal names the missing audio: {refused:?}"
    );
    assert_eq!(
        revisions(&fx, timeline_id).await,
        revisions_before,
        "no revision is written"
    );
    assert_eq!(timeline(&fx, timeline_id).await["version"], 2);
}
