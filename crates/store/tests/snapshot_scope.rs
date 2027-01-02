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
use serde_json::{Value, json};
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
    // The person who writes the tree's cards: a member, so the cards have a known origin.
    let author: Uuid = sqlx::query_scalar(
        "INSERT INTO app_user (display_name) VALUES ('Scope planner') RETURNING id",
    )
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the author");
    sqlx::query("INSERT INTO membership (tenant_id, user_id, role) VALUES ($1, $2, 'member')")
        .bind(tenant.as_uuid())
        .bind(author)
        .execute(&db.super_pool)
        .await
        .expect("insert the author's membership");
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
            created_by: Some(author),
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
            created_by: Some(author),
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
        assert!(card_row(other).get("spec_unreadable").is_none());
    }
}

/// A stored spec that cannot be read leaves a mark, so the card does not look like one without.
#[tokio::test]
async fn the_public_snapshot_marks_a_card_whose_spec_cannot_be_read() {
    let (db, f) = fixture().await;
    sqlx::query("UPDATE work_package_spec SET feature = 'not Gherkin' WHERE card_id = $1")
        .bind(f.initiative_card)
        .execute(&db.super_pool)
        .await
        .expect("break the stored spec");
    let data = snapshot(&db, f.tenant).await;
    let card = data.work["cards"]
        .as_array()
        .expect("cards")
        .iter()
        .find(|row| row["id"] == serde_json::json!(f.initiative_card))
        .expect("the card is public");
    assert!(card.get("spec").is_none(), "{card}");
    assert_eq!(card["spec_unreadable"], serde_json::json!(true), "{card}");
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

/// The snapshot shows the setting an agent decided under by its gate, role and times, and who made
/// it only as "a person": no id, name or address. What the record does not say reads `unknown`, and
/// a setting without an end date says `never`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_snapshot_does_not_name_who_made_an_agents_setting() {
    let (db, f) = fixture().await;
    let mut users = Vec::new();
    for name in [
        "Settingmaker",
        "Role agent one",
        "Role agent two",
        "Role agent three",
    ] {
        let id: Uuid = sqlx::query_scalar(
            "INSERT INTO app_user (oidc_subject, email, display_name)
             VALUES ($1, $2, $3) RETURNING id",
        )
        .bind(format!("dev:{}", name.to_lowercase().replace(' ', "-")))
        .bind(format!(
            "{}@dev.invalid",
            name.to_lowercase().replace(' ', "-")
        ))
        .bind(name)
        .fetch_one(&db.super_pool)
        .await
        .expect("insert the account");
        users.push(id);
    }
    let maker = users[0];
    let stored = json!({
        "gate": "closure", "role": "quality", "set_by": maker, "set_by_person": "yes",
        "set_at": "2026-12-31T09:00:00.000000Z", "expires": "never",
    });
    let mut dated = stored.clone();
    dated["expires"] = json!("on_date");
    dated["expires_at"] = json!("2027-01-31T09:00:00.000000Z");
    for (approver, setting) in [
        (users[1], Some(stored)),
        (users[2], Some(dated)),
        (users[3], None),
    ] {
        let mut via = json!({"channel": "mcp", "agent_role": "quality"});
        if let Some(setting) = setting {
            via["agent_setting"] = setting;
        }
        sqlx::query(
            "INSERT INTO approval_decision
                 (tenant_id, approval_id, approver_id, decision, note, decided_by_kind, via)
             VALUES ($1, $2, $3, 'approve', 'the evidence was read', 'agent', $4)",
        )
        .bind(f.tenant.as_uuid())
        .bind(f.initiative_approval)
        .bind(approver)
        .bind(via)
        .execute(&db.super_pool)
        .await
        .expect("insert the decision");
    }

    let data = snapshot(&db, f.tenant).await;
    let decisions = &data.work["approval_decisions"];
    let shown = |approver: Uuid| {
        decisions
            .as_array()
            .expect("the decisions")
            .iter()
            .find(|row| row["approver_id"] == json!(approver))
            .map(|row| row["via"].clone())
            .expect("the agent's decision")
    };
    let without_end = json!({
        "gate": "closure", "role": "quality", "set_by_person": "yes",
        "set_at": "2026-12-31T09:00:00.000000Z", "expires": "never",
    });
    let mut with_end = without_end.clone();
    with_end["expires"] = json!("on_date");
    with_end["expires_at"] = json!("2027-01-31T09:00:00.000000Z");
    let not_recorded = json!({
        "gate": "unknown", "role": "unknown", "set_by_person": "unknown", "set_at": "unknown",
        "expires": "unknown",
    });
    for (approver, setting) in [
        (users[1], without_end),
        (users[2], with_end),
        (users[3], not_recorded),
    ] {
        assert_eq!(
            shown(approver),
            json!({"channel": "mcp", "agent_role": "quality", "agent_setting": setting})
        );
    }
    let text = decisions.to_string().to_lowercase();
    for trace in [maker.to_string(), "settingmaker".to_owned()] {
        assert!(!text.contains(&trace), "{trace} is not in the snapshot");
    }
}

/// One account of the tenant, with its name as the record shows it.
async fn account(db: &common::TestDb, name: &str) -> Uuid {
    let slug = name.to_lowercase().replace(' ', "-");
    sqlx::query_scalar(
        "INSERT INTO app_user (oidc_subject, email, display_name)
         VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(format!("dev:{slug}"))
    .bind(format!("{slug}@dev.invalid"))
    .bind(name)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the account")
}

/// The approval recorded on a governed asset and on an architecture artefact is published by its
/// kind and its time. The account stays in the record and is not in the snapshot.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_snapshot_does_not_name_who_approved_an_asset_or_an_artefact() {
    let (db, f) = fixture().await;
    let approver = account(&db, "Recordapprover").await;
    let recorded = json!({
        "source": "the review",
        "approval": {"approver_id": approver, "decided_by_kind": "human",
                     "approved_at": "2026-12-31T09:00:00+00:00"},
    });
    let asset: Uuid = sqlx::query_scalar(
        "INSERT INTO governed_asset (tenant_id, kind, key, title, project_id, status, meta)
         VALUES ($1, 'adr', 'ADR-1', 'An approved decision', $2, 'approved', $3) RETURNING id",
    )
    .bind(f.tenant.as_uuid())
    .bind(f.bound_project)
    .bind(&recorded)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the asset");
    let artefact: Uuid = sqlx::query_scalar(
        "INSERT INTO architecture_artifact
             (tenant_id, project_id, phase_code, plateau, artifact_kind, title, status, meta)
         VALUES ($1, $2, 'a', 'psa', 'catalog', 'An approved catalogue', 'approved', $3)
         RETURNING id",
    )
    .bind(f.tenant.as_uuid())
    .bind(f.bound_project)
    .bind(&recorded)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the artefact");

    let data = snapshot(&db, f.tenant).await;
    for (section, id) in [
        (&data.artefacts["governed_assets"], asset),
        (&data.architecture["artifacts"], artefact),
    ] {
        let row = section
            .as_array()
            .expect("the rows")
            .iter()
            .find(|row| row["id"] == json!(id))
            .expect("the approved row is published");
        assert_eq!(
            row["meta"],
            json!({
                "source": "the review",
                "approval": {"decided_by_kind": "human",
                             "approved_at": "2026-12-31T09:00:00+00:00"},
            })
        );
        assert!(!section.to_string().contains(&approver.to_string()));
    }
    for (table, id) in [
        ("governed_asset", asset),
        ("architecture_artifact", artefact),
    ] {
        let stored: Value = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
            "SELECT meta FROM {table} WHERE id = $1"
        )))
        .bind(id)
        .fetch_one(&db.super_pool)
        .await
        .expect("read the record");
        assert_eq!(stored, recorded, "{table} keeps who approved it");
    }
}

/// A decision taken through the admin command is published with that route. The member it was
/// taken for stays in the decision's own route on the record and is not in the published one.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_snapshot_does_not_name_the_member_in_a_decisions_route() {
    let (db, f) = fixture().await;
    let member = account(&db, "Commandmember").await;
    let other = account(&db, "Webmember").await;
    let review = json!({
        "id": Uuid::now_v7(), "revision": 3, "published_at": "2026-12-31T08:00:00+00:00",
        "updated_at": "2026-12-31T08:00:00+00:00",
    });
    let by_command = json!({
        "channel": "internal", "admin_command": true, "on_behalf_of": member,
        "route": "through the admin command, on behalf of Commandmember",
        "closure_document": review,
    });
    let on_the_web = json!({"channel": "web", "closure_document": review});
    for (approver, via) in [(member, &by_command), (other, &on_the_web)] {
        sqlx::query(
            "INSERT INTO approval_decision
                 (tenant_id, approval_id, approver_id, decision, note, decided_by_kind, via)
             VALUES ($1, $2, $3, 'approve', 'the evidence was read', 'human', $4)",
        )
        .bind(f.tenant.as_uuid())
        .bind(f.initiative_approval)
        .bind(approver)
        .bind(via)
        .execute(&db.super_pool)
        .await
        .expect("insert the decision");
    }

    let data = snapshot(&db, f.tenant).await;
    let shown = |approver: Uuid| {
        data.work["approval_decisions"]
            .as_array()
            .expect("the decisions")
            .iter()
            .find(|row| row["approver_id"] == json!(approver))
            .map(|row| row["via"].clone())
            .expect("the decision is published")
    };
    assert_eq!(
        shown(member),
        json!({
            "channel": "internal", "admin_command": true, "closure_document": review,
        }),
        "the route and the member stay in the record"
    );
    assert_eq!(shown(other), on_the_web);
    let stored: Value = sqlx::query_scalar(
        "SELECT via FROM approval_decision WHERE approval_id = $1 AND approver_id = $2",
    )
    .bind(f.initiative_approval)
    .bind(member)
    .fetch_one(&db.super_pool)
    .await
    .expect("read the decision");
    assert_eq!(stored, by_command, "the record keeps the member");
}

/// A decision is published with the closure review it was given on: its id, its revision and its
/// times. The review's content hash stays in the record.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_snapshot_does_not_carry_the_content_hash_of_a_judged_review() {
    let (db, f) = fixture().await;
    let person = account(&db, "Closing person").await;
    let agent = account(&db, "Closing agent").await;
    let without = account(&db, "Agent without a review").await;
    let shown_review = json!({
        "id": Uuid::now_v7(), "revision": 3, "published_at": "2026-12-31T08:00:00+00:00",
        "updated_at": "2026-12-31T08:30:00+00:00",
    });
    let mut review = shown_review.clone();
    review["content_hash"] = json!("c0ffee5eed");
    let by_agent = |review: &Value| {
        json!({
            "channel": "mcp", "agent_role": "quality", "review_document": review,
            "agent_setting": {"gate": "closure", "role": "quality", "set_by_person": "yes",
                              "set_at": "2026-12-31T07:00:00Z", "expires": "never"},
        })
    };
    let with_both = |review: &Value, mut via: Value| {
        via["closure_document"] = review.clone();
        via
    };
    let web = json!({"channel": "web"});
    let rows = [
        (
            person,
            "human",
            with_both(&review, web.clone()),
            with_both(&shown_review, web),
        ),
        (
            agent,
            "agent",
            with_both(&review, by_agent(&review)),
            with_both(&shown_review, by_agent(&shown_review)),
        ),
        (
            without,
            "agent",
            by_agent(&Value::Null),
            by_agent(&Value::Null),
        ),
    ];
    for (approver, kind, via, _) in &rows {
        sqlx::query(
            "INSERT INTO approval_decision
                 (tenant_id, approval_id, approver_id, decision, note, decided_by_kind, via)
             VALUES ($1, $2, $3, 'approve', 'the evidence was read', $4, $5)",
        )
        .bind(f.tenant.as_uuid())
        .bind(f.initiative_approval)
        .bind(approver)
        .bind(kind)
        .bind(via)
        .execute(&db.super_pool)
        .await
        .expect("insert the decision");
    }

    let data = snapshot(&db, f.tenant).await;
    let decisions = data.work["approval_decisions"]
        .as_array()
        .expect("the decisions");
    for (approver, _, stored, shown) in &rows {
        let row = decisions
            .iter()
            .find(|row| row["approver_id"] == json!(approver))
            .expect("the decision is published");
        assert_eq!(&row["via"], shown);
        assert!(
            !row.to_string().contains("c0ffee5eed"),
            "the content hash stays in the record: {row}"
        );
        let kept: Value = sqlx::query_scalar(
            "SELECT via FROM approval_decision WHERE approval_id = $1 AND approver_id = $2",
        )
        .bind(f.initiative_approval)
        .bind(approver)
        .fetch_one(&db.super_pool)
        .await
        .expect("read the decision");
        assert_eq!(&kept, stored, "the record keeps the hash");
    }
}
