//! Blog pipeline defect fixes: published RQ status movement and `blog.start` brief validation.
//!
//! @verify=BLOGREG.1 — [`register_edit_persists_stance_status`]
//! @verify=BLOGREG.2 — [`register_edit_status_for_each_stance`]
//! @verify=BLOGRQ.1 — [`register_edit_hypothesis_leaves_status_unchanged`]
//! @verify=BLOGRQ.2 — [`register_edit_evidence_level_moves_status_by_stance`]
//! @verify=BLOGSTART.1 — [`start_refuses_missing_brief`]
//! @verify=BLOGSTART.2 — [`start_refuses_malformed_brief`]
//! @verify=BLOGSTART.3 — [`started_brief_feeds_contract_build`]

mod support;

#[path = "support/blog_claim.rs"]
mod blog_claim;

use conveyor_actions::blog::publish::{RegisterEditIn, apply_register_edit};
use conveyor_actions::{ActionError, InvokeOutcome, InvokeRequest, invoke_with_build, registry};
use conveyor_auth::Role;
use conveyor_store as store;
use serde_json::{Value, json};
use uuid::Uuid;

const ROW: &str = "B-042";
const START_SLUG: &str = "rework-predicts-lead-time";
const PINNED_SHA: &str = "0123456789abcdef0123456789abcdef01234567";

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

const MIN_TAXONOMY: &str = r#"{
  "beats": {
    "order": ["claim", "classical", "transfer", "mechanism", "evidence", "frontier", "action"],
    "labels": {
      "claim": "The claim",
      "classical": "What the classical account says",
      "transfer": "What transfers, and what does not",
      "mechanism": "What conveyor actually does",
      "evidence": "The evidence",
      "frontier": "What is still unproven",
      "action": "What you can do next"
    }
  },
  "series": {"research": {"words": [1000, 1800]}},
  "audience": {"leader": {}, "consultant": {}, "technical": {}},
  "evidence": {"hypothesis": {}, "demonstrated": {}, "measured": {}},
  "stance": {"supports": {}, "complicates": {}, "refutes": {}, "context": {}},
  "relevance": {"primary": {}, "secondary": {}, "context": {}},
  "topics": {"throughput": {}}
}"#;

const REGISTER: &str = "# Research questions\n\n\
    RQ-1 — Determinism pays\n\n\
    status: open\n\
    articles: —\n\n\
    RQ-2 — The frameworks transfer\n\n\
    status: open\n\
    articles: `existing-a` (context),\n\
    `existing-b` (context)\n\n\
    RQ-3 — Throughput rises with WIP limits and gates\n\n\
    status: open\n\
    articles: —\n";

fn edit(slug: &str) -> RegisterEditIn {
    RegisterEditIn {
        rq: Some("RQ-1".to_owned()),
        rqs: Vec::new(),
        article_slug: slug.to_owned(),
        stance: None,
    }
}

/// @verify=BLOGREG.1 — a supports stance persists `status: supported` with the article listing
/// while preserving the other RQ blocks, including a multi-line articles list, byte for byte.
#[test]
fn register_edit_persists_stance_status() {
    let bytes = apply_register_edit(
        REGISTER.as_bytes(),
        &edit("lineage"),
        "supports",
        "measured",
    )
    .expect("the register edit applies");
    let text = String::from_utf8(bytes).expect("UTF-8 register");
    let expected = REGISTER
        .replacen("status: open\n", "status: supported\n", 1)
        .replacen("articles: —\n", "articles: `lineage` (supports)\n", 1);
    assert_eq!(text, expected);
    assert!(
        text.contains(
            "RQ-2 — The frameworks transfer\n\n\
             status: open\n\
             articles: `existing-a` (context),\n\
             `existing-b` (context)\n"
        ),
        "the untouched multi-line RQ block is preserved: {text}"
    );
    assert!(text.contains("RQ-3 — Throughput rises with WIP limits and gates"));
}

/// @verify=BLOGREG.2 — complicates/refutes move status to partial/contradicted, context leaves
/// it open, and repeating a listing with the same stance is byte-identical.
#[test]
fn register_edit_status_for_each_stance() {
    let base = "# Research questions\n\n\
        RQ-1 — Determinism pays\n\n\
        status: open\n\
        articles: —\n\n\
        RQ-2 — The frameworks transfer\n\n\
        status: open\n\
        articles: —\n";
    for (stance, status) in [
        ("complicates", "partial"),
        ("refutes", "contradicted"),
        ("context", "open"),
    ] {
        let first = apply_register_edit(base.as_bytes(), &edit("lineage"), stance, "measured")
            .unwrap_or_else(|error| panic!("{stance} edit refused: {error:?}"));
        let text = String::from_utf8(first.clone()).expect("UTF-8 register");
        assert!(
            text.contains(&format!("status: {status}\n")),
            "{stance} maps to status {status}: {text}"
        );
        assert!(
            text.contains(&format!("articles: `lineage` ({stance})\n")),
            "{stance} records the listing: {text}"
        );
        assert!(
            text.contains("RQ-2 — The frameworks transfer\n\nstatus: open\narticles: —\n"),
            "the other RQ block stays unchanged for {stance}: {text}"
        );
        let repeat = apply_register_edit(&first, &edit("lineage"), stance, "measured")
            .unwrap_or_else(|error| panic!("repeat {stance} edit refused: {error:?}"));
        assert_eq!(repeat, first, "the {stance} repeat listing is a no-op");
    }
    let listed = "# Research questions\n\n\
        RQ-1 — Determinism pays\n\n\
        status: open\n\
        articles: `lineage` (context)\n";
    let conflict = apply_register_edit(listed.as_bytes(), &edit("lineage"), "supports", "measured")
        .expect_err("a differing existing stance is refused");
    assert_eq!(conflict.code, "register_stance_conflict");
}

/// @verify=BLOGRQ.1 — a `hypothesis` article records its stance and article listing while leaving
/// the RQ status unchanged, including an existing non-open status; missing or unrecognised
/// evidence also moves nothing.
#[test]
fn register_edit_hypothesis_leaves_status_unchanged() {
    let base = "# Research questions\n\n\
        RQ-1 — Determinism pays\n\n\
        status: open\n\
        articles: —\n\n\
        RQ-2 — The frameworks transfer\n\n\
        status: partial\n\
        articles: `existing` (supports)\n";
    for stance in ["supports", "complicates", "refutes", "context"] {
        let bytes = apply_register_edit(
            base.as_bytes(),
            &edit("visual-management"),
            stance,
            "hypothesis",
        )
        .unwrap_or_else(|error| panic!("hypothesis {stance} edit refused: {error:?}"));
        let text = String::from_utf8(bytes).expect("UTF-8 register");
        assert!(
            text.contains("RQ-1 — Determinism pays\n\nstatus: open\n"),
            "hypothesis {stance} leaves the open status unchanged: {text}"
        );
        assert!(
            text.contains(&format!("articles: `visual-management` ({stance})\n")),
            "hypothesis {stance} records the listing: {text}"
        );
        assert!(
            text.contains("RQ-2 — The frameworks transfer\n\nstatus: partial\n"),
            "the other RQ block stays unchanged for hypothesis {stance}: {text}"
        );
    }
    let partial = base.replacen("status: open\n", "status: partial\n", 1);
    let bytes = apply_register_edit(
        partial.as_bytes(),
        &edit("lineage"),
        "refutes",
        "hypothesis",
    )
    .expect("hypothesis edit on a partial RQ");
    let text = String::from_utf8(bytes).expect("UTF-8 register");
    assert!(
        text.contains("RQ-1 — Determinism pays\n\nstatus: partial\n"),
        "an existing partial status is left unchanged: {text}"
    );
    for evidence in ["", "invented"] {
        let bytes = apply_register_edit(base.as_bytes(), &edit("lineage"), "supports", evidence)
            .expect("the edit still applies");
        let text = String::from_utf8(bytes).expect("UTF-8 register");
        assert!(
            text.contains("RQ-1 — Determinism pays\n\nstatus: open\n"),
            "evidence {evidence:?} moves nothing: {text}"
        );
        assert!(
            text.contains("articles: `lineage` (supports)\n"),
            "the listing is still appended for evidence {evidence:?}: {text}"
        );
    }
    let first = apply_register_edit(base.as_bytes(), &edit("lineage"), "supports", "hypothesis")
        .expect("first hypothesis edit");
    let repeat = apply_register_edit(&first, &edit("lineage"), "supports", "hypothesis")
        .expect("repeat hypothesis edit");
    assert_eq!(repeat, first, "a repeated hypothesis listing is a no-op");
}

/// @verify=BLOGRQ.2 — `demonstrated` and `measured` evidence move the status by stance:
/// supports → supported, complicates → partial, refutes → contradicted; context and a repeated
/// listing leave the register stable.
#[test]
fn register_edit_evidence_level_moves_status_by_stance() {
    let base = "# Research questions\n\n\
        RQ-1 — Determinism pays\n\n\
        status: open\n\
        articles: —\n\n\
        RQ-2 — The frameworks transfer\n\n\
        status: open\n\
        articles: —\n";
    for evidence in ["demonstrated", "measured"] {
        for (stance, status) in [
            ("supports", "supported"),
            ("complicates", "partial"),
            ("refutes", "contradicted"),
            ("context", "open"),
        ] {
            let first = apply_register_edit(base.as_bytes(), &edit("lineage"), stance, evidence)
                .unwrap_or_else(|error| panic!("{evidence} {stance} edit refused: {error:?}"));
            let text = String::from_utf8(first.clone()).expect("UTF-8 register");
            assert!(
                text.contains(&format!("status: {status}\n")),
                "{evidence} {stance} maps to status {status}: {text}"
            );
            assert!(
                text.contains(&format!("articles: `lineage` ({stance})\n")),
                "{evidence} {stance} records the listing: {text}"
            );
            assert!(
                text.contains("RQ-2 — The frameworks transfer\n\nstatus: open\narticles: —\n"),
                "the other RQ block stays unchanged for {evidence} {stance}: {text}"
            );
            let repeat = apply_register_edit(&first, &edit("lineage"), stance, evidence)
                .unwrap_or_else(|error| panic!("repeat {evidence} {stance} refused: {error:?}"));
            assert_eq!(repeat, first, "the {evidence} {stance} repeat is a no-op");
        }
    }
}

struct Fixture {
    pg: support::Pg,
    seeded: support::Seeded,
    stub: blog_claim::BlogStub,
}

async fn fixture(catalogue: bool, processes: bool, taxonomy: &str) -> Fixture {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    if catalogue {
        store::seed::seed_catalogue(&pg.owner, Some("dev-a"))
            .await
            .expect("the catalogue seed");
    }
    if processes {
        store::process_seed::apply_all(&pg.owner, seeded.tenant)
            .await
            .expect("the blog_article processes publish");
    }
    let stub = blog_claim::BlogStub::start().await;
    stub.set_taxonomy(taxonomy);
    stub.set_backlog(blog_claim::backlog(&[blog_claim::backlog_row(
        ROW,
        START_SLUG,
        "research",
        "`goldratt-goal`",
        "RQ-1",
        "open",
    )]));
    Fixture { pg, seeded, stub }
}

fn request(actor: Uuid, action: &str, input: Value) -> InvokeRequest {
    InvokeRequest {
        action: action.to_owned(),
        input,
        precondition: None,
        idempotency_key: None,
        approval_id: None,
        actor_id: actor,
        actor_kind: "user".to_owned(),
        role: Role::Admin,
        policy: Default::default(),
        authority: conveyor_actions::Authority::Role,
        credential_alias: None,
        request_id: Some(format!("rid-{action}")),
        trace_id: Some(format!("trace-{action}")),
        depth: 0,
        app_key: "conveyor-test".to_owned(),
        usage: None::<conveyor_actions::UsageContext>,
    }
}

async fn call(fixture: &Fixture, action: &str, input: Value) -> Result<InvokeOutcome, ActionError> {
    invoke_with_build(
        &fixture.pg.runtime,
        registry(),
        fixture.seeded.tenant,
        request(fixture.seeded.user_id, action, input),
        Default::default(),
        fixture.stub.sources(),
    )
    .await
}

async fn count(fixture: &Fixture, table: &str) -> i64 {
    let sql = match table {
        "project" => "SELECT count(*) FROM project WHERE tenant_id = $1",
        "card" => "SELECT count(*) FROM card WHERE tenant_id = $1",
        "run" => "SELECT count(*) FROM run WHERE tenant_id = $1",
        other => panic!("unknown count table {other}"),
    };
    sqlx::query_scalar(sql)
        .bind(fixture.seeded.tenant_id)
        .fetch_one(&fixture.pg.super_pool)
        .await
        .expect("count")
}

fn brief() -> Value {
    json!({
        "claim": "The bounded queue sets the pace of the whole line.",
        "rqs": ["RQ-1:supports", "RQ-2:context"],
        "sources": ["goldratt-goal"],
        "artefacts": ["metric:rework_rate"],
        "audience": "leader",
        "word_target": 1500
    })
}

fn start_input(brief: Option<Value>) -> Value {
    let mut input = json!({
        "backlog_row": ROW,
        "slug": START_SLUG,
        "series": "research",
        "claim_batches": 1,
    });
    if let Some(brief) = brief {
        input["brief"] = brief;
    }
    input
}

fn assert_field_error(error: &ActionError, field: &str, code: &str) {
    assert_eq!(error.status, 422, "{error:?}");
    assert!(
        error
            .errors
            .iter()
            .any(|entry| entry.field == field && entry.code == code),
        "expected {field} {code}, got {error:?}"
    );
}

/// @verify=BLOGSTART.1 — a fresh register-derived start with no brief is refused typed before
/// any project, card or run row is written.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn start_refuses_missing_brief() {
    let fixture = fixture(false, false, MIN_TAXONOMY).await;
    let refused = call(&fixture, "blog.start", start_input(None))
        .await
        .expect_err("a fresh start without a brief is refused");
    assert_field_error(&refused, "brief", "brief_required");
    assert_eq!(count(&fixture, "project").await, 0);
    assert_eq!(count(&fixture, "card").await, 0);
    assert_eq!(count(&fixture, "run").await, 0);
}

/// @verify=BLOGSTART.2 — missing required fields or bare RQ ids / unknown stances are refused
/// typed before any write.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn start_refuses_malformed_brief() {
    let fixture = fixture(false, false, MIN_TAXONOMY).await;
    let cases = [
        (
            {
                let mut b = brief();
                b["claim"] = json!("");
                b
            },
            "brief.claim",
            "claim_empty",
        ),
        (
            {
                let mut b = brief();
                b.as_object_mut().expect("object").remove("audience");
                b
            },
            "brief.audience",
            "audience_required",
        ),
        (
            {
                let mut b = brief();
                b.as_object_mut().expect("object").remove("word_target");
                b
            },
            "brief.word_target",
            "word_target_required",
        ),
        (
            {
                let mut b = brief();
                b["rqs"] = json!(["RQ-1"]);
                b
            },
            "brief.rqs",
            "pair_format",
        ),
        (
            {
                let mut b = brief();
                b["rqs"] = json!(["RQ-1:challenges"]);
                b
            },
            "brief.rqs",
            "vocab_unknown_stance",
        ),
    ];
    for (input_brief, field, code) in cases {
        let refused = call(&fixture, "blog.start", start_input(Some(input_brief)))
            .await
            .expect_err("the malformed brief is refused");
        assert_field_error(&refused, field, code);
    }
    assert_eq!(count(&fixture, "project").await, 0);
    assert_eq!(count(&fixture, "card").await, 0);
    assert_eq!(count(&fixture, "run").await, 0);
}

/// @verify=BLOGSTART.3 — a valid brief starts the article with id:stance RQ pairs and non-null
/// audience/word_target, and `blog.contract_build` accepts those resulting inputs.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn started_brief_feeds_contract_build() {
    let fixture = fixture(true, true, HOMEPAGE_TAXONOMY).await;
    fixture
        .stub
        .set_file("docs/blog/role-map.md", HOMEPAGE_ROLE_MAP);
    fixture.stub.set_file(
        "docs/blog/research-questions.md",
        HOMEPAGE_RESEARCH_QUESTIONS,
    );
    fixture
        .stub
        .set_file("docs/blog/sources.toml", HOMEPAGE_SOURCES);
    fixture.stub.set_file("scripts/build.py", HOMEPAGE_BUILD_PY);

    let mut input = start_input(Some(brief()));
    input["source_ref"] = json!(PINNED_SHA);
    let started = call(&fixture, "blog.start", input)
        .await
        .unwrap_or_else(|error| panic!("blog.start refused: {} — {error:?}", error.code));
    assert_eq!(started.status, 201, "{}", started.body);
    let run_id =
        Uuid::parse_str(started.body["output"]["run_id"].as_str().expect("run id")).expect("uuid");
    let inputs: Value =
        sqlx::query_scalar("SELECT inputs FROM run WHERE tenant_id = $1 AND id = $2")
            .bind(fixture.seeded.tenant_id)
            .bind(run_id)
            .fetch_one(&fixture.pg.super_pool)
            .await
            .expect("the run inputs");
    assert_eq!(
        inputs["rqs"],
        json!(["RQ-1:supports", "RQ-2:context"]),
        "{inputs}"
    );
    assert_eq!(inputs["rqs_text"], json!("RQ-1:supports, RQ-2:context"));
    assert_eq!(inputs["audience"], json!("leader"), "{inputs}");
    assert_eq!(inputs["word_target"], json!(1500), "{inputs}");

    let brief_doc: Value = sqlx::query_scalar(
        "SELECT meta -> 'brief' FROM document
          WHERE tenant_id = $1 AND meta ->> 'type' = 'blog.brief'",
    )
    .bind(fixture.seeded.tenant_id)
    .fetch_one(&fixture.pg.super_pool)
    .await
    .expect("the brief meta");
    assert_eq!(brief_doc["rqs"], json!(["RQ-1:supports", "RQ-2:context"]));
    assert_eq!(brief_doc["audience"], json!("leader"));
    assert_eq!(brief_doc["word_target"], json!(1500));

    let vocabulary = call(
        &fixture,
        "blog.vocabulary_fetch",
        json!({
            "repo": "nonagenticai/nonagentic_homepage",
            "reference": inputs["source_ref"],
        }),
    )
    .await
    .unwrap_or_else(|error| panic!("vocabulary fetch refused: {error:?}"));
    assert_eq!(vocabulary.status, 200, "{}", vocabulary.body);
    let vocabulary = vocabulary.body["output"].clone();

    let contract_input = json!({
        "vocabulary": vocabulary,
        "manifest": {
            "title": "A bounded queue sets the pace",
            "description": "A measured development note on how a bounded queue sets throughput across the whole line and which local efficiencies do not transfer to it.",
            "roles": "principal-admin:primary",
            "topics": "throughput, determinism",
            "evidence": "measured",
            "share_text": "A bounded queue sets the pace of the whole line and bounds the work in flight. #throughput"
        },
        "slug": START_SLUG,
        "claim": brief_doc["claim"],
        "series": brief_doc["series"],
        "audience": brief_doc["audience"],
        "rqs": brief_doc["rqs"],
        "sources": brief_doc["sources"],
        "published": inputs["published"],
        "updated": inputs["published"],
    });
    let contract = call(&fixture, "blog.contract_build", contract_input)
        .await
        .unwrap_or_else(|error| panic!("contract_build refused: {} — {error:?}", error.code));
    assert_eq!(contract.status, 200, "{}", contract.body);
    assert_eq!(
        contract.body["output"]["rqs"],
        json!("RQ-1:supports, RQ-2:context")
    );
    assert_eq!(contract.body["output"]["audience"], json!("leader"));
    assert_eq!(contract.body["output"]["sources"], json!("goldratt-goal"));
}
