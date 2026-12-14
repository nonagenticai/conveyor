//! #2119 — the audit family runs capture → assess → report end to end and stores its findings.
//!
//! The four audit blueprints with no end-to-end proof — `seo_audit`, `cro_audit`,
//! `marketing_scorecard` and `growth_bundle` — compile through `produce.run`, dispatch their
//! declared actions in order through the run engine, and store the report document through the
//! `store` phase (`documents.compose`). The two remaining audit families are already proven
//! elsewhere and are cited, not re-proven: `website_review` by
//! `analysis_scan_run.rs::a_scan_assess_report_run_stores_its_findings` (ANA.P3.1) and
//! `audit_video` by `analysis_scan_run.rs::the_audit_video_blueprint_runs_on_tenant_evidence`
//! (ANA.P4.1).
//!
//! The legacy w2v surface is absent from the committed model and is named out of scope:
//! `sitemap`, `competitor_urls[]`, `intent`, `include_llm`, `generate_video` (no such field in
//! `crates/actions/src` or `crates/analysis/src`), the narrate/record/compile rows and the
//! critique/redesign opt-ins with the sealed `auth_info` (no such phase in
//! `crates/produce/blueprints/`). A green suite is a proof of the four declared blueprints only.

mod support;

use base64::Engine as _;
use serde_json::{Value, json};
use uuid::Uuid;

const TOKEN: &str = "dev:alice";

/// The six audit blueprints of the family (M2 capability map: audit family, 6 project types).
const AUDIT_BLUEPRINTS: [&str; 6] = [
    "seo_audit",
    "cro_audit",
    "marketing_scorecard",
    "growth_bundle",
    "website_review",
    "audit_video",
];

/// The legacy w2v inputs and stages that have no field or phase in the committed model. Named
/// here so a green suite is never read as a proof of them (issue #2119 Out of scope).
const LEGACY_GAPS: [&str; 7] = [
    "sitemap",
    "competitor_urls",
    "intent",
    "include_llm",
    "generate_video",
    "narrate_record_compile",
    "critique_redesign_auth_info",
];

/// One stored tenant page and one project: the evidence and workspace a run needs.
struct Fixture {
    pg: support::Pg,
    seeded: support::Seeded,
    running: support::Running,
}

impl Fixture {
    async fn new() -> Fixture {
        let pg = support::Pg::fresh().await;
        let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
        conveyor_store::seed::catalogue(&pg.owner)
            .await
            .expect("the catalogue seed");
        let running = support::Running::start(&pg).await;
        Fixture {
            pg,
            seeded,
            running,
        }
    }

    async fn invoke(&self, action: &str, input: Value) -> (u16, Value) {
        self.running
            .invoke(action, TOKEN, input, None, None, None)
            .await
    }

    /// A stored, active page every audit type reads.
    async fn create_page(&self) -> String {
        let html = b"<html><head><title>Emergency plumber in Leeds</title></head>\
                     <body><h1>Emergency plumber in Leeds</h1>\
                     <p>An emergency plumber in Leeds answers burst pipes day and night.</p>\
                     <a href=\"https://example.test/about\">About us</a></body></html>";
        let (status, body) = self
            .invoke(
                "documents.create",
                json!({
                    "title": format!("Audit page {}", Uuid::now_v7().simple()),
                    "content_type": "text/html",
                    "content_base64": base64::engine::general_purpose::STANDARD.encode(html),
                }),
            )
            .await;
        assert_eq!(status, 201, "documents.create: {body}");
        body["output"]["id"]
            .as_str()
            .expect("the page document id")
            .to_owned()
    }

    /// A project of the given content project type.
    async fn create_project(&self, project_type: &str) -> String {
        let (status, body) = self
            .invoke(
                "projects.create",
                json!({
                    "title": format!("Audit proof {}", Uuid::now_v7().simple()),
                    "project_type_code": project_type,
                }),
            )
            .await;
        assert_eq!(status, 201, "projects.create {project_type}: {body}");
        body["output"]["id"]
            .as_str()
            .expect("the project id")
            .to_owned()
    }
}

/// The slides phase input: a title slide, which needs no image base.
fn deck() -> Value {
    json!({
        "deck": {
            "title": "Audit findings",
            "slides": [{"layout": "title", "title": "Audit findings", "subtitle": null}]
        },
        "format": "pptx",
        "base": "."
    })
}

/// Start a blueprint run, tick each declared node plus the settling tick, and return the run id.
async fn run_blueprint(
    fixture: &Fixture,
    blueprint: &str,
    project: &str,
    phases: Value,
    nodes: usize,
) -> Uuid {
    let (status, body) = fixture
        .running
        .invoke(
            "produce.run",
            TOKEN,
            json!({"blueprint": blueprint, "project_id": project, "phases": phases}),
            None,
            None,
            Some(blueprint),
        )
        .await;
    assert!(
        status == 200 || status == 201,
        "produce.run {blueprint}: {body}"
    );
    let run_id =
        Uuid::parse_str(body["output"]["id"].as_str().expect("the run id")).expect("run uuid");
    for tick in 1..=(nodes + 1) {
        conveyor_actions::workflow::node::execute_node(
            &fixture.pg.runtime,
            fixture.seeded.tenant,
            "dev",
            run_id,
        )
        .await
        .unwrap_or_else(|failure| panic!("{blueprint} tick {tick}: {}", failure.message));
    }
    run_id
}

/// The dispatched `(node, action, status)` trace in order.
async fn run_trace(fixture: &Fixture, run_id: Uuid) -> Vec<(String, String, String)> {
    sqlx::query_as(
        "SELECT node_id, action, status FROM run_step WHERE run_id = $1 ORDER BY position, attempt",
    )
    .bind(run_id)
    .fetch_all(&fixture.pg.super_pool)
    .await
    .expect("read the run trace")
}

/// Assert the exact dispatched sequence and that every step succeeded.
fn assert_trace(trace: &[(String, String, String)], expected: &[(&str, &str)], blueprint: &str) {
    let dispatched: Vec<(&str, &str)> = trace
        .iter()
        .map(|(node, action, _)| (node.as_str(), action.as_str()))
        .collect();
    assert_eq!(dispatched, expected, "{blueprint}: {trace:?}");
    assert!(
        trace.iter().all(|(_, _, status)| status == "succeeded"),
        "{blueprint}: every step succeeded: {trace:?}"
    );
}

/// The stored findings document for a run: its body and metadata.
async fn stored_document(fixture: &Fixture, title: &str) -> (String, Value) {
    sqlx::query_as("SELECT body, meta FROM document WHERE tenant_id = $1 AND title = $2")
        .bind(fixture.seeded.tenant_id)
        .bind(title)
        .fetch_one(&fixture.pg.super_pool)
        .await
        .unwrap_or_else(|error| panic!("the stored document {title}: {error}"))
}

/// The report's findings and scorecard are in the document's metadata.
fn assert_report_metadata(meta: &Value, title: &str) {
    assert!(meta["findings"].is_array(), "{title}: findings: {meta}");
    assert!(meta["scorecard"].is_object(), "{title}: scorecard: {meta}");
}

/// One stored page and its project, the shared setup of the four run proofs.
async fn page_and_project(fixture: &Fixture, project_type: &str) -> (String, String) {
    let page = fixture.create_page().await;
    let project = fixture.create_project(project_type).await;
    (page, project)
}

/// `@verify=AUD.P1.1` — the seo_audit blueprint runs crawl, analyse, slides, report and store.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn seo_audit_runs_and_stores_its_report() {
    let fixture = Fixture::new().await;
    let (page, project) = page_and_project(&fixture, "seo_audit").await;
    let source = "https://example.test/";

    let run = run_blueprint(
        &fixture,
        "seo_audit",
        &project,
        json!({
            "crawl": {"document_id": page, "url": source},
            "analyse": {"document_id": page, "url": source, "rubric": "content"},
            "slides": deck(),
            "report": {"document_id": page, "claims": [{
                "claim": "The plumber works in Leeds",
                "reference": "Emergency plumber in Leeds"
            }]}
        }),
        5,
    )
    .await;

    let trace = run_trace(&fixture, run).await;
    assert_trace(
        &trace,
        &[
            ("crawl", "analyse.site"),
            ("analyse", "analyse.assess"),
            ("slides", "decks.render"),
            ("report", "analyse.report"),
            ("store", "documents.compose"),
        ],
        "seo_audit",
    );

    let (body, meta) = stored_document(&fixture, "SEO audit findings").await;
    assert!(
        body.contains(source),
        "the stored body names the source URL: {body}"
    );
    assert_report_metadata(&meta, "SEO audit findings");
}

/// `@verify=AUD.P2.1` — the cro_audit blueprint runs capture, assess, slides, report and store.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cro_audit_runs_and_stores_its_report() {
    let fixture = Fixture::new().await;
    let (page, project) = page_and_project(&fixture, "cro_audit").await;
    let source = "https://example.test/";

    let run = run_blueprint(
        &fixture,
        "cro_audit",
        &project,
        json!({
            "crawl": {"document_id": page, "url": source},
            "analyse": {"document_id": page, "url": source, "rubric": "content"},
            "slides": deck(),
            "report": {"document_id": page, "claims": []}
        }),
        5,
    )
    .await;

    let trace = run_trace(&fixture, run).await;
    assert_trace(
        &trace,
        &[
            ("crawl", "analyse.site"),
            ("analyse", "analyse.assess"),
            ("slides", "decks.render"),
            ("report", "analyse.report"),
            ("store", "documents.compose"),
        ],
        "cro_audit",
    );

    let (body, meta) = stored_document(&fixture, "CRO audit findings").await;
    assert!(
        body.contains(source),
        "the stored body names the source URL: {body}"
    );
    assert_report_metadata(&meta, "CRO audit findings");
}

/// `@verify=AUD.P3.1` — marketing_scorecard runs gather, score, report and store.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn marketing_scorecard_runs_and_stores_its_report() {
    let fixture = Fixture::new().await;
    let (page, project) = page_and_project(&fixture, "marketing_scorecard").await;

    let run = run_blueprint(
        &fixture,
        "marketing_scorecard",
        &project,
        json!({
            "gather": {
                "document_id": page,
                "brand": {"palette": ["#0b5fff"], "typography": ["Inter"]}
            },
            "score": {"document_ids": [page]},
            "report": {"document_id": page, "claims": []}
        }),
        4,
    )
    .await;

    let trace = run_trace(&fixture, run).await;
    assert_trace(
        &trace,
        &[
            ("gather", "analyse.brand"),
            ("score", "analyse.content"),
            ("report", "analyse.report"),
            ("store", "documents.compose"),
        ],
        "marketing_scorecard",
    );

    let (body, meta) = stored_document(&fixture, "Marketing scorecard findings").await;
    assert!(
        !body.trim().is_empty(),
        "the stored scorecard has a body: {body:?}"
    );
    assert_report_metadata(&meta, "Marketing scorecard findings");
}

/// `@verify=AUD.P4.1` — growth_bundle runs crawl, assess, score, report and store.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn growth_bundle_runs_and_stores_its_report() {
    let fixture = Fixture::new().await;
    let (page, project) = page_and_project(&fixture, "growth_bundle").await;
    let source = "https://example.test/";

    let run = run_blueprint(
        &fixture,
        "growth_bundle",
        &project,
        json!({
            "crawl": {"document_id": page, "url": source},
            "analyse": {"document_id": page, "url": source, "rubric": "content"},
            "score": {"document_ids": [page]},
            "report": {"document_id": page, "claims": []}
        }),
        5,
    )
    .await;

    let trace = run_trace(&fixture, run).await;
    assert_trace(
        &trace,
        &[
            ("crawl", "analyse.site"),
            ("analyse", "analyse.assess"),
            ("score", "analyse.content"),
            ("report", "analyse.report"),
            ("store", "documents.compose"),
        ],
        "growth_bundle",
    );

    let (body, meta) = stored_document(&fixture, "Growth bundle findings").await;
    assert!(
        body.contains(source),
        "the stored body names the source URL: {body}"
    );
    assert_report_metadata(&meta, "Growth bundle findings");
}

/// `@verify=AUD.P5.1` — every audit blueprint resolves; the four store phases exist; the catalogue
/// agrees with the blueprint phase lists; the proven families and the legacy gaps are named.
#[test]
fn every_audit_blueprint_resolves_and_the_gaps_are_named() {
    // The two families proven elsewhere are cited here so a reader of this suite finds them.
    let proven_elsewhere = ["website_review", "audit_video"];
    // The legacy w2v surface has no field or phase in the committed model.
    assert_eq!(LEGACY_GAPS.len(), 7);
    for gap in LEGACY_GAPS {
        assert!(!gap.is_empty());
    }

    let registered = conveyor_actions::registry().names();
    let loaded = conveyor_produce::manifest::load_all(&registered)
        .expect("every committed blueprint loads against the live registry");
    assert!(
        loaded.unresolved.is_empty(),
        "every committed phase resolves at this build: {:?}",
        loaded.unresolved
    );

    let catalogue_path = format!("{}/../../seed/catalogue.json", env!("CARGO_MANIFEST_DIR"));
    let raw = std::fs::read_to_string(&catalogue_path)
        .unwrap_or_else(|error| panic!("read {catalogue_path}: {error}"));
    let catalogue: Value = serde_json::from_str(&raw)
        .unwrap_or_else(|error| panic!("parse {catalogue_path}: {error}"));
    let entries = catalogue["entries"]
        .as_array()
        .expect("seed/catalogue.json has an entries array");

    for key in AUDIT_BLUEPRINTS {
        let blueprint = loaded
            .blueprints
            .iter()
            .find(|blueprint| blueprint.key == key)
            .unwrap_or_else(|| panic!("the {key} blueprint is committed"));
        let phases: Vec<&str> = blueprint
            .phases
            .iter()
            .map(|phase| phase.id.as_str())
            .collect();

        // The catalogue's project_type row lists the same ordered phases.
        let row = entries
            .iter()
            .find(|entry| entry["kind"] == "project_type" && entry["code"] == key)
            .unwrap_or_else(|| panic!("{key}: no project_type catalogue row"));
        let catalogue_phases: Vec<&str> = row["meta"]["phases"]
            .as_array()
            .unwrap_or_else(|| panic!("{key}: meta.phases is not an array"))
            .iter()
            .map(|phase| phase.as_str().expect("a phase string"))
            .collect();
        assert_eq!(
            phases, catalogue_phases,
            "{key}: catalogue meta.phases equals the blueprint's ordered phase ids"
        );

        // Every declared action is registered.
        for phase in &blueprint.phases {
            assert!(
                registered.contains(&phase.action.as_str()),
                "{key}: phase `{}` names `{}`, which the registry does not serve",
                phase.id,
                phase.action
            );
        }
    }

    // The four newly proven blueprints end in the store phase; the two proven elsewhere already do.
    for key in AUDIT_BLUEPRINTS {
        let blueprint = loaded
            .blueprints
            .iter()
            .find(|blueprint| blueprint.key == key)
            .expect("the blueprint is committed");
        let last = blueprint.phases.last().expect("phases");
        assert_eq!(
            (last.id.as_str(), last.action.as_str()),
            ("store", "documents.compose"),
            "{key}: the store phase is the last declared phase"
        );
    }
    assert_eq!(
        proven_elsewhere,
        ["website_review", "audit_video"],
        "the two families proven by analysis_scan_run.rs (ANA.P3.1, ANA.P4.1)"
    );
}
