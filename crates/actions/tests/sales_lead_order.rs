//! AS-33 — sales lead-to-order acceptance (conveyor#2719).
//!
//! `cargo test -p conveyor-actions --test sales_lead_order`.

use crate::support;

use conveyor_actions::{Authority, InvokeRequest, UsageContext, invoke, registry};
use conveyor_auth::Role;
use serde_json::{Value, json};
use uuid::Uuid;

const TOKEN: &str = "dev:alice";

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

fn text(value: &Value, field: &str) -> String {
    value[field]
        .as_str()
        .unwrap_or_else(|| panic!("{field} is not a string in {value}"))
        .to_owned()
}

fn job_request(action: &str, input: Value, actor_id: Uuid) -> InvokeRequest {
    InvokeRequest {
        credential_alias: None,
        action: action.to_owned(),
        input,
        precondition: None,
        idempotency_key: None,
        approval_id: None,
        actor_id,
        actor_kind: "agent".to_owned(),
        role: Role::Admin,
        policy: Default::default(),
        authority: Authority::Internal,
        request_id: Some("rid-sales-2719".to_owned()),
        trace_id: Some("trace-sales-2719".to_owned()),
        depth: 0,
        app_key: "conveyor-test".to_owned(),
        usage: None::<UsageContext>,
    }
}

async fn fixture() -> (support::Pg, support::Running, support::Seeded) {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    conveyor_store::seed::seed_catalogue(&pg.owner, Some("dev-a"))
        .await
        .expect("the full catalogue export");
    let running = support::Running::start(&pg).await;
    (pg, running, seeded)
}

async fn crm_board(running: &support::Running) -> (String, String, String) {
    let (status, created) = running
        .invoke(
            "projects.create",
            TOKEN,
            json!({
                "title": format!("Sales pipeline {}", Uuid::now_v7().simple()),
                "project_type_code": "crm"
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    let project_id = text(output(&created), "id");
    let (status, view) = running
        .invoke(
            "projects.get",
            TOKEN,
            json!({"id": project_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{view}");
    let board_id = text(&output(&view)["boards"][0], "id");
    let (status, board) = running
        .invoke(
            "boards.get",
            TOKEN,
            json!({"id": board_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{board}");
    let lists = output(&board)["lists"].as_array().expect("lists");
    let lane = |kind: &str| {
        let row = lists
            .iter()
            .find(|row| row["list"]["kind"] == kind)
            .unwrap_or_else(|| panic!("no {kind} lane in {board}"));
        text(&row["list"], "id")
    };
    (board_id, lane("intake"), lane("active"))
}

async fn publish_sales_procedure(pg: &support::Pg, seeded: &support::Seeded) -> i32 {
    conveyor_store::process_seed::apply_type(&pg.runtime, seeded.tenant, "crm_lead")
        .await
        .expect("the crm_lead processes publish");
    sqlx::query_scalar(
        "SELECT max(ps.position)
           FROM process_step ps
           JOIN process p ON p.tenant_id = ps.tenant_id AND p.id = ps.process_id
          WHERE p.tenant_id = $1 AND p.key = 'crm_lead.READY' AND p.status = 'published'",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the order step position")
}

async fn create_lead(
    running: &support::Running,
    seeded: &support::Seeded,
    board_id: &str,
    list_id: &str,
    qualified: bool,
) -> String {
    let (status, body) = running
        .invoke(
            "lead.intake",
            TOKEN,
            json!({
                "name": "Sales Lead",
                "email": "lead@example.test",
                "board_id": board_id,
                "list_id": list_id,
                "accountable_seat": seeded.user_id,
                "consent_to_contact": true,
                "source": "web",
                "qualification": {"qualified": qualified}
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    text(output(&body), "card_id")
}

async fn card_state(pg: &support::Pg, card_id: &str) -> (Uuid, i64, Value) {
    sqlx::query_as("SELECT list_id, version, meta FROM card WHERE id = $1")
        .bind(Uuid::parse_str(card_id).expect("card id"))
        .fetch_one(&pg.super_pool)
        .await
        .expect("read card state")
}

async fn active_job_binding(pg: &support::Pg, tenant: Uuid) -> Uuid {
    let suffix = Uuid::now_v7().simple().to_string();
    let industry: Uuid = sqlx::query_scalar(
        "INSERT INTO industry (tenant_id, key, name) VALUES ($1, $2, 'Sales')
         RETURNING id",
    )
    .bind(tenant)
    .bind(format!("sales_{suffix}"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the industry");
    let process: Uuid = sqlx::query_scalar(
        "INSERT INTO process (tenant_id, key, title) VALUES ($1, $2, 'Sales job')
         RETURNING id",
    )
    .bind(tenant)
    .bind(format!("sales_job_{suffix}"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the process");
    let job: Uuid = sqlx::query_scalar(
        "INSERT INTO job_catalogue
             (tenant_id, job_key, industry_id, family, title, status, definition)
         VALUES ($1, $2, $3, 'delivery', 'Sales job', 'active', '{}'::jsonb)
         RETURNING id",
    )
    .bind(tenant)
    .bind(format!("sales_job_{suffix}"))
    .bind(industry)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the job");
    let release_hash = "b".repeat(64);
    let release: Uuid = sqlx::query_scalar(
        "INSERT INTO job_release (tenant_id, job_id, release_hash, release_snapshot)
         VALUES ($1, $2, $3, '{}'::jsonb) RETURNING id",
    )
    .bind(tenant)
    .bind(job)
    .bind(&release_hash)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the release");
    sqlx::query_scalar(
        "INSERT INTO job_binding
             (tenant_id, job_id, release_id, release_hash, release_snapshot,
              process_id, executor_kind, status)
         VALUES ($1, $2, $3, $4, '{}'::jsonb, $5, 'procedure', 'active')
         RETURNING id",
    )
    .bind(tenant)
    .bind(job)
    .bind(release)
    .bind(&release_hash)
    .bind(process)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the active binding")
}

/// A trusted capability-agent principal: an active `capability_agent` row plus the `app_user`
/// principal minted for it (`agent:<tenant>:<key>`), the identity the executor resolves.
async fn trusted_agent(pg: &support::Pg, seeded: &support::Seeded, key: &str) -> (Uuid, Uuid) {
    let capability: Uuid = sqlx::query_scalar(
        "INSERT INTO capability (tenant_id, code, label, status)
         VALUES ($1, $2, $3, 'active') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(format!("cap_{key}"))
    .bind(format!("Capability {key}"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the agent capability");
    let agent: Uuid = sqlx::query_scalar(
        "INSERT INTO capability_agent
             (tenant_id, capability_id, key, role, status, model_ref, prompt_ref,
              allowed_actions, max_iterations, timeout_secs)
         VALUES ($1, $2, $3, 'tool_agent', 'active', 'test-model', 'agent@1',
                 '{}'::text[], 4, 60)
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(capability)
    .bind(key)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the capability agent");
    let mut conn = pg.owner.acquire().await.expect("owner connection");
    let actor_id =
        conveyor_store::identity::ensure_agent_principal_tx(&mut conn, seeded.tenant, key)
            .await
            .expect("mint the agent principal");
    (agent, actor_id)
}

/// An active `internal_agent` job binding whose executor is the given capability agent.
async fn agent_job_binding(pg: &support::Pg, tenant: Uuid, agent_id: Uuid) -> Uuid {
    let suffix = Uuid::now_v7().simple().to_string();
    let industry: Uuid = sqlx::query_scalar(
        "INSERT INTO industry (tenant_id, key, name) VALUES ($1, $2, 'Sales')
         RETURNING id",
    )
    .bind(tenant)
    .bind(format!("sales_{suffix}"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the industry");
    let job: Uuid = sqlx::query_scalar(
        "INSERT INTO job_catalogue
             (tenant_id, job_key, industry_id, family, title, status, definition)
         VALUES ($1, $2, $3, 'delivery', 'Sales job', 'active', '{}'::jsonb)
         RETURNING id",
    )
    .bind(tenant)
    .bind(format!("sales_job_{suffix}"))
    .bind(industry)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the job");
    let release_hash = "b".repeat(64);
    let release: Uuid = sqlx::query_scalar(
        "INSERT INTO job_release (tenant_id, job_id, release_hash, release_snapshot)
         VALUES ($1, $2, $3, '{}'::jsonb) RETURNING id",
    )
    .bind(tenant)
    .bind(job)
    .bind(&release_hash)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the release");
    sqlx::query_scalar(
        "INSERT INTO job_binding
             (tenant_id, job_id, release_id, release_hash, release_snapshot,
              capability_agent_id, executor_kind, status)
         VALUES ($1, $2, $3, $4, '{}'::jsonb, $5, 'internal_agent', 'active')
         RETURNING id",
    )
    .bind(tenant)
    .bind(job)
    .bind(release)
    .bind(&release_hash)
    .bind(agent_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the agent binding")
}

/// @verify=PBI-33.1 — a qualified lead advances to the order step with its step and evidence.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_qualified_lead_advances_to_an_order() {
    let (pg, running, seeded) = fixture().await;
    let (board_id, intake_id, active_id) = crm_board(&running).await;
    let order_step = publish_sales_procedure(&pg, &seeded).await;
    let card_id = create_lead(&running, &seeded, &board_id, &intake_id, true).await;

    let (status, advanced) = running
        .invoke(
            "sales.advance",
            TOKEN,
            json!({
                "card_id": card_id,
                "step_position": order_step,
                "evidence": {
                    "note": "signed order",
                    "document": "sales-order-1"
                }
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{advanced}");
    assert_eq!(output(&advanced)["state"], "active", "{advanced}");
    assert_eq!(output(&advanced)["to_list_id"], active_id, "{advanced}");
    let transition_id = text(output(&advanced), "transition_id");

    let (list_id, _version, meta) = card_state(&pg, &card_id).await;
    assert_eq!(
        list_id.to_string(),
        active_id,
        "the lead card moved to the order step's active lane"
    );
    assert_eq!(
        meta["sales_state"], "active",
        "the lead card records the step's state: {meta}"
    );
    assert_eq!(meta["sales_step_position"], order_step, "{meta}");

    let transitions: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM sales_transition WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(&transition_id).expect("transition id"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("count transitions");
    assert_eq!(transitions, 1, "the transition is recorded");

    let row: (i32, String, Value, Uuid) = sqlx::query_as(
        "SELECT step_position, to_state, evidence, accountable_seat
           FROM sales_transition WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(&transition_id).expect("transition id"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("read the transition");
    assert_eq!(row.0, order_step, "the procedure step is recorded");
    assert_eq!(row.1, "active", "the step state is recorded");
    assert_eq!(row.2["note"], "signed order", "the evidence is recorded");
    assert_eq!(row.3, seeded.user_id, "the accountable seat is recorded");
}

/// @verify=PBI-33.2 — an unqualified lead cannot reach the order step; the card keeps its state.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_unqualified_lead_cannot_reach_the_order_step() {
    let (pg, running, seeded) = fixture().await;
    let (board_id, intake_id, _active_id) = crm_board(&running).await;
    let order_step = publish_sales_procedure(&pg, &seeded).await;
    let card_id = create_lead(&running, &seeded, &board_id, &intake_id, false).await;
    let before = card_state(&pg, &card_id).await;

    let (status, refused) = running
        .invoke(
            "sales.advance",
            TOKEN,
            json!({
                "card_id": card_id,
                "step_position": order_step,
                "evidence": {"note": "attempted order"}
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(
        refused.get("type").and_then(Value::as_str),
        Some("sales_lead_unqualified"),
        "{refused}"
    );
    let after = card_state(&pg, &card_id).await;
    assert_eq!(
        before, after,
        "a refused unqualified advance leaves the lead card unchanged"
    );
    let transitions: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM sales_transition WHERE tenant_id = $1 AND card_id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(&card_id).expect("card id"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("count transitions");
    assert_eq!(transitions, 0, "a refused advance records no transition");
}

/// @verify=PBI-33.3 — the executor job cannot approve its own sale and writes no approval row.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_job_cannot_approve_its_own_sale() {
    let (pg, running, seeded) = fixture().await;
    let (board_id, intake_id, _active_id) = crm_board(&running).await;
    let card_id = create_lead(&running, &seeded, &board_id, &intake_id, true).await;
    let binding = active_job_binding(&pg, seeded.tenant_id).await;
    let card_uuid = Uuid::parse_str(&card_id).expect("card id");
    sqlx::query("UPDATE card SET job_binding_id = $2 WHERE id = $1")
        .bind(card_uuid)
        .bind(binding)
        .execute(&pg.super_pool)
        .await
        .expect("bind the card to the job");

    let before: i64 =
        sqlx::query_scalar("SELECT count(*) FROM approval WHERE tenant_id = $1 AND card_id = $2")
            .bind(seeded.tenant_id)
            .bind(card_uuid)
            .fetch_one(&pg.super_pool)
            .await
            .expect("count approvals");

    let refused = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        job_request(
            "sales.approve",
            json!({
                "card_id": card_id,
                "job_binding_id": binding,
                "evidence": {"note": "self-approval"}
            }),
            seeded.user_id,
        ),
    )
    .await
    .expect_err("the bound job cannot approve its own sale");
    assert_eq!(refused.status, 409, "{refused:?}");
    assert_eq!(refused.code, "sales_self_approval", "{refused:?}");

    let after: i64 =
        sqlx::query_scalar("SELECT count(*) FROM approval WHERE tenant_id = $1 AND card_id = $2")
            .bind(seeded.tenant_id)
            .bind(card_uuid)
            .fetch_one(&pg.super_pool)
            .await
            .expect("count approvals");
    assert_eq!(
        before, after,
        "a refused self-approval writes no approval row"
    );

    // A distinct human approver may open the closing approval.
    let (status, approved) = running
        .invoke(
            "sales.approve",
            TOKEN,
            json!({
                "card_id": card_id,
                "evidence": {"note": "human approval"}
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{approved}");
    assert_eq!(text(output(&approved), "gate"), "sales.approve");
    let after_human: i64 =
        sqlx::query_scalar("SELECT count(*) FROM approval WHERE tenant_id = $1 AND card_id = $2")
            .bind(seeded.tenant_id)
            .bind(card_uuid)
            .fetch_one(&pg.super_pool)
            .await
            .expect("count approvals");
    assert_eq!(
        after_human,
        after + 1,
        "an authorised approver opens exactly one approval row"
    );
}

async fn count_card_approvals(pg: &support::Pg, tenant: Uuid, card_uuid: Uuid) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM approval WHERE tenant_id = $1 AND card_id = $2")
        .bind(tenant)
        .bind(card_uuid)
        .fetch_one(&pg.super_pool)
        .await
        .expect("count approvals")
}

/// @verify=PBI-33.3 — a foreign `job_binding_id` cannot bypass the bound-job guard; the card's
/// own bound agent is refused whether it declares a foreign binding or nothing, an unprovable
/// non-user caller fails closed, and no approval row is written. A distinct trusted job may open
/// the closing approval.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn foreign_job_binding_id_cannot_bypass_sales_approve_guard() {
    let (pg, running, seeded) = fixture().await;
    let (board_id, intake_id, _active_id) = crm_board(&running).await;
    let card_id = create_lead(&running, &seeded, &board_id, &intake_id, true).await;
    let card_uuid = Uuid::parse_str(&card_id).expect("card id");
    let (bound_agent, bound_actor) = trusted_agent(&pg, &seeded, "sales-bound").await;
    let binding = agent_job_binding(&pg, seeded.tenant_id, bound_agent).await;
    sqlx::query("UPDATE card SET job_binding_id = $2 WHERE id = $1")
        .bind(card_uuid)
        .bind(binding)
        .execute(&pg.super_pool)
        .await
        .expect("bind the card to the job");
    let foreign = Uuid::now_v7();
    let before = count_card_approvals(&pg, seeded.tenant_id, card_uuid).await;

    // The bound job's own trusted principal declaring a foreign binding is still refused.
    let refused = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        job_request(
            "sales.approve",
            json!({
                "card_id": card_id,
                "job_binding_id": foreign,
                "evidence": {"note": "self-approval with a foreign binding"}
            }),
            bound_actor,
        ),
    )
    .await
    .expect_err("a foreign binding id cannot bypass the sales-approval guard");
    assert_eq!(refused.status, 409, "{refused:?}");
    assert_eq!(refused.code, "sales_self_approval", "{refused:?}");

    // A non-user caller with no trusted capability-agent principal fails closed.
    let refused = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        job_request(
            "sales.approve",
            json!({
                "card_id": card_id,
                "job_binding_id": foreign,
                "evidence": {"note": "unprovable caller"}
            }),
            seeded.user_id,
        ),
    )
    .await
    .expect_err("an unprovable non-user caller cannot open the closing approval");
    assert_eq!(refused.status, 409, "{refused:?}");
    assert_eq!(refused.code, "sales_self_approval", "{refused:?}");
    assert_eq!(
        count_card_approvals(&pg, seeded.tenant_id, card_uuid).await,
        before,
        "refused self-approvals write no approval row"
    );

    // A genuinely different trusted job may open the closing approval.
    let (other_agent, other_actor) = trusted_agent(&pg, &seeded, "sales-other").await;
    let other_binding = agent_job_binding(&pg, seeded.tenant_id, other_agent).await;
    let outcome = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        job_request(
            "sales.approve",
            json!({
                "card_id": card_id,
                "job_binding_id": other_binding,
                "evidence": {"note": "distinct trusted job"}
            }),
            other_actor,
        ),
    )
    .await
    .expect("a distinct trusted job may open the closing approval");
    assert_eq!(outcome.status, 201, "{outcome:?}");
    let output_body = outcome.body.get("output").unwrap_or(&outcome.body);
    assert_eq!(text(output_body, "gate"), "sales.approve");
    assert_eq!(
        count_card_approvals(&pg, seeded.tenant_id, card_uuid).await,
        before + 1,
        "a distinct trusted job opens exactly one approval row"
    );
}

/// @verify=PBI-33.4 — a missing sales procedure fails closed naming the missing procedure.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_missing_sales_procedure_fails_closed() {
    let (pg, running, seeded) = fixture().await;
    let (board_id, intake_id, _active_id) = crm_board(&running).await;
    let card_id = create_lead(&running, &seeded, &board_id, &intake_id, true).await;
    let before = card_state(&pg, &card_id).await;

    let (status, refused) = running
        .invoke(
            "sales.advance",
            TOKEN,
            json!({
                "card_id": card_id,
                "evidence": {"note": "no procedure"}
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(
        refused.get("type").and_then(Value::as_str),
        Some("sales_procedure_missing"),
        "{refused}"
    );
    let rendered = refused.to_string();
    assert!(
        rendered.contains("sales procedure"),
        "the refusal names the missing sales procedure: {rendered}"
    );
    let transitions: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM sales_transition WHERE tenant_id = $1 AND card_id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(&card_id).expect("card id"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("count transitions");
    assert_eq!(
        transitions, 0,
        "no transition is recorded without a procedure"
    );
    let after = card_state(&pg, &card_id).await;
    assert_eq!(before, after, "the lead card stays unchanged");
}
