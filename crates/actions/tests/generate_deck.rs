//! #1802 — `media.generate_deck`: the persisted PPTX path.
//!
//! Four properties: a two-slide deck is stored as one `.pptx` document whose bytes are the
//! package a caller can unzip; the slide parts carry the titles and bullets; zero slides and an
//! unknown layout are typed refusals that store nothing; and the presentation content type is an
//! accepted document type whose magic bytes are checked.

mod support;

use conveyor_actions::integrations::objects::Objects;
use conveyor_actions::{InvokeRequest, UsageContext, invoke, registry};
use conveyor_auth::Role;
use conveyor_domain::inference::CallerKind;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use uuid::Uuid;

const PPTX: &str = "application/vnd.openxmlformats-officedocument.presentationml.presentation";

fn request(action: &str, user_id: Uuid, input: Value) -> InvokeRequest {
    InvokeRequest {
        credential_alias: None,
        action: action.to_owned(),
        input,
        precondition: None,
        idempotency_key: None,
        approval_id: None,
        actor_id: user_id,
        actor_kind: "user".to_owned(),
        role: Role::Admin,
        policy: Default::default(),
        authority: conveyor_actions::Authority::Role,
        request_id: Some("rid-deck".to_owned()),
        trace_id: Some("trace-deck".to_owned()),
        depth: 0,
        app_key: "conveyor-test".to_owned(),
        usage: Some(UsageContext {
            caller_kind: CallerKind::AgentRun,
            run_id: Some(Uuid::now_v7()),
            run_step_id: None,
            conversation_turn_id: None,
            eval_run_id: None,
            prompt_ref: Some("agent:deck".to_owned()),
            prompt_version: None,
            prompt_sha256: None,
            correlation_id: Some("corr-deck".to_owned()),
            benchmark_case_id: None,
        }),
    }
}

fn two_slide_deck() -> Value {
    json!({
        "title": "Walkthrough",
        "name": "Quarterly Review",
        "slides": [
            {"layout": "title", "title": "Opening Slide"},
            {
                "layout": "bullets",
                "title": "Findings",
                "bullets": ["First bullet text", "Second bullet text"]
            }
        ]
    })
}

fn sha256(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

#[derive(sqlx::FromRow)]
struct DocumentRow {
    id: Uuid,
    kind: String,
    title: String,
    object_key: Option<String>,
    content_hash: Option<String>,
    meta: Value,
}

async fn only_document(pg: &support::Pg) -> DocumentRow {
    let rows: Vec<DocumentRow> =
        sqlx::query_as("SELECT id, kind, title, object_key, content_hash, meta FROM document")
            .fetch_all(&pg.super_pool)
            .await
            .expect("the document rows");
    assert_eq!(rows.len(), 1, "one deck, one document");
    rows.into_iter().next().expect("the one row")
}

/// Walk an archive's local headers: the stored entries, in order. `conveyor-deck` writes a
/// stored ZIP, so the local header carries the sizes and no data descriptor intervenes.
fn entries(bytes: &[u8]) -> Vec<(String, Vec<u8>)> {
    const LOCAL_FILE_HEADER_SIGNATURE: u32 = 0x0403_4b50;
    let u16_at = |at: usize| u16::from_le_bytes(bytes[at..at + 2].try_into().unwrap());
    let u32_at = |at: usize| u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap());
    let mut out = Vec::new();
    let mut at = 0;
    while at + 30 <= bytes.len() && u32_at(at) == LOCAL_FILE_HEADER_SIGNATURE {
        let size = u32_at(at + 18) as usize;
        let name_len = u16_at(at + 26) as usize;
        let extra = u16_at(at + 28) as usize;
        let name_at = at + 30;
        let data_at = name_at + name_len + extra;
        let name = std::str::from_utf8(&bytes[name_at..name_at + name_len])
            .expect("entry names are UTF-8")
            .to_owned();
        let data = bytes[data_at..data_at + size].to_vec();
        out.push((name, data));
        at = data_at + size;
    }
    out
}

fn part(parts: &[(String, Vec<u8>)], name: &str) -> String {
    let (_, data) = parts
        .iter()
        .find(|(part, _)| part == name)
        .unwrap_or_else(|| panic!("missing {name}"));
    String::from_utf8_lossy(data).into_owned()
}

fn base64(bytes: &[u8]) -> String {
    use base64::Engine as _;
    base64::engine::general_purpose::STANDARD.encode(bytes)
}

/// P1 — a two-slide input becomes one stored `.pptx` holding both slides' text.
// @verify=M5A-DK-2.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_two_slide_deck_is_stored_as_a_pptx_document() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    let outcome = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request("media.generate_deck", seeded.user_id, two_slide_deck()),
    )
    .await
    .expect("the deck");

    assert_eq!(outcome.status, 200, "{}", outcome.body);
    let output = &outcome.body["output"];
    assert_eq!(output["content_type"], PPTX, "the exact OOXML type");
    assert_eq!(output["slide_count"], 2);
    let document_id: Uuid = output["document_id"]
        .as_str()
        .expect("a document id")
        .parse()
        .expect("a uuid");
    let size = output["size_bytes"].as_u64().expect("a size") as usize;

    let row = only_document(&pg).await;
    assert_eq!(row.id, document_id, "the response names the stored row");
    assert_eq!(row.kind, "document");
    assert_eq!(
        row.title, "Quarterly Review",
        "`name` is the document title"
    );
    assert_eq!(row.meta["content_type"].as_str(), Some(PPTX));
    assert_eq!(row.meta["size_bytes"].as_u64(), Some(size as u64));

    let key = row.object_key.as_deref().expect("the row addresses bytes");
    let objects = Objects::from_env().expect("the test object backend");
    let stored = objects.get(key).await.expect("the stored bytes");
    assert_eq!(stored.len(), size, "the response reports the stored length");
    assert!(stored.starts_with(b"PK\x03\x04"), "a PPTX is an OOXML ZIP");
    assert_eq!(
        row.content_hash.as_deref(),
        Some(sha256(&stored).as_str()),
        "the row hashes what it stored"
    );

    let parts = entries(&stored);
    let first = part(&parts, "ppt/slides/slide1.xml");
    assert!(
        first.contains("Opening Slide"),
        "the first slide's title is in its slide part"
    );
    let second = part(&parts, "ppt/slides/slide2.xml");
    assert!(second.contains("Findings"), "the second slide's title");
    assert!(second.contains("First bullet text"), "the first bullet");
    assert!(second.contains("Second bullet text"), "the second bullet");
}

/// P2 — zero slides is the model's own `empty_deck` refusal, and nothing is stored.
// @verify=M5A-DK-2.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn zero_slides_is_a_typed_refusal() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    let error = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            "media.generate_deck",
            seeded.user_id,
            json!({"title": "Empty", "slides": []}),
        ),
    )
    .await
    .expect_err("a deck with no slides is refused");

    assert_eq!(error.status, 422, "{}", error.detail);
    assert_eq!(error.errors[0].field, "slides");
    assert_eq!(error.errors[0].code, "empty_deck", "the model's own slug");

    let rows: i64 = sqlx::query_scalar("SELECT count(*) FROM document")
        .fetch_one(&pg.super_pool)
        .await
        .expect("the documents");
    assert_eq!(rows, 0, "a refused deck stores nothing");
}

/// P2 — a layout outside `conveyor-deck`'s set is a typed refusal naming the field.
// @verify=M5A-DK-2.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_unknown_layout_is_a_typed_refusal() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    let error = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            "media.generate_deck",
            seeded.user_id,
            json!({
                "title": "Bad",
                "slides": [{"layout": "gantt", "title": "Not a deck layout"}]
            }),
        ),
    )
    .await
    .expect_err("an unknown layout is refused");

    assert_eq!(error.status, 422, "{}", error.detail);
    assert_eq!(error.errors[0].field, "slides[0].layout");
    assert_eq!(error.errors[0].code, "unknown_layout");

    let rows: i64 = sqlx::query_scalar("SELECT count(*) FROM document")
        .fetch_one(&pg.super_pool)
        .await
        .expect("the documents");
    assert_eq!(rows, 0, "a refused deck stores nothing");
}

/// P2 — a theme the writer cannot apply and notes on a layout that cannot carry them are typed
/// refusals before anything is written (`media.generate_deck` emits one fixed `conveyor` theme;
/// speaker notes exist only on the `notes` layout).
// @verify=M5A-DK-2.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_unsupported_theme_or_misplaced_notes_is_a_typed_refusal() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    let error = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            "media.generate_deck",
            seeded.user_id,
            json!({
                "title": "Themed",
                "theme": "midnight",
                "slides": [{"layout": "title", "title": "One"}]
            }),
        ),
    )
    .await
    .expect_err("a theme the writer cannot apply is refused");
    assert_eq!(error.status, 422, "{}", error.detail);
    assert_eq!(error.errors[0].field, "theme");
    assert_eq!(error.errors[0].code, "unsupported");

    let error = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            "media.generate_deck",
            seeded.user_id,
            json!({
                "title": "Notes",
                "slides": [{
                    "layout": "bullets",
                    "title": "One",
                    "bullets": ["a bullet"],
                    "notes": "the bullets layout carries no speaker notes"
                }]
            }),
        ),
    )
    .await
    .expect_err("notes on a layout that cannot carry them are refused");
    assert_eq!(error.status, 422, "{}", error.detail);
    assert_eq!(error.errors[0].field, "slides[0].notes");
    assert_eq!(error.errors[0].code, "invalid_value");

    let rows: i64 = sqlx::query_scalar("SELECT count(*) FROM document")
        .fetch_one(&pg.super_pool)
        .await
        .expect("the documents");
    assert_eq!(rows, 0, "a refused deck stores nothing");
}

/// P1 — the stored type is on the document allowlist, and the magic still decides.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn pptx_is_an_allowed_document_type_and_the_magic_is_checked() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    let outcome = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request("media.generate_deck", seeded.user_id, two_slide_deck()),
    )
    .await
    .expect("the deck");
    assert_eq!(outcome.status, 200, "{}", outcome.body);
    let row = only_document(&pg).await;
    let objects = Objects::from_env().expect("the test object backend");
    let stored = objects
        .get(row.object_key.as_deref().expect("bytes"))
        .await
        .expect("the stored bytes");

    let accepted = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            "documents.create",
            seeded.user_id,
            json!({
                "title": "Deck copy",
                "content_type": PPTX,
                "content_base64": base64(&stored),
            }),
        ),
    )
    .await
    .expect("the upload");
    assert_eq!(accepted.status, 201, "{}", accepted.body);

    let refused = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            "documents.create",
            seeded.user_id,
            json!({
                "title": "Not a deck",
                "content_type": PPTX,
                "content_base64": base64(b"this is not a zip"),
            }),
        ),
    )
    .await
    .expect_err("a non-ZIP body is not a presentation");
    assert_eq!(refused.status, 415, "{}", refused.detail);
    assert_eq!(refused.code, "unsupported_media_type");
}
