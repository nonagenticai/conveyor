#![forbid(unsafe_code)]
//! WP-PRARCH — PR-ARCH-06 plateau planning acceptance tests.
//!
//! Source-complete integration tests against the served action surface and a real Postgres
//! database. Status: locally authored source; preflight pending; live-pending.
//!
//! @verify=proc-PR-ARCH-06-1 three_state_records
//! @verify=proc-PR-ARCH-06-2 plateaus_and_exit_evidence
//! @verify=proc-PR-ARCH-06-3 ratify_and_baseline
//! @verify=proc-PR-ARCH-06-4 link_and_publish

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

struct PlateauFixture {
    f: arch::Fixture,
    programme: Uuid,
    tranche: Uuid,
    project: String,
    card: Value,
}

async fn fixture() -> PlateauFixture {
    let f = arch::fixture().await;
    arch::seed_standard(&f).await;
    conveyor_store::seed::catalogue(&f.pg.owner)
        .await
        .expect("seed the card types and board template");
    conveyor_actions::board::matrix::clear_cache_for(f.seeded.tenant);

    let programme = arch::created(
        &f.running,
        "programmes.create",
        json!({ "name": "Plateau programme" }),
        None,
    )
    .await;
    let programme_id = uuid_of(&programme, "id");
    let tranche = arch::created(
        &f.running,
        "tranches.create",
        json!({
            "programme_id": programme_id,
            "number": 0,
            "name": "Plateau 0",
            "entry_criteria": [{ "criterion": "entry" }],
            "exit_criteria": [{ "criterion": "exit" }],
        }),
        None,
    )
    .await;
    let tranche_id = uuid_of(&tranche, "id");
    let project = arch::created(
        &f.running,
        "projects.create",
        json!({
            "title": "Plateau delivery",
            "project_type_code": "delivery",
            "programme_id": programme_id,
            "tranche_id": tranche_id,
        }),
        None,
    )
    .await;
    let project_id = text(&project, "id");
    let view = arch::ok(
        &f.running,
        "projects.get",
        json!({ "id": project_id }),
        None,
    )
    .await;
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
            "name": "PR-ARCH-06 plateau card",
            "card_type_code": "feature",
        }),
        None,
    )
    .await;
    PlateauFixture {
        f,
        programme: programme_id,
        tranche: tranche_id,
        project: project_id,
        card,
    }
}

async fn artifact_in(
    f: &arch::Fixture,
    project: &str,
    type_key: &str,
    kind: &str,
    title: &str,
    entries: Value,
) -> Value {
    let artifact_type_id = arch::type_id(&f.running, type_key).await;
    let mut extra = arch::artifact_extra(f, project, type_key, kind, artifact_type_id).await;
    extra["entries"] = entries;
    arch::artifact(&f.running, "e", "hld", kind, title, extra).await
}

/// proc-PR-ARCH-06-1 — the three state records are read.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn three_state_records() {
    let fx = fixture().await;
    let f = &fx.f;
    let as_is = artifact_in(
        f,
        &fx.project,
        "gap_analysis",
        "matrix",
        "as-is",
        json!([{ "axis_a": "AS-IS", "axis_b": "state", "value": "measured", "position": 0 }]),
    )
    .await;
    let target = artifact_in(
        f,
        &fx.project,
        "requirements_catalog",
        "catalog",
        "target-state",
        json!([{ "axis_a": "TARGET", "axis_b": "state", "value": "target", "position": 0 }]),
    )
    .await;
    let state = artifact_in(
        f,
        &fx.project,
        "gap_analysis",
        "matrix",
        "state-by-tranche",
        json!([{
            "axis_a": fx.project,
            "axis_b": "tranche-0",
            "value": { "state": "measured", "tranche": 0 },
            "position": 0
        }]),
    )
    .await;

    let listed = arch::ok(
        &f.running,
        "architecture.artifacts_list",
        json!({ "project_id": fx.project }),
        None,
    )
    .await;
    let rows = listed["items"].as_array().expect("artifacts_list items");
    for id in [
        arch::id_of(&as_is),
        arch::id_of(&target),
        arch::id_of(&state),
    ] {
        assert!(
            rows.iter().any(|row| row["id"] == id.as_str()),
            "the state record is named: {listed}"
        );
    }
    let tranches = arch::ok(
        &f.running,
        "tranches.list",
        json!({ "programme_id": fx.programme, "include_retired": false }),
        None,
    )
    .await;
    assert_eq!(
        tranches["items"].as_array().map(Vec::len),
        Some(1),
        "{tranches}"
    );
    let project = arch::ok(
        &f.running,
        "projects.get",
        json!({ "id": fx.project }),
        None,
    )
    .await;
    assert_eq!(text(&project["project"], "id"), fx.project);
    assert_eq!(text(&fx.card, "card_type_code"), "feature");
}

/// proc-PR-ARCH-06-2 — the plateaus and their exit evidence are defined and validated.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn plateaus_and_exit_evidence() {
    let fx = fixture().await;
    let f = &fx.f;
    let plateau = artifact_in(
        f,
        &fx.project,
        "gap_analysis",
        "matrix",
        "plateau-plan",
        json!([
            {
                "axis_a": "plateau-0",
                "axis_b": "owner",
                "value": {
                    "plateau": "plateau-0",
                    "exit_evidence": ["approved requirements catalog"],
                    "owns": ["requirements_catalog"]
                },
                "position": 0
            },
            {
                "axis_a": "plateau-1",
                "axis_b": "owner",
                "value": {
                    "plateau": "plateau-1",
                    "exit_evidence": ["approved migration plan"],
                    "owns": ["implementation_migration_plan"]
                },
                "position": 1
            }
        ]),
    )
    .await;
    let plateau_id = arch::id_of(&plateau);
    let entries = arch::ok(
        &f.running,
        "architecture.artifacts_entries",
        json!({ "id": plateau_id }),
        None,
    )
    .await;
    let rows = entries["items"].as_array().expect("plateau entries");
    assert_eq!(rows.len(), 2, "{entries}");
    for row in rows {
        assert!(
            row["value"]["exit_evidence"]
                .as_array()
                .is_some_and(|items| !items.is_empty()),
            "each plateau names its exit evidence: {row}"
        );
    }

    let model = arch::created(
        &f.running,
        "models.create",
        json!({
            "title": "Plateau model",
            "language": "archimate",
            "language_version": "3.2",
            "description": "Plateau grouping",
        }),
        None,
    )
    .await;
    let model_id = text(&model, "id");
    arch::created(
        &f.running,
        "model_elements.create",
        json!({ "model_id": model_id, "kind": "capability", "name": "Plateau capability" }),
        None,
    )
    .await;
    let validated = arch::created(
        &f.running,
        "models.validate",
        json!({ "id": model_id }),
        None,
    )
    .await;
    assert_eq!(text(&validated, "content_hash").len(), 64, "{validated}");
    let completeness = arch::ok(
        &f.running,
        "models.completeness",
        json!({ "model_id": model_id }),
        None,
    )
    .await;
    assert_eq!(completeness["elements"].as_i64(), Some(1), "{completeness}");
}

/// proc-PR-ARCH-06-3 — the grouping is ratified and the programme plateau is baselined.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn ratify_and_baseline() {
    let fx = fixture().await;
    let f = &fx.f;
    let plateau = artifact_in(
        f,
        &fx.project,
        "gap_analysis",
        "matrix",
        "plateau-plan",
        json!([{
            "axis_a": "plateau-0",
            "axis_b": "owner",
            "value": { "exit_evidence": ["approved requirements catalog"] },
            "position": 0
        }]),
    )
    .await;
    let plateau_id = arch::id_of(&plateau);

    let board = arch::open_board(&f.running).await;
    let decision = arch::created_as(
        &f.running,
        support::REVIEWER,
        "architecture.board_decide",
        json!({
            "body_id": arch::id_of(&board),
            "decision": "approved",
            "delegation_ref": f.delegation,
            "evidence": { "plateau": plateau_id, "delegation_ref": f.delegation },
            "subject_kind": "artifact",
            "subject_id": plateau_id,
        }),
        None,
    )
    .await;
    assert!(
        decision["approval_id"].is_string(),
        "one ratification is recorded: {decision}"
    );

    let baseline = arch::created(
        &f.running,
        "programmes.baseline",
        json!({ "programme_id": fx.programme, "kind": "management" }),
        None,
    )
    .await;
    let baseline_id = uuid_of(&baseline, "id");
    assert_eq!(text(&baseline, "programme_id"), fx.programme.to_string());
    assert!(
        baseline["approved_by"].is_null(),
        "a fresh baseline waits for its distinct approver: {baseline}"
    );
    let (status, approved) = arch::call_as(
        &f.running,
        support::REVIEWER,
        "programmes.baseline_approve",
        json!({ "baseline_id": baseline_id }),
        None,
    )
    .await;
    assert_eq!(
        status, 200,
        "the distinct approver signs the baseline: {approved}"
    );
    let reviewer = support::reviewer_id(&f.pg).await.to_string();
    assert_eq!(
        text(&approved, "approved_by"),
        reviewer,
        "the baseline names its approver: {approved}"
    );
    assert_eq!(text(&approved, "kind"), "management");
}

/// proc-PR-ARCH-06-4 — projects are linked and the roadmap is published.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn link_and_publish() {
    let fx = fixture().await;
    let f = &fx.f;
    let plateau = artifact_in(
        f,
        &fx.project,
        "gap_analysis",
        "matrix",
        "plateau-roadmap",
        json!([{
            "axis_a": fx.project,
            "axis_b": "plateau-0",
            "value": { "plateau": "plateau-0", "exit_evidence": ["approved requirements"] },
            "position": 0
        }]),
    )
    .await;
    let project_state = artifact_in(
        f,
        &fx.project,
        "requirements_catalog",
        "catalog",
        "project-plateau-state",
        json!([{
            "axis_a": fx.project,
            "axis_b": "current-plateau",
            "value": { "plateau": "plateau-0", "count": 1 },
            "position": 0
        }]),
    )
    .await;
    let link = arch::ok(
        &f.running,
        "architecture.artifacts_link",
        json!({
            "from_artifact_id": arch::id_of(&project_state),
            "to_artifact_id": arch::id_of(&plateau),
            "kind": "dependency",
        }),
        None,
    )
    .await;
    assert_eq!(text(&link, "kind"), "dependency");
    let project_view = arch::ok(
        &f.running,
        "projects.get",
        json!({ "id": fx.project }),
        None,
    )
    .await;
    assert_eq!(text(&project_view["project"], "id"), fx.project);

    let document = arch::created(
        &f.running,
        "documents.compose",
        json!({
            "title": "Plateau roadmap",
            "project_id": fx.project,
            "body": "# Plateau roadmap\n\nPlateau 0 closes on approved requirements.\n",
        }),
        None,
    )
    .await;
    let document_id = text(&document, "id");
    let version = document["version"].as_i64().expect("document version");
    let requested = arch::ok(
        &f.running,
        "documents.request_publish",
        json!({ "id": document_id }),
        Some(&format!("\"{version}\"")),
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
        "the roadmap is published: {published}"
    );
    let downloaded = arch::ok(
        &f.running,
        "documents.download",
        json!({ "id": document_id }),
        None,
    )
    .await;
    assert_eq!(
        text(&downloaded, "content_hash"),
        text(&published, "content_hash"),
        "the published hash matches the served bytes: {downloaded}"
    );
    let tranche: Option<Uuid> =
        sqlx::query_scalar("SELECT tranche_id FROM project WHERE tenant_id = $1 AND id = $2")
            .bind(f.seeded.tenant.as_uuid())
            .bind(fx.project.parse::<Uuid>().expect("a project id"))
            .fetch_one(&f.pg.super_pool)
            .await
            .expect("read the project's tranche");
    assert_eq!(
        tranche,
        Some(fx.tranche),
        "the linked project stays in the plateau's tranche"
    );
}
