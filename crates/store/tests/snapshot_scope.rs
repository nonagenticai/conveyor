//! The public snapshot is the TENANT'S PORTFOLIO (owner brief 2026-11-21, SPEC_V2 §5.1).
//!
//! Every programme-bound project is public. A standalone project is public only when it is a real
//! change initiative: status `active`/`paused` AND a board or a card. A standalone draft, or a
//! bare row with neither, is a session fixture — a proof, a scratch reproduction — and none of its
//! boards, cards, runs, approvals or comments may reach the public payload. This suite makes the
//! pack's data agree with that boundary.

use crate::common;

use conveyor_domain::{ListKind, TenantId};
use conveyor_store as store;
use rust_decimal::Decimal;
use serde_json::Value;
use uuid::Uuid;

struct Fixture {
    tenant: TenantId,
    bound_project: Uuid,
    bound_board: Uuid,
    bound_card: Uuid,
    bound_incident: Uuid,
    bound_run: Uuid,
    bound_approval: Uuid,
    initiative_project: Uuid,
    initiative_board: Uuid,
    initiative_card: Uuid,
    initiative_incident: Uuid,
    initiative_run: Uuid,
    initiative_approval: Uuid,
    draft_project: Uuid,
    draft_board: Uuid,
    draft_card: Uuid,
    draft_incident: Uuid,
    bare_project: Uuid,
}

/// One project with a board, a lane, a card, an incident, a run, an approval and a comment.
async fn project_tree(
    db: &common::TestDb,
    tenant: TenantId,
    programme: Option<Uuid>,
    status: Option<&str>,
    key: &str,
) -> (Uuid, Uuid, Uuid, Uuid, Uuid, Uuid) {
    let mut tx = store::begin_scoped(&db.owner, tenant)
        .await
        .expect("scoped tx");
    let mut new = store::project::NewProject::new(key, format!("Project {key}"));
    new.programme_id = programme;
    new.status = status.map(str::to_owned);
    let project = store::project::insert_project_tx(&mut tx, tenant, &new)
        .await
        .expect("insert the project");
    let board = store::board::insert_board_tx(
        &mut tx,
        tenant,
        &store::board::NewBoard::new(project.id, format!("Board {key}")),
    )
    .await
    .expect("insert the board");
    let lane = store::list::insert_list_tx(
        &mut tx,
        tenant,
        &store::list::NewList::new(board.id, "Active", Decimal::ZERO, ListKind::Active),
    )
    .await
    .expect("insert the lane");
    let card_type: Uuid = sqlx::query_scalar(
        "INSERT INTO card_type (tenant_id, code, label) VALUES ($1, 'development_chore', 'Chore')
         ON CONFLICT (tenant_id, code) DO UPDATE SET label = EXCLUDED.label RETURNING id",
    )
    .bind(tenant.as_uuid())
    .fetch_one(&mut *tx)
    .await
    .expect("upsert the card type");
    let card = store::card::insert_card_tx(
        &mut tx,
        tenant,
        &store::card::NewCard {
            list_id: lane.id,
            card_type_id: card_type,
            name: format!("Card {key}"),
            description: String::new(),
            position: Decimal::ZERO,
            parent_card_id: None,
            due_at: None,
            start_at: None,
            assignee_id: None,
            created_by: None,
            job_binding_id: None,
            feature_id: None,
            meta: serde_json::json!({}),
        },
    )
    .await
    .expect("insert the card");
    let run = store::run::insert_run_tx(
        &mut tx,
        tenant,
        &store::run::NewRun::new(project.id, Some(card.id)),
    )
    .await
    .expect("insert the run");
    let mut approval = store::approval::NewApproval::new("scope.test", "human_approval");
    approval.card_id = Some(card.id);
    approval.project_id = Some(project.id);
    let approval = store::approval::insert_approval_tx(&mut tx, tenant, &approval)
        .await
        .expect("insert the approval");
    store::comment::insert_comment_tx(
        &mut tx,
        tenant,
        &store::comment::NewComment {
            card_id: card.id,
            author_id: None,
            body: format!("comment on {key}"),
        },
    )
    .await
    .expect("insert the comment");
    // The T7 incident: an ordinary `incident` card whose meta carries the record, with a
    // published runbook procedure and a postmortem governed asset linked by id. The snapshot
    // must expose the named keys and the two titles, never the narrative/evidence text.
    let incident_type: Uuid = sqlx::query_scalar(
        "INSERT INTO card_type (tenant_id, code, label) VALUES ($1, 'incident', 'Incident')
         ON CONFLICT (tenant_id, code) DO UPDATE SET label = EXCLUDED.label RETURNING id",
    )
    .bind(tenant.as_uuid())
    .fetch_one(&mut *tx)
    .await
    .expect("upsert the incident card type");
    let runbook: Uuid = sqlx::query_scalar(
        "INSERT INTO procedure (tenant_id, key, title, status)
         VALUES ($1, $2, 'Crash-loop runbook', 'published') RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(format!("crash-loop-{key}"))
    .fetch_one(&mut *tx)
    .await
    .expect("insert the runbook procedure");
    let postmortem: Uuid = sqlx::query_scalar(
        "INSERT INTO governed_asset (tenant_id, kind, key, title, project_id)
         VALUES ($1, 'postmortem', $2, 'Postmortem: crash loop', $3) RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(format!("incident-{key}"))
    .bind(project.id)
    .fetch_one(&mut *tx)
    .await
    .expect("insert the postmortem asset");
    let incident = store::card::insert_card_tx(
        &mut tx,
        tenant,
        &store::card::NewCard {
            list_id: lane.id,
            card_type_id: incident_type,
            name: format!("Incident {key}"),
            description: String::new(),
            position: Decimal::ZERO,
            parent_card_id: None,
            due_at: None,
            start_at: None,
            assignee_id: None,
            created_by: None,
            job_binding_id: None,
            feature_id: None,
            meta: serde_json::json!({
                "service": "conveyor",
                "severity": "sev2",
                "detected_at": "2026-11-20T00:00:00Z",
                "triaged_at": "2026-11-20T00:01:00Z",
                "mitigated_at": "2026-11-20T00:02:00Z",
                "resolved_at": "2026-11-20T00:03:00Z",
                "runbook_procedure_id": runbook.to_string(),
                "postmortem_asset_id": postmortem.to_string(),
                "triage_narrative": "operator text that must not be public",
            }),
        },
    )
    .await
    .expect("insert the incident");
    tx.commit().await.expect("commit the fixture");
    (
        project.id,
        board.id,
        card.id,
        incident.id,
        run.id,
        approval.id,
    )
}

async fn fixture() -> (common::TestDb, Fixture) {
    let db = common::TestDb::fresh().await;
    let tenant_id: Uuid = sqlx::query_scalar(
        "INSERT INTO tenant (slug, name) VALUES ('scope-a', 'Scope A') RETURNING id",
    )
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the tenant");
    let tenant = TenantId::from_uuid(tenant_id).expect("non-nil tenant");
    let programme: Uuid = sqlx::query_scalar(
        "INSERT INTO programme (tenant_id, name) VALUES ($1, 'Scope programme') RETURNING id",
    )
    .bind(tenant_id)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the programme");

    let (bound_project, bound_board, bound_card, bound_incident, bound_run, bound_approval) =
        project_tree(&db, tenant, Some(programme), None, "BOUND").await;
    let (
        initiative_project,
        initiative_board,
        initiative_card,
        initiative_incident,
        initiative_run,
        initiative_approval,
    ) = project_tree(&db, tenant, None, None, "INITIATIVE").await;
    // A standalone draft with a board and a card: work exists, but a draft is not portfolio work.
    let (draft_project, draft_board, draft_card, draft_incident, _draft_run, _draft_approval) =
        project_tree(&db, tenant, None, Some("draft"), "DRAFT").await;
    // A standalone active project with neither a board nor a card: a bare row, not an initiative.
    let bare_project = {
        let mut tx = store::begin_scoped(&db.owner, tenant)
            .await
            .expect("scoped tx");
        let bare = store::project::insert_project_tx(
            &mut tx,
            tenant,
            &store::project::NewProject::new("BARE", "Project BARE"),
        )
        .await
        .expect("insert the bare project");
        tx.commit().await.expect("commit the bare project");
        bare.id
    };
    // #1191: the initiative's card carries a work-package spec — the story, a Gherkin feature
    // with a `@verify` scenario and the six INVEST criteria — so the public pack can carry it.
    // The bound and incident cards stay spec-less: a card with no spec must publish none.
    {
        let mut tx = store::begin_scoped(&db.owner, tenant)
            .await
            .expect("scoped tx");
        store::work_package_spec::upsert_tx(
            &mut tx,
            tenant,
            initiative_card,
            &store::work_package_spec::NewWorkPackageSpec {
                story_persona: "a programme owner".to_owned(),
                story_action: "read the work package's spec".to_owned(),
                story_benefit: "the public record shows the delivery standard".to_owned(),
                feature: SPEC_FEATURE.to_owned(),
                dor: serde_json::json!({
                    "independent": {"met": true, "evidence": "no dependency"},
                    "negotiable": {"met": true, "evidence": "the layout settles at delivery"},
                    "valuable": {"met": true, "evidence": "the gap is the missing panel; the story's so-that names the benefit"},
                    "estimable": {"met": true, "evidence": "the baseline and files are named"},
                    "small": {"met": true, "evidence": "one card, one projection"},
                    "testable": {"met": true, "evidence": "@verify=SPEC.1"},
                }),
            },
        )
        .await
        .expect("insert the work-package spec");
        tx.commit().await.expect("commit the spec");
    }
    (
        db,
        Fixture {
            tenant,
            bound_project,
            bound_board,
            bound_card,
            bound_incident,
            bound_run,
            bound_approval,
            initiative_project,
            initiative_board,
            initiative_card,
            initiative_incident,
            initiative_run,
            initiative_approval,
            draft_project,
            draft_board,
            draft_card,
            draft_incident,
            bare_project,
        },
    )
}

async fn snapshot(db: &common::TestDb, tenant: TenantId) -> store::snapshot::SnapshotData {
    let mut tx = store::begin_scoped_read_only(&db.runtime, tenant)
        .await
        .expect("scoped read-only tx");
    let data = store::snapshot::snapshot_tx(&mut tx, tenant)
        .await
        .expect("the snapshot");
    tx.rollback().await.expect("roll back the read");
    data
}

fn ids(section: &Value) -> Vec<String> {
    section
        .as_array()
        .expect("a section array")
        .iter()
        .filter_map(|row| row.get("id").and_then(Value::as_str).map(str::to_owned))
        .collect()
}

fn has(section: &Value, id: Uuid) -> bool {
    ids(section).iter().any(|row| row == &id.to_string())
}

#[tokio::test]
async fn the_public_snapshot_carries_programme_and_standalone_change_initiatives() {
    let (db, f) = fixture().await;
    let data = snapshot(&db, f.tenant).await;
    let work = &data.work;
    let projects = &data.programme["projects"];

    assert!(
        has(projects, f.bound_project),
        "a programme-bound project is public"
    );
    assert!(
        has(projects, f.initiative_project),
        "a standalone active project with a board is a change initiative"
    );
    assert!(
        !has(projects, f.draft_project),
        "a standalone draft is not portfolio work: {projects}"
    );
    assert!(
        !has(projects, f.bare_project),
        "a standalone project with no board or card is a fixture: {projects}"
    );

    for (name, section, id) in [
        ("boards", &work["boards"], f.initiative_board),
        ("cards", &work["cards"], f.initiative_card),
        ("runs", &work["runs"], f.initiative_run),
        ("approvals", &work["approvals"], f.initiative_approval),
    ] {
        assert!(
            has(section, id),
            "an initiative keeps its {name}: {section}"
        );
    }
    for (name, section, id) in [
        ("boards", &work["boards"], f.draft_board),
        ("cards", &work["cards"], f.draft_card),
    ] {
        assert!(
            !has(section, id),
            "a draft's {name} must not be public: {section}"
        );
    }
    // No row in any work section may name the draft project, its board, or the bare project.
    for section in [
        "boards",
        "lists",
        "cards",
        "runs",
        "run_steps",
        "approvals",
        "comments",
    ] {
        let text = work[section].to_string();
        assert!(
            !text.contains(&f.draft_project.to_string()),
            "{section} names the draft project"
        );
        assert!(
            !text.contains(&f.draft_board.to_string()),
            "{section} names the draft project's board"
        );
        assert!(
            !text.contains(&f.bare_project.to_string()),
            "{section} names the bare project"
        );
    }
    // The activity window follows the same boundary.
    let activity = work["project_activity"]
        .as_array()
        .expect("project_activity is an array");
    let names = |id: Uuid| {
        activity
            .iter()
            .any(|row| row["project_id"] == serde_json::json!(id.to_string()))
    };
    assert!(
        names(f.bound_project),
        "the bound project's window is public"
    );
    assert!(
        names(f.initiative_project),
        "the initiative's window is public"
    );
    assert!(
        !names(f.draft_project),
        "the draft project's window is not public"
    );
    assert!(
        !names(f.bare_project),
        "a bare project has no public window"
    );
}

#[tokio::test]
async fn a_bound_project_keeps_its_whole_work_tree() {
    let (db, f) = fixture().await;
    let data = snapshot(&db, f.tenant).await;
    let work = &data.work;
    for (name, section, id) in [
        ("boards", &work["boards"], f.bound_board),
        ("cards", &work["cards"], f.bound_card),
        ("runs", &work["runs"], f.bound_run),
        ("approvals", &work["approvals"], f.bound_approval),
    ] {
        assert!(
            has(section, id),
            "the filter must not drop a bound {name} row"
        );
    }
    let steps = work["run_steps"].as_array().expect("run_steps");
    assert!(
        steps.is_empty()
            || steps
                .iter()
                .any(|row| row.get("run_id") == Some(&serde_json::json!(f.bound_run))),
        "a bound run keeps its steps"
    );
    let comments = work["comments"].as_array().expect("comments");
    assert!(
        comments
            .iter()
            .any(|row| row.get("card_id") == Some(&serde_json::json!(f.bound_card))),
        "a bound card keeps its comments"
    );
}

/// The T7 incident record is a card; the `ops` section follows the portfolio boundary like the
/// work sections, and it carries the named lifecycle keys and the runbook/postmortem titles —
/// never the operator's narrative or evidence text (#434).
#[tokio::test]
async fn the_ops_section_carries_only_portfolio_incidents() {
    let (db, f) = fixture().await;
    let data = snapshot(&db, f.tenant).await;
    let incidents = &data.ops["incidents"];
    assert!(
        has(incidents, f.bound_incident),
        "the programme's own incident is public"
    );
    assert!(
        has(incidents, f.initiative_incident),
        "a change initiative's incident is public"
    );
    assert!(
        !has(incidents, f.draft_incident),
        "a draft project's incident is not portfolio work: {incidents}"
    );
    let row = incidents
        .as_array()
        .expect("incidents is an array")
        .iter()
        .find(|row| row["id"] == serde_json::json!(f.bound_incident.to_string()))
        .expect("the bound incident row");
    assert_eq!(row["service"], "conveyor");
    assert_eq!(row["severity"], "sev2");
    assert_eq!(row["runbook_key"], "crash-loop-BOUND");
    assert_eq!(row["runbook_title"], "Crash-loop runbook");
    assert_eq!(row["postmortem_title"], "Postmortem: crash loop");
    assert!(row["detected_at"].is_string());
    assert!(row["mitigated_at"].is_string());
    assert!(row["resolved_at"].is_string());
    let text = incidents.to_string();
    assert!(
        !text.contains("triage_narrative"),
        "the operator narrative key is not public"
    );
    assert!(
        !text.contains("operator text that must not be public"),
        "the operator narrative text leaked into the public section"
    );
}

/// A test row is not a programme project (v1-e2e-1). The marker is `meta.test_row = true`; the
/// two pre-marker e2e keys are named. The row is excluded from `projects` and its board/card
/// never reach the work sections; the exclusion is visible under `programme.test_projects`.
#[tokio::test]
async fn test_rows_are_excluded_and_listed() {
    let (db, f) = fixture().await;
    let (marked_project, marked_board, marked_card, ..) =
        project_tree(&db, f.tenant, None, Some("active"), "MARKED-TEST-ROW").await;
    {
        let mut tx = store::begin_scoped(&db.owner, f.tenant)
            .await
            .expect("scope");
        sqlx::query(
            "UPDATE project SET meta = jsonb_set(meta, '{test_row}', 'true') WHERE id = $1",
        )
        .bind(marked_project)
        .execute(&mut *tx)
        .await
        .expect("mark the row");
        tx.commit().await.expect("commit");
    }
    let (legacy_project, legacy_board, legacy_card, ..) = project_tree(
        &db,
        f.tenant,
        None,
        Some("active"),
        "AAA-UI-PROOF-285-2026-11-19T07-3-2",
    )
    .await;

    let data = snapshot(&db, f.tenant).await;
    let projects = &data.programme["projects"];
    assert!(
        !has(projects, marked_project),
        "a marked test row is not a programme project: {projects}"
    );
    assert!(
        !has(projects, legacy_project),
        "a legacy test key is not a programme project: {projects}"
    );
    let excluded = data.programme["test_projects"]
        .as_array()
        .expect("test_projects is an array");
    assert!(
        excluded.iter().any(|row| {
            row.get("key") == Some(&serde_json::json!("MARKED-TEST-ROW"))
                && row.get("reason") == Some(&serde_json::json!("meta.test_row is true"))
        }),
        "the marked row is listed with its reason: {excluded:?}"
    );
    assert!(
        excluded.iter().any(|row| {
            row.get("key") == Some(&serde_json::json!("AAA-UI-PROOF-285-2026-11-19T07-3-2"))
                && row.get("reason")
                    == Some(&serde_json::json!("a known pre-marker e2e project key"))
        }),
        "the legacy row is listed with its reason: {excluded:?}"
    );
    for (name, section, id) in [
        ("board", &data.work["boards"], marked_board),
        ("card", &data.work["cards"], marked_card),
        ("board", &data.work["boards"], legacy_board),
        ("card", &data.work["cards"], legacy_card),
    ] {
        assert!(
            !has(section, id),
            "the test row's {name} is not public: {section}"
        );
    }
}

/// @verify=benchmark-host-excluded @verify=benchmark-host-listed — The benchmark producer's
/// host project is test residue (#1705). Its key is the pre-marker form `benchmark-<uuid>`;
/// the row and its board/card stay out of the public pack, and the exclusion is visible under
/// `programme.test_projects`.
#[tokio::test]
async fn benchmark_host_is_excluded_and_listed() {
    let (db, f) = fixture().await;
    let key = "benchmark-01a24c7d-3f5a-791f-85f5-f3bf78dc3c43";
    let (project, board, card, ..) = project_tree(&db, f.tenant, None, Some("active"), key).await;

    let data = snapshot(&db, f.tenant).await;
    assert!(
        !has(&data.programme["projects"], project),
        "a benchmark host is not a programme project"
    );
    let excluded = data.programme["test_projects"]
        .as_array()
        .expect("test_projects is an array");
    assert!(
        excluded.iter().any(|row| {
            row.get("key") == Some(&serde_json::json!(key))
                && row.get("reason")
                    == Some(&serde_json::json!(
                        "the benchmark producer's pre-marker host project key"
                    ))
        }),
        "the benchmark host is listed with its reason: {excluded:?}"
    );
    for (name, section, id) in [
        ("board", &data.work["boards"], board),
        ("card", &data.work["cards"], card),
    ] {
        assert!(
            !has(section, id),
            "the benchmark host's {name} is not public: {section}"
        );
    }
}

/// §5.8 (conveyor#1099): the public work section carries each run's scenario plan and each
/// step's keys, so every client reads the same execution binding.
#[tokio::test]
async fn the_work_section_carries_the_scenario_binding() {
    let (db, f) = fixture().await;
    let mut tx = store::begin_scoped(&db.owner, f.tenant)
        .await
        .expect("scoped tx");
    store::run::set_run_plan_tx(
        &mut tx,
        f.tenant,
        f.bound_run,
        &["the-first-part".to_owned(), "the-second-part".to_owned()],
        Some(1),
    )
    .await
    .expect("pin the run's plan");
    let step: Uuid = sqlx::query_scalar(
        "INSERT INTO run_step (tenant_id, run_id, position, attempt, action, scenario_keys)
         VALUES ($1, $2, 1, 1, 'agent.run', $3) RETURNING id",
    )
    .bind(f.tenant.as_uuid())
    .bind(f.bound_run)
    .bind(vec!["the-first-part".to_owned()])
    .fetch_one(&mut *tx)
    .await
    .expect("insert a step");
    tx.commit().await.expect("commit");

    let data = snapshot(&db, f.tenant).await;
    let run = data.work["runs"]
        .as_array()
        .expect("runs")
        .iter()
        .find(|row| row.get("id") == Some(&serde_json::json!(f.bound_run)))
        .expect("the bound run is public");
    assert_eq!(
        run["scenario_keys"],
        serde_json::json!(["the-first-part", "the-second-part"]),
        "the run's plan reaches the public work section"
    );
    assert_eq!(
        run["work_package_spec_version"],
        serde_json::json!(1),
        "the run pins the spec version it started from"
    );
    let step_row = data.work["run_steps"]
        .as_array()
        .expect("run_steps")
        .iter()
        .find(|row| row.get("id") == Some(&serde_json::json!(step)))
        .expect("the step is public");
    assert_eq!(
        step_row["scenario_keys"],
        serde_json::json!(["the-first-part"]),
        "the step's keys reach the public work section"
    );
}

/// The authored feature the initiative card carries (#1191), with a docstring on its Given and a
/// data table on its Then so the served steps must carry both (conveyor#1694 C2).
const SPEC_FEATURE: &str = "Feature: the published spec

  @verify=SPEC.1
  Scenario: the spec is published
    Given a card with a spec
      \"\"\"
      the spec travels as authored
      \"\"\"
    When the snapshot is assembled
    Then the card row carries it
      | column | value |
      | kind   | then  |
";

/// The served snapshot's card spec carries each scenario step with its docstring and data table,
/// not only the three text arrays. The actions test carries the binding;
/// this one proves the same structure reaches the public projection.
///
/// #1191 (SPEC_V2 §5.8): the public pack carries a work package's spec — the story, its parsed
/// scenarios with their `@verify` ids, the six INVEST rows and one derived DoD row per
/// scenario — and a card without one carries none, never another card's.
#[tokio::test]
async fn the_public_snapshot_carries_a_work_packages_spec_and_never_anothers() {
    let (db, f) = fixture().await;
    let data = snapshot(&db, f.tenant).await;
    let cards = data.work["cards"].as_array().expect("cards");
    let card_row = |id: Uuid| {
        cards
            .iter()
            .find(|row| row.get("id").and_then(Value::as_str) == Some(id.to_string().as_str()))
            .cloned()
            .expect("the card is public")
    };

    let spec = card_row(f.initiative_card)
        .get("spec")
        .cloned()
        .expect("the initiative card carries its spec");
    assert_eq!(
        spec["story"]["persona"],
        serde_json::json!("a programme owner"),
        "the story's persona clause is published"
    );
    assert_eq!(
        spec["story"]["action"],
        serde_json::json!("read the work package's spec"),
        "the story's action clause is published"
    );
    assert_eq!(
        spec["story"]["benefit"],
        serde_json::json!("the public record shows the delivery standard"),
        "the story's benefit clause is published"
    );
    assert_eq!(
        spec["feature"],
        serde_json::json!(SPEC_FEATURE),
        "the authored feature is published verbatim"
    );
    let scenarios = spec["scenarios"].as_array().expect("the parsed scenarios");
    assert_eq!(scenarios.len(), 1, "one scenario parsed");
    assert_eq!(
        scenarios[0]["key"],
        serde_json::json!("the-spec-is-published"),
        "the scenario key is the stable slug"
    );
    assert_eq!(
        scenarios[0]["verify"],
        serde_json::json!("SPEC.1"),
        "the scenario carries its @verify id"
    );
    assert_eq!(
        scenarios[0]["given"],
        serde_json::json!(["a card with a spec"]),
        "the scenario's Given step is published as typed fields"
    );
    let steps = scenarios[0]["steps"]
        .as_array()
        .expect("the served scenario's steps");
    assert_eq!(steps.len(), 3, "each step is served in order: {steps:?}");
    assert_eq!(steps[0]["kind"], serde_json::json!("given"));
    assert_eq!(steps[0]["text"], serde_json::json!("a card with a spec"));
    assert_eq!(
        steps[0]["docstring"].as_str().map(str::trim),
        Some("the spec travels as authored"),
        "the served Given keeps its docstring: {:?}",
        steps[0]
    );
    assert_eq!(steps[1]["kind"], serde_json::json!("when"));
    assert_eq!(
        steps[1]["text"],
        serde_json::json!("the snapshot is assembled")
    );
    assert_eq!(steps[2]["kind"], serde_json::json!("then"));
    assert_eq!(
        steps[2]["table"],
        serde_json::json!([["column", "value"], ["kind", "then"]]),
        "the served Then keeps its data table with its header row: {:?}",
        steps[2]
    );
    assert!(
        spec["dor"].get("independent").is_some(),
        "the INVEST rows are published: {}",
        spec["dor"]
    );
    let dod = spec["dod"].as_array().expect("the derived DoD");
    assert_eq!(dod.len(), 1, "one DoD row per scenario");
    assert_eq!(
        dod[0]["scenario"],
        serde_json::json!("the-spec-is-published"),
        "the DoD row names the scenario key"
    );
    assert_eq!(
        dod[0]["verified"],
        serde_json::json!(false),
        "no approved card_done evidence verifies it yet"
    );

    for other in [f.bound_card, f.initiative_incident] {
        assert!(
            card_row(other).get("spec").is_none(),
            "a card without a spec carries none"
        );
    }
}

/// @verify=bdd-served-executed — the served snapshot's DoD row states how its evidence was
/// obtained. The action's `DodRowOut.source` is the application projection; this is the record
/// P4's live probe reads.
#[tokio::test]
async fn the_public_dod_row_states_the_evidence_source() {
    let (db, f) = fixture().await;
    // A succeeded run of the card, and a succeeded step whose own scenario_keys carry the spec's
    // one scenario. The approved card_done gate cites the STEP — P4's clause — and records that
    // the evidence was derived from it.
    let run: Uuid = sqlx::query_scalar(
        "INSERT INTO run (tenant_id, card_id, project_id, status, scenario_keys,
                          work_package_spec_version)
         VALUES ($1, $2, $3, 'succeeded', ARRAY['the-spec-is-published']::text[],
                 (SELECT version FROM work_package_spec WHERE tenant_id = $1 AND card_id = $2))
         RETURNING id",
    )
    .bind(f.tenant.as_uuid())
    .bind(f.initiative_card)
    .bind(f.initiative_project)
    .fetch_one(&db.super_pool)
    .await
    .expect("the succeeded run");
    let mut tx = store::begin_scoped(&db.owner, f.tenant)
        .await
        .expect("scoped tx");
    let step = store::workflow::run::start_step_tx(
        &mut tx,
        f.tenant,
        run,
        &store::workflow::run::NewWorkflowStep {
            position: 1,
            attempt: 1,
            node_id: Some("verify".to_owned()),
            action: "media.run_gherkin".to_owned(),
            input: serde_json::json!({}),
            input_hash: None,
            scenario_keys: vec!["the-spec-is-published".to_owned()],
        },
    )
    .await
    .expect("start the step");
    // A runner-backed step: the action dispatched a media job, and the succeeded attempt below
    // (with the report) is what turns its declaration into executed evidence
    // (conveyor#1589, owner 2026-12-06).
    let job_id = store::jobs::enqueue_tx(
        &mut tx,
        f.tenant,
        "media.run_gherkin",
        &Uuid::now_v7().to_string(),
        serde_json::json!({}),
        None,
        2,
    )
    .await
    .expect("enqueue the media job")
    .expect("a fresh job");
    store::workflow::run::finish_step_tx(
        &mut tx,
        f.tenant,
        run,
        1,
        1,
        "succeeded",
        &serde_json::json!({"job_id": job_id.to_string(), "kind": "media.run_gherkin"}),
        None,
        Some(0),
        None,
    )
    .await
    .expect("finish the step");
    tx.commit().await.expect("commit the step");
    sqlx::query(
        "INSERT INTO runner_run
             (tenant_id, job_id, attempt, image, namespace, job_name, instruction, status,
              progress, result)
         VALUES ($1, $2, 1, 'media', 'ns', 'job', '{}'::jsonb, 'succeeded', '{}'::jsonb,
                 jsonb_build_object('artefacts',
                                    jsonb_build_array(jsonb_build_object('name', 'report.json'))))",
    )
    .bind(f.tenant.as_uuid())
    .bind(job_id)
    .execute(&db.super_pool)
    .await
    .expect("the succeeded attempt carries the report");
    // The fixture is the state the derivation produces: the step names the job and that job's
    // attempt succeeded. Asserted here so the fixture cannot rot into a label with no runner.
    let step_output: serde_json::Value =
        sqlx::query_scalar("SELECT output FROM run_step WHERE tenant_id = $1 AND id = $2")
            .bind(f.tenant.as_uuid())
            .bind(step)
            .fetch_one(&db.super_pool)
            .await
            .expect("the step output");
    assert_eq!(
        step_output["job_id"],
        serde_json::json!(job_id.to_string()),
        "the step names the job it dispatched"
    );
    let attempt_status: String =
        sqlx::query_scalar("SELECT status FROM runner_run WHERE tenant_id = $1 AND job_id = $2")
            .bind(f.tenant.as_uuid())
            .bind(job_id)
            .fetch_one(&db.super_pool)
            .await
            .expect("the attempt status");
    assert_eq!(attempt_status, "succeeded");
    sqlx::query(
        "INSERT INTO approval (tenant_id, card_id, gate, kind, status, meta)
         VALUES ($1, $2, 'card_done', 'gate', 'approved', $3)",
    )
    .bind(f.tenant.as_uuid())
    .bind(f.initiative_card)
    .bind(serde_json::json!({
        "evidence": [{"scenario": "the-spec-is-published", "step_id": step.to_string()}],
        "evidence_source": "executed",
    }))
    .execute(&db.super_pool)
    .await
    .expect("the approved card_done gate");

    let data = snapshot(&db, f.tenant).await;
    let cards = data.work["cards"].as_array().expect("cards");
    let card = cards
        .iter()
        .find(|row| {
            row.get("id").and_then(Value::as_str) == Some(f.initiative_card.to_string().as_str())
        })
        .expect("the card is public");
    let dod = card["spec"]["dod"].as_array().expect("the DoD rows");
    assert_eq!(dod.len(), 1, "{dod:?}");
    assert_eq!(
        dod[0]["verified"],
        serde_json::json!(true),
        "the succeeded step's evidence verifies the scenario: {dod:?}"
    );
    assert_eq!(
        dod[0]["evidence"][0]["step_id"],
        serde_json::json!(step.to_string()),
        "the served row cites the step whose scenario_keys carry the scenario: {dod:?}"
    );
    assert_eq!(
        dod[0]["source"],
        serde_json::json!("executed"),
        "the served DoD row states the evidence was executed: {dod:?}"
    );
}

// ── #1710: the three live-only surfaces the study evidence read out of band ──────────────────

async fn programme_id(db: &common::TestDb, tenant: TenantId) -> Uuid {
    sqlx::query_scalar("SELECT id FROM programme WHERE tenant_id = $1 LIMIT 1")
        .bind(tenant.as_uuid())
        .fetch_one(&db.super_pool)
        .await
        .expect("the fixture programme")
}

async fn insert_iteration(db: &common::TestDb, tenant: TenantId, project: Uuid) -> Uuid {
    let mut tx = store::begin_scoped(&db.owner, tenant)
        .await
        .expect("scoped tx");
    // The helper is called twice by the iterations test; the second call reuses the type.
    let type_id: Uuid = sqlx::query_scalar(
        "INSERT INTO artifact_type
             (tenant_id, key, name, artifact_kind, phase_code, plateau, position)
         VALUES ($1, 'adr_log', 'ADR log', 'catalog', 'a', 'hld', 0)
         ON CONFLICT (tenant_id, key, phase_code, plateau)
         DO UPDATE SET name = EXCLUDED.name
         RETURNING id",
    )
    .bind(tenant.as_uuid())
    .fetch_one(&mut *tx)
    .await
    .expect("insert the artifact type");
    let iteration: Uuid = sqlx::query_scalar(
        "INSERT INTO architecture_iteration (tenant_id, project_id, kind, ordinal, title)
         VALUES ($1, $2, 'development', 1, 'Round one') RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(project)
    .fetch_one(&mut *tx)
    .await
    .expect("insert the iteration");
    sqlx::query(
        "INSERT INTO architecture_iteration_focus
             (tenant_id, iteration_id, artifact_type_id, focus)
         VALUES ($1, $2, $3, 'core')",
    )
    .bind(tenant.as_uuid())
    .bind(iteration)
    .bind(type_id)
    .execute(&mut *tx)
    .await
    .expect("insert the focus");
    tx.commit().await.expect("commit the iteration");
    iteration
}

/// @verify=snapshot-iterations
#[tokio::test]
async fn snapshot_iterations_are_projected() {
    let (db, f) = fixture().await;
    let iteration = insert_iteration(&db, f.tenant, f.bound_project).await;
    // A draft project is not portfolio work; its iteration must not reach the public record.
    let hidden = insert_iteration(&db, f.tenant, f.draft_project).await;
    let data = snapshot(&db, f.tenant).await;
    let iterations = data.architecture["iterations"]
        .as_array()
        .expect("the iterations array");
    let row = iterations
        .iter()
        .find(|row| row["id"] == serde_json::json!(iteration.to_string()))
        .expect("the bound project's iteration is public");
    assert_eq!(row["project_key"], serde_json::json!("BOUND"));
    assert_eq!(row["kind"], serde_json::json!("development"));
    assert_eq!(row["ordinal"], serde_json::json!(1));
    assert_eq!(row["title"], serde_json::json!("Round one"));
    assert_eq!(
        row["focus"],
        serde_json::json!([{"artifact_type_key": "adr_log", "focus": "core"}]),
        "the iteration carries its focus values: {row}"
    );
    assert!(
        !iterations
            .iter()
            .any(|row| row["id"] == serde_json::json!(hidden.to_string())),
        "a draft project's iteration stays out of the public record: {iterations:?}"
    );
}

/// @verify=snapshot-benefit-dependencies
#[tokio::test]
async fn snapshot_benefit_dependencies_are_projected() {
    let (db, f) = fixture().await;
    let programme = programme_id(&db, f.tenant).await;
    let mut tx = store::begin_scoped(&db.owner, f.tenant)
        .await
        .expect("scoped tx");
    let from: Uuid = sqlx::query_scalar(
        "INSERT INTO benefit_profile (tenant_id, programme_id, reference)
         VALUES ($1, $2, 'B1') RETURNING id",
    )
    .bind(f.tenant.as_uuid())
    .bind(programme)
    .fetch_one(&mut *tx)
    .await
    .expect("insert the dependent benefit");
    let to: Uuid = sqlx::query_scalar(
        "INSERT INTO benefit_profile (tenant_id, programme_id, reference)
         VALUES ($1, $2, 'B2') RETURNING id",
    )
    .bind(f.tenant.as_uuid())
    .bind(programme)
    .fetch_one(&mut *tx)
    .await
    .expect("insert the prerequisite benefit");
    sqlx::query(
        "INSERT INTO benefit_dependency (tenant_id, programme_id, benefit_id, depends_on_id)
         VALUES ($1, $2, $3, $4)",
    )
    .bind(f.tenant.as_uuid())
    .bind(programme)
    .bind(from)
    .bind(to)
    .execute(&mut *tx)
    .await
    .expect("insert the dependency edge");
    tx.commit().await.expect("commit the edge");

    let data = snapshot(&db, f.tenant).await;
    let edges = data.msp["benefit_dependencies"]
        .as_array()
        .expect("the benefit dependencies array");
    let edge = edges
        .iter()
        .find(|row| row["benefit_key"] == serde_json::json!("B1"))
        .expect("the edge is public");
    assert_eq!(
        edge["depends_on_key"],
        serde_json::json!("B2"),
        "the edge names its target benefit key: {edge}"
    );
}

/// @verify=snapshot-plan-bindings
#[tokio::test]
async fn snapshot_plan_bindings_are_projected() {
    let (db, f) = fixture().await;
    let programme = programme_id(&db, f.tenant).await;
    let mut tx = store::begin_scoped(&db.owner, f.tenant)
        .await
        .expect("scoped tx");
    let asset: Uuid = sqlx::query_scalar(
        "INSERT INTO governed_asset (tenant_id, kind, key, title, status)
         VALUES ($1, 'benefits_realization_plan', 'plan-1', 'Plan one', 'approved')
         RETURNING id",
    )
    .bind(f.tenant.as_uuid())
    .fetch_one(&mut *tx)
    .await
    .expect("insert the plan asset");
    let profile: Uuid = sqlx::query_scalar(
        "INSERT INTO benefit_profile (tenant_id, programme_id, reference)
         VALUES ($1, $2, 'B9') RETURNING id",
    )
    .bind(f.tenant.as_uuid())
    .bind(programme)
    .fetch_one(&mut *tx)
    .await
    .expect("insert the bound profile");
    sqlx::query(
        "INSERT INTO governed_asset_benefit_binding
             (tenant_id, governed_asset_id, benefit_profile_id)
         VALUES ($1, $2, $3)",
    )
    .bind(f.tenant.as_uuid())
    .bind(asset)
    .bind(profile)
    .execute(&mut *tx)
    .await
    .expect("insert the binding");
    tx.commit().await.expect("commit the binding");

    let data = snapshot(&db, f.tenant).await;
    let bindings = data.msp["plan_bindings"]
        .as_array()
        .expect("the plan bindings array");
    let row = bindings
        .iter()
        .find(|row| row["plan_key"] == serde_json::json!("plan-1"))
        .expect("the binding is public");
    assert_eq!(
        row["profile_key"],
        serde_json::json!("B9"),
        "the binding names its plan and profile keys: {row}"
    );
    assert!(
        row.get("project_id").is_none(),
        "the asset's project is a filter, not a published field: {row}"
    );
}

/// @verify=portfolio-membership-snapshot — the programme and project rows name the portfolio they
/// belong to: a programme keeps its own, a solo project its explicit membership, and a
/// programme-bound project inherits its programme's (#1778, SPEC_V2 §5.1).
#[tokio::test]
async fn snapshot_rows_carry_their_portfolio_membership() {
    let db = common::TestDb::fresh().await;
    let tenant_id: Uuid = sqlx::query_scalar(
        "INSERT INTO tenant (slug, name) VALUES ('portfolio-membership', 'Portfolio membership')
         RETURNING id",
    )
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the tenant");
    let tenant = TenantId::from_uuid(tenant_id).expect("non-nil tenant");
    let portfolio: Uuid = sqlx::query_scalar(
        "INSERT INTO portfolio (tenant_id, key, name)
         VALUES ($1, 'programme-office', 'Programme office') RETURNING id",
    )
    .bind(tenant_id)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the portfolio");
    let programme: Uuid = sqlx::query_scalar(
        "INSERT INTO programme (tenant_id, portfolio_id, name)
         VALUES ($1, $2, 'Delivery programme') RETURNING id",
    )
    .bind(tenant_id)
    .bind(portfolio)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the programme");
    let mut tx = store::begin_scoped(&db.owner, tenant)
        .await
        .expect("scoped tx");
    // The solo project names its portfolio explicitly: no programme to inherit from.
    let mut solo_input = store::project::NewProject::new("SOLO", "The solo project");
    solo_input.portfolio_id = Some(portfolio);
    let solo = store::project::insert_project_tx(&mut tx, tenant, &solo_input)
        .await
        .expect("insert the solo project");
    store::board::insert_board_tx(
        &mut tx,
        tenant,
        &store::board::NewBoard::new(solo.id, "Solo board"),
    )
    .await
    .expect("insert the solo board");
    // A programme-bound project inherits its programme's portfolio.
    let mut bound_input = store::project::NewProject::new("BOUND", "The bound project");
    bound_input.programme_id = Some(programme);
    let bound = store::project::insert_project_tx(&mut tx, tenant, &bound_input)
        .await
        .expect("insert the bound project");
    store::board::insert_board_tx(
        &mut tx,
        tenant,
        &store::board::NewBoard::new(bound.id, "Bound board"),
    )
    .await
    .expect("insert the bound board");
    tx.commit().await.expect("commit the fixture");

    let data = snapshot(&db, tenant).await;
    let programme_rows = data.programme["programme"].as_array().expect("programmes");
    let row = programme_rows
        .iter()
        .find(|row| row["id"] == serde_json::json!(programme))
        .expect("the programme row is public");
    assert_eq!(
        row["portfolio_id"],
        serde_json::json!(portfolio),
        "the programme names its portfolio: {row}"
    );
    for (name, id) in [
        ("the solo project", solo.id),
        ("the programme-bound project", bound.id),
    ] {
        let row = data.programme["projects"]
            .as_array()
            .expect("projects")
            .iter()
            .find(|row| row["id"] == serde_json::json!(id))
            .unwrap_or_else(|| panic!("{name} is public"));
        assert_eq!(
            row["portfolio_id"],
            serde_json::json!(portfolio),
            "{name} names its portfolio: {row}"
        );
    }
}

// ── #4599: card text is published by allow-list ──────────────────────────────────────────────

/// Insert a card of `code` (creating the type when the tenant lacks it) and return its id.
async fn typed_card(
    db: &common::TestDb,
    f: &Fixture,
    code: &str,
    name: &str,
    parent: Option<Uuid>,
    meta: Value,
) -> Uuid {
    card_on(db, f.tenant, f.bound_board, code, name, parent, meta).await
}

async fn card_on(
    db: &common::TestDb,
    tenant: TenantId,
    board: Uuid,
    code: &str,
    name: &str,
    parent: Option<Uuid>,
    meta: Value,
) -> Uuid {
    let card_type: Uuid = sqlx::query_scalar(
        "INSERT INTO card_type (tenant_id, code, label) VALUES ($1, $2, $2)
         ON CONFLICT (tenant_id, code) DO UPDATE SET label = EXCLUDED.label RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(code)
    .fetch_one(&db.super_pool)
    .await
    .expect("upsert the card type");
    sqlx::query_scalar(
        "INSERT INTO card (tenant_id, board_id, list_id, card_type_id, name, description,
                           position, parent_card_id, meta)
         VALUES ($1, $2, (SELECT id FROM list WHERE tenant_id = $1 AND board_id = $2 LIMIT 1),
                 $3, $4, '', 9, $5, $6)
         RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(board)
    .bind(card_type)
    .bind(name)
    .bind(parent)
    .bind(meta)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the card")
}

/// Insert a row whose statement takes the tenant, a text and ids, in that order.
async fn put(
    db: &common::TestDb,
    f: &Fixture,
    sql: &'static str,
    text: &str,
    ids: &[Uuid],
) -> Uuid {
    let mut query = sqlx::query_scalar(sql).bind(f.tenant.as_uuid()).bind(text);
    for id in ids {
        query = query.bind(*id);
    }
    query.fetch_one(&db.super_pool).await.expect(sql)
}

const PLAN_NODE: &str = "INSERT INTO wbs_node (tenant_id, kind, title, project_id, card_id)
     VALUES ($1, 'work_package', $2, $3, $4) RETURNING id";

const REGISTER_ITEM: &str = "INSERT INTO project_register_item (tenant_id, kind, title, project_id,
                                                                links)
     VALUES ($1, 'risk', $2, $3, jsonb_build_object('about', $4::uuid)) RETURNING id";

const ACCOUNT: &str = "INSERT INTO app_user (email, display_name)
     SELECT $2, 'Planner' FROM tenant WHERE id = $1 RETURNING id";

/// Everything the snapshot publishes, as one text.
fn everything(data: &store::snapshot::SnapshotData) -> String {
    [
        &data.programme,
        &data.organisation,
        &data.config,
        &data.work,
        &data.msp,
        &data.artefacts,
        &data.architecture,
        &data.compliance,
        &data.ops,
        &data.measure,
        &data.delivery,
        &data.proofs,
    ]
    .map(ToString::to_string)
    .concat()
}

fn row_of(section: &Value, id: Uuid) -> Value {
    section
        .as_array()
        .expect("a section array")
        .iter()
        .find(|row| row["id"] == serde_json::json!(id.to_string()))
        .cloned()
        .unwrap_or_else(|| panic!("no row {id}"))
}

/// A withheld row is exactly this set of keys: ids, the archive state and the marker.
fn assert_withheld(row: &Value) {
    let mut keys: Vec<&str> = row
        .as_object()
        .expect("a card row")
        .keys()
        .map(String::as_str)
        .collect();
    keys.sort_unstable();
    assert_eq!(
        keys,
        [
            "archived_at",
            "board_id",
            "card_type_id",
            "id",
            "list_id",
            "name",
            "parent_card_id",
            "task_lists",
            "withheld"
        ],
        "a withheld row carries structure only"
    );
    assert!(row["name"].is_null(), "{row}");
    assert_eq!(row["withheld"], true, "{row}");
    assert_eq!(row["task_lists"], serde_json::json!([]), "{row}");
}

/// @verify=PUBPROJ.1 — on a programme board, a card of a type nobody reviewed keeps no text and
/// does not name its type. The rule covers a type this repository has never heard of, the coach
/// card named after such a card, a coach card that names no source, and a child authored under
/// it. Names are invented.
#[tokio::test]
async fn card_types_off_the_allow_list_are_withheld() {
    let (db, f) = fixture().await;
    let none = || serde_json::json!({});
    let mut hidden = Vec::new();
    for code in [
        "crm_lead",
        "crm_contact",
        "crm_company",
        "crm_deal",
        "support_ticket",
        "a_type_added_next_year",
    ] {
        hidden.push(typed_card(&db, &f, code, "Quillon Vastergard", None, none()).await);
    }
    let private = hidden[0];
    let source = |id: Uuid| serde_json::json!({ "interrupted_card_id": id });
    let title = "Coach: Quillon Vastergard";
    let coach = typed_card(&db, &f, "coach", title, None, source(private)).await;
    // A coach card can itself be interrupted: the title travels one card further.
    let second = typed_card(&db, &f, "coach", title, None, source(coach)).await;
    let unnamed = typed_card(&db, &f, "coach", title, None, none()).await;
    let child = typed_card(
        &db,
        &f,
        "development_chore",
        "Call Quillon Vastergard",
        Some(private),
        none(),
    )
    .await;
    // Positive control: a coach card on a public card keeps its title.
    let public_coach = typed_card(
        &db,
        &f,
        "coach",
        "Coach: Card BOUND",
        None,
        source(f.bound_card),
    )
    .await;
    // The project holds leads, so a card is described only when the plan names it.
    for card in [f.bound_card, public_coach, coach, child] {
        put(&db, &f, PLAN_NODE, "Planned", &[f.bound_project, card]).await;
    }

    let data = snapshot(&db, f.tenant).await;
    let cards = &data.work["cards"];
    for id in hidden {
        let row = row_of(cards, id);
        assert_withheld(&row);
        assert!(
            row["card_type_id"].is_null(),
            "the row must not say which private type it is: {row}"
        );
    }
    for id in [coach, second, unnamed, child] {
        assert_withheld(&row_of(cards, id));
    }
    assert_eq!(row_of(cards, public_coach)["name"], "Coach: Card BOUND");
    assert!(
        !data.work.to_string().contains("Vastergard"),
        "a withheld name is in the work section"
    );
}

/// @verify=PUBPROJ.2 — a regression guard, not a proof of the filter: it passed before #4599 too.
/// A programme card of a reviewed type keeps its text, and a withheld card is still counted.
#[tokio::test]
async fn programme_cards_keep_their_text_and_counts_hold() {
    let (db, f) = fixture().await;
    put(
        &db,
        &f,
        PLAN_NODE,
        "Planned",
        &[f.bound_project, f.bound_card],
    )
    .await;
    let before = snapshot(&db, f.tenant).await;
    typed_card(
        &db,
        &f,
        "crm_lead",
        "Quillon Vastergard",
        None,
        serde_json::json!({}),
    )
    .await;
    let after = snapshot(&db, f.tenant).await;
    let bound = row_of(&after.work["cards"], f.bound_card);
    assert_eq!(bound["name"], "Card BOUND");
    assert!(bound.get("withheld").is_none(), "{bound}");
    assert!(
        bound.get("interrupted_card_id").is_none(),
        "the filter's input is not published: {bound}"
    );
    assert_eq!(
        ids(&after.work["cards"]).len(),
        ids(&before.work["cards"]).len() + 1,
        "a withheld card is still counted"
    );
}

/// @verify=PUBPROJ.3 — a standalone project's work is public (owner decision 2026-11-21), and it
/// is absent as soon as the record ties the project to a customer, by any of the ties the
/// projection reads. A supplier's contract is not such a tie. A programme project keeps its row and
/// its planned card.
#[tokio::test]
async fn standalone_work_is_public_unless_it_is_a_customers() {
    let (db, f) = fixture().await;
    let register: Uuid = sqlx::query_scalar(
        "INSERT INTO project_register_item (tenant_id, project_id, kind, title)
         VALUES ($1, $2, 'risk', 'Risk for Quillon Vastergard') RETURNING id",
    )
    .bind(f.tenant.as_uuid())
    .bind(f.initiative_project)
    .fetch_one(&db.super_pool)
    .await
    .expect("register item");
    sqlx::query(
        "UPDATE approval SET gate = 'human_approval',
                meta = jsonb_build_object('reason', 'for Quillon Vastergard')
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(f.tenant.as_uuid())
    .bind(f.initiative_approval)
    .execute(&db.super_pool)
    .await
    .expect("write the approval meta");
    let contract = |kind: &'static str| {
        let pool = db.super_pool.clone();
        let (tenant, project) = (f.tenant.as_uuid(), f.initiative_project);
        async move {
            sqlx::query(
                "WITH party AS (
                     INSERT INTO erp_party (tenant_id, kind, name)
                     VALUES ($1, $3, 'Vastergard Holdings') RETURNING id
                 )
                 INSERT INTO erp_contract (tenant_id, party_id, project_id, title)
                 SELECT $1, party.id, $2, 'Contract' FROM party",
            )
            .bind(tenant)
            .bind(project)
            .bind(kind)
            .execute(&pool)
            .await
            .expect("contract");
        }
    };

    contract("supplier").await;
    let data = snapshot(&db, f.tenant).await;
    let card = row_of(&data.work["cards"], f.initiative_card);
    assert!(
        card["name"].is_string() && card.get("withheld").is_none(),
        "a standalone project's card is public: {card}"
    );
    assert!(has(&data.msp["register_items"], register));
    assert_eq!(
        row_of(&data.work["approvals"], f.initiative_approval)["meta"]["reason"],
        "for Quillon Vastergard"
    );
    let project = row_of(&data.programme["projects"], f.initiative_project);
    assert!(project.get("work_withheld").is_none(), "{project}");

    contract("customer").await;
    assert_customer_work_is_withheld(&db, &f, register).await;
    sqlx::query("DELETE FROM erp_contract WHERE tenant_id = $1")
        .bind(f.tenant.as_uuid())
        .execute(&db.super_pool)
        .await
        .expect("remove the contracts");

    let set_type = "UPDATE project SET project_type_code = $3 WHERE tenant_id = $1 AND id = $2";
    for (kind, withheld) in [
        (None, false),
        (Some("crm"), true),
        (Some("delivery"), false),
    ] {
        sqlx::query(set_type)
            .bind(f.tenant.as_uuid())
            .bind(f.initiative_project)
            .bind(kind)
            .execute(&db.super_pool)
            .await
            .expect("set the project type");
        if withheld {
            assert_customer_work_is_withheld(&db, &f, register).await;
        } else {
            let data = snapshot(&db, f.tenant).await;
            let card = row_of(&data.work["cards"], f.initiative_card);
            assert!(card["name"].is_string(), "{kind:?}: {card}");
        }
    }

    // A child of a customer project is that customer's work too.
    sqlx::query("UPDATE project SET parent_project_id = $3 WHERE tenant_id = $1 AND id = $2")
        .bind(f.tenant.as_uuid())
        .bind(f.initiative_project)
        .bind(f.bound_project)
        .execute(&db.super_pool)
        .await
        .expect("set the parent");
    typed_card(
        &db,
        &f,
        "crm_company",
        "Vastergard Holdings",
        None,
        serde_json::json!({}),
    )
    .await;
    put(
        &db,
        &f,
        PLAN_NODE,
        "Planned",
        &[f.bound_project, f.bound_card],
    )
    .await;
    let data = assert_customer_work_is_withheld(&db, &f, register).await;
    assert_eq!(
        row_of(&data.work["cards"], f.bound_card)["name"],
        "Card BOUND",
        "a programme project keeps its plan"
    );
    let bound = row_of(&data.programme["projects"], f.bound_project);
    assert_eq!(bound["work_withheld"], true, "{bound}");
}

/// PUBPROJ.3 for a captured lead: `lead.capture` without a board makes the standalone project
/// LEADS, which is active. Once it holds a lead, its row, ordinary card, output, register item and
/// approval are absent. A pipeline that names the project, on another project's board, is
/// a tie of its own. Names are invented.
#[tokio::test]
async fn a_project_that_holds_a_lead_is_a_customers() {
    let (db, f) = fixture().await;
    let tenant = f.tenant.as_uuid();
    let (leads, board, chore, _, run, approval) =
        project_tree(&db, f.tenant, None, None, "LEADS").await;
    let insert = async |sql: &'static str, id: Uuid| -> Uuid {
        sqlx::query_scalar(sql)
            .bind(tenant)
            .bind(id)
            .fetch_one(&db.super_pool)
            .await
            .expect(sql)
    };
    insert(
        "UPDATE card SET name = 'Call Quillon Vastergard' WHERE tenant_id = $1 AND id = $2
         RETURNING id",
        chore,
    )
    .await;
    insert(
        "UPDATE approval SET gate = 'human_approval',
                meta = jsonb_build_object('reason', 'for Quillon Vastergard')
          WHERE tenant_id = $1 AND id = $2 RETURNING id",
        approval,
    )
    .await;
    let register = insert(
        "INSERT INTO project_register_item (tenant_id, project_id, kind, title)
         VALUES ($1, $2, 'risk', 'Risk for Quillon Vastergard') RETURNING id",
        leads,
    )
    .await;
    let outputs = [
        insert(
            "INSERT INTO document (tenant_id, title, project_id, kind, status, publishable,
                                   published_at)
             VALUES ($1, 'Offer for Quillon Vastergard', $2, 'document', 'active', true, now())
             RETURNING id",
            leads,
        )
        .await,
        insert(
            "INSERT INTO document (tenant_id, title, card_id, kind, status, publishable,
                                   published_at)
             VALUES ($1, 'Notes on Quillon Vastergard', $2, 'document', 'active', true, now())
             RETURNING id",
            chore,
        )
        .await,
    ];
    let assert_public = async |tie: &str| {
        let data = snapshot(&db, f.tenant).await;
        let project = row_of(&data.programme["projects"], leads);
        assert!(project.get("work_withheld").is_none(), "{tie}: {project}");
        assert_eq!(
            row_of(&data.work["cards"], chore)["name"],
            "Call Quillon Vastergard",
            "{tie}"
        );
        assert_eq!(
            row_of(&data.work["approvals"], approval)["meta"]["reason"],
            "for Quillon Vastergard",
            "{tie}"
        );
        assert!(has(&data.msp["register_items"], register), "{tie}");
        for output in outputs {
            assert!(has(&data.artefacts["documents"], output), "{tie}");
        }
    };
    let assert_withheld_with = async |tie: &str| {
        let data = snapshot(&db, f.tenant).await;
        assert_absent(&data, leads, tie);
        let text = everything(&data);
        for id in [
            board, chore, run, approval, register, outputs[0], outputs[1],
        ] {
            assert!(!text.contains(&id.to_string()), "{tie}: {id} is published");
        }
        for name in ["Vastergard", "Project LEADS", "Board LEADS"] {
            assert!(!text.contains(name), "{tie}: {name} is published");
        }
        // The tie is this project's own: the other standalone project stays public.
        let other = row_of(&data.work["cards"], f.initiative_card);
        assert_eq!(other["name"], "Card INITIATIVE", "{tie}");
    };

    assert_public("no tie").await;
    for code in store::lead_handover::LEAD_CARD_TYPES {
        let lead = card_on(
            &db,
            f.tenant,
            board,
            code,
            "Quillon Vastergard",
            None,
            serde_json::json!({}),
        )
        .await;
        assert_withheld_with(code).await;
        insert(
            "DELETE FROM card WHERE tenant_id = $1 AND id = $2 RETURNING id",
            lead,
        )
        .await;
        assert_public("the lead is gone").await;
    }

    sqlx::query(
        "INSERT INTO sales_pipeline (tenant_id, name, board_id, project_id)
         VALUES ($1, 'Pipeline', $2, $3)",
    )
    .bind(tenant)
    .bind(f.bound_board)
    .bind(leads)
    .execute(&db.super_pool)
    .await
    .expect("the pipeline");
    assert_withheld_with("a pipeline that names the project").await;
}

/// The project is in the snapshot only as an id under `withheld_projects`.
fn assert_absent(data: &store::snapshot::SnapshotData, project: Uuid, tie: &str) {
    let id = project.to_string();
    assert!(
        data.programme["withheld_projects"]
            .as_array()
            .expect("withheld_projects")
            .contains(&serde_json::json!(id)),
        "{tie}"
    );
    assert_eq!(everything(data).matches(&id).count(), 1, "{tie}");
}

/// Nothing of the initiative is in the snapshot.
async fn assert_customer_work_is_withheld(
    db: &common::TestDb,
    f: &Fixture,
    register: Uuid,
) -> store::snapshot::SnapshotData {
    let data = snapshot(db, f.tenant).await;
    assert_absent(&data, f.initiative_project, "the initiative");
    let text = everything(&data);
    for id in [
        f.initiative_board,
        f.initiative_card,
        f.initiative_incident,
        f.initiative_run,
        f.initiative_approval,
        register,
    ] {
        assert!(!text.contains(&id.to_string()), "{id} is published");
    }
    for name in [
        "Vastergard",
        "Project INITIATIVE",
        "Board INITIATIVE",
        "Card INITIATIVE",
    ] {
        assert!(!text.contains(name), "{name} is published");
    }
    data
}

/// @verify=PUBPROJ.12 — a customer's name in any place of a standalone project, and in any row
/// elsewhere that names that project or a row of it, is published while nothing ties the project to
/// a customer and gone once something does. Names are invented.
#[tokio::test]
async fn a_customers_name_leaves_every_section() {
    let (db, f) = fixture().await;
    let programme = programme_id(&db, f.tenant).await;
    let (own, bound) = (f.initiative_project, f.bound_project);
    let user = put(&db, &f, ACCOUNT, "planner@example.com", &[]).await;
    for sql in [
        "UPDATE project SET key = 'VASTERGARD-KEY', name = $2 || 'name',
                description = $2 || 'description', repo_url = 'https://example.com/' || $2 || 'repo',
                meta = meta || jsonb_build_object('plan', $2 || 'meta')
          WHERE tenant_id = $1 AND id = $3 RETURNING id",
        "UPDATE board SET name = $2 || 'board' WHERE tenant_id = $1 AND project_id = $3
         RETURNING id",
        "UPDATE list SET name = $2 || 'list'
          WHERE tenant_id = $1 AND board_id IN (SELECT id FROM board WHERE project_id = $3)
         RETURNING id",
        "INSERT INTO nonfunctional_requirement (tenant_id, project_id, key, name, quality_attribute,
                                                target, measurement)
         VALUES ($1, $3, 'NFR', $2 || 'requirement', 'security', 't', 'm') RETURNING id",
        "INSERT INTO governed_asset (tenant_id, project_id, kind, key, title)
         VALUES ($1, $3, 'adr', 'ADR', $2 || 'asset') RETURNING id",
        "INSERT INTO architecture_artifact (tenant_id, project_id, phase_code, plateau,
                                            artifact_kind, title)
         VALUES ($1, $3, 'a', 'psa', 'catalog', $2 || 'artifact') RETURNING id",
        "INSERT INTO architecture_contract (tenant_id, project_id, kind, phase_code, title)
         VALUES ($1, $3, 'delivery_contract', 'f', $2 || 'contract') RETURNING id",
        "INSERT INTO wbs_node (tenant_id, project_id, kind, title)
         VALUES ($1, $3, 'deliverable', $2 || 'node') RETURNING id",
    ] {
        put(&db, &f, sql, "Vastergard-", &[own]).await;
    }
    let benefit = put(
        &db,
        &f,
        "INSERT INTO benefit_profile (tenant_id, reference, description, project_id, programme_id)
         VALUES ($1, 'B-1', $2, $3, $4) RETURNING id",
        "Vastergard-benefit",
        &[own, programme],
    )
    .await;
    let finding = put(
        &db,
        &f,
        "INSERT INTO compliance_finding (tenant_id, title, severity, owner_user_id, due_on)
         VALUES ($1, $2, 'low', $3, '2027-01-31') RETURNING id",
        "A finding",
        &[user],
    )
    .await;
    let tranche = put(
        &db,
        &f,
        "INSERT INTO programme_tranche (tenant_id, programme_id, number, name, exit_criteria)
         VALUES ($1, $3, 40, 'Tranche', jsonb_build_array(
                     jsonb_build_object('project', $4::uuid, 'text', $2::text))) RETURNING id",
        "Vastergard-criterion",
        &[programme, own],
    )
    .await;
    // Rows of others: each names the project, or a row of it, by id only.
    for (sql, text, ids) in [
        (REGISTER_ITEM, "Vastergard-register", vec![bound, own]),
        (
            "INSERT INTO project_dependency (tenant_id, from_project, to_project, kind, meta)
             VALUES ($1, $3, $4, 'needs', jsonb_build_object('note', $2::text)) RETURNING id",
            "Vastergard-dependency",
            vec![bound, own],
        ),
        (
            "INSERT INTO lesson (tenant_id, statement, programme_id, evidence)
             VALUES ($1, $2, $3, jsonb_build_array($4::uuid)) RETURNING id",
            "Vastergard-lesson",
            vec![programme, own],
        ),
        (
            "INSERT INTO benefit_measurement (tenant_id, method, benefit_id, programme_id, kind,
                                              measured_at)
             VALUES ($1, $2, $3, $4, 'interim', now()) RETURNING id",
            "Vastergard-measurement",
            vec![benefit, programme],
        ),
        (
            "INSERT INTO compliance_capa_action (tenant_id, description, finding_id, owner_user_id,
                                                 due_on, evidence)
             VALUES ($1, $2, $3, $4, '2027-01-31', jsonb_build_object('project', $5::uuid))
             RETURNING id",
            "Vastergard-action",
            vec![finding, user, own],
        ),
        (
            "INSERT INTO programme_tranche_review (tenant_id, evidence, tranche_id, reviewed_by,
                                                   decision)
             VALUES ($1, jsonb_build_object('text', $2::text, 'project', $5::uuid), $3, $4,
                     'continue') RETURNING id",
            "Vastergard-review",
            vec![tranche, user, own],
        ),
        (
            "INSERT INTO programme_baseline (tenant_id, snapshot, programme_id, taken_by, kind)
             VALUES ($1, jsonb_build_object('projects', jsonb_build_array(
                         jsonb_build_object('id', $5::uuid, 'name', $2::text))), $3, $4,
                     'management') RETURNING id",
            "Vastergard-baseline",
            vec![programme, user, own],
        ),
        (
            "INSERT INTO proof (tenant_id, theorem, subject_id, subject_type, spec_name,
                                spec_sha256, facts_canonical, facts_sha256, lean_source, trust,
                                verdict, idempotency_key, certificate_sha256)
             VALUES ($1, $2, $3, 'package', 'spec', repeat('a', 64), '{}', repeat('b', 64), 'x',
                     'kernel', 'proven', 'k', repeat('c', 64)) RETURNING id",
            "Vastergard-proof",
            vec![own],
        ),
        (
            "INSERT INTO development_project (tenant_id, acceptance_command, project_id,
                                              implementer_id, repo, lane)
             VALUES ($1, $2, $3, $4, 'org/repo', 'lane') RETURNING id",
            "Vastergard-unit",
            vec![own, user],
        ),
    ] {
        put(&db, &f, sql, text, &ids).await;
    }
    let places = [
        "VASTERGARD-KEY",
        "Vastergard-name",
        "Vastergard-description",
        "Vastergard-repo",
        "Vastergard-meta",
        "Vastergard-board",
        "Vastergard-list",
        "Vastergard-requirement",
        "Vastergard-asset",
        "Vastergard-artifact",
        "Vastergard-contract",
        "Vastergard-node",
        "Vastergard-benefit",
        "Vastergard-criterion",
        "Vastergard-register",
        "Vastergard-dependency",
        "Vastergard-lesson",
        "Vastergard-measurement",
        "Vastergard-action",
        "Vastergard-review",
        "Vastergard-baseline",
        "Vastergard-proof",
        "Vastergard-unit",
    ];
    let published = async || {
        let text = everything(&snapshot(&db, f.tenant).await);
        places
            .into_iter()
            .filter(|place| text.contains(place))
            .collect::<Vec<_>>()
    };
    assert_eq!(published().await, places, "each place is a published one");
    put(
        &db,
        &f,
        "UPDATE project SET project_type_code = $2 WHERE tenant_id = $1 AND id = $3 RETURNING id",
        "crm",
        &[own],
    )
    .await;
    assert_eq!(
        published().await,
        [""; 0],
        "text about the customer is left"
    );
}

/// @verify=PUBPROJ.13 — a programme project that holds leads keeps its plan public, and a row of it
/// only with a link to that plan. A row that names a lead is withheld whatever it is linked to, and
/// a contract, review or approval follows the row it belongs to. Names are invented.
#[tokio::test]
async fn a_row_beside_leads_needs_a_link_to_the_plan() {
    let (db, f) = fixture().await;
    let bound = f.bound_project;
    let none = || serde_json::json!({});
    let lead = typed_card(&db, &f, "crm_lead", "Quillon Vastergard", None, none()).await;
    typed_card(
        &db,
        &f,
        "development_chore",
        "Vastergard-card",
        None,
        none(),
    )
    .await;
    let node = put(&db, &f, PLAN_NODE, "Plan node", &[bound, f.bound_card]).await;
    let document = "INSERT INTO document (tenant_id, title, project_id, body, category, kind,
                                          status, publishable, published_at)
         VALUES ($1, $2, $3, COALESCE($5::uuid::text, ''), $4, 'document', 'active', true, now())
         RETURNING id";
    let output = async |title: &str, category: &str, about: Option<Uuid>| -> Uuid {
        sqlx::query_scalar(document)
            .bind(f.tenant.as_uuid())
            .bind(title)
            .bind(bound)
            .bind(category)
            .bind(about)
            .fetch_one(&db.super_pool)
            .await
            .expect("a published output")
    };
    let brief = output("Plan brief", "project-brief", None).await;
    output("Vastergard-notes", "call-notes", None).await;
    output("Vastergard-brief", "project-brief", Some(lead)).await;
    let linked = put(&db, &f, REGISTER_ITEM, "Plan risk", &[bound, node]).await;
    put(&db, &f, REGISTER_ITEM, "Vastergard-risk", &[bound, bound]).await;
    // Linked to the plan by its project's node, and naming the lead all the same.
    put(
        &db,
        &f,
        "INSERT INTO project_register_item (tenant_id, kind, title, project_id, links)
         VALUES ($1, 'risk', $2, $3,
                 jsonb_build_object('about', jsonb_build_array($4::uuid, $5::uuid))) RETURNING id",
        "Vastergard-linked",
        &[bound, node, lead],
    )
    .await;
    let artifact = "INSERT INTO architecture_artifact (tenant_id, title, project_id, document_id,
                                                       phase_code, plateau, artifact_kind)
         VALUES ($1, $2, $3, NULLIF($4, $3), 'a', 'psa', 'catalog') RETURNING id";
    put(&db, &f, artifact, "Plan artifact", &[bound, brief]).await;
    put(&db, &f, artifact, "Vastergard-artifact", &[bound, bound]).await;
    let approval = "INSERT INTO approval (tenant_id, project_id, gate, kind, meta)
         VALUES ($1, $3, 'human_approval', 'gate',
                 jsonb_build_object('reason', $2::text, 'about', $4::uuid)) RETURNING id";
    put(&db, &f, approval, "Plan approval", &[bound, linked]).await;
    put(&db, &f, approval, "Plan node approval", &[bound, node]).await;
    put(&db, &f, approval, "Vastergard-approval", &[bound, bound]).await;
    let user = put(&db, &f, ACCOUNT, "planner@example.com", &[]).await;
    let contract = "INSERT INTO architecture_contract (tenant_id, project_id, kind, phase_code,
                                                       title, body)
         VALUES ($1, $2, 'delivery_contract', 'a', $3,
                 jsonb_build_object('links', jsonb_build_object('node', $4::uuid)))
         RETURNING id";
    let plan_contract: Uuid = sqlx::query_scalar(contract)
        .bind(f.tenant.as_uuid())
        .bind(bound)
        .bind("Plan contract")
        .bind(node)
        .fetch_one(&db.super_pool)
        .await
        .expect("a plan contract");
    let hidden_contract: Uuid = sqlx::query_scalar(
        "INSERT INTO architecture_contract (tenant_id, project_id, kind, phase_code, title)
         VALUES ($1, $2, 'delivery_contract', 'a', $3) RETURNING id",
    )
    .bind(f.tenant.as_uuid())
    .bind(bound)
    .bind("Vastergard-contract")
    .fetch_one(&db.super_pool)
    .await
    .expect("a contract beside leads without a link");
    let review = "INSERT INTO architecture_compliance_review (tenant_id, project_id, contract_id,
                                                               level, findings, reviewed_by)
         VALUES ($1, $2, $3, 'compliant', jsonb_build_array($4::text), $5) RETURNING id";
    let plan_review: Uuid = sqlx::query_scalar(review)
        .bind(f.tenant.as_uuid())
        .bind(bound)
        .bind(plan_contract)
        .bind("Plan review")
        .bind(user)
        .fetch_one(&db.super_pool)
        .await
        .expect("a plan review");
    let hidden_review: Uuid = sqlx::query_scalar(review)
        .bind(f.tenant.as_uuid())
        .bind(bound)
        .bind(hidden_contract)
        .bind("Vastergard-review")
        .bind(user)
        .fetch_one(&db.super_pool)
        .await
        .expect("a review of the unlinked contract");
    put(
        &db,
        &f,
        approval,
        "Plan contract approval",
        &[bound, plan_contract],
    )
    .await;
    put(
        &db,
        &f,
        approval,
        "Vastergard-contract-approval",
        &[bound, hidden_contract],
    )
    .await;
    put(
        &db,
        &f,
        "INSERT INTO project_baseline (tenant_id, project_id, taken_by, snapshot)
         VALUES ($1, $3, $4, jsonb_build_object(
                     'wbs', jsonb_build_array(
                         jsonb_build_object('id', $5::uuid, 'title', 'Plan copy')),
                     'register', jsonb_build_array(
                         jsonb_build_object('id', $6::uuid, 'title', $2::text)))) RETURNING id",
        "Vastergard-copy",
        &[bound, user, node, Uuid::now_v7()],
    )
    .await;
    // A run without a card names what it did in its steps.
    let run = put(
        &db,
        &f,
        "INSERT INTO run (tenant_id, project_id)
         SELECT $1, $3 WHERE $2 <> '' RETURNING id",
        "run",
        &[bound],
    )
    .await;
    put(
        &db,
        &f,
        "INSERT INTO run_step (tenant_id, action, run_id, position) VALUES ($1, $2, $3, 1)
         RETURNING id",
        "Vastergard-step",
        &[run],
    )
    .await;

    let data = snapshot(&db, f.tenant).await;
    let text = everything(&data);
    for public in [
        "Card BOUND",
        "Plan node",
        "Plan brief",
        "Plan risk",
        "Plan artifact",
        "Plan contract",
        "Plan review",
        "Plan approval",
        "Plan node approval",
        "Plan contract approval",
        "Plan copy",
        "Project BOUND",
    ] {
        assert!(text.contains(public), "{public} is part of the plan");
    }
    let found: Vec<&str> = text
        .match_indices("Vastergard")
        .map(|(at, _)| text[at..].split('"').next().unwrap_or_default())
        .collect();
    assert_eq!(found, [""; 0], "text beside leads without a link");
    assert_eq!(
        row_of(&data.architecture["contracts"], plan_contract)["title"],
        "Plan contract"
    );
    assert_eq!(
        row_of(&data.architecture["contracts"], hidden_contract)["withheld"],
        true
    );
    assert_eq!(
        row_of(&data.architecture["compliance_reviews"], plan_review)["findings"],
        serde_json::json!(["Plan review"])
    );
    assert_eq!(
        row_of(&data.architecture["compliance_reviews"], hidden_review)["withheld"],
        true
    );
    // The other rows of the project are counted.
    let items = data.msp["register_items"].as_array().expect("items");
    assert_eq!(items.len(), 3, "{items:?}");
    assert_eq!(
        items.iter().filter(|row| row["unlinked"] == true).count(),
        1,
        "{items:?}"
    );
}

/// @verify=PUBPROJ.14 — a proposal, contract, deal, delivery or commitment ties its project to a
/// customer, and a proposal's document is private also without a project or card.
#[tokio::test]
async fn sales_and_delivery_rows_tie_a_project_to_a_customer() {
    let (db, f) = fixture().await;
    let own = f.initiative_project;
    let user = put(&db, &f, ACCOUNT, "planner@example.com", &[]).await;
    let new_document = "INSERT INTO document (tenant_id, title, project_id, kind, status,
                                              publishable, published_at)
         VALUES ($1, $2, NULLIF($3, $1), 'document', 'active', true, now()) RETURNING id";
    let loose = put(
        &db,
        &f,
        new_document,
        "Offer for Vastergard",
        &[f.tenant.as_uuid()],
    )
    .await;
    let owned = put(&db, &f, new_document, "Offer for Vastergard", &[own]).await;
    let node = put(&db, &f, PLAN_NODE, "Node", &[own, f.initiative_card]).await;
    let deliverable = put(
        &db,
        &f,
        "INSERT INTO project_deliverable (tenant_id, name, project_id, kind)
         VALUES ($1, $2, $3, 'document') RETURNING id",
        "Deliverable",
        &[own],
    )
    .await;
    let far_contract = put(
        &db,
        &f,
        "INSERT INTO erp_contract (tenant_id, title) VALUES ($1, $2) RETURNING id",
        "A contract that names no project",
        &[],
    )
    .await;
    let opportunity = put(
        &db,
        &f,
        "INSERT INTO opportunity (tenant_id, source, card_id, owner_id) VALUES ($1, $2, $3, $4)
         RETURNING id",
        "sales",
        &[f.bound_card, user],
    )
    .await;
    assert!(has(
        &snapshot(&db, f.tenant).await.programme["projects"],
        own
    ));
    for (table, sql, ids) in [
        (
            "sales_proposal",
            "INSERT INTO sales_proposal (tenant_id, title, document_id) VALUES ($1, $2, $3)
             RETURNING id",
            vec![owned],
        ),
        (
            "sales_contract",
            "INSERT INTO sales_contract (tenant_id, title, document_id) VALUES ($1, $2, $3)
             RETURNING id",
            vec![owned],
        ),
        (
            "deal",
            "INSERT INTO deal (tenant_id, note, opportunity_id, proposal_document_id, owner_id)
             VALUES ($1, $2, $3, $4, $5) RETURNING id",
            vec![opportunity, owned, user],
        ),
        (
            "erp_delivery",
            "INSERT INTO erp_delivery (tenant_id, title, project_id) VALUES ($1, $2, $3)
             RETURNING id",
            vec![own],
        ),
        (
            "erp_delivery",
            "INSERT INTO erp_delivery (tenant_id, title, project_deliverable_id)
             VALUES ($1, $2, $3) RETURNING id",
            vec![deliverable],
        ),
        (
            "erp_commitment",
            "INSERT INTO erp_commitment (tenant_id, title, contract_id, project_id)
             VALUES ($1, $2, $3, $4) RETURNING id",
            vec![far_contract, own],
        ),
        (
            "erp_commitment",
            "INSERT INTO erp_commitment (tenant_id, title, contract_id, wbs_node_id)
             VALUES ($1, $2, $3, $4) RETURNING id",
            vec![far_contract, node],
        ),
    ] {
        put(&db, &f, sql, "Tie", &ids).await;
        assert_absent(&snapshot(&db, f.tenant).await, own, table);
        sqlx::query(sqlx::AssertSqlSafe(format!(
            "DELETE FROM {table} WHERE tenant_id = $1"
        )))
        .bind(f.tenant.as_uuid())
        .execute(&db.super_pool)
        .await
        .expect("remove the tie");
        let data = snapshot(&db, f.tenant).await;
        assert!(has(&data.programme["projects"], own), "{table} is gone");
    }
    let documents = snapshot(&db, f.tenant).await.artefacts["documents"].clone();
    assert!(has(&documents, loose), "an ordinary note is public");
    put(
        &db,
        &f,
        "INSERT INTO sales_proposal (tenant_id, title, document_id) VALUES ($1, $2, $3)
         RETURNING id",
        "Tie",
        &[loose],
    )
    .await;
    let documents = snapshot(&db, f.tenant).await.artefacts["documents"].clone();
    assert!(!has(&documents, loose), "a proposal is private by itself");
    assert!(has(&documents, owned));
}

/// @verify=PUBPROJ.8 — a plan node of a withheld card, and a node below it, has no text in the
/// plan, the hierarchy, the phases or a frozen baseline, while a node of a public card keeps its
/// own. An archive approval names its card in `meta` only; that reference is followed too.
#[tokio::test]
async fn a_withheld_card_has_no_text_in_the_plan() {
    let (db, f) = fixture().await;
    let lead = typed_card(
        &db,
        &f,
        "crm_lead",
        "Quillon Vastergard",
        None,
        serde_json::json!({}),
    )
    .await;
    let mut nodes: Vec<Uuid> = Vec::new();
    for (kind, title, card, below) in [
        (
            "work_package",
            "Serve Quillon Vastergard",
            Some(lead),
            false,
        ),
        ("deliverable", "Call Quillon Vastergard", None, true),
        ("phase", "Phase for Quillon Vastergard", None, true),
        ("work_package", "Public package", Some(f.bound_card), false),
    ] {
        let id: Uuid = sqlx::query_scalar(
            "INSERT INTO wbs_node (tenant_id, project_id, parent_id, kind, title, body, card_id,
                                   acceptance, evidence)
             VALUES ($1, $2, $3, $4, $5, $5, $6, jsonb_build_array($5::text),
                     jsonb_build_array($5::text))
             RETURNING id",
        )
        .bind(f.tenant.as_uuid())
        .bind(f.bound_project)
        .bind(nodes.first().copied().filter(|_| below))
        .bind(kind)
        .bind(title)
        .bind(card)
        .fetch_one(&db.super_pool)
        .await
        .expect("plan node");
        nodes.push(id);
    }
    let user: Uuid = sqlx::query_scalar(
        "INSERT INTO app_user (email, display_name)
         VALUES ('planner@example.com', 'Planner') RETURNING id",
    )
    .fetch_one(&db.super_pool)
    .await
    .expect("user");
    let copied: Vec<Value> = nodes
        .iter()
        .zip([
            "Quillon Vastergard",
            "Quillon Vastergard",
            "Quillon Vastergard",
            "Public package",
        ])
        .map(|(id, title)| serde_json::json!({ "id": id, "title": title, "status": "open" }))
        .collect();
    sqlx::query(
        "INSERT INTO project_baseline (tenant_id, project_id, snapshot, taken_by)
         VALUES ($1, $2, $3, $4)",
    )
    .bind(f.tenant.as_uuid())
    .bind(f.bound_project)
    .bind(serde_json::json!({ "wbs": copied, "register": [] }))
    .bind(user)
    .execute(&db.super_pool)
    .await
    .expect("baseline");
    let mut archives = Vec::new();
    for card in [lead, f.bound_card] {
        let id: Uuid = sqlx::query_scalar(
            "INSERT INTO approval (tenant_id, project_id, gate, kind, meta)
             VALUES ($1, $2, 'cards.archive', 'gate', $3) RETURNING id",
        )
        .bind(f.tenant.as_uuid())
        .bind(f.bound_project)
        .bind(serde_json::json!({
            "description": "Archive the named card",
            "proposed_input": {"id": card},
        }))
        .fetch_one(&db.super_pool)
        .await
        .expect("insert the archive approval");
        archives.push(id);
    }

    let data = snapshot(&db, f.tenant).await;
    for (name, section) in [
        ("msp", data.msp.to_string()),
        ("architecture", data.architecture.to_string()),
        ("work", data.work.to_string()),
    ] {
        assert!(!section.contains("Vastergard"), "{name} names the lead");
    }
    let plan = &data.msp["wbs_nodes"];
    for id in &nodes[..3] {
        let row = row_of(plan, *id);
        assert!(row["title"].is_null(), "{row}");
        assert_eq!(row["withheld"], true, "{row}");
        assert_eq!(row["status"], "open", "the state stays: {row}");
    }
    assert_eq!(row_of(plan, nodes[3])["title"], "Public package");
    let listed = data.msp["hierarchy"].to_string();
    assert!(listed.contains("Public package"), "{listed}");
    assert!(listed.contains(&nodes[0].to_string()), "{listed}");
    let approvals = &data.work["approvals"];
    assert_eq!(
        row_of(approvals, archives[0])["meta"],
        serde_json::json!({})
    );
    assert_eq!(
        row_of(approvals, archives[1])["meta"]["description"],
        "Archive the named card"
    );
}

/// @verify=PUBPROJ.9 — a person is named only when they are a member of the tenant. The engine
/// stores an approver, author, reviewer or owner who is not one, and the pack then says
/// `non-member` instead of the name.
#[tokio::test]
async fn a_person_is_named_only_when_they_are_a_member() {
    let (db, f) = fixture().await;
    let tenant = f.tenant.as_uuid();
    let mut people = Vec::new();
    for (email, name) in [
        ("ada@example.com", "Ada Member"),
        ("perrin@example.com", "Perrin Oakhollow"),
    ] {
        let id: Uuid = sqlx::query_scalar(
            "INSERT INTO app_user (email, display_name) VALUES ($1, $2) RETURNING id",
        )
        .bind(email)
        .bind(name)
        .fetch_one(&db.super_pool)
        .await
        .expect("account");
        people.push(id);
    }
    sqlx::query("INSERT INTO membership (tenant_id, user_id, role) VALUES ($1, $2, 'member')")
        .bind(tenant)
        .bind(people[0])
        .execute(&db.super_pool)
        .await
        .expect("membership");
    let approval: Uuid = sqlx::query_scalar(
        "INSERT INTO approval (tenant_id, project_id, gate, kind, status)
         VALUES ($1, $2, 'design_board', 'gate', 'approved') RETURNING id",
    )
    .bind(tenant)
    .bind(f.bound_project)
    .fetch_one(&db.super_pool)
    .await
    .expect("board approval");
    for person in &people {
        for statement in [
            "INSERT INTO approval_decision (tenant_id, approval_id, approver_id, decision)
             VALUES ($1, $2, $3, 'approve')",
            "INSERT INTO comment (tenant_id, card_id, author_id, body)
             VALUES ($1, $2, $3, 'A comment')",
            "INSERT INTO project_baseline (tenant_id, project_id, snapshot, taken_by, approved_by)
             VALUES ($1, $2, '{}'::jsonb, $3, $3)",
        ] {
            let about = if statement.contains("approval_decision") {
                approval
            } else if statement.contains("comment") {
                f.bound_card
            } else {
                f.bound_project
            };
            sqlx::query(statement)
                .bind(tenant)
                .bind(about)
                .bind(person)
                .execute(&db.super_pool)
                .await
                .expect("a row that names a person");
        }
    }

    let data = snapshot(&db, f.tenant).await;
    let board = row_of(&data.architecture["board_decisions"], approval);
    for (rows, id, name) in [
        (
            &data.work["approval_decisions"],
            "approver_id",
            "approver_name",
        ),
        (&board["decisions"], "approver_id", "approver_name"),
        (&data.work["comments"], "author_id", "author_name"),
        (&data.msp["project_baselines"], "taken_by", "taken_by_name"),
        (
            &data.msp["project_baselines"],
            "approved_by",
            "approved_by_name",
        ),
    ] {
        for (person, shown) in people.iter().zip(["Ada Member", "non-member"]) {
            let row = rows
                .as_array()
                .expect("rows")
                .iter()
                .find(|row| row[id] == serde_json::json!(person))
                .expect("the row is still counted");
            assert_eq!(row[name], shown, "{row}");
        }
    }
}

/// #4599 review F3 — a public card's plan node, checklist and work-package spec lose derived
/// text that names withheld work, and a clean node, checklist and card keep theirs. Names are
/// invented.
#[tokio::test]
async fn withheld_work_leaves_no_text_in_plan_nodes_or_card_parts() {
    let (db, f) = fixture().await;
    let tenant = f.tenant.as_uuid();
    // A card whose type is off the allow-list is withheld, so its id must not surface in any
    // derived text.
    let hidden_card = card_on(
        &db,
        f.tenant,
        f.bound_board,
        "support_ticket",
        "Quillon Vastergard",
        None,
        serde_json::json!({}),
    )
    .await;

    let node = "INSERT INTO wbs_node (tenant_id, kind, title, project_id, card_id, parent_id)
         VALUES ($1, 'work_package', $2, $3, $4, $5) RETURNING id";
    let public_node: Uuid = sqlx::query_scalar(node)
        .bind(tenant)
        .bind("Public package")
        .bind(f.bound_project)
        .bind(Some(f.bound_card))
        .bind(None::<Uuid>)
        .fetch_one(&db.super_pool)
        .await
        .expect("public node");
    let named_node: Uuid = sqlx::query_scalar(node)
        .bind(tenant)
        .bind(format!("Serve {hidden_card}"))
        .bind(f.bound_project)
        .bind(Some(f.bound_card))
        .bind(None::<Uuid>)
        .fetch_one(&db.super_pool)
        .await
        .expect("node naming withheld work");
    let child_node: Uuid = sqlx::query_scalar(node)
        .bind(tenant)
        .bind("Call Quillon Vastergard")
        .bind(f.bound_project)
        .bind(Some(f.bound_card))
        .bind(Some(named_node))
        .fetch_one(&db.super_pool)
        .await
        .expect("node below the withheld one");

    // A checklist on a public card that names the withheld card, and a clean checklist.
    let task_card = card_on(
        &db,
        f.tenant,
        f.bound_board,
        "development_chore",
        "Task card",
        None,
        serde_json::json!({}),
    )
    .await;
    let task_list: Uuid = sqlx::query_scalar(
        "INSERT INTO task_list (tenant_id, card_id, name, position)
         VALUES ($1, $2, $3, 0) RETURNING id",
    )
    .bind(tenant)
    .bind(task_card)
    .bind(format!("Call {hidden_card}"))
    .fetch_one(&db.super_pool)
    .await
    .expect("task list");
    sqlx::query(
        "INSERT INTO task (tenant_id, task_list_id, name, position)
         VALUES ($1, $2, 'Follow up', 0)",
    )
    .bind(tenant)
    .bind(task_list)
    .execute(&db.super_pool)
    .await
    .expect("task");
    let clean_card = card_on(
        &db,
        f.tenant,
        f.bound_board,
        "development_chore",
        "Clean card",
        None,
        serde_json::json!({}),
    )
    .await;
    let clean_list: Uuid = sqlx::query_scalar(
        "INSERT INTO task_list (tenant_id, card_id, name, position)
         VALUES ($1, $2, 'Steps', 0) RETURNING id",
    )
    .bind(tenant)
    .bind(clean_card)
    .fetch_one(&db.super_pool)
    .await
    .expect("clean task list");
    sqlx::query(
        "INSERT INTO task (tenant_id, task_list_id, name, position)
         VALUES ($1, $2, 'Do it', 0)",
    )
    .bind(tenant)
    .bind(clean_list)
    .execute(&db.super_pool)
    .await
    .expect("clean task");

    // A card whose verified DoD evidence names the withheld card.
    let spec_card = card_on(
        &db,
        f.tenant,
        f.bound_board,
        "development_chore",
        "Spec card",
        None,
        serde_json::json!({}),
    )
    .await;
    let mut tx = store::begin_scoped(&db.owner, f.tenant)
        .await
        .expect("scoped tx");
    store::work_package_spec::upsert_tx(
        &mut tx,
        f.tenant,
        spec_card,
        &store::work_package_spec::NewWorkPackageSpec {
            story_persona: "a programme owner".to_owned(),
            story_action: "read the work package's spec".to_owned(),
            story_benefit: "the record shows the delivery standard".to_owned(),
            feature: SPEC_FEATURE.to_owned(),
            dor: serde_json::json!({}),
        },
    )
    .await
    .expect("insert the work-package spec");
    tx.commit().await.expect("commit the spec");
    let run: Uuid = sqlx::query_scalar(
        "INSERT INTO run (tenant_id, card_id, project_id, status, scenario_keys,
                          work_package_spec_version)
         VALUES ($1, $2, $3, 'succeeded', ARRAY['the-spec-is-published']::text[],
                 (SELECT version FROM work_package_spec WHERE tenant_id = $1 AND card_id = $2))
         RETURNING id",
    )
    .bind(tenant)
    .bind(spec_card)
    .bind(f.bound_project)
    .fetch_one(&db.super_pool)
    .await
    .expect("the succeeded run");
    sqlx::query(
        "INSERT INTO approval (tenant_id, card_id, gate, kind, status, meta)
         VALUES ($1, $2, 'card_done', 'gate', 'approved', $3)",
    )
    .bind(tenant)
    .bind(spec_card)
    .bind(serde_json::json!({
        "evidence": [{
            "scenario": "the-spec-is-published",
            "run_id": run.to_string(),
            "note": hidden_card.to_string(),
        }],
        "evidence_source": "executed",
    }))
    .execute(&db.super_pool)
    .await
    .expect("the approved card_done gate");

    let data = snapshot(&db, f.tenant).await;
    let text = everything(&data);
    assert!(
        !text.contains("Quillon Vastergard"),
        "withheld work is named in derived text"
    );
    assert_eq!(
        row_of(&data.msp["wbs_nodes"], public_node)["title"],
        "Public package"
    );
    for id in [named_node, child_node] {
        let row = row_of(&data.msp["wbs_nodes"], id);
        assert!(row["title"].is_null(), "{row}");
        assert_eq!(row["withheld"], true, "{row}");
    }
    assert_withheld(&row_of(&data.work["cards"], task_card));
    assert_withheld(&row_of(&data.work["cards"], spec_card));
    let clean = row_of(&data.work["cards"], clean_card);
    assert_eq!(clean["name"], "Clean card", "{clean}");
    assert_eq!(clean["task_lists"][0]["name"], "Steps", "{clean}");
    assert_eq!(
        clean["task_lists"][0]["tasks"][0]["name"], "Do it",
        "{clean}"
    );
}
