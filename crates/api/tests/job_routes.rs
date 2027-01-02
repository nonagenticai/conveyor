//! #144 P3: the pod-side byte routes, fenced by a job token AND the job row.
//!
//! The properties this file exists for:
//!
//! 1. **A verified token is not enough.** A finished job, a foreign tenant and a stale attempt all
//!    answer the same 403, even when the MAC is intact and the expiry has not passed.
//! 2. **The manifest is the authority.** A name the instruction did not declare is refused, and an
//!    artefact's sha256 is the one conveyor computed from the bytes it received.
//! 3. **The pod never finishes the job.** `POST /result` records; only the poll handler, holding
//!    the lease, may finish the row.
//!
//! The harness is `crates/actions/tests/support` by `#[path]`: one ephemeral Postgres and object
//! store per test binary, the REAL server over HTTP, and `dev:` authentication for the setup calls
//! that create the document a job reads.

use crate::support;

use std::convert::Infallible;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use axum::body::{Body, Bytes};
use chrono::{Duration as ChronoDuration, Utc};
use conveyor_api::Config;
use conveyor_auth::job_token::{self, JobClaims, JobTokenKey};
use conveyor_domain::TenantId;
use conveyor_store as store;
use conveyor_store::runner::NewRun;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use tower::ServiceExt;
use uuid::Uuid;

/// The key this test process configures, in hex. The same value goes to the server's `Config` and
/// to the minting side, which is exactly the relationship a deployment has.
const JOB_KEY_HEX: &str = "0f1e2d3c4b5a69788796a5b4c3d2e1f00f1e2d3c4b5a69788796a5b4c3d2e1f0";

fn key() -> JobTokenKey {
    JobTokenKey::parse(JOB_KEY_HEX).expect("a 32-byte key")
}

fn config(pg: &support::Pg) -> Config {
    let runtime_url = pg.runtime_url.clone();
    let owner_url = pg.owner_url.clone();
    Config::from_lookup(move |key| match key {
        "DATABASE_URL" | "DATABASE_LISTEN_URL" => Some(runtime_url.clone()),
        "DATABASE_MIGRATE_URL" => Some(owner_url.clone()),
        "CONVEYOR_DEV_AUTH" => Some("1".into()),
        "BIND_ADDR" => Some("127.0.0.1:0".into()),
        "APP_KEY" => Some("conveyor".into()),
        "CONVEYOR_JOB_TOKEN_KEY" => Some(JOB_KEY_HEX.into()),
        _ => None,
    })
    .expect("test config")
}

fn hex(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

/// Everything one live dispatch needs on the server side.
struct Harness {
    /// Held for the whole test: dropping it tears the database down under the running server.
    _pg: support::Pg,
    running: support::Running,
    tenant: TenantId,
    job_id: Uuid,
    input_bytes: Vec<u8>,
}

/// Start the server, create the input document through the served action, then enqueue, claim and
/// begin one attempt whose instruction declares the one output `report.txt`.
async fn harness() -> Harness {
    harness_with_output("report.txt").await
}

/// The same harness with one declared output named `output_name` — the shape a dispatch writes
/// for any producer, including a name outside `runner_artefact_name_format`.
async fn harness_with_output(output_name: &str) -> Harness {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start_with_config(config(&pg)).await;

    let input_bytes = b"the contract, in bytes".to_vec();
    let (status, created) = running
        .invoke(
            "documents.create",
            "dev:alice",
            json!({
                "title": "An input",
                "content_type": "text/plain",
                "content_base64": base64::Engine::encode(
                    &base64::engine::general_purpose::STANDARD,
                    &input_bytes,
                ),
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "documents.create: {created}");
    let document_id = created["output"]["id"]
        .as_str()
        .expect("the created document's id")
        .parse::<Uuid>()
        .expect("a uuid");

    let job_id = store::jobs::enqueue(
        &pg.runtime,
        seeded.tenant,
        "media.compile",
        "job-routes",
        json!({}),
        None,
        3,
    )
    .await
    .expect("enqueue")
    .expect("a fresh dedupe key");
    let job = store::jobs::claim(&pg.runtime, seeded.tenant, 60)
        .await
        .expect("claim")
        .expect("the job is due");

    let instruction = json!({
        "schema": "runner/v1",
        "job_id": job_id,
        "tenant": seeded.tenant_id,
        "kind": "media.compile",
        "attempt": job.attempts,
        "correlation_id": Uuid::now_v7(),
        "deadline_unix_ms": (Utc::now() + ChronoDuration::minutes(10)).timestamp_millis(),
        "params": {},
        "inputs": [{
            "name": "source.txt",
            "document_id": document_id,
            "sha256": hex(&input_bytes),
            "content_type": "text/plain",
            "bytes": input_bytes.len() as i64,
        }],
        "outputs": [{ "name": output_name, "content_type": "text/plain", "max_bytes": 1024 }],
        "limits": {
            "cpu_millis": 500,
            "memory_bytes": 268_435_456,
            "wall_secs": 600,
            "max_output_bytes": 1024,
        },
        "conveyor_base_url": "http://conveyor.invalid",
        "trace_id": "test-trace",
    });
    store::runner::begin(
        &pg.runtime,
        seeded.tenant,
        &NewRun {
            job_id,
            attempt: job.attempts,
            image: "registry.invalid/conveyor-media-ffmpeg:test",
            namespace: "conveyor-runners",
            job_name: "run-test",
            instruction,
        },
    )
    .await
    .expect("begin")
    .expect("a new attempt inserts");

    Harness {
        _pg: pg,
        running,
        tenant: seeded.tenant,
        job_id,
        input_bytes,
    }
}

/// A live attempt whose instruction declares the write-only session input instead of a document:
/// the payload is a tenant secret, named in `params.session_secret`, materialised at
/// `params.session`.
async fn session_harness() -> (Harness, String) {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start_with_config(config(&pg)).await;

    let secret_name = "media.session.job-routes".to_owned();
    let session_bytes = br#"{"cookies":[{"name":"session","value":"SECRET-1802","domain":"example.test","path":"/","expires":-1,"httpOnly":true,"secure":true,"sameSite":"Lax"}],"origins":[]}"#.to_vec();
    let mut tx = store::begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scoped tx");
    store::secret::create_secret_tx(&mut tx, seeded.tenant, &secret_name, &session_bytes, "job")
        .await
        .expect("seal the session");
    tx.commit().await.expect("commit the sealed session");

    let job_id = store::jobs::enqueue(
        &pg.runtime,
        seeded.tenant,
        "media.record_browser",
        "job-routes-session",
        json!({}),
        None,
        3,
    )
    .await
    .expect("enqueue")
    .expect("a fresh dedupe key");
    let job = store::jobs::claim(&pg.runtime, seeded.tenant, 60)
        .await
        .expect("claim")
        .expect("the job is due");

    let instruction = json!({
        "schema": "runner/v1",
        "job_id": job_id,
        "tenant": seeded.tenant_id,
        "kind": "media.record_browser",
        "attempt": job.attempts,
        "correlation_id": Uuid::now_v7(),
        "deadline_unix_ms": (Utc::now() + ChronoDuration::minutes(10)).timestamp_millis(),
        "params": {
            "part_id": "auth001",
            "session": "inputs/session.storage-state.json",
            "session_secret": secret_name.clone(),
        },
        "inputs": [],
        "outputs": [{ "name": "auth001.mp4", "content_type": "video/mp4", "max_bytes": 1024 }],
        "limits": {
            "cpu_millis": 500,
            "memory_bytes": 268_435_456,
            "wall_secs": 600,
            "max_output_bytes": 1024,
        },
        "conveyor_base_url": "http://conveyor.invalid",
        "trace_id": "test-trace-session",
    });
    store::runner::begin(
        &pg.runtime,
        seeded.tenant,
        &NewRun {
            job_id,
            attempt: job.attempts,
            image: "registry.invalid/conveyor-media-browser:test",
            namespace: "conveyor-runners",
            job_name: "run-test-session",
            instruction,
        },
    )
    .await
    .expect("begin")
    .expect("a new attempt inserts");

    (
        Harness {
            _pg: pg,
            running,
            tenant: seeded.tenant,
            job_id,
            input_bytes: session_bytes,
        },
        secret_name,
    )
}

fn token_for(harness: &Harness, tenant: TenantId, ttl: ChronoDuration) -> String {
    job_token::mint(
        &key(),
        &JobClaims {
            job_id: harness.job_id,
            tenant,
            attempt: 1,
            expires_at: job_token::expires_at(Utc::now(), ttl.to_std().expect("positive")),
        },
    )
}

async fn get(harness: &Harness, path: &str, token: &str) -> (u16, Option<String>, Vec<u8>) {
    let response = reqwest::Client::new()
        .get(format!("{}{path}", harness.running.base()))
        .header("authorization", format!("Bearer {token}"))
        .send()
        .await
        .expect("the route answers");
    let status = response.status().as_u16();
    let content_type = response
        .headers()
        .get("content-type")
        .and_then(|value| value.to_str().ok())
        .map(str::to_owned);
    (
        status,
        content_type,
        response.bytes().await.unwrap_or_default().to_vec(),
    )
}

async fn post_bytes(harness: &Harness, path: &str, token: &str, body: Vec<u8>) -> (u16, Value) {
    send_bytes(harness, reqwest::Method::POST, path, token, body).await
}

async fn put_bytes(harness: &Harness, path: &str, token: &str, body: Vec<u8>) -> (u16, Value) {
    send_bytes(harness, reqwest::Method::PUT, path, token, body).await
}

async fn send_bytes(
    harness: &Harness,
    method: reqwest::Method,
    path: &str,
    token: &str,
    body: Vec<u8>,
) -> (u16, Value) {
    let response = reqwest::Client::new()
        .request(method, format!("{}{path}", harness.running.base()))
        .header("authorization", format!("Bearer {token}"))
        .header("content-type", "application/octet-stream")
        .body(body)
        .send()
        .await
        .expect("the route answers");
    let status = response.status().as_u16();
    let value = response.json::<Value>().await.unwrap_or(Value::Null);
    (status, value)
}

#[tokio::test(flavor = "multi_thread")]
async fn the_input_bytes_are_the_document_the_instruction_named() {
    let harness = harness().await;
    let token = token_for(&harness, harness.tenant, ChronoDuration::minutes(5));

    let (status, content_type, bytes) = get(
        &harness,
        &format!("/api/jobs/{}/inputs/source.txt", harness.job_id),
        &token,
    )
    .await;
    assert_eq!(
        status,
        200,
        "a declared input is served: {}",
        String::from_utf8_lossy(&bytes)
    );
    assert_eq!(content_type.as_deref(), Some("text/plain"));
    assert_eq!(bytes, harness.input_bytes, "exactly the document's bytes");
}

/// The write-only session input (#1802): the instruction declares the file and the sealed secret,
/// the route serves the bytes once and DELETES the row in the same transaction, and an undeclared
/// name never opens it. This is the server half of the pod's materialisation; the executor writes
/// the served bytes into `inputs/session.storage-state.json`.
#[tokio::test(flavor = "multi_thread")]
async fn the_session_secret_is_served_once_and_deleted() {
    let (harness, secret_name) = session_harness().await;
    let token = token_for(&harness, harness.tenant, ChronoDuration::minutes(5));

    // A name the instruction does not declare is refused before any secret is touched.
    let (status, _, _) = get(
        &harness,
        &format!("/api/jobs/{}/inputs/other.json", harness.job_id),
        &token,
    )
    .await;
    assert_eq!(status, 404, "only the declared session file is served");

    let (status, content_type, bytes) = get(
        &harness,
        &format!(
            "/api/jobs/{}/inputs/session.storage-state.json",
            harness.job_id
        ),
        &token,
    )
    .await;
    assert_eq!(
        status,
        200,
        "the session is served: {}",
        String::from_utf8_lossy(&bytes)
    );
    assert_eq!(content_type.as_deref(), Some("application/json"));
    assert_eq!(bytes, harness.input_bytes, "exactly the sealed payload");

    // The secret row is gone: materialisation consumes it, so the value is never readable twice.
    let mut tx = store::begin_scoped(&harness._pg.runtime, harness.tenant)
        .await
        .expect("scoped tx");
    let held: i64 = sqlx::query_scalar("SELECT count(*) FROM secret WHERE name = $1")
        .bind(&secret_name)
        .fetch_one(&mut *tx)
        .await
        .expect("count the secret");
    tx.commit().await.expect("commit");
    assert_eq!(held, 0, "the served secret row is deleted");

    // A retry finds nothing rather than a second copy of the payload.
    let (status, _, _) = get(
        &harness,
        &format!(
            "/api/jobs/{}/inputs/session.storage-state.json",
            harness.job_id
        ),
        &token,
    )
    .await;
    assert_eq!(status, 404, "a consumed session cannot be re-read");
}

/// A live attempt whose instruction declares the late one-time-code pair (#2109): the pod waits
/// for `params.otp` (`inputs/otp.json`) and the answer will be sealed under `params.otp_secret`
/// AFTER a person answers the challenge — so at dispatch there is no row.
async fn otp_harness() -> (Harness, String) {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start_with_config(config(&pg)).await;

    let secret_name = "media.otp.job-routes".to_owned();
    let job_id = store::jobs::enqueue(
        &pg.runtime,
        seeded.tenant,
        "media.record_browser",
        "job-routes-otp",
        json!({}),
        None,
        3,
    )
    .await
    .expect("enqueue")
    .expect("a fresh dedupe key");
    let job = store::jobs::claim(&pg.runtime, seeded.tenant, 60)
        .await
        .expect("claim")
        .expect("the job is due");

    let instruction = json!({
        "schema": "runner/v1",
        "job_id": job_id,
        "tenant": seeded.tenant_id,
        "kind": "media.record_browser",
        "attempt": job.attempts,
        "correlation_id": Uuid::now_v7(),
        "deadline_unix_ms": (Utc::now() + ChronoDuration::minutes(10)).timestamp_millis(),
        "params": {
            "part_id": "otp001",
            "otp": "inputs/otp.json",
            "otp_secret": secret_name.clone(),
        },
        "inputs": [],
        "outputs": [{ "name": "otp001.mp4", "content_type": "video/mp4", "max_bytes": 1024 }],
        "limits": {
            "cpu_millis": 500,
            "memory_bytes": 268_435_456,
            "wall_secs": 600,
            "max_output_bytes": 1024,
        },
        "conveyor_base_url": "http://conveyor.invalid",
        "trace_id": "test-trace-otp",
    });
    store::runner::begin(
        &pg.runtime,
        seeded.tenant,
        &NewRun {
            job_id,
            attempt: job.attempts,
            image: "registry.invalid/conveyor-media-browser:test",
            namespace: "conveyor-runners",
            job_name: "run-test-otp",
            instruction,
        },
    )
    .await
    .expect("begin")
    .expect("a new attempt inserts");

    (
        Harness {
            _pg: pg,
            running,
            tenant: seeded.tenant,
            job_id,
            input_bytes: Vec::new(),
        },
        secret_name,
    )
}

/// The late one-time-code secret (#2109): declared in `params.otp` / `params.otp_secret`, sealed
/// by the composer only after a person answers, served exactly once and DELETED. The first polls
/// are the ordinary 404, a name the instruction does not declare never opens it, and a second
/// seal of the same name is refused (write-once).
#[tokio::test(flavor = "multi_thread")]
async fn the_otp_secret_is_served_once_and_deleted() {
    let (harness, secret_name) = otp_harness().await;
    let token = token_for(&harness, harness.tenant, ChronoDuration::minutes(5));
    let path = format!("/api/jobs/{}/inputs/otp.json", harness.job_id);

    // An undeclared name never opens a secret.
    let (status, _, _) = get(
        &harness,
        &format!("/api/jobs/{}/inputs/other.json", harness.job_id),
        &token,
    )
    .await;
    assert_eq!(status, 404, "only the declared OTP file is served");

    // Nothing is sealed yet: this is the pod's ordinary first poll, not an error.
    let (status, _, _) = get(&harness, &path, &token).await;
    assert_eq!(status, 404, "no answer exists before a person gives one");

    // The composer seals the person's answer under the reserved name (the exact store call
    // slice 3 makes), and a second seal is refused: the name is write-once.
    let answer = br#"{"code":"654321"}"#.to_vec();
    let mut tx = store::begin_scoped(&harness._pg.runtime, harness.tenant)
        .await
        .expect("scoped tx");
    store::secret::create_secret_tx(&mut tx, harness.tenant, &secret_name, &answer, "job")
        .await
        .expect("seal the answer");
    tx.commit().await.expect("commit the sealed answer");
    let again = {
        let mut tx = store::begin_scoped(&harness._pg.runtime, harness.tenant)
            .await
            .expect("scoped tx");
        let result =
            store::secret::create_secret_tx(&mut tx, harness.tenant, &secret_name, &answer, "job")
                .await;
        tx.commit().await.expect("commit");
        result
    };
    assert!(
        matches!(again, Err(store::secret::SecretError::NameTaken(_))),
        "the reserved name is write-once: {again:?}"
    );

    // The pod's late read: the bytes once, then the row is gone.
    let (status, content_type, bytes) = get(&harness, &path, &token).await;
    assert_eq!(
        status,
        200,
        "the answer is served: {}",
        String::from_utf8_lossy(&bytes)
    );
    assert_eq!(content_type.as_deref(), Some("application/json"));
    assert_eq!(bytes, answer, "exactly the sealed answer");

    let mut tx = store::begin_scoped(&harness._pg.runtime, harness.tenant)
        .await
        .expect("scoped tx");
    let held: i64 = sqlx::query_scalar("SELECT count(*) FROM secret WHERE name = $1")
        .bind(&secret_name)
        .fetch_one(&mut *tx)
        .await
        .expect("count the secret");
    tx.commit().await.expect("commit");
    assert_eq!(held, 0, "the served answer row is deleted");

    // A retry finds nothing: a one-time code can never be read twice.
    let (status, _, _) = get(&harness, &path, &token).await;
    assert_eq!(status, 404, "a consumed answer cannot be re-read");
}

#[tokio::test(flavor = "multi_thread")]
async fn foreign_tenant_job_is_refused() {
    let harness = harness().await;
    let other = TenantId::new();
    let token = token_for(&harness, other, ChronoDuration::minutes(5));

    let (status, _, _) = get(
        &harness,
        &format!("/api/jobs/{}/inputs/source.txt", harness.job_id),
        &token,
    )
    .await;
    assert_eq!(
        status, 403,
        "a token minted for another tenant reads nothing, though its MAC is valid"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn token_is_refused_after_the_job_finishes() {
    let harness = harness().await;
    let token = token_for(&harness, harness.tenant, ChronoDuration::minutes(5));

    // The poll side finishes the row while the pod's token is still unexpired.
    let job = store::jobs::get(&harness.running.state.pool, harness.tenant, harness.job_id)
        .await
        .expect("read the job")
        .expect("the job exists");
    let finished = store::jobs::finish_succeeded(
        &harness.running.state.pool,
        harness.tenant,
        harness.job_id,
        job.lease_token.expect("a live lease"),
    )
    .await
    .expect("finish");
    assert!(finished, "the lease holder may finish");

    let (status, _, _) = get(
        &harness,
        &format!("/api/jobs/{}/inputs/source.txt", harness.job_id),
        &token,
    )
    .await;
    assert_eq!(status, 403, "the row fence, not the MAC, refuses it");
}

#[tokio::test(flavor = "multi_thread")]
async fn an_expired_token_is_refused() {
    let harness = harness().await;
    let expired = job_token::mint(
        &key(),
        &JobClaims {
            job_id: harness.job_id,
            tenant: harness.tenant,
            attempt: 1,
            expires_at: Utc::now() - ChronoDuration::seconds(1),
        },
    );
    let (status, _, _) = get(
        &harness,
        &format!("/api/jobs/{}/inputs/source.txt", harness.job_id),
        &expired,
    )
    .await;
    assert_eq!(status, 403);
}

#[tokio::test(flavor = "multi_thread")]
async fn undeclared_output_key_is_refused() {
    let harness = harness().await;
    let token = token_for(&harness, harness.tenant, ChronoDuration::minutes(5));
    let (status, body) = post_bytes(
        &harness,
        &format!("/api/jobs/{}/outputs/secret.mp4", harness.job_id),
        &token,
        b"not declared".to_vec(),
    )
    .await;
    assert_eq!(status, 422, "the declared output set is closed: {body}");
}

/// @verify=artefact-name.upload
#[tokio::test(flavor = "multi_thread")]
async fn an_output_name_outside_the_artefact_format_is_refused_422_not_a_db_500() {
    // A legacy dispatcher wrote an instruction whose declared output is `P7.png` (a
    // media.record_browser step named `P7`), which violates the database CHECK
    // runner_artefact_name_format. The upload must answer 422 before the insert — never the
    // database-constraint 500 the live API logged 22 times on 2026-12-23.
    let harness = harness_with_output("P7.png").await;
    let token = token_for(&harness, harness.tenant, ChronoDuration::minutes(5));
    let path = format!("/api/jobs/{}/outputs/P7.png", harness.job_id);
    let (status, body) = post_bytes(&harness, &path, &token, b"pixels".to_vec()).await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], "unprocessable", "{body}");
    let detail = body["detail"].as_str().unwrap_or_default();
    assert!(
        detail.contains("P7.png") && detail.contains("^[a-z][a-z0-9_.-]{0,63}$"),
        "the refusal names the bad name and the format: {body}"
    );

    let runs = store::runner::latest(&harness.running.state.pool, harness.tenant, harness.job_id)
        .await
        .expect("read the attempt")
        .expect("the attempt exists");
    let artefacts = store::runner::artefacts(&harness.running.state.pool, harness.tenant, runs.id)
        .await
        .expect("list artefacts");
    assert!(
        artefacts.is_empty(),
        "a refused name writes no runner_artefact row: {artefacts:?}"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn an_output_is_stored_under_its_computed_hash() {
    let harness = harness().await;
    let token = token_for(&harness, harness.tenant, ChronoDuration::minutes(5));
    let path = format!("/api/jobs/{}/outputs/report.txt", harness.job_id);
    let body = b"the report".to_vec();

    let (status, stored) = post_bytes(&harness, &path, &token, body.clone()).await;
    assert_eq!(status, 201, "{stored}");
    assert_eq!(
        stored["sha256"].as_str(),
        Some(hex(&body).as_str()),
        "the hash is conveyor's, not the pod's claim"
    );

    // The same bytes again are an idempotent retry; different bytes under the same name are not.
    let (status, _) = post_bytes(&harness, &path, &token, body.clone()).await;
    assert_eq!(status, 201);
    let (status, _) = post_bytes(&harness, &path, &token, b"different".to_vec()).await;
    assert_eq!(status, 409, "a name may not silently change its bytes");

    let runs = store::runner::latest(&harness.running.state.pool, harness.tenant, harness.job_id)
        .await
        .expect("read the attempt")
        .expect("the attempt exists");
    let artefacts = store::runner::artefacts(&harness.running.state.pool, harness.tenant, runs.id)
        .await
        .expect("list artefacts");
    assert_eq!(artefacts.len(), 1);
    assert_eq!(artefacts[0].sha256, hex(&body));
    assert!(
        artefacts[0].object_key.starts_with(&format!(
            "{}/{}/jobs/",
            conveyor_actions::storage::TENANT_PREFIX,
            harness.tenant.as_uuid()
        )),
        "the key is tenant-prefixed: {}",
        artefacts[0].object_key
    );
}

/// An upload of `chunks` pieces made on demand, and whether any piece was asked for.
fn watched_body(chunks: usize) -> (Body, Arc<AtomicBool>) {
    let polled = Arc::new(AtomicBool::new(false));
    let seen = Arc::clone(&polled);
    let pieces = (0..chunks).map(move |_| {
        seen.store(true, Ordering::SeqCst);
        Ok::<_, Infallible>(Bytes::from_static(&[b'x'; UPLOAD_PIECE]))
    });
    (Body::from_stream(tokio_stream::iter(pieces)), polled)
}

const UPLOAD_PIECE: usize = 16 * 1024;

/// One request through the served router, without a socket between the body and the route.
async fn upload(
    harness: &Harness,
    token: Option<&str>,
    length: Option<usize>,
    body: Body,
) -> (u16, Value) {
    let mut request =
        axum::http::Request::post(format!("/api/jobs/{}/outputs/report.txt", harness.job_id));
    if let Some(token) = token {
        request = request.header("authorization", format!("Bearer {token}"));
    }
    if let Some(length) = length {
        request = request.header("content-length", length);
    }
    let response = conveyor_api::app(harness.running.state.clone())
        .oneshot(request.body(body).expect("the request"))
        .await
        .expect("the route answers");
    let status = response.status().as_u16();
    let bytes = axum::body::to_bytes(response.into_body(), 64 * 1024)
        .await
        .expect("the answer");
    (
        status,
        serde_json::from_slice(&bytes).unwrap_or(Value::Null),
    )
}

/// @verify=JOBOUT.1
#[tokio::test(flavor = "multi_thread")]
async fn an_output_upload_checks_its_token_before_the_body() {
    const PIECES: usize = 4096;
    let harness = harness().await;
    let foreign = token_for(&harness, TenantId::new(), ChronoDuration::minutes(5));
    let expired = job_token::mint(
        &key(),
        &JobClaims {
            job_id: harness.job_id,
            tenant: harness.tenant,
            attempt: 1,
            expires_at: Utc::now() - ChronoDuration::seconds(1),
        },
    );
    for (case, token) in [
        ("no token", None),
        ("not a job token", Some("not-a-job-token")),
        ("another tenant", Some(foreign.as_str())),
        ("expired", Some(expired.as_str())),
    ] {
        for length in [Some(PIECES * UPLOAD_PIECE), None] {
            let (body, polled) = watched_body(PIECES);
            let (status, answer) = upload(&harness, token, length, body).await;
            assert_eq!(status, 403, "{case}, length {length:?}: {answer}");
            assert_eq!(answer["type"], "job_token_refused", "{case}: {answer}");
            assert!(
                !polled.load(Ordering::SeqCst),
                "{case}, length {length:?}: the body was read"
            );
        }
    }
}

/// Callers whose credential is not known share a small part of the memory for requests.
#[tokio::test(flavor = "multi_thread")]
async fn an_output_is_stored_while_unknown_callers_hold_all_they_may() {
    use conveyor_api::memory::{Holder, Pool};
    let harness = harness().await;
    let memory = &harness.running.state.memory;
    let _held = [(Pool::General, 32), (Pool::Spare, 4)].map(|(pool, mib)| {
        memory
            .hold(pool, Holder::Unknown, mib * 1024 * 1024)
            .expect("there is room")
    });
    assert!(memory.hold(Pool::General, Holder::Unknown, 1).is_none());
    let token = token_for(&harness, harness.tenant, ChronoDuration::minutes(5));
    let (status, answer) = upload(&harness, Some(&token), None, "a report".into()).await;
    assert_eq!(status, 201, "{answer}");
}

/// @verify=JOBOUT.2
#[tokio::test(flavor = "multi_thread")]
async fn an_output_upload_without_a_length_is_stored_whole() {
    let harness = harness().await;
    let token = token_for(&harness, harness.tenant, ChronoDuration::minutes(5));
    let body = Body::from_stream(tokio_stream::iter(
        ["the ", "report"].map(|piece| Ok::<_, Infallible>(Bytes::from_static(piece.as_bytes()))),
    ));
    let (status, stored) = upload(&harness, Some(&token), None, body).await;
    assert_eq!(status, 201, "{stored}");
    assert_eq!(stored["sha256"], hex(b"the report"), "{stored}");
    assert_eq!(stored["bytes"], 10, "{stored}");
}

/// @verify=JOBOUT.3
#[tokio::test(flavor = "multi_thread")]
async fn an_output_upload_is_refused_when_its_job_finishes_meanwhile() {
    let harness = harness().await;
    let token = token_for(&harness, harness.tenant, ChronoDuration::minutes(5));
    let (pieces, body) = tokio::sync::mpsc::channel::<Result<Bytes, Infallible>>(1);
    let body = Body::from_stream(tokio_stream::wrappers::ReceiverStream::new(body));
    let sent = async {
        // The second piece fits once the route has taken the first: the token was accepted.
        for piece in ["the ", "report"] {
            pieces
                .send(Ok(Bytes::from_static(piece.as_bytes())))
                .await
                .expect("the route reads the body");
        }
        let pool = &harness.running.state.pool;
        let job = store::jobs::get(pool, harness.tenant, harness.job_id)
            .await
            .expect("read the job")
            .expect("the job exists");
        let lease = job.lease_token.expect("a live lease");
        let finished =
            store::jobs::finish_succeeded(pool, harness.tenant, harness.job_id, lease).await;
        assert!(finished.expect("finish"), "the lease holder may finish");
        drop(pieces);
    };
    let ((status, answer), ()) = tokio::join!(upload(&harness, Some(&token), None, body), sent);
    assert_eq!(status, 403, "{answer}");
    assert_eq!(answer["type"], "job_token_refused", "{answer}");
}

#[tokio::test(flavor = "multi_thread")]
async fn a_result_is_recorded_without_finishing_the_job() {
    let harness = harness().await;
    let token = token_for(&harness, harness.tenant, ChronoDuration::minutes(5));

    // A successful result must carry every declared output, so the pod uploads first.
    let bytes = b"the report".to_vec();
    let (status, stored) = post_bytes(
        &harness,
        &format!("/api/jobs/{}/outputs/report.txt", harness.job_id),
        &token,
        bytes.clone(),
    )
    .await;
    assert_eq!(status, 201, "{stored}");

    let started = Utc::now();
    let result = json!({
        "schema": "runner/v1",
        "job_id": harness.job_id,
        "attempt": 1,
        "status": "succeeded",
        "error": null,
        "artefacts": [{
            "name": "report.txt",
            "sha256": hex(&bytes),
            "bytes": bytes.len() as i64,
            "content_type": "text/plain",
        }],
        "metrics": {},
        "started_at": started.to_rfc3339(),
        "finished_at": (started + ChronoDuration::seconds(2)).to_rfc3339(),
    });

    let response = reqwest::Client::new()
        .post(format!(
            "{}/api/jobs/{}/result",
            harness.running.base(),
            harness.job_id
        ))
        .header("authorization", format!("Bearer {token}"))
        .json(&result)
        .send()
        .await
        .expect("the route answers");
    let status = response.status().as_u16();
    let body = response.text().await.unwrap_or_default();
    assert_eq!(status, 202, "{body}");

    let job = store::jobs::get(&harness.running.state.pool, harness.tenant, harness.job_id)
        .await
        .expect("read the job")
        .expect("the job exists");
    assert_eq!(
        job.status, "running",
        "the pod recorded a verdict; it did not finish the job"
    );
    let run = store::runner::latest(&harness.running.state.pool, harness.tenant, harness.job_id)
        .await
        .expect("read the attempt")
        .expect("the attempt exists");
    assert_eq!(run.status, "reported");
    assert!(run.result.is_some());
}

/// The report is how the capability's own result document reaches the job row.
///
/// The pod's `RunResult` carries it (the media runner keeps what the capability returned), and
/// the server persists it on `job.payload.result` in the same transaction as the attempt's
/// verdict. `studio.render_finalize` reads exactly this member — before this write existed, a
/// live render could never satisfy its precondition.
#[tokio::test(flavor = "multi_thread")]
async fn a_successful_report_persists_the_capability_result_on_the_job() {
    let harness = harness().await;
    let token = token_for(&harness, harness.tenant, ChronoDuration::minutes(5));

    let bytes = b"the report".to_vec();
    let (status, stored) = post_bytes(
        &harness,
        &format!("/api/jobs/{}/outputs/report.txt", harness.job_id),
        &token,
        bytes.clone(),
    )
    .await;
    assert_eq!(status, 201, "{stored}");

    // The shape the render capability returns, optional members included: the server must store
    // it verbatim, not a re-derived projection of it.
    let capability = json!({
        "status": "completed",
        "output": "report.txt",
        "content_type": "text/plain",
        "bytes": bytes.len() as i64,
        "sha256": hex(&bytes),
        "duration_seconds": 2.5,
        "segments": [{"index": 0, "key": "19aa3f", "reused": true}],
        "reused": [0],
        "rendered": [],
        "loudness": {"integrated_lufs": -14.0, "true_peak_db": -1.0},
    });
    let started = Utc::now();
    let result = json!({
        "schema": "runner/v1",
        "job_id": harness.job_id,
        "attempt": 1,
        "status": "succeeded",
        "error": null,
        "artefacts": [{
            "name": "report.txt",
            "sha256": hex(&bytes),
            "bytes": bytes.len() as i64,
            "content_type": "text/plain",
        }],
        "metrics": {"duration_ms": 2500},
        "result": capability.clone(),
        "started_at": started.to_rfc3339(),
        "finished_at": (started + ChronoDuration::seconds(2)).to_rfc3339(),
    });

    let response = reqwest::Client::new()
        .post(format!(
            "{}/api/jobs/{}/result",
            harness.running.base(),
            harness.job_id
        ))
        .header("authorization", format!("Bearer {token}"))
        .json(&result)
        .send()
        .await
        .expect("the route answers");
    let status = response.status().as_u16();
    let body = response.text().await.unwrap_or_default();
    assert_eq!(status, 202, "{body}");

    let job = store::jobs::get(&harness.running.state.pool, harness.tenant, harness.job_id)
        .await
        .expect("read the job")
        .expect("the job exists");
    assert_eq!(
        job.payload["result"], capability,
        "the capability's document is persisted on the job exactly as it was reported"
    );
    assert_eq!(
        job.payload.as_object().map(|payload| payload.len()),
        Some(1),
        "the write is a merge under `result`, not a replacement of the job payload: {}",
        job.payload
    );
}

/// The report's payload write is fenced like every finish: a token whose job has already
/// finished writes neither the attempt's verdict nor the job's result document.
#[tokio::test(flavor = "multi_thread")]
async fn a_stale_report_writes_no_capability_result() {
    let harness = harness().await;
    let token = token_for(&harness, harness.tenant, ChronoDuration::minutes(5));

    let job = store::jobs::get(&harness.running.state.pool, harness.tenant, harness.job_id)
        .await
        .expect("read the job")
        .expect("the job exists");
    let finished = store::jobs::finish_succeeded(
        &harness.running.state.pool,
        harness.tenant,
        harness.job_id,
        job.lease_token.expect("a live lease"),
    )
    .await
    .expect("finish");
    assert!(finished, "the lease holder may finish");

    let bytes = b"the report".to_vec();
    let started = Utc::now();
    let result = json!({
        "schema": "runner/v1",
        "job_id": harness.job_id,
        "attempt": 1,
        "status": "succeeded",
        "error": null,
        "artefacts": [{
            "name": "report.txt",
            "sha256": hex(&bytes),
            "bytes": bytes.len() as i64,
            "content_type": "text/plain",
        }],
        "metrics": {},
        "result": {"output": "report.txt", "segments": []},
        "started_at": started.to_rfc3339(),
        "finished_at": (started + ChronoDuration::seconds(2)).to_rfc3339(),
    });
    let response = reqwest::Client::new()
        .post(format!(
            "{}/api/jobs/{}/result",
            harness.running.base(),
            harness.job_id
        ))
        .header("authorization", format!("Bearer {token}"))
        .json(&result)
        .send()
        .await
        .expect("the route answers");
    assert_eq!(
        response.status().as_u16(),
        403,
        "the row fence, not the MAC, refuses a finished job's report"
    );

    let job = store::jobs::get(&harness.running.state.pool, harness.tenant, harness.job_id)
        .await
        .expect("read the job")
        .expect("the job exists");
    assert!(
        job.payload.get("result").is_none(),
        "a stale report writes no capability result: {}",
        job.payload
    );
    let run = store::runner::latest(&harness.running.state.pool, harness.tenant, harness.job_id)
        .await
        .expect("read the attempt")
        .expect("the attempt exists");
    assert!(run.result.is_none(), "the attempt holds no verdict either");
}

/// A dispatched pod outlives the worker's claim, and the poll releases the lease between cycles.
///
/// `store::jobs::defer` leaves the row `pending` with `continuation = true` and no lease, which is
/// exactly the state a running pod finds it in most of the time. Requiring `running` there refused
/// every write that landed between two polls — measured live 2026-11-16 on the first real
/// dispatch: the executor finished in 10 s and its `POST /result` answered 403, so the job stayed
/// `pending` for ever. The attempt, not the claim, is what the pod's token authorizes.
#[tokio::test]
async fn a_deferred_attempt_can_still_read_its_input() {
    let harness = harness().await;
    let job = store::jobs::get(&harness._pg.runtime, harness.tenant, harness.job_id)
        .await
        .expect("read the job")
        .expect("the harness claimed it");
    let lease = job.lease_token.expect("the claim set a lease token");
    assert!(
        store::jobs::defer(
            &harness._pg.runtime,
            harness.tenant,
            harness.job_id,
            lease,
            std::time::Duration::from_secs(5),
        )
        .await
        .expect("defer"),
        "the lease holder may defer"
    );
    let deferred = store::jobs::get(&harness._pg.runtime, harness.tenant, harness.job_id)
        .await
        .expect("read")
        .expect("the row is still there");
    assert_eq!(deferred.status, "pending");
    assert!(deferred.continuation, "defer is what sets it");
    assert!(deferred.lease_until.is_none(), "the lease was released");

    let token = token_for(&harness, harness.tenant, ChronoDuration::minutes(5));
    let path = format!("/api/jobs/{}/inputs/source.txt", harness.job_id);
    let (status, _, bytes) = get(&harness, &path, &token).await;
    assert_eq!(
        status, 200,
        "a deferred attempt is still the live attempt, so its writes stand"
    );
    assert_eq!(bytes, harness.input_bytes);
}

#[tokio::test(flavor = "multi_thread")]
async fn progress_is_a_bounded_json_object_whatever_the_content_type() {
    let harness = harness().await;
    let token = token_for(&harness, harness.tenant, ChronoDuration::minutes(5));
    let path = format!("/api/jobs/{}/progress", harness.job_id);

    // `post_bytes` sends `application/octet-stream`; the route has always taken the bytes as
    // JSON regardless, and the extractor normalises the header before axum parses.
    let (status, body) = put_bytes(&harness, &path, &token, br#"{"percent": 40}"#.to_vec()).await;
    assert_eq!(status, 202, "a JSON object is accepted: {body}");

    let (status, body) = put_bytes(&harness, &path, &token, b"{not json".to_vec()).await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], "unprocessable", "{body}");

    let (status, body) = put_bytes(&harness, &path, &token, b"[]".to_vec()).await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(
        body["detail"], "the progress must be a JSON object",
        "{body}"
    );

    let over = vec![b' '; 4 * 1024 + 1];
    let (status, body) = put_bytes(&harness, &path, &token, over).await;
    assert_eq!(status, 413, "{body}");
    assert_eq!(body["type"], "progress_too_large", "{body}");
}

/// The `awaiting_otp` progress a paused login reports (#2109) is a status line the composer reads
/// back through `store::runner::latest` — the same call slice 3's poll loop makes. Nothing about
/// the job's status changes: the pod still owns the attempt.
#[tokio::test(flavor = "multi_thread")]
async fn the_awaiting_otp_progress_is_readable_by_the_composer() {
    let harness = harness().await;
    let token = token_for(&harness, harness.tenant, ChronoDuration::minutes(5));
    let path = format!("/api/jobs/{}/progress", harness.job_id);
    let (status, body) = put_bytes(
        &harness,
        &path,
        &token,
        br#"{"capability":"awaiting_otp"}"#.to_vec(),
    )
    .await;
    assert_eq!(status, 202, "{body}");

    let run = store::runner::latest(&harness.running.state.pool, harness.tenant, harness.job_id)
        .await
        .expect("read the attempt")
        .expect("the attempt exists");
    assert_eq!(
        run.progress,
        json!({"capability": "awaiting_otp"}),
        "the composer reads the pause from runner_run.progress"
    );
    let job = store::jobs::get(&harness.running.state.pool, harness.tenant, harness.job_id)
        .await
        .expect("read the job")
        .expect("the job exists");
    assert_eq!(
        job.status, "running",
        "the progress is a status line; the job's state is unchanged"
    );
}

#[tokio::test(flavor = "multi_thread")]
async fn a_result_that_is_not_runner_v1_is_refused() {
    let harness = harness().await;
    let token = token_for(&harness, harness.tenant, ChronoDuration::minutes(5));
    let path = format!("/api/jobs/{}/result", harness.job_id);

    let (status, body) = post_bytes(&harness, &path, &token, b"not json".to_vec()).await;
    assert_eq!(status, 422, "the bytes are not a JSON document: {body}");
    assert_eq!(body["type"], "unprocessable", "{body}");

    let (status, body) = post_bytes(&harness, &path, &token, b"{}".to_vec()).await;
    assert_eq!(
        status, 422,
        "a JSON object is not a runner/v1 result: {body}"
    );

    // Too many values is refused before any of them is built.
    let many = format!("[{}]", vec![r#"{"":0}"#; 40_000].join(","));
    let (status, body) = post_bytes(&harness, &path, &token, many.into_bytes()).await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["detail"], "the body holds too many values", "{body}");
}

/// The human read path is authenticated by a session, not the pod's job token: `dev:alice` is
/// the seeded tenant admin. Returns the status, content-type, ETag and raw bytes.
async fn human_get(
    harness: &Harness,
    path: &str,
    if_none_match: Option<&str>,
) -> (u16, Option<String>, Option<String>, Vec<u8>) {
    human_get_as(harness, path, None, if_none_match).await
}

/// The same read, optionally acting in another tenant through `x-active-tenant`: the isolation
/// proof. A caller who is not a member of that tenant must read nothing.
async fn human_get_as(
    harness: &Harness,
    path: &str,
    active_tenant: Option<&str>,
    if_none_match: Option<&str>,
) -> (u16, Option<String>, Option<String>, Vec<u8>) {
    let mut request = reqwest::Client::new()
        .get(format!("{}{path}", harness.running.base()))
        .header("authorization", "Bearer dev:alice");
    if let Some(tenant) = active_tenant {
        request = request.header("x-active-tenant", tenant);
    }
    if let Some(tag) = if_none_match {
        request = request.header("if-none-match", tag);
    }
    let response = request.send().await.expect("the route answers");
    let status = response.status().as_u16();
    let header = |name: &str| {
        response
            .headers()
            .get(name)
            .and_then(|value| value.to_str().ok())
            .map(str::to_owned)
    };
    let content_type = header("content-type");
    let etag = header("etag");
    (
        status,
        content_type,
        etag,
        response.bytes().await.unwrap_or_default().to_vec(),
    )
}

/// Upload the harness's declared output through the pod route, so the artefact row exists.
async fn upload_report(harness: &Harness, body: &[u8]) -> String {
    let token = token_for(harness, harness.tenant, ChronoDuration::minutes(5));
    let path = format!("/api/jobs/{}/outputs/report.txt", harness.job_id);
    let (status, stored) = post_bytes(harness, &path, &token, body.to_vec()).await;
    assert_eq!(status, 201, "uploading the declared output: {stored}");
    hex(body)
}

// @verify=studio-artefacts-1
#[tokio::test(flavor = "multi_thread")]
async fn human_list_returns_the_uploaded_artefact_with_its_sha() {
    let harness = harness().await;
    let body = b"the report".to_vec();
    let sha = upload_report(&harness, &body).await;

    let (status, content_type, _, bytes) = human_get(
        &harness,
        &format!("/api/jobs/{}/artefacts", harness.job_id),
        None,
    )
    .await;
    assert_eq!(status, 200, "{}", String::from_utf8_lossy(&bytes));
    assert_eq!(content_type.as_deref(), Some("application/json"));
    let list: Vec<Value> = serde_json::from_slice(&bytes).expect("a JSON array");
    assert_eq!(list.len(), 1);
    assert_eq!(list[0]["name"].as_str(), Some("report.txt"));
    assert_eq!(list[0]["sha256"].as_str(), Some(sha.as_str()));
    assert_eq!(list[0]["bytes"].as_i64(), Some(body.len() as i64));
    assert_eq!(list[0]["content_type"].as_str(), Some("text/plain"));
    assert!(
        list[0].get("object_key").is_none(),
        "the storage key is never published"
    );
}

// @verify=studio-artefacts-1
#[tokio::test(flavor = "multi_thread")]
async fn human_bytes_route_returns_the_stored_bytes_with_the_etag() {
    let harness = harness().await;
    let body = b"the report".to_vec();
    let sha = upload_report(&harness, &body).await;
    let path = format!("/api/jobs/{}/artefacts/report.txt", harness.job_id);

    let (status, content_type, etag, bytes) = human_get(&harness, &path, None).await;
    assert_eq!(status, 200, "{}", String::from_utf8_lossy(&bytes));
    assert_eq!(content_type.as_deref(), Some("text/plain"));
    assert_eq!(bytes, body, "the bytes are the ones the pod uploaded");
    assert_eq!(etag, Some(format!("\"{sha}\"")));

    let (status, _, _, bytes) = human_get(&harness, &path, etag.as_deref()).await;
    assert_eq!(status, 304, "a matching If-None-Match is a 304");
    assert!(bytes.is_empty());
}

#[tokio::test(flavor = "multi_thread")]
async fn an_unknown_job_is_a_404_on_both_human_routes() {
    let harness = harness().await;
    let unknown = Uuid::now_v7();

    let (status, _, _, bytes) =
        human_get(&harness, &format!("/api/jobs/{unknown}/artefacts"), None).await;
    assert_eq!(
        status,
        404,
        "an unknown job lists nothing: {}",
        String::from_utf8_lossy(&bytes)
    );

    let (status, _, _, _) = human_get(
        &harness,
        &format!("/api/jobs/{unknown}/artefacts/report.txt"),
        None,
    )
    .await;
    assert_eq!(status, 404, "an unknown job's artefact is not readable");
}

/// The typed 503: with object storage unconfigured the row is still listed, but its bytes cannot
/// be served, and the answer names the missing configuration rather than a 500.
///
/// The env mutation is process-wide by design: the gate runs this binary with `--test-threads=1`
/// and CI's nextest gives each test its own process.
// @verify=studio-artefacts-3
#[tokio::test(flavor = "multi_thread")]
async fn unconfigured_object_storage_is_a_typed_503() {
    let harness = harness().await;
    upload_report(&harness, b"the report").await;
    support::unset_env("CONVEYOR_S3_BACKEND");
    // CI's real-S3 shard exports the endpoint for the un-ignored wire tests; the unconfigured
    // case clears every S3 setting so no endpoint or memory backend is configured.
    support::unset_env("CONVEYOR_S3_ENDPOINT");
    support::unset_env("CONVEYOR_S3_ACCESS_KEY");
    support::unset_env("CONVEYOR_S3_SECRET_KEY");
    support::unset_env("CONVEYOR_S3_BUCKET");
    let (status, _, _, bytes) = human_get(
        &harness,
        &format!("/api/jobs/{}/artefacts/report.txt", harness.job_id),
        None,
    )
    .await;
    support::set_env("CONVEYOR_S3_BACKEND", "memory");
    assert_eq!(
        status,
        503,
        "unconfigured object storage is a typed 503: {}",
        String::from_utf8_lossy(&bytes)
    );
    let problem: Value = serde_json::from_slice(&bytes).expect("a problem document");
    assert!(
        problem
            .get("detail")
            .and_then(Value::as_str)
            .is_some_and(|detail| detail.contains("object storage is not configured")),
        "the 503 names the missing configuration: {problem}"
    );
}

// @verify=studio-artefacts-2
#[tokio::test(flavor = "multi_thread")]
async fn a_job_owned_by_another_tenant_is_unreadable() {
    let harness = harness().await;
    upload_report(&harness, b"the report").await;

    // A REAL second tenant holding its own job, run and artefact: the tenant predicate, not a
    // missing row, is what makes the read empty. A tenant that holds nothing would pass even if
    // the predicate were dropped from `runner::latest`/`artefacts_for_job`.
    let foreign = support::seed(&harness._pg, "dev-b", "bob", "Foreign").await;
    let foreign_job = store::jobs::enqueue(
        &harness._pg.runtime,
        foreign.tenant,
        "media.compile",
        "foreign-job",
        json!({}),
        None,
        3,
    )
    .await
    .expect("enqueue the foreign job")
    .expect("a fresh dedupe key");
    let claimed = store::jobs::claim(&harness._pg.runtime, foreign.tenant, 60)
        .await
        .expect("claim")
        .expect("the foreign job is due");
    store::runner::begin(
        &harness._pg.runtime,
        foreign.tenant,
        &NewRun {
            job_id: foreign_job,
            attempt: claimed.attempts,
            image: "registry.invalid/conveyor-media-ffmpeg:test",
            namespace: "conveyor-runners",
            job_name: "foreign-run",
            instruction: json!({}),
        },
    )
    .await
    .expect("begin the foreign run");
    let foreign_run = store::runner::latest(&harness._pg.runtime, foreign.tenant, foreign_job)
        .await
        .expect("latest")
        .expect("the foreign run exists");
    store::runner::insert_artefact(
        &harness._pg.runtime,
        foreign.tenant,
        foreign_run.id,
        &conveyor_store::runner::ArtefactRow {
            name: "secret.txt".into(),
            sha256: hex(b"the foreign bytes"),
            bytes: 17,
            content_type: "text/plain".into(),
            object_key: format!("{}/foreign/secret.txt", foreign.tenant.as_uuid()),
        },
    )
    .await
    .expect("insert the foreign artefact");

    // The row is real and unpublished to tenant A: the store predicate refuses both reads.
    assert!(
        store::jobs::get(&harness._pg.runtime, harness.tenant, foreign_job)
            .await
            .expect("job lookup")
            .is_none(),
        "tenant A must not resolve tenant B's job id"
    );
    assert!(
        store::runner::artefacts_for_job(&harness._pg.runtime, harness.tenant, foreign_job)
            .await
            .expect("artefact lookup")
            .is_empty(),
        "tenant A must not list tenant B's artefacts"
    );

    // Through the HTTP route, as tenant A: the same 404 the store answers.
    let (status, _, _, bytes) = human_get(
        &harness,
        &format!("/api/jobs/{foreign_job}/artefacts"),
        None,
    )
    .await;
    assert_eq!(
        status,
        404,
        "tenant A cannot list a tenant-B job's artefacts: {}",
        String::from_utf8_lossy(&bytes)
    );

    // A tenant the caller does not belong to: the active-tenant switch must not widen the read.
    let alien = Uuid::now_v7().to_string();

    let (status, _, _, bytes) = human_get_as(
        &harness,
        &format!("/api/jobs/{}/artefacts", harness.job_id),
        Some(&alien),
        None,
    )
    .await;
    assert!(
        status == 403 || status == 404,
        "a foreign tenant lists nothing: {status} {}",
        String::from_utf8_lossy(&bytes)
    );

    let (status, _, _, bytes) = human_get_as(
        &harness,
        &format!("/api/jobs/{}/artefacts/report.txt", harness.job_id),
        Some(&alien),
        None,
    )
    .await;
    assert!(
        status == 403 || status == 404,
        "a foreign tenant reads no bytes: {status} {}",
        String::from_utf8_lossy(&bytes)
    );
    assert!(bytes.is_empty() || status != 200);
}

#[tokio::test(flavor = "multi_thread")]
async fn a_known_job_with_no_artefacts_lists_empty_and_an_unknown_name_is_404() {
    let harness = harness().await;

    let (status, _, _, bytes) = human_get(
        &harness,
        &format!("/api/jobs/{}/artefacts", harness.job_id),
        None,
    )
    .await;
    assert_eq!(status, 200);
    let list: Vec<Value> = serde_json::from_slice(&bytes).expect("a JSON array");
    assert!(
        list.is_empty(),
        "a known job that produced nothing lists []"
    );

    let (status, _, _, _) = human_get(
        &harness,
        &format!("/api/jobs/{}/artefacts/missing.txt", harness.job_id),
        None,
    )
    .await;
    assert_eq!(status, 404, "a name outside the artefact set is a 404");
}
