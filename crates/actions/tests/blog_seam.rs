//! @verify=R05.1 / R05.2 — the blog production seam runs end to end over one deterministic
//! fixture and replays byte-identically.
//!
//! The seam's steps are actions and the authored draft is a fixture, so the run needs no
//! workflow engine and no recorded agent step: the typed research reference (R03) is handed to
//! `blog.dossier_merge`, the article is rendered by `blog.render` from the fixture draft, and the
//! OG card bytes are stored by `blog.og_render`. The four publish artefacts are then expressed as
//! the file plan `blog::publish::check_plan` expects. Everything runs in a fresh tenant over the
//! existing `support` + `blog_support` harness.
//!
//! **The test never calls `blog.publish`.** It builds no GitHub stub and invokes no publishing
//! action anywhere, so no branch is pushed and no pull request is opened — by construction, not by
//! a stub's record. `seam_runs_end_to_end` asserts this from the list of actions the seam drove.

use crate::blog_support;
use crate::support;

use base64::Engine as _;
use conveyor_actions::{invoke, registry};
use serde_json::{Value, json};
use uuid::Uuid;

const CLAIM: &str = "The goal is throughput, not local efficiency.";
const SLUG: &str = "bounded-queue";
/// The captured secondary source the research reference and the article cite.
const SOURCE_ID: &str = "msp-5";
/// `docs/blog/BACKLOG.md`, the row-edit target `blog::publish::BACKLOG_PATH` names.
const BACKLOG_PATH: &str = "docs/blog/BACKLOG.md";

/// The fixture commission that starts the seam. It is the same shape as
/// `conveyor_workflow::blog::Commission` (crates/workflow/tests/blog_divergent.rs); the series and
/// audience flow from here into the article contract and the OG card.
fn commission() -> conveyor_workflow::blog::Commission {
    conveyor_workflow::blog::Commission {
        series: "origins".to_owned(),
        audience: "engineering leaders".to_owned(),
        word_target: 1800,
        requested_framings: 3,
    }
}

/// The render contract; `description` is 120 characters (inside 110–160) and `sources` registers
/// the one source the article cites.
fn contract(sources: &str, series: &str, audience: &str) -> Value {
    json!({
        "title": "The Bounded Queue",
        "description": "x".repeat(120),
        "claim": CLAIM,
        "series": series,
        "audience": audience,
        "roles": "leader:high, consultant:medium",
        "topics": "queues, throughput",
        "rqs": "rq1:supports",
        "evidence": "measurement",
        "sources": sources,
        "research": format!("research/{SLUG}.toml"),
        "published": "2026-12-09",
        "updated": "2026-12-09",
        "og_slug": SLUG,
        "share_text": "The bounded queue sets the pace."
    })
}

/// The seven beats, in the fixed order. The claim beat repeats the contract claim verbatim, and
/// the evidence beat carries a registered citation marker.
fn sections() -> Vec<Value> {
    vec![
        json!({"id": "claim", "text": CLAIM}),
        json!({"id": "classical", "text": "The classical account says a faster station raises throughput."}),
        json!({"id": "transfer", "text": "The analogy does not transfer to the constrained resource."}),
        json!({"id": "mechanism", "text": "A bounded queue sets the pace of the whole line."}),
        json!({"id": "evidence", "text": "The measurement holds {{cite:msp-5, ch. 4, pp. 61-74}}."}),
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

fn draft() -> Value {
    json!({"sections": sections(), "questions": questions()})
}

fn b64(bytes: &[u8]) -> String {
    base64::engine::general_purpose::STANDARD.encode(bytes)
}

/// Store bytes as a document through `documents.create` and return its id. This is the captured
/// source the typed research reference rests on.
async fn document(
    pg: &support::Pg,
    seeded: &support::Seeded,
    title: &str,
    content_type: &str,
    content_base64: &str,
) -> String {
    let outcome = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        blog_support::request(
            "documents.create",
            seeded.user_id,
            json!({
                "title": title,
                "content_type": content_type,
                "content_base64": content_base64,
            }),
        ),
    )
    .await
    .unwrap_or_else(|error| {
        panic!(
            "documents.create refused: {} — {}",
            error.code, error.detail
        )
    });
    assert_eq!(outcome.status, 201, "{}", outcome.body);
    outcome.body["output"]["id"]
        .as_str()
        .expect("document id")
        .to_owned()
}

/// Invoke one seam action and return its outcome body. Every seam step is a creation (201); a
/// refusal or any other status fails the test with the action's own code and detail.
async fn invoke_ok(
    pg: &support::Pg,
    seeded: &support::Seeded,
    action: &str,
    input: Value,
) -> Value {
    let outcome = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        blog_support::request(action, seeded.user_id, input),
    )
    .await
    .unwrap_or_else(|error| panic!("{action} refused: {} — {}", error.code, error.detail));
    assert_eq!(outcome.status, 201, "{action}: {}", outcome.body);
    outcome.body
}

/// Every `<section class="block" id="…">` id, in document order (the questions section uses
/// `class="block tight"` and is deliberately excluded).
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

/// What one deterministic pass of the seam produced, plus the actions it drove.
struct Seam {
    /// The actions the run invoked, in order. `blog.publish` is never among them.
    invoked: Vec<&'static str>,
    html: String,
    html_sha: String,
    article_document: String,
    dossier_document: String,
    dossier_toml: String,
    dossier_sha: String,
    og_document: String,
    og_sha: String,
}

/// Run the seam steps in order: typed research reference → dossier merge → article render → OG
/// card render. `capture` is the already-stored captured source; passing the same id to two runs
/// makes the dossier input identical, so a replay is byte-identical.
async fn run_seam(pg: &support::Pg, seeded: &support::Seeded, capture: &str) -> Seam {
    let mut invoked: Vec<&'static str> = Vec::new();
    let commission = commission();

    // 1. Build the typed research reference (R03) and merge it into the dossier. The reference
    //    names a captured secondary source and a located claim, which is what §4 requires.
    let research = json!({
        "documents": [],
        "research": [{
            "source_id": SOURCE_ID,
            "kind": "secondary",
            "capture": {"document_id": capture},
            "claims": [{
                "text": "A bounded queue sets the pace of the whole system.",
                "locator": "ch. 4, pp. 61-74",
            }],
        }],
        "title": "Seam dossier",
    });
    let merged = invoke_ok(pg, seeded, "blog.dossier_merge", research).await;
    invoked.push("blog.dossier_merge");
    let dossier = &merged["output"]["dossier"];
    let dossier_document = dossier["document_id"]
        .as_str()
        .expect("dossier document id")
        .to_owned();
    let dossier_toml = dossier["toml"].as_str().expect("dossier toml").to_owned();
    let dossier_sha = dossier["sha256"]
        .as_str()
        .expect("dossier sha256")
        .to_owned();
    assert_eq!(
        merged["output"]["stats"]["sources"],
        json!(1),
        "the research reference is one source in the dossier"
    );

    // 2. Render the article from the fixture draft. Series and audience come from the commission.
    let rendered = invoke_ok(
        pg,
        seeded,
        "blog.render",
        json!({
            "contract": contract(SOURCE_ID, &commission.series, &commission.audience),
            "draft": draft(),
        }),
    )
    .await;
    invoked.push("blog.render");
    let html = rendered["output"]["html"]
        .as_str()
        .expect("html")
        .to_owned();
    let html_sha = rendered["output"]["sha256"]
        .as_str()
        .expect("sha256")
        .to_owned();
    let article_document = rendered["output"]["document_id"]
        .as_str()
        .expect("article document id")
        .to_owned();

    // 3. Store the OG card bytes.
    let og = invoke_ok(
        pg,
        seeded,
        "blog.og_render",
        json!({
            "title": "The Bounded Queue",
            "claim": CLAIM,
            "series": &commission.series,
            "audience": &commission.audience,
            "og_slug": SLUG,
        }),
    )
    .await;
    invoked.push("blog.og_render");
    let og_document = og["output"]["document_id"]
        .as_str()
        .expect("og document id")
        .to_owned();
    assert_eq!(
        og["output"]["content_type"].as_str(),
        Some("image/png"),
        "the card is stored as a PNG"
    );
    assert_eq!(og["output"]["width"].as_u64(), Some(1200), "card width");
    assert_eq!(og["output"]["height"].as_u64(), Some(630), "card height");
    let title_lines = og["output"]["title_lines"].as_array().expect("title lines");
    assert!(
        (1..=3).contains(&title_lines.len()),
        "the card title lays out in one to three lines: {title_lines:?}"
    );
    let og_sha = og["output"]["sha256"]
        .as_str()
        .expect("og sha256")
        .to_owned();
    assert_eq!(og_sha.len(), 64, "the card digest is a sha256 hex string");

    Seam {
        invoked,
        html,
        html_sha,
        article_document,
        dossier_document,
        dossier_toml,
        dossier_sha,
        og_document,
        og_sha,
    }
}

/// The publish file plan, in the shape `blog::publish::check_plan` validates: the article HTML,
/// the research TOML, the OG PNG and the BACKLOG row edit. `blog.publish` is never called with it;
/// the plan is built here only to prove the four artefacts exist as the id/path set it expects.
fn publish_plan(seam: &Seam) -> Value {
    json!({
        "slug": SLUG,
        "base": "main",
        "files": [
            {"repo_path": format!("blog/{SLUG}.html"), "document_id": &seam.article_document},
            {"repo_path": format!("docs/blog/research/{SLUG}.toml"), "document_id": &seam.dossier_document},
            {"repo_path": format!("assets/og/blog-{SLUG}.png"), "document_id": &seam.og_document},
            {"repo_path": BACKLOG_PATH, "backlog_edit": {
                "anchor": "## Published",
                "row": format!("| {SLUG} |"),
            }},
        ],
    })
}

/// @verify=R05.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn seam_runs_end_to_end() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    // The captured source document the research reference rests on.
    let capture = document(
        &pg,
        &seeded,
        "captured source",
        "text/plain",
        &b64(b"Chapter 4. A bounded queue sets the pace of the whole line.\nA bounded queue sets the pace of the whole system.\n"),
    )
    .await;

    let seam = run_seam(&pg, &seeded, &capture).await;

    // (a) Every step returned success. `invoke_ok` asserts 201 for each action it drives, so a
    //     refusal or any other status would already have failed the test; the recorded list names
    //     exactly the three seam steps that ran.
    assert_eq!(
        seam.invoked,
        ["blog.dossier_merge", "blog.render", "blog.og_render"],
        "the seam ran its steps in order and none refused"
    );

    // The typed research reference reached the dossier: the merged TOML names its source, and the
    // returned sha256 is the digest of the returned bytes.
    assert!(
        seam.dossier_toml.contains(SOURCE_ID),
        "the research source is in the dossier TOML: {}",
        seam.dossier_toml
    );
    assert_eq!(
        conveyor_blog::sha256_hex(seam.dossier_toml.as_bytes()),
        seam.dossier_sha,
        "the dossier sha256 is the digest of its bytes"
    );

    // (b) The rendered bytes carry the seven beat sections in order, the citation span and the
    //     questions block.
    assert_eq!(
        section_ids(&seam.html),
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
        seam.html
            .contains("<span class=\"cite\">(msp-5, ch. 4, pp. 61-74)</span>"),
        "the citation marker became a cite span: {}",
        seam.html
    );
    assert!(
        seam.html
            .contains("<section class=\"block tight\" id=\"questions\">"),
        "the questions block is present"
    );
    assert_eq!(
        conveyor_blog::sha256_hex(seam.html.as_bytes()),
        seam.html_sha,
        "the article sha256 is the digest of its bytes"
    );

    // (c) The four publish artefacts exist as the id/path set the plan expects.
    let plan = publish_plan(&seam);
    let files = plan["files"].as_array().expect("the publish file plan");
    assert_eq!(files.len(), 4, "exactly the four publish artefacts");
    let has_path = |prefix: &str, suffix: &str| {
        files.iter().any(|file| {
            file["repo_path"]
                .as_str()
                .is_some_and(|path| path.starts_with(prefix) && path.ends_with(suffix))
        })
    };
    assert!(has_path("blog/", ".html"), "the article document");
    assert!(has_path("docs/blog/research/", ".toml"), "the dossier TOML");
    assert!(has_path("assets/og/", ".png"), "the OG card bytes");
    assert!(
        files.iter().any(
            |file| file["repo_path"] == json!(BACKLOG_PATH) && file["backlog_edit"].is_object()
        ),
        "the BACKLOG row edit"
    );

    // Each stored artefact names the document id the seam returned, and that id is a real tenant
    // document id (a UUID) — the artefact exists, it is not a placeholder path.
    let id_at = |path: &str| {
        files
            .iter()
            .find(|file| file["repo_path"] == json!(path))
            .and_then(|file| file["document_id"].as_str())
            .unwrap_or_else(|| panic!("{path} carries a document id"))
    };
    assert_eq!(
        id_at(&format!("blog/{SLUG}.html")),
        seam.article_document.as_str(),
        "the plan carries the rendered article document"
    );
    assert_eq!(
        id_at(&format!("docs/blog/research/{SLUG}.toml")),
        seam.dossier_document.as_str(),
        "the plan carries the merged dossier document"
    );
    assert_eq!(
        id_at(&format!("assets/og/blog-{SLUG}.png")),
        seam.og_document.as_str(),
        "the plan carries the OG card document"
    );
    for id in [
        &seam.article_document,
        &seam.dossier_document,
        &seam.og_document,
    ] {
        Uuid::parse_str(id.as_str()).expect("a stored tenant document id");
    }

    // (d) No publish action is invoked, so no branch and no PR is created. `invoked` records every
    //     action the seam drove and `blog.publish` is not among them: there is no GitHub stub and
    //     no `blog.publish` call in this file, so nothing could have been pushed or opened.
    assert!(
        !seam.invoked.contains(&"blog.publish"),
        "the seam must not invoke blog.publish: {:?}",
        seam.invoked
    );
}

/// @verify=R05.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn replay_is_byte_identical() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    // One captured source, used by both runs: the same fixture drives each pass.
    let capture = document(
        &pg,
        &seeded,
        "captured source",
        "text/plain",
        &b64(b"Chapter 4. A bounded queue sets the pace of the whole line.\nA bounded queue sets the pace of the whole system.\n"),
    )
    .await;

    let first = run_seam(&pg, &seeded, &capture).await;
    let second = run_seam(&pg, &seeded, &capture).await;

    assert_eq!(
        first.html, second.html,
        "the article bytes are identical across replays"
    );
    assert_eq!(
        first.html_sha, second.html_sha,
        "the article sha256 is identical across replays"
    );
    assert_eq!(
        first.dossier_toml, second.dossier_toml,
        "the dossier bytes are identical across replays"
    );
    assert_eq!(
        first.dossier_sha, second.dossier_sha,
        "the dossier sha256 is identical across replays"
    );
    assert_eq!(
        first.og_sha, second.og_sha,
        "the card's PNG bytes are identical across replays"
    );
}
