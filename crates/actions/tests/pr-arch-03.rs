#![forbid(unsafe_code)]
//! WP-PRARCH — PR-ARCH-03 current-state architecture acceptance tests.
//!
//! The coverage read and census are served at HEAD by the `coverage.*` family
//! (`coverage.census`, `coverage.read`); PR-ARCH-03 step 2 names those served actions since
//! the session-23 procedure refresh (46deefc30d). `coverage.diff` is named by PR-ARCH-05.
//!
//! Source-complete integration tests against the served action surface and a real Postgres
//! database. Status: locally authored source; preflight pending; live-pending.
//!
//! @verify=proc-PR-ARCH-03-1 scope_and_evidence
//! @verify=proc-PR-ARCH-03-2 domains_and_gaps
//! @verify=proc-PR-ARCH-03-3 validate_approve_publish

use crate::arch;
use crate::support;

use base64::Engine as _;
use serde_json::{Value, json};
use uuid::Uuid;

fn text(value: &Value, field: &str) -> String {
    value[field]
        .as_str()
        .unwrap_or_else(|| panic!("{field} is not a string in {value}"))
        .to_owned()
}

fn uuid_of(value: &Value, field: &str) -> Uuid {
    text(value, field).parse().expect("a uuid field")
}

async fn seed_cards(f: &arch::Fixture) {
    conveyor_store::seed::catalogue(&f.pg.owner)
        .await
        .expect("seed the card types and board template");
    conveyor_actions::board::matrix::clear_cache_for(f.seeded.tenant);
}

async fn project_in(
    f: &arch::Fixture,
    title: &str,
    programme: Option<Uuid>,
    tranche: Option<Uuid>,
) -> String {
    seed_cards(f).await;
    let mut input = json!({ "title": title, "project_type_code": "delivery" });
    if let Some(programme) = programme {
        input["programme_id"] = json!(programme);
    }
    if let Some(tranche) = tranche {
        input["tranche_id"] = json!(tranche);
    }
    let project = arch::created(&f.running, "projects.create", input, None).await;
    text(&project, "id")
}

async fn card_on(f: &arch::Fixture, project: &str, name: &str, meta: Value) -> Value {
    let view = arch::ok(&f.running, "projects.get", json!({ "id": project }), None).await;
    let board_id = text(&view["boards"][0], "id");
    let board = arch::ok(&f.running, "boards.get", json!({ "id": board_id }), None).await;
    let lane = board["lists"]
        .as_array()
        .expect("boards.get lists")
        .iter()
        .find(|row| row["list"]["kind"] == "active")
        .unwrap_or_else(|| panic!("no active lane in {board}"));
    let list_id = text(&lane["list"], "id");
    arch::created(
        &f.running,
        "cards.create",
        json!({
            "board_id": board_id,
            "list_id": list_id,
            "name": name,
            "card_type_code": "feature",
            "meta": meta,
        }),
        None,
    )
    .await
}

async fn programme_and_tranche(f: &arch::Fixture) -> (Uuid, Uuid) {
    let programme = arch::created(
        &f.running,
        "programmes.create",
        json!({ "name": "Current-state programme" }),
        None,
    )
    .await;
    let programme_id = uuid_of(&programme, "id");
    let tranche = arch::created(
        &f.running,
        "tranches.create",
        json!({
            "programme_id": programme_id,
            "number": 4,
            "name": "Tranche 4",
            "entry_criteria": [{ "name": "entry criterion" }],
            "exit_criteria": [{ "name": "exit criterion" }],
        }),
        None,
    )
    .await;
    (programme_id, uuid_of(&tranche, "id"))
}

/// proc-PR-ARCH-03-1 — the scope and the measured evidence are read.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn scope_and_evidence() {
    let f = arch::fixture().await;
    arch::seed_standard(&f).await;
    let (programme, tranche) = programme_and_tranche(&f).await;
    let project = project_in(&f, "Current-state delivery", Some(programme), Some(tranche)).await;
    let card = card_on(
        &f,
        &project,
        "PR-ARCH-03 as-is card",
        json!({ "domains": ["business", "application", "data", "technology"] }),
    )
    .await;
    assert_eq!(
        card["meta"]["domains"],
        json!(["business", "application", "data", "technology"]),
        "the scope names the four domains: {card}"
    );

    let census = arch::ok(&f.running, "coverage.census", json!({}), None).await;
    assert_eq!(text(&census, "mode"), "read_time");
    assert_eq!(
        text(&census["snapshots"], "coverage_record_sha256").len(),
        64,
        "the measured evidence cites its snapshot hash: {census}"
    );
    assert!(census["actions"]["total"].as_i64().is_some(), "{census}");

    let read = arch::ok(
        &f.running,
        "coverage.read",
        json!({ "project_id": project }),
        None,
    )
    .await;
    assert_eq!(text(&read, "mode"), "read_time");
    assert_eq!(text(&read["declared"], "id"), project, "{read}");
    assert!(read["notes"].is_array(), "{read}");
    assert!(
        read["empty"].is_boolean(),
        "the read states its honest empty flag: {read}"
    );

    let diff = arch::ok(
        &f.running,
        "coverage.diff",
        json!({ "programme_id": programme, "tranche_id": tranche }),
        None,
    )
    .await;
    assert_eq!(text(&diff, "programme_id"), programme.to_string());
    assert!(diff["tranches"].is_array(), "{diff}");
    assert!(diff["unmeasured"].is_array(), "{diff}");

    let project_view = arch::ok(&f.running, "projects.get", json!({ "id": project }), None).await;
    assert_eq!(text(&project_view["project"], "id"), project);
    let search = arch::ok(
        &f.running,
        "architecture.repository_search",
        json!({}),
        None,
    )
    .await;
    assert!(search["items"].is_array(), "{search}");
}

/// proc-PR-ARCH-03-2 — the as-is domains and gaps are written as typed entries.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn domains_and_gaps() {
    let f = arch::fixture().await;
    arch::seed_standard(&f).await;
    let (programme, tranche) = programme_and_tranche(&f).await;
    let project = project_in(&f, "Current-state domains", Some(programme), Some(tranche)).await;
    card_on(
        &f,
        &project,
        "PR-ARCH-03 domain card",
        json!({ "domains": ["business", "application", "data", "technology"] }),
    )
    .await;

    let model = arch::created(
        &f.running,
        "models.create",
        json!({
            "title": "Measured as-is model",
            "language": "archimate",
            "language_version": "3.2",
            "description": "Four measured domains",
        }),
        None,
    )
    .await;
    let model_id = text(&model, "id");
    let mut elements = Vec::new();
    for (kind, name) in [
        ("business_actor", "Delivery team"),
        ("application_component", "Conveyor API"),
        ("data_object", "Architecture record"),
        ("node", "Conveyor node"),
    ] {
        let element = arch::created(
            &f.running,
            "model_elements.create",
            json!({ "model_id": model_id, "kind": kind, "name": name }),
            None,
        )
        .await;
        assert_eq!(text(&element, "kind"), kind);
        elements.push(text(&element, "id"));
    }
    for (kind, source, target) in [
        ("serving", elements[1].as_str(), elements[0].as_str()),
        ("access", elements[1].as_str(), elements[2].as_str()),
        ("assignment", elements[3].as_str(), elements[1].as_str()),
        ("realization", elements[2].as_str(), elements[0].as_str()),
    ] {
        let relationship = arch::created(
            &f.running,
            "model_relationships.create",
            json!({
                "model_id": model_id,
                "kind": kind,
                "source_id": source,
                "target_id": target,
            }),
            None,
        )
        .await;
        assert_eq!(text(&relationship, "kind"), kind);
    }

    let artifact_type_id = arch::type_id(&f.running, "gap_analysis").await;
    let mut extra =
        arch::artifact_extra(&f, &project, "gap_analysis", "matrix", artifact_type_id).await;
    extra["entries"] = json!([
        {
            "axis_a": "AS-IS-BUSINESS",
            "axis_b": "business",
            "value": { "status": "measured", "source": "coverage.census" },
            "position": 0
        },
        {
            "axis_a": "AS-IS-APPLICATION",
            "axis_b": "application",
            "value": { "status": "measured", "source": "docs/design/data/actions.json" },
            "position": 1
        },
        {
            "axis_a": "GAP-NO-FAMILY",
            "axis_b": "technology",
            "value": {
                "status": "to_measure",
                "measured": false,
                "source": "to measure",
            },
            "position": 2
        }
    ]);
    let artifact = arch::artifact(&f.running, "e", "hld", "matrix", "as-is-gaps", extra).await;
    let artifact_id = arch::id_of(&artifact);
    let entries = arch::ok(
        &f.running,
        "architecture.artifacts_entries",
        json!({ "id": artifact_id }),
        None,
    )
    .await;
    let rows = entries["items"].as_array().expect("as-is entries");
    assert_eq!(rows.len(), 3, "{entries}");
    let gap = rows
        .iter()
        .find(|row| row["axis_a"] == "GAP-NO-FAMILY")
        .expect("the gap row");
    assert_eq!(
        gap["value"]["measured"], false,
        "no status is narrated above the measured status: {gap}"
    );
    assert_eq!(text(&gap["value"], "status"), "to_measure");
}

/// proc-PR-ARCH-03-3 — the baseline validates, is published and is approved. The bytes are
/// published first: an artefact is approved only on a published document (#3152).
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn validate_approve_publish() {
    let f = arch::fixture().await;
    arch::seed_standard(&f).await;
    let (programme, tranche) = programme_and_tranche(&f).await;
    let project = project_in(&f, "Current-state baseline", Some(programme), Some(tranche)).await;
    card_on(
        &f,
        &project,
        "PR-ARCH-03 baseline card",
        json!({ "domains": ["business", "application", "data", "technology"] }),
    )
    .await;

    let model = arch::created(
        &f.running,
        "models.create",
        json!({
            "title": "Baseline model",
            "language": "archimate",
            "language_version": "3.2",
            "description": "Measured as-is baseline",
        }),
        None,
    )
    .await;
    let model_id = text(&model, "id");
    let capability = arch::created(
        &f.running,
        "model_elements.create",
        json!({ "model_id": model_id, "kind": "capability", "name": "Baseline capability" }),
        None,
    )
    .await;
    let resource = arch::created(
        &f.running,
        "model_elements.create",
        json!({ "model_id": model_id, "kind": "resource", "name": "Baseline resource" }),
        None,
    )
    .await;
    arch::created(
        &f.running,
        "model_relationships.create",
        json!({
            "model_id": model_id,
            "kind": "assignment",
            "source_id": text(&resource, "id"),
            "target_id": text(&capability, "id"),
        }),
        None,
    )
    .await;

    let profile = arch::ok(&f.running, "architecture.profile_get", json!({}), None).await;
    assert!(profile["standard"].is_array(), "{profile}");
    let validated = arch::created(
        &f.running,
        "models.validate",
        json!({ "id": model_id }),
        None,
    )
    .await;
    assert_eq!(text(&validated, "content_hash").len(), 64, "{validated}");

    let bytes = b"# Current-state baseline\n\nThe measured as-is.\n";
    let document = arch::created(
        &f.running,
        "documents.create",
        json!({
            "title": "Current-state baseline",
            "project_id": project,
            "content_type": "text/markdown",
            "content_base64": base64::engine::general_purpose::STANDARD.encode(bytes),
        }),
        None,
    )
    .await;
    let document_id = text(&document, "id");
    let document_version = document["version"].as_i64().expect("document version");

    let requested = arch::ok(
        &f.running,
        "documents.request_publish",
        json!({ "id": document_id }),
        Some(&format!("\"{document_version}\"")),
    )
    .await;
    let requested_version = requested["version"].as_i64().expect("requested version");
    support::approve_publish(&f.running, "dev:alice", &document_id).await;
    let published = arch::ok(
        &f.running,
        "documents.publish",
        json!({ "id": document_id, "publish": true }),
        Some(&format!("\"{requested_version}\"")),
    )
    .await;
    assert!(
        published["published_at"].is_string(),
        "the baseline bytes are published: {published}"
    );
    let published_hash = text(&published, "content_hash");

    let artifact_type_id = arch::type_id(&f.running, "requirements_catalog").await;
    let mut extra = arch::artifact_extra(
        &f,
        &project,
        "requirements_catalog",
        "catalog",
        artifact_type_id,
    )
    .await;
    extra["document_id"] = json!(document_id);
    let artifact = arch::artifact(&f.running, "a", "psa", "catalog", "as-is-baseline", extra).await;
    let artifact_id = arch::id_of(&artifact);
    let version = artifact["version"].as_i64().unwrap_or(1);
    let (status, approved) = arch::call_as(
        &f.running,
        support::REVIEWER,
        "architecture.artifacts_approve",
        json!({ "id": artifact_id }),
        Some(&format!("\"{version}\"")),
    )
    .await;
    assert_eq!(status, 200, "approve the baseline: {approved}");
    assert_eq!(text(&approved, "status"), "approved");
    assert_eq!(text(&approved, "document_id"), document_id);

    let read = arch::ok(
        &f.running,
        "documents.get",
        json!({ "id": document_id }),
        None,
    )
    .await;
    assert_eq!(text(&read, "content_hash"), published_hash);
    let downloaded = arch::ok(
        &f.running,
        "documents.download",
        json!({ "id": document_id }),
        None,
    )
    .await;
    assert_eq!(
        text(&downloaded, "content_hash"),
        published_hash,
        "the published hash matches the artefact bytes: {downloaded}"
    );
    let decoded = base64::engine::general_purpose::STANDARD
        .decode(text(&downloaded, "content_base64"))
        .expect("the downloaded bytes decode");
    assert_eq!(
        decoded, bytes,
        "the served bytes are the published document"
    );
}
