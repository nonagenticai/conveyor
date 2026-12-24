//! @verify=R03.1 / R03.2 / R03.3 / R03.4 — `blog.dossier_merge` ingests a typed research
//! reference: a captured source, a locator, and a book claim labelled secondary (§4).
//!
//! The reference is built by the action, never hand-written TOML: each `research` entry becomes a
//! `[[source]]` carrying its capture and one `[[source.claim]]` per claim, merged in the authored
//! order. A refusal is asserted on the action's own stable code (a 422), with nothing stored.

use crate::blog_support;
use crate::support;

use base64::Engine as _;
use conveyor_actions::{invoke, registry};
use serde_json::{Value, json};
use uuid::Uuid;

fn claim(text: &str, locator: &str) -> Value {
    json!({"text": text, "locator": locator})
}

const CAPTURE_URL: &str = "https://example.org/captured/line.pdf";

/// A capture naming a stored capture document and its matching URL.
async fn capture_with_url(pg: &support::Pg, seeded: &support::Seeded) -> Value {
    let document_id = capture_document_with_external_ref(pg, seeded, CAPTURE_URL).await;
    json!({"document_id": document_id, "url": CAPTURE_URL})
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

async fn dossier_count(pg: &support::Pg, tenant: Uuid) -> i64 {
    sqlx::query_scalar(
        "SELECT count(*) FROM document \
          WHERE tenant_id = $1 AND kind = 'export' AND meta->>'format' = 'blog-dossier'",
    )
    .bind(tenant)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count the blog-dossier documents")
}

/// @verify=R03.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn complete_reference_accepted() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    let capture = capture_with_url(&pg, &seeded).await;
    let reference_input = input(vec![reference(
        "msp-5",
        "secondary",
        capture,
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
    assert_eq!(source.url.as_deref(), Some(CAPTURE_URL));
    assert!(
        source.document_id.is_some(),
        "the source keeps the stored capture document id: {toml}"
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

/// `@verify=B023R.5` — a research claim whose locator is a conveyor repository path must carry a
/// matching dated artefact (§5); without one `blog.dossier_merge` refuses `artefact_missing` and
/// stores nothing, and with a matching `repo_path` artefact it merges.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn dossier_merge_requires_repo_path_claim_artefact() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let capture = capture_with_url(&pg, &seeded).await;
    let text = "Presence reports working:true only for a running run with an unexpired lease.";
    let locator = "docs/design/GEMBA-WALK-PRESENCE.md §1 Presence";
    let before = dossier_count(&pg, seeded.tenant_id).await;

    let without_artefact = input(vec![reference(
        "msp-5",
        "secondary",
        capture.clone(),
        vec![claim(text, locator)],
    )]);
    assert_eq!(
        refused(&pg, &seeded, without_artefact).await,
        "artefact_missing",
        "a repo-path claim with no matching artefact refuses typed"
    );
    assert_eq!(
        dossier_count(&pg, seeded.tenant_id).await,
        before,
        "a refused merge stores no dossier document"
    );

    // A root-level repository path (SPEC_V2.md §4.7) and an owner/repo-prefixed locator are
    // repository paths too; a DOI-shaped external locator is not.
    let root_text = "The computed queues section remains unread.";
    let root_reference = input(vec![reference(
        "msp-5",
        "secondary",
        capture.clone(),
        vec![claim(root_text, "SPEC_V2.md §4.7")],
    )]);
    assert_eq!(
        refused(&pg, &seeded, root_reference).await,
        "artefact_missing",
        "a root-level repo path claim refuses without an artefact"
    );
    let prefixed_reference = input(vec![reference(
        "msp-5",
        "secondary",
        capture.clone(),
        vec![claim(
            root_text,
            "nonagenticai/conveyor docs/design/GEMBA-WALK-PRESENCE.md §1 Presence",
        )],
    )]);
    assert_eq!(
        refused(&pg, &seeded, prefixed_reference).await,
        "artefact_missing",
        "an owner/repo-prefixed repo path claim refuses without an artefact"
    );
    let mut wrong_artefact = reference(
        "msp-5",
        "secondary",
        capture.clone(),
        vec![claim(text, locator)],
    );
    wrong_artefact["artefacts"] = json!([{
        "claim": text,
        "kind": "metric",
        "ref": "unrelated-metric",
        "date": "2026-12-02",
    }]);
    assert_eq!(
        refused(&pg, &seeded, input(vec![wrong_artefact])).await,
        "artefact_missing",
        "an artefact with the wrong kind/ref does not cover a repo-path claim"
    );

    // An external-source locator (§ heading) needs no conveyor artefact and still merges.
    let external = reference(
        "msp-5",
        "secondary",
        capture.clone(),
        vec![claim(
            "Visual management is a lean term defined by the Lean Enterprise Institute.",
            "§ Visual management",
        )],
    );
    let external_body = merged(&pg, &seeded, input(vec![external])).await;
    let external_dossier = conveyor_blog::model::Dossier::parse_toml(dossier_toml(&external_body))
        .expect("the external dossier parses");
    assert!(
        external_dossier.artefact.is_empty(),
        "an external-source claim needs no conveyor artefact"
    );
    let doi = reference(
        "msp-5",
        "secondary",
        capture.clone(),
        vec![claim(
            "A published study reports the effect.",
            "doi:10.1145/3290605.3300233",
        )],
    );
    let doi_body = merged(&pg, &seeded, input(vec![doi])).await;
    let doi_dossier =
        conveyor_blog::model::Dossier::parse_toml(dossier_toml(&doi_body)).expect("doi dossier");
    assert!(
        doi_dossier.artefact.is_empty(),
        "a DOI locator is an external citation, not a repo path"
    );

    let mut with_artefact = reference(
        "msp-5",
        "secondary",
        capture,
        vec![
            claim(
                "Visual management is a lean term defined by the Lean Enterprise Institute.",
                "§ Visual management",
            ),
            claim(text, locator),
        ],
    );
    with_artefact["artefacts"] = json!([{
        "claim": text,
        "kind": "repo_path",
        "ref": "docs/design/GEMBA-WALK-PRESENCE.md",
        "date": "2026-12-02",
    }]);
    let body = merged(&pg, &seeded, input(vec![with_artefact])).await;
    let toml = dossier_toml(&body);
    assert!(
        toml.contains("[[artefact]]") && toml.contains("date = \"2026-12-02\""),
        "the matching repo_path artefact is merged: {toml}"
    );
    let dossier =
        conveyor_blog::model::Dossier::parse_toml(toml).expect("the merged dossier parses");
    assert_eq!(dossier.artefact.len(), 1, "one artefact row is carried");
    assert_eq!(
        dossier.artefact[0].kind.as_deref(),
        Some("repo_path"),
        "the artefact keeps its repo_path kind"
    );
    assert_eq!(
        dossier.artefact[0].reference, "docs/design/GEMBA-WALK-PRESENCE.md",
        "the artefact carries the repository path ref"
    );
}

/// @verify=R03.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn missing_capture_refused() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    // A reference with no capture at all.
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

    // A capture naming only a url has no stored capture document to publish.
    assert_eq!(
        refused(
            &pg,
            &seeded,
            input(vec![reference(
                "msp-5",
                "secondary",
                json!({"url": CAPTURE_URL}),
                vec![claim("A claim about the queue.", "ch. 1")],
            )])
        )
        .await,
        "action-invalid-input"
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
    let capture = capture_with_url(&pg, &seeded).await;

    assert_eq!(
        refused(
            &pg,
            &seeded,
            input(vec![reference(
                "msp-5",
                "secondary",
                capture,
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
    let capture = capture_with_url(&pg, &seeded).await;

    let body = merged(
        &pg,
        &seeded,
        input(vec![reference(
            "msp-5",
            "secondary",
            capture,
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
    let capture = capture_with_url(&pg, &seeded).await;

    // A book named directly (`kind = "book"`) is not a captured secondary: refused.
    assert_eq!(
        refused(
            &pg,
            &seeded,
            input(vec![reference(
                "goldratt",
                "book",
                capture.clone(),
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
            capture,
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
    let capture = capture_with_url(&pg, &seeded).await;

    assert_eq!(
        refused(
            &pg,
            &seeded,
            input(vec![reference(
                "primary-report",
                "primary",
                capture,
                vec![claim("A claim drawn from a primary source.", "p. 4")],
            )])
        )
        .await,
        "source_kind_invalid"
    );
}

const HOMEPAGE_TAXONOMY: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../docs/blog/fixtures/homepage/taxonomy-pinned.json"
));
const HOMEPAGE_ROLE_MAP: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../docs/blog/fixtures/homepage/role-map.md"
));
const HOMEPAGE_RESEARCH_QUESTIONS: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../docs/blog/fixtures/homepage/research-questions.md"
));
const HOMEPAGE_SOURCES: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../docs/blog/fixtures/homepage/sources.toml"
));
const HOMEPAGE_BUILD_PY: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../docs/blog/fixtures/homepage/build.py"
));

fn homepage_vocabulary() -> conveyor_blog::Vocabulary {
    conveyor_blog::load_vocabulary(&conveyor_blog::VocabularyInput {
        content_ref: "e181075b3bc3b1cce6c9fdb9193610d8a51f4afd".to_owned(),
        taxonomy_json: HOMEPAGE_TAXONOMY.to_owned(),
        role_map_md: HOMEPAGE_ROLE_MAP.to_owned(),
        research_questions_md: HOMEPAGE_RESEARCH_QUESTIONS.to_owned(),
        sources_toml: HOMEPAGE_SOURCES.to_owned(),
        build_py: HOMEPAGE_BUILD_PY.to_owned(),
    })
    .expect("the pinned vocabulary loads")
}

/// Store a captured evidence document whose URL lives in `meta.url` (the `documents.create` shape).
async fn capture_document_with_meta_url(
    pg: &support::Pg,
    seeded: &support::Seeded,
    url: &str,
) -> String {
    let outcome = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        blog_support::request(
            "documents.create",
            seeded.user_id,
            json!({
                "title": "captured source",
                "content_type": "text/plain",
                "content_base64": base64::engine::general_purpose::STANDARD
                    .encode("Chapter 4. A bounded queue sets the pace of the whole line.\nA claim about the throughput result.\nA claim about the queue.\nA claim drawn from a book.\nA claim drawn from a primary source.\nThe doctrine of local efficiencies hides the constraint.\nVisual management is a lean term defined by the Lean Enterprise Institute.\nThe Lean Enterprise Institute lexicon defines visual management as the placement in plain view of tools, parts, production activities and indicators of production performance.\nA published study reports the effect.\n"),
                "meta": {"url": url},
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

/// Store a captured evidence document whose URL lives in `external_ref` (the
/// `research.web_capture` shape).
async fn capture_document_with_external_ref(
    pg: &support::Pg,
    seeded: &support::Seeded,
    url: &str,
) -> String {
    let id = Uuid::now_v7();
    let mut tx = conveyor_store::begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("begin a tenant-scoped write");
    conveyor_store::document::create_document_tx(
        &mut tx,
        seeded.tenant,
        &conveyor_store::document::NewDocument {
            id,
            project_id: None,
            card_id: None,
            parent_document_id: None,
            kind: "document".to_owned(),
            title: "captured source".to_owned(),
            status: "active".to_owned(),
            object_key: None,
            content_hash: Some(conveyor_blog::sha256_hex(
                b"Chapter 4. A bounded queue sets the pace of the whole line.\nA claim about the throughput result.\nA claim about the queue.\nA claim drawn from a book.\nA claim drawn from a primary source.\nThe doctrine of local efficiencies hides the constraint.\nVisual management is a lean term defined by the Lean Enterprise Institute.\nThe Lean Enterprise Institute lexicon defines visual management as the placement in plain view of tools, parts, production activities and indicators of production performance.\nA published study reports the effect.\n",
            )),
            body: Some("Chapter 4. A bounded queue sets the pace of the whole line.\nA claim about the throughput result.\nA claim about the queue.\nA claim drawn from a book.\nA claim drawn from a primary source.\nThe doctrine of local efficiencies hides the constraint.\nVisual management is a lean term defined by the Lean Enterprise Institute.\nThe Lean Enterprise Institute lexicon defines visual management as the placement in plain view of tools, parts, production activities and indicators of production performance.\nA published study reports the effect.\n".to_owned()),
            external_ref: Some(url.to_owned()),
            meta: json!({}),
            publishable: false,
            category: Some("evidence".to_owned()),
            unit: None,
            created_by: Some(seeded.user_id),
            updated_by: Some(seeded.user_id),
        },
    )
    .await
    .expect("store the captured document");
    tx.commit().await.expect("commit the captured document");
    id.to_string()
}

/// @verify=R03.1 — a document-only capture (`capture: {document_id}`) derives the captured URL
/// from the stored capture document (`external_ref` / `meta.url`) onto the source and every
/// claim, so the merged dossier passes `conveyor_blog::check`'s ledger with no
/// `needs the captured url` finding. The explicit `capture.url` path stays covered by
/// `complete_reference_accepted`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn document_capture_derives_url_for_the_ledger() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    let meta_url = "https://example.org/captured/from-meta-url.pdf";
    let meta_doc = capture_document_with_meta_url(&pg, &seeded, meta_url).await;
    let body = merged(
        &pg,
        &seeded,
        json!({
            "documents": [],
            "research": [{
                "source_id": "msp-5",
                "kind": "secondary",
                "capture": {"document_id": meta_doc},
                "claims": [{
                    "text": "A claim about the throughput result.",
                    "locator": "ch. 4, pp. 61-74",
                }],
            }],
            "meta": {
                "slug": "fields-clean",
                "title": "Fields clean",
                "rqs": ["RQ-2:complicates"],
            },
        }),
    )
    .await;
    let toml = dossier_toml(&body);
    let dossier = conveyor_blog::model::Dossier::parse_toml(toml).expect("the merged toml");
    let source = dossier.source.first().expect("the merged source");
    assert_eq!(source.kind.as_deref(), Some("secondary"));
    assert_eq!(source.url.as_deref(), Some(meta_url));
    let claim = source.claim.first().expect("the merged claim");
    assert_eq!(claim.kind.as_deref(), Some("secondary"));
    assert_eq!(claim.url.as_deref(), Some(meta_url));
    assert_eq!(claim.sections.as_deref(), Some("ch. 4, pp. 61-74"));
    assert_eq!(claim.chapters, "ch. 4");
    assert_eq!(claim.pages.as_deref(), Some("pp. 61-74"));

    // The real `blog.check` over the resulting dossier: the secondary claim carries its captured
    // url, so the ledger emits no `needs the captured url` finding (the clean fixture passes).
    let vocabulary = homepage_vocabulary();
    let article = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/../../docs/blog/fixtures/contract/fields-clean.html"
    ))
    .replacen(
        "sources: msp-5\n",
        "sources: msp-5\nresearch: research/fields-clean.toml\n",
        1,
    );
    let report = conveyor_blog::check(
        &conveyor_blog::CheckInput {
            slug: "fields-clean".to_owned(),
            source: article,
            og_cards: vec!["blog-fields-clean".to_owned()],
            dossier_toml: Some(toml.to_owned()),
            dossier_present: true,
            sources_toml: None,
        },
        &vocabulary,
    );
    assert!(
        report.findings.is_empty(),
        "the document-captured dossier is ledger-valid under blog.check: {:?}",
        report.findings
    );
    assert!(
        report
            .findings
            .iter()
            .all(|finding| !finding.message.contains("needs the captured url")),
        "no needs-the-captured-url finding: {:?}",
        report.findings
    );

    // The `external_ref` path (research.web_capture's stored shape) derives the same way.
    let ext_url = "https://example.org/captured/from-external-ref.pdf";
    let ext_doc = capture_document_with_external_ref(&pg, &seeded, ext_url).await;
    let ext_body = merged(
        &pg,
        &seeded,
        json!({
            "documents": [],
            "research": [{
                "source_id": "msp-5",
                "kind": "secondary",
                "capture": {"document_id": ext_doc},
                "claims": [{
                    "text": "A claim about the throughput result.",
                    "locator": "ch. 4, pp. 61-74",
                }],
            }],
            "meta": {
                "slug": "fields-clean",
                "title": "Fields clean",
                "rqs": ["RQ-2:complicates"],
            },
        }),
    )
    .await;
    let ext_dossier =
        conveyor_blog::model::Dossier::parse_toml(dossier_toml(&ext_body)).expect("the toml");
    let ext_source = ext_dossier.source.first().expect("the source");
    assert_eq!(ext_source.url.as_deref(), Some(ext_url));
    assert_eq!(
        ext_source.claim.first().expect("the claim").url.as_deref(),
        Some(ext_url)
    );
}

/// `@verify=B023SRC.4` — a stored repository-document capture URL is refused as a source
/// capture at both `blog.dossier_merge` and `blog.research_compose`, naming the stable code and
/// storing no dossier.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn repository_document_capture_refused_for_source() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let blob_url =
        "https://github.com/nonagenticai/conveyor/blob/main/docs/design/GEMBA-WALK-PRESENCE.md";
    let doc_id = capture_document_with_external_ref(&pg, &seeded, blob_url).await;
    let before = dossier_count(&pg, seeded.tenant_id).await;
    let repo_claim = "Presence is a computed read projected from live run and lease state.";
    let mut merge_input = input(vec![reference(
        "imai-gemba-kaizen",
        "secondary",
        json!({"document_id": doc_id, "url": blob_url}),
        vec![claim(
            repo_claim,
            "docs/design/GEMBA-WALK-PRESENCE.md §1 Presence",
        )],
    )]);
    merge_input["research"][0]["artefacts"] = json!([{
        "claim": repo_claim,
        "kind": "repo_path",
        "ref": "docs/design/GEMBA-WALK-PRESENCE.md",
        "date": "2026-12-02",
    }]);
    assert_eq!(
        refused(&pg, &seeded, merge_input).await,
        "source_capture_invalid",
        "a repository blob URL cannot be a source capture"
    );
    assert_eq!(
        dossier_count(&pg, seeded.tenant_id).await,
        before,
        "a refused merge stores no dossier document"
    );

    // Every repository-document form is refused: GitHub raw/tree and a bare repository path.
    for repo_url in [
        "https://github.com/nonagenticai/conveyor/raw/main/docs/design/GEMBA-WALK-PRESENCE.md",
        "https://github.com/nonagenticai/conveyor/tree/main/docs/design/GEMBA-WALK-PRESENCE.md",
        "docs/design/GEMBA-WALK-PRESENCE.md",
    ] {
        let repo_doc = capture_document_with_external_ref(&pg, &seeded, repo_url).await;
        let mut repo_merge = input(vec![reference(
            "imai-gemba-kaizen",
            "secondary",
            json!({"document_id": repo_doc, "url": repo_url}),
            vec![claim(
                repo_claim,
                "docs/design/GEMBA-WALK-PRESENCE.md §1 Presence",
            )],
        )]);
        repo_merge["research"][0]["artefacts"] = json!([{
            "claim": repo_claim,
            "kind": "repo_path",
            "ref": "docs/design/GEMBA-WALK-PRESENCE.md",
            "date": "2026-12-02",
        }]);
        assert_eq!(
            refused(&pg, &seeded, repo_merge).await,
            "source_capture_invalid",
            "repository reference {repo_url:?} cannot be a source capture"
        );
    }
    assert_eq!(
        dossier_count(&pg, seeded.tenant_id).await,
        before,
        "refused repository captures store no dossier document"
    );

    // The same refusal applies at `blog.research_compose` capture normalization.
    let raw_url = "https://raw.githubusercontent.com/nonagenticai/conveyor/main/docs/design/GEMBA-WALK-PRESENCE.md";
    let raw_doc_id = capture_document_with_external_ref(&pg, &seeded, raw_url).await;
    let research_output = json!({
        "source_id": "imai-gemba-kaizen",
        "kind": "secondary",
        "capture": {"document_id": raw_doc_id, "url": raw_url},
        "claims": [{"text": repo_claim, "locator": "docs/design/GEMBA-WALK-PRESENCE.md §1 Presence"}],
        "artefacts": [{
            "claim": repo_claim,
            "kind": "repo_path",
            "ref": "docs/design/GEMBA-WALK-PRESENCE.md",
            "date": "2026-12-02",
        }],
    });
    let compose_input = json!({
        "items": [{"output": research_output.to_string()}],
        "plan": [{
            "id": "research-1",
            "question": "RQ-8:supports",
            "source_ids": ["imai-gemba-kaizen"],
            "artefact_ids": ["nonagenticai/conveyor docs/design/GEMBA-WALK-PRESENCE.md §1 Presence"],
            "sources": "imai-gemba-kaizen",
            "artefacts": "nonagenticai/conveyor docs/design/GEMBA-WALK-PRESENCE.md §1 Presence",
        }],
        "sources": ["imai-gemba-kaizen"],
    });
    let outcome = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        blog_support::request("blog.research_compose", seeded.user_id, compose_input),
    )
    .await;
    let error = outcome.expect_err("repository-document capture refuses at compose");
    assert_eq!(error.status, 422, "{error:?}");
    assert_eq!(error.code, "source_capture_invalid", "{error:?}");
}

/// `@verify=B023SRC.5` — with the unmodified pinned vocabulary (`imai-gemba-kaizen` still labelled
/// primary in the fixture), a reference carrying only conveyor repo-path claims is refused
/// `source_misattributed` with or without the vocabulary, while a captured lean.org secondary
/// source with a section-heading claim plus a repo_path artefact and date merges with the artefact
/// carrying the claim stable id, kind, ref and valid date.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn secondary_source_requires_captured_source_claim() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let lean_url = "https://www.lean.org/lexicon-terms/visual-management/";
    let lean_doc = capture_document_with_external_ref(&pg, &seeded, lean_url).await;
    let repo_claim =
        "Presence reports working:true only for a running run with an unexpired lease.";
    let loaded = homepage_vocabulary();
    assert_eq!(
        loaded
            .sources_metadata
            .get("imai-gemba-kaizen")
            .and_then(|metadata| metadata.kind.as_ref())
            .and_then(serde_json::Value::as_str),
        Some("primary"),
        "the unmodified fixture keeps the book id's registry kind"
    );
    let vocabulary = serde_json::to_value(loaded).expect("vocabulary JSON");

    let mut repo_only = reference(
        "imai-gemba-kaizen",
        "secondary",
        json!({"document_id": lean_doc, "url": lean_url}),
        vec![claim(
            repo_claim,
            "docs/design/GEMBA-WALK-PRESENCE.md §1 Presence",
        )],
    );
    repo_only["artefacts"] = json!([{
        "claim": repo_claim,
        "kind": "repo_path",
        "ref": "docs/design/GEMBA-WALK-PRESENCE.md",
        "date": "2026-12-02",
    }]);
    assert_eq!(
        refused(&pg, &seeded, input(vec![repo_only.clone()])).await,
        "source_misattributed",
        "a source with only repository-path claims is misattributed even without a vocabulary"
    );
    let mut refused_input = input(vec![repo_only.clone()]);
    refused_input["vocabulary"] = vocabulary.clone();
    assert_eq!(
        refused(&pg, &seeded, refused_input).await,
        "source_misattributed",
        "a source with only repository-path claims is misattributed regardless of its registry kind"
    );
    let mut raw_located = repo_only;
    raw_located["claims"][0]["locator"] = json!(
        "https://github.com/nonagenticai/conveyor/raw/main/docs/design/GEMBA-WALK-PRESENCE.md §1 Presence"
    );
    let mut raw_refused = input(vec![raw_located]);
    raw_refused["vocabulary"] = vocabulary.clone();
    assert_eq!(
        refused(&pg, &seeded, raw_refused).await,
        "source_misattributed",
        "a repository raw URL locator is not a claim from the captured source"
    );
    assert_eq!(
        dossier_count(&pg, seeded.tenant_id).await,
        0,
        "no dossier is stored for a misattributed source"
    );

    let external_claim_text = "The Lean Enterprise Institute lexicon defines visual management as the placement in plain view of tools, parts, production activities and indicators of production performance.";
    let mut accepted = reference(
        "imai-gemba-kaizen",
        "secondary",
        json!({"document_id": lean_doc, "url": lean_url}),
        vec![
            claim(external_claim_text, "Visual Management definition"),
            claim(repo_claim, "docs/design/GEMBA-WALK-PRESENCE.md §1 Presence"),
        ],
    );
    accepted["artefacts"] = json!([{
        "claim": repo_claim,
        "kind": "repo_path",
        "ref": "docs/design/GEMBA-WALK-PRESENCE.md",
        "date": "2026-12-02",
    }]);
    let mut accepted_input = input(vec![accepted.clone()]);
    accepted_input["vocabulary"] = vocabulary.clone();
    let body = merged(&pg, &seeded, accepted_input).await;
    let toml = dossier_toml(&body);
    let dossier = conveyor_blog::model::Dossier::parse_toml(toml).expect("merged dossier parses");
    let source = dossier.source.first().expect("one source");
    assert_eq!(source.id, "imai-gemba-kaizen");
    assert_eq!(source.kind.as_deref(), Some("secondary"));
    assert_eq!(source.url.as_deref(), Some(lean_url));
    assert_eq!(
        source.claim.len(),
        1,
        "only the captured external claim stays under the subscription source"
    );
    assert_eq!(source.claim[0].text, external_claim_text);
    assert!(
        !source.claim.iter().any(|claim| claim.text == repo_claim),
        "the repository-path claim is not a source claim of imai-gemba-kaizen"
    );
    let stable = dossier
        .conveyor_claim
        .iter()
        .find(|entry| entry.text == repo_claim)
        .and_then(|entry| entry.stable_id.clone())
        .expect("the repo-path claim is a conveyor claim with a stable id");
    assert!(
        stable.starts_with('c') && stable.len() == 13,
        "stable id shape: {stable}"
    );
    let artefact = dossier.artefact.first().expect("one artefact");
    assert_eq!(
        artefact.claim, stable,
        "artefact names the conveyor claim stable id"
    );
    assert_eq!(artefact.kind.as_deref(), Some("repo_path"));
    assert_eq!(artefact.reference, "docs/design/GEMBA-WALK-PRESENCE.md");
    assert_eq!(artefact.date, "2026-12-02");
    assert!(
        chrono::NaiveDate::parse_from_str(&artefact.date, "%Y-%m-%d").is_ok(),
        "the artefact date is a valid ISO date"
    );

    let mut bad_date = accepted.clone();
    bad_date["artefacts"][0]["date"] = json!("2026-13-40");
    let mut bad_date_input = input(vec![bad_date]);
    bad_date_input["vocabulary"] = vocabulary.clone();
    assert_eq!(
        refused(&pg, &seeded, bad_date_input).await,
        "artefact_date_invalid"
    );
    let mut bad_kind = accepted.clone();
    bad_kind["claims"] = json!([claim(external_claim_text, "Visual Management definition")]);
    bad_kind["artefacts"] = json!([{
        "claim": external_claim_text,
        "kind": "hash",
        "ref": "https://www.lean.org/lexicon-terms/visual-management/",
        "date": "2026-12-02",
    }]);
    let mut bad_kind_input = input(vec![bad_kind]);
    bad_kind_input["vocabulary"] = vocabulary;
    assert_eq!(
        refused(&pg, &seeded, bad_kind_input).await,
        "artefact_kind_invalid"
    );
}
