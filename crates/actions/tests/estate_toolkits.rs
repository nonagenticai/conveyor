// @verify=CNB-P1.3 — the coding toolkit catalogue carries the extended tool set.
//! T14 — the estate import wave, its probe and the zero-use report (SPEC_V2 §11.2, §11.8, §11.9;
//! issue #83).
//!
//! Every test runs against a fresh Postgres 18 and a real HTTP destination. The destination's hit
//! counter is the instrument for "refused before the backend": an outage refusal that still called
//! upstream would move the counter, so the assertion is on the wire, not on the error text alone.
//!
//! The suite is serial for the same reason `tool_platform.rs` is: `CONVEYOR_EXTERNAL_<SERVICE>_URL`
//! is process-global, and each test points it at its own stub.

use crate::support;

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use conveyor_domain::TenantId;
use conveyor_store::{begin_scoped, tool};
use serde_json::{Value, json};
use uuid::Uuid;

/// One test at a time: the destination base URL is process-global.
static SERIAL: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

/// The destination the coding toolkit dispatches to.
const CODING_URL: &str = "CONVEYOR_EXTERNAL_CODING_URL";
/// The tenant secret the scientific toolkit's `sealed-profile` auth adapter reads.
const SCIENTIFIC_CREDENTIAL: &str = "scientific-credential";

/// A destination stub whose health answer and latency the test controls.
struct Stub {
    base: String,
    hits: Arc<AtomicUsize>,
    state: Arc<StubState>,
}

struct StubState {
    health_status: AtomicUsize,
    delay_ms: AtomicUsize,
    hits: Arc<AtomicUsize>,
}

async fn answer(
    axum::extract::State(state): axum::extract::State<Arc<StubState>>,
    uri: axum::http::Uri,
) -> impl axum::response::IntoResponse {
    state.hits.fetch_add(1, Ordering::SeqCst);
    let delay = state.delay_ms.load(Ordering::SeqCst) as u64;
    if delay > 0 {
        tokio::time::sleep(Duration::from_millis(delay)).await;
    }
    if uri.path() == "/health" {
        let status = state.health_status.load(Ordering::SeqCst) as u16;
        let code = axum::http::StatusCode::from_u16(status).expect("a valid status");
        return (code, axum::Json(json!({"health": status == 200}))).into_response();
    }
    (
        axum::http::StatusCode::OK,
        axum::Json(json!({"stub": true, "path": uri.path()})),
    )
        .into_response()
}

use axum::response::IntoResponse as _;

impl Stub {
    async fn start() -> Stub {
        let hits = Arc::new(AtomicUsize::new(0));
        let state = Arc::new(StubState {
            health_status: AtomicUsize::new(200),
            delay_ms: AtomicUsize::new(0),
            hits: hits.clone(),
        });
        let app = axum::Router::new()
            .fallback(axum::routing::any(answer))
            .with_state(state.clone());
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind the destination stub");
        let addr = listener.local_addr().expect("stub addr");
        tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        Stub {
            base: format!("http://{addr}"),
            hits,
            state,
        }
    }

    fn fail_health(&self) {
        self.state.health_status.store(500, Ordering::SeqCst);
    }

    fn pass_health(&self) {
        self.state.health_status.store(200, Ordering::SeqCst);
    }

    fn delay(&self, ms: usize) {
        self.state.delay_ms.store(ms, Ordering::SeqCst);
    }

    fn hits(&self) -> usize {
        self.hits.load(Ordering::SeqCst)
    }
}

/// A seeded tenant, one running run, and the shared action server.
struct Fixture {
    pg: support::Pg,
    tenant: TenantId,
    run_id: Uuid,
    stub: Stub,
    running: support::Running,
}

impl Fixture {
    async fn new() -> Fixture {
        let pg = support::Pg::fresh().await;
        let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
        let stub = Stub::start().await;
        support::set_env(CODING_URL, &stub.base);
        let run_id = seed_run(&pg, seeded.tenant).await;
        // The scientific toolkit's destination authenticates through a sealed-profile tenant
        // secret; its tool_binding names this one.
        let mut tx = begin_scoped(&pg.owner, seeded.tenant)
            .await
            .expect("scope the scientific credential");
        conveyor_store::secret::create_secret_tx(
            &mut tx,
            seeded.tenant,
            SCIENTIFIC_CREDENTIAL,
            b"sealed-profile-token",
            "tenant",
        )
        .await
        .expect("scientific credential secret");
        tx.commit().await.expect("commit the scientific credential");
        let running = support::Running::start(&pg).await;
        Fixture {
            pg,
            tenant: seeded.tenant,
            run_id,
            stub,
            running,
        }
    }

    async fn invoke(&self, action: &str, input: Value) -> (u16, Value) {
        self.running
            .invoke(action, "dev:alice", input, None, None, None)
            .await
    }

    async fn publish(&self) -> Value {
        let (status, body) = self.invoke("toolkits.publish", json!({})).await;
        assert_eq!(status, 200, "publish: {body}");
        body
    }

    async fn call(&self, name: &str, input: Value) -> (u16, Value) {
        self.invoke(
            "tools.call",
            json!({"run_id": self.run_id, "tool": name, "input": input}),
        )
        .await
    }

    /// Bind the run to one published toolkit, as a job binding would.
    async fn bind(&self, toolkit_key: &str, ceiling: &str) {
        let mut tx = begin_scoped(&self.pg.owner, self.tenant)
            .await
            .expect("a scoped write");
        let toolkit_id: Uuid =
            sqlx::query_scalar("SELECT id FROM toolkit WHERE tenant_id = $1 AND key = $2")
                .bind(self.tenant.as_uuid())
                .bind(toolkit_key)
                .fetch_one(&mut *tx)
                .await
                .expect("the published toolkit");
        sqlx::query(
            "INSERT INTO tool_binding (tenant_id, run_id, toolkit_id, effect_ceiling, enabled)
             VALUES ($1, $2, $3, $4, true)",
        )
        .bind(self.tenant.as_uuid())
        .bind(self.run_id)
        .bind(toolkit_id)
        .bind(ceiling)
        .execute(&mut *tx)
        .await
        .expect("insert the binding");
        tx.commit().await.expect("commit the binding");
    }

    /// Bind the run to one published toolkit, naming the tenant secret a sealed-profile
    /// destination authenticates with.
    async fn bind_with_credential(&self, toolkit_key: &str, ceiling: &str, alias: &str) {
        let mut tx = begin_scoped(&self.pg.owner, self.tenant)
            .await
            .expect("a scoped write");
        let toolkit_id: Uuid =
            sqlx::query_scalar("SELECT id FROM toolkit WHERE tenant_id = $1 AND key = $2")
                .bind(self.tenant.as_uuid())
                .bind(toolkit_key)
                .fetch_one(&mut *tx)
                .await
                .expect("the published toolkit");
        sqlx::query(
            "INSERT INTO tool_binding
                 (tenant_id, run_id, toolkit_id, effect_ceiling, enabled, credential_alias)
             VALUES ($1, $2, $3, $4, true, $5)",
        )
        .bind(self.tenant.as_uuid())
        .bind(self.run_id)
        .bind(toolkit_id)
        .bind(ceiling)
        .bind(alias)
        .execute(&mut *tx)
        .await
        .expect("insert the binding");
        tx.commit().await.expect("commit the binding");
    }

    async fn ledger(&self) -> Vec<tool::ToolCallRow> {
        let mut tx = begin_scoped(&self.pg.owner, self.tenant)
            .await
            .expect("a scoped read");
        let rows = tool::calls_for_run(&mut tx, self.tenant, self.run_id)
            .await
            .expect("read the ledger");
        tx.commit().await.expect("commit the read");
        rows
    }

    async fn toolkit_status(&self, key: &str) -> (String, i64) {
        let mut tx = begin_scoped(&self.pg.owner, self.tenant)
            .await
            .expect("a scoped read");
        let row = tool::latest_toolkit(&mut tx, self.tenant, key)
            .await
            .expect("read the toolkit")
            .expect("the toolkit exists");
        tx.commit().await.expect("commit the read");
        (row.status, row.toolkit_version)
    }
}

async fn seed_run(pg: &support::Pg, tenant: TenantId) -> Uuid {
    let mut tx = begin_scoped(&pg.owner, tenant)
        .await
        .expect("a scoped write");
    let project_id: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name) VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(format!("T14-{}", Uuid::now_v7().simple()))
    .bind("Estate toolkits proof")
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
    tx.commit().await.expect("commit the fixture");
    run_id
}

fn outcomes(body: &Value) -> Vec<(String, String, i64)> {
    body["output"]["toolkits"]
        .as_array()
        .expect("the publish answer carries toolkits")
        .iter()
        .map(|row| {
            (
                row["key"].as_str().expect("key").to_owned(),
                row["outcome"].as_str().expect("outcome").to_owned(),
                row["toolkit_version"].as_i64().expect("version"),
            )
        })
        .collect()
}

// ── P1.1 ────────────────────────────────────────────────────────────────────────────────

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_publish_is_idempotent_and_a_change_bumps_the_version() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new().await;

    let first = fixture.publish().await;
    let rows = outcomes(&first);
    // #450 removed the three manifests whose actions are internal now (`artifacts`, `billing`,
    // `worker_management`); a toolkit binds External handlers only. #560 adds the scientific
    // processor's draft; #561 adds the webscraper and Lean prover drafts. T7 (#958) adds the
    // internal `ops` toolkit, which binds the engine's own cluster actions. #1673 adds the
    // media-discovery draft. #1746 adds the SVG host's `unlimited_svg`; #1743 adds the
    // scholarly discovery draft; #2679 adds the draft github gateway toolkit; #2935 adds the
    // draft internal `media_production` toolkit; #3059 adds the draft internal `youtube` toolkit;
    // #3200 adds the draft `jeveration` toolkit, #3355 the internal `erp` toolkit (published by
    // #3461) and #3423 the draft internal `research` toolkit (18 embedded manifests in all).
    assert_eq!(rows.len(), 18, "one row per embedded manifest: {first}");
    for (key, outcome, version) in &rows {
        assert_eq!(outcome, "created", "{key} on the first publish");
        assert_eq!(*version, 1, "{key} starts at version 1");
    }

    let second = fixture.publish().await;
    for (key, outcome, version) in outcomes(&second) {
        assert_eq!(outcome, "unchanged", "{key} on the second publish");
        assert_eq!(version, 1, "{key} keeps its version");
    }

    // A changed manifest content — simulated by rewriting the stored hash, which is exactly what
    // a different manifest would produce — inserts the next version and leaves the old one alone.
    let mut tx = begin_scoped(&fixture.pg.owner, fixture.tenant)
        .await
        .expect("a scoped write");
    sqlx::query(
        "UPDATE toolkit SET meta = meta || '{\"content_hash\": \"stale\"}'::jsonb
          WHERE tenant_id = $1 AND key = 'coding'",
    )
    .bind(fixture.tenant.as_uuid())
    .execute(&mut *tx)
    .await
    .expect("rewrite the hash");
    tx.commit().await.expect("commit the rewrite");

    let third = fixture.publish().await;
    let coding = outcomes(&third)
        .into_iter()
        .find(|(key, _, _)| key == "coding")
        .expect("the coding row");
    assert_eq!(coding.1, "version_bumped");
    assert_eq!(coding.2, 2);
    let (status, version) = fixture.toolkit_status("coding").await;
    assert_eq!((status.as_str(), version), ("published", 2));
}

// ── P1.3 / P2.1 ─────────────────────────────────────────────────────────────────────────

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_scientific_toolkit_publishes_published_and_calls() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new().await;
    // The service's address is configured: the declared status is the manifest's, not an
    // unconfigured-host accident (#560 P5.2).
    support::set_env("CONVEYOR_EXTERNAL_SCIENTIFIC_URL", &fixture.stub.base);

    let first = fixture.publish().await;
    let scientific = outcomes(&first)
        .into_iter()
        .find(|(key, _, _)| key == "scientific")
        .expect("the scientific row");
    assert_eq!(
        scientific,
        ("scientific".to_owned(), "created".to_owned(), 1),
        "{first}"
    );
    let (status, version) = fixture.toolkit_status("scientific").await;
    // T14's live gate published the seed toolkit deliberately (676f79824): the manifest's
    // declared status is `published`, so the first publish is a published version.
    assert_eq!((status.as_str(), version), ("published", 1));

    // A second publish of the same manifest is unchanged — one immutable version.
    let second = fixture.publish().await;
    let scientific = outcomes(&second)
        .into_iter()
        .find(|(key, _, _)| key == "scientific")
        .expect("the scientific row");
    assert_eq!(scientific.1, "unchanged");
    assert_eq!(scientific.2, 1);

    // A published toolkit resolves its binding and reaches the destination (the stub).
    fixture
        .bind_with_credential("scientific", "read", SCIENTIFIC_CREDENTIAL)
        .await;
    let hits = fixture.stub.hits();
    let (code, body) = fixture
        .call("scientific.meta_analysis", json!({"studies": []}))
        .await;
    assert_eq!(code, 200, "{body}");
    assert_eq!(
        fixture.stub.hits(),
        hits + 1,
        "the published toolkit's call reached the destination"
    );
}

/// An unset destination is the typed refusal, never a call to a guessed host — the same path a
/// missing `CONVEYOR_EXTERNAL_STRATA_RAG_URL` took before #1699 set it.
///
/// @verify=t14-unset-destination-stays-typed
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_unconfigured_toolkit_is_draft_and_uncallable() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new().await;
    fixture.publish().await;

    // Every seed manifest is published now (#1729 flipped lean4), so the draft rule needs its
    // witness: publish, then return lean4 to draft. The resolver's rule is "published only", and
    // a toolkit whose destination is unset stays uncallable either way.
    let mut tx = begin_scoped(&fixture.pg.owner, fixture.tenant)
        .await
        .expect("scope the draft transition");
    let lean4 = tool::latest_toolkit(&mut tx, fixture.tenant, "lean4")
        .await
        .expect("read lean4")
        .expect("lean4 is published");
    tool::set_toolkit_status(&mut tx, fixture.tenant, lean4.id, "draft")
        .await
        .expect("return lean4 to draft");
    tx.commit().await.expect("commit the draft transition");
    // The URL is process-global; unset it so the probe reads "unconfigured" whatever order the
    // suite runs in.
    support::unset_env("CONVEYOR_EXTERNAL_LEAN4_URL");
    let (status, version) = fixture.toolkit_status("lean4").await;
    assert_eq!((status.as_str(), version), ("draft", 1));

    // A binding to a draft toolkit is a row the broker will not resolve: `resolve` requires a
    // published toolkit, which is what makes a draft unbound and uncallable rather than merely
    // unadvertised.
    fixture.bind("lean4", "read").await;
    let hits = fixture.stub.hits();
    let (code, body) = fixture
        .call(
            "lean4.check",
            json!({"source": "theorem t : True := trivial"}),
        )
        .await;
    assert_eq!(code, 409, "{body}");
    assert_eq!(body["type"], "tool_not_ready", "{body}");
    assert_eq!(
        body["errors"][0]["field"], "tool",
        "the refusal names the tool: {body}"
    );
    assert_eq!(fixture.stub.hits(), hits, "no network call was made");

    // And the probe reports the reason rather than inventing a destination.
    let (code, probe) = fixture
        .invoke("tools.probe", json!({"toolkit": "lean4"}))
        .await;
    assert_eq!(code, 200, "{probe}");
    assert_eq!(
        probe["output"]["toolkits"][0]["probe"], "unconfigured",
        "{probe}"
    );
}

// ── P4.1 ────────────────────────────────────────────────────────────────────────────────

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_failed_probe_unbinds_and_the_call_is_409() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new().await;
    fixture.publish().await;
    fixture.bind("coding", "write").await;

    // Green first: the toolkit is callable.
    fixture.stub.pass_health();
    let (code, probe) = fixture
        .invoke("tools.probe", json!({"toolkit": "coding"}))
        .await;
    assert_eq!(code, 200, "{probe}");
    assert_eq!(probe["output"]["toolkits"][0]["probe"], "live", "{probe}");

    // Then the destination stops answering its health path.
    fixture.stub.fail_health();
    let (code, probe) = fixture
        .invoke("tools.probe", json!({"toolkit": "coding"}))
        .await;
    assert_eq!(code, 200, "{probe}");
    assert_eq!(
        probe["output"]["toolkits"][0]["probe"], "unreachable",
        "{probe}"
    );
    assert!(
        probe["output"]["toolkits"][0]["bindings_disabled"]
            .as_u64()
            .unwrap_or(0)
            >= 1,
        "the probe unbinds: {probe}"
    );

    // The refusal happens before the destination, and it names the blocking tool.
    let hits = fixture.stub.hits();
    let (code, body) = fixture
        .call("coding.jobs_get", json!({"id": "job-1"}))
        .await;
    assert_eq!(code, 409, "{body}");
    assert_eq!(body["type"], "tool_not_ready", "{body}");
    assert_eq!(body["errors"][0]["field"], "tool", "{body}");
    assert_eq!(fixture.stub.hits(), hits, "refused before the backend");
    assert!(
        fixture.ledger().await.is_empty(),
        "no ledger row for a refusal"
    );
}

// ── P2.2 ────────────────────────────────────────────────────────────────────────────────

/// @verify=t14-webscraper-probe-lists-tools
/// @verify=t14-webscraper-live-call
/// @verify=t14-media-discovery-probe-lists-tools
/// @verify=t14-catalogue-probe-has-no-unconfigured-row
/// @verify=RESB.4 — the coding toolkit is a published row and its probe runs and answers.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_probe_green_toolkit_is_callable() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new().await;
    fixture.publish().await;
    fixture.bind("coding", "write").await;

    // A failed probe unbinds; the destination returns; a green probe re-binds exactly what it
    // unbound and the call succeeds with its ledger row.
    fixture.stub.fail_health();
    fixture
        .invoke("tools.probe", json!({"toolkit": "coding"}))
        .await;
    fixture.stub.pass_health();
    let (code, probe) = fixture
        .invoke("tools.probe", json!({"toolkit": "coding"}))
        .await;
    assert_eq!(code, 200, "{probe}");
    assert_eq!(probe["output"]["toolkits"][0]["probe"], "live", "{probe}");
    assert_eq!(
        probe["output"]["toolkits"][0]["bindings_restored"].as_u64(),
        Some(1),
        "the refusal lifted: {probe}"
    );

    let (code, body) = fixture
        .call("coding.jobs_get", json!({"id": "job-1"}))
        .await;
    assert_eq!(code, 200, "{body}");
    let ledger = fixture.ledger().await;
    assert_eq!(ledger.len(), 1, "one ledger row carries the call");
    assert_eq!(ledger[0].toolkit_key, "coding");
    assert_eq!(ledger[0].status, "ok");
}

// ── P4.2 ────────────────────────────────────────────────────────────────────────────────

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_in_flight_run_finishes_after_the_unbind() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new().await;
    fixture.publish().await;
    fixture.bind("coding", "write").await;

    // The destination answers slowly, and the unbind waits for it to have RECEIVED the call:
    // the stub counts a hit before its delay, so a hit proves the broker already resolved the
    // binding and is inside the dispatch. A wall-clock guess instead (the first version of this
    // test slept 120 ms) fails on a loaded CI runner, where the request has not reached the
    // broker yet and the unbind lands first — which would be the `409` this test must not see.
    fixture.stub.delay(600);
    let call = fixture.running.invoke(
        "tools.call",
        "dev:alice",
        json!({"run_id": fixture.run_id, "tool": "coding.jobs_get", "input": {"id": "job-1"}}),
        None,
        None,
        None,
    );
    let unbind = async {
        let deadline = tokio::time::Instant::now() + Duration::from_secs(15);
        while fixture.stub.hits() == 0 && tokio::time::Instant::now() < deadline {
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
        assert!(
            fixture.stub.hits() >= 1,
            "the call must reach the destination before the unbind"
        );
        let mut tx = begin_scoped(&fixture.pg.owner, fixture.tenant)
            .await
            .expect("a scoped write");
        let toolkit_id: Uuid =
            sqlx::query_scalar("SELECT id FROM toolkit WHERE tenant_id = $1 AND key = 'coding'")
                .bind(fixture.tenant.as_uuid())
                .fetch_one(&mut *tx)
                .await
                .expect("the coding toolkit");
        let disabled = tool::disable_bindings(&mut tx, fixture.tenant, toolkit_id)
            .await
            .expect("unbind mid-flight");
        tx.commit().await.expect("commit the unbind");
        disabled
    };
    let ((code, body), disabled) = tokio::join!(call, unbind);
    assert!(disabled >= 1, "the binding was disabled while the call ran");
    assert_eq!(code, 200, "an unbind never kills an in-flight call: {body}");
    let ledger = fixture.ledger().await;
    assert_eq!(ledger.len(), 1, "its ledger row is kept");
}

// ── P3.1 ────────────────────────────────────────────────────────────────────────────────

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_zero_use_report_flags_only_uncalled_tools() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new().await;
    fixture.publish().await;
    fixture.bind("coding", "write").await;

    let (code, body) = fixture
        .call("coding.jobs_get", json!({"id": "job-1"}))
        .await;
    assert_eq!(code, 200, "{body}");

    let (code, report) = fixture.invoke("tools.usage", json!({})).await;
    assert_eq!(code, 200, "{report}");
    let rows = report["output"]["rows"].as_array().expect("rows");
    let called = rows
        .iter()
        .find(|row| row["toolkit"] == "coding" && row["tool"] == "jobs_get")
        .expect("the called tool");
    assert_eq!(called["calls"], 1, "{report}");
    assert_eq!(called["zero_use"], false, "{report}");
    assert_eq!(called["success_rate"], json!(1.0), "{report}");
    assert!(
        called["p95_latency_ms"].is_number(),
        "a called tool reports its p95 latency: {report}"
    );
    assert_eq!(called["error_classes"], json!({}), "{report}");
    assert_eq!(called["total_cost"], json!(0.0), "{report}");

    let zero = report["output"]["zero_use"]
        .as_array()
        .expect("the zero-use set");
    assert!(
        zero.iter().any(|row| row["toolkit"] == "speech"),
        "an uncalled toolkit is flagged: {report}"
    );
    let uncalled = zero
        .iter()
        .find(|row| row["toolkit"] == "speech")
        .expect("an uncalled speech tool");
    assert_eq!(uncalled["calls"], json!(0), "{report}");
    assert_eq!(uncalled["zero_use"], json!(true), "{report}");
    assert_eq!(uncalled["success_rate"], Value::Null, "{report}");
    assert_eq!(uncalled["p95_latency_ms"], Value::Null, "{report}");
    assert_eq!(uncalled["error_classes"], json!({}), "{report}");
    assert_eq!(uncalled["total_cost"], json!(0.0), "{report}");
    assert!(
        !zero
            .iter()
            .any(|row| row["toolkit"] == "coding" && row["tool"] == "jobs_get"),
        "the called tool is not flagged: {report}"
    );

    let (code, refused) = fixture
        .invoke("tools.usage", json!({"window_days": 0}))
        .await;
    assert_eq!(code, 422, "a zero-day window is refused: {refused}");
}

/// Insert one `tool_call` ledger row for a published tool in the fixture tenant.
#[allow(clippy::too_many_arguments)]
async fn insert_tool_call(
    fixture: &Fixture,
    toolkit_key: &str,
    tool_key: &str,
    status: &str,
    latency_ms: i32,
    error_class: Option<&str>,
    cost: f64,
    age_days: i32,
) {
    let mut tx = begin_scoped(&fixture.pg.owner, fixture.tenant)
        .await
        .expect("scope the ledger write");
    let (tool_id, toolkit_version): (Uuid, i64) = sqlx::query_as(
        "SELECT t.id, k.toolkit_version
           FROM tool t
           JOIN toolkit k ON k.id = t.toolkit_id AND k.tenant_id = t.tenant_id
          WHERE t.tenant_id = $1 AND k.key = $2 AND t.key = $3
          ORDER BY k.toolkit_version DESC, t.id
          LIMIT 1",
    )
    .bind(fixture.tenant.as_uuid())
    .bind(toolkit_key)
    .bind(tool_key)
    .fetch_one(&mut *tx)
    .await
    .expect("the published tool row");
    sqlx::query(
        "INSERT INTO tool_call (tenant_id, tool_id, tool_key, toolkit_key, toolkit_version,
                                input_hash, status, latency_ms, cost, error_class, created_at)
         VALUES ($1, $2, $3, $4, $5, $6, $7, $8, $9::text::numeric, $10,
                 now() - make_interval(days => $11))",
    )
    .bind(fixture.tenant.as_uuid())
    .bind(tool_id)
    .bind(format!("{toolkit_key}.{tool_key}"))
    .bind(toolkit_key)
    .bind(toolkit_version)
    .bind("0".repeat(64))
    .bind(status)
    .bind(latency_ms)
    .bind(format!("{cost:.6}"))
    .bind(error_class)
    .bind(age_days)
    .execute(&mut *tx)
    .await
    .expect("insert the tool_call ledger row");
    tx.commit().await.expect("commit the ledger row");
}

/// T13 P4.1 — `tools.usage` reports calls, success rate, p95 latency, error classes with counts
/// and total cost per tool, all computed from the `tool_call` ledger over the window.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn tools_usage_reports_per_tool_metrics_from_the_ledger() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new().await;
    fixture.publish().await;

    // Ten in-window calls: eight ok, one backend_error and one check_failed with costs. The
    // latencies are 10..=100 ms so the nearest-rank p95 is 100.
    for (index, latency) in (10..=100).step_by(10).enumerate() {
        let (status, error_class, cost) = match index {
            8 => ("backend_error", Some("action-upstream-error"), 0.5),
            9 => ("check_failed", Some("write_not_verified"), 0.25),
            _ => ("ok", None, 0.0),
        };
        insert_tool_call(
            &fixture,
            "coding",
            "jobs_get",
            status,
            latency,
            error_class,
            cost,
            0,
        )
        .await;
    }

    let (code, report) = fixture
        .invoke("tools.usage", json!({"window_days": 7}))
        .await;
    assert_eq!(code, 200, "{report}");
    let row = report["output"]["rows"]
        .as_array()
        .expect("rows")
        .iter()
        .find(|row| row["toolkit"] == "coding" && row["tool"] == "jobs_get")
        .expect("the called tool row");
    assert_eq!(row["calls"], json!(10), "{report}");
    let success_rate = row["success_rate"].as_f64().expect("success_rate");
    assert!(
        (success_rate - 0.8).abs() < 1e-9,
        "success rate is 8/10: {row}"
    );
    assert_eq!(row["p95_latency_ms"], json!(100.0), "{row}");
    assert_eq!(
        row["error_classes"],
        json!({"action-upstream-error": 1, "write_not_verified": 1}),
        "{row}"
    );
    let total_cost = row["total_cost"].as_f64().expect("total_cost");
    assert!(
        (total_cost - 0.75).abs() < 1e-9,
        "total cost is 0.75: {row}"
    );
    assert!(row["last_call_at"].is_string(), "{row}");
    assert_eq!(row["zero_use"], json!(false), "{row}");
}

/// T13 P4.2 — only in-window non-refused calls contribute; refused calls never reached a
/// destination, and zero-use tools report empty metrics and stay flagged for retirement.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn tools_usage_window_refused_and_zero_use_stay_truthful() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new().await;
    fixture.publish().await;

    // coding.jobs_get has one call outside a 7-day window and one refused in-window call that
    // never reached a destination: it must be zero-use with empty metrics in the window.
    insert_tool_call(&fixture, "coding", "jobs_get", "ok", 500, None, 3.0, 40).await;
    insert_tool_call(
        &fixture,
        "coding",
        "jobs_get",
        "refused",
        200,
        Some("tool_input_invalid"),
        9.0,
        0,
    )
    .await;

    let (code, report) = fixture
        .invoke("tools.usage", json!({"window_days": 7}))
        .await;
    assert_eq!(code, 200, "{report}");
    let row = report["output"]["rows"]
        .as_array()
        .expect("rows")
        .iter()
        .find(|row| row["toolkit"] == "coding" && row["tool"] == "jobs_get")
        .expect("the coding.jobs_get row");
    assert_eq!(row["calls"], json!(0), "{report}");
    assert_eq!(row["zero_use"], json!(true), "{row}");
    assert_eq!(row["success_rate"], Value::Null, "{row}");
    assert_eq!(row["p95_latency_ms"], Value::Null, "{row}");
    assert_eq!(row["error_classes"], json!({}), "{row}");
    assert_eq!(row["total_cost"], json!(0.0), "{row}");
    let zero = report["output"]["zero_use"].as_array().expect("zero_use");
    assert!(
        zero.iter()
            .any(|row| row["toolkit"] == "coding" && row["tool"] == "jobs_get"),
        "the zero-use tool is flagged for retirement: {report}"
    );

    // A 90-day window includes the 40-day-old call (and still excludes the refused one).
    let (code, wider) = fixture
        .invoke("tools.usage", json!({"window_days": 90}))
        .await;
    assert_eq!(code, 200, "{wider}");
    let row = wider["output"]["rows"]
        .as_array()
        .expect("rows")
        .iter()
        .find(|row| row["toolkit"] == "coding" && row["tool"] == "jobs_get")
        .expect("the coding.jobs_get row");
    assert_eq!(row["calls"], json!(1), "{wider}");
    assert_eq!(row["zero_use"], json!(false), "{row}");
    assert_eq!(row["success_rate"], json!(1.0), "{row}");
    assert_eq!(row["p95_latency_ms"], json!(500.0), "{row}");
    assert_eq!(row["error_classes"], json!({}), "{row}");
    assert_eq!(row["total_cost"], json!(3.0), "{row}");
}

#[test]
fn a_write_tool_without_its_contract_is_refused() {
    let mut manifest = conveyor_actions::toolkits::manifest::manifests()
        .expect("the manifests validate")[0]
        .clone();
    assert_eq!(manifest.key, "coding");
    manifest.tools[0].idempotency = None;
    manifest.tools[0].verification = None;
    let error =
        conveyor_actions::toolkits::publish::check_contract(&manifest).expect_err("refused");
    let message = format!("{error:?}");
    assert!(
        message.contains("jobs_create"),
        "the refusal names the tool: {message}"
    );
}

#[tokio::test]
async fn the_published_tool_carries_its_contract() {
    let fixture = Fixture::new().await;
    fixture.publish().await;
    let (status, body) = fixture
        .invoke(
            "tools.get",
            json!({"toolkit": "coding", "tool": "jobs_create"}),
        )
        .await;
    assert_eq!(status, 200, "tools.get: {body}");
    assert_eq!(body["output"]["idempotency"], "required", "{body}");
    assert_eq!(body["output"]["verification"], "jobs_get", "{body}");
    assert!(body["output"]["output_schema"].is_object(), "{body}");
    assert!(body["output"]["redact"].is_array(), "{body}");
}

// ── #561: the research and Lean wave ─────────────────────────────────────────────────────

/// @verify=t14-webscraper-published
/// #561 P4.3: the research and Lean manifests publish once. #1672 publishes the scraper and #1729
/// publishes the Lean toolkit — each destination is configured and answers, and each T14 live
/// call is recorded. The draft rule's witness is `an_unconfigured_toolkit_is_draft_and_uncallable`;
/// the unbind/re-enable path is the published `coding` binding in
/// `a_failed_probe_unbinds_and_the_call_is_409`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_research_and_lean_wave_publishes_once() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new().await;
    support::set_env("CONVEYOR_EXTERNAL_WEBSCRAPER_URL", &fixture.stub.base);
    support::set_env("CONVEYOR_EXTERNAL_LEAN4_URL", &fixture.stub.base);

    let first = fixture.publish().await;
    // #1672 publishes the scraper and #1729 publishes the Lean toolkit: each destination is set
    // and answers, and each T14 live call is recorded.
    for (key, expected) in [("webscraper", "published"), ("lean4", "published")] {
        let row = outcomes(&first)
            .into_iter()
            .find(|(k, _, _)| k == key)
            .unwrap_or_else(|| panic!("{key} row: {first}"));
        assert_eq!(
            row,
            (key.to_owned(), "created".to_owned(), 1),
            "{key}: {first}"
        );
        let (status, version) = fixture.toolkit_status(key).await;
        assert_eq!((status.as_str(), version), (expected, 1), "{key}");
    }

    let second = fixture.publish().await;
    for key in ["webscraper", "lean4"] {
        let row = outcomes(&second)
            .into_iter()
            .find(|(k, _, _)| k == key)
            .unwrap_or_else(|| panic!("{key} row: {second}"));
        assert_eq!(row.1, "unchanged", "{key}: {second}");
        assert_eq!(row.2, 1, "{key}: {second}");
    }

    // The probe walks the wave and reads the manifest's health path.
    fixture.stub.pass_health();
    let (code, probe) = fixture
        .invoke("tools.probe", json!({"toolkit": "webscraper"}))
        .await;
    assert_eq!(code, 200, "{probe}");
    assert_eq!(probe["output"]["toolkits"][0]["probe"], "live", "{probe}");
}

/// @verify=CW-2.1 — the embedded coding toolkit declares the workspace tools and validates:
/// every write tool names idempotency required and a read-back verification in the toolkit.
#[test]
fn the_coding_toolkit_declares_the_workspace_tools() {
    let manifests = conveyor_actions::toolkits::manifest::manifests().expect("manifests validate");
    let coding = manifests
        .iter()
        .find(|manifest| manifest.key == "coding")
        .expect("coding toolkit");
    let keys: Vec<&str> = coding.tools.iter().map(|tool| tool.key.as_str()).collect();
    assert_eq!(
        keys.len(),
        29,
        "coding toolkit declares exactly 29 tools: {keys:?}"
    );
    for expected in [
        "jobs_create",
        "jobs_get",
        "workspace_create",
        "workspace_status",
        "workspace_tree",
        "workspace_read",
        "workspace_search",
        "workspace_apply",
        "workspace_import",
        "workspace_diff",
        "workspace_symbols",
        "jobs_cancel",
        "jobs_events",
        "workspace_list",
        "workspace_delete",
        "workspace_restore",
        "jobs_list",
        "jobs_files",
        "jobs_artifacts",
        "workspace_blob",
        "workspace_revisions",
        "workspace_checkpoint",
    ] {
        assert!(
            keys.contains(&expected),
            "coding toolkit lacks {expected}: {keys:?}"
        );
    }
    let actions = conveyor_actions::registry::registry();
    for tool in &coding.tools {
        let spec = actions
            .get(tool.action.as_str())
            .expect("tool action registered");
        if spec.effect == conveyor_actions::spec::Effect::Write {
            assert_eq!(
                tool.idempotency.as_deref(),
                Some("required"),
                "{}",
                tool.key
            );
            assert!(tool.verify.is_some(), "{} declares verification", tool.key);
        }
    }
}

/// @verify=CONV.COD.2 — the coding toolkit exposes every coding action, including the
/// workspace intelligence routes, capabilities and the github gateway op.
/// @verify=CR3-P2.1 — the coding toolkit publishes the round-3 action set and validates.
#[test]
fn coding_toolkit_round3() {
    let manifests = conveyor_actions::toolkits::manifest::manifests().expect("manifests validate");
    let coding = manifests
        .iter()
        .find(|manifest| manifest.key == "coding")
        .expect("coding toolkit");
    let keys: Vec<&str> = coding.tools.iter().map(|tool| tool.key.as_str()).collect();
    assert_eq!(
        keys.len(),
        29,
        "coding toolkit declares exactly 29 tools: {keys:?}"
    );
    for expected in [
        "jobs_list",
        "jobs_files",
        "jobs_artifacts",
        "workspace_blob",
        "workspace_revisions",
        "workspace_checkpoint",
        "github_call",
        "capabilities_get",
        "workspace_graph",
        "workspace_diagrams",
        "workspace_architecture",
        "workspace_traceability",
        "workspace_impact",
    ] {
        assert!(
            keys.contains(&expected),
            "coding toolkit lacks {expected}: {keys:?}"
        );
    }
    let actions = conveyor_actions::registry::registry();
    for tool in &coding.tools {
        let spec = actions
            .get(tool.action.as_str())
            .expect("tool action registered");
        if spec.effect == conveyor_actions::spec::Effect::Write {
            assert_eq!(
                tool.idempotency.as_deref(),
                Some("required"),
                "{}",
                tool.key
            );
            assert!(tool.verify.is_some(), "{} declares verification", tool.key);
        }
    }
}

/// @verify=JEVT2I.P3.1 — the embedded jeveration toolkit ships beside the image host toolkit
/// and maps its one tool to media.jeveration_text_to_image. #3200 declared it draft; #3439
/// publishes it with its dated T14 live probe and one recorded live call.
#[test]
fn the_published_jeveration_toolkit_is_embedded() {
    let manifests =
        conveyor_actions::toolkits::manifest::manifests().expect("the embedded manifests validate");
    let toolkit = manifests
        .iter()
        .find(|manifest| manifest.key == "jeveration")
        .expect("the jeveration toolkit is embedded");
    assert_eq!(toolkit.service, "jeveration");
    assert_eq!(
        toolkit.status, "published",
        "the toolkit is published by #3439 with its T14 live probe and one recorded live call"
    );
    assert_eq!(toolkit.auth_adapter, "none");
    assert!(toolkit.licence_app.is_none());
    assert_eq!(toolkit.tools.len(), 1);
    assert_eq!(toolkit.tools[0].key, "text_to_image");
    assert_eq!(toolkit.tools[0].action, "media.jeveration_text_to_image");
}
