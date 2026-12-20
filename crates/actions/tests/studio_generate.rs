//! #1749 M5V `@verify=M5V.8` — generated media uses the tenant's service and sealed token
//! (`docs/plans/merqi/M5V/video-editor-design.md` §5.1–§5.3, §10, §11 W3).
//!
//! `studio.media_generate` selects `media.generate_image`, `media.generate_video` or
//! `produce.speech`; each call must reach the **tenant's registered destination** carrying the
//! **tenant's sealed credential**, the result is linked into the project's media bin, and no
//! credential appears in a response, an event or a log. A tenant that registered no destination
//! gets the typed `action-service-unconfigured` refusal before anything is sent.
//!
//! The log half is the transport's redaction rule, proved by `studio/providers.rs`'s unit test;
//! the events and the recorded responses are read back here.
//!
//! `cargo test -p conveyor-actions --test studio_generate -- --nocapture`.

#[path = "support/mod.rs"]
mod support;

use std::sync::Arc;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use axum::extract::State;
use axum::http::HeaderMap;
use axum::response::IntoResponse;
use conveyor_actions::{Authority, InvokeRequest, invoke, registry};
use conveyor_auth::Role;
use conveyor_store::{begin_scoped, secret};
use serde_json::{Value, json};
use uuid::Uuid;

/// The three credential values the test seals. They are long enough to be found in any leak.
const IMAGE_TOKEN: &str = "image-token-5f1c9a7e";
const SPEECH_TOKEN: &str = "speech-token-8b2d4c6f";
const VIDEO_TOKEN: &str = "video-token-1e3a5b7c";

/// The image host's and the video provider's artefact bytes (a PNG signature; an ISO-BMFF header).
fn tiny_png() -> Vec<u8> {
    vec![0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a]
}

fn tiny_mp4() -> Vec<u8> {
    let mut bytes = vec![0x00, 0x00, 0x00, 0x18];
    bytes.extend_from_slice(b"ftypisom");
    bytes.extend_from_slice(&[0x00, 0x00, 0x02, 0x00]);
    bytes
}

fn tiny_wav() -> Vec<u8> {
    let mut bytes = Vec::from(*b"RIFF");
    bytes.extend_from_slice(&4u32.to_le_bytes());
    bytes.extend_from_slice(b"WAVE");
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

fn tenant_header(headers: &HeaderMap) -> Option<String> {
    headers
        .get("x-tenant-id")
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned)
}

/// What the three providers' one stub recorded.
#[derive(Default)]
struct Recorder {
    image_hits: AtomicUsize,
    speech_hits: AtomicUsize,
    video_hits: AtomicUsize,
    image_auth: Mutex<Option<String>>,
    image_tenant: Mutex<Option<String>>,
    image_refusal: Mutex<Option<(u16, Value)>>,
    speech_auth: Mutex<Option<String>>,
    speech_tenant: Mutex<Option<String>>,
    video_auth: Mutex<Option<String>>,
    image_body: Mutex<Option<Value>>,
    speech_body: Mutex<Option<Value>>,
    video_body: Mutex<Option<Value>>,
}

/// The estate's three model-host routes behind one local stub.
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
            .route("/v1/videos", axum::routing::post(video))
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

    fn video_hits(&self) -> usize {
        self.recorder.video_hits.load(Ordering::SeqCst)
    }

    fn lock(cell: &Mutex<Option<String>>) -> Option<String> {
        cell.lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .clone()
    }

    fn image_auth(&self) -> Option<String> {
        Self::lock(&self.recorder.image_auth)
    }

    fn image_tenant(&self) -> Option<String> {
        Self::lock(&self.recorder.image_tenant)
    }

    fn refuse_image(&self, status: u16, body: Value) {
        *self
            .recorder
            .image_refusal
            .lock()
            .unwrap_or_else(|poison| poison.into_inner()) = Some((status, body));
    }

    fn speech_auth(&self) -> Option<String> {
        Self::lock(&self.recorder.speech_auth)
    }

    fn speech_tenant(&self) -> Option<String> {
        Self::lock(&self.recorder.speech_tenant)
    }

    fn video_auth(&self) -> Option<String> {
        Self::lock(&self.recorder.video_auth)
    }

    fn body(cell: &Mutex<Option<Value>>) -> Value {
        cell.lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .clone()
            .unwrap_or(Value::Null)
    }

    fn image_body(&self) -> Value {
        Self::body(&self.recorder.image_body)
    }

    fn speech_body(&self) -> Value {
        Self::body(&self.recorder.speech_body)
    }

    fn video_body(&self) -> Value {
        Self::body(&self.recorder.video_body)
    }
}

impl Drop for Providers {
    fn drop(&mut self) {
        self.task.abort();
    }
}

/// `POST /v1/images/generations` — the mlx_inference artefact envelope.
async fn image(
    State(recorder): State<Arc<Recorder>>,
    headers: HeaderMap,
    axum::Json(body): axum::Json<Value>,
) -> axum::response::Response {
    recorder.image_hits.fetch_add(1, Ordering::SeqCst);
    *recorder
        .image_auth
        .lock()
        .unwrap_or_else(|poison| poison.into_inner()) = bearer(&headers);
    *recorder
        .image_tenant
        .lock()
        .unwrap_or_else(|poison| poison.into_inner()) = tenant_header(&headers);
    *recorder
        .image_body
        .lock()
        .unwrap_or_else(|poison| poison.into_inner()) = Some(body);
    let refusal = Recorder::image_refusal(&recorder);
    if let Some((status, refusal)) = refusal {
        return (
            axum::http::StatusCode::from_u16(status).expect("a status"),
            axum::Json(refusal),
        )
            .into_response();
    }
    axum::Json(json!({
        "data": [{"b64_json": base64(&tiny_png())}],
        "created": 1,
        "size": "512x512",
    }))
    .into_response()
}

impl Recorder {
    fn image_refusal(recorder: &Arc<Recorder>) -> Option<(u16, Value)> {
        recorder
            .image_refusal
            .lock()
            .unwrap_or_else(|poison| poison.into_inner())
            .clone()
    }
}

/// `POST /api/tts/synthesize` — the narration envelope.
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
        .unwrap_or_else(|poison| poison.into_inner()) = tenant_header(&headers);
    *recorder
        .speech_body
        .lock()
        .unwrap_or_else(|poison| poison.into_inner()) = Some(body);
    axum::Json(json!({"audio_base64": base64(&tiny_wav()), "duration_seconds": 2.0}))
}

/// `POST /v1/videos` — the generic v1 submit answer, already succeeded so no poll is needed.
async fn video(
    State(recorder): State<Arc<Recorder>>,
    headers: HeaderMap,
    axum::Json(body): axum::Json<Value>,
) -> axum::Json<Value> {
    recorder.video_hits.fetch_add(1, Ordering::SeqCst);
    *recorder
        .video_auth
        .lock()
        .unwrap_or_else(|poison| poison.into_inner()) = bearer(&headers);
    *recorder
        .video_body
        .lock()
        .unwrap_or_else(|poison| poison.into_inner()) = Some(body);
    axum::Json(json!({
        "id": "job-1",
        "status": "succeeded",
        "content_type": "video/mp4",
        "result_base64": base64(&tiny_mp4()),
    }))
}

struct Fixture {
    pg: support::Pg,
    alice: support::Seeded,
    bob: support::Seeded,
    board_id: Uuid,
    list_id: Uuid,
    providers: Providers,
}

async fn fixture() -> Fixture {
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let bob = support::seed(&pg, "dev-b", "bob", "Bob").await;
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
        bob,
        board_id,
        list_id,
        providers: Providers::start().await,
    }
}

impl Fixture {
    /// Register the tenant's three destinations at the stub.
    ///
    /// The registry's invariant is an `https` destination (migration 0157's CHECK), and the
    /// local provider stub speaks plain HTTP on loopback. The test database is disposable and
    /// its superuser owns every row, so the CHECK is dropped here for the stub rows only; the
    /// https invariant itself is covered by `service_endpoint_registration.rs`. Nothing in the
    /// transport treats the row's scheme specially — the property under test is that the
    /// tenant's registered row (and only it) is the destination the call dials.
    async fn register_destinations(&self) {
        sqlx::query(
            "ALTER TABLE tenant_service_endpoint
             DROP CONSTRAINT IF EXISTS tenant_service_endpoint_url_shape",
        )
        .execute(&self.pg.super_pool)
        .await
        .expect("drop the https-only shape for the loopback stub rows");
        for service in ["image_gen", "tts", "video_gen"] {
            let settings = (service == "image_gen")
                .then(|| json!({"model": "moss-image-studio", "size": "768x768"}));
            sqlx::query(
                "INSERT INTO tenant_service_endpoint (tenant_id, service, destination_url, settings)
                 VALUES ($1, $2, $3, $4)
                 ON CONFLICT (tenant_id, service) DO UPDATE
                    SET destination_url = excluded.destination_url,
                        settings = COALESCE(excluded.settings, tenant_service_endpoint.settings)",
            )
            .bind(self.alice.tenant_id)
            .bind(service)
            .bind(&self.providers.base)
            .bind(settings)
            .execute(&self.pg.super_pool)
            .await
            .expect("register the tenant destination");
        }
    }

    /// Seal the tenant's three credentials.
    async fn seal_tokens(&self) {
        for (name, value) in [
            ("image_gen.token", IMAGE_TOKEN),
            ("tts.token", SPEECH_TOKEN),
            ("video_gen.token", VIDEO_TOKEN),
        ] {
            let mut tx = begin_scoped(&self.pg.runtime, self.alice.tenant)
                .await
                .expect("scope the secret write");
            secret::create_secret_tx(&mut tx, self.alice.tenant, name, value.as_bytes(), "tenant")
                .await
                .expect("seal the credential");
            tx.commit().await.expect("commit the credential");
        }
    }

    async fn project(&self) -> Uuid {
        let created = self
            .invoke(
                &self.alice,
                "studio.project_create",
                json!({"board_id": self.board_id, "list_id": self.list_id, "name": "Generation"}),
                None,
            )
            .await
            .expect("studio.project_create succeeds");
        assert_eq!(created.status, 201, "{:?}", created.body);
        created.body["output"]["card_id"]
            .as_str()
            .expect("the card id")
            .parse()
            .expect("a uuid")
    }

    async fn invoke(
        &self,
        actor: &support::Seeded,
        action: &str,
        input: Value,
        idempotency_key: Option<&str>,
    ) -> Result<conveyor_actions::InvokeOutcome, conveyor_actions::ActionError> {
        invoke(
            &self.pg.runtime,
            registry(),
            actor.tenant,
            InvokeRequest {
                credential_alias: None,
                action: action.to_owned(),
                input,
                precondition: None,
                idempotency_key: idempotency_key.map(str::to_owned),
                approval_id: None,
                actor_id: actor.user_id,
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
}

/// The media document a generation wrote, as the bin stores it.
async fn stored_media(
    pg: &support::Pg,
    tenant: conveyor_domain::TenantId,
    id: Uuid,
) -> (Value, String, Option<Uuid>) {
    let mut tx = begin_scoped(&pg.runtime, tenant)
        .await
        .expect("scope the row");
    let (meta, content_type, card_id): (Value, Option<String>, Option<Uuid>) = sqlx::query_as(
        "SELECT meta, meta->>'content_type', card_id
           FROM document WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(id)
    .fetch_one(&mut *tx)
    .await
    .expect("read the media row");
    tx.commit().await.expect("commit the row read");
    (meta, content_type.unwrap_or_default(), card_id)
}

/// Every recorded response and every emitted event, as text.
async fn recorded_text(pg: &support::Pg, tenant: conveyor_domain::TenantId) -> String {
    let mut tx = begin_scoped(&pg.runtime, tenant)
        .await
        .expect("scope the records");
    let responses: Vec<(Option<Value>,)> =
        sqlx::query_as("SELECT response FROM idempotency_key WHERE tenant_id = $1")
            .bind(tenant.as_uuid())
            .fetch_all(&mut *tx)
            .await
            .expect("read the recorded responses");
    let events: Vec<(Value,)> = sqlx::query_as("SELECT payload FROM event WHERE tenant_id = $1")
        .bind(tenant.as_uuid())
        .fetch_all(&mut *tx)
        .await
        .expect("read the events");
    tx.commit().await.expect("commit the record read");
    let mut text = String::new();
    for (response,) in responses {
        text.push_str(&response.map(|value| value.to_string()).unwrap_or_default());
    }
    for (payload,) in events {
        text.push_str(&payload.to_string());
    }
    text
}

/// `@verify=M5V.8`: narration, a still and a clip each call the tenant's registered destination
/// with the tenant's sealed credential, land in the bin, and leave the credential in no response,
/// event or recorded log line.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn narration_a_still_and_a_clip_use_the_tenants_destination_and_sealed_token() {
    // The tenant rows are the only destination: an environment fallback must not win.
    for key in [
        "CONVEYOR_EXTERNAL_IMAGE_GEN_URL",
        "CONVEYOR_EXTERNAL_TTS_URL",
        "CONVEYOR_EXTERNAL_VIDEO_GEN_URL",
        "CONVEYOR_VIDEO_POLL_BUDGET_MS",
        "CONVEYOR_VIDEO_POLL_INTERVAL_MS",
    ] {
        support::unset_env(key);
    }
    let fx = fixture().await;
    fx.register_destinations().await;
    fx.seal_tokens().await;
    let card_id = fx.project().await;

    // Narration: produce.speech through the tenant's tts row and tts.token.
    let speech = fx
        .invoke(
            &fx.alice,
            "studio.media_generate",
            json!({
                "card_id": card_id,
                "kind": "speech",
                "text": "The tide comes in at dusk.",
                "params": {"voice": "af_heart", "speed": 1.0},
            }),
            Some("generate-speech"),
        )
        .await
        .expect("studio.media_generate narrates");
    assert_eq!(speech.status, 201, "{:?}", speech.body);
    let speech_id = speech.body["output"]["document_id"]
        .as_str()
        .expect("the narration document")
        .parse::<Uuid>()
        .expect("a uuid");
    assert_eq!(fx.providers.speech_hits(), 1);
    assert_eq!(
        fx.providers.speech_auth(),
        Some(format!("Bearer {SPEECH_TOKEN}")),
        "the narration call carries the tenant's sealed tts.token"
    );
    assert_eq!(
        fx.providers.speech_tenant(),
        Some(format!("Bearer {SPEECH_TOKEN}")),
        "the licence gate reads X-Tenant-Id first"
    );
    assert_eq!(
        fx.providers.speech_body()["text"],
        json!("The tide comes in at dusk.")
    );
    let (meta, content_type, card) = stored_media(&fx.pg, fx.alice.tenant, speech_id).await;
    assert_eq!(content_type, "audio/wav");
    assert_eq!(card, Some(card_id));
    assert_eq!(meta["studio"]["role"], json!("media"));
    assert_eq!(meta["studio"]["source"], json!("tts"));

    // A still: media.generate_image through the tenant's image_gen row and image_gen.token.
    let still = fx
        .invoke(
            &fx.alice,
            "studio.media_generate",
            json!({
                "card_id": card_id,
                "kind": "image",
                "prompt": "a lighthouse at dusk",
                "params": {"size": "512x512", "seed": 7},
            }),
            Some("generate-still"),
        )
        .await
        .expect("studio.media_generate renders a still");
    assert_eq!(still.status, 201, "{:?}", still.body);
    let still_id = still.body["output"]["document_id"]
        .as_str()
        .expect("the still document")
        .parse::<Uuid>()
        .expect("a uuid");
    assert_eq!(fx.providers.image_hits(), 1);
    assert_eq!(
        fx.providers.image_auth(),
        Some(format!("Bearer {IMAGE_TOKEN}")),
        "the still call carries the tenant's sealed image_gen.token"
    );
    assert_eq!(
        fx.providers.image_tenant(),
        Some(format!("Bearer {IMAGE_TOKEN}")),
        "the image licence gate reads X-Tenant-Id: Bearer <token>"
    );
    assert_eq!(
        fx.providers.image_body()["prompt"],
        json!("a lighthouse at dusk")
    );
    assert_eq!(fx.providers.image_body()["size"], json!("512x512"));
    assert_eq!(
        fx.providers.image_body()["model"],
        json!("moss-image-studio")
    );
    let (meta, content_type, card) = stored_media(&fx.pg, fx.alice.tenant, still_id).await;
    assert_eq!(content_type, "image/png");
    assert_eq!(card, Some(card_id));
    assert_eq!(meta["studio"]["source"], json!("image_gen"));
    assert_eq!(meta["studio"]["width"], json!(512));
    assert_eq!(meta["studio"]["height"], json!(512));

    // A clip: media.generate_video through the tenant's video_gen row and video_gen.token.
    let clip = fx
        .invoke(
            &fx.alice,
            "studio.media_generate",
            json!({
                "card_id": card_id,
                "kind": "video",
                "prompt": "a wave breaking in slow motion",
                "params": {"duration_seconds": 4, "aspect_ratio": "16:9"},
            }),
            Some("generate-clip"),
        )
        .await
        .expect("studio.media_generate submits a clip");
    assert_eq!(clip.status, 201, "{:?}", clip.body);
    let clip_id = clip.body["output"]["document_id"]
        .as_str()
        .expect("the clip document")
        .parse::<Uuid>()
        .expect("a uuid");
    assert_eq!(fx.providers.video_hits(), 1);
    assert_eq!(
        fx.providers.video_auth(),
        Some(format!("Bearer {VIDEO_TOKEN}")),
        "the clip submit carries the tenant's sealed video_gen.token"
    );
    assert_eq!(
        fx.providers.video_body()["prompt"],
        json!("a wave breaking in slow motion")
    );
    let (meta, content_type, card) = stored_media(&fx.pg, fx.alice.tenant, clip_id).await;
    assert_eq!(content_type, "video/mp4");
    assert_eq!(card, Some(card_id));
    assert_eq!(meta["studio"]["source"], json!("video_gen"));
    assert_eq!(meta["studio"]["duration_ticks"], json!(360_000));

    // The three results are one bin.
    let listed = fx
        .invoke(
            &fx.alice,
            "studio.media_list",
            json!({"card_id": card_id, "limit": 50}),
            None,
        )
        .await
        .expect("studio.media_list succeeds");
    let sources: Vec<&str> = listed.body["output"]["items"]
        .as_array()
        .expect("a page")
        .iter()
        .filter_map(|item| item["source"].as_str())
        .collect();
    assert_eq!(sources.len(), 3, "{:?}", listed.body);
    for source in ["tts", "image_gen", "video_gen"] {
        assert!(
            sources.contains(&source),
            "{source} missing from {sources:?}"
        );
    }

    // No credential in any response...
    for response in [&speech.body, &still.body, &clip.body, &listed.body] {
        let text = response.to_string();
        for token in [IMAGE_TOKEN, SPEECH_TOKEN, VIDEO_TOKEN] {
            assert!(
                !text.contains(token),
                "a credential reached a response: {text}"
            );
        }
    }
    // ...or in any event or recorded response.
    let recorded = recorded_text(&fx.pg, fx.alice.tenant).await;
    for token in [IMAGE_TOKEN, SPEECH_TOKEN, VIDEO_TOKEN] {
        assert!(
            !recorded.contains(token),
            "a credential reached an event or a recorded response"
        );
    }
}

/// @verify=IMGBYO.P2.1 — the studio still carries the sealed bearer, registered settings and the
/// image-host licence refusal mapping (app `conveyor`).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_still_uses_the_tenant_row_token_settings_and_licence_refusal_mapping() {
    for key in [
        "CONVEYOR_EXTERNAL_IMAGE_GEN_URL",
        "CONVEYOR_EXTERNAL_TTS_URL",
        "CONVEYOR_EXTERNAL_VIDEO_GEN_URL",
    ] {
        support::unset_env(key);
    }
    let fx = fixture().await;
    fx.register_destinations().await;
    fx.seal_tokens().await;
    let card_id = fx.project().await;

    let still = fx
        .invoke(
            &fx.alice,
            "studio.media_generate",
            json!({
                "card_id": card_id,
                "kind": "image",
                "prompt": "a lighthouse at dawn",
            }),
            Some("generate-still-settings"),
        )
        .await
        .expect("studio.media_generate renders a still");
    assert_eq!(still.status, 201, "{:?}", still.body);
    assert_eq!(fx.providers.image_hits(), 1);
    assert_eq!(
        fx.providers.image_auth(),
        Some(format!("Bearer {IMAGE_TOKEN}")),
        "the still carries the tenant's sealed image_gen.token"
    );
    assert_eq!(
        fx.providers.image_tenant(),
        Some(format!("Bearer {IMAGE_TOKEN}")),
        "the licence gate reads X-Tenant-Id as the bearer"
    );
    assert_eq!(
        fx.providers.image_body()["model"],
        json!("moss-image-studio"),
        "the registered model reaches the image request"
    );
    assert_eq!(
        fx.providers.image_body()["size"],
        json!("768x768"),
        "the registered size is the default canvas"
    );
    let still_id = still.body["output"]["document_id"]
        .as_str()
        .expect("the still document")
        .parse::<Uuid>()
        .expect("a uuid");
    let (meta, _, _) = stored_media(&fx.pg, fx.alice.tenant, still_id).await;
    assert_eq!(meta["studio"]["width"], json!(768));
    assert_eq!(meta["studio"]["height"], json!(768));

    fx.providers.refuse_image(
        402,
        json!({
            "detail": "license_none: the token is not licensed for app conveyor",
            "error": {"code": "license_none"}
        }),
    );
    let refused = fx
        .invoke(
            &fx.alice,
            "studio.media_generate",
            json!({
                "card_id": card_id,
                "kind": "image",
                "prompt": "a lighthouse at dawn",
            }),
            Some("generate-still-refused"),
        )
        .await
        .expect_err("an image licence refusal must not be an ok call");
    assert_eq!(fx.providers.image_hits(), 2);
    assert_eq!(refused.status, 403, "{}", refused.detail);
    assert_eq!(refused.code, "action-licence-refused");
    assert!(
        refused.detail.contains("image_gen.token"),
        "the refusal names the credential: {}",
        refused.detail
    );
    assert!(
        refused.detail.contains("needs licence app `conveyor`"),
        "the refusal names the app: {}",
        refused.detail
    );
    assert!(
        refused.detail.contains("license_none"),
        "the marker is preserved: {}",
        refused.detail
    );
}

/// A tenant with no registered destination is the typed refusal, and nothing is sent.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_missing_destination_is_a_typed_refusal_for_every_kind() {
    for key in [
        "CONVEYOR_EXTERNAL_IMAGE_GEN_URL",
        "CONVEYOR_EXTERNAL_TTS_URL",
        "CONVEYOR_EXTERNAL_VIDEO_GEN_URL",
    ] {
        support::unset_env(key);
    }
    let fx = fixture().await;
    // Bob has his own project but registered no destination and sealed no credential.
    let project: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name) VALUES ($1, 'M5V', 'M5V') RETURNING id",
    )
    .bind(fx.bob.tenant_id)
    .fetch_one(&fx.pg.super_pool)
    .await
    .expect("bob's project");
    let board: Uuid = sqlx::query_scalar(
        "INSERT INTO board (tenant_id, project_id, name, position)
         VALUES ($1, $2, 'Board', 0) RETURNING id",
    )
    .bind(fx.bob.tenant_id)
    .bind(project)
    .fetch_one(&fx.pg.super_pool)
    .await
    .expect("bob's board");
    let lane: Uuid = sqlx::query_scalar(
        "INSERT INTO list (tenant_id, board_id, name, position, kind)
         VALUES ($1, $2, 'Active', 0, 'active') RETURNING id",
    )
    .bind(fx.bob.tenant_id)
    .bind(board)
    .fetch_one(&fx.pg.super_pool)
    .await
    .expect("bob's lane");
    let created = fx
        .invoke(
            &fx.bob,
            "studio.project_create",
            json!({"board_id": board, "list_id": lane, "name": "Unconfigured"}),
            None,
        )
        .await
        .expect("studio.project_create succeeds");
    let card_id = created.body["output"]["card_id"]
        .as_str()
        .expect("the card id")
        .parse::<Uuid>()
        .expect("a uuid");

    for (kind, body) in [
        ("image", json!({"prompt": "a fox"})),
        ("video", json!({"prompt": "a wave"})),
        ("speech", json!({"text": "hello"})),
    ] {
        let mut input = json!({"card_id": card_id, "kind": kind});
        for (key, value) in body.as_object().expect("an object") {
            input[key.as_str()] = value.clone();
        }
        let refused = fx
            .invoke(&fx.bob, "studio.media_generate", input, None)
            .await
            .expect_err("no destination is configured");
        assert_eq!(refused.status, 503, "{kind}: {refused:?}");
        assert_eq!(refused.code, "action-service-unconfigured", "{kind}");
    }
    assert_eq!(
        fx.providers.image_hits() + fx.providers.speech_hits() + fx.providers.video_hits(),
        0,
        "a refused call reached no provider"
    );
}
