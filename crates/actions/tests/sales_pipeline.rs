//! Wave E WP-E1 — M3 sales pipeline acceptance (local build-out).
//!
//! @verify=WVE.2.1 a qualified lead from an accepted handover becomes a governed typed sales card
//!                 (`crm_lead` + `opportunity`) carrying its typed fields, linked contact/company
//!                 cards and owner; `sales.advance` moves it along the published procedure and
//!                 fails closed naming the missing procedure when none is published.
//! @verify=WVE.2.2 the proposal and contract steps produce versioned governed documents behind
//!                 server-side approval gates; the requester cannot decide and the advance past
//!                 each stage refuses until a distinct approver approves.
//! @verify=WVE.2.3 a paid generation step is licence-gated before any spend and its usage is
//!                 recorded once against the tenant in `usage_event` (`sales_paid_step`).
//! @verify=WVE.2.4 the sales work is served on the existing project/board/card destinations and
//!                 adds no new route or walk room.
//! @verify=WVE.2.5 the typed contact<->company card relation refuses a wrong card type, a self
//!                 link and a duplicate link, and reads back through `contact.links`.
//! @verify=WVE.2.6 the M3 procedure set (demo, pricing, proposal, contract, onboarding) is
//!                 declared with its document/approval/paid flags and stages advance in order.
//! @verify=WVE.2.7 a deal opens at the contract step, cannot be won before the contract approval,
//!                 and closes to won/lost with the opportunity stage updated.
//! @verify=WVE.2.8 sales records are tenant-scoped: a cross-tenant read answers not-found.
//!
//! Runtime pending preflight; this file is source-complete and is not claimed compiled.

use crate::support;

use conveyor_actions::{Authority, InvokeRequest, UsageContext, invoke, registry};
use conveyor_auth::Role;
use serde_json::{Value, json};
use uuid::Uuid;

const TOKEN: &str = "dev:alice";
const REVIEWER_TOKEN: &str = "dev:reviewer";

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

fn text(value: &Value, field: &str) -> String {
    value[field]
        .as_str()
        .unwrap_or_else(|| panic!("{field} is not a string in {value}"))
        .to_owned()
}

async fn call(running: &support::Running, action: &str, token: &str, input: Value) -> (u16, Value) {
    running.invoke(action, token, input, None, None, None).await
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

async fn two_tenants() -> (
    support::Pg,
    support::Running,
    support::Seeded,
    support::Seeded,
) {
    let pg = support::Pg::fresh().await;
    let a = support::seed(&pg, "dev-a", "alice", "Alice").await;
    let b = support::seed(&pg, "dev-b", "bob", "Bob").await;
    for slug in ["dev-a", "dev-b"] {
        conveyor_store::seed::seed_catalogue(&pg.owner, Some(slug))
            .await
            .expect("the catalogue seed");
    }
    let running = support::Running::start(&pg).await;
    (pg, running, a, b)
}

async fn crm_board(running: &support::Running, token: &str) -> (String, String, String) {
    let (status, created) = call(
        running,
        "projects.create",
        token,
        json!({
            "title": format!("Sales pipeline {}", Uuid::now_v7().simple()),
            "project_type_code": "crm"
        }),
    )
    .await;
    assert_eq!(status, 201, "{created}");
    let project_id = text(output(&created), "id");
    let (status, view) = call(running, "projects.get", token, json!({"id": project_id})).await;
    assert_eq!(status, 200, "{view}");
    let board_id = text(&output(&view)["boards"][0], "id");
    let (status, board) = call(running, "boards.get", token, json!({"id": board_id})).await;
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
    let (status, body) = call(
        running,
        "lead.intake",
        TOKEN,
        json!({
            "name": "Sales Pipeline Lead",
            "email": "lead@example.test",
            "board_id": board_id,
            "list_id": list_id,
            "accountable_seat": seeded.user_id,
            "consent_to_contact": true,
            "source": "web",
            "qualification": {"qualified": qualified}
        }),
    )
    .await;
    assert_eq!(status, 201, "{body}");
    text(output(&body), "card_id")
}

async fn qualify_and_handover(running: &support::Running, seeded: &support::Seeded, card_id: &str) {
    let (status, qualified) = call(
        running,
        "lead.qualify",
        TOKEN,
        json!({
            "card_id": card_id,
            "criteria": [
                {"key": "budget", "weight": 50, "passed": true, "evidence": "budget confirmed"},
                {"key": "timeline", "weight": 50, "passed": true, "evidence": "Q1 window"}
            ],
            "threshold": 60
        }),
    )
    .await;
    assert_eq!(status, 201, "{qualified}");
    assert_eq!(output(&qualified)["band"], "qualified", "{qualified}");
    let (status, handed) = call(
        running,
        "lead.handover",
        TOKEN,
        json!({
            "card_id": card_id,
            "owner_id": seeded.user_id,
            "note": "accepted marketing handover"
        }),
    )
    .await;
    assert_eq!(status, 201, "{handed}");
}

async fn create_company(
    running: &support::Running,
    seeded: &support::Seeded,
    board_id: &str,
    list_id: &str,
) -> (String, String) {
    let (status, body) = call(
        running,
        "company.create",
        TOKEN,
        json!({
            "name": "Acme Corporation",
            "owner_id": seeded.user_id,
            "board_id": board_id,
            "list_id": list_id,
            "domain": "Acme.Example",
            "website": "https://acme.example"
        }),
    )
    .await;
    assert_eq!(status, 201, "{body}");
    assert_eq!(output(&body)["domain"], "acme.example", "{body}");
    (text(output(&body), "id"), text(output(&body), "card_id"))
}

async fn create_contact(
    running: &support::Running,
    seeded: &support::Seeded,
    board_id: &str,
    list_id: &str,
) -> (String, String) {
    let (status, body) = call(
        running,
        "contact.create",
        TOKEN,
        json!({
            "name": "Dana Buyer",
            "owner_id": seeded.user_id,
            "board_id": board_id,
            "list_id": list_id,
            "email": "Dana@Example.Test",
            "title": "CTO"
        }),
    )
    .await;
    assert_eq!(status, 201, "{body}");
    assert_eq!(output(&body)["email"], "dana@example.test", "{body}");
    (text(output(&body), "id"), text(output(&body), "card_id"))
}

async fn link_contact_company(
    running: &support::Running,
    contact_card_id: &str,
    company_card_id: &str,
) -> (u16, Value) {
    call(
        running,
        "contact.link_company",
        TOKEN,
        json!({
            "contact_card_id": contact_card_id,
            "company_card_id": company_card_id,
            "role_title": "CTO",
            "is_primary": true
        }),
    )
    .await
}

async fn link_lead_company(
    running: &support::Running,
    lead_card_id: &str,
    company_id: &str,
) -> (u16, Value) {
    call(
        running,
        "contact.link_lead",
        TOKEN,
        json!({
            "lead_card_id": lead_card_id,
            "company_id": company_id,
            "is_primary": true
        }),
    )
    .await
}

async fn link_lead_contact(
    running: &support::Running,
    lead_card_id: &str,
    contact_id: &str,
) -> (u16, Value) {
    call(
        running,
        "contact.link_lead",
        TOKEN,
        json!({
            "lead_card_id": lead_card_id,
            "contact_id": contact_id,
            "is_primary": true
        }),
    )
    .await
}

async fn create_opportunity(
    running: &support::Running,
    card_id: &str,
    pipeline_id: Option<&str>,
    company_id: Option<&str>,
    contact_id: Option<&str>,
) -> Value {
    let mut input = json!({
        "card_id": card_id,
        "amount_cents": 250000,
        "currency": "usd",
        "probability": 40,
        "next_action": "book demo",
        "expected_close_date": "2027-03-31",
        "attributes": {"segment": "enterprise"}
    });
    if let Some(pipeline_id) = pipeline_id {
        input["pipeline_id"] = json!(pipeline_id);
    }
    if let Some(company_id) = company_id {
        input["company_id"] = json!(company_id);
    }
    if let Some(contact_id) = contact_id {
        input["contact_id"] = json!(contact_id);
    }
    let (status, body) = call(running, "opportunity.create", TOKEN, input).await;
    assert_eq!(status, 201, "{body}");
    output(&body).clone()
}

async fn advance(
    running: &support::Running,
    token: &str,
    opportunity_id: &str,
    stage: Option<&str>,
) -> (u16, Value) {
    let mut input = json!({
        "opportunity_id": opportunity_id,
        "evidence": {"note": "stage advance"}
    });
    if let Some(stage) = stage {
        input["stage"] = json!(stage);
    }
    call(running, "opportunity.advance", token, input).await
}

async fn approve(running: &support::Running, approval_id: &str) -> (u16, Value) {
    call(
        running,
        "approvals.decide",
        REVIEWER_TOKEN,
        json!({
            "approval_id": approval_id,
            "decision": "approve",
            "note": "approved by distinct reviewer"
        }),
    )
    .await
}

/// An active `job_binding` row in the seeded tenant, for the bound-job self-approval guard.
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
    .expect("insert the binding")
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
        request_id: Some("rid-wave-e-sales-pipeline".to_owned()),
        trace_id: Some("trace-wave-e-sales-pipeline".to_owned()),
        depth: 0,
        app_key: "conveyor".to_owned(),
        usage: None::<UsageContext>,
    }
}

async fn bind_card_to_job(pg: &support::Pg, card_id: &str, binding: Uuid) {
    sqlx::query("UPDATE card SET job_binding_id = $2 WHERE id = $1")
        .bind(Uuid::parse_str(card_id).expect("card uuid"))
        .bind(binding)
        .execute(&pg.super_pool)
        .await
        .expect("bind the card to the job");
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

/// A qualified lead handed over from marketing becomes a typed opportunity carrying its typed
/// fields, the typed contact<->company card link and its owner; `sales.advance` moves the card
/// along the published procedure.
///
/// @verify=WVE.2.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn wve_2_1_qualified_lead_becomes_governed_typed_sales_card() {
    let (pg, running, seeded) = fixture().await;
    let (board_id, intake_id, _active_id) = crm_board(&running, TOKEN).await;
    let order_step = publish_sales_procedure(&pg, &seeded).await;
    let card_id = create_lead(&running, &seeded, &board_id, &intake_id, true).await;
    qualify_and_handover(&running, &seeded, &card_id).await;

    let (status, pipeline) = call(
        &running,
        "pipeline.create",
        TOKEN,
        json!({
            "name": "Q1 Sales Pipeline",
            "board_id": board_id
        }),
    )
    .await;
    assert_eq!(status, 201, "{pipeline}");
    let pipeline_id = text(output(&pipeline), "id");
    assert_eq!(output(&pipeline)["procedure_key"], "sales.m3", "{pipeline}");

    let (company_id, company_card_id) =
        create_company(&running, &seeded, &board_id, &intake_id).await;
    let (contact_id, contact_card_id) =
        create_contact(&running, &seeded, &board_id, &intake_id).await;
    let (status, link) = link_contact_company(&running, &contact_card_id, &company_card_id).await;
    assert_eq!(status, 201, "{link}");
    assert_eq!(output(&link)["relation"], "works_at", "{link}");
    let (status, lead_company) = link_lead_company(&running, &card_id, &company_id).await;
    assert_eq!(status, 201, "{lead_company}");
    let (status, lead_contact) = link_lead_contact(&running, &card_id, &contact_id).await;
    assert_eq!(status, 201, "{lead_contact}");

    let opportunity = create_opportunity(
        &running,
        &card_id,
        Some(pipeline_id.as_str()),
        Some(company_id.as_str()),
        Some(contact_id.as_str()),
    )
    .await;
    let opportunity_id = text(&opportunity, "id");
    assert_eq!(opportunity["card_id"], card_id.as_str(), "{opportunity}");
    assert_eq!(opportunity["stage"], "qualified", "{opportunity}");
    assert_eq!(
        opportunity["amount_cents"].as_i64(),
        Some(250000),
        "{opportunity}"
    );
    assert_eq!(opportunity["currency"], "USD", "{opportunity}");
    let owner_text = seeded.user_id.to_string();
    assert_eq!(
        opportunity["owner_id"],
        owner_text.as_str(),
        "{opportunity}"
    );
    assert_eq!(
        opportunity["company_id"],
        company_id.as_str(),
        "{opportunity}"
    );
    assert_eq!(
        opportunity["contact_id"],
        contact_id.as_str(),
        "{opportunity}"
    );
    assert_eq!(opportunity["next_action"], "book demo", "{opportunity}");
    assert_eq!(
        opportunity["expected_close_date"], "2027-03-31",
        "{opportunity}"
    );

    // The opportunity row and the typed card link exist in the tenant.
    let card_uuid = Uuid::parse_str(&card_id).expect("lead card uuid");
    let opportunity_rows: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM opportunity WHERE tenant_id = $1 AND card_id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(card_uuid)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count opportunity");
    assert_eq!(
        opportunity_rows, 1,
        "one opportunity row per qualified card"
    );
    let link_rows: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM contact_company_link
          WHERE tenant_id = $1 AND contact_card_id = $2 AND company_card_id = $3",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(&contact_card_id).expect("contact card uuid"))
    .bind(Uuid::parse_str(&company_card_id).expect("company card uuid"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("count typed link");
    assert_eq!(link_rows, 1, "the typed contact<->company link is stored");
    let meta: Value = sqlx::query_scalar("SELECT meta FROM card WHERE id = $1")
        .bind(card_uuid)
        .fetch_one(&pg.super_pool)
        .await
        .expect("read card meta");
    assert_eq!(
        meta["sales_opportunity_id"],
        opportunity_id.as_str(),
        "the lead card carries its opportunity id: {meta}"
    );

    // The existing sales surface advances the card along the published sales procedure.
    let (status, advanced) = call(
        &running,
        "sales.advance",
        TOKEN,
        json!({
            "card_id": card_id,
            "step_position": order_step,
            "evidence": {"note": "signed order", "document": "sales-order-1"}
        }),
    )
    .await;
    assert_eq!(status, 201, "{advanced}");
    assert_eq!(output(&advanced)["state"], "active", "{advanced}");
    let meta: Value = sqlx::query_scalar("SELECT meta FROM card WHERE id = $1")
        .bind(card_uuid)
        .fetch_one(&pg.super_pool)
        .await
        .expect("read card meta after advance");
    assert_eq!(meta["sales_state"], "active", "{meta}");

    // The opportunity reads back with its typed fields and no procedure step yet.
    let (status, fetched) = call(
        &running,
        "opportunity.get",
        TOKEN,
        json!({"opportunity_id": opportunity_id}),
    )
    .await;
    assert_eq!(status, 200, "{fetched}");
    assert_eq!(output(&fetched)["stage"], "qualified", "{fetched}");
    assert_eq!(
        output(&fetched)["steps"].as_array().map(Vec::len),
        Some(0),
        "{fetched}"
    );
}

/// @verify=WVE.2.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn wve_2_1_missing_sales_procedure_fails_closed() {
    let (pg, running, seeded) = fixture().await;
    let (board_id, intake_id, _active_id) = crm_board(&running, TOKEN).await;
    let card_id = create_lead(&running, &seeded, &board_id, &intake_id, true).await;

    let (status, refused) = call(
        &running,
        "sales.advance",
        TOKEN,
        json!({
            "card_id": card_id,
            "evidence": {"note": "no procedure published"}
        }),
    )
    .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(
        output(&refused)["type"],
        "sales_procedure_missing",
        "{refused}"
    );
    assert!(
        refused.to_string().contains("sales procedure"),
        "the refusal names the missing sales procedure: {refused}"
    );
    let transitions: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM sales_transition WHERE tenant_id = $1 AND card_id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(&card_id).expect("card uuid"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("count transitions");
    assert_eq!(
        transitions, 0,
        "no transition is recorded without a procedure"
    );
}

/// @verify=WVE.2.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn wve_2_2_proposal_and_contract_documents_behind_approvals() {
    let (pg, running, seeded) = fixture().await;
    let (board_id, intake_id, _active_id) = crm_board(&running, TOKEN).await;
    let card_id = create_lead(&running, &seeded, &board_id, &intake_id, true).await;
    qualify_and_handover(&running, &seeded, &card_id).await;
    let opportunity = create_opportunity(&running, &card_id, None, None, None).await;
    let opportunity_id = text(&opportunity, "id");

    for expected in ["demo", "pricing", "proposal"] {
        let (status, advanced) = advance(&running, TOKEN, &opportunity_id, None).await;
        assert_eq!(status, 201, "{advanced}");
        assert_eq!(output(&advanced)["stage"], expected, "{advanced}");
    }
    let (status, refused) = advance(&running, TOKEN, &opportunity_id, None).await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(
        output(&refused)["type"],
        "sales_step_document_missing",
        "{refused}"
    );

    // The proposal document is stored and versioned; the gate is an approval row.
    let (status, proposal) = call(
        &running,
        "opportunity.step_document",
        TOKEN,
        json!({
            "opportunity_id": opportunity_id,
            "stage": "proposal",
            "title": "Proposal — Acme",
            "body": "# Proposal\n\nScope and pricing for Acme.",
            "evidence": {"version": "v1"}
        }),
    )
    .await;
    assert_eq!(status, 201, "{proposal}");
    assert_eq!(output(&proposal)["gate"], "sales.proposal", "{proposal}");
    assert_eq!(
        output(&proposal)["approval_status"],
        "pending",
        "{proposal}"
    );
    let target = format!("opportunity/{opportunity_id}/proposal");
    assert_eq!(output(&proposal)["target"], target.as_str(), "{proposal}");
    let proposal_document_id = text(output(&proposal), "document_id");
    let proposal_approval_id = text(output(&proposal), "approval_id");
    let opportunity_uuid = Uuid::parse_str(&opportunity_id).expect("opportunity uuid");
    let proposal_step_status: String = sqlx::query_scalar(
        "SELECT status FROM sales_step
          WHERE tenant_id = $1 AND opportunity_id = $2 AND stage = 'proposal'",
    )
    .bind(seeded.tenant_id)
    .bind(opportunity_uuid)
    .fetch_one(&pg.super_pool)
    .await
    .expect("read proposal step status");
    assert_eq!(
        proposal_step_status, "pending_approval",
        "the document parks the proposal step on its approval gate"
    );
    assert_eq!(
        text(output(&proposal), "content_hash").len(),
        64,
        "{proposal}"
    );
    let document_uuid = Uuid::parse_str(&proposal_document_id).expect("document uuid");
    let row: (String, String, Value) =
        sqlx::query_as("SELECT status, body, meta FROM document WHERE tenant_id = $1 AND id = $2")
            .bind(seeded.tenant_id)
            .bind(document_uuid)
            .fetch_one(&pg.super_pool)
            .await
            .expect("read proposal document");
    assert_eq!(row.0, "active", "the proposal document is active");
    assert!(
        row.1.contains("# Proposal"),
        "the body is stored: {}",
        row.1
    );
    assert_eq!(row.2["kind"], "sales_proposal", "{}", row.2);
    let revisions: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM revision
          WHERE tenant_id = $1 AND entity_type = 'document' AND entity_id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(document_uuid)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count proposal revisions");
    assert_eq!(revisions, 1, "the proposal document is versioned");
    let approval_uuid = Uuid::parse_str(&proposal_approval_id).expect("approval uuid");
    let approval: (String, String) =
        sqlx::query_as("SELECT status, gate FROM approval WHERE tenant_id = $1 AND id = $2")
            .bind(seeded.tenant_id)
            .bind(approval_uuid)
            .fetch_one(&pg.super_pool)
            .await
            .expect("read proposal approval");
    assert_eq!(approval.0, "pending", "the approval gate starts pending");
    assert_eq!(approval.1, "sales.proposal");

    // The step cannot advance until the approval is approved.
    let (status, refused) = advance(&running, TOKEN, &opportunity_id, None).await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(
        output(&refused)["type"],
        "sales_step_not_approved",
        "{refused}"
    );
    // The requester cannot decide their own gate.
    let (status, self_decision) = call(
        &running,
        "approvals.decide",
        TOKEN,
        json!({
            "approval_id": proposal_approval_id,
            "decision": "approve",
            "note": "self approval attempt"
        }),
    )
    .await;
    assert_eq!(status, 409, "{self_decision}");
    let still_pending: String =
        sqlx::query_scalar("SELECT status FROM approval WHERE tenant_id = $1 AND id = $2")
            .bind(seeded.tenant_id)
            .bind(approval_uuid)
            .fetch_one(&pg.super_pool)
            .await
            .expect("read proposal approval status");
    assert_eq!(
        still_pending, "pending",
        "a refused self-decision leaves the gate pending"
    );

    let (status, approved) = approve(&running, &proposal_approval_id).await;
    assert_eq!(status, 200, "{approved}");
    let (status, advanced) = advance(&running, TOKEN, &opportunity_id, None).await;
    assert_eq!(status, 201, "{advanced}");
    assert_eq!(output(&advanced)["stage"], "contract", "{advanced}");
    let proposal_step_status: String = sqlx::query_scalar(
        "SELECT status FROM sales_step
          WHERE tenant_id = $1 AND opportunity_id = $2 AND stage = 'proposal'",
    )
    .bind(seeded.tenant_id)
    .bind(opportunity_uuid)
    .fetch_one(&pg.super_pool)
    .await
    .expect("read completed proposal step");
    assert_eq!(
        proposal_step_status, "completed",
        "leaving the approved proposal stage records its step completed"
    );

    // The contract step repeats the document + approval gate path.
    let (status, contract) = call(
        &running,
        "opportunity.step_document",
        TOKEN,
        json!({
            "opportunity_id": opportunity_id,
            "stage": "contract",
            "title": "Contract — Acme",
            "body": "# Contract\n\nTerms and signatures.",
            "evidence": {"version": "v1"}
        }),
    )
    .await;
    assert_eq!(status, 201, "{contract}");
    assert_eq!(output(&contract)["gate"], "sales.contract", "{contract}");
    let contract_approval_id = text(output(&contract), "approval_id");
    let contract_step_status: String = sqlx::query_scalar(
        "SELECT status FROM sales_step
          WHERE tenant_id = $1 AND opportunity_id = $2 AND stage = 'contract'",
    )
    .bind(seeded.tenant_id)
    .bind(opportunity_uuid)
    .fetch_one(&pg.super_pool)
    .await
    .expect("read contract step status");
    assert_eq!(
        contract_step_status, "pending_approval",
        "the contract document parks the contract step on its approval gate"
    );
    let (status, refused) = advance(&running, TOKEN, &opportunity_id, None).await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(
        output(&refused)["type"],
        "sales_step_not_approved",
        "{refused}"
    );
    let (status, approved) = approve(&running, &contract_approval_id).await;
    assert_eq!(status, 200, "{approved}");
    let (status, advanced) = advance(&running, TOKEN, &opportunity_id, None).await;
    assert_eq!(status, 201, "{advanced}");
    assert_eq!(output(&advanced)["stage"], "onboarding", "{advanced}");
    let contract_step_status: String = sqlx::query_scalar(
        "SELECT status FROM sales_step
          WHERE tenant_id = $1 AND opportunity_id = $2 AND stage = 'contract'",
    )
    .bind(seeded.tenant_id)
    .bind(opportunity_uuid)
    .fetch_one(&pg.super_pool)
    .await
    .expect("read completed contract step");
    assert_eq!(
        contract_step_status, "completed",
        "leaving the approved contract stage records its step completed"
    );
}

/// @verify=WVE.2.2 — the bound job carrying the card cannot open its own proposal gate.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn wve_2_2_bound_job_cannot_request_its_own_gate() {
    let (pg, running, seeded) = fixture().await;
    let (board_id, intake_id, _active_id) = crm_board(&running, TOKEN).await;
    let card_id = create_lead(&running, &seeded, &board_id, &intake_id, true).await;
    qualify_and_handover(&running, &seeded, &card_id).await;
    let opportunity = create_opportunity(&running, &card_id, None, None, None).await;
    let opportunity_id = text(&opportunity, "id");
    for expected in ["demo", "pricing", "proposal"] {
        let (status, advanced) = advance(&running, TOKEN, &opportunity_id, None).await;
        assert_eq!(status, 201, "{advanced}");
        assert_eq!(output(&advanced)["stage"], expected, "{advanced}");
    }
    let binding = active_job_binding(&pg, seeded.tenant_id).await;
    bind_card_to_job(&pg, &card_id, binding).await;

    // The bound job naming its own binding is refused before any document/approval row.
    let refused = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        job_request(
            "opportunity.step_document",
            json!({
                "opportunity_id": opportunity_id,
                "stage": "proposal",
                "title": "Proposal — Acme",
                "body": "# Proposal\n\nScope.",
                "job_binding_id": binding.to_string()
            }),
            seeded.user_id,
        ),
    )
    .await
    .expect_err("the bound job cannot request its own proposal gate");
    assert_eq!(refused.status, 409, "{refused:?}");
    assert_eq!(refused.code, "sales_self_approval", "{refused:?}");

    // A non-user caller naming no binding is treated as the card's own bound job too.
    let refused = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        job_request(
            "opportunity.step_document",
            json!({
                "opportunity_id": opportunity_id,
                "stage": "proposal",
                "title": "Proposal — Acme",
                "body": "# Proposal\n\nScope."
            }),
            seeded.user_id,
        ),
    )
    .await
    .expect_err("an unnamed non-user caller cannot request the gate either");
    assert_eq!(refused.status, 409, "{refused:?}");
    assert_eq!(refused.code, "sales_self_approval", "{refused:?}");

    let step_rows: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM sales_step
          WHERE tenant_id = $1 AND opportunity_id = $2 AND stage = 'proposal'
            AND (document_id IS NOT NULL OR approval_id IS NOT NULL)",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(&opportunity_id).expect("opportunity uuid"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("count gated proposal steps");
    assert_eq!(
        step_rows, 0,
        "a refused self-approval writes no document gate"
    );
    let document_rows: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM document WHERE tenant_id = $1 AND meta->>'stage' = 'proposal'",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count proposal documents");
    assert_eq!(
        document_rows, 0,
        "a refused self-approval writes no document"
    );
    let approval_rows: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM approval WHERE tenant_id = $1 AND gate = 'sales.proposal'",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count proposal approvals");
    assert_eq!(
        approval_rows, 0,
        "a refused self-approval writes no approval row"
    );

    // Source test: both gate-opening and deal-closing carry the bound-job check.
    let source = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/src/sales_pipeline.rs"
    ))
    .expect("read sales_pipeline action source");
    assert!(
        source.contains("card.job_binding_id"),
        "the self-approval check compares against the card's bound job"
    );
    assert!(
        source.matches("\"sales_self_approval\"").count() >= 2,
        "both step_document and deal.close refuse a bound job's self-approval"
    );
}

/// @verify=PRICING.2 — the seeded default templates and the M3 step template binding.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn pricing_2_seeded_sales_templates_compose_step_documents() {
    let (pg, running, seeded) = fixture().await;
    let (board_id, intake_id, _active_id) = crm_board(&running, TOKEN).await;
    let card_id = create_lead(&running, &seeded, &board_id, &intake_id, true).await;
    qualify_and_handover(&running, &seeded, &card_id).await;
    let opportunity = create_opportunity(&running, &card_id, None, None, None).await;
    let opportunity_id = text(&opportunity, "id");
    for expected in ["demo", "pricing", "proposal"] {
        let (status, advanced) = advance(&running, TOKEN, &opportunity_id, None).await;
        assert_eq!(status, 201, "{advanced}");
        assert_eq!(output(&advanced)["stage"], expected, "{advanced}");
    }

    // seed_catalogue installs proposal.default and contract.default at version 1.
    let (status, proposal_template) = call(
        &running,
        "pricing.template_get",
        TOKEN,
        json!({"template_key": "proposal.default", "template_kind": "proposal"}),
    )
    .await;
    assert_eq!(status, 200, "{proposal_template}");
    assert_eq!(
        output(&proposal_template)["version"],
        1,
        "{proposal_template}"
    );
    assert_eq!(
        output(&proposal_template)["body_template"],
        "# Proposal\n\nPrepared for {{opportunity.name}}.\n",
        "{proposal_template}"
    );
    let (status, contract_template) = call(
        &running,
        "pricing.template_get",
        TOKEN,
        json!({"template_key": "contract.default", "template_kind": "contract"}),
    )
    .await;
    assert_eq!(status, 200, "{contract_template}");
    assert_eq!(
        output(&contract_template)["version"],
        1,
        "{contract_template}"
    );

    // Re-running the catalogue seed never overwrites an existing template version.
    conveyor_store::seed::seed_catalogue(&pg.owner, Some("dev-a"))
        .await
        .expect("the catalogue seed is idempotent for templates");
    let (status, again) = call(
        &running,
        "pricing.template_get",
        TOKEN,
        json!({"template_key": "proposal.default", "template_kind": "proposal"}),
    )
    .await;
    assert_eq!(status, 200, "{again}");
    assert_eq!(output(&again)["version"], 1, "{again}");

    // Refusals leave the step free of a document: missing key, wrong kind, missing key,
    // missing version, malformed version and both body+template.
    let (status, refused) = call(
        &running,
        "opportunity.step_document",
        TOKEN,
        json!({
            "opportunity_id": opportunity_id,
            "stage": "proposal",
            "title": "Proposal",
            "template_version": "current"
        }),
    )
    .await;
    assert_eq!(status, 422, "{refused}");
    let (status, refused) = call(
        &running,
        "opportunity.step_document",
        TOKEN,
        json!({
            "opportunity_id": opportunity_id,
            "stage": "proposal",
            "title": "Proposal",
            "template_key": "contract.default",
            "template_version": "current"
        }),
    )
    .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(
        output(&refused)["type"],
        "template_kind_mismatch",
        "{refused}"
    );
    let (status, refused) = call(
        &running,
        "opportunity.step_document",
        TOKEN,
        json!({
            "opportunity_id": opportunity_id,
            "stage": "proposal",
            "title": "Proposal",
            "template_key": "proposal.missing",
            "template_version": "current"
        }),
    )
    .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(output(&refused)["type"], "template_not_found", "{refused}");
    let (status, refused) = call(
        &running,
        "opportunity.step_document",
        TOKEN,
        json!({
            "opportunity_id": opportunity_id,
            "stage": "proposal",
            "title": "Proposal",
            "template_key": "proposal.default",
            "template_version": 99
        }),
    )
    .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(
        output(&refused)["type"],
        "template_version_not_found",
        "{refused}"
    );
    let (status, refused) = call(
        &running,
        "opportunity.step_document",
        TOKEN,
        json!({
            "opportunity_id": opportunity_id,
            "stage": "proposal",
            "title": "Proposal",
            "template_key": "proposal.default",
            "template_version": "not-a-version"
        }),
    )
    .await;
    assert_eq!(status, 422, "{refused}");
    let (status, refused) = call(
        &running,
        "opportunity.step_document",
        TOKEN,
        json!({
            "opportunity_id": opportunity_id,
            "stage": "proposal",
            "title": "Proposal",
            "body": "# Body",
            "template_key": "proposal.default",
            "template_version": "current"
        }),
    )
    .await;
    assert_eq!(status, 422, "{refused}");

    // The proposal document body is composed from proposal.default with the lead card name.
    let card_uuid = Uuid::parse_str(&card_id).expect("lead card uuid");
    let card_name: String =
        sqlx::query_scalar("SELECT name FROM card WHERE tenant_id = $1 AND id = $2")
            .bind(seeded.tenant_id)
            .bind(card_uuid)
            .fetch_one(&pg.super_pool)
            .await
            .expect("lead card name");
    let expected_proposal = format!("# Proposal\n\nPrepared for {card_name}.\n");
    let (status, proposal) = call(
        &running,
        "opportunity.step_document",
        TOKEN,
        json!({
            "opportunity_id": opportunity_id,
            "stage": "proposal",
            "title": "Proposal — template",
            "template_key": "proposal.default",
            "template_version": "current"
        }),
    )
    .await;
    assert_eq!(status, 201, "{proposal}");
    let proposal_document_id =
        Uuid::parse_str(&text(output(&proposal), "document_id")).expect("proposal document uuid");
    let (body, meta): (String, Value) =
        sqlx::query_as("SELECT body, meta FROM document WHERE tenant_id = $1 AND id = $2")
            .bind(seeded.tenant_id)
            .bind(proposal_document_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("read composed proposal document");
    assert_eq!(body, expected_proposal);
    assert_eq!(
        meta["template"]["template_key"], "proposal.default",
        "{meta}"
    );
    assert_eq!(meta["template"]["template_version"], 1, "{meta}");
    assert_eq!(
        output(&proposal)["content_hash"].as_str().map(str::len),
        Some(64),
        "{proposal}"
    );

    // Approve the proposal and compose the contract from contract.default at the next stage.
    let (status, approved) = approve(&running, &text(output(&proposal), "approval_id")).await;
    assert_eq!(status, 200, "{approved}");
    let (status, advanced) = advance(&running, TOKEN, &opportunity_id, None).await;
    assert_eq!(status, 201, "{advanced}");
    assert_eq!(output(&advanced)["stage"], "contract", "{advanced}");
    let (status, contract) = call(
        &running,
        "opportunity.step_document",
        TOKEN,
        json!({
            "opportunity_id": opportunity_id,
            "stage": "contract",
            "title": "Contract — template",
            "template_key": "contract.default",
            "template_version": 1
        }),
    )
    .await;
    assert_eq!(status, 201, "{contract}");
    let contract_document_id =
        Uuid::parse_str(&text(output(&contract), "document_id")).expect("contract document uuid");
    let contract_body: String =
        sqlx::query_scalar("SELECT body FROM document WHERE tenant_id = $1 AND id = $2")
            .bind(seeded.tenant_id)
            .bind(contract_document_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("read composed contract document");
    assert_eq!(
        contract_body,
        format!("# Contract\n\nTerms for {card_name}.\n")
    );

    // The M3 procedure exposes the bound default template references.
    let (status, pipeline) = call(
        &running,
        "pipeline.create",
        TOKEN,
        json!({"name": "Template pipeline", "board_id": board_id}),
    )
    .await;
    assert_eq!(status, 201, "{pipeline}");
    let procedure = output(&pipeline)["procedure"]
        .as_array()
        .expect("procedure steps");
    assert_eq!(
        procedure[2]["template_key"], "proposal.default",
        "{pipeline}"
    );
    assert_eq!(procedure[2]["template_version"], "current", "{pipeline}");
    assert_eq!(
        procedure[3]["template_key"], "contract.default",
        "{pipeline}"
    );
}

/// @verify=WVE.2.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn wve_2_3_paid_step_is_licence_gated_and_metered() {
    let (pg, running, seeded) = fixture().await;
    let (board_id, intake_id, _active_id) = crm_board(&running, TOKEN).await;
    let card_id = create_lead(&running, &seeded, &board_id, &intake_id, true).await;
    qualify_and_handover(&running, &seeded, &card_id).await;
    let opportunity = create_opportunity(&running, &card_id, None, None, None).await;
    let opportunity_id = text(&opportunity, "id");
    let (status, advanced) = advance(&running, TOKEN, &opportunity_id, None).await;
    assert_eq!(status, 201, "{advanced}");
    assert_eq!(output(&advanced)["stage"], "demo", "{advanced}");

    let (status, paid) = call(
        &running,
        "opportunity.paid_step",
        TOKEN,
        json!({
            "opportunity_id": opportunity_id,
            "stage": "demo",
            "evidence": {"asset": "demo-video"}
        }),
    )
    .await;
    assert_eq!(status, 201, "{paid}");
    assert_eq!(output(&paid)["licence_status"], "active", "{paid}");
    assert_eq!(output(&paid)["metered"].as_bool(), Some(true), "{paid}");
    assert_eq!(output(&paid)["usage_kind"], "sales_paid_step", "{paid}");
    assert_eq!(output(&paid)["quantity"].as_i64(), Some(1), "{paid}");
    let step_id = text(output(&paid), "step_id");
    let step_uuid = Uuid::parse_str(&step_id).expect("step uuid");
    let usage_rows: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM usage_event
          WHERE tenant_id = $1 AND kind = 'sales_paid_step' AND subject = $2
            AND quantity = 1",
    )
    .bind(seeded.tenant_id)
    .bind(&step_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count usage rows");
    assert_eq!(
        usage_rows, 1,
        "the usage unit is recorded against the tenant"
    );
    let step_paid: (bool, Option<String>) = sqlx::query_as(
        "SELECT paid, usage_subject FROM sales_step WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(step_uuid)
    .fetch_one(&pg.super_pool)
    .await
    .expect("read step");
    assert!(step_paid.0, "the step is marked paid");
    assert_eq!(step_paid.1.as_deref(), Some(step_id.as_str()));

    // A replay meters nothing new (the usage unit key is the guard).
    let (status, replay) = call(
        &running,
        "opportunity.paid_step",
        TOKEN,
        json!({
            "opportunity_id": opportunity_id,
            "stage": "demo",
            "evidence": {"asset": "demo-video"}
        }),
    )
    .await;
    assert_eq!(status, 201, "{replay}");
    assert_eq!(
        output(&replay)["metered"].as_bool(),
        Some(false),
        "{replay}"
    );
    let usage_rows: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM usage_event
          WHERE tenant_id = $1 AND kind = 'sales_paid_step'",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count usage rows after replay");
    assert_eq!(usage_rows, 1, "a replay cannot double-count the paid step");

    // An inactive/expired licence refuses before any write or usage row.
    let second_card = create_lead(&running, &seeded, &board_id, &intake_id, true).await;
    qualify_and_handover(&running, &seeded, &second_card).await;
    let second = create_opportunity(&running, &second_card, None, None, None).await;
    let second_id = text(&second, "id");
    let (status, advanced) = advance(&running, TOKEN, &second_id, None).await;
    assert_eq!(status, 201, "{advanced}");
    sqlx::query(
        "UPDATE app_licence SET status = 'expired', checked_at = now()
          WHERE tenant_id = $1 AND app_key = 'conveyor'",
    )
    .bind(seeded.tenant_id)
    .execute(&pg.super_pool)
    .await
    .expect("expire the tenant licence");
    // Through HTTP the licence extractor refuses the request before the handler runs.
    let (status, refused) = call(
        &running,
        "opportunity.paid_step",
        TOKEN,
        json!({
            "opportunity_id": second_id,
            "stage": "demo",
            "evidence": {"asset": "demo-video"}
        }),
    )
    .await;
    assert_eq!(status, 403, "{refused}");
    assert_eq!(
        output(&refused)["type"],
        "licence_required",
        "the HTTP boundary refuses an expired licence before the handler: {refused}"
    );
    // The internal invoke path reaches the handler, whose own gate refuses the same way.
    let refused_handler = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        InvokeRequest {
            credential_alias: None,
            action: "opportunity.paid_step".to_owned(),
            input: json!({
                "opportunity_id": second_id,
                "stage": "demo",
                "evidence": {"asset": "demo-video"}
            }),
            precondition: None,
            idempotency_key: None,
            approval_id: None,
            actor_id: seeded.user_id,
            actor_kind: "user".to_owned(),
            role: Role::Admin,
            policy: Default::default(),
            authority: Authority::Role,
            request_id: Some("rid-paid-step-licence".to_owned()),
            trace_id: None,
            depth: 0,
            app_key: "conveyor".to_owned(),
            usage: None::<UsageContext>,
        },
    )
    .await
    .expect_err("the handler's own licence gate refuses an expired licence");
    assert_eq!(refused_handler.status, 403, "{refused_handler:?}");
    assert_eq!(
        refused_handler.code, "sales_licence_refused",
        "the handler's licence gate names the refusal: {refused_handler:?}"
    );
    let usage_rows: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM usage_event WHERE tenant_id = $1 AND kind = 'sales_paid_step'",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count usage rows after licence refusal");
    assert_eq!(usage_rows, 1, "a licence refusal writes no usage row");
    let unpaid: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM sales_step
          WHERE tenant_id = $1 AND opportunity_id = $2 AND stage = 'demo' AND NOT paid",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(&second_id).expect("opportunity uuid"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("count unpaid steps");
    assert_eq!(unpaid, 1, "the refused step stays unpaid");
}

/// @verify=WVE.2.4
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn wve_2_4_sales_work_rides_existing_destinations() {
    let (_pg, running, seeded) = fixture().await;
    let (board_id, intake_id, _active_id) = crm_board(&running, TOKEN).await;
    let card_id = create_lead(&running, &seeded, &board_id, &intake_id, true).await;
    qualify_and_handover(&running, &seeded, &card_id).await;
    let (company_id, company_card_id) =
        create_company(&running, &seeded, &board_id, &intake_id).await;
    let (_contact_id, contact_card_id) =
        create_contact(&running, &seeded, &board_id, &intake_id).await;
    let (status, link) = link_contact_company(&running, &contact_card_id, &company_card_id).await;
    assert_eq!(status, 201, "{link}");
    let (status, lead_company) = link_lead_company(&running, &card_id, &company_id).await;
    assert_eq!(status, 201, "{lead_company}");
    let opportunity =
        create_opportunity(&running, &card_id, None, Some(company_id.as_str()), None).await;
    assert_eq!(opportunity["stage"], "qualified", "{opportunity}");

    // The records are served by the existing board/card destinations (no new route or room).
    let (status, board) = call(&running, "boards.get", TOKEN, json!({"id": board_id})).await;
    assert_eq!(status, 200, "{board}");
    let lists = output(&board)["lists"]
        .as_array()
        .expect("lists")
        .iter()
        .map(|row| text(&row["list"], "id"))
        .collect::<Vec<_>>();
    assert!(
        lists.contains(&intake_id),
        "the existing board carries the sales lanes: {board}"
    );
    let (status, cards) = call(&running, "cards.list", TOKEN, json!({"board_id": board_id})).await;
    assert_eq!(status, 200, "{cards}");
    let items = output(&cards)["items"].as_array().expect("items");
    for needed in [&card_id, &company_card_id, &contact_card_id] {
        assert!(
            items.iter().any(|card| card["id"] == needed.as_str()),
            "the existing card list renders {needed}: {cards}"
        );
    }
    let source = std::fs::read_to_string(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/src/sales_pipeline.rs"
    ))
    .expect("read sales_pipeline action source");
    assert!(
        !source.contains("Router::new") && !source.contains(".route("),
        "the sales pipeline adds no HTTP route of its own"
    );
}

/// @verify=WVE.2.5
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn wve_2_5_typed_contact_company_card_link() {
    let (pg, running, seeded) = fixture().await;
    let (board_id, intake_id, _active_id) = crm_board(&running, TOKEN).await;
    let lead_card_id = create_lead(&running, &seeded, &board_id, &intake_id, true).await;
    let (_company_id, company_card_id) =
        create_company(&running, &seeded, &board_id, &intake_id).await;
    let (_contact_id, contact_card_id) =
        create_contact(&running, &seeded, &board_id, &intake_id).await;

    let (status, link) = link_contact_company(&running, &contact_card_id, &company_card_id).await;
    assert_eq!(status, 201, "{link}");
    assert_eq!(output(&link)["relation"], "works_at", "{link}");
    assert_eq!(output(&link)["is_primary"].as_bool(), Some(true), "{link}");
    assert_eq!(output(&link)["role_title"], "CTO", "{link}");

    let rows: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM contact_company_link
          WHERE tenant_id = $1 AND contact_card_id = $2 AND company_card_id = $3",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(&contact_card_id).expect("contact card uuid"))
    .bind(Uuid::parse_str(&company_card_id).expect("company card uuid"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("count typed link");
    assert_eq!(rows, 1, "the typed contact<->company card link is stored");

    // Duplicate link refused 409.
    let (status, duplicate) =
        link_contact_company(&running, &contact_card_id, &company_card_id).await;
    assert_eq!(status, 409, "{duplicate}");
    // A crm_lead card cannot stand in for the company card (422, no new row).
    let (status, wrong_type) = call(
        &running,
        "contact.link_company",
        TOKEN,
        json!({
            "contact_card_id": contact_card_id,
            "company_card_id": lead_card_id
        }),
    )
    .await;
    assert_eq!(status, 422, "{wrong_type}");
    assert_eq!(
        output(&wrong_type)["errors"][0]["code"],
        "card_type_mismatch",
        "{wrong_type}"
    );
    // A card cannot be linked to itself.
    let (status, self_link) = call(
        &running,
        "contact.link_company",
        TOKEN,
        json!({
            "contact_card_id": contact_card_id,
            "company_card_id": contact_card_id
        }),
    )
    .await;
    assert_eq!(status, 422, "{self_link}");
    let rows: i64 =
        sqlx::query_scalar("SELECT count(*) FROM contact_company_link WHERE tenant_id = $1")
            .bind(seeded.tenant_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("count all links");
    assert_eq!(rows, 1, "refused links write no row");

    // The typed links read back through contact.links.
    let (status, links) = call(
        &running,
        "contact.links",
        TOKEN,
        json!({"contact_card_id": contact_card_id}),
    )
    .await;
    assert_eq!(status, 200, "{links}");
    let items = output(&links)["items"].as_array().expect("items");
    assert_eq!(items.len(), 1, "{links}");
    assert_eq!(items[0]["company_card_id"], company_card_id.as_str());
    let (status, by_company) = call(
        &running,
        "contact.links",
        TOKEN,
        json!({"company_card_id": company_card_id}),
    )
    .await;
    assert_eq!(status, 200, "{by_company}");
    assert_eq!(
        output(&by_company)["items"].as_array().map(Vec::len),
        Some(1),
        "{by_company}"
    );
}

/// @verify=WVE.2.6
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn wve_2_6_m3_procedure_set_and_stage_order() {
    let (_pg, running, seeded) = fixture().await;
    let (board_id, intake_id, _active_id) = crm_board(&running, TOKEN).await;
    let (status, pipeline) = call(
        &running,
        "pipeline.create",
        TOKEN,
        json!({"name": "M3 Pipeline", "board_id": board_id}),
    )
    .await;
    assert_eq!(status, 201, "{pipeline}");
    let pipeline_id = text(output(&pipeline), "id");
    let procedure = output(&pipeline)["procedure"]
        .as_array()
        .expect("procedure steps");
    let stages: Vec<&str> = procedure
        .iter()
        .map(|step| step["stage"].as_str().expect("stage"))
        .collect();
    assert_eq!(
        stages,
        vec!["demo", "pricing", "proposal", "contract", "onboarding"],
        "{pipeline}"
    );
    let proposal = &procedure[2];
    assert_eq!(
        proposal["requires_document"].as_bool(),
        Some(true),
        "{pipeline}"
    );
    assert_eq!(
        proposal["requires_approval"].as_bool(),
        Some(true),
        "{pipeline}"
    );
    let contract = &procedure[3];
    assert_eq!(
        contract["requires_document"].as_bool(),
        Some(true),
        "{pipeline}"
    );
    assert_eq!(
        contract["requires_approval"].as_bool(),
        Some(true),
        "{pipeline}"
    );
    let demo = &procedure[0];
    assert_eq!(demo["paid"].as_bool(), Some(true), "{pipeline}");

    let (status, fetched) = call(
        &running,
        "pipeline.get",
        TOKEN,
        json!({"pipeline_id": pipeline_id}),
    )
    .await;
    assert_eq!(status, 200, "{fetched}");
    assert_eq!(
        output(&fetched)["procedure"].as_array().map(Vec::len),
        Some(5),
        "{fetched}"
    );

    // A stage cannot be skipped.
    let card_id = create_lead(&running, &seeded, &board_id, &intake_id, true).await;
    qualify_and_handover(&running, &seeded, &card_id).await;
    let opportunity =
        create_opportunity(&running, &card_id, Some(pipeline_id.as_str()), None, None).await;
    let opportunity_id = text(&opportunity, "id");
    let (status, refused) = advance(&running, TOKEN, &opportunity_id, Some("contract")).await;
    assert_eq!(status, 422, "{refused}");
    let (status, refused) = call(
        &running,
        "opportunity.step_document",
        TOKEN,
        json!({
            "opportunity_id": opportunity_id,
            "stage": "demo",
            "title": "Not a document step",
            "body": "no"
        }),
    )
    .await;
    assert_eq!(status, 422, "{refused}");
    let (status, unknown) = call(
        &running,
        "pipeline.create",
        TOKEN,
        json!({"name": "Bad board", "board_id": Uuid::now_v7()}),
    )
    .await;
    assert_eq!(status, 404, "{unknown}");
}

/// @verify=WVE.2.7
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn wve_2_7_opportunity_handover_and_deal_close() {
    let (pg, running, seeded) = fixture().await;
    let (board_id, intake_id, _active_id) = crm_board(&running, TOKEN).await;

    // A qualified lead without an accepted handover cannot become an opportunity.
    let unhanded = create_lead(&running, &seeded, &board_id, &intake_id, true).await;
    let (status, refused) = call(
        &running,
        "opportunity.create",
        TOKEN,
        json!({"card_id": unhanded}),
    )
    .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(
        output(&refused)["type"],
        "sales_lead_not_handed_over",
        "{refused}"
    );
    let count: i64 = sqlx::query_scalar("SELECT count(*) FROM opportunity WHERE tenant_id = $1")
        .bind(seeded.tenant_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("count opportunities");
    assert_eq!(count, 0, "a refused opportunity writes no row");

    let card_id = create_lead(&running, &seeded, &board_id, &intake_id, true).await;
    qualify_and_handover(&running, &seeded, &card_id).await;
    let (company_id, company_card_id) =
        create_company(&running, &seeded, &board_id, &intake_id).await;
    let (contact_id, _contact_card_id) =
        create_contact(&running, &seeded, &board_id, &intake_id).await;

    // Linking both without the typed contact<->company relation is refused.
    let (status, missing_link) = call(
        &running,
        "opportunity.create",
        TOKEN,
        json!({
            "card_id": card_id,
            "company_id": company_id,
            "contact_id": contact_id
        }),
    )
    .await;
    assert_eq!(status, 409, "{missing_link}");
    assert_eq!(
        output(&missing_link)["type"],
        "contact_company_link_missing",
        "{missing_link}"
    );
    let _ = company_card_id;

    // The lead card must carry the typed lead <-> company link before the opportunity exists.
    let (status, missing_lead_link) = call(
        &running,
        "opportunity.create",
        TOKEN,
        json!({"card_id": card_id, "company_id": company_id}),
    )
    .await;
    assert_eq!(status, 409, "{missing_lead_link}");
    assert_eq!(
        output(&missing_lead_link)["type"],
        "lead_link_missing",
        "{missing_lead_link}"
    );

    // With the typed links the opportunity exists and walks to the contract step.
    let (status, lead_company) = link_lead_company(&running, &card_id, &company_id).await;
    assert_eq!(status, 201, "{lead_company}");
    let (status, lead_contact) = link_lead_contact(&running, &card_id, &contact_id).await;
    assert_eq!(status, 201, "{lead_contact}");
    let opportunity =
        create_opportunity(&running, &card_id, None, Some(company_id.as_str()), None).await;
    let opportunity_id = text(&opportunity, "id");
    let opportunity_uuid = Uuid::parse_str(&opportunity_id).expect("opportunity uuid");
    for expected in ["demo", "pricing", "proposal"] {
        let (status, advanced) = advance(&running, TOKEN, &opportunity_id, None).await;
        assert_eq!(status, 201, "{advanced}");
        assert_eq!(output(&advanced)["stage"], expected, "{advanced}");
    }
    // A deal cannot open before the contract step.
    let (status, refused) = call(
        &running,
        "deal.open",
        TOKEN,
        json!({"opportunity_id": opportunity_id}),
    )
    .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(
        output(&refused)["type"],
        "sales_deal_not_ready",
        "{refused}"
    );
    let (status, proposal) = call(
        &running,
        "opportunity.step_document",
        TOKEN,
        json!({
            "opportunity_id": opportunity_id,
            "stage": "proposal",
            "title": "Proposal — Acme",
            "body": "# Proposal\n\nScope."
        }),
    )
    .await;
    assert_eq!(status, 201, "{proposal}");
    let (status, approved) = approve(&running, &text(output(&proposal), "approval_id")).await;
    assert_eq!(status, 200, "{approved}");
    let (status, advanced) = advance(&running, TOKEN, &opportunity_id, None).await;
    assert_eq!(status, 201, "{advanced}");
    assert_eq!(output(&advanced)["stage"], "contract", "{advanced}");

    // At contract before the contract document gate exists, a deal cannot open.
    let (status, refused) = call(
        &running,
        "deal.open",
        TOKEN,
        json!({"opportunity_id": opportunity_id}),
    )
    .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(
        output(&refused)["type"],
        "sales_step_document_missing",
        "{refused}"
    );

    let (status, contract) = call(
        &running,
        "opportunity.step_document",
        TOKEN,
        json!({
            "opportunity_id": opportunity_id,
            "stage": "contract",
            "title": "Contract — Acme",
            "body": "# Contract\n\nTerms."
        }),
    )
    .await;
    assert_eq!(status, 201, "{contract}");
    let contract_approval_id = text(output(&contract), "approval_id");
    let contract_document_id = text(output(&contract), "document_id");

    // A deal opens at the contract step once its document gate exists and carries the document.
    let (status, deal) = call(
        &running,
        "deal.open",
        TOKEN,
        json!({"opportunity_id": opportunity_id, "note": "signed scope"}),
    )
    .await;
    assert_eq!(status, 201, "{deal}");
    assert_eq!(output(&deal)["status"], "open", "{deal}");
    assert_eq!(
        output(&deal)["amount_cents"].as_i64(),
        Some(250000),
        "{deal}"
    );
    assert_eq!(
        output(&deal)["contract_document_id"],
        contract_document_id.as_str(),
        "the open deal snapshots the contract document: {deal}"
    );
    let deal_id = text(output(&deal), "id");

    // The contract gate is not approved yet, so the deal cannot be won.
    let (status, refused) = call(
        &running,
        "deal.close",
        TOKEN,
        json!({"deal_id": deal_id, "outcome": "won", "note": "pending approval"}),
    )
    .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(
        output(&refused)["type"],
        "sales_step_not_approved",
        "{refused}"
    );
    let (status, approved) = approve(&running, &contract_approval_id).await;
    assert_eq!(status, 200, "{approved}");
    let (status, closed) = call(
        &running,
        "deal.close",
        TOKEN,
        json!({"deal_id": deal_id, "outcome": "won", "note": "contract approved"}),
    )
    .await;
    assert_eq!(status, 200, "{closed}");
    assert_eq!(output(&closed)["status"], "won", "{closed}");
    assert!(output(&closed)["closed_at"].is_string(), "{closed}");
    let (status, fetched) = call(
        &running,
        "opportunity.get",
        TOKEN,
        json!({"opportunity_id": opportunity_id}),
    )
    .await;
    assert_eq!(status, 200, "{fetched}");
    assert_eq!(output(&fetched)["stage"], "won", "{fetched}");
    let contract_step_status: String = sqlx::query_scalar(
        "SELECT status FROM sales_step
          WHERE tenant_id = $1 AND opportunity_id = $2 AND stage = 'contract'",
    )
    .bind(seeded.tenant_id)
    .bind(opportunity_uuid)
    .fetch_one(&pg.super_pool)
    .await
    .expect("read contract step status after win");
    assert_eq!(
        contract_step_status, "completed",
        "the won close completes the approved contract step"
    );
    let (status, deal_get) = call(&running, "deal.get", TOKEN, json!({"deal_id": deal_id})).await;
    assert_eq!(status, 200, "{deal_get}");
    assert_eq!(output(&deal_get)["status"], "won", "{deal_get}");

    // An already-won opportunity cannot open a deal.
    let (status, refused) = call(
        &running,
        "deal.open",
        TOKEN,
        json!({"opportunity_id": opportunity_id}),
    )
    .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(
        output(&refused)["type"],
        "sales_deal_not_ready",
        "{refused}"
    );
}

/// @verify=WVE.2.7 — the bound job carrying the card cannot close its own deal.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn wve_2_7_bound_job_cannot_close_its_own_deal() {
    let (pg, running, seeded) = fixture().await;
    let (board_id, intake_id, _active_id) = crm_board(&running, TOKEN).await;
    let card_id = create_lead(&running, &seeded, &board_id, &intake_id, true).await;
    qualify_and_handover(&running, &seeded, &card_id).await;
    let opportunity = create_opportunity(&running, &card_id, None, None, None).await;
    let opportunity_id = text(&opportunity, "id");
    for expected in ["demo", "pricing", "proposal"] {
        let (status, advanced) = advance(&running, TOKEN, &opportunity_id, None).await;
        assert_eq!(status, 201, "{advanced}");
        assert_eq!(output(&advanced)["stage"], expected, "{advanced}");
    }
    let (status, proposal) = call(
        &running,
        "opportunity.step_document",
        TOKEN,
        json!({
            "opportunity_id": opportunity_id,
            "stage": "proposal",
            "title": "Proposal — Acme",
            "body": "# Proposal\n\nScope."
        }),
    )
    .await;
    assert_eq!(status, 201, "{proposal}");
    let (status, approved) = approve(&running, &text(output(&proposal), "approval_id")).await;
    assert_eq!(status, 200, "{approved}");
    let (status, advanced) = advance(&running, TOKEN, &opportunity_id, None).await;
    assert_eq!(status, 201, "{advanced}");
    assert_eq!(output(&advanced)["stage"], "contract", "{advanced}");
    let (status, contract) = call(
        &running,
        "opportunity.step_document",
        TOKEN,
        json!({
            "opportunity_id": opportunity_id,
            "stage": "contract",
            "title": "Contract — Acme",
            "body": "# Contract\n\nTerms."
        }),
    )
    .await;
    assert_eq!(status, 201, "{contract}");
    let (status, approved) = approve(&running, &text(output(&contract), "approval_id")).await;
    assert_eq!(status, 200, "{approved}");
    let (status, deal) = call(
        &running,
        "deal.open",
        TOKEN,
        json!({"opportunity_id": opportunity_id, "note": "signed scope"}),
    )
    .await;
    assert_eq!(status, 201, "{deal}");
    let deal_id = text(output(&deal), "id");

    let binding = active_job_binding(&pg, seeded.tenant_id).await;
    bind_card_to_job(&pg, &card_id, binding).await;

    let refused = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        job_request(
            "deal.close",
            json!({
                "deal_id": deal_id,
                "outcome": "won",
                "job_binding_id": binding.to_string()
            }),
            seeded.user_id,
        ),
    )
    .await
    .expect_err("the bound job cannot close its own deal");
    assert_eq!(refused.status, 409, "{refused:?}");
    assert_eq!(refused.code, "sales_self_approval", "{refused:?}");

    let refused = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        job_request(
            "deal.close",
            json!({"deal_id": deal_id, "outcome": "won"}),
            seeded.user_id,
        ),
    )
    .await
    .expect_err("an unnamed non-user caller cannot close the deal either");
    assert_eq!(refused.status, 409, "{refused:?}");
    assert_eq!(refused.code, "sales_self_approval", "{refused:?}");

    let (status, deal_get) = call(&running, "deal.get", TOKEN, json!({"deal_id": deal_id})).await;
    assert_eq!(status, 200, "{deal_get}");
    assert_eq!(
        output(&deal_get)["status"],
        "open",
        "a refused self-close leaves the deal open: {deal_get}"
    );
    let (status, fetched) = call(
        &running,
        "opportunity.get",
        TOKEN,
        json!({"opportunity_id": opportunity_id}),
    )
    .await;
    assert_eq!(status, 200, "{fetched}");
    assert_eq!(output(&fetched)["stage"], "contract", "{fetched}");
}

/// @verify=WVE.2.2 — a foreign `job_binding_id` cannot bypass the bound-job guard: the card's
/// own bound agent is refused whether it names the card's binding, a foreign UUID or nothing,
/// and an unprovable non-user caller fails closed; no document/approval/step write lands.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn foreign_job_binding_id_cannot_bypass_step_document_guard() {
    let (pg, running, seeded) = fixture().await;
    let (board_id, intake_id, _active_id) = crm_board(&running, TOKEN).await;
    let card_id = create_lead(&running, &seeded, &board_id, &intake_id, true).await;
    qualify_and_handover(&running, &seeded, &card_id).await;
    let opportunity = create_opportunity(&running, &card_id, None, None, None).await;
    let opportunity_id = text(&opportunity, "id");
    for expected in ["demo", "pricing", "proposal"] {
        let (status, advanced) = advance(&running, TOKEN, &opportunity_id, None).await;
        assert_eq!(status, 201, "{advanced}");
        assert_eq!(output(&advanced)["stage"], expected, "{advanced}");
    }
    let (bound_agent, bound_actor) = trusted_agent(&pg, &seeded, "sales-bound").await;
    let binding = agent_job_binding(&pg, seeded.tenant_id, bound_agent).await;
    bind_card_to_job(&pg, &card_id, binding).await;
    let foreign = Uuid::now_v7();

    // The bound job's own trusted principal declaring a foreign binding is still refused.
    let refused = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        job_request(
            "opportunity.step_document",
            json!({
                "opportunity_id": opportunity_id,
                "stage": "proposal",
                "title": "Proposal — Acme",
                "body": "# Proposal\n\nScope.",
                "job_binding_id": foreign.to_string()
            }),
            bound_actor,
        ),
    )
    .await
    .expect_err("a foreign binding id cannot bypass the bound-job guard");
    assert_eq!(refused.status, 409, "{refused:?}");
    assert_eq!(refused.code, "sales_self_approval", "{refused:?}");

    // A non-user caller with no trusted capability-agent principal fails closed.
    let refused = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        job_request(
            "opportunity.step_document",
            json!({
                "opportunity_id": opportunity_id,
                "stage": "proposal",
                "title": "Proposal — Acme",
                "body": "# Proposal\n\nScope.",
                "job_binding_id": foreign.to_string()
            }),
            seeded.user_id,
        ),
    )
    .await
    .expect_err("an unprovable non-user caller cannot bypass the bound-job guard");
    assert_eq!(refused.status, 409, "{refused:?}");
    assert_eq!(refused.code, "sales_self_approval", "{refused:?}");

    let step_rows: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM sales_step
          WHERE tenant_id = $1 AND opportunity_id = $2 AND stage = 'proposal'
            AND (document_id IS NOT NULL OR approval_id IS NOT NULL)",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(&opportunity_id).expect("opportunity uuid"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("count gated proposal steps");
    assert_eq!(
        step_rows, 0,
        "a refused step_document writes no document gate"
    );
    let document_rows: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM document WHERE tenant_id = $1 AND meta->>'stage' = 'proposal'",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count proposal documents");
    assert_eq!(
        document_rows, 0,
        "a refused step_document writes no document"
    );
    let approval_rows: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM approval WHERE tenant_id = $1 AND gate = 'sales.proposal'",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count proposal approvals");
    assert_eq!(
        approval_rows, 0,
        "a refused step_document writes no approval row"
    );
}

/// @verify=WVE.2.7 — a foreign `job_binding_id` cannot bypass the deal-close guard.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn foreign_job_binding_id_cannot_bypass_deal_close_guard() {
    let (pg, running, seeded) = fixture().await;
    let (board_id, intake_id, _active_id) = crm_board(&running, TOKEN).await;
    let card_id = create_lead(&running, &seeded, &board_id, &intake_id, true).await;
    qualify_and_handover(&running, &seeded, &card_id).await;
    let opportunity = create_opportunity(&running, &card_id, None, None, None).await;
    let opportunity_id = text(&opportunity, "id");
    for expected in ["demo", "pricing", "proposal"] {
        let (status, advanced) = advance(&running, TOKEN, &opportunity_id, None).await;
        assert_eq!(status, 201, "{advanced}");
        assert_eq!(output(&advanced)["stage"], expected, "{advanced}");
    }
    let (status, proposal) = call(
        &running,
        "opportunity.step_document",
        TOKEN,
        json!({
            "opportunity_id": opportunity_id,
            "stage": "proposal",
            "title": "Proposal — Acme",
            "body": "# Proposal\n\nScope."
        }),
    )
    .await;
    assert_eq!(status, 201, "{proposal}");
    let (status, approved) = approve(&running, &text(output(&proposal), "approval_id")).await;
    assert_eq!(status, 200, "{approved}");
    let (status, advanced) = advance(&running, TOKEN, &opportunity_id, None).await;
    assert_eq!(status, 201, "{advanced}");
    assert_eq!(output(&advanced)["stage"], "contract", "{advanced}");
    let (status, contract) = call(
        &running,
        "opportunity.step_document",
        TOKEN,
        json!({
            "opportunity_id": opportunity_id,
            "stage": "contract",
            "title": "Contract — Acme",
            "body": "# Contract\n\nTerms."
        }),
    )
    .await;
    assert_eq!(status, 201, "{contract}");
    let (status, approved) = approve(&running, &text(output(&contract), "approval_id")).await;
    assert_eq!(status, 200, "{approved}");
    let (status, deal) = call(
        &running,
        "deal.open",
        TOKEN,
        json!({"opportunity_id": opportunity_id, "note": "signed scope"}),
    )
    .await;
    assert_eq!(status, 201, "{deal}");
    let deal_id = text(output(&deal), "id");

    let (bound_agent, bound_actor) = trusted_agent(&pg, &seeded, "sales-bound").await;
    let binding = agent_job_binding(&pg, seeded.tenant_id, bound_agent).await;
    bind_card_to_job(&pg, &card_id, binding).await;
    let foreign = Uuid::now_v7();

    let refused = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        job_request(
            "deal.close",
            json!({
                "deal_id": deal_id,
                "outcome": "won",
                "job_binding_id": foreign.to_string()
            }),
            bound_actor,
        ),
    )
    .await
    .expect_err("a foreign binding id cannot bypass the deal-close guard");
    assert_eq!(refused.status, 409, "{refused:?}");
    assert_eq!(refused.code, "sales_self_approval", "{refused:?}");

    let refused = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        job_request(
            "deal.close",
            json!({
                "deal_id": deal_id,
                "outcome": "won",
                "job_binding_id": foreign.to_string()
            }),
            seeded.user_id,
        ),
    )
    .await
    .expect_err("an unprovable non-user caller cannot close the deal");
    assert_eq!(refused.status, 409, "{refused:?}");
    assert_eq!(refused.code, "sales_self_approval", "{refused:?}");

    let (status, deal_get) = call(&running, "deal.get", TOKEN, json!({"deal_id": deal_id})).await;
    assert_eq!(status, 200, "{deal_get}");
    assert_eq!(
        output(&deal_get)["status"],
        "open",
        "a refused self-close leaves the deal open: {deal_get}"
    );
    let (status, fetched) = call(
        &running,
        "opportunity.get",
        TOKEN,
        json!({"opportunity_id": opportunity_id}),
    )
    .await;
    assert_eq!(status, 200, "{fetched}");
    assert_eq!(output(&fetched)["stage"], "contract", "{fetched}");
    let step_status: String = sqlx::query_scalar(
        "SELECT status FROM sales_step
          WHERE tenant_id = $1 AND opportunity_id = $2 AND stage = 'contract'",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(&opportunity_id).expect("opportunity uuid"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("read contract step status");
    assert_eq!(
        step_status, "pending_approval",
        "a refused self-close leaves the approved contract step uncompleted"
    );
}

/// @verify=WVE.2.2/WVE.2.7 — a genuinely different trusted job may open the gates and close the
/// deal, even when it declares its own binding.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_distinct_trusted_job_may_open_gates_and_close_the_deal() {
    let (pg, running, seeded) = fixture().await;
    let (board_id, intake_id, _active_id) = crm_board(&running, TOKEN).await;
    let card_id = create_lead(&running, &seeded, &board_id, &intake_id, true).await;
    qualify_and_handover(&running, &seeded, &card_id).await;
    let opportunity = create_opportunity(&running, &card_id, None, None, None).await;
    let opportunity_id = text(&opportunity, "id");
    for expected in ["demo", "pricing", "proposal"] {
        let (status, advanced) = advance(&running, TOKEN, &opportunity_id, None).await;
        assert_eq!(status, 201, "{advanced}");
        assert_eq!(output(&advanced)["stage"], expected, "{advanced}");
    }
    let (bound_agent, _bound_actor) = trusted_agent(&pg, &seeded, "sales-bound").await;
    let binding = agent_job_binding(&pg, seeded.tenant_id, bound_agent).await;
    bind_card_to_job(&pg, &card_id, binding).await;
    let (other_agent, other_actor) = trusted_agent(&pg, &seeded, "sales-other").await;
    let other_binding = agent_job_binding(&pg, seeded.tenant_id, other_agent).await;

    let outcome = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        job_request(
            "opportunity.step_document",
            json!({
                "opportunity_id": opportunity_id,
                "stage": "proposal",
                "title": "Proposal — Acme",
                "body": "# Proposal\n\nScope.",
                "job_binding_id": other_binding.to_string()
            }),
            other_actor,
        ),
    )
    .await
    .expect("a distinct trusted job may open the proposal gate");
    assert_eq!(outcome.status, 201, "{outcome:?}");
    let output_body = outcome.body.get("output").unwrap_or(&outcome.body);
    let proposal_approval_id = text(output_body, "approval_id");
    let (status, approved) = approve(&running, &proposal_approval_id).await;
    assert_eq!(status, 200, "{approved}");
    let (status, advanced) = advance(&running, TOKEN, &opportunity_id, None).await;
    assert_eq!(status, 201, "{advanced}");
    assert_eq!(output(&advanced)["stage"], "contract", "{advanced}");

    let outcome = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        job_request(
            "opportunity.step_document",
            json!({
                "opportunity_id": opportunity_id,
                "stage": "contract",
                "title": "Contract — Acme",
                "body": "# Contract\n\nTerms.",
                "job_binding_id": other_binding.to_string()
            }),
            other_actor,
        ),
    )
    .await
    .expect("a distinct trusted job may open the contract gate");
    assert_eq!(outcome.status, 201, "{outcome:?}");
    let output_body = outcome.body.get("output").unwrap_or(&outcome.body);
    let contract_approval_id = text(output_body, "approval_id");
    let (status, approved) = approve(&running, &contract_approval_id).await;
    assert_eq!(status, 200, "{approved}");

    let (status, deal) = call(
        &running,
        "deal.open",
        TOKEN,
        json!({"opportunity_id": opportunity_id, "note": "signed scope"}),
    )
    .await;
    assert_eq!(status, 201, "{deal}");
    let deal_id = text(output(&deal), "id");
    let outcome = invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        job_request(
            "deal.close",
            json!({
                "deal_id": deal_id,
                "outcome": "won",
                "job_binding_id": other_binding.to_string()
            }),
            other_actor,
        ),
    )
    .await
    .expect("a distinct trusted job may close the deal");
    assert_eq!(outcome.status, 200, "{outcome:?}");
    let output_body = outcome.body.get("output").unwrap_or(&outcome.body);
    assert_eq!(output_body["status"], "won", "{outcome:?}");
    let (status, fetched) = call(
        &running,
        "opportunity.get",
        TOKEN,
        json!({"opportunity_id": opportunity_id}),
    )
    .await;
    assert_eq!(status, 200, "{fetched}");
    assert_eq!(output(&fetched)["stage"], "won", "{fetched}");
}

/// @verify=WVE.2.8
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn wve_2_8_tenant_isolation() {
    let (_pg, running, seeded_a, seeded_b) = two_tenants().await;
    let (board_a, intake_a, _active_a) = crm_board(&running, TOKEN).await;
    let (status, company) = call(
        &running,
        "company.create",
        TOKEN,
        json!({
            "name": "Tenant A Company",
            "owner_id": seeded_a.user_id,
            "board_id": board_a,
            "list_id": intake_a
        }),
    )
    .await;
    assert_eq!(status, 201, "{company}");
    let company_id = text(output(&company), "id");
    let (status, contact) = call(
        &running,
        "contact.create",
        TOKEN,
        json!({
            "name": "Tenant A Contact",
            "owner_id": seeded_a.user_id,
            "board_id": board_a,
            "list_id": intake_a
        }),
    )
    .await;
    assert_eq!(status, 201, "{contact}");
    let contact_id = text(output(&contact), "id");
    let _ = seeded_b;

    // Tenant B cannot read or link tenant A's records.
    let (status, refused) = call(
        &running,
        "company.get",
        "dev:bob",
        json!({"company_id": company_id}),
    )
    .await;
    assert_eq!(status, 404, "{refused}");
    let (status, refused) = call(
        &running,
        "contact.get",
        "dev:bob",
        json!({"contact_id": contact_id}),
    )
    .await;
    assert_eq!(status, 404, "{refused}");
}

/// The M3 list reads (`pipeline.list`, `company.list`, `contact.list`, `opportunity.list`,
/// `deal.list`) page the tenant's rows newest first, honour their filters, refuse unknown
/// fields and bad cursors, and never expose another tenant's rows.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn m3_list_reads_page_filter_scope_tenant_and_refuse_unknown_fields() {
    let (pg, running, seeded) = fixture().await;
    let _seed_b = support::seed(&pg, "dev-b", "bob", "Bob").await;
    let (board_id, intake_id, _active_id) = crm_board(&running, TOKEN).await;
    publish_sales_procedure(&pg, &seeded).await;

    let (status, pipeline) = call(
        &running,
        "pipeline.create",
        TOKEN,
        json!({"name": "Listed Pipeline", "board_id": board_id}),
    )
    .await;
    assert_eq!(status, 201, "{pipeline}");
    let pipeline_id = text(output(&pipeline), "id");

    let (company_id, company_card_id) =
        create_company(&running, &seeded, &board_id, &intake_id).await;
    let (contact_id, contact_card_id) =
        create_contact(&running, &seeded, &board_id, &intake_id).await;
    let (status, link) = link_contact_company(&running, &contact_card_id, &company_card_id).await;
    assert_eq!(status, 201, "{link}");

    let card_id = create_lead(&running, &seeded, &board_id, &intake_id, true).await;
    qualify_and_handover(&running, &seeded, &card_id).await;
    let (status, lead_company) = link_lead_company(&running, &card_id, &company_id).await;
    assert_eq!(status, 201, "{lead_company}");
    let (status, lead_contact) = link_lead_contact(&running, &card_id, &contact_id).await;
    assert_eq!(status, 201, "{lead_contact}");
    let opportunity = create_opportunity(
        &running,
        &card_id,
        Some(pipeline_id.as_str()),
        Some(company_id.as_str()),
        Some(contact_id.as_str()),
    )
    .await;
    let opportunity_id = text(&opportunity, "id");

    let deal_id: Uuid = sqlx::query_scalar(
        "INSERT INTO deal (tenant_id, opportunity_id, amount_cents, currency, owner_id)
         VALUES ($1, $2, 250000, 'USD', $3) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(&opportunity_id).expect("opportunity uuid"))
    .bind(seeded.user_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert deal");

    // pipeline.list pages and filters.
    let (status, body) = call(&running, "pipeline.list", TOKEN, json!({"limit": 1})).await;
    assert_eq!(status, 200, "pipeline.list: {body}");
    let page = output(&body);
    assert_eq!(page["items"].as_array().map(Vec::len), Some(1), "{page}");
    assert_eq!(page["items"][0]["id"], json!(pipeline_id), "{page}");
    let (status, filtered) = call(
        &running,
        "pipeline.list",
        TOKEN,
        json!({"status": "active", "campaign_id": Uuid::now_v7()}),
    )
    .await;
    assert_eq!(status, 200, "{filtered}");
    assert_eq!(output(&filtered)["items"], json!([]), "{filtered}");
    let (status, filtered) = call(
        &running,
        "pipeline.list",
        TOKEN,
        json!({"status": "active", "board_id": board_id}),
    )
    .await;
    assert_eq!(status, 200, "{filtered}");
    assert!(
        output(&filtered)["items"]
            .as_array()
            .is_some_and(|rows| rows.iter().any(|row| row["id"] == json!(pipeline_id))),
        "{filtered}"
    );

    // company.list / contact.list with the company filter over contact_company_link.
    let (status, companies) = call(&running, "company.list", TOKEN, json!({"limit": 50})).await;
    assert_eq!(status, 200, "{companies}");
    assert!(
        output(&companies)["items"]
            .as_array()
            .is_some_and(|rows| rows.iter().any(|row| row["id"] == json!(company_id))),
        "{companies}"
    );
    let (status, contacts) = call(
        &running,
        "contact.list",
        TOKEN,
        json!({"company_id": company_id}),
    )
    .await;
    assert_eq!(status, 200, "{contacts}");
    assert!(
        output(&contacts)["items"]
            .as_array()
            .is_some_and(|rows| rows.iter().any(|row| row["id"] == json!(contact_id))),
        "{contacts}"
    );
    let (status, other_contacts) = call(
        &running,
        "contact.list",
        TOKEN,
        json!({"company_id": Uuid::now_v7()}),
    )
    .await;
    assert_eq!(status, 200, "{other_contacts}");
    assert_eq!(
        output(&other_contacts)["items"],
        json!([]),
        "{other_contacts}"
    );

    // opportunity.list filters by pipeline and stage.
    let (status, opportunities) = call(
        &running,
        "opportunity.list",
        TOKEN,
        json!({"pipeline_id": pipeline_id, "stage": "qualified"}),
    )
    .await;
    assert_eq!(status, 200, "{opportunities}");
    assert_eq!(
        output(&opportunities)["items"].as_array().map(Vec::len),
        Some(1),
        "{opportunities}"
    );
    assert_eq!(
        output(&opportunities)["items"][0]["id"],
        json!(opportunity_id),
        "{opportunities}"
    );
    let (status, empty_stage) = call(
        &running,
        "opportunity.list",
        TOKEN,
        json!({"pipeline_id": pipeline_id, "stage": "won"}),
    )
    .await;
    assert_eq!(status, 200, "{empty_stage}");
    assert_eq!(output(&empty_stage)["items"], json!([]), "{empty_stage}");

    // deal.list filters by status and opportunity.
    let (status, deals) = call(
        &running,
        "deal.list",
        TOKEN,
        json!({"status": "open", "opportunity_id": opportunity_id}),
    )
    .await;
    assert_eq!(status, 200, "{deals}");
    assert_eq!(
        output(&deals)["items"].as_array().map(Vec::len),
        Some(1),
        "{deals}"
    );
    assert_eq!(
        output(&deals)["items"][0]["id"],
        json!(deal_id.to_string()),
        "{deals}"
    );
    let (status, closed_deals) = call(
        &running,
        "deal.list",
        TOKEN,
        json!({"status": "won", "opportunity_id": opportunity_id}),
    )
    .await;
    assert_eq!(status, 200, "{closed_deals}");
    assert_eq!(output(&closed_deals)["items"], json!([]), "{closed_deals}");

    // A listed row is readable by its get action.
    let (status, got_pipeline) = call(
        &running,
        "pipeline.get",
        TOKEN,
        json!({"pipeline_id": pipeline_id}),
    )
    .await;
    assert_eq!(status, 200, "{got_pipeline}");
    let (status, got_deal) = call(
        &running,
        "deal.get",
        TOKEN,
        json!({"deal_id": deal_id.to_string()}),
    )
    .await;
    assert_eq!(status, 200, "{got_deal}");

    // Closed inputs and filters refuse 422.
    for (action, input) in [
        ("pipeline.list", json!({"bogus": true})),
        ("pipeline.list", json!({"status": "teleported"})),
        ("pipeline.list", json!({"cursor": "junk"})),
        ("company.list", json!({"bogus": true})),
        ("contact.list", json!({"bogus": true})),
        ("opportunity.list", json!({"bogus": true})),
        ("opportunity.list", json!({"stage": "teleported"})),
        ("deal.list", json!({"bogus": true})),
        ("deal.list", json!({"status": "teleported"})),
    ] {
        let (status, refused) = call(&running, action, TOKEN, input).await;
        assert_eq!(status, 422, "{action} refused: {refused}");
    }

    // Tenant isolation: tenant B lists no rows of tenant A.
    for action in [
        "pipeline.list",
        "company.list",
        "contact.list",
        "opportunity.list",
        "deal.list",
    ] {
        let (status, foreign) = call(&running, action, "dev:bob", json!({})).await;
        assert_eq!(status, 200, "{action} tenant B: {foreign}");
        assert_eq!(output(&foreign)["items"], json!([]), "{action}: {foreign}");
    }
}

/// The committed canonical `sales.m3` procedure template from the content-procedure seed.
fn m3_procedure_template() -> Value {
    let root = env!("CARGO_MANIFEST_DIR");
    let path = format!("{root}/../../seed/content-produce-procedures.json");
    let raw = std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("read {path}: {error}"));
    let document: Value =
        serde_json::from_str(&raw).unwrap_or_else(|error| panic!("parse {path}: {error}"));
    let mut rows = Vec::new();
    for section in ["stages", "procedures"] {
        let entries = document[section]
            .as_array()
            .unwrap_or_else(|| panic!("{section} is an array in {path}"));
        for row in entries {
            if row["key"] == json!(conveyor_store::sales_pipeline::M3_PROCEDURE_KEY) {
                rows.push((section, row.clone()));
            }
        }
    }
    assert_eq!(
        rows.len(),
        1,
        "the canonical sales.m3 procedure template appears exactly once in {path}"
    );
    assert_eq!(
        rows[0].0, "procedures",
        "the canonical sales.m3 template lives in the procedures array"
    );
    rows[0].1.clone()
}

/// @verify=WVE.2.6
#[test]
fn m3_procedure_template_is_seeded_in_the_content_seed() {
    let template = m3_procedure_template();
    assert!(!text(&template, "title").trim().is_empty());
    assert!(!text(&template, "description").trim().is_empty());
    let steps = template["steps"]
        .as_array()
        .expect("the seeded sales.m3 template has steps");
    assert_eq!(
        steps.len(),
        conveyor_store::sales_pipeline::M3_PROCEDURE.len(),
        "the seeded template carries one step for each canonical M3 stage"
    );
    for (index, definition) in conveyor_store::sales_pipeline::M3_PROCEDURE
        .iter()
        .enumerate()
    {
        let step = &steps[index];
        assert_eq!(
            step["stage"],
            json!(definition.stage),
            "step {} carries its canonical M3 stage: {step}",
            index + 1
        );
        let action = step["action"]
            .as_str()
            .unwrap_or_else(|| panic!("step {} action in {step}", index + 1));
        assert!(
            registry().get(action).is_some(),
            "the seeded sales.m3 template names a registered action: {action}"
        );
        assert!(
            step["input_template"].is_object(),
            "step {} carries an input template: {step}",
            index + 1
        );
        assert!(
            step["acceptance_criteria"]
                .as_array()
                .is_some_and(|items| !items.is_empty()),
            "step {} carries acceptance criteria: {step}",
            index + 1
        );
        assert!(
            step["outputs"]
                .as_array()
                .is_some_and(|items| !items.is_empty()),
            "step {} names its outputs: {step}",
            index + 1
        );
    }
    assert_eq!(steps[0]["action"], json!("opportunity.paid_step"));
    assert!(
        conveyor_store::sales_pipeline::M3_PROCEDURE[0].paid,
        "the demo stage is the paid step"
    );
    assert_eq!(steps[1]["action"], json!("pricing.quote_compute"));
    for (index, template_key, stage) in [
        (2usize, "proposal.default", "proposal"),
        (3usize, "contract.default", "contract"),
    ] {
        let step = &steps[index];
        assert_eq!(step["action"], json!("opportunity.step_document"));
        assert_eq!(step["input_template"]["stage"], json!(stage));
        assert_eq!(step["input_template"]["template_key"], json!(template_key));
        assert_eq!(step["input_template"]["template_version"], json!("current"));
    }
    assert_eq!(steps[4]["action"], json!("opportunity.advance"));
}

/// @verify=WVE.2.6
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn seeded_m3_procedure_template_publishes_for_a_tenant() {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::seed_catalogue(&pg.owner, Some("dev-a"))
        .await
        .expect("the catalogue vocabulary the content seed installs alongside");
    let counts = conveyor_store::process_seed::apply_all(&pg.runtime, seeded.tenant)
        .await
        .expect("the content-procedure seed applies");
    assert!(
        counts.sops > 0 && counts.processes > 0,
        "the seed created procedure and process rows: {counts:?}"
    );
    let template = m3_procedure_template();
    let key = conveyor_store::sales_pipeline::M3_PROCEDURE_KEY;
    let mut tx = conveyor_store::begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scope the seeded sales.m3 check");
    let sop = conveyor_store::procedure::published_by_key_tx(&mut tx, seeded.tenant, key)
        .await
        .expect("resolve the published sales.m3 SOP")
        .expect("the seeded sales.m3 SOP is published");
    assert_eq!(sop.status, "published");
    assert_eq!(sop.key, key);
    assert_eq!(sop.title, text(&template, "title"));
    let process = conveyor_store::process::published_by_key_tx(&mut tx, seeded.tenant, key)
        .await
        .expect("resolve the published sales.m3 process")
        .expect("the seeded sales.m3 process is published");
    assert_eq!(process.status, "published");
    let steps = conveyor_store::process::list_steps_tx(&mut tx, seeded.tenant, process.id)
        .await
        .expect("list the seeded sales.m3 process steps");
    let template_steps = template["steps"].as_array().expect("template steps");
    assert_eq!(steps.len(), template_steps.len());
    let actions: Vec<String> = steps
        .iter()
        .map(|step| step.action.clone().unwrap_or_default())
        .collect();
    let template_actions: Vec<String> = template_steps
        .iter()
        .map(|step| {
            step["action"]
                .as_str()
                .unwrap_or_else(|| panic!("template step action in {step}"))
                .to_owned()
        })
        .collect();
    assert_eq!(
        actions, template_actions,
        "the seeded sales.m3 process carries the template steps in order"
    );
    assert!(
        steps.iter().all(|step| step.procedure_id.is_some()),
        "every seeded sales.m3 step binds a published SOP"
    );
    tx.commit().await.expect("commit the seeded sales.m3 check");
}
