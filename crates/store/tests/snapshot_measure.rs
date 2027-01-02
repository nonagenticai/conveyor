#![forbid(unsafe_code)]
//! The delivery view's data: each project's observed activity window, parent/child cards, and the
//! per-project and per-card spend the portfolio and kanban read (SPEC_V2 §5.1; issue #528).
//!
//! The boundary suite (`snapshot_scope.rs`) proves *which* projects are public. This one proves
//! what the public rows carry once a project is in: the activity window the Gantt draws, the
//! `card.parent_card_id` the kanban groups by, and the priced/unpriced split — never a zero for a
//! model with no commercial price.

use crate::common;

use conveyor_domain::TenantId;
use conveyor_domain::inference::{CacheStatus, Usage};
use conveyor_store as store;
use conveyor_store::inference::NewInferenceCall;
use rust_decimal::Decimal;
use serde_json::Value;
use uuid::Uuid;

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

struct Project {
    project: Uuid,
    board: Uuid,
    list: Uuid,
    card_type: Uuid,
    card: Uuid,
    package: Uuid,
    run: Uuid,
}

/// One project with a board, a lane, a card, a run and a parent card with two children.
async fn project_tree(
    db: &common::TestDb,
    tenant: TenantId,
    programme: Option<Uuid>,
    key: &str,
) -> Project {
    let mut tx = store::begin_scoped(&db.owner, tenant)
        .await
        .expect("scoped tx");
    let mut new = store::project::NewProject::new(key, format!("Project {key}"));
    new.programme_id = programme;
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
    let list = store::list::insert_list_tx(
        &mut tx,
        tenant,
        &store::list::NewList::new(
            board.id,
            "Active",
            Decimal::ZERO,
            conveyor_domain::ListKind::Active,
        ),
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
            list_id: list.id,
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
    // A work package (parent card) with two child cards, on the same lane.
    let package = store::card::insert_card_tx(
        &mut tx,
        tenant,
        &store::card::NewCard {
            list_id: list.id,
            card_type_id: card_type,
            name: format!("Work package {key}"),
            description: String::new(),
            position: Decimal::new(1, 0),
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
    .expect("insert the work package");
    for (position, suffix) in [(2, "a"), (3, "b")] {
        store::card::insert_card_tx(
            &mut tx,
            tenant,
            &store::card::NewCard {
                list_id: list.id,
                card_type_id: card_type,
                name: format!("Child {suffix} of {key}"),
                description: String::new(),
                position: Decimal::new(position, 0),
                parent_card_id: Some(package.id),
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
        .expect("insert a child card");
    }
    let run = store::run::insert_run_tx(
        &mut tx,
        tenant,
        &store::run::NewRun::new(project.id, Some(card.id)),
    )
    .await
    .expect("insert the run");
    tx.commit().await.expect("commit the fixture");
    Project {
        project: project.id,
        board: board.id,
        list: list.id,
        card_type,
        card: card.id,
        package: package.id,
        run: run.id,
    }
}

fn call<'a>(
    model: &'a str,
    run: Uuid,
    prompt_tokens: i32,
    completion_tokens: i32,
) -> NewInferenceCall<'a> {
    let usage = Some(Usage {
        prompt_tokens,
        completion_tokens,
        total_tokens: prompt_tokens + completion_tokens,
        cache_creation_input_tokens: 0,
        cache_read_input_tokens: 0,
    });
    NewInferenceCall {
        action_invocation_id: None,
        trace_id: None,
        correlation_id: None,
        caller_kind: "agent_run",
        run_id: Some(run),
        run_step_id: None,
        conversation_turn_id: None,
        eval_run_id: None,
        prompt_ref: None,
        prompt_version: None,
        prompt_sha256: None,
        call_role: None,
        model,
        served_model: None,
        usage,
        cache_status: CacheStatus::of(usage.as_ref()).as_str(),
        usage_unit: None,
        usage_units: None,
        latency_ms: 1,
        outcome: "ok",
    }
}

#[tokio::test]
async fn the_snapshot_attributes_tokens_and_cost_by_project_and_card() {
    let db = common::TestDb::fresh().await;
    let tenant_id: Uuid = sqlx::query_scalar(
        "INSERT INTO tenant (slug, name) VALUES ('delivery-a', 'Delivery A') RETURNING id",
    )
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the tenant");
    let tenant = TenantId::from_uuid(tenant_id).expect("non-nil tenant");
    let programme: Uuid = sqlx::query_scalar(
        "INSERT INTO programme (tenant_id, name) VALUES ($1, 'Delivery programme') RETURNING id",
    )
    .bind(tenant_id)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the programme");

    let public = project_tree(&db, tenant, Some(programme), "PUBLIC").await;
    let hidden = project_tree(&db, tenant, None, "DRAFT").await;
    // Make the second project a draft, so the snapshot boundary excludes it and its calls.
    sqlx::query("UPDATE project SET status = 'draft' WHERE id = $1")
        .bind(hidden.project)
        .execute(&db.super_pool)
        .await
        .expect("mark the hidden project draft");
    // A standalone active project with a board and no card: the boundary publishes it (it has
    // work attached), but it has no observed event, so it must not appear in `project_activity`.
    // The page draws no bar for it rather than inventing one from `project.created_at`.
    let silent = {
        let mut tx = store::begin_scoped(&db.owner, tenant)
            .await
            .expect("scoped tx");
        let project = store::project::insert_project_tx(
            &mut tx,
            tenant,
            &store::project::NewProject::new("SILENT", "Project SILENT"),
        )
        .await
        .expect("insert the silent project");
        store::board::insert_board_tx(
            &mut tx,
            tenant,
            &store::board::NewBoard::new(project.id, "Silent board"),
        )
        .await
        .expect("insert the silent board");
        tx.commit().await.expect("commit the silent fixture");
        project.id
    };

    // One priced call (local-llm has a commercial price from migration 0045) and one call on a
    // model with no price row, both on the public card's run.
    let mut tx = store::begin_scoped(&db.owner, tenant)
        .await
        .expect("scoped tx");
    let priced = store::inference::capture_and_maybe_audit_tx(
        &mut tx,
        tenant,
        &call("local-llm", public.run, 1_000, 500),
    )
    .await;
    assert!(priced.recorded, "the priced call is recorded: {priced:?}");
    let unpriced = store::inference::capture_and_maybe_audit_tx(
        &mut tx,
        tenant,
        &call("unpriced-model-x", public.run, 10, 5),
    )
    .await;
    assert!(
        unpriced.recorded,
        "the unpriced call is recorded: {unpriced:?}"
    );
    store::inference::capture_and_maybe_audit_tx(
        &mut tx,
        tenant,
        &call("local-llm", hidden.run, 9_000, 9_000),
    )
    .await;
    // A priced tool call on the public run, and one the destination did not meter: the totals
    // sum the ledger's own recorded cost, so a NULL cost contributes nothing.
    let toolkit: Uuid = sqlx::query_scalar(
        "INSERT INTO toolkit (tenant_id, key, toolkit_version, title, service, owner, status)
         VALUES ($1, 'echo', 1, 'Echo toolkit', 'echo', 'platform', 'published') RETURNING id",
    )
    .bind(tenant.as_uuid())
    .fetch_one(&mut *tx)
    .await
    .expect("insert the toolkit");
    let tool: Uuid = sqlx::query_scalar(
        "INSERT INTO tool (tenant_id, toolkit_id, key, input_schema, effect, timeout_secs,
                           handler_action, status)
         VALUES ($1, $2, 'ping', '{}'::jsonb, 'read', 30, 'echo.ping', 'published')
         RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(toolkit)
    .fetch_one(&mut *tx)
    .await
    .expect("insert the tool");
    let input_hash = "0".repeat(64);
    for cost in [Some(Decimal::new(500, 6)), None] {
        store::tool::insert_call(
            &mut tx,
            tenant,
            &store::tool::NewToolCall {
                run_id: Some(public.run),
                run_step_id: None,
                card_id: None,
                tool_id: tool,
                binding_id: None,
                tool_key: "echo.ping",
                toolkit_key: "echo",
                toolkit_version: 1,
                input_hash: &input_hash,
                status: "ok",
                http_status: Some(200),
                latency_ms: 5,
                request_bytes: None,
                response_bytes: None,
                cost,
                error_class: None,
                error_message: None,
                resume_token: None,
                input: None,
            },
        )
        .await
        .expect("insert the tool call");
    }
    tx.commit().await.expect("commit the calls");

    let data = snapshot(&db, tenant).await;
    let measure = &data.measure["inference"];

    // The tenant-wide totals carry money: the cost derived at read time (D52), the tool ledger's
    // recorded spend, and the count of calls the price join cannot price.
    let totals = &measure["totals"];
    assert_eq!(totals["calls"], 3, "all three calls, the draft's included");
    assert_eq!(
        totals["unpriced_calls"], 1,
        "the unpriced model is counted in the totals"
    );
    let total_cost = totals["cost_usd"]
        .as_f64()
        .expect("cost_usd is a JSON number, not a string");
    // 0.00028 (1k prompt + 500 completion) + 0.00378 (the draft project's 9k/9k call).
    assert!(
        (total_cost - 0.004_06).abs() < 1e-9,
        "derived cost over every row: {total_cost}"
    );
    let tool_cost = totals["tool_cost_usd"]
        .as_f64()
        .expect("tool_cost_usd is a JSON number, not a string");
    assert!(
        (tool_cost - 0.000_5).abs() < 1e-9,
        "the tool ledger's recorded cost: {tool_cost}"
    );

    let by_project = measure["by_project"].as_array().expect("by_project");
    assert_eq!(
        by_project.len(),
        1,
        "only the public project is in the spend roll-up: {by_project:?}"
    );
    let row = &by_project[0];
    assert_eq!(
        row["project_id"],
        serde_json::json!(public.project.to_string())
    );
    assert_eq!(row["calls"], 2);
    assert_eq!(row["prompt_tokens"], 1_010);
    assert_eq!(row["completion_tokens"], 505);
    assert_eq!(row["total_tokens"], 1_515);
    assert_eq!(row["priced_calls"], 1);
    assert_eq!(
        row["unpriced_calls"], 1,
        "a model with no price is counted, never rendered as free"
    );
    let cost: f64 = row["cost_usd"]
        .as_str()
        .expect("money is a decimal string")
        .parse()
        .expect("a decimal");
    // 1000 prompt at 0.14/1M + 500 completion at 0.28/1M = 0.00028.
    assert!(
        (cost - 0.000_28).abs() < 1e-9,
        "the priced call's cost is exact: {cost}"
    );

    let by_card = measure["by_card"].as_array().expect("by_card");
    assert_eq!(by_card.len(), 1, "only the public card: {by_card:?}");
    assert_eq!(
        by_card[0]["card_id"],
        serde_json::json!(public.card.to_string())
    );
    assert_eq!(by_card[0]["calls"], 2);

    // The activity window is present for the public project and absent for the draft.
    let activity = data.work["project_activity"]
        .as_array()
        .expect("project_activity");
    let window = activity
        .iter()
        .find(|row| row["project_id"] == serde_json::json!(public.project.to_string()))
        .expect("the public project has an activity window");
    assert!(window["started_at"].is_string(), "a start is recorded");
    assert!(
        window["last_activity_at"].is_string(),
        "a last activity is recorded"
    );
    assert!(
        !activity
            .iter()
            .any(|row| row["project_id"] == serde_json::json!(hidden.project.to_string())),
        "the draft project's window is not public"
    );
    // The silent project is public (active, with a board) but has no event: no window, so the
    // page has no bar to draw and must say "no dated activity".
    assert!(
        data.programme["projects"]
            .as_array()
            .expect("projects")
            .iter()
            .any(|row| row["id"] == serde_json::json!(silent.to_string())),
        "an active standalone project with a board is published"
    );
    assert!(
        !activity
            .iter()
            .any(|row| row["project_id"] == serde_json::json!(silent.to_string())),
        "a project with no observed event has no activity window"
    );

    // The kanban groups by parent_card_id; the snapshot carries it.
    let cards = data.work["cards"].as_array().expect("cards");
    let children: Vec<&Value> = cards
        .iter()
        .filter(|row| row["board_id"] == serde_json::json!(public.board.to_string()))
        .filter(|row| !row["parent_card_id"].is_null())
        .collect();
    assert_eq!(children.len(), 2, "two child cards are published");
    assert!(
        children
            .iter()
            .all(|row| row["parent_card_id"] == serde_json::json!(public.package.to_string())),
        "a child names its work package: {children:?}"
    );
}

/// A tenant, its programme and one programme-bound project with a board, lane, card type and
/// card — enough for every derived section to have a public project to describe.
async fn programme_fixture() -> (common::TestDb, TenantId, Uuid, Project) {
    let db = common::TestDb::fresh().await;
    let tenant_id: Uuid = sqlx::query_scalar(
        "INSERT INTO tenant (slug, name) VALUES ('delivery-msp', 'Delivery MSP') RETURNING id",
    )
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the tenant");
    let tenant = TenantId::from_uuid(tenant_id).expect("non-nil tenant");
    let programme: Uuid = sqlx::query_scalar(
        "INSERT INTO programme (tenant_id, name) VALUES ($1, 'MSP programme') RETURNING id",
    )
    .bind(tenant_id)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the programme");
    let project = project_tree(&db, tenant, Some(programme), "MSP").await;
    (db, tenant, programme, project)
}

/// A bare programme-bound project row, for the dependency and tranche sections.
async fn project_row(db: &common::TestDb, tenant: TenantId, programme: Uuid, key: &str) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name, programme_id)
         VALUES ($1, $2, $3, $4) RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(key)
    .bind(format!("Project {key}"))
    .bind(programme)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the project")
}

/// The reviewer a compliance review and a tranche review must name.
async fn reviewer(db: &common::TestDb) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO app_user (oidc_subject, email, display_name)
         VALUES ($1, 'reviewer@delivery.invalid', 'Delivery Reviewer') RETURNING id",
    )
    .bind(format!("reviewer-{}", Uuid::now_v7().simple()))
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the reviewer")
}

/// A benefit with a placeholder baseline stays `unbaselined` even when it carries a stray number
/// and a transition row exists: the explicit placeholder wins over the number, the section reports
/// the measurement gap, and the transition's post value is still carried.
#[tokio::test]
async fn a_placeholder_baseline_benefit_is_unbaselined_and_carries_its_transition() {
    let (db, tenant, programme, project) = programme_fixture().await;
    let benefit: Uuid = sqlx::query_scalar(
        "INSERT INTO benefit_profile
             (tenant_id, programme_id, project_id, reference, baseline, target,
              measurement_method, operational_area)
         VALUES ($1, $2, $3, 'B-1', $4, $5, 'cycle-time survey', 'Benefits owner')
         RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(programme)
    .bind(project.project)
    .bind(serde_json::json!({"placeholder": true, "value": 3.0}))
    .bind(serde_json::json!("40%"))
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the benefit");
    sqlx::query(
        "INSERT INTO benefit_transition (tenant_id, benefit_id, evidence) VALUES ($1, $2, $3)",
    )
    .bind(tenant.as_uuid())
    .bind(benefit)
    .bind(serde_json::json!({"post_value": 14.0}))
    .execute(&db.super_pool)
    .await
    .expect("insert the transition");

    let data = snapshot(&db, tenant).await;
    let rows = data.msp["benefit_realisation"]
        .as_array()
        .expect("benefit_realisation is an array");
    let row = rows
        .iter()
        .find(|row| row["reference"] == "B-1")
        .expect("the benefit");
    assert_eq!(row["state"], "unbaselined", "{row}");
    assert_eq!(row["baseline"]["placeholder"], true, "{row}");
    assert!(row["baseline"]["value"].is_null(), "{row}");
    assert_eq!(row["project"], "MSP");
    assert_eq!(row["owner_role"], "Benefits owner");
    assert_eq!(row["transitions"].as_array().expect("transitions").len(), 1);
    assert_eq!(row["latest_post"], serde_json::json!(14.0));
    assert!(
        row["delta"].is_null(),
        "no measured baseline means no delta: {row}"
    );
}

/// A transition with a post reading is `realised` even when its `retired_at` records the legacy
/// practice's retirement: retiring the old practice is not retiring the benefit.
#[tokio::test]
async fn a_retired_legacy_practice_does_not_hide_a_realised_benefit() {
    let (db, tenant, programme, project) = programme_fixture().await;
    let benefit: Uuid = sqlx::query_scalar(
        "INSERT INTO benefit_profile
             (tenant_id, programme_id, project_id, reference, baseline, target,
              measurement_method, operational_area)
         VALUES ($1, $2, $3, 'B-2', $4, $5, 'walk coverage', 'Benefits owner')
         RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(programme)
    .bind(project.project)
    .bind(serde_json::json!({
        "value": 0.0,
        "measured_at": "2026-11-27T00:00:00Z",
        "unit": "routes"
    }))
    .bind(serde_json::json!({"value": 52.0, "unit": "routes"}))
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the benefit");
    sqlx::query(
        "INSERT INTO benefit_transition
             (tenant_id, benefit_id, baseline_measured_at, enacted_at,
              post_measured_at, retired_at, evidence)
         VALUES ($1, $2, '2026-11-27T00:00:00Z', '2026-11-29T00:00:00Z',
                 '2026-12-03T00:00:00Z', '2026-12-02T00:00:00Z', $3)",
    )
    .bind(tenant.as_uuid())
    .bind(benefit)
    .bind(serde_json::json!({"baseline_value": 0.0, "post_value": 59.0}))
    .execute(&db.super_pool)
    .await
    .expect("insert the transition");

    let data = snapshot(&db, tenant).await;
    let rows = data.msp["benefit_realisation"]
        .as_array()
        .expect("benefit_realisation is an array");
    let row = rows
        .iter()
        .find(|row| row["reference"] == "B-2")
        .expect("the benefit");
    assert_eq!(row["state"], "realised", "{row}");
    assert_eq!(row["latest_post"], serde_json::json!(59.0), "{row}");
    assert_eq!(row["delta"], serde_json::json!(59.0), "{row}");
}

/// The declared graph publishes typed and untyped edges, an unknown target and a cycle; nothing
/// is invented and nothing is fatal.
#[tokio::test]
async fn declared_dependencies_publish_edges_unknown_targets_and_cycles() {
    let (db, tenant, programme, project_a) = programme_fixture().await;
    let project_b = project_row(&db, tenant, programme, "B").await;
    project_row(&db, tenant, programme, "C").await;
    sqlx::query("UPDATE project SET meta = $1 WHERE id = $2")
        .bind(serde_json::json!({
            "depends_on": [
                "B",
                {"to": "C", "kind": "blocks"},
                {"to": "GHOST"},
                {"to": "B", "kind": "bogus"},
            ]
        }))
        .bind(project_a.project)
        .execute(&db.super_pool)
        .await
        .expect("declare project A's dependencies");
    sqlx::query("UPDATE project SET meta = $1 WHERE id = $2")
        .bind(serde_json::json!({"depends_on": ["MSP"]}))
        .bind(project_b)
        .execute(&db.super_pool)
        .await
        .expect("declare project B's dependency");

    let data = snapshot(&db, tenant).await;
    let section = &data.msp["dependencies"];
    let edges = section["edges"].as_array().expect("edges is an array");
    let triples: Vec<(String, String, Option<String>, bool)> = edges
        .iter()
        .map(|edge| {
            (
                edge["from"].as_str().expect("from").to_owned(),
                edge["to"].as_str().expect("to").to_owned(),
                edge["kind"].as_str().map(str::to_owned),
                edge["typed"].as_bool().expect("typed"),
            )
        })
        .collect();
    assert_eq!(
        triples,
        vec![
            ("B".to_owned(), "MSP".to_owned(), None, false),
            ("MSP".to_owned(), "B".to_owned(), None, false),
            (
                "MSP".to_owned(),
                "C".to_owned(),
                Some("blocks".to_owned()),
                true
            ),
            ("MSP".to_owned(), "GHOST".to_owned(), None, false),
        ],
        "edges are sorted by (from, to); a string or unknown kind is never typed: {edges:?}"
    );
    // One blocks edge (MSP -> C); the bogus-kind edge to B is never promoted to a typed kind.
    assert_eq!(section["counts"]["blocks"], 1);
    assert_eq!(section["counts"]["needs"], 0);
    assert_eq!(section["counts"]["supersedes"], 0);
    assert_eq!(section["counts"]["informs"], 0);
    assert_eq!(
        section["untyped"], 3,
        "two string edges after deduplication, plus the unknown-kind object"
    );
    assert_eq!(
        section["unknown_targets"],
        serde_json::json!([{"from": "MSP", "to": "GHOST"}])
    );
    assert_eq!(section["cycles"], serde_json::json!([["B", "MSP"]]));
}

/// A tranche with a closed project and no review is flagged, not corrected; a reviewed `continue`
/// tranche is the only authorised kind.
#[tokio::test]
async fn a_tranche_with_a_closed_project_and_no_review_is_flagged() {
    let (db, tenant, programme, project) = programme_fixture().await;
    let review_by = reviewer(&db).await;
    let tranche0: Uuid = sqlx::query_scalar(
        "INSERT INTO programme_tranche (tenant_id, programme_id, number, state)
         VALUES ($1, $2, 0, 'closed') RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(programme)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert tranche 0");
    sqlx::query(
        "INSERT INTO programme_tranche (tenant_id, programme_id, number, state)
         VALUES ($1, $2, 1, 'planned')",
    )
    .bind(tenant.as_uuid())
    .bind(programme)
    .execute(&db.super_pool)
    .await
    .expect("insert tranche 1");
    sqlx::query(
        "INSERT INTO programme_tranche_review (tenant_id, tranche_id, decision, evidence, reviewed_by)
         VALUES ($1, $2, 'continue', '{\"baselines\": {}}'::jsonb, $3)",
    )
    .bind(tenant.as_uuid())
    .bind(tranche0)
    .bind(review_by)
    .execute(&db.super_pool)
    .await
    .expect("review tranche 0");
    sqlx::query("UPDATE project SET status = 'closed', meta = $1 WHERE id = $2")
        .bind(serde_json::json!({"tranche": 1}))
        .bind(project.project)
        .execute(&db.super_pool)
        .await
        .expect("close the tranche-1 project");

    let data = snapshot(&db, tenant).await;
    let rows = data.msp["tranche_reconciliation"]
        .as_array()
        .expect("tranche_reconciliation is an array");
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[0]["number"], serde_json::json!(0), "sorted by number");
    assert_eq!(rows[1]["number"], serde_json::json!(1));
    assert_eq!(rows[0]["authorised"], true);
    assert_eq!(rows[0]["review"]["decision"], "continue");
    assert!(rows[0]["review"]["decided_at"].is_string());
    let unreviewed = &rows[1];
    assert_eq!(unreviewed["declared_state"], "planned");
    assert!(unreviewed["review"].is_null(), "{unreviewed}");
    assert_eq!(unreviewed["authorised"], false);
    assert_eq!(unreviewed["projects"]["total"], 1);
    assert_eq!(unreviewed["projects"]["closed"], 1);
    let flags = unreviewed["flags"].as_array().expect("flags");
    assert!(
        flags.contains(&serde_json::json!("review_missing")),
        "{unreviewed}"
    );
    assert!(
        flags.contains(&serde_json::json!("projects_closed_before_authorisation")),
        "{unreviewed}"
    );
}

/// The tranche's own linked authorisation review is the authority: a final tranche whose review
/// decides `close` (the programme's end) and whose project is already closed is authorised, with
/// no flag — the flag is for a tranche that was never authorised.
/// @verify=RECLOSE.4.1
#[tokio::test]
async fn a_linked_authorisation_review_authorises_a_closed_tranche() {
    let (db, tenant, programme, project) = programme_fixture().await;
    let review_by = reviewer(&db).await;
    let tranche: Uuid = sqlx::query_scalar(
        "INSERT INTO programme_tranche (tenant_id, programme_id, number, state, authorised_at)
         VALUES ($1, $2, 13, 'closed', now()) RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(programme)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert tranche 13");
    let review: Uuid = sqlx::query_scalar(
        "INSERT INTO programme_tranche_review (tenant_id, tranche_id, decision, evidence, reviewed_by)
         VALUES ($1, $2, 'close', '{\"baselines\": {}}'::jsonb, $3) RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(tranche)
    .bind(review_by)
    .fetch_one(&db.super_pool)
    .await
    .expect("review tranche 13");
    sqlx::query("UPDATE programme_tranche SET authorisation_review_id = $1 WHERE id = $2")
        .bind(review)
        .bind(tranche)
        .execute(&db.super_pool)
        .await
        .expect("link the authorisation review");
    sqlx::query("UPDATE project SET status = 'closed', meta = $1 WHERE id = $2")
        .bind(serde_json::json!({"tranche": 13}))
        .bind(project.project)
        .execute(&db.super_pool)
        .await
        .expect("close the tranche-13 project");

    let data = snapshot(&db, tenant).await;
    let rows = data.msp["tranche_reconciliation"]
        .as_array()
        .expect("tranche_reconciliation is an array");
    let row = rows
        .iter()
        .find(|row| row["number"] == serde_json::json!(13))
        .expect("tranche 13 row");
    assert_eq!(row["authorised"], true, "{row}");
    assert!(row["flags"].as_array().expect("flags").is_empty(), "{row}");
    assert_eq!(row["projects"]["closed"], 1);
}

/// A genesis tranche reopened to `authorised` under an approved `tranche.reopen` gate has no
/// review row; the snapshot projection carries `authorisation_approval_id` and the derived
/// `authorisation_approval_approved`, and the reconciliation reads it authorised without a
/// `review_missing` flag.
#[tokio::test]
async fn a_reopened_authorised_genesis_tranche_is_authorised_without_review_missing() {
    let (db, tenant, programme, _project) = programme_fixture().await;
    let reviewer = reviewer(&db).await;
    let tranche: Uuid = sqlx::query_scalar(
        "INSERT INTO programme_tranche (tenant_id, programme_id, number, state, authorised_at)
         VALUES ($1, $2, 0, 'authorised', now()) RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(programme)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the reopened genesis tranche");
    let approval: Uuid = sqlx::query_scalar(
        "INSERT INTO approval (tenant_id, gate, kind, status, meta)
         VALUES ($1, 'tranche.reopen', 'gate', 'approved',
                 jsonb_build_object('target', $2::text))
         RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(tranche.to_string())
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the reopen gate");
    sqlx::query(
        "INSERT INTO approval_decision
             (tenant_id, approval_id, approver_id, decision, decided_by_kind)
         VALUES ($1, $2, $3, 'approve', 'human')",
    )
    .bind(tenant.as_uuid())
    .bind(approval)
    .bind(reviewer)
    .execute(&db.super_pool)
    .await
    .expect("insert the approve decision");
    sqlx::query(
        "UPDATE programme_tranche SET authorisation_approval_id = $1
          WHERE tenant_id = $2 AND id = $3",
    )
    .bind(approval)
    .bind(tenant.as_uuid())
    .bind(tranche)
    .execute(&db.super_pool)
    .await
    .expect("link the reopen gate");

    let data = snapshot(&db, tenant).await;
    let tranches = data.msp["tranches"]
        .as_array()
        .expect("msp.tranches is an array");
    let row = tranches
        .iter()
        .find(|row| row["number"] == serde_json::json!(0))
        .expect("tranche 0 row");
    assert_eq!(
        row["authorisation_approval_id"],
        serde_json::json!(approval.to_string()),
        "{row}"
    );
    assert_eq!(row["authorisation_approval_approved"], true, "{row}");

    let recon = data.msp["tranche_reconciliation"]
        .as_array()
        .expect("tranche_reconciliation is an array");
    let entry = recon
        .iter()
        .find(|row| row["number"] == serde_json::json!(0))
        .expect("tranche 0 reconciliation");
    assert_eq!(entry["authorised"], true, "{entry}");
    assert_eq!(
        entry["authorisation_approval_id"],
        serde_json::json!(approval.to_string()),
        "{entry}"
    );
    assert_eq!(entry["authorisation_approval_approved"], true, "{entry}");
    assert!(
        entry["flags"].as_array().expect("flags").is_empty(),
        "{entry}"
    );
}

/// #2253: a paused or draft project is in flight. The reconciliation's `active` bucket is every
/// non-closed, non-archived project; the paused and draft counts are kept as detail, and the three
/// buckets are exhaustive over the project status vocabulary.
/// @verify=RECONPAUSE.1
#[tokio::test]
async fn a_paused_project_is_in_flight_in_the_reconciliation() {
    let (db, tenant, programme, _project) = programme_fixture().await;
    sqlx::query(
        "INSERT INTO programme_tranche (tenant_id, programme_id, number, state)
         VALUES ($1, $2, 14, 'planned')",
    )
    .bind(tenant.as_uuid())
    .bind(programme)
    .execute(&db.super_pool)
    .await
    .expect("insert tranche 14");
    for (key, status) in [
        ("inflight-active", "active"),
        ("inflight-paused", "paused"),
        ("inflight-draft", "draft"),
        ("inflight-closed", "closed"),
        ("inflight-archived", "archived"),
    ] {
        let id = project_row(&db, tenant, programme, key).await;
        sqlx::query("UPDATE project SET status = $1, meta = $2 WHERE id = $3")
            .bind(status)
            .bind(serde_json::json!({"tranche": 14}))
            .bind(id)
            .execute(&db.super_pool)
            .await
            .expect("set the project status and tranche");
    }
    let data = snapshot(&db, tenant).await;
    let row = data.msp["tranche_reconciliation"]
        .as_array()
        .expect("tranche_reconciliation is an array")
        .iter()
        .find(|row| row["number"] == serde_json::json!(14))
        .expect("tranche 14 row");
    assert_eq!(row["projects"]["total"], 5, "{row}");
    assert_eq!(row["projects"]["active"], 3, "{row}");
    assert_eq!(row["projects"]["paused"], 1, "{row}");
    assert_eq!(row["projects"]["draft"], 1, "{row}");
    assert_eq!(row["projects"]["closed"], 1, "{row}");
    assert_eq!(row["projects"]["archived"], 1, "{row}");
    let active = row["projects"]["active"].as_u64().expect("active");
    let closed = row["projects"]["closed"].as_u64().expect("closed");
    let archived = row["projects"]["archived"].as_u64().expect("archived");
    assert_eq!(active + closed + archived, 5, "{row}");
}

/// Seed the tenant's artefact standard (the gate's mandatory rows).
async fn seed_architecture_standard(db: &common::TestDb, tenant: TenantId) {
    let mut tx = store::begin_scoped(&db.owner, tenant)
        .await
        .expect("scope the standard seed");
    store::architecture::seed_standard_tx(&mut tx, tenant)
        .await
        .expect("seed the artefact standard");
    tx.commit().await.expect("commit the standard seed");
}

/// Insert an adopted tailored ADM profile for the gate.
async fn seed_adopted_profile(
    db: &common::TestDb,
    tenant: TenantId,
    requirements: serde_json::Value,
    contract_kinds: serde_json::Value,
) {
    let decision: Uuid = sqlx::query_scalar(
        "INSERT INTO approval (tenant_id, gate, kind, status, required_decisions, meta)
         VALUES ($1, 'architecture_board', 'architecture_board', 'approved', 1, '{}'::jsonb)
         RETURNING id",
    )
    .bind(tenant.as_uuid())
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the board decision");
    sqlx::query(
        "INSERT INTO adm_profile
            (tenant_id, key, name, phase_set, artifact_requirements, contract_kinds, status,
             adopted_at, board_decision_id)
         VALUES ($1, 'adm', 'Tailored ADM', $2, $3, $4, 'adopted', now(), $5)",
    )
    .bind(tenant.as_uuid())
    .bind(serde_json::json!([
        "preliminary",
        "a",
        "b",
        "c",
        "d",
        "e",
        "f",
        "g",
        "h"
    ]))
    .bind(requirements)
    .bind(contract_kinds)
    .bind(decision)
    .execute(&db.super_pool)
    .await
    .expect("insert the adopted profile");
}

/// One mandatory artifact_type key of a phase.
async fn mandatory_keys(db: &common::TestDb, tenant: TenantId, phase: &str) -> Vec<String> {
    sqlx::query_scalar(
        "SELECT key FROM artifact_type
          WHERE tenant_id = $1 AND phase_code = $2 AND mandatory
          ORDER BY plateau, position, key",
    )
    .bind(tenant.as_uuid())
    .bind(phase)
    .fetch_all(&db.super_pool)
    .await
    .expect("read the mandatory keys")
}

/// The committed PF-1 v5 principles catalogue snapshot; fixtures build a valid catalogue from it.
const PRINCIPLES_V5_SNAPSHOT: &str =
    include_str!("../../../docs/architecture/principles/catalogue.v5.json");

fn principles_snapshot() -> Value {
    serde_json::from_str(PRINCIPLES_V5_SNAPSHOT).expect("the PF-1 v5 principles snapshot")
}

fn principles_catalog_rows(snapshot: &Value) -> Vec<(String, String, Value)> {
    snapshot["entries"]
        .as_array()
        .expect("the PF-1 v5 entries")
        .iter()
        .map(|entry| {
            (
                entry["id"].as_str().expect("the entry id").to_owned(),
                entry["short_name"]
                    .as_str()
                    .expect("the short name")
                    .to_owned(),
                serde_json::json!({
                    "statement": entry["statement"],
                    "rationale": entry["rationale"],
                    "implications": entry["implications"],
                    "enforcement": entry["enforcement"],
                    "category": entry["category"],
                    "origin": entry["origin"],
                }),
            )
        })
        .collect()
}

async fn insert_catalog_entries(
    db: &common::TestDb,
    tenant: TenantId,
    artifact_id: Uuid,
    rows: &[(String, String, Value)],
) {
    for (position, (axis_a, axis_b, value)) in rows.iter().enumerate() {
        sqlx::query(
            "INSERT INTO architecture_artifact_entry
                (tenant_id, artifact_id, axis_a, axis_b, value, position)
             VALUES ($1, $2, $3, $4, $5, $6)",
        )
        .bind(tenant.as_uuid())
        .bind(artifact_id)
        .bind(axis_a)
        .bind(axis_b)
        .bind(value)
        .bind(i32::try_from(position).unwrap_or(i32::MAX))
        .execute(&db.super_pool)
        .await
        .expect("insert a catalogue entry");
    }
}

/// Insert one typed artefact of a standard type in a given status. An approved Preliminary
/// principles catalogue carries the valid PF-1 v5 entries (AP-01…AP-33 with snapshot content),
/// so the shared Preliminary principles gate accepts it; a test that wants a refusal tampers
/// with the entries explicitly.
async fn insert_standard_artifact(
    db: &common::TestDb,
    tenant: TenantId,
    project: Uuid,
    phase: &str,
    key: &str,
    status: &str,
) -> Uuid {
    let id: Uuid = sqlx::query_scalar(
        "INSERT INTO architecture_artifact
            (tenant_id, project_id, artifact_type_id, phase_code, plateau, artifact_kind, title,
             status)
         SELECT $1, $2, t.id, $3, t.plateau, t.artifact_kind, $4, $6
           FROM artifact_type t
          WHERE t.tenant_id = $1 AND t.key = $5 AND t.phase_code = $3
          ORDER BY t.plateau
          LIMIT 1
         RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(project)
    .bind(phase)
    .bind(key)
    .bind(key)
    .bind(status)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert an architecture artefact");
    if key == "principles_catalog" {
        let snapshot = principles_snapshot();
        insert_catalog_entries(db, tenant, id, &principles_catalog_rows(&snapshot)).await;
    }
    id
}

async fn approve_standard_artifact(
    db: &common::TestDb,
    tenant: TenantId,
    project: Uuid,
    phase: &str,
    key: &str,
) -> Uuid {
    insert_standard_artifact(db, tenant, project, phase, key, "approved").await
}

async fn approve_phase_mandatory(
    db: &common::TestDb,
    tenant: TenantId,
    project: Uuid,
    phase: &str,
) {
    for key in mandatory_keys(db, tenant, phase).await {
        approve_standard_artifact(db, tenant, project, phase, &key).await;
    }
}

async fn insert_contract(
    db: &common::TestDb,
    tenant: TenantId,
    project: Uuid,
    kind: &str,
    phase: &str,
    status: &str,
) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO architecture_contract (tenant_id, project_id, kind, phase_code, title, status)
         VALUES ($1, $2, $3, $4, $5, $6) RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(project)
    .bind(kind)
    .bind(phase)
    .bind(format!("{kind} — {phase}"))
    .bind(status)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert an architecture contract")
}

async fn insert_phase_node(
    db: &common::TestDb,
    tenant: TenantId,
    project: Uuid,
    position: i64,
    phase: &str,
    status: &str,
) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO wbs_node (tenant_id, project_id, position, kind, title, status, meta)
         VALUES ($1, $2, $3, 'phase', $4, $5, $6) RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(project)
    .bind(position)
    .bind(format!("Phase {phase}"))
    .bind(status)
    .bind(serde_json::json!({ "phase_code": phase }))
    .fetch_one(&db.super_pool)
    .await
    .expect("insert a phase node")
}

fn project_progress<'a>(data: &'a store::snapshot::SnapshotData, key: &str) -> &'a Value {
    let rows = data.architecture["phase_progress"]
        .as_array()
        .expect("phase_progress is an array");
    rows.iter()
        .find(|row| row["project"] == key)
        .unwrap_or_else(|| panic!("no phase_progress row for {key}"))
}

fn phase_cell<'a>(row: &'a Value, code: &str) -> &'a Value {
    row["phases"]
        .as_array()
        .expect("phases")
        .iter()
        .find(|phase| phase["phase"] == code)
        .unwrap_or_else(|| panic!("phase {code} in {row}"))
}

/// A declared ADM phase reports every phase `a..h`, the contract and compliance row that evidence
/// one phase, and the next phase that still lacks evidence.
#[tokio::test]
async fn a_declared_adm_phase_reports_contract_compliance_and_next_required() {
    let (db, tenant, _programme, project) = programme_fixture().await;
    let review_by = reviewer(&db).await;
    seed_architecture_standard(&db, tenant).await;
    seed_adopted_profile(
        &db,
        tenant,
        serde_json::json!({}),
        serde_json::json!({ "a": "statement_of_architecture_work" }),
    )
    .await;
    sqlx::query("UPDATE project SET meta = $1, programme_stage = 'capability' WHERE id = $2")
        .bind(serde_json::json!({"adm_phase": "b"}))
        .bind(project.project)
        .execute(&db.super_pool)
        .await
        .expect("declare the ADM phase");
    let contract = insert_contract(
        &db,
        tenant,
        project.project,
        "statement_of_architecture_work",
        "a",
        "live",
    )
    .await;
    approve_phase_mandatory(&db, tenant, project.project, "a").await;
    sqlx::query(
        "INSERT INTO architecture_compliance_review
             (tenant_id, project_id, contract_id, level, findings, evidence, reviewed_by, outcome)
         VALUES ($1, $2, $3, 'compliant', '[]'::jsonb, '[]'::jsonb, $4, $5)",
    )
    .bind(tenant.as_uuid())
    .bind(project.project)
    .bind(contract)
    .bind(review_by)
    .bind(serde_json::json!({"kind": "change"}))
    .execute(&db.super_pool)
    .await
    .expect("insert the compliance review");

    let data = snapshot(&db, tenant).await;
    let row = project_progress(&data, "MSP");
    assert_eq!(row["declared"]["adm_phase"], "b");
    assert_eq!(row["declared"]["programme_stage"], "capability");
    let phases = row["phases"].as_array().expect("phases");
    assert_eq!(phases.len(), 8, "a..h; preliminary is not declared");
    assert_eq!(phases[0]["phase"], "a");
    assert_eq!(phases[0]["state"], "evidenced");
    assert_eq!(
        phases[0]["contract"],
        serde_json::json!({
            "id": contract.to_string(),
            "kind": "statement_of_architecture_work",
            "status": "live",
        })
    );
    assert_eq!(
        phases[0]["compliance"]["outcome"],
        serde_json::json!({"kind": "change"})
    );
    assert!(phases[0]["compliance"]["reviewed_at"].is_string());
    assert_eq!(phases[1]["phase"], "b");
    assert_eq!(phases[1]["state"], "not-evidenced");
    assert!(phases[1]["contract"].is_null());
    assert!(phases[1]["compliance"].is_null());
    assert_eq!(row["next_required"], "b");
}

/// The phase gate's evidence, not any row that names a phase: an approved typed artefact
/// evidences its phase, a draft one does not, and only a live contract counts (a superseded one
/// is the record of what used to close the phase).
#[tokio::test]
async fn only_approved_artefacts_and_live_contracts_evidence_a_phase() {
    let (db, tenant, _programme, project) = programme_fixture().await;
    seed_architecture_standard(&db, tenant).await;
    seed_adopted_profile(
        &db,
        tenant,
        serde_json::json!({}),
        serde_json::json!({ "d": "statement_of_architecture_work" }),
    )
    .await;
    sqlx::query("UPDATE project SET meta = $1 WHERE id = $2")
        .bind(serde_json::json!({"adm_phase": "a", "plateau": "psa"}))
        .bind(project.project)
        .execute(&db.super_pool)
        .await
        .expect("declare the ADM phase");
    // Phase C: one mandatory type is a draft (the table's default status).
    let c_keys = mandatory_keys(&db, tenant, "c").await;
    assert!(!c_keys.is_empty(), "phase C has a mandatory type");
    insert_standard_artifact(&db, tenant, project.project, "c", &c_keys[0], "draft").await;
    for key in &c_keys[1..] {
        approve_standard_artifact(&db, tenant, project.project, "c", key).await;
    }
    // Phase D: mandatory types approved, but its contract is superseded.
    approve_phase_mandatory(&db, tenant, project.project, "d").await;
    insert_contract(
        &db,
        tenant,
        project.project,
        "statement_of_architecture_work",
        "d",
        "superseded",
    )
    .await;
    // Phase E: the positive control.
    approve_phase_mandatory(&db, tenant, project.project, "e").await;

    let data = snapshot(&db, tenant).await;
    let row = project_progress(&data, "MSP");
    assert_eq!(
        phase_cell(row, "c")["state"],
        "not-evidenced",
        "a draft artefact evidenced its phase: {}",
        phase_cell(row, "c")
    );
    assert_eq!(
        phase_cell(row, "c")["refusal"],
        "architecture_artifact_missing",
        "{}",
        phase_cell(row, "c")
    );
    assert_eq!(
        phase_cell(row, "d")["state"],
        "not-evidenced",
        "a superseded contract evidenced its phase: {}",
        phase_cell(row, "d")
    );
    assert!(
        phase_cell(row, "d")["contract"].is_null(),
        "a superseded contract is rendered as the phase's contract: {}",
        phase_cell(row, "d")
    );
    assert_eq!(
        phase_cell(row, "d")["refusal"],
        "architecture_contract_not_live",
        "{}",
        phase_cell(row, "d")
    );
    assert_eq!(
        phase_cell(row, "e")["state"],
        "evidenced",
        "the approved mandatory set is the gate's evidence: {}",
        phase_cell(row, "e")
    );
}

// @verify=ADMP1.1
/// The phase_progress cell is the ONE gate rule: a live delivery contract without its approved
/// implementation_migration_plan is not evidenced, a missing live SAW refuses A, and phases
/// whose gate rule holds remain evidenced; `next_required` names the first phase the gate
/// would refuse.
#[tokio::test]
async fn phase_progress_marks_only_cells_the_gate_would_accept() {
    let (db, tenant, programme, project) = programme_fixture().await;
    seed_architecture_standard(&db, tenant).await;
    seed_adopted_profile(
        &db,
        tenant,
        serde_json::json!({}),
        serde_json::json!({
            "a": "statement_of_architecture_work",
            "f": "delivery_contract",
        }),
    )
    .await;
    assert!(
        mandatory_keys(&db, tenant, "f")
            .await
            .contains(&"implementation_migration_plan".to_owned()),
        "the standard's Phase-F mandatory artefact is implementation_migration_plan"
    );
    sqlx::query("UPDATE project SET meta = $1 WHERE id = $2")
        .bind(serde_json::json!({"adm_phase": "g"}))
        .bind(project.project)
        .execute(&db.super_pool)
        .await
        .expect("declare the ADM phase");
    // The positive project: A-F's mandatory sets approved, live SAW and live delivery contract.
    for phase in ["a", "b", "c", "d", "e", "f"] {
        approve_phase_mandatory(&db, tenant, project.project, phase).await;
    }
    insert_contract(
        &db,
        tenant,
        project.project,
        "statement_of_architecture_work",
        "a",
        "live",
    )
    .await;
    insert_contract(
        &db,
        tenant,
        project.project,
        "delivery_contract",
        "f",
        "live",
    )
    .await;

    // A project whose F has a live delivery contract but no approved implementation plan.
    let no_plan = project_row(&db, tenant, programme, "F-NO-IMPL").await;
    sqlx::query("UPDATE project SET meta = $1 WHERE id = $2")
        .bind(serde_json::json!({"adm_phase": "g"}))
        .bind(no_plan)
        .execute(&db.super_pool)
        .await
        .expect("declare the second project's phase");
    for phase in ["a", "b", "c", "d", "e"] {
        approve_phase_mandatory(&db, tenant, no_plan, phase).await;
    }
    insert_contract(
        &db,
        tenant,
        no_plan,
        "statement_of_architecture_work",
        "a",
        "live",
    )
    .await;
    insert_contract(&db, tenant, no_plan, "delivery_contract", "f", "live").await;

    // M2: A's mandatory artefacts are approved, but no live Statement of Architecture Work.
    let m2 = project_row(&db, tenant, programme, "M2").await;
    sqlx::query("UPDATE project SET meta = $1 WHERE id = $2")
        .bind(serde_json::json!({"adm_phase": "a"}))
        .bind(m2)
        .execute(&db.super_pool)
        .await
        .expect("declare M2's phase");
    approve_phase_mandatory(&db, tenant, m2, "a").await;

    let data = snapshot(&db, tenant).await;
    let good = project_progress(&data, "MSP");
    for phase in ["a", "b", "c", "d", "e", "f"] {
        assert_eq!(
            phase_cell(good, phase)["state"],
            "evidenced",
            "phase {phase} satisfies the gate: {good}"
        );
    }
    assert_eq!(phase_cell(good, "g")["state"], "not-evidenced", "{good}");
    assert_eq!(good["next_required"], "g", "{good}");

    let unplanned = project_progress(&data, "F-NO-IMPL");
    assert_eq!(
        phase_cell(unplanned, "f")["state"],
        "not-evidenced",
        "a live delivery contract without the mandatory plan evidenced F: {unplanned}"
    );
    assert_eq!(
        phase_cell(unplanned, "f")["refusal"],
        "architecture_artifact_missing",
        "{}",
        phase_cell(unplanned, "f")
    );
    assert_eq!(unplanned["next_required"], "f", "{unplanned}");

    let missing_saw = project_progress(&data, "M2");
    assert_eq!(
        phase_cell(missing_saw, "a")["state"],
        "not-evidenced",
        "A without a live SAW evidenced its cell: {missing_saw}"
    );
    assert_eq!(
        phase_cell(missing_saw, "a")["refusal"],
        "architecture_contract_not_live",
        "{}",
        phase_cell(missing_saw, "a")
    );
    assert_eq!(missing_saw["next_required"], "a", "{missing_saw}");
}

// @verify=ADMP1.2
/// The phase vocabulary is matched case-insensitively: a `Preliminary` declaration lists the
/// preliminary phase and renders the lowercase vocabulary code.
#[tokio::test]
async fn preliminary_declaration_matches_case_insensitively() {
    let (db, tenant, programme, project) = programme_fixture().await;
    sqlx::query("UPDATE project SET meta = $1 WHERE id = $2")
        .bind(serde_json::json!({"adm_phase": "Preliminary"}))
        .bind(project.project)
        .execute(&db.super_pool)
        .await
        .expect("declare Preliminary in mixed case");
    let upper = project_row(&db, tenant, programme, "UPPER-A").await;
    sqlx::query("UPDATE project SET meta = $1 WHERE id = $2")
        .bind(serde_json::json!({"adm_phase": "A"}))
        .bind(upper)
        .execute(&db.super_pool)
        .await
        .expect("declare A in upper case");

    let data = snapshot(&db, tenant).await;
    let row = project_progress(&data, "MSP");
    assert_eq!(row["declared"]["adm_phase"], "preliminary", "{row}");
    let phases = row["phases"].as_array().expect("phases");
    assert_eq!(
        phases.first().map(|phase| phase["phase"].clone()),
        Some(serde_json::json!("preliminary")),
        "the Preliminary declaration disappeared: {row}"
    );
    assert_eq!(phases.len(), 9, "preliminary plus a..h: {row}");
    let upper_row = project_progress(&data, "UPPER-A");
    assert_eq!(upper_row["declared"]["adm_phase"], "a", "{upper_row}");
    assert_eq!(
        phase_cell(upper_row, "a")["phase"],
        "a",
        "a..h vocabulary is lowercase: {upper_row}"
    );
}

// @verify=ADMP1.3
/// A G cell respects the review verdict and the waiver rule exactly as `assert_phase_g_tx`:
/// missing review vs non-conformant review without an active waiver are distinct refusals, and
/// the active waiver evidences the cell.
#[tokio::test]
async fn phase_g_review_and_waiver_match_assert_phase_g() {
    let (db, tenant, _programme, project) = programme_fixture().await;
    let review_by = reviewer(&db).await;
    seed_architecture_standard(&db, tenant).await;
    seed_adopted_profile(
        &db,
        tenant,
        serde_json::json!({}),
        serde_json::json!({ "g": "statement_of_intent" }),
    )
    .await;
    sqlx::query("UPDATE project SET meta = $1 WHERE id = $2")
        .bind(serde_json::json!({"adm_phase": "g", "plateau": "hld"}))
        .bind(project.project)
        .execute(&db.super_pool)
        .await
        .expect("declare the ADM phase");
    approve_phase_mandatory(&db, tenant, project.project, "g").await;
    let contract = insert_contract(
        &db,
        tenant,
        project.project,
        "delivery_contract",
        "f",
        "live",
    )
    .await;
    insert_contract(
        &db,
        tenant,
        project.project,
        "statement_of_intent",
        "g",
        "live",
    )
    .await;

    let data = snapshot(&db, tenant).await;
    let row = project_progress(&data, "MSP");
    assert_eq!(phase_cell(row, "g")["state"], "not-evidenced", "{row}");
    assert_eq!(
        phase_cell(row, "g")["refusal"],
        "architecture_review_missing",
        "{}",
        phase_cell(row, "g")
    );

    let review: Uuid = sqlx::query_scalar(
        "INSERT INTO architecture_compliance_review
             (tenant_id, project_id, contract_id, level, findings, evidence, reviewed_by)
         VALUES ($1, $2, $3, 'non_conformant', '[]'::jsonb, '[]'::jsonb, $4)
         RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(project.project)
    .bind(contract)
    .bind(review_by)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the non-conformant review");
    let data = snapshot(&db, tenant).await;
    let row = project_progress(&data, "MSP");
    assert_eq!(phase_cell(row, "g")["state"], "not-evidenced", "{row}");
    assert_eq!(
        phase_cell(row, "g")["refusal"],
        "architecture_review_non_conformant",
        "{}",
        phase_cell(row, "g")
    );

    sqlx::query(
        "INSERT INTO architecture_waiver
            (tenant_id, review_id, owner_user_id, reason, reassessment_at, status)
         VALUES ($1, $2, $3, 'accepted deviation', now() + interval '30 days', 'active')",
    )
    .bind(tenant.as_uuid())
    .bind(review)
    .bind(review_by)
    .execute(&db.super_pool)
    .await
    .expect("insert the active waiver");
    let data = snapshot(&db, tenant).await;
    let row = project_progress(&data, "MSP");
    assert_eq!(
        phase_cell(row, "g")["state"],
        "evidenced",
        "the active waiver satisfies Phase G: {row}"
    );
}

// @verify=arch-snapshot-join.1
/// conveyor#1575: G and H are gated by the project's live DELIVERY contract, whichever phase that
/// contract names — the live rows name `f`. Keying the review by the contract's own `phase_code`
/// left every G/H cell unevidenced, so the record contradicted an accepted `phases_advance("g")`.
#[tokio::test]
async fn the_live_delivery_contract_evidences_the_g_and_h_phases() {
    let (db, tenant, _programme, project) = programme_fixture().await;
    let review_by = reviewer(&db).await;
    seed_architecture_standard(&db, tenant).await;
    seed_adopted_profile(&db, tenant, serde_json::json!({}), serde_json::json!({})).await;
    sqlx::query("UPDATE project SET meta = $1 WHERE id = $2")
        .bind(serde_json::json!({"adm_phase": "g", "plateau": "hld"}))
        .bind(project.project)
        .execute(&db.super_pool)
        .await
        .expect("declare the ADM phase");
    approve_phase_mandatory(&db, tenant, project.project, "g").await;
    approve_phase_mandatory(&db, tenant, project.project, "h").await;
    let contract = insert_contract(
        &db,
        tenant,
        project.project,
        "delivery_contract",
        "f",
        "live",
    )
    .await;
    insert_contract(
        &db,
        tenant,
        project.project,
        "statement_of_intent",
        "g",
        "live",
    )
    .await;
    sqlx::query(
        "INSERT INTO architecture_compliance_review
             (tenant_id, project_id, contract_id, level, findings, evidence, reviewed_by, outcome)
         VALUES ($1, $2, $3, 'compliant', '[]'::jsonb, '[]'::jsonb, $4, $5)",
    )
    .bind(tenant.as_uuid())
    .bind(project.project)
    .bind(contract)
    .bind(review_by)
    .bind(serde_json::json!({"kind": "change"}))
    .execute(&db.super_pool)
    .await
    .expect("insert the compliance review");
    let data = snapshot(&db, tenant).await;
    let row = project_progress(&data, "MSP");
    assert_eq!(
        phase_cell(row, "g")["state"],
        "evidenced",
        "{}",
        phase_cell(row, "g")
    );
    assert_eq!(
        phase_cell(row, "g")["contract"]["kind"],
        "delivery_contract"
    );
    assert!(phase_cell(row, "g")["compliance"].is_object());
    assert_eq!(
        phase_cell(row, "h")["state"],
        "evidenced",
        "{}",
        phase_cell(row, "h")
    );
    assert_eq!(
        phase_cell(row, "h")["compliance"]["outcome"],
        serde_json::json!({"kind": "change"})
    );
}

// @verify=arch-snapshot-join.2
/// The delivery contract's review evidences G on its own; H additionally needs the typed outcome.
#[tokio::test]
async fn a_delivery_review_without_an_outcome_leaves_h_unevidenced() {
    let (db, tenant, _programme, project) = programme_fixture().await;
    let review_by = reviewer(&db).await;
    seed_architecture_standard(&db, tenant).await;
    seed_adopted_profile(&db, tenant, serde_json::json!({}), serde_json::json!({})).await;
    sqlx::query("UPDATE project SET meta = $1 WHERE id = $2")
        .bind(serde_json::json!({"adm_phase": "g", "plateau": "hld"}))
        .bind(project.project)
        .execute(&db.super_pool)
        .await
        .expect("declare the ADM phase");
    approve_phase_mandatory(&db, tenant, project.project, "g").await;
    approve_phase_mandatory(&db, tenant, project.project, "h").await;
    let contract = insert_contract(
        &db,
        tenant,
        project.project,
        "delivery_contract",
        "f",
        "live",
    )
    .await;
    insert_contract(
        &db,
        tenant,
        project.project,
        "statement_of_intent",
        "g",
        "live",
    )
    .await;
    sqlx::query(
        "INSERT INTO architecture_compliance_review
             (tenant_id, project_id, contract_id, level, findings, evidence, reviewed_by)
         VALUES ($1, $2, $3, 'compliant', '[]'::jsonb, '[]'::jsonb, $4)",
    )
    .bind(tenant.as_uuid())
    .bind(project.project)
    .bind(contract)
    .bind(review_by)
    .execute(&db.super_pool)
    .await
    .expect("insert the compliance review");
    let data = snapshot(&db, tenant).await;
    let row = project_progress(&data, "MSP");
    assert_eq!(
        phase_cell(row, "g")["state"],
        "evidenced",
        "{}",
        phase_cell(row, "g")
    );
    assert_eq!(
        phase_cell(row, "h")["state"],
        "not-evidenced",
        "{}",
        phase_cell(row, "h")
    );
    assert_eq!(
        phase_cell(row, "h")["refusal"],
        "architecture_outcome_required",
        "{}",
        phase_cell(row, "h")
    );
    assert!(phase_cell(row, "h")["compliance"]["outcome"].is_null());
}

// @verify=ADMP3.2
/// The snapshot reads the accepted phase node: an accepted node with its satisfied gate is
/// evidenced, and an open later node is not-evidenced even when its gate rule holds, so no
/// later phase is reported evidenced ahead of its gate; `next_required` is the open phase.
#[tokio::test]
async fn accepted_phase_node_gates_phase_progress() {
    let (db, tenant, _programme, project) = programme_fixture().await;
    seed_architecture_standard(&db, tenant).await;
    seed_adopted_profile(&db, tenant, serde_json::json!({}), serde_json::json!({})).await;
    sqlx::query("UPDATE project SET meta = $1 WHERE id = $2")
        .bind(serde_json::json!({"adm_phase": "a"}))
        .bind(project.project)
        .execute(&db.super_pool)
        .await
        .expect("declare the architecture project");
    approve_phase_mandatory(&db, tenant, project.project, "preliminary").await;
    approve_phase_mandatory(&db, tenant, project.project, "a").await;
    approve_phase_mandatory(&db, tenant, project.project, "b").await;
    let phases = ["preliminary", "a", "b", "c", "d", "e", "f", "g", "h"];
    for (position, phase) in phases.iter().enumerate() {
        let status = match *phase {
            "preliminary" | "a" => "accepted",
            _ => "open",
        };
        insert_phase_node(&db, tenant, project.project, position as i64, phase, status).await;
    }
    let data = snapshot(&db, tenant).await;
    let row = project_progress(&data, "MSP");
    assert_eq!(
        phase_cell(row, "preliminary")["state"],
        "evidenced",
        "the accepted Preliminary node is evidenced: {row}"
    );
    assert_eq!(
        phase_cell(row, "a")["state"],
        "evidenced",
        "the accepted A node is evidenced: {row}"
    );
    assert_eq!(phase_cell(row, "a")["node"]["status"], "accepted", "{row}");
    assert_eq!(
        phase_cell(row, "b")["state"],
        "not-evidenced",
        "an open node was evidenced ahead of its gate: {row}"
    );
    assert_eq!(
        phase_cell(row, "b")["refusal"],
        "architecture_phase_not_accepted",
        "{}",
        phase_cell(row, "b")
    );
    assert_eq!(row["next_required"], "b", "{row}");
    let nodes = data.architecture["phase_nodes"]
        .as_array()
        .expect("phase_nodes is an array");
    assert_eq!(nodes.len(), 9, "{nodes:?}");
    assert!(nodes.iter().all(|node| {
        node["phase_code"]
            .as_str()
            .is_some_and(|code| code == code.to_ascii_lowercase())
    }));
}

/// Snapshot parity: phase_progress applies the shared Preliminary principles rule over the same
/// artefact rows and entries as advance_phase_tx, naming the defect on a mismatched catalogue.
#[tokio::test]
async fn phase_progress_refuses_mismatched_principles_catalogue() {
    let (db, tenant, _programme, project) = programme_fixture().await;
    seed_architecture_standard(&db, tenant).await;
    seed_adopted_profile(&db, tenant, serde_json::json!({}), serde_json::json!({})).await;
    sqlx::query("UPDATE project SET meta = $1 WHERE id = $2")
        .bind(serde_json::json!({"adm_phase": "preliminary"}))
        .bind(project.project)
        .execute(&db.super_pool)
        .await
        .expect("declare the Preliminary phase");
    let catalog = insert_standard_artifact(
        &db,
        tenant,
        project.project,
        "preliminary",
        "principles_catalog",
        "approved",
    )
    .await;
    sqlx::query(
        "DELETE FROM architecture_artifact_entry WHERE tenant_id = $1 AND artifact_id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(catalog)
    .execute(&db.super_pool)
    .await
    .expect("clear the valid catalogue entries");
    let catalog_snapshot = principles_snapshot();
    let rows = principles_catalog_rows(&catalog_snapshot);
    insert_catalog_entries(&db, tenant, catalog, &rows[..10]).await;
    approve_standard_artifact(
        &db,
        tenant,
        project.project,
        "preliminary",
        "principle_derivation",
    )
    .await;
    approve_standard_artifact(
        &db,
        tenant,
        project.project,
        "preliminary",
        "principle_realization",
    )
    .await;

    let data = snapshot(&db, tenant).await;
    let cell = phase_cell(project_progress(&data, "MSP"), "preliminary");
    assert_eq!(
        cell["state"], "not-evidenced",
        "a mismatched catalogue was evidenced by the snapshot: {cell}"
    );
    assert_eq!(
        cell["refusal"], "architecture_principles_catalog_mismatch",
        "the snapshot did not name the catalogue defect: {cell}"
    );
    let detail = cell["refusal_detail"].as_str().unwrap_or_default();
    assert!(detail.contains("carries 10 entries"), "{cell}");
    assert!(detail.contains("33 entries"), "{cell}");
}

/// Snapshot parity: Preliminary evidence needs the approved derivation and realization
/// artefacts, with the same named refusal the advance returns.
#[tokio::test]
async fn phase_progress_refuses_missing_principle_derivation_and_realization() {
    let (db, tenant, _programme, project) = programme_fixture().await;
    seed_architecture_standard(&db, tenant).await;
    seed_adopted_profile(&db, tenant, serde_json::json!({}), serde_json::json!({})).await;
    sqlx::query("UPDATE project SET meta = $1 WHERE id = $2")
        .bind(serde_json::json!({"adm_phase": "preliminary"}))
        .bind(project.project)
        .execute(&db.super_pool)
        .await
        .expect("declare the Preliminary phase");
    insert_standard_artifact(
        &db,
        tenant,
        project.project,
        "preliminary",
        "principles_catalog",
        "approved",
    )
    .await;

    let data = snapshot(&db, tenant).await;
    let cell = phase_cell(project_progress(&data, "MSP"), "preliminary");
    assert_eq!(
        cell["state"], "not-evidenced",
        "missing principle diagrams were evidenced: {cell}"
    );
    assert_eq!(
        cell["refusal"], "architecture_principles_evidence_missing",
        "the snapshot did not name the missing principle evidence: {cell}"
    );
    let detail = cell["refusal_detail"].as_str().unwrap_or_default();
    assert!(detail.contains("principle_derivation"), "{cell}");
    assert!(detail.contains("principle_realization"), "{cell}");
}

/// Snapshot parity: the newest approved, non-superseded principles catalogue is selected; an
/// older approved catalogue stays `approved` after a supersede and must not refuse the gate.
#[tokio::test]
async fn phase_progress_selects_newest_approved_non_superseded_principles_catalogue() {
    let (db, tenant, _programme, project) = programme_fixture().await;
    seed_architecture_standard(&db, tenant).await;
    seed_adopted_profile(&db, tenant, serde_json::json!({}), serde_json::json!({})).await;
    sqlx::query("UPDATE project SET meta = $1 WHERE id = $2")
        .bind(serde_json::json!({"adm_phase": "preliminary"}))
        .bind(project.project)
        .execute(&db.super_pool)
        .await
        .expect("declare the Preliminary phase");
    let old = insert_standard_artifact(
        &db,
        tenant,
        project.project,
        "preliminary",
        "principles_catalog",
        "approved",
    )
    .await;
    // The old approved catalogue is the retired 10-entry shape, still `approved` after supersede.
    sqlx::query(
        "DELETE FROM architecture_artifact_entry WHERE tenant_id = $1 AND artifact_id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(old)
    .execute(&db.super_pool)
    .await
    .expect("clear the old catalogue entries");
    let catalog_snapshot = principles_snapshot();
    let rows = principles_catalog_rows(&catalog_snapshot);
    insert_catalog_entries(&db, tenant, old, &rows[..10]).await;
    let new_id: Uuid = sqlx::query_scalar(
        "INSERT INTO architecture_artifact
            (tenant_id, project_id, artifact_type_id, phase_code, plateau, artifact_kind, title,
             status, supersedes_id)
         SELECT $1, $2, t.id, 'preliminary', t.plateau, t.artifact_kind,
                'New PF-1 v5 principles catalogue', 'approved', $3
           FROM artifact_type t
          WHERE t.tenant_id = $1 AND t.key = 'principles_catalog'
            AND t.phase_code = 'preliminary'
          ORDER BY t.plateau
          LIMIT 1
         RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(project.project)
    .bind(old)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the superseding principles catalogue");
    insert_catalog_entries(&db, tenant, new_id, &rows).await;
    approve_standard_artifact(
        &db,
        tenant,
        project.project,
        "preliminary",
        "principle_derivation",
    )
    .await;
    approve_standard_artifact(
        &db,
        tenant,
        project.project,
        "preliminary",
        "principle_realization",
    )
    .await;

    let data = snapshot(&db, tenant).await;
    let cell = phase_cell(project_progress(&data, "MSP"), "preliminary");
    assert_eq!(
        cell["state"], "evidenced",
        "the newest approved non-superseded catalogue was not selected: {cell}"
    );
    assert!(cell["refusal"].is_null(), "{cell}");
}

// @verify=ADMP2.3
/// The maturity plan's milestone nodes (kind='milestone', meta.assessment_id) are reported by
/// the snapshot, and the baseline is the dated nine-dimension assessment.
#[tokio::test]
async fn maturity_plan_milestones_are_reported_by_the_snapshot() {
    let (db, tenant, _programme, project) = programme_fixture().await;
    let assessment = Uuid::now_v7();
    for dimension in [
        "architecture_process",
        "architecture_development",
        "business_linkage",
        "senior_management",
        "operating_unit_participation",
        "architecture_communication",
        "it_security",
        "architecture_governance",
        "investment_strategy",
    ] {
        sqlx::query(
            "INSERT INTO architecture_maturity
                (tenant_id, assessment_id, stage, dimension, score, evidence)
             VALUES ($1, $2, 'baseline', $3, 3, $4)",
        )
        .bind(tenant.as_uuid())
        .bind(assessment)
        .bind(dimension)
        .bind(serde_json::json!([{ "ref": "recorded baseline" }]))
        .execute(&db.super_pool)
        .await
        .expect("insert a maturity dimension");
    }
    let mut tx = store::begin_scoped(&db.owner, tenant)
        .await
        .expect("scope the maturity plan");
    let ids = store::architecture::plan_maturity_tx(
        &mut tx,
        tenant,
        project.project,
        Some(assessment),
        &[
            store::architecture::PlannedMilestone {
                title: "Baseline: nine dimensions recorded".to_owned(),
                target_date: chrono::NaiveDate::from_ymd_opt(2026, 12, 19).expect("a date"),
            },
            store::architecture::PlannedMilestone {
                title: "Stage 1: the adopted milestone definitions are met".to_owned(),
                target_date: chrono::NaiveDate::from_ymd_opt(2027, 1, 15).expect("a date"),
            },
        ],
    )
    .await
    .expect("record the maturity plan");
    tx.commit().await.expect("commit the maturity plan");
    assert_eq!(ids.len(), 2);

    let data = snapshot(&db, tenant).await;
    let plan = data.architecture["maturity_plan"]
        .as_array()
        .expect("maturity_plan is an array");
    assert_eq!(plan.len(), 2, "{plan:?}");
    for node in plan {
        assert_eq!(
            node["project_id"],
            serde_json::json!(project.project.to_string())
        );
        assert_eq!(
            node["assessment_id"],
            serde_json::json!(assessment.to_string())
        );
    }
    let dates: Vec<_> = plan.iter().map(|node| &node["target_date"]).collect();
    assert_eq!(dates, ["2026-12-19", "2027-01-15"], "{plan:?}");
    let maturity = data.architecture["maturity"]
        .as_array()
        .expect("maturity is an array");
    assert!(
        maturity.iter().any(|row| {
            row["assessment_id"] == serde_json::json!(assessment.to_string())
                && row["stage"] == "baseline"
                && row["assessed_at"].is_string()
        }),
        "the snapshot does not report the dated nine-dimension baseline: {maturity:?}"
    );
}

/// #3137: a maturity row is reported as evidenced only when the cell of the phase it rests on is.
///
/// @verify=ARCHPK.134
#[tokio::test]
async fn a_maturity_row_is_evidenced_only_with_its_phase_cell() {
    let (db, tenant, _programme, project) = programme_fixture().await;
    seed_architecture_standard(&db, tenant).await;
    seed_adopted_profile(&db, tenant, serde_json::json!({}), serde_json::json!({})).await;
    sqlx::query("UPDATE project SET meta = $1 WHERE id = $2")
        .bind(serde_json::json!({"adm_phase": "preliminary"}))
        .bind(project.project)
        .execute(&db.super_pool)
        .await
        .expect("declare the Preliminary phase");
    for (stage, rests_on) in [
        (
            "rests on Preliminary",
            serde_json::json!([{ "project_id": project.project, "phase_code": "preliminary" }]),
        ),
        (
            "rests on Preliminary and A",
            serde_json::json!([
                { "project_id": project.project, "phase_code": "preliminary" },
                { "project_id": project.project, "phase_code": "a" },
            ]),
        ),
        (
            "rests on an unknown project",
            serde_json::json!([{ "project_id": Uuid::now_v7(), "phase_code": "preliminary" }]),
        ),
        ("rests on nothing", serde_json::Value::Null),
    ] {
        sqlx::query(
            "INSERT INTO architecture_maturity
                (tenant_id, assessment_id, stage, dimension, score, evidence)
             VALUES ($1, $2, $3, 'it_security', 3, $4)",
        )
        .bind(tenant.as_uuid())
        .bind(Uuid::now_v7())
        .bind(stage)
        .bind(serde_json::json!({ "rests_on": rests_on }))
        .execute(&db.super_pool)
        .await
        .expect("insert a maturity row");
    }
    let states = |data: &store::snapshot::SnapshotData| -> Vec<(String, String, bool)> {
        let mut rows: Vec<_> = data.architecture["maturity"]
            .as_array()
            .expect("maturity is an array")
            .iter()
            .map(|row| {
                (
                    row["stage"].as_str().expect("a stage").to_owned(),
                    row["state"].as_str().expect("a state").to_owned(),
                    row["refusal_detail"].is_null(),
                )
            })
            .collect();
        rows.sort();
        rows
    };

    let data = snapshot(&db, tenant).await;
    let cell = phase_cell(project_progress(&data, "MSP"), "preliminary");
    assert_eq!(cell["state"], "not-evidenced", "{cell}");
    assert!(
        states(&data)
            .iter()
            .all(|(_, state, silent)| state == "not-evidenced" && !silent),
        "{:?}",
        states(&data)
    );

    for key in [
        "principles_catalog",
        "principle_derivation",
        "principle_realization",
    ] {
        insert_standard_artifact(&db, tenant, project.project, "preliminary", key, "approved")
            .await;
    }
    let data = snapshot(&db, tenant).await;
    let cell = phase_cell(project_progress(&data, "MSP"), "preliminary");
    assert_eq!(cell["state"], "evidenced", "{cell}");
    let expected = [
        ("rests on Preliminary", "evidenced", true),
        ("rests on Preliminary and A", "not-evidenced", false),
        ("rests on an unknown project", "not-evidenced", false),
        ("rests on nothing", "not-evidenced", false),
    ]
    .map(|(stage, state, silent)| (stage.to_owned(), state.to_owned(), silent));
    assert_eq!(states(&data), expected);
}

/// A rework card's meta keys are projected onto the card row; absent meta is JSON null, never an
/// empty string.
#[tokio::test]
async fn a_card_publishes_its_rework_keys_and_absent_meta_is_null() {
    let (db, tenant, _programme, project) = programme_fixture().await;
    let mut tx = store::begin_scoped(&db.owner, tenant)
        .await
        .expect("scoped tx");
    let rework = store::card::insert_card_tx(
        &mut tx,
        tenant,
        &store::card::NewCard {
            list_id: project.list,
            card_type_id: project.card_type,
            name: "Rework package".to_owned(),
            description: String::new(),
            position: Decimal::new(5, 0),
            parent_card_id: None,
            due_at: None,
            start_at: None,
            assignee_id: None,
            created_by: None,
            job_binding_id: None,
            feature_id: None,
            meta: serde_json::json!({
                "rework_key": "RW-1",
                "rule": "rule-x",
                "severity": "high",
            }),
        },
    )
    .await
    .expect("insert the rework card");
    tx.commit().await.expect("commit the rework card");

    let data = snapshot(&db, tenant).await;
    let cards = data.work["cards"].as_array().expect("cards");
    let row = cards
        .iter()
        .find(|row| row["id"] == serde_json::json!(rework.id.to_string()))
        .expect("the rework card");
    assert_eq!(row["rework_key"], "RW-1");
    assert_eq!(row["rule"], "rule-x");
    assert_eq!(row["severity"], "high");
    let plain = cards
        .iter()
        .find(|row| row["id"] == serde_json::json!(project.card.to_string()))
        .expect("the card with no meta");
    assert!(plain["rework_key"].is_null(), "{plain}");
    assert!(plain["rule"].is_null(), "{plain}");
    assert!(plain["severity"].is_null(), "{plain}");
}

/// P7: `msp.predictability` is computed on read from the committed PI rows — actual over
/// planned across the MEASURED objectives only, and a PI with no objectives reporting nulls,
/// never zeros.
#[tokio::test]
async fn msp_predictability_reports_measured_attainment_and_nulls() {
    let (db, tenant, programme, _project) = programme_fixture().await;
    let tranche: Uuid = sqlx::query_scalar(
        "INSERT INTO programme_tranche (tenant_id, programme_id, number, name)
         VALUES ($1, $2, 1, 'ART One') RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(programme)
    .fetch_one(&db.super_pool)
    .await
    .expect("tranche");
    let mut teams = Vec::new();
    for (key, name) in [("stream-a", "Stream A"), ("stream-b", "Stream B")] {
        let team: Uuid = sqlx::query_scalar(
            "INSERT INTO team (tenant_id, key, name) VALUES ($1, $2, $3) RETURNING id",
        )
        .bind(tenant.as_uuid())
        .bind(key)
        .bind(name)
        .fetch_one(&db.super_pool)
        .await
        .expect("team");
        sqlx::query(
            "INSERT INTO tranche_team (tenant_id, tranche_id, team_id) VALUES ($1, $2, $3)",
        )
        .bind(tenant.as_uuid())
        .bind(tranche)
        .bind(team)
        .execute(&db.super_pool)
        .await
        .expect("membership");
        teams.push(team);
    }
    let mut pis = Vec::new();
    for (period, starts_on, ends_on) in [
        ("PI 1", "2026-01-05", "2026-01-16"),
        ("PI 2", "2026-01-19", "2026-01-30"),
    ] {
        let cadence: Uuid = sqlx::query_scalar(
            "INSERT INTO programme_cadence
                (tenant_id, programme_id, kind, period, tranche_id, starts_on, ends_on)
             VALUES ($1, $2, 'pi', $3, $4, $5, $6) RETURNING id",
        )
        .bind(tenant.as_uuid())
        .bind(programme)
        .bind(period)
        .bind(tranche)
        .bind(starts_on.parse::<chrono::NaiveDate>().expect("start"))
        .bind(ends_on.parse::<chrono::NaiveDate>().expect("end"))
        .fetch_one(&db.super_pool)
        .await
        .expect("cadence");
        pis.push(cadence);
    }
    // PI 1: one measured objective (100 planned / 80 actual) and one committed but unmeasured
    // objective (50 planned, no actual). PI 2 carries no objective at all.
    for (team_id, key, planned, actual) in [
        (teams[0], "obj-a", 100, Some(80)),
        (teams[1], "obj-b", 50, None),
    ] {
        sqlx::query(
            "INSERT INTO pi_objective
                (tenant_id, cadence_id, team_id, key, name, planned_value, actual_value, status)
             VALUES ($1, $2, $3, $4, $5, $6, $7, 'done')",
        )
        .bind(tenant.as_uuid())
        .bind(pis[0])
        .bind(team_id)
        .bind(key)
        .bind(format!("Objective {key}"))
        .bind(planned)
        .bind(actual)
        .execute(&db.super_pool)
        .await
        .expect("objective");
    }

    let data = snapshot(&db, tenant).await;
    let rows = data.msp["predictability"]
        .as_array()
        .expect("predictability is an array");
    assert_eq!(rows.len(), 2, "{rows:?}");
    assert_eq!(rows[0]["period"], "PI 1", "{rows:?}");
    let first = &rows[0];
    assert_eq!(first["objective_count"], 2, "{first}");
    assert_eq!(first["measured_objective_count"], 1, "{first}");
    assert_eq!(first["planned_value"], 150, "{first}");
    assert_eq!(first["actual_value"], 80, "{first}");
    let attainment = first["attainment"].as_f64().expect("attainment");
    assert!(
        (attainment - 0.8).abs() < 1e-9,
        "actual over the MEASURED planned value (100, not the committed 150): {first}"
    );
    let team_rows = first["teams"].as_array().expect("teams");
    assert_eq!(team_rows.len(), 2, "{first}");
    assert_eq!(team_rows[0]["team_key"], "stream-a");
    assert!(
        team_rows[1]["actual_value"].is_null(),
        "the unmeasured team has no actual value, never zero: {first}"
    );
    assert!(
        team_rows[1]["attainment"].is_null(),
        "the unmeasured team has no denominator, never zero: {first}"
    );
    let second = &rows[1];
    assert_eq!(second["period"], "PI 2", "{rows:?}");
    assert!(
        second["planned_value"].is_null(),
        "a PI with no objective has no planned total, never zero: {second}"
    );
    assert!(
        second["actual_value"].is_null(),
        "a PI with no objective has no actual total, never zero: {second}"
    );
    assert!(
        second["attainment"].is_null(),
        "a PI with no denominator has null attainment, never zero: {second}"
    );
}

/// P9: the architecture snapshot carries the runway's NFR rows with their scope, attribute,
/// target and measurement — the pack's public evidence for the conformance claim.
#[tokio::test]
async fn architecture_nonfunctional_requirements_carry_their_scope() {
    let (db, tenant, programme, _project) = programme_fixture().await;
    sqlx::query(
        "INSERT INTO nonfunctional_requirement
             (tenant_id, programme_id, key, name, quality_attribute, target, measurement, status)
         VALUES ($1, $2, 'NFR-PERF-1', 'p95 latency', 'performance_efficiency',
                 'p95 under 300 ms', 'the gateway histogram, read weekly', 'accepted')",
    )
    .bind(tenant.as_uuid())
    .bind(programme)
    .execute(&db.super_pool)
    .await
    .expect("insert the NFR");

    let data = snapshot(&db, tenant).await;
    let rows = data.architecture["nonfunctional_requirements"]
        .as_array()
        .expect("nonfunctional_requirements is an array");
    assert_eq!(rows.len(), 1, "{rows:?}");
    let row = &rows[0];
    assert_eq!(row["key"], "NFR-PERF-1");
    assert_eq!(row["quality_attribute"], "performance_efficiency");
    assert_eq!(row["status"], "accepted");
    assert_eq!(
        row["programme_id"],
        serde_json::json!(programme.to_string())
    );
    assert!(row["project_id"].is_null(), "{row}");
    assert!(row["feature_id"].is_null(), "{row}");
    assert_eq!(row["target"], "p95 under 300 ms");
    assert_eq!(row["measurement"], "the gateway histogram, read weekly");
}

/// The measured 2026-12-18 baseline: 101 cells that the old artefact/live-contract shortcut showed
/// evidenced are refused by the gate (1 A without its live SAW, 49 F without the approved
/// implementation_migration_plan, 51 G without the gate's review/SoI), while 52 A cells and 4 F
/// cells that satisfy the gate remain evidenced; all 6 "Preliminary" declarations are listed
/// lowercase.
#[tokio::test]
async fn phase_progress_matches_the_measured_baseline_counts() {
    const MEASURED_REFUSED: usize = 101;
    const MEASURED_A_EVIDENCED: usize = 52;
    const MEASURED_F_EVIDENCED: usize = 4;
    const MEASURED_PRELIMINARY: usize = 6;
    let (db, tenant, programme, _project) = programme_fixture().await;
    seed_architecture_standard(&db, tenant).await;
    seed_adopted_profile(
        &db,
        tenant,
        serde_json::json!({}),
        serde_json::json!({
            "a": "statement_of_architecture_work",
            "f": "delivery_contract",
        }),
    )
    .await;

    // 52 A-passing projects; 1 A project with mandatory artifacts but no live SAW.
    sqlx::query(
        "INSERT INTO project (tenant_id, key, name, programme_id, meta)
         SELECT $1, 'A-OK-' || g::text, 'A OK ' || g::text, $2, $3
           FROM generate_series(1, 52) g",
    )
    .bind(tenant.as_uuid())
    .bind(programme)
    .bind(serde_json::json!({"adm_phase": "a"}))
    .execute(&db.super_pool)
    .await
    .expect("insert the 52 A-passing projects");
    sqlx::query(
        "INSERT INTO project (tenant_id, key, name, programme_id, meta)
         VALUES ($1, 'A-NOSAW', 'A without SAW', $2, $3)",
    )
    .bind(tenant.as_uuid())
    .bind(programme)
    .bind(serde_json::json!({"adm_phase": "a"}))
    .execute(&db.super_pool)
    .await
    .expect("insert the A project without a SAW");
    sqlx::query(
        "INSERT INTO architecture_artifact
            (tenant_id, project_id, artifact_type_id, phase_code, plateau, artifact_kind, title,
             status)
         SELECT $1, p.id, t.id, t.phase_code, t.plateau, t.artifact_kind, t.key, 'approved'
           FROM project p
           JOIN artifact_type t
             ON t.tenant_id = $1 AND t.phase_code = 'a' AND t.mandatory
          WHERE p.tenant_id = $1 AND (p.key LIKE 'A-OK-%' OR p.key = 'A-NOSAW')",
    )
    .bind(tenant.as_uuid())
    .execute(&db.super_pool)
    .await
    .expect("approve the A mandatory sets");
    sqlx::query(
        "INSERT INTO architecture_contract
            (tenant_id, project_id, kind, phase_code, title, status)
         SELECT $1, p.id, 'statement_of_architecture_work', 'a', 'SAW ' || p.key, 'live'
           FROM project p
          WHERE p.tenant_id = $1 AND p.key LIKE 'A-OK-%'",
    )
    .bind(tenant.as_uuid())
    .execute(&db.super_pool)
    .await
    .expect("publish the A SAWs");

    // 4 F-passing projects (mandatory plan + live delivery contract); 49 F projects with only
    // the live delivery contract and no approved plan.
    sqlx::query(
        "INSERT INTO project (tenant_id, key, name, programme_id, meta)
         SELECT $1, 'F-OK-' || g::text, 'F OK ' || g::text, $2, $3
           FROM generate_series(1, 4) g",
    )
    .bind(tenant.as_uuid())
    .bind(programme)
    .bind(serde_json::json!({"adm_phase": "f"}))
    .execute(&db.super_pool)
    .await
    .expect("insert the 4 F-passing projects");
    sqlx::query(
        "INSERT INTO project (tenant_id, key, name, programme_id, meta)
         SELECT $1, 'F-NOPLAN-' || g::text, 'F no plan ' || g::text, $2, $3
           FROM generate_series(1, 49) g",
    )
    .bind(tenant.as_uuid())
    .bind(programme)
    .bind(serde_json::json!({"adm_phase": "f"}))
    .execute(&db.super_pool)
    .await
    .expect("insert the 49 F projects without a plan");
    sqlx::query(
        "INSERT INTO architecture_artifact
            (tenant_id, project_id, artifact_type_id, phase_code, plateau, artifact_kind, title,
             status)
         SELECT $1, p.id, t.id, t.phase_code, t.plateau, t.artifact_kind, t.key, 'approved'
           FROM project p
           JOIN artifact_type t
             ON t.tenant_id = $1 AND t.phase_code = 'f' AND t.mandatory
          WHERE p.tenant_id = $1 AND p.key LIKE 'F-OK-%'",
    )
    .bind(tenant.as_uuid())
    .execute(&db.super_pool)
    .await
    .expect("approve the F mandatory plans");
    sqlx::query(
        "INSERT INTO architecture_contract
            (tenant_id, project_id, kind, phase_code, title, status)
         SELECT $1, p.id, 'delivery_contract', 'f', 'Delivery ' || p.key, 'live'
           FROM project p
          WHERE p.tenant_id = $1
            AND (p.key LIKE 'F-OK-%' OR p.key LIKE 'F-NOPLAN-%')",
    )
    .bind(tenant.as_uuid())
    .execute(&db.super_pool)
    .await
    .expect("publish the F delivery contracts");

    // 51 G projects with a live delivery contract and a compliance review but no gate
    // artefact/SoI: the old shortcut evidenced them, the gate refuses them.
    sqlx::query(
        "INSERT INTO project (tenant_id, key, name, programme_id, meta)
         SELECT $1, 'G-NOREVIEW-' || g::text, 'G no gate evidence ' || g::text, $2, $3
           FROM generate_series(1, 51) g",
    )
    .bind(tenant.as_uuid())
    .bind(programme)
    .bind(serde_json::json!({"adm_phase": "g"}))
    .execute(&db.super_pool)
    .await
    .expect("insert the 51 G projects");
    sqlx::query(
        "INSERT INTO architecture_contract
            (tenant_id, project_id, kind, phase_code, title, status)
         SELECT $1, p.id, 'delivery_contract', 'f', 'Delivery ' || p.key, 'live'
           FROM project p
          WHERE p.tenant_id = $1 AND p.key LIKE 'G-NOREVIEW-%'",
    )
    .bind(tenant.as_uuid())
    .execute(&db.super_pool)
    .await
    .expect("publish the G delivery contracts");
    let review_by = reviewer(&db).await;
    sqlx::query(
        "INSERT INTO architecture_compliance_review
            (tenant_id, project_id, contract_id, level, findings, evidence, reviewed_by)
         SELECT $1, p.id, c.id, 'compliant', '[]'::jsonb, '[]'::jsonb, $2
           FROM project p
           JOIN architecture_contract c
             ON c.tenant_id = p.tenant_id AND c.project_id = p.id
            AND c.kind = 'delivery_contract'
          WHERE p.tenant_id = $1 AND p.key LIKE 'G-NOREVIEW-%'",
    )
    .bind(tenant.as_uuid())
    .bind(review_by)
    .execute(&db.super_pool)
    .await
    .expect("insert the G compliance reviews");

    // 6 projects declaring Preliminary in mixed case.
    sqlx::query(
        "INSERT INTO project (tenant_id, key, name, programme_id, meta)
         SELECT $1, 'PRELIM-' || g::text, 'Preliminary ' || g::text, $2, $3
           FROM generate_series(1, 6) g",
    )
    .bind(tenant.as_uuid())
    .bind(programme)
    .bind(serde_json::json!({"adm_phase": "Preliminary"}))
    .execute(&db.super_pool)
    .await
    .expect("insert the 6 Preliminary projects");

    let data = snapshot(&db, tenant).await;
    let mut a_evidenced = 0_usize;
    let mut f_evidenced = 0_usize;
    let mut preliminary_listed = 0_usize;
    let mut refused_measured = 0_usize;
    for index in 1..=MEASURED_A_EVIDENCED {
        let key = format!("A-OK-{index}");
        assert_eq!(
            phase_cell(project_progress(&data, &key), "a")["state"],
            "evidenced",
            "the measured A pass {key} lost evidence"
        );
        a_evidenced += 1;
    }
    assert_eq!(
        phase_cell(project_progress(&data, "A-NOSAW"), "a")["state"],
        "not-evidenced",
        "an A project without a live SAW was evidenced"
    );
    assert_eq!(
        phase_cell(project_progress(&data, "A-NOSAW"), "a")["refusal"],
        "architecture_contract_not_live"
    );
    refused_measured += 1;
    for index in 1..=MEASURED_F_EVIDENCED {
        let key = format!("F-OK-{index}");
        assert_eq!(
            phase_cell(project_progress(&data, &key), "f")["state"],
            "evidenced",
            "the measured F pass {key} lost evidence"
        );
        f_evidenced += 1;
    }
    for index in 1..=49 {
        let key = format!("F-NOPLAN-{index}");
        assert_eq!(
            phase_cell(project_progress(&data, &key), "f")["state"],
            "not-evidenced",
            "an F project without its approved plan was evidenced"
        );
        assert_eq!(
            phase_cell(project_progress(&data, &key), "f")["refusal"],
            "architecture_artifact_missing"
        );
        refused_measured += 1;
    }
    for index in 1..=51 {
        let key = format!("G-NOREVIEW-{index}");
        assert_eq!(
            phase_cell(project_progress(&data, &key), "g")["state"],
            "not-evidenced",
            "a G project without gate evidence was evidenced"
        );
        refused_measured += 1;
    }
    for index in 1..=MEASURED_PRELIMINARY {
        let key = format!("PRELIM-{index}");
        let row = project_progress(&data, &key);
        assert_eq!(row["declared"]["adm_phase"], "preliminary", "{row}");
        assert_eq!(
            row["phases"]
                .as_array()
                .and_then(|rows| rows.first())
                .map(|phase| phase["phase"].clone()),
            Some(serde_json::json!("preliminary")),
            "the Preliminary declaration disappeared: {row}"
        );
        preliminary_listed += 1;
    }
    assert_eq!(a_evidenced, 52);
    assert_eq!(f_evidenced, 4);
    assert_eq!(preliminary_listed, 6);
    assert_eq!(refused_measured, MEASURED_REFUSED);
}

/// ADMP2.1/2.2 validation surface: the snapshot reports active architecture-board stubs and
/// approved principles catalogues with no subject-bound board decision.
#[tokio::test]
async fn snapshot_reports_board_problems_and_unbound_principles_catalogues() {
    let (db, tenant, _programme, project) = programme_fixture().await;
    seed_architecture_standard(&db, tenant).await;
    let stub: Uuid = sqlx::query_scalar(
        "INSERT INTO governance_body
            (tenant_id, kind, key, name, charter, commissioning_authority, decision_limits,
             members, status)
         VALUES ($1, 'architecture_board', 'stub-board', 'Stub Board', 'Decides', '', '{}'::jsonb,
                 '[]'::jsonb, 'active')
         RETURNING id",
    )
    .bind(tenant.as_uuid())
    .fetch_one(&db.super_pool)
    .await
    .expect("insert a stub board");
    let type_id: Uuid = sqlx::query_scalar(
        "SELECT id FROM artifact_type
          WHERE tenant_id = $1 AND key = 'principles_catalog' AND phase_code = 'preliminary'
          ORDER BY plateau LIMIT 1",
    )
    .bind(tenant.as_uuid())
    .fetch_one(&db.super_pool)
    .await
    .expect("a principles catalog type");
    let catalogue: Uuid = sqlx::query_scalar(
        "INSERT INTO architecture_artifact
            (tenant_id, project_id, artifact_type_id, phase_code, plateau, artifact_kind, title,
             status)
         VALUES ($1, $2, $3, 'preliminary', 'psa', 'principles_catalog', 'Unbound catalogue',
                 'approved')
         RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(project.project)
    .bind(type_id)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert an unbound principles catalogue");
    let catalog_snapshot = principles_snapshot();
    insert_catalog_entries(
        &db,
        tenant,
        catalogue,
        &principles_catalog_rows(&catalog_snapshot),
    )
    .await;

    let data = snapshot(&db, tenant).await;
    let problems = data.architecture["board_problems"]
        .as_array()
        .expect("board_problems is an array");
    let stub_row = problems
        .iter()
        .find(|row| row["key"] == "stub-board")
        .unwrap_or_else(|| panic!("the stub board is not reported: {problems:?}"));
    assert_eq!(stub_row["id"], serde_json::json!(stub.to_string()));
    let missing = stub_row["missing"].as_array().expect("missing fields");
    for field in ["commissioning_authority", "decision_limits", "members"] {
        assert!(
            missing.iter().any(|item| item.as_str() == Some(field)),
            "the stub board is not reported missing {field}: {stub_row}"
        );
    }
    let unbound = data.architecture["principles_catalogs_missing_board_decision"]
        .as_array()
        .expect("principles_catalogs_missing_board_decision is an array");
    assert!(
        unbound.contains(&serde_json::json!(catalogue.to_string())),
        "the unbound catalogue is not reported: {unbound:?}"
    );
}

/// ADMP3.2: a cancelled earlier phase node blocks a later phase cell, even when the current
/// phase's own node row is absent; a satisfied gate does not override the ordering block.
#[tokio::test]
async fn cancelled_earlier_phase_node_blocks_snapshot_phase_progress() {
    let (db, tenant, _programme, project) = programme_fixture().await;
    seed_architecture_standard(&db, tenant).await;
    seed_adopted_profile(&db, tenant, serde_json::json!({}), serde_json::json!({})).await;
    sqlx::query("UPDATE project SET meta = $1 WHERE id = $2")
        .bind(serde_json::json!({"adm_phase": "b"}))
        .bind(project.project)
        .execute(&db.super_pool)
        .await
        .expect("declare the architecture project");
    approve_phase_mandatory(&db, tenant, project.project, "b").await;
    insert_phase_node(&db, tenant, project.project, 0, "preliminary", "accepted").await;
    insert_phase_node(&db, tenant, project.project, 1, "a", "cancelled").await;
    // b has no node row: the earlier cancelled a still blocks b.
    let data = snapshot(&db, tenant).await;
    let row = project_progress(&data, "MSP");
    let b_cell = phase_cell(row, "b");
    assert_eq!(
        b_cell["state"], "not-evidenced",
        "a satisfied b gate was evidenced despite cancelled a: {row}"
    );
    assert_eq!(
        b_cell["refusal"], "architecture_phase_out_of_order",
        "the refusal does not name the earlier non-accepted node: {b_cell}"
    );
    assert!(b_cell["node"].is_null(), "b has no node row: {b_cell}");
    assert_eq!(phase_cell(row, "a")["node"]["status"], "cancelled", "{row}");
}

// ── PGST (#3338): model-bound stale mandatory artefacts in phase_progress ─────────────────

/// A model row with one published revision at `content_hash`.
async fn insert_published_model(db: &common::TestDb, tenant: TenantId, content_hash: &str) -> Uuid {
    let model: Uuid = sqlx::query_scalar(
        "INSERT INTO model (tenant_id, language, language_version, title, meta)
         VALUES ($1, 'archimate', '3.2', 'Bound programme model', '{}'::jsonb)
         RETURNING id",
    )
    .bind(tenant.as_uuid())
    .fetch_one(&db.super_pool)
    .await
    .expect("insert model");
    let revision: Uuid = sqlx::query_scalar(
        "INSERT INTO revision
             (tenant_id, entity_type, entity_id, seq, label, content, content_hash, status)
         VALUES ($1, 'model', $2, 1, 'published', '{}'::jsonb, $3, 'published')
         RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(model)
    .bind(content_hash)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert published revision");
    sqlx::query(
        "UPDATE model SET head_revision = 1, published_revision_id = $3
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(model)
    .bind(revision)
    .execute(&db.super_pool)
    .await
    .expect("point the model at its published revision");
    model
}

async fn set_artifact_meta(db: &common::TestDb, tenant: TenantId, artifact: Uuid, meta: Value) {
    sqlx::query("UPDATE architecture_artifact SET meta = $3 WHERE tenant_id = $1 AND id = $2")
        .bind(tenant.as_uuid())
        .bind(artifact)
        .bind(meta)
        .execute(&db.super_pool)
        .await
        .expect("update the artefact meta");
}

async fn bind_phase_a_artifact_to_model(
    db: &common::TestDb,
    tenant: TenantId,
    project: Uuid,
    model: Uuid,
    graph_hash: &str,
) -> Uuid {
    let keys = mandatory_keys(db, tenant, "a").await;
    let bound_key = keys
        .first()
        .expect("phase A has a mandatory artefact type")
        .clone();
    let bound = approve_standard_artifact(db, tenant, project, "a", &bound_key).await;
    set_artifact_meta(
        db,
        tenant,
        bound,
        serde_json::json!({"model_id": model.to_string(), "graph_hash": graph_hash}),
    )
    .await;
    for key in &keys[1..] {
        approve_standard_artifact(db, tenant, project, "a", key).await;
    }
    bound
}

// @verify=PGST.1
#[tokio::test]
async fn phase_progress_marks_stale_model_bound_mandatory_artefact_not_evidenced() {
    let (db, tenant, _programme, project) = programme_fixture().await;
    seed_architecture_standard(&db, tenant).await;
    seed_adopted_profile(&db, tenant, serde_json::json!({}), serde_json::json!({})).await;
    sqlx::query("UPDATE project SET meta = $1 WHERE id = $2")
        .bind(serde_json::json!({"adm_phase": "a"}))
        .bind(project.project)
        .execute(&db.super_pool)
        .await
        .expect("declare the architecture project");
    let model = insert_published_model(&db, tenant, "hash-h").await;
    let bound = bind_phase_a_artifact_to_model(&db, tenant, project.project, model, "hash-h").await;

    let fresh = snapshot(&db, tenant).await;
    let row = project_progress(&fresh, "MSP");
    assert_eq!(
        phase_cell(row, "a")["state"],
        "evidenced",
        "a bound artefact at the published hash is evidenced: {row}"
    );

    // Republish the model at a new content hash.
    sqlx::query(
        "UPDATE revision SET content_hash = 'hash-h2'
          WHERE tenant_id = $1 AND entity_type = 'model' AND entity_id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(model)
    .execute(&db.super_pool)
    .await
    .expect("republish the model at a new hash");

    let stale = snapshot(&db, tenant).await;
    let row = project_progress(&stale, "MSP");
    let cell = phase_cell(row, "a");
    assert_eq!(
        cell["state"], "not-evidenced",
        "a stale model-bound mandatory artefact was evidenced: {cell}"
    );
    assert_eq!(
        cell["refusal"], "architecture_artifact_model_stale",
        "the snapshot refusal does not carry the advance refusal code: {cell}"
    );
    let detail = cell["refusal_detail"].as_str().unwrap_or_default();
    assert!(
        detail.contains(&bound.to_string()) && detail.contains("no longer the published revision"),
        "the refusal does not name the stale artefact and its binding: {cell}"
    );
}

// @verify=PGST.2
#[tokio::test]
async fn re_binding_the_artefact_restores_the_snapshot_cell() {
    let (db, tenant, _programme, project) = programme_fixture().await;
    seed_architecture_standard(&db, tenant).await;
    seed_adopted_profile(&db, tenant, serde_json::json!({}), serde_json::json!({})).await;
    sqlx::query("UPDATE project SET meta = $1 WHERE id = $2")
        .bind(serde_json::json!({"adm_phase": "a"}))
        .bind(project.project)
        .execute(&db.super_pool)
        .await
        .expect("declare the architecture project");
    let model = insert_published_model(&db, tenant, "hash-h").await;
    let bound = bind_phase_a_artifact_to_model(&db, tenant, project.project, model, "hash-h").await;

    sqlx::query(
        "UPDATE revision SET content_hash = 'hash-h2'
          WHERE tenant_id = $1 AND entity_type = 'model' AND entity_id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(model)
    .execute(&db.super_pool)
    .await
    .expect("republish the model at a new hash");
    let stale = snapshot(&db, tenant).await;
    assert_eq!(
        phase_cell(project_progress(&stale, "MSP"), "a")["state"],
        "not-evidenced",
        "the stale cell was evidenced before re-binding"
    );

    // Re-bind the artefact to the model's new published revision and hash.
    set_artifact_meta(
        &db,
        tenant,
        bound,
        serde_json::json!({"model_id": model.to_string(), "graph_hash": "hash-h2"}),
    )
    .await;
    let restored = snapshot(&db, tenant).await;
    let row = project_progress(&restored, "MSP");
    assert_eq!(
        phase_cell(row, "a")["state"],
        "evidenced",
        "re-binding did not restore the phase cell: {row}"
    );
}
