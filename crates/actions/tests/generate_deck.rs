//! #1802 — `media.generate_deck`: the persisted PPTX path.
//!
//! Four properties: a two-slide deck is stored as one `.pptx` document whose bytes are the
//! package a caller can unzip; the slide parts carry the titles and bullets; zero slides and an
//! unknown layout are typed refusals that store nothing; and the presentation content type is an
//! accepted document type whose magic bytes are checked.

use crate::support;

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
            prompt_ref: Some("agent@1".to_owned()),
            prompt_version: Some("1".to_owned()),
            prompt_sha256: None,
            correlation_id: Some("corr-deck".to_owned()),
            benchmark_case_id: None,
            call_role: Some("subject".to_owned()),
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

async fn all_documents(pg: &support::Pg) -> Vec<DocumentRow> {
    sqlx::query_as("SELECT id, kind, title, object_key, content_hash, meta FROM document")
        .fetch_all(&pg.super_pool)
        .await
        .expect("the document rows")
}

/// A valid 1x1 PNG (the fixture other tests in the workspace share).
const PNG_1X1: &str =
    "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAQAAAC1HAwCAAAAC0lEQVR42mNkYAAAAAYAAjCB0C8AAAAASUVORK5CYII=";

fn png_bytes() -> Vec<u8> {
    use base64::Engine as _;
    base64::engine::general_purpose::STANDARD
        .decode(PNG_1X1)
        .expect("the 1x1 PNG fixture decodes")
}

/// A PDF page count: `svg2pdf` writes one `/Type /Page` per page and one `/Type /Pages`
/// dictionary for the tree.
fn pdf_pages(pdf: &[u8]) -> usize {
    let text = String::from_utf8_lossy(pdf);
    text.matches("/Type /Page").count() - text.matches("/Type /Pages").count()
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

/// P2 — a theme the writer cannot apply and a subtitle on a layout that cannot carry one are
/// typed refusals before anything is written (`media.generate_deck` emits one fixed `conveyor`
/// theme; a subtitle exists only on the `title` layout).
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
                "title": "Subtitle",
                "slides": [{
                    "layout": "bullets",
                    "title": "One",
                    "subtitle": "the bullets layout carries no subtitle",
                    "bullets": ["a bullet"]
                }]
            }),
        ),
    )
    .await
    .expect_err("a subtitle on a layout that cannot carry one is refused");
    assert_eq!(error.status, 422, "{}", error.detail);
    assert_eq!(error.errors[0].field, "slides[0].subtitle");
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

/// DV2-2.1 — a title slide carries its subtitle and every layout carries speaker notes through
/// the sidecar notes part; the returned slide count and document ids are recorded.
/// @verify=DV2-2.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn title_subtitle_and_notes_render_on_every_layout() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    let uploaded = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            "documents.create",
            seeded.user_id,
            json!({
                "title": "Captured screen",
                "content_type": "image/png",
                "content_base64": PNG_1X1,
            }),
        ),
    )
    .await
    .expect("the screenshot upload");
    assert_eq!(uploaded.status, 201, "{}", uploaded.body);
    let screenshot_id = uploaded.body["output"]["id"]
        .as_str()
        .expect("the screenshot document id")
        .to_owned();

    let outcome = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            "media.generate_deck",
            seeded.user_id,
            json!({
                "title": "Subtitle and notes deck",
                "formats": ["pptx", "pdf"],
                "slides": [
                    {
                        "layout": "title",
                        "title": "Opening",
                        "subtitle": "Demo voor Belastingdienst · Toeslagen",
                        "notes": "Title note"
                    },
                    {
                        "layout": "bullets",
                        "title": "Agenda",
                        "bullets": ["One", "Two"],
                        "notes": "Bullets note"
                    },
                    {
                        "layout": "image",
                        "title": "Screen",
                        "image_document": screenshot_id,
                        "caption": "Main screen",
                        "notes": "Image note"
                    }
                ]
            }),
        ),
    )
    .await
    .expect("the deck is generated");
    assert_eq!(outcome.status, 200, "{}", outcome.body);
    let output = &outcome.body["output"];
    assert_eq!(output["slide_count"], 3, "every input slide is one slide");
    assert!(output["pptx_document_id"].as_str().is_some());
    assert!(output["pdf_document_id"].as_str().is_some());
    assert!(output["pptx_size_bytes"].as_u64().is_some());
    assert!(
        output["pdf_size_bytes"]
            .as_u64()
            .is_some_and(|bytes| bytes > 0)
    );

    let pptx_id: Uuid = output["pptx_document_id"]
        .as_str()
        .expect("a pptx document id")
        .parse()
        .expect("a uuid");
    let pptx_row = all_documents(&pg)
        .await
        .into_iter()
        .find(|row| row.id == pptx_id)
        .expect("the pptx row");
    let objects = Objects::from_env().expect("the test object backend");
    let pptx = objects
        .get(pptx_row.object_key.as_deref().expect("pptx bytes"))
        .await
        .expect("the stored pptx");
    let parts = entries(&pptx);

    let first = part(&parts, "ppt/slides/slide1.xml");
    assert!(first.contains("Opening"), "{first}");
    assert!(
        first.contains("Demo voor Belastingdienst · Toeslagen"),
        "the title subtitle is on the title slide: {first}"
    );
    let notes: Vec<&String> = parts
        .iter()
        .filter(|(name, _)| {
            name.starts_with("ppt/notesSlides/notesSlide") && name.ends_with(".xml")
        })
        .map(|(name, _)| name)
        .collect();
    assert_eq!(notes.len(), 3, "one notes part per slide: {notes:?}");
    for (index, text) in [(1, "Title note"), (2, "Bullets note"), (3, "Image note")] {
        let rels = part(&parts, &format!("ppt/slides/_rels/slide{index}.xml.rels"));
        assert!(
            rels.contains("../notesSlides/notesSlide"),
            "slide {index} has a notes relationship: {rels}"
        );
        let note = part(&parts, &format!("ppt/notesSlides/notesSlide{index}.xml"));
        assert!(note.contains(text), "slide {index} note {text:?}: {note}");
    }
}

/// P3 — recorded PNG screenshot documents become image slides with titles, captions and speaker
/// notes; the stored pptx embeds each image, carries the notes and preserves the animation
/// entries and transitions, and the PDF is stored beside it.
// @verify=DF-U3.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn image_slides_embed_documents_and_notes() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    let uploaded = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            "documents.create",
            seeded.user_id,
            json!({
                "title": "Captured dashboard",
                "content_type": "image/png",
                "content_base64": PNG_1X1,
            }),
        ),
    )
    .await
    .expect("the screenshot upload");
    assert_eq!(uploaded.status, 201, "{}", uploaded.body);
    let screenshot_id = uploaded.body["output"]["id"]
        .as_str()
        .expect("the screenshot document id")
        .to_owned();

    let outcome = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            "media.generate_deck",
            seeded.user_id,
            json!({
                "title": "Demo Film",
                "name": "Demo Film Deck",
                "formats": ["pptx", "pdf"],
                "animation": {
                    "animations": {
                        "slide_2": [
                            {
                                "shape": "picture",
                                "type": "fade",
                                "trigger": "on_click",
                                "duration_ms": 500,
                                "order": 1
                            },
                            {
                                "shape": "caption",
                                "type": "rise",
                                "trigger": "after_previous",
                                "duration_ms": 400,
                                "order": 2
                            }
                        ]
                    },
                    "transitions": {
                        "slide_1": {"type": "fade", "duration_ms": 500},
                        "slide_2": {"type": "wipe", "duration_ms": 400, "direction": "right"}
                    }
                },
                "slides": [
                    {"layout": "title", "title": "Opening Slide"},
                    {
                        "layout": "image",
                        "title": "Dashboard",
                        "image_document": screenshot_id,
                        "caption": "Main screen",
                        "notes": "Point at the chart\nSay the metric"
                    },
                    {
                        "layout": "image",
                        "title": "Settings",
                        "image_base64": PNG_1X1,
                        "caption": "Settings view",
                        "notes": "Show the toggle"
                    }
                ]
            }),
        ),
    )
    .await
    .expect("the deck is generated");
    assert_eq!(outcome.status, 200, "{}", outcome.body);
    let output = &outcome.body["output"];
    assert_eq!(output["content_type"], PPTX);
    assert_eq!(output["slide_count"], 3, "every input slide is one slide");
    let pptx_id: Uuid = output["pptx_document_id"]
        .as_str()
        .expect("a pptx document id")
        .parse()
        .expect("a uuid");
    assert_eq!(
        output["document_id"]
            .as_str()
            .and_then(|id| Uuid::parse_str(id).ok()),
        Some(pptx_id),
        "the primary document is the pptx"
    );
    let pdf_id: Uuid = output["pdf_document_id"]
        .as_str()
        .expect("a pdf document id")
        .parse()
        .expect("a uuid");
    let pptx_size = output["pptx_size_bytes"].as_u64().expect("pptx size") as usize;
    let pdf_size = output["pdf_size_bytes"].as_u64().expect("pdf size") as usize;
    assert!(pptx_size > 0, "the pptx has bytes");
    assert!(pdf_size > 0, "the pdf has bytes");

    let rows = all_documents(&pg).await;
    assert_eq!(rows.len(), 3, "the screenshot, the pptx and the pdf");
    let pptx_row = rows
        .iter()
        .find(|row| row.id == pptx_id)
        .expect("the pptx row");
    assert_eq!(pptx_row.kind, "document");
    assert_eq!(pptx_row.title, "Demo Film Deck");
    assert_eq!(pptx_row.meta["content_type"].as_str(), Some(PPTX));
    assert_eq!(pptx_row.meta["size_bytes"].as_u64(), Some(pptx_size as u64));
    let pdf_row = rows
        .iter()
        .find(|row| row.id == pdf_id)
        .expect("the pdf row");
    assert_eq!(pdf_row.kind, "document");
    assert_eq!(
        pdf_row.meta["content_type"].as_str(),
        Some("application/pdf")
    );
    assert_eq!(pdf_row.meta["size_bytes"].as_u64(), Some(pdf_size as u64));

    let objects = Objects::from_env().expect("the test object backend");
    let pptx = objects
        .get(pptx_row.object_key.as_deref().expect("pptx bytes"))
        .await
        .expect("the stored pptx");
    assert_eq!(pptx.len(), pptx_size);
    assert!(pptx.starts_with(b"PK\x03\x04"), "a pptx is a ZIP");
    let pdf = objects
        .get(pdf_row.object_key.as_deref().expect("pdf bytes"))
        .await
        .expect("the stored pdf");
    assert_eq!(pdf.len(), pdf_size);
    assert!(pdf.starts_with(b"%PDF-"), "the PDF header");
    assert!(
        pdf.ends_with(b"%%EOF\n") || pdf.ends_with(b"%%EOF"),
        "the PDF trailer"
    );
    assert_eq!(pdf_pages(&pdf), 3, "one PDF page per slide");

    let parts = entries(&pptx);
    let embedded: Vec<(String, Vec<u8>)> = parts
        .iter()
        .filter(|(name, _)| name.starts_with("ppt/media/"))
        .cloned()
        .collect();
    assert_eq!(embedded.len(), 2, "both screenshots are embedded");
    let expected_png = png_bytes();
    for (name, data) in &embedded {
        assert_eq!(
            data, &expected_png,
            "{name} holds the uploaded bytes verbatim"
        );
    }

    let first = part(&parts, "ppt/slides/slide1.xml");
    assert!(first.contains("<p:fade/>"), "the fade transition: {first}");
    assert!(first.contains("p14:dur=\"500\""), "{first}");

    let second = part(&parts, "ppt/slides/slide2.xml");
    assert!(second.contains("Dashboard"), "{second}");
    assert!(second.contains("Main screen"), "{second}");
    assert!(
        second.contains("<p:pic>"),
        "the picture is on the slide: {second}"
    );
    assert!(
        second.contains("<p:timing>"),
        "the animation tree is written: {second}"
    );
    assert!(
        second.contains("presetID=\"10\""),
        "the fade entry: {second}"
    );
    assert!(
        second.contains("presetID=\"26\""),
        "the rise entry: {second}"
    );
    assert!(second.contains("nodeType=\"clickEffect\""), "{second}");
    assert!(second.contains("nodeType=\"afterEffect\""), "{second}");
    assert!(
        second.contains("<p:wipe dir=\"r\"/>"),
        "the wipe transition: {second}"
    );
    assert!(second.contains("p14:dur=\"400\""), "{second}");

    let third = part(&parts, "ppt/slides/slide3.xml");
    assert!(third.contains("Settings"), "{third}");
    assert!(third.contains("Settings view"), "{third}");

    let slide2_rels = part(&parts, "ppt/slides/_rels/slide2.xml.rels");
    assert!(
        slide2_rels.contains("../notesSlides/notesSlide1.xml"),
        "{slide2_rels}"
    );
    let slide3_rels = part(&parts, "ppt/slides/_rels/slide3.xml.rels");
    assert!(
        slide3_rels.contains("../notesSlides/notesSlide2.xml"),
        "{slide3_rels}"
    );
    let notes1 = part(&parts, "ppt/notesSlides/notesSlide1.xml");
    assert!(notes1.contains("Point at the chart"), "{notes1}");
    assert!(notes1.contains("Say the metric"), "{notes1}");
    let notes2 = part(&parts, "ppt/notesSlides/notesSlide2.xml");
    assert!(notes2.contains("Show the toggle"), "{notes2}");
}

/// P3 — the new image and format fields are refused by field and typed code, and a refused
/// deck stores no pptx or pdf document.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn image_slide_inputs_are_validated_by_field() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    let cases: Vec<(Value, &str, &str)> = vec![
        (
            json!({
                "title": "Missing source",
                "slides": [{"layout": "image", "title": "Slide"}]
            }),
            "slides[0].image_document",
            "required",
        ),
        (
            json!({
                "title": "Both sources",
                "slides": [{
                    "layout": "image",
                    "title": "Slide",
                    "image_document": Uuid::now_v7().to_string(),
                    "image_base64": PNG_1X1
                }]
            }),
            "slides[0].image_document",
            "invalid_value",
        ),
        (
            json!({
                "title": "Bad base64",
                "slides": [{"layout": "image", "title": "Slide", "image_base64": "not base64!"}]
            }),
            "slides[0].image_base64",
            "invalid_base64",
        ),
        (
            json!({
                "title": "Bullets caption",
                "slides": [{
                    "layout": "bullets",
                    "title": "Slide",
                    "bullets": ["one"],
                    "caption": "not an image"
                }]
            }),
            "slides[0].caption",
            "invalid_value",
        ),
        (
            json!({
                "title": "Image bullets",
                "slides": [{
                    "layout": "image",
                    "title": "Slide",
                    "image_base64": PNG_1X1,
                    "bullets": ["not allowed"]
                }]
            }),
            "slides[0].bullets",
            "invalid_value",
        ),
        (
            json!({
                "title": "No formats",
                "formats": [],
                "slides": [{"layout": "title", "title": "One"}]
            }),
            "formats",
            "required",
        ),
        (
            json!({
                "title": "Repeated format",
                "formats": ["pptx", "pptx"],
                "slides": [{"layout": "title", "title": "One"}]
            }),
            "formats",
            "invalid_value",
        ),
        (
            json!({
                "title": "Bad animation",
                "slides": [{
                    "layout": "image",
                    "title": "Slide",
                    "image_base64": PNG_1X1
                }],
                "animation": {
                    "animations": {
                        "slide_1": [{
                            "shape": "caption",
                            "type": "fade",
                            "trigger": "on_click",
                            "duration_ms": 500,
                            "order": 1
                        }]
                    }
                }
            }),
            "animation",
            "animation_role_absent",
        ),
    ];

    for (input, field, code) in cases {
        let error = invoke(
            &pg.runtime,
            registry(),
            seeded.tenant,
            request("media.generate_deck", seeded.user_id, input),
        )
        .await
        .expect_err("the input is refused");
        assert_eq!(error.status, 422, "{}", error.detail);
        assert_eq!(error.errors[0].field, field, "{}", error.detail);
        assert_eq!(error.errors[0].code, code, "{}", error.detail);
    }

    // A non-image document is refused on the image_document field.
    let text = base64(b"plain text, not a screenshot");
    let uploaded = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            "documents.create",
            seeded.user_id,
            json!({
                "title": "Not an image",
                "content_type": "text/plain",
                "content_base64": text,
            }),
        ),
    )
    .await
    .expect("the text upload");
    assert_eq!(uploaded.status, 201, "{}", uploaded.body);
    let text_id = uploaded.body["output"]["id"]
        .as_str()
        .expect("the document id")
        .to_owned();
    let error = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            "media.generate_deck",
            seeded.user_id,
            json!({
                "title": "Wrong type",
                "slides": [{
                    "layout": "image",
                    "title": "Slide",
                    "image_document": text_id
                }]
            }),
        ),
    )
    .await
    .expect_err("a non-image document is refused");
    assert_eq!(error.status, 422, "{}", error.detail);
    assert_eq!(error.errors[0].field, "slides[0].image_document");
    assert_eq!(error.errors[0].code, "image_unsupported");

    let decks: i64 =
        sqlx::query_scalar("SELECT count(*) FROM document WHERE meta->>'content_type' IN ($1, $2)")
            .bind(PPTX)
            .bind("application/pdf")
            .fetch_one(&pg.super_pool)
            .await
            .expect("the deck document count");
    assert_eq!(decks, 0, "a refused deck stores no pptx or pdf");
}
