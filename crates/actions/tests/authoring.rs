//! T17 (#87, ported from #526) — the tenant-asset authoring family through the action surface (SPEC_V2 §5.7,
//! §10.4): intake → draft → review → publish, the dependency order, and the two §5.7 locks that
//! keep a chat message or a document from changing authority.
//!
//! The harness is `support::Pg::fresh()` plus a direct `InvokeRequest` as a real seeded actor,
//! the same shape `spine_gates.rs` uses.
//!
//! `cargo test -p conveyor-actions --test authoring`.

use crate::support;

use conveyor_actions::authoring::AUTHORING_CATALOGUE_PROCESS_KEY;
use conveyor_actions::{ActionError, Authority, InvokeOutcome, InvokeRequest, invoke, registry};
use conveyor_auth::Role;
use conveyor_store::authoring::REVIEW_GATE;
use serde_json::{Value, json};
use uuid::Uuid;

fn request(actor: Uuid, action: &str, input: Value) -> InvokeRequest {
    InvokeRequest {
        credential_alias: None,
        action: action.to_owned(),
        input,
        precondition: None,
        idempotency_key: None,
        approval_id: None,
        actor_id: actor,
        actor_kind: "user".to_owned(),
        role: Role::Admin,
        policy: Default::default(),
        authority: Authority::Role,
        request_id: Some("rid-authoring".to_owned()),
        trace_id: Some("trace-authoring".to_owned()),
        depth: 0,
        app_key: "conveyor-test".to_owned(),
        usage: None::<conveyor_actions::UsageContext>,
    }
}

async fn fixture() -> (support::Pg, support::Seeded) {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    (pg, seeded)
}

async fn call(
    pg: &support::Pg,
    seeded: &support::Seeded,
    action: &str,
    input: Value,
) -> Result<InvokeOutcome, ActionError> {
    invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        request(seeded.user_id, action, input),
    )
    .await
}

fn id_of(value: &Value, field: &str) -> Uuid {
    value[field]
        .as_str()
        .and_then(|raw| Uuid::parse_str(raw).ok())
        .unwrap_or_else(|| panic!("{field} is not a uuid in {value}"))
}

/// One intake through the action, returning its id.
async fn intake(pg: &support::Pg, seeded: &support::Seeded) -> Uuid {
    let outcome = call(
        pg,
        seeded,
        "authoring.intake",
        json!({
            "brief": "  We need a delivery department  ",
            "sources": [{"kind": "document", "title": "the SOP"}],
        }),
    )
    .await
    .expect("the intake");
    assert_eq!(outcome.status, 201, "{}", outcome.body);
    let output = &outcome.body["output"];
    assert_eq!(output["status"], "open", "{}", outcome.body);
    assert_eq!(
        output["brief"], "We need a delivery department",
        "the brief is stored trimmed: {}",
        outcome.body
    );
    id_of(output, "id")
}

async fn draft(
    pg: &support::Pg,
    seeded: &support::Seeded,
    intake: Uuid,
    kind: &str,
    key: &str,
    payload: Value,
    depends_on: &[Uuid],
) -> Result<InvokeOutcome, ActionError> {
    call(
        pg,
        seeded,
        "authoring.draft",
        json!({
            "intake_id": intake,
            "kind": kind,
            "key": key,
            "payload": payload,
            "depends_on": depends_on,
        }),
    )
    .await
}

/// Draft an asset through the action and return its output document.
async fn draft_ok(
    pg: &support::Pg,
    seeded: &support::Seeded,
    intake: Uuid,
    kind: &str,
    key: &str,
    payload: Value,
    depends_on: &[Uuid],
) -> Value {
    let outcome = draft(pg, seeded, intake, kind, key, payload, depends_on)
        .await
        .unwrap_or_else(|error| panic!("authoring.draft: {} ({})", error.detail, error.code));
    assert_eq!(outcome.status, 201, "{}", outcome.body);
    let output = outcome.body["output"].clone();
    assert_eq!(output["status"], "draft", "{}", outcome.body);
    output
}

/// Insert the `authoring.review` approval a review cites. `decision` is
/// `(decision, decided_by_kind)`, or `None` for a gate nobody has decided. A human decision is
/// recorded by the DISTINCT reviewer principal, never the requester.
async fn review_approval(
    pg: &support::Pg,
    seeded: &support::Seeded,
    asset: Uuid,
    status: &str,
    decision: Option<(&str, &str)>,
) -> Uuid {
    let approval: Uuid = sqlx::query_scalar(
        "INSERT INTO approval (tenant_id, gate, kind, status, requested_by, meta)
         VALUES ($1, $2, 'gate', $3, $4, jsonb_build_object('target', $5::text))
         RETURNING id",
    )
    .bind(seeded.tenant_id)
    .bind(REVIEW_GATE)
    .bind(status)
    .bind(seeded.user_id)
    .bind(asset.to_string())
    .fetch_one(&pg.super_pool)
    .await
    .expect("insert the authoring.review approval");
    if let Some((decision, kind)) = decision {
        sqlx::query(
            "INSERT INTO approval_decision
                 (tenant_id, approval_id, approver_id, decision, decided_by_kind)
             VALUES ($1, $2, $3, $4, $5)",
        )
        .bind(seeded.tenant_id)
        .bind(approval)
        .bind(support::reviewer_id(pg).await)
        .bind(decision)
        .bind(kind)
        .execute(&pg.super_pool)
        .await
        .expect("insert the review decision");
    }
    approval
}

async fn review(
    pg: &support::Pg,
    seeded: &support::Seeded,
    asset: Uuid,
    approval: Uuid,
) -> Result<InvokeOutcome, ActionError> {
    call(
        pg,
        seeded,
        "authoring.review",
        json!({"asset_id": asset, "approval_id": approval}),
    )
    .await
}

/// Walk an asset through the real review gate and the real publish.
async fn publish_through_the_gates(pg: &support::Pg, seeded: &support::Seeded, asset: Uuid) {
    let approval = review_approval(pg, seeded, asset, "approved", Some(("approve", "human"))).await;
    let reviewed = review(pg, seeded, asset, approval)
        .await
        .expect("the human approval reviews the asset");
    assert_eq!(reviewed.status, 200, "{}", reviewed.body);
    assert_eq!(
        reviewed.body["output"]["status"], "reviewed",
        "{}",
        reviewed.body
    );
    let published = call(pg, seeded, "authoring.publish", json!({"asset_id": asset}))
        .await
        .expect("the reviewed asset publishes");
    assert_eq!(published.status, 200, "{}", published.body);
    assert_eq!(
        published.body["output"]["status"], "published",
        "{}",
        published.body
    );
}

/// §5.7's catalogue: a chat brief yields organisation, department and job drafts, and none
/// of them is published before a person reviews it.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_chat_brief_drafts_the_org_and_job_catalogue() {
    let (pg, seeded) = fixture().await;
    let intake = intake(&pg, &seeded).await;

    let industry = draft_ok(
        &pg,
        &seeded,
        intake,
        "industry",
        "manufacturing",
        json!({"title": "Manufacturing"}),
        &[],
    )
    .await;
    let department = draft_ok(
        &pg,
        &seeded,
        intake,
        "department",
        "delivery",
        json!({"title": "Delivery"}),
        &[],
    )
    .await;
    let job = draft_ok(
        &pg,
        &seeded,
        intake,
        "job",
        "courier",
        json!({"title": "Courier"}),
        &[],
    )
    .await;

    for (draft, kind, key) in [
        (&industry, "industry", "manufacturing"),
        (&department, "department", "delivery"),
        (&job, "job", "courier"),
    ] {
        assert_eq!(draft["kind"], kind, "{draft}");
        assert_eq!(draft["key"], key, "{draft}");
        assert_eq!(draft["status"], "draft", "{draft}");
        assert_eq!(draft["intake_id"], json!(intake.to_string()), "{draft}");
    }

    let listed = call(&pg, &seeded, "authoring.assets", json!({"status": "draft"}))
        .await
        .expect("list the draft catalogue");
    assert_eq!(listed.status, 200, "{}", listed.body);
    let items = listed.body["output"]["items"]
        .as_array()
        .unwrap_or_else(|| panic!("no items: {}", listed.body));
    assert_eq!(items.len(), 3, "{}", listed.body);
    assert!(
        items.iter().all(|item| item["status"] == "draft"),
        "{}",
        listed.body
    );

    let published = call(
        &pg,
        &seeded,
        "authoring.assets",
        json!({"status": "published"}),
    )
    .await
    .expect("list the published catalogue");
    assert_eq!(published.status, 200, "{}", published.body);
    assert_eq!(
        published.body["output"]["items"]
            .as_array()
            .map(|rows| rows.len()),
        Some(0),
        "nothing is published before a review: {}",
        published.body
    );
}

/// §5.7: documents supplied with the brief are recorded as sources, and the procedure and
/// policy drafts they produce cite the source they came from.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn documents_yield_linked_procedure_and_policy_drafts() {
    let (pg, seeded) = fixture().await;
    let source_one = json!({"kind": "document", "title": "Onboarding SOP", "reference": "sop-1"});
    let source_two = json!({"kind": "document", "title": "Safety policy", "reference": "pol-1"});

    let outcome = call(
        &pg,
        &seeded,
        "authoring.intake",
        json!({
            "brief": "Turn these two documents into procedures and a policy",
            "sources": [source_one.clone(), source_two.clone()],
        }),
    )
    .await
    .expect("the intake");
    assert_eq!(outcome.status, 201, "{}", outcome.body);
    let intake_id = id_of(&outcome.body["output"], "id");
    assert_eq!(
        outcome.body["output"]["sources"],
        json!([source_one.clone(), source_two.clone()]),
        "the documents are recorded as sources: {}",
        outcome.body
    );

    let procedure = draft_ok(
        &pg,
        &seeded,
        intake_id,
        "procedure",
        "onboarding",
        json!({"title": "Onboarding", "source_document": source_one}),
        &[],
    )
    .await;
    let policy = draft_ok(
        &pg,
        &seeded,
        intake_id,
        "policy",
        "safety",
        json!({"title": "Safety", "source_document": source_two}),
        &[],
    )
    .await;

    for (draft, key, reference) in [
        (&procedure, "onboarding", "sop-1"),
        (&policy, "safety", "pol-1"),
    ] {
        assert_eq!(draft["key"], key, "{draft}");
        assert_eq!(draft["intake_id"], json!(intake_id.to_string()), "{draft}");
        assert_eq!(
            draft["payload"]["source_document"]["reference"], reference,
            "the draft links its source: {draft}"
        );
    }
}

/// §5.7's order: a draft citing an unpublished asset is refused, and the same draft passes once
/// that dependency has been reviewed and published.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_draft_that_references_an_unpublished_asset_is_refused() {
    let (pg, seeded) = fixture().await;
    let intake = intake(&pg, &seeded).await;
    let industry = id_of(
        &draft_ok(
            &pg,
            &seeded,
            intake,
            "industry",
            "manufacturing",
            json!({"title": "Manufacturing"}),
            &[],
        )
        .await,
        "id",
    );

    let error = draft(
        &pg,
        &seeded,
        intake,
        "department",
        "operations",
        json!({"title": "Operations"}),
        &[industry],
    )
    .await
    .expect_err("a draft cannot cite an unpublished dependency");
    assert_eq!(error.status, 422, "{}", error.detail);
    assert_eq!(error.errors.len(), 1, "{:?}", error.errors);
    assert_eq!(error.errors[0].field, "depends_on", "{:?}", error.errors);
    assert_eq!(
        error.errors[0].code, "asset_dependency_unpublished",
        "{:?}",
        error.errors
    );
    assert!(
        error.errors[0].detail.contains(&industry.to_string()),
        "the refusal names the asset: {:?}",
        error.errors
    );

    publish_through_the_gates(&pg, &seeded, industry).await;

    let department = draft_ok(
        &pg,
        &seeded,
        intake,
        "department",
        "operations",
        json!({"title": "Operations"}),
        &[industry],
    )
    .await;
    assert_eq!(
        department["depends_on"],
        json!([industry.to_string()]),
        "the draft records its dependency: {department}"
    );
}

/// §5.7's lifecycle: an intake records the brief, the draft it produces cannot publish before a
/// person reviews it, and the human review is what releases it.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_reviewed_catalogue_publishes_with_its_decisions() {
    let (pg, seeded) = fixture().await;
    let intake = intake(&pg, &seeded).await;

    let drafted = draft_ok(
        &pg,
        &seeded,
        intake,
        "department",
        "delivery",
        json!({"name": "Delivery"}),
        &[],
    )
    .await;
    let asset = id_of(&drafted, "id");
    assert_eq!(drafted["intake_id"], json!(intake.to_string()), "{drafted}");
    assert_eq!(drafted["key"], "delivery", "{drafted}");
    assert_eq!(drafted["payload"], json!({"name": "Delivery"}), "{drafted}");

    // Publication needs a review: a draft is refused before the gates.
    let error = call(
        &pg,
        &seeded,
        "authoring.publish",
        json!({"asset_id": asset}),
    )
    .await
    .expect_err("a draft cannot publish");
    assert_eq!(error.status, 409, "{}", error.detail);
    assert_eq!(error.code, "asset_not_reviewed", "{}", error.detail);

    // The approved HUMAN `authoring.review` gate naming this exact asset.
    let approval =
        review_approval(&pg, &seeded, asset, "approved", Some(("approve", "human"))).await;
    let reviewed = review(&pg, &seeded, asset, approval)
        .await
        .expect("the human approval reviews the draft");
    assert_eq!(reviewed.status, 200, "{}", reviewed.body);
    let output = &reviewed.body["output"];
    assert_eq!(output["status"], "reviewed", "{}", reviewed.body);
    assert_eq!(
        output["review_approval_id"],
        json!(approval.to_string()),
        "the review names its decision: {}",
        reviewed.body
    );
    let version = output["version"].as_i64().expect("a review version");
    assert_eq!(
        reviewed.etag,
        Some(format!("\"{version}\"")),
        "the review answers with the asset's version as its etag"
    );

    let published = call(
        &pg,
        &seeded,
        "authoring.publish",
        json!({"asset_id": asset}),
    )
    .await
    .expect("the reviewed asset publishes");
    assert_eq!(published.status, 200, "{}", published.body);
    let output = &published.body["output"];
    assert_eq!(output["status"], "published", "{}", published.body);
    assert!(
        output["published_at"].is_string(),
        "publication is dated: {}",
        published.body
    );
    assert_eq!(
        output["version"].as_i64(),
        Some(version + 1),
        "the publish bumps the version: {}",
        published.body
    );

    // The catalogue read sees one published department.
    let listed = call(
        &pg,
        &seeded,
        "authoring.assets",
        json!({"status": "published"}),
    )
    .await
    .expect("list the published assets");
    assert_eq!(listed.status, 200, "{}", listed.body);
    let items = listed.body["output"]["items"]
        .as_array()
        .unwrap_or_else(|| panic!("no items: {}", listed.body));
    assert_eq!(items.len(), 1, "{}", listed.body);
    assert_eq!(items[0]["id"], json!(asset.to_string()), "{}", listed.body);
}

/// #655 P1.1: the queue reads the tenant's recorded intakes — brief, sources, status, version
/// and created_at — newest first, with the exact-match status filter.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_intake_queue_reads_the_tenants_intakes() {
    let (pg, seeded) = fixture().await;
    let first = call(
        &pg,
        &seeded,
        "authoring.intake",
        json!({
            "brief": "  The first brief  ",
            "sources": [{"kind": "document", "title": "the SOP"}],
        }),
    )
    .await
    .expect("the first intake");
    assert_eq!(first.status, 201, "{}", first.body);
    let first_id = id_of(&first.body["output"], "id");
    let second = call(
        &pg,
        &seeded,
        "authoring.intake",
        json!({"brief": "The second brief", "sources": []}),
    )
    .await
    .expect("the second intake");
    assert_eq!(second.status, 201, "{}", second.body);
    let second_id = id_of(&second.body["output"], "id");

    let queue = call(&pg, &seeded, "authoring.intakes", json!({"limit": 200}))
        .await
        .expect("the intake queue");
    assert_eq!(queue.status, 200, "{}", queue.body);
    let items = queue.body["output"]["items"]
        .as_array()
        .unwrap_or_else(|| panic!("no items: {}", queue.body));
    assert_eq!(items.len(), 2, "{}", queue.body);
    assert_eq!(
        items[0]["id"],
        json!(second_id.to_string()),
        "{}",
        queue.body
    );
    assert_eq!(
        items[1]["id"],
        json!(first_id.to_string()),
        "{}",
        queue.body
    );
    assert_eq!(items[0]["brief"], "The second brief", "{}", queue.body);
    assert_eq!(items[1]["brief"], "The first brief", "{}", queue.body);
    assert_eq!(
        items[1]["sources"],
        json!([{"kind": "document", "title": "the SOP"}])
    );
    assert_eq!(items[0]["status"], "open", "{}", queue.body);
    assert_eq!(items[0]["version"], 1, "{}", queue.body);
    assert!(
        items[0]["created_at"].is_string(),
        "the queue dates every intake: {}",
        queue.body
    );

    let open = call(&pg, &seeded, "authoring.intakes", json!({"status": "open"}))
        .await
        .expect("the open queue");
    assert_eq!(open.status, 200, "{}", open.body);
    assert_eq!(
        open.body["output"]["items"].as_array().map(Vec::len),
        Some(2),
        "{}",
        open.body
    );
    let closed = call(
        &pg,
        &seeded,
        "authoring.intakes",
        json!({"status": "closed"}),
    )
    .await
    .expect("the closed queue");
    assert_eq!(closed.status, 200, "{}", closed.body);
    assert_eq!(
        closed.body["output"]["items"].as_array().map(Vec::len),
        Some(0),
        "{}",
        closed.body
    );
}

/// #655 P1.2: the queue is tenant-scoped — a second tenant's intake never appears.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_intake_queue_is_tenant_scoped() {
    let (pg, seeded) = fixture().await;
    let other = support::seed(&pg, "dev-b", "bob", "Bob").await;

    intake(&pg, &seeded).await;
    call(
        &pg,
        &other,
        "authoring.intake",
        json!({"brief": "The other tenant's brief", "sources": []}),
    )
    .await
    .expect("the other tenant's intake");

    let mine = call(&pg, &seeded, "authoring.intakes", json!({}))
        .await
        .expect("my queue");
    assert_eq!(mine.status, 200, "{}", mine.body);
    let items = mine.body["output"]["items"]
        .as_array()
        .unwrap_or_else(|| panic!("no items: {}", mine.body));
    assert_eq!(items.len(), 1, "{}", mine.body);
    assert_eq!(
        items[0]["brief"], "We need a delivery department",
        "{}",
        mine.body
    );

    let theirs = call(&pg, &other, "authoring.intakes", json!({}))
        .await
        .expect("their queue");
    assert_eq!(theirs.status, 200, "{}", theirs.body);
    let items = theirs.body["output"]["items"]
        .as_array()
        .unwrap_or_else(|| panic!("no items: {}", theirs.body));
    assert_eq!(items.len(), 1, "{}", theirs.body);
    assert_eq!(
        items[0]["brief"], "The other tenant's brief",
        "{}",
        theirs.body
    );
}

// ── T17 P2 / P3 (#3138): publish materialisation and the seeded authoring pipeline ──────

/// The authoring.publish body for a reviewed asset: the owning table the store records.
async fn asset_state(
    pg: &support::Pg,
    tenant_id: Uuid,
    asset: Uuid,
) -> (String, Option<Uuid>, Option<String>, Option<Uuid>) {
    sqlx::query_as(
        "SELECT status, published_target_id, published_target_table, published_meeting_type_id
           FROM authoring_asset WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant_id)
    .bind(asset)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the authoring_asset row")
}

/// Draft one asset and settle it through the real human review gate; returns the asset id.
async fn reviewed_asset_id(
    pg: &support::Pg,
    seeded: &support::Seeded,
    intake: Uuid,
    kind: &str,
    key: &str,
    payload: Value,
) -> Uuid {
    let draft = draft_ok(pg, seeded, intake, kind, key, payload, &[]).await;
    let asset_id = id_of(&draft, "id");
    let approval =
        review_approval(pg, seeded, asset_id, "approved", Some(("approve", "human"))).await;
    let reviewed = review(pg, seeded, asset_id, approval)
        .await
        .expect("the human approval reviews the asset");
    assert_eq!(reviewed.status, 200, "{}", reviewed.body);
    assert_eq!(
        reviewed.body["output"]["status"], "reviewed",
        "{}",
        reviewed.body
    );
    asset_id
}

async fn publish_asset(
    pg: &support::Pg,
    seeded: &support::Seeded,
    asset: Uuid,
) -> Result<InvokeOutcome, ActionError> {
    call(
        pg,
        seeded,
        "authoring.publish",
        json!({"asset_id": asset.to_string()}),
    )
    .await
}

fn kind_table(kind: &str) -> &'static str {
    match kind {
        "industry" => "industry",
        "department" => "department",
        "job" => "job_catalogue",
        "capability" => "capability",
        "procedure" => "procedure",
        "project_template" => "asset_template",
        "tool_request" => "tool_request",
        other => panic!("no single owning table for {other}"),
    }
}

async fn owner_row_count(pg: &support::Pg, tenant_id: Uuid, table: &str, id: Uuid) -> i64 {
    sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
        "SELECT count(*) FROM {table} WHERE tenant_id = $1 AND id = $2"
    )))
    .bind(tenant_id)
    .bind(id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the owning row count")
}

/// Draft, review and publish one owned asset, returning `(asset_id, owning_row_id)`.
async fn publish_mapped(
    pg: &support::Pg,
    seeded: &support::Seeded,
    intake: Uuid,
    kind: &str,
    key: &str,
    payload: Value,
) -> (Uuid, Uuid) {
    let asset = reviewed_asset_id(pg, seeded, intake, kind, key, payload).await;
    let outcome = publish_asset(pg, seeded, asset)
        .await
        .unwrap_or_else(|error| {
            panic!(
                "authoring.publish {kind}: {} ({})",
                error.detail, error.code
            )
        });
    assert_eq!(outcome.status, 200, "{}", outcome.body);
    let (_, target_id, table, _) = asset_state(pg, seeded.tenant_id, asset).await;
    let expected = kind_table(kind);
    assert_eq!(
        table.as_deref(),
        Some(expected),
        "the published {kind} names its owning table"
    );
    let owning_id = target_id.unwrap_or_else(|| panic!("the {kind} owning row id is recorded"));
    assert_eq!(
        owner_row_count(pg, seeded.tenant_id, expected, owning_id).await,
        1,
        "the {kind} owning row exists"
    );
    (asset, owning_id)
}

/// A request as the process-step executor: `service`/`KataExecutor`/`Internal` — the principal
/// the drafting job runs under.
fn service_request(actor: Uuid, action: &str, input: Value) -> InvokeRequest {
    InvokeRequest {
        credential_alias: None,
        action: action.to_owned(),
        input,
        precondition: None,
        idempotency_key: None,
        approval_id: None,
        actor_id: actor,
        actor_kind: "service".to_owned(),
        role: Role::KataExecutor,
        policy: Default::default(),
        authority: Authority::Internal,
        request_id: Some("rid-authoring-service".to_owned()),
        trace_id: Some("trace-authoring-service".to_owned()),
        depth: 0,
        app_key: "conveyor-test".to_owned(),
        usage: None::<conveyor_actions::UsageContext>,
    }
}

async fn call_as_service(
    pg: &support::Pg,
    seeded: &support::Seeded,
    action: &str,
    input: Value,
) -> Result<InvokeOutcome, ActionError> {
    invoke(
        &pg.runtime,
        registry(),
        seeded.tenant,
        service_request(seeded.user_id, action, input),
    )
    .await
}

/// The catalogue seed (`project_type`, card types, board template) plus the dev tenant.
async fn seeded_catalogue_fixture() -> (support::Pg, support::Seeded) {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    (pg, seeded)
}

async fn create_intake(
    pg: &support::Pg,
    seeded: &support::Seeded,
    brief: &str,
    sources: Value,
) -> Uuid {
    let outcome = call(
        pg,
        seeded,
        "authoring.intake",
        json!({"brief": brief, "sources": sources}),
    )
    .await
    .expect("the intake");
    assert_eq!(outcome.status, 201, "{}", outcome.body);
    id_of(&outcome.body["output"], "id")
}

async fn publish_sop_key(pg: &support::Pg, seeded: &support::Seeded, key: &str) -> Uuid {
    let created = call(
        pg,
        seeded,
        "procedures.create",
        json!({
            "key": key,
            "title": key,
            "definition_of_ready": {},
            "definition_of_done": {},
            "acceptance_criteria": ["the output is present"],
            "inspection": {"kind": "checker", "rule": "non_empty"},
            "outputs": [],
        }),
    )
    .await
    .unwrap_or_else(|error| panic!("procedures.create {key}: {}", error.detail));
    assert_eq!(created.status, 201, "{}", created.body);
    let id = id_of(&created.body["output"], "id");
    let published = call(
        pg,
        seeded,
        "procedures.publish",
        json!({"procedure_id": id.to_string()}),
    )
    .await
    .unwrap_or_else(|error| panic!("procedures.publish {key}: {}", error.detail));
    assert_eq!(published.status, 200, "{}", published.body);
    id
}

/// Publish the seeded `authoring.catalogue` process from the same definition named.yaml carries,
/// proving its steps run through the ordinary process executor.
async fn publish_authoring_catalogue_process(pg: &support::Pg, seeded: &support::Seeded) -> Uuid {
    let catalogue = conveyor_store::process_seed::catalogue().expect("the seed catalogue");
    let named = catalogue.named.as_ref().expect("named.yaml is embedded");
    let spec = named
        .processes
        .iter()
        .find(|process| process.key == AUTHORING_CATALOGUE_PROCESS_KEY)
        .expect("the seeded authoring procedure is in named.yaml");
    let mut sops: std::collections::HashMap<String, Uuid> = std::collections::HashMap::new();
    for step in &spec.steps {
        if !sops.contains_key(&step.sop) {
            let sop = publish_sop_key(pg, seeded, &step.sop).await;
            sops.insert(step.sop.clone(), sop);
        }
    }
    let steps: Vec<Value> = spec
        .steps
        .iter()
        .map(|step| {
            let mut entry = json!({
                "action": step.action,
                "kind": step.kind.clone().unwrap_or_else(|| "computed".to_owned()),
                "actor": step.actor.clone().unwrap_or_else(|| "system".to_owned()),
                "procedure_id": sops[&step.sop].to_string(),
                "input_template": step.input_template.clone(),
                "on_result": step.on_result.clone().unwrap_or_else(|| "fail".to_owned()),
                "max_attempts": step.max_attempts.unwrap_or(1),
            });
            if let Some(gate) = &step.gate_kind {
                entry["gate_kind"] = json!(gate);
            }
            if let Some(child) = &step.child_process_key {
                entry["child_process_key"] = json!(child);
            }
            entry
        })
        .collect();
    let created = call(
        pg,
        seeded,
        "processes.create",
        json!({"key": spec.key, "title": spec.title, "description": spec.description, "steps": steps}),
    )
    .await
    .unwrap_or_else(|error| panic!("processes.create {}: {}", spec.key, error.detail));
    assert_eq!(created.status, 201, "{}", created.body);
    let process_id = id_of(&created.body["output"], "id");
    let published = call(
        pg,
        seeded,
        "processes.publish",
        json!({"process_id": process_id.to_string()}),
    )
    .await
    .unwrap_or_else(|error| panic!("processes.publish {}: {}", spec.key, error.detail));
    assert_eq!(published.status, 200, "{}", published.body);
    process_id
}

/// Start a root run of `process_key` on a fresh active project's card.
async fn start_authoring_run(
    pg: &support::Pg,
    seeded: &support::Seeded,
    process_key: &str,
    inputs: Value,
) -> Uuid {
    let project = call(
        pg,
        seeded,
        "projects.create",
        json!({"title": format!("Authoring pipeline {process_key}"), "project_type_code": "delivery"}),
    )
    .await
    .expect("the pipeline project");
    assert_eq!(project.status, 201, "{}", project.body);
    let project_id = id_of(&project.body["output"], "id");
    let view = call(
        pg,
        seeded,
        "projects.get",
        json!({"id": project_id.to_string()}),
    )
    .await
    .expect("projects.get");
    assert_eq!(view.status, 200, "{}", view.body);
    let board_id = view.body["output"]["boards"][0]["id"]
        .as_str()
        .expect("the project's board")
        .to_owned();
    let board = call(pg, seeded, "boards.get", json!({"id": board_id}))
        .await
        .expect("boards.get");
    assert_eq!(board.status, 200, "{}", board.body);
    let active = board.body["output"]["lists"]
        .as_array()
        .expect("the board's lists")
        .iter()
        .find_map(|entry| {
            let list = entry.get("list").unwrap_or(entry);
            if list.get("kind").and_then(Value::as_str) == Some("active") {
                list.get("id").and_then(Value::as_str).map(str::to_owned)
            } else {
                None
            }
        })
        .expect("the board's active lane");
    let card = call(
        pg,
        seeded,
        "cards.create",
        json!({
            "board_id": board_id,
            "list_id": active,
            "name": "Authoring catalogue run",
            "card_type_code": "feature",
        }),
    )
    .await
    .expect("cards.create");
    assert_eq!(card.status, 201, "{}", card.body);
    let card_id = id_of(&card.body["output"], "id");
    let started = call(
        pg,
        seeded,
        "process_runs.start",
        json!({
            "card_id": card_id.to_string(),
            "process_key": process_key,
            "inputs": inputs,
        }),
    )
    .await
    .unwrap_or_else(|error| panic!("process_runs.start {process_key}: {}", error.detail));
    assert_eq!(started.status, 201, "{}", started.body);
    id_of(&started.body["output"], "id")
}

async fn run_authoring_step(pg: &support::Pg, tenant: conveyor_store::TenantId, run_id: Uuid) {
    conveyor_actions::process::step::execute_step(&pg.owner, tenant, "conveyor", run_id, 1, 1)
        .await
        .unwrap_or_else(|failure| panic!("the drafting step failed: {}", failure.message));
}

async fn run_step_output(pg: &support::Pg, run_id: Uuid) -> Value {
    sqlx::query_scalar::<_, Value>(
        "SELECT output FROM run_step
          WHERE run_id = $1 AND position = 1 AND attempt = 1",
    )
    .bind(run_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the step's recorded output")
}

/// @verify=T17P2.1 — a reviewed organisation asset publishes its owning row atomically.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_reviewed_organisation_asset_publishes_its_owning_row() {
    let (pg, seeded) = fixture().await;
    let intake = intake(&pg, &seeded).await;

    // industry → the industry row, readable through industries.list
    let industry_asset = reviewed_asset_id(
        &pg,
        &seeded,
        intake,
        "industry",
        "manufacturing",
        json!({"name": "Manufacturing"}),
    )
    .await;
    let published = publish_asset(&pg, &seeded, industry_asset)
        .await
        .expect("the industry publishes");
    assert_eq!(published.status, 200, "{}", published.body);
    let (status, target_id, table, _) = asset_state(&pg, seeded.tenant_id, industry_asset).await;
    assert_eq!(status, "published");
    assert_eq!(table.as_deref(), Some("industry"));
    let industry_id = target_id.expect("the owning industry id");
    let industries = call(&pg, &seeded, "industries.list", json!({}))
        .await
        .expect("industries.list");
    assert_eq!(industries.status, 200, "{}", industries.body);
    let industry = industries.body["output"]
        .as_array()
        .expect("industries")
        .iter()
        .find(|row| row["key"] == "manufacturing")
        .unwrap_or_else(|| panic!("no manufacturing industry: {}", industries.body));
    assert_eq!(industry["id"], json!(industry_id.to_string()));
    assert_eq!(industry["name"], "Manufacturing");

    // department → the department row, readable through departments.list
    let department_asset = reviewed_asset_id(
        &pg,
        &seeded,
        intake,
        "department",
        "delivery",
        json!({"name": "Delivery"}),
    )
    .await;
    let published = publish_asset(&pg, &seeded, department_asset)
        .await
        .expect("the department publishes");
    assert_eq!(published.status, 200, "{}", published.body);
    let (status, target_id, table, _) = asset_state(&pg, seeded.tenant_id, department_asset).await;
    assert_eq!(status, "published");
    assert_eq!(table.as_deref(), Some("department"));
    let department_id = target_id.expect("the owning department id");
    let departments = call(&pg, &seeded, "departments.list", json!({}))
        .await
        .expect("departments.list");
    assert_eq!(departments.status, 200, "{}", departments.body);
    let department = departments.body["output"]
        .as_array()
        .expect("departments")
        .iter()
        .find(|row| row["name"] == "Delivery")
        .unwrap_or_else(|| panic!("no Delivery department: {}", departments.body));
    assert_eq!(department["id"], json!(department_id.to_string()));

    // capability → the capability row, readable through capabilities.list
    let capability_asset = reviewed_asset_id(
        &pg,
        &seeded,
        intake,
        "capability",
        "delivery_capability",
        json!({"code": "delivery_capability", "label": "Delivery capability"}),
    )
    .await;
    let published = publish_asset(&pg, &seeded, capability_asset)
        .await
        .expect("the capability publishes");
    assert_eq!(published.status, 200, "{}", published.body);
    let (status, target_id, table, _) = asset_state(&pg, seeded.tenant_id, capability_asset).await;
    assert_eq!(status, "published");
    assert_eq!(table.as_deref(), Some("capability"));
    let capability_id = target_id.expect("the owning capability id");
    let capabilities = call(&pg, &seeded, "capabilities.list", json!({"limit": 200}))
        .await
        .expect("capabilities.list");
    assert_eq!(capabilities.status, 200, "{}", capabilities.body);
    let capability = capabilities.body["output"]["items"]
        .as_array()
        .expect("capabilities")
        .iter()
        .find(|row| row["code"] == "delivery_capability")
        .unwrap_or_else(|| panic!("no delivery capability: {}", capabilities.body));
    assert_eq!(capability["id"], json!(capability_id.to_string()));
    assert_eq!(capability["label"], "Delivery capability");

    // An owning-write failure leaves the asset reviewed with no partial owning row: the job's
    // catalogue row inserts, its release anatomy is refused, and the transaction rolls both back.
    let industry = call(
        &pg,
        &seeded,
        "industries.create",
        json!({"key": "software", "name": "Software"}),
    )
    .await
    .expect("industries.create");
    assert_eq!(industry.status, 200, "{}", industry.body);
    let software_id = id_of(&industry.body["output"], "id");
    let department = call(
        &pg,
        &seeded,
        "departments.create",
        json!({
            "name": "operations",
            "industry_id": software_id.to_string(),
            "ordinal": 1,
            "is_primary": true,
        }),
    )
    .await
    .expect("departments.create");
    assert_eq!(department.status, 201, "{}", department.body);
    let operations_id = id_of(&department.body["output"], "id");
    let broken_asset = reviewed_asset_id(
        &pg,
        &seeded,
        intake,
        "job",
        "broken_job",
        json!({
            "title": "Broken job",
            "industry_id": software_id.to_string(),
            "departments": [{
                "department_id": operations_id.to_string(),
                "ordinal": 1,
                "is_primary": true
            }],
            "definition": {"executor_kind": "not a valid slug"},
        }),
    )
    .await;
    let refused = publish_asset(&pg, &seeded, broken_asset)
        .await
        .expect_err("an owning-write failure refuses the publish");
    assert_eq!(refused.status, 409, "{}", refused.detail);
    assert_eq!(refused.code, "asset_owner_refused", "{}", refused.detail);
    let (status, target_id, table, _) = asset_state(&pg, seeded.tenant_id, broken_asset).await;
    assert_eq!(status, "reviewed", "the asset stays reviewed");
    assert_eq!(target_id, None);
    assert_eq!(table, None);
    let jobs: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM job_catalogue WHERE tenant_id = $1 AND job_key = 'broken_job'",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the job count");
    assert_eq!(jobs, 0, "no partial owning row survives the rollback");
    let releases: i64 = sqlx::query_scalar("SELECT count(*) FROM job_release WHERE tenant_id = $1")
        .bind(seeded.tenant_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("the release count");
    assert_eq!(releases, 0, "no partial release row survives the rollback");
}

/// @verify=T17P2.2 — job, procedure and policy assets publish through their owning actions.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn job_procedure_and_policy_publish_through_their_owning_actions() {
    let (pg, seeded) = fixture().await;
    let intake = intake(&pg, &seeded).await;

    let industry = call(
        &pg,
        &seeded,
        "industries.create",
        json!({"key": "software", "name": "Software"}),
    )
    .await
    .expect("industries.create");
    assert_eq!(industry.status, 200, "{}", industry.body);
    let industry_id = id_of(&industry.body["output"], "id");
    let department = call(
        &pg,
        &seeded,
        "departments.create",
        json!({
            "name": "delivery",
            "industry_id": industry_id.to_string(),
            "ordinal": 1,
            "is_primary": true,
        }),
    )
    .await
    .expect("departments.create");
    assert_eq!(department.status, 201, "{}", department.body);
    let department_id = id_of(&department.body["output"], "id");

    // job → job_catalogue row + a published job_release with its release_hash
    let job_asset = reviewed_asset_id(
        &pg,
        &seeded,
        intake,
        "job",
        "courier",
        json!({
            "title": "Courier",
            "family": "operations",
            "industry_id": industry_id.to_string(),
            "departments": [{
                "department_id": department_id.to_string(),
                "ordinal": 1,
                "is_primary": true
            }],
        }),
    )
    .await;
    let published = publish_asset(&pg, &seeded, job_asset)
        .await
        .expect("the job publishes");
    assert_eq!(published.status, 200, "{}", published.body);
    let (_, target_id, table, _) = asset_state(&pg, seeded.tenant_id, job_asset).await;
    assert_eq!(table.as_deref(), Some("job_catalogue"));
    let job_id = target_id.expect("the job catalogue id");
    let job = call(
        &pg,
        &seeded,
        "job_catalogue.get",
        json!({"id": job_id.to_string()}),
    )
    .await
    .expect("job_catalogue.get");
    assert_eq!(job.status, 200, "{}", job.body);
    assert_eq!(job.body["output"]["key"], "courier");
    assert_eq!(job.body["output"]["title"], "Courier");
    let releases = call(
        &pg,
        &seeded,
        "job_releases.list",
        json!({"job_id": job_id.to_string()}),
    )
    .await
    .expect("job_releases.list");
    assert_eq!(releases.status, 200, "{}", releases.body);
    let rows = releases.body["output"].as_array().expect("releases");
    assert_eq!(rows.len(), 1, "{}", releases.body);
    assert_eq!(rows[0]["status"], "published");
    let hash = rows[0]["release_hash"].as_str().expect("the release hash");
    assert_eq!(hash.len(), 64, "release_hash is 64 hex chars: {hash}");
    assert!(
        hash.chars()
            .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase()),
        "release_hash is lowercase hex: {hash}"
    );

    // procedure → materialised through procedures.publish (published + review gate recorded)
    let procedure_asset = reviewed_asset_id(
        &pg,
        &seeded,
        intake,
        "procedure",
        "onboarding",
        json!({
            "title": "Onboarding",
            "acceptance_criteria": ["the output is present"],
            "inspection": {"kind": "checker", "rule": "non_empty"},
            "outputs": ["result.summary"],
        }),
    )
    .await;
    let published = publish_asset(&pg, &seeded, procedure_asset)
        .await
        .expect("the procedure publishes");
    assert_eq!(published.status, 200, "{}", published.body);
    let (_, target_id, table, _) = asset_state(&pg, seeded.tenant_id, procedure_asset).await;
    assert_eq!(table.as_deref(), Some("procedure"));
    let procedure_id = target_id.expect("the procedure id");
    let procedure = call(&pg, &seeded, "procedures.get", json!({"key": "onboarding"}))
        .await
        .expect("procedures.get");
    assert_eq!(procedure.status, 200, "{}", procedure.body);
    assert_eq!(
        procedure.body["output"]["id"],
        json!(procedure_id.to_string())
    );
    assert_eq!(procedure.body["output"]["status"], "published");
    let review_approval_id: Option<Uuid> = sqlx::query_scalar(
        "SELECT review_approval_id FROM authoring_asset WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(procedure_asset)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the review approval");
    let procedure_approval: Option<Uuid> =
        sqlx::query_scalar("SELECT approval_id FROM procedure WHERE tenant_id = $1 AND id = $2")
            .bind(seeded.tenant_id)
            .bind(procedure_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("the procedure approval");
    assert_eq!(
        procedure_approval, review_approval_id,
        "the human review gate is recorded on the procedure"
    );

    // policy → approval_policies.set, keeping the tenant's self_approval unchanged
    let baseline = call(
        &pg,
        &seeded,
        "approval_policies.set",
        json!({"action": "ops.k8s_scale", "approval": "required", "self_approval": "forbidden"}),
    )
    .await
    .expect("approval_policies.set");
    assert_eq!(baseline.status, 200, "{}", baseline.body);
    let policy_asset = reviewed_asset_id(
        &pg,
        &seeded,
        intake,
        "policy",
        "scale_policy",
        json!({"title": "Scale approval", "action": "ops.k8s_scale", "required_decisions": 2}),
    )
    .await;
    let published = publish_asset(&pg, &seeded, policy_asset)
        .await
        .expect("the policy publishes");
    assert_eq!(published.status, 200, "{}", published.body);
    let (_, target_id, table, _) = asset_state(&pg, seeded.tenant_id, policy_asset).await;
    assert_eq!(table.as_deref(), Some("approval_policy"));
    assert_eq!(target_id, None, "approval_policy is keyed by its action");
    let policy = call(
        &pg,
        &seeded,
        "approval_policies.get",
        json!({"action": "ops.k8s_scale"}),
    )
    .await
    .expect("approval_policies.get");
    assert_eq!(policy.status, 200, "{}", policy.body);
    assert_eq!(policy.body["output"]["action"], "ops.k8s_scale");
    assert_eq!(policy.body["output"]["approval"], "required");
    assert_eq!(
        policy.body["output"]["self_approval"], "forbidden",
        "the tenant's self_approval is unchanged"
    );
    assert_eq!(policy.body["output"]["required_decisions"], 2);

    // A policy payload carrying meeting_type writes the next meeting_type version, recorded on
    // published_meeting_type_id.
    let first_asset = reviewed_asset_id(
        &pg,
        &seeded,
        intake,
        "policy",
        "board_policy_v1",
        json!({
            "meeting_type": {
                "meeting_type_key": "board_policy",
                "name": "Board policy",
                "decision_rule": "majority",
                "quorum": 2
            }
        }),
    )
    .await;
    let first = publish_asset(&pg, &seeded, first_asset)
        .await
        .expect("the first meeting policy publishes");
    assert_eq!(first.status, 200, "{}", first.body);
    let first_type = first.body["output"]["published_meeting_type_id"]
        .as_str()
        .expect("the published meeting_type id")
        .to_owned();
    let second_asset = reviewed_asset_id(
        &pg,
        &seeded,
        intake,
        "policy",
        "board_policy_v2",
        json!({
            "meeting_type": {
                "meeting_type_key": "board_policy",
                "name": "Board policy",
                "decision_rule": "unanimous",
                "quorum": 2
            }
        }),
    )
    .await;
    let second = publish_asset(&pg, &seeded, second_asset)
        .await
        .expect("the second meeting policy publishes");
    assert_eq!(second.status, 200, "{}", second.body);
    let second_type = second.body["output"]["published_meeting_type_id"]
        .as_str()
        .expect("the next meeting_type id")
        .to_owned();
    assert_ne!(first_type, second_type);
    let (_, _, _, recorded) = asset_state(&pg, seeded.tenant_id, second_asset).await;
    assert_eq!(recorded.map(|id| id.to_string()), Some(second_type));
    let first_version = call(
        &pg,
        &seeded,
        "meetings.type_get",
        json!({"key": "board_policy", "version": 1}),
    )
    .await
    .expect("meetings.type_get v1");
    assert_eq!(first_version.status, 200, "{}", first_version.body);
    assert_eq!(first_version.body["output"]["version"], 1);
    assert_eq!(first_version.body["output"]["decision_rule"], "majority");
    let second_version = call(
        &pg,
        &seeded,
        "meetings.type_get",
        json!({"key": "board_policy", "version": 2}),
    )
    .await
    .expect("meetings.type_get v2");
    assert_eq!(second_version.status, 200, "{}", second_version.body);
    assert_eq!(second_version.body["output"]["version"], 2);
    assert_eq!(second_version.body["output"]["decision_rule"], "unanimous");
}

/// @verify=T17P2.3 — every asset kind is mapped or refused and no publish widens authority.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn every_asset_kind_is_mapped_or_refused_and_no_publish_widens_authority() {
    let (pg, seeded) = fixture().await;
    let intake = intake(&pg, &seeded).await;

    // A pre-existing tools.* policy: no publish may change it or add another.
    sqlx::query(
        "INSERT INTO approval_policy (tenant_id, action, approval, self_approval)
         VALUES ($1, 'tools.call', 'required', 'forbidden')",
    )
    .bind(seeded.tenant_id)
    .execute(&pg.super_pool)
    .await
    .expect("seed a tools.* policy row");

    let (industry_asset, industry_id) = publish_mapped(
        &pg,
        &seeded,
        intake,
        "industry",
        "manufacturing",
        json!({"name": "Manufacturing"}),
    )
    .await;
    let (department_asset, department_id) = publish_mapped(
        &pg,
        &seeded,
        intake,
        "department",
        "delivery",
        json!({"name": "Delivery", "industry_id": industry_id.to_string()}),
    )
    .await;
    let (job_asset, job_id) = publish_mapped(
        &pg,
        &seeded,
        intake,
        "job",
        "courier",
        json!({
            "title": "Courier",
            "industry_id": industry_id.to_string(),
            "departments": [{
                "department_id": department_id.to_string(),
                "ordinal": 1,
                "is_primary": true
            }],
        }),
    )
    .await;
    let release_rows: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM job_release
          WHERE tenant_id = $1 AND job_id = $2 AND status = 'published'
            AND release_hash ~ '^[0-9a-f]{64}$'",
    )
    .bind(seeded.tenant_id)
    .bind(job_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the job release count");
    assert_eq!(
        release_rows, 1,
        "the job has its published release_hash row"
    );
    let (capability_asset, capability_id) = publish_mapped(
        &pg,
        &seeded,
        intake,
        "capability",
        "delivery_capability",
        json!({"code": "delivery_capability", "label": "Delivery capability"}),
    )
    .await;
    let capability_status: String =
        sqlx::query_scalar("SELECT status FROM capability WHERE tenant_id = $1 AND id = $2")
            .bind(seeded.tenant_id)
            .bind(capability_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("the capability status");
    assert_eq!(capability_status, "active");
    let (procedure_asset, procedure_id) = publish_mapped(
        &pg,
        &seeded,
        intake,
        "procedure",
        "onboarding",
        json!({
            "title": "Onboarding",
            "acceptance_criteria": ["the output is present"],
            "inspection": {"kind": "checker", "rule": "non_empty"},
            "outputs": ["result.summary"],
        }),
    )
    .await;
    let procedure_status: String =
        sqlx::query_scalar("SELECT status FROM procedure WHERE tenant_id = $1 AND id = $2")
            .bind(seeded.tenant_id)
            .bind(procedure_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("the procedure status");
    assert_eq!(procedure_status, "published");
    let (template_asset, template_id) = publish_mapped(
        &pg,
        &seeded,
        intake,
        "project_template",
        "delivery_template",
        json!({"title": "Delivery template", "project_type_code": "delivery"}),
    )
    .await;

    // policy → approval_policy (written through the approval_policy::set writer)
    let policy_asset = reviewed_asset_id(
        &pg,
        &seeded,
        intake,
        "policy",
        "scale_policy",
        json!({"title": "Scale approval", "action": "ops.k8s_scale"}),
    )
    .await;
    let published = publish_asset(&pg, &seeded, policy_asset)
        .await
        .expect("the policy publishes");
    assert_eq!(published.status, 200, "{}", published.body);
    let (_, target_id, table, _) = asset_state(&pg, seeded.tenant_id, policy_asset).await;
    assert_eq!(table.as_deref(), Some("approval_policy"));
    assert_eq!(target_id, None);
    let (approval, self_approval): (String, String) = sqlx::query_as(
        "SELECT approval, self_approval FROM approval_policy
          WHERE tenant_id = $1 AND action = 'ops.k8s_scale'",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the materialised approval policy");
    assert_eq!(
        (approval.as_str(), self_approval.as_str()),
        ("required", "forbidden")
    );

    // tool_request → only its inert request row
    let (request_asset, request_id) = publish_mapped(
        &pg,
        &seeded,
        intake,
        "tool_request",
        "coding_request",
        json!({"tool_key": "coding.run", "toolkit_key": "coding", "justification": "run a coding job"}),
    )
    .await;
    let request_row: (String, String, String) = sqlx::query_as(
        "SELECT tool_key, toolkit_key, status FROM tool_request
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(request_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the inert tool request");
    assert_eq!(
        (
            request_row.0.as_str(),
            request_row.1.as_str(),
            request_row.2.as_str()
        ),
        ("coding.run", "coding", "requested")
    );

    // knowledge_pack → refused by name (no owning publish action exists)
    let knowledge_asset = reviewed_asset_id(
        &pg,
        &seeded,
        intake,
        "knowledge_pack",
        "receiving_pack",
        json!({"title": "Receiving pack"}),
    )
    .await;
    let refused = publish_asset(&pg, &seeded, knowledge_asset)
        .await
        .expect_err("a knowledge_pack has no owning publish action");
    assert_eq!(refused.status, 409, "{}", refused.detail);
    assert_eq!(refused.code, "authoring_not_ready", "{}", refused.detail);
    assert!(
        refused.detail.contains("knowledge_packs.publish"),
        "the refusal names the missing owning action: {}",
        refused.detail
    );
    let (status, target_id, table, _) = asset_state(&pg, seeded.tenant_id, knowledge_asset).await;
    assert_eq!(
        status, "reviewed",
        "a refused kind is never published status-only"
    );
    assert_eq!(target_id, None);
    assert_eq!(table, None);

    // A policy asset naming a tools.* action is refused and changes no approval_policy row.
    let widening_asset = reviewed_asset_id(
        &pg,
        &seeded,
        intake,
        "policy",
        "tools_call_policy",
        json!({"title": "Tools call policy", "action": "tools.call"}),
    )
    .await;
    let refused = publish_asset(&pg, &seeded, widening_asset)
        .await
        .expect_err("a tools.* policy is refused");
    assert_eq!(refused.status, 409, "{}", refused.detail);
    assert_eq!(refused.code, "tool_grant_widening", "{}", refused.detail);
    assert!(refused.detail.contains("tools.call"), "{}", refused.detail);
    let (status, _, table, _) = asset_state(&pg, seeded.tenant_id, widening_asset).await;
    assert_eq!(status, "reviewed");
    assert_eq!(table, None);

    // No asset wrote a tool, toolkit, tool_binding or tool_call row.
    for name in ["tool", "toolkit", "tool_binding", "tool_call"] {
        let count: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
            "SELECT count(*) FROM {name} WHERE tenant_id = $1"
        )))
        .bind(seeded.tenant_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("the tool table count");
        assert_eq!(count, 0, "a publish writes no {name} row");
    }
    // The pre-existing tools.* policy is unchanged and no new tools.* policy exists.
    let tools_policies: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM approval_policy WHERE tenant_id = $1 AND action LIKE 'tools.%'",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the tools policy count");
    assert_eq!(
        tools_policies, 1,
        "no publish adds a tools.* approval policy"
    );
    let (tools_approval, tools_self): (String, String) = sqlx::query_as(
        "SELECT approval, self_approval FROM approval_policy
          WHERE tenant_id = $1 AND action = 'tools.call'",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the tools.call policy");
    assert_eq!(
        (tools_approval.as_str(), tools_self.as_str()),
        ("required", "forbidden"),
        "no publish changes the tools.* approval policy"
    );

    // No published authoring asset exists without its owner: eight published kinds and every
    // one names its owning table; the refused knowledge_pack is not published.
    let published_count: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM authoring_asset WHERE tenant_id = $1 AND status = 'published'",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the published count");
    assert_eq!(
        published_count, 8,
        "eight kinds publish; knowledge_pack is refused"
    );
    let unowned: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM authoring_asset
          WHERE tenant_id = $1 AND status = 'published'
            AND (published_target_table IS NULL
                 OR (published_target_id IS NULL AND published_target_table <> 'approval_policy'))",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the unowned published count");
    assert_eq!(
        unowned, 0,
        "no published authoring asset exists without its owner"
    );
    for (asset, table, id) in [
        (industry_asset, "industry", industry_id),
        (department_asset, "department", department_id),
        (job_asset, "job_catalogue", job_id),
        (capability_asset, "capability", capability_id),
        (procedure_asset, "procedure", procedure_id),
        (template_asset, "asset_template", template_id),
        (request_asset, "tool_request", request_id),
    ] {
        let (status, target_id, recorded, _) = asset_state(&pg, seeded.tenant_id, asset).await;
        assert_eq!(status, "published");
        assert_eq!(target_id, Some(id));
        assert_eq!(recorded.as_deref(), Some(table));
    }
}

/// @verify=T17P3.1 — a brief plus documents drafts the catalogue through the seeded procedure.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_brief_and_documents_draft_the_catalogue_through_the_authoring_procedure() {
    let (pg, seeded) = seeded_catalogue_fixture().await;
    publish_authoring_catalogue_process(&pg, &seeded).await;
    let sources = json!([
        {"kind": "document", "title": "Onboarding SOP", "reference": "sop-1"},
        {"kind": "document", "title": "Safety policy", "reference": "pol-1"}
    ]);
    let intake_id = create_intake(
        &pg,
        &seeded,
        "We need a Security industry, a Delivery department, a Courier job, an Onboarding \
         procedure and a Safety policy for ops.k8s_scale",
        sources,
    )
    .await;
    let run_id = start_authoring_run(
        &pg,
        &seeded,
        AUTHORING_CATALOGUE_PROCESS_KEY,
        json!({
            "intake_id": intake_id.to_string(),
            "actor_id": seeded.user_id.to_string(),
        }),
    )
    .await;
    run_authoring_step(&pg, seeded.tenant, run_id).await;

    let (run_status,): (String,) = sqlx::query_as("SELECT status FROM run WHERE id = $1")
        .bind(run_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("the run status");
    assert_eq!(run_status, "succeeded");
    let output = run_step_output(&pg, run_id).await;
    let drafts = output["drafts"]
        .as_array()
        .unwrap_or_else(|| panic!("no drafts in the step output: {output}"));
    let kinds: Vec<&str> = drafts
        .iter()
        .filter_map(|draft| draft["kind"].as_str())
        .collect();
    assert_eq!(
        kinds,
        vec!["industry", "department", "job", "procedure", "policy"],
        "the drafts follow the §5.7 dependency order: {output}"
    );
    for draft in drafts {
        assert_eq!(draft["status"], "draft", "{draft}");
        assert_eq!(draft["intake_id"], json!(intake_id.to_string()), "{draft}");
    }
    let procedure = drafts
        .iter()
        .find(|draft| draft["kind"] == "procedure")
        .expect("the procedure draft");
    assert_eq!(
        procedure["payload"]["source_document"]["reference"], "sop-1",
        "{procedure}"
    );
    assert_eq!(
        procedure["payload"]["source_documents"]
            .as_array()
            .map(Vec::len),
        Some(2),
        "{procedure}"
    );
    let policy = drafts
        .iter()
        .find(|draft| draft["kind"] == "policy")
        .expect("the policy draft");
    assert_eq!(
        policy["payload"]["source_document"]["reference"], "pol-1",
        "{policy}"
    );
    assert_eq!(policy["payload"]["action"], "ops.k8s_scale", "{policy}");

    // Every draft is behind the human review gate; none is published.
    let published: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM authoring_asset WHERE tenant_id = $1 AND status = 'published'",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the published count");
    assert_eq!(published, 0, "the pipeline publishes nothing");
    let draft_count: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM authoring_asset
          WHERE tenant_id = $1 AND intake_id = $2 AND status = 'draft'",
    )
    .bind(seeded.tenant_id)
    .bind(intake_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the draft count");
    assert_eq!(draft_count, 5);
}

/// @verify=T17P3.2 — the pipeline is a seeded procedure whose drafting step generates payloads.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_authoring_pipeline_is_a_seeded_procedure_that_generates_payloads() {
    let catalogue = conveyor_store::process_seed::catalogue().expect("the embedded catalogue");
    let named = catalogue.named.as_ref().expect("named.yaml is embedded");
    assert!(
        named
            .processes
            .iter()
            .any(|process| process.key == "procedure.author"),
        "procedure.author stays in the seed beside the authoring procedure"
    );
    let spec = named
        .processes
        .iter()
        .find(|process| process.key == AUTHORING_CATALOGUE_PROCESS_KEY)
        .expect("the authoring procedure is seeded");
    assert!(
        !spec.steps.is_empty(),
        "the seeded procedure carries its steps"
    );
    let step = &spec.steps[0];
    assert_eq!(step.kind.as_deref(), Some("computed"));
    assert_eq!(step.actor.as_deref(), Some("system"));
    assert_eq!(step.action, "authoring.draft_catalogue");
    assert!(
        named.sops.iter().any(|sop| sop.key == step.sop),
        "the step's SOP is defined in the seed"
    );
    assert!(
        spec.steps
            .iter()
            .all(|step| step.action != "authoring.publish" && step.action != "authoring.review"),
        "no seeded step reviews or publishes"
    );

    let (pg, seeded) = seeded_catalogue_fixture().await;
    let process_id = publish_authoring_catalogue_process(&pg, &seeded).await;
    let status: String = sqlx::query_scalar("SELECT status FROM process WHERE id = $1")
        .bind(process_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("the published process status");
    assert_eq!(status, "published");
    let intake_id = create_intake(
        &pg,
        &seeded,
        "We need a Delivery department and an Onboarding procedure",
        json!([{"kind": "document", "title": "Onboarding SOP", "reference": "sop-1"}]),
    )
    .await;
    let run_id = start_authoring_run(
        &pg,
        &seeded,
        AUTHORING_CATALOGUE_PROCESS_KEY,
        json!({
            "intake_id": intake_id.to_string(),
            "actor_id": seeded.user_id.to_string(),
        }),
    )
    .await;
    run_authoring_step(&pg, seeded.tenant, run_id).await;
    // The step's resolved input carries only the intake and requester; no payload was supplied.
    // `run_step.input` is persisted at claim, so it is read after the step ran.
    let (action, input): (String, Value) =
        sqlx::query_as("SELECT action, input FROM run_step WHERE run_id = $1 AND position = 1")
            .bind(run_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("the drafting step");
    assert_eq!(action, "authoring.draft_catalogue");
    assert!(
        input.get("payload").is_none(),
        "the caller supplies no payload: {input}"
    );
    assert_eq!(input["intake_id"], json!(intake_id.to_string()), "{input}");
    let output = run_step_output(&pg, run_id).await;
    let drafts = output["drafts"]
        .as_array()
        .unwrap_or_else(|| panic!("no drafts in the step output: {output}"));
    let kinds: Vec<&str> = drafts
        .iter()
        .filter_map(|draft| draft["kind"].as_str())
        .collect();
    assert_eq!(kinds, vec!["department", "procedure"], "{output}");
    let procedure = drafts
        .iter()
        .find(|draft| draft["kind"] == "procedure")
        .expect("the procedure draft");
    assert_eq!(procedure["payload"]["title"], "Onboarding");
    assert_eq!(
        procedure["payload"]["source_document"]["reference"],
        "sop-1"
    );
    assert!(
        procedure["payload"]["acceptance_criteria"].is_array(),
        "the drafting step generated the judge contract: {procedure}"
    );
}

/// @verify=T17P3.3 — the pipeline cannot publish, self-review or skip dependency order.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn the_authoring_pipeline_cannot_publish_self_review_or_skip_dependencies() {
    let (pg, seeded) = seeded_catalogue_fixture().await;
    publish_authoring_catalogue_process(&pg, &seeded).await;
    let intake_id = create_intake(
        &pg,
        &seeded,
        "We need a Delivery department and a Courier job",
        json!([]),
    )
    .await;
    let run_id = start_authoring_run(
        &pg,
        &seeded,
        AUTHORING_CATALOGUE_PROCESS_KEY,
        json!({
            "intake_id": intake_id.to_string(),
            "actor_id": seeded.user_id.to_string(),
        }),
    )
    .await;
    run_authoring_step(&pg, seeded.tenant, run_id).await;
    let output = run_step_output(&pg, run_id).await;
    let drafts = output["drafts"]
        .as_array()
        .unwrap_or_else(|| panic!("no drafts in the step output: {output}"));
    assert_eq!(drafts.len(), 2, "{output}");
    let department_id = id_of(&drafts[0], "id");
    let job_id = id_of(&drafts[1], "id");

    // The drafting job's principal cannot publish its own draft.
    let refused = call_as_service(
        &pg,
        &seeded,
        "authoring.publish",
        json!({"asset_id": department_id.to_string()}),
    )
    .await
    .expect_err("the pipeline cannot publish its own draft");
    assert_eq!(refused.status, 409, "{}", refused.detail);
    assert_eq!(refused.code, "asset_not_reviewed", "{}", refused.detail);

    // A machine-only decision cannot settle the review gate either.
    let machine = review_approval(
        &pg,
        &seeded,
        department_id,
        "approved",
        Some(("approve", "agent")),
    )
    .await;
    let refused = review(&pg, &seeded, department_id, machine)
        .await
        .expect_err("the pipeline cannot review its own draft");
    assert_eq!(refused.status, 422, "{}", refused.detail);
    assert_eq!(refused.errors.len(), 1, "{:?}", refused.errors);
    assert_eq!(
        refused.errors[0].code, "approval_missing",
        "{:?}",
        refused.errors
    );

    // A draft citing an unpublished dependent asset is refused.
    let refused = draft(
        &pg,
        &seeded,
        intake_id,
        "procedure",
        "dependent_procedure",
        json!({"title": "Dependent procedure"}),
        &[department_id],
    )
    .await
    .expect_err("an unpublished dependency is refused");
    assert_eq!(refused.status, 422, "{}", refused.detail);
    assert_eq!(refused.errors.len(), 1, "{:?}", refused.errors);
    assert_eq!(
        refused.errors[0].field, "depends_on",
        "{:?}",
        refused.errors
    );
    assert_eq!(
        refused.errors[0].code, "asset_dependency_unpublished",
        "{:?}",
        refused.errors
    );

    // Every drafted asset remains draft; no owning row exists.
    for asset in [department_id, job_id] {
        let status: String = sqlx::query_scalar(
            "SELECT status FROM authoring_asset WHERE tenant_id = $1 AND id = $2",
        )
        .bind(seeded.tenant_id)
        .bind(asset)
        .fetch_one(&pg.super_pool)
        .await
        .expect("the draft status");
        assert_eq!(
            status, "draft",
            "the draft stays behind the human review gate"
        );
    }
    let departments: i64 =
        sqlx::query_scalar("SELECT count(*) FROM department WHERE tenant_id = $1")
            .bind(seeded.tenant_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("the department count");
    assert_eq!(
        departments, 0,
        "no owning department row exists before a human review"
    );
    let jobs: i64 = sqlx::query_scalar("SELECT count(*) FROM job_catalogue WHERE tenant_id = $1")
        .bind(seeded.tenant_id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("the job count");
    assert_eq!(jobs, 0, "no owning job row exists before a human review");
    let not_draft: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM authoring_asset WHERE tenant_id = $1 AND status <> 'draft'",
    )
    .bind(seeded.tenant_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the non-draft count");
    assert_eq!(not_draft, 0);
}

/// @verify=T17.NOVIDEO — SPEC_V2 D84 and the owner decision of 2026-12-30: only M5V makes videos.
/// Tenant authoring refuses a video asset and a procedure with a video or render step, by name,
/// when it is stored and again when it is published.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn authoring_refuses_a_video_asset_and_a_video_step() {
    // Every refused action exists: a renamed action would otherwise slip past the rule.
    for action in conveyor_store::authoring::VIDEO_ACTIONS {
        assert!(
            registry().get(action).is_some(),
            "{action} is not a registered action"
        );
    }

    let (pg, seeded) = fixture().await;
    let intake = intake(&pg, &seeded).await;
    let video_procedure = json!({
        "title": "Launch film",
        "acceptance_criteria": ["the film exists"],
        "inspection": {"kind": "checker", "rule": "non_empty"},
        "steps": [{"action": "media.compile_video", "outputs": ["job_id"]}],
    });

    for (kind, payload, field, code, named) in [
        (
            "video",
            json!({"title": "Launch film"}),
            "kind",
            "asset_kind_forbidden",
            "video",
        ),
        (
            "render",
            json!({"title": "Launch film"}),
            "kind",
            "asset_kind_forbidden",
            "render",
        ),
        (
            "procedure",
            video_procedure.clone(),
            "payload",
            "video_step_forbidden",
            "media.compile_video",
        ),
        (
            "procedure",
            json!({"title": "Film", "steps": [{"kind": "render", "name": "final cut"}]}),
            "payload",
            "video_step_forbidden",
            "render",
        ),
        (
            "procedure",
            json!({"title": "Film", "steps": [{"kind": "video"}]}),
            "payload",
            "video_step_forbidden",
            "video",
        ),
        (
            "procedure",
            json!({"title": "Film", "action_text": "studio.render_start"}),
            "payload",
            "video_step_forbidden",
            "studio.render_start",
        ),
    ] {
        let refused = draft(&pg, &seeded, intake, kind, "launch-film", payload, &[])
            .await
            .expect_err("a video asset or step is refused at the draft");
        assert_eq!(refused.status, 422, "{}", refused.detail);
        assert_eq!(refused.errors.len(), 1, "{:?}", refused.errors);
        assert_eq!(refused.errors[0].field, field, "{:?}", refused.errors);
        assert_eq!(refused.errors[0].code, code, "{:?}", refused.errors);
        assert!(
            refused.errors[0].detail.contains(&format!("{named:?}")),
            "the refusal names {named}: {:?}",
            refused.errors
        );
    }
    let stored: i64 = sqlx::query_scalar("SELECT count(*) FROM authoring_asset")
        .fetch_one(&pg.super_pool)
        .await
        .expect("count the assets");
    assert_eq!(stored, 0, "a refused draft stores nothing");

    // A still, a document and a step about video that makes none are allowed.
    let asset = reviewed_asset_id(
        &pg,
        &seeded,
        intake,
        "procedure",
        "launch-page",
        json!({
            "title": "Launch page",
            "description": "Write the page and hand the video brief to the studio.",
            "acceptance_criteria": ["the page exists"],
            "inspection": {"kind": "checker", "rule": "non_empty"},
            "outputs": ["result.summary"],
            "steps": [
                {"action": "media.render_html"},
                {"action": "content.video_input_pack"},
            ],
        }),
    )
    .await;

    // An asset reviewed before the rule existed carries the step past the draft: the release
    // refuses it.
    sqlx::query("UPDATE authoring_asset SET payload = $2 WHERE id = $1")
        .bind(asset)
        .bind(&video_procedure)
        .execute(&pg.super_pool)
        .await
        .expect("plant an older payload");
    let refused = publish_asset(&pg, &seeded, asset)
        .await
        .expect_err("a reviewed video procedure does not publish");
    assert_eq!(refused.status, 422, "{}", refused.detail);
    assert_eq!(refused.errors[0].code, "video_step_forbidden");
    assert!(
        refused.errors[0].detail.contains("media.compile_video"),
        "{:?}",
        refused.errors
    );
    let (status, target_id, _, _) = asset_state(&pg, seeded.tenant_id, asset).await;
    assert_eq!(status, "reviewed", "the asset is not published");
    assert!(target_id.is_none(), "no owning row was recorded");
    let procedures: i64 =
        sqlx::query_scalar("SELECT count(*) FROM procedure WHERE tenant_id = $1 AND key = $2")
            .bind(seeded.tenant_id)
            .bind("launch-page")
            .fetch_one(&pg.super_pool)
            .await
            .expect("count the procedures");
    assert_eq!(procedures, 0, "no procedure was released");
}
