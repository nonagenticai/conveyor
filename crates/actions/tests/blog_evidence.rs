//! R07 (#1979) — research evidence: the collected outputs merge once, the researcher's tool gate is
//! pinned, and a claim above the cap is a typed split.
//!
//! R07.1/R07.2 live in `crates/workflow/tests/blog_research.rs`. These tests carry `@verify=R07.N`.

use crate::blog_support;
use crate::support;

use base64::Engine as _;
use conveyor_actions::{invoke, registry};
use conveyor_store::begin_scoped;
use conveyor_store::blog_evidence::{self, DossierIdentity, NewClaim, NewOpenQuestion};
use conveyor_store::document::{NewDocument, create_document_tx};
use conveyor_workflow::blog_research::{RESEARCH_TOOLS, research_tool_permitted, researcher_tools};
use serde_json::{Value, json};
use uuid::Uuid;

fn b64(bytes: &[u8]) -> String {
    base64::engine::general_purpose::STANDARD.encode(bytes)
}

/// Store bytes as a document through `documents.create` and return its id — the captured secondary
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

/// Invoke a creation action and return its outcome body; a refusal fails with the action's code.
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

/// @verify=R07.3 — collected evidence merges once; the content-addressed dossier id is stable.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn collected_evidence_merges_once() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;

    let capture = document(
        &pg,
        &seeded,
        "captured source",
        "text/plain",
        &b64(b"Chapter 4. A bounded queue sets the pace of the whole line.\nThe pace of the whole system.\n"),
    )
    .await;

    // One typed research reference, §4-shaped: a captured secondary source with a located claim,
    // a dated artefact over that claim, and one open question.
    let input = json!({
        "documents": [],
        "research": [{
            "source_id": "msp-5",
            "kind": "secondary",
            "capture": {"document_id": capture},
            "claims": [{
                "text": "A bounded queue sets the pace of the whole system.",
                "locator": "ch. 4, pp. 61-74",
            }],
            "artefacts": [{
                "claim": "A bounded queue sets the pace of the whole system.",
                "kind": "repo_path",
                "ref": "crates/blog/src/merge.rs",
                "date": "2026-12-09",
            }],
            "open_questions": ["How does the queue bound the line under load?"],
        }],
        "title": "R07 evidence dossier",
    });

    let first = invoke_ok(&pg, &seeded, "blog.dossier_merge", input.clone()).await;
    let second = invoke_ok(&pg, &seeded, "blog.dossier_merge", input).await;

    let first_id = first["output"]["dossier"]["document_id"]
        .as_str()
        .expect("the first dossier id");
    let second_id = second["output"]["dossier"]["document_id"]
        .as_str()
        .expect("the second dossier id");
    assert_eq!(
        first_id, second_id,
        "the content-addressed dossier id is stable across two merges"
    );
    assert_eq!(
        first["output"]["dossier"]["sha256"], second["output"]["dossier"]["sha256"],
        "the canonical bytes are identical across two merges"
    );
    assert_eq!(
        first["output"]["stats"]["artefacts"],
        json!(1),
        "the typed artefact is a dossier artefact"
    );
    assert_eq!(
        first["output"]["stats"]["open_questions"],
        json!(1),
        "the typed open question is a dossier open question"
    );

    // Both typed families are written as rows in the same transaction as the document.
    let mut verify = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope the row verification");
    let artefacts: i64 =
        sqlx::query_scalar("SELECT count(*) FROM blog_artefact WHERE tenant_id = $1")
            .bind(seeded.tenant_id)
            .fetch_one(&mut *verify)
            .await
            .expect("count the artefacts");
    let questions: i64 =
        sqlx::query_scalar("SELECT count(*) FROM blog_open_question WHERE tenant_id = $1")
            .bind(seeded.tenant_id)
            .fetch_one(&mut *verify)
            .await
            .expect("count the open questions");
    verify.rollback().await.expect("roll back the verification");
    assert_eq!(artefacts, 1, "the artefact row is written");
    assert_eq!(questions, 1, "the open-question row is written");
}

/// `@verify=BRO.7` — `blog.dossier_merge` refuses a research loop item id as a source id with
/// `source_id_invalid` and writes no dossier document.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn dossier_merge_refuses_research_item_id_as_source_id() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-bro-source-id", "alice", "Alice").await;
    let capture = document(
        &pg,
        &seeded,
        "captured source",
        "text/plain",
        &b64(b"Chapter 4. A bounded queue sets the pace of the whole line.\nThe pace of the whole system.\n"),
    )
    .await;
    let input = json!({
        "documents": [],
        "research": [{
            "source_id": "research-1",
            "kind": "secondary",
            "capture": {"document_id": capture},
            "claims": [{
                "text": "A bounded queue sets the pace of the whole system.",
                "locator": "ch. 4, pp. 61-74",
            }],
        }],
        "title": "BRO source id refusal",
    });
    let refused = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        blog_support::request("blog.dossier_merge", seeded.user_id, input),
    )
    .await
    .expect_err("a loop item id as source_id is refused");
    assert_eq!(
        refused.code, "source_id_invalid",
        "the refusal is typed: {} — {}",
        refused.code, refused.detail
    );
    assert!(
        refused.detail.contains("research-1") && refused.detail.contains("loop item id"),
        "the refusal names the loop item id: {}",
        refused.detail
    );
    let documents: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM document \
          WHERE tenant_id = $1 AND kind = 'export' AND meta->>'format' = 'blog-dossier'",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count the dossier documents");
    assert_eq!(documents, 0, "a refused merge writes no dossier document");
}

/// The research surface lists the seven active actions (the retired `research.book_query` is
/// deliberately absent); the executor predicate test below is the gate proof — an action outside
/// the researcher's surface is refused `action-not-found`, and the refusing gate is pinned.
///
/// The researcher's surface is the seven `tools` on its agent node. The first refusing gate is the
/// workflow agent executor's allowed-set check (`crates/actions/src/workflow/agent.rs`,
/// `Plan::CallTool`): a name absent from that array is answered with
/// `/problems/action-not-found` before any dispatch. The second gate is the registry, which has no
/// such action to resolve. Both produce the same code, so the test pins the surface membership and
/// the registry absence as well as the code.
#[test]
fn researcher_tool_gate_refuses() {
    assert_eq!(
        RESEARCH_TOOLS.len(),
        7,
        "the surface is the seven active B03 research actions"
    );
    assert!(
        !RESEARCH_TOOLS.contains(&"research.book_query"),
        "the retired book query is absent from the researcher surface"
    );
    assert!(
        !research_tool_permitted("research.book_query"),
        "a model naming the retired tool is refused before dispatch"
    );
    for name in RESEARCH_TOOLS {
        assert!(name.starts_with("research."), "{name} is a research action");
        assert!(research_tool_permitted(name), "{name} is on the surface");
        assert!(
            registry().get(name).is_some(),
            "{name} is a registered action, so the surface names resolve"
        );
    }

    // An action outside the surface: the executor refuses it before dispatch.
    let outside = "secrets.read";
    assert!(
        !research_tool_permitted(outside),
        "an unlisted tool is outside the surface"
    );
    let refusal = conveyor_actions::invoke::ActionError::not_found(outside);
    assert_eq!(
        refusal.code, "action-not-found",
        "the executor's refusal code is action-not-found"
    );
    assert_eq!(refusal.status, 404);

    // The registry is the second gate: a name outside research.* has nothing to resolve.
    assert!(registry().get("research.forged").is_none());
}

/// @verify=TOOLSCHEMA.1 — each researcher tool carries its registered action's closed input
/// schema: the one `schemars::schema_for!` projection of the shared `conveyor-domain` type both
/// crates use (#2013), not a permissive empty object.
/// @verify=TOOLSCHEMA.2 — each schema is a closed object: `additionalProperties` is false and
/// `properties` is non-empty, as the registered action's schema is.
/// @verify=TOOLSCHEMA.4 — the moved structs keep the actions' deserialization; the actions suites
/// in the checks shards prove the handlers still accept and refuse the same inputs.
#[test]
fn researcher_tool_schemas_are_the_registered_input_schemas() {
    let tools = researcher_tools();
    assert_eq!(
        tools.len(),
        RESEARCH_TOOLS.len(),
        "one tool entry per research action"
    );
    for (tool, name) in tools.iter().zip(RESEARCH_TOOLS) {
        assert_eq!(
            tool["function"]["name"].as_str(),
            Some(name),
            "the entry names its action"
        );
        let registered = registry()
            .get(name)
            .unwrap_or_else(|| panic!("{name} is a registered action"))
            .input_schema();
        let parameters = tool["function"]["parameters"]
            .as_object()
            .expect("the tool parameters are a JSON object");
        assert_eq!(
            Value::Object(parameters.clone()),
            registered,
            "{name}: the tool parameters are the registered action's input schema"
        );
        assert_eq!(
            parameters
                .get("additionalProperties")
                .and_then(Value::as_bool),
            Some(false),
            "{name}: the schema refuses unknown fields"
        );
        let properties = parameters
            .get("properties")
            .and_then(Value::as_object)
            .expect("the closed schema names its input members");
        assert!(
            !properties.is_empty(),
            "{name}: the schema names at least one input member"
        );
    }
}

/// @verify=R09.4 — `blog.dossier_merge` writes the dossier document and the typed evidence rows in
/// one transaction. A forced failure on either side leaves neither behind.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn dossier_merge_writes_document_and_rows_atomically() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-r094", "alice", "Alice").await;

    // A merged dossier whose artefact names a stable id the merge cannot resolve: the document is
    // written first, then `insert_merged_dossier_tx` refuses the artefact and the handler rolls the
    // whole transaction back — so the document must not survive either.
    let toml = r#"
[meta]
slug = "atomic-proof"
title = "Atomic proof"

[[source]]
id = "s1"

[[source.claim]]
text = "A bounded queue sets the pace."
chapters = "ch. 4"

[[artefact]]
claim = "c-does-not-exist"
kind = "migration"
ref = "migrations/0167_blog_evidence.sql"
date = "2026-12-09"
"#;
    let refusal = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        blog_support::request(
            "blog.dossier_merge",
            seeded.user_id,
            json!({ "documents": [{ "toml": toml }] }),
        ),
    )
    .await;
    assert!(
        refusal.is_err(),
        "an artefact naming an unknown stable id must fail the merge"
    );

    let mut verify = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope the verification transaction");
    let documents: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM document \
          WHERE tenant_id = $1 AND kind = 'export' AND meta->>'format' = 'blog-dossier'",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&mut *verify)
    .await
    .expect("count the dossier documents");
    let claims: i64 = sqlx::query_scalar("SELECT count(*) FROM blog_claim WHERE tenant_id = $1")
        .bind(seeded.tenant_id)
        .fetch_one(&mut *verify)
        .await
        .expect("count the claims");
    verify.rollback().await.expect("roll back the verification");
    assert_eq!(
        documents, 0,
        "a failed merge must leave no dossier document"
    );
    assert_eq!(claims, 0, "a failed merge must leave no claim rows");

    // The converse order: the rows are written first, then a forced failure rolls the same
    // transaction back, so neither the rows nor the document persist.
    let rows_id = "33333333-3333-5333-8333-333333333333";
    let document_id =
        Uuid::parse_str("44444444-4444-5444-8444-444444444444").expect("a valid document id");
    let digest = "a".repeat(64);
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope the rows-first transaction");
    blog_evidence::insert_merged_dossier_tx(
        &mut tx,
        seeded.tenant,
        DossierIdentity {
            id: rows_id,
            slug: "rows-first",
            document_id: Some(document_id),
        },
        &digest,
        &[NewClaim {
            stable_id: "c01".to_owned(),
            ordinal: 1,
            claim_text: "a claim".to_owned(),
            source_id: None,
            chapters: None,
            pages: None,
            quote: None,
            quote_page: None,
        }],
        &[],
        &[NewOpenQuestion {
            stable_id: "q01".to_owned(),
            question_text: "is it confirmed?".to_owned(),
        }],
    )
    .await
    .expect("write the rows first");
    create_document_tx(
        &mut tx,
        seeded.tenant,
        &NewDocument {
            id: document_id,
            project_id: None,
            card_id: None,
            parent_document_id: None,
            kind: "export".to_owned(),
            title: "rows first".to_owned(),
            status: "active".to_owned(),
            object_key: None,
            content_hash: Some(digest),
            body: Some("canonical dossier".to_owned()),
            external_ref: None,
            meta: json!({"content_type": "text/plain", "format": "blog-dossier"}),
            publishable: false,
            category: None,
            unit: None,
            created_by: None,
            updated_by: None,
        },
    )
    .await
    .expect("write the document");
    // The forced failure: roll back as the handler does when an action returns an error.
    tx.rollback()
        .await
        .expect("roll back the rows-first transaction");

    let mut verify = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope the second verification transaction");
    let rows: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM blog_claim WHERE tenant_id = $1 AND dossier_id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(rows_id)
    .fetch_one(&mut *verify)
    .await
    .expect("count the rows-first claims");
    let residual: i64 =
        sqlx::query_scalar("SELECT count(*) FROM document WHERE tenant_id = $1 AND id = $2")
            .bind(seeded.tenant_id)
            .bind(document_id)
            .fetch_one(&mut *verify)
            .await
            .expect("count the rows-first document");
    verify.rollback().await.expect("roll back the verification");
    assert_eq!(rows, 0, "rows written before the failure must not survive");
    assert_eq!(
        residual, 0,
        "the document written in the failed transaction must not survive"
    );
}

/// @verify=R07.5 — the claim cap is eight; nine is a typed split. The behavioural NEEDS-SPLIT path
/// (nine starts no run) is `crates/actions/tests/blog_start.rs::needs_split_without_run`.
#[test]
fn claim_cap_split() {
    assert_eq!(
        conveyor_actions::blog_start::CLAIM_BATCH_CAP,
        8,
        "the fixed shape carries at most eight claim batches"
    );
    let nine = 9usize;
    assert!(
        nine > conveyor_actions::blog_start::CLAIM_BATCH_CAP as usize,
        "nine is above the cap and must split"
    );
}

/// @verify=R07.4, @verify=TOOLSCHEMA.3 — the executor's own predicate refuses a name outside the
/// resolved surface, so the schema map's `unreachable!` is unreachable through the tool array.
///
/// The test above asserts the surface and the refusal code; this one takes the executor's
/// production predicate (`tool_permitted`, the exact function `drive` uses before dispatch) and
/// the researcher node's real `tools` array, so the gate proven is the gate that runs.
#[test]
fn executor_refuses_a_tool_outside_the_research_surface() {
    use conveyor_actions::workflow::agent::tool_permitted;

    let definition = conveyor_workflow::blog_research::definition();
    let researcher = definition.node("researcher").expect("the researcher node");
    let tools = researcher
        .input_template
        .as_ref()
        .expect("the researcher input")
        .get("tools")
        .and_then(serde_json::Value::as_array)
        .expect("the tools array");
    let allowed: Vec<String> = tools
        .iter()
        .map(|tool| {
            tool["function"]["name"]
                .as_str()
                .expect("a function name")
                .to_owned()
        })
        .collect();
    let expected: Vec<String> = conveyor_workflow::blog_research::RESEARCH_TOOLS
        .iter()
        .map(|name| (*name).to_owned())
        .collect();
    assert_eq!(
        allowed, expected,
        "the node's surface is the seven active B03 actions"
    );

    assert!(
        tool_permitted(&allowed, "research.web_capture"),
        "an action on the surface is dispatched"
    );
    assert!(
        !tool_permitted(&allowed, "cards.create"),
        "a tool the model invents is refused before dispatch"
    );
}

/// Invoke any read/creation action and return its body; a 2xx of either kind is success.
async fn invoke_body(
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
    assert!(
        (200..300).contains(&outcome.status),
        "{action} failed {}: {}",
        outcome.status,
        outcome.body
    );
    outcome.body
}

/// A merged dossier fixture whose evidence survives the row round-trip: two primary claims with
/// chapters and page spans, and an artefact that resolves to the first claim.
const DIFF_TOML: &str = r#"
[meta]
slug = "r095-differential"
title = "R09.5 differential"

[[source]]
id = "msp-5"

[[source.claim]]
text = "A bounded queue sets the pace of the whole line."
chapters = "ch. 4"
pages = "pp. 61-74"

[[source.claim]]
text = "Throughput is set by the slowest station."
chapters = "ch. 5"
pages = "pp. 90-92"

[[artefact]]
claim = "A bounded queue sets the pace of the whole line."
kind = "metric"
ref = "metrics/queue-depth.json"
date = "2026-12-09"
"#;

/// A vocabulary with no pinned entries: the pinned checker rows still run, but every label set is
/// empty, so the differential compares the dossier ledger rather than a taxonomy fixture.
fn empty_vocabulary() -> conveyor_blog::Vocabulary {
    use std::collections::{BTreeMap, BTreeSet};
    conveyor_blog::Vocabulary {
        content_ref: "test-pin".to_owned(),
        digests: BTreeMap::new(),
        taxonomy: conveyor_blog::Taxonomy {
            beats: Vec::new(),
            beat_labels: BTreeMap::new(),
            series: BTreeMap::new(),
            audience: BTreeSet::new(),
            evidence: BTreeSet::new(),
            stance: BTreeSet::new(),
            relevance: BTreeSet::new(),
            topics: BTreeSet::new(),
        },
        roles: BTreeSet::new(),
        rqs: BTreeMap::new(),
        sources: BTreeSet::new(),
        sources_metadata: BTreeMap::new(),
        i18n_basenames: BTreeSet::new(),
    }
}

/// A `blog.check` article whose `dossier_toml` is the ledger bytes to resolve.
fn check_input(slug: &str, dossier_toml: String) -> conveyor_blog::CheckInput {
    conveyor_blog::CheckInput {
        slug: slug.to_owned(),
        // The manifest names a valid `research:` path, the homepage condition for running the
        // dossier ledger.
        source: format!(
            "<!--build\nresearch: research/{slug}.toml\n-->\nThe line sets its own pace.\n"
        ),
        og_cards: Vec::new(),
        dossier_toml: Some(dossier_toml),
        dossier_present: true,
        sources_toml: None,
    }
}

/// A minimal article source with the given manifest lines (each newline-terminated).
fn article_source(manifest: &str) -> String {
    format!("<!--build\n{manifest}-->\n<p>The line sets its own pace.</p>\n")
}

/// Build a `blog.check` input for an explicit source, dossier bytes and presence flag.
fn check_input_for(
    slug: &str,
    source: &str,
    dossier_toml: Option<&str>,
    dossier_present: bool,
) -> conveyor_blog::CheckInput {
    conveyor_blog::CheckInput {
        slug: slug.to_owned(),
        source: source.to_owned(),
        og_cards: Vec::new(),
        dossier_toml: dossier_toml.map(str::to_owned),
        dossier_present,
        sources_toml: None,
    }
}

/// Invoke `blog.contract_check` for one article and return its `CorpusReport` body.
async fn run_contract_check(
    pg: &support::Pg,
    seeded: &support::Seeded,
    vocabulary: &conveyor_blog::Vocabulary,
    check: &conveyor_blog::CheckInput,
) -> Value {
    let body = invoke_body(
        pg,
        seeded,
        "blog.contract_check",
        json!({
            "vocabulary": serde_json::to_value(vocabulary).unwrap(),
            "articles": [{
                "slug": &check.slug,
                "source": &check.source,
                "dossier_toml": &check.dossier_toml,
                "dossier_present": check.dossier_present,
                "sources_toml": &check.sources_toml,
            }],
        }),
    )
    .await;
    body["output"].clone()
}

/// Valid TOML no tenant has merged: an action that wrongly canonicalises ignored dossier bytes
/// refuses with `dossier_not_merged` instead of letting the pure checker emit its own finding.
const UNMERGED_DOSSIER: &str = r#"
[meta]
slug = "gate-unmerged"
title = "Gate unmerged"

[[source]]
id = "msp-9"

[[source.claim]]
text = "A claim that was never merged into the ledger."
chapters = "ch. 1"
pages = "p. 1"
"#;

/// A merged dossier whose first source carries zero claims: the merge writes a claim row only for
/// the second source, so the claim-less source exists only in the hash-verified document.
const CLAIMLESS_SOURCE_TOML: &str = r#"
[meta]
slug = "claimless-source"
title = "Claimless source"

[[source]]
id = "msp-5"
kind = "secondary"
url = "https://example.test/claimless"

[[source]]
id = "msp-6"

[[source.claim]]
text = "A claim from the second source."
chapters = "ch. 1"
pages = "p. 1"
"#;

/// @verify=R09.5 — the same fixture merged once, then validated and sliced from the rows and from
/// the document, returns identical findings. The rows are the authority; the document is the
/// second read proving the ledger reconstructs it.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn rows_and_document_agree() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-r095", "alice", "Alice").await;

    let merged = invoke_ok(
        &pg,
        &seeded,
        "blog.dossier_merge",
        json!({ "documents": [{ "toml": DIFF_TOML }] }),
    )
    .await;
    let document_id = merged["output"]["dossier"]["document_id"]
        .as_str()
        .expect("the dossier document id")
        .to_owned();
    let toml = merged["output"]["dossier"]["toml"]
        .as_str()
        .expect("the dossier toml")
        .to_owned();
    let from_document = conveyor_blog::model::Dossier::parse_toml(&toml).expect("the merged toml");

    // Validate: the pure verdict on the document, and both row-backed reads (by id and inline).
    let expected = conveyor_blog::validate::validate(&conveyor_blog::validate::ValidateInput {
        dossier: &from_document,
        sources_registry: None,
        article: None,
    });
    let by_id = invoke_body(
        &pg,
        &seeded,
        "blog.dossier_validate",
        json!({ "dossier": { "document_id": document_id } }),
    )
    .await;
    let inline = invoke_body(
        &pg,
        &seeded,
        "blog.dossier_validate",
        json!({ "dossier": { "toml": toml } }),
    )
    .await;
    assert_eq!(
        by_id["output"]["ok"],
        json!(expected.ok),
        "the rows path ok verdict equals the document's"
    );
    assert_eq!(
        by_id["output"]["errors"],
        serde_json::to_value(&expected.errors).unwrap(),
        "the rows path findings equal the document's"
    );
    assert_eq!(
        by_id["output"]["warnings"],
        serde_json::to_value(&expected.warnings).unwrap()
    );
    assert_eq!(
        by_id["output"]["coverage"],
        serde_json::to_value(&expected.coverage).unwrap()
    );
    assert_eq!(
        by_id["output"], inline["output"],
        "the document_id and inline-toml reads agree"
    );

    // Slice: requesting one of the two claims proves the row-derived slice equals the document's.
    let claim_ids = conveyor_blog::slice::claim_ids(&from_document);
    assert_eq!(claim_ids.len(), 2, "the fixture carries two claims");
    let wanted = vec![claim_ids[0].clone()];
    let expected_slice =
        conveyor_blog::slice::slice(&from_document, &wanted, None).expect("a partial slice");
    let sliced = invoke_body(
        &pg,
        &seeded,
        "blog.dossier_slice",
        json!({ "dossier": { "document_id": document_id }, "claim_ids": wanted }),
    )
    .await;
    assert_eq!(sliced["output"]["claim_ids"], json!(claim_ids[..1]));
    let produced = conveyor_blog::model::Dossier::parse_toml(
        sliced["output"]["dossier"]["toml"]
            .as_str()
            .expect("the slice toml"),
    )
    .expect("the produced slice toml");
    assert_eq!(
        produced, expected_slice.dossier,
        "the row-derived slice equals the document's slice"
    );

    // blog.check row 15: the ledger findings from the rows equal the document's.
    let vocabulary = empty_vocabulary();
    let article = check_input("r095-differential", toml.clone());
    let expected_check = conveyor_blog::check(&article, &vocabulary);
    assert!(
        expected_check.findings.iter().any(|finding| {
            finding.rule == "sources.unknown" && finding.message.contains("msp-5")
        }),
        "the ledger really ran over the merged dossier: {:?}",
        expected_check.findings
    );
    let checked = invoke_body(
        &pg,
        &seeded,
        "blog.check",
        json!({
            "vocabulary": serde_json::to_value(&vocabulary).unwrap(),
            "article": serde_json::to_value(&article).unwrap(),
        }),
    )
    .await;
    assert_eq!(
        checked["output"]["findings"],
        serde_json::to_value(&expected_check.findings).unwrap(),
        "row 15's findings from the rows equal the document's"
    );
    assert_eq!(checked["output"]["ok"], json!(expected_check.ok));

    // blog.claim_map: the row-derived join equals the document's.
    let body =
        "A bounded queue sets the pace of the whole line. A sentence the dossier never evidences.";
    let expected_map = conveyor_blog::claim_map(&conveyor_blog::ClaimMapInput {
        slug: "r095-differential".to_owned(),
        body: body.to_owned(),
        dossier_toml: toml.clone(),
        sections: None,
    })
    .expect("the merged dossier parses");
    let mapped = invoke_body(
        &pg,
        &seeded,
        "blog.claim_map",
        json!({
            "slug": "r095-differential",
            "body": body,
            "dossier_toml": toml,
        }),
    )
    .await;
    assert_eq!(
        mapped["output"],
        serde_json::to_value(&expected_map).unwrap(),
        "the claim map's rows read equals the document's"
    );
}

/// The reader switch has no TOML fallback: a dossier the ledger has no rows for is a typed
/// `dossier_not_merged` refusal from both `blog.check` and `blog.claim_map`, never a document read.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn unmerged_dossier_is_refused() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-unmerged", "alice", "Alice").await;

    let unmerged = r#"
[meta]
slug = "never-merged"
title = "Never merged"

[[source]]
id = "msp-9"

[[source.claim]]
text = "A claim that was never merged into the ledger."
chapters = "ch. 1"
pages = "p. 1"
"#;

    let claim_map_error = match invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        blog_support::request(
            "blog.claim_map",
            seeded.user_id,
            json!({
                "slug": "never-merged",
                "body": "A sentence.",
                "dossier_toml": unmerged,
            }),
        ),
    )
    .await
    {
        Ok(outcome) => panic!(
            "expected dossier_not_merged, got {} {}",
            outcome.status, outcome.body
        ),
        Err(error) => error,
    };
    assert_eq!(
        claim_map_error.code, "dossier_not_merged",
        "{}",
        claim_map_error.detail
    );

    let article = check_input("never-merged", unmerged.to_owned());
    let check_error = match invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        blog_support::request(
            "blog.check",
            seeded.user_id,
            json!({
                "vocabulary": serde_json::to_value(empty_vocabulary()).unwrap(),
                "article": serde_json::to_value(&article).unwrap(),
            }),
        ),
    )
    .await
    {
        Ok(outcome) => panic!(
            "expected dossier_not_merged, got {} {}",
            outcome.status, outcome.body
        ),
        Err(error) => error,
    };
    assert_eq!(
        check_error.code, "dossier_not_merged",
        "{}",
        check_error.detail
    );
}

/// @verify=R09.6 — `blog.claims_query` returns one source's claims across two merged dossiers, and
/// the artefact-kind filter narrows to the dossier that evidences that kind.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn claims_query_by_source_across_dossiers() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-r096", "alice", "Alice").await;

    let dossier_a = r#"
[meta]
slug = "r096-a"
title = "A"

[[source]]
id = "msp-5"

[[source.claim]]
text = "Alpha claim about the queue."
chapters = "ch. 1"
pages = "pp. 1-2"

[[artefact]]
claim = "Alpha claim about the queue."
kind = "metric"
ref = "metrics/alpha.json"
date = "2026-12-09"
"#;
    let dossier_b = r#"
[meta]
slug = "r096-b"
title = "B"

[[source]]
id = "msp-5"

[[source.claim]]
text = "Beta claim about the queue."
chapters = "ch. 2"
pages = "pp. 3-4"
"#;
    for toml in [dossier_a, dossier_b] {
        invoke_ok(
            &pg,
            &seeded,
            "blog.dossier_merge",
            json!({ "documents": [{ "toml": toml }] }),
        )
        .await;
    }

    // By source, across both dossiers.
    let by_source = invoke_body(
        &pg,
        &seeded,
        "blog.claims_query",
        json!({ "source_id": "msp-5", "include_artefacts": true }),
    )
    .await;
    assert_eq!(
        by_source["output"]["count"],
        json!(2),
        "two claims, one per dossier"
    );
    let claims = by_source["output"]["claims"]
        .as_array()
        .expect("the claim rows");
    let slugs: Vec<&str> = claims
        .iter()
        .map(|claim| claim["claim"]["dossier_slug"].as_str().expect("a slug"))
        .collect();
    assert!(slugs.contains(&"r096-a") && slugs.contains(&"r096-b"));
    let dossier_ids: std::collections::HashSet<&str> = claims
        .iter()
        .map(|claim| claim["claim"]["dossier_id"].as_str().expect("a dossier id"))
        .collect();
    assert_eq!(dossier_ids.len(), 2, "the claims come from two dossiers");
    let with_artefact = claims
        .iter()
        .find(|claim| claim["claim"]["dossier_slug"] == json!("r096-a"))
        .expect("the dossier-a claim");
    assert_eq!(
        with_artefact["artefacts"].as_array().map(Vec::len),
        Some(1),
        "the included artefact is joined"
    );

    // By artefact kind: only dossier A carries a `metric`.
    let by_kind = invoke_body(
        &pg,
        &seeded,
        "blog.claims_query",
        json!({ "source_id": "msp-5", "kind": "metric" }),
    )
    .await;
    assert_eq!(
        by_kind["output"]["count"],
        json!(1),
        "only dossier A evidences a metric"
    );
    assert_eq!(
        by_kind["output"]["claims"][0]["claim"]["dossier_slug"],
        json!("r096-a")
    );
}

/// The dossier bytes a certified pass records; the row's id and sha256 derive from them.
const CERTIFIED_TOML: &str = r#"
[meta]
slug = "r097-certified"
title = "R09.7 certified review"
"#;

/// Certify a pass. `dossier` is the bytes on the input; with `None` the action falls back to the
/// review run's `inputs.dossier_toml`, which a rowless test run does not carry.
async fn certify(
    pg: &support::Pg,
    seeded: &support::Seeded,
    writer: &str,
    verifier: &str,
    dossier: Option<&str>,
) -> Result<Value, conveyor_actions::ActionError> {
    let mut input = json!({
        "writer_run": writer,
        "verifier_run": verifier,
        "verdict": {
            "row": "transfer",
            "verdict": "pass",
            "quote": "the transfer section states what does not transfer",
            "reason": "the boundary is named"
        },
        "convergence": {"ok": true, "failing": [], "resolved": 1}
    });
    if let Some(dossier) = dossier {
        input["dossier_toml"] = json!(dossier);
    }
    invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        blog_support::request("blog.review_certify", seeded.user_id, input),
    )
    .await
    .map(|outcome| outcome.body)
}

/// @verify=R09.7 — a certified pass writes exactly one `blog_review` row; a repeated identical
/// certify writes none; a pass with no dossier is the typed `dossier_required` refusal.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn certify_records_one_row_and_requires_a_dossier() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-r097", "alice", "Alice").await;
    let writer = Uuid::now_v7().to_string();
    let verifier = Uuid::now_v7().to_string();

    let count = |pg: &support::Pg| {
        let pool = pg.super_pool.clone();
        let tenant = seeded.tenant_id;
        async move {
            sqlx::query_scalar::<_, i64>("SELECT count(*) FROM blog_review WHERE tenant_id = $1")
                .bind(tenant)
                .fetch_one(&pool)
                .await
                .expect("count the review rows")
        }
    };

    let first = certify(&pg, &seeded, &writer, &verifier, Some(CERTIFIED_TOML))
        .await
        .expect("the certified pass is recorded");
    assert_eq!(
        first["output"]["accepted"],
        json!(true),
        "the pass certifies"
    );
    assert_eq!(
        count(&pg).await,
        1,
        "a certified pass writes exactly one row"
    );

    // The row carries the content-addressed dossier identity and the exact bytes' sha.
    let (article, version, dossier_sha, reviewer, verdict): (
        String,
        String,
        String,
        String,
        String,
    ) = sqlx::query_as(
        "SELECT article_slug, checklist_version, dossier_sha256, reviewer, verdict \
           FROM blog_review WHERE tenant_id = $1",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the review row");
    assert_eq!(article, "r097-certified");
    assert_eq!(
        version,
        conveyor_workflow::blog_review::CHECKLIST_VERSION,
        "the checklist version is the code constant by default"
    );
    assert_eq!(
        dossier_sha,
        conveyor_blog::sha256_hex(CERTIFIED_TOML.as_bytes()),
        "the row records the exact dossier bytes reviewed"
    );
    assert_eq!(reviewer, verifier, "the fresh review run is the reviewer");
    assert_eq!(verdict, "pass");

    let again = certify(&pg, &seeded, &writer, &verifier, Some(CERTIFIED_TOML))
        .await
        .expect("a repeated identical certify is a no-op");
    assert_eq!(again["output"]["accepted"], json!(true));
    assert_eq!(count(&pg).await, 1, "a repeat certify writes no row");

    let refused = certify(
        &pg,
        &seeded,
        &Uuid::now_v7().to_string(),
        &Uuid::now_v7().to_string(),
        None,
    )
    .await
    .expect_err("a pass with no dossier is refused, never certified");
    assert_eq!(
        refused.code, "dossier_required",
        "the refusal is typed: {} — {}",
        refused.code, refused.detail
    );
    assert_eq!(count(&pg).await, 1, "the refusal writes no row");
}

/// The dossier R09.8 publishes: one source claim and an artefact that resolves to it by text.
const R098_DOSSIER: &str = r#"
[meta]
slug = "r098-evidence"
title = "R09.8 article evidence"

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

/// The rendered article: the `evidence` beat resolves the claim, the `mechanism` beat does not.
const R098_ARTICLE: &str = r#"<!doctype html><main>
<section class="block" id="evidence"><p>A bounded queue sets the pace of the line.</p></section>
<section class="block" id="mechanism"><p>Unrelated prose that cites nothing at all.</p></section>
</main>"#;

/// Merge the R09.8 dossier and return its canonical TOML, the article HTML, and the article slug
/// the review certifies (the merged dossier's own `meta.slug`).
async fn seed_merged_dossier(
    pg: &support::Pg,
    seeded: &support::Seeded,
) -> (String, String, String) {
    let merged = invoke_ok(
        pg,
        seeded,
        "blog.dossier_merge",
        json!({"documents": [{"toml": R098_DOSSIER}]}),
    )
    .await;
    let toml = merged["output"]["dossier"]["toml"]
        .as_str()
        .expect("the merged dossier TOML")
        .to_owned();
    let slug = conveyor_blog::model::Dossier::parse_toml(&toml)
        .expect("the merged dossier parses")
        .meta
        .slug;
    (toml, R098_ARTICLE.to_owned(), slug)
}

async fn evidence_count(pg: &support::Pg, tenant: Uuid) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM blog_article_evidence WHERE tenant_id = $1")
        .bind(tenant)
        .fetch_one(&pg.super_pool)
        .await
        .expect("count the article evidence rows")
}

/// @verify=R09.8 — the publish preparation requires a passing review (the typed
/// `review_not_passed` refusal writes nothing); with one, it writes the resolved beat→claim rows
/// once and a re-run is idempotent.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn article_evidence_requires_a_passing_review_and_is_idempotent() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-r098", "alice", "Alice").await;
    let (toml, article, slug) = seed_merged_dossier(&pg, &seeded).await;

    // No passing review yet: the preparation refuses and writes nothing.
    let mut tx = conveyor_store::begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scoped tx");
    let refused = conveyor_actions::blog::publish::write_article_evidence(
        &mut tx,
        seeded.tenant,
        &slug,
        &article,
        &toml,
    )
    .await
    .expect_err("no passing review is a refusal");
    assert_eq!(
        refused.code, "review_not_passed",
        "the refusal is typed: {} — {}",
        refused.code, refused.detail
    );
    tx.rollback().await.expect("rollback");
    assert_eq!(
        evidence_count(&pg, seeded.tenant_id).await,
        0,
        "the refusal writes no evidence row"
    );

    // Certify a pass over exactly these dossier bytes.
    certify(
        &pg,
        &seeded,
        &Uuid::now_v7().to_string(),
        &Uuid::now_v7().to_string(),
        Some(&toml),
    )
    .await
    .expect("the certified pass is recorded");

    // The first run writes the resolved beat→claim rows.
    let mut tx = conveyor_store::begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scoped tx");
    let first = conveyor_actions::blog::publish::write_article_evidence(
        &mut tx,
        seeded.tenant,
        &slug,
        &article,
        &toml,
    )
    .await
    .expect("the passing review lets the preparation write");
    tx.commit().await.expect("commit");
    assert_eq!(
        first, 1,
        "one resolved beat→claim row (the unrelated beat adds none)"
    );
    assert_eq!(
        evidence_count(&pg, seeded.tenant_id).await,
        1,
        "the resolved sentence writes exactly one row"
    );

    // The row names the beat and the claim the sentence resolves.
    let (beat, stable): (String, String) = sqlx::query_as(
        "SELECT e.beat, c.stable_id FROM blog_article_evidence e \
           JOIN blog_claim c ON c.id = e.claim_id \
          WHERE e.tenant_id = $1",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the evidence row");
    assert_eq!(beat, "evidence", "the row carries the rendered beat");
    assert!(
        !stable.is_empty(),
        "the row joins a merged claim's stable id"
    );

    // A re-run of the same preparation is idempotent.
    let mut tx = conveyor_store::begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scoped tx");
    let again = conveyor_actions::blog::publish::write_article_evidence(
        &mut tx,
        seeded.tenant,
        &slug,
        &article,
        &toml,
    )
    .await
    .expect("a re-run is idempotent");
    tx.commit().await.expect("commit");
    assert_eq!(again, 0, "the re-run inserts nothing");
    assert_eq!(
        evidence_count(&pg, seeded.tenant_id).await,
        1,
        "no duplicate evidence row"
    );
}

/// Store a capture document directly (external_ref and/or meta.url) for the dossier merge test.
async fn store_capture_document(
    pg: &support::Pg,
    seeded: &support::Seeded,
    body: &str,
    external_ref: Option<&str>,
    meta_url: Option<&str>,
) -> Uuid {
    let id = Uuid::now_v7();
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope the capture insert");
    let mut meta = json!({
        "content_type": "text/markdown",
        "fetched_at": "2026-12-17T08:58:40Z",
        "text_sha256": conveyor_blog::sha256_hex(body.as_bytes()),
    });
    if let Some(url) = meta_url {
        meta["url"] = json!(url);
    }
    create_document_tx(
        &mut tx,
        seeded.tenant,
        &NewDocument {
            id,
            project_id: None,
            card_id: None,
            parent_document_id: None,
            kind: "document".to_owned(),
            title: "Captured page".to_owned(),
            status: "active".to_owned(),
            object_key: None,
            content_hash: Some(conveyor_blog::sha256_hex(body.as_bytes())),
            body: Some(body.to_owned()),
            external_ref: external_ref.map(str::to_owned),
            meta,
            publishable: false,
            category: Some("evidence".to_owned()),
            unit: None,
            created_by: Some(seeded.user_id),
            updated_by: Some(seeded.user_id),
        },
    )
    .await
    .expect("create the capture document");
    tx.commit().await.expect("commit the capture document");
    id
}

/// @verify=VCP.6 — `blog.dossier_merge` derives `Source.url` from the capture document's
/// `external_ref` or `meta.url` when the research reference names only the document id.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn dossier_merge_derives_url_from_capture_document() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-vcp6", "alice", "Alice").await;
    let body_a = "# Page A\n\nA bounded queue sets the pace. A captured page.";
    let body_b = "# Page B\n\nThroughput is set by the constraint. Another captured page.";
    let url_a = "https://example.test/external-ref";
    let url_b = "https://example.test/meta-url";
    let doc_a = store_capture_document(&pg, &seeded, body_a, Some(url_a), None).await;
    let doc_b = store_capture_document(&pg, &seeded, body_b, None, Some(url_b)).await;

    let input = json!({
        "research": [
            {
                "source_id": "msp-5",
                "kind": "secondary",
                "capture": {"document_id": doc_a.to_string()},
                "claims": [{"text": "A bounded queue sets the pace.", "locator": "ch. 4"}],
            },
            {
                "source_id": "goldratt-goal",
                "kind": "secondary",
                "capture": {"document_id": doc_b.to_string()},
                "claims": [{"text": "Throughput is set by the constraint.", "locator": "ch. 2"}],
            }
        ],
        "meta": {"slug": "url-derivation", "title": "Url derivation"}
    });
    let first = invoke_ok(&pg, &seeded, "blog.dossier_merge", input.clone()).await;
    let toml = first["output"]["dossier"]["toml"]
        .as_str()
        .expect("the merged dossier toml");
    let dossier = conveyor_blog::model::Dossier::parse_toml(toml).expect("dossier parses");
    let source_a = dossier
        .source
        .iter()
        .find(|source| source.id == "msp-5")
        .expect("source msp-5");
    assert_eq!(source_a.url.as_deref(), Some(url_a), "{toml}");
    assert_eq!(
        source_a.document_id.as_deref(),
        Some(doc_a.to_string().as_str()),
        "{toml}"
    );
    let source_b = dossier
        .source
        .iter()
        .find(|source| source.id == "goldratt-goal")
        .expect("source goldratt-goal");
    assert_eq!(source_b.url.as_deref(), Some(url_b), "{toml}");

    // The same input is idempotent (content-addressed dossier id).
    let second = invoke_ok(&pg, &seeded, "blog.dossier_merge", input).await;
    assert_eq!(
        first["output"]["dossier"]["document_id"],
        second["output"]["dossier"]["document_id"]
    );
}

/// The evidence rows do not store a claim's captured `url`; the rows reader restores it from the
/// hash-verified canonical document alongside `kind` and `sections`, so a row-backed slice (and
/// any ledger read) sees the same secondary claim the document carries.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn rows_restore_claim_url_kind_and_sections() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-claim-url", "alice", "Alice").await;
    let toml = r#"
[meta]
slug = "claim-url-rows"
title = "Claim url rows"

[[source]]
id = "msp-5"
kind = "secondary"
url = "https://example.test/captured"

[[source.claim]]
text = "A claim read second-hand."
kind = "secondary"
sections = "§ 4"
url = "https://example.test/captured"

[[source.claim]]
text = "A second claim to keep the slice partial."
chapters = "ch. 4"
pages = "pp. 61–74"
"#;
    let merged = invoke_ok(
        &pg,
        &seeded,
        "blog.dossier_merge",
        json!({ "documents": [{ "toml": toml }] }),
    )
    .await;
    let document_id = merged["output"]["dossier"]["document_id"]
        .as_str()
        .expect("the merged dossier id")
        .to_owned();
    let merged_toml = merged["output"]["dossier"]["toml"]
        .as_str()
        .expect("the merged dossier toml");
    let dossier =
        conveyor_blog::model::Dossier::parse_toml(merged_toml).expect("the merged dossier parses");
    let ids = conveyor_blog::slice::claim_ids(&dossier);
    assert_eq!(ids.len(), 2, "the fixture carries two claims");

    let sliced = invoke_ok(
        &pg,
        &seeded,
        "blog.dossier_slice",
        json!({
            "dossier": { "document_id": document_id },
            "claim_ids": [ids[0]],
        }),
    )
    .await;
    let slice_toml = sliced["output"]["dossier"]["toml"]
        .as_str()
        .expect("the sliced dossier toml");
    let parsed =
        conveyor_blog::model::Dossier::parse_toml(slice_toml).expect("the sliced dossier parses");
    let (_, claim) = parsed.claims().next().expect("the sliced claim");
    assert_eq!(claim.kind.as_deref(), Some("secondary"));
    assert_eq!(claim.sections.as_deref(), Some("§ 4"));
    assert_eq!(
        claim.url.as_deref(),
        Some("https://example.test/captured"),
        "the row-backed read restores the claim url from the canonical document"
    );
    assert!(
        slice_toml.contains("url = \"https://example.test/captured\""),
        "the restored url is rendered in the slice: {slice_toml}"
    );
}

/// The live actions canonicalise supplied dossier bytes through the merged rows only when the
/// pure checker will actually read them. Bytes supplied while the pure checker ignores them
/// (absent dossier, no or invalid `research:` path, or a generated/fixture early return) pass
/// through untouched and produce the pure checker's own finding, never a 422 canonicalisation
/// refusal.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn dossier_canonicalisation_is_gated_by_the_pure_checker() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-dossier-gate", "alice", "Alice").await;
    let vocabulary = empty_vocabulary();

    struct Case<'a> {
        name: &'a str,
        slug: &'a str,
        manifest: &'a str,
        present: bool,
        expected: &'a str,
    }
    let cases = [
        Case {
            name: "bytes with dossier_present=false",
            slug: "gate-missing",
            manifest: "research: research/gate-missing.toml\n",
            present: false,
            expected: "research.missing",
        },
        Case {
            name: "bytes with no research: path",
            slug: "gate-required",
            manifest: "sources: msp-5\n",
            present: true,
            expected: "research.required",
        },
        Case {
            name: "bytes with an invalid research: path",
            slug: "gate-path",
            manifest: "research: docs/blog/research/gate-path.toml\n",
            present: true,
            expected: "research.path",
        },
    ];

    for case in cases {
        let source = article_source(case.manifest);
        let check = check_input_for(case.slug, &source, Some(UNMERGED_DOSSIER), case.present);
        let expected = conveyor_blog::check(&check, &vocabulary);
        assert!(
            expected.findings.iter().any(|f| f.rule == case.expected),
            "{}: pure checker emits {}: {:?}",
            case.name,
            case.expected,
            expected.findings
        );

        let checked = invoke_body(
            &pg,
            &seeded,
            "blog.check",
            json!({
                "vocabulary": serde_json::to_value(&vocabulary).unwrap(),
                "article": serde_json::to_value(&check).unwrap(),
            }),
        )
        .await;
        assert_eq!(
            checked["output"]["findings"],
            serde_json::to_value(&expected.findings).unwrap(),
            "{}: blog.check passes the ignored bytes through to the pure checker",
            case.name
        );
        assert!(
            checked["output"]["findings"]
                .as_array()
                .expect("findings")
                .iter()
                .any(|finding| finding["rule"] == case.expected),
            "{}: blog.check emits {}: {}",
            case.name,
            case.expected,
            checked["output"]
        );

        let contract = run_contract_check(&pg, &seeded, &vocabulary, &check).await;
        let expected_contract = conveyor_blog::check_corpus(
            &[conveyor_blog::ArticleInput {
                slug: case.slug,
                source: &source,
                og_card_png: None,
                dossier_toml: Some(UNMERGED_DOSSIER),
                dossier_present: case.present,
                sources_toml: None,
            }],
            &vocabulary,
        );
        assert_eq!(
            contract["articles"][0]["findings"],
            serde_json::to_value(&expected_contract.articles[0].findings).unwrap(),
            "{}: blog.contract_check passes the ignored bytes through to the pure checker",
            case.name
        );
        assert!(
            contract["articles"][0]["findings"]
                .as_array()
                .expect("findings")
                .iter()
                .any(|finding| finding["rule"] == case.expected),
            "{}: blog.contract_check emits {}: {}",
            case.name,
            case.expected,
            contract
        );
    }

    // A generated page returns early before any dossier rule in both checkers.
    let generated_source =
        article_source("generated: true\nresearch: research/gate-generated.toml\n");
    let generated = check_input_for(
        "gate-generated",
        &generated_source,
        Some(UNMERGED_DOSSIER),
        true,
    );
    let checked = invoke_body(
        &pg,
        &seeded,
        "blog.check",
        json!({
            "vocabulary": serde_json::to_value(&vocabulary).unwrap(),
            "article": serde_json::to_value(&generated).unwrap(),
        }),
    )
    .await;
    assert_eq!(
        checked["output"]["findings"],
        json!([]),
        "a generated page ignores supplied dossier bytes: {}",
        checked["output"]
    );
    assert_eq!(checked["output"]["ok"], json!(true));
    assert_eq!(checked["output"]["evidence"]["generated"], json!(true));
    let contract = run_contract_check(&pg, &seeded, &vocabulary, &generated).await;
    assert_eq!(
        contract["articles"][0]["findings"],
        json!([]),
        "blog.contract_check ignores supplied dossier bytes for a generated page: {contract}"
    );
    assert_eq!(
        contract["articles"][0]["evidence"]["generated_page"],
        json!(true)
    );

    // A `fixture-` slug in `blog/` returns early with only the fixture finding.
    let fixture_source = article_source("research: research/fixture-gate.toml\n");
    let fixture = check_input_for(
        "fixture-gate",
        &fixture_source,
        Some(UNMERGED_DOSSIER),
        true,
    );
    let checked = invoke_body(
        &pg,
        &seeded,
        "blog.check",
        json!({
            "vocabulary": serde_json::to_value(&vocabulary).unwrap(),
            "article": serde_json::to_value(&fixture).unwrap(),
        }),
    )
    .await;
    let rules: Vec<&str> = checked["output"]["findings"]
        .as_array()
        .expect("findings")
        .iter()
        .map(|finding| finding["rule"].as_str().expect("rule"))
        .collect();
    assert_eq!(
        rules,
        vec!["fixture.in_published_dir"],
        "a fixture slug ignores supplied dossier bytes"
    );
    let contract = run_contract_check(&pg, &seeded, &vocabulary, &fixture).await;
    let rules: Vec<&str> = contract["articles"][0]["findings"]
        .as_array()
        .expect("findings")
        .iter()
        .map(|finding| finding["rule"].as_str().expect("rule"))
        .collect();
    assert_eq!(
        rules,
        vec!["fixture.in_published_dir"],
        "blog.contract_check ignores supplied dossier bytes for a fixture slug"
    );
}

/// Finding 2: a merged source with zero claims has no claim rows, but the hash-verified document
/// still carries it. Both live checkers keep it — in document source order, with its presentation
/// fields — so the ledger emits the homepage `source '...' has no claim` finding (and the
/// registry findings) exactly as the document-level pure checker does.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn claimless_research_source_survives_row_restore_and_reaches_the_ledger() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-claimless", "alice", "Alice").await;

    let merged = invoke_ok(
        &pg,
        &seeded,
        "blog.dossier_merge",
        json!({ "documents": [{ "toml": CLAIMLESS_SOURCE_TOML }] }),
    )
    .await;
    let merged_toml = merged["output"]["dossier"]["toml"]
        .as_str()
        .expect("the merged dossier toml")
        .to_owned();
    let parsed =
        conveyor_blog::model::Dossier::parse_toml(&merged_toml).expect("the merged dossier parses");
    let source_ids: Vec<&str> = parsed
        .source
        .iter()
        .map(|source| source.id.as_str())
        .collect();
    assert_eq!(
        source_ids,
        vec!["msp-5", "msp-6"],
        "the merged document keeps the claim-less source in document order"
    );

    let vocabulary = empty_vocabulary();
    let source =
        article_source("research: research/claimless-source.toml\nsources: msp-5, msp-6\n");
    let check = check_input_for(
        "claimless-source",
        &source,
        Some(merged_toml.as_str()),
        true,
    );
    let expected_check = conveyor_blog::check(&check, &vocabulary);
    let no_claim = "docs/blog/research/claimless-source.toml: source 'msp-5' has no claim";
    assert!(
        expected_check
            .findings
            .iter()
            .any(|finding| finding.rule == "research.dossier" && finding.message == no_claim),
        "the document-level pure checker emits the no-claim finding: {:?}",
        expected_check.findings
    );
    assert!(
        expected_check.findings.iter().any(|finding| {
            finding.rule == "sources.unknown" && finding.message.contains("'msp-5'")
        }),
        "the document-level pure checker emits the registration finding: {:?}",
        expected_check.findings
    );

    // Valid path + present + bytes still canonicalises through the rows and runs the ledger.
    let checked = invoke_body(
        &pg,
        &seeded,
        "blog.check",
        json!({
            "vocabulary": serde_json::to_value(&vocabulary).unwrap(),
            "article": serde_json::to_value(&check).unwrap(),
        }),
    )
    .await;
    let check_findings = checked["output"]["findings"]
        .as_array()
        .expect("blog.check findings");
    assert!(
        check_findings.iter().any(|finding| {
            finding["rule"] == "research.dossier" && finding["message"] == no_claim
        }),
        "blog.check emits the no-claim finding: {check_findings:?}"
    );
    assert_eq!(
        checked["output"]["findings"],
        serde_json::to_value(&expected_check.findings).unwrap(),
        "blog.check's row-derived findings equal the document's"
    );
    assert_eq!(checked["output"]["ok"], json!(expected_check.ok));

    let contract = run_contract_check(&pg, &seeded, &vocabulary, &check).await;
    let expected_contract = conveyor_blog::check_corpus(
        &[conveyor_blog::ArticleInput {
            slug: "claimless-source",
            source: &source,
            og_card_png: None,
            dossier_toml: Some(merged_toml.as_str()),
            dossier_present: true,
            sources_toml: None,
        }],
        &vocabulary,
    );
    let contract_findings = contract["articles"][0]["findings"]
        .as_array()
        .expect("contract findings");
    assert!(
        contract_findings.iter().any(|finding| {
            finding["rule"] == "research.dossier" && finding["message"] == no_claim
        }),
        "blog.contract_check emits the no-claim finding: {contract_findings:?}"
    );
    assert_eq!(
        contract["articles"][0]["findings"],
        serde_json::to_value(&expected_contract.articles[0].findings).unwrap(),
        "blog.contract_check's row-derived findings equal the document's"
    );
}
