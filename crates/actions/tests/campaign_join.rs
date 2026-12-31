//! C-U4 — strict `campaign.create`, the atomic `realises` trace link and `campaign.get|list`
//! with joins and derived lead counts (conveyor#3159).
//!
//! `cargo test -p conveyor-actions --test campaign_join`.
//!
//! scenario id CU4.5 `a_campaign_is_created_from_an_anchored_strategy_set_and_published_coa`
//! scenario id CU4.6 `a_campaign_refuses_foreign_unanchored_or_unpublished_choices_without_writing`
//! scenario id CU4.7 `campaign_get_and_list_return_joins_and_derived_lead_counts`

mod support;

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
                "title": format!("Join pipeline {}", Uuid::now_v7().simple()),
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
    course_of_action_model_id: Uuid,
    course_of_action_element_id: Uuid,
}

async fn tenant_programme(pg: &support::Pg, seeded: &support::Seeded) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO programme (tenant_id, name, owner_user_id)
         VALUES ($1, $2, $3) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(format!(
        "Campaign join programme {}",
        Uuid::now_v7().simple()
    ))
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
         VALUES ($1, $2, 'Campaign join project', $3) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(format!("CJ-{}", Uuid::now_v7().simple()))
    .bind(programme_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert project");
    support::campaign::open_work_package(pg, seeded, project).await;
    project
}

/// Create a model with one element of `kind`; publish it when `publish` is true.
async fn model_with_element(
    running: &support::Running,
    kind: &str,
    publish: bool,
) -> (String, Uuid) {
    let suffix = Uuid::now_v7().simple().to_string();
    let (status, model) = running
        .invoke(
            "models.create",
            TOKEN,
            json!({
                "title": format!("Campaign join model {suffix}"),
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
                "kind": kind,
                "name": format!("{kind} {suffix}")
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "model_elements.create: {element}");
    let element_id = Uuid::parse_str(&text(output(&element), "id")).expect("element id");
    if publish {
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
    }
    (model_id, element_id)
}

async fn campaign_anchors(
    pg: &support::Pg,
    running: &support::Running,
    seeded: &support::Seeded,
) -> CampaignAnchors {
    let programme_id = tenant_programme(pg, seeded).await;
    let project_id = tenant_project(pg, seeded, Some(programme_id)).await;
    let suffix = Uuid::now_v7().simple().to_string();
    let (status, set) = running
        .invoke(
            "strategy.set_create",
            TOKEN,
            json!({
                "subject": "conveyor",
                "title": format!("Campaign join strategy set {suffix}"),
                "programme_id": programme_id
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "strategy.set_create: {set}");
    let strategy_set_id = Uuid::parse_str(&text(output(&set), "id")).expect("strategy set id");
    let (course_of_action_model_id, course_of_action_element_id) =
        model_with_element(running, "course_of_action", true).await;
    CampaignAnchors {
        programme_id,
        project_id,
        strategy_set_id,
        course_of_action_model_id: Uuid::parse_str(&course_of_action_model_id)
            .expect("course-of-action model id"),
        course_of_action_element_id,
    }
}

fn campaign_create_input(
    seeded: &support::Seeded,
    board_id: &str,
    list_id: &str,
    anchors: &CampaignAnchors,
    name: &str,
) -> Value {
    json!({
        "name": name,
        "brief": {"reviewed": true, "objective": "join acceptance"},
        "accountable_seat": seeded.user_id,
        "strategy_set_id": anchors.strategy_set_id,
        "course_of_action_element_id": anchors.course_of_action_element_id,
        "programme_id": anchors.programme_id,
        "project_id": anchors.project_id,
        "board_id": board_id,
        "list_id": list_id,
        "lead_name": "Join lead",
        "lead_email": "join-lead@example.test",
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

fn sqlstate(error: &sqlx::Error) -> Option<String> {
    error
        .as_database_error()
        .and_then(|database| database.code())
        .map(|code| code.into_owned())
}

/// @verify=CU4.5
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_campaign_is_created_from_an_anchored_strategy_set_and_published_coa() {
    let (pg, running, seeded) = fixture().await;
    let (board_id, intake_id) = crm_board(&running).await;
    publish_campaign_contract(&pg, &seeded).await;
    let anchors = campaign_anchors(&pg, &running, &seeded).await;

    let (status, created) = running
        .invoke(
            "campaign.create",
            TOKEN,
            campaign_create_input(
                &seeded,
                &board_id,
                &intake_id,
                &anchors,
                "Anchored campaign",
            ),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "campaign.create: {created}");
    let campaign_id = Uuid::parse_str(&text(output(&created), "campaign_id")).expect("campaign id");

    let row: (Option<Uuid>, Option<Uuid>, Option<Uuid>) = sqlx::query_as(
        "SELECT programme_id, project_id, strategy_set_id
           FROM campaign WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(campaign_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("campaign row");
    assert_eq!(row.0, Some(anchors.programme_id), "programme anchor stored");
    assert_eq!(row.1, Some(anchors.project_id), "project anchor stored");
    assert_eq!(
        row.2,
        Some(anchors.strategy_set_id),
        "strategy set anchor stored"
    );

    let trace_link: i64 = sqlx::query_scalar(
        "SELECT count(*)::bigint FROM trace_link
          WHERE tenant_id = $1 AND from_type = 'campaign' AND from_id = $2
            AND to_type = 'model_element' AND to_id = $3 AND kind = 'realises'",
    )
    .bind(seeded.tenant_id)
    .bind(campaign_id)
    .bind(anchors.course_of_action_element_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count trace_link");
    assert_eq!(
        trace_link, 1,
        "campaign.create writes the campaign -> course_of_action realises trace link"
    );

    // Atomicity: a failure after the campaign and trace link are written (an unknown lane) rolls
    // both back and leaves no campaign, trace link or lead.
    let campaigns_before = count(&pg, seeded.tenant_id, "campaign").await;
    let trace_links_before = count(&pg, seeded.tenant_id, "trace_link").await;
    let leads_before = count(&pg, seeded.tenant_id, "lead").await;
    let unknown_lane = Uuid::now_v7().to_string();
    let (status, refused) = running
        .invoke(
            "campaign.create",
            TOKEN,
            campaign_create_input(
                &seeded,
                &board_id,
                &unknown_lane,
                &anchors,
                "Rolled back campaign",
            ),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 404, "{refused}");
    assert_eq!(
        count(&pg, seeded.tenant_id, "campaign").await,
        campaigns_before
    );
    assert_eq!(
        count(&pg, seeded.tenant_id, "trace_link").await,
        trace_links_before,
        "a rolled-back campaign leaves no trace_link row"
    );
    assert_eq!(count(&pg, seeded.tenant_id, "lead").await, leads_before);
}

/// @verify=CU4.6
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_campaign_refuses_foreign_unanchored_or_unpublished_choices_without_writing() {
    let (pg, running, seeded) = fixture().await;
    let (board_id, intake_id) = crm_board(&running).await;
    publish_campaign_contract(&pg, &seeded).await;
    let anchors = campaign_anchors(&pg, &running, &seeded).await;

    // An unanchored strategy set in this tenant.
    let (status, unanchored_set) = running
        .invoke(
            "strategy.set_create",
            TOKEN,
            json!({"subject": "conveyor", "title": "Unanchored strategy set"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{unanchored_set}");
    let unanchored_set_id =
        Uuid::parse_str(&text(output(&unanchored_set), "id")).expect("unanchored set id");

    // A published model carrying a goal element (not a course of action).
    let (_goal_model, goal_element_id) = model_with_element(&running, "goal", true).await;
    // A draft model carrying a course-of-action element (never published).
    let (_draft_model, draft_coa_id) =
        model_with_element(&running, "course_of_action", false).await;
    // A published model with a course-of-action element added after the publish: the element is
    // not in the frozen published revision content.
    let (published_model_id, published_coa_id) =
        model_with_element(&running, "course_of_action", true).await;
    let (status, late_element) = running
        .invoke(
            "model_elements.create",
            TOKEN,
            json!({
                "model_id": published_model_id,
                "kind": "course_of_action",
                "name": "Post-publish course of action"
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{late_element}");
    let late_coa_id = Uuid::parse_str(&text(output(&late_element), "id")).expect("late element id");
    assert_ne!(late_coa_id, published_coa_id);

    // A foreign tenant's programme, project and anchored strategy set.
    let other = support::seed(&pg, "dev-b", "bob", "Bob").await;
    let other_programme = tenant_programme(&pg, &other).await;
    let other_project = tenant_project(&pg, &other, Some(other_programme)).await;
    let other_document: Uuid = sqlx::query_scalar(
        "INSERT INTO document (tenant_id, title, kind, status)
         VALUES ($1, 'Other strategy document', 'document', 'active') RETURNING id",
    )
    .bind(other.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("other document");
    let other_strategy_set: Uuid = sqlx::query_scalar(
        "INSERT INTO strategy_set (tenant_id, subject, title, document_id, programme_id)
         VALUES ($1, 'conveyor', 'Other strategy set', $2, $3) RETURNING id",
    )
    .bind(other.tenant_id)
    .bind(other_document)
    .bind(other_programme)
    .fetch_one(&pg.super_pool)
    .await
    .expect("other strategy set");

    let campaigns_before = count(&pg, seeded.tenant_id, "campaign").await;
    let trace_links_before = count(&pg, seeded.tenant_id, "trace_link").await;

    let cases = [
        (
            "foreign strategy set",
            "strategy_set_id",
            other_strategy_set,
        ),
        (
            "unanchored strategy set",
            "strategy_set_id",
            unanchored_set_id,
        ),
        (
            "non-COA goal element",
            "course_of_action_element_id",
            goal_element_id,
        ),
        (
            "draft-model element",
            "course_of_action_element_id",
            draft_coa_id,
        ),
        (
            "post-publish element",
            "course_of_action_element_id",
            late_coa_id,
        ),
        ("foreign programme", "programme_id", other_programme),
        ("foreign project", "project_id", other_project),
    ];
    for (label, field, bad_id) in cases {
        let mut input = campaign_create_input(
            &seeded,
            &board_id,
            &intake_id,
            &anchors,
            &format!("Bad {label}"),
        );
        input[field] = json!(bad_id);
        let (status, refused) = running
            .invoke("campaign.create", TOKEN, input, None, None, None)
            .await;
        assert!(
            status == 404 || status == 422,
            "{label}: expected 404/422, got {status} {refused}"
        );
        assert_eq!(
            count(&pg, seeded.tenant_id, "campaign").await,
            campaigns_before,
            "{label} writes no campaign row"
        );
        assert_eq!(
            count(&pg, seeded.tenant_id, "trace_link").await,
            trace_links_before,
            "{label} writes no trace_link row"
        );
    }

    // The composite FKs refuse foreign-tenant anchor ids even with RLS bypassed.
    // Each row is complete, so the foreign id is its only fault.
    for (column, programme, project, strategy_set) in [
        (
            "programme_id",
            other_programme,
            anchors.project_id,
            anchors.strategy_set_id,
        ),
        (
            "project_id",
            anchors.programme_id,
            other_project,
            anchors.strategy_set_id,
        ),
        (
            "strategy_set_id",
            anchors.programme_id,
            anchors.project_id,
            other_strategy_set,
        ),
    ] {
        let error = sqlx::query(
            "INSERT INTO campaign
                 (tenant_id, name, accountable_seat, programme_id, project_id, strategy_set_id)
             VALUES ($1, 'Direct foreign anchor', $2, $3, $4, $5)",
        )
        .bind(seeded.tenant_id)
        .bind(seeded.user_id)
        .bind(programme)
        .bind(project)
        .bind(strategy_set)
        .execute(&pg.super_pool)
        .await
        .expect_err("the composite FK refuses a foreign-tenant anchor id");
        assert_eq!(
            sqlstate(&error).as_deref(),
            Some("23503"),
            "campaign.{column}: {error}"
        );
    }
}

/// MSP-3, the database half: a campaign cannot come to exist without its programme and project,
/// and cannot lose either. The guard's refusal reaches the actions as the typed `Unanchored`.
/// The two actions already require both anchors in their input.
// @verify=T11-MSP03.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_campaign_cannot_be_written_without_a_programme_and_a_project() {
    let (pg, _running, seeded) = fixture().await;
    let (programme, project) = support::campaign::campaign_anchors(&pg, &seeded).await;
    let insert = async |programme: Option<Uuid>, project: Option<Uuid>| {
        sqlx::query_scalar::<_, Uuid>(
            "INSERT INTO campaign (tenant_id, name, accountable_seat, programme_id, project_id)
             VALUES ($1, 'Direct campaign', $2, $3, $4) RETURNING id",
        )
        .bind(seeded.tenant_id)
        .bind(seeded.user_id)
        .bind(programme)
        .bind(project)
        .fetch_one(&pg.super_pool)
        .await
    };
    for (programme, project) in [(None, None), (None, Some(project)), (Some(programme), None)] {
        let error = insert(programme, project)
            .await
            .expect_err("a campaign without both anchors is refused");
        assert_unanchored(error);
    }
    assert_eq!(count(&pg, seeded.tenant_id, "campaign").await, 0);

    // The control: the same statement with both anchors is accepted.
    let campaign = insert(Some(programme), Some(project))
        .await
        .expect("an anchored campaign");
    for column in ["programme_id", "project_id"] {
        let sql = format!("UPDATE campaign SET {column} = NULL WHERE id = $1");
        let error = sqlx::query(sqlx::AssertSqlSafe(sql))
            .bind(campaign)
            .execute(&pg.super_pool)
            .await
            .expect_err("an anchor cannot be removed");
        assert_unanchored(error);
    }
    // Moving a campaign to another programme and project is not removing them.
    let (other_programme, other_project) = support::campaign::campaign_anchors(&pg, &seeded).await;
    sqlx::query("UPDATE campaign SET programme_id = $2, project_id = $3 WHERE id = $1")
        .bind(campaign)
        .bind(other_programme)
        .bind(other_project)
        .execute(&pg.super_pool)
        .await
        .expect("an anchor can change");
}

fn assert_unanchored(error: sqlx::Error) {
    let refusal = conveyor_store::campaign::campaign_write_error(error);
    assert!(
        matches!(
            refusal,
            conveyor_store::campaign::CampaignStoreError::Unanchored
        ),
        "{refusal:?}"
    );
}

/// Decision R-07: a campaign from before these rules stays usable, both one without anchors and
/// one whose project has no work package. Every lifecycle action and the metadata update work on
/// it, and missing anchors can be given later.
// @verify=T11-MSP03.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_campaign_from_before_the_rules_keeps_working() {
    let (pg, running, seeded) = fixture().await;
    let campaign =
        support::campaign::campaign_from_before_the_anchors(&pg, &seeded, "Old campaign").await;
    let without_work_package =
        support::campaign::anchored_campaign(&pg, &seeded, "Old campaign in a project").await;
    let packages: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM wbs_node w JOIN campaign c ON c.project_id = w.project_id WHERE c.id = $1",
    )
    .bind(without_work_package)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count the work packages");
    assert_eq!(packages, 0);
    for campaign in [campaign, without_work_package] {
        for (action, input, status_after) in [
            (
                "campaign.update",
                json!({"campaign_id": campaign, "name": "Old campaign, renamed"}),
                "active",
            ),
            ("campaign.pause", json!({"campaign_id": campaign}), "paused"),
            (
                "campaign.resume",
                json!({"campaign_id": campaign}),
                "active",
            ),
            ("campaign.close", json!({"campaign_id": campaign}), "closed"),
            (
                "campaign.archive",
                json!({"campaign_id": campaign}),
                "archived",
            ),
        ] {
            let (status, body) = running.invoke(action, TOKEN, input, None, None, None).await;
            assert_eq!(status, 200, "{action}: {body}");
            assert_eq!(
                output(&body)["lifecycle_status"],
                status_after,
                "{action}: {body}"
            );
        }
    }

    // One anchor at a time is a repair, not a removal; a filled anchor is then held.
    let (programme, project) = support::campaign::campaign_anchors(&pg, &seeded).await;
    for (column, value) in [("programme_id", programme), ("project_id", project)] {
        let sql = format!("UPDATE campaign SET {column} = $2 WHERE id = $1");
        sqlx::query(sqlx::AssertSqlSafe(sql))
            .bind(campaign)
            .bind(value)
            .execute(&pg.super_pool)
            .await
            .unwrap_or_else(|error| panic!("set {column}: {error}"));
    }
    let error = sqlx::query("UPDATE campaign SET programme_id = NULL WHERE id = $1")
        .bind(campaign)
        .execute(&pg.super_pool)
        .await
        .expect_err("a repaired campaign keeps its programme");
    assert_unanchored(error);
}

/// MSP-3: a new campaign needs an open work package in its own project. Each thing that does not
/// count is added in turn and the same request stays refused; one open package then admits it.
// @verify=T11-MSP03.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_new_campaign_needs_an_open_work_package_in_its_own_project() {
    let (pg, running, seeded) = fixture().await;
    let (board_id, intake_id) = crm_board(&running).await;
    publish_campaign_contract(&pg, &seeded).await;
    let mut anchors = campaign_anchors(&pg, &running, &seeded).await;
    let sibling = anchors.project_id;
    anchors.project_id = sqlx::query_scalar(
        "INSERT INTO project (tenant_id, key, name, programme_id)
         VALUES ($1, 'CJ-BARE', 'Project without work', $2) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(anchors.programme_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("a project without a work package");
    let project = anchors.project_id;
    let other = support::seed(&pg, "dev-b", "bob", "Bob").await;
    let input = campaign_create_input(&seeded, &board_id, &intake_id, &anchors, "Needs work");

    assert_ne!(sibling, project, "the sibling project has the open package");
    for (case, node) in [
        ("only another project of the programme has one", None),
        (
            "a cancelled one",
            Some((&seeded, "work_package", "cancelled")),
        ),
        (
            "an accepted one",
            Some((&seeded, "work_package", "accepted")),
        ),
        (
            "an open deliverable",
            Some((&seeded, "deliverable", "open")),
        ),
        (
            "another tenant's row",
            Some((&other, "work_package", "open")),
        ),
    ] {
        if let Some((owner, kind, state)) = node {
            support::campaign::wbs_node(&pg, owner, project, kind, state).await;
        }
        let before = rows_a_campaign_writes(&pg, seeded.tenant_id).await;
        let (status, refused) = running
            .invoke("campaign.create", TOKEN, input.clone(), None, None, None)
            .await;
        assert_eq!(status, 422, "{case}: {refused}");
        assert_eq!(
            refused["errors"][0]["code"], "campaign_project_without_work_package",
            "{case}: {refused}"
        );
        assert_eq!(
            refused["errors"][0]["field"], "project_id",
            "{case}: {refused}"
        );
        assert_eq!(
            rows_a_campaign_writes(&pg, seeded.tenant_id).await,
            before,
            "{case}: a refused campaign wrote a row"
        );
    }

    let package = support::campaign::open_work_package(&pg, &seeded, project).await;
    let (status, created) = running
        .invoke("campaign.create", TOKEN, input, None, None, None)
        .await;
    assert_eq!(status, 201, "with an open work package: {created}");

    // The rule is about creation: the campaign outlives its package.
    let campaign = text(output(&created), "campaign_id");
    set_wbs_status(&pg.super_pool, package, "cancelled").await;
    for action in ["campaign.pause", "campaign.resume"] {
        let (status, body) = running
            .invoke(
                action,
                TOKEN,
                json!({"campaign_id": campaign}),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 200, "{action}: {body}");
    }
}

async fn rows_a_campaign_writes(pg: &support::Pg, tenant: Uuid) -> Vec<i64> {
    let mut rows = Vec::new();
    for table in ["campaign", "lead", "trace_link", "card"] {
        rows.push(count(pg, tenant, table).await);
    }
    rows
}

async fn set_wbs_status(executor: impl sqlx::PgExecutor<'_>, node: Uuid, status: &str) {
    sqlx::query("UPDATE wbs_node SET status = $2 WHERE id = $1")
        .bind(node)
        .bind(status)
        .execute(executor)
        .await
        .expect("set the WBS node status");
}

/// The last work package cannot disappear between the check and the insert: a create that meets
/// an uncommitted cancel waits for it, and is refused once the cancel commits.
// @verify=T11-MSP03.4
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_campaign_waits_for_the_cancel_of_its_last_work_package() {
    let (pg, running, seeded) = fixture().await;
    let (board_id, intake_id) = crm_board(&running).await;
    publish_campaign_contract(&pg, &seeded).await;
    let anchors = campaign_anchors(&pg, &running, &seeded).await;
    let package: Uuid = sqlx::query_scalar("SELECT id FROM wbs_node WHERE project_id = $1")
        .bind(anchors.project_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("the project's one work package");
    let input = campaign_create_input(&seeded, &board_id, &intake_id, &anchors, "Raced");

    let mut cancel = pg.super_pool.begin().await.expect("begin the cancel");
    set_wbs_status(&mut *cancel, package, "cancelled").await;
    let create = running.invoke("campaign.create", TOKEN, input, None, None, None);
    let commit = async {
        for _ in 0..200 {
            let waiting: bool = sqlx::query_scalar(
                "SELECT EXISTS (SELECT 1 FROM pg_stat_activity
                  WHERE datname = current_database() AND wait_event_type = 'Lock'
                    AND query LIKE '%FROM wbs_node%FOR SHARE%')",
            )
            .fetch_one(&pg.super_pool)
            .await
            .expect("read the lock waits");
            if waiting {
                cancel.commit().await.expect("commit the cancel");
                return;
            }
            tokio::time::sleep(std::time::Duration::from_millis(50)).await;
        }
        panic!("campaign.create never waited for the cancelled work package");
    };
    let ((status, refused), ()) = tokio::join!(create, commit);
    assert_eq!(status, 422, "{refused}");
    assert_eq!(
        refused["errors"][0]["code"], "campaign_project_without_work_package",
        "{refused}"
    );
    assert_eq!(count(&pg, seeded.tenant_id, "campaign").await, 0);
}

/// @verify=CU4.7
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn campaign_get_and_list_return_joins_and_derived_lead_counts() {
    let (pg, running, seeded) = fixture().await;
    let (board_id, intake_id) = crm_board(&running).await;
    publish_campaign_contract(&pg, &seeded).await;
    let anchors = campaign_anchors(&pg, &running, &seeded).await;

    let (status, created) = running
        .invoke(
            "campaign.create",
            TOKEN,
            campaign_create_input(&seeded, &board_id, &intake_id, &anchors, "Counted campaign"),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "campaign.create: {created}");
    let campaign_id = text(output(&created), "campaign_id");

    // Second lead on the campaign: qualified through lead.qualify and handed over. Its intake
    // qualification JSON is deliberately not the source of the qualified count.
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
                "source": "join-test",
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
    let band: Option<String> = sqlx::query_scalar(
        "SELECT band FROM lead_qualification
          WHERE tenant_id = $1 AND card_id = $2
          ORDER BY created_at DESC, id DESC
          LIMIT 1",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(&card_id).expect("card id"))
    .fetch_optional(&pg.super_pool)
    .await
    .expect("read the qualification band");
    assert_eq!(
        band.as_deref(),
        Some("qualified"),
        "lead.qualify writes the authoritative lead_qualification row"
    );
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
    let handovers: i64 = sqlx::query_scalar(
        "SELECT count(*)::bigint FROM lead_handover WHERE tenant_id = $1 AND card_id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(&card_id).expect("card id"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("count lead_handover");
    assert_eq!(
        handovers, 1,
        "the handed-over lead has one lead_handover record"
    );

    let (status, fetched) = running
        .invoke(
            "campaign.get",
            TOKEN,
            json!({"campaign_id": campaign_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "campaign.get: {fetched}");
    let out = output(&fetched);
    assert_eq!(out["id"], json!(campaign_id));
    assert_eq!(out["strategy_set"]["id"], json!(anchors.strategy_set_id));
    assert_eq!(out["programme"]["id"], json!(anchors.programme_id));
    assert_eq!(out["project"]["id"], json!(anchors.project_id));
    assert_eq!(
        out["course_of_action"]["element_id"],
        json!(anchors.course_of_action_element_id)
    );
    assert_eq!(out["course_of_action"]["kind"], json!("course_of_action"));
    assert_eq!(out["lead_counts"]["captured"], json!(2));
    assert_eq!(out["lead_counts"]["qualified"], json!(1));
    assert_eq!(out["lead_counts"]["handed_over"], json!(1));

    // The derived counts are computed by query, never stored columns on campaign.
    let columns: Vec<String> = sqlx::query_scalar(
        "SELECT column_name FROM information_schema.columns
          WHERE table_schema = current_schema() AND table_name = 'campaign'",
    )
    .fetch_all(&pg.super_pool)
    .await
    .expect("campaign columns");
    for column in &columns {
        let low = column.to_ascii_lowercase();
        let forbidden = matches!(
            low.as_str(),
            "captured" | "qualified" | "handed_over" | "lead_counts"
        ) || low.ends_with("_count")
            || low.ends_with("_counts")
            || low.ends_with("_leads");
        assert!(
            !forbidden,
            "campaign must not store a lead count column: {column}"
        );
    }

    // campaign.list returns the tenant's campaigns with the same joins; a foreign tenant's
    // campaign is visible only to its own tenant.
    let other = support::seed(&pg, "dev-b", "bob", "Bob").await;
    let other_campaign: Uuid =
        support::campaign::anchored_campaign(&pg, &other, "Other tenant campaign").await;

    let (status, listed) = running
        .invoke("campaign.list", TOKEN, json!({}), None, None, None)
        .await;
    assert_eq!(status, 200, "campaign.list: {listed}");
    let items = output(&listed)["items"].as_array().expect("items");
    let row = items
        .iter()
        .find(|item| item["id"] == json!(campaign_id))
        .unwrap_or_else(|| panic!("the tenant's campaign is listed: {listed}"));
    assert_eq!(row["strategy_set"]["id"], json!(anchors.strategy_set_id));
    assert_eq!(row["programme"]["id"], json!(anchors.programme_id));
    assert_eq!(row["project"]["id"], json!(anchors.project_id));
    assert_eq!(
        row["course_of_action"]["element_id"],
        json!(anchors.course_of_action_element_id)
    );
    assert_eq!(row["lead_counts"]["captured"], json!(2));
    assert_eq!(row["lead_counts"]["qualified"], json!(1));
    assert_eq!(row["lead_counts"]["handed_over"], json!(1));
    assert!(
        items.iter().all(|item| item["id"] != json!(other_campaign)),
        "campaign.list is tenant-scoped: {listed}"
    );
}

/// @verify=CU4.7
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn qualified_count_reads_lead_qualification_not_intake_json() {
    let (pg, running, seeded) = fixture().await;
    let (board_id, intake_id) = crm_board(&running).await;
    publish_campaign_contract(&pg, &seeded).await;
    let anchors = campaign_anchors(&pg, &running, &seeded).await;
    let (status, created) = running
        .invoke(
            "campaign.create",
            TOKEN,
            campaign_create_input(
                &seeded,
                &board_id,
                &intake_id,
                &anchors,
                "Qualification source campaign",
            ),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "campaign.create: {created}");
    let campaign_id = text(output(&created), "campaign_id");
    let qualified_rule = json!([
        {"key": "budget", "weight": 100, "passed": true, "evidence": "budget confirmed"}
    ]);

    // Intake JSON says qualified, but no lead_qualification row exists: not counted.
    let (status, intake) = running
        .invoke(
            "lead.intake",
            TOKEN,
            json!({
                "name": "JSON-qualified lead",
                "email": "json-qualified@example.test",
                "board_id": board_id,
                "list_id": intake_id,
                "campaign_id": campaign_id,
                "accountable_seat": seeded.user_id,
                "consent_to_contact": true,
                "source": "join-test",
                "qualification": {"qualified": true}
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "lead.intake: {intake}");
    let json_qualified_card = text(output(&intake), "card_id");
    let (status, fetched) = running
        .invoke(
            "campaign.get",
            TOKEN,
            json!({"campaign_id": campaign_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "campaign.get: {fetched}");
    assert_eq!(output(&fetched)["lead_counts"]["captured"], json!(2));
    assert_eq!(
        output(&fetched)["lead_counts"]["qualified"],
        json!(0),
        "intake JSON alone is not a lead_qualification"
    );

    // lead.qualify writes the authoritative band: now qualified.
    let (status, qualified) = running
        .invoke(
            "lead.qualify",
            TOKEN,
            json!({
                "card_id": json_qualified_card,
                "criteria": qualified_rule.clone(),
                "threshold": 60
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "lead.qualify: {qualified}");
    let (status, fetched) = running
        .invoke(
            "campaign.get",
            TOKEN,
            json!({"campaign_id": campaign_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "campaign.get: {fetched}");
    assert_eq!(output(&fetched)["lead_counts"]["qualified"], json!(1));

    // Intake JSON says not qualified, but lead.qualify records a qualified band: counted.
    let (status, intake) = running
        .invoke(
            "lead.intake",
            TOKEN,
            json!({
                "name": "JSON-unqualified lead",
                "email": "json-unqualified@example.test",
                "board_id": board_id,
                "list_id": intake_id,
                "campaign_id": campaign_id,
                "accountable_seat": seeded.user_id,
                "consent_to_contact": true,
                "source": "join-test",
                "qualification": {"qualified": false}
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "lead.intake: {intake}");
    let not_qualified_card = text(output(&intake), "card_id");
    let (status, qualified) = running
        .invoke(
            "lead.qualify",
            TOKEN,
            json!({
                "card_id": not_qualified_card,
                "criteria": qualified_rule,
                "threshold": 60
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "lead.qualify: {qualified}");
    let (status, fetched) = running
        .invoke(
            "campaign.get",
            TOKEN,
            json!({"campaign_id": campaign_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "campaign.get: {fetched}");
    assert_eq!(output(&fetched)["lead_counts"]["captured"], json!(3));
    assert_eq!(output(&fetched)["lead_counts"]["qualified"], json!(2));
}

/// @verify=CU4.7
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn coa_join_reads_only_published_course_of_action_edges() {
    let (pg, running, seeded) = fixture().await;
    let (board_id, intake_id) = crm_board(&running).await;
    publish_campaign_contract(&pg, &seeded).await;
    let anchors = campaign_anchors(&pg, &running, &seeded).await;
    let (status, created) = running
        .invoke(
            "campaign.create",
            TOKEN,
            campaign_create_input(
                &seeded,
                &board_id,
                &intake_id,
                &anchors,
                "COA join campaign",
            ),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "campaign.create: {created}");
    let campaign_id = text(output(&created), "campaign_id");

    // A later campaign -> goal realises edge must not shadow the course-of-action element.
    let (_goal_model, goal_element_id) = model_with_element(&running, "goal", true).await;
    let (status, link) = running
        .invoke(
            "trace_links.create",
            TOKEN,
            json!({
                "from_type": "campaign",
                "from_id": campaign_id,
                "to_type": "model_element",
                "to_id": goal_element_id,
                "kind": "realises"
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "trace_links.create: {link}");
    let (status, fetched) = running
        .invoke(
            "campaign.get",
            TOKEN,
            json!({"campaign_id": campaign_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "campaign.get: {fetched}");
    assert_eq!(
        output(&fetched)["course_of_action"]["element_id"],
        json!(anchors.course_of_action_element_id),
        "a non-COA realises edge does not shadow the course of action"
    );
    assert_eq!(
        output(&fetched)["course_of_action"]["kind"],
        json!("course_of_action")
    );

    // Once the course-of-action element is no longer in the model's published revision content,
    // the join returns null rather than a stale element.
    let updated = sqlx::query(
        "UPDATE revision
            SET content = '{\"elements\":[]}'::jsonb
          WHERE tenant_id = $1
            AND id = (SELECT published_revision_id FROM model
                       WHERE tenant_id = $1 AND id = $2)",
    )
    .bind(seeded.tenant_id)
    .bind(anchors.course_of_action_model_id)
    .execute(&pg.super_pool)
    .await
    .expect("empty the published revision elements");
    assert_eq!(updated.rows_affected(), 1, "one published revision updated");
    let (status, fetched) = running
        .invoke(
            "campaign.get",
            TOKEN,
            json!({"campaign_id": campaign_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "campaign.get: {fetched}");
    assert!(
        output(&fetched)["course_of_action"].is_null(),
        "an element absent from the published revision is not joined: {fetched}"
    );
    assert!(
        output(&fetched)["course_of_action_element_id"].is_null(),
        "{fetched}"
    );
}

async fn insert_lead_qualification(
    pg: &support::Pg,
    tenant: Uuid,
    card_id: Uuid,
    band: &str,
    minutes_ago: i32,
) -> Uuid {
    sqlx::query_scalar(
        "INSERT INTO lead_qualification
             (tenant_id, card_id, score, threshold, band, criteria, evidence, address,
              source, consent_to_contact, created_at)
         VALUES ($1, $2, CASE WHEN $3 = 'qualified' THEN 80 ELSE 20 END, 60, $3,
                 '{}'::jsonb, '{}'::jsonb, 'latest@example.test', 'join-test', true,
                 now() - make_interval(mins => $4::int4))
         RETURNING id",
    )
    .bind(tenant)
    .bind(card_id)
    .bind(band)
    .bind(minutes_ago)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert lead_qualification")
}

/// @verify=CU4.7
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn qualified_count_uses_latest_lead_qualification_row() {
    let (pg, running, seeded) = fixture().await;
    let (board_id, intake_id) = crm_board(&running).await;
    publish_campaign_contract(&pg, &seeded).await;
    let anchors = campaign_anchors(&pg, &running, &seeded).await;
    let (status, created) = running
        .invoke(
            "campaign.create",
            TOKEN,
            campaign_create_input(
                &seeded,
                &board_id,
                &intake_id,
                &anchors,
                "Latest qualification campaign",
            ),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "campaign.create: {created}");
    let campaign_id = text(output(&created), "campaign_id");

    let (status, intake) = running
        .invoke(
            "lead.intake",
            TOKEN,
            json!({
                "name": "Two qualification lead",
                "email": "latest@example.test",
                "board_id": board_id,
                "list_id": intake_id,
                "campaign_id": campaign_id,
                "accountable_seat": seeded.user_id,
                "consent_to_contact": true,
                "source": "join-test"
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "lead.intake: {intake}");
    let card_id = Uuid::parse_str(&text(output(&intake), "card_id")).expect("card id");

    // Two qualified rows for one lead card: the lead still counts once.
    let older = insert_lead_qualification(&pg, seeded.tenant_id, card_id, "qualified", 3).await;
    let newer = insert_lead_qualification(&pg, seeded.tenant_id, card_id, "qualified", 2).await;
    assert_ne!(older, newer);
    let (status, fetched) = running
        .invoke(
            "campaign.get",
            TOKEN,
            json!({"campaign_id": campaign_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "campaign.get: {fetched}");
    assert_eq!(output(&fetched)["lead_counts"]["captured"], json!(2));
    assert_eq!(
        output(&fetched)["lead_counts"]["qualified"],
        json!(1),
        "one lead with two qualified rows counts once"
    );

    // A newer unqualified row wins over the earlier qualified rows.
    let latest = insert_lead_qualification(&pg, seeded.tenant_id, card_id, "unqualified", 1).await;
    let rows: i64 = sqlx::query_scalar(
        "SELECT count(*)::bigint FROM lead_qualification WHERE tenant_id = $1 AND card_id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(card_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count lead_qualification");
    assert_eq!(
        rows, 3,
        "three snapshots recorded (older {older}, newer {newer}, latest {latest})"
    );
    let (status, fetched) = running
        .invoke(
            "campaign.get",
            TOKEN,
            json!({"campaign_id": campaign_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "campaign.get: {fetched}");
    assert_eq!(
        output(&fetched)["lead_counts"]["qualified"],
        json!(0),
        "the latest qualification row (created_at DESC, id DESC) wins"
    );
}

/// The project and programme that `campaign.get` says a new campaign belongs to.
async fn created_campaign_anchors(
    running: &support::Running,
    seeded: &support::Seeded,
    board: &(String, String),
    anchors: &CampaignAnchors,
    name: &str,
) -> (Uuid, Uuid) {
    let input = campaign_create_input(seeded, &board.0, &board.1, anchors, name);
    let (status, created) = running
        .invoke("campaign.create", TOKEN, input, None, None, None)
        .await;
    assert_eq!(status, 201, "campaign.create: {created}");
    let id = text(output(&created), "campaign_id");
    let (status, fetched) = running
        .invoke(
            "campaign.get",
            TOKEN,
            json!({"campaign_id": id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "campaign.get: {fetched}");
    let campaign = output(&fetched);
    let anchor = |field: &str| Uuid::parse_str(&text(&campaign[field], "id")).expect("anchor id");
    (anchor("project"), anchor("programme"))
}

/// One priced model call (1 USD per million tokens) made by a new run of `project`.
async fn campaign_model_call(
    pg: &support::Pg,
    seeded: &support::Seeded,
    project: Uuid,
    tokens: i32,
) {
    let run: Uuid = sqlx::query_scalar(
        "INSERT INTO run (tenant_id, project_id, status) VALUES ($1, $2, 'succeeded') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(project)
    .fetch_one(&pg.super_pool)
    .await
    .expect("run");
    sqlx::query(
        "INSERT INTO inference_call
            (tenant_id, caller_kind, model, prompt_tokens, completion_tokens, run_id)
         VALUES ($1, 'agent_run', 'campaign-cost-test', $2, 0, $3)",
    )
    .bind(seeded.tenant_id)
    .bind(tokens)
    .bind(run)
    .execute(&pg.super_pool)
    .await
    .expect("inference call");
}

/// One `metrics.usage` row: calls, tokens, and cost in millionths of a dollar.
type Usage = (i64, i64, i64);

/// Every `metrics.usage` row at one level, by key.
async fn usage_at(
    running: &support::Running,
    level: &str,
) -> std::collections::BTreeMap<String, Usage> {
    let (status, body) = running
        .invoke(
            "metrics.usage",
            TOKEN,
            json!({"level": level}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "metrics.usage {level}: {body}");
    output(&body)["rows"]
        .as_array()
        .expect("rows")
        .iter()
        .map(|row| {
            let cost = row["cost_usd"].as_f64().expect("cost_usd");
            let usage = (
                row["calls"].as_i64().expect("calls"),
                row["tokens"].as_i64().expect("tokens"),
                (cost * 1_000_000.0).round() as i64,
            );
            (text(row, "key"), usage)
        })
        .collect()
}

/// RQ-13 — a campaign has no meter of its own: what its runs spend is metered on its project and
/// its programme. Two campaigns share a programme and a third has another one, so a cost booked
/// under the wrong project, or added to the wrong programme, changes a row this test pins.
// @verify=T11-RQ13.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn campaign_model_cost_rolls_up_to_its_project_and_programme_and_nowhere_else() {
    let (pg, running, seeded) = fixture().await;
    let board = crm_board(&running).await;
    publish_campaign_contract(&pg, &seeded).await;
    sqlx::query(
        "INSERT INTO commercial_price
            (model, equivalent, input_usd_per_1m, output_usd_per_1m, source)
         VALUES ('campaign-cost-test', 'campaign-cost-test equivalent', 1.0, 1.0, 'test')",
    )
    .execute(&pg.super_pool)
    .await
    .expect("price");

    let mut anchors = campaign_anchors(&pg, &running, &seeded).await;
    let (first, programme) =
        created_campaign_anchors(&running, &seeded, &board, &anchors, "First campaign").await;
    anchors.project_id = tenant_project(&pg, &seeded, Some(programme)).await;
    let (second, same_programme) =
        created_campaign_anchors(&running, &seeded, &board, &anchors, "Second campaign").await;
    let elsewhere = campaign_anchors(&pg, &running, &seeded).await;
    let (third, other_programme) =
        created_campaign_anchors(&running, &seeded, &board, &elsewhere, "Third campaign").await;
    assert_eq!(same_programme, programme, "two campaigns in one programme");
    assert_ne!(other_programme, programme, "a third in another programme");

    campaign_model_call(&pg, &seeded, first, 1000).await;
    campaign_model_call(&pg, &seeded, first, 200).await;
    campaign_model_call(&pg, &seeded, second, 30).await;
    campaign_model_call(&pg, &seeded, third, 4).await;

    // The whole level is compared, so a call that also lands anywhere else fails.
    let projects = std::collections::BTreeMap::from([
        (first.to_string(), (2, 1200, 1200)),
        (second.to_string(), (1, 30, 30)),
        (third.to_string(), (1, 4, 4)),
    ]);
    assert_eq!(usage_at(&running, "project").await, projects);
    let programmes = std::collections::BTreeMap::from([
        (programme.to_string(), (3, 1230, 1230)),
        (other_programme.to_string(), (1, 4, 4)),
    ]);
    assert_eq!(usage_at(&running, "programme").await, programmes);
}

// ── CADR (#3340): campaign.create anchor-relation validation ──────────────────────────────

async fn campaign_anchor_counts(pg: &support::Pg, tenant: Uuid) -> (i64, i64) {
    (
        count(pg, tenant, "campaign").await,
        count(pg, tenant, "trace_link").await,
    )
}

// @verify=CADR.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn campaign_create_refuses_a_project_not_in_the_named_programme() {
    let (pg, running, seeded) = fixture().await;
    let (board_id, intake_id) = crm_board(&running).await;
    publish_campaign_contract(&pg, &seeded).await;
    let anchors = campaign_anchors(&pg, &running, &seeded).await;
    let other_programme = tenant_programme(&pg, &seeded).await;
    let other_project = tenant_project(&pg, &seeded, Some(other_programme)).await;
    let unparented_project = tenant_project(&pg, &seeded, None).await;

    let (campaigns_before, links_before) = campaign_anchor_counts(&pg, seeded.tenant_id).await;
    for project in [other_project, unparented_project] {
        let mut input = campaign_create_input(
            &seeded,
            &board_id,
            &intake_id,
            &anchors,
            "Bad project anchor campaign",
        );
        input["project_id"] = json!(project);
        let (status, refused) = running
            .invoke("campaign.create", TOKEN, input, None, None, None)
            .await;
        assert_eq!(status, 422, "project outside the programme: {refused}");
        let body = refused.to_string();
        assert!(
            body.contains("anchor_mismatch") && body.contains("not in programme"),
            "the refusal does not name the project anchor mismatch: {refused}"
        );
        assert_eq!(
            campaign_anchor_counts(&pg, seeded.tenant_id).await,
            (campaigns_before, links_before),
            "a refused project anchor wrote a campaign or trace link"
        );
    }
}

// @verify=CADR.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn campaign_create_refuses_a_strategy_set_anchored_elsewhere() {
    let (pg, running, seeded) = fixture().await;
    let (board_id, intake_id) = crm_board(&running).await;
    publish_campaign_contract(&pg, &seeded).await;
    let anchors = campaign_anchors(&pg, &running, &seeded).await;
    let other_programme = tenant_programme(&pg, &seeded).await;
    let suffix = Uuid::now_v7().simple().to_string();
    let (status, set) = running
        .invoke(
            "strategy.set_create",
            TOKEN,
            json!({
                "subject": "conveyor",
                "title": format!("Other programme set {suffix}"),
                "programme_id": other_programme
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "strategy.set_create other programme: {set}");
    let other_set = Uuid::parse_str(&text(output(&set), "id")).expect("other set id");

    // A second portfolio with a strategy set anchored to it.
    let other_portfolio: Uuid = sqlx::query_scalar(
        "INSERT INTO portfolio (tenant_id, key, name)
         VALUES ($1, $2, 'Other portfolio') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(format!("other-{}", Uuid::now_v7().simple()))
    .fetch_one(&pg.super_pool)
    .await
    .expect("other portfolio");
    let (status, set) = running
        .invoke(
            "strategy.set_create",
            TOKEN,
            json!({
                "subject": "conveyor",
                "title": format!("Other portfolio set {suffix}"),
                "portfolio_id": other_portfolio
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "strategy.set_create other portfolio: {set}");
    let portfolio_set = Uuid::parse_str(&text(output(&set), "id")).expect("portfolio set id");

    let (campaigns_before, links_before) = campaign_anchor_counts(&pg, seeded.tenant_id).await;
    for strategy_set_id in [other_set, portfolio_set] {
        let mut input = campaign_create_input(
            &seeded,
            &board_id,
            &intake_id,
            &anchors,
            "Bad strategy set anchor campaign",
        );
        input["strategy_set_id"] = json!(strategy_set_id);
        let (status, refused) = running
            .invoke("campaign.create", TOKEN, input, None, None, None)
            .await;
        assert_eq!(status, 422, "strategy set anchored elsewhere: {refused}");
        let body = refused.to_string();
        assert!(
            body.contains("anchor_mismatch") && body.contains("anchored to"),
            "the refusal does not name the strategy-set anchor mismatch: {refused}"
        );
        assert_eq!(
            campaign_anchor_counts(&pg, seeded.tenant_id).await,
            (campaigns_before, links_before),
            "a refused strategy-set anchor wrote a campaign or trace link"
        );
    }
}

// @verify=CADR.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn campaign_create_refuses_a_model_anchored_elsewhere() {
    let (pg, running, seeded) = fixture().await;
    let (board_id, intake_id) = crm_board(&running).await;
    publish_campaign_contract(&pg, &seeded).await;
    let anchors = campaign_anchors(&pg, &running, &seeded).await;
    let other_programme = tenant_programme(&pg, &seeded).await;
    sqlx::query("UPDATE model SET programme_id = $3 WHERE tenant_id = $1 AND id = $2")
        .bind(seeded.tenant_id)
        .bind(anchors.course_of_action_model_id)
        .bind(other_programme)
        .execute(&pg.super_pool)
        .await
        .expect("anchor the model to another programme");

    let (campaigns_before, links_before) = campaign_anchor_counts(&pg, seeded.tenant_id).await;
    let input = campaign_create_input(
        &seeded,
        &board_id,
        &intake_id,
        &anchors,
        "Bad model anchor campaign",
    );
    let (status, refused) = running
        .invoke("campaign.create", TOKEN, input, None, None, None)
        .await;
    assert_eq!(status, 422, "model anchored elsewhere: {refused}");
    let body = refused.to_string();
    assert!(
        body.contains("anchor_mismatch") && body.contains("course-of-action model"),
        "the refusal does not name the model anchor mismatch: {refused}"
    );
    assert_eq!(
        campaign_anchor_counts(&pg, seeded.tenant_id).await,
        (campaigns_before, links_before),
        "a refused model anchor wrote a campaign or trace link"
    );
}

// @verify=CADR.4
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn campaign_create_accepts_matching_programme_portfolio_and_model_anchors() {
    let (pg, running, seeded) = fixture().await;
    let (board_id, intake_id) = crm_board(&running).await;
    publish_campaign_contract(&pg, &seeded).await;
    let anchors = campaign_anchors(&pg, &running, &seeded).await;
    sqlx::query("UPDATE model SET programme_id = $3 WHERE tenant_id = $1 AND id = $2")
        .bind(seeded.tenant_id)
        .bind(anchors.course_of_action_model_id)
        .bind(anchors.programme_id)
        .execute(&pg.super_pool)
        .await
        .expect("anchor the model to the campaign programme");

    let (status, created) = running
        .invoke(
            "campaign.create",
            TOKEN,
            campaign_create_input(
                &seeded,
                &board_id,
                &intake_id,
                &anchors,
                "Matching anchor campaign",
            ),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "matching anchors: {created}");
    let campaign_id = Uuid::parse_str(&text(output(&created), "campaign_id")).expect("campaign id");
    let row: (Option<Uuid>, Option<Uuid>, Option<Uuid>) = sqlx::query_as(
        "SELECT programme_id, project_id, strategy_set_id
           FROM campaign WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(campaign_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("campaign row");
    assert_eq!(row.0, Some(anchors.programme_id));
    assert_eq!(row.1, Some(anchors.project_id));
    assert_eq!(row.2, Some(anchors.strategy_set_id));
    let links: i64 = sqlx::query_scalar(
        "SELECT count(*)::bigint FROM trace_link
          WHERE tenant_id = $1 AND from_type = 'campaign' AND from_id = $2
            AND to_type = 'model_element' AND to_id = $3 AND kind = 'realises'",
    )
    .bind(seeded.tenant_id)
    .bind(campaign_id)
    .bind(anchors.course_of_action_element_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("realises trace link count");
    assert_eq!(
        links, 1,
        "the campaign → model_element realises link is written"
    );
}

/// `campaign.create` requires both anchors in its input (the anchor guard and open work-package
/// rule are covered by the MSP-3 tests above; the fixture's project carries an open package).
// @verify=SHACC.6
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn campaign_create_requires_a_programme_and_a_project() {
    let (pg, running, seeded) = fixture().await;
    let (board_id, intake_id) = crm_board(&running).await;
    publish_campaign_contract(&pg, &seeded).await;
    let anchors = campaign_anchors(&pg, &running, &seeded).await;
    let valid = campaign_create_input(
        &seeded,
        &board_id,
        &intake_id,
        &anchors,
        "Required anchors campaign",
    );

    let before = campaign_anchor_counts(&pg, seeded.tenant_id).await;
    for field in ["programme_id", "project_id"] {
        let mut missing = valid.clone();
        missing
            .as_object_mut()
            .expect("the input is an object")
            .remove(field)
            .expect("the valid input carries the field");
        let mut null = valid.clone();
        null[field] = Value::Null;
        for (case, input) in [("missing", missing), ("null", null)] {
            let (status, refused) = running
                .invoke("campaign.create", TOKEN, input, None, None, None)
                .await;
            assert_eq!(status, 422, "{field} {case}: {refused}");
            assert!(
                refused.to_string().contains(field),
                "the refusal of a {case} {field} does not name it: {refused}"
            );
            assert_eq!(
                campaign_anchor_counts(&pg, seeded.tenant_id).await,
                before,
                "a campaign with a {case} {field} wrote a row"
            );
        }
    }

    // The control: the same request with both anchors is accepted, so the refusals above are
    // about the missing anchor and nothing else.
    let (status, created) = running
        .invoke("campaign.create", TOKEN, valid, None, None, None)
        .await;
    assert_eq!(status, 201, "both anchors given: {created}");
    assert_eq!(
        campaign_anchor_counts(&pg, seeded.tenant_id).await.0,
        before.0 + 1
    );
}
