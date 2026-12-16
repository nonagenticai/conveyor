//! @verify=R03.1 / R03.2 / R03.3 / R03.4 — `blog.dossier_merge` ingests a typed research
//! reference: a captured source, a locator, and a book claim labelled secondary (§4).
//!
//! The reference is built by the action, never hand-written TOML: each `research` entry becomes a
//! `[[source]]` carrying its capture and one `[[source.claim]]` per claim, merged in the authored
//! order. A refusal is asserted on the action's own stable code (a 422), with nothing stored.

mod blog_support;
mod support;

use conveyor_actions::{invoke, registry};
use serde_json::{Value, json};
use uuid::Uuid;

fn claim(text: &str, locator: &str) -> Value {
    json!({"text": text, "locator": locator})
}

fn capture_url() -> Value {
    json!({"url": "https://example.org/captured/line.pdf"})
}

fn reference(source_id: &str, kind: &str, capture: Value, claims: Vec<Value>) -> Value {
    json!({
        "source_id": source_id,
        "kind": kind,
        "capture": capture,
        "claims": claims,
    })
}

fn input(research: Vec<Value>) -> Value {
    json!({"documents": [], "research": research})
}

/// Invoke `blog.dossier_merge` and return the outcome body; a creation is 201.
async fn merged(pg: &support::Pg, seeded: &support::Seeded, input: Value) -> Value {
    let outcome = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        blog_support::request("blog.dossier_merge", seeded.user_id, input),
    )
    .await
    .unwrap_or_else(|error| {
        panic!(
            "blog.dossier_merge refused: {} — {}",
            error.code, error.detail
        )
    });
    assert_eq!(outcome.status, 201, "{}", outcome.body);
    outcome.body
}

/// Invoke `blog.dossier_merge` and return the stable refusal code (a 422).
async fn refused(pg: &support::Pg, seeded: &support::Seeded, input: Value) -> String {
    match invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        blog_support::request("blog.dossier_merge", seeded.user_id, input),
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
                "a research refusal is a 422, not {}: {}",
                error.status, error.code
            );
            error.code.to_string()
        }
    }
}

/// The merged dossier's TOML bytes.
fn dossier_toml(body: &Value) -> &str {
    body["output"]["dossier"]["toml"]
        .as_str()
        .expect("the merged dossier toml")
}

/// @verify=R03.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn complete_reference_accepted() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    let reference_input = input(vec![reference(
        "msp-5",
        "secondary",
        capture_url(),
        vec![claim(
            "A bounded queue sets the pace of the whole line.",
            "ch. 3, pp. 41–50",
        )],
    )]);

    let body = merged(&pg, &seeded, reference_input.clone()).await;
    let toml = dossier_toml(&body);

    assert!(toml.contains("id = \"msp-5\""), "the source id: {toml}");
    assert!(
        toml.contains("kind = \"secondary\""),
        "the source kind: {toml}"
    );
    assert!(
        toml.contains("url = \"https://example.org/captured/line.pdf\""),
        "the capture: {toml}"
    );
    assert!(
        toml.contains("text = \"A bounded queue sets the pace of the whole line.\""),
        "the claim: {toml}"
    );
    assert!(
        toml.contains("sections = \"ch. 3, pp. 41–50\""),
        "the locator: {toml}"
    );

    // The claim stays the typed secondary the reference declared and carries the capture url
    // (not just the source-level url), so the homepage ledger's secondary rules see it.
    let dossier =
        conveyor_blog::model::Dossier::parse_toml(toml).expect("the merged dossier parses");
    let source = dossier.source.first().expect("the merged source");
    assert_eq!(source.kind.as_deref(), Some("secondary"));
    assert_eq!(
        source.url.as_deref(),
        Some("https://example.org/captured/line.pdf")
    );
    let claim = source.claim.first().expect("the merged claim");
    assert_eq!(claim.kind.as_deref(), Some("secondary"));
    assert_eq!(claim.sections.as_deref(), Some("ch. 3, pp. 41–50"));
    assert_eq!(
        claim.url.as_deref(),
        Some("https://example.org/captured/line.pdf"),
        "the claim carries the reference capture url"
    );
    assert_eq!(claim.chapters, "ch. 3");
    assert_eq!(claim.pages.as_deref(), Some("pp. 41–50"));

    // Idempotent: the identical reference merges to the same canonical bytes and sha256.
    let again = merged(&pg, &seeded, reference_input).await;
    assert_eq!(
        again["output"]["dossier"]["sha256"], body["output"]["dossier"]["sha256"],
        "a second identical merge carries the same sha256"
    );
    assert_eq!(
        again["output"]["dossier"]["document_id"], body["output"]["dossier"]["document_id"],
        "a second identical merge returns the same content-addressed document id, so only one \
         row is stored"
    );
    assert_eq!(
        again["output"]["dossier"]["toml"], body["output"]["dossier"]["toml"],
        "a second identical merge renders the same canonical toml"
    );
}

/// @verify=R03.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn missing_capture_refused() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    // A reference with neither a captured document nor a url.
    assert_eq!(
        refused(
            &pg,
            &seeded,
            input(vec![json!({
                "source_id": "msp-5",
                "kind": "secondary",
                "claims": [claim("A claim about the queue.", "ch. 1")],
            })])
        )
        .await,
        "source_uncaptured"
    );

    // A capture naming a document that does not exist in the tenant.
    let missing = Uuid::now_v7().to_string();
    assert_eq!(
        refused(
            &pg,
            &seeded,
            input(vec![reference(
                "msp-5",
                "secondary",
                json!({"document_id": missing}),
                vec![claim("A claim about the queue.", "ch. 1")],
            )])
        )
        .await,
        "source_uncaptured"
    );
}

/// @verify=R03.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn missing_locator_refused() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    assert_eq!(
        refused(
            &pg,
            &seeded,
            input(vec![reference(
                "msp-5",
                "secondary",
                capture_url(),
                vec![claim("A claim with no locator.", "   ")],
            )])
        )
        .await,
        "locator_missing"
    );
}

/// A section-only locator (`§ …`) is accepted for a typed secondary reference: the merged claim
/// keeps `kind = "secondary"`, the section locator, and the capture url.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn section_only_locator_accepted_with_url() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    let body = merged(
        &pg,
        &seeded,
        input(vec![reference(
            "msp-5",
            "secondary",
            capture_url(),
            vec![claim(
                "The doctrine of local efficiencies hides the constraint.",
                "§ Local efficiencies",
            )],
        )]),
    )
    .await;
    let dossier =
        conveyor_blog::model::Dossier::parse_toml(dossier_toml(&body)).expect("the merged toml");
    let claim = dossier
        .source
        .first()
        .and_then(|source| source.claim.first())
        .expect("the merged claim");
    assert_eq!(claim.kind.as_deref(), Some("secondary"));
    assert_eq!(claim.sections.as_deref(), Some("§ Local efficiencies"));
    assert_eq!(
        claim.url.as_deref(),
        Some("https://example.org/captured/line.pdf")
    );
    assert!(claim.chapters.is_empty());
    assert_eq!(claim.pages, None);
}

/// @verify=R03.4
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn book_claim_requires_secondary() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    // A book named directly (`kind = "book"`) is not a captured secondary: refused.
    assert_eq!(
        refused(
            &pg,
            &seeded,
            input(vec![reference(
                "goldratt",
                "book",
                capture_url(),
                vec![claim("A claim drawn from a book.", "ch. 8, pp. 128–131")],
            )])
        )
        .await,
        "secondary_source_required"
    );

    // The same claim submitted as a captured secondary is accepted.
    let accepted = merged(
        &pg,
        &seeded,
        input(vec![reference(
            "goldratt-secondary",
            "secondary",
            capture_url(),
            vec![claim("A claim drawn from a book.", "ch. 8, pp. 128–131")],
        )]),
    )
    .await;
    let toml = dossier_toml(&accepted);
    assert!(
        toml.contains("id = \"goldratt-secondary\""),
        "the secondary source is built: {toml}"
    );
    assert!(
        toml.contains("kind = \"secondary\""),
        "the secondary kind is recorded: {toml}"
    );
}

/// Guards R03.4's secondary rule: a direct primary source (`kind = "primary"`) is not a captured
/// secondary, so the seam refuses it with `source_kind_invalid`. A plain test — R03.4's own
/// scenario asserts the book refusal.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn primary_kind_is_refused() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    assert_eq!(
        refused(
            &pg,
            &seeded,
            input(vec![reference(
                "primary-report",
                "primary",
                capture_url(),
                vec![claim("A claim drawn from a primary source.", "p. 4")],
            )])
        )
        .await,
        "source_kind_invalid"
    );
}
