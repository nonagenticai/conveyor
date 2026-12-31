//! M5V (RQ-08) — a studio generation is a model call: it is ledgered and budgeted like any other.
//!
//! `studio.media_generate` buys narration, a still or a clip from the tenant's own model host.
//! `studio_generate.rs` proves where that call goes and what it stores; these tests prove that
//! every purchase leaves one `inference_call` row, whatever becomes of the call afterwards, and
//! that a run can buy only what its budget can count.

use crate::support;

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use axum::extract::State;
use conveyor_actions::{
    ActionError, Authority, InvokeOutcome, InvokeRequest, UsageContext, invoke, registry,
};
use conveyor_auth::Role;
use conveyor_domain::inference::CallerKind;
use conveyor_store::begin_scoped;
use serde_json::{Value, json};
use uuid::Uuid;

const NARRATION: &str = "The tide comes in at dusk.";

fn base64(bytes: &[u8]) -> String {
    use base64::Engine as _;
    base64::engine::general_purpose::STANDARD.encode(bytes)
}

/// The prompts that make the image host misbehave.
const HOST_REFUSES: &str = "the host refuses";
const NO_ARTEFACT: &str = "the host answers without an image";
const NOT_AN_IMAGE: &str = "the host answers with other bytes";
const NEVER_ANSWERS: &str = "the host never answers";
/// The prompts the host renders as an async job; every other prompt takes the direct route.
const POLL_BREAKS: &str = "the host accepts the job and its status route breaks";
const JOB_FAILS: &str = "the host accepts the job and reports that it failed";

async fn submit_job(
    State(hits): State<Arc<AtomicUsize>>,
    axum::Json(body): axum::Json<Value>,
) -> axum::response::Response {
    use axum::response::IntoResponse as _;
    let id = match body["input"]["prompt"].as_str().unwrap_or_default() {
        POLL_BREAKS => "poll-breaks",
        JOB_FAILS => "job-fails",
        _ => return axum::http::StatusCode::NOT_FOUND.into_response(),
    };
    hits.fetch_add(1, Ordering::SeqCst);
    let job = json!({"id": id, "kind": "image", "status": "queued"});
    (axum::http::StatusCode::ACCEPTED, axum::Json(job)).into_response()
}

async fn job_status(
    axum::extract::Path(id): axum::extract::Path<String>,
) -> axum::response::Response {
    use axum::response::IntoResponse as _;
    if id == "job-fails" {
        let job = json!({"id": id, "kind": "image", "status": "failed", "error": "out of memory"});
        return axum::Json(job).into_response();
    }
    axum::http::StatusCode::BAD_GATEWAY.into_response()
}

async fn image(
    State(hits): State<Arc<AtomicUsize>>,
    axum::Json(body): axum::Json<Value>,
) -> axum::response::Response {
    use axum::response::IntoResponse as _;
    hits.fetch_add(1, Ordering::SeqCst);
    let bytes: &[u8] = match body["prompt"].as_str().unwrap_or_default() {
        HOST_REFUSES => return axum::http::StatusCode::SERVICE_UNAVAILABLE.into_response(),
        NO_ARTEFACT => return axum::Json(json!({"created": 1})).into_response(),
        NEVER_ANSWERS => std::future::pending().await,
        NOT_AN_IMAGE => b"these bytes are not a PNG",
        _ => b"\x89PNG\r\n\x1a\n",
    };
    axum::Json(json!({"data": [{"b64_json": base64(bytes)}], "created": 1})).into_response()
}

async fn speech(State(hits): State<Arc<AtomicUsize>>) -> axum::Json<Value> {
    hits.fetch_add(1, Ordering::SeqCst);
    let wav = base64(b"RIFF\x04\x00\x00\x00WAVE");
    axum::Json(json!({"audio_base64": wav, "duration_seconds": 2.0}))
}

async fn video(State(hits): State<Arc<AtomicUsize>>) -> axum::Json<Value> {
    hits.fetch_add(1, Ordering::SeqCst);
    let mp4 = base64(b"\x00\x00\x00\x18ftypisom\x00\x00\x02\x00");
    axum::Json(json!({
        "id": "job-1", "status": "succeeded", "content_type": "video/mp4", "result_base64": mp4,
    }))
}

struct Studio {
    pg: support::Pg,
    user: support::Seeded,
    card_id: Uuid,
    /// Every generation request that reached a model host.
    hits: Arc<AtomicUsize>,
}

impl Studio {
    async fn new() -> Studio {
        for key in [
            "CONVEYOR_EXTERNAL_IMAGE_GEN_URL",
            "CONVEYOR_EXTERNAL_TTS_URL",
            "CONVEYOR_EXTERNAL_VIDEO_GEN_URL",
        ] {
            support::unset_env(key);
        }
        let pg = support::Pg::fresh().await;
        let user = support::seed(&pg, "dev-a", "alice", "Alice").await;

        let hits = Arc::new(AtomicUsize::new(0));
        let app = axum::Router::new()
            .route("/v1/images/generations", axum::routing::post(image))
            .route("/api/tts/synthesize", axum::routing::post(speech))
            .route("/v1/videos", axum::routing::post(video))
            .route("/v1/jobs", axum::routing::post(submit_job))
            .route("/v1/jobs/{id}", axum::routing::get(job_status))
            .with_state(hits.clone());
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind the model host stub");
        let base = format!("http://{}", listener.local_addr().expect("stub address"));
        tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        for service in ["image_gen", "tts", "video_gen"] {
            let settings = (service == "image_gen")
                .then(|| json!({"model": "moss-image-studio", "size": "512x512"}));
            support::register_service_endpoint(&pg, user.tenant, service, &base, settings).await;
            let secret = format!("{service}.token");
            support::seal_tenant_secret(&pg, user.tenant, &secret, "studio-ledger-token").await;
        }

        let project_id: Uuid = sqlx::query_scalar(
            "INSERT INTO project (tenant_id, key, name) VALUES ($1, 'STUDIO', 'Studio')
             RETURNING id",
        )
        .bind(user.tenant_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("insert the project");
        let board_id: Uuid = sqlx::query_scalar(
            "INSERT INTO board (tenant_id, project_id, name, position)
             VALUES ($1, $2, 'Board', 0) RETURNING id",
        )
        .bind(user.tenant_id)
        .bind(project_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("insert the board");
        let list_id: Uuid = sqlx::query_scalar(
            "INSERT INTO list (tenant_id, board_id, name, position, kind)
             VALUES ($1, $2, 'Active', 0, 'active') RETURNING id",
        )
        .bind(user.tenant_id)
        .bind(board_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("insert the lane");

        let mut studio = Studio {
            pg,
            user,
            card_id: Uuid::nil(),
            hits,
        };
        let created = studio
            .call(
                "studio.project_create",
                json!({"board_id": board_id, "list_id": list_id, "name": "Ledger"}),
                None,
            )
            .await
            .expect("studio.project_create succeeds");
        studio.card_id = created.body["output"]["card_id"]
            .as_str()
            .expect("the card id")
            .parse()
            .expect("a uuid");
        studio
    }

    /// A run with a declared budget, and optionally one earlier model call priced at 0.14 USD.
    async fn run(&self, budget_usd: f64, already_spent: bool) -> Uuid {
        let mut tx = begin_scoped(&self.pg.owner, self.user.tenant)
            .await
            .expect("scope the run");
        // A project holds one live run, so each run gets a project of its own.
        let project_id: Uuid = sqlx::query_scalar(
            "INSERT INTO project (tenant_id, key, name)
             SELECT $1, 'RUN' || count(*), 'Run' FROM project WHERE tenant_id = $1
             RETURNING id",
        )
        .bind(self.user.tenant_id)
        .fetch_one(&mut *tx)
        .await
        .expect("insert the run's project");
        let run_id: Uuid = sqlx::query_scalar(
            "INSERT INTO run (tenant_id, project_id, status, inputs)
             VALUES ($1, $2, 'running', $3) RETURNING id",
        )
        .bind(self.user.tenant_id)
        .bind(project_id)
        .bind(json!({"limits": {"cost_budget_usd": budget_usd}}))
        .fetch_one(&mut *tx)
        .await
        .expect("insert the run");
        if already_spent {
            sqlx::query(
                "INSERT INTO inference_call
                     (tenant_id, caller_kind, run_id, model, served_model, prompt_tokens,
                      completion_tokens, total_tokens, cache_status, outcome)
                 VALUES ($1, 'process_step', $2, 'local-llm', 'local-llm', 1000000, 0, 1000000,
                         'unknown', 'ok')",
            )
            .bind(self.user.tenant_id)
            .bind(run_id)
            .execute(&mut *tx)
            .await
            .expect("insert the earlier model call");
        }
        tx.commit().await.expect("commit the run");
        run_id
    }

    async fn call(
        &self,
        action: &str,
        input: Value,
        run_id: Option<Uuid>,
    ) -> Result<InvokeOutcome, ActionError> {
        self.call_with_key(action, input, run_id, None).await
    }

    async fn call_with_key(
        &self,
        action: &str,
        input: Value,
        run_id: Option<Uuid>,
        idempotency_key: Option<&str>,
    ) -> Result<InvokeOutcome, ActionError> {
        let request = InvokeRequest {
            credential_alias: None,
            action: action.to_owned(),
            input,
            precondition: None,
            idempotency_key: idempotency_key.map(str::to_owned),
            approval_id: None,
            actor_id: self.user.user_id,
            actor_kind: "user".to_owned(),
            role: Role::Admin,
            policy: Default::default(),
            authority: Authority::Role,
            request_id: Some(format!("rid-{action}")),
            trace_id: Some(format!("trace-{action}")),
            depth: 0,
            app_key: "conveyor-test".to_owned(),
            usage: run_id.map(|run_id| UsageContext {
                caller_kind: CallerKind::ProcessStep,
                run_id: Some(run_id),
                run_step_id: None,
                conversation_turn_id: None,
                eval_run_id: None,
                prompt_ref: None,
                prompt_version: None,
                prompt_sha256: None,
                correlation_id: None,
                benchmark_case_id: None,
                call_role: Some("attempt".to_owned()),
            }),
        };
        invoke(&self.pg.runtime, registry(), self.user.tenant, request).await
    }

    async fn generate(&self, kind: &str, run_id: Uuid) -> Result<InvokeOutcome, ActionError> {
        self.call("studio.media_generate", self.input(kind), Some(run_id))
            .await
    }

    fn input(&self, kind: &str) -> Value {
        match kind {
            "speech" => json!({
                "card_id": self.card_id, "kind": kind, "text": NARRATION,
                "params": {"voice": "af_heart", "speed": 1.0},
            }),
            "image" => self.still("a lighthouse at dusk"),
            _ => json!({
                "card_id": self.card_id, "kind": kind, "prompt": "a wave breaking",
                "params": {"duration_seconds": 4, "aspect_ratio": "16:9"},
            }),
        }
    }

    fn still(&self, prompt: &str) -> Value {
        json!({
            "card_id": self.card_id, "kind": "image", "prompt": prompt,
            "params": {"size": "512x512", "seed": 7},
        })
    }

    /// Give clips a rate; the platform catalogue ships none for them.
    async fn price_clips(&self) {
        sqlx::query(
            "INSERT INTO commercial_price
                 (model, equivalent, input_usd_per_1m, output_usd_per_1m, unit, unit_usd, source)
             VALUES ('video_gen', 'test', 0, 0, 'second', 0.010000, 'test fixture')",
        )
        .execute(&self.pg.super_pool)
        .await
        .expect("price the clips");
    }

    /// Every ledger row of the run (or of no run), oldest first.
    async fn ledger(&self, run_id: Option<Uuid>) -> Vec<Entry> {
        sqlx::query_as(
            "SELECT model, usage_unit, usage_units::float8, outcome, status_code
               FROM inference_call
              WHERE tenant_id = $1 AND run_id IS NOT DISTINCT FROM $2
              ORDER BY created_at, id",
        )
        .bind(self.user.tenant_id)
        .bind(run_id)
        .fetch_all(&self.pg.super_pool)
        .await
        .expect("read the ledger")
    }

    /// The run's ledger once its first row arrives, for a row written after the call returned.
    async fn settled_ledger(&self, run_id: Uuid) -> Vec<Entry> {
        for _ in 0..300 {
            let ledger = self.ledger(Some(run_id)).await;
            if !ledger.is_empty() {
                return ledger;
            }
            tokio::time::sleep(std::time::Duration::from_millis(50)).await;
        }
        Vec::new()
    }

    fn hits(&self) -> usize {
        self.hits.load(Ordering::SeqCst)
    }
}

/// A ledger row: surface, commercial unit, measured units, outcome, the host's error status.
type Entry = (String, Option<String>, Option<f64>, String, Option<i32>);

/// The row of a purchase of `units`; `None` is a purchase nobody could measure.
fn bought(surface: &str, unit: &str, units: Option<f64>, outcome: &str) -> Entry {
    let unit = Some(unit.to_owned());
    (surface.to_owned(), unit, units, outcome.to_owned(), None)
}

/// The tenant's media purchases as the ledger holds them: surface, commercial unit and measured
/// units, oldest first.
pub(crate) async fn media_purchases(
    pg: &support::Pg,
    tenant_id: Uuid,
) -> Vec<(String, String, Option<f64>)> {
    sqlx::query_as(
        "SELECT model, usage_unit, usage_units::float8 FROM inference_call
          WHERE tenant_id = $1 AND usage_unit IS NOT NULL ORDER BY created_at, id",
    )
    .bind(tenant_id)
    .fetch_all(&pg.super_pool)
    .await
    .expect("read the media purchases")
}

/// Narration, a still and a clip made in one run leave three rows, each with its own surface and
/// commercial unit; the control run, which generated nothing, has none. A generation outside any
/// run is ledgered too.
// @verify=M5V-RQ08.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn each_studio_generation_writes_one_ledger_row_for_its_run() {
    let studio = Studio::new().await;
    studio.price_clips().await;
    let run_id = studio.run(1.0, false).await;
    let idle_run = studio.run(1.0, false).await;

    for kind in ["speech", "image", "video"] {
        let made = studio
            .generate(kind, run_id)
            .await
            .unwrap_or_else(|error| panic!("the {kind} generation: {error:?}"));
        assert_eq!(made.status, 201, "{kind}: {}", made.body);
    }
    assert_eq!(
        studio.hits(),
        3,
        "each generation reached its host exactly once"
    );
    let characters = NARRATION.chars().count() as f64;
    assert_eq!(
        studio.ledger(Some(run_id)).await,
        [
            bought("tts", "character", Some(characters), "ok"),
            bought("image_gen", "image", Some(1.0), "ok"),
            bought("video_gen", "second", Some(4.0), "ok"),
        ],
        "one ledger row for each paid generation"
    );
    assert!(studio.ledger(Some(idle_run)).await.is_empty());

    studio
        .call("studio.media_generate", studio.input("image"), None)
        .await
        .expect("a person generates a still outside any run");
    assert_eq!(
        studio.ledger(None).await,
        [bought("image_gen", "image", Some(1.0), "ok")]
    );
}

/// The same request is made in two runs. The run inside its budget reaches the host; the run that
/// has spent its budget is refused before the host and stores nothing.
// @verify=M5V-RQ08.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_over_budget_run_cannot_buy_a_studio_generation() {
    let studio = Studio::new().await;
    studio.price_clips().await;
    let within = studio.run(1.0, true).await;
    let over = studio.run(0.01, true).await;

    for kind in ["speech", "image", "video"] {
        let before = studio.hits();
        let made = studio
            .generate(kind, within)
            .await
            .unwrap_or_else(|error| panic!("the {kind} generation in budget: {error:?}"));
        assert_eq!(made.status, 201, "{kind}: {}", made.body);
        assert_eq!(studio.hits(), before + 1, "{kind}: the host was called");

        let refused = studio.generate(kind, over).await;
        let error = refused.expect_err("the run is over its spend budget");
        assert_eq!(error.status, 429, "{kind}: {error:?}");
        assert_eq!(error.code, "tool_budget_exceeded", "{kind}: {error:?}");
        assert_eq!(studio.hits(), before + 1, "{kind}: refused before the host");
    }
    assert_eq!(
        studio.ledger(Some(over)).await.len(),
        1,
        "only the earlier call; a refused generation is not charged"
    );
}

/// Generations that start together are each counted: the ledger holds one row per host call, and
/// once their sum reaches the budget the next one is refused.
// @verify=M5V-RQ08.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn parallel_generations_are_all_counted_against_the_budget() {
    let studio = Studio::new().await;
    // Two stills at 0.04 USD reach this budget.
    let run_id = studio.run(0.08, false).await;
    let (first, second) = tokio::join!(
        studio.generate("image", run_id),
        studio.generate("image", run_id)
    );
    first.expect("the first still");
    second.expect("the second still");
    assert_eq!(studio.ledger(Some(run_id)).await.len(), 2);

    let error = studio
        .generate("image", run_id)
        .await
        .expect_err("the budget is spent");
    assert_eq!(error.code, "tool_budget_exceeded", "{error:?}");
    assert_eq!(studio.hits(), 2, "refused before the host");
}

/// A run cannot buy what its budget cannot count: a surface without a price, or a clip whose
/// length nobody states. Outside a run the same purchase goes through and is ledgered as
/// unpriced.
// @verify=M5V-RQ08.4
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_run_cannot_buy_a_generation_of_unknown_price() {
    let studio = Studio::new().await;
    let run_id = studio.run(1.0, false).await;
    let refused = |result: Result<InvokeOutcome, ActionError>| {
        let error = result.expect_err("the price is unknown");
        assert_eq!(error.status, 422, "{error:?}");
        assert_eq!(error.code, "price_unknown", "{error:?}");
    };
    refused(studio.generate("video", run_id).await);

    studio.price_clips().await;
    for params in [json!({}), json!({"duration_seconds": 0})] {
        let unmeasured = json!({
            "card_id": studio.card_id, "kind": "video", "prompt": "a wave breaking",
            "params": params,
        });
        refused(
            studio
                .call("studio.media_generate", unmeasured, Some(run_id))
                .await,
        );
    }
    assert_eq!(studio.hits(), 0, "refused before the host");
    assert!(studio.ledger(Some(run_id)).await.is_empty());

    let unmeasured = json!({
        "card_id": studio.card_id, "kind": "video", "prompt": "a wave breaking",
    });
    studio
        .call("studio.media_generate", unmeasured, None)
        .await
        .expect("a person generates a clip of the host's default length");
    assert_eq!(
        studio.ledger(None).await,
        [bought("video_gen", "second", None, "ok")],
        "the unit count stays unknown, never zero"
    );
}

/// The host's answer decides what is charged. An answer it delivered is charged even when the
/// studio cannot use it and the action rolls back; an answer it refused is recorded and is not.
// @verify=M5V-RQ08.5
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_failed_generation_keeps_the_record_of_its_purchase() {
    let studio = Studio::new().await;
    for (prompt, expected) in [
        (
            HOST_REFUSES,
            (
                "image_gen".to_owned(),
                None,
                None,
                "error".to_owned(),
                Some(503),
            ),
        ),
        (
            NO_ARTEFACT,
            bought("image_gen", "image", Some(1.0), "error"),
        ),
        (NOT_AN_IMAGE, bought("image_gen", "image", Some(1.0), "ok")),
        (
            POLL_BREAKS,
            bought("image_gen", "image", Some(1.0), "error"),
        ),
        (
            JOB_FAILS,
            (
                "image_gen".to_owned(),
                None,
                None,
                "error".to_owned(),
                Some(502),
            ),
        ),
    ] {
        let run_id = studio.run(1.0, false).await;
        studio
            .call("studio.media_generate", studio.still(prompt), Some(run_id))
            .await
            .expect_err(prompt);
        assert_eq!(studio.ledger(Some(run_id)).await, [expected], "{prompt}");
    }
}

/// With every connection taken, the row waits for one instead of being lost: the call fails and
/// rolls back, and its purchase is still ledgered once.
// @verify=M5V-RQ08.8
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_purchase_is_ledgered_when_no_connection_was_free() {
    let mut studio = Studio::new().await;
    let run_id = studio.run(1.0, false).await;
    // One connection, which the action itself holds while it works.
    studio.pg.runtime = sqlx::postgres::PgPoolOptions::new()
        .max_connections(1)
        .acquire_timeout(std::time::Duration::from_secs(1))
        .connect(&studio.pg.runtime_url)
        .await
        .expect("connect a pool of one");
    studio
        .call(
            "studio.media_generate",
            studio.still(NOT_AN_IMAGE),
            Some(run_id),
        )
        .await
        .expect_err("the bytes are not an image");
    assert_eq!(studio.hits(), 1);
    assert_eq!(
        studio.settled_ledger(run_id).await,
        [bought("image_gen", "image", Some(1.0), "ok")]
    );
}

/// A caller that goes away while the host works has still bought the generation.
// @verify=M5V-RQ08.6
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_abandoned_generation_is_charged() {
    let studio = Studio::new().await;
    let run_id = studio.run(1.0, false).await;
    {
        let call = studio.call(
            "studio.media_generate",
            studio.still(NEVER_ANSWERS),
            Some(run_id),
        );
        tokio::pin!(call);
        while studio.hits() == 0 {
            tokio::select! {
                ended = &mut call => panic!("the host never answers: {ended:?}"),
                () = tokio::time::sleep(std::time::Duration::from_millis(20)) => {}
            }
        }
    }
    let ledger = studio.settled_ledger(run_id).await;
    assert_eq!(ledger, [bought("image_gen", "image", Some(1.0), "timeout")]);
}

/// A replayed request returns the first answer and buys nothing; a new request is a new purchase.
// @verify=M5V-RQ08.7
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_replay_is_not_charged_twice() {
    let studio = Studio::new().await;
    let run_id = studio.run(1.0, false).await;
    for (key, rows) in [("still-1", 1), ("still-1", 1), ("still-2", 2)] {
        studio
            .call_with_key(
                "studio.media_generate",
                studio.input("image"),
                Some(run_id),
                Some(key),
            )
            .await
            .expect("the still");
        assert_eq!(studio.ledger(Some(run_id)).await.len(), rows, "{key}");
        assert_eq!(studio.hits(), rows, "{key}");
    }
}
