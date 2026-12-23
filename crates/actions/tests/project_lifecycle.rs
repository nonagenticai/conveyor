//! conveyor#2439 — projects: clone, draft, from-intent, child ordering and deliverable CRUD.
//!
//! The nine scenarios of the issue's Definition of done, one test per `@verify` id:
//!
//! * `PRJ.P1.1` `clone_copies_configuration_without_runs`
//! * `PRJ.P1.2` `draft_is_inert_until_activated`
//! * `PRJ.P1.3` `from_intent_derives_a_draft`
//! * `PRJ.P2.1` `child_is_listed_under_parent`
//! * `PRJ.P2.2` `children_reorder_persists`
//! * `PRJ.P2.3` `child_cycle_is_refused`
//! * `PRJ.P3.1` `deliverable_crud_round_trip`
//! * `PRJ.P3.2` `deliverable_names_unique_and_capped`
//! * `PRJ.P3.3` `audio_only_deliverable_starts`

use crate::support;

use conveyor_actions::{ActionError, InvokeOutcome, InvokeRequest, Precondition, invoke, registry};
use conveyor_auth::Role;
use conveyor_domain::TenantId;
use conveyor_store as store;
use serde_json::{Value, json};
use uuid::Uuid;

fn request(
    actor: Uuid,
    action: &str,
    input: Value,
    precondition: Option<i64>,
    approval_id: Option<Uuid>,
) -> InvokeRequest {
    InvokeRequest {
        action: action.to_owned(),
        input,
        precondition: precondition.map(Precondition::Version),
        idempotency_key: None,
        approval_id,
        actor_id: actor,
        actor_kind: "user".to_owned(),
        role: Role::Admin,
        policy: Default::default(),
        authority: conveyor_actions::Authority::Role,
        request_id: Some(format!("rid-{action}")),
        trace_id: Some(format!("trace-{action}")),
        depth: 0,
        app_key: "conveyor-test".to_owned(),
        usage: None::<conveyor_actions::UsageContext>,
        credential_alias: None,
    }
}

async fn invoke_raw(
    pg: &support::Pg,
    tenant: TenantId,
    actor: Uuid,
    action: &str,
    input: Value,
    precondition: Option<i64>,
    approval_id: Option<Uuid>,
) -> Result<InvokeOutcome, ActionError> {
    invoke(
        &pg.runtime,
        registry(),
        tenant,
        request(actor, action, input, precondition, approval_id),
    )
    .await
}

async fn ok(pg: &support::Pg, tenant: TenantId, actor: Uuid, action: &str, input: Value) -> Value {
    let outcome = invoke_raw(pg, tenant, actor, action, input, None, None)
        .await
        .unwrap_or_else(|error| panic!("{action} refused: {} — {}", error.code, error.detail));
    outcome.body["output"].clone()
}

async fn ok_with(
    pg: &support::Pg,
    tenant: TenantId,
    actor: Uuid,
    action: &str,
    input: Value,
    precondition: i64,
) -> Value {
    let outcome = invoke_raw(pg, tenant, actor, action, input, Some(precondition), None)
        .await
        .unwrap_or_else(|error| panic!("{action} refused: {} — {}", error.code, error.detail));
    outcome.body["output"].clone()
}

async fn refused(
    pg: &support::Pg,
    tenant: TenantId,
    actor: Uuid,
    action: &str,
    input: Value,
) -> ActionError {
    invoke_raw(pg, tenant, actor, action, input, None, None)
        .await
        .expect_err(&format!("{action} must be refused"))
}

async fn fixture() -> (support::Pg, support::Seeded) {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::seed_catalogue(&pg.runtime, Some("dev-a"))
        .await
        .expect("the embedded catalogue seed imports");
    (pg, seeded)
}

async fn create_project(pg: &support::Pg, seeded: &support::Seeded, input: Value) -> String {
    let created = ok(pg, seeded.tenant, seeded.user_id, "projects.create", input).await;
    created["id"]
        .as_str()
        .unwrap_or_else(|| panic!("the created project has no id: {created}"))
        .to_owned()
}

/// An approved destructive gate for `action` over `input`, computed from the action's own
/// declared approval target.
async fn approval_for(pg: &support::Pg, tenant: TenantId, action: &str, input: &Value) -> Uuid {
    let spec = registry()
        .get(action)
        .unwrap_or_else(|| panic!("{action} is registered"));
    let target = (spec
        .approval_target
        .expect("a declared approval target")
        .compute)(input)
    .expect("the approval target computes");
    let mut tx = store::begin_scoped(&pg.owner, tenant)
        .await
        .expect("scope the approval insert");
    let new = store::approval::NewApproval {
        run_id: None,
        card_id: None,
        project_id: None,
        eval_id: None,
        gate: action.to_owned(),
        kind: "gate".to_owned(),
        required_decisions: 1,
        requested_by: None,
        expires_at: None,
        callback_url: None,
        correlation_id: None,
        meta: json!({ "target": target }),
    };
    let approval = store::approval::insert_approval_tx(&mut tx, tenant, &new)
        .await
        .expect("insert the gate");
    sqlx::query("UPDATE approval SET status = 'approved' WHERE id = $1")
        .bind(approval.id)
        .execute(&mut *tx)
        .await
        .expect("approve the gate");
    tx.commit().await.expect("commit the gate");
    approval.id
}

/// @verify=PRJ.P1.1 — cloning copies configuration (phases, work packages, tranche metadata)
/// and nothing else; the new project is a draft with no runs or deliverables and the source is
/// unchanged.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn clone_copies_configuration_without_runs() {
    let (pg, seeded) = fixture().await;
    let source_id = create_project(
        &pg,
        &seeded,
        json!({
            "title": "Source project",
            "project_type_code": "delivery",
            "description": "source description",
            "problem_statement": "source problem",
        }),
    )
    .await;
    let source_uuid = Uuid::parse_str(source_id.as_str()).expect("source uuid");

    // Configure the source with a programme/tranche and programme metadata.
    let portfolio_id: Uuid = sqlx::query_scalar("SELECT portfolio_id FROM project WHERE id = $1")
        .bind(source_uuid)
        .fetch_one(&pg.super_pool)
        .await
        .expect("source portfolio");
    let programme_id: Uuid = sqlx::query_scalar(
        "INSERT INTO programme (tenant_id, name, portfolio_id)
         VALUES ($1, 'Source programme', $2) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(portfolio_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert programme");
    let tranche_id: Uuid = sqlx::query_scalar(
        "INSERT INTO programme_tranche (tenant_id, programme_id, number, state)
         VALUES ($1, $2, 1, 'authorised') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(programme_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert tranche");
    sqlx::query(
        "UPDATE project
            SET programme_id = $2, tranche_id = $3,
                meta = meta || '{\"tranche\":\"T15\",\"track\":\"v2\"}'::jsonb
          WHERE id = $1",
    )
    .bind(source_uuid)
    .bind(programme_id)
    .bind(tranche_id)
    .execute(&pg.super_pool)
    .await
    .expect("configure source project");

    // A phase with a work package, a deliverable and a run on the source.
    let phase_id: Uuid = sqlx::query_scalar(
        "INSERT INTO wbs_node (tenant_id, project_id, position, kind, title, body)
         VALUES ($1, $2, 1, 'phase', 'Phase one', 'phase body') RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(source_uuid)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert phase");
    let board_id: Uuid = sqlx::query_scalar(
        "SELECT id FROM board
          WHERE tenant_id = $1 AND project_id = $2
          ORDER BY position, id LIMIT 1",
    )
    .bind(seeded.tenant_id)
    .bind(source_uuid)
    .fetch_one(&pg.super_pool)
    .await
    .expect("source board");
    let intake_id: Uuid = sqlx::query_scalar(
        "SELECT id FROM list
          WHERE tenant_id = $1 AND board_id = $2 AND kind = 'intake'
          ORDER BY position, id LIMIT 1",
    )
    .bind(seeded.tenant_id)
    .bind(board_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("source intake lane");
    let card_type_id: Uuid =
        sqlx::query_scalar("SELECT id FROM card_type WHERE tenant_id = $1 ORDER BY code LIMIT 1")
            .bind(seeded.tenant_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("a seeded card type");
    let source_card_id: Uuid = sqlx::query_scalar(
        "INSERT INTO card (tenant_id, board_id, list_id, card_type_id, name, position, created_by)
         VALUES ($1, $2, $3, $4, 'Work package one', 1024, $5) RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(board_id)
    .bind(intake_id)
    .bind(card_type_id)
    .bind(seeded.user_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert source work-package card");
    sqlx::query(
        "INSERT INTO wbs_node (tenant_id, project_id, parent_id, position, kind, title, card_id)
         VALUES ($1, $2, $3, 1, 'work_package', 'Work package one', $4)",
    )
    .bind(seeded.tenant_id)
    .bind(source_uuid)
    .bind(phase_id)
    .bind(source_card_id)
    .execute(&pg.super_pool)
    .await
    .expect("insert work package");
    let deliverable = ok(
        &pg,
        seeded.tenant,
        seeded.user_id,
        "projects.deliverable_create",
        json!({
            "project_id": source_id,
            "name": "Source deliverable",
            "kind": "document",
        }),
    )
    .await;
    assert!(deliverable["id"].is_string(), "{deliverable}");
    sqlx::query("INSERT INTO run (tenant_id, project_id, status) VALUES ($1, $2, 'queued')")
        .bind(seeded.tenant_id)
        .bind(source_uuid)
        .execute(&pg.super_pool)
        .await
        .expect("insert source run");

    let cloned = ok(
        &pg,
        seeded.tenant,
        seeded.user_id,
        "projects.clone",
        json!({ "id": source_id, "name": "Cloned project" }),
    )
    .await;
    assert_eq!(cloned["status"].as_str(), Some("draft"), "{cloned}");
    assert_eq!(
        cloned["project_type_code"].as_str(),
        Some("delivery"),
        "{cloned}"
    );
    assert_eq!(
        cloned["description"].as_str(),
        Some("source description"),
        "{cloned}"
    );
    let programme_id_text = programme_id.to_string();
    assert_eq!(
        cloned["programme_id"].as_str(),
        Some(programme_id_text.as_str()),
        "{cloned}"
    );
    assert_eq!(cloned["meta"]["tranche"].as_str(), Some("T15"), "{cloned}");
    let cloned_uuid = Uuid::parse_str(
        cloned["id"]
            .as_str()
            .unwrap_or_else(|| panic!("cloned id: {cloned}")),
    )
    .expect("cloned uuid");

    let cloned_tranche: Option<Uuid> =
        sqlx::query_scalar("SELECT tranche_id FROM project WHERE id = $1")
            .bind(cloned_uuid)
            .fetch_one(&pg.super_pool)
            .await
            .expect("cloned tranche");
    assert_eq!(cloned_tranche, Some(tranche_id));

    let nodes: Vec<(String, Option<Uuid>, Option<Uuid>)> = sqlx::query_as(
        "SELECT title, parent_id, card_id FROM wbs_node
          WHERE tenant_id = $1 AND project_id = $2 ORDER BY position, id",
    )
    .bind(seeded.tenant_id)
    .bind(cloned_uuid)
    .fetch_all(&pg.super_pool)
    .await
    .expect("cloned wbs nodes");
    assert_eq!(
        nodes.len(),
        2,
        "phases and work packages are copied: {nodes:?}"
    );
    assert_eq!(nodes[0].0, "Phase one");
    assert!(nodes[0].1.is_none());
    assert!(nodes[0].2.is_none());
    assert_eq!(nodes[1].0, "Work package one");
    assert!(
        nodes[1].1.is_some(),
        "the work package keeps its phase parent"
    );
    let cloned_card = nodes[1]
        .2
        .expect("a cloned work package carries a fresh card");
    assert_ne!(
        cloned_card, source_card_id,
        "the clone's work package card is new, not the source card"
    );

    let runs: i64 =
        sqlx::query_scalar("SELECT count(*) FROM run WHERE tenant_id = $1 AND project_id = $2")
            .bind(seeded.tenant_id)
            .bind(cloned_uuid)
            .fetch_one(&pg.super_pool)
            .await
            .expect("count cloned runs");
    assert_eq!(runs, 0, "a clone copies no runs");
    let deliverables: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM project_deliverable WHERE tenant_id = $1 AND project_id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(cloned_uuid)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count cloned deliverables");
    assert_eq!(deliverables, 0, "a clone copies no deliverables");

    let source_name: String = sqlx::query_scalar("SELECT name FROM project WHERE id = $1")
        .bind(source_uuid)
        .fetch_one(&pg.super_pool)
        .await
        .expect("source unchanged");
    assert_eq!(source_name, "Source project");
    let source_nodes: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM wbs_node WHERE tenant_id = $1 AND project_id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(source_uuid)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count source nodes");
    assert_eq!(source_nodes, 2, "the source keeps its nodes");
    let source_deliverables: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM project_deliverable WHERE tenant_id = $1 AND project_id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(source_uuid)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count source deliverables");
    assert_eq!(source_deliverables, 1, "the source keeps its deliverable");
    let source_runs: i64 =
        sqlx::query_scalar("SELECT count(*) FROM run WHERE tenant_id = $1 AND project_id = $2")
            .bind(seeded.tenant_id)
            .bind(source_uuid)
            .fetch_one(&pg.super_pool)
            .await
            .expect("count source runs");
    assert_eq!(source_runs, 1, "the source keeps its run");
}

/// @verify=PRJ.P1.2 — a draft project is retrievable with draft status and cannot start work
/// until activated.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn draft_is_inert_until_activated() {
    let (pg, seeded) = fixture().await;
    let draft = ok(
        &pg,
        seeded.tenant,
        seeded.user_id,
        "projects.draft",
        json!({ "title": "Draft project", "project_type_code": "delivery" }),
    )
    .await;
    assert_eq!(draft["status"].as_str(), Some("draft"), "{draft}");
    let draft_id = draft["id"]
        .as_str()
        .unwrap_or_else(|| panic!("draft id: {draft}"))
        .to_owned();
    let read = ok(
        &pg,
        seeded.tenant,
        seeded.user_id,
        "projects.get",
        json!({ "id": draft_id }),
    )
    .await;
    assert_eq!(read["project"]["status"].as_str(), Some("draft"));

    let refused_start = refused(
        &pg,
        seeded.tenant,
        seeded.user_id,
        "projects.execute",
        json!({ "project_id": draft_id }),
    )
    .await;
    assert_eq!(refused_start.status, 409, "{}", refused_start.detail);
    assert_eq!(refused_start.code, "project_not_active");

    let activated = ok(
        &pg,
        seeded.tenant,
        seeded.user_id,
        "projects.activate",
        json!({ "id": draft_id }),
    )
    .await;
    assert_eq!(activated["project"]["status"].as_str(), Some("active"));
}

/// @verify=PRJ.P1.3 — a free-text intent yields a draft project whose name, description and
/// project type are derived from it and whose meta records the intent.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn from_intent_derives_a_draft() {
    let (pg, seeded) = fixture().await;
    // SPEC_V2 §7.3: the project type is a laya decision over the authored option set.
    let stub = support::LayaStub::start(json!({
        "answers": {"decision": {"choice": "audiobook", "confidence": 0.9}}
    }))
    .await;
    support::register_service_endpoint(&pg, seeded.tenant, "decision_model", &stub.base, None)
        .await;
    {
        let mut tx = store::begin_scoped(&pg.owner, seeded.tenant)
            .await
            .expect("scope the decision fixture");
        store::ladder::insert_laya_config_tx(
            &mut tx,
            seeded.tenant,
            &store::ladder::NewLayaConfig {
                model_ref: "jev-latest".to_owned(),
                params: json!({}),
                timeout_ms: 3000,
            },
        )
        .await
        .expect("laya config");
        let (set, _entries) = store::ladder::insert_option_set_tx(
            &mut tx,
            seeded.tenant,
            &store::ladder::NewOptionSet {
                kind: "project.type".to_owned(),
                gate: None,
                origin: "library".to_owned(),
                entries: vec![
                    store::ladder::NewOptionEntry {
                        key: "audiobook".to_owned(),
                        label: "Audiobook".to_owned(),
                        criteria: "A narrated edition".to_owned(),
                        position: 1,
                    },
                    store::ladder::NewOptionEntry {
                        key: "generic".to_owned(),
                        label: "Generic".to_owned(),
                        criteria: "A generic project".to_owned(),
                        position: 2,
                    },
                ],
            },
        )
        .await
        .expect("option set");
        store::ladder::publish_option_set_tx(&mut tx, seeded.tenant, set.id, None)
            .await
            .expect("publish the option set");
        store::ladder::insert_policy_tx(
            &mut tx,
            seeded.tenant,
            &store::ladder::NewPolicy {
                kind: "project.type".to_owned(),
                gate: None,
                threshold: Some(0.5),
                fail_policy: "closed".to_owned(),
                action: "handover".to_owned(),
                meta: json!({}),
                fire_when: None,
            },
        )
        .await
        .expect("project.type policy");
        store::secret::create_secret_tx(
            &mut tx,
            seeded.tenant,
            "decision_model.token",
            b"test-laya-token",
            "tenant",
        )
        .await
        .expect("decision_model token");
        tx.commit().await.expect("commit the decision fixture");
    }
    let intent = "Audiobook: a narrated edition of the handbook";
    let created = ok(
        &pg,
        seeded.tenant,
        seeded.user_id,
        "projects.from_intent",
        json!({ "intent": intent }),
    )
    .await;
    assert_eq!(created["status"].as_str(), Some("draft"), "{created}");
    assert_eq!(created["name"].as_str(), Some(intent), "{created}");
    assert_eq!(created["description"].as_str(), Some(intent), "{created}");
    assert_eq!(
        created["project_type_code"].as_str(),
        Some("audiobook"),
        "{created}"
    );
    assert_eq!(
        created["meta"]["intent"].as_str(),
        Some(intent),
        "{created}"
    );
    assert_eq!(stub.calls(), 1, "the project type was decided by laya once");
}

/// @verify=PRJ.P2.1 — a child project is created under its parent, listed in creation order,
/// and reading the child names the parent.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn child_is_listed_under_parent() {
    let (pg, seeded) = fixture().await;
    let parent_id = create_project(
        &pg,
        &seeded,
        json!({ "title": "Course", "project_type_code": "course" }),
    )
    .await;
    let mut child_ids = Vec::new();
    for title in ["Lesson A", "Lesson B", "Lesson C"] {
        let child = ok(
            &pg,
            seeded.tenant,
            seeded.user_id,
            "projects.create",
            json!({
                "title": title,
                "project_type_code": "lesson",
                "parent_project_id": parent_id,
            }),
        )
        .await;
        assert_eq!(
            child["parent_project_id"].as_str(),
            Some(parent_id.as_str()),
            "{child}"
        );
        child_ids.push(
            child["id"]
                .as_str()
                .unwrap_or_else(|| panic!("child id: {child}"))
                .to_owned(),
        );
    }
    let listed = ok(
        &pg,
        seeded.tenant,
        seeded.user_id,
        "projects.children",
        json!({ "id": parent_id }),
    )
    .await;
    let listed_ids: Vec<String> = listed["items"]
        .as_array()
        .expect("items")
        .iter()
        .map(|item| {
            item["id"]
                .as_str()
                .unwrap_or_else(|| panic!("listed id: {item}"))
                .to_owned()
        })
        .collect();
    assert_eq!(listed_ids, child_ids, "children list in creation order");

    let child = ok(
        &pg,
        seeded.tenant,
        seeded.user_id,
        "projects.get",
        json!({ "id": child_ids[0] }),
    )
    .await;
    assert_eq!(
        child["project"]["parent_project_id"].as_str(),
        Some(parent_id.as_str()),
        "{child}"
    );
}

/// @verify=PRJ.P2.2 — children are reordered and every later read returns the new order.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn children_reorder_persists() {
    let (pg, seeded) = fixture().await;
    let parent_id = create_project(
        &pg,
        &seeded,
        json!({ "title": "Course", "project_type_code": "course" }),
    )
    .await;
    let mut child_ids = Vec::new();
    for title in ["Lesson A", "Lesson B", "Lesson C"] {
        child_ids.push(
            create_project(
                &pg,
                &seeded,
                json!({
                    "title": title,
                    "project_type_code": "lesson",
                    "parent_project_id": parent_id,
                }),
            )
            .await,
        );
    }
    let reordered = vec![
        child_ids[2].clone(),
        child_ids[0].clone(),
        child_ids[1].clone(),
    ];
    let out = ok(
        &pg,
        seeded.tenant,
        seeded.user_id,
        "projects.reorder_children",
        json!({ "parent_project_id": parent_id, "child_ids": reordered }),
    )
    .await;
    let returned_ids: Vec<String> = out["items"]
        .as_array()
        .expect("items")
        .iter()
        .map(|item| item["id"].as_str().expect("id").to_owned())
        .collect();
    assert_eq!(returned_ids, reordered);

    let later = ok(
        &pg,
        seeded.tenant,
        seeded.user_id,
        "projects.children",
        json!({ "id": parent_id }),
    )
    .await;
    let later_ids: Vec<String> = later["items"]
        .as_array()
        .expect("items")
        .iter()
        .map(|item| item["id"].as_str().expect("id").to_owned())
        .collect();
    assert_eq!(
        later_ids, reordered,
        "the new order persists on later reads"
    );
}

/// @verify=PRJ.P2.3 — a parent assignment that would form a cycle is refused and the existing
/// order is unchanged.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn child_cycle_is_refused() {
    let (pg, seeded) = fixture().await;
    let parent_id = create_project(
        &pg,
        &seeded,
        json!({ "title": "Parent A", "project_type_code": "course" }),
    )
    .await;
    let child_id = create_project(
        &pg,
        &seeded,
        json!({
            "title": "Child C",
            "project_type_code": "lesson",
            "parent_project_id": parent_id,
        }),
    )
    .await;
    let cycle = refused(
        &pg,
        seeded.tenant,
        seeded.user_id,
        "projects.set_parent",
        json!({ "project_id": parent_id, "parent_project_id": child_id }),
    )
    .await;
    assert_eq!(cycle.status, 409, "{}", cycle.detail);
    assert_eq!(cycle.code, "parent_cycle");

    let listed = ok(
        &pg,
        seeded.tenant,
        seeded.user_id,
        "projects.children",
        json!({ "id": parent_id }),
    )
    .await;
    let listed_ids: Vec<String> = listed["items"]
        .as_array()
        .expect("items")
        .iter()
        .map(|item| item["id"].as_str().expect("id").to_owned())
        .collect();
    assert_eq!(
        listed_ids,
        vec![child_id.clone()],
        "the existing order is unchanged after the refused cycle"
    );
    let child_children = ok(
        &pg,
        seeded.tenant,
        seeded.user_id,
        "projects.children",
        json!({ "id": child_id }),
    )
    .await;
    assert!(
        child_children["items"]
            .as_array()
            .expect("items")
            .is_empty(),
        "the refused move added no child under C: {child_children}"
    );
}

/// @verify=PRJ.P3.1 — a deliverable is created, read, updated and deleted round trip.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn deliverable_crud_round_trip() {
    let (pg, seeded) = fixture().await;
    let project_id = create_project(
        &pg,
        &seeded,
        json!({ "title": "Deliverable project", "project_type_code": "delivery" }),
    )
    .await;
    let created = ok(
        &pg,
        seeded.tenant,
        seeded.user_id,
        "projects.deliverable_create",
        json!({
            "project_id": project_id,
            "name": "Chapter 1",
            "kind": "audio_only",
            "description": "first chapter",
        }),
    )
    .await;
    assert_eq!(created["name"].as_str(), Some("Chapter 1"));
    assert_eq!(created["status"].as_str(), Some("planned"));
    let deliverable_id = created["id"]
        .as_str()
        .unwrap_or_else(|| panic!("deliverable id: {created}"))
        .to_owned();
    let read = ok(
        &pg,
        seeded.tenant,
        seeded.user_id,
        "projects.deliverable_get",
        json!({ "id": deliverable_id }),
    )
    .await;
    assert_eq!(read["name"].as_str(), Some("Chapter 1"));
    assert_eq!(read["description"].as_str(), Some("first chapter"));
    let version = read["version"].as_i64().expect("version");

    let updated = ok_with(
        &pg,
        seeded.tenant,
        seeded.user_id,
        "projects.deliverable_update",
        json!({
            "id": deliverable_id,
            "name": "Chapter One",
            "description": "renamed chapter",
        }),
        version,
    )
    .await;
    assert_eq!(updated["name"].as_str(), Some("Chapter One"));
    assert_eq!(updated["description"].as_str(), Some("renamed chapter"));
    let updated_version = updated["version"].as_i64().expect("updated version");
    assert_eq!(updated_version, version + 1);
    let read_again = ok(
        &pg,
        seeded.tenant,
        seeded.user_id,
        "projects.deliverable_get",
        json!({ "id": deliverable_id }),
    )
    .await;
    assert_eq!(read_again["name"].as_str(), Some("Chapter One"));

    let delete_input = json!({ "id": deliverable_id });
    let approval = approval_for(
        &pg,
        seeded.tenant,
        "projects.deliverable_delete",
        &delete_input,
    )
    .await;
    let deleted = invoke_raw(
        &pg,
        seeded.tenant,
        seeded.user_id,
        "projects.deliverable_delete",
        delete_input,
        Some(updated_version),
        Some(approval),
    )
    .await
    .unwrap_or_else(|error| panic!("delete refused: {} — {}", error.code, error.detail));
    assert_eq!(deleted.status, 204);
    let gone = refused(
        &pg,
        seeded.tenant,
        seeded.user_id,
        "projects.deliverable_get",
        json!({ "id": deliverable_id }),
    )
    .await;
    assert_eq!(gone.status, 404, "{}", gone.detail);
}

/// @verify=PRJ.P3.2 — names are unique per project and a twenty-first deliverable is refused
/// by the cap, with 20 remaining.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn deliverable_names_unique_and_capped() {
    let (pg, seeded) = fixture().await;
    let project_id = create_project(
        &pg,
        &seeded,
        json!({ "title": "Capped project", "project_type_code": "delivery" }),
    )
    .await;
    for index in 1..=20 {
        let name = format!("Deliverable {index}");
        let created = ok(
            &pg,
            seeded.tenant,
            seeded.user_id,
            "projects.deliverable_create",
            json!({ "project_id": project_id, "name": name, "kind": "document" }),
        )
        .await;
        assert_eq!(created["name"].as_str(), Some(name.as_str()));
    }
    let duplicate = refused(
        &pg,
        seeded.tenant,
        seeded.user_id,
        "projects.deliverable_create",
        json!({ "project_id": project_id, "name": "Deliverable 1", "kind": "document" }),
    )
    .await;
    assert_eq!(duplicate.status, 409, "{}", duplicate.detail);
    assert_eq!(duplicate.code, "name_conflict");
    let over = refused(
        &pg,
        seeded.tenant,
        seeded.user_id,
        "projects.deliverable_create",
        json!({ "project_id": project_id, "name": "Deliverable 21", "kind": "document" }),
    )
    .await;
    assert_eq!(over.status, 409, "{}", over.detail);
    assert_eq!(over.code, "deliverable_cap_reached");
    let remaining: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM project_deliverable WHERE tenant_id = $1 AND project_id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(project_id.as_str()).expect("project uuid"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("count deliverables");
    assert_eq!(remaining, 20, "20 deliverables remain");
}

/// @verify=PRJ.P3.3 — an audio-only deliverable is created and started, preserving its kind.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn audio_only_deliverable_starts() {
    let (pg, seeded) = fixture().await;
    let project_id = create_project(
        &pg,
        &seeded,
        json!({ "title": "Audiobook project", "project_type_code": "audiobook" }),
    )
    .await;
    let created = ok(
        &pg,
        seeded.tenant,
        seeded.user_id,
        "projects.deliverable_create",
        json!({
            "project_id": project_id,
            "name": "Audiobook master",
            "kind": "audio_only",
        }),
    )
    .await;
    assert_eq!(created["kind"].as_str(), Some("audio_only"));
    assert_eq!(created["status"].as_str(), Some("planned"));
    let deliverable_id = created["id"]
        .as_str()
        .unwrap_or_else(|| panic!("deliverable id: {created}"))
        .to_owned();
    let started = ok(
        &pg,
        seeded.tenant,
        seeded.user_id,
        "projects.deliverable_start",
        json!({ "id": deliverable_id }),
    )
    .await;
    assert_eq!(started["status"].as_str(), Some("started"), "{started}");
    let read = ok(
        &pg,
        seeded.tenant,
        seeded.user_id,
        "projects.deliverable_get",
        json!({ "id": deliverable_id }),
    )
    .await;
    assert_eq!(read["status"].as_str(), Some("started"));
    assert_eq!(read["kind"].as_str(), Some("audio_only"));
}
