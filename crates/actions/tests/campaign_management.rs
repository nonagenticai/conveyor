//! WP-IGC — campaign management lifecycle, schedule, targets and members (migration 0259).
//!
//! Source-complete integration tests; runtime execution is pending preflight
//! (`cargo test -p conveyor-actions --test campaign_management`).
//!
//! @verify=CAMGMT.1 `campaign.lifecycle_get`, `campaign.pause`, `campaign.resume`,
//!                 `campaign.close`, `campaign.archive` and `campaign.transition_list` move one
//!                 campaign through the closed lifecycle (`active -> paused -> active -> closed
//!                 -> archived`), refuse invalid transitions 409, append an immutable
//!                 `campaign_transition` row per write (UPDATE/DELETE refused by the trigger),
//!                 and stay tenant-scoped with ENABLE + FORCE RLS and composite tenant FKs.
//! @verify=CAMGMT.2 `campaign.update`, `campaign.schedule_set`, `campaign.target_add/list` and
//!                 `campaign.member_add/list` update the reviewed metadata (including a
//!                 forward-compatible `budget_id` and `icp_profile_id`), set and clear a valid
//!                 schedule window, assign typed/ref targets and active tenant members
//!                 idempotently (duplicates refused 409), and refuse every edit once closed or
//!                 archived; every write and read is tenant-scoped.
//! @verify=CAMGMT.3 inputs are closed (`deny_unknown_fields` refuses unknown fields 422 with
//!                 `unknown_field`, including an attempt to set `lifecycle_status` via update);
//!                 the database refuses an invalid lifecycle status, an inverted schedule window
//!                 and invalid target/member rows (23514), composite tenant FKs refuse foreign
//!                 campaign rows (23503) and the three management tables carry ENABLE + FORCE
//!                 RLS.

mod support;

use serde_json::{Value, json};
use uuid::Uuid;

const TOKEN: &str = "dev:alice";
const TOKEN_CAROL: &str = "dev:carol";

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

fn text(value: &Value, field: &str) -> String {
    value[field]
        .as_str()
        .unwrap_or_else(|| panic!("{field} is not a string in {value}"))
        .to_owned()
}

fn sqlstate(error: &sqlx::Error) -> Option<String> {
    error
        .as_database_error()
        .and_then(|database| database.code())
        .map(|code| code.into_owned())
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
                "title": format!("Management pipeline {}", Uuid::now_v7().simple()),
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

async fn publish_source_document(pg: &support::Pg, seeded: &support::Seeded) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO document
             (tenant_id, title, kind, status, meta, publishable, published_at, published_by)
         VALUES ($1, 'Management source page', 'document', 'active', '{}'::jsonb,
                 true, now(), $2)
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(seeded.user_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("publish a source document")
}

async fn icp_profile(running: &support::Running, strategy_set_id: Uuid, source_id: Uuid) -> String {
    let (status, created) = running
        .invoke(
            "strategy.icp_set",
            TOKEN,
            json!({
                "strategy_set_id": strategy_set_id,
                "name": "Campaign ICP",
                "summary": "Owner-led product companies",
                "source_id": source_id,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "strategy.icp_set: {created}");
    text(output(&created), "id")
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
    .bind(format!("Management programme {suffix}"))
    .bind(seeded.user_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("campaign programme");
    let project_id: Uuid = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name, programme_id)
         VALUES ($1, $2, 'Management project', $3) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(format!("CMGMT-{}", &suffix[..8]))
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
                "title": format!("Management strategy set {suffix}"),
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
                "title": format!("Management COA model {suffix}"),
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
) -> String {
    let (status, created) = running
        .invoke(
            "campaign.create",
            TOKEN,
            json!({
                "name": name,
                "brief": {"reviewed": true, "objective": "campaign management"},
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
    text(output(&created), "campaign_id")
}

async fn count_rows(pg: &support::Pg, table: &str, tenant_id: Uuid) -> i64 {
    let sql = format!("SELECT count(*)::bigint FROM {table} WHERE tenant_id = $1");
    sqlx::query_scalar(sqlx::AssertSqlSafe(sql))
        .bind(tenant_id)
        .fetch_one(&pg.super_pool)
        .await
        .unwrap_or_else(|error| panic!("count {table}: {error}"))
}

async fn assert_rls_forced(pg: &support::Pg, table: &str) {
    let (enabled, forced): (bool, bool) = sqlx::query_as(
        "SELECT relrowsecurity, relforcerowsecurity FROM pg_class WHERE relname = $1",
    )
    .bind(table)
    .fetch_one(&pg.super_pool)
    .await
    .unwrap_or_else(|error| panic!("pg_class row for {table}: {error}"));
    assert!(enabled, "{table} has ENABLE ROW LEVEL SECURITY");
    assert!(forced, "{table} has FORCE ROW LEVEL SECURITY");
}

async fn other_tenant_campaign(pg: &support::Pg, other: &support::Seeded) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO campaign (tenant_id, name, accountable_seat)
         VALUES ($1, 'Other tenant campaign', $2) RETURNING id",
    )
    .bind(other.tenant_id)
    .bind(other.user_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("other tenant campaign")
}

async fn fixture_campaign() -> (
    support::Pg,
    support::Running,
    support::Seeded,
    CampaignAnchors,
    String,
) {
    let (pg, running, seeded) = fixture().await;
    let (board_id, intake_id) = crm_board(&running).await;
    publish_campaign_contract(&pg, &seeded).await;
    let anchors = campaign_anchors(&pg, &running, &seeded).await;
    let campaign_id = create_campaign(
        &running,
        &seeded,
        &board_id,
        &intake_id,
        &anchors,
        "Managed campaign",
    )
    .await;
    (pg, running, seeded, anchors, campaign_id)
}

/// @verify=CAMGMT.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn campaign_lifecycle_transitions_are_recorded_and_tenant_scoped() {
    let (pg, running, seeded, _anchors, campaign_id) = fixture_campaign().await;

    // A newly created campaign enters the management lifecycle active.
    let (status, initial) = running
        .invoke(
            "campaign.lifecycle_get",
            TOKEN,
            json!({"campaign_id": campaign_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "campaign.lifecycle_get: {initial}");
    let initial_out = output(&initial);
    assert_eq!(initial_out["lifecycle_status"], json!("active"));
    assert_eq!(initial_out["status"], json!("active"));
    let version = initial_out["version"].as_i64().expect("version");
    assert!(initial_out["schedule_start_at"].is_null());
    assert!(initial_out["budget_id"].is_null());

    // pause: active -> paused, appends a transition with the reason.
    let (status, paused) = running
        .invoke(
            "campaign.pause",
            TOKEN,
            json!({"campaign_id": campaign_id, "reason": "season pause"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "campaign.pause: {paused}");
    let paused_out = output(&paused);
    assert_eq!(paused_out["lifecycle_status"], json!("paused"));
    assert_eq!(paused_out["version"], json!(version + 1));
    assert!(
        !paused_out["lifecycle_updated_at"].is_null(),
        "{paused_out}"
    );

    // Pausing an already paused campaign is refused 409.
    let (status, refused) = running
        .invoke(
            "campaign.pause",
            TOKEN,
            json!({"campaign_id": campaign_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(
        refused["type"],
        json!("campaign_status_transition_refused"),
        "{refused}"
    );

    // resume: paused -> active.
    let (status, resumed) = running
        .invoke(
            "campaign.resume",
            TOKEN,
            json!({"campaign_id": campaign_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "campaign.resume: {resumed}");
    assert_eq!(output(&resumed)["lifecycle_status"], json!("active"));
    let (status, refused) = running
        .invoke(
            "campaign.resume",
            TOKEN,
            json!({"campaign_id": campaign_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(
        refused["type"],
        json!("campaign_status_transition_refused"),
        "{refused}"
    );

    // close: active -> closed; pausing a closed campaign is refused.
    let (status, closed) = running
        .invoke(
            "campaign.close",
            TOKEN,
            json!({"campaign_id": campaign_id, "reason": "objective reached"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "campaign.close: {closed}");
    assert_eq!(output(&closed)["lifecycle_status"], json!("closed"));
    let (status, refused) = running
        .invoke(
            "campaign.pause",
            TOKEN,
            json!({"campaign_id": campaign_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(
        refused["type"],
        json!("campaign_status_transition_refused"),
        "{refused}"
    );
    let (status, refused) = running
        .invoke(
            "campaign.close",
            TOKEN,
            json!({"campaign_id": campaign_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(
        refused["type"],
        json!("campaign_status_transition_refused"),
        "{refused}"
    );
    // Edits on a closed campaign are refused as campaign_closed.
    let (status, refused) = running
        .invoke(
            "campaign.update",
            TOKEN,
            json!({"campaign_id": campaign_id, "name": "Closed edit"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(refused["type"], json!("campaign_closed"), "{refused}");

    // archive: closed -> archived (terminal).
    let (status, archived) = running
        .invoke(
            "campaign.archive",
            TOKEN,
            json!({"campaign_id": campaign_id, "reason": "sunset"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "campaign.archive: {archived}");
    assert_eq!(output(&archived)["lifecycle_status"], json!("archived"));
    for action in ["campaign.pause", "campaign.resume", "campaign.close"] {
        let (status, refused) = running
            .invoke(
                action,
                TOKEN,
                json!({"campaign_id": campaign_id}),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 409, "{action} after archive: {refused}");
        assert_eq!(refused["type"], json!("campaign_archived"), "{refused}");
    }
    let (status, refused) = running
        .invoke(
            "campaign.archive",
            TOKEN,
            json!({"campaign_id": campaign_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(refused["type"], json!("campaign_archived"), "{refused}");

    // The transition log records every move, newest first.
    let (status, listed) = running
        .invoke(
            "campaign.transition_list",
            TOKEN,
            json!({"campaign_id": campaign_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "campaign.transition_list: {listed}");
    let items = output(&listed)["items"].as_array().expect("items");
    assert_eq!(items.len(), 4, "{listed}");
    assert_eq!(items[0]["action"], json!("archive"));
    assert_eq!(items[0]["from_status"], json!("closed"));
    assert_eq!(items[0]["to_status"], json!("archived"));
    assert_eq!(items[0]["reason"], json!("sunset"));
    assert_eq!(items[1]["action"], json!("close"));
    assert_eq!(items[1]["from_status"], json!("active"));
    assert_eq!(items[1]["to_status"], json!("closed"));
    assert_eq!(items[2]["action"], json!("resume"));
    assert_eq!(items[2]["from_status"], json!("paused"));
    assert_eq!(items[2]["to_status"], json!("active"));
    assert_eq!(items[3]["action"], json!("pause"));
    assert_eq!(items[3]["from_status"], json!("active"));
    assert_eq!(items[3]["to_status"], json!("paused"));
    assert_eq!(items[3]["reason"], json!("season pause"));
    let transition_id = Uuid::parse_str(&text(&items[0], "id")).expect("transition id");
    assert_eq!(
        count_rows(&pg, "campaign_transition", seeded.tenant_id).await,
        4
    );

    // The transition log is append-only in the database.
    let update = sqlx::query(
        "UPDATE campaign_transition SET reason = 'rewritten'
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(transition_id)
    .execute(&pg.super_pool)
    .await;
    assert_eq!(
        update.as_ref().err().and_then(sqlstate).as_deref(),
        Some("23514"),
        "an append-only transition update is refused: {update:?}"
    );
    let delete = sqlx::query("DELETE FROM campaign_transition WHERE tenant_id = $1 AND id = $2")
        .bind(seeded.tenant_id)
        .bind(transition_id)
        .execute(&pg.super_pool)
        .await;
    assert_eq!(
        delete.as_ref().err().and_then(sqlstate).as_deref(),
        Some("23514"),
        "an append-only transition delete is refused: {delete:?}"
    );

    // Tenant isolation: another tenant cannot read or transition this campaign.
    let other = support::seed(&pg, "dev-b", "carol", "Carol").await;
    let other_campaign = other_tenant_campaign(&pg, &other).await;
    let (status, refused) = running
        .invoke(
            "campaign.pause",
            TOKEN,
            json!({"campaign_id": other_campaign}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 404, "cross-tenant pause: {refused}");
    let (status, refused) = running
        .invoke(
            "campaign.lifecycle_get",
            TOKEN,
            json!({"campaign_id": other_campaign}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 404, "cross-tenant lifecycle_get: {refused}");
    let (status, refused) = running
        .invoke(
            "campaign.transition_list",
            TOKEN,
            json!({"campaign_id": other_campaign}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 404, "cross-tenant transition_list: {refused}");
    let (status, refused) = running
        .invoke(
            "campaign.lifecycle_get",
            TOKEN_CAROL,
            json!({"campaign_id": campaign_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 404, "carol reading alice campaign: {refused}");

    // Composite tenant FK refuses a cross-tenant transition row even with RLS bypassed.
    let cross = sqlx::query(
        "INSERT INTO campaign_transition
             (tenant_id, campaign_id, from_status, to_status, action)
         VALUES ($1, $2, 'active', 'paused', 'pause')",
    )
    .bind(seeded.tenant_id)
    .bind(other_campaign)
    .execute(&pg.super_pool)
    .await;
    assert_eq!(
        cross.as_ref().err().and_then(sqlstate).as_deref(),
        Some("23503"),
        "composite tenant FK refuses a foreign campaign: {cross:?}"
    );

    // The database refuses a lifecycle status outside the closed vocabulary.
    let campaign_uuid = Uuid::parse_str(&campaign_id).expect("campaign id");
    let bogus = sqlx::query("UPDATE campaign SET lifecycle_status = 'bogus' WHERE id = $1")
        .bind(campaign_uuid)
        .execute(&pg.super_pool)
        .await;
    assert_eq!(
        bogus.as_ref().err().and_then(sqlstate).as_deref(),
        Some("23514"),
        "the lifecycle CHECK refuses an unknown status: {bogus:?}"
    );

    for table in ["campaign_transition", "campaign_target", "campaign_member"] {
        assert_rls_forced(&pg, table).await;
    }
}

/// @verify=CAMGMT.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn campaign_management_update_schedule_targets_and_members() {
    let (pg, running, seeded, anchors, campaign_id) = fixture_campaign().await;
    let source_id = publish_source_document(&pg, &seeded).await;
    let profile_id = icp_profile(&running, anchors.strategy_set_id, source_id).await;

    // Empty update, unreviewed brief, non-member seat, nil budget and foreign ICP are refused.
    let (status, refused) = running
        .invoke(
            "campaign.update",
            TOKEN,
            json!({"campaign_id": campaign_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(
        refused["errors"][0]["code"],
        json!("no_change"),
        "{refused}"
    );
    let (status, refused) = running
        .invoke(
            "campaign.update",
            TOKEN,
            json!({"campaign_id": campaign_id, "brief": {"reviewed": false}}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(
        refused["errors"][0]["code"],
        json!("not_reviewed"),
        "{refused}"
    );
    let (status, refused) = running
        .invoke(
            "campaign.update",
            TOKEN,
            json!({"campaign_id": campaign_id, "accountable_seat": Uuid::now_v7()}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(
        refused["errors"][0]["code"],
        json!("invalid_value"),
        "{refused}"
    );
    let (status, refused) = running
        .invoke(
            "campaign.update",
            TOKEN,
            json!({"campaign_id": campaign_id, "budget_id": Uuid::nil()}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(
        refused["errors"][0]["field"],
        json!("budget_id"),
        "{refused}"
    );
    let (status, refused) = running
        .invoke(
            "campaign.update",
            TOKEN,
            json!({"campaign_id": campaign_id, "icp_profile_id": Uuid::now_v7()}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 404, "foreign ICP profile: {refused}");

    // A budget of another campaign is refused 422 budget_mismatch, a missing budget id 422
    // budget_missing (migration 0266 binds the reference to the same campaign).
    let (other_board_id, other_list_id) = crm_board(&running).await;
    let other_campaign_id = create_campaign(
        &running,
        &seeded,
        &other_board_id,
        &other_list_id,
        &anchors,
        "Other managed campaign",
    )
    .await;
    let (status, other_budget) = running
        .invoke(
            "campaign.budget_set",
            TOKEN,
            json!({"campaign_id": other_campaign_id, "ceiling_usd": 10.0}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "campaign.budget_set other: {other_budget}");
    let other_budget_id =
        Uuid::parse_str(&text(output(&other_budget), "id")).expect("other budget id");
    let (status, refused) = running
        .invoke(
            "campaign.update",
            TOKEN,
            json!({"campaign_id": campaign_id, "budget_id": other_budget_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(
        refused["errors"][0]["code"],
        json!("budget_mismatch"),
        "{refused}"
    );
    let (status, refused) = running
        .invoke(
            "campaign.update",
            TOKEN,
            json!({"campaign_id": campaign_id, "budget_id": Uuid::now_v7()}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(
        refused["errors"][0]["code"],
        json!("budget_missing"),
        "{refused}"
    );

    // A valid update changes metadata, stores the forward-compatible budget reference, links
    // the ICP profile and appends an update transition.
    let (status, budget) = running
        .invoke(
            "campaign.budget_set",
            TOKEN,
            json!({"campaign_id": campaign_id, "ceiling_usd": 100.0}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "campaign.budget_set: {budget}");
    let budget_id = Uuid::parse_str(&text(output(&budget), "id")).expect("budget id");
    let (status, updated) = running
        .invoke(
            "campaign.update",
            TOKEN,
            json!({
                "campaign_id": campaign_id,
                "name": "Renamed campaign",
                "brief": {"reviewed": true, "objective": "updated objective"},
                "accountable_seat": seeded.user_id,
                "budget_id": budget_id,
                "icp_profile_id": profile_id,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "campaign.update: {updated}");
    let updated_out = output(&updated);
    assert_eq!(updated_out["name"], json!("Renamed campaign"));
    assert_eq!(
        updated_out["brief"]["objective"],
        json!("updated objective")
    );
    assert_eq!(updated_out["budget_id"], json!(budget_id));
    assert_eq!(updated_out["icp_profile_id"], json!(profile_id));
    assert_eq!(updated_out["lifecycle_status"], json!("active"));
    let (status, transitions) = running
        .invoke(
            "campaign.transition_list",
            TOKEN,
            json!({"campaign_id": campaign_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "transition_list: {transitions}");
    let transition_items = output(&transitions)["items"].as_array().expect("items");
    assert_eq!(transition_items[0]["action"], json!("update"));
    let changed = transition_items[0]["meta"]["changed"]
        .as_array()
        .expect("changed fields");
    assert!(changed.contains(&json!("name")), "{transitions}");
    assert!(changed.contains(&json!("budget_id")), "{transitions}");

    // Schedule window: inverted window refused; valid window stored; both-null clears it.
    let (status, refused) = running
        .invoke(
            "campaign.schedule_set",
            TOKEN,
            json!({
                "campaign_id": campaign_id,
                "starts_at": "2027-02-01T00:00:00Z",
                "ends_at": "2027-01-01T00:00:00Z",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(refused["errors"][0]["field"], json!("ends_at"), "{refused}");
    let (status, scheduled) = running
        .invoke(
            "campaign.schedule_set",
            TOKEN,
            json!({
                "campaign_id": campaign_id,
                "starts_at": "2027-01-01T00:00:00Z",
                "ends_at": "2027-02-01T00:00:00Z",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "campaign.schedule_set: {scheduled}");
    let scheduled_out = output(&scheduled);
    assert!(
        scheduled_out["schedule_start_at"]
            .as_str()
            .is_some_and(|value| value.starts_with("2027-01-01T00:00:00")),
        "{scheduled_out}"
    );
    assert!(
        scheduled_out["schedule_end_at"]
            .as_str()
            .is_some_and(|value| value.starts_with("2027-02-01T00:00:00")),
        "{scheduled_out}"
    );
    let (status, cleared) = running
        .invoke(
            "campaign.schedule_set",
            TOKEN,
            json!({"campaign_id": campaign_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "campaign.schedule_set clear: {cleared}");
    assert!(output(&cleared)["schedule_start_at"].is_null());
    assert!(output(&cleared)["schedule_end_at"].is_null());

    // Targets: closed kind, exactly one of id/ref, tenant-scoped id, duplicate slot refused.
    let (status, refused) = running
        .invoke(
            "campaign.target_add",
            TOKEN,
            json!({
                "campaign_id": campaign_id,
                "target_kind": "planet",
                "target_ref": "x"
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(
        refused["errors"][0]["field"],
        json!("target_kind"),
        "{refused}"
    );
    let (status, refused) = running
        .invoke(
            "campaign.target_add",
            TOKEN,
            json!({
                "campaign_id": campaign_id,
                "target_kind": "custom",
                "target_id": Uuid::now_v7(),
                "target_ref": "both"
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(
        refused["errors"][0]["field"],
        json!("target_id"),
        "{refused}"
    );
    let (status, refused) = running
        .invoke(
            "campaign.target_add",
            TOKEN,
            json!({"campaign_id": campaign_id, "target_kind": "custom"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(
        refused["errors"][0]["field"],
        json!("target_id"),
        "{refused}"
    );
    let (status, refused) = running
        .invoke(
            "campaign.target_add",
            TOKEN,
            json!({
                "campaign_id": campaign_id,
                "target_kind": "custom",
                "target_id": Uuid::now_v7()
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(
        refused["errors"][0]["field"],
        json!("target_id"),
        "{refused}"
    );
    let (status, refused) = running
        .invoke(
            "campaign.target_add",
            TOKEN,
            json!({
                "campaign_id": campaign_id,
                "target_kind": "icp_profile",
                "target_id": Uuid::now_v7()
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(
        refused["errors"][0]["code"],
        json!("target_missing"),
        "{refused}"
    );
    let (status, custom) = running
        .invoke(
            "campaign.target_add",
            TOKEN,
            json!({
                "campaign_id": campaign_id,
                "target_kind": "custom",
                "target_ref": "segment:owner-led",
                "label": "Owner-led segment",
                "source": "manual"
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "custom target: {custom}");
    let custom_out = output(&custom);
    assert_eq!(custom_out["target_ref"], json!("segment:owner-led"));
    assert!(custom_out["target_id"].is_null());
    let (status, refused) = running
        .invoke(
            "campaign.target_add",
            TOKEN,
            json!({
                "campaign_id": campaign_id,
                "target_kind": "custom",
                "target_ref": "segment:owner-led"
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(
        refused["type"],
        json!("campaign_target_exists"),
        "{refused}"
    );
    let (status, profile_target) = running
        .invoke(
            "campaign.target_add",
            TOKEN,
            json!({
                "campaign_id": campaign_id,
                "target_kind": "icp_profile",
                "target_id": profile_id,
                "label": "Campaign ICP",
                "source": "icp"
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "icp profile target: {profile_target}");
    assert_eq!(output(&profile_target)["target_id"], json!(profile_id));
    let (status, refused) = running
        .invoke(
            "campaign.target_add",
            TOKEN,
            json!({
                "campaign_id": campaign_id,
                "target_kind": "icp_profile",
                "target_id": profile_id
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(
        refused["type"],
        json!("campaign_target_exists"),
        "{refused}"
    );

    let (status, targets) = running
        .invoke(
            "campaign.target_list",
            TOKEN,
            json!({"campaign_id": campaign_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "campaign.target_list: {targets}");
    let target_items = output(&targets)["items"].as_array().expect("items");
    assert_eq!(target_items.len(), 2, "{targets}");
    assert_eq!(
        target_items
            .iter()
            .map(|row| row["target_kind"].clone())
            .collect::<Vec<_>>(),
        vec![json!("icp_profile"), json!("custom")],
        "{targets}"
    );

    // Members: active tenant member only, default role, duplicate slot refused.
    let (status, refused) = running
        .invoke(
            "campaign.member_add",
            TOKEN,
            json!({"campaign_id": campaign_id, "user_id": Uuid::now_v7()}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{refused}");
    assert_eq!(refused["errors"][0]["field"], json!("user_id"), "{refused}");
    let (status, owner) = running
        .invoke(
            "campaign.member_add",
            TOKEN,
            json!({
                "campaign_id": campaign_id,
                "user_id": seeded.user_id,
                "role": "owner"
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "campaign.member_add: {owner}");
    assert_eq!(output(&owner)["role"], json!("owner"));
    let (status, refused) = running
        .invoke(
            "campaign.member_add",
            TOKEN,
            json!({
                "campaign_id": campaign_id,
                "user_id": seeded.user_id,
                "role": "owner"
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{refused}");
    assert_eq!(
        refused["type"],
        json!("campaign_member_exists"),
        "{refused}"
    );
    let (status, member) = running
        .invoke(
            "campaign.member_add",
            TOKEN,
            json!({"campaign_id": campaign_id, "user_id": seeded.user_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "campaign.member_add default role: {member}");
    assert_eq!(output(&member)["role"], json!("member"));
    let (status, members) = running
        .invoke(
            "campaign.member_list",
            TOKEN,
            json!({"campaign_id": campaign_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "campaign.member_list: {members}");
    assert_eq!(
        output(&members)["items"].as_array().expect("items").len(),
        2,
        "{members}"
    );

    // Another tenant cannot update, schedule, target or member the campaign.
    let other = support::seed(&pg, "dev-b", "carol", "Carol").await;
    let other_campaign = other_tenant_campaign(&pg, &other).await;
    for (action, body) in [
        (
            "campaign.update",
            json!({"campaign_id": other_campaign, "name": "Hijacked"}),
        ),
        (
            "campaign.schedule_set",
            json!({"campaign_id": other_campaign}),
        ),
        (
            "campaign.target_add",
            json!({
                "campaign_id": other_campaign,
                "target_kind": "custom",
                "target_ref": "x"
            }),
        ),
        (
            "campaign.member_add",
            json!({"campaign_id": other_campaign, "user_id": seeded.user_id}),
        ),
        (
            "campaign.target_list",
            json!({"campaign_id": other_campaign}),
        ),
        (
            "campaign.member_list",
            json!({"campaign_id": other_campaign}),
        ),
    ] {
        let (status, refused) = running.invoke(action, TOKEN, body, None, None, None).await;
        assert_eq!(status, 404, "cross-tenant {action}: {refused}");
    }
    let (status, refused) = running
        .invoke(
            "campaign.target_add",
            TOKEN_CAROL,
            json!({
                "campaign_id": campaign_id,
                "target_kind": "custom",
                "target_ref": "carol-target"
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 404, "carol targeting alice campaign: {refused}");

    // Once archived, every management edit is refused 409 campaign_archived.
    let (status, archived) = running
        .invoke(
            "campaign.archive",
            TOKEN,
            json!({"campaign_id": campaign_id, "reason": "done"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "archive: {archived}");
    for (action, body) in [
        (
            "campaign.update",
            json!({"campaign_id": campaign_id, "name": "After archive"}),
        ),
        ("campaign.schedule_set", json!({"campaign_id": campaign_id})),
        (
            "campaign.target_add",
            json!({
                "campaign_id": campaign_id,
                "target_kind": "custom",
                "target_ref": "after-archive"
            }),
        ),
        (
            "campaign.member_add",
            json!({"campaign_id": campaign_id, "user_id": seeded.user_id, "role": "viewer"}),
        ),
    ] {
        let (status, refused) = running.invoke(action, TOKEN, body, None, None, None).await;
        assert_eq!(status, 409, "{action} after archive: {refused}");
        assert_eq!(refused["type"], json!("campaign_archived"), "{refused}");
    }
}

/// @verify=CAMGMT.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn campaign_management_inputs_rls_constraints_and_closed_schema() {
    let (pg, running, seeded, _anchors, campaign_id) = fixture_campaign().await;

    // Every management input struct is closed: an invented field is refused 422 unknown_field.
    let spec = conveyor_actions::registry::registry()
        .get("campaign.update")
        .expect("campaign.update is registered");
    let schema = spec.input.json();
    assert_eq!(
        schema["additionalProperties"],
        json!(false),
        "campaign.update input schema must be closed: {schema}"
    );
    let properties = schema["properties"].as_object().expect("properties");
    assert!(
        !properties.contains_key("lifecycle_status"),
        "campaign.update must not expose lifecycle_status: {schema}"
    );

    let inputs = [
        (
            "campaign.update",
            json!({"campaign_id": campaign_id, "name": "x", "lifecycle_status": "paused"}),
        ),
        (
            "campaign.pause",
            json!({"campaign_id": campaign_id, "invented": true}),
        ),
        (
            "campaign.resume",
            json!({"campaign_id": campaign_id, "invented": true}),
        ),
        (
            "campaign.close",
            json!({"campaign_id": campaign_id, "invented": true}),
        ),
        (
            "campaign.archive",
            json!({"campaign_id": campaign_id, "invented": true}),
        ),
        (
            "campaign.schedule_set",
            json!({"campaign_id": campaign_id, "invented": true}),
        ),
        (
            "campaign.target_add",
            json!({
                "campaign_id": campaign_id,
                "target_kind": "custom",
                "target_ref": "x",
                "invented": true
            }),
        ),
        (
            "campaign.member_add",
            json!({
                "campaign_id": campaign_id,
                "user_id": seeded.user_id,
                "invented": true
            }),
        ),
    ];
    for (action, body) in inputs {
        let (status, refused) = running.invoke(action, TOKEN, body, None, None, None).await;
        assert_eq!(status, 422, "{action} unknown field: {refused}");
        let errors = refused["errors"].as_array().expect("errors");
        assert!(
            errors
                .iter()
                .any(|error| error["code"] == json!("unknown_field")),
            "{action} must refuse the unknown field: {refused}"
        );
    }

    // The database refuses an invalid lifecycle status and an inverted schedule window.
    let campaign_uuid = Uuid::parse_str(&campaign_id).expect("campaign id");
    let bogus_lifecycle =
        sqlx::query("UPDATE campaign SET lifecycle_status = 'running' WHERE id = $1")
            .bind(campaign_uuid)
            .execute(&pg.super_pool)
            .await;
    assert_eq!(
        bogus_lifecycle.as_ref().err().and_then(sqlstate).as_deref(),
        Some("23514"),
        "lifecycle CHECK refuses bogus: {bogus_lifecycle:?}"
    );
    let inverted = sqlx::query(
        "UPDATE campaign
            SET schedule_start_at = now() + interval '2 days',
                schedule_end_at = now()
          WHERE id = $1",
    )
    .bind(campaign_uuid)
    .execute(&pg.super_pool)
    .await;
    assert_eq!(
        inverted.as_ref().err().and_then(sqlstate).as_deref(),
        Some("23514"),
        "schedule window CHECK refuses an inverted window: {inverted:?}"
    );

    // The target shape requires exactly one of target_id and target_ref.
    let no_ref = sqlx::query(
        "INSERT INTO campaign_target (tenant_id, campaign_id, target_kind)
         VALUES ($1, $2, 'custom')",
    )
    .bind(seeded.tenant_id)
    .bind(campaign_uuid)
    .execute(&pg.super_pool)
    .await;
    assert_eq!(
        no_ref.as_ref().err().and_then(sqlstate).as_deref(),
        Some("23514"),
        "target shape refuses a row with neither id nor ref: {no_ref:?}"
    );
    let both = sqlx::query(
        "INSERT INTO campaign_target (tenant_id, campaign_id, target_kind, target_id, target_ref)
         VALUES ($1, $2, 'custom', $3, 'both')",
    )
    .bind(seeded.tenant_id)
    .bind(campaign_uuid)
    .bind(Uuid::now_v7())
    .execute(&pg.super_pool)
    .await;
    assert_eq!(
        both.as_ref().err().and_then(sqlstate).as_deref(),
        Some("23514"),
        "target shape refuses a row with both id and ref: {both:?}"
    );
    let blank_role = sqlx::query(
        "INSERT INTO campaign_member (tenant_id, campaign_id, user_id, role)
         VALUES ($1, $2, $3, '   ')",
    )
    .bind(seeded.tenant_id)
    .bind(campaign_uuid)
    .bind(seeded.user_id)
    .execute(&pg.super_pool)
    .await;
    assert_eq!(
        blank_role.as_ref().err().and_then(sqlstate).as_deref(),
        Some("23514"),
        "campaign_member role CHECK refuses a blank role: {blank_role:?}"
    );

    // Composite tenant FKs refuse cross-tenant campaign target/member rows.
    let other = support::seed(&pg, "dev-b", "carol", "Carol").await;
    let other_campaign = other_tenant_campaign(&pg, &other).await;
    let cross_target = sqlx::query(
        "INSERT INTO campaign_target (tenant_id, campaign_id, target_kind, target_ref)
         VALUES ($1, $2, 'custom', 'cross')",
    )
    .bind(seeded.tenant_id)
    .bind(other_campaign)
    .execute(&pg.super_pool)
    .await;
    assert_eq!(
        cross_target.as_ref().err().and_then(sqlstate).as_deref(),
        Some("23503"),
        "composite tenant FK refuses a foreign campaign target: {cross_target:?}"
    );
    let cross_member = sqlx::query(
        "INSERT INTO campaign_member (tenant_id, campaign_id, user_id, role)
         VALUES ($1, $2, $3, 'member')",
    )
    .bind(seeded.tenant_id)
    .bind(other_campaign)
    .bind(seeded.user_id)
    .execute(&pg.super_pool)
    .await;
    assert_eq!(
        cross_member.as_ref().err().and_then(sqlstate).as_deref(),
        Some("23503"),
        "composite tenant FK refuses a foreign campaign member: {cross_member:?}"
    );

    // The append-only transition trigger refuses UPDATE and DELETE.
    let (status, paused) = running
        .invoke(
            "campaign.pause",
            TOKEN,
            json!({"campaign_id": campaign_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "pause: {paused}");
    let transition_id: Uuid = sqlx::query_scalar(
        "SELECT id FROM campaign_transition
          WHERE tenant_id = $1 AND campaign_id = $2
          ORDER BY created_at DESC, id DESC LIMIT 1",
    )
    .bind(seeded.tenant_id)
    .bind(campaign_uuid)
    .fetch_one(&pg.super_pool)
    .await
    .expect("transition row");
    let rewrite = sqlx::query("UPDATE campaign_transition SET action = 'close' WHERE id = $1")
        .bind(transition_id)
        .execute(&pg.super_pool)
        .await;
    assert_eq!(
        rewrite.as_ref().err().and_then(sqlstate).as_deref(),
        Some("23514"),
        "append-only trigger refuses an update: {rewrite:?}"
    );
    let remove = sqlx::query("DELETE FROM campaign_transition WHERE id = $1")
        .bind(transition_id)
        .execute(&pg.super_pool)
        .await;
    assert_eq!(
        remove.as_ref().err().and_then(sqlstate).as_deref(),
        Some("23514"),
        "append-only trigger refuses a delete: {remove:?}"
    );

    for table in ["campaign_transition", "campaign_target", "campaign_member"] {
        assert_rls_forced(&pg, table).await;
    }
}
