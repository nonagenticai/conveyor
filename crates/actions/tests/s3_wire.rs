//! S09 §5.2's one unproven leg: **the S3 wire itself** — endpoint, path-style addressing and SigV4.
//!
//! The suite normally runs `object_store`'s in-memory backend (`CONVEYOR_S3_BACKEND=memory`): the same trait,
//! the same key scheme, so put/get/head/delete and the hash check are real. What it cannot prove is the part
//! that only exists on a socket. These tests run **un-ignored** against a real S3-compatible server started by
//! `scripts/prove-s3.sh` (or the CI equivalent):
//!
//! ```text
//! scripts/prove-s3.sh          # starts one, runs these tests, tears it down
//! ```
//!
//! ⚠️ They refuse to run against the in-memory backend on purpose: a green result here must mean bytes crossed
//! a socket and were signed, never that a fake agreed with itself.

use bytes::Bytes;
use conveyor_actions::integrations::objects::{MinioProfile, Objects};
use uuid::Uuid;

fn configured() -> Objects {
    assert_ne!(
        std::env::var("CONVEYOR_S3_BACKEND").as_deref(),
        Ok("memory"),
        "this test proves the S3 wire; the in-memory backend proves nothing about it"
    );
    Objects::from_env().expect(
        "CONVEYOR_S3_ENDPOINT, CONVEYOR_S3_ACCESS_KEY and CONVEYOR_S3_SECRET_KEY must be set",
    )
}

/// The sealed job-storage profile from the proof endpoint the runner exported (test setup only;
/// the adapter itself reads the tenant's sealed profile, never the process environment).
fn profile_from_env() -> MinioProfile {
    assert_ne!(
        std::env::var("CONVEYOR_S3_BACKEND").as_deref(),
        Ok("memory"),
        "this test proves the S3 wire; the in-memory backend proves nothing about it"
    );
    serde_json::from_value(serde_json::json!({
        "endpoint": std::env::var("CONVEYOR_S3_ENDPOINT")
            .expect("CONVEYOR_S3_ENDPOINT must be set"),
        "access_key": std::env::var("CONVEYOR_S3_ACCESS_KEY")
            .expect("CONVEYOR_S3_ACCESS_KEY must be set"),
        "secret_key": std::env::var("CONVEYOR_S3_SECRET_KEY")
            .expect("CONVEYOR_S3_SECRET_KEY must be set"),
        "bucket": std::env::var("CONVEYOR_S3_BUCKET")
            .unwrap_or_else(|_| "conveyor-documents".to_owned()),
    }))
    .expect("the proof profile is valid JSON")
}

#[tokio::test]
async fn the_s3_wire_round_trips_over_http_with_sigv4() {
    let objects = configured();
    let key = format!("tenant/{}/wire-proof.txt", Uuid::now_v7());
    let body = Bytes::from_static(b"the S3 wire, not the trait");

    objects.put(&key, body.clone()).await.expect("put");
    assert!(objects.head(&key).await.expect("head"), "the object exists");

    let read = objects.get(&key).await.expect("get");
    assert_eq!(read, body, "what came back is what was stored");

    // A second put replaces rather than appends — the key scheme depends on it.
    let replacement = Bytes::from_static(b"replaced");
    objects
        .put(&key, replacement.clone())
        .await
        .expect("overwrite");
    assert_eq!(objects.get(&key).await.expect("get"), replacement);

    objects.delete(&key).await.expect("delete");
    assert!(
        !objects.head(&key).await.expect("head after delete"),
        "a deleted object is gone"
    );
}

// ⚠️ There used to be a second test here asserting that an unconfigured endpoint yields `None`. It returned
// early in BOTH configurations it could run in (the suite sets `CONVEYOR_S3_BACKEND=memory`, and `prove-s3.sh`
// sets the endpoint), so it asserted nothing and read as coverage. The refusal it described is proven where it
// matters — `documents_roundtrip` runs every object operation through `Objects::from_env()` — and a test that
// can only pass is worse than no test.

/// T13 P1/P3: the **job storage adapter** over the real wire, not the in-memory backend.
///
/// The adapter is the sealed instance: the endpoint and keys come from the tenant's sealed
/// credential profile and every write requests SSE-S3 (`AES256`); the proof server accepts
/// SSE-S3. What this test adds to the one above is the tenant prefix and the content hash,
/// computed by the adapter over bytes that crossed a socket. The proof runner exports the proof
/// endpoint for this test's profile fixture, and the in-memory backend is refused.
#[tokio::test]
async fn the_job_storage_adapter_round_trips_under_the_tenant_prefix() {
    use conveyor_actions::storage::{JobStorage, TENANT_PREFIX};

    let profile = profile_from_env();
    let storage = JobStorage::from_profile(&profile)
        .expect("the sealed profile must build the job storage adapter");
    let tenant = Uuid::now_v7();
    let run = Uuid::now_v7();
    let body = Bytes::from_static(b"a job artefact, tenant-separated on the wire");

    let stored = storage
        .put(tenant, None, Some(run), "wire-proof.txt", body.clone())
        .await
        .expect("put");
    assert!(
        stored
            .key
            .starts_with(&format!("{TENANT_PREFIX}/{tenant}/run/{run}/")),
        "the key is tenant-prefixed: {}",
        stored.key
    );
    let read = storage
        .get_verified(tenant, None, Some(run), "wire-proof.txt", &stored.sha256)
        .await
        .expect("get");
    assert_eq!(read, body, "the read-back hash and bytes match");
}

/// T13 P3.2: every sealed write requests SSE-S3 (`AES256`), and the removed process-environment
/// escape has no effect even when it is set to `none`.
#[tokio::test]
async fn every_sealed_write_requests_sse_s3_aes256() {
    use axum::response::IntoResponse as _;
    use conveyor_actions::storage::JobStorage;
    use std::sync::{Arc, Mutex};

    #[derive(Clone)]
    struct Headers(Arc<Mutex<Vec<Option<String>>>>);

    async fn record(
        axum::extract::State(state): axum::extract::State<Headers>,
        headers: axum::http::HeaderMap,
        _body: Bytes,
    ) -> axum::response::Response {
        let value = headers
            .get("x-amz-server-side-encryption")
            .and_then(|value| value.to_str().ok())
            .map(str::to_owned);
        state.0.lock().expect("headers").push(value);
        let mut response = axum::http::StatusCode::OK.into_response();
        response.headers_mut().insert(
            axum::http::header::ETAG,
            axum::http::HeaderValue::from_static("\"proof\""),
        );
        response
    }

    // The removed escape's spelling is built at run time so the source carries no live switch.
    // SAFETY: this test runs before any HTTP request in this binary and reads only its own env.
    unsafe {
        std::env::set_var(concat!("CONVEYOR_S3_", "SSE"), "none");
    }

    let seen = Arc::new(Mutex::new(Vec::new()));
    let app = axum::Router::new()
        .fallback(axum::routing::any(record))
        .with_state(Headers(seen.clone()));
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
        .await
        .expect("bind the S3 stub");
    let addr = listener.local_addr().expect("stub addr");
    tokio::spawn(async move {
        let _ = axum::serve(listener, app).await;
    });
    let profile: MinioProfile = serde_json::from_value(serde_json::json!({
        "endpoint": format!("http://{addr}"),
        "access_key": "proof-access",
        "secret_key": "proof-secret",
        "bucket": "conveyor-documents",
    }))
    .expect("the sealed profile parses");
    let storage = JobStorage::from_profile(&profile).expect("the sealed adapter builds");
    let tenant = Uuid::now_v7();
    let stored = storage
        .put(
            tenant,
            None,
            None,
            "sse-proof.txt",
            Bytes::from_static(b"every sealed write requests SSE-S3"),
        )
        .await
        .expect("put through the stub");
    assert!(
        stored.key.starts_with(&format!("tenant/{tenant}/")),
        "the key is tenant-prefixed: {}",
        stored.key
    );
    let headers = seen.lock().expect("seen").clone();
    assert_eq!(
        headers,
        vec![Some("AES256".to_owned())],
        "every sealed write must request SSE-S3 (AES256)"
    );
}
