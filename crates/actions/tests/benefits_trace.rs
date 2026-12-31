//! C-U5 — the `benefits.trace` read: motivation-to-benefit path, `benefit_link` text-ref
//! resolution and derived campaign lead counts (conveyor#3160).
//!
//! `cargo test -p conveyor-actions --test benefits_trace`.
//!
//! scenario id CU5.1 `cu5_full_path`
//! scenario id CU5.2 `cu5_unlinked_empty`
//! scenario id CU5.3 `cu5_foreign_benefit_refused`
//! scenario id CU5.4 `cu5_resolves_text_refs`
//! scenario id CU5.5 `cu5_derived_lead_counts`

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

async fn create_programme(running: &support::Running, name: &str) -> String {
    let (status, body) = running
        .invoke(
            "programmes.create",
            TOKEN,
            json!({"name": name}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "programmes.create: {body}");
    text(output(&body), "id")
}

/// The BCM owner is a real `job_catalogue` row; §8.3 refuses a profile without one.
async fn owner_job(pg: &support::Pg, seeded: &support::Seeded) -> Uuid {
    let industry: Uuid = sqlx::query_scalar(
        "INSERT INTO industry (tenant_id, key, name) VALUES ($1, 'software', 'Software')
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("industry");
    sqlx::query_scalar(
        "INSERT INTO job_catalogue (tenant_id, job_key, industry_id, title)
         VALUES ($1, 'bcm', $2, 'Benefit owner') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(industry)
    .fetch_one(&pg.super_pool)
    .await
    .expect("job")
}

async fn create_benefit(
    running: &support::Running,
    programme: &str,
    reference: &str,
    owner: Uuid,
) -> String {
    let (status, body) = running
        .invoke(
            "benefits.create",
            TOKEN,
            json!({
                "programme_id": programme,
                "reference": reference,
                "description": format!("{reference} benefit"),
                "category": "delivery",
                "objectives": ["deliver the measured improvement"],
                "observable_outcome": "the measured outcome improves",
                "kpis": ["cycle time"],
                "baseline": {"value": 14, "measured_at": "2026-11-01"},
                "target": {"value": 8},
                "measurement_method": "card and run timestamps, weekly",
                "cost": {"realization": "the existing delivery loop"},
                "capabilities": ["C-21"],
                "preconditions": ["the delivery loop keeps running"],
                "risks": ["the measurement stops"],
                "owner_job_id": owner,
                "benefit_owner_job_id": owner,
                "operational_area": "delivery",
                "status": "draft",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "benefits.create: {body}");
    text(output(&body), "id")
}

/// The ids of the elements the traced path walks through.
struct PathModel {
    outcome: String,
    goal: String,
    driver: String,
    principle: String,
    capability: String,
    value_stream: String,
    course_of_action: String,
}

async fn create_element(
    running: &support::Running,
    model_id: &str,
    kind: &str,
    key: &str,
    name: &str,
) -> String {
    let (status, body) = running
        .invoke(
            "model_elements.create",
            TOKEN,
            json!({
                "model_id": model_id,
                "kind": kind,
                "name": name,
                "meta": {"key": key.to_ascii_lowercase(), "id": key.to_ascii_uppercase()}
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "model_elements.create {kind}: {body}");
    text(output(&body), "id")
}

async fn create_relationship(
    running: &support::Running,
    model_id: &str,
    kind: &str,
    source_id: &str,
    target_id: &str,
) {
    let (status, body) = running
        .invoke(
            "model_relationships.create",
            TOKEN,
            json!({
                "model_id": model_id,
                "kind": kind,
                "source_id": source_id,
                "target_id": target_id
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(
        status, 201,
        "model_relationships.create {kind} {source_id}->{target_id}: {body}"
    );
}

/// Create and publish one ArchiMate model carrying the Motivation/Strategy chain:
/// outcome -[realization]-> goal <-[influence]- driver, principle;
/// value_stream -[realization]-> outcome; capability -[serving]-> value_stream;
/// capability -[realization]-> course_of_action -[realization]-> goal.
async fn published_path_model(running: &support::Running) -> PathModel {
    let suffix = Uuid::now_v7().simple().to_string();
    let (status, model) = running
        .invoke(
            "models.create",
            TOKEN,
            json!({
                "title": format!("Benefits trace model {suffix}"),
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

    let outcome = create_element(running, &model_id, "outcome", "OUT-01", "Outcome one").await;
    let goal = create_element(running, &model_id, "goal", "GO-01", "Goal one").await;
    let driver = create_element(running, &model_id, "driver", "DR-01", "Driver one").await;
    let principle = create_element(running, &model_id, "principle", "AP-01", "Principle one").await;
    let capability =
        create_element(running, &model_id, "capability", "C-21", "Capability 21").await;
    let value_stream = create_element(
        running,
        &model_id,
        "value_stream",
        "VS-01",
        "Value stream one",
    )
    .await;
    let course_of_action = create_element(
        running,
        &model_id,
        "course_of_action",
        "COA-01",
        "Course of action one",
    )
    .await;

    create_relationship(running, &model_id, "realization", &outcome, &goal).await;
    create_relationship(running, &model_id, "influence", &driver, &goal).await;
    create_relationship(running, &model_id, "influence", &principle, &goal).await;
    create_relationship(running, &model_id, "realization", &value_stream, &outcome).await;
    create_relationship(running, &model_id, "serving", &capability, &value_stream).await;
    create_relationship(
        running,
        &model_id,
        "realization",
        &capability,
        &course_of_action,
    )
    .await;
    create_relationship(running, &model_id, "realization", &course_of_action, &goal).await;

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

    PathModel {
        outcome,
        goal,
        driver,
        principle,
        capability,
        value_stream,
        course_of_action,
    }
}

/// Trace one outcome element to one benefit profile with a `realises` edge.
async fn link_outcome_to_benefit(
    pg: &support::Pg,
    seeded: &support::Seeded,
    outcome_element: &str,
    benefit_id: &str,
) {
    sqlx::query(
        "INSERT INTO trace_link (tenant_id, from_type, from_id, to_type, to_id, kind)
         VALUES ($1, 'model_element', $2, 'benefit_profile', $3, 'realises')",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(outcome_element).expect("outcome element id"))
    .bind(Uuid::parse_str(benefit_id).expect("benefit id"))
    .execute(&pg.super_pool)
    .await
    .expect("link the outcome element to the benefit profile");
}

async fn crm_board(running: &support::Running, programme_id: &str) -> (String, String, String) {
    let (status, created) = running
        .invoke(
            "projects.create",
            TOKEN,
            json!({
                "title": format!("Trace pipeline {}", Uuid::now_v7().simple()),
                "project_type_code": "crm",
                "programme_id": programme_id
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "projects.create crm: {created}");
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
    assert_eq!(status, 200, "projects.get: {view}");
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
    assert_eq!(status, 200, "boards.get: {board}");
    let lane = output(&board)["lists"]
        .as_array()
        .expect("lists")
        .iter()
        .find(|row| row["list"]["kind"] == "intake")
        .unwrap_or_else(|| panic!("no intake lane in {board}"));
    (board_id, text(&lane["list"], "id"), project_id)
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

/// Create one campaign realising `course_of_action_element_id` in `programme_id` with the
/// given strategy set, through the strict `campaign.create` action.
#[allow(clippy::too_many_arguments)]
async fn create_campaign(
    running: &support::Running,
    seeded: &support::Seeded,
    programme_id: &str,
    strategy_set_id: &str,
    course_of_action_element_id: &str,
    board_id: &str,
    intake_id: &str,
    project_id: &str,
) -> String {
    let (status, created) = running
        .invoke(
            "campaign.create",
            TOKEN,
            json!({
                "name": "Traced campaign",
                "brief": {"reviewed": true, "objective": "trace acceptance"},
                "accountable_seat": seeded.user_id,
                "strategy_set_id": strategy_set_id,
                "course_of_action_element_id": course_of_action_element_id,
                "programme_id": programme_id,
                "project_id": project_id,
                "board_id": board_id,
                "list_id": intake_id,
                "lead_name": "First lead",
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

async fn strategy_set(running: &support::Running, programme_id: &str, title: &str) -> String {
    let (status, created) = running
        .invoke(
            "strategy.set_create",
            TOKEN,
            json!({
                "subject": "conveyor",
                "title": title,
                "programme_id": programme_id
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "strategy.set_create: {created}");
    text(output(&created), "id")
}

/// @verify=CU5.1
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cu5_full_path() {
    let (pg, running, seeded) = fixture().await;
    let programme = create_programme(&running, "Benefits trace programme").await;
    let owner = owner_job(&pg, &seeded).await;
    let benefit = create_benefit(&running, &programme, "B-01", owner).await;
    let model = published_path_model(&running).await;
    link_outcome_to_benefit(&pg, &seeded, &model.outcome, &benefit).await;

    // A campaign realising the course of action, anchored to a strategy set on the programme.
    let (board_id, intake_id, project_id) = crm_board(&running, &programme).await;
    let project = Uuid::parse_str(&project_id).expect("project id");
    support::campaign::open_work_package(&pg, &seeded, project).await;
    publish_campaign_contract(&pg, &seeded).await;
    let set_id = strategy_set(&running, &programme, "Trace strategy set").await;
    let campaign_id = create_campaign(
        &running,
        &seeded,
        &programme,
        &set_id,
        &model.course_of_action,
        &board_id,
        &intake_id,
        &project_id,
    )
    .await;

    let (status, body) = running
        .invoke(
            "benefits.trace",
            TOKEN,
            json!({"benefit_profile_id": benefit}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "benefits.trace: {body}");
    let out = output(&body);
    assert_eq!(out["status"], json!("linked"), "{body}");
    assert_eq!(out["benefit_profile_id"], json!(benefit));
    assert_eq!(out["programme_id"], json!(programme));
    assert_eq!(out["outcome"]["id"], json!(model.outcome));
    assert_eq!(out["outcome"]["kind"], json!("outcome"));

    let paths = out["paths"].as_array().expect("paths array");
    assert_eq!(paths.len(), 1, "one linked outcome gives one path: {body}");
    let path = &paths[0];
    assert_eq!(path["outcome"]["id"], json!(model.outcome));
    assert_eq!(path["outcome"]["kind"], json!("outcome"));
    assert_eq!(path["goals"][0]["id"], json!(model.goal));
    assert_eq!(path["goals"][0]["kind"], json!("goal"));
    assert_eq!(path["drivers"][0]["id"], json!(model.driver));
    assert_eq!(path["drivers"][0]["kind"], json!("driver"));
    assert_eq!(path["principles"][0]["id"], json!(model.principle));
    assert_eq!(path["principles"][0]["kind"], json!("principle"));
    assert_eq!(path["capabilities"][0]["id"], json!(model.capability));
    assert_eq!(path["capabilities"][0]["kind"], json!("capability"));
    assert_eq!(path["value_streams"][0]["id"], json!(model.value_stream));
    assert_eq!(path["value_streams"][0]["kind"], json!("value_stream"));
    assert_eq!(path["campaigns"][0]["id"], json!(campaign_id));
    assert_eq!(path["campaigns"][0]["kind"], json!("campaign"));
    assert_eq!(path["campaigns"][0]["strategy_set"]["id"], json!(set_id));
    assert_eq!(
        path["campaigns"][0]["strategy_set"]["kind"],
        json!("strategy_set")
    );
    assert_eq!(path["strategy_sets"][0]["id"], json!(set_id));
    assert_eq!(path["strategy_sets"][0]["kind"], json!("strategy_set"));
}

/// @verify=CU5.2
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cu5_unlinked_empty() {
    let (pg, running, seeded) = fixture().await;
    let programme = create_programme(&running, "Benefits trace unlinked").await;
    let owner = owner_job(&pg, &seeded).await;
    let benefit = create_benefit(&running, &programme, "B-02", owner).await;

    let (status, body) = running
        .invoke(
            "benefits.trace",
            TOKEN,
            json!({"benefit_profile_id": benefit}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "benefits.trace: {body}");
    let out = output(&body);
    assert_eq!(out["status"], json!("unlinked"), "{body}");
    assert!(out["outcome"].is_null(), "outcome is null: {body}");
    assert_eq!(
        out["paths"].as_array().map(Vec::len),
        Some(0),
        "no path is invented: {body}"
    );
    assert_eq!(out["benefit_profile_id"], json!(benefit));
}

/// @verify=CU5.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cu5_foreign_benefit_refused() {
    let (pg, running, seeded) = fixture().await;
    let programme = create_programme(&running, "Benefits trace home").await;
    let owner = owner_job(&pg, &seeded).await;
    let benefit = create_benefit(&running, &programme, "B-03", owner).await;

    // Another tenant's programme and benefit profile.
    let other = support::seed(&pg, "dev-b", "bob", "Bob").await;
    let other_programme: Uuid = sqlx::query_scalar(
        "INSERT INTO programme (tenant_id, name, owner_user_id)
         VALUES ($1, 'Other tenant programme', $2) RETURNING id",
    )
    .bind(other.tenant_id)
    .bind(other.user_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("other programme");
    let other_benefit: Uuid = sqlx::query_scalar(
        "INSERT INTO benefit_profile
             (tenant_id, programme_id, reference, baseline, target, measurement_method,
              benefit_owner_job_id, capabilities, operational_area, status)
         VALUES ($1, $2, 'B-OTHER', '{\"value\": 1}', '{\"value\": 0}', 'measured',
                 NULL, '[\"C-21\"]'::jsonb, 'delivery', 'draft')
         RETURNING id",
    )
    .bind(other.tenant_id)
    .bind(other_programme)
    .fetch_one(&pg.super_pool)
    .await
    .expect("other benefit");

    for foreign in [other_benefit, Uuid::now_v7()] {
        let (status, body) = running
            .invoke(
                "benefits.trace",
                TOKEN,
                json!({"benefit_profile_id": foreign}),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 404, "benefits.trace foreign {foreign}: {body}");
        assert!(
            body.get("output")
                .and_then(|out| out.get("paths"))
                .is_none(),
            "no path is returned for a foreign benefit: {body}"
        );
    }

    // The caller's own benefit is still readable.
    let (status, body) = running
        .invoke(
            "benefits.trace",
            TOKEN,
            json!({"benefit_profile_id": benefit}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "own benefit: {body}");
}

/// @verify=CU5.4
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cu5_resolves_text_refs() {
    let (pg, running, seeded) = fixture().await;
    let programme = create_programme(&running, "Benefits trace refs").await;
    let owner = owner_job(&pg, &seeded).await;
    let benefit = create_benefit(&running, &programme, "B-04", owner).await;
    let model = published_path_model(&running).await;
    link_outcome_to_benefit(&pg, &seeded, &model.outcome, &benefit).await;

    // A tenant capability row whose code `C-21` a capability_ref names.
    let capability_id: Uuid = sqlx::query_scalar(
        "INSERT INTO capability (tenant_id, domain_id, code, label, status)
         VALUES ($1,
                 (SELECT id FROM capability_domain WHERE tenant_id = $1
                   ORDER BY code LIMIT 1),
                 'C-21', 'Benefits realisation management', 'active')
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("capability row");

    // Two benefit_link rows: the first resolves by capability code, element key and element
    // key; the second resolves by capability code and element name and carries one unresolved
    // reference (`OUT-99`) and one unknown capability code (`C-99`).
    let first_link: Uuid = sqlx::query_scalar(
        "INSERT INTO benefit_link
             (tenant_id, programme_id, output_ref, capability_ref, operational_outcome,
              benefit_id, strategic_objective)
         VALUES ($1, $2, 'WBS output 1', 'C-21', 'OUT-01', $3, 'GO-01')
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(&programme).expect("programme id"))
    .bind(Uuid::parse_str(&benefit).expect("benefit id"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("first benefit_link");
    let second_link: Uuid = sqlx::query_scalar(
        "INSERT INTO benefit_link
             (tenant_id, programme_id, output_ref, capability_ref, operational_outcome,
              benefit_id, strategic_objective)
         VALUES ($1, $2, 'WBS output 2', 'C-99', 'OUT-99', $3, 'Goal one')
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(&programme).expect("programme id"))
    .bind(Uuid::parse_str(&benefit).expect("benefit id"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("second benefit_link");

    let before: Vec<(Uuid, String, String, String, i64)> = sqlx::query_as(
        "SELECT id, capability_ref, operational_outcome, strategic_objective, version
           FROM benefit_link WHERE tenant_id = $1 ORDER BY id",
    )
    .bind(seeded.tenant_id)
    .fetch_all(&pg.super_pool)
    .await
    .expect("benefit_link rows before");
    let links_before: i64 =
        sqlx::query_scalar("SELECT count(*)::bigint FROM benefit_link WHERE tenant_id = $1")
            .bind(seeded.tenant_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("benefit_link count");

    let (status, body) = running
        .invoke(
            "benefits.trace",
            TOKEN,
            json!({"benefit_profile_id": benefit}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "benefits.trace: {body}");
    let out = output(&body);
    let resolved = out["resolved"].as_array().expect("resolved array");
    let unlinked = out["unlinked"].as_array().expect("unlinked array");

    let find = |link_id: Uuid, column: &str| {
        resolved.iter().find(|item| {
            item["benefit_link_id"] == json!(link_id.to_string()) && item["column"] == json!(column)
        })
    };
    let cap = find(first_link, "capability_ref")
        .unwrap_or_else(|| panic!("capability_ref resolved: {body}"));
    assert_eq!(cap["reference"], json!("C-21"));
    assert_eq!(cap["resolved"]["id"], json!(capability_id.to_string()));
    assert_eq!(cap["resolved"]["kind"], json!("capability"));
    let goal = find(first_link, "strategic_objective")
        .unwrap_or_else(|| panic!("strategic_objective resolved by key: {body}"));
    assert_eq!(goal["resolved"]["id"], json!(model.goal));
    assert_eq!(goal["resolved"]["kind"], json!("goal"));
    let outcome = find(first_link, "operational_outcome")
        .unwrap_or_else(|| panic!("operational_outcome resolved by key: {body}"));
    assert_eq!(outcome["resolved"]["id"], json!(model.outcome));
    assert_eq!(outcome["resolved"]["kind"], json!("outcome"));
    let goal_by_name = find(second_link, "strategic_objective")
        .unwrap_or_else(|| panic!("strategic_objective resolved by name: {body}"));
    assert_eq!(goal_by_name["resolved"]["id"], json!(model.goal));

    // The unresolved references are returned in `unlinked[]`, never guessed.
    assert_eq!(unlinked.len(), 2, "two unresolved refs: {body}");
    assert!(unlinked.iter().any(|item| {
        item["benefit_link_id"] == json!(second_link.to_string())
            && item["column"] == json!("operational_outcome")
            && item["reference"] == json!("OUT-99")
    }));
    assert!(unlinked.iter().any(|item| {
        item["benefit_link_id"] == json!(second_link.to_string())
            && item["column"] == json!("capability_ref")
            && item["reference"] == json!("C-99")
    }));

    // No benefit_link row was rewritten, backfilled or removed by the read.
    let after: Vec<(Uuid, String, String, String, i64)> = sqlx::query_as(
        "SELECT id, capability_ref, operational_outcome, strategic_objective, version
           FROM benefit_link WHERE tenant_id = $1 ORDER BY id",
    )
    .bind(seeded.tenant_id)
    .fetch_all(&pg.super_pool)
    .await
    .expect("benefit_link rows after");
    assert_eq!(
        before, after,
        "benefits.trace leaves benefit_link untouched"
    );
    let links_after: i64 =
        sqlx::query_scalar("SELECT count(*)::bigint FROM benefit_link WHERE tenant_id = $1")
            .bind(seeded.tenant_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("benefit_link count");
    assert_eq!(links_before, links_after);
}

/// @verify=CU5.5
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cu5_derived_lead_counts() {
    let (pg, running, seeded) = fixture().await;
    let programme = create_programme(&running, "Benefits trace counts").await;
    let owner = owner_job(&pg, &seeded).await;
    let benefit = create_benefit(&running, &programme, "B-05", owner).await;
    let model = published_path_model(&running).await;
    link_outcome_to_benefit(&pg, &seeded, &model.outcome, &benefit).await;

    let (board_id, intake_id, project_id) = crm_board(&running, &programme).await;
    let project = Uuid::parse_str(&project_id).expect("project id");
    support::campaign::open_work_package(&pg, &seeded, project).await;
    publish_campaign_contract(&pg, &seeded).await;
    let set_id = strategy_set(&running, &programme, "Trace counts set").await;
    let campaign_id = create_campaign(
        &running,
        &seeded,
        &programme,
        &set_id,
        &model.course_of_action,
        &board_id,
        &intake_id,
        &project_id,
    )
    .await;

    // A second lead: qualified through lead.qualify and handed over.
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
                "source": "trace-test",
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

    let leads_before: i64 =
        sqlx::query_scalar("SELECT count(*)::bigint FROM lead WHERE tenant_id = $1")
            .bind(seeded.tenant_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("lead count");
    let qualifications_before: i64 =
        sqlx::query_scalar("SELECT count(*)::bigint FROM lead_qualification WHERE tenant_id = $1")
            .bind(seeded.tenant_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("lead_qualification count");
    let handovers_before: i64 =
        sqlx::query_scalar("SELECT count(*)::bigint FROM lead_handover WHERE tenant_id = $1")
            .bind(seeded.tenant_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("lead_handover count");
    let campaigns_before: i64 =
        sqlx::query_scalar("SELECT count(*)::bigint FROM campaign WHERE tenant_id = $1")
            .bind(seeded.tenant_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("campaign count");

    let (status, body) = running
        .invoke(
            "benefits.trace",
            TOKEN,
            json!({"benefit_profile_id": benefit}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "benefits.trace: {body}");
    let out = output(&body);
    let path = &out["paths"][0];
    assert_eq!(path["campaigns"][0]["id"], json!(campaign_id));
    let counts = &path["campaigns"][0]["lead_counts"];
    assert_eq!(counts["captured"], json!(2), "{body}");
    assert_eq!(counts["qualified"], json!(1), "{body}");
    assert_eq!(counts["handed_over"], json!(1), "{body}");

    // The read wrote nothing: the row counts of every table on the path are unchanged.
    let leads_after: i64 =
        sqlx::query_scalar("SELECT count(*)::bigint FROM lead WHERE tenant_id = $1")
            .bind(seeded.tenant_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("lead count");
    let qualifications_after: i64 =
        sqlx::query_scalar("SELECT count(*)::bigint FROM lead_qualification WHERE tenant_id = $1")
            .bind(seeded.tenant_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("lead_qualification count");
    let handovers_after: i64 =
        sqlx::query_scalar("SELECT count(*)::bigint FROM lead_handover WHERE tenant_id = $1")
            .bind(seeded.tenant_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("lead_handover count");
    let campaigns_after: i64 =
        sqlx::query_scalar("SELECT count(*)::bigint FROM campaign WHERE tenant_id = $1")
            .bind(seeded.tenant_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("campaign count");
    assert_eq!(
        (
            leads_before,
            qualifications_before,
            handovers_before,
            campaigns_before
        ),
        (
            leads_after,
            qualifications_after,
            handovers_after,
            campaigns_after
        ),
        "benefits.trace stores nothing"
    );

    // The read is deterministic: a second call returns the same document.
    let (status, again) = running
        .invoke(
            "benefits.trace",
            TOKEN,
            json!({"benefit_profile_id": benefit}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "benefits.trace second call: {again}");
    assert_eq!(
        output(&body),
        output(&again),
        "benefits.trace is deterministic"
    );
}
