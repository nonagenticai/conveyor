//! conveyor#3209 gaps — the external `retrieval.query` path resolves through the uniform
//! strata dependency rule: tenant override row or deployment standard dependency, tenant
//! `strata_rag.token` or the cached minted licence bundle token, and the `X-Tenant-Id`,
//! `X-App-Id` and `X-Actor-Id` headers the strata client sends.

use crate::support;

use std::collections::HashMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use axum::Json;
use axum::extract::State;
use axum::http::HeaderMap;
use conveyor_actions::integrations::strata_dependency;
use serde_json::{Value, json};
use uuid::Uuid;

static SERIAL: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
const RAG_URL_ENV: &str = "CONVEYOR_EXTERNAL_STRATA_RAG_URL";
const LICENCES_ENV: &str = "LICENCES_BASE_URL";

type CapturedRequest = (String, HashMap<String, String>, Value);

#[derive(Clone, Default)]
struct Capture {
    hits: Arc<AtomicUsize>,
    requests: Arc<Mutex<Vec<CapturedRequest>>>,
}

fn header_map(headers: &HeaderMap) -> HashMap<String, String> {
    headers
        .iter()
        .filter_map(|(name, value)| {
            value
                .to_str()
                .ok()
                .map(|value| (name.as_str().to_owned(), value.to_owned()))
        })
        .collect()
}

async fn query(
    State(capture): State<Capture>,
    uri: axum::http::Uri,
    headers: HeaderMap,
    Json(body): Json<Value>,
) -> Json<Value> {
    capture.hits.fetch_add(1, Ordering::SeqCst);
    capture
        .requests
        .lock()
        .unwrap_or_else(|poison| poison.into_inner())
        .push((uri.path().to_owned(), header_map(&headers), body));
    Json(json!({"results": [{"id": "hit-1", "text": "the answer"}]}))
}

async fn strata_stub() -> (String, Capture, tokio::task::JoinHandle<()>) {
    let capture = Capture::default();
    let app = axum::Router::new()
        .route("/api/query", axum::routing::post(query))
        .with_state(capture.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind strata stub");
    let base = format!("http://{}", listener.local_addr().expect("addr"));
    let task = tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    (base, capture, task)
}

#[derive(Clone)]
struct LicenceStub {
    hits: Arc<AtomicUsize>,
    token: String,
}

async fn licence_mint(
    State(state): State<LicenceStub>,
    _uri: axum::http::Uri,
) -> (axum::http::StatusCode, Json<Value>) {
    state.hits.fetch_add(1, Ordering::SeqCst);
    (
        axum::http::StatusCode::OK,
        Json(json!({
            "token": state.token,
            "expires_at": "2030-01-01T00:00:00Z",
            "license_id": "lic-strata"
        })),
    )
}

async fn licence_stub(token: &str) -> (String, LicenceStub, tokio::task::JoinHandle<()>) {
    let state = LicenceStub {
        hits: Arc::new(AtomicUsize::new(0)),
        token: token.to_owned(),
    };
    let app = axum::Router::new()
        .route(
            "/internal/tenants/{tenant}/bundle-token",
            axum::routing::post(licence_mint),
        )
        .with_state(state.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind licence stub");
    let base = format!("http://{}", listener.local_addr().expect("addr"));
    let task = tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    (base, state, task)
}

fn clear_envs() {
    support::unset_env(RAG_URL_ENV);
    support::unset_env("CONVEYOR_STRATA_RAG_URL");
    support::unset_env("STRATA_RAG_URL");
    support::unset_env(LICENCES_ENV);
    support::unset_env("BUNDLE_MINTER_CLIENT_ID");
    support::unset_env("BUNDLE_MINTER_CLIENT_SECRET");
    support::unset_env("SERVICE_TOKEN_URL");
    strata_dependency::clear_minted_token_cache();
}

/// The external `retrieval.query` action carries the minted bundle token and the strata
/// identity headers (`X-Tenant-Id`, `X-App-Id`, `X-Actor-Id`) over the deployment standard
/// dependency, and returns the upstream document unchanged.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn external_retrieval_query_mints_and_sends_strata_headers() {
    let _serial = SERIAL.lock().await;
    clear_envs();
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let (strata_base, capture, strata_task) = strata_stub().await;
    let (licence_base, licence, licence_task) = licence_stub("minted-rag-token").await;
    support::set_env(RAG_URL_ENV, &strata_base);
    support::set_env(LICENCES_ENV, &licence_base);

    let running = support::Running::start(&pg).await;
    let (status, body) = running
        .invoke(
            "retrieval.query",
            "dev:alice",
            json!({"query": "the question", "top_k": 2}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(
        body["output"]["results"][0]["text"], "the answer",
        "the strata document is passed through unchanged: {body}"
    );
    assert_eq!(capture.hits.load(Ordering::SeqCst), 1);
    assert!(
        licence.hits.load(Ordering::SeqCst) >= 1,
        "the bundle token was minted"
    );

    let requests = capture
        .requests
        .lock()
        .unwrap_or_else(|poison| poison.into_inner())
        .clone();
    assert_eq!(requests.len(), 1);
    let (path, headers, sent) = &requests[0];
    assert_eq!(path, "/api/query");
    let tenant = alice.tenant_id.to_string();
    let actor = alice.user_id.to_string();
    assert_eq!(
        headers.get("authorization").map(String::as_str),
        Some("Bearer minted-rag-token"),
        "the minted bundle token is the bearer: {headers:?}"
    );
    assert_eq!(
        headers.get("x-tenant-id").map(String::as_str),
        Some(tenant.as_str()),
        "{headers:?}"
    );
    assert_eq!(
        headers.get("x-app-id").map(String::as_str),
        Some("conveyor"),
        "{headers:?}"
    );
    assert_eq!(
        headers.get("x-actor-id").map(String::as_str),
        Some(actor.as_str()),
        "the subject uuid is the actor: {headers:?}"
    );
    assert_eq!(sent["query"], "the question");
    assert_eq!(sent["top_k"], 2);

    strata_task.abort();
    licence_task.abort();
    clear_envs();
}

/// A tenant override row and sealed `strata_rag.token` win over the deployment environment and
/// the mint; the external action never calls the licences service for that tenant.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn external_retrieval_query_prefers_tenant_override_and_secret() {
    let _serial = SERIAL.lock().await;
    clear_envs();
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let (tenant_base, tenant_capture, tenant_task) = strata_stub().await;
    let (deployment_base, deployment_capture, deployment_task) = strata_stub().await;
    let (licence_base, licence, licence_task) = licence_stub("minted-should-not-be-used").await;

    sqlx::query(
        "INSERT INTO tenant_service_endpoint (tenant_id, service, destination_url)
         VALUES ($1, 'strata_rag', $2)",
    )
    .bind(alice.tenant_id)
    .bind(&tenant_base)
    .execute(&pg.super_pool)
    .await
    .expect("register the tenant strata_rag override row");
    support::seal_tenant_secret(&pg, alice.tenant, "strata_rag.token", "tenant-rag-token").await;
    support::set_env(RAG_URL_ENV, &deployment_base);
    support::set_env(LICENCES_ENV, &licence_base);

    let running = support::Running::start(&pg).await;
    let (status, body) = running
        .invoke(
            "retrieval.query",
            "dev:alice",
            json!({"query": "override question"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(tenant_capture.hits.load(Ordering::SeqCst), 1);
    assert_eq!(
        deployment_capture.hits.load(Ordering::SeqCst),
        0,
        "the tenant row destination wins over the deployment URL"
    );
    assert_eq!(
        licence.hits.load(Ordering::SeqCst),
        0,
        "the tenant secret wins over the mint"
    );
    let requests = tenant_capture
        .requests
        .lock()
        .unwrap_or_else(|poison| poison.into_inner())
        .clone();
    assert_eq!(
        requests[0].1.get("authorization").map(String::as_str),
        Some("Bearer tenant-rag-token")
    );

    tenant_task.abort();
    deployment_task.abort();
    licence_task.abort();
    clear_envs();
}

/// A tenant-chosen strata destination never receives the deployment's minted bundle token: with a
/// tenant `strata_rag` row URL and no sealed `strata_rag.token`, the call refuses before any
/// request and the licences mint is never called.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn tenant_override_url_never_receives_the_minted_bundle_token() {
    let _serial = SERIAL.lock().await;
    clear_envs();
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let (tenant_base, tenant_capture, tenant_task) = strata_stub().await;
    let (deployment_base, deployment_capture, deployment_task) = strata_stub().await;
    let (licence_base, licence, licence_task) = licence_stub("minted-must-not-be-sent").await;

    sqlx::query(
        "INSERT INTO tenant_service_endpoint (tenant_id, service, destination_url)
         VALUES ($1, 'strata_rag', $2)",
    )
    .bind(alice.tenant_id)
    .bind(&tenant_base)
    .execute(&pg.super_pool)
    .await
    .expect("register the tenant strata_rag override row");
    support::set_env(RAG_URL_ENV, &deployment_base);
    support::set_env(LICENCES_ENV, &licence_base);
    strata_dependency::clear_minted_token_cache();

    let running = support::Running::start(&pg).await;
    let (status, body) = running
        .invoke(
            "retrieval.query",
            "dev:alice",
            json!({"query": "should not be sent"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], "knowledge_not_configured", "{body}");
    assert!(
        body["detail"]
            .as_str()
            .is_some_and(|detail| detail.contains("strata_rag.token")),
        "the refusal names the missing tenant credential: {body}"
    );
    assert_eq!(
        tenant_capture.hits.load(Ordering::SeqCst),
        0,
        "no request reached the tenant-chosen destination"
    );
    assert_eq!(
        deployment_capture.hits.load(Ordering::SeqCst),
        0,
        "no request reached the deployment destination either"
    );
    assert_eq!(
        licence.hits.load(Ordering::SeqCst),
        0,
        "the deployment bundle token was never minted for the tenant-chosen host"
    );

    tenant_task.abort();
    deployment_task.abort();
    licence_task.abort();
    clear_envs();
}

/// A running run bound to a published `retrieval` toolkit under `alias`.
async fn bind_retrieval(pg: &support::Pg, tenant: conveyor_domain::TenantId, alias: &str) -> Uuid {
    let mut tx = conveyor_store::begin_scoped(&pg.owner, tenant)
        .await
        .expect("a scoped write");
    let project: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name) VALUES ($1, $2, 'Retrieval') RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(format!("RAG-{}", Uuid::now_v7().simple()))
    .fetch_one(&mut *tx)
    .await
    .expect("insert the project");
    let run: Uuid = sqlx::query_scalar(
        "INSERT INTO run (tenant_id, project_id, status) VALUES ($1, $2, 'running') RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(project)
    .fetch_one(&mut *tx)
    .await
    .expect("insert the run");
    let toolkit: Uuid = sqlx::query_scalar(
        "INSERT INTO toolkit (tenant_id, key, toolkit_version, title, service, auth_adapter,
                              owner, status)
         VALUES ($1, 'retrieval', 1, 'Retrieval', 'strata_rag', 'sealed-profile', 'platform',
                 'published')
         RETURNING id",
    )
    .bind(tenant.as_uuid())
    .fetch_one(&mut *tx)
    .await
    .expect("insert the toolkit");
    sqlx::query(
        "INSERT INTO tool (tenant_id, toolkit_id, key, input_schema, effect, timeout_secs,
                           handler_action, status)
         VALUES ($1, $2, 'query', $3, 'read', 30, 'retrieval.query', 'published')",
    )
    .bind(tenant.as_uuid())
    .bind(toolkit)
    .bind(json!({
        "type": "object",
        "properties": {"query": {"type": "string"}},
        "required": ["query"],
        "additionalProperties": false
    }))
    .execute(&mut *tx)
    .await
    .expect("insert the tool");
    sqlx::query(
        "INSERT INTO tool_binding (tenant_id, run_id, toolkit_id, effect_ceiling, enabled,
                                   credential_alias)
         VALUES ($1, $2, $3, 'read', true, $4)",
    )
    .bind(tenant.as_uuid())
    .bind(run)
    .bind(toolkit)
    .bind(alias)
    .execute(&mut *tx)
    .await
    .expect("insert the binding");
    tx.commit().await.expect("commit the binding");
    run
}

/// What one brokered retrieval did: the answer, the bearers strata received, the tokens minted.
struct Retrieval {
    status: u16,
    body: Value,
    bearers: Vec<Option<String>>,
    mints: usize,
}

/// One retrieval through a binding under `alias`, with the `sealed` secrets present and a mint
/// available. `tenant_url` sends it to a tenant-chosen URL instead of the deployment's.
async fn brokered_retrieval(alias: &str, sealed: &[(&str, &str)], tenant_url: bool) -> Retrieval {
    let _serial = SERIAL.lock().await;
    clear_envs();
    let pg = support::Pg::fresh().await;
    let alice = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let (strata_base, capture, strata_task) = strata_stub().await;
    let (deployment_base, deployment, deployment_task) = strata_stub().await;
    let (licence_base, licence, licence_task) = licence_stub("minted-rag-token").await;
    support::set_env(LICENCES_ENV, &licence_base);
    if tenant_url {
        support::set_env(RAG_URL_ENV, &deployment_base);
        sqlx::query(
            "INSERT INTO tenant_service_endpoint (tenant_id, service, destination_url)
             VALUES ($1, 'strata_rag', $2)",
        )
        .bind(alice.tenant_id)
        .bind(&strata_base)
        .execute(&pg.super_pool)
        .await
        .expect("register the tenant strata_rag override row");
    } else {
        support::set_env(RAG_URL_ENV, &strata_base);
    }
    for (name, value) in sealed {
        support::seal_tenant_secret(&pg, alice.tenant, name, value).await;
    }
    let run = bind_retrieval(&pg, alice.tenant, alias).await;

    let running = support::Running::start(&pg).await;
    let (status, body) = running
        .invoke(
            "tools.call",
            "dev:alice",
            json!({"run_id": run, "tool": "retrieval.query", "input": {"query": "q"}}),
            None,
            None,
            None,
        )
        .await;
    running.shutdown().await;
    let bearers = capture
        .requests
        .lock()
        .unwrap_or_else(|poison| poison.into_inner())
        .iter()
        .map(|(_, headers, _)| headers.get("authorization").cloned())
        .collect();
    assert_eq!(deployment.hits.load(Ordering::SeqCst), 0, "{body}");
    let mints = licence.hits.load(Ordering::SeqCst);
    strata_task.abort();
    deployment_task.abort();
    licence_task.abort();
    clear_envs();
    Retrieval {
        status,
        body,
        bearers,
        mints,
    }
}

/// `strata_rag.token` names the service's own credential, which is the sealed secret or the
/// deployment's minted token. A binding that names it keeps working while it is not sealed.
// @verify=T13.RQ07.7
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_retrieval_binding_named_for_its_own_service_still_mints() {
    let done = brokered_retrieval("strata_rag.token", &[], false).await;
    assert_eq!(done.status, 200, "{}", done.body);
    assert_eq!(done.bearers, [Some("Bearer minted-rag-token".to_owned())]);
    assert!(done.mints >= 1, "the deployment token was minted");
}

/// Any other alias is a grant of one secret: exactly that one is sent, not `strata_rag.token` and
/// not a minted token.
// @verify=T13.RQ07.8
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_retrieval_binding_sends_exactly_the_secret_it_names() {
    let sealed = [
        ("team.retrieval", "team-token"),
        ("strata_rag.token", "service-token"),
    ];
    let done = brokered_retrieval("team.retrieval", &sealed, false).await;
    assert_eq!(done.status, 200, "{}", done.body);
    assert_eq!(done.bearers, [Some("Bearer team-token".to_owned())]);
    assert_eq!(
        done.mints, 0,
        "nothing is minted for a binding that names one"
    );
}

/// An alias that is not sealed, or holds a minted token for a tenant-chosen URL, is refused by
/// name although `strata_rag.token` is sealed and a mint is available.
// @verify=T13.RQ07.9
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_retrieval_binding_is_refused_rather_than_given_another_secret() {
    let envelope = json!({
        "token": "envelope-token",
        "expires_at": "2030-01-01T00:00:00Z",
        "source": "licences",
    })
    .to_string();
    let service = ("strata_rag.token", "service-token");
    for (sealed, tenant_url) in [
        (vec![service], false),
        (vec![service, ("team.retrieval", envelope.as_str())], true),
    ] {
        let done = brokered_retrieval("team.retrieval", &sealed, tenant_url).await;
        let body = &done.body;
        assert_eq!(done.status, 409, "{body}");
        assert_eq!(body["type"], "tool_not_ready", "{body}");
        assert_eq!(body["errors"][0]["field"], "credential_alias", "{body}");
        assert!(body.to_string().contains("team.retrieval"), "{body}");
        for secret in ["service-token", "envelope-token", "minted-rag-token"] {
            assert!(!body.to_string().contains(secret), "{body}");
        }
        assert!(done.bearers.is_empty(), "nothing was sent: {body}");
        assert_eq!(done.mints, 0, "nothing was minted");
    }
}
