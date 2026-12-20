//! @verify=B08.4 — `text/html` is an allowed, verified document type.
//!
//! Then: a UTF-8 HTML body under the cap is stored and `documents.download` returns the same
//! bytes with `text/html`; a binary upload declaring `text/html` is refused. HTML has no magic
//! bytes, so its verification is textual (UTF-8, no NUL) — the allowlist and the check move
//! together.

#[path = "support/mod.rs"]
mod support;

use base64::Engine as _;
use serde_json::json;

fn b64(bytes: &[u8]) -> String {
    base64::engine::general_purpose::STANDARD.encode(bytes)
}

fn unb64(text: &str) -> Vec<u8> {
    base64::engine::general_purpose::STANDARD
        .decode(text)
        .expect("the download is base64")
}

#[tokio::test]
async fn text_html_round_trips_and_a_binary_body_is_refused() {
    let pg = support::Pg::fresh().await;
    let _seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let running = support::Running::start(&pg).await;

    let html = b"<!doctype html><html><body><article><p>hello</p></article></body></html>";
    let (status, created) = running
        .invoke(
            "documents.create",
            "dev:alice",
            json!({
                "title": "B08 rendered article",
                "content_type": "text/html",
                "content_base64": b64(html),
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    let id = created["output"]["id"]
        .as_str()
        .expect("the created document id")
        .to_owned();

    let (status, downloaded) = running
        .invoke(
            "documents.download",
            "dev:alice",
            json!({"id": id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{downloaded}");
    let output = &downloaded["output"];
    assert_eq!(output["content_type"], json!("text/html"));
    assert_eq!(
        unb64(output["content_base64"].as_str().expect("bytes")),
        html,
        "download returns the same bytes"
    );

    // A body with a NUL is valid UTF-8 but binary content: the text check must refuse it.
    let binary = b"<!doctype html>\x00\x01\x02";
    let (status, refused) = running
        .invoke(
            "documents.create",
            "dev:alice",
            json!({
                "title": "not html",
                "content_type": "text/html",
                "content_base64": b64(binary),
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 415, "{refused}");
    assert_eq!(
        refused["type"],
        json!("unsupported_media_type"),
        "{refused}"
    );
}
