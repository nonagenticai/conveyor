#![forbid(unsafe_code)]
//! The delivery view's data: each project's observed activity window, parent/child cards, and the
//! per-project and per-card spend the portfolio and kanban read (SPEC_V2 §5.1; issue #528).
//!
//! The boundary suite (`snapshot_scope.rs`) proves *which* projects are public. This one proves
//! what the public rows carry once a project is in: the activity window the Gantt draws, the
//! `card.parent_card_id` the kanban groups by, and the priced/unpriced split — never a zero for a
//! model with no commercial price.

#[path = "../../../apps/server/tests/common/mod.rs"]
mod common;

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
        "INSERT INTO card_type (tenant_id, code, label) VALUES ($1, 'feature', 'Feature')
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

/// A declared ADM phase reports every phase `a..h`, the contract and compliance row that evidence
/// one phase, and the next phase that still lacks evidence.
#[tokio::test]
async fn a_declared_adm_phase_reports_contract_compliance_and_next_required() {
    let (db, tenant, _programme, project) = programme_fixture().await;
    let review_by = reviewer(&db).await;
    sqlx::query("UPDATE project SET meta = $1, programme_stage = 'capability' WHERE id = $2")
        .bind(serde_json::json!({"adm_phase": "b"}))
        .bind(project.project)
        .execute(&db.super_pool)
        .await
        .expect("declare the ADM phase");
    let contract: Uuid = sqlx::query_scalar(
        "INSERT INTO architecture_contract
             (tenant_id, project_id, kind, phase_code, title, status)
         VALUES ($1, $2, 'statement_of_architecture_work', 'a', 'SAW', 'live')
         RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(project.project)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the contract");
    sqlx::query(
        "INSERT INTO architecture_artifact
             (tenant_id, project_id, phase_code, plateau, artifact_kind, title)
         VALUES ($1, $2, 'a', 'hld', 'catalog', 'Baseline architecture')",
    )
    .bind(tenant.as_uuid())
    .bind(project.project)
    .execute(&db.super_pool)
    .await
    .expect("insert the artefact");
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
    let rows = data.architecture["phase_progress"]
        .as_array()
        .expect("phase_progress is an array");
    let row = rows
        .iter()
        .find(|row| row["project"] == "MSP")
        .expect("the declaring project");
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

/// The phase gate's evidence, not any row that names a phase: an approved artefact evidences
/// its phase, a draft one does not, and only a live contract counts (a superseded one is the
/// record of what used to close the phase).
#[tokio::test]
async fn only_approved_artefacts_and_live_contracts_evidence_a_phase() {
    let (db, tenant, _programme, project) = programme_fixture().await;
    sqlx::query("UPDATE project SET meta = $1 WHERE id = $2")
        .bind(serde_json::json!({"adm_phase": "a", "plateau": "psa"}))
        .bind(project.project)
        .execute(&db.super_pool)
        .await
        .expect("declare the ADM phase");
    // Phase C: a draft artefact (the table's default status).
    sqlx::query(
        "INSERT INTO architecture_artifact
             (tenant_id, project_id, phase_code, plateau, artifact_kind, title)
         VALUES ($1, $2, 'c', 'hld', 'catalog', 'Draft data entity catalog')",
    )
    .bind(tenant.as_uuid())
    .bind(project.project)
    .execute(&db.super_pool)
    .await
    .expect("insert the draft artefact");
    // Phase D: a superseded contract.
    sqlx::query(
        "INSERT INTO architecture_contract
             (tenant_id, project_id, kind, phase_code, title, status)
         VALUES ($1, $2, 'statement_of_architecture_work', 'd', 'Retired SAW', 'superseded')",
    )
    .bind(tenant.as_uuid())
    .bind(project.project)
    .execute(&db.super_pool)
    .await
    .expect("insert the superseded contract");
    // Phase E: an approved artefact — the positive control.
    sqlx::query(
        "INSERT INTO architecture_artifact
             (tenant_id, project_id, phase_code, plateau, artifact_kind, title, status)
         VALUES ($1, $2, 'e', 'hld', 'matrix', 'Approved gap analysis', 'approved')",
    )
    .bind(tenant.as_uuid())
    .bind(project.project)
    .execute(&db.super_pool)
    .await
    .expect("insert the approved artefact");

    let data = snapshot(&db, tenant).await;
    let rows = data.architecture["phase_progress"]
        .as_array()
        .expect("phase_progress is an array");
    let row = rows
        .iter()
        .find(|row| row["project"] == "MSP")
        .expect("the declaring project");
    let phases = row["phases"].as_array().expect("phases");
    let phase = |code: &str| {
        phases
            .iter()
            .find(|phase| phase["phase"] == code)
            .unwrap_or_else(|| panic!("phase {code} in {row}"))
    };
    assert_eq!(
        phase("c")["state"],
        "not-evidenced",
        "a draft artefact evidenced its phase: {}",
        phase("c")
    );
    assert_eq!(
        phase("d")["state"],
        "not-evidenced",
        "a superseded contract evidenced its phase: {}",
        phase("d")
    );
    assert!(
        phase("d")["contract"].is_null(),
        "a superseded contract is rendered as the phase's contract: {}",
        phase("d")
    );
    assert_eq!(
        phase("e")["state"],
        "evidenced",
        "an approved artefact is the gate's evidence: {}",
        phase("e")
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
    sqlx::query("UPDATE project SET meta = $1 WHERE id = $2")
        .bind(serde_json::json!({"adm_phase": "g", "plateau": "hld"}))
        .bind(project.project)
        .execute(&db.super_pool)
        .await
        .expect("declare the ADM phase");
    let contract: Uuid = sqlx::query_scalar(
        "INSERT INTO architecture_contract
             (tenant_id, project_id, kind, phase_code, title, status)
         VALUES ($1, $2, 'delivery_contract', 'f', 'Delivery contract', 'live')
         RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(project.project)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the delivery contract");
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
    let row = data.architecture["phase_progress"]
        .as_array()
        .expect("phase_progress is an array")
        .iter()
        .find(|row| row["project"] == "MSP")
        .expect("the declaring project");
    let phases = row["phases"].as_array().expect("phases");
    let phase = |code: &str| {
        phases
            .iter()
            .find(|phase| phase["phase"] == code)
            .unwrap_or_else(|| panic!("phase {code} in {row}"))
    };
    assert_eq!(phase("g")["state"], "evidenced", "{}", phase("g"));
    assert_eq!(phase("g")["contract"]["kind"], "delivery_contract");
    assert!(phase("g")["compliance"].is_object());
    assert_eq!(phase("h")["state"], "evidenced", "{}", phase("h"));
    assert_eq!(
        phase("h")["compliance"]["outcome"],
        serde_json::json!({"kind": "change"})
    );
}

// @verify=arch-snapshot-join.2
/// The delivery contract's review evidences G on its own; H additionally needs the typed outcome.
#[tokio::test]
async fn a_delivery_review_without_an_outcome_leaves_h_unevidenced() {
    let (db, tenant, _programme, project) = programme_fixture().await;
    let review_by = reviewer(&db).await;
    sqlx::query("UPDATE project SET meta = $1 WHERE id = $2")
        .bind(serde_json::json!({"adm_phase": "g", "plateau": "hld"}))
        .bind(project.project)
        .execute(&db.super_pool)
        .await
        .expect("declare the ADM phase");
    let contract: Uuid = sqlx::query_scalar(
        "INSERT INTO architecture_contract
             (tenant_id, project_id, kind, phase_code, title, status)
         VALUES ($1, $2, 'delivery_contract', 'f', 'Delivery contract', 'live')
         RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(project.project)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the delivery contract");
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
    let row = data.architecture["phase_progress"]
        .as_array()
        .expect("phase_progress is an array")
        .iter()
        .find(|row| row["project"] == "MSP")
        .expect("the declaring project");
    let phases = row["phases"].as_array().expect("phases");
    let phase = |code: &str| {
        phases
            .iter()
            .find(|phase| phase["phase"] == code)
            .unwrap_or_else(|| panic!("phase {code} in {row}"))
    };
    assert_eq!(phase("g")["state"], "evidenced", "{}", phase("g"));
    assert_eq!(phase("h")["state"], "not-evidenced", "{}", phase("h"));
    assert!(phase("h")["compliance"]["outcome"].is_null());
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
