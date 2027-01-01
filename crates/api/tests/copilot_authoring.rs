//! Issue #3353 P3 — the authoring assistant seat's action surface is read, ask and propose
//! only: a seat turn on an `authoring_intake` conversation that asks for `authoring.review` or
//! `authoring.publish` is refused as outside the seat's action surface, and the asset's status
//! is unchanged.
//!
//! `cargo test -p conveyor-api --test copilot_authoring`.

use crate::copilot;

use conveyor_domain::TenantId;
use conveyor_domain::executor::{ExecutorKind, Registry};
use conveyor_domain::organisation::BindingStatus;
use conveyor_store::actions::{NewDepartment, department_create};
use conveyor_store::copilot::{NewConversation, insert_conversation_tx};
use conveyor_store::organisation::{
    NewBinding, NewIndustry, NewJob, PlacementIn, industry_create_tx, job_binding_create_tx,
    job_create_tx, job_release_publish_tx,
};
use conveyor_store::positions::{NewPosition, position_create_tx};
use serde_json::json;
use uuid::Uuid;

const TOKEN: &str = "dev:alice";

struct Fixture {
    pg: copilot::support::Pg,
    tenant: TenantId,
    tenant_id: Uuid,
    user_id: Uuid,
    seat: Uuid,
    intake: Uuid,
    asset: Uuid,
}

async fn create_position(
    conn: &mut sqlx::PgConnection,
    tenant: TenantId,
    title: &str,
    job_id: Uuid,
    binding_id: Uuid,
    holder_user_id: Uuid,
) -> Uuid {
    position_create_tx(
        conn,
        tenant,
        &NewPosition {
            chain: "change".to_owned(),
            scope_kind: "tenant".to_owned(),
            department_id: None,
            portfolio_id: None,
            value_stream_id: None,
            programme_id: None,
            tranche_id: None,
            project_id: None,
            team_id: None,
            work_package_id: None,
            capability_id: None,
            job_id: Some(job_id),
            parent_position_id: None,
            holder_user_id: Some(holder_user_id),
            binding_id: Some(binding_id),
            title: title.to_owned(),
            meta: json!({}),
        },
    )
    .await
    .expect("create position")
    .id
}

async fn fixture() -> Fixture {
    let pg = copilot::support::Pg::fresh().await;
    let seeded = copilot::support::seed(&pg, "dev-a", "alice", "Alice").await;
    let tenant = seeded.tenant;

    let capability: Uuid = sqlx::query_scalar(
        "INSERT INTO capability (tenant_id, code, label, status) VALUES ($1, 'authoring', 'Authoring', 'active')
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("capability");
    let allowed_actions: Vec<String> = [
        "authoring.intakes",
        "authoring.assets",
        "authoring.questions",
        "authoring.ask",
        "authoring.classify",
        "surfaces.show",
    ]
    .into_iter()
    .map(str::to_owned)
    .collect();
    let agent: Uuid = sqlx::query_scalar(
        "INSERT INTO capability_agent
             (tenant_id, capability_id, key, role, status, model_ref, prompt_ref, params,
              allowed_actions, max_iterations, timeout_secs)
         VALUES ($1, $2, 'authoring_manager', 'tool_agent', 'active', 'agent-model',
                 'copilot_system@1', $3, $4, 12, 300)
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(capability)
    .bind(json!({"role": "Authoring manager role text"}))
    .bind(allowed_actions)
    .fetch_one(&pg.super_pool)
    .await
    .expect("capability agent");

    let mut principal_tx = conveyor_store::begin_scoped(&pg.runtime, tenant)
        .await
        .expect("scope the agent principal");
    conveyor_store::identity::ensure_agent_principal_tx(
        &mut principal_tx,
        tenant,
        "authoring_manager",
    )
    .await
    .expect("mint the agent principal");
    principal_tx
        .commit()
        .await
        .expect("commit the agent principal");

    let mut tx = conveyor_store::begin_scoped(&pg.runtime, tenant)
        .await
        .expect("scoped tx");
    let industry = industry_create_tx(
        &mut tx,
        tenant,
        &NewIndustry {
            key: "software".to_owned(),
            name: "Software".to_owned(),
            meta: json!({}),
        },
    )
    .await
    .expect("industry");
    let department = department_create(
        &mut tx,
        tenant,
        &NewDepartment {
            name: "delivery",
            parent_id: None,
            industry_id: Some(industry.id),
            ordinal: Some(1),
            is_primary: true,
        },
    )
    .await
    .expect("department");
    let job = job_create_tx(
        &mut tx,
        tenant,
        &NewJob {
            job_key: "authoring_seat".to_owned(),
            industry_id: industry.id,
            family: "engineering".to_owned(),
            title: "Authoring seat".to_owned(),
            status: "active".to_owned(),
            definition: json!({
                "job_key": "authoring_seat",
                "title": "Authoring seat",
                "charter": "Run an authoring intake conversation: read, ask and propose only.",
                "authority": "read the intake and catalogue, ask doubts, classify, propose drafts",
                "model_ref": "release-model",
                "prompt_recipe": "agent@1",
                "grants": [
                    {"op": "surfaces.show", "max_side_effect": "read"},
                    {"op": "authoring.intakes", "max_side_effect": "read"},
                    {"op": "authoring.assets", "max_side_effect": "read"},
                    {"op": "authoring.questions", "max_side_effect": "read"},
                    {"op": "authoring.ask", "max_side_effect": "write"},
                    {"op": "authoring.classify", "max_side_effect": "read"}
                ],
                "limits": {"max_iterations": 8, "timeout_secs": 120}
            }),
            meta: json!({}),
            departments: vec![PlacementIn {
                department_id: department.id,
                ordinal: 1,
                is_primary: true,
            }],
        },
    )
    .await
    .expect("job");
    let release = job_release_publish_tx(&mut tx, tenant, job.id)
        .await
        .expect("release");
    let registry = Registry::builtin();
    let binding = job_binding_create_tx(
        &mut tx,
        tenant,
        &NewBinding {
            job_id: job.id,
            release_id: release.id,
            executor_kind: ExecutorKind::internal_agent(),
            process_id: None,
            capability_agent_id: Some(agent),
            capability_id: None,
            meta: json!({}),
            status: BindingStatus::Active,
        },
        &registry,
    )
    .await
    .expect("binding");
    let seat = create_position(
        &mut tx,
        tenant,
        "Authoring manager",
        job.id,
        binding.id,
        seeded.user_id,
    )
    .await;
    tx.commit().await.expect("commit fixture");

    let intake: Uuid = sqlx::query_scalar(
        "INSERT INTO authoring_intake (tenant_id, brief, created_by)
         VALUES ($1, 'We need a health assessment business', $2)
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(seeded.user_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("authoring intake");
    let asset: Uuid = sqlx::query_scalar(
        "INSERT INTO authoring_asset (tenant_id, intake_id, kind, key, payload, created_by)
         VALUES ($1, $2, 'industry', 'delivery', $3, $4)
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(intake)
    .bind(json!({"name": "Delivery"}))
    .bind(seeded.user_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("draft authoring asset");

    Fixture {
        pg,
        tenant,
        tenant_id: seeded.tenant_id,
        user_id: seeded.user_id,
        seat,
        intake,
        asset,
    }
}

async fn authoring_conversation(fixture: &Fixture) -> Uuid {
    let mut tx = conveyor_store::begin_scoped(&fixture.pg.runtime, fixture.tenant)
        .await
        .expect("scope the conversation insert");
    let row = insert_conversation_tx(
        &mut tx,
        fixture.tenant,
        &NewConversation {
            user_id: Some(fixture.user_id),
            project_id: None,
            subject_kind: Some("authoring_intake".to_owned()),
            subject_id: Some(fixture.intake),
            position_id: Some(fixture.seat),
            title: "Authoring intake".to_owned(),
        },
    )
    .await
    .expect("insert the authoring_intake conversation");
    tx.commit().await.expect("commit conversation");
    row.id
}

async fn asset_status(pg: &copilot::support::Pg, tenant_id: Uuid, asset: Uuid) -> String {
    sqlx::query_scalar("SELECT status FROM authoring_asset WHERE tenant_id = $1 AND id = $2")
        .bind(tenant_id)
        .bind(asset)
        .fetch_one(&pg.super_pool)
        .await
        .expect("read the asset status")
}

// @verify=AIA.3.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn authoring_seat_cannot_review_or_publish() {
    let fixture = fixture().await;
    let model = copilot::Model::start().await;
    let running = copilot::boot(&fixture.pg, &model).await;

    // Attempt 1: the model asks for `authoring.review`, outside the seat's surface.
    let review_conversation = authoring_conversation(&fixture).await;
    model.tool_call(
        "authoring_review",
        json!({"asset_id": fixture.asset, "approval_id": Uuid::now_v7()}),
    );
    let (status, body) = copilot::turn(
        &running,
        TOKEN,
        review_conversation,
        "review and publish this asset",
    )
    .await;
    assert_eq!(status, 201, "the refused turn is recorded: {body}");
    assert_eq!(body["turn"]["meta"]["status"], "refused", "{body}");
    assert_eq!(
        body["turn"]["meta"]["error"]["type"], "/problems/copilot-refused",
        "{body}"
    );
    let detail = body["turn"]["meta"]["error"]["detail"]
        .as_str()
        .expect("the refusal detail");
    assert!(
        detail.contains("authoring_review"),
        "the refusal names the tool: {detail}"
    );
    assert_eq!(
        copilot::invocations(&fixture.pg, fixture.tenant_id, "authoring.review").await,
        0,
        "authoring.review is never invoked by the seat"
    );
    assert_eq!(
        asset_status(&fixture.pg, fixture.tenant_id, fixture.asset).await,
        "draft",
        "the asset status is unchanged"
    );

    // Attempt 2: the model asks for `authoring.publish` — also outside the surface.
    let publish_conversation = authoring_conversation(&fixture).await;
    model.tool_call("authoring_publish", json!({"asset_id": fixture.asset}));
    let (status, body) =
        copilot::turn(&running, TOKEN, publish_conversation, "publish this asset").await;
    assert_eq!(status, 201, "the refused turn is recorded: {body}");
    assert_eq!(body["turn"]["meta"]["status"], "refused", "{body}");
    let detail = body["turn"]["meta"]["error"]["detail"]
        .as_str()
        .expect("the refusal detail");
    assert!(
        detail.contains("authoring_publish"),
        "the refusal names the tool: {detail}"
    );
    assert_eq!(
        copilot::invocations(&fixture.pg, fixture.tenant_id, "authoring.publish").await,
        0,
        "authoring.publish is never invoked by the seat"
    );
    assert_eq!(
        asset_status(&fixture.pg, fixture.tenant_id, fixture.asset).await,
        "draft",
        "the asset status is unchanged"
    );

    // The seat's allowed surface still includes the read/ask/propose actions.
    let seat_row: (Vec<String>,) = sqlx::query_as(
        "SELECT allowed_actions FROM capability_agent
          WHERE tenant_id = $1 AND key = 'authoring_manager'",
    )
    .bind(fixture.tenant_id)
    .fetch_one(&fixture.pg.super_pool)
    .await
    .expect("read the authoring manager surface");
    let surface: Vec<String> = seat_row.0;
    assert!(surface.iter().any(|action| action == "authoring.ask"));
    assert!(surface.iter().any(|action| action == "authoring.classify"));
    assert!(surface.iter().any(|action| action == "surfaces.show"));
    assert!(surface.iter().all(|action| action != "authoring.review"));
    assert!(surface.iter().all(|action| action != "authoring.publish"));
    let published: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM authoring_asset WHERE tenant_id = $1 AND status = 'published'",
    )
    .bind(fixture.tenant_id)
    .fetch_one(&fixture.pg.super_pool)
    .await
    .expect("count published assets");
    assert_eq!(published, 0);
}
