//! #2742 — deck themes: themed rendering, `.thmx`/`.potx` export, theme input on the deck
//! actions and a stored render output past the inline cap.

use crate::support;

use base64::Engine as _;
use conveyor_actions::integrations::objects::Objects;
use conveyor_actions::{InvokeRequest, UsageContext, invoke, registry};
use conveyor_auth::Role;
use conveyor_domain::inference::CallerKind;
use serde_json::{Value, json};
use sha2::{Digest, Sha256};
use uuid::Uuid;

const PPTX: &str = "application/vnd.openxmlformats-officedocument.presentationml.presentation";
const THMX: &str = "application/vnd.ms-officetheme";
const POTX: &str = "application/vnd.openxmlformats-officedocument.presentationml.template";

const THEME_HEX: [&str; 12] = [
    "F5F6F8", "FFFFFF", "DDE1E6", "1B1F24", "545D68", "01689B", "004F78", "E5F0F6", "EE7F01",
    "26703A", "B42318", "8A5300",
];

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
        request_id: Some("rid-deck-theme".to_owned()),
        trace_id: Some("trace-deck-theme".to_owned()),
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
            correlation_id: Some("corr-deck-theme".to_owned()),
            benchmark_case_id: None,
            call_role: Some("subject".to_owned()),
        }),
    }
}

fn theme_json() -> Value {
    json!({
        "name": "OpenPlanner",
        "palette": {
            "background": "#F5F6F8",
            "surface": "#FFFFFF",
            "border": "#DDE1E6",
            "text": "#1B1F24",
            "muted": "#545D68",
            "accent": "#01689B",
            "accent_strong": "#004F78",
            "accent_soft": "#E5F0F6",
            "brand": "#EE7F01",
            "success": "#26703A",
            "danger": "#B42318",
            "warning": "#8A5300"
        },
        "font_family": "Segoe UI",
        "radius": 10
    })
}

fn simple_deck() -> Value {
    json!({
        "title": "Themed",
        "slides": [
            {"layout": "title", "title": "Opening", "subtitle": "A subtitle"},
            {"layout": "bullets", "title": "Agenda", "bullets": ["One", "Two"]}
        ]
    })
}

/// The plain two-slide deck `crates/deck/tests/animation.rs` pins the packet bytes for.
fn plain_deck() -> Value {
    json!({
        "title": "Quarterly review",
        "slides": [
            {"layout": "title", "title": "Opening", "subtitle": "Q3"},
            {"layout": "bullets", "title": "Agenda", "bullets": ["One", "Two"]}
        ]
    })
}

fn sha256(bytes: &[u8]) -> String {
    Sha256::digest(bytes)
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect()
}

fn fnv1a(bytes: &[u8]) -> u64 {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in bytes {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    hash
}

fn decode_base64(encoded: &str) -> Vec<u8> {
    base64::engine::general_purpose::STANDARD
        .decode(encoded)
        .expect("standard padded base64")
}

fn encode_base64(bytes: &[u8]) -> String {
    base64::engine::general_purpose::STANDARD.encode(bytes)
}

fn decode_inline(out: &Value) -> Vec<u8> {
    assert!(out["format"].as_str().is_some());
    let bytes = decode_base64(
        out["base64"]
            .as_str()
            .expect("the inline response carries base64"),
    );
    assert_eq!(
        bytes.len() as u64,
        out["bytes"].as_u64().expect("a byte count")
    );
    assert_eq!(sha256(&bytes), out["sha256"].as_str().expect("a hash"));
    bytes
}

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

fn assert_fixed_zip_stamps(bytes: &[u8]) {
    const LOCAL_FILE_HEADER_SIGNATURE: u32 = 0x0403_4b50;
    let u16_at = |at: usize| u16::from_le_bytes(bytes[at..at + 2].try_into().unwrap());
    let u32_at = |at: usize| u32::from_le_bytes(bytes[at..at + 4].try_into().unwrap());
    let mut at = 0;
    let mut count = 0;
    while at + 30 <= bytes.len() && u32_at(at) == LOCAL_FILE_HEADER_SIGNATURE {
        assert_eq!(u16_at(at + 10), 0, "an entry carries a DOS time");
        assert_eq!(u16_at(at + 12), 0x0021, "an entry carries a non-fixed date");
        let size = u32_at(at + 18) as usize;
        let name_len = u16_at(at + 26) as usize;
        let extra = u16_at(at + 28) as usize;
        at = at + 30 + name_len + extra + size;
        count += 1;
    }
    assert!(count > 0, "the package has entries");
}

fn part(parts: &[(String, Vec<u8>)], name: &str) -> String {
    let (_, data) = parts
        .iter()
        .find(|(part, _)| part == name)
        .unwrap_or_else(|| panic!("missing {name}"));
    String::from_utf8_lossy(data).into_owned()
}

fn has_part(parts: &[(String, Vec<u8>)], name: &str) -> bool {
    parts.iter().any(|(part, _)| part == name)
}

fn pdf_pages(pdf: &[u8]) -> usize {
    let text = String::from_utf8_lossy(pdf);
    text.matches("/Type /Page").count() - text.matches("/Type /Pages").count()
}

fn assert_theme_xml(xml: &str) {
    assert!(xml.contains("<a:clrScheme"), "{xml}");
    assert!(xml.contains("<a:fontScheme"), "{xml}");
    assert!(xml.contains("typeface=\"Segoe UI\""), "{xml}");
    for hex in THEME_HEX {
        assert!(
            xml.contains(&format!("val=\"{hex}\"")),
            "theme1.xml is missing {hex}: {xml}"
        );
    }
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

/// An in-force earned auto waiver for `decks.render` in the seeded tenant. The WP-M6 D3
/// approval gate is proven in `deck_policy.rs`; the theme tests keep their subject and admit the
/// render through the tenant policy the gate reads.
async fn allow_decks_render(pg: &support::Pg, tenant: conveyor_domain::TenantId) {
    let mut tx = conveyor_store::scope::begin_scoped(&pg.runtime, tenant)
        .await
        .expect("scope the decks.render approval policy");
    conveyor_store::approval_policy::set(
        &mut tx,
        tenant,
        &conveyor_store::approval_policy::ApprovalPolicy {
            action: "decks.render".to_owned(),
            approval: conveyor_store::approval_policy::ApprovalRequirement::Waived,
            self_approval: conveyor_store::approval_policy::SelfApproval::Forbidden,
            approver_kind: conveyor_domain::development::ApproverKind::Auto,
            conditions: json!({"max_reverts": 0}),
            expires_at: Some(chrono::Utc::now() + chrono::Duration::days(1)),
            required_decisions: 1,
        },
        None,
    )
    .await
    .expect("seed the decks.render waiver");
    tx.commit().await.expect("commit the decks.render waiver");
}

async fn document_row(pg: &support::Pg, id: Uuid) -> DocumentRow {
    sqlx::query_as(
        "SELECT id, kind, title, object_key, content_hash, meta FROM document WHERE id = $1",
    )
    .bind(id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the document row")
}

async fn document_count(pg: &support::Pg) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM document")
        .fetch_one(&pg.super_pool)
        .await
        .expect("the document count")
}

async fn stored_bytes(row: &DocumentRow) -> Vec<u8> {
    let objects = Objects::from_env().expect("the test object backend");
    objects
        .get(row.object_key.as_deref().expect("the row addresses bytes"))
        .await
        .expect("the stored bytes")
        .to_vec()
}

// @verify=DECK-TH.1.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn incomplete_theme_is_refused_and_absent_theme_is_unchanged() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    allow_decks_render(&pg, seeded.tenant).await;

    // An inline theme carried by the deck and missing a required colour role.
    let mut incomplete = theme_json();
    incomplete["palette"]
        .as_object_mut()
        .expect("palette object")
        .remove("text");
    let mut deck = plain_deck();
    deck["theme"] = incomplete;
    let error = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            "decks.render",
            seeded.user_id,
            json!({"deck": deck, "format": "pptx"}),
        ),
    )
    .await
    .expect_err("a deck with an incomplete theme is refused");
    assert_eq!(error.status, 422, "{}", error.detail);
    assert_eq!(error.errors[0].field, "theme");
    assert_eq!(error.errors[0].code, "invalid_theme");
    assert!(error.errors[0].detail.contains("palette.text"));

    // The action-level theme field refuses an incomplete profile too.
    let mut missing_accent = theme_json();
    missing_accent["palette"]
        .as_object_mut()
        .expect("palette object")
        .remove("accent");
    let error = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            "decks.render",
            seeded.user_id,
            json!({"deck": plain_deck(), "format": "pptx", "theme": missing_accent}),
        ),
    )
    .await
    .expect_err("an incomplete action theme is refused");
    assert_eq!(error.status, 422, "{}", error.detail);
    assert_eq!(error.errors[0].field, "theme");
    assert_eq!(error.errors[0].code, "invalid_theme");

    // A deck with no theme writes the unchanged plain conveyor package.
    let outcome = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            "decks.render",
            seeded.user_id,
            json!({"deck": plain_deck(), "format": "pptx"}),
        ),
    )
    .await
    .expect("the plain deck renders");
    assert_eq!(outcome.status, 200, "{}", outcome.body);
    let bytes = decode_inline(&outcome.body["output"]);
    assert_eq!(bytes.len(), 12616, "the plain package changed size");
    assert_eq!(
        fnv1a(&bytes),
        0x89fc_7576_f983_0d0c,
        "the plain package's bytes changed"
    );
    let archive = entries(&bytes);
    let theme = part(&archive, "ppt/theme/theme1.xml");
    assert!(theme.contains("name=\"Conveyor\""), "{theme}");
    let slide = part(&archive, "ppt/slides/slide1.xml");
    assert!(
        !slide.contains("<a:latin typeface="),
        "the unthemed slide carries no themed font: {slide}"
    );
    assert_eq!(
        document_count(&pg).await,
        0,
        "an inline render writes no document"
    );
}

// @verify=DECK-TH.2.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn render_exports_a_theme_as_thmx_package() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    allow_decks_render(&pg, seeded.tenant).await;

    let outcome = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            "decks.render",
            seeded.user_id,
            json!({"deck": simple_deck(), "format": "thmx", "theme": theme_json()}),
        ),
    )
    .await
    .expect("the theme exports");
    assert_eq!(outcome.status, 200, "{}", outcome.body);
    let output = &outcome.body["output"];
    assert_eq!(output["format"], "thmx");
    assert_eq!(output["media_type"], THMX);
    let bytes = decode_inline(output);

    let parts = entries(&bytes);
    for name in ["[Content_Types].xml", "_rels/.rels", "theme/theme1.xml"] {
        assert!(has_part(&parts, name), "missing {name}");
    }
    let theme_xml = part(&parts, "theme/theme1.xml");
    assert_theme_xml(&theme_xml);
    let content_types = part(&parts, "[Content_Types].xml");
    assert!(
        content_types.contains("application/vnd.openxmlformats-officedocument.theme+xml"),
        "{content_types}"
    );
    assert!(
        content_types.contains("/theme/theme1.xml"),
        "{content_types}"
    );
    let rels = part(&parts, "_rels/.rels");
    assert!(rels.contains("relationships/officeDocument"), "{rels}");
    assert!(rels.contains("theme/theme1.xml"), "{rels}");
}

// @verify=DECK-TH.2.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn render_exports_a_deck_as_potx_template() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    allow_decks_render(&pg, seeded.tenant).await;

    let mut deck = simple_deck();
    deck["theme"] = theme_json();
    let outcome = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            "decks.render",
            seeded.user_id,
            json!({"deck": deck, "format": "potx"}),
        ),
    )
    .await
    .expect("the deck exports as a template");
    assert_eq!(outcome.status, 200, "{}", outcome.body);
    let output = &outcome.body["output"];
    assert_eq!(output["format"], "potx");
    assert_eq!(output["media_type"], POTX);
    assert_eq!(output["pages"], 2);
    let bytes = decode_inline(output);

    let parts = entries(&bytes);
    let content_types = part(&parts, "[Content_Types].xml");
    assert!(
        content_types.contains(
            "<Override PartName=\"/ppt/presentation.xml\" \
             ContentType=\"application/vnd.openxmlformats-officedocument.presentationml.template.main+xml\"/>"
        ),
        "{content_types}"
    );
    assert!(
        !content_types.contains("presentationml.presentation.main+xml"),
        "the template must not declare the presentation main type: {content_types}"
    );

    for name in [
        "ppt/theme/theme1.xml",
        "ppt/slideMasters/slideMaster1.xml",
        "ppt/slideLayouts/slideLayout1.xml",
        "ppt/slides/slide1.xml",
        "ppt/slides/slide2.xml",
    ] {
        assert!(has_part(&parts, name), "missing {name}");
    }
    assert_theme_xml(&part(&parts, "ppt/theme/theme1.xml"));
    let first = part(&parts, "ppt/slides/slide1.xml");
    assert!(first.contains("Opening"), "{first}");
    assert!(
        first.contains("<a:latin typeface=\"Segoe UI\"/>"),
        "{first}"
    );
    assert!(first.contains("val=\"1B1F24\""), "{first}");
    let second = part(&parts, "ppt/slides/slide2.xml");
    assert!(second.contains("Agenda"), "{second}");
    assert!(second.contains("01689B"), "{second}");
}

// @verify=DECK-TH.2.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn thmx_and_potx_exports_are_deterministic() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    allow_decks_render(&pg, seeded.tenant).await;

    let thmx_input = json!({"deck": simple_deck(), "format": "thmx", "theme": theme_json()});
    let first = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request("decks.render", seeded.user_id, thmx_input.clone()),
    )
    .await
    .expect("first thmx");
    let second = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request("decks.render", seeded.user_id, thmx_input),
    )
    .await
    .expect("second thmx");
    let first_thmx = decode_inline(&first.body["output"]);
    let second_thmx = decode_inline(&second.body["output"]);
    assert_eq!(
        first_thmx, second_thmx,
        "thmx exports must be byte-identical"
    );
    assert_fixed_zip_stamps(&first_thmx);

    let mut deck = simple_deck();
    deck["theme"] = theme_json();
    let potx_input = json!({"deck": deck, "format": "potx"});
    let first = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request("decks.render", seeded.user_id, potx_input.clone()),
    )
    .await
    .expect("first potx");
    let second = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request("decks.render", seeded.user_id, potx_input),
    )
    .await
    .expect("second potx");
    let first_potx = decode_inline(&first.body["output"]);
    let second_potx = decode_inline(&second.body["output"]);
    assert_eq!(
        first_potx, second_potx,
        "potx exports must be byte-identical"
    );
    assert_fixed_zip_stamps(&first_potx);

    let year = current_year().to_string();
    for (label, package) in [("thmx", &first_thmx), ("potx", &first_potx)] {
        assert!(
            !package
                .windows(year.len())
                .any(|window| window == year.as_bytes()),
            "{label} contains the current year {year}"
        );
        assert!(
            !package.windows(36).any(looks_like_uuid),
            "{label} contains a UUID-shaped id"
        );
    }
}

// @verify=DECK-TH.3.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn generate_deck_stores_a_deck_in_its_supplied_theme() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    let outcome = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            "media.generate_deck",
            seeded.user_id,
            json!({
                "title": "Themed deck",
                "name": "Themed deck",
                "theme": theme_json(),
                "slides": [
                    {"layout": "title", "title": "Opening"},
                    {"layout": "bullets", "title": "Agenda", "bullets": ["One", "Two"]}
                ]
            }),
        ),
    )
    .await
    .expect("the themed deck is generated");
    assert_eq!(outcome.status, 200, "{}", outcome.body);
    let output = &outcome.body["output"];
    assert_eq!(output["content_type"], PPTX);
    assert_eq!(output["slide_count"], 2);
    let document_id: Uuid = output["document_id"]
        .as_str()
        .expect("a document id")
        .parse()
        .expect("a uuid");

    let row = document_row(&pg, document_id).await;
    assert_eq!(row.id, document_id);
    assert_eq!(row.kind, "document");
    assert_eq!(row.title, "Themed deck");
    let stored = stored_bytes(&row).await;
    assert_eq!(stored.len() as u64, output["size_bytes"].as_u64().unwrap());
    let stored_hash = sha256(&stored);
    assert_eq!(row.content_hash.as_deref(), Some(stored_hash.as_str()));

    let parts = entries(&stored);
    assert_theme_xml(&part(&parts, "ppt/theme/theme1.xml"));
    let first = part(&parts, "ppt/slides/slide1.xml");
    assert!(
        first.contains("<a:latin typeface=\"Segoe UI\"/>"),
        "{first}"
    );
    assert!(first.contains("val=\"1B1F24\""), "{first}");
    let second = part(&parts, "ppt/slides/slide2.xml");
    assert!(second.contains("val=\"01689B\""), "{second}");
    assert_eq!(document_count(&pg).await, 1, "one deck, one document");
}

// @verify=DECK-TH.3.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn render_applies_the_supplied_theme_to_each_format() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    allow_decks_render(&pg, seeded.tenant).await;

    for format in ["pptx", "pdf", "png"] {
        let outcome = invoke(
            &pg.runtime,
            registry(),
            seeded.tenant,
            request(
                "decks.render",
                seeded.user_id,
                json!({"deck": simple_deck(), "format": format, "theme": theme_json()}),
            ),
        )
        .await
        .expect("the themed render");
        assert_eq!(outcome.status, 200, "{}", outcome.body);
        let output = &outcome.body["output"];
        assert_eq!(output["format"], format);
        assert_eq!(output["pages"], 2);
        let bytes = decode_inline(output);
        match format {
            "pptx" => {
                let parts = entries(&bytes);
                assert_theme_xml(&part(&parts, "ppt/theme/theme1.xml"));
                let slide = part(&parts, "ppt/slides/slide1.xml");
                assert!(
                    slide.contains("<a:latin typeface=\"Segoe UI\"/>"),
                    "{slide}"
                );
                assert!(slide.contains("val=\"1B1F24\""), "{slide}");
            }
            "pdf" => {
                assert!(bytes.starts_with(b"%PDF-"));
                assert_eq!(pdf_pages(&bytes), 2);
                let plain = invoke(
                    &pg.runtime,
                    registry(),
                    seeded.tenant,
                    request(
                        "decks.render",
                        seeded.user_id,
                        json!({"deck": simple_deck(), "format": "pdf"}),
                    ),
                )
                .await
                .expect("the plain PDF");
                assert_ne!(decode_inline(&plain.body["output"]), bytes);
            }
            "png" => {
                let names: Vec<String> = entries(&bytes).into_iter().map(|(n, _)| n).collect();
                assert_eq!(names, ["slide-1.png", "slide-2.png"]);
                let plain = invoke(
                    &pg.runtime,
                    registry(),
                    seeded.tenant,
                    request(
                        "decks.render",
                        seeded.user_id,
                        json!({"deck": simple_deck(), "format": "png"}),
                    ),
                )
                .await
                .expect("the plain PNGs");
                assert_ne!(decode_inline(&plain.body["output"]), bytes);
            }
            _ => unreachable!(),
        }
    }

    // A stored design-theme document works as the theme input too.
    let design_theme = json!({
        "profile": theme_json(),
        "provenance": {"source": "test"}
    })
    .to_string();
    let uploaded = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            "documents.create",
            seeded.user_id,
            json!({
                "title": "OpenPlanner design theme",
                "content_type": "application/json",
                "meta": {"kind": "design-theme"},
                "content_base64": encode_base64(design_theme.as_bytes()),
            }),
        ),
    )
    .await
    .expect("the theme document upload");
    assert_eq!(uploaded.status, 201, "{}", uploaded.body);
    let theme_document_id = uploaded.body["output"]["id"]
        .as_str()
        .expect("the theme document id")
        .to_owned();
    let outcome = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            "decks.render",
            seeded.user_id,
            json!({
                "deck": simple_deck(),
                "format": "pptx",
                "theme": {"document_id": theme_document_id}
            }),
        ),
    )
    .await
    .expect("the stored design-theme document renders");
    assert_eq!(outcome.status, 200, "{}", outcome.body);
    let bytes = decode_inline(&outcome.body["output"]);
    let parts = entries(&bytes);
    assert_theme_xml(&part(&parts, "ppt/theme/theme1.xml"));
}

// @verify=DECK-TH.3.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn unknown_theme_name_and_non_theme_document_are_refused_by_field() {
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
                "title": "Unknown theme",
                "theme": "midnight",
                "slides": [{"layout": "title", "title": "One"}]
            }),
        ),
    )
    .await
    .expect_err("an unknown theme name is refused");
    assert_eq!(error.status, 422, "{}", error.detail);
    assert_eq!(error.errors[0].field, "theme");
    assert_eq!(error.errors[0].code, "unsupported");

    let error = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            "decks.render",
            seeded.user_id,
            json!({
                "deck": {"title": "D", "slides": [{"layout": "title", "title": "One"}]},
                "format": "pptx",
                "theme": "midnight"
            }),
        ),
    )
    .await
    .expect_err("an unknown deck render theme is refused");
    assert_eq!(error.status, 422, "{}", error.detail);
    assert_eq!(error.errors[0].field, "theme");
    assert_eq!(error.errors[0].code, "unsupported");

    let uploaded_text = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            "documents.create",
            seeded.user_id,
            json!({
                "title": "Not a theme",
                "content_type": "text/plain",
                "content_base64": encode_base64(b"plain text, not a theme profile"),
            }),
        ),
    )
    .await
    .expect("text upload");
    assert_eq!(uploaded_text.status, 201, "{}", uploaded_text.body);
    let text_id = uploaded_text.body["output"]["id"]
        .as_str()
        .expect("the text document id")
        .to_owned();

    let uploaded_json = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            "documents.create",
            seeded.user_id,
            json!({
                "title": "Other JSON",
                "content_type": "application/json",
                "content_base64": encode_base64(b"{\"hello\":\"world\"}"),
            }),
        ),
    )
    .await
    .expect("json upload");
    assert_eq!(uploaded_json.status, 201, "{}", uploaded_json.body);
    let json_id = uploaded_json.body["output"]["id"]
        .as_str()
        .expect("the JSON document id")
        .to_owned();

    let error = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            "decks.render",
            seeded.user_id,
            json!({
                "deck": simple_deck(),
                "format": "pptx",
                "theme": {"document_id": text_id}
            }),
        ),
    )
    .await
    .expect_err("a text document is not a theme");
    assert_eq!(error.status, 422, "{}", error.detail);
    assert_eq!(error.errors[0].field, "theme");
    assert_eq!(error.errors[0].code, "not_a_theme");

    let error = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            "media.generate_deck",
            seeded.user_id,
            json!({
                "title": "Not a theme",
                "theme": {"document_id": json_id},
                "slides": [{"layout": "title", "title": "One"}]
            }),
        ),
    )
    .await
    .expect_err("a JSON document without a theme profile is not a theme");
    assert_eq!(error.status, 422, "{}", error.detail);
    assert_eq!(error.errors[0].field, "theme");
    assert_eq!(error.errors[0].code, "not_a_theme");

    assert_eq!(document_count(&pg).await, 2, "only the two uploads exist");
}

// @verify=DECK-TH.4.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn oversized_deck_is_stored_as_a_document() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    allow_decks_render(&pg, seeded.tenant).await;

    // A PNG-magic payload larger than the 256 KiB inline cap; the writer stores image bytes
    // verbatim, so the package crosses the cap without needing a real large screenshot.
    let mut png = vec![0x89, b'P', b'N', b'G', 0x0d, 0x0a, 0x1a, 0x0a];
    png.extend((0u32..400 * 1024).map(|index| ((index * 37 + 11) % 251) as u8));
    let data_uri = format!("data:image/png;base64,{}", encode_base64(&png));
    let deck = json!({
        "title": "Screenshot deck",
        "theme": theme_json(),
        "slides": [{
            "layout": "image",
            "title": "Screen",
            "image": data_uri,
            "caption": "Captured"
        }]
    });
    let outcome = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            "decks.render",
            seeded.user_id,
            json!({"deck": deck, "format": "pptx", "as": "document"}),
        ),
    )
    .await
    .expect("the oversized deck is stored");
    assert_eq!(outcome.status, 200, "{}", outcome.body);
    let output = &outcome.body["output"];
    assert_eq!(output["format"], "pptx");
    assert_eq!(output["media_type"], PPTX);
    assert_eq!(output["pages"], 1);
    let reported_bytes = output["bytes"].as_u64().expect("a byte count");
    assert!(
        reported_bytes > 256 * 1024,
        "the rendered package crosses the inline cap: {reported_bytes}"
    );
    assert_eq!(
        output["base64"].as_str(),
        Some(""),
        "document mode carries no inline bytes"
    );
    let document_id: Uuid = output["document_id"]
        .as_str()
        .expect("a document id")
        .parse()
        .expect("a uuid");

    let row = document_row(&pg, document_id).await;
    assert_eq!(row.id, document_id);
    assert_eq!(row.kind, "document");
    assert_eq!(row.title, "Screenshot deck.pptx");
    assert_eq!(row.meta["content_type"].as_str(), Some(PPTX));
    assert_eq!(row.meta["size_bytes"].as_u64(), Some(reported_bytes));
    let stored = stored_bytes(&row).await;
    assert_eq!(stored.len() as u64, reported_bytes);
    let stored_hash = sha256(&stored);
    assert_eq!(row.content_hash.as_deref(), Some(stored_hash.as_str()));
    assert_eq!(output["sha256"].as_str(), Some(stored_hash.as_str()));
    assert!(stored.starts_with(b"PK\x03\x04"));

    let parts = entries(&stored);
    assert_theme_xml(&part(&parts, "ppt/theme/theme1.xml"));
    let (_, image) = parts
        .iter()
        .find(|(name, _)| name == "ppt/media/image1.png")
        .expect("the screenshot is embedded");
    assert_eq!(
        image, &png,
        "the stored document carries the image verbatim"
    );
    let slide = part(&parts, "ppt/slides/slide1.xml");
    assert!(
        slide.contains("<a:latin typeface=\"Segoe UI\"/>"),
        "{slide}"
    );
}

// @verify=DECK-TH.4.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn inline_render_under_cap_keeps_existing_shape() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    allow_decks_render(&pg, seeded.tenant).await;

    let outcome = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            "decks.render",
            seeded.user_id,
            json!({"deck": plain_deck(), "format": "pptx"}),
        ),
    )
    .await
    .expect("the inline render");
    assert_eq!(outcome.status, 200, "{}", outcome.body);
    let output = outcome.body["output"]
        .as_object()
        .expect("the output object");
    let keys: std::collections::BTreeSet<&str> = output.keys().map(String::as_str).collect();
    assert_eq!(
        keys,
        std::collections::BTreeSet::from([
            "base64",
            "bytes",
            "format",
            "media_type",
            "pages",
            "sha256"
        ]),
        "the inline response shape is unchanged"
    );
    assert_eq!(output["format"], "pptx");
    assert_eq!(output["media_type"], PPTX);
    assert_eq!(output["pages"], 2);
    let bytes = decode_inline(&outcome.body["output"]);
    assert!(bytes.starts_with(b"PK\x03\x04"));
    assert_eq!(
        document_count(&pg).await,
        0,
        "an inline render writes no document"
    );
}

// @verify=DECK-TH.4.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn thmx_and_potx_render_as_documents_with_zip_validation() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    allow_decks_render(&pg, seeded.tenant).await;

    for (format, media_type) in [("thmx", THMX), ("potx", POTX)] {
        let mut deck = simple_deck();
        deck["theme"] = theme_json();
        let outcome = invoke(
            &pg.runtime,
            registry(),
            seeded.tenant,
            request(
                "decks.render",
                seeded.user_id,
                json!({"deck": deck, "format": format, "as": "document"}),
            ),
        )
        .await
        .unwrap_or_else(|error| panic!("{format} document render: {error:?}"));
        assert_eq!(outcome.status, 200, "{format}: {}", outcome.body);
        let output = &outcome.body["output"];
        assert_eq!(output["format"], format);
        assert_eq!(output["media_type"], media_type);
        assert_eq!(
            output["base64"].as_str(),
            Some(""),
            "{format}: document mode carries no inline bytes"
        );
        let document_id: Uuid = output["document_id"]
            .as_str()
            .unwrap_or_else(|| panic!("{format}: a document id"))
            .parse()
            .expect("a uuid");
        let row = document_row(&pg, document_id).await;
        assert_eq!(row.kind, "document", "{format}");
        assert_eq!(row.title, format!("Themed.{format}"));
        assert_eq!(
            row.meta["content_type"].as_str(),
            Some(media_type),
            "{format}"
        );
        let stored = stored_bytes(&row).await;
        assert!(stored.starts_with(b"PK\x03\x04"), "{format}: ZIP magic");
        assert_eq!(
            output["bytes"].as_u64(),
            Some(stored.len() as u64),
            "{format}"
        );
        assert_eq!(
            output["sha256"].as_str(),
            Some(sha256(&stored).as_str()),
            "{format}"
        );
        let parts = entries(&stored);
        if format == "thmx" {
            assert!(has_part(&parts, "theme/theme1.xml"), "thmx theme part");
            assert_theme_xml(&part(&parts, "theme/theme1.xml"));
        } else {
            assert!(has_part(&parts, "ppt/slides/slide1.xml"), "potx slide");
            let content_types = part(&parts, "[Content_Types].xml");
            assert!(
                content_types.contains("presentationml.template.main+xml"),
                "{content_types}"
            );
        }
    }
    assert_eq!(document_count(&pg).await, 2, "two stored packages");

    // Both new content types are accepted by the allowlist only with ZIP magic.
    for media_type in [THMX, POTX] {
        let error = invoke(
            &pg.runtime,
            registry(),
            seeded.tenant,
            request(
                "documents.create",
                seeded.user_id,
                json!({
                    "title": "Not a package",
                    "content_type": media_type,
                    "content_base64": encode_base64(b"not a zip package"),
                }),
            ),
        )
        .await
        .expect_err("non-ZIP bytes must be refused");
        assert_eq!(error.status, 415, "{media_type}");
        assert_eq!(error.code, "unsupported_media_type", "{media_type}");
    }
}

// @verify=DECK-TH.4.4
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn slide_preview_accepts_themes_and_stores_document_mode() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    let themed = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            "decks.slide_preview",
            seeded.user_id,
            json!({"deck": simple_deck(), "slide_index": 1, "theme": theme_json()}),
        ),
    )
    .await
    .expect("the themed preview renders");
    assert_eq!(themed.status, 200, "{}", themed.body);
    let themed_out = &themed.body["output"];
    assert_eq!(themed_out["format"], "png");
    assert_eq!(themed_out["media_type"], "image/png");
    assert_eq!(themed_out["slide_index"], 1);
    let themed_png = decode_base64(
        themed_out["base64"]
            .as_str()
            .expect("the inline preview carries base64"),
    );
    assert!(themed_png.starts_with(&[0x89, b'P', b'N', b'G']));
    assert_eq!(sha256(&themed_png), themed_out["sha256"].as_str().unwrap());
    assert_eq!(themed_out["bytes"].as_u64(), Some(themed_png.len() as u64));

    let uploaded = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            "documents.create",
            seeded.user_id,
            json!({
                "title": "Deck theme",
                "content_type": "application/json",
                "content_base64": encode_base64(
                    serde_json::to_string(&theme_json())
                        .expect("the theme serialises")
                        .as_bytes()
                ),
            }),
        ),
    )
    .await
    .expect("the theme document is stored");
    assert_eq!(uploaded.status, 201, "{}", uploaded.body);
    let theme_id = uploaded.body["output"]["id"]
        .as_str()
        .expect("the document id")
        .to_owned();

    let stored_theme = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            "decks.slide_preview",
            seeded.user_id,
            json!({
                "deck": simple_deck(),
                "slide_index": 1,
                "theme": {"document_id": theme_id}
            }),
        ),
    )
    .await
    .expect("the stored theme preview renders");
    assert_eq!(stored_theme.status, 200, "{}", stored_theme.body);
    let stored_theme_out = &stored_theme.body["output"];
    assert_eq!(
        stored_theme_out["sha256"], themed_out["sha256"],
        "a stored theme document renders the same PNG as the inline profile"
    );
    assert_eq!(stored_theme_out["base64"], themed_out["base64"]);

    let plain = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            "decks.slide_preview",
            seeded.user_id,
            json!({"deck": simple_deck(), "slide_index": 1}),
        ),
    )
    .await
    .expect("the plain preview renders");
    assert_eq!(plain.status, 200, "{}", plain.body);
    assert_ne!(
        plain.body["output"]["sha256"], themed_out["sha256"],
        "the theme changes the rendered slide"
    );

    let mut incomplete = theme_json();
    incomplete["palette"]
        .as_object_mut()
        .expect("palette object")
        .remove("text");
    let error = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            "decks.slide_preview",
            seeded.user_id,
            json!({"deck": simple_deck(), "slide_index": 1, "theme": incomplete}),
        ),
    )
    .await
    .expect_err("an incomplete theme is refused");
    assert_eq!(error.status, 422);
    assert_eq!(error.errors[0].field, "theme");
    assert_eq!(error.errors[0].code, "invalid_theme");

    let document = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(
            "decks.slide_preview",
            seeded.user_id,
            json!({
                "deck": simple_deck(),
                "slide_index": 1,
                "theme": theme_json(),
                "as": "document"
            }),
        ),
    )
    .await
    .expect("the document preview stores");
    assert_eq!(document.status, 200, "{}", document.body);
    let document_out = &document.body["output"];
    assert_eq!(document_out["format"], "png");
    assert_eq!(document_out["media_type"], "image/png");
    assert_eq!(document_out["slide_index"], 1);
    assert_eq!(document_out["base64"].as_str(), Some(""));
    let document_id: Uuid = document_out["document_id"]
        .as_str()
        .expect("a document id")
        .parse()
        .expect("a uuid");
    let row = document_row(&pg, document_id).await;
    assert_eq!(row.kind, "document");
    assert_eq!(row.title, "Themed-slide-1.png");
    assert_eq!(row.meta["content_type"].as_str(), Some("image/png"));
    let stored = stored_bytes(&row).await;
    assert_eq!(
        stored, themed_png,
        "the stored slide is byte-identical to the inline preview"
    );
    assert_eq!(
        document_out["sha256"].as_str(),
        Some(sha256(&stored).as_str())
    );
    assert_eq!(document_count(&pg).await, 2, "theme upload plus slide");
}

fn current_year() -> i64 {
    let seconds = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .expect("the clock is after 1970")
        .as_secs() as i64;
    let days = seconds.div_euclid(86_400);
    let shifted = days + 719_468;
    let era = shifted.div_euclid(146_097);
    let day_of_era = shifted - era * 146_097;
    let year_of_era =
        (day_of_era - day_of_era / 1460 + day_of_era / 36_524 - day_of_era / 146_096) / 365;
    let year = year_of_era + era * 400;
    let day_of_year = day_of_era - (365 * year_of_era + year_of_era / 4 - year_of_era / 100);
    let month_part = (5 * day_of_year + 2) / 153;
    let month = if month_part < 10 {
        month_part + 3
    } else {
        month_part - 9
    };
    if month <= 2 { year + 1 } else { year }
}

fn looks_like_uuid(window: &[u8]) -> bool {
    window.iter().enumerate().all(|(index, byte)| match index {
        8 | 13 | 18 | 23 => *byte == b'-',
        _ => byte.is_ascii_hexdigit(),
    })
}
