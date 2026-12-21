//! @verify=R01.1 / R01.2 / R01.3 / R01.4 / R01.5 / R01.6 — `blog.render` turns the authored
//! prose into the stored `text/html` / `blog-article` document.
//!
//! The renderer is pure, so a successful run is asserted both on the returned output and on the
//! stored document; a refusal is asserted on the renderer's own stable code, with no HTML written.

mod blog_support;
mod support;

use conveyor_actions::{invoke, registry};
use serde_json::{Value, json};
use uuid::Uuid;

const CLAIM: &str = "The goal is throughput, not local efficiency.";

/// The contract the renderer emits; `description` is 120 characters (inside 110–160).
fn contract(sources: &str) -> Value {
    json!({
        "title": "The Bounded Queue",
        "description": "x".repeat(120),
        "claim": CLAIM,
        "series": "origins",
        "audience": "leader, consultant",
        "roles": "leader:high, consultant:medium",
        "topics": "queues, throughput",
        "rqs": "rq1:supports",
        "evidence": "measurement",
        "sources": sources,
        "research": "research/bounded-queue.toml",
        "published": "2026-12-09",
        "updated": "2026-12-09",
        "og_slug": "bounded-queue",
        "share_text": "The bounded queue sets the pace."
    })
}

/// The seven beats, in the fixed order. The claim beat repeats the contract claim verbatim.
fn sections() -> Vec<Value> {
    vec![
        json!({"id": "claim", "text": CLAIM}),
        json!({"id": "classical", "text": "The classical account says a faster station raises throughput."}),
        json!({"id": "transfer", "text": "The analogy does not transfer to the constrained resource."}),
        json!({"id": "mechanism", "text": "A bounded queue sets the pace of the whole line."}),
        json!({"id": "evidence", "text": "The measurement shows the queue depth governs throughput."}),
        json!({"id": "frontier", "text": "A shallower queue that still saturates would prove this wrong."}),
        json!({"id": "action", "text": "Measure the queue, not the station."}),
    ]
}

/// Three question pairs (the block is 3–5).
fn questions() -> Vec<Value> {
    (1..=3)
        .map(|index| json!({"question": format!("Question {index}?"), "answer": "A short answer."}))
        .collect()
}

fn draft_from(sections: Vec<Value>) -> Value {
    json!({"sections": sections, "questions": questions()})
}

fn draft() -> Value {
    draft_from(sections())
}

/// The same draft with a replacement `evidence` beat (for the citation and refusal cases).
fn draft_with_evidence(text: &str) -> Value {
    let mut beats = sections();
    beats[4] = json!({"id": "evidence", "text": text});
    draft_from(beats)
}

fn article_input(contract: Value, draft: Value) -> Value {
    json!({"contract": contract, "draft": draft})
}

/// Invoke `blog.render` and return the outcome body; a creation is 201.
async fn rendered(pg: &support::Pg, seeded: &support::Seeded, input: Value) -> Value {
    let outcome = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        blog_support::request("blog.render", seeded.user_id, input),
    )
    .await
    .unwrap_or_else(|error| panic!("blog.render refused: {} — {}", error.code, error.detail));
    assert_eq!(outcome.status, 201, "{}", outcome.body);
    outcome.body
}

/// Invoke `blog.render` and return the stable refusal code.
async fn refused(pg: &support::Pg, seeded: &support::Seeded, input: Value) -> String {
    match invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        blog_support::request("blog.render", seeded.user_id, input),
    )
    .await
    {
        Ok(outcome) => panic!(
            "expected a refusal, got {}: {}",
            outcome.status, outcome.body
        ),
        Err(error) => {
            assert_eq!(
                error.status, 422,
                "a renderer refusal is a 422, not {}: {}",
                error.status, error.code
            );
            error.code.to_string()
        }
    }
}

/// Read the stored document's shape through the store, in the tenant's scope.
async fn stored_fields(
    pg: &support::Pg,
    seeded: &support::Seeded,
    document_id: &str,
) -> (
    String,
    String,
    String,
    Value,
    Option<String>,
    Option<String>,
) {
    let id = Uuid::parse_str(document_id).expect("document id");
    let mut tx = conveyor_store::begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scoped tx");
    let record = conveyor_store::document::get_document_tx(&mut tx, seeded.tenant, id)
        .await
        .expect("read the stored document")
        .expect("the stored document exists");
    tx.commit().await.expect("commit");
    (
        record.kind,
        record.title,
        record.status,
        record.meta,
        record.body,
        record.content_hash,
    )
}

/// Every `<section class="block" id="…">` id, in document order. The questions section
/// (`class="block tight"`) is deliberately excluded.
fn section_ids(html: &str) -> Vec<String> {
    const OPEN: &str = "<section class=\"block\" id=\"";
    let mut ids = Vec::new();
    let mut rest = html;
    while let Some(start) = rest.find(OPEN) {
        let after = &rest[start + OPEN.len()..];
        let end = after.find('"').expect("the id is quoted");
        ids.push(after[..end].to_owned());
        rest = &after[end..];
    }
    ids
}

/// @verify=R01.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn seven_beats_render_into_the_article_shape() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    let body = rendered(&pg, &seeded, article_input(contract("none"), draft())).await;
    let output = &body["output"];
    let html = output["html"].as_str().expect("html");
    let sha256 = output["sha256"].as_str().expect("sha256");

    // The build manifest block, the hero, one section per beat in order, and the questions block.
    assert!(html.starts_with("<!--build\n"), "the build manifest leads");
    assert!(html.contains("<main id=\"main\">"), "the main shell");
    assert!(html.contains("class=\"hero\""), "the hero");
    assert_eq!(
        section_ids(html),
        [
            "claim",
            "classical",
            "transfer",
            "mechanism",
            "evidence",
            "frontier",
            "action"
        ],
        "one section per beat, in the fixed order"
    );
    assert!(
        html.contains("<section class=\"block tight\" id=\"questions\">"),
        "the questions section"
    );

    // The stored document is the article: text/html, format blog-article, un-publishable.
    let document_id = output["document_id"].as_str().expect("document id");
    let (kind, title, status, meta, stored, content_hash) =
        stored_fields(&pg, &seeded, document_id).await;
    assert_eq!(kind, "export");
    assert_eq!(title, "The Bounded Queue");
    assert_eq!(status, "active");
    assert_eq!(meta["content_type"], json!("text/html"));
    assert_eq!(meta["format"], json!("blog-article"));
    assert_eq!(stored.as_deref(), Some(html), "the stored body is the html");
    assert_eq!(content_hash.as_deref(), Some(sha256));
}

/// @verify=R01.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_citation_becomes_a_cite_span() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    let input = article_input(
        contract("msp-5"),
        draft_with_evidence("The measurement holds {{cite:msp-5, ch. 4, pp. 61-74}}."),
    );
    let body = rendered(&pg, &seeded, input).await;
    let html = body["output"]["html"].as_str().expect("html");

    assert!(
        html.contains("<span class=\"cite\">(msp-5, ch. 4, pp. 61-74)</span>"),
        "the marker becomes a cite span carrying the citation: {html}"
    );
    assert!(
        !html.contains("{{cite:"),
        "the marker does not survive into the output"
    );
}

/// @verify=R01.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn unregistered_citation_refused() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    let input = article_input(
        contract("msp-4"),
        draft_with_evidence("The measurement holds {{cite:missing, ch. 1, pp. 1-2}}."),
    );
    assert_eq!(refused(&pg, &seeded, input).await, "citation_unregistered");
}

/// @verify=R01.4
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn malformed_drafts_are_refused() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    // A beat missing.
    let mut missing = sections();
    missing.remove(6);
    assert_eq!(
        refused(
            &pg,
            &seeded,
            article_input(contract("none"), draft_from(missing))
        )
        .await,
        "beats_missing"
    );

    // Beats out of order.
    let mut out_of_order = sections();
    out_of_order.swap(0, 1);
    assert_eq!(
        refused(
            &pg,
            &seeded,
            article_input(contract("none"), draft_from(out_of_order))
        )
        .await,
        "beats_out_of_order"
    );

    // Raw HTML in prose.
    let mut raw_html = sections();
    raw_html[4] = json!({"id": "evidence", "text": "A <b>bold</b> measurement."});
    assert_eq!(
        refused(
            &pg,
            &seeded,
            article_input(contract("none"), draft_from(raw_html))
        )
        .await,
        "raw_html_in_prose"
    );

    // The claim absent from the lede.
    let mut claim_absent = sections();
    claim_absent[0] = json!({"id": "claim", "text": "A different opening line."});
    assert_eq!(
        refused(
            &pg,
            &seeded,
            article_input(contract("none"), draft_from(claim_absent))
        )
        .await,
        "claim_absent_from_lede"
    );
}

/// @verify=BRH.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn live_presence_topic_draft_renders() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    // The live child `01a2977a-2597-7c26-bd73-04e9e4fcbc02` synthesise draft: the topic
    // identifier `presence:<tenant>` appears verbatim in the mechanism, evidence and action
    // beats, and the workflow hands `blog.render` the model's JSON text rather than a parsed
    // object.
    let mechanism = concat!(
        "The mechanism operates in two layers. First, presence is a computed read derived from \
         live run and lease state, projected per tenant, and it never stores a heartbeat row — \
         this avoids the failure mode where a row that must be renewed becomes a second truth \
         and a crashed writer leaves a ghost entry {{claim:cd82b6858218b}}. The presence read \
         reports working: true only for a running run with an unexpired lease; a queued or \
         waiting run is listed with working: false and its status, so the HUD can say waiting, \
         not idle — making work state visible at a glance {{claim:cca21832aad15}}. Second, the \
         stream publishes one tenant-wide topic presence:<tenant> on every run transition \
         (run.queued, run.started, run.finished, run.cancelled) in the same transaction that \
         appends the run's own event, making state changes immediately visible to all observers \
         {{claim:c8acb1c5357fa}}. The event is a pointer ({run_id, status, working}), never the \
         whole projection; a client that missed transitions re-reads presence.list and continues \
         from the stream, ensuring visual state is always reconcilable {{claim:c0b868ee5f002}}. \
         Together these form a mechanism where visibility is a side-effect of the write path \
         rather than a separate polling or heartbeat system, and the reconciliation path \
         guarantees that no observer drifts permanently from truth. The measurement gap is that \
         no instrumented data yet shows this visibility translating into shorter feedback \
         intervals or fewer rework cycles."
    );
    let evidence = concat!(
        "The dossier documents the architecture but not the outcome. A long-running run is a live \
         run whose started_at is older than the tenant's threshold (default 600 s); the HUD \
         badges it, providing visual alerting without manual inspection {{cite:imai-gemba-kaizen, \
         docs/design/GEMBA-WALK-PRESENCE.md §1 Presence}}. The stream publishes one tenant-wide \
         topic presence:<tenant> on every run transition in the same transaction that appends \
         the run's own event, making state changes immediately visible to all observers \
         {{claim:c8acb1c5357fa}}. The reconcilable pointer design {{claim:c0b868ee5f002}} \
         ensures no observer drifts permanently from truth. Yet no instrumented comparison \
         exists showing that median time from run.started to run.finished decreased, or that \
         rework events (cancelled runs re-queued) decreased, in proportion to the presence \
         stream's adoption. The engineering is complete as a visibility system and unmeasured as \
         a feedback accelerator."
    );
    let action = concat!(
        "Instrument the presence stream to close the measurement gap. Capture median time from \
         run.started to run.finished and count rework events (cancelled runs re-queued) per \
         tenant, then compare tenants with active presence boards against tenants without. The \
         reconcilable pointer design {{claim:c0b868ee5f002}} already guarantees that no observer \
         drifts permanently from truth, so the instrumentation can rely on the stream as a \
         reliable event source. The stream publishes one tenant-wide topic presence:<tenant> on \
         every run transition in the same transaction that appends the run's own event \
         {{claim:c8acb1c5357fa}}, making it a natural audit log for measuring whether visibility \
         changes behaviour. Without this measurement, the licence boundary — who is authorised \
         to act on what the board shows, and whether acting is faster because of it — remains \
         untested."
    );
    let mut beats = sections();
    beats[3] = json!({"id": "mechanism", "text": mechanism});
    beats[4] = json!({"id": "evidence", "text": evidence});
    beats[6] = json!({"id": "action", "text": action});
    let draft_text = serde_json::to_string(&draft_from(beats)).expect("draft JSON text");
    let input = json!({"contract": contract("imai-gemba-kaizen"), "draft": draft_text});

    let body = rendered(&pg, &seeded, input).await;
    let output = &body["output"];
    let html = output["html"].as_str().expect("html");
    assert!(
        html.contains("presence:&lt;tenant&gt;"),
        "the live topic identifier is escaped into the article: {html}"
    );
    assert!(
        !html.contains("presence:<tenant>"),
        "no unescaped topic identifier reaches the article body"
    );
    assert!(
        !html.contains("{{claim:"),
        "the live claim markers are stripped"
    );

    let document_id = output["document_id"].as_str().expect("document id");
    let (_, _, _, _, stored, _) = stored_fields(&pg, &seeded, document_id).await;
    assert!(
        stored
            .as_deref()
            .is_some_and(|text| text.contains("presence:&lt;tenant&gt;")),
        "the stored article document carries the escaped topic identifier"
    );
}

/// @verify=R01.5
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn caps_are_refused() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    // A quotation longer than the fifteen-word cap (thirty words here).
    let quote = format!("\"{}\" is too long.", "word ".repeat(30).trim());
    assert_eq!(
        refused(
            &pg,
            &seeded,
            article_input(contract("none"), draft_with_evidence(&quote))
        )
        .await,
        "quotation_too_long"
    );

    // A title over the sixty-character cap.
    let mut long_title = contract("none");
    long_title["title"] = json!("T".repeat(61));
    assert_eq!(
        refused(&pg, &seeded, article_input(long_title, draft())).await,
        "title_too_long"
    );

    // A description outside the 110–160 character bounds (too short).
    let mut short_description = contract("none");
    short_description["description"] = json!("x".repeat(100));
    assert_eq!(
        refused(&pg, &seeded, article_input(short_description, draft())).await,
        "description_out_of_range"
    );
}

/// @verify=R01.6
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn rendering_is_deterministic() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    let first = rendered(&pg, &seeded, article_input(contract("none"), draft())).await;
    let second = rendered(&pg, &seeded, article_input(contract("none"), draft())).await;

    assert_eq!(
        first["output"]["html"], second["output"]["html"],
        "identical input renders byte-identical html"
    );
    assert_eq!(
        first["output"]["sha256"], second["output"]["sha256"],
        "identical input carries the same sha256"
    );
}
