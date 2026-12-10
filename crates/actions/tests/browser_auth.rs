// @verify=P1.1 — a tenant session is applied to the recording (#1802 P1).
// @verify=P1.2 — no session keeps the old path; a bad session is a typed refusal.
// @verify=M5A-BC-7.1 — a tenant login is sealed like the session (#2109; owner 2026-12-10).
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

mod support;

use conveyor_actions::media::{LOGIN_SECRET_PREFIX, SESSION_SECRET_PREFIX};
use conveyor_store::begin_scoped;
use conveyor_store::secret::{SecretError, take_named_tx};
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
