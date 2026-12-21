//! T17 (#87, ported from #526) — tenant asset authoring (SPEC_V2 §5.7, §10.4; finding v1-w3b-3).
//!
//! The store half of the family: an intake brief, dependency-ordered asset drafts, a review
//! that only a HUMAN `authoring.review` decision can settle, and a publication that is the
//! database's one-row-per-(kind, key) promise.
//!
//! `cargo test -p conveyor-store --test authoring`.

#[path = "support/mod.rs"]
mod support;

use conveyor_domain::TenantId;
use conveyor_store::authoring::{
    self, AssetRecord, AuthoringError, AuthoringStoreError, FORBIDDEN_PAYLOAD_KEYS, REVIEW_GATE,
};
use conveyor_store::begin_scoped;
use serde_json::{Map, Value, json};
use uuid::Uuid;

struct Fixture {
    tenant: TenantId,
    actor: Uuid,
    reviewer: Uuid,
    intake: Uuid,
}

async fn user(db: &support::TestDb, name: &str) -> Uuid {
    sqlx::query_scalar("INSERT INTO app_user (display_name) VALUES ($1) RETURNING id")
        .bind(format!("{name}-{}", Uuid::now_v7().simple()))
        .fetch_one(&db.super_pool)
        .await
        .expect("insert an app_user")
}

async fn fixture(db: &support::TestDb) -> Fixture {
    let tenant_id: Uuid =
        sqlx::query_scalar("INSERT INTO tenant (slug, name) VALUES ($1, 'Authoring') RETURNING id")
            .bind(format!("authoring-{}", Uuid::now_v7().simple()))
            .fetch_one(&db.super_pool)
            .await
            .expect("insert the tenant");
    let tenant = TenantId::from_uuid(tenant_id).expect("tenant id");
    let actor = user(db, "author").await;
    let reviewer = user(db, "reviewer").await;

    let mut tx = begin_scoped(&db.owner, tenant).await.expect("scope");
    let intake = authoring::intake_create_tx(
        &mut tx,
        tenant,
        actor,
        "  A short brief for the authoring pipeline  ",
        &json!([{ "kind": "document", "title": "the SOP" }]),
    )
    .await
    .expect("create the intake");
    tx.commit().await.expect("commit");
    assert_eq!(
        intake.brief, "A short brief for the authoring pipeline",
        "the brief is stored trimmed"
    );
    Fixture {
        tenant,
        actor,
        reviewer,
        intake: intake.id,
    }
}

async fn draft(
    db: &support::TestDb,
    f: &Fixture,
    kind: &str,
    key: &str,
    payload: &Value,
    depends_on: &[Uuid],
) -> Result<AssetRecord, AuthoringStoreError> {
    let mut tx = begin_scoped(&db.owner, f.tenant).await.expect("scope");
    let outcome = authoring::asset_draft_tx(
        &mut tx, f.tenant, f.actor, f.intake, kind, key, payload, depends_on,
    )
    .await;
    match &outcome {
        Ok(_) => tx.commit().await.expect("commit"),
        Err(_) => tx.rollback().await.expect("rollback"),
    }
    outcome
}

/// Insert the approval a review cites. `decision` is `(decision, decided_by_kind)`, or `None`
/// for a gate nobody (or only a machine) has decided.
async fn approval(
    db: &support::TestDb,
    f: &Fixture,
    target: Uuid,
    status: &str,
    decision: Option<(&str, &str)>,
) -> Uuid {
    let approval: Uuid = sqlx::query_scalar(
        "INSERT INTO approval (tenant_id, gate, kind, status, meta)
         VALUES ($1, $2, 'gate', $3, jsonb_build_object('target', $4))
         RETURNING id",
    )
    .bind(f.tenant.as_uuid())
    .bind(REVIEW_GATE)
    .bind(status)
    .bind(target.to_string())
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the approval");
    if let Some((decision, kind)) = decision {
        let approver = match kind {
            "human" => f.reviewer,
            _ => f.actor,
        };
        sqlx::query(
            "INSERT INTO approval_decision
                 (tenant_id, approval_id, approver_id, decision, decided_by_kind)
             VALUES ($1, $2, $3, $4, $5)",
        )
        .bind(f.tenant.as_uuid())
        .bind(approval)
        .bind(approver)
        .bind(decision)
        .bind(kind)
        .execute(&db.super_pool)
        .await
        .expect("insert the approval decision");
    }
    approval
}

async fn review(
    db: &support::TestDb,
    f: &Fixture,
    asset_id: Uuid,
    approval_id: Uuid,
) -> Result<AssetRecord, AuthoringStoreError> {
    let mut tx = begin_scoped(&db.owner, f.tenant).await.expect("scope");
    let outcome = authoring::asset_review_tx(&mut tx, f.tenant, asset_id, approval_id).await;
    match &outcome {
        Ok(_) => tx.commit().await.expect("commit"),
        Err(_) => tx.rollback().await.expect("rollback"),
    }
    outcome
}

async fn publish(
    db: &support::TestDb,
    f: &Fixture,
    asset_id: Uuid,
) -> Result<AssetRecord, AuthoringStoreError> {
    let mut tx = begin_scoped(&db.owner, f.tenant).await.expect("scope");
    let outcome = authoring::asset_publish_tx(&mut tx, f.tenant, asset_id).await;
    match &outcome {
        Ok(_) => tx.commit().await.expect("commit"),
        Err(_) => tx.rollback().await.expect("rollback"),
    }
    outcome
}

#[tokio::test]
async fn an_empty_brief_and_an_empty_key_are_refused() {
    let db = support::TestDb::fresh().await;
    let f = fixture(&db).await;

    let mut tx = begin_scoped(&db.owner, f.tenant).await.expect("scope");
    let refused =
        authoring::intake_create_tx(&mut tx, f.tenant, f.actor, "   \n\t ", &json!([])).await;
    tx.rollback().await.expect("rollback");
    assert!(
        matches!(
            refused,
            Err(AuthoringStoreError::Illegal(AuthoringError::MissingBrief))
        ),
        "an empty brief is refused: {refused:?}"
    );

    let refused = draft(&db, &f, "job", "  ", &json!({ "title": "Engineer" }), &[]).await;
    assert!(
        matches!(
            refused,
            Err(AuthoringStoreError::Illegal(AuthoringError::MissingKey))
        ),
        "an empty key is refused: {refused:?}"
    );
}

#[tokio::test]
async fn a_payload_may_never_change_authority() {
    let db = support::TestDb::fresh().await;
    let f = fixture(&db).await;

    for forbidden in FORBIDDEN_PAYLOAD_KEYS {
        let mut payload = Map::new();
        payload.insert("title".to_owned(), json!("An asset"));
        payload.insert(forbidden.to_owned(), json!({ "any": "value" }));
        let refused = draft(
            &db,
            &f,
            "policy",
            "no-authority",
            &Value::Object(payload),
            &[],
        )
        .await;
        assert!(
            matches!(
                refused,
                Err(AuthoringStoreError::Illegal(
                    AuthoringError::PayloadForbidden { key }
                )) if key == forbidden
            ),
            "the payload key {forbidden:?} is refused: {refused:?}"
        );
    }

    // A non-object payload is not a document at all.
    let refused = draft(&db, &f, "policy", "not-an-object", &json!(["grants"]), &[]).await;
    assert!(
        matches!(
            refused,
            Err(AuthoringStoreError::Illegal(
                AuthoringError::PayloadNotObject
            ))
        ),
        "{refused:?}"
    );
}

#[tokio::test]
async fn a_dependency_must_be_published_before_it_is_cited() {
    let db = support::TestDb::fresh().await;
    let f = fixture(&db).await;

    let industry = draft(
        &db,
        &f,
        "industry",
        "manufacturing",
        &json!({ "title": "Manufacturing" }),
        &[],
    )
    .await
    .expect("draft the industry");

    let refused = draft(
        &db,
        &f,
        "department",
        "operations",
        &json!({ "title": "Operations" }),
        &[industry.id],
    )
    .await;
    assert!(
        matches!(
            refused,
            Err(AuthoringStoreError::Illegal(
                AuthoringError::DependencyUnpublished { asset }
            )) if asset == industry.id
        ),
        "a draft citing an unpublished asset is refused: {refused:?}"
    );

    let absent = Uuid::now_v7();
    let refused = draft(
        &db,
        &f,
        "department",
        "operations",
        &json!({ "title": "Operations" }),
        &[absent],
    )
    .await;
    assert!(
        matches!(
            refused,
            Err(AuthoringStoreError::Illegal(
                AuthoringError::DependencyUnpublished { asset }
            )) if asset == absent
        ),
        "a dependency that does not exist is refused: {refused:?}"
    );

    // Walk the dependency's full review → publish path.
    let gate = approval(&db, &f, industry.id, "approved", Some(("approve", "human"))).await;
    let reviewed = review(&db, &f, industry.id, gate)
        .await
        .expect("the human approval reviews the industry");
    assert_eq!(reviewed.status, "reviewed");
    let published = publish(&db, &f, industry.id)
        .await
        .expect("the reviewed industry publishes");
    assert_eq!(published.status, "published");
    assert!(published.published_at.is_some(), "publication is dated");

    let drafted = draft(
        &db,
        &f,
        "department",
        "operations",
        &json!({ "title": "Operations" }),
        &[industry.id],
    )
    .await
    .expect("the same draft passes once the dependency is published");
    assert_eq!(drafted.status, "draft");
    assert_eq!(drafted.depends_on, vec![industry.id]);
}

#[tokio::test]
async fn review_needs_a_human_decision_and_records_approve_or_reject() {
    let db = support::TestDb::fresh().await;
    let f = fixture(&db).await;

    let asset = draft(
        &db,
        &f,
        "job",
        "engineer",
        &json!({ "title": "Engineer" }),
        &[],
    )
    .await
    .expect("draft the asset");

    let pending = approval(&db, &f, asset.id, "pending", None).await;
    let refused = review(&db, &f, asset.id, pending).await;
    assert!(
        matches!(
            refused,
            Err(AuthoringStoreError::Illegal(
                AuthoringError::ReviewApprovalMissing { approval_id }
            )) if approval_id == pending
        ),
        "a pending approval does not review: {refused:?}"
    );

    let machine = approval(&db, &f, asset.id, "approved", Some(("approve", "agent"))).await;
    let refused = review(&db, &f, asset.id, machine).await;
    assert!(
        matches!(
            refused,
            Err(AuthoringStoreError::Illegal(
                AuthoringError::ReviewApprovalMissing { approval_id }
            )) if approval_id == machine
        ),
        "a machine-only decision does not review: {refused:?}"
    );

    let human = approval(&db, &f, asset.id, "approved", Some(("approve", "human"))).await;
    let reviewed = review(&db, &f, asset.id, human)
        .await
        .expect("a human approve reviews the draft");
    assert_eq!(reviewed.status, "reviewed");
    assert_eq!(
        reviewed.review_approval_id,
        Some(human),
        "the review names its approval"
    );
    assert_eq!(reviewed.version, asset.version + 1, "the review bumps it");

    let rejected_asset = draft(
        &db,
        &f,
        "job",
        "analyst",
        &json!({ "title": "Analyst" }),
        &[],
    )
    .await
    .expect("draft a second asset");
    let reject = approval(
        &db,
        &f,
        rejected_asset.id,
        "rejected",
        Some(("reject", "human")),
    )
    .await;
    let rejected = review(&db, &f, rejected_asset.id, reject)
        .await
        .expect("a human reject is recorded");
    assert_eq!(rejected.status, "rejected");
    assert_eq!(
        rejected.review_approval_id,
        Some(reject),
        "the rejection names its approval"
    );

    // An approval for another asset does not review this one.
    let other = draft(
        &db,
        &f,
        "job",
        "manager",
        &json!({ "title": "Manager" }),
        &[],
    )
    .await
    .expect("draft a third asset");
    let wrong_target = approval(
        &db,
        &f,
        rejected_asset.id,
        "approved",
        Some(("approve", "human")),
    )
    .await;
    let refused = review(&db, &f, other.id, wrong_target).await;
    assert!(
        matches!(
            refused,
            Err(AuthoringStoreError::Illegal(
                AuthoringError::ReviewApprovalMissing { approval_id }
            )) if approval_id == wrong_target
        ),
        "an approval naming a different asset is refused: {refused:?}"
    );
}

#[tokio::test]
async fn publish_needs_review_and_admits_one_row_per_kind_and_key() {
    let db = support::TestDb::fresh().await;
    let f = fixture(&db).await;

    let asset = draft(
        &db,
        &f,
        "procedure",
        "sop-onboard",
        &json!({
            "title": "Onboarding",
            "acceptance_criteria": ["the output is present"],
            "inspection": {"kind": "checker", "rule": "non_empty"},
            "outputs": ["result.summary"],
        }),
        &[],
    )
    .await
    .expect("draft the procedure");

    let refused = publish(&db, &f, asset.id).await;
    assert!(
        matches!(
            refused,
            Err(AuthoringStoreError::Illegal(
                AuthoringError::NotReviewed { ref status }
            )) if status == "draft"
        ),
        "a draft cannot publish: {refused:?}"
    );

    let gate = approval(&db, &f, asset.id, "approved", Some(("approve", "human"))).await;
    review(&db, &f, asset.id, gate)
        .await
        .expect("the human approval reviews it");
    let published = publish(&db, &f, asset.id)
        .await
        .expect("the reviewed procedure publishes");
    assert_eq!(published.status, "published");
    assert!(published.published_at.is_some());
    assert_eq!(
        published.version,
        asset.version + 2,
        "the review and the publish each bump the version"
    );

    let refused = publish(&db, &f, asset.id).await;
    assert!(
        matches!(
            refused,
            Err(AuthoringStoreError::Illegal(
                AuthoringError::AlreadyPublished
            ))
        ),
        "a published asset does not publish twice: {refused:?}"
    );

    // A second draft of the same (kind, key) is allowed, and review succeeds; PUBLISH is the
    // one place the partial unique index refuses it.
    let second = draft(
        &db,
        &f,
        "procedure",
        "sop-onboard",
        &json!({
            "title": "Onboarding, second draft",
            "acceptance_criteria": ["the output is present"],
            "inspection": {"kind": "checker", "rule": "non_empty"},
            "outputs": ["result.summary"],
        }),
        &[],
    )
    .await
    .expect("a second draft of the same key may coexist");
    let gate = approval(&db, &f, second.id, "approved", Some(("approve", "human"))).await;
    review(&db, &f, second.id, gate)
        .await
        .expect("the second draft reviews");
    let refused = publish(&db, &f, second.id).await;
    assert!(
        matches!(
            refused,
            Err(AuthoringStoreError::Illegal(
                AuthoringError::AlreadyPublished
            ))
        ),
        "uq_authoring_asset_published refuses a second published (kind, key): {refused:?}"
    );

    // The list read is the same tenant's rows, newest first, filtered by exact status/kind.
    let mut tx = begin_scoped(&db.owner, f.tenant).await.expect("scope");
    let listed = authoring::asset_list_tx(&mut tx, f.tenant, Some("procedure"), Some("published"))
        .await
        .expect("list the published procedures");
    tx.commit().await.expect("commit");
    assert_eq!(listed.len(), 1, "only one procedure is published");
    assert_eq!(listed[0].id, asset.id);
}

async fn reviewed_asset(db: &support::TestDb, f: &Fixture, asset: AssetRecord) -> AssetRecord {
    let gate = approval(db, f, asset.id, "approved", Some(("approve", "human"))).await;
    review(db, f, asset.id, gate)
        .await
        .expect("the human approval reviews the asset")
}

#[tokio::test]
async fn publish_materialises_each_owned_kind_and_refuses_knowledge_pack() {
    let db = support::TestDb::fresh().await;
    let f = fixture(&db).await;

    // industry → industry
    let industry = reviewed_asset(
        &db,
        &f,
        draft(
            &db,
            &f,
            "industry",
            "manufacturing",
            &json!({"name": "Manufacturing"}),
            &[],
        )
        .await
        .expect("draft the industry"),
    )
    .await;
    let industry = publish(&db, &f, industry.id)
        .await
        .expect("the industry publishes");
    assert_eq!(industry.published_target_table.as_deref(), Some("industry"));
    let industry_id = industry
        .published_target_id
        .expect("the owning industry id");
    let (key, name): (String, String) =
        sqlx::query_as("SELECT key, name FROM industry WHERE tenant_id = $1 AND id = $2")
            .bind(f.tenant.as_uuid())
            .bind(industry_id)
            .fetch_one(&db.super_pool)
            .await
            .expect("the materialised industry");
    assert_eq!(
        (key.as_str(), name.as_str()),
        ("manufacturing", "Manufacturing")
    );

    // department → department
    let department = reviewed_asset(
        &db,
        &f,
        draft(
            &db,
            &f,
            "department",
            "delivery",
            &json!({"name": "Delivery", "industry_id": industry_id}),
            &[],
        )
        .await
        .expect("draft the department"),
    )
    .await;
    let department = publish(&db, &f, department.id)
        .await
        .expect("the department publishes");
    assert_eq!(
        department.published_target_table.as_deref(),
        Some("department")
    );
    let department_id = department
        .published_target_id
        .expect("the owning department id");
    let (department_name, department_industry): (String, Option<Uuid>) =
        sqlx::query_as("SELECT name, industry_id FROM department WHERE tenant_id = $1 AND id = $2")
            .bind(f.tenant.as_uuid())
            .bind(department_id)
            .fetch_one(&db.super_pool)
            .await
            .expect("the materialised department");
    assert_eq!(department_name, "Delivery");
    assert_eq!(department_industry, Some(industry_id));

    // capability → capability (active)
    let capability = reviewed_asset(
        &db,
        &f,
        draft(
            &db,
            &f,
            "capability",
            "delivery_capability",
            &json!({"code": "delivery_capability", "label": "Delivery capability"}),
            &[],
        )
        .await
        .expect("draft the capability"),
    )
    .await;
    let capability = publish(&db, &f, capability.id)
        .await
        .expect("the capability publishes");
    assert_eq!(
        capability.published_target_table.as_deref(),
        Some("capability")
    );
    let capability_status: String =
        sqlx::query_scalar("SELECT status FROM capability WHERE tenant_id = $1 AND id = $2")
            .bind(f.tenant.as_uuid())
            .bind(capability.published_target_id.expect("capability id"))
            .fetch_one(&db.super_pool)
            .await
            .expect("the materialised capability");
    assert_eq!(capability_status, "active");

    // procedure → procedure (published through the judge validation)
    let procedure = reviewed_asset(
        &db,
        &f,
        draft(
            &db,
            &f,
            "procedure",
            "onboarding",
            &json!({
                "title": "Onboarding",
                "acceptance_criteria": ["the output is present"],
                "inspection": {"kind": "checker", "rule": "non_empty"},
                "outputs": ["result.summary"],
            }),
            &[],
        )
        .await
        .expect("draft the procedure"),
    )
    .await;
    let procedure = publish(&db, &f, procedure.id)
        .await
        .expect("the procedure publishes");
    assert_eq!(
        procedure.published_target_table.as_deref(),
        Some("procedure")
    );
    let (procedure_status, procedure_approval): (String, Option<Uuid>) = sqlx::query_as(
        "SELECT status, approval_id FROM procedure WHERE tenant_id = $1 AND id = $2",
    )
    .bind(f.tenant.as_uuid())
    .bind(procedure.published_target_id.expect("procedure id"))
    .fetch_one(&db.super_pool)
    .await
    .expect("the materialised procedure");
    assert_eq!(procedure_status, "published");
    assert!(procedure_approval.is_some(), "the review gate is recorded");

    // project_template → asset_template
    let template = reviewed_asset(
        &db,
        &f,
        draft(
            &db,
            &f,
            "project_template",
            "delivery_template",
            &json!({"title": "Delivery template", "project_type_code": "delivery"}),
            &[],
        )
        .await
        .expect("draft the project template"),
    )
    .await;
    let template = publish(&db, &f, template.id)
        .await
        .expect("the project template publishes");
    assert_eq!(
        template.published_target_table.as_deref(),
        Some("asset_template")
    );
    let template_code: String = sqlx::query_scalar(
        "SELECT project_type_code FROM asset_template WHERE tenant_id = $1 AND id = $2",
    )
    .bind(f.tenant.as_uuid())
    .bind(template.published_target_id.expect("template id"))
    .fetch_one(&db.super_pool)
    .await
    .expect("the materialised template");
    assert_eq!(template_code, "delivery");

    // policy → approval_policy
    let policy = reviewed_asset(
        &db,
        &f,
        draft(
            &db,
            &f,
            "policy",
            "scale_approval",
            &json!({"title": "Scale approval", "action": "ops.k8s_scale"}),
            &[],
        )
        .await
        .expect("draft the policy"),
    )
    .await;
    let policy = publish(&db, &f, policy.id)
        .await
        .expect("the policy publishes");
    assert_eq!(
        policy.published_target_table.as_deref(),
        Some("approval_policy")
    );
    let self_approval: String = sqlx::query_scalar(
        "SELECT self_approval FROM approval_policy WHERE tenant_id = $1 AND action = 'ops.k8s_scale'",
    )
    .bind(f.tenant.as_uuid())
    .fetch_one(&db.super_pool)
    .await
    .expect("the materialised policy");
    assert_eq!(self_approval, "forbidden");

    // tool_request → the inert tool_request row only
    let request = reviewed_asset(
        &db,
        &f,
        draft(
            &db,
            &f,
            "tool_request",
            "coding_request",
            &json!({"tool_key": "coding.run", "toolkit_key": "coding", "justification": "run a coding job"}),
            &[],
        )
        .await
        .expect("draft the tool request"),
    )
    .await;
    let request = publish(&db, &f, request.id)
        .await
        .expect("the tool request publishes");
    assert_eq!(
        request.published_target_table.as_deref(),
        Some("tool_request")
    );
    let request_row: (String, String, String) = sqlx::query_as(
        "SELECT tool_key, toolkit_key, effect_class FROM tool_request
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(f.tenant.as_uuid())
    .bind(request.published_target_id.expect("tool request id"))
    .fetch_one(&db.super_pool)
    .await
    .expect("the inert tool request");
    assert_eq!(
        (
            request_row.0.as_str(),
            request_row.1.as_str(),
            request_row.2.as_str()
        ),
        ("coding.run", "coding", "read")
    );
    for table in ["tool", "toolkit", "tool_binding", "tool_call"] {
        let count: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
            "SELECT count(*) FROM {table} WHERE tenant_id = $1"
        )))
        .bind(f.tenant.as_uuid())
        .fetch_one(&db.super_pool)
        .await
        .expect("the tool table count");
        assert_eq!(count, 0, "a tool_request asset writes no {table} row");
    }

    // knowledge_pack → refused by name, still reviewed, never published
    let knowledge = reviewed_asset(
        &db,
        &f,
        draft(
            &db,
            &f,
            "knowledge_pack",
            "receiving_pack",
            &json!({"title": "Receiving pack"}),
            &[],
        )
        .await
        .expect("draft the knowledge pack"),
    )
    .await;
    let refused = publish(&db, &f, knowledge.id).await;
    assert!(
        matches!(
            refused,
            Err(AuthoringStoreError::Illegal(AuthoringError::OwnerMissing { ref kind, action }))
                if kind.as_str() == "knowledge_pack" && action == "knowledge_packs.publish"
        ),
        "the knowledge pack publish is refused by name: {refused:?}"
    );
    let (status,): (String,) =
        sqlx::query_as("SELECT status FROM authoring_asset WHERE tenant_id = $1 AND id = $2")
            .bind(f.tenant.as_uuid())
            .bind(knowledge.id)
            .fetch_one(&db.super_pool)
            .await
            .expect("the refused asset");
    assert_eq!(status, "reviewed");
}

#[tokio::test]
async fn a_policy_asset_cannot_widen_a_tool_grant() {
    let db = support::TestDb::fresh().await;
    let f = fixture(&db).await;
    let asset = reviewed_asset(
        &db,
        &f,
        draft(
            &db,
            &f,
            "policy",
            "tools_call_policy",
            &json!({"title": "Tools call policy", "action": "tools.call"}),
            &[],
        )
        .await
        .expect("draft the policy"),
    )
    .await;
    let refused = publish(&db, &f, asset.id).await;
    assert!(
        matches!(
            refused,
            Err(AuthoringStoreError::Illegal(
                AuthoringError::ToolGrantWidening { ref action }
            )) if action.as_str() == "tools.call"
        ),
        "a tools.* policy is refused: {refused:?}"
    );
    let count: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM approval_policy WHERE tenant_id = $1 AND action = 'tools.call'",
    )
    .bind(f.tenant.as_uuid())
    .fetch_one(&db.super_pool)
    .await
    .expect("the policy count");
    assert_eq!(count, 0, "no tools.* approval_policy row is written");
}

#[tokio::test]
async fn the_pipeline_drafts_the_briefs_catalogue_in_dependency_order() {
    let db = support::TestDb::fresh().await;
    let f = fixture(&db).await;
    let mut tx = begin_scoped(&db.owner, f.tenant).await.expect("scope");
    let intake = authoring::intake_create_tx(
        &mut tx,
        f.tenant,
        f.actor,
        "We need a Security industry, a Delivery department, a Courier job, an Onboarding \
         procedure and a Safety policy for ops.k8s_scale",
        &json!([
            {"kind": "document", "title": "Onboarding SOP", "reference": "sop-1"},
            {"kind": "document", "title": "Safety policy", "reference": "pol-1"}
        ]),
    )
    .await
    .expect("record the pipeline intake");
    let drafts = authoring::draft_catalogue_tx(&mut tx, f.tenant, f.actor, intake.id)
        .await
        .expect("the pipeline drafts the catalogue");
    tx.commit().await.expect("commit");

    let kinds: Vec<&str> = drafts.iter().map(|draft| draft.kind.as_str()).collect();
    assert_eq!(
        kinds,
        vec!["industry", "department", "job", "procedure", "policy"],
        "the drafts follow the §5.7 dependency order"
    );
    assert!(drafts.iter().all(|draft| draft.status == "draft"));
    assert!(
        drafts
            .iter()
            .all(|draft| draft.intake_id == Some(intake.id))
    );
    let by_kind = |kind: &str| {
        drafts
            .iter()
            .find(|draft| draft.kind == kind)
            .unwrap_or_else(|| panic!("no {kind} draft"))
    };
    assert_eq!(by_kind("industry").payload["name"], "Security");
    assert_eq!(by_kind("department").payload["name"], "Delivery");
    assert_eq!(by_kind("job").payload["title"], "Courier");
    assert_eq!(by_kind("job").payload["industry_key"], "security");
    assert_eq!(
        by_kind("job").payload["department_keys"],
        json!(["delivery"])
    );
    assert_eq!(
        by_kind("procedure").payload["source_document"]["reference"],
        "sop-1"
    );
    assert_eq!(
        by_kind("policy").payload["source_document"]["reference"],
        "pol-1"
    );
    assert_eq!(by_kind("policy").payload["action"], "ops.k8s_scale");
    assert_eq!(
        by_kind("policy").payload["source_documents"]
            .as_array()
            .map(Vec::len),
        Some(2)
    );

    // A re-run of the same intake reuses the drafts it already landed.
    let mut tx = begin_scoped(&db.owner, f.tenant).await.expect("scope");
    let again = authoring::draft_catalogue_tx(&mut tx, f.tenant, f.actor, intake.id)
        .await
        .expect("the pipeline re-run is idempotent");
    tx.commit().await.expect("commit");
    let first_ids: Vec<Uuid> = drafts.iter().map(|draft| draft.id).collect();
    let again_ids: Vec<Uuid> = again.iter().map(|draft| draft.id).collect();
    assert_eq!(first_ids, again_ids);
}
