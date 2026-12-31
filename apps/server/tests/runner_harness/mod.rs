//! The runner-dispatch harness: a stub Kubernetes API server, a config with one image, and a
//! claimed job. Shared by `runner_dispatch.rs` (the dispatch state machine) and
//! `executor_binding.rs` (a known runner kind with no image is refused by name, conveyor#1693).
//!
//! The stub records the Jobs and artefacts a dispatch creates, so a test can prove that a kind
//! with no configured image never reaches the API server.

// Each test binary includes this module with its own subset of helpers in use; the shared
// harness stays whole rather than splitting per caller (the `common` module does the same).
#![allow(dead_code)]

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use axum::extract::{Path, Query, State};
use axum::response::IntoResponse;
use axum::routing::{delete, get, post};
use axum::{Json, Router};
use conveyor_api::Config;
use conveyor_domain::TenantId;
use conveyor_runner::{Cluster, ClusterConfig};
use conveyor_store as store;
use serde_json::{Value, json};
use sqlx::PgPool;
use tokio::sync::Semaphore;
use uuid::Uuid;

/// The job-token key every test config mints pods with.
pub const JOB_KEY_HEX: &str = "2a3b4c5d6e7f8091a2b3c4d5e6f70819a2b3c4d5e6f70819a2b3c4d5e6f70819";

/// The smallest Kubernetes API the runner client talks to: create ConfigMap/Secret/Job, read and
/// delete a Job. Statuses are per Job name, so a test can make one pod die.
#[derive(Clone)]
pub struct Stub {
    jobs: Arc<Mutex<Vec<Value>>>,
    secrets: Arc<Mutex<HashMap<String, String>>>,
    status: Arc<Mutex<HashMap<String, Value>>>,
    deleted: Arc<Mutex<Vec<String>>>,
    pods: Arc<Mutex<Vec<Value>>>,
    hold_jobs: Arc<AtomicBool>,
    job_posted: Arc<Semaphore>,
    job_release: Arc<Semaphore>,
}

impl Default for Stub {
    fn default() -> Self {
        Self {
            jobs: Arc::default(),
            secrets: Arc::default(),
            status: Arc::default(),
            deleted: Arc::default(),
            pods: Arc::default(),
            hold_jobs: Arc::new(AtomicBool::new(false)),
            job_posted: Arc::new(Semaphore::new(0)),
            job_release: Arc::new(Semaphore::new(0)),
        }
    }
}

impl Stub {
    /// Hold a Job create request inside the API server until the test releases it, so a test can
    /// observe the database state at the exact moment the pod could first start.
    pub fn hold_jobs(&self) {
        self.hold_jobs.store(true, Ordering::SeqCst);
    }

    /// Wait until a held Job create has reached the API server, before it answers.
    pub async fn wait_for_job_post(&self) {
        let permit = self.job_posted.acquire().await.expect("stub open");
        permit.forget();
    }

    /// Let the held Job create finish.
    pub fn release_job_post(&self) {
        self.job_release.add_permits(1);
    }

    pub fn job_names(&self) -> Vec<String> {
        self.jobs
            .lock()
            .expect("jobs")
            .iter()
            .filter_map(|job| job["metadata"]["name"].as_str().map(str::to_owned))
            .collect()
    }

    /// The job token the dispatch wrote into the Job's Secret, by object name.
    pub fn pod_token(&self, name: &str) -> Option<String> {
        self.secrets.lock().expect("secrets").get(name).cloned()
    }

    pub fn fail(&self, name: &str, reason: &str) {
        self.status.lock().expect("status").insert(
            name.to_owned(),
            json!({
                "failed": 1,
                "conditions": [{ "type": "Failed", "reason": reason }],
            }),
        );
    }

    /// Kill a Job's pod the way the kubelet reports a container over its memory limit.
    pub fn oom_kill(&self, name: &str) {
        self.fail(name, "BackoffLimitExceeded");
        self.pods.lock().expect("pods").push(json!({
            "metadata": { "name": format!("{name}-pod"), "labels": { "job-name": name } },
            "status": { "containerStatuses": [
                { "state": { "terminated": { "reason": "OOMKilled", "exitCode": 137 } } }
            ] },
        }));
    }

    /// The Job names the dispatch deleted, newest last.
    pub fn deleted_names(&self) -> Vec<String> {
        self.deleted.lock().expect("deleted").clone()
    }
}

async fn created(State(stub): State<Stub>, body: Json<Value>) -> impl IntoResponse {
    let body = body.0;
    match body["kind"].as_str() {
        Some("Job") => {
            if stub.hold_jobs.load(Ordering::SeqCst) {
                stub.job_posted.add_permits(1);
                let permit = stub.job_release.acquire().await.expect("stub open");
                permit.forget();
            }
            stub.jobs.lock().expect("jobs").push(body.clone());
        }
        Some("Secret") => {
            if let (Some(name), Some(token)) = (
                body["metadata"]["name"].as_str(),
                body["stringData"]["token"].as_str(),
            ) {
                stub.secrets
                    .lock()
                    .expect("secrets")
                    .insert(name.to_owned(), token.to_owned());
            }
        }
        _ => {}
    }
    (axum::http::StatusCode::CREATED, Json(body))
}

async fn job_state(
    State(stub): State<Stub>,
    Path((_ns, name)): Path<(String, String)>,
) -> impl IntoResponse {
    if stub.deleted.lock().expect("deleted").contains(&name) {
        return (
            axum::http::StatusCode::NOT_FOUND,
            Json(json!({ "reason": "NotFound" })),
        );
    }
    let status = stub
        .status
        .lock()
        .expect("status")
        .get(&name)
        .cloned()
        .unwrap_or_else(|| json!({}));
    (
        axum::http::StatusCode::OK,
        Json(json!({ "metadata": { "name": name }, "status": status })),
    )
}

/// The pods of one Job, by the `job-name` selector. Deleting the Job deletes them, as background
/// propagation does.
async fn pods(
    State(stub): State<Stub>,
    Query(query): Query<HashMap<String, String>>,
) -> impl IntoResponse {
    let selector = query.get("labelSelector").cloned().unwrap_or_default();
    let items: Vec<Value> = stub
        .pods
        .lock()
        .expect("pods")
        .iter()
        .filter(|pod| {
            pod["metadata"]["labels"]["job-name"]
                .as_str()
                .is_some_and(|name| selector == format!("job-name={name}"))
        })
        .cloned()
        .collect();
    Json(json!({ "items": items }))
}

async fn removed(
    State(stub): State<Stub>,
    Path((_ns, name)): Path<(String, String)>,
) -> impl IntoResponse {
    stub.pods
        .lock()
        .expect("pods")
        .retain(|pod| pod["metadata"]["labels"]["job-name"] != name.as_str());
    stub.deleted.lock().expect("deleted").push(name);
    axum::http::StatusCode::OK
}

pub async fn start_stub() -> (Stub, String) {
    let stub = Stub::default();
    let app = Router::new()
        .route("/api/v1/namespaces/{ns}/{kind}", post(created).get(pods))
        .route("/api/v1/namespaces/{ns}/{kind}/{name}", delete(removed))
        .route("/apis/batch/v1/namespaces/{ns}/jobs", post(created))
        .route(
            "/apis/batch/v1/namespaces/{ns}/jobs/{name}",
            get(job_state).delete(removed),
        )
        .with_state(stub.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the stub");
    let address = listener.local_addr().expect("stub address");
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    (stub, format!("http://{address}"))
}

pub fn config() -> Config {
    Config::from_lookup(|key| match key {
        "CONVEYOR_DEV_AUTH" => Some("1".into()),
        "APP_KEY" => Some("conveyor".into()),
        "CONVEYOR_JOB_TOKEN_KEY" => Some(JOB_KEY_HEX.into()),
        "CONVEYOR_RUNNER_IMAGES" => Some("media.compile=registry.invalid/media-ffmpeg:test".into()),
        "CONVEYOR_RUNNER_BASE_URL" => Some("http://conveyor.invalid".into()),
        _ => None,
    })
    .expect("test config")
}

pub fn cluster(api_url: &str) -> Cluster {
    Cluster::new(
        ClusterConfig::from_parts("conveyor-runners", api_url, "test-token")
            .with_timeout(Duration::from_secs(5)),
    )
    .expect("cluster client")
}

pub async fn a_tenant(pool: &PgPool) -> TenantId {
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO tenant (slug, name) VALUES ('runner-dispatch', 'Runner') RETURNING id",
    )
    .fetch_one(pool)
    .await
    .expect("tenant");
    TenantId::from_uuid(id).expect("non-nil")
}

pub async fn a_claimed_job(pool: &PgPool, tenant: TenantId) -> store::jobs::Job {
    a_claimed_job_with(
        pool,
        tenant,
        "media.compile",
        json!({
            "params": { "profile": "720p" },
            "outputs": [{ "name": "report.txt", "content_type": "text/plain", "max_bytes": 1024 }],
            "limits": {
                "cpu_millis": 200,
                "memory_bytes": 268435456,
                "wall_secs": 60,
                "max_output_bytes": 1024,
            },
        }),
    )
    .await
}

/// The same claim with a caller-supplied kind and payload, so a test can prove the dispatch
/// refuses a payload the producer should never have written — or a kind with no image.
pub async fn a_claimed_job_with(
    pool: &PgPool,
    tenant: TenantId,
    kind: &str,
    payload: Value,
) -> store::jobs::Job {
    store::jobs::enqueue(
        pool,
        tenant,
        kind,
        &format!("run-{}", Uuid::now_v7()),
        payload,
        None,
        // Two attempts: one dispatch plus the single infrastructure retry.
        2,
    )
    .await
    .expect("enqueue")
    .expect("a fresh dedupe key");
    store::jobs::claim(pool, tenant, 60)
        .await
        .expect("claim")
        .expect("the job is due")
}
