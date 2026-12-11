//! B06 (#1718) — a failed review is recorded as a rejection the B10 measure counts.
//!
//! The review rung's editor verdict is the only place B06 knows *which* checklist row failed. This
//! integration test drives the real `blog.review_certify` action against a real run row (started by
//! `blog.start`, so the card/run/approval are genuine rows) and asserts the rejection lands in
//! `approval.meta.checklist_row`, where B10's `rework_by_checklist_row_tx` reads it. There is one
//! ledger: the rejection is the same `review.reject` approval row every other gate writes.

mod support;

#[path = "support/blog_claim.rs"]
mod blog_claim;

use chrono::{Duration, Utc};
use conveyor_actions::{ActionError, InvokeOutcome, InvokeRequest, invoke_with_build, registry};
use conveyor_auth::Role;
use conveyor_store as store;
use serde_json::{Value, json};
use uuid::Uuid;

const ROW: &str = "B-042";
const SLUG: &str = "rework-is-the-only-measure-that-matters";

/// The dossier bytes a certified pass records: the review row derives its content-addressed id
/// and sha256 from these exact bytes (R09.7).
const CERTIFIED_DOSSIER: &str = r#"
[meta]
slug = "rework-is-the-only-measure-that-matters"
title = "Rework is the only measure that matters"
"#;

struct Fixture {
    pg: support::Pg,
    seeded: support::Seeded,
    stub: blog_claim::BlogStub,
}

async fn fixture() -> Fixture {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    store::seed::seed_catalogue(&pg.owner, Some("dev-a"))
        .await
        .expect("the catalogue seed");
    store::process_seed::apply_type(&pg.owner, seeded.tenant, "blog_article")
        .await
        .expect("the blog_article processes publish");
    let stub = blog_claim::BlogStub::start().await;
    Fixture { pg, seeded, stub }
}

fn request(actor: Uuid, action: &str, input: Value) -> InvokeRequest {
    InvokeRequest {
        action: action.to_owned(),
        input,
        precondition: None,
        idempotency_key: None,
        approval_id: None,
        actor_id: actor,
        actor_kind: "user".to_owned(),
        role: Role::Admin,
        policy: Default::default(),
        authority: conveyor_actions::Authority::Role,
        credential_alias: None,
        request_id: Some(format!("rid-{action}")),
        trace_id: Some(format!("trace-{action}")),
        depth: 0,
        app_key: "conveyor-test".to_owned(),
        usage: None::<conveyor_actions::UsageContext>,
    }
}

async fn call(fixture: &Fixture, action: &str, input: Value) -> Result<InvokeOutcome, ActionError> {
    invoke_with_build(
        &fixture.pg.runtime,
        registry(),
        fixture.seeded.tenant,
        request(fixture.seeded.user_id, action, input),
        Default::default(),
        fixture.stub.sources(),
    )
    .await
}

/// The invocation a workflow action node makes: a nil service actor under the engine's
/// `Authority::Internal` (`crates/actions/src/workflow/node.rs`).
async fn service_call(
    fixture: &Fixture,
    action: &str,
    input: Value,
) -> Result<InvokeOutcome, ActionError> {
    invoke_with_build(
        &fixture.pg.runtime,
        registry(),
        fixture.seeded.tenant,
        InvokeRequest {
            action: action.to_owned(),
            input,
            precondition: None,
            idempotency_key: None,
            approval_id: None,
            actor_id: Uuid::nil(),
            actor_kind: "service".to_owned(),
            role: Role::KataExecutor,
            policy: Default::default(),
            authority: conveyor_actions::Authority::Internal,
            credential_alias: None,
            request_id: Some(format!("rid-svc-{action}")),
            trace_id: Some(format!("trace-svc-{action}")),
            depth: 1,
            app_key: "conveyor-test".to_owned(),
            usage: None::<conveyor_actions::UsageContext>,
        },
        Default::default(),
        fixture.stub.sources(),
    )
    .await
}

/// The B06→B10 seam (not a B06 scenario binding): the editor's failing row is recorded as a
/// counted rework rejection, not a second ledger, and a FAIL from the workflow's nil service
/// actor resolves its decider to the article project's owner. B06.3's own scenario (the fixer's
/// scope) binds in `crates/blog/tests/acceptance.rs::b06_3`; B06.8's binding is
/// `crates/workflow/tests/blog_review.rs`. This test carries no `@verify` tag, so every scenario
/// id resolves to exactly one file.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn b06_3_failed_review_is_counted_as_rework() {
    // The editor's three judgement rows map to their BLOG-SPEC §13 checklist ids.
    assert_eq!(conveyor_blog::Row::Transfer.checklist_row(), "C3");
    assert_eq!(conveyor_blog::Row::Evidence.checklist_row(), "C6");
    assert_eq!(conveyor_blog::Row::FirstFortyWords.checklist_row(), "C12");

    let fixture = fixture().await;
    fixture
        .stub
        .set_backlog(blog_claim::backlog(&[blog_claim::backlog_row(
            ROW,
            SLUG,
            "research",
            "`goldratt-goal`",
            "RQ-1",
            "open",
        )]));

    // A real article run: the authoring run is the one the review returns for rework.
    let started = call(
        &fixture,
        "blog.start",
        json!({"backlog_row": ROW, "slug": SLUG, "series": "research", "claim_batches": 1}),
    )
    .await
    .expect("the row starts");
    assert_eq!(started.status, 201, "{}", started.body);
    let started = &started.body["output"];
    let run_id = Uuid::parse_str(started["run_id"].as_str().expect("run id")).expect("run uuid");
    let project_id =
        Uuid::parse_str(started["project_id"].as_str().expect("project id")).expect("project uuid");

    // A fresh editor fails row 3 (the transfer boundary) with the sentence it judged. The
    // review runs as the workflow's nil service actor, exactly as the engine invokes the node.
    let certified = service_call(
        &fixture,
        "blog.review_certify",
        json!({
            "writer_run": run_id.to_string(),
            "verifier_run": Uuid::now_v7().to_string(),
            "verdict": {
                "row": "transfer",
                "verdict": "fail",
                "quote": "the transfer section maps the framework but never states what does not transfer",
                "reason": "the transfer boundary is missing"
            },
            "convergence": {"ok": true, "failing": [], "resolved": 1}
        }),
    )
    .await
    .expect("the nil service actor's FAIL verdict is recorded, not a 500");
    assert_eq!(
        certified.body["output"]["accepted"].as_bool(),
        Some(false),
        "{}",
        certified.body
    );
    assert_eq!(
        certified.body["output"]["publication_state"], "fail",
        "{}",
        certified.body
    );

    // The rejection is an approval row carrying the failed checklist row.
    let (status, checklist_row, kind): (String, String, String) = sqlx::query_as(
        "SELECT status, meta ->> 'checklist_row', meta ->> 'kind'
           FROM approval
          WHERE tenant_id = $1 AND run_id = $2 AND gate = 'blog.review'
          ORDER BY created_at DESC
          LIMIT 1",
    )
    .bind(fixture.seeded.tenant_id)
    .bind(run_id)
    .fetch_one(&fixture.pg.super_pool)
    .await
    .expect("the recorded rejection");
    assert_eq!(status, "rejected", "the review was a rejection");
    assert_eq!(
        checklist_row, "C3",
        "the failed row is recorded, not inferred"
    );
    assert_eq!(kind, "rejection", "it is the review.reject ledger row");

    // The nil service actor is not an `app_user`, so the decider resolves to the article
    // project's owner (the person who commissioned the run). A nil decider would fail the
    // `approval_decision` insert (a 500); deleting `resolve_review_decider_tx` fails here.
    let owner: Option<Uuid> =
        sqlx::query_scalar("SELECT owner_user_id FROM project WHERE tenant_id = $1 AND id = $2")
            .bind(fixture.seeded.tenant_id)
            .bind(project_id)
            .fetch_one(&fixture.pg.super_pool)
            .await
            .expect("the article project row");
    let owner = owner.expect("the article project names an owner");
    assert_ne!(owner, Uuid::nil(), "the project's owner is a real app_user");
    let decided_by: Uuid = sqlx::query_scalar(
        "SELECT d.approver_id
           FROM approval a
           JOIN approval_decision d
             ON d.tenant_id = a.tenant_id AND d.approval_id = a.id
          WHERE a.tenant_id = $1 AND a.run_id = $2 AND a.gate = 'blog.review'
          ORDER BY a.created_at DESC
          LIMIT 1",
    )
    .bind(fixture.seeded.tenant_id)
    .bind(run_id)
    .fetch_one(&fixture.pg.super_pool)
    .await
    .expect("the recorded decision");
    assert_eq!(
        decided_by, owner,
        "the nil service actor's rejection is decided by the project owner"
    );
    assert_ne!(
        decided_by,
        Uuid::nil(),
        "the decider is never the nil service actor"
    );

    // B10's read sees it: one run returned under C3 in the window, nothing else classed.
    let now = Utc::now();
    let mut tx = store::begin_scoped(&fixture.pg.runtime, fixture.seeded.tenant)
        .await
        .expect("scope the read");
    let rows = store::metrics::rework_by_checklist_row_tx(
        &mut tx,
        fixture.seeded.tenant,
        Some(project_id),
        now - Duration::hours(1),
        now + Duration::hours(1),
    )
    .await
    .expect("rework by checklist row");
    tx.commit().await.expect("commit the read");
    let c3 = rows
        .iter()
        .find(|row| row.checklist_row == "C3")
        .expect("C3 is a class: the rejection is counted");
    assert_eq!(c3.total, 1, "the article run is the denominator");
    assert_eq!(c3.rework, 1, "the failed run is the numerator under C3");
    assert!(
        rows.iter().all(|row| row.checklist_row == "C3"),
        "only the failed row is classed: {rows:?}"
    );

    // A PASS verdict writes no rejection: the ledger did not grow a second class.
    let before: i64 = sqlx::query_scalar("SELECT count(*) FROM approval WHERE tenant_id = $1")
        .bind(fixture.seeded.tenant_id)
        .fetch_one(&fixture.pg.super_pool)
        .await
        .expect("count the approvals");
    let passed = call(
        &fixture,
        "blog.review_certify",
        json!({
            "writer_run": run_id.to_string(),
            "verifier_run": Uuid::now_v7().to_string(),
            "verdict": {
                "row": "transfer",
                "verdict": "pass",
                "quote": "the transfer section now states what does not transfer",
                "reason": "the boundary is named"
            },
            "convergence": {"ok": true, "failing": [], "resolved": 1},
            "dossier_toml": CERTIFIED_DOSSIER
        }),
    )
    .await
    .expect("the PASS verdict is recorded");
    assert_eq!(
        passed.body["output"]["accepted"].as_bool(),
        Some(true),
        "{}",
        passed.body
    );
    let after: i64 = sqlx::query_scalar("SELECT count(*) FROM approval WHERE tenant_id = $1")
        .bind(fixture.seeded.tenant_id)
        .fetch_one(&fixture.pg.super_pool)
        .await
        .expect("count the approvals");
    assert_eq!(after, before, "a PASS writes no rejection");

    // An absent convergence cannot bypass the fact gate — a PASS verdict without one is refused
    // through the same review.reject path (row C5), never certified.
    let missing = call(
        &fixture,
        "blog.review_certify",
        json!({
            "writer_run": run_id.to_string(),
            "verifier_run": Uuid::now_v7().to_string(),
            "verdict": {
                "row": "transfer",
                "verdict": "pass",
                "quote": "the transfer section now states what does not transfer",
                "reason": "the boundary is named"
            }
        }),
    )
    .await
    .expect("an absent convergence is a recorded rejection, not a 500");
    assert_eq!(
        missing.body["output"]["accepted"].as_bool(),
        Some(false),
        "{}",
        missing.body
    );
    let (absent_row, absent_status): (String, String) = sqlx::query_as(
        "SELECT meta ->> 'checklist_row', status
           FROM approval
          WHERE tenant_id = $1 AND run_id = $2 AND gate = 'blog.review'
          ORDER BY created_at DESC
          LIMIT 1",
    )
    .bind(fixture.seeded.tenant_id)
    .bind(run_id)
    .fetch_one(&fixture.pg.super_pool)
    .await
    .expect("the absent-convergence rejection");
    assert_eq!(absent_status, "rejected");
    assert_eq!(absent_row, "C5", "the fact gate owns the refusal");
}

/// `blog.split_refuse` is a real action, not only a graph topology: invoked through the action
/// harness it returns a typed 422 with the named code, so the engine records `Failed` rather than
/// `Succeeded` when the false branch reaches it.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn split_refuse_returns_the_named_typed_error() {
    let fixture = fixture().await;

    // The default (absent code) is the authoring plan's split.
    let needs_split = call(
        &fixture,
        "blog.split_refuse",
        json!({"kind": "missing_slice", "sentences": ["a sentence with no slice"]}),
    )
    .await
    .expect_err("blog.split_refuse never succeeds");
    assert_eq!(needs_split.status, 422, "{needs_split:?}");
    assert_eq!(needs_split.code, "needs_split", "{needs_split:?}");

    // The merge guard's false branch names `merge_disqualified` and carries its result as detail.
    let merge = call(
        &fixture,
        "blog.split_refuse",
        json!({"code": "merge_disqualified", "detail": {"ok": false, "reasons": ["boundary_missing"]}}),
    )
    .await
    .expect_err("a merge refusal never succeeds");
    assert_eq!(merge.status, 422, "{merge:?}");
    assert_eq!(merge.code, "merge_disqualified", "{merge:?}");
}
