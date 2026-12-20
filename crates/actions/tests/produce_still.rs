//! conveyor#2110 P3 — `produce.still` at the action level: the composed card reaches the
//! `media.render_html` executor as a PNG, and a background that is not an image is refused before
//! any job starts.
//!
//! The pure composition (escaping, determinism, the background reference) is proved in
//! `crates/produce/tests/still.rs`; these tests prove the action's two remaining promises: the
//! enqueued job carries the composed HTML, the named background input and a PNG output, and a
//! non-image background is the caller's 422 with no job row.

#[path = "support/mod.rs"]
mod support;

use base64::Engine as _;
use serde_json::{Value, json};

/// A real 1×1 PNG: `documents.create` checks the bytes against the declared type.
const PNG_1X1: &str = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg==";

/// A minimal file with the PDF signature, so the document is valid and its type is not an image.
const PDF: &str = "%PDF-1.4\n1 0 obj<</Type/Catalog/Pages 2 0 R>>endobj\n2 0 obj<</Type/Pages/Count 0/Kids []>>endobj\ntrailer<</Root 1 0 R>>\n%%EOF\n";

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

/// @verify=M5A-SV-3.2 — a background whose content type is not an image is a 422 naming the field
/// and the type, and no job is enqueued.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_non_image_background_is_refused() {
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let background = create_document(&running, "a deck", "application/pdf", PDF.as_bytes()).await;

    let (status, body) = running
        .invoke(
            "produce.still",
            "dev:alice",
            json!({"title": "Episode one", "background_document": background}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    let errors = body["errors"].as_array().expect("a field error list");
    assert!(
        errors.iter().any(|error| {
            error["field"] == "background_document"
                && error["detail"]
                    .as_str()
                    .is_some_and(|detail| detail.contains("application/pdf"))
        }),
        "the refusal names the field and the type: {body}"
    );

    let jobs: i64 = sqlx::query_scalar("SELECT count(*) FROM job")
        .fetch_one(&pg.super_pool)
        .await
        .expect("the job count");
    assert_eq!(jobs, 0, "a refused background starts no job");
}

/// @verify=M5A-SV-3.3 — a valid still enqueues one `media.render_html` job in PNG format, carrying
/// the composed HTML and the background as a declared input.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_still_enqueues_render_html_as_png() {
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let background = create_document(&running, "a plate", "image/png", &png_bytes()).await;

    let (status, body) = running
        .invoke(
            "produce.still",
            "dev:alice",
            json!({
                "title": "Episode one: stable ids",
                "subtitle": "a short explainer",
                "background_document": background,
                "width": 1280,
                "height": 720,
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
    assert_eq!(
        params["format"], "png",
        "the executor renders a PNG: {params}"
    );
    assert_eq!(params["name"], "still", "{params}");
    assert_eq!(params["width"], 1280, "{params}");
    assert_eq!(params["height"], 720, "{params}");
    let html = params["html"].as_str().expect("the composed document");
    assert!(
        html.contains("<h1>Episode one: stable ids</h1>"),
        "the job carries the composed card: {html}"
    );
    assert!(
        html.contains(r#"<img class="bg" src="inputs/background.png" alt="">"#),
        "the background is the job's declared input file: {html}"
    );

    let inputs = row.payload["inputs"]
        .as_array()
        .expect("the declared inputs");
    assert_eq!(inputs.len(), 1, "{inputs:?}");
    assert_eq!(inputs[0]["name"], "background.png", "{inputs:?}");
    assert_eq!(inputs[0]["document_id"], background, "{inputs:?}");
    assert_eq!(inputs[0]["content_type"], "image/png", "{inputs:?}");

    let outputs = row.payload["outputs"]
        .as_array()
        .expect("the declared outputs");
    assert_eq!(outputs.len(), 1, "{outputs:?}");
    assert_eq!(outputs[0]["name"], "still.png", "{outputs:?}");
    assert_eq!(outputs[0]["content_type"], "image/png", "{outputs:?}");
}

/// The 1×1 PNG the fixture stores, decoded from the base64 constant.
fn png_bytes() -> Vec<u8> {
    base64::engine::general_purpose::STANDARD
        .decode(PNG_1X1)
        .expect("the PNG fixture decodes")
}
