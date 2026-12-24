// @verify=P1.1 — a tenant session is applied to the recording (#1802 P1).
// @verify=P1.2 — no session keeps the old path; a bad session is a typed refusal.
// @verify=M5A-BC-7.1 — a tenant login is sealed like the session (#2109; owner 2026-12-10).
// @verify=M5A-BC-7.2 — an OTP gate is reserved at enqueue, answered through the approval gate,
// sealed under the reserved name and served exactly once (#2109).
//! The authenticated `media.record_browser` input (#1802 P1, #2109; owner decisions 2026-12-07
//! and 2026-12-10).
//!
//! The session and the login are write-only payloads, never job parameters and never tenant
//! documents: the action seals each in the tenant secret store under a generated
//! `media.session.<uuid>` / `media.login.<uuid>` name, puts only that name (and the
//! work-directory path) in the job, and the pod's byte route opens and DELETES the secret as it
//! materialises the file. These tests assert on the row the dispatcher will read and on the
//! secret table, so a cookie, a username or a password can never appear in the job, the
//! documents routes, the params or a log line.
//!
//! The one-time code crosses the same way but LATER: the action reserves `inputs/otp.json` and a
//! `media.otp.<uuid>` NAME with no row, the pod reports `awaiting_otp`, a person answers the
//! ordinary `approvals.request` gate with `requires_answer: true`, the composer seals the answer
//! under the reserved name, and the pod's late read consumes it once.

use crate::support;

use std::io::{Read, Write};
use std::net::TcpListener;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use chrono::{Duration as ChronoDuration, Utc};
use conveyor_actions::media::{LOGIN_SECRET_PREFIX, OTP_SECRET_PREFIX, SESSION_SECRET_PREFIX};
use conveyor_store::begin_scoped;
use conveyor_store::secret::{SecretError, create_secret_tx, take_named_tx};
use serde_json::{Value, json};

/// A Playwright `storageState` payload with one cookie. The value is distinctive so a test can
/// prove it never reaches the serialized job or the document store.
const SESSION_COOKIE_VALUE: &str = "SECRET-1802-COOKIE-VALUE";

fn storage_state() -> Value {
    json!({
        "cookies": [{
            "name": "session",
            "value": SESSION_COOKIE_VALUE,
            "domain": "app.example.test",
            "path": "/",
            "expires": -1,
            "httpOnly": true,
            "secure": true,
            "sameSite": "Lax",
        }],
        "origins": [],
    })
}

/// The `job` row the dispatcher claims, newest first for that kind.
async fn latest_payload(pg: &support::Pg, tenant: conveyor_domain::TenantId, kind: &str) -> Value {
    let mut tx = begin_scoped(&pg.runtime, tenant).await.expect("scope");
    let (payload,): (Value,) =
        sqlx::query_as("SELECT payload FROM job WHERE kind = $1 ORDER BY created_at DESC LIMIT 1")
            .bind(kind)
            .fetch_one(&mut *tx)
            .await
            .expect("the action enqueued a job");
    tx.commit().await.expect("commit");
    payload
}

async fn job_count(pg: &support::Pg, tenant: conveyor_domain::TenantId) -> i64 {
    let mut tx = begin_scoped(&pg.runtime, tenant).await.expect("scope");
    let count: i64 =
        sqlx::query_scalar("SELECT count(*) FROM job WHERE kind = 'media.record_browser'")
            .fetch_one(&mut *tx)
            .await
            .expect("count the jobs");
    tx.commit().await.expect("commit");
    count
}

/// Every secret this tenant holds: `(name, scope, ciphertext)`.
async fn secret_rows(
    pg: &support::Pg,
    tenant: conveyor_domain::TenantId,
) -> Vec<(String, String, Vec<u8>)> {
    let mut tx = begin_scoped(&pg.runtime, tenant).await.expect("scope");
    let rows: Vec<(String, String, Vec<u8>)> =
        sqlx::query_as("SELECT name, scope, ciphertext FROM secret ORDER BY name")
            .fetch_all(&mut *tx)
            .await
            .expect("read the secret table");
    tx.commit().await.expect("commit");
    rows
}

/// @verify=P1.1 — the action seals the payload under the reserved name, the job declares only the
/// file path and the secret name, and the documents routes cannot see the session. The secret is
/// consumed exactly once, by the same store call the pod's byte route makes.
#[tokio::test]
async fn records_with_a_sealed_tenant_session() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let (status, body) = running
        .invoke(
            "media.record_browser",
            "dev:alice",
            json!({
                "url": "https://app.example.test/walkthrough",
                "allow_network": true,
                "part_id": "auth001",
                "duration_ms": 1000,
                "width": 320,
                "height": 240,
                "session": storage_state(),
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert!(
        !body.to_string().contains(SESSION_COOKIE_VALUE),
        "the action's result must not echo the payload: {body}"
    );

    let payload = latest_payload(&pg, seeded.tenant, "media.record_browser").await;
    let params = &payload["params"];
    // The executor is handed a work-directory file the pod materialises; the payload is sealed in
    // the secret store, and only its name travels.
    assert_eq!(
        params["session"],
        json!("inputs/session.storage-state.json"),
        "{payload}"
    );
    let secret_name = params["session_secret"]
        .as_str()
        .expect("the job names the sealed session");
    assert!(
        secret_name.starts_with(SESSION_SECRET_PREFIX),
        "the reserved prefix is the name's contract: {secret_name}"
    );
    assert!(
        params.get("session_document").is_none(),
        "the removed document path must not reappear: {payload}"
    );
    assert!(
        params.get("documents").is_none(),
        "the documents map is input-only: {payload}"
    );
    // The session is NOT a document input: no tenant document is involved at all.
    assert_eq!(
        payload["inputs"],
        json!([]),
        "the session must not be declared as a document input: {payload}"
    );
    assert_eq!(
        payload["outputs"][0]["name"],
        json!("auth001.mp4"),
        "the recording still declares its video under the part's name: {payload}"
    );

    // The serialized job the dispatcher stores and logs must not repeat the cookie or the
    // storage-state shape.
    let serialised = payload.to_string();
    assert!(
        !serialised.contains(SESSION_COOKIE_VALUE),
        "a cookie value reached the job payload: {serialised}"
    );
    assert!(
        !serialised.contains("cookies"),
        "the session payload reached the job: {serialised}"
    );

    // The secret is sealed at rest under the reserved name, in the job scope, and the ciphertext
    // carries none of the cookie bytes.
    let secrets = secret_rows(&pg, seeded.tenant).await;
    assert_eq!(secrets.len(), 1, "one session secret");
    let (name, scope, ciphertext) = &secrets[0];
    assert_eq!(name.as_str(), secret_name);
    assert_eq!(scope.as_str(), "job");
    assert!(
        !ciphertext
            .windows(SESSION_COOKIE_VALUE.len())
            .any(|window| window == SESSION_COOKIE_VALUE.as_bytes()),
        "the value must be sealed, not stored in plaintext"
    );

    // The tenant documents routes cannot see it: no document row exists, and the live list is
    // empty.
    let (status, documents) = running
        .invoke("documents.list", "dev:alice", json!({}), None, None, None)
        .await;
    assert_eq!(status, 200, "{documents}");
    assert_eq!(
        documents["output"]["items"],
        json!([]),
        "a sealed session is not a tenant document: {documents}"
    );

    // The same call the pod route makes: open the row, delete it in the same transaction, and
    // hand the bytes to the work directory. A second attempt finds nothing — no retry re-reads a
    // consumed session.
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope");
    let bytes = take_named_tx(&mut tx, seeded.tenant, secret_name)
        .await
        .expect("the sealed session opens");
    tx.commit().await.expect("the delete commits with the read");
    assert_eq!(
        serde_json::from_slice::<Value>(&bytes).expect("the storage state is JSON"),
        storage_state(),
        "the pod materialises exactly the payload the caller sealed"
    );

    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope");
    let again = take_named_tx(&mut tx, seeded.tenant, secret_name).await;
    tx.commit().await.expect("commit");
    assert!(
        matches!(again, Err(SecretError::NotFound)),
        "a consumed secret cannot be opened twice: {again:?}"
    );
    assert!(
        secret_rows(&pg, seeded.tenant).await.is_empty(),
        "no residue may remain after materialisation"
    );
}

/// The tenant's login: a site, a username and password, and the selectors the executor drives.
const LOGIN_USERNAME_VALUE: &str = "alice@example.test";
const LOGIN_PASSWORD_VALUE: &str = "SECRET-2109-LOGIN-PASSWORD";

fn login() -> Value {
    json!({
        "url": "https://app.example.test/login",
        "username": LOGIN_USERNAME_VALUE,
        "password": LOGIN_PASSWORD_VALUE,
        "username_selector": "#email",
        "password_selector": "#password",
        "submit_selector": "button[type=submit]",
        "success_selector": "#home",
    })
}

/// @verify=M5A-BC-7.1 — the login is sealed under the reserved name, the job declares only the
/// file path and the secret name, and no credential reaches the job payload, the result or a
/// document row. The secret is consumed exactly once, by the same store call the pod's byte route
/// makes.
#[tokio::test]
async fn records_with_a_sealed_login() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let (status, body) = running
        .invoke(
            "media.record_browser",
            "dev:alice",
            json!({
                "url": "https://app.example.test/walkthrough",
                "allow_network": true,
                "part_id": "login001",
                "duration_ms": 1000,
                "width": 320,
                "height": 240,
                "login": login(),
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert!(
        !body.to_string().contains(LOGIN_PASSWORD_VALUE)
            && !body.to_string().contains(LOGIN_USERNAME_VALUE),
        "the action's result must not echo the login: {body}"
    );

    let payload = latest_payload(&pg, seeded.tenant, "media.record_browser").await;
    let params = &payload["params"];
    // The executor is handed a work-directory file the pod materialises; the payload is sealed in
    // the secret store, and only its name travels.
    assert_eq!(params["login"], json!("inputs/login.json"), "{payload}");
    let secret_name = params["login_secret"]
        .as_str()
        .expect("the job names the sealed login");
    assert!(
        secret_name.starts_with(LOGIN_SECRET_PREFIX),
        "the reserved prefix is the name's contract: {secret_name}"
    );
    // The login is NOT a document input: no tenant document is involved at all.
    assert_eq!(
        payload["inputs"],
        json!([]),
        "the login must not be declared as a document input: {payload}"
    );
    let serialised = payload.to_string();
    assert!(
        !serialised.contains(LOGIN_PASSWORD_VALUE)
            && !serialised.contains(LOGIN_USERNAME_VALUE)
            && !serialised.contains("username_selector"),
        "the login payload reached the job: {serialised}"
    );

    // The secret is sealed at rest under the reserved name, in the job scope, and the ciphertext
    // carries none of the credential bytes.
    let secrets = secret_rows(&pg, seeded.tenant).await;
    assert_eq!(secrets.len(), 1, "one login secret");
    let (name, scope, ciphertext) = &secrets[0];
    assert_eq!(name.as_str(), secret_name);
    assert_eq!(scope.as_str(), "job");
    assert!(
        !ciphertext
            .windows(LOGIN_PASSWORD_VALUE.len())
            .any(|window| window == LOGIN_PASSWORD_VALUE.as_bytes()),
        "the value must be sealed, not stored in plaintext"
    );

    // The tenant documents routes cannot see it.
    let (status, documents) = running
        .invoke("documents.list", "dev:alice", json!({}), None, None, None)
        .await;
    assert_eq!(status, 200, "{documents}");
    assert_eq!(
        documents["output"]["items"],
        json!([]),
        "a sealed login is not a tenant document: {documents}"
    );

    // The same call the pod route makes: open the row, delete it in the same transaction.
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope");
    let bytes = take_named_tx(&mut tx, seeded.tenant, secret_name)
        .await
        .expect("the sealed login opens");
    tx.commit().await.expect("the delete commits with the read");
    assert_eq!(
        serde_json::from_slice::<Value>(&bytes).expect("the login is JSON"),
        login(),
        "the pod materialises exactly the payload the caller sealed"
    );
    assert!(
        secret_rows(&pg, seeded.tenant).await.is_empty(),
        "no residue may remain after materialisation"
    );
}

/// @verify=M5A-BC-7.1 — a document routed to the reserved login name is refused, so the sealed
/// secret cannot be bypassed with a tenant-readable document. Nothing is enqueued.
#[tokio::test]
async fn refuses_a_document_at_the_reserved_login_name() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let (status, body) = running
        .invoke(
            "media.record_browser",
            "dev:alice",
            json!({
                "html": "<p>reserved login</p>",
                "duration_ms": 1000,
                "width": 320,
                "height": 240,
                "documents": {"login.json": uuid::Uuid::new_v4()},
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert!(
        body.to_string().contains("login.json"),
        "the refusal names the reserved file: {body}"
    );
    assert_eq!(
        job_count(&pg, seeded.tenant).await,
        0,
        "a refused call enqueues nothing"
    );
}

/// @verify=artefact-name.declaration
///
/// A screenshot step named `P7` would declare the artefact `P7.png`, which violates
/// `runner_artefact_name_format` (`^[a-z][a-z0-9_.-]{0,63}$`). The declaration boundary refuses
/// it with a 422 naming the artefact and the format, before any job row exists — never a
/// database-constraint 500 at upload (the live defect: 22 errors on 2026-12-23).
#[tokio::test]
async fn a_record_step_name_outside_the_artefact_format_is_refused_at_declaration() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let (status, body) = running
        .invoke(
            "media.record_browser",
            "dev:alice",
            json!({
                "html": "<p>uppercase step name</p>",
                "duration_ms": 1000,
                "width": 320,
                "height": 240,
                "steps": [{"kind": "screenshot", "name": "P7"}],
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    let rendered = body.to_string();
    assert!(
        rendered.contains("P7.png") && rendered.contains("^[a-z][a-z0-9_.-]{0,63}$"),
        "the refusal names the artefact P7.png and the format: {body}"
    );
    assert_eq!(
        job_count(&pg, seeded.tenant).await,
        0,
        "a refused declaration enqueues nothing"
    );
}

/// The one-time answer a person types: distinctive, so a test can prove it never reaches the job
/// payload, the secret's ciphertext or a refusal.
const OTP_CODE_VALUE: &str = "654321";

/// The login as the two-factor site needs it: the password fields, then a challenge the executor
/// pauses on.
fn otp_login() -> Value {
    let mut login = login();
    login["otp"] = json!({
        "otp_selector": "#otp",
        "submit_selector": "#verify",
        "wait_ms": 120_000,
    });
    login
}

/// @verify=M5A-BC-7.2 — a login that declares a challenge reserves the OTP pair at enqueue with
/// NO row; the person's answer is taken through the existing `approvals.request` /
/// `approvals.decide` gate (requires_answer, short expiry, the code in the note), sealed under the
/// reserved name exactly as the composer will, and served exactly once — write-once, serve-once,
/// delete. No code reaches the job payload, the action's result or the ciphertext in plaintext.
#[tokio::test]
async fn an_otp_gate_is_served_once() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    // `projects.create` resolves the code against the tenant's active catalogue, and the dev
    // principal seed alone carries no project_type row; install the shipped catalogue first.
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    let running = support::Running::start(&pg).await;

    // The gate's parent. Slice 3 requires the walkthrough's caller to name a project when an OTP
    // login is declared (the composer has no run id); this test is that caller.
    let (status, project) = running
        .invoke(
            "projects.create",
            "dev:alice",
            json!({
                "title": format!("OTP gate {}", uuid::Uuid::now_v7().simple()),
                "project_type_code": "delivery",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{project}");
    let project_id = project["output"]["id"]
        .as_str()
        .expect("the project id")
        .to_owned();

    let (status, body) = running
        .invoke(
            "media.record_browser",
            "dev:alice",
            json!({
                "url": "https://app.example.test/walkthrough",
                "allow_network": true,
                "part_id": "otp001",
                "duration_ms": 1000,
                "width": 320,
                "height": 240,
                "login": otp_login(),
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert!(
        !body.to_string().contains(LOGIN_PASSWORD_VALUE)
            && !body.to_string().contains(OTP_CODE_VALUE),
        "the action's result must not echo a credential or a code: {body}"
    );

    let payload = latest_payload(&pg, seeded.tenant, "media.record_browser").await;
    let params = &payload["params"];
    assert_eq!(params["login"], json!("inputs/login.json"), "{payload}");
    // The late transfer is DECLARED: the file the pod waits for and the secret NAME the answer
    // will be sealed under. No code is anywhere in the job.
    assert_eq!(params["otp"], json!("inputs/otp.json"), "{payload}");
    let otp_secret = params["otp_secret"]
        .as_str()
        .expect("the job names the reserved OTP secret");
    assert!(
        otp_secret.starts_with(OTP_SECRET_PREFIX),
        "the reserved prefix is the name's contract: {otp_secret}"
    );
    let login_secret = params["login_secret"]
        .as_str()
        .expect("the job names the sealed login");
    assert_ne!(
        otp_secret, login_secret,
        "the two transfers are distinct rows"
    );
    let serialised = payload.to_string();
    assert!(
        !serialised.contains(OTP_CODE_VALUE)
            && !serialised.contains(LOGIN_PASSWORD_VALUE)
            && !serialised.contains("otp_selector"),
        "no credential, selector or code may reach the job: {serialised}"
    );

    // Only the login is sealed at enqueue. The OTP secret exists as a NAME only: there is no row
    // to serve until a person answers, so the pod's first polls are the ordinary 404.
    let secrets = secret_rows(&pg, seeded.tenant).await;
    assert_eq!(secrets.len(), 1, "one login secret; no OTP row yet");
    assert_eq!(secrets[0].0.as_str(), login_secret);
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope");
    let early = take_named_tx(&mut tx, seeded.tenant, otp_secret).await;
    tx.commit().await.expect("commit");
    assert!(
        matches!(early, Err(SecretError::NotFound)),
        "nothing may be served before the answer is sealed: {early:?}"
    );

    // The person is asked through the existing gate: a question that REQUIRES an answer, with a
    // short expiry, and the description names the site, never the username.
    let expires_at = Utc::now() + ChronoDuration::minutes(3);
    let (status, gate) = running
        .invoke(
            "approvals.request",
            "dev:alice",
            json!({
                "project_id": project_id,
                "gate": "media.record_browser",
                "kind": "otp",
                "description": "enter the one-time code for app.example.test",
                "requires_answer": true,
                "expires_at": expires_at.to_rfc3339(),
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{gate}");
    assert_eq!(
        gate["output"]["requires_answer"],
        json!(true),
        "the gate is an answer, not a yes/no: {gate}"
    );
    let approval_id = gate["output"]["id"]
        .as_str()
        .expect("the gate id")
        .to_owned();
    let description = gate["output"]["description"]
        .as_str()
        .unwrap_or_default()
        .to_owned();
    assert!(
        description.contains("app.example.test") && !description.contains(LOGIN_USERNAME_VALUE),
        "the ask names the site, never the username: {description}"
    );

    // Another principal holds the second factor, so the requester exclusion cannot block it.
    let (status, decided) = running
        .invoke(
            "approvals.decide",
            support::REVIEWER,
            json!({
                "approval_id": approval_id,
                "decision": "approve",
                "note": OTP_CODE_VALUE,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{decided}");

    // The code the person answered with is the decision's note — the primitive's contract.
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope");
    let (note,): (Option<String>,) =
        sqlx::query_as("SELECT note FROM approval_decision WHERE approval_id = $1")
            .bind(uuid::Uuid::parse_str(&approval_id).expect("uuid"))
            .fetch_one(&mut *tx)
            .await
            .expect("the decision row");
    tx.commit().await.expect("commit");
    assert_eq!(note.as_deref(), Some(OTP_CODE_VALUE));

    // The composer's seal — the exact store call slice 3 will make: the answer under the reserved
    // name, sealed, job-scoped, write-once.
    let answer = json!({"code": note.expect("the answer")});
    let bytes = serde_json::to_vec(&answer).expect("the answer is JSON");
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope");
    create_secret_tx(&mut tx, seeded.tenant, otp_secret, &bytes, "job")
        .await
        .expect("the answer is sealed under the reserved name");
    tx.commit().await.expect("commit the sealed answer");
    let again = {
        let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
            .await
            .expect("scope");
        let result = create_secret_tx(&mut tx, seeded.tenant, otp_secret, &bytes, "job").await;
        tx.commit().await.expect("commit");
        result
    };
    assert!(
        matches!(again, Err(SecretError::NameTaken(_))),
        "the reserved name is write-once: a second seal is refused: {again:?}"
    );

    // Sealed at rest: the row is job-scoped and the ciphertext carries none of the code.
    let secrets = secret_rows(&pg, seeded.tenant).await;
    let (_, scope, ciphertext) = secrets
        .iter()
        .find(|(name, _, _)| name == otp_secret)
        .expect("the sealed answer is in the store");
    assert_eq!(scope.as_str(), "job");
    assert!(
        !ciphertext
            .windows(OTP_CODE_VALUE.len())
            .any(|window| window == OTP_CODE_VALUE.as_bytes()),
        "the code must be sealed, not stored in plaintext"
    );

    // The pod's late read — the exact store call the byte route makes — serves the answer once.
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope");
    let served = take_named_tx(&mut tx, seeded.tenant, otp_secret)
        .await
        .expect("the sealed answer opens");
    tx.commit().await.expect("the delete commits with the read");
    assert_eq!(
        serde_json::from_slice::<Value>(&served).expect("the answer is JSON"),
        answer,
        "the pod materialises exactly the answer the person gave"
    );
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope");
    let twice = take_named_tx(&mut tx, seeded.tenant, otp_secret).await;
    tx.commit().await.expect("commit");
    assert!(
        matches!(twice, Err(SecretError::NotFound)),
        "a code is single-use: the row is gone after the read: {twice:?}"
    );
    // The OTP transfer leaves no residue; the job's login row is still sealed (this test never
    // dispatched the pod), which is exactly the session's documented post-enqueue state.
    let leftovers: Vec<String> = secret_rows(&pg, seeded.tenant)
        .await
        .into_iter()
        .map(|(name, _, _)| name)
        .collect();
    assert_eq!(leftovers, vec![login_secret.to_owned()]);
}

/// @verify=M5A-BC-7.2 — a wait longer than the job's wall clock is refused at enqueue, and a
/// reserved document name may not be bypassed: both refusals happen before a job or a secret
/// exists.
#[tokio::test]
async fn refuses_an_otp_wait_outside_the_wall_clock() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let mut login = otp_login();
    login["otp"]["wait_ms"] = json!(conveyor_actions::media::OTP_WAIT_MAX_MS + 1);
    let (status, body) = running
        .invoke(
            "media.record_browser",
            "dev:alice",
            json!({
                "html": "<p>otp too long</p>",
                "duration_ms": 1000,
                "width": 320,
                "height": 240,
                "login": login,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert!(
        body.to_string().contains("otp.wait_ms"),
        "the refusal names the wait: {body}"
    );
    assert!(
        !body.to_string().contains(LOGIN_PASSWORD_VALUE),
        "no refusal may echo the login: {body}"
    );

    // A document may not be routed to the code's reserved file: that would be a second,
    // tenant-readable way to answer the challenge.
    let (status, body) = running
        .invoke(
            "media.record_browser",
            "dev:alice",
            json!({
                "html": "<p>reserved otp</p>",
                "duration_ms": 1000,
                "width": 320,
                "height": 240,
                "documents": {"otp.json": uuid::Uuid::new_v4()},
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert!(
        body.to_string().contains("otp.json"),
        "the refusal names the reserved file: {body}"
    );

    assert_eq!(
        job_count(&pg, seeded.tenant).await,
        0,
        "a refused call enqueues nothing"
    );
    assert!(
        secret_rows(&pg, seeded.tenant).await.is_empty(),
        "a refused call seals nothing"
    );
}

/// @verify=P1.2 — the old document path is refused by name, an inline payload that is not the
/// storageState object is refused, and a document routed to the reserved work-directory name is
/// refused. Nothing is enqueued or sealed for a refused call.
#[tokio::test]
async fn refuses_a_malformed_session() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    // The removed `session_document` spelling is an unknown field, refused by the closed schema.
    let (status, body) = running
        .invoke(
            "media.record_browser",
            "dev:alice",
            json!({
                "html": "<p>inline session</p>",
                "duration_ms": 1000,
                "width": 320,
                "height": 240,
                "session_document": uuid::Uuid::new_v4(),
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert!(
        body.to_string().contains("session_document"),
        "the refusal names the removed field: {body}"
    );
    assert!(
        !body.to_string().contains(SESSION_COOKIE_VALUE),
        "no refusal may echo a cookie value: {body}"
    );

    // A session that is not the Playwright storageState object is refused before it is sealed.
    let (status, body) = running
        .invoke(
            "media.record_browser",
            "dev:alice",
            json!({
                "html": "<p>inline session</p>",
                "duration_ms": 1000,
                "width": 320,
                "height": 240,
                "session": "not-a-storage-state",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert!(
        body.to_string().contains("session"),
        "the refusal names the field: {body}"
    );

    // A document may not be routed to the name reserved for the sealed session: that would be a
    // second, tenant-readable way to pass a session.
    let (status, body) = running
        .invoke(
            "media.record_browser",
            "dev:alice",
            json!({
                "html": "<p>inline session</p>",
                "duration_ms": 1000,
                "width": 320,
                "height": 240,
                "documents": {"session.storage-state.json": uuid::Uuid::new_v4()},
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert!(
        body.to_string().contains("reserved"),
        "the refusal names the reserved name: {body}"
    );

    assert_eq!(
        job_count(&pg, seeded.tenant).await,
        0,
        "a refused session enqueues no recording"
    );
    assert!(
        secret_rows(&pg, seeded.tenant).await.is_empty(),
        "a refused session seals nothing"
    );
}

/// The Base32 of the RFC 6238 Appendix B SHA-1 secret "12345678901234567890".
const TOTP_SECRET: &str = "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ";

/// The login as a TOTP realm needs it: the password fields, then a challenge whose code the
/// executor generates from the sealed Base32 secret. No `wait_ms` is needed because no person
/// answers.
fn totp_login() -> Value {
    let mut login = login();
    login["otp"] = json!({
        "otp_selector": "#otp",
        "submit_selector": "#verify",
        "totp_secret": TOTP_SECRET,
    });
    login
}

/// The browser-driving half needs Chromium and a TOTP fixture realm; it is skipped here, and the
/// code-generation half is asserted directly against the executor's own helper.
/// @verify=DF-U6.1 — a sealed TOTP login is sealed like any login, reserves NO `inputs/otp.json`
/// transfer and NO `media.otp.*` secret name (so the composer opens no approval gate), never
/// echoes the secret or password into the job or the result, refuses a malformed secret by field
/// without echoing it, and the RFC 6238 code generator matches the published test vectors.
#[tokio::test]
async fn sealed_totp_login_skips_the_approval_gate() {
    // RFC 6238 Appendix B vectors (SHA-1, 30 s step), truncated to 6 digits.
    for (unix, expected) in [
        (59_u64, "287082"),
        (1_111_111_109, "081804"),
        (1_234_567_890, "005924"),
    ] {
        assert_eq!(
            conveyor_media::browser::record::totp_code_at(TOTP_SECRET, unix)
                .expect("the TOTP vector secret decodes"),
            expected,
            "RFC 6238 vector T={unix}"
        );
    }

    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    // A malformed secret is refused at input time, by field, without echoing the value; nothing
    // is enqueued or sealed.
    let bad_secret = "NOT-BASE32-SECRET-VALUE!!";
    let mut bad_login = login();
    bad_login["otp"] = json!({
        "otp_selector": "#otp",
        "submit_selector": "#verify",
        "totp_secret": bad_secret,
    });
    let (status, body) = running
        .invoke(
            "media.record_browser",
            "dev:alice",
            json!({
                "url": "https://app.example.test/walkthrough",
                "allow_network": true,
                "part_id": "totp002",
                "duration_ms": 1000,
                "width": 320,
                "height": 240,
                "login": bad_login,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    let refusal = body.to_string();
    assert!(
        refusal.contains("totp_secret"),
        "the refusal names the secret's field: {body}"
    );
    assert!(
        !refusal.contains(bad_secret) && !refusal.contains(LOGIN_PASSWORD_VALUE),
        "no refusal may echo the secret or password: {body}"
    );
    assert_eq!(
        job_count(&pg, seeded.tenant).await,
        0,
        "a malformed TOTP secret enqueues nothing"
    );
    assert!(
        secret_rows(&pg, seeded.tenant).await.is_empty(),
        "a malformed TOTP secret seals nothing"
    );

    // The sealed TOTP login: the login document carries the secret into the encrypted job secret,
    // and the job declares no OTP transfer and no OTP secret name.
    let (status, body) = running
        .invoke(
            "media.record_browser",
            "dev:alice",
            json!({
                "url": "https://app.example.test/walkthrough",
                "allow_network": true,
                "part_id": "totp001",
                "duration_ms": 1000,
                "width": 320,
                "height": 240,
                "login": totp_login(),
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let result = body.to_string();
    assert!(
        !result.contains(TOTP_SECRET)
            && !result.contains(LOGIN_PASSWORD_VALUE)
            && !result.contains(LOGIN_USERNAME_VALUE),
        "the action's result must not echo the login or its TOTP secret: {body}"
    );

    let payload = latest_payload(&pg, seeded.tenant, "media.record_browser").await;
    let params = &payload["params"];
    assert_eq!(params["login"], json!("inputs/login.json"), "{payload}");
    let login_secret = params["login_secret"]
        .as_str()
        .expect("the job names the sealed login");
    assert!(
        login_secret.starts_with(LOGIN_SECRET_PREFIX),
        "the reserved prefix is the name's contract: {login_secret}"
    );
    assert!(
        params.get("otp").is_none(),
        "a TOTP login awaits no human-answer document: {payload}"
    );
    assert!(
        params.get("otp_secret").is_none(),
        "a TOTP login reserves no late answer secret and opens no approval gate: {payload}"
    );
    let serialised = payload.to_string();
    for leaked in [
        TOTP_SECRET,
        LOGIN_PASSWORD_VALUE,
        LOGIN_USERNAME_VALUE,
        "totp_secret",
        "otp_selector",
    ] {
        assert!(
            !serialised.contains(leaked),
            "the login payload leaked {leaked:?} into the job: {serialised}"
        );
    }

    // Only the login itself is sealed at rest, job-scoped, and the ciphertext carries neither the
    // secret nor the password in plaintext.
    let secrets = secret_rows(&pg, seeded.tenant).await;
    assert_eq!(secrets.len(), 1, "only the login secret is sealed");
    let (name, scope, ciphertext) = &secrets[0];
    assert_eq!(name.as_str(), login_secret);
    assert_eq!(scope.as_str(), "job");
    for plain in [TOTP_SECRET, LOGIN_PASSWORD_VALUE] {
        assert!(
            !ciphertext
                .windows(plain.len())
                .any(|window| window == plain.as_bytes()),
            "the value must be sealed, not stored in plaintext"
        );
    }

    // The pod materialises exactly the login document (with its totp secret) and leaves no
    // residue; the login document is the only credential transfer.
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope");
    let bytes = take_named_tx(&mut tx, seeded.tenant, login_secret)
        .await
        .expect("the sealed login opens");
    tx.commit().await.expect("commit the read");
    assert_eq!(
        serde_json::from_slice::<Value>(&bytes).expect("the login is JSON"),
        totp_login(),
        "the pod materialises the login with its sealed TOTP secret"
    );
    assert!(
        secret_rows(&pg, seeded.tenant).await.is_empty(),
        "no residue may remain after materialisation"
    );

    // No approval row was opened for the TOTP login.
    let approvals: i64 = sqlx::query_scalar("SELECT count(*) FROM approval WHERE tenant_id = $1")
        .bind(seeded.tenant_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("count the tenant's approvals");
    assert_eq!(approvals, 0, "a sealed TOTP login opens no approval gate");
}

/// The loopback TOTP login fixture: `/login` poses a password + TOTP challenge, `/verify`
/// checks the RFC 6238 code, and `/app` serves the authenticated page only with the `sid=ok`
/// cookie.
const LIVE_LOGIN_PAGE: &str = r#"<!doctype html>
<html><head><meta charset="utf-8"><title>Login</title></head>
<body>
<input id="user"><input id="pass" type="password">
<button id="signin" type="button">Sign in</button>
<div id="otp-box" style="display:none">
  <input id="otp" autocomplete="one-time-code">
  <button id="otp-submit" type="button">Verify</button>
</div>
<p id="login-error"></p>
<script>
document.getElementById('signin').addEventListener('click', () => {
  const user = document.getElementById('user').value;
  const pass = document.getElementById('pass').value;
  if (user === 'alice' && pass === 'fixture-password-live') {
    document.getElementById('otp-box').style.display = 'block';
  } else {
    document.getElementById('login-error').textContent = 'bad credentials';
  }
});
document.getElementById('otp-submit').addEventListener('click', async () => {
  const code = document.getElementById('otp').value;
  const response = await fetch('/verify?code=' + encodeURIComponent(code));
  if (response.ok) {
    document.cookie = 'sid=ok; path=/';
    window.location.href = '/app';
  } else {
    document.getElementById('login-error').textContent = 'bad code';
  }
});
</script></body></html>
"#;

const LIVE_TOTP_PASSWORD: &str = "fixture-password-live";

const LIVE_PROTECTED_PAGE: &str = r#"<!doctype html>
<html><head><meta charset="utf-8"><title>Protected app</title></head>
<body><h1 id="protected-title">authenticated</h1></body></html>
"#;

#[derive(Default)]
struct AuthHits {
    verified: AtomicUsize,
    landed: AtomicUsize,
}

fn live_code(target: &str) -> String {
    let Some((_, query)) = target.split_once('?') else {
        return String::new();
    };
    for pair in query.split('&') {
        if let Some((key, value)) = pair.split_once('=')
            && key == "code"
        {
            return value.to_string();
        }
    }
    String::new()
}

fn spawn_live_totp_server() -> (u16, Arc<AuthHits>) {
    let listener = TcpListener::bind("127.0.0.1:0").expect("bind a loopback port");
    let port = listener.local_addr().expect("the loopback port").port();
    let hits = Arc::new(AuthHits::default());
    let server_hits = hits.clone();
    std::thread::spawn(move || {
        for stream in listener.incoming() {
            let Ok(mut stream) = stream else { break };
            let hits = server_hits.clone();
            std::thread::spawn(move || {
                let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
                let mut request = [0u8; 8192];
                let read = stream.read(&mut request).unwrap_or(0);
                let request = String::from_utf8_lossy(&request[..read]);
                let target = request
                    .lines()
                    .next()
                    .unwrap_or("")
                    .split_whitespace()
                    .nth(1)
                    .unwrap_or("/");
                let path = target.split('?').next().unwrap_or(target);
                let lowercase = request.to_ascii_lowercase();
                let (status, content_type, body) = match path {
                    "/login" => (
                        "200 OK",
                        "text/html; charset=utf-8",
                        LIVE_LOGIN_PAGE.to_string(),
                    ),
                    "/verify" => {
                        let code = live_code(target);
                        let now = SystemTime::now()
                            .duration_since(UNIX_EPOCH)
                            .map(|elapsed| elapsed.as_secs())
                            .unwrap_or(0);
                        let valid = [now.saturating_sub(30), now, now + 30].iter().any(|secs| {
                            conveyor_media::browser::record::totp_code_at(TOTP_SECRET, *secs)
                                .ok()
                                .as_deref()
                                == Some(code.as_str())
                        });
                        if valid {
                            hits.verified.fetch_add(1, Ordering::SeqCst);
                            ("200 OK", "text/plain; charset=utf-8", "ok".to_string())
                        } else {
                            (
                                "401 Unauthorized",
                                "text/plain; charset=utf-8",
                                "bad".to_string(),
                            )
                        }
                    }
                    "/app" => {
                        if lowercase.contains("cookie:") && lowercase.contains("sid=ok") {
                            hits.landed.fetch_add(1, Ordering::SeqCst);
                            (
                                "200 OK",
                                "text/html; charset=utf-8",
                                LIVE_PROTECTED_PAGE.to_string(),
                            )
                        } else {
                            (
                                "403 Forbidden",
                                "text/plain; charset=utf-8",
                                "not authenticated".to_string(),
                            )
                        }
                    }
                    other => (
                        "404 Not Found",
                        "text/plain; charset=utf-8",
                        format!("missing {other}"),
                    ),
                };
                let response = format!(
                    "HTTP/1.1 {status}\r\ncontent-type: {content_type}\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                    body.len()
                );
                let _ = stream.write_all(response.as_bytes());
            });
        }
    });
    (port, hits)
}

/// Whether a browser the media executor can launch is installed on this host. CI's checks-shard
/// job keeps `/opt/google` (the reclaim no longer deletes it), sets `CHROME_BIN` to its binary
/// and installs ffmpeg/ffprobe; a missing tool fails the test loudly via `require_browser_tools`.
fn chrome_available() -> bool {
    if let Some(configured) = std::env::var_os("CHROME_BIN")
        && std::path::Path::new(&configured).is_file()
    {
        return true;
    }
    [
        "/usr/bin/chromium",
        "/usr/bin/google-chrome",
        "/usr/bin/google-chrome-stable",
        "/opt/google/chrome/google-chrome",
        "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
    ]
    .iter()
    .any(|path| std::path::Path::new(path).is_file())
}

/// Hard-fail when a required browser/media tool is missing. Owner decision 2026-12-17 (D8):
/// a silent `return` made a missing prerequisite look like a passing real-browser test (#3437).
fn require_browser_tools() {
    let mut missing = Vec::new();
    if !chrome_available() {
        missing.push("Chrome/Chromium (set CHROME_BIN or install chromium)");
    }
    for tool in ["ffmpeg", "ffprobe"] {
        if !conveyor_media::common::process::available(tool) {
            missing.push(tool);
        }
    }
    assert!(
        missing.is_empty(),
        "precondition failed: missing required tool(s): {}",
        missing.join(", ")
    );
}

/// `media.record_browser` completes a live TOTP login against a loopback fixture with the sealed
/// login transfer: the generated RFC 6238 code is accepted, the browser lands on the
/// authenticated page with the session cookie, and no approval gate is opened.
// @verify=DI-5.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn live_totp_login_lands_without_approvals() {
    require_browser_tools();
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let (port, hits) = spawn_live_totp_server();
    let running = support::Running::start(&pg).await;

    let login_url = format!("http://127.0.0.1:{port}/login");
    let app_url = format!("http://127.0.0.1:{port}/app");
    let login = json!({
        "url": login_url,
        "username": "alice",
        "password": LIVE_TOTP_PASSWORD,
        "username_selector": "#user",
        "password_selector": "#pass",
        "submit_selector": "#signin",
        "success_selector": "#protected-title",
        "timeout_ms": 15000,
        "otp": {
            "otp_selector": "#otp",
            "submit_selector": "#otp-submit",
            "totp_secret": TOTP_SECRET,
        },
    });
    let (status, body) = running
        .invoke(
            "media.record_browser",
            "dev:alice",
            json!({
                "allow_network": true,
                "allow_private_network": true,
                "part_id": "totplive",
                "duration_ms": 5000,
                "fps": 10,
                "width": 320,
                "height": 240,
                "login": login,
                "steps": [
                    {"kind": "goto", "url": app_url},
                    {"kind": "wait_for_text", "text": "authenticated", "timeout_ms": 15000},
                    {"kind": "mark", "key": "landed"}
                ],
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert!(
        !body.to_string().contains(TOTP_SECRET) && !body.to_string().contains(LIVE_TOTP_PASSWORD),
        "the action result never echoes the secret or password: {body}"
    );

    let payload = latest_payload(&pg, seeded.tenant, "media.record_browser").await;
    let params = &payload["params"];
    assert_eq!(params["login"], json!("inputs/login.json"), "{payload}");
    assert!(
        params.get("otp").is_none() && params.get("otp_secret").is_none(),
        "a TOTP login reserves no pending answer and opens no approval gate: {payload}"
    );
    let login_secret = params["login_secret"]
        .as_str()
        .expect("the job names the sealed login");
    assert!(login_secret.starts_with(LOGIN_SECRET_PREFIX));

    let approvals_before: i64 =
        sqlx::query_scalar("SELECT count(*) FROM approval WHERE tenant_id = $1")
            .bind(seeded.tenant_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("count the tenant's approvals");
    assert_eq!(
        approvals_before, 0,
        "a TOTP login opens no approval gate at enqueue"
    );

    // Materialise the sealed login exactly as the pod's byte route does: open the row and
    // delete it in the same transaction, write the bytes to `inputs/login.json`.
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope");
    let bytes = take_named_tx(&mut tx, seeded.tenant, login_secret)
        .await
        .expect("the sealed TOTP login opens");
    tx.commit().await.expect("commit the read");

    let nanos = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|elapsed| elapsed.as_nanos())
        .unwrap_or_default();
    let base = std::env::temp_dir().join(format!(
        "conveyor-actions-totp-live-{}-{nanos}",
        std::process::id()
    ));
    let work_dir = base.join("work");
    let out_dir = base.join("out");
    std::fs::create_dir_all(work_dir.join("inputs")).expect("create the work inputs");
    std::fs::create_dir_all(&out_dir).expect("create the output directory");
    std::fs::write(work_dir.join("inputs/login.json"), &bytes)
        .expect("write the materialised login document");
    let config = conveyor_media::common::Config {
        service: "conveyor-actions-test".to_string(),
        work_dir: work_dir.clone(),
        out_dir,
    };

    let result = conveyor_media::browser::record::record(params, &config)
        .await
        .expect("the live TOTP login completes and lands on the authenticated page");
    assert_eq!(
        result["login"],
        json!({"applied": true, "otp": true}),
        "{result}"
    );
    assert_eq!(result["capture"], json!("live_time"), "{result}");
    let steps: Vec<&str> = result["steps"]
        .as_array()
        .expect("the result lists the executed steps")
        .iter()
        .filter_map(Value::as_str)
        .collect();
    assert!(
        steps.contains(&"goto") && steps.contains(&"wait_for_text"),
        "the post-login landing steps ran: {result}"
    );
    assert!(
        hits.verified.load(Ordering::SeqCst) >= 1,
        "the generated TOTP code was accepted by the fixture"
    );
    assert!(
        hits.landed.load(Ordering::SeqCst) >= 1,
        "the authenticated page was served with the session cookie"
    );
    assert!(
        !work_dir.join("inputs/login.json").exists(),
        "the materialised login document is deleted as the executor reads it"
    );
    let rendered = result.to_string();
    assert!(
        !rendered.contains(TOTP_SECRET) && !rendered.contains(LIVE_TOTP_PASSWORD),
        "the recording result never carries the secret or password: {rendered}"
    );
    let approvals_after: i64 =
        sqlx::query_scalar("SELECT count(*) FROM approval WHERE tenant_id = $1")
            .bind(seeded.tenant_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("count the tenant's approvals");
    assert_eq!(
        approvals_after, 0,
        "a live TOTP login completes without opening an approval gate"
    );
}
