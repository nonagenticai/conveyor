//! WP-M4.1 — target discovery/enrichment recording over existing captured evidence.
//!
//! Source-complete integration tests; runtime execution is pending preflight
//! (`cargo test -p conveyor-actions --test integration discovery`).
//!
//! @verify=DISC.1 `discovery.record` records typed `crm_company` and `crm_contact` cards with
//!                 their typed fields, evidence sources and consent basis, links the contact to
//!                 its company and the campaign/cards to the evidence documents, appends one
//!                 `discovery_record` row, reads back through `discovery.get|list`, and the
//!                 database refuses UPDATE/DELETE on the record.
//! @verify=DISC.2 `discovery.record` fails closed before writing any card or record when a
//!                 source is missing/foreign/inactive/non-evidence, a bought-list or unknown
//!                 source kind is supplied, an explicit consent basis lacks a consent_record
//!                 source, the target profile mismatches the campaign, the attributes use a
//!                 reserved key, or the run is empty; foreign campaigns/profiles/records are
//!                 refused 404.
//! @verify=DISC.3 the input schemas are closed, the seeded procedure definition
//!                 (`docs/plans/merqi/M4/discovery-procedure.json` and the
//!                 `seed/content-produce-procedures.json` row `merqi.marketing.target_discovery`)
//!                 names only registered actions (`research.web_capture`, `analyse.site`,
//!                 `discovery.record`), keeps the no-bought-list rule explicit, and the
//!                 content-procedure seed publishes its SOP and process.

use crate::support;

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
                "title": format!("Discovery pipeline {}", Uuid::now_v7().simple()),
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
    .bind(format!("Discovery programme {suffix}"))
    .bind(seeded.user_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("campaign programme");
    let project_id: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name, programme_id)
         VALUES ($1, $2, 'Discovery project', $3) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(format!("DISC-{}", &suffix[..8]))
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
                "title": format!("Discovery strategy set {suffix}"),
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
                "title": format!("Discovery COA model {suffix}"),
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
                "brief": {"reviewed": true, "objective": "target discovery"},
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

/// Insert one active tenant evidence document the way `research.web_capture` stores it.
async fn insert_evidence_document(
    pg: &support::Pg,
    seeded: &support::Seeded,
    title: &str,
    url: &str,
) -> Uuid {
    let id = Uuid::now_v7();
    let content_hash = "a".repeat(64);
    sqlx::query(
        "INSERT INTO document
             (id, tenant_id, title, kind, status, content_hash, body, external_ref, meta,
              publishable, category, created_by, updated_by)
         VALUES ($1, $2, $3, 'document', 'active', $4, 'captured page evidence', $5,
                 $6, false, 'evidence', $7, $7)",
    )
    .bind(id)
    .bind(seeded.tenant_id)
    .bind(title)
    .bind(&content_hash)
    .bind(url)
    .bind(json!({"url": url, "fetched_at": "2026-12-22T00:00:00Z"}))
    .bind(seeded.user_id)
    .execute(&pg.super_pool)
    .await
    .expect("insert the evidence document");
    id
}

/// Insert one active tenant consent-record document (`meta.kind = "consent_record"`).
async fn insert_consent_document(pg: &support::Pg, seeded: &support::Seeded, title: &str) -> Uuid {
    let id = Uuid::now_v7();
    let content_hash = "c".repeat(64);
    sqlx::query(
        "INSERT INTO document
             (id, tenant_id, title, kind, status, content_hash, body, meta, publishable,
              category, created_by, updated_by)
         VALUES ($1, $2, $3, 'document', 'active', $4, 'recorded explicit consent', $5, false,
                 'evidence', $6, $6)",
    )
    .bind(id)
    .bind(seeded.tenant_id)
    .bind(title)
    .bind(&content_hash)
    .bind(json!({"kind": "consent_record", "recorded_at": "2026-12-22T00:00:00Z"}))
    .bind(seeded.user_id)
    .execute(&pg.super_pool)
    .await
    .expect("insert the consent document");
    id
}

async fn insert_icp_profile(
    pg: &support::Pg,
    seeded: &support::Seeded,
    strategy_set_id: Uuid,
    source_document_id: Uuid,
) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO icp_profile
             (tenant_id, strategy_set_id, name, summary, source_document_id, created_by,
              updated_by)
         VALUES ($1, $2, $3, 'discovery target profile', $4, $5, $5)
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(strategy_set_id)
    .bind(format!("Discovery ICP {}", Uuid::now_v7().simple()))
    .bind(source_document_id)
    .bind(seeded.user_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the ICP profile")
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

struct DiscoveryFixture {
    pg: support::Pg,
    running: support::Running,
    seeded: support::Seeded,
    board_id: String,
    list_id: String,
    campaign_id: String,
    anchors: CampaignAnchors,
    profile_id: Uuid,
    evidence_one: Uuid,
    evidence_two: Uuid,
    consent_document: Uuid,
}

async fn discovery_fixture() -> DiscoveryFixture {
    let (pg, running, seeded) = fixture().await;
    let (board_id, list_id) = crm_board(&running).await;
    publish_campaign_contract(&pg, &seeded).await;
    let anchors = campaign_anchors(&pg, &running, &seeded).await;
    let (campaign_id, _lead_card_id) = create_campaign(
        &running,
        &seeded,
        &board_id,
        &list_id,
        &anchors,
        "Discovery campaign",
    )
    .await;
    let evidence_one =
        insert_evidence_document(&pg, &seeded, "Acme home page", "https://acme.test/").await;
    let evidence_two =
        insert_evidence_document(&pg, &seeded, "Acme about page", "https://acme.test/about").await;
    let consent_document = insert_consent_document(&pg, &seeded, "Consented contact record").await;
    let profile_id = insert_icp_profile(&pg, &seeded, anchors.strategy_set_id, evidence_one).await;
    DiscoveryFixture {
        pg,
        running,
        seeded,
        board_id,
        list_id,
        campaign_id,
        anchors,
        profile_id,
        evidence_one,
        evidence_two,
        consent_document,
    }
}

/// @verify=DISC.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn discovery_records_typed_company_and_contact_cards_with_sources() {
    let fx = discovery_fixture().await;
    let (status, recorded) = fx
        .running
        .invoke(
            "discovery.record",
            TOKEN,
            json!({
                "campaign_id": fx.campaign_id,
                "icp_profile_id": fx.profile_id,
                "board_id": fx.board_id,
                "list_id": fx.list_id,
                "owner_id": fx.seeded.user_id,
                "companies": [{
                    "name": "Acme Ltd",
                    "domain": "ACME.TEST",
                    "website": "https://acme.test",
                    "attributes": {"employees": "50"},
                    "sources": [
                        {"document_id": fx.evidence_one, "kind": "web_capture"},
                        {"document_id": fx.evidence_two, "kind": "site_analysis"}
                    ]
                }],
                "contacts": [{
                    "name": "Dana Lee",
                    "email": "Dana@Acme.test",
                    "title": "CTO",
                    "company_index": 0,
                    "consent_basis": "public_business_contact",
                    "attributes": {"region": "EU"},
                    "sources": [
                        {"document_id": fx.evidence_one, "kind": "web_capture"}
                    ]
                }]
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "discovery.record: {recorded}");
    let out = output(&recorded);
    let record_id = text(out, "id");
    assert_eq!(out["campaign_id"], json!(fx.campaign_id));
    assert_eq!(out["icp_profile_id"], json!(fx.profile_id.to_string()));
    assert_eq!(out["company_count"], json!(1));
    assert_eq!(out["contact_count"], json!(1));
    let payload = &out["payload"];
    assert_eq!(payload["no_bought_lists"], json!(true));
    assert_eq!(
        payload["target_profile"]["id"],
        json!(fx.profile_id.to_string())
    );

    let company = &payload["companies"][0];
    assert_eq!(company["name"], json!("Acme Ltd"));
    assert_eq!(company["domain"], json!("acme.test"));
    assert_eq!(company["website"], json!("https://acme.test"));
    let company_id = Uuid::parse_str(&text(company, "company_id")).expect("company id");
    let company_card_id = Uuid::parse_str(&text(company, "card_id")).expect("company card id");
    let company_sources = company["sources"].as_array().expect("company sources");
    assert_eq!(company_sources.len(), 2, "{company}");
    assert_eq!(
        company_sources[0]["document_id"],
        json!(fx.evidence_one.to_string())
    );
    assert_eq!(company_sources[0]["kind"], json!("web_capture"));
    assert_eq!(company_sources[0]["content_hash"], json!("a".repeat(64)));
    assert_eq!(company_sources[1]["kind"], json!("site_analysis"));

    let contact = &payload["contacts"][0];
    assert_eq!(contact["name"], json!("Dana Lee"));
    assert_eq!(contact["email"], json!("dana@acme.test"));
    assert_eq!(contact["title"], json!("CTO"));
    assert_eq!(
        contact["company_card_id"],
        json!(company_card_id.to_string())
    );
    assert_eq!(contact["consent_basis"], json!("public_business_contact"));
    assert_eq!(contact["consent_to_contact"], json!(false));
    let contact_id = Uuid::parse_str(&text(contact, "contact_id")).expect("contact id");
    let contact_card_id = Uuid::parse_str(&text(contact, "card_id")).expect("contact card id");
    let mut reported_evidence: Vec<String> = payload["evidence_document_ids"]
        .as_array()
        .expect("evidence_document_ids")
        .iter()
        .map(|id| id.as_str().expect("string id").to_owned())
        .collect();
    reported_evidence.sort();
    let mut expected_evidence = vec![fx.evidence_one.to_string(), fx.evidence_two.to_string()];
    expected_evidence.sort();
    assert_eq!(reported_evidence, expected_evidence);

    // Typed rows and typed cards exist with their fields and sources.
    let (company_name, company_domain, company_attrs): (String, Option<String>, Value) =
        sqlx::query_as(
            "SELECT name, domain, attributes FROM company WHERE tenant_id = $1 AND id = $2",
        )
        .bind(fx.seeded.tenant_id)
        .bind(company_id)
        .fetch_one(&fx.pg.super_pool)
        .await
        .expect("the company row");
    assert_eq!(company_name, "Acme Ltd");
    assert_eq!(company_domain.as_deref(), Some("acme.test"));
    assert_eq!(
        company_attrs["discovery_sources"][0]["document_id"],
        json!(fx.evidence_one.to_string())
    );
    assert_eq!(
        company_attrs["discovery_campaign_id"],
        json!(fx.campaign_id)
    );
    assert_eq!(
        company_attrs["discovery_icp_profile_id"],
        json!(fx.profile_id.to_string())
    );
    let (contact_name, contact_email, contact_title, contact_attrs): (
        String,
        Option<String>,
        Option<String>,
        Value,
    ) = sqlx::query_as(
        "SELECT name, email, title, attributes FROM contact WHERE tenant_id = $1 AND id = $2",
    )
    .bind(fx.seeded.tenant_id)
    .bind(contact_id)
    .fetch_one(&fx.pg.super_pool)
    .await
    .expect("the contact row");
    assert_eq!(contact_name, "Dana Lee");
    assert_eq!(contact_email.as_deref(), Some("dana@acme.test"));
    assert_eq!(contact_title.as_deref(), Some("CTO"));
    assert_eq!(
        contact_attrs["consent_basis"],
        json!("public_business_contact")
    );
    assert_eq!(contact_attrs["consent_to_contact"], json!(false));

    let company_code: String = sqlx::query_scalar(
        "SELECT t.code FROM card c
           JOIN card_type t ON t.tenant_id = c.tenant_id AND t.id = c.card_type_id
          WHERE c.tenant_id = $1 AND c.id = $2",
    )
    .bind(fx.seeded.tenant_id)
    .bind(company_card_id)
    .fetch_one(&fx.pg.super_pool)
    .await
    .expect("the company card type");
    assert_eq!(company_code, "crm_company");
    let contact_code: String = sqlx::query_scalar(
        "SELECT t.code FROM card c
           JOIN card_type t ON t.tenant_id = c.tenant_id AND t.id = c.card_type_id
          WHERE c.tenant_id = $1 AND c.id = $2",
    )
    .bind(fx.seeded.tenant_id)
    .bind(contact_card_id)
    .fetch_one(&fx.pg.super_pool)
    .await
    .expect("the contact card type");
    assert_eq!(contact_code, "crm_contact");
    let link_count = count(
        &fx.pg,
        fx.seeded.tenant_id,
        &format!(
            "SELECT count(*)::bigint FROM contact_company_link
              WHERE tenant_id = $1 AND contact_card_id = '{}' AND company_card_id = '{}' \
                AND relation = 'works_at'",
            contact_card_id, company_card_id
        ),
    )
    .await;
    assert_eq!(link_count, 1, "the typed contact<->company link exists");

    // Trace links make the cards and evidence reachable from the campaign record.
    let campaign_cards = count(
        &fx.pg,
        fx.seeded.tenant_id,
        &format!(
            "SELECT count(*)::bigint FROM trace_link
              WHERE tenant_id = $1 AND from_type = 'campaign' AND from_id = '{}' \
                AND to_type = 'card'",
            fx.campaign_id
        ),
    )
    .await;
    assert_eq!(
        campaign_cards, 2,
        "both cards are trace-linked to the campaign"
    );
    let card_evidence = count(
        &fx.pg,
        fx.seeded.tenant_id,
        &format!(
            "SELECT count(*)::bigint FROM trace_link
              WHERE tenant_id = $1 AND from_type = 'card' AND from_id IN ('{}', '{}') \
                AND to_type = 'document'",
            company_card_id, contact_card_id
        ),
    )
    .await;
    assert!(
        card_evidence >= 3,
        "each card cites its evidence documents: {card_evidence}"
    );

    // Read back through discovery.get and discovery.list.
    let (status, fetched) = fx
        .running
        .invoke(
            "discovery.get",
            TOKEN,
            json!({"campaign_id": fx.campaign_id, "discovery_id": record_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "discovery.get: {fetched}");
    assert_eq!(output(&fetched)["payload"], out["payload"]);
    let (status, listed) = fx
        .running
        .invoke(
            "discovery.list",
            TOKEN,
            json!({"campaign_id": fx.campaign_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "discovery.list: {listed}");
    let items = output(&listed)["items"].as_array().expect("items");
    assert_eq!(items.len(), 1, "{listed}");
    assert_eq!(items[0]["id"], json!(record_id));

    // Append-only in the database: UPDATE and DELETE are refused with 23514.
    let record_uuid = Uuid::parse_str(&record_id).expect("record id");
    let update = sqlx::query(
        "UPDATE discovery_record SET company_count = 99 WHERE tenant_id = $1 AND id = $2",
    )
    .bind(fx.seeded.tenant_id)
    .bind(record_uuid)
    .execute(&fx.pg.super_pool)
    .await;
    assert_eq!(
        update.as_ref().err().and_then(sqlstate).as_deref(),
        Some("23514"),
        "append-only discovery update is refused: {update:?}"
    );
    let delete = sqlx::query("DELETE FROM discovery_record WHERE tenant_id = $1 AND id = $2")
        .bind(fx.seeded.tenant_id)
        .bind(record_uuid)
        .execute(&fx.pg.super_pool)
        .await;
    assert_eq!(
        delete.as_ref().err().and_then(sqlstate).as_deref(),
        Some("23514"),
        "append-only discovery delete is refused: {delete:?}"
    );
    let (enabled, forced): (bool, bool) = sqlx::query_as(
        "SELECT relrowsecurity, relforcerowsecurity FROM pg_class WHERE relname = 'discovery_record'",
    )
    .fetch_one(&fx.pg.super_pool)
    .await
    .expect("pg_class row for discovery_record");
    assert!(enabled, "discovery_record has ENABLE ROW LEVEL SECURITY");
    assert!(forced, "discovery_record has FORCE ROW LEVEL SECURITY");
}

/// @verify=DISC.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn discovery_fails_closed_on_missing_or_unusable_sources_and_foreign_rows() {
    let fx = discovery_fixture().await;
    let base = |companies: Value, contacts: Value| {
        json!({
            "campaign_id": fx.campaign_id,
            "icp_profile_id": fx.profile_id,
            "board_id": fx.board_id,
            "list_id": fx.list_id,
            "owner_id": fx.seeded.user_id,
            "companies": companies,
            "contacts": contacts
        })
    };
    async fn assert_nothing_written(fx: &DiscoveryFixture) {
        assert_eq!(
            count(
                &fx.pg,
                fx.seeded.tenant_id,
                "SELECT count(*)::bigint FROM discovery_record WHERE tenant_id = $1"
            )
            .await,
            0,
            "a refused discovery writes no discovery_record row"
        );
        assert_eq!(
            count(
                &fx.pg,
                fx.seeded.tenant_id,
                "SELECT count(*)::bigint FROM company WHERE tenant_id = $1"
            )
            .await,
            0,
            "a refused discovery writes no company"
        );
        assert_eq!(
            count(
                &fx.pg,
                fx.seeded.tenant_id,
                "SELECT count(*)::bigint FROM contact WHERE tenant_id = $1"
            )
            .await,
            0,
            "a refused discovery writes no contact"
        );
    }

    // Empty run.
    let (status, refused) = fx
        .running
        .invoke(
            "discovery.record",
            TOKEN,
            base(json!([]), json!([])),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(
        refused["errors"][0]["code"],
        json!("discovery_empty"),
        "{refused}"
    );
    assert_nothing_written(&fx).await;

    // A company with no source.
    let (status, refused) = fx
        .running
        .invoke(
            "discovery.record",
            TOKEN,
            base(json!([{"name": "No Source Co", "sources": []}]), json!([])),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(
        refused["errors"][0]["code"],
        json!("discovery_source_required"),
        "{refused}"
    );
    assert_nothing_written(&fx).await;

    // A missing/foreign source document (random id resolves to None in the tenant).
    let (status, refused) = fx
        .running
        .invoke(
            "discovery.record",
            TOKEN,
            base(
                json!([{
                    "name": "Missing Source Co",
                    "sources": [{"document_id": Uuid::now_v7(), "kind": "web_capture"}]
                }]),
                json!([]),
            ),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(
        refused["errors"][0]["code"],
        json!("discovery_source_missing"),
        "{refused}"
    );
    assert_nothing_written(&fx).await;

    // A source document that is not in the evidence category (a bought list or arbitrary doc
    // has no evidence document path).
    let not_evidence: Uuid = sqlx::query_scalar(
        "INSERT INTO document (tenant_id, title, kind, status, body, meta, category)
         VALUES ($1, 'Bought list', 'document', 'active', 'name,email', '{}'::jsonb, NULL)
         RETURNING id",
    )
    .bind(fx.seeded.tenant_id)
    .fetch_one(&fx.pg.super_pool)
    .await
    .expect("the non-evidence document");
    let (status, refused) = fx
        .running
        .invoke(
            "discovery.record",
            TOKEN,
            base(
                json!([{
                    "name": "Not Evidence Co",
                    "sources": [{"document_id": not_evidence, "kind": "web_capture"}]
                }]),
                json!([]),
            ),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(
        refused["errors"][0]["code"],
        json!("discovery_source_not_evidence"),
        "{refused}"
    );
    assert_nothing_written(&fx).await;

    // An inactive evidence document.
    let inactive_id = Uuid::now_v7();
    sqlx::query(
        "INSERT INTO document (id, tenant_id, title, kind, status, content_hash, body, meta,
                               category)
         VALUES ($1, $2, 'Deleted evidence', 'document', 'deleted', $3, 'old capture',
                 '{}'::jsonb, 'evidence')",
    )
    .bind(inactive_id)
    .bind(fx.seeded.tenant_id)
    .bind("b".repeat(64))
    .execute(&fx.pg.super_pool)
    .await
    .expect("the inactive evidence document");
    let (status, refused) = fx
        .running
        .invoke(
            "discovery.record",
            TOKEN,
            base(
                json!([{
                    "name": "Inactive Source Co",
                    "sources": [{"document_id": inactive_id, "kind": "web_capture"}]
                }]),
                json!([]),
            ),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(
        refused["errors"][0]["code"],
        json!("discovery_source_inactive"),
        "{refused}"
    );
    assert_nothing_written(&fx).await;

    // A bought-list / unknown source kind is outside the closed vocabulary.
    let (status, refused) = fx
        .running
        .invoke(
            "discovery.record",
            TOKEN,
            base(
                json!([{
                    "name": "Bought List Co",
                    "sources": [{"document_id": fx.evidence_one, "kind": "bought_list"}]
                }]),
                json!([]),
            ),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    assert_nothing_written(&fx).await;

    // Explicit consent without a consent_record source is refused.
    let (status, refused) = fx
        .running
        .invoke(
            "discovery.record",
            TOKEN,
            base(
                json!([]),
                json!([{
                    "name": "Unproven Consent",
                    "email": "consent@example.test",
                    "consent_basis": "explicit_consent",
                    "sources": [{"document_id": fx.evidence_one, "kind": "web_capture"}]
                }]),
            ),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(
        refused["errors"][0]["code"],
        json!("discovery_consent_evidence_required"),
        "{refused}"
    );
    assert_nothing_written(&fx).await;

    // A reserved attribute key is refused.
    let (status, refused) = fx
        .running
        .invoke(
            "discovery.record",
            TOKEN,
            base(
                json!([{
                    "name": "Reserved Attr Co",
                    "attributes": {"discovery_sources": []},
                    "sources": [{"document_id": fx.evidence_one, "kind": "web_capture"}]
                }]),
                json!([]),
            ),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(
        refused["errors"][0]["code"],
        json!("reserved_attribute"),
        "{refused}"
    );
    assert_nothing_written(&fx).await;

    // A contact company_index outside the companies list is refused.
    let (status, refused) = fx
        .running
        .invoke(
            "discovery.record",
            TOKEN,
            base(
                json!([]),
                json!([{
                    "name": "Dangling Contact",
                    "company_index": 3,
                    "sources": [{"document_id": fx.evidence_one, "kind": "web_capture"}]
                }]),
            ),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    assert_nothing_written(&fx).await;

    // A campaign anchored to another target profile refuses the mismatch.
    let other_profile = insert_icp_profile(
        &fx.pg,
        &fx.seeded,
        fx.anchors.strategy_set_id,
        fx.evidence_one,
    )
    .await;
    sqlx::query("UPDATE campaign SET icp_profile_id = $1 WHERE tenant_id = $2 AND id = $3")
        .bind(other_profile)
        .bind(fx.seeded.tenant_id)
        .bind(Uuid::parse_str(&fx.campaign_id).expect("campaign id"))
        .execute(&fx.pg.super_pool)
        .await
        .expect("anchor the campaign to the other profile");
    let (status, refused) = fx
        .running
        .invoke(
            "discovery.record",
            TOKEN,
            base(
                json!([{
                    "name": "Mismatch Co",
                    "sources": [{"document_id": fx.evidence_one, "kind": "web_capture"}]
                }]),
                json!([]),
            ),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(
        refused["errors"][0]["code"],
        json!("target_profile_mismatch"),
        "{refused}"
    );
    assert_nothing_written(&fx).await;
    sqlx::query("UPDATE campaign SET icp_profile_id = NULL WHERE tenant_id = $1 AND id = $2")
        .bind(fx.seeded.tenant_id)
        .bind(Uuid::parse_str(&fx.campaign_id).expect("campaign id"))
        .execute(&fx.pg.super_pool)
        .await
        .expect("clear the profile anchor");

    // Foreign campaign and foreign target profile are refused 404.
    let other = support::seed(&fx.pg, "dev-b", "bob", "Bob").await;
    let other_campaign: Uuid = sqlx::query_scalar(
        "INSERT INTO campaign (tenant_id, name, accountable_seat)
         VALUES ($1, 'Other tenant discovery campaign', $2) RETURNING id",
    )
    .bind(other.tenant_id)
    .bind(other.user_id)
    .fetch_one(&fx.pg.super_pool)
    .await
    .expect("the other tenant campaign");
    let (status, refused) = fx
        .running
        .invoke(
            "discovery.record",
            TOKEN,
            json!({
                "campaign_id": other_campaign,
                "icp_profile_id": fx.profile_id,
                "board_id": fx.board_id,
                "list_id": fx.list_id,
                "owner_id": fx.seeded.user_id,
                "companies": [{
                    "name": "Foreign Campaign Co",
                    "sources": [{"document_id": fx.evidence_one, "kind": "web_capture"}]
                }],
                "contacts": []
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 404, "{refused}");
    let (status, refused) = fx
        .running
        .invoke(
            "discovery.record",
            TOKEN,
            json!({
                "campaign_id": fx.campaign_id,
                "icp_profile_id": Uuid::now_v7(),
                "board_id": fx.board_id,
                "list_id": fx.list_id,
                "owner_id": fx.seeded.user_id,
                "companies": [{
                    "name": "Foreign Profile Co",
                    "sources": [{"document_id": fx.evidence_one, "kind": "web_capture"}]
                }],
                "contacts": []
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 404, "{refused}");
    assert_nothing_written(&fx).await;

    // A caller relabeling an arbitrary evidence document as a consent_record source is refused
    // server-side (document.meta.kind must be consent_record); nothing is written.
    let (status, refused) = fx
        .running
        .invoke(
            "discovery.record",
            TOKEN,
            base(
                json!([]),
                json!([{
                    "name": "Relabeled Contact",
                    "email": "relabeled@example.test",
                    "consent_basis": "explicit_consent",
                    "sources": [{"document_id": fx.evidence_one, "kind": "consent_record"}]
                }]),
            ),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(
        refused["errors"][0]["code"],
        json!("discovery_consent_document_required"),
        "{refused}"
    );
    assert_nothing_written(&fx).await;

    // A contact with explicit consent and a consent_record source is accepted and records
    // consent_to_contact true; the record carries it honestly.
    let (status, accepted) = fx
        .running
        .invoke(
            "discovery.record",
            TOKEN,
            base(
                json!([]),
                json!([{
                    "name": "Consented Contact",
                    "email": "consented@example.test",
                    "consent_basis": "explicit_consent",
                    "sources": [
                        {"document_id": fx.consent_document, "kind": "consent_record"}
                    ]
                }]),
            ),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "discovery.record: {accepted}");
    assert_eq!(
        output(&accepted)["payload"]["contacts"][0]["consent_to_contact"],
        json!(true)
    );
    assert_eq!(
        output(&accepted)["payload"]["contacts"][0]["consent_basis"],
        json!("explicit_consent")
    );

    // Reads are tenant-scoped: foreign campaigns and foreign/absent records are 404.
    let record_id = text(output(&accepted), "id");
    let (status, refused) = fx
        .running
        .invoke(
            "discovery.get",
            TOKEN,
            json!({"campaign_id": fx.campaign_id, "discovery_id": Uuid::now_v7()}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 404, "{refused}");
    let (status, refused) = fx
        .running
        .invoke(
            "discovery.get",
            TOKEN,
            json!({"campaign_id": other_campaign, "discovery_id": record_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 404, "{refused}");
    let (status, refused) = fx
        .running
        .invoke(
            "discovery.list",
            TOKEN,
            json!({"campaign_id": other_campaign}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 404, "{refused}");
}

/// @verify=DISC.3
#[test]
fn discovery_schemas_are_closed_and_the_prepared_procedure_uses_registered_actions() {
    let registry = conveyor_actions::registry::registry();
    let record_spec = registry
        .get("discovery.record")
        .expect("discovery.record is registered");
    let schema = record_spec.input.json();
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
            "board_id".to_owned(),
            "campaign_id".to_owned(),
            "companies".to_owned(),
            "contacts".to_owned(),
            "icp_profile_id".to_owned(),
            "list_id".to_owned(),
            "owner_id".to_owned(),
        ],
        "discovery.record input schema: {schema}"
    );
    for spec_name in ["discovery.get", "discovery.list"] {
        assert!(
            registry.get(spec_name).is_some(),
            "{spec_name} is registered"
        );
    }
    let get_schema = registry
        .get("discovery.get")
        .expect("discovery.get")
        .input
        .json();
    let mut get_properties: Vec<String> = get_schema["properties"]
        .as_object()
        .expect("properties")
        .keys()
        .cloned()
        .collect();
    get_properties.sort();
    assert_eq!(
        get_properties,
        vec!["campaign_id".to_owned(), "discovery_id".to_owned()],
        "discovery.get input schema: {get_schema}"
    );

    // The seeded procedure definition names only actions the compiled registry resolves.
    let root = env!("CARGO_MANIFEST_DIR");
    let path = format!("{root}/../../docs/plans/merqi/M4/discovery-procedure.json");
    let raw = std::fs::read_to_string(&path).unwrap_or_else(|error| panic!("read {path}: {error}"));
    let definition: Value =
        serde_json::from_str(&raw).unwrap_or_else(|error| panic!("parse {path}: {error}"));
    let steps = definition["procedure"]["steps"]
        .as_array()
        .expect("procedure steps");
    assert!(!steps.is_empty(), "the seeded procedure has steps");
    let mut actions = Vec::new();
    for step in steps {
        let action = step["action"]
            .as_str()
            .unwrap_or_else(|| panic!("step action in {step}"));
        assert!(
            registry.get(action).is_some(),
            "seeded procedure names a registered action: {action}"
        );
        actions.push(action.to_owned());
    }
    assert!(
        actions
            .iter()
            .any(|action| action.as_str() == "research.web_capture")
    );
    assert!(
        actions
            .iter()
            .any(|action| action.as_str() == "discovery.record")
    );
    assert!(
        actions
            .iter()
            .all(|action| action.as_str() != "bought_list")
    );
    assert_eq!(definition["rules"]["no_bought_lists"], json!(true));
    assert_eq!(definition["rules"]["evidence_required"], json!(true));
    assert_eq!(definition["status"], json!("seeded"));
    assert!(
        definition["rules"]["seed_wiring"]
            .as_str()
            .is_some_and(|note| !note.trim().is_empty()),
        "the definition records the seed wiring: {definition}"
    );
    assert!(
        definition["rules"].get("no_seed_edit").is_none(),
        "the definition no longer carries the seed handoff note"
    );

    // The committed content-procedure seed carries the same procedure row, in the same shape
    // as the other procedures, and names only registered actions.
    let seed_path = format!("{root}/../../seed/content-produce-procedures.json");
    let seed_raw = std::fs::read_to_string(&seed_path)
        .unwrap_or_else(|error| panic!("read {seed_path}: {error}"));
    let seed: Value = serde_json::from_str(&seed_raw)
        .unwrap_or_else(|error| panic!("parse {seed_path}: {error}"));
    let mut seeded_rows = Vec::new();
    for section in ["stages", "procedures"] {
        let rows = seed[section]
            .as_array()
            .unwrap_or_else(|| panic!("{section} is an array in {seed_path}"));
        for row in rows {
            if row["key"] == json!("merqi.marketing.target_discovery") {
                seeded_rows.push((section, row));
            }
        }
    }
    assert_eq!(
        seeded_rows.len(),
        1,
        "the seeded target discovery row appears exactly once: {seed_path}"
    );
    let (section, seeded_row) = seeded_rows[0];
    assert_eq!(section, "procedures");
    assert_eq!(
        seeded_row["title"],
        json!("Target discovery and enrichment")
    );
    assert!(
        seeded_row["description"]
            .as_str()
            .is_some_and(|description| !description.trim().is_empty()),
        "the seeded row carries a description: {seeded_row}"
    );
    let seeded_steps = seeded_row["steps"].as_array().expect("seeded steps");
    assert_eq!(seeded_steps.len(), actions.len());
    let seeded_actions: Vec<String> = seeded_steps
        .iter()
        .map(|step| {
            step["action"]
                .as_str()
                .unwrap_or_else(|| panic!("seeded step action in {step}"))
                .to_owned()
        })
        .collect();
    assert_eq!(seeded_actions, actions);
    for step in seeded_steps {
        let action = step["action"].as_str().expect("seeded step action");
        assert!(
            registry.get(action).is_some(),
            "seeded step names a registered action: {action}"
        );
        assert!(
            step["input_template"].is_object(),
            "seeded step carries an input template: {step}"
        );
    }
    assert_eq!(
        seeded_steps[1]["input_template"]["document_id"],
        json!("{{steps.1.output.document_id}}")
    );
    for field in [
        "campaign_id",
        "icp_profile_id",
        "board_id",
        "list_id",
        "owner_id",
        "companies",
        "contacts",
    ] {
        assert!(
            seeded_steps[2]["input_template"].get(field).is_some(),
            "seeded discovery step passes {field}: {}",
            seeded_steps[2]
        );
    }
}

/// @verify=DISC.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn seeded_discovery_procedure_publishes_sop_and_process() {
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

    let mut tx = conveyor_store::begin_scoped(&pg.owner, seeded.tenant)
        .await
        .expect("scope the seeded procedure check");
    let sop = conveyor_store::procedure::published_by_key_tx(
        &mut tx,
        seeded.tenant,
        "merqi.marketing.target_discovery",
    )
    .await
    .expect("resolve the published SOP")
    .expect("the seeded target discovery SOP is published");
    assert_eq!(sop.status, "published");
    let process = conveyor_store::process::published_by_key_tx(
        &mut tx,
        seeded.tenant,
        "merqi.marketing.target_discovery",
    )
    .await
    .expect("resolve the published process")
    .expect("the seeded target discovery process is published");
    assert_eq!(process.status, "published");
    let steps = conveyor_store::process::list_steps_tx(&mut tx, seeded.tenant, process.id)
        .await
        .expect("list the seeded process steps");
    let actions: Vec<String> = steps
        .iter()
        .map(|step| step.action.clone().unwrap_or_default())
        .collect();
    assert_eq!(
        actions,
        vec![
            "research.web_capture".to_owned(),
            "analyse.site".to_owned(),
            "discovery.record".to_owned(),
        ],
        "the seeded process carries the three executable steps in order"
    );
    assert!(
        steps.iter().all(|step| step.procedure_id.is_some()),
        "every seeded step binds a published SOP"
    );
    tx.commit()
        .await
        .expect("commit the seeded procedure check");
}
