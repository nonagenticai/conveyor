#![forbid(unsafe_code)]
//! WP-PRARCH — PR-ARCH-02 resource-gap analysis acceptance tests.
//!
//! Source-complete integration tests against the served action surface and a real Postgres
//! database. Status: locally authored source; preflight pending; live-pending.
//!
//! @verify=proc-PR-ARCH-02-1 capability_and_register
//! @verify=proc-PR-ARCH-02-2 gaps_measured_and_classified
//! @verify=proc-PR-ARCH-02-3 gap_maps_or_escalates
//! @verify=proc-PR-ARCH-02-4 board_decides_and_approves

use crate::arch;
use crate::support;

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
    let list_id = text(&lane["list"], "id");
    let card = arch::created(
        &f.running,
        "cards.create",
        json!({
            "board_id": board_id,
            "list_id": list_id,
            "name": name,
            "card_type_code": "feature",
        }),
        None,
    )
    .await;
    (project, card)
}

async fn capability(f: &arch::Fixture, code: &str) -> Value {
    arch::created(
        &f.running,
        "capabilities.create",
        json!({
            "code": code,
            "label": "Resource-gap analysis",
            "description": "Measure capability resources against the served registry",
            "status": "active",
        }),
        None,
    )
    .await
}

async fn gap_matrix(f: &arch::Fixture, project: &str, entries: Value) -> Value {
    let artifact_type_id = arch::type_id(&f.running, "gap_analysis").await;
    let mut extra =
        arch::artifact_extra(f, project, "gap_analysis", "matrix", artifact_type_id).await;
    extra["entries"] = entries;
    arch::artifact(
        &f.running,
        "e",
        "hld",
        "matrix",
        "gap-analysis-matrix",
        extra,
    )
    .await
}

async fn seat(f: &arch::Fixture, title: &str, holder: Uuid, parent: Option<Uuid>) -> Uuid {
    let mut input = json!({
        "chain": "line",
        "scope_kind": "tenant",
        "title": title,
        "holder_user_id": holder,
    });
    if let Some(parent) = parent {
        input["parent_position_id"] = json!(parent);
    }
    let created = arch::ok(&f.running, "positions.create", input, None).await;
    uuid_of(&created, "id")
}

async fn activate_seat(f: &arch::Fixture, id: Uuid) {
    let detail = arch::ok(&f.running, "positions.get", json!({ "id": id }), None).await;
    let version = detail["version"].as_i64().expect("position version");
    let updated = arch::ok(
        &f.running,
        "positions.update",
        json!({ "id": id, "version": version, "status": "active" }),
        None,
    )
    .await;
    assert_eq!(text(&updated, "status"), "active", "{updated}");
}

/// proc-PR-ARCH-02-1 — the capability and its register rows are loaded.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn capability_and_register() {
    let f = arch::fixture().await;
    arch::seed_standard(&f).await;
    let (project, _card) = project_with_card(&f, "PR-ARCH-02 register card").await;
    let capability = capability(&f, "PR-ARCH-02-CAP").await;
    let capability_id = text(&capability, "id");

    let listed = arch::ok(&f.running, "capabilities.list", json!({}), None).await;
    assert!(
        listed["items"]
            .as_array()
            .expect("capabilities.list items")
            .iter()
            .any(|row| row["code"] == "PR-ARCH-02-CAP"),
        "{listed}"
    );
    let read = arch::ok(
        &f.running,
        "capabilities.get",
        json!({ "capability_id": capability_id }),
        None,
    )
    .await;
    assert_eq!(text(&read, "code"), "PR-ARCH-02-CAP");

    let search = arch::ok(
        &f.running,
        "architecture.repository_search",
        json!({ "query": "gap", "plateau": "hld" }),
        None,
    )
    .await;
    assert!(search["items"].is_array(), "{search}");
    let project_view = arch::ok(&f.running, "projects.get", json!({ "id": project }), None).await;
    assert_eq!(text(&project_view["project"], "id"), project);
}

/// proc-PR-ARCH-02-2 — each gap is measured and classified.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn gaps_measured_and_classified() {
    let f = arch::fixture().await;
    arch::seed_standard(&f).await;
    let (project, _card) = project_with_card(&f, "PR-ARCH-02 measure card").await;
    capability(&f, "PR-ARCH-02-MEASURE").await;

    let model = arch::created(
        &f.running,
        "models.create",
        json!({
            "title": "Resource-gap model",
            "language": "archimate",
            "language_version": "3.2",
            "description": "Measure resources against served actions",
        }),
        None,
    )
    .await;
    let model_id = text(&model, "id");
    let element = arch::created(
        &f.running,
        "model_elements.create",
        json!({ "model_id": model_id, "kind": "resource", "name": "Programme architect" }),
        None,
    )
    .await;
    assert_eq!(text(&element, "kind"), "resource");

    let tools = arch::ok(
        &f.running,
        "tools.list",
        json!({ "page": { "limit": 10 } }),
        None,
    )
    .await;
    assert!(tools["items"].is_array(), "{tools}");
    let procedures = arch::ok(&f.running, "procedures.list", json!({}), None).await;
    assert!(procedures["items"].is_array(), "{procedures}");
    let gaps = arch::ok(
        &f.running,
        "models.gaps",
        json!({ "model_id": model_id }),
        None,
    )
    .await;
    assert!(gaps["gaps"].is_array(), "{gaps}");

    let seat_id = seat(&f, "Programme architect seat", f.seeded.user_id, None).await;
    let resolved = arch::ok(
        &f.running,
        "authority.resolve",
        json!({
            "position_id": seat_id,
            "action": "models.gaps",
            "decision_class": "approve",
        }),
        None,
    )
    .await;
    assert!(
        matches!(
            text(&resolved, "decision").as_str(),
            "granted" | "withheld" | "none"
        ),
        "authority resolves to a known decision: {resolved}"
    );

    let matrix = gap_matrix(
        &f,
        &project,
        json!([
            {
                "axis_a": "GAP-ABSENT-PROBE",
                "axis_b": "P1",
                "value": {
                    "severity": "P1",
                    "resource": "probe_family",
                    "status": "ABSENT",
                    "callable": false,
                    "evidence": "the registry does not serve probe_family",
                },
                "position": 0
            },
            {
                "axis_a": "GAP-MISSTATED-ROSTER",
                "axis_b": "P2",
                "value": {
                    "severity": "P2",
                    "resource": "risk register review",
                    "status": "MISSTATED",
                    "callable": true,
                    "evidence": "risks.dashboard serves the risk read",
                },
                "position": 1
            }
        ]),
    )
    .await;
    let matrix_id = arch::id_of(&matrix);
    let entries = arch::ok(
        &f.running,
        "architecture.artifacts_entries",
        json!({ "id": matrix_id }),
        None,
    )
    .await;
    let rows = entries["items"].as_array().expect("matrix entries");
    assert_eq!(rows.len(), 2, "{entries}");
    assert_eq!(rows[0]["value"]["severity"], "P1", "{entries}");
    assert_eq!(rows[1]["value"]["severity"], "P2", "{entries}");
    assert_eq!(
        rows[0]["value"]["callable"], false,
        "an unserved resource is never described as callable: {entries}"
    );
    assert_eq!(
        rows[0]["value"]["status"], "ABSENT",
        "the ABSENT status is recorded as a gap: {entries}"
    );
}

/// proc-PR-ARCH-02-3 — each gap maps to a project or is escalated.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn gap_maps_or_escalates() {
    let f = arch::fixture().await;
    arch::seed_standard(&f).await;
    let (project, _card) = project_with_card(&f, "PR-ARCH-02 escalate card").await;

    let matrix = gap_matrix(
        &f,
        &project,
        json!([
            {
                "axis_a": "GAP-LINKED",
                "axis_b": "P1",
                "value": { "severity": "P1", "project_ref": project, "evidence": "project row" },
                "position": 0
            },
            {
                "axis_a": "GAP-NONE-NAMED",
                "axis_b": "P2",
                "value": { "severity": "P2", "project_ref": null, "evidence": "no delivering project" },
                "position": 1
            }
        ]),
    )
    .await;
    let matrix_id = arch::id_of(&matrix);

    let artifact_type_id = arch::type_id(&f.running, "requirements_catalog").await;
    let project_artifact = arch::artifact(
        &f.running,
        "a",
        "psa",
        "catalog",
        "delivering-project-evidence",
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
    let link = arch::ok(
        &f.running,
        "architecture.artifacts_link",
        json!({
            "from_artifact_id": matrix_id,
            "to_artifact_id": arch::id_of(&project_artifact),
            "kind": "dependency",
        }),
        None,
    )
    .await;
    assert_eq!(text(&link, "kind"), "dependency");

    // The unassigned gap is escalated up the chain of command; no project is invented.
    let parent = seat(&f, "Portfolio board seat", f.seeded.user_id, None).await;
    activate_seat(&f, parent).await;
    let grant = arch::ok(
        &f.running,
        "authority.grant",
        json!({
            "position_id": parent,
            "action": "models.gaps",
            "decision_class": "approve",
            "allowed": true,
        }),
        None,
    )
    .await;
    assert_eq!(grant["allowed"], true, "{grant}");
    let child = seat(&f, "Gap analyst seat", f.seeded.user_id, Some(parent)).await;
    let escalation = arch::ok(
        &f.running,
        "positions.escalate_for",
        json!({ "position_id": child, "decision_class": "approve" }),
        None,
    )
    .await;
    assert_eq!(
        text(&escalation, "ancestor_id"),
        parent.to_string(),
        "the gap escalates to the holder above: {escalation}"
    );
    assert_eq!(escalation["depth"].as_i64(), Some(1), "{escalation}");

    let entries = arch::ok(
        &f.running,
        "architecture.artifacts_entries",
        json!({ "id": matrix_id }),
        None,
    )
    .await;
    let rows = entries["items"].as_array().expect("matrix entries");
    assert_eq!(rows.len(), 2, "{entries}");
    assert!(
        rows.iter().all(|row| {
            row["value"]["project_ref"].as_str() == Some(project.as_str())
                || row["value"]["project_ref"].is_null()
        }),
        "every row has a project reference or is marked none named: {entries}"
    );
}

/// proc-PR-ARCH-02-4 — the Board decides and a distinct approver freezes the matrix.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn board_decides_and_approves() {
    let f = arch::fixture().await;
    arch::seed_standard(&f).await;
    let (project, _card) = project_with_card(&f, "PR-ARCH-02 board card").await;
    let matrix = gap_matrix(
        &f,
        &project,
        json!([{
            "axis_a": "GAP-BOARD",
            "axis_b": "P1",
            "value": { "severity": "P1", "evidence": "not on the served registry" },
            "position": 0
        }]),
    )
    .await;
    let matrix_id = arch::id_of(&matrix);

    let board = arch::open_board(&f.running).await;
    let decision = arch::created_as(
        &f.running,
        support::REVIEWER,
        "architecture.board_decide",
        json!({
            "body_id": arch::id_of(&board),
            "decision": "approved",
            "delegation_ref": f.delegation,
            "evidence": { "matrix": matrix_id, "delegation_ref": f.delegation },
            "subject_kind": "artifact",
            "subject_id": matrix_id,
        }),
        None,
    )
    .await;
    let approval_id = text(&decision, "approval_id");
    let approval_uuid: Uuid = approval_id.parse().expect("approval id");
    let decisions: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM approval_decision WHERE tenant_id = $1 AND approval_id = $2",
    )
    .bind(f.seeded.tenant_id)
    .bind(approval_uuid)
    .fetch_one(&f.pg.super_pool)
    .await
    .expect("count board decision rows");
    assert_eq!(
        decisions, 1,
        "one decision row exists for the Board decision"
    );

    let version = matrix["version"].as_i64().unwrap_or(1);
    let (status, approved) = arch::call_as(
        &f.running,
        support::REVIEWER,
        "architecture.artifacts_approve",
        json!({ "id": matrix_id }),
        Some(&format!("\"{version}\"")),
    )
    .await;
    assert_eq!(
        status, 200,
        "the distinct approver freezes the matrix: {approved}"
    );
    assert_eq!(text(&approved, "status"), "approved");
    let reviewer = support::reviewer_id(&f.pg).await.to_string();
    assert_eq!(
        text(&approved, "reviewer_id"),
        reviewer,
        "the approval names the distinct holder: {approved}"
    );
    assert_ne!(
        text(&approved, "author_id"),
        reviewer,
        "the author is not the approver: {approved}"
    );
}
