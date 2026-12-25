#![forbid(unsafe_code)]
//! WP-PRARCH — PR-ARCH-07 service catalogue and service BDD acceptance tests.
//!
//! Source-complete integration tests against the served action surface and a real Postgres
//! database. Status: locally authored source; preflight pending; live-pending.
//!
//! @verify=proc-PR-ARCH-07-1 service_rows
//! @verify=proc-PR-ARCH-07-2 one_family_per_service
//! @verify=proc-PR-ARCH-07-3 spec_and_readiness
//! @verify=proc-PR-ARCH-07-4 contract_and_approval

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

struct CardContext {
    project: String,
    card: Value,
}

async fn project_with_card(f: &arch::Fixture, name: &str) -> CardContext {
    seed_cards(f).await;
    let project = arch::project(&f.running, "delivery").await;
    let card = card_on(f, &project, name).await;
    CardContext { project, card }
}

async fn card_on(f: &arch::Fixture, project: &str, name: &str) -> Value {
    let view = arch::ok(&f.running, "projects.get", json!({ "id": project }), None).await;
    let board_id = text(&view["boards"][0], "id");
    let board = arch::ok(&f.running, "boards.get", json!({ "id": board_id }), None).await;
    let lane = board["lists"]
        .as_array()
        .expect("boards.get lists")
        .iter()
        .find(|row| row["list"]["kind"] == "active")
        .unwrap_or_else(|| panic!("no active lane in {board}"));
    arch::created(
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
    .await
}

async fn capability(f: &arch::Fixture, code: &str) -> Value {
    arch::created(
        &f.running,
        "capabilities.create",
        json!({
            "code": code,
            "label": "Service catalogue and service BDD",
            "description": "Draft service rows and one service contract",
            "status": "active",
        }),
        None,
    )
    .await
}

async fn service_catalogue(f: &arch::Fixture, project: &str, entries: Value) -> Value {
    let artifact_type_id = arch::type_id(&f.running, "requirements_catalog").await;
    let mut extra = arch::artifact_extra(
        f,
        project,
        "requirements_catalog",
        "catalog",
        artifact_type_id,
    )
    .await;
    extra["entries"] = entries;
    arch::artifact(
        &f.running,
        "a",
        "psa",
        "catalog",
        "service-catalogue",
        extra,
    )
    .await
}

fn ready_dor() -> Value {
    json!({
        "independent": { "met": true, "evidence": "no blocked-by link" },
        "negotiable": { "met": true, "evidence": "outcome fixed; approach settled at delivery" },
        "valuable": { "met": true, "evidence": "the story's so-that names the benefit" },
        "estimable": { "met": true, "evidence": "baseline and every file are named" },
        "small": { "met": true, "evidence": "one service, one delivery card" },
        "testable": { "met": true, "evidence": "every scenario carries @verify" },
    })
}

/// proc-PR-ARCH-07-1 — the service rows are drafted from the capability model.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn service_rows() {
    let f = arch::fixture().await;
    arch::seed_standard(&f).await;
    let ctx = project_with_card(&f, "PR-ARCH-07 service card").await;
    let capability = capability(&f, "PR-ARCH-07-SERVICE-CAP").await;
    let capability_id = text(&capability, "id");

    let listed = arch::ok(&f.running, "capabilities.list", json!({}), None).await;
    assert!(
        listed["items"]
            .as_array()
            .expect("capabilities.list items")
            .iter()
            .any(|row| row["code"] == "PR-ARCH-07-SERVICE-CAP"),
        "{listed}"
    );
    let catalogue = service_catalogue(
        &f,
        &ctx.project,
        json!([
            {
                "axis_a": "BS-1",
                "axis_b": "business",
                "value": { "layer": "business", "name": "Capability delivery service" },
                "position": 0
            },
            {
                "axis_a": "AS-1",
                "axis_b": "application",
                "value": {
                    "layer": "application",
                    "business_service": "BS-1",
                    "provider": "conveyor-api",
                    "capability_id": capability_id,
                    "action_family": "capabilities"
                },
                "position": 1
            },
            {
                "axis_a": "TS-1",
                "axis_b": "technology",
                "value": { "layer": "technology", "service": "Postgres 19" },
                "position": 2
            }
        ]),
    )
    .await;
    let entries = arch::ok(
        &f.running,
        "architecture.artifacts_entries",
        json!({ "id": arch::id_of(&catalogue) }),
        None,
    )
    .await;
    let rows = entries["items"].as_array().expect("service rows");
    assert_eq!(rows.len(), 3, "{entries}");
    let application = rows
        .iter()
        .find(|row| row["axis_a"] == "AS-1")
        .expect("the application service row");
    assert_eq!(
        text(&application["value"], "business_service"),
        "BS-1",
        "every application service sits under one business service: {entries}"
    );
    assert_eq!(
        text(&application["value"], "provider"),
        "conveyor-api",
        "every application service names one provider: {entries}"
    );
    assert!(rows.iter().any(|row| row["axis_a"] == "BS-1"));
    assert!(rows.iter().any(|row| row["axis_a"] == "TS-1"));
}

/// proc-PR-ARCH-07-2 — each application service binds one action family.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn one_family_per_service() {
    let f = arch::fixture().await;
    arch::seed_standard(&f).await;
    let ctx = project_with_card(&f, "PR-ARCH-07 family card").await;
    capability(&f, "PR-ARCH-07-FAMILY-CAP").await;

    let tools = arch::ok(
        &f.running,
        "tools.list",
        json!({ "page": { "limit": 10 } }),
        None,
    )
    .await;
    let tool_rows = tools["items"].as_array().expect("tools.list items");
    assert!(
        !tool_rows
            .iter()
            .any(|row| row["toolkit"] == "service_absent"),
        "an ABSENT family writes no callable claim: {tools}"
    );
    let cap = arch::ok(
        &f.running,
        "capabilities.get",
        json!({ "code": "PR-ARCH-07-FAMILY-CAP" }),
        None,
    )
    .await;
    assert_eq!(text(&cap, "code"), "PR-ARCH-07-FAMILY-CAP");

    let catalogue = service_catalogue(
        &f,
        &ctx.project,
        json!([
            {
                "axis_a": "AS-ONE-FAMILY",
                "axis_b": "application",
                "value": {
                    "business_service": "BS-1",
                    "provider": "conveyor-api",
                    "action_family": "capabilities"
                },
                "position": 0
            },
            {
                "axis_a": "AS-ABSENT",
                "axis_b": "application",
                "value": {
                    "business_service": "BS-1",
                    "provider": "none-yet",
                    "action_families": ["service_absent"],
                    "status": "ABSENT",
                    "callable": false
                },
                "position": 1
            }
        ]),
    )
    .await;
    let catalogue_id = arch::id_of(&catalogue);
    let entries = arch::ok(
        &f.running,
        "architecture.artifacts_entries",
        json!({ "id": catalogue_id }),
        None,
    )
    .await;
    let rows = entries["items"].as_array().expect("service rows");
    for row in rows {
        let families = row["value"]["action_families"].as_array().map(Vec::len);
        let single = row["value"]["action_family"].is_string();
        assert!(
            families.is_none_or(|count| count == 1) && (families == Some(1) || single),
            "no service names two action families: {row}"
        );
    }
    let absent = rows
        .iter()
        .find(|row| row["axis_a"] == "AS-ABSENT")
        .expect("the ABSENT row");
    assert_eq!(text(&absent["value"], "status"), "ABSENT");
    assert_eq!(absent["value"]["callable"], false);

    let artifact_type_id = arch::type_id(&f.running, "gap_analysis").await;
    let capability_artifact = arch::artifact(
        &f.running,
        "e",
        "hld",
        "matrix",
        "capability-gap-evidence",
        arch::artifact_extra(&f, &ctx.project, "gap_analysis", "matrix", artifact_type_id).await,
    )
    .await;
    let link = arch::ok(
        &f.running,
        "architecture.artifacts_link",
        json!({
            "from_artifact_id": catalogue_id,
            "to_artifact_id": arch::id_of(&capability_artifact),
            "kind": "reuse",
        }),
        None,
    )
    .await;
    assert_eq!(text(&link, "kind"), "reuse");
}

/// proc-PR-ARCH-07-3 — the service spec carries a story and a verify per scenario.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn spec_and_readiness() {
    let f = arch::fixture().await;
    let ctx = project_with_card(&f, "PR-ARCH-07 spec card").await;
    let card_id = text(&ctx.card, "id");

    let spec = arch::ok(
        &f.running,
        "cards.spec_put",
        json!({
            "card_id": card_id,
            "story_persona": "a programme architect",
            "story_action": "a service carries its acceptance before delivery",
            "story_benefit": "the delivery card starts with a verifiable contract",
            "feature": concat!(
                "Feature: the service catalogue contract\n\n",
                "  @verify=SVC-1\n",
                "  Scenario: the service is delivered\n",
                "    Given a ready service contract\n",
                "    When its delivery card is created\n",
                "    Then its acceptance is verified\n",
            ),
            "dor": ready_dor(),
        }),
        None,
    )
    .await;
    assert_eq!(text(&spec["spec"], "card_id"), card_id, "{spec}");
    let ready = arch::ok(
        &f.running,
        "cards.spec_get",
        json!({ "card_id": card_id }),
        None,
    )
    .await;
    let scenarios = ready["scenarios"].as_array().expect("scenarios");
    assert_eq!(scenarios.len(), 1, "one story and one scenario: {ready}");
    assert_eq!(text(&scenarios[0], "verify"), "SVC-1", "{ready}");
    assert_eq!(
        ready["dod"].as_array().map(Vec::len),
        Some(1),
        "one derived DoD row per scenario: {ready}"
    );

    let refused_card = card_on(&f, &ctx.project, "PR-ARCH-07 missing verify card").await;
    let (status, refused) = arch::call(
        &f.running,
        "cards.spec_put",
        json!({
            "card_id": text(&refused_card, "id"),
            "story_persona": "a programme architect",
            "story_action": "an unverified scenario is refused",
            "story_benefit": "acceptance always names its verify id",
            "feature": concat!(
                "Feature: the service catalogue contract\n\n",
                "  Scenario: no verify tag\n",
                "    Given a scenario without @verify\n",
                "    When the spec is written\n",
                "    Then the write is refused\n",
            ),
            "dor": ready_dor(),
        }),
        None,
    )
    .await;
    assert_eq!(
        status, 422,
        "a scenario without @verify is refused: {refused}"
    );
    assert_eq!(
        text(&refused, "type"),
        "work_package_scenarios_missing",
        "{refused}"
    );
}

/// proc-PR-ARCH-07-4 — the contract and the catalogue are approved by a distinct holder.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn contract_and_approval() {
    let f = arch::fixture().await;
    arch::seed_standard(&f).await;
    let ctx = project_with_card(&f, "PR-ARCH-07 contract card").await;
    capability(&f, "PR-ARCH-07-CONTRACT-CAP").await;
    let catalogue = service_catalogue(
        &f,
        &ctx.project,
        json!([{
            "axis_a": "AS-CONTRACT",
            "axis_b": "application",
            "value": {
                "business_service": "BS-1",
                "provider": "conveyor-api",
                "action_family": "capabilities"
            },
            "position": 0
        }]),
    )
    .await;
    let catalogue_id = arch::id_of(&catalogue);

    let requested =
        arch::request_contract(&f.running, &ctx.project, "delivery_contract", "f").await;
    let contract_id = arch::id_of(&requested);
    let contract = arch::approve_contract(&f, &contract_id).await;
    assert_eq!(text(&contract, "status"), "live", "{contract}");
    assert_ne!(
        text(&contract, "requested_by"),
        text(&contract, "approved_by"),
        "the contract is approved by a distinct holder: {contract}"
    );

    let delivery_card = card_on(&f, &ctx.project, "PR-ARCH-07 delivery card").await;
    assert_eq!(text(&delivery_card, "card_type_code"), "feature");
    let version = catalogue["version"].as_i64().unwrap_or(1);
    let (status, approved) = arch::call_as(
        &f.running,
        support::REVIEWER,
        "architecture.artifacts_approve",
        json!({ "id": catalogue_id }),
        Some(&format!("\"{version}\"")),
    )
    .await;
    assert_eq!(status, 200, "the catalogue is approved: {approved}");
    assert_eq!(text(&approved, "status"), "approved");
    let reviewer = support::reviewer_id(&f.pg).await.to_string();
    assert_eq!(text(&approved, "reviewer_id"), reviewer, "{approved}");
    assert_eq!(
        text(&contract, "approved_by"),
        reviewer,
        "one contract approval and one artefact approval name the different holder: {contract}"
    );
    assert_ne!(
        text(&approved, "author_id"),
        text(&approved, "reviewer_id"),
        "{approved}"
    );
}
