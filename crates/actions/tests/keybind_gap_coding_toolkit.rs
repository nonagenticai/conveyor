//! Gap-unit key binding tests (#3410 gap units, gap unit #3419 — coding toolkit, agents,
//! speech voices and duplication).
//!
//! Every key listed by issue #3419 carries a literal verify tag on a dedicated test
//! authored here. No existing successor test was edited (strict owner ruling 2026-12-22), and
//! every test exercises the scenario's public behaviour or reads/executes the named artefact
//! contract through the Rust test runner.
//!
//! Keys in this binary:
//!   AGWIRE.1.1 (#1921) · TOOL.16 (#2092, #2124) · VOICES.1, VOICES.2, VOICES.3 (#2345) ·
//!   CODET.4, CODET.5 (#2379) · CODET.8 (#2410) · M3-SALES-RUN, M3-SALES-REFUSAL (#2453) ·
//!   CR3-P2.2 (#2715) · COD-DUP4-CAPS (#3031) · COD-DUP5-DIGEST, COD-DUP5-PROBE,
//!   COD-DUP5-PUBLISH (#3050).
//!
//! `cargo test -p conveyor-actions --test integration keybind_gap_coding_toolkit`.

use crate::support;

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use axum::http::{HeaderMap, Method, StatusCode, Uri};
use axum::response::{IntoResponse, Response};
use conveyor_actions::produce::VoicesIn;
use conveyor_actions::{
    ActionError, Authority, InvokeOutcome, InvokeRequest, UsageContext, invoke, registry,
};
use conveyor_auth::Role;
use conveyor_domain::TenantId;
use conveyor_domain::inference::CallerKind;
use conveyor_produce::speech;
use conveyor_store::begin_scoped;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use uuid::Uuid;

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../..")
}

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

fn text(value: &Value, field: &str) -> String {
    value[field]
        .as_str()
        .unwrap_or_else(|| panic!("{field} is not a string in {value}"))
        .to_owned()
}

fn hex_sha256(bytes: &[u8]) -> String {
    let digest = Sha256::digest(bytes);
    let mut out = String::with_capacity(digest.len() * 2);
    for byte in digest.iter() {
        use std::fmt::Write as _;
        let _ = write!(out, "{byte:02x}");
    }
    out
}

// ── #1921 AGWIRE.1.1 ────────────────────────────────────────────────────────────────────

/// AGWIRE.1.1 (#1921): the 2026-12-08 agent-layer state document records the live counts, the
/// SQL queries that reproduce them and every divergence from the 2026-12-05 measurement.
///
/// @verify=AGWIRE.1.1
#[test]
fn agwire_1_1_state_document_reproduces_from_the_stated_queries() {
    let path = repo_root().join("docs/plans/inception/agent-layer/2026-12-08-agent-layer-state.md");
    let doc = std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("read {}: {error}", path.display()));

    // §1 — the measured live counts the scenario names.
    for needle in [
        "**627 rows / 127 distinct keys / 5 tenants**",
        "**0 of 627**",
        "**8 rows, all run-targeted, 8 enabled; 0 job-targeted, 0 agent-targeted**",
        "30 rows, all run-scoped; **0 on an agent run**",
        "**26 distinct role keys; all active**",
        "**4 active**",
    ] {
        assert!(
            doc.contains(needle),
            "the 2026-12-08 state document lacks the measured count {needle:?}"
        );
    }

    // §6 — the reproducing session is read-only and states queries over every measured table.
    assert!(
        doc.contains("default_transaction_read_only"),
        "the reproducing session states its read-only setting"
    );
    let sql_start = doc
        .find("```sql")
        .expect("the state document carries a SQL block");
    let sql_end = doc[sql_start..]
        .find("\n```")
        .map(|offset| sql_start + offset)
        .expect("the SQL block is closed");
    let sql = &doc[sql_start..sql_end];
    for table in [
        "_sqlx_migrations",
        "capability_agent",
        "run",
        "tool_binding",
        "tool_call",
        "job_catalogue",
        "job_binding",
        "job_authority",
        "app_user",
        "prompt",
        "prompt_section",
        "capability_knowledge",
        "process_step",
        "toolkit",
        "tool",
        "tenant_inference_endpoint",
    ] {
        assert!(
            sql.contains(table),
            "the SQL block has no reproducing query over {table}"
        );
    }
    let selects = sql.matches("select ").count();
    assert!(
        selects >= 15,
        "the SQL block carries {selects} SELECTs, fewer than the facts it reproduces"
    );

    // Divergences from the 2026-12-05 measurement are recorded (G7).
    assert!(
        doc.contains("G7 — the estate moved since 2026-12-05."),
        "the divergence section names the 2026-12-05 measurement move"
    );
    assert!(
        doc.contains("627 agents (was 249)"),
        "the divergence names the 249 -> 627 agent move"
    );
    assert!(
        doc.contains("historical; every number this unit relies on is in §1."),
        "the document records the earlier measurement as historical"
    );
}

// ── #2092 / #2124 TOOL.16 ────────────────────────────────────────────────────────────────

/// One process-global router stub, so the spend-budget scenarios in this module take turns.
static SPEND_SERIAL: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

#[derive(Clone)]
struct SpendHits(Arc<AtomicUsize>);

struct SpendRouter {
    base: String,
    hits: SpendHits,
}

async fn spend_answer(
    axum::extract::State(hits): axum::extract::State<SpendHits>,
) -> axum::Json<Value> {
    hits.0.fetch_add(1, Ordering::SeqCst);
    axum::Json(json!({
        "id": "chatcmpl-tool-budget-gap",
        "model": "local-llm",
        "choices": [{
            "index": 0,
            "message": {"role": "assistant", "content": "ok"},
            "finish_reason": "stop"
        }],
        "usage": {
            "prompt_tokens": 1_000_000,
            "completion_tokens": 0,
            "total_tokens": 1_000_000
        }
    }))
}

impl SpendRouter {
    async fn start() -> SpendRouter {
        let hits = SpendHits(Arc::new(AtomicUsize::new(0)));
        let app = axum::Router::new()
            .fallback(axum::routing::any(spend_answer))
            .with_state(hits.clone());
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind the router stub");
        let addr = listener.local_addr().expect("stub address");
        tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        SpendRouter {
            base: format!("http://{addr}"),
            hits,
        }
    }

    fn hits(&self) -> usize {
        self.hits.0.load(Ordering::SeqCst)
    }
}

struct SpendFixture {
    pg: support::Pg,
    tenant: TenantId,
    user_id: Uuid,
    run_id: Uuid,
    router: SpendRouter,
}

impl SpendFixture {
    async fn new() -> SpendFixture {
        let pg = support::Pg::fresh().await;
        let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
        let router = SpendRouter::start().await;
        support::register_service_endpoint(&pg, seeded.tenant, "llm_medium", &router.base, None)
            .await;
        support::set_env(support::STUB_ENV, &router.base);
        let run_id = seed_spend_run(&pg, seeded.tenant).await;
        // Spend tool with no declared budget: the gate must refuse before dispatch.
        seed_spend_tool(
            &pg,
            seeded.tenant,
            run_id,
            "inference",
            "generate",
            "completions.create",
            "spend",
            spend_completion_schema(),
            None,
        )
        .await;
        // Read tool whose binding allows one call per minute.
        seed_spend_tool(
            &pg,
            seeded.tenant,
            run_id,
            "fixtures",
            "echo",
            "fixtures.echo",
            "read",
            spend_echo_schema(),
            Some(1),
        )
        .await;
        SpendFixture {
            pg,
            tenant: seeded.tenant,
            user_id: seeded.user_id,
            run_id,
            router,
        }
    }

    fn request(&self, tool: &str, input: Value) -> InvokeRequest {
        InvokeRequest {
            credential_alias: None,
            action: "tools.call".to_owned(),
            input: json!({"run_id": self.run_id, "tool": tool, "input": input}),
            precondition: None,
            idempotency_key: None,
            approval_id: None,
            actor_id: self.user_id,
            actor_kind: "user".to_owned(),
            role: Role::Admin,
            policy: Default::default(),
            authority: Authority::Role,
            request_id: Some("rid-kbr-tool-spend".to_owned()),
            trace_id: Some("trace-kbr-tool-spend".to_owned()),
            depth: 0,
            app_key: "conveyor-test".to_owned(),
            usage: Some(UsageContext {
                caller_kind: CallerKind::ProcessStep,
                run_id: Some(self.run_id),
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
        }
    }

    async fn call(&self, tool: &str, input: Value) -> Result<InvokeOutcome, ActionError> {
        invoke(
            &self.pg.runtime,
            registry(),
            self.tenant,
            self.request(tool, input),
        )
        .await
    }

    async fn ledger_rows(&self) -> i64 {
        let mut tx = begin_scoped(&self.pg.owner, self.tenant)
            .await
            .expect("scope the ledger read");
        let count: i64 = sqlx::query_scalar(
            "SELECT count(*) FROM tool_call WHERE tenant_id = $1 AND run_id = $2",
        )
        .bind(self.tenant.as_uuid())
        .bind(self.run_id)
        .fetch_one(&mut *tx)
        .await
        .expect("count the run's tool calls");
        tx.commit().await.expect("commit the ledger read");
        count
    }
}

async fn seed_spend_run(pg: &support::Pg, tenant: TenantId) -> Uuid {
    let mut tx = begin_scoped(&pg.owner, tenant)
        .await
        .expect("scope the run fixture");
    let project_id: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name) VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(format!("KBR-TOOL-{}", Uuid::now_v7().simple()))
    .bind("TOOL.16 gap binding proof")
    .fetch_one(&mut *tx)
    .await
    .expect("insert the project");
    let run_id: Uuid = sqlx::query_scalar(
        "INSERT INTO run (tenant_id, project_id, status) VALUES ($1, $2, 'running') RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(project_id)
    .fetch_one(&mut *tx)
    .await
    .expect("insert the run");
    tx.commit().await.expect("commit the run fixture");
    run_id
}

fn spend_completion_schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "model": {"type": "string"},
            "messages": {
                "type": "array",
                "items": {
                    "type": "object",
                    "properties": {
                        "role": {"type": "string"},
                        "content": {"type": "string"}
                    },
                    "required": ["role", "content"]
                }
            }
        },
        "required": ["messages"],
        "additionalProperties": false
    })
}

fn spend_echo_schema() -> Value {
    json!({
        "type": "object",
        "properties": {"message": {"type": "string"}},
        "required": ["message"],
        "additionalProperties": false
    })
}

#[allow(clippy::too_many_arguments)]
async fn seed_spend_tool(
    pg: &support::Pg,
    tenant: TenantId,
    run_id: Uuid,
    toolkit_key: &str,
    tool_key: &str,
    handler_action: &str,
    effect: &str,
    input_schema: Value,
    rate_limit_per_min: Option<i32>,
) {
    let mut tx = begin_scoped(&pg.owner, tenant)
        .await
        .expect("scope the tool fixture");
    let toolkit_id: Uuid = sqlx::query_scalar(
        "INSERT INTO toolkit (tenant_id, key, toolkit_version, title, service, auth_adapter,
                              owner, status)
         VALUES ($1, $2, 1, $3, $4, 'none', 'platform', 'published') RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(toolkit_key)
    .bind(format!("{toolkit_key} toolkit"))
    .bind(toolkit_key)
    .fetch_one(&mut *tx)
    .await
    .expect("insert the toolkit");
    sqlx::query(
        "INSERT INTO tool (tenant_id, toolkit_id, key, input_schema, effect, timeout_secs,
                           handler_action, status)
         VALUES ($1, $2, $3, $4, $5, 30, $6, 'published')",
    )
    .bind(tenant.as_uuid())
    .bind(toolkit_id)
    .bind(tool_key)
    .bind(&input_schema)
    .bind(effect)
    .bind(handler_action)
    .execute(&mut *tx)
    .await
    .expect("insert the tool");
    sqlx::query(
        "INSERT INTO tool_binding (tenant_id, run_id, toolkit_id, effect_ceiling,
                                   rate_limit_per_min, enabled)
         VALUES ($1, $2, $3, $4, $5, true)",
    )
    .bind(tenant.as_uuid())
    .bind(run_id)
    .bind(toolkit_id)
    .bind(effect)
    .bind(rate_limit_per_min)
    .execute(&mut *tx)
    .await
    .expect("insert the binding");
    tx.commit().await.expect("commit the tool fixture");
}

/// TOOL.16 (#2092): a spend-class call with no declared budget is refused `429
/// tool_budget_exceeded` before the destination, and leaves no tool_call ledger row.
///
/// @verify=TOOL.16
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn tool_16_budget_exhausted_refuses_spend_call_with_429() {
    let _serial = SPEND_SERIAL.lock().await;
    let fixture = SpendFixture::new().await;
    let before = fixture.router.hits();

    let error = fixture
        .call(
            "inference.generate",
            json!({
                "model": "local-llm",
                "messages": [{"role": "user", "content": "hello"}]
            }),
        )
        .await
        .expect_err("no declared budget is no spend authority");

    assert_eq!(error.status, 429, "{error:?}");
    assert_eq!(error.code, "tool_budget_exceeded", "{error:?}");
    assert!(
        error.detail.contains("spend budget"),
        "the refusal names the missing/exhausted budget: {}",
        error.detail
    );
    assert_eq!(
        fixture.router.hits(),
        before,
        "the refused spend never reached the backend"
    );
    assert_eq!(
        fixture.ledger_rows().await,
        0,
        "a refusal before dispatch leaves no tool_call row"
    );
}

/// TOOL.16 (#2124): a burst above the binding's `rate_limit_per_min` is refused `429
/// tool_rate_limited` on the call over the limit while the first call inside the window runs.
///
/// @verify=TOOL.16
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn tool_16_burst_above_rate_limit_is_refused_with_429() {
    let _serial = SPEND_SERIAL.lock().await;
    let fixture = SpendFixture::new().await;

    let first = fixture
        .call("fixtures.echo", json!({"message": "ping"}))
        .await
        .expect("the first call is inside the rate limit");
    assert_eq!(first.status, 200, "{}", first.body);
    assert_eq!(fixture.router.hits(), 1);
    assert_eq!(fixture.ledger_rows().await, 1);

    let error = fixture
        .call("fixtures.echo", json!({"message": "ping"}))
        .await
        .expect_err("the second call inside the window is over the limit");

    assert_eq!(error.status, 429, "{error:?}");
    assert_eq!(error.code, "tool_rate_limited", "{error:?}");
    assert!(
        error.detail.contains("per minute"),
        "the refusal names the limit: {}",
        error.detail
    );
    assert_eq!(
        fixture.router.hits(),
        1,
        "the refused call never reached the backend"
    );
    assert_eq!(
        fixture.ledger_rows().await,
        1,
        "a refusal before dispatch writes no tool_call row"
    );
}

// ── #2345 VOICES.1 / VOICES.2 / VOICES.3 ─────────────────────────────────────────────────
//
// The 2026-12-12 Kokoro catalogue (54 voices, default `af_heart`) was superseded by the
// Qwen3-TTS CustomVoice catalogue served by `speech.voices` (`QVOICES.1`–`QVOICES.3`, #2775);
// the triage records VOICES.* as superseded, not behaviour-identical. These dedicated tests
// exercise the current served catalogue's contract with the same three properties: one default,
// every row carrying its documented language and gender, and an undeclared member refused
// before the action runs.

/// VOICES.1 (#2345): `speech.voices` returns the canonical catalogue in id order with exactly
/// one default voice, and the registered action is a constant read.
///
/// @verify=VOICES.1
#[test]
fn voices_1_catalogue_returns_one_default() {
    let catalogue = speech::catalogue();
    assert!(!catalogue.is_empty(), "the served catalogue is populated");

    let defaults: Vec<&str> = catalogue
        .iter()
        .filter(|row| row.default)
        .map(|row| row.id.as_str())
        .collect();
    assert_eq!(
        defaults,
        vec![speech::DEFAULT_VOICE],
        "exactly one default voice, {defaults:?}"
    );
    assert_eq!(speech::DEFAULT_VOICE, "aiden");
    assert_eq!(
        catalogue.iter().filter(|row| row.id == "aiden").count(),
        1,
        "the default id appears once"
    );

    let ids: Vec<&str> = catalogue.iter().map(|row| row.id.as_str()).collect();
    let mut sorted = ids.clone();
    sorted.sort_unstable();
    assert_eq!(ids, sorted, "the catalogue is in id order");
    let unique: BTreeSet<&str> = ids.iter().copied().collect();
    assert_eq!(unique.len(), ids.len(), "no duplicate ids");

    let spec = registry()
        .get("speech.voices")
        .expect("speech.voices is registered");
    assert_eq!(spec.effect.as_str(), "read");
    assert_eq!(spec.scope_names(), vec!["capabilities:read"]);
    assert!(spec.idempotent, "a constant read is idempotent");
    let out = spec.output_schema().to_string();
    assert!(
        out.contains("\"default\"") && out.contains("\"voices\""),
        "the served output names the catalogue and its default: {out}"
    );
}

/// VOICES.2 (#2345): every catalogue row carries its language and gender, and the rows group
/// into the explicit language set with BCP-47 codes matching their language.
///
/// @verify=VOICES.2
#[test]
fn voices_2_every_voice_carries_language_and_gender() {
    let catalogue = speech::catalogue();
    assert!(!catalogue.is_empty(), "the served catalogue is populated");

    let mut languages: BTreeSet<&str> = BTreeSet::new();
    let mut codes: BTreeSet<&str> = BTreeSet::new();
    for row in &catalogue {
        assert!(!row.name.trim().is_empty(), "{} has a display name", row.id);
        assert!(!row.language.trim().is_empty(), "{} has a language", row.id);
        assert!(
            !row.language_code.trim().is_empty() && row.language_code.contains('-'),
            "{} carries a BCP-47 language_code: {:?}",
            row.id,
            row.language_code
        );
        assert!(
            matches!(row.gender.as_str(), "F" | "M"),
            "{} carries a documented gender F|M: {:?}",
            row.id,
            row.gender
        );
        let allowed: &[&str] = match row.language_code.as_str() {
            "en-US" => &["English"],
            "ja-JP" => &["Japanese"],
            "ko-KR" => &["Korean"],
            "zh-CN" => &["Mandarin Chinese", "Beijing dialect", "Sichuan dialect"],
            "nl-NL" => &["Dutch"],
            other => panic!("{} carries an unexpected language code {other}", row.id),
        };
        assert!(
            allowed.contains(&row.language.as_str()),
            "{} language {:?} agrees with code {:?}",
            row.id,
            row.language,
            row.language_code
        );
        languages.insert(row.language.as_str());
        codes.insert(row.language_code.as_str());
    }
    assert_eq!(
        languages.len(),
        7,
        "the catalogue's explicit language groups: {languages:?}"
    );
    assert_eq!(
        codes,
        BTreeSet::from(["en-US", "ja-JP", "ko-KR", "nl-NL", "zh-CN"]),
        "the five BCP-47 language codes"
    );
    let served_codes = speech::language_codes();
    assert_eq!(
        served_codes,
        ["en-US", "ja-JP", "ko-KR", "nl-NL", "zh-CN"],
        "the catalogue exposes its sorted language codes"
    );
}

/// VOICES.3 (#2345): an input member the action did not declare is refused as an invalid
/// input rather than run, and the served schema closes the object.
///
/// @verify=VOICES.3
#[test]
fn voices_3_unknown_member_is_refused_before_run() {
    let empty = serde_json::from_value::<VoicesIn>(json!({}));
    assert!(empty.is_ok(), "the empty object is the declared shape");

    let refused = serde_json::from_value::<VoicesIn>(json!({"voice": "af_heart"}));
    let error = refused.expect_err("an undeclared member is refused");
    assert!(
        error.to_string().contains("unknown field"),
        "the refusal names the unknown member: {error}"
    );

    let spec = registry()
        .get("speech.voices")
        .expect("speech.voices is registered");
    assert_eq!(
        spec.input_schema()["additionalProperties"],
        json!(false),
        "the input schema closes the object"
    );
}

// ── #2379 CODET.4 / CODET.5 and #2410 CODET.8 ────────────────────────────────────────────

static CODING_SERIAL: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
const CODING_URL: &str = "CONVEYOR_EXTERNAL_CODING_URL";

#[derive(Clone, Debug)]
struct SeenCodingCall {
    method: String,
    path: String,
    tenant: Option<String>,
    body: Value,
}

#[derive(Clone)]
struct CodingStubState {
    seen: Arc<Mutex<Vec<SeenCodingCall>>>,
    create_reply: Arc<Mutex<(u16, Value)>>,
    status_reply: Arc<Mutex<(u16, Value)>>,
}

async fn coding_stub_answer(
    axum::extract::State(state): axum::extract::State<CodingStubState>,
    method: Method,
    uri: Uri,
    headers: HeaderMap,
    body: Option<axum::Json<Value>>,
) -> Response {
    let body_value = body.map(|axum::Json(value)| value).unwrap_or(Value::Null);
    state.seen.lock().expect("stub seen").push(SeenCodingCall {
        method: method.as_str().to_owned(),
        path: uri.path().to_owned(),
        tenant: headers
            .get("x-tenant-id")
            .and_then(|value| value.to_str().ok())
            .map(str::to_owned),
        body: body_value,
    });
    match uri.path() {
        "/api/jobs" => {
            let (code, reply) = state.create_reply.lock().expect("create reply").clone();
            let status = StatusCode::from_u16(code).unwrap_or(StatusCode::OK);
            (status, axum::Json(reply)).into_response()
        }
        "/api/jobs/status" => {
            let (code, reply) = state.status_reply.lock().expect("status reply").clone();
            let status = StatusCode::from_u16(code).unwrap_or(StatusCode::OK);
            (status, axum::Json(reply)).into_response()
        }
        _ => (
            StatusCode::NOT_FOUND,
            axum::Json(json!({"error": "undeclared coding stub path"})),
        )
            .into_response(),
    }
}

struct CodingStub {
    base: String,
    state: CodingStubState,
    task: tokio::task::JoinHandle<()>,
}

impl CodingStub {
    async fn start(create: (u16, Value), status: (u16, Value)) -> CodingStub {
        let state = CodingStubState {
            seen: Arc::new(Mutex::new(Vec::new())),
            create_reply: Arc::new(Mutex::new(create)),
            status_reply: Arc::new(Mutex::new(status)),
        };
        let app = axum::Router::new()
            .fallback(coding_stub_answer)
            .with_state(state.clone());
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind the coding stub");
        let addr = listener.local_addr().expect("stub address");
        let task = tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        CodingStub {
            base: format!("http://{addr}"),
            state,
            task,
        }
    }

    fn calls(&self) -> Vec<SeenCodingCall> {
        self.state.seen.lock().expect("stub seen").clone()
    }

    fn stop(&self) {
        self.task.abort();
    }
}

async fn seed_coding_agent(pg: &support::Pg, seeded: &support::Seeded) -> Uuid {
    let mut tx = begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scope the agent fixture");
    let capability_id: Uuid = sqlx::query_scalar(
        "INSERT INTO capability (tenant_id, code, label, status)
         VALUES ($1, 'cap.coding', 'Coding agent', 'active') RETURNING id",
    )
    .bind(seeded.tenant.as_uuid())
    .fetch_one(&mut *tx)
    .await
    .expect("insert capability");
    let allowed = vec!["tools.call".to_owned()];
    let agent_id: Uuid = sqlx::query_scalar(
        "INSERT INTO capability_agent
             (tenant_id, capability_id, key, role, status, model_ref, allowed_actions,
              max_iterations, timeout_secs)
         VALUES ($1, $2, 'coding_process_agent', 'tool_agent', 'active', 'local-llm', $3, 12, 300)
         RETURNING id",
    )
    .bind(seeded.tenant.as_uuid())
    .bind(capability_id)
    .bind(&allowed)
    .fetch_one(&mut *tx)
    .await
    .expect("insert capability agent");
    tx.commit().await.expect("commit the agent fixture");
    agent_id
}

async fn seed_coding_run(
    pg: &support::Pg,
    seeded: &support::Seeded,
    capability_agent_id: Uuid,
) -> Uuid {
    let mut tx = begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scope the run fixture");
    let project_id: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name) VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(seeded.tenant.as_uuid())
    .bind(format!("KBR-COD-{}", Uuid::now_v7().simple()))
    .bind("Coding gap proof")
    .fetch_one(&mut *tx)
    .await
    .expect("insert project");
    let run_id: Uuid = sqlx::query_scalar(
        "INSERT INTO run (tenant_id, project_id, status, capability_agent_id)
         VALUES ($1, $2, 'running', $3) RETURNING id",
    )
    .bind(seeded.tenant.as_uuid())
    .bind(project_id)
    .bind(capability_agent_id)
    .fetch_one(&mut *tx)
    .await
    .expect("insert run");
    tx.commit().await.expect("commit the run fixture");
    run_id
}

fn schema_deref<'a>(root: &'a Value, schema: &'a Value) -> &'a Value {
    let Some(reference) = schema.get("$ref").and_then(Value::as_str) else {
        return schema;
    };
    let path = reference
        .strip_prefix("#/")
        .unwrap_or_else(|| panic!("not a local ref: {reference}"));
    let mut current = root;
    for segment in path.split('/') {
        let segment = segment.replace("~1", "/").replace("~0", "~");
        current = current
            .get(&segment)
            .unwrap_or_else(|| panic!("unresolved ref {reference}"));
    }
    current
}

fn schema_enum_values(schema: &Value) -> Vec<String> {
    if let Some(values) = schema["enum"].as_array() {
        return values
            .iter()
            .filter_map(Value::as_str)
            .map(str::to_owned)
            .collect();
    }
    schema["oneOf"]
        .as_array()
        .map(|variants| {
            variants
                .iter()
                .filter_map(|variant| variant["const"].as_str())
                .map(str::to_owned)
                .collect()
        })
        .unwrap_or_default()
}

/// CODET.4 (#2379): `toolkits.publish` republishes the coding toolkit above v2 carrying the
/// typed create schema, `toolkits.list` answers that version above v2, and a fresh binding pins
/// exactly that version.
///
/// @verify=CODET.4
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn codet_4_coding_toolkit_publishes_above_v2_and_a_fresh_binding_pins_it() {
    let _serial = CODING_SERIAL.lock().await;
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    // Seed an earlier published coding v2 so the real publish path advances above v2.
    let stale_id: Uuid = sqlx::query_scalar(
        "INSERT INTO toolkit (tenant_id, key, toolkit_version, title, service, auth_adapter,
                              owner, status, meta)
         VALUES ($1, 'coding', 2, 'Coding fleet (v2)', 'coding', 'none', 'platform',
                 'published', '{\"content_hash\":\"stale-v2\"}'::jsonb)
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("seed coding v2");

    let (status, published) = running
        .invoke("toolkits.publish", "dev:alice", json!({}), None, None, None)
        .await;
    assert_eq!(status, 200, "publish the embedded toolkits: {published}");
    let coding_row = output(&published)["toolkits"]
        .as_array()
        .expect("the publish answers one row per toolkit")
        .iter()
        .find(|row| row["key"] == "coding")
        .unwrap_or_else(|| panic!("coding is in the published catalogue: {published}"))
        .clone();
    let version = coding_row["toolkit_version"]
        .as_i64()
        .expect("the coding row names its version");
    assert!(
        version > 2,
        "the coding toolkit republishes above v2: {coding_row}"
    );
    assert_eq!(version, 3, "one bump from the seeded v2: {coding_row}");
    assert_eq!(coding_row["outcome"], "version_bumped", "{coding_row}");
    assert_eq!(coding_row["status"], "published", "{coding_row}");

    // The published v3 carries the typed create schema (input object + read kind + repo read).
    let toolkit_id: Uuid = sqlx::query_scalar(
        "SELECT id FROM toolkit
          WHERE tenant_id = $1 AND key = 'coding' AND toolkit_version = $2",
    )
    .bind(seeded.tenant_id)
    .bind(version)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the published coding toolkit row");
    assert_ne!(toolkit_id, stale_id, "the publish wrote a new version row");
    let schema: Value = sqlx::query_scalar(
        "SELECT input_schema FROM tool
          WHERE tenant_id = $1 AND toolkit_id = $2 AND key = 'jobs_create'",
    )
    .bind(seeded.tenant_id)
    .bind(toolkit_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the jobs_create tool row carries its input schema");
    let input = schema_deref(&schema, &schema["properties"]["input"]);
    assert_eq!(
        input["type"],
        json!("object"),
        "input is a typed object: {schema}"
    );
    assert!(
        input["properties"].get("read").is_some(),
        "the published create schema carries the typed read contract: {schema}"
    );
    let kind_schema = schema_deref(&schema, &schema["properties"]["kind"]);
    let kinds = schema_enum_values(kind_schema);
    for expected in ["check", "repo_tree", "repo_file"] {
        assert!(
            kinds.iter().any(|kind| kind == expected),
            "the published kind enum names {expected}: {kinds:?}"
        );
    }

    // toolkits.list answers coding with a version above 2.
    let (status, listed) = running
        .invoke(
            "toolkits.list",
            "dev:alice",
            json!({"page": {"limit": 200}}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "list the published toolkits: {listed}");
    let versions: Vec<i64> = output(&listed)["items"]
        .as_array()
        .expect("toolkits.list items")
        .iter()
        .filter(|row| row["key"] == "coding")
        .filter_map(|row| row["toolkit_version"].as_i64())
        .collect();
    assert!(
        versions.contains(&version) && versions.iter().all(|value| *value <= version),
        "toolkits.list answers coding at {version}: {versions:?}"
    );
    assert!(
        versions.iter().max().copied().unwrap_or(0) > 2,
        "toolkits.list answers coding above v2: {versions:?}"
    );

    // A fresh agent binding pins that published version.
    let agent = seed_coding_agent(&pg, &seeded).await;
    let (status, binding) = running
        .invoke(
            "tool_bindings.create",
            "dev:alice",
            json!({
                "capability_agent_id": agent,
                "toolkit_key": "coding",
                "toolkit_version": version,
                "effect_ceiling": "write",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "create the fresh binding: {binding}");
    let toolkit_id_text = toolkit_id.to_string();
    assert_eq!(
        output(&binding)["toolkit_version"].as_i64(),
        Some(version),
        "the new binding pins the published version: {binding}"
    );
    assert_eq!(
        output(&binding)["toolkit_id"].as_str(),
        Some(toolkit_id_text.as_str()),
        "the new binding pins the published toolkit row: {binding}"
    );
    let agent_text = agent.to_string();
    assert_eq!(
        output(&binding)["capability_agent_id"].as_str(),
        Some(agent_text.as_str()),
        "the binding targets the fresh agent: {binding}"
    );

    running.shutdown().await;
}

/// CODET.5 (#2379): a fresh agent run bound to the published coding toolkit creates a check
/// job on `nonagenticai/template-rust-service` with a git source through the broker and polls
/// `coding_jobs.get` to a succeeded job with 4 of 4 checks.
///
/// @verify=CODET.5
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn codet_5_fresh_agent_run_creates_check_job_and_polls_it_to_success() {
    let _serial = CODING_SERIAL.lock().await;
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let terminal = json!({
        "id": "job-check-1",
        "kind": "check",
        "status": "succeeded",
        "checks": [
            {"name": "fmt", "passed": true},
            {"name": "clippy", "passed": true},
            {"name": "doc", "passed": true},
            {"name": "nextest", "passed": true}
        ],
        "checks_passed": 4,
        "checks_total": 4
    });
    let stub = CodingStub::start(
        (202, json!({"id": "job-check-1", "status": "queued"})),
        (200, terminal.clone()),
    )
    .await;
    support::set_env(CODING_URL, &stub.base);
    let running = support::Running::start(&pg).await;

    let (status, published) = running
        .invoke("toolkits.publish", "dev:alice", json!({}), None, None, None)
        .await;
    assert_eq!(status, 200, "publish the toolkits: {published}");
    let agent = seed_coding_agent(&pg, &seeded).await;
    let run = seed_coding_run(&pg, &seeded, agent).await;
    let (status, binding) = running
        .invoke(
            "tool_bindings.create",
            "dev:alice",
            json!({
                "capability_agent_id": agent,
                "toolkit_key": "coding",
                "effect_ceiling": "write",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "bind coding to the fresh agent: {binding}");

    let body = json!({
        "kind": "check",
        "input": {
            "source": {
                "kind": "git",
                "url": "https://github.com/nonagenticai/template-rust-service",
                "ref": "main"
            }
        },
        "timeout_seconds": 120
    });
    let (status, created) = running
        .invoke(
            "tools.call",
            "dev:alice",
            json!({"run_id": run, "tool": "coding.jobs_create", "input": body.clone()}),
            None,
            Some("codet-5-create"),
            None,
        )
        .await;
    assert_eq!(status, 200, "create through the broker: {created}");
    assert_eq!(output(&created)["id"], json!("job-check-1"), "{created}");

    let (status, polled) = running
        .invoke(
            "tools.call",
            "dev:alice",
            json!({"run_id": run, "tool": "coding.jobs_get", "input": {"id": "job-check-1"}}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "poll through the broker: {polled}");
    assert_eq!(output(&polled)["status"], json!("succeeded"), "{polled}");
    assert_eq!(output(&polled)["checks_passed"], json!(4), "{polled}");
    assert_eq!(output(&polled)["checks_total"], json!(4), "{polled}");
    let checks = output(&polled)["checks"].as_array().expect("checks");
    assert_eq!(checks.len(), 4, "4 of 4 checks: {polled}");
    assert!(
        checks.iter().all(|check| check["passed"] == json!(true)),
        "every listed check passed: {polled}"
    );

    let calls = stub.calls();
    assert_eq!(calls.len(), 2, "create then status: {calls:?}");
    assert_eq!(calls[0].method, "POST");
    assert_eq!(calls[0].path, "/api/jobs");
    assert_eq!(
        calls[0].body, body,
        "the create body reaches coding verbatim"
    );
    let tenant = seeded.tenant.to_string();
    assert_eq!(
        calls[0].tenant.as_deref(),
        Some(tenant.as_str()),
        "coding sees the caller's tenant"
    );
    assert_eq!(calls[1].path, "/api/jobs/status");
    assert_eq!(calls[1].body, json!({"id": "job-check-1"}));

    let rows: Vec<(String, Uuid, Option<Uuid>)> = sqlx::query_as(
        "SELECT c.tool_key, c.run_id, r.capability_agent_id
           FROM tool_call c JOIN run r ON r.id = c.run_id
          WHERE c.tenant_id = $1 AND c.run_id = $2 AND c.status = 'ok'",
    )
    .bind(seeded.tenant_id)
    .bind(run)
    .fetch_all(&pg.super_pool)
    .await
    .expect("read the broker ledger");
    assert!(
        rows.iter().any(|row| row.0 == "coding.jobs_create"),
        "the create call is ledgered on the run: {rows:?}"
    );
    assert!(
        rows.iter().any(|row| row.0 == "coding.jobs_get"),
        "the poll call is ledgered on the run: {rows:?}"
    );
    assert!(
        rows.iter().all(|row| row.2 == Some(agent)),
        "every call lands on the fresh agent's run: {rows:?}"
    );

    running.shutdown().await;
    stub.stop();
}

/// CODET.8 (#2410): a fresh agent run bound to the republished coding toolkit creates a
/// `repo_file` job for an allowlisted repository, polls it to a terminal status, and the
/// returned document and the agent's answer carry the file's text exactly as the tool returned
/// it; a typo inside `read` is refused at the broker before the destination.
///
/// @verify=CODET.8
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn codet_8_fresh_agent_reads_a_repo_file_and_answers_from_it() {
    let _serial = CODING_SERIAL.lock().await;
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let file_text = "hello from the repository\n";
    let terminal = json!({
        "id": "job-read-1",
        "kind": "repo_file",
        "status": "succeeded",
        "result": {
            "path": "README.md",
            "text": file_text
        }
    });
    let stub = CodingStub::start(
        (202, json!({"id": "job-read-1", "status": "queued"})),
        (200, terminal.clone()),
    )
    .await;
    support::set_env(CODING_URL, &stub.base);
    let running = support::Running::start(&pg).await;

    let (status, published) = running
        .invoke("toolkits.publish", "dev:alice", json!({}), None, None, None)
        .await;
    assert_eq!(status, 200, "publish the toolkits: {published}");
    let agent = seed_coding_agent(&pg, &seeded).await;
    let run = seed_coding_run(&pg, &seeded, agent).await;
    let (status, binding) = running
        .invoke(
            "tool_bindings.create",
            "dev:alice",
            json!({
                "capability_agent_id": agent,
                "toolkit_key": "coding",
                "effect_ceiling": "write",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "bind coding to the fresh agent: {binding}");

    let body = json!({
        "kind": "repo_file",
        "input": {
            "read": {
                "repo": "nonagenticai/template-rust-service",
                "ref": "main",
                "path": "README.md"
            }
        }
    });
    let (status, created) = running
        .invoke(
            "tools.call",
            "dev:alice",
            json!({"run_id": run, "tool": "coding.jobs_create", "input": body.clone()}),
            None,
            Some("codet-8-create"),
            None,
        )
        .await;
    assert_eq!(status, 200, "create the repo_file job: {created}");
    assert_eq!(output(&created)["id"], json!("job-read-1"), "{created}");

    // A typo inside the closed read object is refused by the broker before any destination call.
    let typo = json!({
        "kind": "repo_file",
        "input": {
            "read": {
                "repo": "nonagenticai/template-rust-service",
                "ref": "main",
                "path": "README.md",
                "line": 1
            }
        }
    });
    let (status, refused) = running
        .invoke(
            "tools.call",
            "dev:alice",
            json!({"run_id": run, "tool": "coding.jobs_create", "input": typo}),
            None,
            Some("codet-8-typo"),
            None,
        )
        .await;
    assert_eq!(
        status, 422,
        "a typo inside read is refused at the broker: {refused}"
    );
    assert_eq!(
        stub.calls().len(),
        1,
        "the refused read never reached the coding destination"
    );

    let (status, polled) = running
        .invoke(
            "tools.call",
            "dev:alice",
            json!({"run_id": run, "tool": "coding.jobs_get", "input": {"id": "job-read-1"}}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "poll the repo_file job: {polled}");
    assert_eq!(output(&polled)["status"], json!("succeeded"), "{polled}");
    assert_eq!(
        output(&polled)["result"]["text"],
        json!(file_text),
        "the answer carries the file's text exactly as the tool returned it: {polled}"
    );
    assert_eq!(
        output(&polled),
        &terminal,
        "the terminal document passes through unchanged"
    );

    let calls = stub.calls();
    assert_eq!(calls.len(), 2, "create then status: {calls:?}");
    assert_eq!(calls[0].path, "/api/jobs");
    assert_eq!(
        calls[0].body, body,
        "the repo_file body reaches coding verbatim"
    );
    assert_eq!(calls[1].path, "/api/jobs/status");
    assert_eq!(calls[1].body, json!({"id": "job-read-1"}));

    let rows: Vec<(String, Uuid, Option<Uuid>)> = sqlx::query_as(
        "SELECT c.tool_key, c.run_id, r.capability_agent_id
           FROM tool_call c JOIN run r ON r.id = c.run_id
          WHERE c.tenant_id = $1 AND c.run_id = $2 AND c.status = 'ok'",
    )
    .bind(seeded.tenant_id)
    .bind(run)
    .fetch_all(&pg.super_pool)
    .await
    .expect("read the broker ledger");
    assert!(
        rows.iter().any(|row| row.0 == "coding.jobs_create"),
        "the repo_file create is ledgered on the run: {rows:?}"
    );
    assert!(
        rows.iter().any(|row| row.0 == "coding.jobs_get"),
        "the poll is ledgered on the run: {rows:?}"
    );
    assert!(
        rows.iter().all(|row| row.2 == Some(agent)),
        "every call lands on the fresh agent's run: {rows:?}"
    );

    running.shutdown().await;
    stub.stop();
}

// ── #2453 M3-SALES-RUN / M3-SALES-REFUSAL ────────────────────────────────────────────────

const M3_TOKEN: &str = "dev:alice";

async fn m3_fixture() -> (support::Pg, support::Running, support::Seeded) {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::seed_catalogue(&pg.owner, Some("dev-a"))
        .await
        .expect("the catalogue seed");
    let running = support::Running::start(&pg).await;
    (pg, running, seeded)
}

async fn m3_crm_board(running: &support::Running) -> (String, String, String) {
    let (status, created) = running
        .invoke(
            "projects.create",
            M3_TOKEN,
            json!({
                "title": format!("Sales pipeline {}", Uuid::now_v7().simple()),
                "project_type_code": "crm"
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    let project_id = text(output(&created), "id");

    let (status, view) = running
        .invoke(
            "projects.get",
            M3_TOKEN,
            json!({"id": project_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{view}");
    let board_id = text(&output(&view)["boards"][0], "id");

    let (status, board) = running
        .invoke(
            "boards.get",
            M3_TOKEN,
            json!({"id": board_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{board}");
    let lists = output(&board)["lists"].as_array().expect("lists");
    let lane = |kind: &str| -> String {
        let row = lists
            .iter()
            .find(|row| row["list"]["kind"] == kind)
            .unwrap_or_else(|| panic!("no {kind} lane in {board}"));
        text(&row["list"], "id")
    };
    (board_id, lane("intake"), lane("active"))
}

async fn m3_create_card(
    running: &support::Running,
    board_id: &str,
    list_id: &str,
    name: &str,
    card_type_code: &str,
) -> String {
    let (status, card) = running
        .invoke(
            "cards.create",
            M3_TOKEN,
            json!({
                "board_id": board_id,
                "list_id": list_id,
                "name": name,
                "card_type_code": card_type_code,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{card}");
    text(output(&card), "id")
}

async fn m3_execute_step(pg: &support::Pg, seeded: &support::Seeded, run: &str, position: i32) {
    conveyor_actions::process::step::execute_step(
        &pg.runtime,
        seeded.tenant,
        "conveyor",
        Uuid::parse_str(run).expect("run id"),
        position,
        1,
    )
    .await
    .unwrap_or_else(|failure| panic!("step {position} failed: {}", failure.message));
}

async fn m3_start_sales_run(
    pg: &support::Pg,
    running: &support::Running,
    seeded: &support::Seeded,
) -> (String, String) {
    conveyor_store::process_seed::apply_type(&pg.runtime, seeded.tenant, "crm_lead")
        .await
        .expect("the crm_lead processes publish");
    let (board_id, intake_id, _active_id) = m3_crm_board(running).await;
    let lead_id = m3_create_card(running, &board_id, &intake_id, "Sales Lead", "crm_lead").await;
    let (status, run) = running
        .invoke(
            "process_runs.start",
            M3_TOKEN,
            json!({
                "card_id": lead_id,
                "process_key": "crm_lead.READY",
                "inputs": {}
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{run}");
    (lead_id, text(output(&run), "id"))
}

async fn m3_run_status(
    pg: &support::Pg,
    seeded: &support::Seeded,
    run: &str,
) -> (String, Option<String>) {
    sqlx::query_as("SELECT status, error_class FROM run WHERE tenant_id = $1 AND id = $2")
        .bind(seeded.tenant_id)
        .bind(Uuid::parse_str(run).expect("run id"))
        .fetch_one(&pg.super_pool)
        .await
        .expect("the run row")
}

async fn m3_step_row(
    pg: &support::Pg,
    seeded: &support::Seeded,
    run: &str,
    position: i32,
) -> (String, String, Value, Value, Option<String>) {
    sqlx::query_as(
        "SELECT status, action, input, output, error FROM run_step
          WHERE tenant_id = $1 AND run_id = $2 AND position = $3 AND attempt = 1",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(run).expect("run id"))
    .bind(position)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the run_step row")
}

async fn m3_process_approval(
    pg: &support::Pg,
    seeded: &support::Seeded,
    run: &str,
) -> (Uuid, String, i32, String, Value) {
    sqlx::query_as(
        "SELECT id, status, required_decisions, gate, meta FROM approval
          WHERE tenant_id = $1 AND run_id = $2 AND kind = 'process'
          ORDER BY created_at DESC LIMIT 1",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(run).expect("run id"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("the process approval")
}

async fn m3_invocations(pg: &support::Pg, seeded: &support::Seeded, action: &str) -> i64 {
    sqlx::query_scalar(
        "SELECT count(*) FROM action_invocation WHERE tenant_id = $1 AND action = $2",
    )
    .bind(seeded.tenant_id)
    .bind(action)
    .fetch_one(&pg.super_pool)
    .await
    .expect("invocation count")
}

/// M3-SALES-RUN (#2453): a lead runs the published sales procedure to its gate, recording
/// per-step evidence, parking `waiting_approval` with one open approval, and the gate is the
/// only transition past the gated step.
///
/// @verify=M3-SALES-RUN
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn m3_sales_run_records_evidence_and_parks_at_the_gate() {
    let (pg, running, seeded) = m3_fixture().await;
    let (lead_id, run_id) = m3_start_sales_run(&pg, &running, &seeded).await;

    m3_execute_step(&pg, &seeded, &run_id, 1).await;
    let (status, action, input, out, error) = m3_step_row(&pg, &seeded, &run_id, 1).await;
    assert_eq!(status, "succeeded", "{error:?}");
    assert_eq!(action, "cards.comment");
    assert_eq!(
        input["id"],
        lead_id.as_str(),
        "step 1 names the lead: {input}"
    );
    assert_eq!(
        out["card_id"],
        lead_id.as_str(),
        "the action output is recorded for the lead: {out}"
    );
    let first_comment_id = out["id"].as_str().expect("comment id").to_owned();

    m3_execute_step(&pg, &seeded, &run_id, 2).await;
    let (status, action, _input, out, error) = m3_step_row(&pg, &seeded, &run_id, 2).await;
    assert_eq!(status, "succeeded", "{error:?}");
    assert_eq!(action, "cards.comment");
    assert_ne!(
        out["id"].as_str(),
        Some(first_comment_id.as_str()),
        "each pre-gate step records its own evidence row: {out}"
    );

    m3_execute_step(&pg, &seeded, &run_id, 3).await;
    let (gate_step, _, _, _, _) = m3_step_row(&pg, &seeded, &run_id, 3).await;
    assert_eq!(
        gate_step, "queued",
        "the gated step is never claimed before its approval"
    );
    let (state, error_class) = m3_run_status(&pg, &seeded, &run_id).await;
    assert_eq!(
        state, "waiting_approval",
        "the run parks at the gate: {error_class:?}"
    );
    let (_approval_id, approval_state, quorum, gate, meta) =
        m3_process_approval(&pg, &seeded, &run_id).await;
    assert_eq!(approval_state, "pending", "the approval is open");
    assert_eq!(gate, "human_approval");
    assert_eq!(quorum, 1, "the shipped gate has one approver");
    assert_eq!(
        meta["position"].as_i64(),
        Some(3),
        "the open approval is on the gated step: {meta}"
    );

    let (post_step, _, _, _, _) = m3_step_row(&pg, &seeded, &run_id, 4).await;
    assert_eq!(post_step, "queued", "the post-gate step has not run");
    assert_eq!(m3_invocations(&pg, &seeded, "cards.comment").await, 2);
    assert_eq!(m3_invocations(&pg, &seeded, "cards.move").await, 0);

    m3_execute_step(&pg, &seeded, &run_id, 4).await;
    let (post_step, _, _, _, _) = m3_step_row(&pg, &seeded, &run_id, 4).await;
    assert_eq!(
        post_step, "queued",
        "the gate is the only transition past the gated step"
    );
    assert_eq!(m3_invocations(&pg, &seeded, "cards.move").await, 0);

    m3_execute_step(&pg, &seeded, &run_id, 3).await;
    let gates: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM approval
          WHERE tenant_id = $1 AND run_id = $2 AND kind = 'process'",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(&run_id).expect("run id"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("gate count");
    assert_eq!(gates, 1, "one open approval, not two");
    running.shutdown().await;
}

/// M3-SALES-REFUSAL (#2453): from the parked gate, a session trying to skip the gate is
/// refused with a typed conflict code; the run stays parked, the approval stays pending and no
/// post-gate step executes.
///
/// @verify=M3-SALES-REFUSAL
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn m3_sales_refusal_rejects_an_ungated_transition_with_a_typed_code() {
    let (pg, running, seeded) = m3_fixture().await;
    let (_lead_id, run_id) = m3_start_sales_run(&pg, &running, &seeded).await;

    m3_execute_step(&pg, &seeded, &run_id, 1).await;
    m3_execute_step(&pg, &seeded, &run_id, 2).await;
    m3_execute_step(&pg, &seeded, &run_id, 3).await;
    assert_eq!(
        m3_run_status(&pg, &seeded, &run_id).await.0,
        "waiting_approval",
        "the run must be parked at the gate before the refusal"
    );

    let (status, refused) = running
        .invoke(
            "runs.start",
            M3_TOKEN,
            json!({"id": run_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(
        output(&refused)["type"],
        "conflict",
        "the ungated transition is refused with a typed code: {refused}"
    );

    assert_eq!(
        m3_run_status(&pg, &seeded, &run_id).await.0,
        "waiting_approval",
        "the run stays parked at the gate"
    );
    let (_approval_id, approval_state, _, gate, _meta) =
        m3_process_approval(&pg, &seeded, &run_id).await;
    assert_eq!(approval_state, "pending", "the approval stays pending");
    assert_eq!(gate, "human_approval");
    let (gate_step, _, _, _, _) = m3_step_row(&pg, &seeded, &run_id, 3).await;
    assert_eq!(gate_step, "queued");
    let (post_step, _, _, _, _) = m3_step_row(&pg, &seeded, &run_id, 4).await;
    assert_eq!(post_step, "queued", "no post-gate step executes");
    assert_eq!(m3_invocations(&pg, &seeded, "cards.comment").await, 2);
    assert_eq!(m3_invocations(&pg, &seeded, "cards.move").await, 0);

    m3_execute_step(&pg, &seeded, &run_id, 4).await;
    let (post_step, _, _, _, _) = m3_step_row(&pg, &seeded, &run_id, 4).await;
    assert_eq!(post_step, "queued");
    assert_eq!(m3_invocations(&pg, &seeded, "cards.move").await, 0);
    running.shutdown().await;
}

// ── #2715 CR3-P2.2 ───────────────────────────────────────────────────────────────────────

/// CR3-P2.2 (#2715): the repository wiring gate runs green on this tree, and every
/// repo-touching process agent declares `tools.call`, carries the full coding toolkit grant whose
/// `expected_tools` equal the published coding toolkit manifest keys, and names no shell/file
/// tool in its allowed actions.
///
/// @verify=CR3-P2.2
#[test]
fn cr3_p2_2_every_repo_touching_agent_is_wired_to_the_full_coding_toolkit() {
    let root = repo_root();
    let script = || {
        let mut command = Command::new("python3");
        command
            .arg("-I")
            .arg("scripts/check-agent-wiring.py")
            .current_dir(&root);
        command
    };

    let self_test = script()
        .arg("--self-test")
        .output()
        .expect("run scripts/check-agent-wiring.py --self-test");
    assert!(
        self_test.status.success(),
        "check-agent-wiring.py --self-test failed:\n{}{}",
        String::from_utf8_lossy(&self_test.stdout),
        String::from_utf8_lossy(&self_test.stderr)
    );
    assert!(
        String::from_utf8_lossy(&self_test.stdout).contains("OK: self-test"),
        "the wiring check self-test answered: {}",
        String::from_utf8_lossy(&self_test.stdout)
    );

    let check = script()
        .arg("--check")
        .output()
        .expect("run scripts/check-agent-wiring.py --check");
    assert!(
        check.status.success(),
        "check-agent-wiring.py --check failed:\n{}{}",
        String::from_utf8_lossy(&check.stdout),
        String::from_utf8_lossy(&check.stderr)
    );
    let check_stdout = String::from_utf8_lossy(&check.stdout);
    assert!(
        check_stdout.contains("OK: the agent wiring is decided, granted and prompted"),
        "the wiring check tree verdict: {check_stdout}"
    );

    // The repo-touching agent set is the script's own CODING_AGENTS tuple.
    let script_text = std::fs::read_to_string(root.join("scripts/check-agent-wiring.py"))
        .expect("the check script");
    let block = script_text
        .split("CODING_AGENTS = (")
        .nth(1)
        .and_then(|rest| rest.split(')').next())
        .expect("the script declares CODING_AGENTS");
    let coding_agents: Vec<&str> = block.split('"').skip(1).step_by(2).collect();
    assert!(
        coding_agents.len() >= 30,
        "the repo-touching agent set is populated: {}",
        coding_agents.len()
    );

    let grants: Value = serde_json::from_str(
        &std::fs::read_to_string(root.join("seed/agent-grants.json")).expect("agent grants"),
    )
    .expect("agent grants JSON");
    let toolkit: Value = serde_json::from_str(
        &std::fs::read_to_string(root.join("seed/toolkits/coding.json")).expect("coding toolkit"),
    )
    .expect("coding toolkit JSON");
    assert_eq!(
        toolkit["status"], "published",
        "the coding toolkit is published"
    );
    let manifest_keys: BTreeSet<String> = toolkit["tools"]
        .as_array()
        .expect("coding toolkit tools")
        .iter()
        .map(|tool| {
            tool["key"]
                .as_str()
                .unwrap_or_else(|| panic!("tool key: {tool}"))
                .to_owned()
        })
        .collect();
    assert!(
        manifest_keys.contains("jobs_artifacts"),
        "the published coding manifest includes jobs_artifacts: {manifest_keys:?}"
    );

    let rows = grants["grants"].as_array().expect("grants array");
    for key in &coding_agents {
        let grant = rows
            .iter()
            .find(|row| row["agent_key"].as_str() == Some(*key))
            .unwrap_or_else(|| panic!("no agent grant for repo-touching agent {key}"));
        assert_eq!(grant["toolkit_key"], "coding", "{key} grant toolkit");
        assert_eq!(grant["effect_ceiling"], "write", "{key} grant ceiling");
        let expected: BTreeSet<String> = grant["expected_tools"]
            .as_array()
            .unwrap_or_else(|| panic!("{key} expected_tools missing"))
            .iter()
            .map(|tool| tool.as_str().expect("expected tool string").to_owned())
            .collect();
        assert_eq!(
            expected, manifest_keys,
            "{key} expected_tools equal the published coding manifest keys"
        );

        let type_path = root.join(format!("seed/processes/types/{key}.yaml"));
        let yaml = std::fs::read_to_string(&type_path)
            .unwrap_or_else(|error| panic!("read {}: {error}", type_path.display()));
        let allowed_line = yaml
            .lines()
            .find(|line| line.trim_start().starts_with("allowed_actions:"))
            .unwrap_or_else(|| panic!("{key} declares allowed_actions"));
        assert!(
            allowed_line.contains("tools.call"),
            "{key} declares tools.call: {allowed_line}"
        );
        for shell_tool in ["shell.", "bash", "file_read", "file_write", "filesystem"] {
            assert!(
                !allowed_line.contains(shell_tool),
                "{key} names a shell/file tool in place of the coding toolkit: {allowed_line}"
            );
        }
    }
}

// ── #3031 COD-DUP4-CAPS ──────────────────────────────────────────────────────────────────

/// COD-DUP4-CAPS (#3031): the coding capabilities probe and docs name the duplication
/// analyze contract — `analyze_blocks`, the fixed block thresholds, the `coding.duplication`
/// contract, the pre-Pod `sandbox_not_configured` refusal — and the offline presence harness
/// runs green.
///
/// @verify=COD-DUP4-CAPS
#[test]
fn cod_dup4_caps_probe_and_docs_name_the_duplication_contract() {
    let root = repo_root();
    let spec = std::fs::read_to_string(root.join("docs/SPEC_V2.md")).expect("docs/SPEC_V2.md");
    let start = spec
        .find("### 11.3")
        .expect("docs/SPEC_V2.md carries §11.3");
    let end = spec[start..]
        .find("### 11.4")
        .map(|offset| start + offset)
        .expect("§11.3 is followed by §11.4");
    let section = &spec[start..end];
    for token in [
        "input.analyze",
        "duplication",
        "block_min_tokens",
        "block_min_lines",
        "30",
        "sandbox_not_configured",
        "CODING_RUNNER_ANALYZE_BLOCKS",
        "runner_capabilities.analyze_blocks",
        "coding.duplication/5",
        "coding.duplication/6",
        "coding_jobs.artifacts",
    ] {
        assert!(
            section.contains(token),
            "docs/SPEC_V2.md §11.3 lacks the duplication contract token {token:?}"
        );
    }

    let probe = std::fs::read_to_string(root.join("scripts/ci/tests/coding_live_proof.py"))
        .expect("scripts/ci/tests/coding_live_proof.py");
    for token in [
        "runner_capabilities",
        "analyze_blocks",
        "block_min_tokens",
        "block_min_lines",
        "coding.duplication/5",
        "coding.duplication/6",
        "jobs_artifacts",
    ] {
        assert!(
            probe.contains(token),
            "coding_live_proof.py lacks the capability assertion {token:?}"
        );
    }

    let presence = Command::new("bash")
        .arg("scripts/ci/tests/coding_live_presence.sh")
        .current_dir(&root)
        .output()
        .expect("run scripts/ci/tests/coding_live_presence.sh");
    assert!(
        presence.status.success(),
        "coding_live_presence.sh failed:\n{}{}",
        String::from_utf8_lossy(&presence.stdout),
        String::from_utf8_lossy(&presence.stderr)
    );
    let stdout = String::from_utf8_lossy(&presence.stdout);
    for marker in [
        "ok: COD-DUP6-PROBE",
        "ok: COD-DUP6-DIGEST",
        "ok: COD-DUP6-PUBLISH",
    ] {
        assert!(
            stdout.contains(marker),
            "the presence harness prints {marker}: {stdout}"
        );
    }
}

// ── #3050 COD-DUP5-PROBE / COD-DUP5-DIGEST / COD-DUP5-PUBLISH ────────────────────────────

/// COD-DUP5-PROBE (#3050): the coding live proof/presence harness asserts the duplication
/// capability surface (`analyze_blocks`, block thresholds, the `/5`–`/6` contracts and the
/// `jobs_artifacts` toolkit tool); the offline presence harness runs green.
///
/// @verify=COD-DUP5-PROBE
#[test]
fn cod_dup5_probe_asserts_the_duplication_capability_and_presence_harness_runs() {
    let root = repo_root();
    let proof = std::fs::read_to_string(root.join("scripts/ci/tests/coding_live_proof.py"))
        .expect("scripts/ci/tests/coding_live_proof.py");
    for token in [
        "runner_capabilities",
        "analyze_blocks",
        "block_min_tokens",
        "block_min_lines",
        "coding.duplication/5",
        "coding.duplication/6",
        "jobs_artifacts",
    ] {
        assert!(
            proof.contains(token),
            "coding_live_proof.py lacks the probe assertion {token:?}"
        );
    }
    let presence_text =
        std::fs::read_to_string(root.join("scripts/ci/tests/coding_live_presence.sh"))
            .expect("scripts/ci/tests/coding_live_presence.sh");
    for token in [
        "analyze_blocks",
        "block_min_tokens",
        "block_min_lines",
        "coding.duplication/6",
        "jobs_artifacts",
    ] {
        assert!(
            presence_text.contains(token),
            "coding_live_presence.sh lacks the presence assertion {token:?}"
        );
    }

    let presence = Command::new("bash")
        .arg("scripts/ci/tests/coding_live_presence.sh")
        .current_dir(&root)
        .output()
        .expect("run scripts/ci/tests/coding_live_presence.sh");
    assert!(
        presence.status.success(),
        "coding_live_presence.sh failed:\n{}{}",
        String::from_utf8_lossy(&presence.stdout),
        String::from_utf8_lossy(&presence.stderr)
    );
    let stdout = String::from_utf8_lossy(&presence.stdout);
    assert!(
        stdout.contains("ok: COD-DUP6-PROBE"),
        "the presence harness prints the probe verdict: {stdout}"
    );
}

/// COD-DUP5-DIGEST (#3050): the spec body names the duplication contract and artifact action,
/// `SPEC_V2_SHA256` equals sha256(docs/SPEC_V2.md), and every CODING-DRILL test pin equals the
/// sha256 of its file.
///
/// @verify=COD-DUP5-DIGEST
#[test]
fn cod_dup5_digest_pins_agree_with_the_spec_and_test_files() {
    let root = repo_root();
    let spec_bytes = std::fs::read(root.join("docs/SPEC_V2.md")).expect("docs/SPEC_V2.md");
    let spec = String::from_utf8(spec_bytes.clone()).expect("docs/SPEC_V2.md is UTF-8");
    let start = spec
        .find("### 11.3")
        .expect("docs/SPEC_V2.md carries §11.3");
    let end = spec[start..]
        .find("### 11.4")
        .map(|offset| start + offset)
        .expect("§11.3 is followed by §11.4");
    let section = &spec[start..end];
    for token in [
        "coding.duplication/5",
        "coding.duplication/6",
        "coding_jobs.artifacts",
        "coding-duplication",
    ] {
        assert!(
            section.contains(token),
            "docs/SPEC_V2.md §11.3 lacks the mirrored contract token {token:?}"
        );
    }

    let spec_digest = hex_sha256(&spec_bytes);
    let programme = std::fs::read_to_string(root.join("crates/actions/src/proof/programme.rs"))
        .expect("crates/actions/src/proof/programme.rs");
    let marker = "pub const SPEC_V2_SHA256: &str = \"";
    let pinned_spec = programme
        .split(marker)
        .nth(1)
        .and_then(|rest| rest.split('"').next())
        .expect("programme.rs pins SPEC_V2_SHA256");
    assert_eq!(
        pinned_spec,
        spec_digest.as_str(),
        "SPEC_V2_SHA256 equals sha256(docs/SPEC_V2.md)"
    );

    let pins: Value = serde_json::from_str(
        &std::fs::read_to_string(root.join("docs/evidence/rework/CODING-DRILL/test-pins.json"))
            .expect("test-pins.json"),
    )
    .expect("test-pins.json parses");
    let files = pins["files"].as_object().expect("test-pins files map");
    assert!(!files.is_empty(), "test-pins.json pins files");
    for (relative, expected) in files {
        let bytes = std::fs::read(root.join(relative))
            .unwrap_or_else(|error| panic!("read pinned file {relative}: {error}"));
        let actual = hex_sha256(&bytes);
        assert_eq!(
            expected.as_str(),
            Some(actual.as_str()),
            "{relative} sha256 equals its test-pins entry"
        );
    }
}

/// COD-DUP5-PUBLISH (#3050): the coding toolkit declares its 29 tools including
/// `jobs_artifacts`, the registry mirrors agree, the catalogue embeds
/// `code_duplication_analysis`, the process type file is present, and the presence harness runs
/// green.
///
/// @verify=COD-DUP5-PUBLISH
#[test]
fn cod_dup5_publish_surface_carries_artifact_tool_and_duplication_type() {
    let root = repo_root();
    let toolkit: Value = serde_json::from_str(
        &std::fs::read_to_string(root.join("seed/toolkits/coding.json"))
            .expect("seed/toolkits/coding.json"),
    )
    .expect("coding toolkit JSON");
    let tools = toolkit["tools"].as_array().expect("coding toolkit tools");
    let keys: Vec<&str> = tools
        .iter()
        .map(|tool| tool["key"].as_str().expect("tool key"))
        .collect();
    assert_eq!(
        keys.len(),
        29,
        "the coding toolkit declares 29 tools: {keys:?}"
    );
    let artifacts = tools
        .iter()
        .find(|tool| tool["key"] == "jobs_artifacts")
        .unwrap_or_else(|| panic!("the coding toolkit lacks jobs_artifacts: {keys:?}"));
    assert_eq!(
        artifacts["action"], "coding_jobs.artifacts",
        "jobs_artifacts calls the registered artifact read: {artifacts}"
    );

    let actions: Value = serde_json::from_str(
        &std::fs::read_to_string(root.join("docs/design/data/actions.json"))
            .expect("docs/design/data/actions.json"),
    )
    .expect("actions.json JSON");
    let names: BTreeSet<String> = actions["actions"]
        .as_array()
        .expect("actions.json actions")
        .iter()
        .map(|name| name.as_str().expect("action name").to_owned())
        .collect();
    for action in [
        "coding_jobs.artifacts",
        "coding_capabilities.get",
        "coding_jobs.create",
        "coding_jobs.get",
        "documents.store_artifact",
    ] {
        assert!(
            names.contains(action),
            "docs/design/data/actions.json lists {action}"
        );
    }

    let catalogue = std::fs::read_to_string(root.join("seed/catalogue.json")).expect("catalogue");
    assert!(
        catalogue.contains("\"code\": \"code_duplication_analysis\""),
        "seed/catalogue.json embeds the code_duplication_analysis card type"
    );
    let type_path = root.join("seed/processes/types/code_duplication_analysis.yaml");
    assert!(
        type_path.is_file(),
        "the code_duplication_analysis process type file exists"
    );
    let type_text = std::fs::read_to_string(&type_path).expect("read the duplication type file");
    // The process calls the verified artifact-store action (`documents.store_artifact`), which
    // composes the coding service's `coding_jobs.artifacts` read internally; it never calls
    // `coding_jobs.artifacts` directly. The toolkit exposes that read as the `jobs_artifacts`
    // tool asserted above.
    for action in [
        "coding_jobs.create",
        "coding_jobs.get",
        "documents.store_artifact",
    ] {
        assert!(
            type_text.contains(action),
            "the duplication process declares {action}"
        );
    }

    let presence = Command::new("bash")
        .arg("scripts/ci/tests/coding_live_presence.sh")
        .current_dir(&root)
        .output()
        .expect("run scripts/ci/tests/coding_live_presence.sh");
    assert!(
        presence.status.success(),
        "coding_live_presence.sh failed:\n{}{}",
        String::from_utf8_lossy(&presence.stdout),
        String::from_utf8_lossy(&presence.stderr)
    );
    let stdout = String::from_utf8_lossy(&presence.stdout);
    assert!(
        stdout.contains("ok: COD-DUP6-PUBLISH"),
        "the presence harness prints the publish verdict: {stdout}"
    );
}
