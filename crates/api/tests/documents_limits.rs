//! S09 §7 (b): the upload limits are refusals with stable problem documents, not truncations.
//!
//! Three refusals, each proved at its own boundary:
//!
//! - **10 MiB exactly is accepted; 10 MiB + 1 is `413`.** The cap is a byte count on the decoded payload, so
//!   the test supplies both sides rather than trusting the arithmetic.
//! - **A content type off the allowlist is `415`** — `application/octet-stream` is the one a caller reaches for
//!   when it does not know, and accepting it would make every later sniff meaningless.
//! - **Bytes that contradict their declared type are `415`** — an HTML file claiming `application/pdf`, which is
//!   the stored-XSS shape the plan names as trap 6.
//!
//! ⚠️ The transport envelope matters here too: a 10 MiB payload travels as ~14 MB of base64, so the router's body
//! limit is 16 MiB. Before that layer existed axum refused the legal upload with its own 413 and the action's cap
//! was unreachable over HTTP — the reason this file uploads a real 10 MiB body instead of asserting the constant.

use crate::support;

use base64::Engine as _;
use conveyor_actions::documents::{
    CreateLimit, MAX_UPLOAD_BYTES, MAX_VIDEO_UPLOAD_BYTES, ensure_created_file_fits,
    ensure_upload_fits,
};
use serde_json::{Value, json};

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

#[tokio::test(flavor = "multi_thread")]
async fn the_ten_mebibyte_cap_is_a_refusal_at_the_byte() {
    let pg = support::Pg::fresh().await;
    support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    // ── exactly at the cap: accepted ────────────────────────────────────────────────────
    let at_cap = vec![b'a'; 10 * 1024 * 1024];
    let encoded = base64::engine::general_purpose::STANDARD.encode(&at_cap);
    let (status, body) = running
        .invoke(
            "documents.create",
            "dev:alice",
            json!({
                "title": "At the cap",
                "content_type": "text/plain",
                "content_base64": encoded,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "10 MiB exactly is legal: {body}");
    assert_eq!(output(&body)["size_bytes"], 10 * 1024 * 1024);

    // ── one byte over: 413 with a problem document ─────────────────────────────────────
    let over = vec![b'a'; 10 * 1024 * 1024 + 1];
    let encoded = base64::engine::general_purpose::STANDARD.encode(&over);
    let (status, body) = running
        .invoke(
            "documents.create",
            "dev:alice",
            json!({
                "title": "Over the cap",
                "content_type": "text/plain",
                "content_base64": encoded,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 413, "one byte over is refused: {body}");
    assert!(
        body.get("type").is_some() && body.get("status").is_some(),
        "a refusal is RFC 9457 problem+json: {body}"
    );

    // Nothing was written for either refusal.
    let count: i64 = sqlx::query_scalar("SELECT count(*) FROM document")
        .fetch_one(&pg.super_pool)
        .await
        .expect("count documents");
    assert_eq!(count, 1, "only the accepted upload left a row");

    running.shutdown().await;
}

#[tokio::test(flavor = "multi_thread")]
async fn a_content_type_off_the_allowlist_is_refused() {
    let pg = support::Pg::fresh().await;
    support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    for content_type in ["application/octet-stream", "application/xml"] {
        let (status, body) = running
            .invoke(
                "documents.create",
                "dev:alice",
                json!({
                    "title": "Refused",
                    "content_type": content_type,
                    "content_base64": base64::engine::general_purpose::STANDARD.encode(b"hello"),
                }),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 415, "{content_type} must be refused: {body}");
    }

    let count: i64 = sqlx::query_scalar("SELECT count(*) FROM document")
        .fetch_one(&pg.super_pool)
        .await
        .expect("count documents");
    assert_eq!(count, 0, "a refused type writes nothing");

    running.shutdown().await;
}

#[tokio::test(flavor = "multi_thread")]
async fn bytes_that_contradict_their_declared_type_are_refused() {
    let pg = support::Pg::fresh().await;
    support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    // An HTML document claiming to be a PDF: the magic-byte check is the only thing between this and a stored
    // XSS served from a route that sets a PDF content type.
    let (status, body) = running
        .invoke(
            "documents.create",
            "dev:alice",
            json!({
                "title": "Not a PDF",
                "content_type": "application/pdf",
                "content_base64": base64::engine::general_purpose::STANDARD
                    .encode(b"<html><script>alert(1)</script></html>"),
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 415, "a fake PDF is refused: {body}");

    // A PNG whose signature is wrong is refused even though `image/png` is on the allowlist.
    let (status, body) = running
        .invoke(
            "documents.create",
            "dev:alice",
            json!({
                "title": "Not a PNG",
                "content_type": "image/png",
                "content_base64": base64::engine::general_purpose::STANDARD.encode(b"not a png"),
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 415, "a fake PNG is refused: {body}");

    // A real PNG signature is accepted, so the check is a check and not a blanket refusal.
    let mut png = vec![0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];
    png.extend_from_slice(b"rest of the file");
    let (status, body) = running
        .invoke(
            "documents.create",
            "dev:alice",
            json!({
                "title": "A real PNG header",
                "content_type": "image/png",
                "content_base64": base64::engine::general_purpose::STANDARD.encode(&png),
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "a real PNG signature passes: {body}");

    running.shutdown().await;
}

/// @verify=REQMEM.9
#[test]
fn a_file_in_one_call_has_a_lower_limit_than_a_media_output() {
    let limit = CreateLimit::default();
    let bytes = 120 * 1024 * 1024;
    assert!(ensure_created_file_fits(limit, "video/mp4", bytes).is_ok());
    let error = ensure_created_file_fits(limit, "video/mp4", bytes + 1).unwrap_err();
    assert_eq!((error.status, error.code), (413, "payload_too_large"));
    assert!(ensure_upload_fits("video/mp4", MAX_VIDEO_UPLOAD_BYTES).is_ok());
    assert!(ensure_created_file_fits(limit, "text/plain", MAX_UPLOAD_BYTES + 1).is_err());
}

/// The test configuration, with a value for the size setting.
fn config_with_limit(
    pg: &support::Pg,
    mib: &str,
) -> Result<conveyor_api::Config, conveyor_api::ConfigError> {
    conveyor_api::Config::from_lookup(|key| match key {
        "DATABASE_URL" | "DATABASE_LISTEN_URL" => Some(pg.runtime_url.clone()),
        "DATABASE_MIGRATE_URL" => Some(pg.owner_url.clone()),
        "CONVEYOR_DEV_AUTH" => Some("1".into()),
        "BIND_ADDR" => Some("127.0.0.1:0".into()),
        "APP_KEY" => Some("conveyor".into()),
        "CONVEYOR_DOCUMENT_CREATE_MAX_MIB" => Some(mib.to_owned()),
        _ => None,
    })
}

async fn create_text(running: &support::Running, len: usize) -> (u16, Value) {
    let content = base64::engine::general_purpose::STANDARD.encode(vec![b'a'; len]);
    let input = json!({
        "title": "A text",
        "content_type": "text/plain",
        "content_base64": content,
    });
    running
        .invoke("documents.create", "dev:alice", input, None, None, None)
        .await
}

/// @verify=REQMEM.24
#[tokio::test(flavor = "multi_thread")]
async fn the_file_limit_of_one_call_is_a_setting() {
    let pg = support::Pg::fresh().await;
    support::seed(&pg, "dev-a", "alice", "Alice").await;
    let config = config_with_limit(&pg, "1").expect("the limit is usable");
    let running = support::Running::start_with_config(config).await;
    let limit = 1024 * 1024;

    let (status, body) = create_text(&running, limit).await;
    assert_eq!(status, 201, "{body}");
    let (status, body) = create_text(&running, limit + 1).await;
    assert_eq!(status, 413, "{body}");
    assert_eq!(body["type"], "payload_too_large", "{body}");
    let detail = body["detail"].as_str().unwrap_or_default();
    assert!(detail.contains("the cap is 1048576"), "{body}");

    // The limit of the request body follows the same setting.
    let (status, body) = crate::watched_body::post(
        &running.state,
        "/api/actions/documents.create/invocations",
        &[("authorization", "Bearer dev:alice")],
        " ".repeat(4 * limit).into(),
    )
    .await;
    assert_eq!(status, 413, "{body}");
    let detail = body["detail"].as_str().unwrap_or_default();
    assert!(detail.contains("a file of at most 1 MiB"), "{body}");

    running.shutdown().await;
}

/// @verify=REQMEM.25
#[tokio::test(flavor = "multi_thread")]
async fn a_file_limit_that_does_not_fit_is_refused_at_startup() {
    let pg = support::Pg::fresh().await;
    for (value, reason) in [
        ("0", "not a whole number of MiB"),
        ("1.5", "not a whole number of MiB"),
        ("many", "not a whole number of MiB"),
        ("257", "not a whole number of MiB"),
        ("127", "the largest value is 126"),
        ("256", "the largest value is 126"),
    ] {
        let error = config_with_limit(&pg, value).expect_err(value).to_string();
        assert!(
            error.starts_with("CONVEYOR_DOCUMENT_CREATE_MAX_MIB is invalid: "),
            "{error}"
        );
        assert!(error.contains(reason), "{value}: {error}");
    }
    for (value, mib) in [("1", 1), ("126", 126), (" ", 120)] {
        let config = config_with_limit(&pg, value).expect(value);
        assert_eq!(config.document_create_limit, CreateLimit::of_mib(mib));
        let sources = config.integration_sources();
        assert_eq!(sources.document_create_limit, CreateLimit::of_mib(mib));
    }
}

/// @verify=REQMEM.27
#[tokio::test(flavor = "multi_thread")]
async fn a_stored_document_over_the_file_limit_is_still_returned() {
    let pg = support::Pg::fresh().await;
    support::seed(&pg, "dev-a", "alice", "Alice").await;
    let len = 2 * 1024 * 1024;
    let before = support::Running::start(&pg).await;
    let (status, created) = create_text(&before, len).await;
    assert_eq!(status, 201, "{created}");
    let id = output(&created)["id"].as_str().expect("an id").to_owned();
    before.shutdown().await;

    let config = config_with_limit(&pg, "1").expect("the limit is usable");
    let running = support::Running::start_with_config(config).await;
    let (status, body) = create_text(&running, len).await;
    assert_eq!(status, 413, "a new file of that size: {body}");

    let response = reqwest::Client::new()
        .get(format!("{}/api/documents/{id}/content", running.base()))
        .header("authorization", "Bearer dev:alice")
        .send()
        .await
        .expect("the route answers");
    assert_eq!(response.status().as_u16(), 200);
    let bytes = response.bytes().await.expect("the whole document");
    assert!(bytes == vec![b'a'; len], "{} bytes came back", bytes.len());
    let (status, body) = running
        .invoke(
            "documents.download",
            "dev:alice",
            json!({"id": id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{}", body["detail"]);

    running.shutdown().await;
}
