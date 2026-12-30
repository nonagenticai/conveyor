//! AS-31 — marketing campaign and lead intake acceptance (conveyor#2719).
//!
//! `cargo test -p conveyor-actions --test campaign_lead`.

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
                "title": format!("Marketing pipeline {}", Uuid::now_v7().simple()),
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

/// C-U4 fixtures: an anchored strategy set, a published course-of-action model element and the
/// programme/project a campaign carries.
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
    .bind(format!("Campaign programme {suffix}"))
    .bind(seeded.user_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("campaign programme");
    let project_id: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name, programme_id)
         VALUES ($1, $2, 'Campaign project', $3) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(format!("CAMP-{}", &suffix[..8]))
    .bind(programme_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("campaign project");
    support::campaign::open_work_package(pg, seeded, project_id).await;
    let (status, set) = running
        .invoke(
            "strategy.set_create",
            TOKEN,
            json!({
                "subject": "conveyor",
                "title": format!("Campaign strategy set {suffix}"),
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
                "title": format!("Campaign COA model {suffix}"),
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

async fn count(pg: &support::Pg, tenant: Uuid, sql: &str) -> i64 {
    sqlx::query_scalar(sqlx::AssertSqlSafe(sql.to_owned()))
        .bind(tenant)
        .fetch_one(&pg.super_pool)
        .await
        .expect("count rows")
}

/// @verify=PBI-31.1 — a reviewed brief becomes one campaign row and one typed lead card.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_brief_writes_one_campaign_and_one_typed_lead() {
    let (pg, running, seeded) = fixture().await;
    let (board_id, intake_id) = crm_board(&running).await;
    publish_campaign_contract(&pg, &seeded).await;
    let anchors = campaign_anchors(&pg, &running, &seeded).await;

    let (status, created) = running
        .invoke(
            "campaign.create",
            TOKEN,
            json!({
                "name": "Spring campaign",
                "brief": {"reviewed": true, "objective": "launch the spring offer"},
                "accountable_seat": seeded.user_id,
                "strategy_set_id": anchors.strategy_set_id,
                "course_of_action_element_id": anchors.course_of_action_element_id,
                "programme_id": anchors.programme_id,
                "project_id": anchors.project_id,
                "board_id": board_id,
                "list_id": intake_id,
                "lead_name": "Ada at Analytical Engines",
                "lead_email": "ada@analytical.example",
                "lead_consent": true,
                "lead_source": "reviewed-brief"
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    let campaign_id = text(output(&created), "campaign_id");
    let lead_card_id = text(output(&created), "lead_card_id");
    assert_eq!(output(&created)["consent_to_contact"], true, "{created}");

    let campaigns: i64 =
        sqlx::query_scalar("SELECT count(*) FROM campaign WHERE tenant_id = $1 AND id = $2")
            .bind(seeded.tenant_id)
            .bind(Uuid::parse_str(&campaign_id).expect("campaign id"))
            .fetch_one(&pg.super_pool)
            .await
            .expect("count campaigns");
    assert_eq!(campaigns, 1, "exactly one campaign row is written");

    let typed_cards: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM card c
           JOIN card_type t ON t.tenant_id = c.tenant_id AND t.id = c.card_type_id
          WHERE c.tenant_id = $1 AND c.id = $2 AND t.code = 'crm_lead'",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(&lead_card_id).expect("lead card id"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("count typed lead cards");
    assert_eq!(typed_cards, 1, "the lead is one typed crm_lead card");

    let fields: Vec<(String, Value)> = sqlx::query_as(
        "SELECT f.name, v.content
           FROM custom_field f
           JOIN custom_field_value v
             ON v.tenant_id = f.tenant_id AND v.custom_field_id = f.id
          WHERE f.tenant_id = $1 AND v.card_id = $2
          ORDER BY f.name",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(&lead_card_id).expect("lead card id"))
    .fetch_all(&pg.super_pool)
    .await
    .expect("read typed lead fields");
    assert!(
        fields.len() >= 6,
        "the lead card carries its custom fields: {fields:?}"
    );
    assert!(
        fields
            .iter()
            .any(|(name, value)| name.as_str() == "accountable_seat"
                && value == &json!(seeded.user_id.to_string())),
        "the accountable seat is recorded on the typed card: {fields:?}"
    );
    assert!(
        fields
            .iter()
            .any(|(name, value)| name.as_str() == "source" && value == &json!("reviewed-brief")),
        "the source is recorded on the typed card: {fields:?}"
    );
    assert!(
        fields
            .iter()
            .any(|(name, value)| name.as_str() == "consent_to_contact" && value == &json!(true)),
        "the consent is recorded on the typed card: {fields:?}"
    );

    let leads = count(
        &pg,
        seeded.tenant_id,
        "SELECT count(*) FROM lead WHERE tenant_id = $1",
    )
    .await;
    assert_eq!(leads, 1, "one lead row accompanies the typed lead card");
}

/// @verify=PBI-31.2 — a lead without a recorded consent or accountable seat is refused 422.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_lead_without_consent_or_owner_is_refused() {
    let (pg, running, seeded) = fixture().await;
    let (board_id, intake_id) = crm_board(&running).await;
    let cards_before = count(
        &pg,
        seeded.tenant_id,
        "SELECT count(*) FROM card WHERE tenant_id = $1",
    )
    .await;

    for (label, input) in [
        (
            "no consent",
            json!({
                "name": "Unconsented lead",
                "board_id": board_id,
                "list_id": intake_id,
                "accountable_seat": seeded.user_id,
                "consent_to_contact": false,
            }),
        ),
        (
            "no accountable seat",
            json!({
                "name": "Ownerless lead",
                "board_id": board_id,
                "list_id": intake_id,
                "consent_to_contact": true,
            }),
        ),
    ] {
        let (status, body) = running
            .invoke("lead.intake", TOKEN, input, None, None, None)
            .await;
        assert_eq!(status, 422, "{label}: {body}");
    }

    let campaigns = count(
        &pg,
        seeded.tenant_id,
        "SELECT count(*) FROM campaign WHERE tenant_id = $1",
    )
    .await;
    let leads = count(
        &pg,
        seeded.tenant_id,
        "SELECT count(*) FROM lead WHERE tenant_id = $1",
    )
    .await;
    let cards = count(
        &pg,
        seeded.tenant_id,
        "SELECT count(*) FROM card WHERE tenant_id = $1",
    )
    .await;
    assert_eq!(campaigns, 0, "a refused lead intake writes no campaign row");
    assert_eq!(leads, 0, "a refused lead intake writes no lead row");
    assert_eq!(
        cards, cards_before,
        "a refused lead intake writes no card row"
    );
}

/// @verify=PBI-31.3 — a campaign with no published contract fails closed naming the contract.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_missing_campaign_contract_fails_closed() {
    let (pg, running, seeded) = fixture().await;
    let (board_id, intake_id) = crm_board(&running).await;
    let anchors = campaign_anchors(&pg, &running, &seeded).await;
    let cards_before = count(
        &pg,
        seeded.tenant_id,
        "SELECT count(*) FROM card WHERE tenant_id = $1",
    )
    .await;
    let model_calls_before = count(
        &pg,
        seeded.tenant_id,
        "SELECT count(*) FROM inference_call WHERE tenant_id = $1",
    )
    .await;

    let (status, body) = running
        .invoke(
            "campaign.create",
            TOKEN,
            json!({
                "name": "No contract campaign",
                "brief": {"reviewed": true},
                "accountable_seat": seeded.user_id,
                "strategy_set_id": anchors.strategy_set_id,
                "course_of_action_element_id": anchors.course_of_action_element_id,
                "programme_id": anchors.programme_id,
                "project_id": anchors.project_id,
                "board_id": board_id,
                "list_id": intake_id,
                "lead_name": "Blocked lead",
                "lead_consent": true
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{body}");
    let rendered = body.to_string();
    assert!(
        rendered.contains("campaign contract"),
        "the refusal names the missing campaign contract: {rendered}"
    );
    assert_eq!(
        body.get("type").and_then(Value::as_str),
        Some("campaign_contract_missing"),
        "{body}"
    );

    let campaigns = count(
        &pg,
        seeded.tenant_id,
        "SELECT count(*) FROM campaign WHERE tenant_id = $1",
    )
    .await;
    let leads = count(
        &pg,
        seeded.tenant_id,
        "SELECT count(*) FROM lead WHERE tenant_id = $1",
    )
    .await;
    let cards = count(
        &pg,
        seeded.tenant_id,
        "SELECT count(*) FROM card WHERE tenant_id = $1",
    )
    .await;
    let model_calls = count(
        &pg,
        seeded.tenant_id,
        "SELECT count(*) FROM inference_call WHERE tenant_id = $1",
    )
    .await;
    assert_eq!(
        campaigns, 0,
        "a failed-closed campaign writes no campaign row"
    );
    assert_eq!(leads, 0, "a failed-closed campaign writes no lead row");
    assert_eq!(
        cards, cards_before,
        "a failed-closed campaign writes no lead card"
    );
    assert_eq!(
        model_calls, model_calls_before,
        "the refusal happens before any model call"
    );
}

/// @verify=PBI-31.4 — pull-based intake refuses an unconsented outbound step and sends no message.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_unconsented_outbound_step_is_refused() {
    let (pg, running, seeded) = fixture().await;
    let (board_id, intake_id) = crm_board(&running).await;
    publish_campaign_contract(&pg, &seeded).await;
    let anchors = campaign_anchors(&pg, &running, &seeded).await;

    let (status, created) = running
        .invoke(
            "campaign.create",
            TOKEN,
            json!({
                "name": "Pull campaign",
                "brief": {"reviewed": true, "objective": "pull-based intake"},
                "accountable_seat": seeded.user_id,
                "strategy_set_id": anchors.strategy_set_id,
                "course_of_action_element_id": anchors.course_of_action_element_id,
                "programme_id": anchors.programme_id,
                "project_id": anchors.project_id,
                "board_id": board_id,
                "list_id": intake_id,
                "lead_name": "Unconsented lead",
                "lead_email": "unconsented@example.test",
                "lead_consent": false
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{created}");
    let lead_card_id = text(output(&created), "lead_card_id");

    let (status, refused) = running
        .invoke(
            "messages.send",
            TOKEN,
            json!({
                "recipients": [seeded.user_id.to_string()],
                "channel_kind": "web",
                "body": "Outbound step",
                "lead_card_id": lead_card_id
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(
        refused.get("type").and_then(Value::as_str),
        Some("lead_not_consented"),
        "{refused}"
    );

    let messages = count(
        &pg,
        seeded.tenant_id,
        "SELECT count(*) FROM message WHERE tenant_id = $1",
    )
    .await;
    let deliveries = count(
        &pg,
        seeded.tenant_id,
        "SELECT count(*) FROM delivery WHERE tenant_id = $1",
    )
    .await;
    assert_eq!(messages, 0, "no message is sent for an unconsented lead");
    assert_eq!(
        deliveries, 0,
        "no delivery is enqueued for an unconsented lead"
    );
}
