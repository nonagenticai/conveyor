#![forbid(unsafe_code)]
//! WP-PRARCH — PR-ARCH-04 future-state and gap-closure acceptance tests.
//!
//! Source-complete integration tests against the served action surface and a real Postgres
//! database. Status: locally authored source; preflight pending; live-pending.
//!
//! @verify=proc-PR-ARCH-04-1 load_gaps_and_target
//! @verify=proc-PR-ARCH-04-2 write_target_and_links
//! @verify=proc-PR-ARCH-04-3 layering_and_contract
//! @verify=proc-PR-ARCH-04-4 approval_records_the_approver

use crate::arch;
use crate::support;

use serde_json::{Value, json};

fn text(value: &Value, field: &str) -> String {
    value[field]
        .as_str()
        .unwrap_or_else(|| panic!("{field} is not a string in {value}"))
        .to_owned()
}

async fn seed_cards(f: &arch::Fixture) {
    conveyor_store::seed::catalogue(&f.pg.owner)
        .await
        .expect("seed the card types and board template");
    conveyor_actions::board::matrix::clear_cache_for(f.seeded.tenant);
}

async fn project_with_card(f: &arch::Fixture, name: &str) -> (String, Value) {
    seed_cards(f).await;
    let project = arch::project(&f.running, "delivery").await;
    let view = arch::ok(&f.running, "projects.get", json!({ "id": project }), None).await;
    let board_id = text(&view["boards"][0], "id");
    let board = arch::ok(&f.running, "boards.get", json!({ "id": board_id }), None).await;
    let lane = board["lists"]
        .as_array()
        .expect("boards.get lists")
        .iter()
        .find(|row| row["list"]["kind"] == "active")
        .unwrap_or_else(|| panic!("no active lane in {board}"));
    let card = arch::created(
        &f.running,
        "cards.create",
        json!({
            "board_id": board_id,
            "list_id": text(&lane["list"], "id"),
            "name": name,
            "card_type_code": "feature",
        }),
        None,
    )
    .await;
    (project, card)
}

async fn model(f: &arch::Fixture, title: &str) -> String {
    let created = arch::created(
        &f.running,
        "models.create",
        json!({
            "title": title,
            "language": "archimate",
            "language_version": "3.2",
            "description": "PR-ARCH-04 target model",
        }),
        None,
    )
    .await;
    text(&created, "id")
}

async fn element(f: &arch::Fixture, model_id: &str, kind: &str, name: &str) -> String {
    let created = arch::created(
        &f.running,
        "model_elements.create",
        json!({ "model_id": model_id, "kind": kind, "name": name }),
        None,
    )
    .await;
    text(&created, "id")
}

async fn as_is_gaps(f: &arch::Fixture, project: &str) -> Value {
    let artifact_type_id = arch::type_id(&f.running, "gap_analysis").await;
    let mut extra =
        arch::artifact_extra(f, project, "gap_analysis", "matrix", artifact_type_id).await;
    extra["entries"] = json!([
        {
            "axis_a": "ASIS-GAP-1",
            "axis_b": "P1",
            "value": { "gap": "capability has no serving service", "severity": "P1" },
            "position": 0
        }
    ]);
    arch::artifact(&f.running, "e", "hld", "matrix", "as-is-gaps", extra).await
}

/// proc-PR-ARCH-04-1 — the as-is gaps and target scope are loaded.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn load_gaps_and_target() {
    let f = arch::fixture().await;
    arch::seed_standard(&f).await;
    let (project, _card) = project_with_card(&f, "PR-ARCH-04 target card").await;
    let gaps = as_is_gaps(&f, &project).await;
    let gaps_id = arch::id_of(&gaps);

    let listed = arch::ok(
        &f.running,
        "architecture.artifacts_list",
        json!({ "project_id": project }),
        None,
    )
    .await;
    assert!(
        listed["items"]
            .as_array()
            .expect("artifacts_list items")
            .iter()
            .any(|row| row["id"] == gaps_id.as_str()),
        "the as-is gaps are loaded from the repository: {listed}"
    );

    let model_id = model(&f, "Future-state target model").await;
    let target = element(&f, &model_id, "capability", "Target capability").await;
    assert!(!target.is_empty());

    let project_view = arch::ok(&f.running, "projects.get", json!({ "id": project }), None).await;
    assert_eq!(text(&project_view["project"], "id"), project);
}

/// proc-PR-ARCH-04-2 — every target element and gap mapping is written.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn write_target_and_links() {
    let f = arch::fixture().await;
    arch::seed_standard(&f).await;
    let (project, _card) = project_with_card(&f, "PR-ARCH-04 link card").await;
    let gaps = as_is_gaps(&f, &project).await;
    let gaps_id = arch::id_of(&gaps);

    let model_id = model(&f, "Target model with links").await;
    let target_capability = element(&f, &model_id, "capability", "Target capability").await;
    let target_resource = element(&f, &model_id, "resource", "Target resource").await;
    let relationship = arch::created(
        &f.running,
        "model_relationships.create",
        json!({
            "model_id": model_id,
            "kind": "assignment",
            "source_id": target_resource,
            "target_id": target_capability,
        }),
        None,
    )
    .await;
    assert_eq!(text(&relationship, "kind"), "assignment");

    let artifact_type_id = arch::type_id(&f.running, "gap_analysis").await;
    let mut extra =
        arch::artifact_extra(&f, &project, "gap_analysis", "matrix", artifact_type_id).await;
    extra["entries"] = json!([
        {
            "axis_a": "GAP-1",
            "axis_b": "target",
            "value": {
                "gap": "ASIS-GAP-1",
                "target": target_capability,
                "project": project,
                "tranche": "T4",
                "evidence": "target model element"
            },
            "position": 0
        },
        {
            "axis_a": "GAP-2",
            "axis_b": "none_named",
            "value": {
                "gap": "unassigned gap",
                "target": "to_measure",
                "project": null,
                "escalation": "positions.escalate_for",
                "evidence": "no delivering project"
            },
            "position": 1
        }
    ]);
    let target = arch::artifact(
        &f.running,
        "e",
        "hld",
        "matrix",
        "gap-closure-matrix",
        extra,
    )
    .await;
    let target_id = arch::id_of(&target);
    let entries = arch::ok(
        &f.running,
        "architecture.artifacts_entries",
        json!({ "id": target_id }),
        None,
    )
    .await;
    let rows = entries["items"].as_array().expect("gap closure entries");
    assert_eq!(rows.len(), 2, "{entries}");
    assert!(
        rows.iter().all(|row| {
            row["value"]["target"].is_string()
                && (row["value"]["project"].is_string() || row["value"]["escalation"].is_string())
        }),
        "each gap has a target and a project or an explicit escalation: {entries}"
    );

    let link = arch::ok(
        &f.running,
        "architecture.artifacts_link",
        json!({
            "from_artifact_id": target_id,
            "to_artifact_id": gaps_id,
            "kind": "realization",
        }),
        None,
    )
    .await;
    assert_eq!(text(&link, "kind"), "realization");
    let project_view = arch::ok(&f.running, "projects.get", json!({ "id": project }), None).await;
    assert_eq!(text(&project_view["project"], "id"), project);
}

/// proc-PR-ARCH-04-3 — the layering check and the contract decision run.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn layering_and_contract() {
    let f = arch::fixture().await;
    arch::seed_standard(&f).await;
    let (project, _card) = project_with_card(&f, "PR-ARCH-04 contract card").await;
    as_is_gaps(&f, &project).await;

    let model_id = model(&f, "Layered target model").await;
    let capability = element(&f, &model_id, "capability", "Target capability").await;
    let resource = element(&f, &model_id, "resource", "Target resource").await;
    arch::created(
        &f.running,
        "model_relationships.create",
        json!({
            "model_id": model_id,
            "kind": "realization",
            "source_id": resource,
            "target_id": capability,
        }),
        None,
    )
    .await;
    let completeness = arch::ok(
        &f.running,
        "models.completeness",
        json!({ "model_id": model_id }),
        None,
    )
    .await;
    assert_eq!(
        completeness["isolated"].as_i64(),
        Some(0),
        "no element is orphaned: {completeness}"
    );
    let gaps = arch::ok(
        &f.running,
        "models.gaps",
        json!({ "model_id": model_id }),
        None,
    )
    .await;
    assert!(gaps["gaps"].is_array(), "{gaps}");

    let requested = arch::request_contract(&f.running, &project, "delivery_contract", "f").await;
    let contract_id = arch::id_of(&requested);
    assert_eq!(text(&requested, "status"), "draft", "{requested}");
    let approved = arch::approve_contract(&f, &contract_id).await;
    assert_eq!(text(&approved, "status"), "live", "{approved}");
    assert_ne!(
        text(&approved, "requested_by"),
        text(&approved, "approved_by"),
        "the contract is decided by a distinct holder: {approved}"
    );
    assert!(
        approved["approval_id"].is_string(),
        "one contract decision is recorded: {approved}"
    );
}

/// proc-PR-ARCH-04-4 — a distinct approver approves the target artefact.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn approval_records_the_approver() {
    let f = arch::fixture().await;
    arch::seed_standard(&f).await;
    let (project, _card) = project_with_card(&f, "PR-ARCH-04 approval card").await;
    let gaps = as_is_gaps(&f, &project).await;
    let gaps_id = arch::id_of(&gaps);
    let _contract = arch::live_contract(&f, &project, "delivery_contract", "f").await;

    let artifact_type_id = arch::type_id(&f.running, "requirements_catalog").await;
    let target = arch::artifact(
        &f.running,
        "a",
        "psa",
        "catalog",
        "target-architecture",
        arch::artifact_extra(
            &f,
            &project,
            "requirements_catalog",
            "catalog",
            artifact_type_id,
        )
        .await,
    )
    .await;
    let target_id = arch::id_of(&target);
    arch::ok(
        &f.running,
        "architecture.artifacts_link",
        json!({
            "from_artifact_id": target_id,
            "to_artifact_id": gaps_id,
            "kind": "realization",
        }),
        None,
    )
    .await;

    let version = target["version"].as_i64().unwrap_or(1);
    let (status, approved) = arch::call_as(
        &f.running,
        support::REVIEWER,
        "architecture.artifacts_approve",
        json!({ "id": target_id }),
        Some(&format!("\"{version}\"")),
    )
    .await;
    assert_eq!(status, 200, "the distinct approver approves: {approved}");
    assert_eq!(text(&approved, "status"), "approved");
    let reviewer = support::reviewer_id(&f.pg).await.to_string();
    assert_eq!(text(&approved, "reviewer_id"), reviewer, "{approved}");
    assert_ne!(
        text(&approved, "author_id"),
        text(&approved, "reviewer_id"),
        "the target artefact names a different holder: {approved}"
    );
}
