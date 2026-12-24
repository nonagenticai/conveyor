//! @verify=R02.1 / R02.2 / R02.3 / R02.4 / R02.5 — figures splice into the article from stored
//! content, and `blog.publish` accepts the figure source/render pair alongside its four artefacts.
//!
//! The action never reads the target repository: a figure arrives as stored content
//! (`{id, beat, alt, document_id}`), and the document holds the committed render snippet's bytes.
//! The committed *paths* and the kind are the typed figure plan's concern
//! (`conveyor_blog::figure`); `blog.publish` carries the paths as ordinary files.

use crate::blog_support;
use crate::support;

use base64::Engine as _;
use conveyor_actions::{invoke, registry};
use serde_json::{Value, json};
use uuid::Uuid;

const CLAIM: &str = "The goal is throughput, not local efficiency.";
const SLUG: &str = "figure-article";
const PNG_1X1: &str = "iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg==";

// ── the render harness (mirrors blog_render.rs) ─────────────────────────────────────────────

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
        "research": "research/figure-article.toml",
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

/// The same beats with the mechanism prose carrying `mechanism_text` (where the marker lives).
fn sections_with_mechanism(mechanism_text: &str) -> Vec<Value> {
    let mut beats = sections();
    beats[3] = json!({"id": "mechanism", "text": mechanism_text});
    beats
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

fn article_input(contract: Value, draft: Value, figures: Value) -> Value {
    json!({"contract": contract, "draft": draft, "figures": figures})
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

/// The bytes of one `<section class="block" id="…">`, up to the next beat section.
fn section<'a>(html: &'a str, id: &str) -> &'a str {
    let open = format!("<section class=\"block\" id=\"{id}\">");
    let start = html
        .find(open.as_str())
        .unwrap_or_else(|| panic!("{id} section"));
    let rest = &html[start + open.len()..];
    let end = rest.find("<section class=\"block\" ").unwrap_or(rest.len());
    &rest[..end]
}

fn b64(bytes: &[u8]) -> String {
    base64::engine::general_purpose::STANDARD.encode(bytes)
}

/// Store bytes as a document through `documents.create` and return its id.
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

// ── R02.1 ─────────────────────────────────────────────────────────────────────────────────────

/// @verify=R02.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn figure_splices_into_beat() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    // The committed render snippet, supplied to the action as a stored document's bytes.
    let snippet =
        "<svg xmlns=\"http://www.w3.org/2000/svg\"><rect width=\"8\" height=\"8\"/></svg>";
    let render_doc = document(
        &pg,
        &seeded,
        "figure render",
        "text/plain",
        &b64(snippet.as_bytes()),
    )
    .await;

    let draft = draft_from(sections_with_mechanism(
        "A bounded queue sets the pace of the whole line. {{figure:diagram-1}}",
    ));
    let figures = json!([{
        "id": "diagram-1",
        "beat": "mechanism",
        "alt": "A bounded queue diagram",
        "document_id": render_doc,
    }]);

    let body = rendered(
        &pg,
        &seeded,
        article_input(contract("none"), draft, figures),
    )
    .await;
    let html = body["output"]["html"].as_str().expect("html");

    // The element sits inside the mechanism beat, carrying the stored snippet verbatim.
    let mechanism = section(html, "mechanism");
    assert!(
        mechanism.contains("<figure class=\"figure\" id=\"diagram-1\">"),
        "the figure element is in the mechanism section: {mechanism}"
    );
    assert!(
        mechanism.contains("<span class=\"figure-alt\">A bounded queue diagram</span>"),
        "the alt text is spliced: {mechanism}"
    );
    assert!(
        mechanism.contains(snippet),
        "the committed render snippet is inserted verbatim: {mechanism}"
    );
    assert!(
        !html.contains("{{figure:"),
        "the marker never survives into the output"
    );
}

// ── R02.2 ─────────────────────────────────────────────────────────────────────────────────────

/// @verify=R02.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn unknown_figure_refused() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    // A marker with no figure entry: the renderer refuses rather than emitting a dangling marker.
    let draft = draft_from(sections_with_mechanism(
        "A bounded queue sets the pace. {{figure:missing}}",
    ));
    let input = article_input(contract("none"), draft, json!([]));

    assert_eq!(refused(&pg, &seeded, input).await, "figure_unknown");
}

// ── R02.3 ─────────────────────────────────────────────────────────────────────────────────────

/// @verify=R02.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn source_and_render_required() {
    // The typed figure plan is the authority on the committed pair. `blog.publish`'s flat file plan
    // carries the figure source/render as ordinary files and does not parse figure paths, so the
    // "must carry both" refusal lives where the plan is parsed — `conveyor_blog::figure`.
    let only_render = json!({"figures": [{
        "id": "f1", "kind": "chart", "beat": "mechanism",
        "source": "", "render": "assets/blog/f1.svg", "alt": "a chart"
    }]});
    let plan = conveyor_blog::figure::parse(&only_render).expect("the plan document parses");
    assert_eq!(
        plan.check(&conveyor_blog::figure::BEATS)
            .expect_err("a source is required")
            .code(),
        "figure_source_missing"
    );

    let only_source = json!({"figures": [{
        "id": "f1", "kind": "chart", "beat": "mechanism",
        "source": "docs/blog/figures/f1.txt", "render": "", "alt": "a chart"
    }]});
    let plan = conveyor_blog::figure::parse(&only_source).expect("the plan document parses");
    assert_eq!(
        plan.check(&conveyor_blog::figure::BEATS)
            .expect_err("a render is required")
            .code(),
        "figure_render_missing"
    );
}

// ── R02.4 ─────────────────────────────────────────────────────────────────────────────────────

/// @verify=R02.4
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn unknown_kind_or_unassigned_beat_refused() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    // An unassigned beat: the marker sits in `mechanism`, but the figure is assigned to `evidence`.
    let render_doc = document(
        &pg,
        &seeded,
        "figure render",
        "text/plain",
        &b64(b"<svg></svg>"),
    )
    .await;
    let draft = draft_from(sections_with_mechanism(
        "A bounded queue sets the pace. {{figure:diagram-1}}",
    ));
    let figures = json!([{
        "id": "diagram-1",
        "beat": "evidence",
        "alt": "A diagram",
        "document_id": render_doc,
    }]);
    let input = article_input(contract("none"), draft, figures);
    assert_eq!(refused(&pg, &seeded, input).await, "figure_unassigned");

    // An unknown kind is refused wherever the typed figure plan is parsed.
    let unknown_kind = json!({"figures": [{
        "id": "f1", "kind": "hologram", "beat": "mechanism",
        "source": "s", "render": "r", "alt": "a"
    }]});
    let plan = conveyor_blog::figure::parse(&unknown_kind).expect("the plan document parses");
    assert_eq!(
        plan.check(&conveyor_blog::figure::BEATS)
            .expect_err("the kind is outside the seven")
            .code(),
        "figure_kind_unknown"
    );
}

// ── R02.5 ─────────────────────────────────────────────────────────────────────────────────────

/// The dossier the publish plan carries and the review certifies: one claim and an artefact that
/// resolves to it by text, so `blog.publish`'s evidence gate (R09.8) has a merged, reviewed
/// dossier to join against.
const DOSSIER_TOML: &str = r#"
[meta]
slug = "figure-article"
title = "Figure article"

[[source]]
id = "src-1"
kind = "primary"

[[source.claim]]
text = "A bounded queue sets the pace of the line."

[[artefact]]
claim = "A bounded queue sets the pace of the line."
kind = "repo_path"
ref = "crates/queue.rs@abc123"
date = "2026-12-01"
"#;

/// Merge the plan's dossier and certify a pass over its exact bytes, so `blog.publish` has the
/// passing review R09.8 requires. Returns the canonical dossier TOML the plan must carry.
async fn certified_dossier(pg: &support::Pg, seeded: &support::Seeded) -> String {
    let merged = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        blog_support::request(
            "blog.dossier_merge",
            seeded.user_id,
            json!({"documents": [{"toml": DOSSIER_TOML}]}),
        ),
    )
    .await
    .unwrap_or_else(|error| {
        panic!(
            "blog.dossier_merge refused: {} — {}",
            error.code, error.detail
        )
    });
    assert_eq!(merged.status, 201, "{}", merged.body);
    let toml = merged.body["output"]["dossier"]["toml"]
        .as_str()
        .expect("the merged dossier TOML")
        .to_owned();

    let certified = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        blog_support::request(
            "blog.review_certify",
            seeded.user_id,
            json!({
                "writer_run": Uuid::now_v7().to_string(),
                "verifier_run": Uuid::now_v7().to_string(),
                "verdict": {
                    "row": "transfer",
                    "verdict": "pass",
                    "quote": "the boundary is named",
                    "reason": "the transfer section states what does not transfer"
                },
                "convergence": {"ok": true, "failing": [], "resolved": 1},
                "dossier_toml": toml,
            }),
        ),
    )
    .await
    .unwrap_or_else(|error| {
        panic!(
            "blog.review_certify refused: {} — {}",
            error.code, error.detail
        )
    });
    assert_eq!(certified.status, 200, "{}", certified.body);
    toml
}

async fn repository(pg: &support::Pg, seeded: &support::Seeded) -> Uuid {
    let mut tx = conveyor_store::begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scoped tx");
    let secret = conveyor_store::secret::create_secret_tx(
        &mut tx,
        seeded.tenant,
        "github.write",
        b"test-github-write-token",
        "tenant",
    )
    .await
    .expect("the write secret");
    let repo = conveyor_store::repository::create_repository_tx(
        &mut tx,
        seeded.tenant,
        &conveyor_store::repository::NewRepository {
            provider: "github".to_owned(),
            url: "https://github.com/o/r".to_owned(),
            default_branch: "main".to_owned(),
            installation_ref: None,
            credential_secret_id: Some(secret.id),
        },
    )
    .await
    .expect("the repository row");
    tx.commit().await.expect("commit");
    repo.id
}

/// @verify=R02.5
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn publish_accepts_figure_paths() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let repository_id = repository(&pg, &seeded).await;
    let github = blog_support::GitHubStub::start().await;

    let html = document(
        &pg,
        &seeded,
        "article",
        "text/html",
        &b64(
            b"<!--build\npublished: 2026-12-21\nupdated: 2026-12-21\n-->\n<!doctype html><h1>Lineage</h1>",
        ),
    )
    .await;
    let dossier_toml = certified_dossier(&pg, &seeded).await;
    let toml = document(
        &pg,
        &seeded,
        "research",
        "text/plain",
        &b64(dossier_toml.as_bytes()),
    )
    .await;
    let png = document(&pg, &seeded, "og", "image/png", PNG_1X1).await;

    // A committed source-and-render pair, carried as two extra files alongside the four artefacts.
    let figure_source = document(
        &pg,
        &seeded,
        "figure source",
        "text/plain",
        &b64(b"graph TD; A-->B;\n"),
    )
    .await;
    let figure_render = document(
        &pg,
        &seeded,
        "figure render",
        "text/plain",
        &b64(b"<svg></svg>"),
    )
    .await;
    let source_path = format!("docs/blog/figures/{SLUG}/diagram.txt");
    let render_path = format!("assets/blog/figures/{SLUG}/diagram.svg");

    let input = json!({
        "repository_id": repository_id,
        "base": "main",
        "slug": SLUG,
        "files": [
            {"repo_path": format!("blog/{SLUG}.html"), "document_id": html},
            {"repo_path": format!("docs/blog/research/{SLUG}.toml"), "document_id": toml},
            {"repo_path": format!("assets/og/blog-{SLUG}.png"), "document_id": png},
            {"repo_path": "docs/blog/BACKLOG.md", "backlog_edit": {
                "anchor": "## Published",
                "row": format!("| {SLUG} |"),
            }},
            {"repo_path": source_path, "document_id": figure_source},
            {"repo_path": render_path, "document_id": figure_render},
        ],
    });

    let outcome = conveyor_actions::invoke_with_build(
        &pg.runtime,
        registry(),
        seeded.tenant,
        blog_support::request("blog.publish", seeded.user_id, input),
        Default::default(),
        github.sources(),
    )
    .await
    .unwrap_or_else(|error| panic!("blog.publish refused: {} — {}", error.code, error.detail));

    assert_eq!(outcome.status, 201, "{}", outcome.body);
    let files: Vec<&str> = outcome.body["output"]["files"]
        .as_array()
        .expect("files")
        .iter()
        .filter_map(Value::as_str)
        .collect();
    assert!(
        files.contains(&source_path.as_str()),
        "the figure source is in the resulting plan: {files:?}"
    );
    assert!(
        files.contains(&render_path.as_str()),
        "the figure render is in the resulting plan: {files:?}"
    );
    assert_eq!(
        files.len(),
        6,
        "the four artefacts plus the pair: {files:?}"
    );

    // The figure paths reach the created tree.
    let tree_paths = github.created_tree_paths();
    assert!(tree_paths.contains(&source_path), "{tree_paths:?}");
    assert!(tree_paths.contains(&render_path), "{tree_paths:?}");
}

/// A figure naming a document that does not exist is refused, not stored.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn figure_document_missing_is_refused() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    let draft = draft_from(sections_with_mechanism(
        "A bounded queue sets the pace. {{figure:diagram-1}}",
    ));
    let figures = json!([{
        "id": "diagram-1",
        "beat": "mechanism",
        "alt": "A bounded queue diagram",
        "document_id": Uuid::now_v7().to_string(),
    }]);
    assert_eq!(
        refused(
            &pg,
            &seeded,
            article_input(contract("none"), draft, figures)
        )
        .await,
        "figure_document_missing"
    );
}

/// A figure whose stored render is not UTF-8 text is refused, not spliced as lossy text.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn figure_document_not_text_is_refused() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    let render_doc = document(
        &pg,
        &seeded,
        "figure render bytes",
        "image/png",
        &b64(&[0x89, 0x50, 0x4e, 0x47, 0x0d, 0x0a, 0x1a, 0x0a, 0xff]),
    )
    .await;

    let draft = draft_from(sections_with_mechanism(
        "A bounded queue sets the pace. {{figure:diagram-1}}",
    ));
    let figures = json!([{
        "id": "diagram-1",
        "beat": "mechanism",
        "alt": "A bounded queue diagram",
        "document_id": render_doc,
    }]);
    assert_eq!(
        refused(
            &pg,
            &seeded,
            article_input(contract("none"), draft, figures)
        )
        .await,
        "figure_document_not_text"
    );
}
