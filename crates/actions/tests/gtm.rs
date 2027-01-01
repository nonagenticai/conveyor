//! Wave E.7 (U8) — the GTM engine: plan, cadence, governed loop, campaign and measurement.
//!
//! Source-complete integration tests; runtime execution is pending preflight
//! (`cargo test -p conveyor-actions --test gtm` / the merged `integration` target after
//! `tests/all.rs` declares this module).
//!
//! @verify=WVE.7.1 one GTM loop runs as a governed procedure from an approved strategy set to a
//!                    measured outcome; every step is a real action_invocation row and the loop
//!                    closes publish -> proof with a diagnostics measurement.
//! @verify=WVE.7.2 a campaign created by the engine fails closed without an approved strategy
//!                    set or published course_of_action element, and writes the `realises`
//!                    trace link with the campaign.
//! @verify=WVE.7.3 the engine stops at qualification and handover: one handover record for the
//!                    manual sales process and no sales pipeline step (ruling 26).
//! @verify=WVE.7.4 tenant A (conveyor) runs first and client tenants reuse the same canonical
//!                    `gtm.loop` procedure template seeded in
//!                    `seed/content-produce-procedures.json`; no per-tenant forked procedure
//!                    exists.
//! @verify=WVE.7.5 archived Python marketing/sales/growth are not ported; no runtime dependency
//!                    exists and the engine rebuilds research and claims on conveyor actions.
//! @verify=WVE.7.6 the GTM engine fails closed on unanchored/unapproved anchors and never
//!                    self-approves: it writes no approval row or decision.
//! @verify=WVE.7.7 the cadence is validated by the existing cron parser and a loop step is
//!                    refused unless it names a real, successful, stage-accepted invocation.
//! @verify=WVE.7.8 a measurement records an analyse.* action invocation's provenance (action,
//!                    input hash) and refuses a non-diagnostics invocation or a duplicate.

use crate::support;

use base64::Engine as _;
use conveyor_domain::TenantId;
use serde_json::{Value, json};
use uuid::Uuid;

const TOKEN: &str = "dev:alice";
const GTM_PROCEDURE_KEY: &str = "gtm.loop";
const GTM_PROCEDURE_TITLE: &str = "GTM engine loop";
const GTM_PROCEDURE_DESCRIPTION: &str =
    "Governed strategy-to-proof loop over existing conveyor actions";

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
        .unwrap_or_else(|_| panic!("{field} is not a uuid in {value}"))
}

async fn fixture() -> (support::Pg, support::Seeded, support::Running) {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    conveyor_store::seed::seed_catalogue(&pg.owner, Some("dev-a"))
        .await
        .expect("the full catalogue export");
    let running = support::Running::start(&pg).await;
    (pg, seeded, running)
}

async fn tenant_programme(pg: &support::Pg, seeded: &support::Seeded) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO programme (tenant_id, name, owner_user_id)
         VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(format!("GTM programme {}", Uuid::now_v7().simple()))
    .bind(seeded.user_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert programme")
}

/// A project that can take a campaign: it has an open work package.
async fn tenant_project(
    pg: &support::Pg,
    seeded: &support::Seeded,
    programme_id: Option<Uuid>,
) -> Uuid {
    let project: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name, programme_id)
         VALUES ($1, $2, 'GTM project', $3) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(format!("GTM-{}", Uuid::now_v7().simple()))
    .bind(programme_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert project");
    support::campaign::open_work_package(pg, seeded, project).await;
    project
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
    let mut tx = conveyor_store::begin_scoped(&pg.owner, tenant)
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

async fn crm_board(running: &support::Running) -> (Uuid, Uuid) {
    let (status, created) = running
        .invoke(
            "projects.create",
            TOKEN,
            json!({
                "title": format!("GTM pipeline {}", Uuid::now_v7().simple()),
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
    let board_id = uuid_of(&output(&view)["boards"][0], "id");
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
    let lane = output(&board)["lists"]
        .as_array()
        .expect("lists")
        .iter()
        .find(|row| row["list"]["kind"] == "intake")
        .unwrap_or_else(|| panic!("no intake lane in {board}"));
    let list_id = uuid_of(&lane["list"], "id");
    (board_id, list_id)
}

/// Create a model with one element of `kind`; publish it when `publish` is true.
async fn model_with_element(
    running: &support::Running,
    token: &str,
    kind: &str,
    publish: bool,
    programme_id: Option<Uuid>,
) -> (Uuid, Uuid) {
    let suffix = Uuid::now_v7().simple().to_string();
    let mut create = json!({
        "title": format!("GTM model {suffix}"),
        "language": "archimate",
        "language_version": "3.2"
    });
    if let Some(programme_id) = programme_id {
        create["programme_id"] = json!(programme_id);
    }
    let (status, model) = running
        .invoke("models.create", token, create, None, None, None)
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
                "programme_id": programme_id,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "strategy.set_create: {body}");
    output(&body).clone()
}

async fn publish_strategy_doc(
    running: &support::Running,
    requester: &str,
    approver: &str,
    document_id: &str,
    version: i64,
) {
    let (status, body) = running
        .invoke(
            "approvals.request",
            requester,
            json!({
                "gate": "documents.publish",
                "kind": "gate",
                "description": "Publish the strategy set",
                "target": format!("document/{document_id}"),
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "approvals.request: {body}");
    let approval_id = text(output(&body), "id");
    let (status, body) = running
        .invoke(
            "approvals.decide",
            approver,
            json!({"approval_id": approval_id, "decision": "approve"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "approvals.decide: {body}");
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

async fn publish_gtm_procedure(running: &support::Running, token: &str) -> Uuid {
    let (status, body) = running
        .invoke(
            "procedures.create",
            token,
            json!({
                "key": GTM_PROCEDURE_KEY,
                "title": GTM_PROCEDURE_TITLE,
                "description": GTM_PROCEDURE_DESCRIPTION,
                "acceptance_criteria": [
                    "every step is a real action invocation and the loop closes with a diagnostics measurement"
                ],
                "inspection": {"kind": "checker", "rule": "non_empty"},
                "outputs": ["result"]
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "procedures.create: {body}");
    let id = uuid_of(output(&body), "id");
    let (status, body) = running
        .invoke(
            "procedures.publish",
            token,
            json!({"procedure_id": id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "procedures.publish: {body}");
    id
}

/// The committed canonical `gtm.loop` procedure template from the content-procedure seed.
fn gtm_loop_template() -> Value {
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
            if row["key"] == json!(GTM_PROCEDURE_KEY) {
                rows.push((section, row.clone()));
            }
        }
    }
    assert_eq!(
        rows.len(),
        1,
        "the canonical gtm.loop procedure template appears exactly once in {path}"
    );
    assert_eq!(
        rows[0].0, "procedures",
        "the canonical gtm.loop template lives in the procedures array"
    );
    rows[0].1.clone()
}

/// Compose, approve and publish a source page through the real document actions.
async fn publish_source_document(running: &support::Running, title: &str) -> String {
    let (status, body) = running
        .invoke(
            "documents.compose",
            TOKEN,
            json!({"title": title, "body": format!("# {title}\n\nPublished evidence.\n")}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "documents.compose: {body}");
    let out = output(&body);
    let id = text(out, "id");
    let version = out["version"]
        .as_i64()
        .unwrap_or_else(|| panic!("document version in {body}"));
    support::approve_publish(running, TOKEN, &id).await;
    let (status, published) = running
        .invoke(
            "documents.publish",
            TOKEN,
            json!({"id": id, "publish": true}),
            Some(&format!("\"{version}\"")),
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "documents.publish: {published}");
    id
}

/// Add one claim to a strategy set, citing a published source document.
async fn add_claim(
    running: &support::Running,
    strategy_set_id: Uuid,
    source_id: &str,
    claim_text: &str,
) -> Uuid {
    let (status, body) = running
        .invoke(
            "strategy.claim_add",
            TOKEN,
            json!({
                "strategy_set_id": strategy_set_id,
                "text": claim_text,
                "source_id": source_id,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "strategy.claim_add: {body}");
    uuid_of(output(&body), "id")
}

/// Request a gate and decide it as the tenant's person reviewer.
async fn approve_gate(
    running: &support::Running,
    requester: &str,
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
    let approval_id = uuid_of(output(&body), "id");
    let (status, body) = running
        .invoke(
            "approvals.decide",
            support::REVIEWER,
            json!({"approval_id": approval_id, "decision": "approve"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "approvals.decide {gate}: {body}");
    approval_id
}

async fn latest_invocation_id(pg: &support::Pg, tenant_id: Uuid, action: &str) -> Uuid {
    sqlx::query_scalar(
        "SELECT id FROM action_invocation
          WHERE tenant_id = $1 AND action = $2
          ORDER BY created_at DESC, id DESC
          LIMIT 1",
    )
    .bind(tenant_id)
    .bind(action)
    .fetch_one(&pg.super_pool)
    .await
    .unwrap_or_else(|error| panic!("no action_invocation row for {action}: {error}"))
}

async fn create_stored_document(running: &support::Running, bytes: &[u8]) -> String {
    let (status, body) = running
        .invoke(
            "documents.create",
            TOKEN,
            json!({
                "title": format!("GTM page {}", Uuid::now_v7().simple()),
                "content_type": "text/plain",
                "content_base64": base64::engine::general_purpose::STANDARD.encode(bytes),
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "documents.create: {body}");
    text(output(&body), "id")
}

#[allow(dead_code)]
struct GtmFixture {
    pg: support::Pg,
    seeded: support::Seeded,
    running: support::Running,
    programme_id: Uuid,
    project_id: Uuid,
    strategy_set_id: Uuid,
    strategy_doc_id: String,
    strategy_doc_version: i64,
    coa_model_id: Uuid,
    coa_element_id: Uuid,
    procedure_id: Option<Uuid>,
    board_id: Uuid,
    list_id: Uuid,
}

async fn gtm_fixture(
    publish_strategy: bool,
    publish_coa: bool,
    publish_procedure: bool,
) -> GtmFixture {
    let (pg, seeded, running) = fixture().await;
    let programme_id = tenant_programme(&pg, &seeded).await;
    let project_id = tenant_project(&pg, &seeded, Some(programme_id)).await;
    let set = create_strategy_set(
        &running,
        TOKEN,
        "conveyor",
        "GTM strategy set",
        programme_id,
    )
    .await;
    let strategy_set_id = uuid_of(&set, "id");
    let strategy_doc_id = text(&set, "document_id");
    let strategy_doc_version = set["document_version"]
        .as_i64()
        .unwrap_or_else(|| panic!("document version in {set}"));
    let (coa_model_id, coa_element_id) = model_with_element(
        &running,
        TOKEN,
        "course_of_action",
        publish_coa,
        Some(programme_id),
    )
    .await;
    let procedure_id = if publish_procedure {
        Some(publish_gtm_procedure(&running, TOKEN).await)
    } else {
        None
    };
    publish_campaign_contract(&pg, &seeded).await;
    let (board_id, list_id) = crm_board(&running).await;
    if publish_strategy {
        publish_strategy_doc(
            &running,
            TOKEN,
            support::REVIEWER,
            &strategy_doc_id,
            strategy_doc_version,
        )
        .await;
    }
    GtmFixture {
        pg,
        seeded,
        running,
        programme_id,
        project_id,
        strategy_set_id,
        strategy_doc_id,
        strategy_doc_version,
        coa_model_id,
        coa_element_id,
        procedure_id,
        board_id,
        list_id,
    }
}

#[allow(clippy::too_many_arguments)]
async fn create_plan(
    running: &support::Running,
    token: &str,
    seeded: &support::Seeded,
    programme_id: Uuid,
    project_id: Uuid,
    strategy_set_id: Uuid,
    subject: &str,
    title: &str,
) -> Uuid {
    let (status, body) = running
        .invoke(
            "gtm.plan_create",
            token,
            json!({
                "subject": subject,
                "title": title,
                "strategy_set_id": strategy_set_id,
                "programme_id": programme_id,
                "project_id": project_id,
                "accountable_seat": seeded.user_id,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "gtm.plan_create: {body}");
    uuid_of(output(&body), "id")
}

async fn start_run(
    running: &support::Running,
    token: &str,
    plan_id: Uuid,
    cadence_id: Option<Uuid>,
) -> (Uuid, Option<Uuid>) {
    let input = match cadence_id {
        Some(cadence_id) => json!({"plan_id": plan_id, "cadence_id": cadence_id}),
        None => json!({"plan_id": plan_id}),
    };
    let (status, body) = running
        .invoke("gtm.run_start", token, input, None, None, None)
        .await;
    assert_eq!(status, 201, "gtm.run_start: {body}");
    let run_id = uuid_of(output(&body), "id");
    let governed_run_id = output(&body)["governed_run_id"]
        .as_str()
        .and_then(|raw| Uuid::parse_str(raw).ok());
    (run_id, governed_run_id)
}

/// Invoke an existing action, then record it as a step of the run from the real
/// `action_invocation` row. Returns the invocation id and the action's output document.
async fn invoke_and_record(
    fx: &GtmFixture,
    run_id: Uuid,
    stage: &str,
    action: &str,
    input: Value,
    ref_pair: Option<(&str, Uuid)>,
) -> (Uuid, Value) {
    let (status, body) = fx
        .running
        .invoke(action, TOKEN, input, None, None, None)
        .await;
    assert!(status == 200 || status == 201, "{action}: {status} {body}");
    let action_out = output(&body).clone();
    let invocation_id = latest_invocation_id(&fx.pg, fx.seeded.tenant_id, action).await;
    let mut step_input = json!({
        "gtm_run_id": run_id,
        "stage": stage,
        "action_invocation_id": invocation_id,
    });
    if let Some((kind, id)) = ref_pair {
        step_input["ref_kind"] = json!(kind);
        step_input["ref_id"] = json!(id);
    }
    let (status, body) = fx
        .running
        .invoke("gtm.run_step", TOKEN, step_input, None, None, None)
        .await;
    assert_eq!(status, 201, "gtm.run_step {stage} ({action}): {body}");
    (invocation_id, action_out)
}

struct FullLoop {
    run_id: Uuid,
    governed_run_id: Option<Uuid>,
    campaign_id: Uuid,
    lead_id: Uuid,
    lead_card_id: Uuid,
    handover_id: Option<Uuid>,
    measurement_id: Uuid,
}

async fn run_full_loop(fx: &GtmFixture, subject: &str, handover: bool) -> FullLoop {
    let plan_id = create_plan(
        &fx.running,
        TOKEN,
        &fx.seeded,
        fx.programme_id,
        fx.project_id,
        fx.strategy_set_id,
        subject,
        &format!("{subject} GTM plan"),
    )
    .await;
    let (run_id, governed_run_id) = start_run(&fx.running, TOKEN, plan_id, None).await;

    // strategy
    invoke_and_record(
        fx,
        run_id,
        "strategy",
        "strategy.set_get",
        json!({"strategy_set_id": fx.strategy_set_id}),
        Some(("strategy_set", fx.strategy_set_id)),
    )
    .await;

    // research: a stored page read by the deterministic analyse.site action (no network).
    let document_id_str = create_stored_document(
        &fx.running,
        b"<html><head><title>Conveyor GTM</title></head>\
          <body><h1>Conveyor</h1>\
          <p>The governed GTM loop page for diagnostics.</p></body></html>",
    )
    .await;
    let document_id = Uuid::parse_str(&document_id_str).expect("document uuid");
    invoke_and_record(
        fx,
        run_id,
        "research",
        "analyse.site",
        json!({"document_id": document_id_str, "url": "https://conveyor.test/"}),
        Some(("document", document_id)),
    )
    .await;

    // content plan: the deterministic blog manifest parser.
    invoke_and_record(
        fx,
        run_id,
        "content_plan",
        "blog.manifest_parse",
        json!({"slug": "gtm-loop", "source": "# GTM loop\n\nContent plan placeholder."}),
        None,
    )
    .await;

    // placement: the pure site planner.
    invoke_and_record(
        fx,
        run_id,
        "placement",
        "site.plan",
        json!({
            "site": "conveyor",
            "pages": [{
                "path": "/",
                "sections": [{"kind": "hero", "props": {}}],
                "locales": [{"locale": "en", "title": "Home"}]
            }]
        }),
        None,
    )
    .await;

    // demand: the engine's campaign and its qualified lead.
    let (status, campaign_body) = fx
        .running
        .invoke(
            "gtm.campaign_create",
            TOKEN,
            json!({
                "plan_id": plan_id,
                "gtm_run_id": run_id,
                "name": format!("{subject} GTM campaign"),
                "brief": {"reviewed": true, "objective": "pull demand proof"},
                "accountable_seat": fx.seeded.user_id,
                "course_of_action_element_id": fx.coa_element_id,
                "board_id": fx.board_id,
                "list_id": fx.list_id,
                "lead_name": "GTM lead",
                "lead_email": "gtm-lead@example.test",
                "lead_consent": true,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "gtm.campaign_create: {campaign_body}");
    let campaign_out = output(&campaign_body);
    let campaign_id = uuid_of(campaign_out, "campaign_id");
    let lead_id = uuid_of(campaign_out, "lead_id");
    let lead_card_id = uuid_of(campaign_out, "lead_card_id");
    let campaign_invocation =
        latest_invocation_id(&fx.pg, fx.seeded.tenant_id, "gtm.campaign_create").await;
    let (status, step_body) = fx
        .running
        .invoke(
            "gtm.run_step",
            TOKEN,
            json!({
                "gtm_run_id": run_id,
                "stage": "demand",
                "action_invocation_id": campaign_invocation,
                "ref_kind": "campaign",
                "ref_id": campaign_id,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "run_step demand campaign: {step_body}");
    invoke_and_record(
        fx,
        run_id,
        "demand",
        "lead.qualify",
        json!({
            "card_id": lead_card_id,
            "criteria": [
                {"key": "fit", "weight": 100, "passed": true, "evidence": "fits the ICP"}
            ],
            "threshold": 60
        }),
        Some(("lead_card", lead_card_id)),
    )
    .await;

    let handover_id = if handover {
        let (status, handover_body) = fx
            .running
            .invoke(
                "lead.handover",
                TOKEN,
                json!({
                    "card_id": lead_card_id,
                    "owner_id": fx.seeded.user_id,
                    "note": "manual sales handover",
                }),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 201, "lead.handover: {handover_body}");
        let handover_id = uuid_of(output(&handover_body), "handover_id");
        let handover_invocation =
            latest_invocation_id(&fx.pg, fx.seeded.tenant_id, "lead.handover").await;
        let (status, step_body) = fx
            .running
            .invoke(
                "gtm.run_step",
                TOKEN,
                json!({
                    "gtm_run_id": run_id,
                    "stage": "handover",
                    "action_invocation_id": handover_invocation,
                    "ref_kind": "handover",
                    "ref_id": handover_id,
                }),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 201, "run_step handover: {step_body}");
        Some(handover_id)
    } else {
        None
    };

    // diagnostics: a real analyse.site invocation closes publish -> proof.
    let (diagnostics_invocation, diagnostics_out) = invoke_and_record(
        fx,
        run_id,
        "diagnostics",
        "analyse.site",
        json!({
            "document_id": document_id_str,
            "url": "https://conveyor.test/",
            "intent": "gtm loop measurement",
        }),
        Some(("document", document_id)),
    )
    .await;
    let score = diagnostics_out["scorecard"]["overall_score"].clone();
    let (status, measurement_body) = fx
        .running
        .invoke(
            "gtm.measurement_record",
            TOKEN,
            json!({
                "gtm_run_id": run_id,
                "campaign_id": campaign_id,
                "action_invocation_id": diagnostics_invocation,
                "document_id": document_id,
                "metric": {"overall_score": score},
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "gtm.measurement_record: {measurement_body}");
    let measurement_id = uuid_of(output(&measurement_body), "id");

    let (status, complete_body) = fx
        .running
        .invoke(
            "gtm.run_complete",
            TOKEN,
            json!({"gtm_run_id": run_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "gtm.run_complete: {complete_body}");
    FullLoop {
        run_id,
        governed_run_id,
        campaign_id,
        lead_id,
        lead_card_id,
        handover_id,
        measurement_id,
    }
}

// ── WVE.7.1 ─────────────────────────────────────────────────────────────────────────────

/// @verify=WVE.7.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn gtm_loop_closes_strategy_to_measurement() {
    let fx = gtm_fixture(true, true, true).await;
    let looped = run_full_loop(&fx, "conveyor", false).await;

    let (status, body) = fx
        .running
        .invoke(
            "gtm.run_get",
            TOKEN,
            json!({"gtm_run_id": looped.run_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "gtm.run_get: {body}");
    let run_out = output(&body);
    assert_eq!(run_out["status"], json!("completed"), "{run_out}");
    assert_eq!(run_out["current_stage"], json!("complete"), "{run_out}");
    assert_eq!(run_out["procedure_key"], json!(GTM_PROCEDURE_KEY));
    assert_eq!(run_out["campaign_id"], json!(looped.campaign_id));
    assert_eq!(run_out["governed_run_id"], json!(looped.governed_run_id));

    // Every recorded step is backed by an action_invocation row of the same action and outcome.
    let steps: Vec<(String, String, Uuid)> = sqlx::query_as(
        "SELECT s.stage, s.action, ai.id
           FROM gtm_run_step s
           JOIN action_invocation ai
             ON ai.tenant_id = s.tenant_id AND ai.id = s.action_invocation_id
          WHERE s.tenant_id = $1 AND s.run_id = $2
            AND ai.outcome = 'ok' AND ai.action = s.action
          ORDER BY s.created_at, s.id",
    )
    .bind(fx.seeded.tenant_id)
    .bind(looped.run_id)
    .fetch_all(&fx.pg.super_pool)
    .await
    .expect("join steps to action_invocation rows");
    let total: i64 = sqlx::query_scalar(
        "SELECT count(*)::bigint FROM gtm_run_step WHERE tenant_id = $1 AND run_id = $2",
    )
    .bind(fx.seeded.tenant_id)
    .bind(looped.run_id)
    .fetch_one(&fx.pg.super_pool)
    .await
    .expect("count steps");
    assert_eq!(
        steps.len() as i64,
        total,
        "every step is a real action_invocation row"
    );
    let stages: Vec<&str> = steps.iter().map(|(stage, _, _)| stage.as_str()).collect();
    for required in [
        "strategy",
        "research",
        "content_plan",
        "placement",
        "demand",
        "diagnostics",
    ] {
        assert!(
            stages.contains(&required),
            "the loop records a step in required stage {required}: {stages:?}"
        );
    }

    // The loop closed publish -> proof with a diagnostics measurement tied to the campaign.
    let (measurement_action, measurement_campaign): (String, Uuid) = sqlx::query_as(
        "SELECT action, campaign_id FROM gtm_measurement
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(fx.seeded.tenant_id)
    .bind(looped.measurement_id)
    .fetch_one(&fx.pg.super_pool)
    .await
    .expect("the measurement row");
    assert_eq!(measurement_action, "analyse.site");
    assert_eq!(measurement_campaign, looped.campaign_id);

    // The existing governed run row succeeded inside the same transaction.
    let governed_status: String =
        sqlx::query_scalar("SELECT status FROM run WHERE tenant_id = $1 AND id = $2")
            .bind(fx.seeded.tenant_id)
            .bind(looped.governed_run_id.expect("the governed run id"))
            .fetch_one(&fx.pg.super_pool)
            .await
            .expect("the governed run row");
    assert_eq!(governed_status, "succeeded");

    // The campaign lead and its card exist in the tenant (the engine produced them).
    let lead_rows: i64 = sqlx::query_scalar(
        "SELECT count(*)::bigint FROM lead
          WHERE tenant_id = $1 AND id = $2 AND card_id = $3 AND campaign_id = $4",
    )
    .bind(fx.seeded.tenant_id)
    .bind(looped.lead_id)
    .bind(looped.lead_card_id)
    .bind(looped.campaign_id)
    .fetch_one(&fx.pg.super_pool)
    .await
    .expect("count the campaign lead");
    assert_eq!(lead_rows, 1);
}

// ── WVE.7.2 ─────────────────────────────────────────────────────────────────────────────

/// @verify=WVE.7.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn gtm_campaign_requires_approved_strategy_and_published_coa() {
    let fx = gtm_fixture(true, true, true).await;
    let plan_id = create_plan(
        &fx.running,
        TOKEN,
        &fx.seeded,
        fx.programme_id,
        fx.project_id,
        fx.strategy_set_id,
        "conveyor",
        "Engine plan",
    )
    .await;

    let campaign_input = |coa_element_id: Uuid| {
        json!({
            "plan_id": plan_id,
            "name": "Engine campaign",
            "brief": {"reviewed": true, "objective": "pull demand"},
            "accountable_seat": fx.seeded.user_id,
            "course_of_action_element_id": coa_element_id,
            "board_id": fx.board_id,
            "list_id": fx.list_id,
            "lead_name": "Engine lead",
            "lead_email": "engine-lead@example.test",
            "lead_consent": true,
        })
    };

    let campaigns_before: i64 =
        sqlx::query_scalar("SELECT count(*)::bigint FROM campaign WHERE tenant_id = $1")
            .bind(fx.seeded.tenant_id)
            .fetch_one(&fx.pg.super_pool)
            .await
            .expect("count campaigns");

    // Fails closed while the strategy set is unapproved: a draft claim (even on a published
    // governed document) makes the canonical approval hold false.
    let source_id = publish_source_document(&fx.running, "Campaign claim evidence").await;
    let claim_id = add_claim(
        &fx.running,
        fx.strategy_set_id,
        &source_id,
        "Customers value governed evidence",
    )
    .await;
    let (status, refused) = fx
        .running
        .invoke(
            "gtm.campaign_create",
            TOKEN,
            campaign_input(fx.coa_element_id),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(refused["type"], "strategy_set_unapproved", "{refused}");

    // Approving the claim restores the approved strategy set; use a draft COA model next.
    approve_gate(
        &fx.running,
        TOKEN,
        "strategy.claim.approve",
        format!("strategy_claim/{claim_id}"),
    )
    .await;
    let (_draft_model, draft_coa) = model_with_element(
        &fx.running,
        TOKEN,
        "course_of_action",
        false,
        Some(fx.programme_id),
    )
    .await;
    let (status, refused) = fx
        .running
        .invoke(
            "gtm.campaign_create",
            TOKEN,
            campaign_input(draft_coa),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(refused["errors"][0]["code"], "unpublished", "{refused}");

    // The shipped campaign.create refuses the same draft COA element.
    let (status, refused) = fx
        .running
        .invoke(
            "campaign.create",
            TOKEN,
            json!({
                "name": "Shipped campaign with draft COA",
                "brief": {"reviewed": true, "objective": "pull demand"},
                "accountable_seat": fx.seeded.user_id,
                "strategy_set_id": fx.strategy_set_id,
                "course_of_action_element_id": draft_coa,
                "programme_id": fx.programme_id,
                "project_id": fx.project_id,
                "board_id": fx.board_id,
                "list_id": fx.list_id,
                "lead_name": "Shipped lead",
                "lead_email": "shipped-lead@example.test",
                "lead_consent": true,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(refused["errors"][0]["code"], "unpublished", "{refused}");

    // MSP-3: everything else is in order, but the plan's project has no open work package.
    let set_work_packages = async |status: &str| {
        sqlx::query("UPDATE wbs_node SET status = $3 WHERE tenant_id = $1 AND project_id = $2")
            .bind(fx.seeded.tenant_id)
            .bind(fx.project_id)
            .bind(status)
            .execute(&fx.pg.super_pool)
            .await
            .expect("set the work package status");
    };
    set_work_packages("cancelled").await;
    let (status, refused) = fx
        .running
        .invoke(
            "gtm.campaign_create",
            TOKEN,
            campaign_input(fx.coa_element_id),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(
        refused["errors"][0]["code"], "campaign_project_without_work_package",
        "{refused}"
    );
    assert_eq!(refused["errors"][0]["field"], "plan_id", "{refused}");
    set_work_packages("open").await;

    let campaigns_after_refusals: i64 =
        sqlx::query_scalar("SELECT count(*)::bigint FROM campaign WHERE tenant_id = $1")
            .bind(fx.seeded.tenant_id)
            .fetch_one(&fx.pg.super_pool)
            .await
            .expect("count campaigns");
    assert_eq!(
        campaigns_after_refusals, campaigns_before,
        "every refusal writes no campaign row"
    );

    // With both an approved strategy set and the published COA the engine campaign lands.
    let (status, created) = fx
        .running
        .invoke(
            "gtm.campaign_create",
            TOKEN,
            campaign_input(fx.coa_element_id),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "gtm.campaign_create: {created}");
    let created_out = output(&created);
    let campaign_id = uuid_of(created_out, "campaign_id");
    let trace_link_id = uuid_of(created_out, "realises_trace_link_id");
    assert!(trace_link_id != Uuid::nil());

    let trace_link: i64 = sqlx::query_scalar(
        "SELECT count(*)::bigint FROM trace_link
          WHERE tenant_id = $1 AND id = $2
            AND from_type = 'campaign' AND from_id = $3
            AND to_type = 'model_element' AND to_id = $4
            AND kind = 'realises'",
    )
    .bind(fx.seeded.tenant_id)
    .bind(trace_link_id)
    .bind(campaign_id)
    .bind(fx.coa_element_id)
    .fetch_one(&fx.pg.super_pool)
    .await
    .expect("count the realises trace link");
    assert_eq!(
        trace_link, 1,
        "the realises trace link accompanies the campaign"
    );

    let anchors: (Option<Uuid>, Option<Uuid>, Option<Uuid>) = sqlx::query_as(
        "SELECT strategy_set_id, programme_id, project_id
           FROM campaign WHERE tenant_id = $1 AND id = $2",
    )
    .bind(fx.seeded.tenant_id)
    .bind(campaign_id)
    .fetch_one(&fx.pg.super_pool)
    .await
    .expect("campaign anchors");
    assert_eq!(
        anchors,
        (
            Some(fx.strategy_set_id),
            Some(fx.programme_id),
            Some(fx.project_id)
        )
    );
    let lead_campaign: Option<Uuid> =
        sqlx::query_scalar("SELECT campaign_id FROM lead WHERE tenant_id = $1 AND id = $2")
            .bind(fx.seeded.tenant_id)
            .bind(uuid_of(created_out, "lead_id"))
            .fetch_one(&fx.pg.super_pool)
            .await
            .expect("the campaign lead row");
    assert_eq!(lead_campaign, Some(campaign_id));
}

// ── WVE.7.3 ─────────────────────────────────────────────────────────────────────────────

/// @verify=WVE.7.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn gtm_handover_stops_at_manual_sales() {
    let fx = gtm_fixture(true, true, true).await;
    let looped = run_full_loop(&fx, "conveyor", true).await;
    let handover_id = looped.handover_id.expect("the loop recorded a handover");

    let handovers: i64 = sqlx::query_scalar(
        "SELECT count(*)::bigint FROM lead_handover
          WHERE tenant_id = $1 AND card_id = $2 AND id = $3
            AND owner_id = $4 AND band = 'qualified'",
    )
    .bind(fx.seeded.tenant_id)
    .bind(looped.lead_card_id)
    .bind(handover_id)
    .bind(fx.seeded.user_id)
    .fetch_one(&fx.pg.super_pool)
    .await
    .expect("count lead_handover");
    assert_eq!(
        handovers, 1,
        "one handover record for the manual sales process"
    );

    // Ruling 26: no sales pipeline transition exists for the lead, and the engine's stage map
    // accepts no sales.* action.
    let transitions: i64 = sqlx::query_scalar(
        "SELECT count(*)::bigint FROM sales_transition
          WHERE tenant_id = $1 AND card_id = $2",
    )
    .bind(fx.seeded.tenant_id)
    .bind(looped.lead_card_id)
    .fetch_one(&fx.pg.super_pool)
    .await
    .expect("count sales_transition");
    assert_eq!(
        transitions, 0,
        "the engine stops at handover; no sales pipeline step"
    );
    assert!(!conveyor_actions::gtm::stage_accepts_action(
        "demand",
        "sales.advance"
    ));
    assert!(!conveyor_actions::gtm::stage_accepts_action(
        "handover",
        "sales.approve"
    ));
    assert!(conveyor_actions::gtm::stage_accepts_action(
        "handover",
        "lead.handover"
    ));
}

// ── WVE.7.4 ─────────────────────────────────────────────────────────────────────────────

/// @verify=WVE.7.4
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn tenant_a_first_and_client_tenant_reuses_procedure() {
    // Tenant A (conveyor, dev-a) runs first.
    let fx = gtm_fixture(true, true, true).await;
    let plan_a = create_plan(
        &fx.running,
        TOKEN,
        &fx.seeded,
        fx.programme_id,
        fx.project_id,
        fx.strategy_set_id,
        "conveyor",
        "Tenant A GTM plan",
    )
    .await;
    let (run_a, _governed_a) = start_run(&fx.running, TOKEN, plan_a, None).await;
    let (status, run_a_body) = fx
        .running
        .invoke(
            "gtm.run_get",
            TOKEN,
            json!({"gtm_run_id": run_a}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{run_a_body}");
    assert_eq!(
        output(&run_a_body)["procedure_key"],
        json!(GTM_PROCEDURE_KEY),
        "tenant A pins the canonical gtm.loop procedure"
    );
    let procedure_a = uuid_of(output(&run_a_body), "procedure_id");

    // Client tenant (dev-b) reuses the same canonical procedure key and template; procedures are
    // tenant-scoped under RLS, so each tenant materialises its own row (no per-tenant fork).
    let bob = support::seed(&fx.pg, "dev-b", "bob", "Bob").await;
    add_member(&fx.pg, bob.tenant_id, "carol", "Carol").await;
    let programme_b = tenant_programme(&fx.pg, &bob).await;
    let project_b = tenant_project(&fx.pg, &bob, Some(programme_b)).await;
    let set_b = create_strategy_set(
        &fx.running,
        "dev:bob",
        "commonpractice",
        "Commonpractice strategy set",
        programme_b,
    )
    .await;
    let set_b_id = uuid_of(&set_b, "id");
    let set_b_doc = text(&set_b, "document_id");
    let set_b_version = set_b["document_version"]
        .as_i64()
        .expect("set_b document version");
    publish_strategy_doc(
        &fx.running,
        "dev:bob",
        "dev:carol",
        &set_b_doc,
        set_b_version,
    )
    .await;
    let procedure_b = publish_gtm_procedure(&fx.running, "dev:bob").await;
    let run_b_response = fx
        .running
        .invoke(
            "gtm.plan_create",
            "dev:bob",
            json!({
                "subject": "commonpractice",
                "title": "Client tenant GTM plan",
                "strategy_set_id": set_b_id,
                "programme_id": programme_b,
                "project_id": project_b,
                "accountable_seat": bob.user_id,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(
        run_b_response.0, 201,
        "client plan_create: {}",
        run_b_response.1
    );
    let plan_b = uuid_of(output(&run_b_response.1), "id");
    let (status, started_b) = fx
        .running
        .invoke(
            "gtm.run_start",
            "dev:bob",
            json!({"plan_id": plan_b}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "client run_start: {started_b}");
    assert_eq!(
        output(&started_b)["procedure_key"],
        json!(GTM_PROCEDURE_KEY),
        "client tenant reuses the same gtm.loop procedure key"
    );
    let (status, fetched_b) = fx
        .running
        .invoke(
            "gtm.run_get",
            "dev:bob",
            json!({"gtm_run_id": uuid_of(output(&started_b), "id")}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{fetched_b}");
    let procedure_b_pinned = uuid_of(output(&fetched_b), "procedure_id");
    assert_eq!(procedure_b_pinned, procedure_b);

    // Each tenant materialises its own RLS-scoped procedure row from the same canonical key and
    // template source (no per-tenant forked procedure or tenant-specific template).
    let template_sql = "SELECT key, title, description, acceptance_criteria, inspection, outputs
                          FROM procedure WHERE tenant_id = $1 AND id = $2";
    let template_a: (String, String, String, Value, Value, Value) = sqlx::query_as(template_sql)
        .bind(fx.seeded.tenant_id)
        .bind(procedure_a)
        .fetch_one(&fx.pg.super_pool)
        .await
        .expect("tenant A procedure row");
    let template_b: (String, String, String, Value, Value, Value) = sqlx::query_as(template_sql)
        .bind(bob.tenant_id)
        .bind(procedure_b)
        .fetch_one(&fx.pg.super_pool)
        .await
        .expect("client tenant procedure row");
    assert_eq!(
        template_a, template_b,
        "client tenants reuse the same gtm.loop procedure key and template source"
    );
    assert_eq!(template_a.0, GTM_PROCEDURE_KEY);
    assert_eq!(template_a.1, GTM_PROCEDURE_TITLE);
    assert_eq!(template_a.2, GTM_PROCEDURE_DESCRIPTION);

    // Tenant A's run came first.
    let times: (chrono::DateTime<chrono::Utc>, chrono::DateTime<chrono::Utc>) = sqlx::query_as(
        "SELECT (SELECT created_at FROM gtm_run WHERE tenant_id = $1 AND id = $2),
                (SELECT created_at FROM gtm_run WHERE tenant_id = $3 AND id = $4)",
    )
    .bind(fx.seeded.tenant_id)
    .bind(run_a)
    .bind(bob.tenant_id)
    .bind(uuid_of(output(&started_b), "id"))
    .fetch_one(&fx.pg.super_pool)
    .await
    .expect("run timestamps");
    assert!(
        times.0 <= times.1,
        "tenant A's run precedes the client tenant's run"
    );

    // Tenant isolation: dev-b cannot read tenant A's plan.
    let (status, refused) = fx
        .running
        .invoke(
            "gtm.plan_get",
            "dev:bob",
            json!({"plan_id": plan_a}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 404, "{refused}");
}

/// @verify=WVE.7.4
#[test]
fn gtm_loop_procedure_template_is_seeded_in_the_content_seed() {
    let template = gtm_loop_template();
    assert_eq!(template["title"], json!(GTM_PROCEDURE_TITLE));
    assert_eq!(template["description"], json!(GTM_PROCEDURE_DESCRIPTION));
    let steps = template["steps"]
        .as_array()
        .expect("the seeded gtm.loop template has steps");
    assert_eq!(
        steps.len(),
        conveyor_actions::gtm::GTM_STAGES.len(),
        "the seeded template carries one step for each canonical GTM stage"
    );
    let registry = conveyor_actions::registry::registry();
    for (index, stage) in conveyor_actions::gtm::GTM_STAGES.iter().enumerate() {
        let step = &steps[index];
        assert_eq!(
            step["stage"],
            json!(*stage),
            "step {} carries its canonical stage: {step}",
            index + 1
        );
        let action = step["action"]
            .as_str()
            .unwrap_or_else(|| panic!("step {} action in {step}", index + 1));
        assert!(
            registry.get(action).is_some(),
            "the seeded gtm.loop template names a registered action: {action}"
        );
        assert!(
            conveyor_actions::gtm::stage_accepts_action(stage, action),
            "the {stage} stage accepts the seeded action {action}"
        );
        assert!(
            !action.contains("sales."),
            "the seeded gtm.loop template has no sales action: {action}"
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
    assert!(
        !steps.iter().any(|step| step["stage"] == json!("sales")),
        "no sales stage exists in the seeded gtm.loop template (ruling 26)"
    );
}

/// @verify=WVE.7.4
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn seeded_gtm_loop_template_publishes_for_a_tenant() {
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
    let template = gtm_loop_template();
    let mut tx = conveyor_store::begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scope the seeded gtm.loop check");
    let sop =
        conveyor_store::procedure::published_by_key_tx(&mut tx, seeded.tenant, GTM_PROCEDURE_KEY)
            .await
            .expect("resolve the published gtm.loop SOP")
            .expect("the seeded gtm.loop SOP is published");
    assert_eq!(sop.status, "published");
    assert_eq!(sop.key, GTM_PROCEDURE_KEY);
    assert_eq!(sop.title, text(&template, "title"));
    let process =
        conveyor_store::process::published_by_key_tx(&mut tx, seeded.tenant, GTM_PROCEDURE_KEY)
            .await
            .expect("resolve the published gtm.loop process")
            .expect("the seeded gtm.loop process is published");
    assert_eq!(process.status, "published");
    let steps = conveyor_store::process::list_steps_tx(&mut tx, seeded.tenant, process.id)
        .await
        .expect("list the seeded gtm.loop process steps");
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
        "the seeded gtm.loop process carries the template steps in order"
    );
    assert!(
        steps.iter().all(|step| step.procedure_id.is_some()),
        "every seeded gtm.loop step binds a published SOP"
    );
    tx.commit().await.expect("commit the seeded gtm.loop check");
}

// ── WVE.7.5 ─────────────────────────────────────────────────────────────────────────────

/// @verify=WVE.7.5
#[test]
fn gtm_engine_has_no_python_marketing_port_dependency() {
    let source = include_str!("../src/gtm.rs");
    let lower = source.to_lowercase();
    for forbidden in [
        "python",
        "merqi_site",
        "archived_python",
        "growth_application",
    ] {
        assert!(
            !lower.contains(forbidden),
            "the GTM engine must not depend on {forbidden}"
        );
    }
    // Research and claims are rebuilt on existing conveyor actions.
    assert!(source.contains("research."));
    assert!(source.contains("webscraper."));
    assert!(source.contains("strategy.set_get"));
    assert!(source.contains("strategy.claim_use"));
    assert!(conveyor_actions::gtm::stage_accepts_action(
        "research",
        "research.web_capture"
    ));
    assert!(conveyor_actions::gtm::stage_accepts_action(
        "strategy",
        "strategy.claim_use"
    ));
    assert!(!conveyor_actions::gtm::stage_accepts_action(
        "research",
        "python.grow"
    ));
}

// ── WVE.7.6 ─────────────────────────────────────────────────────────────────────────────

/// @verify=WVE.7.6
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn gtm_fails_closed_and_never_self_approves() {
    let fx = gtm_fixture(false, true, false).await;

    // An unanchored strategy set is refused by plan_create.
    let (status, unanchored_set) = fx
        .running
        .invoke(
            "strategy.set_create",
            TOKEN,
            json!({"subject": "conveyor", "title": "Unanchored set"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{unanchored_set}");
    let (status, refused) = fx
        .running
        .invoke(
            "gtm.plan_create",
            TOKEN,
            json!({
                "subject": "conveyor",
                "title": "Unanchored plan",
                "strategy_set_id": uuid_of(output(&unanchored_set), "id"),
                "programme_id": fx.programme_id,
                "project_id": fx.project_id,
                "accountable_seat": fx.seeded.user_id,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(refused["errors"][0]["code"], "unanchored", "{refused}");

    // A project outside the named programme is refused.
    let other_programme = tenant_programme(&fx.pg, &fx.seeded).await;
    let other_project = tenant_project(&fx.pg, &fx.seeded, Some(other_programme)).await;
    let (status, refused) = fx
        .running
        .invoke(
            "gtm.plan_create",
            TOKEN,
            json!({
                "subject": "conveyor",
                "title": "Mismatched anchors",
                "strategy_set_id": fx.strategy_set_id,
                "programme_id": fx.programme_id,
                "project_id": other_project,
                "accountable_seat": fx.seeded.user_id,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(refused["errors"][0]["code"], "anchor_mismatch", "{refused}");

    // An unapproved strategy set is refused by plan_create before any row is written.
    let plans_before: i64 =
        sqlx::query_scalar("SELECT count(*)::bigint FROM gtm_plan WHERE tenant_id = $1")
            .bind(fx.seeded.tenant_id)
            .fetch_one(&fx.pg.super_pool)
            .await
            .expect("count gtm_plan");
    let (status, refused) = fx
        .running
        .invoke(
            "gtm.plan_create",
            TOKEN,
            json!({
                "subject": "conveyor",
                "title": "Unapproved strategy plan",
                "strategy_set_id": fx.strategy_set_id,
                "programme_id": fx.programme_id,
                "project_id": fx.project_id,
                "accountable_seat": fx.seeded.user_id,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(refused["type"], "strategy_set_unapproved", "{refused}");
    let plans_after: i64 =
        sqlx::query_scalar("SELECT count(*)::bigint FROM gtm_plan WHERE tenant_id = $1")
            .bind(fx.seeded.tenant_id)
            .fetch_one(&fx.pg.super_pool)
            .await
            .expect("count gtm_plan");
    assert_eq!(
        plans_after, plans_before,
        "an unapproved strategy set writes no gtm_plan row"
    );

    publish_strategy_doc(
        &fx.running,
        TOKEN,
        support::REVIEWER,
        &fx.strategy_doc_id,
        fx.strategy_doc_version,
    )
    .await;
    let plan_id = create_plan(
        &fx.running,
        TOKEN,
        &fx.seeded,
        fx.programme_id,
        fx.project_id,
        fx.strategy_set_id,
        "conveyor",
        "Fail-closed plan",
    )
    .await;

    // A draft claim makes the set unapproved again: run_start is refused before any row is
    // written (no gtm_run and no governed run).
    let source_id = publish_source_document(&fx.running, "Fail-closed claim evidence").await;
    let claim_id = add_claim(
        &fx.running,
        fx.strategy_set_id,
        &source_id,
        "Customers value evidence",
    )
    .await;
    let gtm_runs_before: i64 =
        sqlx::query_scalar("SELECT count(*)::bigint FROM gtm_run WHERE tenant_id = $1")
            .bind(fx.seeded.tenant_id)
            .fetch_one(&fx.pg.super_pool)
            .await
            .expect("count gtm_run");
    let governed_runs_before: i64 =
        sqlx::query_scalar("SELECT count(*)::bigint FROM run WHERE tenant_id = $1")
            .bind(fx.seeded.tenant_id)
            .fetch_one(&fx.pg.super_pool)
            .await
            .expect("count run");
    let (status, refused) = fx
        .running
        .invoke(
            "gtm.run_start",
            TOKEN,
            json!({"plan_id": plan_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(refused["type"], "strategy_set_unapproved", "{refused}");
    let gtm_runs_after: i64 =
        sqlx::query_scalar("SELECT count(*)::bigint FROM gtm_run WHERE tenant_id = $1")
            .bind(fx.seeded.tenant_id)
            .fetch_one(&fx.pg.super_pool)
            .await
            .expect("count gtm_run");
    let governed_runs_after: i64 =
        sqlx::query_scalar("SELECT count(*)::bigint FROM run WHERE tenant_id = $1")
            .bind(fx.seeded.tenant_id)
            .fetch_one(&fx.pg.super_pool)
            .await
            .expect("count run");
    assert_eq!(
        gtm_runs_after, gtm_runs_before,
        "an unapproved strategy set writes no gtm_run row"
    );
    assert_eq!(
        governed_runs_after, governed_runs_before,
        "an unapproved strategy set writes no governed run row"
    );

    // Approving the claim restores the approved set.
    approve_gate(
        &fx.running,
        TOKEN,
        "strategy.claim.approve",
        format!("strategy_claim/{claim_id}"),
    )
    .await;

    // With the strategy approved but no published gtm.loop procedure, run_start fails closed.
    let (status, refused) = fx
        .running
        .invoke(
            "gtm.run_start",
            TOKEN,
            json!({"plan_id": plan_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(refused["type"], "gtm_procedure_missing", "{refused}");

    let approvals_before: i64 =
        sqlx::query_scalar("SELECT count(*)::bigint FROM approval WHERE tenant_id = $1")
            .bind(fx.seeded.tenant_id)
            .fetch_one(&fx.pg.super_pool)
            .await
            .expect("count approval");
    let decisions_before: i64 =
        sqlx::query_scalar("SELECT count(*)::bigint FROM approval_decision WHERE tenant_id = $1")
            .bind(fx.seeded.tenant_id)
            .fetch_one(&fx.pg.super_pool)
            .await
            .expect("count approval_decision");

    let _procedure = publish_gtm_procedure(&fx.running, TOKEN).await;
    let (run_id, _governed) = start_run(&fx.running, TOKEN, plan_id, None).await;
    let (status, cadence_body) = fx
        .running
        .invoke(
            "gtm.cadence_set",
            TOKEN,
            json!({"plan_id": plan_id, "cron": "0 9 * * 1"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "gtm.cadence_set: {cadence_body}");
    let (status, _step) = fx
        .running
        .invoke(
            "gtm.run_step",
            TOKEN,
            json!({
                "gtm_run_id": run_id,
                "stage": "strategy",
                "action_invocation_id": latest_invocation_id(
                    &fx.pg,
                    fx.seeded.tenant_id,
                    "gtm.run_start"
                )
                .await,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(
        status, 422,
        "a gtm.run_start invocation is not a strategy step"
    );

    let approvals_after: i64 =
        sqlx::query_scalar("SELECT count(*)::bigint FROM approval WHERE tenant_id = $1")
            .bind(fx.seeded.tenant_id)
            .fetch_one(&fx.pg.super_pool)
            .await
            .expect("count approval");
    let decisions_after: i64 =
        sqlx::query_scalar("SELECT count(*)::bigint FROM approval_decision WHERE tenant_id = $1")
            .bind(fx.seeded.tenant_id)
            .fetch_one(&fx.pg.super_pool)
            .await
            .expect("count approval_decision");
    assert_eq!(
        approvals_before, approvals_after,
        "the GTM engine writes no approval row (no self-approval)"
    );
    assert_eq!(
        decisions_before, decisions_after,
        "the GTM engine writes no approval decision (no self-approval)"
    );
}

/// @verify=WVE.7.6
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn gtm_strategy_approval_holds_require_canonical_proof() {
    let fx = gtm_fixture(true, true, true).await;
    let source_id = publish_source_document(&fx.running, "Claim evidence").await;
    let claim_id = add_claim(
        &fx.running,
        fx.strategy_set_id,
        &source_id,
        "Customers value evidence",
    )
    .await;
    let plan_input = |subject: &str, title: &str| {
        json!({
            "subject": subject,
            "title": title,
            "strategy_set_id": fx.strategy_set_id,
            "programme_id": fx.programme_id,
            "project_id": fx.project_id,
            "accountable_seat": fx.seeded.user_id,
        })
    };

    // A draft claim makes the set unapproved: plan_create refuses before writing any plan row.
    let plans_before: i64 =
        sqlx::query_scalar("SELECT count(*)::bigint FROM gtm_plan WHERE tenant_id = $1")
            .bind(fx.seeded.tenant_id)
            .fetch_one(&fx.pg.super_pool)
            .await
            .expect("count gtm_plan");
    let (status, refused) = fx
        .running
        .invoke(
            "gtm.plan_create",
            TOKEN,
            plan_input("conveyor-approval-holds", "Draft claim plan"),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(refused["type"], "strategy_set_unapproved", "{refused}");
    let plans_after: i64 =
        sqlx::query_scalar("SELECT count(*)::bigint FROM gtm_plan WHERE tenant_id = $1")
            .bind(fx.seeded.tenant_id)
            .fetch_one(&fx.pg.super_pool)
            .await
            .expect("count gtm_plan");
    assert_eq!(
        plans_after, plans_before,
        "an unapproved strategy set writes no gtm_plan row"
    );

    // Approving the claim restores the approved set; the same subject now creates a plan.
    let claim_approval = approve_gate(
        &fx.running,
        TOKEN,
        "strategy.claim.approve",
        format!("strategy_claim/{claim_id}"),
    )
    .await;
    let (status, created) = fx
        .running
        .invoke(
            "gtm.plan_create",
            TOKEN,
            plan_input("conveyor-approval-holds", "Approved claim plan"),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");

    // Canonical approval holds: an approved_version that no longer matches the claim version is
    // refused.
    sqlx::query(
        "UPDATE strategy_claim
            SET approved_version = version + 1
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(fx.seeded.tenant_id)
    .bind(claim_id)
    .execute(&fx.pg.super_pool)
    .await
    .expect("drift the claim approved_version");
    let (status, refused) = fx
        .running
        .invoke(
            "gtm.plan_create",
            TOKEN,
            plan_input("conveyor-claim-version-drift", "Claim version drift plan"),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(refused["type"], "strategy_set_unapproved", "{refused}");
    sqlx::query(
        "UPDATE strategy_claim
            SET approved_version = version
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(fx.seeded.tenant_id)
    .bind(claim_id)
    .execute(&fx.pg.super_pool)
    .await
    .expect("restore the claim approved_version");

    // Canonical approval holds: an approval whose target no longer names this claim is refused.
    sqlx::query(
        "UPDATE approval
            SET meta = jsonb_set(meta, '{target}', to_jsonb($3::text))
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(fx.seeded.tenant_id)
    .bind(claim_approval)
    .bind(format!("strategy_claim/{}", Uuid::now_v7()))
    .execute(&fx.pg.super_pool)
    .await
    .expect("drift the claim approval target");
    let (status, refused) = fx
        .running
        .invoke(
            "gtm.plan_create",
            TOKEN,
            plan_input("conveyor-claim-target-drift", "Claim target drift plan"),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(refused["type"], "strategy_set_unapproved", "{refused}");
    sqlx::query(
        "UPDATE approval
            SET meta = jsonb_set(meta, '{target}', to_jsonb($3::text))
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(fx.seeded.tenant_id)
    .bind(claim_approval)
    .bind(format!("strategy_claim/{claim_id}"))
    .execute(&fx.pg.super_pool)
    .await
    .expect("restore the claim approval target");

    // Brand identity: a draft identity makes the set unapproved; approving it restores the set.
    let brand_facts = json!({
        "palette": ["#0b3d2e", "#f4f1e8"],
        "typography": ["Inter"],
        "voice": {"required_terms": ["evidence"], "forbidden_terms": ["hype"]}
    });
    let (status, identity_created) = fx
        .running
        .invoke(
            "strategy.brand_identity_set",
            TOKEN,
            json!({
                "strategy_set_id": fx.strategy_set_id,
                "name": "Conveyor",
                "voice": {"tone": "direct"},
                "visuals": {"logo": "conveyor-mark"},
                "narrative": "Governed delivery for owner-led product companies.",
                "perceived_value_index": {"candidate": true, "score": 0.72},
                "brand_facts": brand_facts,
                "brand_facts_provenance": {
                    "source": "caller",
                    "note": "recorded by the caller"
                }
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(
        status, 201,
        "strategy.brand_identity_set: {identity_created}"
    );
    let identity_id = uuid_of(output(&identity_created), "id");
    let (status, refused) = fx
        .running
        .invoke(
            "gtm.plan_create",
            TOKEN,
            plan_input("conveyor-identity-draft", "Identity draft plan"),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(refused["type"], "strategy_set_unapproved", "{refused}");
    let identity_approval = approve_gate(
        &fx.running,
        TOKEN,
        "strategy.brand_identity.approve",
        format!("strategy_brand_identity/{identity_id}"),
    )
    .await;
    let (status, created) = fx
        .running
        .invoke(
            "gtm.plan_create",
            TOKEN,
            plan_input("conveyor-identity-draft", "Identity approved plan"),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");

    // Canonical identity approval holds: approved_version and target must match.
    sqlx::query(
        "UPDATE strategy_brand_identity
            SET approved_version = version + 1
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(fx.seeded.tenant_id)
    .bind(identity_id)
    .execute(&fx.pg.super_pool)
    .await
    .expect("drift the identity approved_version");
    let (status, refused) = fx
        .running
        .invoke(
            "gtm.plan_create",
            TOKEN,
            plan_input(
                "conveyor-identity-version-drift",
                "Identity version drift plan",
            ),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(refused["type"], "strategy_set_unapproved", "{refused}");
    sqlx::query(
        "UPDATE strategy_brand_identity
            SET approved_version = version
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(fx.seeded.tenant_id)
    .bind(identity_id)
    .execute(&fx.pg.super_pool)
    .await
    .expect("restore the identity approved_version");
    sqlx::query(
        "UPDATE approval
            SET meta = jsonb_set(meta, '{target}', to_jsonb($3::text))
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(fx.seeded.tenant_id)
    .bind(identity_approval)
    .bind(format!("strategy_brand_identity/{}", Uuid::now_v7()))
    .execute(&fx.pg.super_pool)
    .await
    .expect("drift the identity approval target");
    let (status, refused) = fx
        .running
        .invoke(
            "gtm.plan_create",
            TOKEN,
            plan_input(
                "conveyor-identity-target-drift",
                "Identity target drift plan",
            ),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(refused["type"], "strategy_set_unapproved", "{refused}");
    sqlx::query(
        "UPDATE approval
            SET meta = jsonb_set(meta, '{target}', to_jsonb($3::text))
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(fx.seeded.tenant_id)
    .bind(identity_approval)
    .bind(format!("strategy_brand_identity/{identity_id}"))
    .execute(&fx.pg.super_pool)
    .await
    .expect("restore the identity approval target");

    // Canonical claim holds: an unpublished source document makes the claim unusable.
    sqlx::query(
        "UPDATE document
            SET status = 'rejected', published_at = NULL
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(fx.seeded.tenant_id)
    .bind(Uuid::parse_str(&source_id).expect("source document uuid"))
    .execute(&fx.pg.super_pool)
    .await
    .expect("unpublish the claim source document");
    let (status, refused) = fx
        .running
        .invoke(
            "gtm.plan_create",
            TOKEN,
            plan_input("conveyor-source-unpublished", "Unpublished source plan"),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(refused["type"], "strategy_set_unapproved", "{refused}");

    // Restoring the source document restores the approved set.
    sqlx::query(
        "UPDATE document
            SET status = 'active', published_at = now()
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(fx.seeded.tenant_id)
    .bind(Uuid::parse_str(&source_id).expect("source document uuid"))
    .execute(&fx.pg.super_pool)
    .await
    .expect("republish the claim source document");
    let (status, created) = fx
        .running
        .invoke(
            "gtm.plan_create",
            TOKEN,
            plan_input("conveyor-source-unpublished", "Republished source plan"),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
}

// ── WVE.7.7 ─────────────────────────────────────────────────────────────────────────────

/// @verify=WVE.7.7
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn gtm_cadence_and_step_are_governed() {
    let fx = gtm_fixture(true, true, true).await;
    let plan_id = create_plan(
        &fx.running,
        TOKEN,
        &fx.seeded,
        fx.programme_id,
        fx.project_id,
        fx.strategy_set_id,
        "conveyor",
        "Cadence plan",
    )
    .await;

    let (status, refused) = fx
        .running
        .invoke(
            "gtm.cadence_set",
            TOKEN,
            json!({"plan_id": plan_id, "cron": "not a cron"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(refused["errors"][0]["code"], "invalid_value", "{refused}");

    let (status, cadence_body) = fx
        .running
        .invoke(
            "gtm.cadence_set",
            TOKEN,
            json!({"plan_id": plan_id, "name": "weekly", "cron": "0 9 * * 1"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "gtm.cadence_set: {cadence_body}");
    let cadence_id = uuid_of(output(&cadence_body), "id");
    assert!(output(&cadence_body)["next_run_at"].is_string());
    let (status, fetched) = fx
        .running
        .invoke(
            "gtm.cadence_get",
            TOKEN,
            json!({"cadence_id": cadence_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{fetched}");
    assert_eq!(output(&fetched)["cron"], json!("0 9 * * 1"));

    let (run_id, governed_run_id) = start_run(&fx.running, TOKEN, plan_id, Some(cadence_id)).await;
    assert!(
        governed_run_id.is_some(),
        "run_start creates the governed run row"
    );
    let (status, cadence_after) = fx
        .running
        .invoke(
            "gtm.cadence_get",
            TOKEN,
            json!({"cadence_id": cadence_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{cadence_after}");
    assert!(
        output(&cadence_after)["last_run_at"].is_string(),
        "starting a run from a cadence records last_run_at: {cadence_after}"
    );

    // A strategy step must be proven by the real strategy.set_get invocation.
    let (status, strategy_body) = fx
        .running
        .invoke(
            "strategy.set_get",
            TOKEN,
            json!({"strategy_set_id": fx.strategy_set_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{strategy_body}");
    let strategy_invocation =
        latest_invocation_id(&fx.pg, fx.seeded.tenant_id, "strategy.set_get").await;

    // The first step must be strategy; research first is out of order.
    let (status, refused) = fx
        .running
        .invoke(
            "gtm.run_step",
            TOKEN,
            json!({
                "gtm_run_id": run_id,
                "stage": "research",
                "action_invocation_id": strategy_invocation,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(refused["type"], "stage_out_of_order", "{refused}");

    let (status, step_body) = fx
        .running
        .invoke(
            "gtm.run_step",
            TOKEN,
            json!({
                "gtm_run_id": run_id,
                "stage": "strategy",
                "action_invocation_id": strategy_invocation,
                "ref_kind": "strategy_set",
                "ref_id": fx.strategy_set_id,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "gtm.run_step: {step_body}");
    let (status, refused) = fx
        .running
        .invoke(
            "gtm.run_step",
            TOKEN,
            json!({
                "gtm_run_id": run_id,
                "stage": "strategy",
                "action_invocation_id": strategy_invocation,
                "ref_kind": "strategy_set",
                "ref_id": fx.strategy_set_id,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(refused["type"], "gtm_step_exists", "{refused}");

    // A refused invocation is not a step.
    let (status, refused_call) = fx
        .running
        .invoke(
            "strategy.set_get",
            TOKEN,
            json!({"strategy_set_id": Uuid::now_v7()}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 404, "{refused_call}");
    let refused_invocation: Uuid = sqlx::query_scalar(
        "SELECT id FROM action_invocation
          WHERE tenant_id = $1 AND action = 'strategy.set_get' AND outcome = 'refused'
          ORDER BY created_at DESC, id DESC LIMIT 1",
    )
    .bind(fx.seeded.tenant_id)
    .fetch_one(&fx.pg.super_pool)
    .await
    .expect("the refused invocation row");
    let (status, refused) = fx
        .running
        .invoke(
            "gtm.run_step",
            TOKEN,
            json!({
                "gtm_run_id": run_id,
                "stage": "research",
                "action_invocation_id": refused_invocation,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(refused["type"], "action_invocation_failed", "{refused}");

    // The stage map refuses a mismatched action and there is no sales stage.
    let (status, refused) = fx
        .running
        .invoke(
            "gtm.run_step",
            TOKEN,
            json!({
                "gtm_run_id": run_id,
                "stage": "handover",
                "action_invocation_id": strategy_invocation,
            }),
            None,
            None,
            None,
        )
        .await;
    assert!(status == 422, "{refused}");
    let (status, refused) = fx
        .running
        .invoke(
            "gtm.run_step",
            TOKEN,
            json!({
                "gtm_run_id": run_id,
                "stage": "sales",
                "action_invocation_id": strategy_invocation,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(refused["errors"][0]["code"], "invalid_value", "{refused}");
}

// ── WVE.7.8 ─────────────────────────────────────────────────────────────────────────────

/// @verify=WVE.7.8
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn gtm_measurement_requires_analyse_invocation_provenance() {
    let fx = gtm_fixture(true, true, true).await;
    let plan_id = create_plan(
        &fx.running,
        TOKEN,
        &fx.seeded,
        fx.programme_id,
        fx.project_id,
        fx.strategy_set_id,
        "conveyor",
        "Measurement plan",
    )
    .await;
    let (run_id, _governed) = start_run(&fx.running, TOKEN, plan_id, None).await;
    let (status, campaign_body) = fx
        .running
        .invoke(
            "gtm.campaign_create",
            TOKEN,
            json!({
                "plan_id": plan_id,
                "gtm_run_id": run_id,
                "name": "Measurement campaign",
                "brief": {"reviewed": true, "objective": "measure"},
                "accountable_seat": fx.seeded.user_id,
                "course_of_action_element_id": fx.coa_element_id,
                "board_id": fx.board_id,
                "list_id": fx.list_id,
                "lead_name": "Measured lead",
                "lead_email": "measured-lead@example.test",
                "lead_consent": true,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "gtm.campaign_create: {campaign_body}");
    let campaign_id = uuid_of(output(&campaign_body), "campaign_id");

    // A non-diagnostics invocation is refused.
    let (status, plan_body) = fx
        .running
        .invoke(
            "site.plan",
            TOKEN,
            json!({
                "site": "conveyor",
                "pages": [{
                    "path": "/",
                    "sections": [{"kind": "hero", "props": {}}],
                    "locales": [{"locale": "en", "title": "Home"}]
                }]
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{plan_body}");
    let plan_invocation = latest_invocation_id(&fx.pg, fx.seeded.tenant_id, "site.plan").await;
    let (status, refused) = fx
        .running
        .invoke(
            "gtm.measurement_record",
            TOKEN,
            json!({
                "gtm_run_id": run_id,
                "campaign_id": campaign_id,
                "action_invocation_id": plan_invocation,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(refused["type"], "measurement_not_diagnostics", "{refused}");

    // A real analyse.site invocation over a stored page: provenance is read from the row.
    let document_id_str = create_stored_document(
        &fx.running,
        b"<html><head><title>Measured</title></head><body><h1>Measured</h1></body></html>",
    )
    .await;
    let (status, report_body) = fx
        .running
        .invoke(
            "analyse.site",
            TOKEN,
            json!({"document_id": document_id_str, "url": "https://conveyor.test/"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "analyse.site: {report_body}");
    let score = output(&report_body)["scorecard"]["overall_score"].clone();
    let diagnostics_invocation =
        latest_invocation_id(&fx.pg, fx.seeded.tenant_id, "analyse.site").await;
    let stored_hash: String = sqlx::query_scalar(
        "SELECT input_hash FROM action_invocation WHERE tenant_id = $1 AND id = $2",
    )
    .bind(fx.seeded.tenant_id)
    .bind(diagnostics_invocation)
    .fetch_one(&fx.pg.super_pool)
    .await
    .expect("the invocation input hash");

    // A campaign outside the run's anchors is refused.
    let (status, refused) = fx
        .running
        .invoke(
            "gtm.measurement_record",
            TOKEN,
            json!({
                "gtm_run_id": run_id,
                "campaign_id": Uuid::now_v7(),
                "action_invocation_id": diagnostics_invocation,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 404, "{refused}");

    let (status, recorded) = fx
        .running
        .invoke(
            "gtm.measurement_record",
            TOKEN,
            json!({
                "gtm_run_id": run_id,
                "campaign_id": campaign_id,
                "action_invocation_id": diagnostics_invocation,
                "document_id": document_id_str,
                "metric": {"overall_score": score},
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "gtm.measurement_record: {recorded}");
    let out = output(&recorded);
    assert_eq!(out["action"], json!("analyse.site"));
    assert_eq!(out["outcome"], json!("ok"));
    assert_eq!(out["input_hash"], json!(stored_hash));
    assert_eq!(out["campaign_id"], json!(campaign_id));

    let (status, refused) = fx
        .running
        .invoke(
            "gtm.measurement_record",
            TOKEN,
            json!({
                "gtm_run_id": run_id,
                "campaign_id": campaign_id,
                "action_invocation_id": diagnostics_invocation,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(refused["type"], "gtm_measurement_exists", "{refused}");

    // One measurement per action invocation per tenant: the same invocation cannot be measured
    // again on a later run of the same plan.
    let (status, failed) = fx
        .running
        .invoke(
            "gtm.run_fail",
            TOKEN,
            json!({
                "gtm_run_id": run_id,
                "error_class": "test_reset",
                "error_message": "end the first run before the cross-run duplicate check",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "gtm.run_fail: {failed}");
    let (second_run, _second_governed) = start_run(&fx.running, TOKEN, plan_id, None).await;
    let (status, refused) = fx
        .running
        .invoke(
            "gtm.measurement_record",
            TOKEN,
            json!({
                "gtm_run_id": second_run,
                "campaign_id": campaign_id,
                "action_invocation_id": diagnostics_invocation,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(refused["type"], "gtm_measurement_exists", "{refused}");
}

/// `gtm.run_step_list` / `gtm.run_step_get` and `gtm.measurement_list` /
/// `gtm.measurement_get` read the tenant's recorded steps and measurements, refuse unknown
/// input fields, and never expose another tenant's rows.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn gtm_step_and_measurement_reads_are_paged_scoped_and_closed() {
    let fx = gtm_fixture(true, true, true).await;
    let looped = run_full_loop(&fx, "conveyor", false).await;
    let _seed_b = support::seed(&fx.pg, "dev-b", "bob", "Bob").await;

    let (status, body) = fx
        .running
        .invoke(
            "gtm.run_step_list",
            TOKEN,
            json!({"gtm_run_id": looped.run_id, "limit": 2}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "gtm.run_step_list: {body}");
    let page = output(&body);
    let items = page["items"].as_array().expect("items");
    assert_eq!(items.len(), 2, "{page}");
    assert!(page["next_cursor"].is_string(), "{page}");
    let step_id = uuid_of(&items[0], "id");
    assert_eq!(items[0]["run_id"], json!(looped.run_id), "{page}");
    assert_eq!(items[0]["outcome"], json!("ok"), "{page}");

    let (status, fetched) = fx
        .running
        .invoke(
            "gtm.run_step_get",
            TOKEN,
            json!({"run_step_id": step_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "gtm.run_step_get: {fetched}");
    assert_eq!(output(&fetched)["id"], json!(step_id), "{fetched}");
    assert_eq!(
        output(&fetched)["run_id"],
        json!(looped.run_id),
        "{fetched}"
    );

    let (status, refused) = fx
        .running
        .invoke(
            "gtm.run_step_get",
            TOKEN,
            json!({"run_step_id": Uuid::now_v7()}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 404, "{refused}");

    // Across runs: the unfiltered page includes the run's steps.
    let (status, all_body) = fx
        .running
        .invoke(
            "gtm.run_step_list",
            TOKEN,
            json!({"limit": 100}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "gtm.run_step_list all: {all_body}");
    assert!(
        output(&all_body)["items"]
            .as_array()
            .is_some_and(|rows| rows.iter().any(|row| row["id"] == json!(step_id))),
        "{all_body}"
    );

    // Closed input.
    let (status, refused) = fx
        .running
        .invoke(
            "gtm.run_step_list",
            TOKEN,
            json!({"stage": "research"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");

    // Tenant isolation: tenant B lists nothing and cannot get tenant A's step.
    let (status, foreign) = fx
        .running
        .invoke("gtm.run_step_list", "dev:bob", json!({}), None, None, None)
        .await;
    assert_eq!(status, 200, "tenant B run_step_list: {foreign}");
    assert_eq!(output(&foreign)["items"], json!([]), "{foreign}");
    let (status, refused) = fx
        .running
        .invoke(
            "gtm.run_step_get",
            "dev:bob",
            json!({"run_step_id": step_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 404, "{refused}");

    // Measurements for one run reuse the run's recorded rows.
    let (status, measured) = fx
        .running
        .invoke(
            "gtm.measurement_list",
            TOKEN,
            json!({"gtm_run_id": looped.run_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "gtm.measurement_list: {measured}");
    let measurements = output(&measured)["items"].as_array().expect("items");
    assert_eq!(measurements.len(), 1, "{measured}");
    assert_eq!(
        measurements[0]["id"],
        json!(looped.measurement_id),
        "{measured}"
    );
    assert_eq!(
        measurements[0]["campaign_id"],
        json!(looped.campaign_id),
        "{measured}"
    );
    assert_eq!(
        measurements[0]["action"],
        json!("analyse.site"),
        "{measured}"
    );
    assert_eq!(measurements[0]["outcome"], json!("ok"), "{measured}");

    // Tenant-wide list without a run filter.
    let (status, all_measured) = fx
        .running
        .invoke(
            "gtm.measurement_list",
            TOKEN,
            json!({"limit": 50}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "gtm.measurement_list all: {all_measured}");
    assert!(
        output(&all_measured)["items"]
            .as_array()
            .is_some_and(|rows| rows
                .iter()
                .any(|row| row["id"] == json!(looped.measurement_id))),
        "{all_measured}"
    );

    let (status, got_measurement) = fx
        .running
        .invoke(
            "gtm.measurement_get",
            TOKEN,
            json!({"measurement_id": looped.measurement_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "gtm.measurement_get: {got_measurement}");
    assert_eq!(
        output(&got_measurement)["id"],
        json!(looped.measurement_id),
        "{got_measurement}"
    );
    assert_eq!(
        output(&got_measurement)["campaign_id"],
        json!(looped.campaign_id),
        "{got_measurement}"
    );

    let (status, refused) = fx
        .running
        .invoke(
            "gtm.measurement_get",
            TOKEN,
            json!({"measurement_id": Uuid::now_v7()}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 404, "{refused}");

    // Closed input refuses an invented member.
    let (status, refused) = fx
        .running
        .invoke(
            "gtm.measurement_get",
            TOKEN,
            json!({"measurement_id": looped.measurement_id, "metric": {}}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");

    let (status, foreign) = fx
        .running
        .invoke(
            "gtm.measurement_list",
            "dev:bob",
            json!({}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "tenant B measurement_list: {foreign}");
    assert_eq!(output(&foreign)["items"], json!([]), "{foreign}");
    let (status, refused) = fx
        .running
        .invoke(
            "gtm.measurement_get",
            "dev:bob",
            json!({"measurement_id": looped.measurement_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 404, "{refused}");
}

/// A withdrawal on the card of a go-to-market lead stops its sequence and any message about it.
///
/// @verify=LEADOPP.14
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_withdrawal_on_a_gtm_lead_stops_contact() {
    async fn call(fx: &GtmFixture, action: &str, input: Value) -> (u16, Value) {
        fx.running
            .invoke(action, TOKEN, input, None, None, None)
            .await
    }
    async fn done(fx: &GtmFixture, action: &str, input: Value) -> Value {
        let (status, body) = call(fx, action, input).await;
        assert!((200..300).contains(&status), "{action}: {body}");
        output(&body).clone()
    }
    let fx = gtm_fixture(true, true, false).await;
    let plan = create_plan(
        &fx.running,
        TOKEN,
        &fx.seeded,
        fx.programme_id,
        fx.project_id,
        fx.strategy_set_id,
        "conveyor",
        "Withdrawal plan",
    )
    .await;
    let campaign = json!({
        "plan_id": plan,
        "name": "Withdrawal campaign",
        "brief": {"reviewed": true, "objective": "pull demand proof"},
        "accountable_seat": fx.seeded.user_id,
        "course_of_action_element_id": fx.coa_element_id,
        "board_id": fx.board_id,
        "list_id": fx.list_id,
        "lead_name": "GTM lead",
        "lead_email": "gtm-lead@example.test",
        "lead_consent": true,
    });
    let card = uuid_of(
        &done(&fx, "gtm.campaign_create", campaign).await,
        "lead_card_id",
    );
    let sequence = uuid_of(
        &done(&fx, "sequence.create", json!({"name": "GTM nurture"})).await,
        "id",
    );
    let step = json!({
        "sequence_id": sequence, "step_kind": "action", "action_name": "tenants.get",
        "step_input": {},
    });
    done(&fx, "sequence.add_step", step).await;
    let active = json!({"sequence_id": sequence, "status": "active"});
    done(&fx, "sequence.status", active).await;
    let enroll = json!({"sequence_id": sequence, "card_id": card});
    let enrollment = uuid_of(&done(&fx, "sequence.enroll", enroll).await, "id");
    let field: Uuid = sqlx::query_scalar(
        "SELECT id FROM custom_field WHERE board_id = $1 AND name = 'consent_to_contact'",
    )
    .bind(fx.board_id)
    .fetch_one(&fx.pg.super_pool)
    .await
    .expect("the consent field");

    let run = json!({"enrollment_id": enrollment});
    let message = json!({
        "recipients": [fx.seeded.user_id], "channel_kind": "web", "body": "Call this lead",
        "lead_card_id": card,
    });
    let consent =
        |given: bool| json!({"card_id": card, "custom_field_id": field, "content": given});
    done(&fx, "custom_fields.set_value", consent(false)).await;
    for (action, input, code) in [
        ("sequence.run_step", &run, "lead_consent_required"),
        ("messages.send", &message, "lead_not_consented"),
    ] {
        let (_, refused) = call(&fx, action, input.clone()).await;
        assert_eq!(refused["type"], json!(code), "{action}: {refused}");
    }
    done(&fx, "custom_fields.set_value", consent(true)).await;
    done(&fx, "messages.send", message).await;
    done(&fx, "sequence.run_step", run).await;
}
