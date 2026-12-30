//! Wave E.4 / WP-M2 — client-tenant (B/C) strategy, brand and campaign proofs.
//!
//! Source-complete integration tests; runtime execution is pending preflight (`cargo test` on
//! the merged `integration` target after `tests/all.rs` declares this module — that module line
//! is a shared file outside this work package's allowlist). The committed local definitions are
//! in `docs/plans/merqi/M8/tenant-b/` (raisemytickets; tenant slug `raisemyticket`, site slug
//! `raisemytickets`) and `docs/plans/merqi/M8/tenant-c/` (commonpractice), with the offline
//! static harness `scripts/ci/tests/merqi_tenant_bc_content.sh`.
//!
//! @verify=WVE.4.1 a client tenant (B raisemytickets, C commonpractice) runs the same
//!                 `campaign.create` procedure as tenant A: with its own anchored, approved
//!                 strategy set and a published `course_of_action` model element it creates a
//!                 campaign under that tenant and writes the `realises` trace link; without its
//!                 own strategy set, a published course-of-action element or the campaign
//!                 contract `campaign.create` fails closed and writes no row.
//! @verify=WVE.4.2 one tenant cannot read another tenant's campaign, lead or conversation rows:
//!                 ENABLE+FORCE row-level security hides them from the schema owner with no
//!                 tenant scope and from a caller in another tenant; action reads answer not
//!                 found, `campaign.list` returns only the caller's rows, and no row crosses the
//!                 tenant boundary.
//! @verify=WVE.4.3 commonpractice (tenant C) is the second strategy subject through the same
//!                 five `strategy.*` actions with tenant isolation (`strategy.set_create`,
//!                 `strategy.set_get`, `strategy.claim_add`, `strategy.claim_use`,
//!                 `strategy.brand_identity_set`); no separate strategy capability or forked
//!                 client action exists, and the canonical provisioning slugs are
//!                 `commonpractice`/`raisemyticket` with site slugs `commonpractice`/
//!                 `raisemytickets`.
//! @verify=WVE.4.4 no client-tenant campaign is claimed live before the tenant A proof: the
//!                 local Wave E definitions, both manifests and both evidence records mark
//!                 authoring and person approval `live-pending`, claim no approval row or agent
//!                 self-approval, and claim no live run.

use crate::support;

use conveyor_actions::registry;
use conveyor_domain::TenantId;
use conveyor_store as store;
use serde_json::{Value, json};
use uuid::Uuid;

const A_TOKEN: &str = "dev:alice";
const A_REVIEWER: &str = "dev:areviewer";
const B_TOKEN: &str = "dev:bob";
const B_REVIEWER: &str = "dev:breviewer";
const C_TOKEN: &str = "dev:carol";
const C_REVIEWER: &str = "dev:creviewer";

const STRATEGY_ACTIONS: [&str; 21] = [
    "strategy.artefact_get",
    "strategy.artefact_list",
    "strategy.artefact_set",
    "strategy.brand_fact_by_research",
    "strategy.brand_fact_cite_research",
    "strategy.brand_fact_research",
    "strategy.brand_identity_set",
    "strategy.claim_add",
    "strategy.claim_by_research",
    "strategy.claim_cite_research",
    "strategy.claim_research",
    "strategy.claim_use",
    "strategy.icp_get",
    "strategy.icp_list",
    "strategy.icp_match",
    "strategy.icp_set",
    "strategy.persona_set",
    "strategy.segment_set",
    "strategy.set_create",
    "strategy.set_get",
    "strategy.set_list",
];

struct Tenant {
    seeded: support::Seeded,
    token: &'static str,
    reviewer: &'static str,
    subject: &'static str,
}

struct Fixture {
    pg: support::Pg,
    running: support::Running,
    a: Tenant,
    b: Tenant,
    c: Tenant,
}

struct TenantAnchors {
    programme_id: Uuid,
    project_id: Uuid,
    board_id: Uuid,
    list_id: Uuid,
    strategy_set_id: Uuid,
    coa_element_id: Uuid,
}

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

fn text(value: &Value, field: &str) -> String {
    value[field]
        .as_str()
        .unwrap_or_else(|| panic!("{field} is not a string in {value}"))
        .to_owned()
}

fn uuid_of(value: &Value, field: &str) -> Uuid {
    Uuid::parse_str(&text(value, field))
        .unwrap_or_else(|error| panic!("{field} is not a uuid in {value}: {error}"))
}

fn sqlstate(error: &sqlx::Error) -> Option<String> {
    error
        .as_database_error()
        .and_then(|database| database.code())
        .map(|code| code.into_owned())
}

async fn add_member(pg: &support::Pg, tenant_id: Uuid, login: &str, name: &str) -> Uuid {
    let subject = format!("dev:{login}");
    let user_id: Uuid = sqlx::query_scalar(
        "INSERT INTO app_user (oidc_subject, email, display_name) VALUES ($1, $2, $3)
         ON CONFLICT (oidc_subject) WHERE oidc_subject IS NOT NULL
         DO UPDATE SET display_name = excluded.display_name
         RETURNING id",
    )
    .bind(&subject)
    .bind(format!("{login}@dev.invalid"))
    .bind(name)
    .fetch_one(&pg.owner)
    .await
    .expect("insert member user");
    let tenant = TenantId::from_uuid(tenant_id).expect("non-nil tenant");
    let mut tx = store::begin_scoped(&pg.owner, tenant)
        .await
        .expect("scoped member tx");
    sqlx::query(
        "INSERT INTO membership (tenant_id, user_id, role) VALUES ($1, $2, 'admin')
         ON CONFLICT (tenant_id, user_id) DO NOTHING",
    )
    .bind(tenant_id)
    .bind(user_id)
    .execute(&mut *tx)
    .await
    .expect("insert membership");
    tx.commit().await.expect("commit member");
    user_id
}

/// Three real tenants: A `nonagentic`, B `raisemyticket` and C `commonpractice`, each with a
/// distinct human requester and a distinct human reviewer (the requester cannot decide a gate).
async fn fixture() -> Fixture {
    let pg = support::Pg::fresh().await;
    let a_seeded = support::seed(&pg, "nonagentic", "alice", "Alice").await;
    let b_seeded = support::seed(&pg, "raisemyticket", "bob", "Bob").await;
    let c_seeded = support::seed(&pg, "commonpractice", "carol", "Carol").await;
    add_member(&pg, a_seeded.tenant_id, "areviewer", "A Reviewer").await;
    add_member(&pg, b_seeded.tenant_id, "breviewer", "B Reviewer").await;
    add_member(&pg, c_seeded.tenant_id, "creviewer", "C Reviewer").await;
    store::seed::catalogue(&pg.owner)
        .await
        .expect("catalogue seed");
    store::seed::seed_catalogue(&pg.owner, None)
        .await
        .expect("catalogue export for all active tenants");
    let running = support::Running::start(&pg).await;
    Fixture {
        pg,
        running,
        a: Tenant {
            seeded: a_seeded,
            token: A_TOKEN,
            reviewer: A_REVIEWER,
            subject: "conveyor",
        },
        b: Tenant {
            seeded: b_seeded,
            token: B_TOKEN,
            reviewer: B_REVIEWER,
            subject: "raisemytickets",
        },
        c: Tenant {
            seeded: c_seeded,
            token: C_TOKEN,
            reviewer: C_REVIEWER,
            subject: "commonpractice",
        },
    }
}

async fn tenant_programme(pg: &support::Pg, seeded: &support::Seeded) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO programme (tenant_id, name, owner_user_id)
         VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(format!(
        "Client tenant programme {}",
        Uuid::now_v7().simple()
    ))
    .bind(seeded.user_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert programme")
}

/// A project that can take a campaign: it has an open work package.
async fn tenant_project(pg: &support::Pg, seeded: &support::Seeded, programme_id: Uuid) -> Uuid {
    let project: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name, programme_id)
         VALUES ($1, $2, 'Client tenant project', $3) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(format!("CT-{}", Uuid::now_v7().simple()))
    .bind(programme_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert project");
    support::campaign::open_work_package(pg, seeded, project).await;
    project
}

async fn publish_campaign_contract(pg: &support::Pg, seeded: &support::Seeded) {
    sqlx::query(
        "INSERT INTO document
             (tenant_id, title, kind, status, meta, publishable, published_at, published_by)
         VALUES ($1, 'Campaign contract', 'document', 'active',
                 '{\"kind\": \"campaign_contract\", \"version\": \"1\"}'::jsonb,
                 true, now(), $2)",
    )
    .bind(seeded.tenant_id)
    .bind(seeded.user_id)
    .execute(&pg.super_pool)
    .await
    .expect("publish the campaign contract");
}

async fn crm_board(running: &support::Running, token: &str) -> (Uuid, Uuid) {
    let (status, created) = running
        .invoke(
            "projects.create",
            token,
            json!({
                "title": format!("Client pipeline {}", Uuid::now_v7().simple()),
                "project_type_code": "crm"
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "projects.create: {created}");
    let project_id = text(output(&created), "id");
    let (status, view) = running
        .invoke(
            "projects.get",
            token,
            json!({"id": project_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "projects.get: {view}");
    let board_id = uuid_of(&output(&view)["boards"][0], "id");
    let (status, board) = running
        .invoke(
            "boards.get",
            token,
            json!({"id": board_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "boards.get: {board}");
    let lane = output(&board)["lists"]
        .as_array()
        .expect("lists")
        .iter()
        .find(|row| row["list"]["kind"] == "intake")
        .unwrap_or_else(|| panic!("no intake lane in {board}"));
    let list_id = uuid_of(&lane["list"], "id");
    (board_id, list_id)
}

async fn model_with_element(
    running: &support::Running,
    token: &str,
    kind: &str,
    publish: bool,
    programme_id: Uuid,
) -> (Uuid, Uuid) {
    let suffix = Uuid::now_v7().simple().to_string();
    let (status, model) = running
        .invoke(
            "models.create",
            token,
            json!({
                "title": format!("Client model {suffix}"),
                "language": "archimate",
                "language_version": "3.2",
                "programme_id": programme_id
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "models.create: {model}");
    let model_id = uuid_of(output(&model), "id");
    let model_version = output(&model)["version"]
        .as_i64()
        .unwrap_or_else(|| panic!("model version in {model}"));
    let (status, element) = running
        .invoke(
            "model_elements.create",
            token,
            json!({
                "model_id": model_id,
                "kind": kind,
                "name": format!("{kind} {suffix}")
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "model_elements.create: {element}");
    let element_id = uuid_of(output(&element), "id");
    if publish {
        let (status, published) = running
            .invoke(
                "models.publish",
                token,
                json!({"id": model_id}),
                Some(&format!("\"{model_version}\"")),
                None,
                None,
            )
            .await;
        assert_eq!(status, 201, "models.publish: {published}");
    }
    (model_id, element_id)
}

async fn request_and_decide(
    running: &support::Running,
    requester: &str,
    reviewer: &str,
    gate: &str,
    target: String,
) -> Uuid {
    let (status, body) = running
        .invoke(
            "approvals.request",
            requester,
            json!({
                "gate": gate,
                "kind": "gate",
                "description": format!("Approve {gate}"),
                "target": target,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "approvals.request {gate}: {body}");
    let approval_id = text(output(&body), "id");
    let (status, body) = running
        .invoke(
            "approvals.decide",
            reviewer,
            json!({"approval_id": approval_id, "decision": "approve"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "approvals.decide {gate}: {body}");
    Uuid::parse_str(&approval_id).expect("approval uuid")
}

async fn publish_document(
    running: &support::Running,
    requester: &str,
    reviewer: &str,
    document_id: &str,
    version: i64,
) {
    request_and_decide(
        running,
        requester,
        reviewer,
        "documents.publish",
        format!("document/{document_id}"),
    )
    .await;
    let (status, body) = running
        .invoke(
            "documents.publish",
            requester,
            json!({"id": document_id, "publish": true}),
            Some(&format!("\"{version}\"")),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "documents.publish: {body}");
}

async fn publish_source_document(
    running: &support::Running,
    requester: &str,
    reviewer: &str,
    title: &str,
) -> String {
    let (status, body) = running
        .invoke(
            "documents.compose",
            requester,
            json!({
                "title": title,
                "body": format!("# {title}\n\nPublished tenant evidence.\n")
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "documents.compose: {body}");
    let out = output(&body);
    let id = text(out, "id");
    let version = out["version"].as_i64().expect("source document version");
    publish_document(running, requester, reviewer, &id, version).await;
    id
}

async fn create_strategy_set(
    running: &support::Running,
    token: &str,
    subject: &str,
    title: &str,
    programme_id: Uuid,
) -> Value {
    let (status, body) = running
        .invoke(
            "strategy.set_create",
            token,
            json!({
                "subject": subject,
                "title": title,
                "programme_id": programme_id
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "strategy.set_create: {body}");
    output(&body).clone()
}

/// Per-tenant anchors: programme, project, CRM board, published course-of-action element and an
/// anchored, approved strategy set (claim approved and set document published) through the real
/// `strategy.*`, `models.*`, `documents.*` and `approvals.*` actions.
async fn anchors_for(fx: &Fixture, tenant: &Tenant) -> TenantAnchors {
    let suffix = Uuid::now_v7().simple().to_string();
    let programme_id = tenant_programme(&fx.pg, &tenant.seeded).await;
    let project_id = tenant_project(&fx.pg, &tenant.seeded, programme_id).await;
    let (board_id, list_id) = crm_board(&fx.running, tenant.token).await;
    let (_model_id, coa_element_id) = model_with_element(
        &fx.running,
        tenant.token,
        "course_of_action",
        true,
        programme_id,
    )
    .await;
    let set = create_strategy_set(
        &fx.running,
        tenant.token,
        tenant.subject,
        &format!("{} strategy {suffix}", tenant.subject),
        programme_id,
    )
    .await;
    let strategy_set_id = uuid_of(&set, "id");
    let source_id = publish_source_document(
        &fx.running,
        tenant.token,
        tenant.reviewer,
        &format!("{} claim source {suffix}", tenant.subject),
    )
    .await;
    let (status, claim) = fx
        .running
        .invoke(
            "strategy.claim_add",
            tenant.token,
            json!({
                "strategy_set_id": strategy_set_id,
                "text": format!("{} evidence-backed claim", tenant.subject),
                "source_id": source_id,
                "source_ref": "docs/SPEC_V2.md § 0.4 Product applications and tenants"
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "strategy.claim_add: {claim}");
    let claim_id = uuid_of(output(&claim), "id");
    request_and_decide(
        &fx.running,
        tenant.token,
        tenant.reviewer,
        "strategy.claim.approve",
        format!("strategy_claim/{claim_id}"),
    )
    .await;
    let document_id = text(&set, "document_id");
    let document_version = set["document_version"]
        .as_i64()
        .expect("strategy set document version");
    publish_document(
        &fx.running,
        tenant.token,
        tenant.reviewer,
        &document_id,
        document_version,
    )
    .await;
    TenantAnchors {
        programme_id,
        project_id,
        board_id,
        list_id,
        strategy_set_id,
        coa_element_id,
    }
}

fn campaign_input(seeded: &support::Seeded, anchors: &TenantAnchors, name: &str) -> Value {
    let slug = name.to_lowercase().replace(' ', "-");
    json!({
        "name": name,
        "brief": {"reviewed": true, "objective": "client tenant campaign"},
        "accountable_seat": seeded.user_id,
        "strategy_set_id": anchors.strategy_set_id,
        "course_of_action_element_id": anchors.coa_element_id,
        "programme_id": anchors.programme_id,
        "project_id": anchors.project_id,
        "board_id": anchors.board_id,
        "list_id": anchors.list_id,
        "lead_name": format!("{name} lead"),
        "lead_email": format!("{slug}-lead@example.test"),
        "lead_consent": true
    })
}

async fn count(pg: &support::Pg, tenant: Uuid, table: &str) -> i64 {
    let sql = format!("SELECT count(*)::bigint FROM {table} WHERE tenant_id = $1");
    sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
        .bind(tenant)
        .fetch_one(&pg.super_pool)
        .await
        .expect("count rows")
}

async fn create_campaign(
    fx: &Fixture,
    tenant: &Tenant,
    anchors: &TenantAnchors,
    name: &str,
) -> Value {
    let (status, created) = fx
        .running
        .invoke(
            "campaign.create",
            tenant.token,
            campaign_input(&tenant.seeded, anchors, name),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "campaign.create ({name}): {created}");
    output(&created).clone()
}

async fn upsert_conversation(running: &support::Running, token: &str, external_id: &str) -> Uuid {
    let (status, body) = running
        .invoke(
            "conversations.upsert",
            token,
            json!({
                "external_id": external_id,
                "channel": "web_chat",
                "title": "Client tenant conversation"
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "conversations.upsert: {body}");
    uuid_of(output(&body), "id")
}

async fn import_turn(
    running: &support::Running,
    token: &str,
    selector: Value,
    body: &str,
) -> Value {
    let mut input = selector;
    input["turns"] = json!([{"seq": 1, "role": "user", "body": body}]);
    let (status, imported) = running
        .invoke("conversations.import_turns", token, input, None, None, None)
        .await;
    assert_eq!(status, 200, "conversations.import_turns: {imported}");
    output(&imported).clone()
}

async fn turn_id(pg: &support::Pg, conversation_id: Uuid) -> Uuid {
    sqlx::query_scalar("SELECT id FROM conversation_turn WHERE conversation_id = $1 AND seq = 1")
        .bind(conversation_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("the imported turn id")
}

/// @verify=WVE.4.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn client_tenants_run_same_campaign_procedure_as_tenant_a() {
    let fx = fixture().await;
    let a_anchors = anchors_for(&fx, &fx.a).await;
    let b_anchors = anchors_for(&fx, &fx.b).await;
    let c_anchors = anchors_for(&fx, &fx.c).await;

    // Tenant B fails closed while no campaign contract is published, writing no campaign row.
    let campaigns_before = count(&fx.pg, fx.b.seeded.tenant_id, "campaign").await;
    let (status, refused) = fx
        .running
        .invoke(
            "campaign.create",
            fx.b.token,
            campaign_input(&fx.b.seeded, &b_anchors, "No contract"),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(refused["type"], "campaign_contract_missing", "{refused}");
    assert_eq!(
        count(&fx.pg, fx.b.seeded.tenant_id, "campaign").await,
        campaigns_before,
        "a missing campaign contract writes no row"
    );

    publish_campaign_contract(&fx.pg, &fx.a.seeded).await;
    publish_campaign_contract(&fx.pg, &fx.b.seeded).await;
    publish_campaign_contract(&fx.pg, &fx.c.seeded).await;

    // Each tenant creates a campaign from its own anchors and writes its realises trace link.
    let a_created = create_campaign(&fx, &fx.a, &a_anchors, "Tenant A campaign").await;
    let b_created = create_campaign(&fx, &fx.b, &b_anchors, "Tenant B campaign").await;
    let c_created = create_campaign(&fx, &fx.c, &c_anchors, "Tenant C campaign").await;
    for (tenant, anchors, created) in [
        (&fx.a, &a_anchors, &a_created),
        (&fx.b, &b_anchors, &b_created),
        (&fx.c, &c_anchors, &c_created),
    ] {
        let campaign_id = uuid_of(created, "campaign_id");
        let lead_id = uuid_of(created, "lead_id");
        let row: (Uuid, Option<Uuid>, Option<Uuid>, Option<Uuid>) = sqlx::query_as(
            "SELECT tenant_id, programme_id, project_id, strategy_set_id
               FROM campaign WHERE tenant_id = $1 AND id = $2",
        )
        .bind(tenant.seeded.tenant_id)
        .bind(campaign_id)
        .fetch_one(&fx.pg.super_pool)
        .await
        .expect("campaign row");
        assert_eq!(
            row.0, tenant.seeded.tenant_id,
            "campaign is in its own tenant"
        );
        assert_eq!(row.1, Some(anchors.programme_id));
        assert_eq!(row.2, Some(anchors.project_id));
        assert_eq!(row.3, Some(anchors.strategy_set_id));
        let trace_link: i64 = sqlx::query_scalar(
            "SELECT count(*)::bigint FROM trace_link
              WHERE tenant_id = $1 AND from_type = 'campaign' AND from_id = $2
                AND to_type = 'model_element' AND to_id = $3 AND kind = 'realises'",
        )
        .bind(tenant.seeded.tenant_id)
        .bind(campaign_id)
        .bind(anchors.coa_element_id)
        .fetch_one(&fx.pg.super_pool)
        .await
        .expect("count trace_link");
        assert_eq!(
            trace_link, 1,
            "campaign.create writes the realises trace link"
        );
        let lead_row: (Option<Uuid>, Uuid) = sqlx::query_as(
            "SELECT campaign_id, card_id FROM lead WHERE tenant_id = $1 AND id = $2",
        )
        .bind(tenant.seeded.tenant_id)
        .bind(lead_id)
        .fetch_one(&fx.pg.super_pool)
        .await
        .expect("lead row");
        assert_eq!(
            lead_row.0,
            Some(campaign_id),
            "the lead belongs to the campaign"
        );
    }

    // Fail-closed cases for tenant B, none writing a campaign row.
    let campaigns_before = count(&fx.pg, fx.b.seeded.tenant_id, "campaign").await;

    // A foreign tenant's strategy set (tenant A's) is invisible / refused.
    let mut foreign_set = campaign_input(&fx.b.seeded, &b_anchors, "Foreign strategy set");
    foreign_set["strategy_set_id"] = json!(a_anchors.strategy_set_id);
    let (status, refused) = fx
        .running
        .invoke("campaign.create", fx.b.token, foreign_set, None, None, None)
        .await;
    assert_eq!(status, 404, "{refused}");

    // Tenant B's own unanchored strategy set is refused.
    let (status, unanchored) = fx
        .running
        .invoke(
            "strategy.set_create",
            fx.b.token,
            json!({"subject": "raisemytickets", "title": "Unanchored strategy set"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "unanchored strategy.set_create: {unanchored}");
    let unanchored_set = uuid_of(output(&unanchored), "id");
    let mut unanchored_input = campaign_input(&fx.b.seeded, &b_anchors, "Unanchored strategy set");
    unanchored_input["strategy_set_id"] = json!(unanchored_set);
    let (status, refused) = fx
        .running
        .invoke(
            "campaign.create",
            fx.b.token,
            unanchored_input,
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");

    // A draft-model course_of_action element is refused (unpublished).
    let (_draft_model, draft_coa) = model_with_element(
        &fx.running,
        fx.b.token,
        "course_of_action",
        false,
        b_anchors.programme_id,
    )
    .await;
    let mut draft_input = campaign_input(&fx.b.seeded, &b_anchors, "Draft course of action");
    draft_input["course_of_action_element_id"] = json!(draft_coa);
    let (status, refused) = fx
        .running
        .invoke("campaign.create", fx.b.token, draft_input, None, None, None)
        .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(refused["errors"][0]["code"], "unpublished", "{refused}");

    // A foreign tenant's published course-of-action element is refused.
    let mut foreign_coa = campaign_input(&fx.b.seeded, &b_anchors, "Foreign course of action");
    foreign_coa["course_of_action_element_id"] = json!(c_anchors.coa_element_id);
    let (status, refused) = fx
        .running
        .invoke("campaign.create", fx.b.token, foreign_coa, None, None, None)
        .await;
    assert_eq!(status, 404, "{refused}");

    // A published non-course-of-action element is refused.
    let (_goal_model, goal_element) = model_with_element(
        &fx.running,
        fx.b.token,
        "goal",
        true,
        b_anchors.programme_id,
    )
    .await;
    let mut goal_input = campaign_input(&fx.b.seeded, &b_anchors, "Goal element");
    goal_input["course_of_action_element_id"] = json!(goal_element);
    let (status, refused) = fx
        .running
        .invoke("campaign.create", fx.b.token, goal_input, None, None, None)
        .await;
    assert_eq!(status, 422, "{refused}");

    assert_eq!(
        count(&fx.pg, fx.b.seeded.tenant_id, "campaign").await,
        campaigns_before,
        "every fail-closed refusal writes no campaign row"
    );

    // campaign.get on its own campaign returns the joins; tenant B lists only its own row.
    let b_campaign_id = uuid_of(&b_created, "campaign_id");
    let (status, fetched) = fx
        .running
        .invoke(
            "campaign.get",
            fx.b.token,
            json!({"campaign_id": b_campaign_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "campaign.get: {fetched}");
    assert_eq!(
        output(&fetched)["strategy_set"]["subject"],
        json!("raisemytickets")
    );
    let (status, listed) = fx
        .running
        .invoke("campaign.list", fx.b.token, json!({}), None, None, None)
        .await;
    assert_eq!(status, 200, "campaign.list: {listed}");
    let items = output(&listed)["items"].as_array().expect("items");
    assert!(
        items.iter().any(|item| item["id"] == json!(b_campaign_id)),
        "tenant B's campaign is listed"
    );
    for item in items {
        assert_eq!(
            item["id"],
            json!(b_campaign_id),
            "tenant B's list carries no other tenant's campaign: {listed}"
        );
    }
}

/// @verify=WVE.4.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn one_tenant_cannot_read_another_tenants_campaign_lead_or_conversation() {
    let fx = fixture().await;
    let a_anchors = anchors_for(&fx, &fx.a).await;
    let b_anchors = anchors_for(&fx, &fx.b).await;
    let c_anchors = anchors_for(&fx, &fx.c).await;
    publish_campaign_contract(&fx.pg, &fx.a.seeded).await;
    publish_campaign_contract(&fx.pg, &fx.b.seeded).await;
    publish_campaign_contract(&fx.pg, &fx.c.seeded).await;
    let a_created = create_campaign(&fx, &fx.a, &a_anchors, "Tenant A campaign").await;
    let b_created = create_campaign(&fx, &fx.b, &b_anchors, "Tenant B campaign").await;
    let c_created = create_campaign(&fx, &fx.c, &c_anchors, "Tenant C campaign").await;
    let a_campaign = uuid_of(&a_created, "campaign_id");
    let b_campaign = uuid_of(&b_created, "campaign_id");
    let c_campaign = uuid_of(&c_created, "campaign_id");
    let a_lead = uuid_of(&a_created, "lead_id");
    let a_lead_card = uuid_of(&a_created, "lead_card_id");

    // Qualify tenant A's lead so a foreign read of the qualification would be a cross-tenant read.
    let (status, qualified) = fx
        .running
        .invoke(
            "lead.qualify",
            fx.a.token,
            json!({
                "card_id": a_lead_card,
                "criteria": [{
                    "key": "budget",
                    "weight": 100,
                    "passed": true,
                    "evidence": "budget confirmed"
                }]
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "lead.qualify (tenant A): {qualified}");

    // Conversations in each tenant share an external id; RLS keeps them separate rows.
    let a_conv = upsert_conversation(&fx.running, fx.a.token, "client-shared-conv").await;
    let b_conv = upsert_conversation(&fx.running, fx.b.token, "client-shared-conv").await;
    let c_conv = upsert_conversation(&fx.running, fx.c.token, "client-shared-conv").await;
    assert_ne!(a_conv, b_conv, "the same external id is scoped per tenant");
    assert_ne!(b_conv, c_conv, "the same external id is scoped per tenant");
    import_turn(
        &fx.running,
        fx.a.token,
        json!({"external_id": "client-shared-conv"}),
        "A secret turn",
    )
    .await;
    import_turn(
        &fx.running,
        fx.b.token,
        json!({"external_id": "client-shared-conv"}),
        "B turn",
    )
    .await;
    import_turn(
        &fx.running,
        fx.c.token,
        json!({"external_id": "client-shared-conv"}),
        "C turn",
    )
    .await;
    let a_turn = turn_id(&fx.pg, a_conv).await;

    // Action-level reads: tenant B and tenant C cannot read tenant A's rows.
    for (token, action, input, label) in [
        (
            fx.b.token,
            "campaign.get",
            json!({"campaign_id": a_campaign}),
            "B campaign.get A",
        ),
        (
            fx.c.token,
            "campaign.get",
            json!({"campaign_id": b_campaign}),
            "C campaign.get B",
        ),
        (
            fx.b.token,
            "lead.qualification_get",
            json!({"card_id": a_lead_card}),
            "B qualification_get A",
        ),
        (
            fx.b.token,
            "lead.handover_get",
            json!({"card_id": a_lead_card}),
            "B handover_get A",
        ),
        (
            fx.b.token,
            "conversations.import_turns",
            json!({
                "conversation_id": a_conv,
                "turns": [{"seq": 2, "role": "assistant", "body": "cross-tenant"}]
            }),
            "B import into A conversation",
        ),
        (
            fx.b.token,
            "strategy.set_get",
            json!({"strategy_set_id": a_anchors.strategy_set_id}),
            "B strategy.set_get A",
        ),
    ] {
        let (status, refused) = fx
            .running
            .invoke(action, token, input, None, None, None)
            .await;
        assert_eq!(status, 404, "{label}: {refused}");
    }
    let (status, refused) = fx
        .running
        .invoke(
            "lead.qualify",
            fx.b.token,
            json!({
                "card_id": a_lead_card,
                "criteria": [{
                    "key": "budget",
                    "weight": 100,
                    "passed": true,
                    "evidence": "cross-tenant"
                }]
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 404, "B lead.qualify A: {refused}");

    // campaign.list returns only the caller's tenant rows.
    let (status, listed) = fx
        .running
        .invoke("campaign.list", fx.b.token, json!({}), None, None, None)
        .await;
    assert_eq!(status, 200, "campaign.list: {listed}");
    let items = output(&listed)["items"].as_array().expect("items");
    assert!(items.iter().any(|item| item["id"] == json!(b_campaign)));
    assert!(
        items
            .iter()
            .all(|item| item["id"] != json!(a_campaign) && item["id"] != json!(c_campaign)),
        "tenant B's list contains no tenant A or C campaign: {listed}"
    );

    // FORCE RLS hides every tenant A row from the schema owner without a tenant scope.
    for (table, id) in [
        ("campaign", a_campaign),
        ("lead", a_lead),
        ("conversation", a_conv),
        ("conversation_turn", a_turn),
    ] {
        let sql = format!("SELECT count(*)::bigint FROM {table} WHERE id = $1");
        let owner_count: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
            .bind(id)
            .fetch_one(&fx.pg.owner)
            .await
            .expect("owner RLS read");
        assert_eq!(
            owner_count, 0,
            "FORCE RLS hides tenant A's {table} row from the schema owner without a tenant scope"
        );
    }

    // Runtime scoped to tenant B sees none of tenant A's rows, even without a tenant predicate.
    let b_tenant = TenantId::from_uuid(fx.b.seeded.tenant_id).expect("tenant B");
    for (table, id) in [
        ("campaign", a_campaign),
        ("lead", a_lead),
        ("conversation", a_conv),
        ("conversation_turn", a_turn),
    ] {
        let mut tx = store::begin_scoped(&fx.pg.runtime, b_tenant)
            .await
            .expect("scope tenant B");
        let sql_any = format!("SELECT count(*)::bigint FROM {table} WHERE id = $1");
        let visible: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(sql_any))
            .bind(id)
            .fetch_one(&mut *tx)
            .await
            .expect("scoped read");
        assert_eq!(
            visible, 0,
            "tenant B must not read tenant A's {table} row through RLS"
        );
        tx.rollback().await.expect("roll back scoped read");
    }

    // Rows exist for their owner: RLS is isolation, not absence.
    for (table, id, tenant_id) in [
        ("campaign", a_campaign, fx.a.seeded.tenant_id),
        ("lead", a_lead, fx.a.seeded.tenant_id),
        ("conversation", a_conv, fx.a.seeded.tenant_id),
        ("conversation_turn", a_turn, fx.a.seeded.tenant_id),
    ] {
        let sql = format!("SELECT count(*)::bigint FROM {table} WHERE tenant_id = $1 AND id = $2");
        let present: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
            .bind(tenant_id)
            .bind(id)
            .fetch_one(&fx.pg.super_pool)
            .await
            .expect("superuser row read");
        assert_eq!(present, 1, "tenant A's {table} row exists for its owner");
    }

    // A forged insert naming tenant A under tenant B's scope is refused by WITH CHECK (42501).
    let mut tx = store::begin_scoped(&fx.pg.runtime, b_tenant)
        .await
        .expect("scope tenant B for forged conversation");
    let error = sqlx::query(
        "INSERT INTO conversation (tenant_id, external_id, channel)
         VALUES ($1, 'forged', 'web_chat')",
    )
    .bind(fx.a.seeded.tenant_id)
    .execute(&mut *tx)
    .await
    .expect_err("forged conversation insert must fail RLS");
    assert_eq!(
        sqlstate(&error).as_deref(),
        Some("42501"),
        "RLS WITH CHECK refuses a forged conversation insert: {error}"
    );
    tx.rollback().await.expect("roll back forged conversation");

    // The forged row is complete, with tenant A's own anchors: only its tenant is wrong.
    let (a_programme, a_project) = support::campaign::campaign_anchors(&fx.pg, &fx.a.seeded).await;
    let mut tx = store::begin_scoped(&fx.pg.runtime, b_tenant)
        .await
        .expect("scope tenant B for forged campaign");
    let error = sqlx::query(
        "INSERT INTO campaign (tenant_id, name, accountable_seat, programme_id, project_id)
         VALUES ($1, 'forged', $2, $3, $4)",
    )
    .bind(fx.a.seeded.tenant_id)
    .bind(fx.a.seeded.user_id)
    .bind(a_programme)
    .bind(a_project)
    .execute(&mut *tx)
    .await
    .expect_err("forged campaign insert must fail RLS");
    assert_eq!(
        sqlstate(&error).as_deref(),
        Some("42501"),
        "RLS WITH CHECK refuses a forged campaign insert: {error}"
    );
    tx.rollback().await.expect("roll back forged campaign");
}

/// @verify=WVE.4.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn commonpractice_is_second_strategy_subject_through_same_actions() {
    let fx = fixture().await;

    // The canonical three-tenant provisioning slugs and site slugs converge on tenant B/C.
    let provisioned_b = store::provisioning::provision(
        &fx.pg.runtime,
        &store::provisioning::TenantProvision {
            slug: "raisemyticket",
            name: "RaiseMyTickets",
            site_slug: "raisemytickets",
            admin_email: "bob@dev.invalid",
            admin_name: "Bob",
            tenant_id: None,
            licence_token: None,
            request_id: Some("test.provision.tenant-b"),
        },
        "conveyor",
    )
    .await
    .expect("provision tenant B");
    assert_eq!(provisioned_b.slug, "raisemyticket");
    assert_eq!(provisioned_b.site_slug, "raisemytickets");
    let provisioned_c = store::provisioning::provision(
        &fx.pg.runtime,
        &store::provisioning::TenantProvision {
            slug: "commonpractice",
            name: "Common Practice",
            site_slug: "commonpractice",
            admin_email: "carol@dev.invalid",
            admin_name: "Carol",
            tenant_id: None,
            licence_token: None,
            request_id: Some("test.provision.tenant-c"),
        },
        "conveyor",
    )
    .await
    .expect("provision tenant C");
    assert_eq!(provisioned_c.slug, "commonpractice");
    assert_eq!(provisioned_c.site_slug, "commonpractice");

    // Twenty-one strategy actions are registered; no separate client strategy capability or fork exists.
    let registered: Vec<String> = registry()
        .iter()
        .filter(|spec| spec.name.starts_with("strategy."))
        .map(|spec| spec.name.as_ref().to_owned())
        .collect();
    assert_eq!(
        registered.len(),
        21,
        "twenty-one strategy actions are registered"
    );
    let mut expected: Vec<String> = STRATEGY_ACTIONS
        .iter()
        .map(|name| (*name).to_owned())
        .collect();
    expected.sort();
    let mut actual = registered.clone();
    actual.sort();
    assert_eq!(
        actual, expected,
        "the same twenty-one strategy.* actions are registered"
    );
    for spec in registry().iter() {
        let name = spec.name.as_ref();
        assert!(
            !name.starts_with("commonpractice.")
                && !name.starts_with("raisemyticket.")
                && !name.starts_with("raisemytickets."),
            "no forked client-tenant action exists: {name}"
        );
    }
    for (label, tenant_id) in [("B", fx.b.seeded.tenant_id), ("C", fx.c.seeded.tenant_id)] {
        let tenant = TenantId::from_uuid(tenant_id).expect("non-nil tenant");
        let mut tx = store::begin_scoped(&fx.pg.runtime, tenant)
            .await
            .expect("scoped capability read");
        for action in &registered {
            let resolved = store::capability::resolve_action_tx(&mut tx, tenant, action)
                .await
                .expect("resolve_action_tx");
            let (_id, code, _pattern) = resolved
                .unwrap_or_else(|| panic!("{action} resolves to no capability in tenant {label}"));
            assert_eq!(
                code, "marketing",
                "{action} must resolve to the marketing capability in tenant {label}"
            );
        }
        tx.rollback().await.expect("roll back capability read");
    }

    // Commonpractice (tenant C) authors its strategy + brand set through the same actions.
    let suffix = Uuid::now_v7().simple().to_string();
    let programme_id = tenant_programme(&fx.pg, &fx.c.seeded).await;
    let set = create_strategy_set(
        &fx.running,
        fx.c.token,
        "commonpractice",
        &format!("Common Practice strategy {suffix}"),
        programme_id,
    )
    .await;
    assert_eq!(set["subject"], json!("commonpractice"));
    let set_id = uuid_of(&set, "id");
    let source_id = publish_source_document(
        &fx.running,
        fx.c.token,
        fx.c.reviewer,
        &format!("Common Practice claim source {suffix}"),
    )
    .await;
    let (status, claim) = fx
        .running
        .invoke(
            "strategy.claim_add",
            fx.c.token,
            json!({
                "strategy_set_id": set_id,
                "text": "Common Practice is the second strategy subject through the same actions",
                "source_id": source_id,
                "source_ref": "docs/plans/merqi/M8/strategy-capability.md § Tenant isolation and subjects"
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "strategy.claim_add: {claim}");
    let claim_id = uuid_of(output(&claim), "id");

    // An unapproved claim cannot be used; a person's approval unlocks it.
    let (status, refused) = fx
        .running
        .invoke(
            "strategy.claim_use",
            fx.c.token,
            json!({"claim_id": claim_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(refused["type"], "claim_unapproved", "{refused}");
    request_and_decide(
        &fx.running,
        fx.c.token,
        fx.c.reviewer,
        "strategy.claim.approve",
        format!("strategy_claim/{claim_id}"),
    )
    .await;
    let (status, used) = fx
        .running
        .invoke(
            "strategy.claim_use",
            fx.c.token,
            json!({"claim_id": claim_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "strategy.claim_use: {used}");
    assert_eq!(output(&used)["status"], json!("approved"));

    // Brand identity through the same action. The committed package records commonpractice
    // visual facts as unavailable GAPs; these are caller-recorded test fixture facts.
    let brand_facts = json!({
        "palette": ["#112233"],
        "typography": ["Test Sans"],
        "voice": {"required_terms": [], "forbidden_terms": []}
    });
    let (status, identity) = fx
        .running
        .invoke(
            "strategy.brand_identity_set",
            fx.c.token,
            json!({
                "strategy_set_id": set_id,
                "name": "commonpractice",
                "voice": {"tone": "evidence-first"},
                "visuals": {"note": "test fixture; package visuals are unavailable GAPs"},
                "narrative": "Common Practice book-and-coaching subject.",
                "perceived_value_index": {"candidate": true},
                "brand_facts": brand_facts,
                "brand_facts_provenance": {
                    "source": "caller",
                    "note": "test fixture facts; committed package records visuals as unavailable GAPs"
                }
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "strategy.brand_identity_set: {identity}");
    let identity_id = uuid_of(output(&identity), "id");
    assert_eq!(output(&identity)["status"], json!("draft"));
    request_and_decide(
        &fx.running,
        fx.c.token,
        fx.c.reviewer,
        "strategy.brand_identity.approve",
        format!("strategy_brand_identity/{identity_id}"),
    )
    .await;
    let (status, read_back) = fx
        .running
        .invoke(
            "strategy.set_get",
            fx.c.token,
            json!({"strategy_set_id": set_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "strategy.set_get (C): {read_back}");
    assert_eq!(output(&read_back)["subject"], json!("commonpractice"));
    assert_eq!(
        output(&read_back)["brand_identity"]["status"],
        json!("approved")
    );
    assert_eq!(output(&read_back)["claims"][0]["status"], json!("approved"));

    // Tenant isolation: tenant A and tenant B cannot read tenant C's strategy set.
    for (token, label) in [(fx.a.token, "A"), (fx.b.token, "B")] {
        let (status, refused) = fx
            .running
            .invoke(
                "strategy.set_get",
                token,
                json!({"strategy_set_id": set_id}),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(
            status, 404,
            "tenant {label} reads tenant C's strategy set: {refused}"
        );
    }
}

/// @verify=WVE.4.4
#[test]
fn no_client_tenant_campaign_claimed_live_before_tenant_a_proof() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let read_json = |rel: &str| -> Value {
        let path = root.join(rel);
        let raw = std::fs::read_to_string(&path)
            .unwrap_or_else(|error| panic!("read {}: {error}", path.display()));
        serde_json::from_str(&raw)
            .unwrap_or_else(|error| panic!("parse {}: {error}", path.display()))
    };
    for tenant in ["tenant-b", "tenant-c"] {
        let dir = format!("docs/plans/merqi/M8/{tenant}");
        let manifest = read_json(&format!("{dir}/manifest.json"));
        assert_eq!(
            manifest["status"],
            json!("local-definitions-live-pending"),
            "{tenant} manifest status"
        );
        let pkg = read_json(&format!("{dir}/strategy-set.json"));
        assert_eq!(
            pkg["status"],
            json!("local-definitions-live-pending"),
            "{tenant} strategy-set status"
        );
        assert_eq!(pkg["live_status"]["authoring"], json!("live-pending"));
        assert_eq!(pkg["live_status"]["person_approval"], json!("live-pending"));
        assert_eq!(
            pkg["live_status"]["agent_self_approval"],
            json!("not claimed")
        );
        assert_eq!(pkg["live_status"]["approval_rows_claimed"], json!(false));
        let claims = pkg["claims"].as_array().expect("claims");
        assert!(!claims.is_empty(), "{tenant} has claims");
        for claim in claims {
            assert_eq!(
                claim["approval_status"],
                json!("live-pending"),
                "{tenant} claim {} approval_status",
                claim["id"]
            );
            assert!(
                claim.get("approval_id").is_none_or(Value::is_null),
                "{tenant} claim {} approval_id must be null",
                claim["id"]
            );
            assert!(
                claim.get("approved_by").is_none_or(Value::is_null),
                "{tenant} claim {} approved_by must be null",
                claim["id"]
            );
        }
        assert_eq!(
            pkg["brand_identity"]["approval_status"],
            json!("live-pending")
        );

        let ev = read_json(&format!("{dir}/evidence.json"));
        assert_eq!(
            ev["status"],
            json!("local-definitions-live-pending"),
            "{tenant} evidence status"
        );
        assert_eq!(ev["live_run"]["status"], json!("live-pending"));
        assert_eq!(ev["live_run"]["claimed"], json!(false));
        assert_eq!(
            ev["tenant_boundary"]["shared_data_with_other_tenants"],
            json!(false)
        );
        for act in ev["live_authoring"].as_array().expect("live_authoring") {
            assert_eq!(
                act["status"],
                json!("live-pending"),
                "{tenant} authoring act"
            );
            assert!(
                act["claimed_at"].is_null(),
                "{tenant} claimed_at must be null"
            );
        }
        for approval in ev["person_approvals"]["claims"]
            .as_array()
            .expect("person approvals")
        {
            assert_eq!(approval["status"], json!("live-pending"));
            assert!(
                approval["approval_id"].is_null(),
                "{tenant} approval_id must be null"
            );
            assert!(
                approval["approved_by"].is_null(),
                "{tenant} approved_by must be null"
            );
            assert!(
                approval["approved_at"].is_null(),
                "{tenant} approved_at must be null"
            );
        }
        assert_eq!(
            ev["person_approvals"]["brand_identity"]["status"],
            json!("live-pending")
        );
        assert_eq!(ev["no_agent_self_approval"]["claimed"], json!(false));
    }

    let wave_e =
        std::fs::read_to_string(root.join("docs/plans/merqi/wave-e/client-tenant-campaigns.md"))
            .expect("read client-tenant-campaigns.md");
    for needle in [
        "live_status: live-pending",
        "docs/plans/merqi/M8/tenant-b/",
        "docs/plans/merqi/M8/tenant-c/",
        "scripts/ci/tests/merqi_tenant_bc_content.sh",
        "docs/plans/merqi/M8/tenant-a/README.md",
        "local definitions",
        "#3337",
        "Wave D",
        "owner approval",
        "no live state claimed",
    ] {
        assert!(
            wave_e.contains(needle),
            "client-tenant-campaigns.md must record {needle:?}"
        );
    }
    let lower = wave_e.to_lowercase();
    for forbidden in [
        "claimed: true",
        "live_status: done",
        "live_status: complete",
        "live_status: shipped",
    ] {
        assert!(
            !lower.contains(forbidden),
            "client-tenant-campaigns.md must not claim live state: {forbidden:?}"
        );
    }
}
