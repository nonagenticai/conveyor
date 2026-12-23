//! conveyor#3180 — `ops.git_ci_status` reads the tenant's repository binding and sealed credential,
//! never the retired `nonagenticai/conveyor` default or a platform token.
//!
//! `@verify=REPOSP2.1` — the bound repository and credential alias are used and recorded.
//! `@verify=REPOSP2.2` — an unbound tenant gets the named `ci-unconfigured` refusal and no
//! request leaves the process.

use crate::support;

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex};

use axum::extract::{OriginalUri, State};
use axum::http::HeaderMap;
use axum::routing::get;
use axum::{Json, Router};
use conveyor_domain::TenantId;
use conveyor_store as store;
use serde_json::{Value, json};
use uuid::Uuid;

#[derive(Clone, Default)]
struct CiStub {
    hits: Arc<AtomicUsize>,
    paths: Arc<Mutex<Vec<String>>>,
    auth: Arc<Mutex<Option<String>>>,
}

async fn ci_runs(
    State(stub): State<CiStub>,
    OriginalUri(uri): OriginalUri,
    headers: HeaderMap,
) -> Json<Value> {
    stub.hits.fetch_add(1, Ordering::SeqCst);
    stub.paths
        .lock()
        .expect("stub paths")
        .push(uri.path().to_owned());
    if let Some(auth) = headers
        .get(axum::http::header::AUTHORIZATION)
        .and_then(|value| value.to_str().ok())
    {
        *stub.auth.lock().expect("stub auth") = Some(auth.to_owned());
    }
    Json(json!({
        "total_count": 1,
        "workflow_runs": [{
            "id": 7,
            "name": "ci",
            "status": "completed",
            "conclusion": "success"
        }]
    }))
}

async fn start_ci_stub() -> (String, CiStub) {
    let stub = CiStub::default();
    let app = Router::new()
        .route("/repos/{owner}/{repo}/actions/runs", get(ci_runs))
        .with_state(stub.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the stub");
    let address = listener.local_addr().expect("stub address");
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    (format!("http://{address}"), stub)
}

async fn register_bound_repository(
    pg: &support::Pg,
    tenant: TenantId,
    slug: &str,
    alias: &str,
    token: &str,
) -> Uuid {
    let mut tx = store::begin_scoped(&pg.owner, tenant)
        .await
        .expect("scope the repository fixture");
    let secret =
        store::secret::create_secret_tx(&mut tx, tenant, alias, token.as_bytes(), "tenant")
            .await
            .expect("seal the repository credential");
    let repository = store::repository::create_repository_tx(
        &mut tx,
        tenant,
        &store::repository::NewRepository {
            provider: "github".to_owned(),
            url: format!("https://github.com/{slug}.git"),
            default_branch: "main".to_owned(),
            installation_ref: None,
            credential_secret_id: Some(secret.id),
        },
    )
    .await
    .expect("register the repository");
    tx.commit().await.expect("commit the repository fixture");
    repository.id
}

/// @verify=REPOSP2.1
#[tokio::test(flavor = "multi_thread")]
async fn ci_status_reads_the_bound_repository_with_its_sealed_credential() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    register_bound_repository(&pg, seeded.tenant, "acme/ci", "github.ci", "bound-ci-token").await;
    let (base, stub) = start_ci_stub().await;
    let running =
        support::Running::start_with_config(support::config_with_github(&pg, &base)).await;

    let (status, body) = running
        .invoke(
            "ops.git_ci_status",
            "dev:alice",
            json!({}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let output = &body["output"];
    assert_eq!(output["repo"], "acme/ci");
    assert_eq!(
        output["credential_alias"], "github.ci",
        "the result records the sealed credential alias used: {body}"
    );
    assert_eq!(output["count"], 1);
    assert_eq!(output["runs"][0]["id"], 7);
    assert_eq!(stub.hits.load(Ordering::SeqCst), 1);
    assert_eq!(
        stub.auth.lock().expect("stub auth").as_deref(),
        Some("Bearer bound-ci-token"),
        "the bound sealed credential was sent, not the platform token"
    );
    let paths = stub.paths.lock().expect("stub paths");
    assert_eq!(paths.len(), 1);
    assert_eq!(paths[0], "/repos/acme/ci/actions/runs");
    let text = body.to_string();
    assert!(
        !text.contains("test-github-read-token") && !text.contains("bound-ci-token"),
        "neither bearer appears in the result: {text}"
    );
}

/// @verify=REPOSP2.2
#[tokio::test(flavor = "multi_thread")]
async fn ci_status_without_a_binding_refuses_without_defaulting() {
    let pg = support::Pg::fresh().await;
    support::seed(&pg, "dev-a", "alice", "Alice").await;
    let (base, stub) = start_ci_stub().await;
    let running =
        support::Running::start_with_config(support::config_with_github(&pg, &base)).await;

    let (status, body) = running
        .invoke(
            "ops.git_ci_status",
            "dev:alice",
            json!({}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 503, "{body}");
    assert_eq!(body["type"], "ci-unconfigured");
    assert!(
        body["detail"]
            .as_str()
            .unwrap_or("")
            .contains("no usable CI repository binding"),
        "{body}"
    );
    assert_eq!(
        stub.hits.load(Ordering::SeqCst),
        0,
        "no request is sent to nonagenticai/conveyor or any other repository"
    );
}
