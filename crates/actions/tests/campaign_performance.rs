//! WP-M5B-M4 — campaign-performance governed documents and QC findings read model.
//!
//! Source-complete integration tests; runtime execution is pending preflight
//! (`cargo test -p conveyor-actions --test integration campaign_performance`).
//!
//! @verify=CPERF.1 `campaign.performance_generate` composes a governed document from the
//!                 campaign's append-only `campaign_diagnostic` rows inside the requested
//!                 window, names its data sources and window, records every figure with its
//!                 source, stores the document through `create_document_tx` and an append-only
//!                 `campaign_performance_report` row, returns the document id and payload, and
//!                 reads back through `campaign.performance_report_get|list`; UPDATE/DELETE on
//!                 the report row is refused by the database.
//! @verify=CPERF.2 absent sources are recorded `unmeasured` (never estimated), the input schema
//!                 is closed to campaign_id/period_start/period_end (no caller metric or
//!                 summary), an invalid window is refused, and absent or foreign campaigns and
//!                 reports are refused 404 in the caller's tenant.
//! @verify=CPERF.3 `campaign.qc_findings_get` makes produce.qc verdicts and findings reachable
//!                 from the campaign record through the campaign's project runs
//!                 (`campaign.project_id = run.project_id`, `run_step.action = 'produce.qc'`),
//!                 states the linkage basis, marks the source unmeasured when the campaign has
//!                 no project anchor or no produce.qc step, and refuses foreign campaigns.

use crate::support;

use base64::Engine as _;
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
                "title": format!("Performance pipeline {}", Uuid::now_v7().simple()),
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
    .bind(format!("Performance programme {suffix}"))
    .bind(seeded.user_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("campaign programme");
    let project_id: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name, programme_id)
         VALUES ($1, $2, 'Performance project', $3) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(format!("CPERF-{}", &suffix[..8]))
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
                "title": format!("Performance strategy set {suffix}"),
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
                "title": format!("Performance COA model {suffix}"),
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
                "brief": {"reviewed": true, "objective": "campaign performance"},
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

async fn create_stored_document(running: &support::Running) -> String {
    let bytes = b"<html><head><title>Campaign page</title></head><body><h1>Campaign page</h1></body></html>";
    let (status, body) = running
        .invoke(
            "documents.create",
            TOKEN,
            json!({
                "title": format!("Performance page {}", Uuid::now_v7().simple()),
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
    let document_id = create_stored_document(running).await;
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

fn sqlstate(error: &sqlx::Error) -> Option<String> {
    error
        .as_database_error()
        .and_then(|database| database.code())
        .map(|code| code.into_owned())
}

const WIDE_START: &str = "2000-01-01T00:00:00Z";
const WIDE_END: &str = "2100-01-01T00:00:00Z";

/// @verify=CPERF.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_performance_document_names_sources_and_window_from_diagnostics() {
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
        "Measured performance campaign",
    )
    .await;
    let invocation_id = analyse_and_invocation(&pg, &running, seeded.tenant_id).await;
    let (status, diagnosed) = running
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
    assert_eq!(status, 201, "campaign.diagnose: {diagnosed}");
    let diagnostic_id = text(output(&diagnosed), "id");

    let (status, generated) = running
        .invoke(
            "campaign.performance_generate",
            TOKEN,
            json!({
                "campaign_id": campaign_id,
                "period_start": WIDE_START,
                "period_end": WIDE_END
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "campaign.performance_generate: {generated}");
    let out = output(&generated);
    let report_id = text(out, "id");
    let document_id = text(out, "document_id");
    assert_eq!(out["campaign_id"], json!(campaign_id));
    assert_eq!(out["status"], json!("measured"));
    assert_eq!(out["diagnostic_count"], json!(1));
    assert_eq!(out["measured_count"], json!(7));
    assert_eq!(out["unmeasured_count"], json!(0));
    assert_eq!(out["payload"]["no_estimation"], json!(true));
    assert!(
        out["payload"]["window"]["start"]
            .as_str()
            .is_some_and(|start| start.starts_with("2000-01-01T00:00:00")),
        "{generated}"
    );
    assert!(
        out["payload"]["window"]["end"]
            .as_str()
            .is_some_and(|end| end.starts_with("2100-01-01T00:00:00")),
        "{generated}"
    );

    // Every figure carries its source: the diagnostic row and its pinned invocation provenance.
    let figures = out["figures"].as_array().expect("figures");
    assert_eq!(figures.len(), 7, "{generated}");
    let mut names: Vec<String> = figures.iter().map(|figure| text(figure, "name")).collect();
    names.sort();
    assert_eq!(
        names,
        vec![
            "consented_count".to_owned(),
            "conversions".to_owned(),
            "cost_usd".to_owned(),
            "handovers_count".to_owned(),
            "inference_calls".to_owned(),
            "leads_count".to_owned(),
            "qualified_count".to_owned(),
        ]
    );
    for figure in figures {
        assert_eq!(figure["status"], json!("measured"), "{figure}");
        assert!(figure["value"].is_number(), "{figure}");
        let source = &figure["source"];
        assert_eq!(source["table"], json!("campaign_diagnostic"), "{figure}");
        assert_eq!(source["diagnostic_id"], json!(diagnostic_id), "{figure}");
        assert_eq!(source["action"], json!("analyse.site"), "{figure}");
        assert_eq!(
            source["analyse_action_invocation_id"],
            json!(invocation_id.to_string()),
            "{figure}"
        );
        assert!(
            source["input_hash"]
                .as_str()
                .is_some_and(|hash| !hash.is_empty()),
            "{figure}"
        );
        assert_eq!(
            source["measured_window"]["start"],
            out["payload"]["diagnostics"][0]["period_start"]
        );
    }

    // The named data sources are explicit and marked measured.
    let sources = out["sources"].as_array().expect("sources");
    for name in [
        "campaign_diagnostic",
        "action_invocation",
        "lead",
        "lead_qualification",
        "lead_handover",
        "sales_transition",
        "inference_call",
        "commercial_price",
    ] {
        let entry = sources
            .iter()
            .find(|source| source["source"] == json!(name))
            .unwrap_or_else(|| panic!("source {name} missing in {generated}"));
        assert_eq!(entry["status"], json!("measured"), "{entry}");
    }

    // The governed document row and append-only report row exist and link each other.
    let (kind, body, meta, project_id, doc_status): (
        String,
        Option<String>,
        Value,
        Option<Uuid>,
        String,
    ) = sqlx::query_as(
        "SELECT kind, body, meta, project_id, status FROM document
              WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(&document_id).expect("document id"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("the stored performance document");
    assert_eq!(kind, "document");
    assert_eq!(doc_status, "active");
    assert_eq!(project_id, Some(anchors.project_id));
    assert_eq!(meta["kind"], json!("campaign_performance_report"));
    assert_eq!(meta["no_estimation"], json!(true));
    let body = body.expect("the document body");
    assert!(body.contains("## Data sources"), "{body}");
    assert!(body.contains("## Figures"), "{body}");
    assert!(body.contains("campaign_diagnostic"), "{body}");
    assert!(body.contains(&diagnostic_id), "{body}");
    assert!(body.contains("2000-01-01T00:00:00"), "{body}");
    assert!(body.contains("2100-01-01T00:00:00"), "{body}");
    assert!(body.contains("No figure is estimated"), "{body}");
    let stored_rows = count(
        &pg,
        seeded.tenant_id,
        "SELECT count(*)::bigint FROM campaign_performance_report WHERE tenant_id = $1",
    )
    .await;
    assert_eq!(stored_rows, 1);

    // Read the report back through both read actions.
    let (status, fetched) = running
        .invoke(
            "campaign.performance_report_get",
            TOKEN,
            json!({"campaign_id": campaign_id, "report_id": report_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "campaign.performance_report_get: {fetched}");
    assert_eq!(output(&fetched)["document_id"], json!(document_id));
    assert_eq!(
        output(&fetched)["payload"]["kind"],
        json!("campaign_performance_report")
    );

    // A second generation appends a new report and document; the list shows both newest first.
    let (status, second) = running
        .invoke(
            "campaign.performance_generate",
            TOKEN,
            json!({
                "campaign_id": campaign_id,
                "period_start": WIDE_START,
                "period_end": WIDE_END
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(
        status, 201,
        "second campaign.performance_generate: {second}"
    );
    let second_id = text(output(&second), "id");
    let second_document_id = text(output(&second), "document_id");
    assert_ne!(report_id, second_id);
    assert_ne!(document_id, second_document_id);
    let (status, listed) = running
        .invoke(
            "campaign.performance_report_list",
            TOKEN,
            json!({"campaign_id": campaign_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "campaign.performance_report_list: {listed}");
    let items = output(&listed)["items"].as_array().expect("items");
    assert_eq!(items.len(), 2, "{listed}");
    assert_eq!(items[0]["id"], json!(second_id));
    assert_eq!(items[1]["id"], json!(report_id));

    // Append-only in the database: UPDATE and DELETE both fail with 23514.
    let report_uuid = Uuid::parse_str(&report_id).expect("report id");
    let update = sqlx::query(
        "UPDATE campaign_performance_report SET measured_count = 99
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(report_uuid)
    .execute(&pg.super_pool)
    .await;
    assert_eq!(
        update.as_ref().err().and_then(sqlstate).as_deref(),
        Some("23514"),
        "append-only report update is refused: {update:?}"
    );
    let delete =
        sqlx::query("DELETE FROM campaign_performance_report WHERE tenant_id = $1 AND id = $2")
            .bind(seeded.tenant_id)
            .bind(report_uuid)
            .execute(&pg.super_pool)
            .await;
    assert_eq!(
        delete.as_ref().err().and_then(sqlstate).as_deref(),
        Some("23514"),
        "append-only report delete is refused: {delete:?}"
    );
    let (enabled, forced): (bool, bool) = sqlx::query_as(
        "SELECT relrowsecurity, relforcerowsecurity FROM pg_class \
          WHERE relname = 'campaign_performance_report'",
    )
    .fetch_one(&pg.super_pool)
    .await
    .expect("pg_class row for campaign_performance_report");
    assert!(
        enabled,
        "campaign_performance_report has ENABLE ROW LEVEL SECURITY"
    );
    assert!(
        forced,
        "campaign_performance_report has FORCE ROW LEVEL SECURITY"
    );
}

/// @verify=CPERF.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_performance_document_marks_absent_sources_unmeasured_and_refuses_caller_figures() {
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
        "Unmeasured performance campaign",
    )
    .await;

    // No diagnostic row lies inside the requested past window: every figure is unmeasured.
    let (status, generated) = running
        .invoke(
            "campaign.performance_generate",
            TOKEN,
            json!({
                "campaign_id": campaign_id,
                "period_start": "2000-01-01T00:00:00Z",
                "period_end": "2000-01-02T00:00:00Z"
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "campaign.performance_generate: {generated}");
    let out = output(&generated);
    assert_eq!(out["status"], json!("unmeasured"), "{generated}");
    assert_eq!(out["diagnostic_count"], json!(0));
    assert_eq!(out["measured_count"], json!(0));
    assert_eq!(out["unmeasured_count"], json!(7));
    let figures = out["figures"].as_array().expect("figures");
    assert_eq!(figures.len(), 7, "{generated}");
    for figure in figures {
        assert_eq!(figure["status"], json!("unmeasured"), "{figure}");
        assert_eq!(figure["value"], Value::Null, "{figure}");
        assert!(
            figure["reason"].as_str().is_some_and(|reason| {
                reason.contains("no campaign_diagnostic row inside the requested window")
            }),
            "{figure}"
        );
        assert_eq!(
            figure["source"]["table"],
            json!("campaign_diagnostic"),
            "{figure}"
        );
    }
    let sources = out["sources"].as_array().expect("sources");
    for name in [
        "campaign_diagnostic",
        "action_invocation",
        "lead",
        "lead_qualification",
        "lead_handover",
        "sales_transition",
        "inference_call",
        "commercial_price",
    ] {
        let entry = sources
            .iter()
            .find(|source| source["source"] == json!(name))
            .unwrap_or_else(|| panic!("source {name} missing in {generated}"));
        assert_eq!(entry["status"], json!("unmeasured"), "{entry}");
    }
    let body: Option<String> =
        sqlx::query_scalar("SELECT body FROM document WHERE tenant_id = $1 AND id = $2")
            .bind(seeded.tenant_id)
            .bind(Uuid::parse_str(&text(out, "document_id")).expect("document id"))
            .fetch_one(&pg.super_pool)
            .await
            .expect("the unmeasured performance document");
    let body = body.expect("document body");
    assert!(body.contains("unmeasured"), "{body}");
    assert!(body.contains("No figure is estimated"), "{body}");

    // An invalid window is refused before any document or report row is written.
    let (status, refused) = running
        .invoke(
            "campaign.performance_generate",
            TOKEN,
            json!({
                "campaign_id": campaign_id,
                "period_start": "2030-01-02T00:00:00Z",
                "period_end": "2030-01-01T00:00:00Z"
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(
        refused["errors"][0]["code"],
        json!("performance_period_invalid"),
        "{refused}"
    );
    assert_eq!(
        count(
            &pg,
            seeded.tenant_id,
            "SELECT count(*)::bigint FROM campaign_performance_report WHERE tenant_id = $1"
        )
        .await,
        1
    );

    // The input schema is closed: only campaign_id, period_start and period_end exist.
    let spec = conveyor_actions::registry::registry()
        .get("campaign.performance_generate")
        .expect("campaign.performance_generate is registered");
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
            "campaign_id".to_owned(),
            "period_end".to_owned(),
            "period_start".to_owned()
        ],
        "campaign.performance_generate input schema: {schema}"
    );
    for required in ["campaign_id", "period_start", "period_end"] {
        assert!(
            schema["required"]
                .as_array()
                .expect("required")
                .iter()
                .any(|value| value == &json!(required)),
            "{schema}"
        );
    }

    // A caller trying to supply invented figures or a summary is refused as unknown fields.
    let (status, refused) = running
        .invoke(
            "campaign.performance_generate",
            TOKEN,
            json!({
                "campaign_id": campaign_id,
                "period_start": WIDE_START,
                "period_end": WIDE_END,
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

    // Foreign and absent campaigns/reports are refused 404 in the caller's tenant.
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
    let (status, refused) = running
        .invoke(
            "campaign.performance_generate",
            TOKEN,
            json!({
                "campaign_id": other_campaign,
                "period_start": WIDE_START,
                "period_end": WIDE_END
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 404, "{refused}");
    let (status, refused) = running
        .invoke(
            "campaign.performance_report_get",
            TOKEN,
            json!({"campaign_id": campaign_id, "report_id": Uuid::now_v7()}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 404, "{refused}");
    let (status, refused) = running
        .invoke(
            "campaign.performance_report_get",
            TOKEN,
            json!({
                "campaign_id": other_campaign,
                "report_id": text(output(&generated), "id")
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 404, "{refused}");
    let (status, refused) = running
        .invoke(
            "campaign.performance_report_list",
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
            "campaign.performance_report_list",
            TOKEN,
            json!({"campaign_id": campaign_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{listed}");
    assert_eq!(output(&listed)["items"].as_array().expect("items").len(), 1);
}

/// @verify=CPERF.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn qc_findings_are_reachable_from_the_campaign_record() {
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
        "QC reachable campaign",
    )
    .await;

    // A produce.qc step on a run in the campaign's project records its verdict/findings on
    // run_step.output (the real record produce.qc's procedure run keeps).
    let qc_run: Uuid = sqlx::query_scalar(
        "INSERT INTO run (tenant_id, project_id, status)
         VALUES ($1, $2, 'failed') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(anchors.project_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the qc run");
    let qc_output = json!({
        "verdict": "fail",
        "findings": [{
            "code": "duration_below_min",
            "severity": "error",
            "message": "12.5s is below the 20s floor",
            "job_id": "job-1"
        }],
        "evidence": [{
            "job_id": "job-1",
            "kind": "media.probe_video",
            "duration_s": 12.5
        }]
    });
    sqlx::query(
        "INSERT INTO run_step
             (tenant_id, run_id, position, attempt, action, status, output, error)
         VALUES ($1, $2, 1, 1, 'produce.qc', 'failed', $3, 'QC fail verdict')",
    )
    .bind(seeded.tenant_id)
    .bind(qc_run)
    .bind(&qc_output)
    .execute(&pg.super_pool)
    .await
    .expect("the produce.qc run_step");

    // A direct produce.qc invocation outside a procedure run persists its result in the
    // append-only produce_qc_result table (migration 0281); the read model returns it too.
    sqlx::query(
        "INSERT INTO produce_qc_result (tenant_id, project_id, verdict, findings, evidence, decks)
         VALUES ($1, $2, 'pass', '[]'::jsonb, '[]'::jsonb, '[]'::jsonb)",
    )
    .bind(seeded.tenant_id)
    .bind(anchors.project_id)
    .execute(&pg.super_pool)
    .await
    .expect("the direct produce.qc result");

    // A non-QC step in the same project and a produce.qc step in another project are excluded.
    sqlx::query(
        "INSERT INTO run_step (tenant_id, run_id, position, attempt, action, status, output)
         VALUES ($1, $2, 2, 1, 'produce.deliver', 'skipped', '{}'::jsonb)",
    )
    .bind(seeded.tenant_id)
    .bind(qc_run)
    .execute(&pg.super_pool)
    .await
    .expect("the non-qc step");
    let other_project = campaign_anchors(&pg, &running, &seeded).await;
    let other_run: Uuid = sqlx::query_scalar(
        "INSERT INTO run (tenant_id, project_id, status)
         VALUES ($1, $2, 'succeeded') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(other_project.project_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the other project run");
    sqlx::query(
        "INSERT INTO run_step (tenant_id, run_id, position, attempt, action, status, output)
         VALUES ($1, $2, 1, 1, 'produce.qc', 'succeeded', $3)",
    )
    .bind(seeded.tenant_id)
    .bind(other_run)
    .bind(json!({"verdict": "pass", "findings": [], "evidence": []}))
    .execute(&pg.super_pool)
    .await
    .expect("the other project qc step");

    let (status, result) = running
        .invoke(
            "campaign.qc_findings_get",
            TOKEN,
            json!({"campaign_id": campaign_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "campaign.qc_findings_get: {result}");
    let out = output(&result);
    assert_eq!(out["campaign_id"], json!(campaign_id));
    assert_eq!(out["project_id"], json!(anchors.project_id.to_string()));
    assert_eq!(out["status"], json!("measured"), "{result}");
    assert!(
        text(out, "linkage_basis").contains("campaign.project_id = run.project_id"),
        "{result}"
    );
    assert_eq!(out["step_count"], json!(1), "{result}");
    let steps = out["steps"].as_array().expect("steps");
    assert_eq!(steps.len(), 1, "{result}");
    assert_eq!(steps[0]["run_id"], json!(qc_run.to_string()));
    assert_eq!(steps[0]["verdict"], json!("fail"));
    assert_eq!(steps[0]["step_status"], json!("failed"));
    assert_eq!(steps[0]["run_status"], json!("failed"));
    assert_eq!(
        steps[0]["findings"][0]["code"],
        json!("duration_below_min"),
        "{result}"
    );
    assert_eq!(steps[0]["evidence"][0]["job_id"], json!("job-1"));
    assert_eq!(steps[0]["source"]["table"], json!("run_step"));
    assert_eq!(steps[0]["source"]["column"], json!("output"));
    assert_eq!(steps[0]["source"]["action"], json!("produce.qc"));
    let direct = out["direct_results"].as_array().expect("direct_results");
    assert_eq!(out["direct_result_count"], json!(1), "{result}");
    assert_eq!(direct.len(), 1, "{result}");
    assert_eq!(direct[0]["verdict"], json!("pass"), "{result}");
    assert_eq!(direct[0]["findings"], json!([]), "{result}");
    assert_eq!(
        direct[0]["source"]["table"],
        json!("produce_qc_result"),
        "{result}"
    );
    assert_eq!(direct[0]["source"]["column"], json!("verdict"), "{result}");
    assert_eq!(
        direct[0]["source"]["action"],
        json!("produce.qc"),
        "{result}"
    );
    let unmeasured = out["unmeasured"].as_array().expect("unmeasured");
    assert!(
        !unmeasured
            .iter()
            .any(|entry| entry["source"] == json!("run_step.output")),
        "{result}"
    );
    assert!(
        !unmeasured
            .iter()
            .any(|entry| entry["source"] == json!("produce_qc_result")),
        "{result}"
    );

    // A campaign with no project anchor: the source is unmeasured with its reason.
    let no_anchor_campaign: Uuid = sqlx::query_scalar(
        "INSERT INTO campaign (tenant_id, name, accountable_seat)
         VALUES ($1, 'No anchor campaign', $2) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(seeded.user_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the unanchored campaign");
    let (status, result) = running
        .invoke(
            "campaign.qc_findings_get",
            TOKEN,
            json!({"campaign_id": no_anchor_campaign}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "campaign.qc_findings_get: {result}");
    let out = output(&result);
    assert_eq!(out["status"], json!("unmeasured"), "{result}");
    assert_eq!(out["project_id"], Value::Null);
    assert_eq!(out["steps"], json!([]));
    assert!(
        text(out, "reason").contains("no project anchor"),
        "{result}"
    );
    assert!(
        out["unmeasured"]
            .as_array()
            .expect("unmeasured")
            .iter()
            .any(|entry| entry["source"] == json!("run_step.output")),
        "{result}"
    );

    // A campaign whose project has no produce.qc run step: measured absence, explicit reason.
    let empty_project: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name, programme_id)
         VALUES ($1, $2, 'Empty QC project', $3) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(format!("QCEMPTY-{}", Uuid::now_v7().simple()))
    .bind(anchors.programme_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the empty project");
    let empty_campaign: Uuid = sqlx::query_scalar(
        "INSERT INTO campaign (tenant_id, name, accountable_seat, project_id)
         VALUES ($1, 'Empty project campaign', $2, $3) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(seeded.user_id)
    .bind(empty_project)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the empty project campaign");
    let (status, result) = running
        .invoke(
            "campaign.qc_findings_get",
            TOKEN,
            json!({"campaign_id": empty_campaign}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "campaign.qc_findings_get: {result}");
    let out = output(&result);
    assert_eq!(out["status"], json!("unmeasured"), "{result}");
    assert_eq!(out["steps"], json!([]));
    assert!(
        text(out, "reason").contains("no produce.qc run_step"),
        "{result}"
    );

    // The input schema is closed and foreign campaigns are refused 404.
    let spec = conveyor_actions::registry::registry()
        .get("campaign.qc_findings_get")
        .expect("campaign.qc_findings_get is registered");
    let schema = spec.input.json();
    let properties: Vec<String> = schema["properties"]
        .as_object()
        .expect("properties")
        .keys()
        .cloned()
        .collect();
    assert_eq!(properties, vec!["campaign_id".to_owned()], "{schema}");
    let other = support::seed(&pg, "dev-b", "bob", "Bob").await;
    let other_campaign: Uuid = sqlx::query_scalar(
        "INSERT INTO campaign (tenant_id, name, accountable_seat)
         VALUES ($1, 'Other tenant qc campaign', $2) RETURNING id",
    )
    .bind(other.tenant_id)
    .bind(other.user_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the other tenant campaign");
    let (status, refused) = running
        .invoke(
            "campaign.qc_findings_get",
            TOKEN,
            json!({"campaign_id": other_campaign}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 404, "{refused}");
    let (status, refused) = running
        .invoke(
            "campaign.qc_findings_get",
            TOKEN,
            json!({"campaign_id": campaign_id, "findings": []}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");
}

/// GTM G3: a direct `produce.qc` invocation outside a procedure step persists its verdict,
/// findings and judged evidence in the tenant-scoped append-only `produce_qc_result` table and
/// the read model returns them with the same honest shape as run-step findings.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn direct_produce_qc_invocation_is_persisted_and_read_tenant_scoped() {
    let (pg, running, seeded) = fixture().await;
    let suffix = Uuid::now_v7().simple().to_string();
    let programme_id: Uuid = sqlx::query_scalar(
        "INSERT INTO programme (tenant_id, name, owner_user_id)
         VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(format!("QC direct programme {suffix}"))
    .bind(seeded.user_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the qc programme");
    let project_id: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name, programme_id)
         VALUES ($1, $2, 'QC direct project', $3) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(format!("QCDIR-{}", &suffix[..8]))
    .bind(programme_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the qc project");
    let tenant = conveyor_domain::TenantId::from_uuid(seeded.tenant_id).expect("tenant");

    // A direct produce.qc invocation with a missing job and a project anchor persists its
    // verdict/findings (the job finding is a 200 fail, not a transport error).
    let (status, body) = running
        .invoke(
            "produce.qc",
            TOKEN,
            json!({
                "jobs": [Uuid::now_v7()],
                "project_id": project_id,
                "requirements": {}
            }),
            None,
            None,
            Some("rid-direct-qc"),
        )
        .await;
    assert_eq!(status, 200, "direct produce.qc: {body}");
    assert_eq!(output(&body)["verdict"], json!("fail"), "{body}");
    assert_eq!(
        output(&body)["findings"][0]["code"],
        json!("evidence_unavailable"),
        "{body}"
    );

    let mut tx = conveyor_store::scope::begin_scoped(&pg.runtime, tenant)
        .await
        .expect("scope the qc read");
    let rows =
        conveyor_store::qc_read::list_direct_qc_results_tx(&mut *tx, tenant, Some(project_id), 10)
            .await
            .expect("read the direct qc results");
    tx.commit().await.expect("commit the qc read");
    assert_eq!(rows.len(), 1, "one persisted direct result");
    assert_eq!(rows[0].verdict, "fail");
    assert_eq!(rows[0].project_id, Some(project_id));
    assert_eq!(rows[0].request_id.as_deref(), Some("rid-direct-qc"));
    assert_eq!(rows[0].actor_id, Some(seeded.user_id));
    assert_eq!(rows[0].findings[0]["code"], json!("evidence_unavailable"));
    assert_eq!(rows[0].evidence, json!([]));
    assert_eq!(rows[0].decks, json!([]));

    // A direct deck-output QC persists the judged deck evidence beside the findings.
    let (status, generated) = running
        .invoke(
            "media.generate_deck",
            TOKEN,
            json!({
                "title": "Direct QC deck",
                "slides": [
                    {"layout": "title", "title": "Opening"},
                    {"layout": "bullets", "title": "Findings", "bullets": ["one", "two"]}
                ]
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "media.generate_deck: {generated}");
    let deck_document_id = text(output(&generated), "document_id");
    let (status, body) = running
        .invoke(
            "produce.qc",
            TOKEN,
            json!({
                "deck_documents": [deck_document_id],
                "project_id": project_id,
                "deck_requirements": {"min_slides": 2, "max_slides": 2}
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "direct deck produce.qc: {body}");
    assert_eq!(output(&body)["verdict"], json!("pass"), "{body}");

    let mut tx = conveyor_store::scope::begin_scoped(&pg.runtime, tenant)
        .await
        .expect("scope the deck qc read");
    let rows =
        conveyor_store::qc_read::list_direct_qc_results_tx(&mut *tx, tenant, Some(project_id), 10)
            .await
            .expect("read the direct deck qc results");
    tx.commit().await.expect("commit the deck qc read");
    assert_eq!(rows.len(), 2, "both direct results persisted");
    let deck_row = rows
        .iter()
        .find(|row| row.verdict == "pass")
        .expect("the direct deck result row");
    assert_eq!(deck_row.decks[0]["document_id"], json!(deck_document_id));
    assert_eq!(deck_row.decks[0]["slides"], json!(2));
    assert_eq!(
        deck_row.decks[0]["content_type"],
        json!("application/vnd.openxmlformats-officedocument.presentationml.presentation")
    );
    assert_eq!(deck_row.findings, json!([]));

    // A procedure-step invocation keeps its result on run_step.output and writes no direct row.
    let request = conveyor_actions::InvokeRequest {
        credential_alias: None,
        action: "produce.qc".to_owned(),
        input: json!({"jobs": [Uuid::now_v7()], "project_id": project_id}),
        precondition: None,
        idempotency_key: None,
        approval_id: None,
        actor_id: seeded.user_id,
        actor_kind: "user".to_owned(),
        role: conveyor_auth::Role::Admin,
        policy: Default::default(),
        authority: conveyor_actions::Authority::Role,
        request_id: Some("process.step:qc".to_owned()),
        trace_id: Some("run:qc".to_owned()),
        depth: 0,
        app_key: "conveyor-test".to_owned(),
        usage: Some(conveyor_actions::UsageContext {
            caller_kind: conveyor_domain::inference::CallerKind::ProcessStep,
            run_id: Some(Uuid::now_v7()),
            run_step_id: Some(Uuid::now_v7()),
            conversation_turn_id: None,
            eval_run_id: None,
            prompt_ref: None,
            prompt_version: None,
            prompt_sha256: None,
            call_role: Some("attempt".to_owned()),
            correlation_id: None,
            benchmark_case_id: None,
        }),
    };
    let outcome =
        conveyor_actions::invoke(&pg.runtime, conveyor_actions::registry(), tenant, request)
            .await
            .expect("the procedure-step qc invocation");
    assert_eq!(outcome.status, 200, "{}", outcome.body);
    let count_after = count(
        &pg,
        seeded.tenant_id,
        "SELECT count(*)::bigint FROM produce_qc_result WHERE tenant_id = $1",
    )
    .await;
    assert_eq!(
        count_after, 2,
        "a procedure step writes no direct result row"
    );

    // Another tenant sees none of this project's direct results.
    let other = support::seed(&pg, "dev-b", "bob", "Bob").await;
    let other_tenant = conveyor_domain::TenantId::from_uuid(other.tenant_id).expect("other tenant");
    let mut tx = conveyor_store::scope::begin_scoped(&pg.runtime, other_tenant)
        .await
        .expect("scope the other tenant");
    let other_rows = conveyor_store::qc_read::list_direct_qc_results_tx(
        &mut *tx,
        other_tenant,
        Some(project_id),
        10,
    )
    .await
    .expect("read the other tenant's direct results");
    tx.commit().await.expect("commit the other-tenant read");
    assert!(
        other_rows.is_empty(),
        "another tenant sees no direct result"
    );

    // The table is append-only by trigger and RLS ENABLE + FORCE.
    let result_id = rows[0].id;
    let update = sqlx::query(
        "UPDATE produce_qc_result SET verdict = 'pass'
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(result_id)
    .execute(&pg.super_pool)
    .await;
    assert_eq!(
        update.as_ref().err().and_then(sqlstate).as_deref(),
        Some("23514"),
        "append-only result update is refused: {update:?}"
    );
    let delete = sqlx::query("DELETE FROM produce_qc_result WHERE tenant_id = $1 AND id = $2")
        .bind(seeded.tenant_id)
        .bind(result_id)
        .execute(&pg.super_pool)
        .await;
    assert_eq!(
        delete.as_ref().err().and_then(sqlstate).as_deref(),
        Some("23514"),
        "append-only result delete is refused: {delete:?}"
    );
    let (enabled, forced): (bool, bool) = sqlx::query_as(
        "SELECT relrowsecurity, relforcerowsecurity FROM pg_class \
          WHERE relname = 'produce_qc_result'",
    )
    .fetch_one(&pg.super_pool)
    .await
    .expect("pg_class row for produce_qc_result");
    assert!(enabled, "produce_qc_result has ENABLE ROW LEVEL SECURITY");
    assert!(forced, "produce_qc_result has FORCE ROW LEVEL SECURITY");
}
