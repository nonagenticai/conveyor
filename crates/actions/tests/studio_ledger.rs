//! M5V (RQ-08) — a studio generation is a model call: it is ledgered and budgeted like any other.
//!
//! `studio.media_generate` buys narration, a still or a clip from the tenant's own model host.
//! `studio_generate.rs` proves where that call goes and what it stores; these tests prove that a
//! generation made inside a run leaves one `inference_call` row, and that a run over its budget
//! cannot buy one.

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

async fn image(State(hits): State<Arc<AtomicUsize>>) -> axum::Json<Value> {
    hits.fetch_add(1, Ordering::SeqCst);
    axum::Json(json!({"data": [{"b64_json": base64(b"\x89PNG\r\n\x1a\n")}], "created": 1}))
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
        let request = InvokeRequest {
            credential_alias: None,
            action: action.to_owned(),
            input,
            precondition: None,
            idempotency_key: None,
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
        let input = match kind {
            "speech" => json!({
                "card_id": self.card_id, "kind": kind, "text": NARRATION,
                "params": {"voice": "af_heart", "speed": 1.0},
            }),
            "image" => json!({
                "card_id": self.card_id, "kind": kind, "prompt": "a lighthouse at dusk",
                "params": {"size": "512x512", "seed": 7},
            }),
            _ => json!({
                "card_id": self.card_id, "kind": kind, "prompt": "a wave breaking",
                "params": {"duration_seconds": 4, "aspect_ratio": "16:9"},
            }),
        };
        self.call("studio.media_generate", input, Some(run_id))
            .await
    }

    /// The run's ledger rows: surface, unit and measured units, oldest first.
    async fn ledger(&self, run_id: Uuid) -> Vec<(String, Option<String>, Option<f64>)> {
        sqlx::query_as(
            "SELECT model, usage_unit, usage_units::float8 FROM inference_call
              WHERE tenant_id = $1 AND run_id = $2 AND outcome = 'ok'
              ORDER BY created_at, id",
        )
        .bind(self.user.tenant_id)
        .bind(run_id)
        .fetch_all(&self.pg.super_pool)
        .await
        .expect("read the run's ledger")
    }

    fn hits(&self) -> usize {
        self.hits.load(Ordering::SeqCst)
    }
}

/// Narration, a still and a clip made in one run leave three rows, each with its own surface and
/// commercial unit; the control run, which generated nothing, has none.
// @verify=M5V-RQ08.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn each_studio_generation_writes_one_ledger_row_for_its_run() {
    let studio = Studio::new().await;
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

    let unit = |surface: &str, unit: &str, units: f64| {
        (surface.to_owned(), Some(unit.to_owned()), Some(units))
    };
    assert_eq!(
        studio.ledger(run_id).await,
        [
            unit("tts", "character", NARRATION.chars().count() as f64),
            unit("image_gen", "image", 1.0),
            unit("video_gen", "second", 4.0),
        ],
        "one ledger row for each paid generation"
    );
    assert!(studio.ledger(idle_run).await.is_empty());
}

/// The same request is made in two runs. The run inside its budget reaches the host; the run that
/// has spent its budget is refused before the host and stores nothing.
// @verify=M5V-RQ08.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_over_budget_run_cannot_buy_a_studio_generation() {
    let studio = Studio::new().await;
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
        studio.ledger(over).await.len(),
        1,
        "only the earlier call; a refused generation is not charged"
    );
}
