//! T8 (#79) — the organisational-memory lifecycle: a lesson needs two independent evidence
//! references and a person's review before it becomes a knowledge-source draft, and a bad run
//! never becomes doctrine (SPEC_V2 §7.6, §10.3, §10.4, §12 T8, D36).
//!
//! P1: `lessons.propose` refuses fewer than two independent refs (`422
//! lesson_evidence_insufficient`) and stores nothing; the database refuses a one-ref row even
//! when the action is bypassed (`crates/store/tests/lesson.rs`).
//!
//! P2: two independent refs plus a person's review promote the lesson to a `governed_asset(kind =
//! lesson_source, status = draft)`; nothing live is published, no `capability_knowledge` pin
//! moves, the proposing job cannot review its own lesson, and promotion records no model call.
//!
//! P3: a failed run records a `proposed` lesson and no execution path promotes it; a rejection is
//! durable and only a new independent ref reopens it.

use crate::support;

use conveyor_actions::{Authority, InvokeRequest, invoke, registry};
use conveyor_auth::Role;
use conveyor_domain::{RunStatus, TenantId};
use conveyor_store::begin_scoped;
use conveyor_store::lesson::{self, LessonStoreError, NewExecutionLesson};
use conveyor_store::run::transition_run_tx;
use serde_json::{Value, json};
use uuid::Uuid;

async fn lesson_count(pg: &support::Pg, tenant: TenantId) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM lesson WHERE tenant_id = $1")
        .bind(tenant.as_uuid())
        .fetch_one(&pg.super_pool)
        .await
        .expect("count lessons")
}

async fn lesson_state(pg: &support::Pg, tenant: TenantId, id: Uuid) -> String {
    sqlx::query_scalar("SELECT state FROM lesson WHERE tenant_id = $1 AND id = $2")
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("read the lesson's state")
}

async fn source_asset(pg: &support::Pg, tenant: TenantId, id: Uuid) -> (String, String) {
    sqlx::query_as("SELECT kind, status FROM governed_asset WHERE tenant_id = $1 AND id = $2")
        .bind(tenant.as_uuid())
        .bind(id)
        .fetch_one(&pg.super_pool)
        .await
        .expect("read the source asset")
}

fn output_id(body: &serde_json::Value) -> Uuid {
    body["output"]["id"]
        .as_str()
        .and_then(|raw| Uuid::parse_str(raw).ok())
        .unwrap_or_else(|| panic!("the lesson id: {body}"))
}

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

/// Assert `sources.get` reports a promoted lesson's governed source projection: a `lesson`
/// source row keyed `lesson/{id}` for the lesson and its governed asset, one ordinal-0
/// extracted/reviewed/enabled passage carrying the statement, and a chain that stops at
/// reviewed with nothing published, eligible, retrieved or included.
async fn assert_lesson_source_projection(
    running: &support::Running,
    source_id: Uuid,
    key: &str,
    lesson_id: Uuid,
    asset_id: Uuid,
    statement: &str,
) {
    let (status, body) = running
        .invoke(
            "sources.get",
            "dev:alice",
            json!({"id": source_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let source = output(&body);
    assert_eq!(source["kind"], "lesson", "{source}");
    assert_eq!(source["key"], key, "{source}");
    assert_eq!(
        source["origin"]["lesson_id"],
        lesson_id.to_string(),
        "{source}"
    );
    assert_eq!(
        source["origin"]["governed_asset_id"],
        asset_id.to_string(),
        "{source}"
    );
    let passages = source["passages"].as_array().expect("passages");
    assert_eq!(passages.len(), 1, "{source}");
    assert_eq!(passages[0]["ordinal"], 0, "{source}");
    assert_eq!(passages[0]["content"], statement, "{source}");
    assert_eq!(passages[0]["extract_state"], "extracted", "{source}");
    assert_eq!(passages[0]["review_state"], "reviewed", "{source}");
    assert_eq!(passages[0]["enabled"], true, "{source}");
    let chain = &source["chain"];
    assert_eq!(chain["imported"], true, "{chain}");
    assert_eq!(chain["extracted"], true, "{chain}");
    assert_eq!(chain["reviewed"], true, "{chain}");
    assert_eq!(chain["published"], false, "{chain}");
    assert_eq!(chain["eligible"], false, "{chain}");
    assert_eq!(chain["retrieved"], false, "{chain}");
    assert_eq!(chain["included"], false, "{chain}");
}

async fn lesson_count_for_cadence(pg: &support::Pg, tenant: TenantId, cadence: Uuid) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM lesson WHERE tenant_id = $1 AND cadence_id = $2")
        .bind(tenant.as_uuid())
        .bind(cadence)
        .fetch_one(&pg.super_pool)
        .await
        .expect("count lessons in the cadence")
}

/// An engine-lane request: how the process engine invokes on a job's behalf (`Authority::
/// Internal`). The role and actor kind are the job executor's two identity facts.
fn engine_request(
    actor: Uuid,
    kind: &str,
    role: Role,
    action: &str,
    input: Value,
) -> InvokeRequest {
    InvokeRequest {
        action: action.to_owned(),
        input,
        precondition: None,
        idempotency_key: None,
        approval_id: None,
        actor_id: actor,
        actor_kind: kind.to_owned(),
        role,
        policy: Default::default(),
        authority: Authority::Internal,
        credential_alias: None,
        request_id: Some(format!("rid-{action}")),
        trace_id: Some(format!("trace-{action}")),
        depth: 0,
        app_key: "conveyor-test".to_owned(),
        usage: None::<conveyor_actions::UsageContext>,
    }
}

// ── P1 — one evidence reference is refused ────────────────────────────────────────────────

#[tokio::test]
async fn one_evidence_ref_is_refused() {
    let pg = support::Pg::fresh().await;
    let anchor = support::lesson::anchor(&pg).await;
    let running = support::Running::start(&pg).await;

    let (status, body) = running
        .invoke(
            "lessons.propose",
            "dev:alice",
            json!({
                "statement": "One failed run proves the tool is broken",
                "evidence": [support::lesson::reference("run", anchor.run_a)],
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], "lesson_evidence_insufficient", "{body}");
    assert!(
        body["detail"]
            .as_str()
            .is_some_and(|detail| detail.contains('1')),
        "the refusal names the counted total: {body}"
    );
    assert_eq!(
        lesson_count(&pg, anchor.seeded.tenant).await,
        0,
        "a refused proposal stores nothing"
    );

    running.shutdown().await;
}

#[tokio::test]
async fn two_refs_from_one_run_are_one_independent_ref() {
    let pg = support::Pg::fresh().await;
    let anchor = support::lesson::anchor(&pg).await;
    let running = support::Running::start(&pg).await;

    // The same run named twice (and once by each spelling) is still ONE referenced object.
    let (status, body) = running
        .invoke(
            "lessons.propose",
            "dev:alice",
            json!({
                "statement": "Two looks at one run are still one run",
                "evidence": [
                    support::lesson::reference("run", anchor.run_a),
                    support::lesson::reference("run", anchor.run_a),
                ],
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], "lesson_evidence_insufficient", "{body}");
    assert_eq!(
        lesson_count(&pg, anchor.seeded.tenant).await,
        0,
        "one independent ref is never stored"
    );

    running.shutdown().await;
}

// ── P2 — two independent refs and a person's review promote a source draft ────────────────

#[tokio::test]
async fn two_independent_refs_and_a_human_review_promote_a_source_draft() {
    let pg = support::Pg::fresh().await;
    let anchor = support::lesson::anchor(&pg).await;
    let tenant = anchor.seeded.tenant;
    let running = support::Running::start(&pg).await;
    let pins_before = support::lesson::pins(&pg, tenant).await;
    assert_eq!(pins_before.len(), 1, "the fixture has one knowledge pin");

    let (status, body) = running
        .invoke(
            "lessons.propose",
            "dev:alice",
            json!({
                "statement": "The batch step must retry on a transient tool error",
                "evidence": [
                    support::lesson::reference("card", anchor.card_a),
                    support::lesson::reference("run", anchor.run_b),
                ],
                "programme_id": anchor.programme_id,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    assert_eq!(body["output"]["state"], "proposed", "{body}");
    assert_eq!(body["output"]["independent_count"], 2, "{body}");
    let id = output_id(&body);

    let (status, body) = running
        .invoke(
            "lessons.review",
            "dev:reviewer",
            json!({
                "lesson_id": id,
                "decision": "approve",
                "note": "both refs are independent and the statement is actionable",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["state"], "promoted", "{body}");
    let asset_id = body["output"]["source_asset_id"]
        .as_str()
        .and_then(|raw| Uuid::parse_str(raw).ok())
        .unwrap_or_else(|| panic!("the source asset id: {body}"));

    let (kind, asset_status) = source_asset(&pg, tenant, asset_id).await;
    assert_eq!(kind, "lesson_source");
    assert_eq!(
        asset_status, "draft",
        "promotion stops at a source draft; nothing is published live"
    );

    let pins_after = support::lesson::pins(&pg, tenant).await;
    assert_eq!(
        pins_before, pins_after,
        "promotion changes no capability_knowledge pin"
    );
    assert_eq!(
        lesson_state(&pg, tenant, id).await,
        "promoted",
        "the lesson is promoted"
    );

    running.shutdown().await;
}

#[tokio::test]
async fn the_proposing_job_cannot_review_its_own_lesson() {
    let pg = support::Pg::fresh().await;
    let anchor = support::lesson::anchor(&pg).await;
    let tenant = anchor.seeded.tenant;
    let robot = support::lesson::principal(&pg, tenant, "dev:robot", "kata_executor").await;

    // The job's executor principal, through the engine lane: `lessons:write` is a member scope
    // and `kata_executor` holds the member set, so the proposal is accepted.
    let outcome = invoke(
        &pg.runtime,
        registry(),
        tenant,
        engine_request(
            robot,
            "service",
            Role::KataExecutor,
            "lessons.propose",
            json!({
                "statement": "The nightly run needs a longer tool timeout",
                "evidence": [
                    support::lesson::reference("card", anchor.card_a),
                    support::lesson::reference("run", anchor.run_a),
                ],
            }),
        ),
    )
    .await
    .unwrap_or_else(|error| panic!("the executor's proposal was refused: {}", error.detail));
    let id = output_id(&outcome.body);
    assert_eq!(outcome.body["output"]["proposer_id"], robot.to_string());

    // The same principal cannot review it: `lessons:review` is granted to the two human roles
    // literally, so the machine is refused before the handler runs.
    let refused = invoke(
        &pg.runtime,
        registry(),
        tenant,
        engine_request(
            robot,
            "service",
            Role::KataExecutor,
            "lessons.review",
            json!({
                "lesson_id": id,
                "decision": "approve",
                "note": "the job approves itself",
            }),
        ),
    )
    .await
    .expect_err("a job's executor must not review its own lesson");
    assert_eq!(refused.status, 403, "{refused}");
    assert_eq!(
        refused.code, "action-forbidden",
        "a machine holds no lessons:review, so the review is refused: {refused}"
    );
    assert_eq!(lesson_state(&pg, tenant, id).await, "proposed");

    // A person can review it; the refusal was about the principal, not the action.
    let reviewer = support::reviewer_id(&pg).await;
    let outcome = invoke(
        &pg.runtime,
        registry(),
        tenant,
        engine_request(
            reviewer,
            "user",
            Role::Admin,
            "lessons.review",
            json!({"lesson_id": id, "decision": "approve", "note": "a person reviewed it"}),
        ),
    )
    .await
    .expect("a person can review the lesson");
    assert_eq!(outcome.body["output"]["state"], "promoted");
}

#[tokio::test]
async fn promotion_calls_no_model() {
    let pg = support::Pg::fresh().await;
    let anchor = support::lesson::anchor(&pg).await;
    let tenant = anchor.seeded.tenant;
    let running = support::Running::start(&pg).await;

    let (status, body) = running
        .invoke(
            "lessons.propose",
            "dev:alice",
            json!({
                "statement": "A promotion is a document act, not a model act",
                "evidence": [
                    support::lesson::reference("card", anchor.card_a),
                    support::lesson::reference("card", anchor.card_b),
                ],
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let id = output_id(&body);
    let (status, body) = running
        .invoke(
            "lessons.review",
            "dev:reviewer",
            json!({"lesson_id": id, "decision": "approve"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");

    let calls: i64 = sqlx::query_scalar("SELECT count(*) FROM inference_call WHERE tenant_id = $1")
        .bind(tenant.as_uuid())
        .fetch_one(&pg.super_pool)
        .await
        .expect("count inference calls");
    assert_eq!(calls, 0, "promotion records no inference_call");

    // The conveyor hosts no embedding either: neither table grew an embedding column.
    let embedding_columns: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM information_schema.columns
          WHERE table_schema = 'public'
            AND table_name IN ('lesson', 'governed_asset')
            AND column_name ILIKE '%embed%'",
    )
    .fetch_one(&pg.super_pool)
    .await
    .expect("inspect the columns");
    assert_eq!(embedding_columns, 0, "promotion stores no embedding");
    let with_embedding: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM governed_asset
          WHERE tenant_id = $1 AND (meta ? 'embedding' OR links ? 'embedding')",
    )
    .bind(tenant.as_uuid())
    .fetch_one(&pg.super_pool)
    .await
    .expect("inspect the source draft");
    assert_eq!(with_embedding, 0, "the source draft carries no embedding");

    running.shutdown().await;
}

// ── P3 — a bad run never becomes doctrine ────────────────────────────────────────────────

#[tokio::test]
async fn a_failed_run_records_a_lesson_that_is_not_doctrine() {
    let pg = support::Pg::fresh().await;
    let anchor = support::lesson::anchor(&pg).await;
    let tenant = anchor.seeded.tenant;
    let pins_before = support::lesson::pins(&pg, tenant).await;

    // The improvement loop's recording primitive: the run is provenance, not evidence. The row
    // is born `proposed` with zero independent refs, so no execution path can promote it.
    let mut tx = begin_scoped(&pg.owner, tenant).await.expect("scope");
    let row = lesson::record_execution_tx(
        &mut tx,
        tenant,
        NewExecutionLesson {
            run_id: anchor.run_a,
            card_id: Some(anchor.card_a),
            programme_id: Some(anchor.programme_id),
            statement: "The failed run taught that the retry budget is too small".to_owned(),
            recorded_by: Some(anchor.seeded.user_id),
            proposer_kind: Some("service".to_owned()),
            meta: json!({"trigger": "failed_run"}),
        },
    )
    .await
    .expect("record the failed run's lesson");
    tx.commit().await.expect("commit");

    assert_eq!(row.state, "proposed", "execution records a proposal only");
    assert_eq!(row.source, "execution");
    assert_eq!(row.independent_count, 0, "the run alone is not evidence");
    assert_eq!(row.evidence, json!([]));

    let pins_after = support::lesson::pins(&pg, tenant).await;
    assert_eq!(
        pins_before, pins_after,
        "every live capability_knowledge pin is unchanged"
    );
    let promoted: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM lesson WHERE tenant_id = $1 AND state = 'promoted'",
    )
    .bind(tenant.as_uuid())
    .fetch_one(&pg.super_pool)
    .await
    .expect("count promoted lessons");
    assert_eq!(promoted, 0, "execution never promotes a lesson");
}

/// A zero-ref execution lesson can be rejected but not approved through the action: approval
/// returns `422 lesson_evidence_insufficient` and leaves the row proposed with no source draft.
#[tokio::test]
async fn approving_a_zero_ref_execution_lesson_returns_insufficient_evidence() {
    let pg = support::Pg::fresh().await;
    let anchor = support::lesson::anchor(&pg).await;
    let tenant = anchor.seeded.tenant;
    let running = support::Running::start(&pg).await;
    let statement = "The failed run alone cannot become doctrine";

    let mut tx = begin_scoped(&pg.owner, tenant).await.expect("scope");
    let row = lesson::record_execution_tx(
        &mut tx,
        tenant,
        NewExecutionLesson {
            run_id: anchor.run_a,
            card_id: Some(anchor.card_a),
            programme_id: Some(anchor.programme_id),
            statement: statement.to_owned(),
            recorded_by: Some(anchor.seeded.user_id),
            proposer_kind: Some("service".to_owned()),
            meta: json!({"trigger": "failed_run"}),
        },
    )
    .await
    .expect("record the failed run's execution lesson");
    tx.commit().await.expect("commit");

    let (status, body) = running
        .invoke(
            "lessons.review",
            "dev:reviewer",
            json!({
                "lesson_id": row.id,
                "decision": "approve",
                "note": "the failed run is not independent evidence",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], "lesson_evidence_insufficient", "{body}");
    assert!(
        body["detail"]
            .as_str()
            .is_some_and(|detail| detail.contains("counted 0 independent evidence")),
        "the refusal reports the zero evidence count: {body}"
    );
    assert_eq!(
        lesson_state(&pg, tenant, row.id).await,
        "proposed",
        "the refused approval leaves the lesson proposed"
    );
    let key = format!("lesson/{}", row.id);
    let assets: i64 =
        sqlx::query_scalar("SELECT count(*) FROM governed_asset WHERE tenant_id = $1 AND key = $2")
            .bind(tenant.as_uuid())
            .bind(&key)
            .fetch_one(&pg.super_pool)
            .await
            .expect("count governed assets for the lesson");
    assert_eq!(assets, 0, "the refused approval writes no source draft");
    let sources: i64 =
        sqlx::query_scalar("SELECT count(*) FROM source WHERE tenant_id = $1 AND key = $2")
            .bind(tenant.as_uuid())
            .bind(&key)
            .fetch_one(&pg.super_pool)
            .await
            .expect("count sources for the lesson");
    assert_eq!(sources, 0, "the refused approval writes no lesson source");

    running.shutdown().await;
}

/// Legacy retro/execution rows with `fingerprint IS NULL` are still found by their statement,
/// so `lessons.propose` excludes, reopens and adopts them instead of inserting a duplicate.
#[tokio::test]
async fn legacy_rows_without_fingerprint_are_matched_by_statement_for_propose() {
    let pg = support::Pg::fresh().await;
    let anchor = support::lesson::anchor(&pg).await;
    let tenant = anchor.seeded.tenant;
    let running = support::Running::start(&pg).await;

    let excluded_statement = "A pre-fingerprint retro lesson that was excluded";
    let rejected_statement = "A pre-fingerprint retro lesson that was rejected";
    let execution_statement = "A pre-fingerprint execution lesson awaiting adoption";
    let (excluded_id, rejected_id, execution_id): (Uuid, Uuid, Uuid) = {
        let mut tx = begin_scoped(&pg.owner, tenant).await.expect("scope");
        let excluded: Uuid = sqlx::query_scalar(
            "INSERT INTO lesson (tenant_id, statement, evidence, independent_count, state, source) \
             VALUES ($1, $2, '[]'::jsonb, 0, 'proposed', 'retro') RETURNING id",
        )
        .bind(tenant.as_uuid())
        .bind(excluded_statement)
        .fetch_one(&mut *tx)
        .await
        .expect("seed a legacy excluded-to-be retro row");
        let rejected: Uuid = sqlx::query_scalar(
            "INSERT INTO lesson (tenant_id, statement, evidence, independent_count, state, source, \
                                 reviewed_by, reviewed_at) \
             VALUES ($1, $2, '[]'::jsonb, 0, 'rejected', 'retro', $3, now()) RETURNING id",
        )
        .bind(tenant.as_uuid())
        .bind(rejected_statement)
        .bind(anchor.seeded.user_id)
        .fetch_one(&mut *tx)
        .await
        .expect("seed a legacy rejected retro row");
        let execution: Uuid = sqlx::query_scalar(
            "INSERT INTO lesson (tenant_id, statement, evidence, independent_count, state, source) \
             VALUES ($1, $2, '[]'::jsonb, 0, 'proposed', 'execution') RETURNING id",
        )
        .bind(tenant.as_uuid())
        .bind(execution_statement)
        .fetch_one(&mut *tx)
        .await
        .expect("seed a legacy execution row");
        tx.commit().await.expect("commit");
        (excluded, rejected, execution)
    };

    let (status, body) = running
        .invoke(
            "memory.record_exclude",
            "dev:alice",
            json!({"record_id": excluded_id, "reason": "withdrawn legacy lesson"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");

    let evidence = json!([
        support::lesson::reference("card", anchor.card_a),
        support::lesson::reference("run", anchor.run_b),
    ]);
    let (status, body) = running
        .invoke(
            "lessons.propose",
            "dev:alice",
            json!({"statement": excluded_statement, "evidence": evidence.clone()}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "lesson_excluded", "{body}");

    let (status, body) = running
        .invoke(
            "lessons.propose",
            "dev:alice",
            json!({"statement": rejected_statement, "evidence": evidence.clone()}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(
        output_id(&body),
        rejected_id,
        "the legacy rejected row reopens in place"
    );
    assert_eq!(body["output"]["state"], "proposed", "{body}");
    assert_eq!(body["output"]["source"], "retro", "{body}");
    assert_eq!(body["output"]["independent_count"], 2, "{body}");

    let (status, body) = running
        .invoke(
            "lessons.propose",
            "dev:alice",
            json!({"statement": execution_statement, "evidence": evidence}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(
        output_id(&body),
        execution_id,
        "the legacy execution row is adopted in place"
    );
    assert_eq!(body["output"]["state"], "proposed", "{body}");
    assert_eq!(body["output"]["source"], "propose", "{body}");
    assert_eq!(body["output"]["independent_count"], 2, "{body}");
    assert_eq!(
        lesson_count(&pg, tenant).await,
        3,
        "no duplicate statement rows were inserted"
    );

    running.shutdown().await;
}

#[tokio::test]
async fn a_rejected_lesson_needs_new_independent_evidence() {
    let pg = support::Pg::fresh().await;
    let anchor = support::lesson::anchor(&pg).await;
    let tenant = anchor.seeded.tenant;
    let running = support::Running::start(&pg).await;

    let statement = "The batch step must retry on a transient tool error";
    let first = json!([
        support::lesson::reference("card", anchor.card_a),
        support::lesson::reference("run", anchor.run_a),
    ]);
    let (status, body) = running
        .invoke(
            "lessons.propose",
            "dev:alice",
            json!({"statement": statement, "evidence": first}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let id = output_id(&body);

    let (status, body) = running
        .invoke(
            "lessons.review",
            "dev:reviewer",
            json!({"lesson_id": id, "decision": "reject", "note": "not causal yet"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["state"], "rejected");

    // The identical proposal comes back with no new independent ref: the rejection stands.
    let (status, body) = running
        .invoke(
            "lessons.propose",
            "dev:alice",
            json!({"statement": statement, "evidence": first}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "lesson_rejected", "{body}");
    assert_eq!(lesson_state(&pg, tenant, id).await, "rejected");
    assert_eq!(
        lesson_count(&pg, tenant).await,
        1,
        "the re-proposal does not create a second row"
    );

    // One NEW independent ref reopens the same row.
    let (status, body) = running
        .invoke(
            "lessons.propose",
            "dev:alice",
            json!({
                "statement": statement,
                "evidence": [
                    support::lesson::reference("card", anchor.card_a),
                    support::lesson::reference("run", anchor.run_a),
                    support::lesson::reference("card", anchor.card_b),
                ],
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["state"], "proposed", "{body}");
    assert_eq!(body["output"]["independent_count"], 3, "{body}");
    assert_eq!(output_id(&body), id, "the same lesson row reopened");
    assert_eq!(lesson_count(&pg, tenant).await, 1);

    running.shutdown().await;
}

// ── P4 — a systemic lesson hands a kata candidate to the one kata path (LIFE.13) ────────────

/// @verify=LIFE.13
///
/// A lesson needs independent evidence. A systemic lesson's typed handover opens exactly one
/// `proposed` kata candidate through the same writer the retro close uses — a candidate, not the
/// six-Gets flow. The lesson stays in the one `lesson` table: no second lesson store exists.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_lesson_without_evidence_opens_a_kata_candidate() {
    let pg = support::Pg::fresh().await;
    let anchor = support::lesson::anchor(&pg).await;
    let spine = support::kata::spine(&pg, &anchor.seeded).await;
    let tenant = anchor.seeded.tenant;
    let running = support::Running::start(&pg).await;
    let handover = json!({
        "systemic": true,
        "kata_candidate": {
            "signature": "lesson-retry-budget",
            "title": "Widen the retry budget",
            "rationale": "the same gap recurred",
            "target_ref": {"kind": "procedure", "id": "retry"},
            "prediction": {"threshold": 0.5, "noise_band": 0.0},
            "job_binding_id": spine.binding_id.to_string(),
        }
    });

    // Evidence is required: the statement alone, even with a systemic handover, stores nothing.
    let (status, body) = running
        .invoke(
            "lessons.propose",
            "dev:alice",
            json!({
                "statement": "The retry budget is too small",
                "evidence": [],
                "meta": handover,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], "lesson_evidence_insufficient", "{body}");
    assert_eq!(
        lesson_count(&pg, tenant).await,
        0,
        "a lesson without evidence is refused"
    );

    // Two independent refs store the lesson; its handover opens one candidate.
    let (status, body) = running
        .invoke(
            "lessons.propose",
            "dev:alice",
            json!({
                "statement": "The retry budget is too small",
                "evidence": [
                    support::lesson::reference("card", anchor.card_a),
                    support::lesson::reference("run", anchor.run_a),
                ],
                "meta": handover,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    assert_eq!(body["output"]["source"], "propose", "{body}");

    let candidates: i64 =
        sqlx::query_scalar("SELECT count(*) FROM kata_candidate WHERE tenant_id = $1")
            .bind(tenant.as_uuid())
            .fetch_one(&pg.super_pool)
            .await
            .expect("count the candidates");
    assert_eq!(
        candidates, 1,
        "the systemic lesson opens exactly one kata candidate"
    );
    let katas: i64 = sqlx::query_scalar("SELECT count(*) FROM kata WHERE tenant_id = $1")
        .bind(tenant.as_uuid())
        .fetch_one(&pg.super_pool)
        .await
        .expect("count the katas");
    assert_eq!(katas, 1, "the candidate rides the one kata path");

    // One store: the row lives in `lesson`, and no second lesson table exists.
    assert_eq!(lesson_count(&pg, tenant).await, 1);
    let stores: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM information_schema.tables
          WHERE table_schema = 'public' AND table_name LIKE 'lesson%'",
    )
    .fetch_one(&pg.super_pool)
    .await
    .expect("count the lesson tables");
    assert_eq!(stores, 1, "there is exactly one lesson store");

    running.shutdown().await;
}

// ── MEM-8 — integrity of the lesson key, execution lessons, exclusions and the promotion
//    projection into the source read model ────────────────────────────────────────────────

#[tokio::test]
async fn two_proposals_without_a_finding_key_under_one_cadence_are_two_rows() {
    let pg = support::Pg::fresh().await;
    let anchor = support::lesson::anchor(&pg).await;
    let tenant = anchor.seeded.tenant;
    let running = support::Running::start(&pg).await;

    let evidence = json!([
        support::lesson::reference("card", anchor.card_a),
        support::lesson::reference("run", anchor.run_a),
    ]);
    let (status, body) = running
        .invoke(
            "lessons.propose",
            "dev:alice",
            json!({
                "statement": "The first lesson omits its finding key",
                "evidence": evidence.clone(),
                "cadence_id": anchor.cadence_id,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let first = output_id(&body);
    assert!(
        output(&body)["finding_key"].is_null(),
        "an omitted finding key stays absent: {body}"
    );
    assert_eq!(
        output(&body)["cadence_id"],
        anchor.cadence_id.to_string(),
        "the cadence context is echoed: {body}"
    );

    let (status, body) = running
        .invoke(
            "lessons.propose",
            "dev:alice",
            json!({
                "statement": "The second lesson also omits its finding key",
                "evidence": evidence.clone(),
                "cadence_id": anchor.cadence_id,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let second = output_id(&body);
    assert_ne!(first, second);
    assert_eq!(
        output(&body)["cadence_id"],
        anchor.cadence_id.to_string(),
        "the second keyless proposal echoes its cadence: {body}"
    );
    assert_eq!(
        lesson_count_for_cadence(&pg, tenant, anchor.cadence_id).await,
        2,
        "two keyless proposals under one cadence are two rows"
    );

    // A blank (not omitted) finding key follows the same semantics.
    let (status, body) = running
        .invoke(
            "lessons.propose",
            "dev:alice",
            json!({
                "statement": "A blank finding key does not collide either",
                "evidence": evidence,
                "cadence_id": anchor.cadence_id,
                "finding_key": "   ",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    assert!(
        output(&body)["finding_key"].is_null(),
        "a blank finding key stays null in the view: {body}"
    );
    assert_eq!(
        output(&body)["cadence_id"],
        anchor.cadence_id.to_string(),
        "the blank-key proposal echoes its cadence: {body}"
    );
    assert_eq!(
        lesson_count_for_cadence(&pg, tenant, anchor.cadence_id).await,
        3
    );

    running.shutdown().await;
}

#[tokio::test]
async fn duplicate_non_blank_finding_key_in_one_cadence_is_a_conflict() {
    let pg = support::Pg::fresh().await;
    let anchor = support::lesson::anchor(&pg).await;
    let tenant = anchor.seeded.tenant;
    let running = support::Running::start(&pg).await;

    let (status, body) = running
        .invoke(
            "lessons.propose",
            "dev:alice",
            json!({
                "statement": "The first lesson owns finding key F-1",
                "evidence": [
                    support::lesson::reference("card", anchor.card_a),
                    support::lesson::reference("run", anchor.run_a),
                ],
                "cadence_id": anchor.cadence_id,
                "finding_key": "F-1",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");

    let (status, body) = running
        .invoke(
            "lessons.propose",
            "dev:alice",
            json!({
                "statement": "A second lesson cannot reuse finding key F-1",
                "evidence": [
                    support::lesson::reference("card", anchor.card_b),
                    support::lesson::reference("run", anchor.run_b),
                ],
                "cadence_id": anchor.cadence_id,
                "finding_key": "F-1",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "conflict", "{body}");
    assert!(
        body["detail"]
            .as_str()
            .is_some_and(|detail| detail.contains("F-1")),
        "the refusal names the colliding key: {body}"
    );
    assert_eq!(
        lesson_count_for_cadence(&pg, tenant, anchor.cadence_id).await,
        1,
        "the duplicate writes no second row"
    );

    running.shutdown().await;
}

#[tokio::test]
async fn review_approval_projects_the_lesson_into_a_reviewed_source_passage() {
    let pg = support::Pg::fresh().await;
    let anchor = support::lesson::anchor(&pg).await;
    let tenant = anchor.seeded.tenant;
    let running = support::Running::start(&pg).await;
    let statement = "The deploy must verify the lease before starting work";

    let (status, body) = running
        .invoke(
            "lessons.propose",
            "dev:alice",
            json!({
                "statement": statement,
                "evidence": [
                    support::lesson::reference("card", anchor.card_a),
                    support::lesson::reference("run", anchor.run_b),
                ],
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let id = output_id(&body);

    let (status, body) = running
        .invoke(
            "lessons.review",
            "dev:reviewer",
            json!({"lesson_id": id, "decision": "approve", "note": "reviewed"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["state"], "promoted", "{body}");
    let asset_id = output(&body)["source_asset_id"]
        .as_str()
        .and_then(|raw| Uuid::parse_str(raw).ok())
        .unwrap_or_else(|| panic!("the governed asset id: {body}"));

    let key = format!("lesson/{id}");
    let source_id: Uuid =
        sqlx::query_scalar("SELECT id FROM source WHERE tenant_id = $1 AND key = $2")
            .bind(tenant.as_uuid())
            .bind(&key)
            .fetch_one(&pg.super_pool)
            .await
            .expect("the promoted lesson source");

    assert_lesson_source_projection(&running, source_id, &key, id, asset_id, statement).await;

    // Promotion writes no pack membership and no capability pin.
    let packed: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM source_pack_member WHERE tenant_id = $1 AND source_id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(source_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count pack memberships");
    assert_eq!(packed, 0, "promotion creates no pack membership");

    running.shutdown().await;
}

/// MEM-9: promoting an already-promoted lesson whose source projection is missing re-projects
/// the source row and its ordinal-0 reviewed passage without touching the lesson version; a
/// further promote with the projection intact neither bumps the source version nor duplicates.
#[tokio::test]
async fn promoting_an_already_promoted_lesson_backfills_a_missing_source_projection() {
    let pg = support::Pg::fresh().await;
    let anchor = support::lesson::anchor(&pg).await;
    let tenant = anchor.seeded.tenant;
    let running = support::Running::start(&pg).await;
    let statement = "A lost source projection is repaired by promoting the lesson again";

    let (status, body) = running
        .invoke(
            "lessons.propose",
            "dev:alice",
            json!({
                "statement": statement,
                "evidence": [
                    support::lesson::reference("card", anchor.card_a),
                    support::lesson::reference("run", anchor.run_b),
                ],
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let id = output_id(&body);

    let (status, body) = running
        .invoke(
            "lessons.review",
            "dev:reviewer",
            json!({"lesson_id": id, "decision": "approve", "note": "reviewed"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["state"], "promoted", "{body}");

    // Promote once more: the projection is already present, so this is an idempotent read.
    let (status, body) = running
        .invoke(
            "lessons.promote",
            "dev:reviewer",
            json!({"lesson_id": id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["state"], "promoted", "{body}");
    let key = format!("lesson/{id}");
    let source_id: Uuid =
        sqlx::query_scalar("SELECT id FROM source WHERE tenant_id = $1 AND key = $2")
            .bind(tenant.as_uuid())
            .bind(&key)
            .fetch_one(&pg.super_pool)
            .await
            .expect("the promoted lesson source");

    // Simulate a pre-MEM-9 promoted lesson: the source (and cascading passage) is gone.
    sqlx::query("DELETE FROM source WHERE tenant_id = $1 AND id = $2")
        .bind(tenant.as_uuid())
        .bind(source_id)
        .execute(&pg.super_pool)
        .await
        .expect("delete the source projection");
    let passages: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM source_passage WHERE tenant_id = $1 AND source_id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(source_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count passages");
    assert_eq!(passages, 0, "deleting the source cascades its passages");
    let version_before: i64 =
        sqlx::query_scalar("SELECT version FROM lesson WHERE tenant_id = $1 AND id = $2")
            .bind(tenant.as_uuid())
            .bind(id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("lesson version");

    let (status, body) = running
        .invoke(
            "lessons.promote",
            "dev:reviewer",
            json!({"lesson_id": id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["state"], "promoted", "{body}");

    let version_after: i64 =
        sqlx::query_scalar("SELECT version FROM lesson WHERE tenant_id = $1 AND id = $2")
            .bind(tenant.as_uuid())
            .bind(id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("lesson version");
    assert_eq!(
        version_after, version_before,
        "the repair call leaves the lesson version unchanged"
    );
    let repaired_source_id: Uuid =
        sqlx::query_scalar("SELECT id FROM source WHERE tenant_id = $1 AND key = $2")
            .bind(tenant.as_uuid())
            .bind(&key)
            .fetch_one(&pg.super_pool)
            .await
            .expect("the repaired source");
    let repaired: (i32, String, String, String, bool) = sqlx::query_as(
        "SELECT ordinal, content, extract_state, review_state, enabled
           FROM source_passage WHERE tenant_id = $1 AND source_id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(repaired_source_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the repaired passage");
    assert_eq!(repaired.0, 0);
    assert_eq!(repaired.1, statement);
    assert_eq!(repaired.2, "extracted");
    assert_eq!(repaired.3, "reviewed");
    assert!(repaired.4, "the repaired passage is enabled");
    let source_version: i64 =
        sqlx::query_scalar("SELECT version FROM source WHERE tenant_id = $1 AND id = $2")
            .bind(tenant.as_uuid())
            .bind(repaired_source_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("source version");

    // The re-projected lesson source is readable through `sources.get`.
    let (status, body) = running
        .invoke(
            "sources.get",
            "dev:alice",
            json!({"id": repaired_source_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let source = output(&body);
    assert_eq!(source["kind"], "lesson", "{source}");
    assert_eq!(source["key"], key, "{source}");
    let passages = source["passages"].as_array().expect("passages");
    assert_eq!(passages.len(), 1, "{source}");
    assert_eq!(passages[0]["ordinal"], 0, "{source}");
    assert_eq!(passages[0]["content"], statement, "{source}");
    assert_eq!(passages[0]["review_state"], "reviewed", "{source}");
    assert_eq!(passages[0]["enabled"], true, "{source}");
    let recorded_asset: Option<Uuid> =
        sqlx::query_scalar("SELECT promoted_asset_id FROM lesson WHERE tenant_id = $1 AND id = $2")
            .bind(tenant.as_uuid())
            .bind(id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("the lesson's recorded governed asset");
    let recorded_asset = recorded_asset.expect("promoted lesson records its governed asset");
    let asset_count: i64 =
        sqlx::query_scalar("SELECT count(*) FROM governed_asset WHERE tenant_id = $1 AND key = $2")
            .bind(tenant.as_uuid())
            .bind(&key)
            .fetch_one(&pg.super_pool)
            .await
            .expect("count governed assets for the lesson");
    assert_eq!(asset_count, 1, "exactly one governed asset for the lesson");
    assert_eq!(
        source["origin"]["governed_asset_id"],
        recorded_asset.to_string(),
        "the repaired source names the lesson's recorded governed asset: {source}"
    );

    // A second promote with the projection now present is a no-op: no source version bump and
    // no duplicate passage.
    let (status, body) = running
        .invoke(
            "lessons.promote",
            "dev:reviewer",
            json!({"lesson_id": id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let source_version_after: i64 =
        sqlx::query_scalar("SELECT version FROM source WHERE tenant_id = $1 AND id = $2")
            .bind(tenant.as_uuid())
            .bind(repaired_source_id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("source version");
    assert_eq!(
        source_version_after, source_version,
        "a second promote with the projection intact bumps no source version"
    );
    let passages_after: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM source_passage WHERE tenant_id = $1 AND source_id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(repaired_source_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count passages");
    assert_eq!(passages_after, 1, "no duplicate passage is created");

    running.shutdown().await;
}

/// `lessons.promote` is the action that projects a reviewed lesson into the source chain: a
/// reviewed lesson with two independent refs becomes a promoted lesson, a governed asset, a
/// `source` row and a reviewed ordinal-0 passage readable through `sources.get`.
#[tokio::test]
async fn lessons_promote_action_projects_a_reviewed_lesson_into_the_source_chain() {
    let pg = support::Pg::fresh().await;
    let anchor = support::lesson::anchor(&pg).await;
    let tenant = anchor.seeded.tenant;
    let running = support::Running::start(&pg).await;
    let statement = "A reviewed lesson promoted through the action projects a source passage";

    let (status, body) = running
        .invoke(
            "lessons.propose",
            "dev:alice",
            json!({
                "statement": statement,
                "evidence": [
                    support::lesson::reference("card", anchor.card_a),
                    support::lesson::reference("run", anchor.run_b),
                ],
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    assert_eq!(body["output"]["independent_count"], 2, "{body}");
    let id = output_id(&body);

    // Put the lesson in the reviewed state `lessons.promote` requires (review approval promotes
    // in the same act, so a reviewed-not-yet-promoted row is seeded here).
    let reviewer_id = support::reviewer_id(&pg).await;
    let mut tx = begin_scoped(&pg.runtime, tenant).await.expect("scope");
    sqlx::query(
        "UPDATE lesson SET state = 'reviewed', reviewed_by = $3, reviewed_at = now()
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(id)
    .bind(reviewer_id)
    .execute(&mut *tx)
    .await
    .expect("mark lesson reviewed");
    tx.commit().await.expect("commit");

    let (status, body) = running
        .invoke(
            "lessons.promote",
            "dev:reviewer",
            json!({"lesson_id": id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["state"], "promoted", "{body}");
    let asset_id = output(&body)["source_asset_id"]
        .as_str()
        .and_then(|raw| Uuid::parse_str(raw).ok())
        .unwrap_or_else(|| panic!("the governed asset id: {body}"));

    let key = format!("lesson/{id}");
    let source_id: Uuid =
        sqlx::query_scalar("SELECT id FROM source WHERE tenant_id = $1 AND key = $2")
            .bind(tenant.as_uuid())
            .bind(&key)
            .fetch_one(&pg.super_pool)
            .await
            .expect("the promoted lesson source");

    assert_lesson_source_projection(&running, source_id, &key, id, asset_id, statement).await;

    running.shutdown().await;
}

/// `lessons.promote` repairs a stale source projection in place: a passage whose content,
/// enabled flag and review state went stale is re-projected to the lesson statement, enabled and
/// reviewed with no duplicate passage, while the lesson row's version stays unchanged.
#[tokio::test]
async fn lessons_promote_action_repairs_a_stale_passage() {
    let pg = support::Pg::fresh().await;
    let anchor = support::lesson::anchor(&pg).await;
    let tenant = anchor.seeded.tenant;
    let running = support::Running::start(&pg).await;
    let statement = "A stale lesson passage is repaired by the promote action";

    let (status, body) = running
        .invoke(
            "lessons.propose",
            "dev:alice",
            json!({
                "statement": statement,
                "evidence": [
                    support::lesson::reference("card", anchor.card_a),
                    support::lesson::reference("run", anchor.run_b),
                ],
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let id = output_id(&body);

    let (status, body) = running
        .invoke(
            "lessons.review",
            "dev:reviewer",
            json!({"lesson_id": id, "decision": "approve", "note": "reviewed"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["state"], "promoted", "{body}");

    let key = format!("lesson/{id}");
    let source_id: Uuid =
        sqlx::query_scalar("SELECT id FROM source WHERE tenant_id = $1 AND key = $2")
            .bind(tenant.as_uuid())
            .bind(&key)
            .fetch_one(&pg.super_pool)
            .await
            .expect("the promoted lesson source");

    sqlx::query(
        "UPDATE source_passage SET content = 'stale', enabled = false, review_state = 'unreviewed'
          WHERE tenant_id = $1 AND source_id = $2 AND ordinal = 0",
    )
    .bind(tenant.as_uuid())
    .bind(source_id)
    .execute(&pg.super_pool)
    .await
    .expect("make the projection stale");

    let version_before: i64 =
        sqlx::query_scalar("SELECT version FROM lesson WHERE tenant_id = $1 AND id = $2")
            .bind(tenant.as_uuid())
            .bind(id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("lesson version");

    let (status, body) = running
        .invoke(
            "lessons.promote",
            "dev:reviewer",
            json!({"lesson_id": id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["state"], "promoted", "{body}");

    let version_after: i64 =
        sqlx::query_scalar("SELECT version FROM lesson WHERE tenant_id = $1 AND id = $2")
            .bind(tenant.as_uuid())
            .bind(id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("lesson version");
    assert_eq!(
        version_after, version_before,
        "the repair call leaves the lesson version unchanged"
    );
    let passages: Vec<(i32, String, String, bool)> = sqlx::query_as(
        "SELECT ordinal, content, review_state, enabled
           FROM source_passage
          WHERE tenant_id = $1 AND source_id = $2
          ORDER BY ordinal",
    )
    .bind(tenant.as_uuid())
    .bind(source_id)
    .fetch_all(&pg.super_pool)
    .await
    .expect("the repaired passages");
    assert_eq!(
        passages,
        vec![(0, statement.to_owned(), "reviewed".to_owned(), true)],
        "one repaired enable-reviewed passage carries the lesson statement"
    );
    let recorded_asset: Option<Uuid> =
        sqlx::query_scalar("SELECT promoted_asset_id FROM lesson WHERE tenant_id = $1 AND id = $2")
            .bind(tenant.as_uuid())
            .bind(id)
            .fetch_one(&pg.super_pool)
            .await
            .expect("the lesson's recorded governed asset");
    let recorded_asset = recorded_asset.expect("promoted lesson records its governed asset");
    let asset_count: i64 =
        sqlx::query_scalar("SELECT count(*) FROM governed_asset WHERE tenant_id = $1 AND key = $2")
            .bind(tenant.as_uuid())
            .bind(&key)
            .fetch_one(&pg.super_pool)
            .await
            .expect("count governed assets for the lesson");
    assert_eq!(
        asset_count, 1,
        "the repair creates no second governed asset"
    );
    let (status, body) = running
        .invoke(
            "sources.get",
            "dev:alice",
            json!({"id": source_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let source = output(&body);
    assert_eq!(
        source["origin"]["governed_asset_id"],
        recorded_asset.to_string(),
        "the repaired source names the lesson's recorded governed asset: {source}"
    );

    running.shutdown().await;
}

/// A promoted lesson's source and lesson are invisible to a second tenant: both `sources.get`
/// and `lessons.get` answer 404 for the other tenant.
#[tokio::test]
async fn promoted_lesson_source_is_invisible_to_a_second_tenant() {
    let pg = support::Pg::fresh().await;
    let anchor = support::lesson::anchor(&pg).await;
    let tenant = anchor.seeded.tenant;
    let running = support::Running::start(&pg).await;
    let statement = "A promoted lesson must stay inside its own tenant";

    let (status, body) = running
        .invoke(
            "lessons.propose",
            "dev:alice",
            json!({
                "statement": statement,
                "evidence": [
                    support::lesson::reference("card", anchor.card_a),
                    support::lesson::reference("run", anchor.run_b),
                ],
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let id = output_id(&body);
    let (status, body) = running
        .invoke(
            "lessons.review",
            "dev:reviewer",
            json!({"lesson_id": id, "decision": "approve", "note": "reviewed"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["state"], "promoted", "{body}");

    let key = format!("lesson/{id}");
    let source_id: Uuid =
        sqlx::query_scalar("SELECT id FROM source WHERE tenant_id = $1 AND key = $2")
            .bind(tenant.as_uuid())
            .bind(&key)
            .fetch_one(&pg.super_pool)
            .await
            .expect("the promoted lesson source");

    // Control: the owning tenant reads both.
    let (status, body) = running
        .invoke(
            "sources.get",
            "dev:alice",
            json!({"id": source_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["key"], key, "{body}");
    let (status, body) = running
        .invoke(
            "lessons.get",
            "dev:alice",
            json!({"lesson_id": id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(output(&body)["id"], id.to_string(), "{body}");

    let _other = support::seed(&pg, "dev-b", "bob", "Bob").await;
    let (status, body) = running
        .invoke(
            "sources.get",
            "dev:bob",
            json!({"id": source_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(
        status, 404,
        "a second tenant must not read the source: {body}"
    );
    let (status, body) = running
        .invoke(
            "lessons.get",
            "dev:bob",
            json!({"lesson_id": id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(
        status, 404,
        "a second tenant must not read the lesson: {body}"
    );

    running.shutdown().await;
}

#[tokio::test]
async fn an_excluded_lesson_is_hidden_and_cannot_be_reviewed_or_promoted() {
    let pg = support::Pg::fresh().await;
    let anchor = support::lesson::anchor(&pg).await;
    let tenant = anchor.seeded.tenant;
    let running = support::Running::start(&pg).await;

    let (status, body) = running
        .invoke(
            "lessons.propose",
            "dev:alice",
            json!({
                "statement": "A lesson that will be excluded",
                "evidence": [
                    support::lesson::reference("card", anchor.card_a),
                    support::lesson::reference("run", anchor.run_a),
                ],
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let id = output_id(&body);

    let (status, body) = running
        .invoke(
            "memory.record_exclude",
            "dev:alice",
            json!({"record_id": id, "reason": "superseded by a better lesson"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");

    let (status, body) = running
        .invoke(
            "lessons.list",
            "dev:alice",
            json!({"limit": 10}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let items = output(&body)["items"].as_array().expect("items");
    assert!(
        items.iter().all(|item| item["id"] != id.to_string()),
        "an excluded lesson is omitted from the list: {body}"
    );

    let (status, body) = running
        .invoke(
            "lessons.get",
            "dev:alice",
            json!({"lesson_id": id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 404, "{body}");
    assert_eq!(body["type"], "lesson_not_found", "{body}");

    let (status, body) = running
        .invoke(
            "lessons.review",
            "dev:reviewer",
            json!({"lesson_id": id, "decision": "approve"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "lesson_excluded", "{body}");
    assert_eq!(lesson_state(&pg, tenant, id).await, "proposed");

    // A reviewed lesson that is then excluded still cannot be promoted.
    let reviewed_id: Uuid = sqlx::query_scalar(
        "INSERT INTO lesson
             (tenant_id, statement, evidence, independent_count, state, source, reviewed_by,
              reviewed_at)
         VALUES ($1, 'A reviewed lesson that was later excluded', $2, 2, 'reviewed', 'propose',
                 $3, now())
         RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(json!([
        {"kind": "card", "id": Uuid::now_v7()},
        {"kind": "run", "id": Uuid::now_v7()},
    ]))
    .bind(anchor.seeded.user_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("a reviewed lesson");
    let (status, body) = running
        .invoke(
            "memory.record_exclude",
            "dev:alice",
            json!({"record_id": reviewed_id, "reason": "withdrawn from doctrine"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let (status, body) = running
        .invoke(
            "lessons.promote",
            "dev:reviewer",
            json!({"lesson_id": reviewed_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "lesson_excluded", "{body}");
    assert_eq!(lesson_state(&pg, tenant, reviewed_id).await, "reviewed");
    let sources: i64 =
        sqlx::query_scalar("SELECT count(*) FROM source WHERE tenant_id = $1 AND key = $2")
            .bind(tenant.as_uuid())
            .bind(format!("lesson/{reviewed_id}"))
            .fetch_one(&pg.super_pool)
            .await
            .expect("count sources");
    assert_eq!(sources, 0, "a refused promotion writes no source");
    let jobs: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM job WHERE tenant_id = $1 AND kind = 'memory.consolidate'",
    )
    .bind(tenant.as_uuid())
    .fetch_one(&pg.super_pool)
    .await
    .expect("count memory.consolidate jobs");
    assert_eq!(
        jobs, 0,
        "a lesson exclusion enqueues no memory.consolidate job"
    );

    running.shutdown().await;
}

/// `programme_lessons.list` omits a lesson excluded through the memory exclusion path while
/// keeping the programme's other lesson.
#[tokio::test]
async fn programme_lessons_list_hides_an_excluded_lesson() {
    let pg = support::Pg::fresh().await;
    let anchor = support::lesson::anchor(&pg).await;
    let running = support::Running::start(&pg).await;

    let mut ids = Vec::new();
    for (finding_key, statement) in [
        ("F-1", "A lesson that stays in the programme register"),
        (
            "F-2",
            "A lesson that will be excluded from the programme register",
        ),
    ] {
        let (status, body) = running
            .invoke(
                "programme_lessons.propose",
                "dev:alice",
                json!({
                    "programme_id": anchor.programme_id,
                    "cadence_id": anchor.cadence_id,
                    "finding_key": finding_key,
                    "statement": statement,
                    "evidence": [
                        support::lesson::reference("card", anchor.card_a),
                        support::lesson::reference("run", anchor.run_b),
                    ],
                }),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 201, "{body}");
        ids.push(output_id(&body));
    }
    let (kept_id, excluded_id) = (ids[0], ids[1]);

    let (status, body) = running
        .invoke(
            "memory.record_exclude",
            "dev:alice",
            json!({
                "record_id": excluded_id,
                "reason": "withdrawn from the programme register"
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");

    let (status, body) = running
        .invoke(
            "programme_lessons.list",
            "dev:alice",
            json!({"programme_id": anchor.programme_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    let items = output(&body)["items"].as_array().expect("items");
    assert!(
        items
            .iter()
            .all(|item| item["id"] != excluded_id.to_string()),
        "the excluded lesson is absent from programme_lessons.list: {body}"
    );
    assert!(
        items.iter().any(|item| item["id"] == kept_id.to_string()),
        "the other lesson remains in programme_lessons.list: {body}"
    );

    running.shutdown().await;
}

#[tokio::test]
async fn record_execution_proposes_once_for_failed_root_runs() {
    let pg = support::Pg::fresh().await;
    let anchor = support::lesson::anchor(&pg).await;
    let tenant = anchor.seeded.tenant;
    let statement = "The failed run taught that the retry budget is too small";

    let mut tx = begin_scoped(&pg.owner, tenant).await.expect("scope");
    let row = lesson::record_execution_tx(
        &mut tx,
        tenant,
        NewExecutionLesson {
            run_id: anchor.run_a,
            card_id: Some(anchor.card_a),
            programme_id: Some(anchor.programme_id),
            statement: statement.to_owned(),
            recorded_by: Some(anchor.seeded.user_id),
            proposer_kind: Some("service".to_owned()),
            meta: json!({"trigger": "failed_run"}),
        },
    )
    .await
    .expect("record the failed run's lesson");
    tx.commit().await.expect("commit");

    assert_eq!(row.state, "proposed");
    assert_eq!(row.source, "execution");
    assert_eq!(row.independent_count, 0);
    assert_eq!(row.evidence, json!([]));
    let expected_fingerprint = lesson::statement_fingerprint(statement);
    assert_eq!(
        row.fingerprint.as_deref(),
        Some(expected_fingerprint.as_str()),
        "the execution lesson carries the statement fingerprint"
    );
    assert_eq!(row.meta["run_id"], anchor.run_a.to_string());
    assert_eq!(row.meta["card_id"], anchor.card_a.to_string());
    assert_eq!(row.meta["trigger"], "failed_run");

    // A second recording of the same statement (from the same or another failed run) returns
    // the existing proposal rather than creating a second row.
    for run_id in [anchor.run_a, anchor.run_b] {
        let mut tx = begin_scoped(&pg.owner, tenant).await.expect("scope");
        let again = lesson::record_execution_tx(
            &mut tx,
            tenant,
            NewExecutionLesson {
                run_id,
                card_id: None,
                programme_id: None,
                statement: statement.to_owned(),
                recorded_by: None,
                proposer_kind: Some("service".to_owned()),
                meta: json!({}),
            },
        )
        .await
        .expect("replay the execution lesson");
        tx.commit().await.expect("commit");
        assert_eq!(again.id, row.id, "the same statement is one lesson row");
    }
    let rows: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM lesson WHERE tenant_id = $1 AND source = 'execution'",
    )
    .bind(tenant.as_uuid())
    .fetch_one(&pg.super_pool)
    .await
    .expect("count execution lessons");
    assert_eq!(rows, 1, "recording is idempotent");

    // A run that did not fail records no lesson.
    let project_id: Uuid = sqlx::query_scalar("SELECT project_id FROM run WHERE id = $1")
        .bind(anchor.run_a)
        .fetch_one(&pg.super_pool)
        .await
        .expect("the run's project");
    let succeeded: Uuid = sqlx::query_scalar(
        "INSERT INTO run (tenant_id, card_id, project_id, status)
         VALUES ($1, $2, $3, 'succeeded') RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(anchor.card_a)
    .bind(project_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("a succeeded run");
    let mut tx = begin_scoped(&pg.owner, tenant).await.expect("scope");
    let refused = lesson::record_execution_tx(
        &mut tx,
        tenant,
        NewExecutionLesson {
            run_id: succeeded,
            card_id: Some(anchor.card_a),
            programme_id: None,
            statement: "A succeeded run has no failure lesson".to_owned(),
            recorded_by: None,
            proposer_kind: None,
            meta: json!({}),
        },
    )
    .await;
    tx.rollback().await.expect("rollback");
    assert!(
        matches!(refused, Err(LessonStoreError::RunNotFailed { .. })),
        "a non-failed run is refused: {refused:?}"
    );

    let promoted: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM lesson WHERE tenant_id = $1 AND state <> 'proposed'",
    )
    .bind(tenant.as_uuid())
    .fetch_one(&pg.super_pool)
    .await
    .expect("count non-proposed lessons");
    assert_eq!(promoted, 0, "execution never reviews or promotes a lesson");
}

#[tokio::test]
async fn record_execution_has_lesson_parity_for_default_statement_and_kata() {
    let pg = support::Pg::fresh().await;
    let anchor = support::lesson::anchor(&pg).await;
    let spine = support::kata::spine(&pg, &anchor.seeded).await;
    let tenant = anchor.seeded.tenant;

    // A blank statement gets a readable default; the lesson is still a proposal only.
    let mut tx = begin_scoped(&pg.owner, tenant).await.expect("scope");
    let row = lesson::record_execution_tx(
        &mut tx,
        tenant,
        NewExecutionLesson {
            run_id: anchor.run_a,
            card_id: None,
            programme_id: None,
            statement: "   ".to_owned(),
            recorded_by: None,
            proposer_kind: Some("service".to_owned()),
            meta: json!({"trigger": "failed_run"}),
        },
    )
    .await
    .expect("a failed run without a statement still proposes a lesson");
    tx.commit().await.expect("commit");
    assert!(
        row.statement.contains(&anchor.run_a.to_string()) && row.statement.contains("tool_error"),
        "the default statement names the run and its error class: {}",
        row.statement
    );
    assert_eq!(row.state, "proposed");

    // A systemic handover on the execution path opens the kata candidate, exactly as a proposal.
    let handover = json!({
        "systemic": true,
        "kata_candidate": {
            "signature": "execution-retry-budget",
            "title": "Widen the retry budget",
            "rationale": "the failed run recurred",
            "target_ref": {"kind": "procedure", "id": "retry"},
            "prediction": {"threshold": 0.5, "noise_band": 0.0},
            "job_binding_id": spine.binding_id.to_string(),
        }
    });
    let mut tx = begin_scoped(&pg.owner, tenant).await.expect("scope");
    lesson::record_execution_tx(
        &mut tx,
        tenant,
        NewExecutionLesson {
            run_id: anchor.run_b,
            card_id: None,
            programme_id: None,
            statement: "The retry budget caused the tool error".to_owned(),
            recorded_by: None,
            proposer_kind: Some("service".to_owned()),
            meta: handover,
        },
    )
    .await
    .expect("record the systemic execution lesson");
    tx.commit().await.expect("commit");

    let candidates: i64 =
        sqlx::query_scalar("SELECT count(*) FROM kata_candidate WHERE tenant_id = $1")
            .bind(tenant.as_uuid())
            .fetch_one(&pg.super_pool)
            .await
            .expect("count the candidates");
    assert_eq!(
        candidates, 1,
        "the systemic execution lesson opens exactly one kata candidate"
    );
    let katas: i64 = sqlx::query_scalar("SELECT count(*) FROM kata WHERE tenant_id = $1")
        .bind(tenant.as_uuid())
        .fetch_one(&pg.super_pool)
        .await
        .expect("count the katas");
    assert_eq!(katas, 1, "the candidate rides the one kata path");
}

/// MEDIUM (round 4): a human `lessons.propose` whose statement matches a zero-ref execution
/// lesson adopts that row — it becomes a `propose` proposal with the resolved independent
/// evidence and the proposer, then a different human can approve it and promote it. Proposing
/// the same statement again after adoption still conflicts with `409 lesson_exists`.
#[tokio::test]
async fn proposing_the_statement_of_an_execution_lesson_adopts_and_reopens_review() {
    let pg = support::Pg::fresh().await;
    let anchor = support::lesson::anchor(&pg).await;
    let tenant = anchor.seeded.tenant;
    let running = support::Running::start(&pg).await;
    let statement = "The failed run taught that the retry budget is too small";

    let mut tx = begin_scoped(&pg.owner, tenant).await.expect("scope");
    let recorded = lesson::record_execution_tx(
        &mut tx,
        tenant,
        NewExecutionLesson {
            run_id: anchor.run_a,
            card_id: Some(anchor.card_a),
            programme_id: Some(anchor.programme_id),
            statement: statement.to_owned(),
            recorded_by: Some(anchor.seeded.user_id),
            proposer_kind: Some("service".to_owned()),
            meta: json!({"trigger": "failed_run"}),
        },
    )
    .await
    .expect("record the failed run's execution lesson");
    tx.commit().await.expect("commit");
    assert_eq!(recorded.source, "execution");
    assert_eq!(recorded.state, "proposed");
    assert_eq!(recorded.independent_count, 0);
    assert_eq!(recorded.evidence, json!([]));

    let evidence = json!([
        support::lesson::reference("card", anchor.card_a),
        support::lesson::reference("run", anchor.run_b),
    ]);
    let (status, body) = running
        .invoke(
            "lessons.propose",
            "dev:alice",
            json!({"statement": statement, "evidence": evidence.clone()}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(
        output_id(&body),
        recorded.id,
        "the execution lesson row is adopted in place"
    );
    assert_eq!(body["output"]["source"], "propose", "{body}");
    assert_eq!(body["output"]["state"], "proposed", "{body}");
    assert_eq!(body["output"]["independent_count"], 2, "{body}");
    assert_eq!(body["output"]["proposer_kind"], "user", "{body}");
    assert_eq!(
        body["output"]["evidence"]
            .as_array()
            .map(Vec::len)
            .unwrap_or_default(),
        2,
        "the adopted row carries the two resolved refs: {body}"
    );
    assert_eq!(lesson_count(&pg, tenant).await, 1);

    // A different human approves the adopted proposal: approval promotes it.
    let (status, body) = running
        .invoke(
            "lessons.review",
            "dev:reviewer",
            json!({
                "lesson_id": recorded.id,
                "decision": "approve",
                "note": "adopted with two independent refs",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["state"], "promoted", "{body}");
    assert_eq!(lesson_state(&pg, tenant, recorded.id).await, "promoted");

    // Control: proposing the same statement again after adoption still conflicts.
    let (status, body) = running
        .invoke(
            "lessons.propose",
            "dev:alice",
            json!({"statement": statement, "evidence": evidence}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "lesson_exists", "{body}");
    assert_eq!(
        lesson_count(&pg, tenant).await,
        1,
        "the duplicate proposal stores no second row"
    );

    running.shutdown().await;
}

/// A rejected execution lesson is reopened by `lessons.propose` with two independent refs: the
/// same row becomes a `propose` proposal and a person can then approve it.
#[tokio::test]
async fn a_rejected_execution_lesson_is_reopened_by_propose() {
    let pg = support::Pg::fresh().await;
    let anchor = support::lesson::anchor(&pg).await;
    let tenant = anchor.seeded.tenant;
    let running = support::Running::start(&pg).await;
    let statement = "The failed run taught that the retry budget is too small";

    let mut tx = begin_scoped(&pg.owner, tenant).await.expect("scope");
    let recorded = lesson::record_execution_tx(
        &mut tx,
        tenant,
        NewExecutionLesson {
            run_id: anchor.run_a,
            card_id: Some(anchor.card_a),
            programme_id: Some(anchor.programme_id),
            statement: statement.to_owned(),
            recorded_by: Some(anchor.seeded.user_id),
            proposer_kind: Some("service".to_owned()),
            meta: json!({"trigger": "failed_run"}),
        },
    )
    .await
    .expect("record the failed run's execution lesson");
    tx.commit().await.expect("commit");
    assert_eq!(recorded.source, "execution");
    assert_eq!(recorded.state, "proposed");

    let (status, body) = running
        .invoke(
            "lessons.review",
            "dev:reviewer",
            json!({
                "lesson_id": recorded.id,
                "decision": "reject",
                "note": "no independent evidence yet",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["state"], "rejected", "{body}");
    assert_eq!(lesson_state(&pg, tenant, recorded.id).await, "rejected");

    let (status, body) = running
        .invoke(
            "lessons.propose",
            "dev:alice",
            json!({
                "statement": statement,
                "evidence": [
                    support::lesson::reference("card", anchor.card_a),
                    support::lesson::reference("run", anchor.run_b),
                ],
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(
        output_id(&body),
        recorded.id,
        "the rejected execution lesson reopens in place"
    );
    assert_eq!(body["output"]["state"], "proposed", "{body}");
    assert_eq!(body["output"]["source"], "propose", "{body}");
    assert_eq!(body["output"]["independent_count"], 2, "{body}");
    assert_eq!(lesson_count(&pg, tenant).await, 1);

    let (status, body) = running
        .invoke(
            "lessons.review",
            "dev:reviewer",
            json!({
                "lesson_id": recorded.id,
                "decision": "approve",
                "note": "two independent refs",
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["state"], "promoted", "{body}");

    running.shutdown().await;
}

/// An excluded execution lesson cannot be adopted or re-proposed, whether it is still `proposed`
/// or was `rejected`; the refusal is `409 lesson_excluded` and the row is unchanged.
#[tokio::test]
async fn an_excluded_execution_lesson_cannot_be_adopted_or_reproposed() {
    let pg = support::Pg::fresh().await;
    let anchor = support::lesson::anchor(&pg).await;
    let tenant = anchor.seeded.tenant;
    let running = support::Running::start(&pg).await;

    let proposed_statement = "The failed run taught that the cache is stale";
    let mut tx = begin_scoped(&pg.owner, tenant).await.expect("scope");
    let proposed = lesson::record_execution_tx(
        &mut tx,
        tenant,
        NewExecutionLesson {
            run_id: anchor.run_a,
            card_id: Some(anchor.card_a),
            programme_id: Some(anchor.programme_id),
            statement: proposed_statement.to_owned(),
            recorded_by: Some(anchor.seeded.user_id),
            proposer_kind: Some("service".to_owned()),
            meta: json!({"trigger": "failed_run"}),
        },
    )
    .await
    .expect("record the proposed execution lesson");
    let rejected_statement = "The failed run taught that the queue is misrouted";
    let rejected = lesson::record_execution_tx(
        &mut tx,
        tenant,
        NewExecutionLesson {
            run_id: anchor.run_b,
            card_id: Some(anchor.card_b),
            programme_id: Some(anchor.programme_id),
            statement: rejected_statement.to_owned(),
            recorded_by: Some(anchor.seeded.user_id),
            proposer_kind: Some("service".to_owned()),
            meta: json!({"trigger": "failed_run"}),
        },
    )
    .await
    .expect("record the second execution lesson");
    tx.commit().await.expect("commit");

    let (status, body) = running
        .invoke(
            "lessons.review",
            "dev:reviewer",
            json!({"lesson_id": rejected.id, "decision": "reject", "note": "zero refs"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["state"], "rejected", "{body}");

    for (id, reason) in [
        (proposed.id, "withdrawn proposed execution lesson"),
        (rejected.id, "withdrawn rejected execution lesson"),
    ] {
        let (status, body) = running
            .invoke(
                "memory.record_exclude",
                "dev:alice",
                json!({"record_id": id, "reason": reason}),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 201, "{body}");
    }

    let evidence = json!([
        support::lesson::reference("card", anchor.card_a),
        support::lesson::reference("run", anchor.run_b),
    ]);
    for statement in [proposed_statement, rejected_statement] {
        let (status, body) = running
            .invoke(
                "lessons.propose",
                "dev:alice",
                json!({"statement": statement, "evidence": evidence.clone()}),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 409, "{body}");
        assert_eq!(body["type"], "lesson_excluded", "{body}");

        // The excluded check runs before evidence resolution/counting: an empty evidence list
        // must be refused as 409 lesson_excluded, not 422 lesson_evidence_insufficient.
        let (status, body) = running
            .invoke(
                "lessons.propose",
                "dev:alice",
                json!({"statement": statement, "evidence": []}),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 409, "{body}");
        assert_eq!(body["type"], "lesson_excluded", "{body}");
    }

    let proposed_row: (String, String, i32, Value) = sqlx::query_as(
        "SELECT state, source, independent_count, evidence FROM lesson
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(proposed.id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the proposed execution lesson");
    assert_eq!(proposed_row.0, "proposed");
    assert_eq!(proposed_row.1, "execution");
    assert_eq!(proposed_row.2, 0);
    assert_eq!(proposed_row.3, json!([]));
    let rejected_row: (String, String, i32, Value) = sqlx::query_as(
        "SELECT state, source, independent_count, evidence FROM lesson
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(rejected.id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the rejected execution lesson");
    assert_eq!(rejected_row.0, "rejected");
    assert_eq!(rejected_row.1, "execution");
    assert_eq!(rejected_row.2, 0);
    assert_eq!(rejected_row.3, json!([]));
    assert_eq!(lesson_count(&pg, tenant).await, 2);

    running.shutdown().await;
}

/// A retro lesson carries the statement fingerprint too, so `lessons.propose` sees it across
/// sources: an excluded retro row refuses re-proposal (`409 lesson_excluded`) and a rejected
/// retro row reopens with new independent evidence while keeping `source = "retro"`.
#[tokio::test]
async fn retro_lessons_are_matched_by_fingerprint_for_exclusion_and_reopen() {
    let pg = support::Pg::fresh().await;
    let anchor = support::lesson::anchor(&pg).await;
    let tenant = anchor.seeded.tenant;
    let running = support::Running::start(&pg).await;

    let excluded_statement = "The retro taught that the deploy window is too short";
    let rejected_statement = "The retro taught that the review step was skipped";
    let (excluded_id, rejected_id): (Uuid, Uuid) = {
        let mut tx = begin_scoped(&pg.owner, tenant).await.expect("scope");
        let excluded: Uuid = sqlx::query_scalar(
            "INSERT INTO lesson (tenant_id, statement, evidence, independent_count, state, source, fingerprint)
             VALUES ($1, $2, '[]'::jsonb, 0, 'proposed', 'retro', $3) RETURNING id",
        )
        .bind(tenant.as_uuid())
        .bind(excluded_statement)
        .bind(lesson::statement_fingerprint(excluded_statement))
        .fetch_one(&mut *tx)
        .await
        .expect("seed an excluded-to-be retro lesson");
        let rejected: Uuid = sqlx::query_scalar(
            "INSERT INTO lesson (tenant_id, statement, evidence, independent_count, state, source, fingerprint, reviewed_by, reviewed_at)
             VALUES ($1, $2, '[]'::jsonb, 0, 'rejected', 'retro', $3, $4, now()) RETURNING id",
        )
        .bind(tenant.as_uuid())
        .bind(rejected_statement)
        .bind(lesson::statement_fingerprint(rejected_statement))
        .bind(anchor.seeded.user_id)
        .fetch_one(&mut *tx)
        .await
        .expect("seed a rejected retro lesson");
        tx.commit().await.expect("commit");
        (excluded, rejected)
    };

    let (status, body) = running
        .invoke(
            "memory.record_exclude",
            "dev:alice",
            json!({"record_id": excluded_id, "reason": "withdrawn retro lesson"}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");

    let evidence = json!([
        support::lesson::reference("card", anchor.card_a),
        support::lesson::reference("run", anchor.run_b),
    ]);
    let (status, body) = running
        .invoke(
            "lessons.propose",
            "dev:alice",
            json!({"statement": excluded_statement, "evidence": evidence.clone()}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "lesson_excluded", "{body}");
    assert_eq!(lesson_count(&pg, tenant).await, 2, "no row was inserted");

    // The excluded check runs before evidence resolution/counting: with no evidence at all the
    // refusal is still 409 lesson_excluded, not 422 lesson_evidence_insufficient.
    let (status, body) = running
        .invoke(
            "lessons.propose",
            "dev:alice",
            json!({"statement": excluded_statement, "evidence": []}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "lesson_excluded", "{body}");
    assert_eq!(lesson_count(&pg, tenant).await, 2, "no row was inserted");

    let (status, body) = running
        .invoke(
            "lessons.propose",
            "dev:alice",
            json!({"statement": rejected_statement, "evidence": evidence}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(body["output"]["id"], rejected_id.to_string(), "{body}");
    assert_eq!(body["output"]["state"], "proposed", "{body}");
    assert_eq!(body["output"]["source"], "retro", "{body}");
    assert_eq!(body["output"]["independent_count"], 2, "{body}");
    assert_eq!(lesson_count(&pg, tenant).await, 2, "reopened in place");

    running.shutdown().await;
}

/// Keyless proposals without a cadence are distinct rows; repeating one statement conflicts.
#[tokio::test]
async fn keyless_proposals_without_a_cadence_are_distinct_and_duplicates_conflict() {
    let pg = support::Pg::fresh().await;
    let anchor = support::lesson::anchor(&pg).await;
    let tenant = anchor.seeded.tenant;
    let running = support::Running::start(&pg).await;

    let evidence = json!([
        support::lesson::reference("card", anchor.card_a),
        support::lesson::reference("run", anchor.run_a),
    ]);
    let (status, body) = running
        .invoke(
            "lessons.propose",
            "dev:alice",
            json!({
                "statement": "The first keyless statement without a cadence",
                "evidence": evidence.clone(),
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let first = output_id(&body);
    assert!(body["output"]["finding_key"].is_null(), "{body}");
    assert!(body["output"]["cadence_id"].is_null(), "{body}");

    let (status, body) = running
        .invoke(
            "lessons.propose",
            "dev:alice",
            json!({
                "statement": "The second keyless statement without a cadence",
                "evidence": evidence.clone(),
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    let second = output_id(&body);
    assert_ne!(first, second);

    let (status, body) = running
        .invoke(
            "lessons.propose",
            "dev:alice",
            json!({
                "statement": "The first keyless statement without a cadence",
                "evidence": evidence,
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 409, "{body}");
    assert_eq!(body["type"], "lesson_exists", "{body}");
    assert_eq!(
        lesson_count(&pg, tenant).await,
        2,
        "only the two distinct statements were stored"
    );

    running.shutdown().await;
}

/// A retro closed on a finding with a blank key stores the blank key on the lesson: the action
/// view maps a blank `finding_key` to null, the row's fingerprint is set, and a second close
/// inserts no duplicate lesson.
#[tokio::test]
async fn blank_finding_key_retro_lesson_view_is_null_with_a_fingerprint_and_reclose_does_not_duplicate()
 {
    let pg = support::Pg::fresh().await;
    let anchor = support::lesson::anchor(&pg).await;
    let tenant = anchor.seeded.tenant;
    let running = support::Running::start(&pg).await;

    // Give the retro cadence a board with an intake lane and a card type, as
    // `retros.record_findings` opens the coach card from the cadence metadata.
    let board_id: Uuid = sqlx::query_scalar(
        "SELECT b.id FROM card c JOIN board b ON b.id = c.board_id
          WHERE c.tenant_id = $1 AND c.id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(anchor.card_a)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the anchor board");
    sqlx::query(
        "INSERT INTO list (tenant_id, board_id, name, position, kind)
         VALUES ($1, $2, 'Intake', 0, 'intake')",
    )
    .bind(tenant.as_uuid())
    .bind(board_id)
    .execute(&pg.super_pool)
    .await
    .expect("insert the intake lane");
    sqlx::query("UPDATE programme_cadence SET meta = $3 WHERE tenant_id = $1 AND id = $2")
        .bind(tenant.as_uuid())
        .bind(anchor.cadence_id)
        .bind(json!({"board_id": board_id, "card_type_code": "lesson"}))
        .execute(&pg.super_pool)
        .await
        .expect("attach the retro board");

    let statement = "A retro finding recorded without a key still carries a fingerprint";
    let (status, body) = running
        .invoke(
            "retros.record_findings",
            "dev:alice",
            json!({
                "cadence_id": anchor.cadence_id,
                "findings": [{
                    "key": "",
                    "statement": statement,
                    "evidence": [
                        support::lesson::reference("card", anchor.card_a),
                        support::lesson::reference("run", anchor.run_a),
                    ],
                }],
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");

    let (status, body) = running
        .invoke(
            "retros.close",
            "dev:alice",
            json!({"cadence_id": anchor.cadence_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");

    let rows: Vec<(Uuid, Option<String>)> = sqlx::query_as(
        "SELECT id, fingerprint FROM lesson
          WHERE tenant_id = $1 AND cadence_id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(anchor.cadence_id)
    .fetch_all(&pg.super_pool)
    .await
    .expect("the retro lesson");
    assert_eq!(rows.len(), 1, "the close writes one lesson: {rows:?}");
    let (lesson_id, fingerprint) = &rows[0];
    let expected_fingerprint = lesson::statement_fingerprint(statement);
    assert_eq!(
        fingerprint.as_deref(),
        Some(expected_fingerprint.as_str()),
        "the lesson carries the statement fingerprint"
    );

    let (status, body) = running
        .invoke(
            "lessons.get",
            "dev:alice",
            json!({"lesson_id": lesson_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert!(
        output(&body)["finding_key"].is_null(),
        "a blank finding_key maps to null in the action view: {body}"
    );
    assert_eq!(output(&body)["statement"], statement, "{body}");

    let (status, body) = running
        .invoke(
            "retros.close",
            "dev:alice",
            json!({"cadence_id": anchor.cadence_id}),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 200, "{body}");
    assert_eq!(
        lesson_count_for_cadence(&pg, tenant, anchor.cadence_id).await,
        1,
        "re-closing the retro inserts no duplicate lesson"
    );

    running.shutdown().await;
}

/// Seed a process step and one child run under `parent`, returning the child run id.
async fn seed_child_run(
    pg: &support::Pg,
    tenant: TenantId,
    parent: Uuid,
    card: Uuid,
    project_id: Uuid,
    status: &str,
) -> Uuid {
    let mut tx = begin_scoped(&pg.owner, tenant).await.expect("scope");
    let process_id: Uuid = sqlx::query_scalar(
        "INSERT INTO process (tenant_id, key, title, status, version)
         VALUES ($1, $2, 'Child run lineage', 'published', 1) RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(format!("child-{}", Uuid::now_v7().simple()))
    .fetch_one(&mut *tx)
    .await
    .expect("a process");
    let step_id: Uuid = sqlx::query_scalar(
        "INSERT INTO process_step (tenant_id, process_id, position, action)
         VALUES ($1, $2, 1, 'runs.create') RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(process_id)
    .fetch_one(&mut *tx)
    .await
    .expect("a process step");
    let child: Uuid = sqlx::query_scalar(
        "INSERT INTO run
             (tenant_id, card_id, project_id, status, parent_run_id, step_id, depth, error_class)
         VALUES ($1, $2, $3, $4, $5, $6, 1, 'tool_error') RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(card)
    .bind(project_id)
    .bind(status)
    .bind(parent)
    .bind(step_id)
    .fetch_one(&mut *tx)
    .await
    .expect("a child run");
    tx.commit().await.expect("commit the child run");
    child
}

/// MEM-8: `record_execution_tx` refuses a failed child run as `RunNotRoot`; execution lessons
/// are recorded only for a terminal-failed root run.
#[tokio::test]
async fn record_execution_refuses_a_failed_child_run_as_not_root() {
    let pg = support::Pg::fresh().await;
    let anchor = support::lesson::anchor(&pg).await;
    let tenant = anchor.seeded.tenant;
    let project_id: Uuid = sqlx::query_scalar("SELECT project_id FROM run WHERE id = $1")
        .bind(anchor.run_a)
        .fetch_one(&pg.super_pool)
        .await
        .expect("the root run's project");
    let child = seed_child_run(
        &pg,
        tenant,
        anchor.run_a,
        anchor.card_a,
        project_id,
        "failed",
    )
    .await;

    let mut tx = begin_scoped(&pg.owner, tenant).await.expect("scope");
    let refused = lesson::record_execution_tx(
        &mut tx,
        tenant,
        NewExecutionLesson {
            run_id: child,
            card_id: Some(anchor.card_a),
            programme_id: None,
            statement: "A child failure belongs to its root run".to_owned(),
            recorded_by: None,
            proposer_kind: Some("service".to_owned()),
            meta: json!({}),
        },
    )
    .await;
    tx.rollback().await.expect("rollback");
    match refused {
        Err(LessonStoreError::RunNotRoot(id)) => assert_eq!(id, child),
        other => panic!("expected RunNotRoot({child}), got {other:?}"),
    }
    assert_eq!(
        lesson_count(&pg, tenant).await,
        0,
        "a refused child run records no execution lesson"
    );
}

/// MEM-8: a terminal-failed child run transitioning through the run store records no execution
/// lesson (and no run memory row); a terminal-failed root run on the same fixture does.
#[tokio::test]
async fn a_terminal_failed_child_run_produces_no_execution_lesson() {
    let pg = support::Pg::fresh().await;
    let anchor = support::lesson::anchor(&pg).await;
    let tenant = anchor.seeded.tenant;
    let project_id: Uuid = sqlx::query_scalar("SELECT project_id FROM run WHERE id = $1")
        .bind(anchor.run_a)
        .fetch_one(&pg.super_pool)
        .await
        .expect("the root run's project");
    let child = seed_child_run(
        &pg,
        tenant,
        anchor.run_a,
        anchor.card_a,
        project_id,
        "queued",
    )
    .await;

    let mut tx = begin_scoped(&pg.runtime, tenant).await.expect("scope");
    transition_run_tx(&mut tx, tenant, child, RunStatus::Running)
        .await
        .expect("child queued -> running");
    transition_run_tx(&mut tx, tenant, child, RunStatus::Failed)
        .await
        .expect("child running -> failed");
    tx.commit().await.expect("commit");

    let child_lessons: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM lesson
          WHERE tenant_id = $1 AND source = 'execution' AND meta->>'run_id' = $2",
    )
    .bind(tenant.as_uuid())
    .bind(child.to_string())
    .fetch_one(&pg.super_pool)
    .await
    .expect("count the child's execution lessons");
    assert_eq!(
        child_lessons, 0,
        "a failed child run records no execution lesson"
    );
    let child_memory: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM work_package_memory WHERE tenant_id = $1 AND run_id = $2",
    )
    .bind(tenant.as_uuid())
    .bind(child)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count the child's memory rows");
    assert_eq!(child_memory, 0, "a failed child run writes no memory row");

    // Control: a terminal-failed root run on the fixture records its execution lesson.
    let root: Uuid = sqlx::query_scalar(
        "INSERT INTO run (tenant_id, card_id, project_id, status)
         VALUES ($1, $2, $3, 'queued') RETURNING id",
    )
    .bind(tenant.as_uuid())
    .bind(anchor.card_b)
    .bind(project_id)
    .fetch_one(&pg.super_pool)
    .await
    .expect("a queued root run");
    let mut tx = begin_scoped(&pg.runtime, tenant).await.expect("scope");
    transition_run_tx(&mut tx, tenant, root, RunStatus::Running)
        .await
        .expect("root queued -> running");
    transition_run_tx(&mut tx, tenant, root, RunStatus::Failed)
        .await
        .expect("root running -> failed");
    tx.commit().await.expect("commit");
    let root_lessons: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM lesson
          WHERE tenant_id = $1 AND source = 'execution' AND meta->>'run_id' = $2",
    )
    .bind(tenant.as_uuid())
    .bind(root.to_string())
    .fetch_one(&pg.super_pool)
    .await
    .expect("count the root's execution lessons");
    assert_eq!(
        root_lessons, 1,
        "a terminal-failed root run records its execution lesson"
    );
}

// ── P4 — a T7 incident card is a verified lesson evidence reference (t8inc) ──────────────

/// @verify=t8inc.1
///
/// A T7 incident is a card of the catalogue type `incident` (§9.2, §10.3). `lessons.propose`
/// resolves an `incident` reference to that card, keeps it as kind `incident`, and counts it as
/// one of two independent references.
#[tokio::test]
async fn an_incident_card_is_a_resolvable_evidence_reference() {
    let pg = support::Pg::fresh().await;
    let anchor = support::lesson::anchor(&pg).await;
    let tenant = anchor.seeded.tenant;
    let running = support::Running::start(&pg).await;

    let (status, body) = running
        .invoke(
            "lessons.propose",
            "dev:alice",
            json!({
                "statement": "An incident card is a verified lesson evidence reference",
                "evidence": [
                    support::lesson::reference("incident", anchor.incident_a),
                    support::lesson::reference("card", anchor.card_b),
                ],
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 201, "{body}");
    assert_eq!(body["output"]["independent_count"], 2, "{body}");
    let evidence = body["output"]["evidence"]
        .as_array()
        .expect("the stored evidence array");
    assert!(
        evidence.iter().any(|reference| {
            reference["kind"] == "incident" && reference["id"] == anchor.incident_a.to_string()
        }),
        "the incident ref is kept as kind incident: {evidence:?}"
    );
    let stored: Value = sqlx::query_scalar("SELECT evidence FROM lesson WHERE tenant_id = $1")
        .bind(tenant.as_uuid())
        .fetch_one(&pg.super_pool)
        .await
        .expect("read the stored evidence");
    assert!(
        stored
            .as_array()
            .is_some_and(|refs| refs.iter().any(|reference| {
                reference["kind"] == "incident" && reference["id"] == anchor.incident_a.to_string()
            })),
        "the incident ref is stored as kind incident: {stored}"
    );

    running.shutdown().await;
}

/// @verify=t8inc.2
///
/// An incident evidence reference naming no incident card in the tenant is refused as a typed
/// `422 lesson_evidence_unknown` naming the incident and the id, and nothing is stored.
#[tokio::test]
async fn an_unknown_incident_reference_is_a_typed_422() {
    let pg = support::Pg::fresh().await;
    let anchor = support::lesson::anchor(&pg).await;
    let tenant = anchor.seeded.tenant;
    let running = support::Running::start(&pg).await;
    let unknown = Uuid::now_v7();

    let (status, body) = running
        .invoke(
            "lessons.propose",
            "dev:alice",
            json!({
                "statement": "An unknown incident card is a typed 422",
                "evidence": [
                    support::lesson::reference("incident", unknown),
                    support::lesson::reference("card", anchor.card_b),
                ],
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], "lesson_evidence_unknown", "{body}");
    let detail = body["detail"].as_str().unwrap_or_default();
    assert!(
        detail.contains("incident"),
        "the refusal names the incident: {body}"
    );
    assert!(
        detail.contains(&unknown.to_string()),
        "the refusal names the unknown id: {body}"
    );
    assert_eq!(
        lesson_count(&pg, tenant).await,
        0,
        "a refused proposal stores nothing"
    );

    running.shutdown().await;
}

/// @verify=t8inc.3
///
/// A live card whose card type is not `incident` is not an incident reference: citing it with
/// kind `incident` is `422 lesson_evidence_unknown` and stores nothing.
#[tokio::test]
async fn a_non_incident_card_is_not_an_incident_reference() {
    let pg = support::Pg::fresh().await;
    let anchor = support::lesson::anchor(&pg).await;
    let tenant = anchor.seeded.tenant;
    let running = support::Running::start(&pg).await;

    // `card_a` is a live card of the fixture's `lesson` card type, not an `incident` card.
    let (status, body) = running
        .invoke(
            "lessons.propose",
            "dev:alice",
            json!({
                "statement": "A lesson card is not an incident reference",
                "evidence": [
                    support::lesson::reference("incident", anchor.card_a),
                    support::lesson::reference("card", anchor.card_b),
                ],
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], "lesson_evidence_unknown", "{body}");
    assert!(
        body["detail"]
            .as_str()
            .is_some_and(|detail| detail.contains("incident")),
        "the refusal names the incident kind: {body}"
    );
    assert_eq!(
        lesson_count(&pg, tenant).await,
        0,
        "a non-incident card cited as incident stores nothing"
    );

    running.shutdown().await;
}

/// @verify=t8inc.4
///
/// An incident card of another tenant is refused as `422 lesson_evidence_unknown` and nothing
/// is stored in either tenant.
#[tokio::test]
async fn an_incident_reference_is_tenant_scoped() {
    let pg = support::Pg::fresh().await;
    let anchor = support::lesson::anchor(&pg).await;
    let tenant = anchor.seeded.tenant;
    let running = support::Running::start(&pg).await;
    let other = support::seed(&pg, "dev-b", "bob", "Bob").await;
    let foreign = support::lesson::incident_card(&pg, &other, "Another tenant's incident").await;

    let (status, body) = running
        .invoke(
            "lessons.propose",
            "dev:alice",
            json!({
                "statement": "Another tenant's incident is not this tenant's evidence",
                "evidence": [
                    support::lesson::reference("incident", foreign),
                    support::lesson::reference("card", anchor.card_b),
                ],
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], "lesson_evidence_unknown", "{body}");
    assert!(
        body["detail"]
            .as_str()
            .is_some_and(|detail| detail.contains("incident")),
        "the refusal names the incident kind: {body}"
    );
    assert_eq!(
        lesson_count(&pg, tenant).await,
        0,
        "another tenant's incident stores nothing in this tenant"
    );
    assert_eq!(
        lesson_count(&pg, other.tenant).await,
        0,
        "and nothing in the incident's own tenant"
    );

    running.shutdown().await;
}

/// @verify=t8inc.5
///
/// An incident card cited once as `incident` and once as `card` is ONE independent reference:
/// with only those two refs the proposal is `422 lesson_evidence_insufficient` counted 1.
#[tokio::test]
async fn a_card_and_its_incident_reference_are_one_independent_ref() {
    let pg = support::Pg::fresh().await;
    let anchor = support::lesson::anchor(&pg).await;
    let tenant = anchor.seeded.tenant;
    let running = support::Running::start(&pg).await;

    let (status, body) = running
        .invoke(
            "lessons.propose",
            "dev:alice",
            json!({
                "statement": "One incident card cited twice is one independent reference",
                "evidence": [
                    support::lesson::reference("incident", anchor.incident_a),
                    support::lesson::reference("card", anchor.incident_a),
                ],
            }),
            None,
            None,
            None,
        )
        .await;
    assert_eq!(status, 422, "{body}");
    assert_eq!(body["type"], "lesson_evidence_insufficient", "{body}");
    assert!(
        body["detail"]
            .as_str()
            .is_some_and(|detail| detail.contains("counted 1")),
        "the refusal counts one independent reference: {body}"
    );
    assert_eq!(
        lesson_count(&pg, tenant).await,
        0,
        "an insufficient proposal stores nothing"
    );

    running.shutdown().await;
}

/// A systemic lesson whose kata candidate predicts with an unusable noise band is refused, and
/// neither the lesson nor a kata is stored.
// @verify=T11-RQ09.15
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_lesson_with_an_unusable_noise_band_opens_no_kata() {
    let pg = support::Pg::fresh().await;
    let anchor = support::lesson::anchor(&pg).await;
    let spine = support::kata::spine(&pg, &anchor.seeded).await;
    let tenant = anchor.seeded.tenant;
    let running = support::Running::start(&pg).await;
    for (band, stored) in [(json!("wide"), 0), (json!(-0.1), 0), (json!(0.1), 1)] {
        let (status, body) = running
            .invoke(
                "lessons.propose",
                "dev:alice",
                json!({
                    "statement": "The retry budget is too small",
                    "evidence": [
                        support::lesson::reference("card", anchor.card_a),
                        support::lesson::reference("run", anchor.run_a),
                    ],
                    "meta": {
                        "systemic": true,
                        "kata_candidate": {
                            "signature": "lesson-noise-band",
                            "title": "Widen the retry budget",
                            "rationale": "the same gap recurred",
                            "target_ref": {"kind": "procedure", "id": "retry"},
                            "prediction": {"threshold": 0.5, "noise_band": band},
                            "job_binding_id": spine.binding_id.to_string(),
                        }
                    },
                }),
                None,
                None,
                None,
            )
            .await;
        if stored == 0 {
            assert_eq!(status, 422, "{band}: {body}");
            assert_eq!(
                body["errors"][0]["field"], "meta.kata_candidate.prediction.noise_band",
                "{band}: {body}"
            );
        } else {
            assert_eq!(status, 201, "{band}: {body}");
        }
        assert_eq!(lesson_count(&pg, tenant).await, stored, "{band}");
        let katas: i64 = sqlx::query_scalar("SELECT count(*) FROM kata WHERE tenant_id = $1")
            .bind(tenant.as_uuid())
            .fetch_one(&pg.super_pool)
            .await
            .expect("count the katas");
        assert_eq!(katas, stored, "{band}");
    }
    running.shutdown().await;
}

/// A lesson whose prediction records no noise band is stored and opens no kata. It keeps the
/// candidate with its binding and says why, so that a person can open the kata from it.
// @verify=T11-RQ09.44
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_lesson_without_a_noise_band_keeps_its_candidate() {
    let pg = support::Pg::fresh().await;
    let anchor = support::lesson::anchor(&pg).await;
    let spine = support::kata::spine(&pg, &anchor.seeded).await;
    let tenant = anchor.seeded.tenant;
    let running = support::Running::start(&pg).await;
    for (statement, band, katas, candidates) in [
        ("The retry budget is too small", None, 0_i64, 0_i64),
        ("The retry budget is still too small", Some(0.1), 1, 1),
        // A live kata with the signature exists now, so the candidate goes under it.
        ("The retry budget is far too small", None, 1, 2),
    ] {
        let mut prediction = json!({"threshold": 0.5});
        if let Some(band) = band {
            prediction["noise_band"] = json!(band);
        }
        let (status, body) = running
            .invoke(
                "lessons.propose",
                "dev:alice",
                json!({
                    "statement": statement,
                    "evidence": [
                        support::lesson::reference("card", anchor.card_a),
                        support::lesson::reference("run", anchor.run_a),
                    ],
                    "meta": {
                        "systemic": true,
                        "kata_candidate": {
                            "signature": "lesson-no-noise-band",
                            "title": statement,
                            "rationale": "the same gap recurred",
                            "target_ref": {"kind": "procedure", "id": "retry"},
                            "prediction": prediction,
                            "job_binding_id": spine.binding_id.to_string(),
                        }
                    },
                }),
                None,
                None,
                None,
            )
            .await;
        assert_eq!(status, 201, "{statement}: {body}");
        let stored: Value = sqlx::query_scalar(
            "SELECT meta->'kata_candidate' FROM lesson WHERE tenant_id = $1 AND statement = $2",
        )
        .bind(tenant.as_uuid())
        .bind(statement)
        .fetch_one(&pg.super_pool)
        .await
        .expect("the lesson keeps its candidate");
        assert_eq!(stored["signature"], "lesson-no-noise-band", "{stored}");
        assert_eq!(
            stored["job_binding_id"],
            spine.binding_id.to_string(),
            "{stored}"
        );
        assert_eq!(
            stored["not_opened"]
                .as_str()
                .is_some_and(|why| why.contains("no noise band")),
            katas == 0,
            "{stored}"
        );
        for (table, expected) in [("kata", katas), ("kata_candidate", candidates)] {
            let rows: i64 = sqlx::query_scalar(sqlx::AssertSqlSafe(format!(
                "SELECT count(*) FROM {table} WHERE tenant_id = $1"
            )))
            .bind(tenant.as_uuid())
            .fetch_one(&pg.super_pool)
            .await
            .expect("count the rows");
            assert_eq!(rows, expected, "{statement}: {table}");
        }
    }
    running.shutdown().await;
}
