//! #2740 (F3) — `media.capture_static_insert` and `media.render_static_insert` at the action
//! level: the stored document carries provenance and stripped counts, oversized/empty captures
//! are refused with no document stored, a sanitized insert enqueues one `media.render_html` PNG
//! job carrying the cleaned HTML and the requested viewport/name, and a non-HTML or unknown
//! document is refused before any job row is written.

#[path = "support/mod.rs"]
mod support;

use base64::Engine as _;
use serde_json::{Value, json};

/// A real 1×1 PNG so `documents.create` accepts the image/png fixture.
const PNG_1X1: &str = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg==";

const CAPTURE_FIXTURE: &str = r#"<!doctype html>
<html lang="nl">
<head><title>Bevestig uw afspraak</title></head>
<body>
  <script>window.track('x');</script>
  <main>
    <p><a href="https://app.example/b/AbCdEf123456/confirm">Afspraak bevestigen</a></p>
    <img src="https://tracker.example/pixel.gif" alt="">
    <img src="https://app.example/static/brand/mark-48.png" alt="" width="24" height="24">
  </main>
</body>
</html>"#;

async fn create_document(
    running: &support::Running,
    title: &str,
    content_type: &str,
    bytes: &[u8],
) -> String {
    let encoded = base64::engine::general_purpose::STANDARD.encode(bytes);
    let (status, body) = running
        .invoke(
            "documents.create",
            "dev:alice",
            json!({
                "title": title,
                "content_type": content_type,
                "content_base64": encoded,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    body["output"]["id"]
        .as_str()
        .expect("the document id")
        .to_owned()
}

async fn download_bytes(running: &support::Running, id: &str) -> Vec<u8> {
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
    assert_eq!(status, 200, "{body}");
    base64::engine::general_purpose::STANDARD
        .decode(
            body["output"]["content_base64"]
                .as_str()
                .expect("the bytes"),
        )
        .expect("the download decodes")
}

/// @verify=INS-1.2 — the stored document carries the provenance record and stripped counts.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn stored_insert_carries_provenance_and_stripped_counts() {
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let html = r#"<!doctype html><html><body>
      <script>track()</script>
      <img src="https://a.example/one.gif">
      <img src="https://b.example/two.gif">
      <p>hello</p>
    </body></html>"#;
    let message_id = "2fy3YsBY3glkpcXVXz92iM";
    let captured_at = "2026-12-15T08:02:27Z";
    let run_address = "demo.burger+1797321732@example.org";
    let deployed_sha = "a56a3676ed36b48a1d51e327ae3f88c9166fa49c";

    let (status, body) = running
        .invoke(
            "media.capture_static_insert",
            "dev:alice",
            json!({
                "html": html,
                "source_message_id": message_id,
                "captured_at": captured_at,
                "run_address": run_address,
                "deployed_sha": deployed_sha,
                "origin": "https://app.example",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let output = &body["output"];
    assert_eq!(output["stripped_pixels"], 2, "{output}");
    assert_eq!(output["stripped_scripts"], 1, "{output}");

    let document = &output["document"];
    assert_eq!(document["status"], "active", "{document}");
    assert_eq!(document["content_type"], "text/html", "{document}");
    let meta = &document["meta"];
    assert_eq!(meta["source_message_id"], message_id, "{meta}");
    assert_eq!(meta["captured_at"], captured_at, "{meta}");
    assert_eq!(meta["run_address"], run_address, "{meta}");
    assert_eq!(meta["deployed_sha"], deployed_sha, "{meta}");
    assert_eq!(meta["stripped_pixels"], 2, "{meta}");
    assert_eq!(meta["stripped_scripts"], 1, "{meta}");

    let document_id = document["id"].as_str().expect("the document id");
    let stored = download_bytes(&running, document_id).await;
    assert_eq!(
        meta["size_bytes"].as_i64(),
        Some(stored.len() as i64),
        "the meta carries the stored byte size: {meta}"
    );
    let stored_text = String::from_utf8(stored.clone()).expect("the stored HTML is UTF-8");
    assert!(!stored_text.contains("<script"), "{stored_text}");
    assert!(!stored_text.contains("a.example"), "{stored_text}");
    assert!(!stored_text.contains("b.example"), "{stored_text}");
    assert!(stored_text.contains("hello"), "{stored_text}");
}

/// @verify=INS-1.3 — an oversized or empty capture is refused; no document is stored.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn oversized_and_empty_capture_are_refused() {
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let oversized = format!("<html><body><p>{}</p></body></html>", "a".repeat(600_000));
    let (status, body) = running
        .invoke(
            "media.capture_static_insert",
            "dev:alice",
            json!({
                "html": oversized,
                "source_message_id": "m1",
                "captured_at": "2026-12-15T08:02:27Z",
                "run_address": "demo@example.org",
                "deployed_sha": "deadbeef",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    let errors = body["errors"].as_array().expect("field errors");
    assert!(
        errors
            .iter()
            .any(|error| error["field"] == "html" && error["code"] == "too_large"),
        "the oversized refusal is field-scoped: {body}"
    );

    let (status, body) = running
        .invoke(
            "media.capture_static_insert",
            "dev:alice",
            json!({
                "html": "",
                "source_message_id": "m1",
                "captured_at": "2026-12-15T08:02:27Z",
                "run_address": "demo@example.org",
                "deployed_sha": "deadbeef",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    let errors = body["errors"].as_array().expect("field errors");
    assert!(
        errors
            .iter()
            .any(|error| error["field"] == "html" && error["code"] == "empty"),
        "the empty refusal is field-scoped: {body}"
    );

    let documents: i64 = sqlx::query_scalar("SELECT count(*) FROM document")
        .fetch_one(&pg.super_pool)
        .await
        .expect("the document count");
    assert_eq!(documents, 0, "no document is stored for a refused capture");
}

/// Create one sanitized static insert through the capture action and return its document id.
async fn capture_sanitized(running: &support::Running) -> String {
    let (status, body) = running
        .invoke(
            "media.capture_static_insert",
            "dev:alice",
            json!({
                "html": CAPTURE_FIXTURE,
                "source_message_id": "2fy3YsBY3glkpcXVXz92iM",
                "captured_at": "2026-12-15T08:02:27Z",
                "run_address": "demo.burger+1797321732@example.org",
                "deployed_sha": "a56a3676ed36b48a1d51e327ae3f88c9166fa49c",
                "origin": "https://app.example",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    body["output"]["document"]["id"]
        .as_str()
        .expect("the stored document id")
        .to_owned()
}

/// @verify=INS-2.1 — the sanitized insert is enqueued as a PNG render at the requested viewport.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn render_static_insert_enqueues_render_html_png() {
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let document_id = capture_sanitized(&running).await;

    let (status, body) = running
        .invoke(
            "media.render_static_insert",
            "dev:alice",
            json!({
                "document": document_id,
                "width": 1000,
                "height": 800,
                "name": "B6",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["kind"], "media.render_html", "{body}");
    let job_id = body["output"]["job_id"]
        .as_str()
        .expect("the enqueued job id");

    #[derive(sqlx::FromRow)]
    struct Row {
        kind: String,
        payload: Value,
    }
    let row: Row = sqlx::query_as("SELECT kind, payload FROM job WHERE id = $1::uuid")
        .bind(job_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("the enqueued job row");
    assert_eq!(row.kind, "media.render_html");
    let params = &row.payload["params"];
    assert_eq!(params["format"], "png", "{params}");
    assert_eq!(params["width"], 1000, "{params}");
    assert_eq!(params["height"], 800, "{params}");
    assert_eq!(params["name"], "B6", "{params}");
    let html = params["html"].as_str().expect("the sanitized HTML");
    assert!(
        !html.to_ascii_lowercase().contains("<script"),
        "the job carries no script: {html}"
    );
    assert!(
        !html.contains("tracker.example"),
        "the job carries no remote pixel: {html}"
    );
    assert!(
        html.contains("https://app.example/static/brand/mark-48.png"),
        "the brand image remains: {html}"
    );
    assert!(
        html.contains("/b/{token}"),
        "the token is redacted in the rendered insert: {html}"
    );

    let outputs = row.payload["outputs"]
        .as_array()
        .expect("the declared outputs");
    assert_eq!(outputs.len(), 1, "{outputs:?}");
    assert_eq!(outputs[0]["name"], "B6.png", "{outputs:?}");
    assert_eq!(outputs[0]["content_type"], "image/png", "{outputs:?}");
}

/// @verify=INS-2.2 — a non-HTML or unknown document is refused before a job is enqueued.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn render_static_insert_refuses_non_html_and_unknown_documents() {
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let png = base64::engine::general_purpose::STANDARD
        .decode(PNG_1X1)
        .expect("the PNG fixture decodes");
    let image_id = create_document(&running, "a plate", "image/png", &png).await;

    let (status, body) = running
        .invoke(
            "media.render_static_insert",
            "dev:alice",
            json!({"document": image_id, "width": 1000, "height": 800, "name": "B6"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    let errors = body["errors"].as_array().expect("field errors");
    assert!(
        errors
            .iter()
            .any(|error| error["field"] == "document" && error["code"] == "not_html"),
        "the non-HTML refusal is field-scoped: {body}"
    );

    let unknown = uuid::Uuid::new_v4();
    let (status, body) = running
        .invoke(
            "media.render_static_insert",
            "dev:alice",
            json!({"document": unknown, "width": 1000, "height": 800, "name": "B6"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    let errors = body["errors"].as_array().expect("field errors");
    assert!(
        errors
            .iter()
            .any(|error| error["field"] == "document" && error["code"] == "not_found"),
        "the unknown-document refusal is field-scoped: {body}"
    );

    let jobs: i64 = sqlx::query_scalar("SELECT count(*) FROM job")
        .fetch_one(&pg.super_pool)
        .await
        .expect("the job count");
    assert_eq!(jobs, 0, "no job row is written for a refused render");
}
