//! R13-B (#3423) — the search execution loop: `research.search_run` over `discovery.search`.
//!
//! @verify=R13.2 `research.search_run` executes each recorded query against the discovery
//! service, records an append-only run with per-query summaries, registers deduplicated
//! `research_source` rows and reports a typed `503 discovery_unavailable` when the service
//! cannot be asked (writing nothing); `research.search_run_get` and `research.search_runs`
//! read the runs back.

use crate::support;

use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use axum::response::IntoResponse as _;
use serde_json::{Value, json};

static SERIAL: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
const DISCOVERY_URL: &str = "CONVEYOR_EXTERNAL_DISCOVERY_URL";
const ALICE: &str = "dev:alice";

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

/// A discovery stub: answers the federated search with two works, or a 503 for a query that
/// carries `fail`. A query carrying `paged` reports a total larger than the returned works.
struct StubState {
    hits: AtomicUsize,
    requests: std::sync::Mutex<Vec<Value>>,
}

struct Stub {
    base: String,
    state: Arc<StubState>,
}

async fn answer(
    axum::extract::State(state): axum::extract::State<Arc<StubState>>,
    axum::Json(body): axum::Json<Value>,
) -> axum::response::Response {
    state.hits.fetch_add(1, Ordering::SeqCst);
    let query = body
        .get("query")
        .and_then(Value::as_str)
        .unwrap_or_default()
        .to_owned();
    state.requests.lock().expect("requests lock").push(json!({
        "query": query,
        "sources": body.get("sources").cloned().unwrap_or(Value::Null),
    }));
    if query.contains("fail") {
        return (
            axum::http::StatusCode::SERVICE_UNAVAILABLE,
            axum::Json(json!({"code": "unavailable", "message": "discovery is down"})),
        )
            .into_response();
    }
    let total = if query.contains("paged") { 17 } else { 2 };
    (
        axum::http::StatusCode::OK,
        axum::Json(json!({
            "results": [
                {
                    "id": "doi:10.1000/abc",
                    "external_ids": {"doi": "10.1000/abc", "pmid": "987654"},
                    "title": "A structured review of the intervention",
                    "authors": [{"name": "A. Author"}],
                    "year": 2024,
                    "sources": ["openalex"]
                },
                {
                    "id": "arxiv:2401.00001",
                    "external_ids": {"arxiv": "2401.00001"},
                    "title": "A preprint on the intervention",
                    "authors": [{"name": "B. Author"}],
                    "year": 2024,
                    "sources": ["arxiv"]
                }
            ],
            "total": total,
            "sources_queried": ["openalex", "arxiv"],
            "sources_failed": []
        })),
    )
        .into_response()
}

struct Fixture {
    pg: support::Pg,
    seeded: support::Seeded,
    project_id: uuid::Uuid,
    stub: Stub,
    running: support::Running,
}

impl Fixture {
    async fn new() -> Fixture {
        let pg = support::Pg::fresh().await;
        let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
        let state = Arc::new(StubState {
            hits: AtomicUsize::new(0),
            requests: std::sync::Mutex::new(Vec::new()),
        });
        let app = axum::Router::new()
            .route("/api/discovery/search", axum::routing::post(answer))
            .with_state(state.clone());
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind the discovery stub");
        let addr = listener.local_addr().expect("stub addr");
        tokio::spawn(async move {
            let _ = axum::serve(listener, app).await;
        });
        let stub = Stub {
            base: format!("http://{addr}"),
            state,
        };
        let programme: uuid::Uuid = sqlx::query_scalar(
            "INSERT INTO programme (tenant_id, name) VALUES ($1, 'Research programme') RETURNING id",
        )
        .bind(seeded.tenant_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("seed programme");
        let project_id: uuid::Uuid = sqlx::query_scalar(
            "INSERT INTO project (tenant_id, key, name, programme_id)
             VALUES ($1, 'research-search', 'Research project', $2) RETURNING id",
        )
        .bind(seeded.tenant_id)
        .bind(programme)
        .fetch_one(&pg.super_pool)
        .await
        .expect("seed project");
        support::set_env(DISCOVERY_URL, &stub.base);
        let running = support::Running::start(&pg).await;
        Fixture {
            pg,
            seeded,
            project_id,
            stub,
            running,
        }
    }

    async fn invoke(&self, action: &str, input: Value) -> (u16, Value) {
        self.running
            .invoke(action, ALICE, input, None, None, None)
            .await
    }

    /// A recorded search strategy over a draft protocol version anchored to the seeded project.
    async fn seed_strategy(&self, key: &str, queries: Value) -> uuid::Uuid {
        let protocol_id: uuid::Uuid = sqlx::query_scalar(
            "INSERT INTO research_protocol (tenant_id, key, title, project_id)
             VALUES ($1, $2, 'Research protocol', $3) RETURNING id",
        )
        .bind(self.seeded.tenant_id)
        .bind(format!("proto-{key}"))
        .bind(self.project_id)
        .fetch_one(&self.pg.super_pool)
        .await
        .expect("seed protocol");
        let definition = json!({"question": "Does it work?"});
        let hash = conveyor_domain::compare::content_hash(&definition);
        let version_id: uuid::Uuid = sqlx::query_scalar(
            "INSERT INTO research_protocol_version
                 (tenant_id, protocol_id, version_no, definition, content_hash, status)
             VALUES ($1, $2, 1, $3, $4, 'draft') RETURNING id",
        )
        .bind(self.seeded.tenant_id)
        .bind(protocol_id)
        .bind(&definition)
        .bind(&hash)
        .fetch_one(&self.pg.super_pool)
        .await
        .expect("seed protocol version");
        sqlx::query_scalar(
            "INSERT INTO research_search_strategy
                 (tenant_id, project_id, protocol_version_id, name, databases, queries)
             VALUES ($1, $2, $3, $4, '[\"openalex\"]'::jsonb, $5) RETURNING id",
        )
        .bind(self.seeded.tenant_id)
        .bind(self.project_id)
        .bind(version_id)
        .bind(key)
        .bind(queries)
        .fetch_one(&self.pg.super_pool)
        .await
        .expect("seed strategy")
    }

    async fn source_count(&self) -> i64 {
        sqlx::query_scalar("SELECT count(*) FROM research_source WHERE tenant_id = $1")
            .bind(self.seeded.tenant_id)
            .fetch_one(&self.pg.super_pool)
            .await
            .expect("count sources")
    }
}

/// R13.2 — a run executes the strategy, records the per-query summaries and registers the
/// deduplicated sources; a second run dedupes against the first and adds no source.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn search_run_executes_the_strategy_and_registers_sources() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new().await;
    let strategy_id = fixture
        .seed_strategy(
            "primary",
            json!([{"query": "intervention AND outcome"}, {"query": "second query"}]),
        )
        .await;

    let (status, body) = fixture
        .invoke("research.search_run", json!({"strategy_id": strategy_id}))
        .await;
    assert_eq!(status, 201, "search_run: {body}");
    let run = output(&body);
    assert_eq!(run["status"], json!("completed"));
    assert_eq!(run["strategy_id"], json!(strategy_id));
    assert_eq!(
        run["hit_count"],
        json!(4),
        "two works per query, two queries"
    );
    assert_eq!(
        run["source_count"],
        json!(2),
        "the same two works across both queries are registered once"
    );
    let results = run["results"].as_array().expect("results array");
    assert_eq!(results.len(), 2);
    assert_eq!(results[0]["query"], json!("intervention AND outcome"));
    assert_eq!(results[0]["hit_count"], json!(2));
    assert_eq!(results[0]["sources_queried"], json!(["openalex", "arxiv"]));
    let candidates = results[0]["candidates"].as_array().expect("candidates");
    assert_eq!(candidates.len(), 2);
    assert_eq!(candidates[0]["identifier"], json!("doi:10.1000/abc"));
    assert_eq!(candidates[0]["registered"], json!(true));
    assert_eq!(fixture.source_count().await, 2, "two sources registered");
    assert!(
        fixture.stub.state.hits.load(Ordering::SeqCst) >= 2,
        "both queries reached the discovery service"
    );

    // A second run deduplicates against the first: no new source, same two resolved.
    let (status, body) = fixture
        .invoke("research.search_run", json!({"strategy_id": strategy_id}))
        .await;
    assert_eq!(status, 201, "second search_run: {body}");
    assert_eq!(output(&body)["source_count"], json!(2));
    let candidates = output(&body)["results"][0]["candidates"]
        .as_array()
        .expect("candidates")
        .clone();
    assert_eq!(candidates[0]["deduped"], json!(true));
    assert_eq!(fixture.source_count().await, 2, "no duplicate source rows");

    // Read back through the read actions.
    let run_id = output(&body)["id"].clone();
    let (status, body) = fixture
        .invoke("research.search_run_get", json!({"run_id": run_id}))
        .await;
    assert_eq!(status, 200, "search_run_get: {body}");
    assert_eq!(output(&body)["id"], run_id);
    let (status, body) = fixture
        .invoke("research.search_runs", json!({"strategy_id": strategy_id}))
        .await;
    assert_eq!(status, 200, "search_runs: {body}");
    assert_eq!(
        output(&body)["runs"].as_array().map(Vec::len),
        Some(2),
        "both runs listed"
    );

    // An unknown strategy is a typed 404.
    let (status, _) = fixture
        .invoke(
            "research.search_run",
            json!({"strategy_id": "00000000-0000-4000-8000-000000000999"}),
        )
        .await;
    assert_eq!(status, 404);
    let _ = (&fixture.pg, &fixture.seeded);
}

/// R13.2 — an unreachable discovery service is a typed 503 and writes no run.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn search_run_reports_discovery_unavailable_and_writes_nothing() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new().await;
    let strategy_id = fixture
        .seed_strategy("failing", json!([{"query": "fail please"}]))
        .await;

    let (status, body) = fixture
        .invoke("research.search_run", json!({"strategy_id": strategy_id}))
        .await;
    assert_eq!(status, 503, "unavailable: {body}");
    assert_eq!(body["type"], json!("discovery_unavailable"));
    let runs: i64 =
        sqlx::query_scalar("SELECT count(*) FROM research_search_run WHERE tenant_id = $1")
            .bind(fixture.seeded.tenant_id)
            .fetch_one(&fixture.pg.super_pool)
            .await
            .expect("count runs");
    assert_eq!(
        runs, 0,
        "nothing is recorded when discovery cannot be asked"
    );
    assert_eq!(fixture.source_count().await, 0, "no source is registered");
    let _ = (&fixture.pg, &fixture.seeded);
}

/// R13.2 — the run's top-level `hit_count` accumulates the discovery service's reported `total`
/// (not the number of returned works), while each query's `hit_count` stays the returned count.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn search_run_totals_the_discovery_reported_total() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new().await;
    let strategy_id = fixture
        .seed_strategy("paged", json!([{"query": "paged results"}]))
        .await;

    let (status, body) = fixture
        .invoke("research.search_run", json!({"strategy_id": strategy_id}))
        .await;
    assert_eq!(status, 201, "search_run: {body}");
    let run = output(&body);
    assert_eq!(
        run["hit_count"],
        json!(17),
        "top-level hit_count is the discovery total, not the returned works: {body}"
    );
    let results = run["results"].as_array().expect("results array");
    assert_eq!(
        results[0]["hit_count"],
        json!(2),
        "per-query hit_count stays the returned works count"
    );
    assert_eq!(results[0]["total"], json!(17));
    let _ = (&fixture.pg, &fixture.seeded);
}

/// R13.2 — an explicit `sources` restriction is honoured: it intersects a query's own sources,
/// and a query whose sources do not overlap the restriction is refused without invoking
/// discovery.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn search_run_honours_explicit_sources_over_query_sources() {
    let _serial = SERIAL.lock().await;
    let fixture = Fixture::new().await;
    let strategy_id = fixture
        .seed_strategy(
            "scoped",
            json!([{"query": "scoped query", "sources": ["arxiv", "openalex"]}]),
        )
        .await;

    let (status, body) = fixture
        .invoke(
            "research.search_run",
            json!({"strategy_id": strategy_id, "sources": ["openalex"]}),
        )
        .await;
    assert_eq!(status, 201, "search_run: {body}");
    let requests = fixture
        .stub
        .state
        .requests
        .lock()
        .expect("requests lock")
        .clone();
    assert_eq!(requests.len(), 1, "one query reached discovery");
    assert_eq!(
        requests[0]["sources"],
        json!(["openalex"]),
        "explicit sources restricted the query's sources: {requests:?}"
    );

    let disjoint_strategy = fixture
        .seed_strategy(
            "disjoint",
            json!([{"query": "other query", "sources": ["arxiv"]}]),
        )
        .await;
    let (status, body) = fixture
        .invoke(
            "research.search_run",
            json!({"strategy_id": disjoint_strategy, "sources": ["openalex"]}),
        )
        .await;
    assert_eq!(
        status, 422,
        "a query outside the explicit restriction is refused: {body}"
    );
    assert_eq!(body["errors"][0]["code"], json!("invalid_value"), "{body}");
    assert_eq!(
        fixture.stub.state.hits.load(Ordering::SeqCst),
        1,
        "the disjoint query never reached discovery"
    );
    let _ = (&fixture.pg, &fixture.seeded);
}
