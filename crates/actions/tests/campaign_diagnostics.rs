//! WP-M5 — C2 campaign-scoped diagnostics: local, measured, provenance-pinned.
//!
//! Source-complete integration tests; runtime execution is pending preflight
//! (`cargo test -p conveyor-actions --test campaign_diagnostics`).
//!
//! @verify=CDIAG.1 `campaign.diagnose` records one append-only diagnostic for a campaign over
//!                 its real lead/qualification/handover rows and a successful `analyse.*`
//!                 invocation's pinned provenance (action, input_hash), reads it back through
//!                 `campaign.diagnostics_get|list`, refuses a duplicate invocation, and the
//!                 database refuses UPDATE/DELETE on the record.
//! @verify=CDIAG.2 `campaign.diagnose` fails closed before writing any row when the invocation is
//!                 missing, foreign-tenant, failed or not `analyse.*`, when the invocation
//!                 predates the campaign, or when the campaign is absent/foreign; the read
//!                 actions refuse foreign campaigns/diagnostics and the composite tenant FKs
//!                 refuse cross-tenant ids even with RLS bypassed.
//! @verify=CDIAG.3 every measure is a deterministic read-time count over the campaign's recorded
//!                 rows (changing only the provenance invocation yields the same counts), the
//!                 input schema carries only `campaign_id` and `analyse_action_invocation_id`
//!                 (no caller metric/summary; unknown fields are refused), and the diagnostic
//!                 table carries ENABLE + FORCE RLS.

mod support;

use base64::Engine as _;
use chrono::{DateTime, Utc};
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

async fn crm_board(running: &support::Running) -> (String, String) {
    let (status, created) = running
        .invoke(
            "projects.create",
            TOKEN,
            json!({
                "title": format!("Diagnostics pipeline {}", Uuid::now_v7().simple()),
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
    let lane = output(&board)["lists"]
        .as_array()
        .expect("lists")
        .iter()
        .find(|row| row["list"]["kind"] == "intake")
        .unwrap_or_else(|| panic!("no intake lane in {board}"));
    (board_id, text(&lane["list"], "id"))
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

struct CampaignAnchors {
    programme_id: Uuid,
    project_id: Uuid,
    strategy_set_id: Uuid,
    course_of_action_element_id: Uuid,
}

async fn campaign_anchors(
    pg: &support::Pg,
    running: &support::Running,
    seeded: &support::Seeded,
) -> CampaignAnchors {
    let suffix = Uuid::now_v7().simple().to_string();
    let programme_id: Uuid = sqlx::query_scalar(
        "INSERT INTO programme (tenant_id, name, owner_user_id)
         VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(format!("Diagnostics programme {suffix}"))
    .bind(seeded.user_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("campaign programme");
    let project_id: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name, programme_id)
         VALUES ($1, $2, 'Diagnostics project', $3) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(format!("CDIAG-{}", &suffix[..8]))
    .bind(programme_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("campaign project");
    let (status, set) = running
        .invoke(
            "strategy.set_create",
            TOKEN,
            json!({
                "subject": "conveyor",
                "title": format!("Diagnostics strategy set {suffix}"),
                "programme_id": programme_id
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "strategy.set_create: {set}");
    let strategy_set_id = Uuid::parse_str(&text(output(&set), "id")).expect("strategy set id");
    let (status, model) = running
        .invoke(
            "models.create",
            TOKEN,
            json!({
                "title": format!("Diagnostics COA model {suffix}"),
                "language": "archimate",
                "language_version": "3.2"
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "models.create: {model}");
    let model_id = text(output(&model), "id");
    let model_version = output(&model)["version"]
        .as_i64()
        .unwrap_or_else(|| panic!("model version in {model}"));
    let (status, element) = running
        .invoke(
            "model_elements.create",
            TOKEN,
            json!({
                "model_id": model_id,
                "kind": "course_of_action",
                "name": format!("COA {suffix}")
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "model_elements.create: {element}");
    let course_of_action_element_id =
        Uuid::parse_str(&text(output(&element), "id")).expect("course-of-action element id");
    let (status, published) = running
        .invoke(
            "models.publish",
            TOKEN,
            json!({"id": model_id}),
            Some(&format!("\"{model_version}\"")),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "models.publish: {published}");
    CampaignAnchors {
        programme_id,
        project_id,
        strategy_set_id,
        course_of_action_element_id,
    }
}

async fn create_campaign(
    running: &support::Running,
    seeded: &support::Seeded,
    board_id: &str,
    list_id: &str,
    anchors: &CampaignAnchors,
    name: &str,
) -> (String, String) {
    let (status, created) = running
        .invoke(
            "campaign.create",
            TOKEN,
            json!({
                "name": name,
                "brief": {"reviewed": true, "objective": "campaign diagnostics"},
                "accountable_seat": seeded.user_id,
                "strategy_set_id": anchors.strategy_set_id,
                "course_of_action_element_id": anchors.course_of_action_element_id,
                "programme_id": anchors.programme_id,
                "project_id": anchors.project_id,
                "board_id": board_id,
                "list_id": list_id,
                "lead_name": "First campaign lead",
                "lead_email": "first-lead@example.test",
                "lead_consent": true
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "campaign.create: {created}");
    (
        text(output(&created), "campaign_id"),
        text(output(&created), "lead_card_id"),
    )
}

async fn create_stored_document(running: &support::Running, bytes: &[u8]) -> String {
    let (status, body) = running
        .invoke(
            "documents.create",
            TOKEN,
            json!({
                "title": format!("Diagnostics page {}", Uuid::now_v7().simple()),
                "content_type": "text/html",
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

async fn latest_invocation_id(pg: &support::Pg, tenant_id: Uuid, action: &str) -> Uuid {
    sqlx::query_scalar(
        "SELECT id FROM action_invocation
          WHERE tenant_id = $1 AND action = $2 AND outcome = 'ok'
          ORDER BY created_at DESC, id DESC
          LIMIT 1",
    )
    .bind(tenant_id)
    .bind(action)
    .fetch_one(&pg.super_pool)
    .await
    .unwrap_or_else(|error| panic!("no ok action_invocation row for {action}: {error}"))
}

async fn analyse_and_invocation(
    pg: &support::Pg,
    running: &support::Running,
    tenant_id: Uuid,
) -> Uuid {
    let document_id = create_stored_document(
        running,
        b"<html><head><title>Campaign page</title></head><body><h1>Campaign page</h1></body></html>",
    )
    .await;
    let (status, report) = running
        .invoke(
            "analyse.site",
            TOKEN,
            json!({"document_id": document_id, "url": "https://conveyor.test/campaign"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "analyse.site: {report}");
    latest_invocation_id(pg, tenant_id, "analyse.site").await
}

async fn count(pg: &support::Pg, tenant: Uuid, sql: &str) -> i64 {
    sqlx::query_scalar(sqlx::AssertSqlSafe(sql.to_owned()))
        .bind(tenant)
        .fetch_one(&pg.super_pool)
        .await
        .expect("count rows")
}

async fn assert_no_diagnostic_rows(pg: &support::Pg, tenant: Uuid) {
    assert_eq!(
        count(
            pg,
            tenant,
            "SELECT count(*)::bigint FROM campaign_diagnostic WHERE tenant_id = $1"
        )
        .await,
        0,
        "a refused diagnosis writes no diagnostic row"
    );
}

fn sqlstate(error: &sqlx::Error) -> Option<String> {
    error
        .as_database_error()
        .and_then(|database| database.code())
        .map(|code| code.into_owned())
}

#[derive(Clone, Debug, sqlx::FromRow)]
struct StoredDiagnostic {
    campaign_id: Uuid,
    analyse_action_invocation_id: Option<Uuid>,
    action: String,
    input_hash: String,
    outcome: String,
    period_start: DateTime<Utc>,
    period_end: DateTime<Utc>,
    leads_count: i64,
    consented_count: i64,
    qualified_count: i64,
    handovers_count: i64,
    conversions: i64,
    inference_calls: i64,
    cost_usd: f64,
    measures: Value,
    summary: String,
}

/// @verify=CDIAG.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_diagnostic_records_measured_campaign_facts_and_reads_back() {
    let (pg, running, seeded) = fixture().await;
    let (board_id, intake_id) = crm_board(&running).await;
    publish_campaign_contract(&pg, &seeded).await;
    let anchors = campaign_anchors(&pg, &running, &seeded).await;
    let (campaign_id, _lead_card_id) = create_campaign(
        &running,
        &seeded,
        &board_id,
        &intake_id,
        &anchors,
        "Diagnosed campaign",
    )
    .await;
    let campaign_uuid = Uuid::parse_str(&campaign_id).expect("campaign id");

    // Second campaign lead: qualified through lead.qualify and handed over.
    let (status, intake) = running
        .invoke(
            "lead.intake",
            TOKEN,
            json!({
                "name": "Qualified handover lead",
                "email": "qualified@example.test",
                "board_id": board_id,
                "list_id": intake_id,
                "campaign_id": campaign_id,
                "accountable_seat": seeded.user_id,
                "consent_to_contact": true,
                "source": "diagnostics-test",
                "qualification": {}
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "lead.intake: {intake}");
    let card_id = text(output(&intake), "card_id");
    let (status, qualified) = running
        .invoke(
            "lead.qualify",
            TOKEN,
            json!({
                "card_id": card_id,
                "criteria": [
                    {"key": "budget", "weight": 100, "passed": true, "evidence": "budget confirmed"}
                ],
                "threshold": 60
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "lead.qualify: {qualified}");
    let (status, handed) = running
        .invoke(
            "lead.handover",
            TOKEN,
            json!({
                "card_id": card_id,
                "owner_id": seeded.user_id,
                "note": "manual sales handover"
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "lead.handover: {handed}");

    let invocation_id = analyse_and_invocation(&pg, &running, seeded.tenant_id).await;
    let (status, created) = running
        .invoke(
            "campaign.diagnose",
            TOKEN,
            json!({
                "campaign_id": campaign_id,
                "analyse_action_invocation_id": invocation_id
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "campaign.diagnose: {created}");
    let out = output(&created);
    let diagnostic_id = text(out, "id");
    assert_eq!(out["campaign_id"], json!(campaign_id));
    assert_eq!(
        out["analyse_action_invocation_id"],
        json!(invocation_id.to_string())
    );
    assert_eq!(out["action"], json!("analyse.site"));
    assert_eq!(out["outcome"], json!("ok"));
    assert_eq!(out["leads_count"], json!(2));
    assert_eq!(out["consented_count"], json!(2));
    assert_eq!(out["qualified_count"], json!(1));
    assert_eq!(out["handovers_count"], json!(1));
    assert_eq!(out["conversions"], json!(0));
    assert_eq!(out["inference_calls"], json!(0));
    assert_eq!(out["cost_usd"].as_f64(), Some(0.0));

    let stored_invocation_hash: String = sqlx::query_scalar(
        "SELECT input_hash FROM action_invocation WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(invocation_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the invocation row");
    assert_eq!(out["input_hash"], json!(stored_invocation_hash));
    let summary = out["summary"]
        .as_str()
        .unwrap_or_else(|| panic!("summary is a string in {out}"));
    assert!(summary.contains("leads_count=2"), "{summary}");
    assert!(summary.contains("qualified_count=1"), "{summary}");
    assert!(summary.contains("handovers_count=1"), "{summary}");
    assert!(summary.contains("analyse.site"), "{summary}");
    assert!(summary.contains(&stored_invocation_hash), "{summary}");
    let measures = out["measures"]
        .as_object()
        .unwrap_or_else(|| panic!("measures is an object in {out}"));
    assert_eq!(measures.get("leads_count"), Some(&json!(2)));
    assert_eq!(measures.get("handovers_count"), Some(&json!(1)));
    assert_eq!(measures.get("conversions"), Some(&json!(0)));
    assert_eq!(
        measures
            .get("provenance")
            .and_then(|value| value.get("input_hash")),
        Some(&json!(stored_invocation_hash))
    );

    let stored = sqlx::query_as::<_, StoredDiagnostic>(
        "SELECT campaign_id, analyse_action_invocation_id, action, input_hash, outcome,
                period_start, period_end, leads_count, consented_count, qualified_count,
                handovers_count, conversions, inference_calls,
                cost_usd::double precision AS cost_usd, measures, summary
           FROM campaign_diagnostic
          WHERE tenant_id = $1 AND campaign_id = $2 AND id = $3",
    )
    .bind(seeded.tenant_id)
    .bind(campaign_uuid)
    .bind(Uuid::parse_str(&diagnostic_id).expect("diagnostic id"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("the stored diagnostic row");
    assert_eq!(stored.campaign_id, campaign_uuid);
    assert_eq!(stored.analyse_action_invocation_id, Some(invocation_id));
    assert_eq!(stored.action, "analyse.site");
    assert_eq!(stored.input_hash, stored_invocation_hash);
    assert_eq!(stored.outcome, "ok");
    assert_eq!(stored.leads_count, 2);
    assert_eq!(stored.consented_count, 2);
    assert_eq!(stored.qualified_count, 1);
    assert_eq!(stored.handovers_count, 1);
    assert_eq!(stored.conversions, 0);
    assert_eq!(stored.inference_calls, 0);
    assert_eq!(stored.cost_usd, 0.0);
    assert_eq!(stored.measures, out["measures"]);
    assert_eq!(stored.summary, summary);
    let campaign_created: DateTime<Utc> =
        sqlx::query_scalar("SELECT created_at FROM campaign WHERE tenant_id = $1 AND id = $2")
            .bind(seeded.tenant_id)
            .bind(campaign_uuid)
            .fetch_one(&pg.super_pool)
            .await
            .expect("campaign created_at");
    assert_eq!(stored.period_start, campaign_created);
    let invocation_created: DateTime<Utc> = sqlx::query_scalar(
        "SELECT created_at FROM action_invocation WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(invocation_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("invocation created_at");
    assert_eq!(stored.period_end, invocation_created);
    let db_leads: i64 = sqlx::query_scalar(
        "SELECT count(*)::bigint FROM lead WHERE tenant_id = $1 AND campaign_id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(campaign_uuid)
    .fetch_one(&pg.super_pool)
    .await
    .expect("campaign lead count");
    assert_eq!(stored.leads_count, db_leads);
    assert_eq!(db_leads, 2);

    // Read back through both read actions.
    let (status, fetched) = running
        .invoke(
            "campaign.diagnostics_get",
            TOKEN,
            json!({"campaign_id": campaign_id, "diagnostic_id": diagnostic_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "campaign.diagnostics_get: {fetched}");
    assert_eq!(output(&fetched)["id"], json!(diagnostic_id));
    assert_eq!(output(&fetched)["measures"], out["measures"]);
    let (status, listed) = running
        .invoke(
            "campaign.diagnostics_list",
            TOKEN,
            json!({"campaign_id": campaign_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "campaign.diagnostics_list: {listed}");
    let items = output(&listed)["items"].as_array().expect("items");
    assert_eq!(items.len(), 1, "{listed}");
    assert_eq!(items[0]["id"], json!(diagnostic_id));

    // One diagnostic per invocation per tenant.
    let (status, refused) = running
        .invoke(
            "campaign.diagnose",
            TOKEN,
            json!({
                "campaign_id": campaign_id,
                "analyse_action_invocation_id": invocation_id
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(
        refused["type"],
        json!("campaign_diagnostic_exists"),
        "{refused}"
    );
    assert_eq!(
        count(
            &pg,
            seeded.tenant_id,
            "SELECT count(*)::bigint FROM campaign_diagnostic WHERE tenant_id = $1"
        )
        .await,
        1
    );

    // Append-only in the database: an UPDATE and a DELETE both fail.
    let update = sqlx::query(
        "UPDATE campaign_diagnostic SET summary = 'rewritten'
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(&diagnostic_id).expect("diagnostic id"))
    .execute(&pg.super_pool)
    .await;
    assert_eq!(
        update.as_ref().err().and_then(sqlstate).as_deref(),
        Some("23514"),
        "an append-only diagnostic update is refused: {update:?}"
    );
    let delete = sqlx::query("DELETE FROM campaign_diagnostic WHERE tenant_id = $1 AND id = $2")
        .bind(seeded.tenant_id)
        .bind(Uuid::parse_str(&diagnostic_id).expect("diagnostic id"))
        .execute(&pg.super_pool)
        .await;
    assert_eq!(
        delete.as_ref().err().and_then(sqlstate).as_deref(),
        Some("23514"),
        "an append-only diagnostic delete is refused: {delete:?}"
    );
}

/// @verify=CDIAG.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_diagnostic_fails_closed_on_bad_provenance_or_foreign_rows() {
    let (pg, running, seeded) = fixture().await;
    let (board_id, intake_id) = crm_board(&running).await;
    publish_campaign_contract(&pg, &seeded).await;
    let anchors = campaign_anchors(&pg, &running, &seeded).await;
    let (campaign_id, _lead_card_id) = create_campaign(
        &running,
        &seeded,
        &board_id,
        &intake_id,
        &anchors,
        "Refused diagnostics campaign",
    )
    .await;
    let campaign_uuid = Uuid::parse_str(&campaign_id).expect("campaign id");
    let invocation_id = analyse_and_invocation(&pg, &running, seeded.tenant_id).await;

    // Missing invocation: 409 action_invocation_missing.
    let (status, refused) = running
        .invoke(
            "campaign.diagnose",
            TOKEN,
            json!({
                "campaign_id": campaign_id,
                "analyse_action_invocation_id": Uuid::now_v7()
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(
        refused["type"],
        json!("action_invocation_missing"),
        "{refused}"
    );
    assert_no_diagnostic_rows(&pg, seeded.tenant_id).await;

    // Non-analyse invocation: 422 diagnostic_not_analyse (the campaign.create row is real and ok).
    let non_analyse: Uuid = sqlx::query_scalar(
        "SELECT id FROM action_invocation
          WHERE tenant_id = $1 AND action = 'campaign.create' AND outcome = 'ok'
          ORDER BY created_at DESC, id DESC LIMIT 1",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the campaign.create invocation");
    let (status, refused) = running
        .invoke(
            "campaign.diagnose",
            TOKEN,
            json!({
                "campaign_id": campaign_id,
                "analyse_action_invocation_id": non_analyse
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(
        refused["type"],
        json!("diagnostic_not_analyse"),
        "{refused}"
    );
    assert_no_diagnostic_rows(&pg, seeded.tenant_id).await;

    // Failed invocation: 409 action_invocation_failed.
    let (status, not_found) = running
        .invoke(
            "campaign.get",
            TOKEN,
            json!({"campaign_id": Uuid::now_v7()}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 404, "{not_found}");
    let refused_invocation: Uuid = sqlx::query_scalar(
        "SELECT id FROM action_invocation
          WHERE tenant_id = $1 AND action = 'campaign.get' AND outcome = 'refused'
          ORDER BY created_at DESC, id DESC LIMIT 1",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the refused invocation row");
    let (status, refused) = running
        .invoke(
            "campaign.diagnose",
            TOKEN,
            json!({
                "campaign_id": campaign_id,
                "analyse_action_invocation_id": refused_invocation
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(
        refused["type"],
        json!("action_invocation_failed"),
        "{refused}"
    );
    assert_no_diagnostic_rows(&pg, seeded.tenant_id).await;

    // Invocation recorded before the campaign: no measured window.
    let campaign_created: DateTime<Utc> =
        sqlx::query_scalar("SELECT created_at FROM campaign WHERE tenant_id = $1 AND id = $2")
            .bind(seeded.tenant_id)
            .bind(campaign_uuid)
            .fetch_one(&pg.super_pool)
            .await
            .expect("campaign created_at");
    let early_invocation: Uuid = sqlx::query_scalar(
        "INSERT INTO action_invocation
             (tenant_id, action, input_hash, outcome, created_at)
         VALUES ($1, 'analyse.site', 'sha256:early', 'ok', $2) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(campaign_created - chrono::Duration::hours(1))
    .fetch_one(&pg.super_pool)
    .await
    .expect("early invocation");
    let (status, refused) = running
        .invoke(
            "campaign.diagnose",
            TOKEN,
            json!({
                "campaign_id": campaign_id,
                "analyse_action_invocation_id": early_invocation
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(
        refused["type"],
        json!("diagnostic_invocation_predates_campaign"),
        "{refused}"
    );
    assert_no_diagnostic_rows(&pg, seeded.tenant_id).await;

    // A foreign tenant: its own campaign, invocation and diagnostic row.
    let other = support::seed(&pg, "dev-b", "bob", "Bob").await;
    let other_campaign: Uuid = sqlx::query_scalar(
        "INSERT INTO campaign (tenant_id, name, accountable_seat)
         VALUES ($1, 'Other tenant campaign', $2) RETURNING id",
    )
    .bind(other.tenant_id)
    .bind(other.user_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("other campaign");
    let other_invocation: Uuid = sqlx::query_scalar(
        "INSERT INTO action_invocation
             (tenant_id, action, input_hash, outcome)
         VALUES ($1, 'analyse.site', 'sha256:foreign', 'ok') RETURNING id",
    )
    .bind(other.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("other invocation");
    let other_diagnostic: Uuid = sqlx::query_scalar(
        "INSERT INTO campaign_diagnostic
             (tenant_id, campaign_id, analyse_action_invocation_id, action, input_hash,
              period_start, period_end, summary)
         VALUES ($1, $2, $3, 'analyse.site', 'sha256:foreign', now(), now(),
                 'foreign diagnostic') RETURNING id",
    )
    .bind(other.tenant_id)
    .bind(other_campaign)
    .bind(other_invocation)
    .fetch_one(&pg.super_pool)
    .await
    .expect("other diagnostic");

    // Foreign invocation: 409 action_invocation_missing.
    let (status, refused) = running
        .invoke(
            "campaign.diagnose",
            TOKEN,
            json!({
                "campaign_id": campaign_id,
                "analyse_action_invocation_id": other_invocation
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(
        refused["type"],
        json!("action_invocation_missing"),
        "{refused}"
    );
    assert_no_diagnostic_rows(&pg, seeded.tenant_id).await;

    // Foreign campaign: 404 such campaign.
    let (status, refused) = running
        .invoke(
            "campaign.diagnose",
            TOKEN,
            json!({
                "campaign_id": other_campaign,
                "analyse_action_invocation_id": invocation_id
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 404, "{refused}");
    assert_no_diagnostic_rows(&pg, seeded.tenant_id).await;

    // Read actions are tenant-scoped: neither a foreign campaign nor a foreign diagnostic is
    // reachable from tenant A.
    let (status, refused) = running
        .invoke(
            "campaign.diagnostics_get",
            TOKEN,
            json!({"campaign_id": campaign_id, "diagnostic_id": other_diagnostic}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 404, "{refused}");
    let (status, refused) = running
        .invoke(
            "campaign.diagnostics_get",
            TOKEN,
            json!({"campaign_id": other_campaign, "diagnostic_id": other_diagnostic}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 404, "{refused}");
    let (status, refused) = running
        .invoke(
            "campaign.diagnostics_list",
            TOKEN,
            json!({"campaign_id": other_campaign}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 404, "{refused}");
    let (status, listed) = running
        .invoke(
            "campaign.diagnostics_list",
            TOKEN,
            json!({"campaign_id": campaign_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{listed}");
    assert_eq!(output(&listed)["items"], json!([]));

    // The composite tenant FKs refuse a cross-tenant campaign or invocation id even with RLS
    // bypassed (direct superuser insert).
    let cross_campaign = sqlx::query(
        "INSERT INTO campaign_diagnostic
             (tenant_id, campaign_id, analyse_action_invocation_id, action, input_hash,
              period_start, period_end, summary)
         VALUES ($1, $2, $3, 'analyse.site', 'sha256:x', now(), now(), 'cross campaign')",
    )
    .bind(seeded.tenant_id)
    .bind(other_campaign)
    .bind(invocation_id)
    .execute(&pg.super_pool)
    .await;
    assert_eq!(
        cross_campaign.as_ref().err().and_then(sqlstate).as_deref(),
        Some("23503"),
        "composite tenant FK refuses a foreign campaign: {cross_campaign:?}"
    );
    let cross_invocation = sqlx::query(
        "INSERT INTO campaign_diagnostic
             (tenant_id, campaign_id, analyse_action_invocation_id, action, input_hash,
              period_start, period_end, summary)
         VALUES ($1, $2, $3, 'analyse.site', 'sha256:x', now(), now(), 'cross invocation')",
    )
    .bind(seeded.tenant_id)
    .bind(campaign_uuid)
    .bind(other_invocation)
    .execute(&pg.super_pool)
    .await;
    assert_eq!(
        cross_invocation
            .as_ref()
            .err()
            .and_then(sqlstate)
            .as_deref(),
        Some("23503"),
        "composite tenant FK refuses a foreign invocation: {cross_invocation:?}"
    );
    assert_no_diagnostic_rows(&pg, seeded.tenant_id).await;
}

/// @verify=CDIAG.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_diagnostic_measures_are_deterministic_read_time_facts_with_no_caller_metric() {
    let (pg, running, seeded) = fixture().await;
    let (board_id, intake_id) = crm_board(&running).await;
    publish_campaign_contract(&pg, &seeded).await;
    let anchors = campaign_anchors(&pg, &running, &seeded).await;
    let (campaign_id, _lead_card_id) = create_campaign(
        &running,
        &seeded,
        &board_id,
        &intake_id,
        &anchors,
        "Measured diagnostics campaign",
    )
    .await;
    let invocation_one = analyse_and_invocation(&pg, &running, seeded.tenant_id).await;

    let (status, first) = running
        .invoke(
            "campaign.diagnose",
            TOKEN,
            json!({
                "campaign_id": campaign_id,
                "analyse_action_invocation_id": invocation_one
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "campaign.diagnose: {first}");
    let out_one = output(&first);
    assert_eq!(out_one["leads_count"], json!(1));
    assert_eq!(out_one["consented_count"], json!(1));
    assert_eq!(out_one["qualified_count"], json!(0));
    assert_eq!(out_one["handovers_count"], json!(0));
    assert_eq!(out_one["conversions"], json!(0));
    assert_eq!(out_one["cost_usd"].as_f64(), Some(0.0));

    // The measured figures equal independent counts over the source rows.
    let campaign_uuid = Uuid::parse_str(&campaign_id).expect("campaign id");
    let db_leads: i64 = sqlx::query_scalar(
        "SELECT count(*)::bigint FROM lead WHERE tenant_id = $1 AND campaign_id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(campaign_uuid)
    .fetch_one(&pg.super_pool)
    .await
    .expect("lead count");
    assert_eq!(out_one["leads_count"], json!(db_leads));
    let db_consented: i64 = sqlx::query_scalar(
        "SELECT count(*)::bigint FROM lead
          WHERE tenant_id = $1 AND campaign_id = $2 AND consent_to_contact",
    )
    .bind(seeded.tenant_id)
    .bind(campaign_uuid)
    .fetch_one(&pg.super_pool)
    .await
    .expect("consented count");
    assert_eq!(out_one["consented_count"], json!(db_consented));

    // The input schema is closed and declares only the campaign and the analyse provenance: no
    // caller-provided metric, measures, summary, cost_usd or count field exists.
    let spec = conveyor_actions::registry::registry()
        .get("campaign.diagnose")
        .expect("campaign.diagnose is registered");
    let schema = spec.input.json();
    let mut properties: Vec<String> = schema["properties"]
        .as_object()
        .expect("properties")
        .keys()
        .cloned()
        .collect();
    properties.sort();
    assert_eq!(
        properties,
        vec![
            "analyse_action_invocation_id".to_owned(),
            "campaign_id".to_owned()
        ],
        "campaign.diagnose input schema: {schema}"
    );
    let required: Vec<String> = schema["required"]
        .as_array()
        .expect("required")
        .iter()
        .map(|value| value.as_str().expect("string").to_owned())
        .collect();
    assert!(required.contains(&"campaign_id".to_owned()), "{schema}");
    assert!(
        required.contains(&"analyse_action_invocation_id".to_owned()),
        "{schema}"
    );

    // A caller trying to smuggle an invented metric or summary is refused as an unknown field.
    let (status, refused) = running
        .invoke(
            "campaign.diagnose",
            TOKEN,
            json!({
                "campaign_id": campaign_id,
                "analyse_action_invocation_id": invocation_one,
                "metric": {"leads_count": 999},
                "summary": "invented"
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    let errors = refused["errors"].as_array().expect("errors");
    assert!(
        errors
            .iter()
            .any(|error| error["field"] == json!("metric")
                && error["code"] == json!("unknown_field")),
        "{refused}"
    );
    assert!(
        errors
            .iter()
            .any(|error| error["field"] == json!("summary")
                && error["code"] == json!("unknown_field")),
        "{refused}"
    );

    // A second analyse invocation on the unchanged campaign yields the same measured counts and
    // the same window start (period end is pinned to that invocation's recorded instant).
    let invocation_two = analyse_and_invocation(&pg, &running, seeded.tenant_id).await;
    assert_ne!(invocation_one, invocation_two);
    let (status, second) = running
        .invoke(
            "campaign.diagnose",
            TOKEN,
            json!({
                "campaign_id": campaign_id,
                "analyse_action_invocation_id": invocation_two
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "campaign.diagnose: {second}");
    let out_two = output(&second);
    for field in [
        "leads_count",
        "consented_count",
        "qualified_count",
        "handovers_count",
        "conversions",
        "inference_calls",
        "cost_usd",
    ] {
        assert_eq!(out_two[field], out_one[field], "deterministic {field}");
    }
    assert_eq!(out_two["period_start"], out_one["period_start"]);
    let end_one = DateTime::parse_from_rfc3339(out_one["period_end"].as_str().expect("period_end"))
        .expect("period_end is RFC3339")
        .with_timezone(&Utc);
    let end_two = DateTime::parse_from_rfc3339(out_two["period_end"].as_str().expect("period_end"))
        .expect("period_end is RFC3339")
        .with_timezone(&Utc);
    assert!(
        end_two >= end_one,
        "period_end follows the provenance invocation instant: {end_two} < {end_one}"
    );
    assert_ne!(end_one, end_two);
    assert_eq!(
        count(
            &pg,
            seeded.tenant_id,
            "SELECT count(*)::bigint FROM campaign_diagnostic WHERE tenant_id = $1"
        )
        .await,
        2
    );

    // The table is protected by RLS ENABLE + FORCE.
    let (enabled, forced): (bool, bool) = sqlx::query_as(
        "SELECT relrowsecurity, relforcerowsecurity FROM pg_class WHERE relname = 'campaign_diagnostic'",
    )
    .fetch_one(&pg.super_pool)
    .await
    .expect("pg_class row for campaign_diagnostic");
    assert!(enabled, "campaign_diagnostic has ENABLE ROW LEVEL SECURITY");
    assert!(forced, "campaign_diagnostic has FORCE ROW LEVEL SECURITY");
}
