//! S19 Part B step 8 — the case driver, executed.
//!
//! Until this file existed, `apps/server/src/eval_runner.rs` compiled and had never run. Three
//! things are proved here, and each one is a property the slice names rather than a smoke test:
//!
//! 1. a pilot over N cases writes N `eval_case_result` rows **and** N `eval_trace` rows, every
//!    grade an object keyed by the metric, every `model` taken from the response;
//! 2. **a failed attempt never writes the slot** — the error row is append-only evidence, the
//!    slot stays empty, and the retry that follows fills it while the error survives;
//! 3. a served model that is not the one the run named fails the attempt loudly.
//!
//! The stub and the fixture live in `common::eval_fixture`, because
//! `CONVEYOR_EXTERNAL_INFERENCE_URL` is process-global: one stub per binary, behaviour chosen by
//! the case input.

use crate::common;

use conveyor_server::eval_runner::run_case;
use conveyor_store as store;
use conveyor_store::begin_scoped;
use serde_json::{Value, json};
use uuid::Uuid;

use crate::fx;

#[tokio::test]
async fn a_pilot_writes_one_row_per_case_with_a_transcript_and_a_grade_object() {
    let db = common::TestDb::fresh().await;
    let _ = fx::stub_base();
    let fixture = fx::fixture(
        &db,
        &[
            "classify: refund",
            "classify: bug report",
            "classify: invoice",
            "classify: churn risk",
            "classify: feature request",
        ],
    )
    .await;

    for case in &fixture.cases {
        run_case(
            &db.runtime,
            "conveyor",
            fixture.tenant,
            fixture.run_id,
            *case,
            0,
        )
        .await
        .expect("the driver ran the case");
    }

    let rows = fx::results(&db, &fixture).await;
    assert_eq!(rows.len(), 5, "one row per (case, rep)");
    for row in &rows {
        assert_eq!(row.status, "ok", "{row:?}");
        assert_eq!(
            row.grade,
            json!({"label_accuracy": 1.0}),
            "the grade is an OBJECT keyed by the metric, never a scalar: {row:?}"
        );
        assert_eq!(
            row.model, "eval-model",
            "the model comes from the response, never from the config: {row:?}"
        );
        assert_eq!(
            row.stop_reason.as_deref(),
            Some("stop"),
            "the finish_reason is recorded, never dropped: {row:?}"
        );
        assert!(row.latency_ms >= 0, "{row:?}");
    }
    assert_eq!(
        fx::trace_count(&db, &fixture).await,
        5,
        "a result whose transcript is missing is a row the report cannot explain"
    );
    assert!(
        fx::attempt_errors(&db, &fixture).await.is_empty(),
        "no failure, no failure row"
    );

    // Every trace carries the exchange: what was asked, and what answered.
    let mut tx = conveyor_store::begin_scoped(&db.owner, fixture.tenant)
        .await
        .expect("scope");
    let turns: serde_json::Value = sqlx::query_scalar(
        "SELECT turns FROM eval_trace WHERE tenant_id = $1 AND eval_run_id = $2 LIMIT 1",
    )
    .bind(fixture.tenant.as_uuid())
    .bind(fixture.run_id)
    .fetch_one(&mut *tx)
    .await
    .expect("read a transcript");
    tx.commit().await.expect("commit");
    let array = turns.as_array().expect("a turn list");
    assert_eq!(array[0]["role"], "user", "{turns}");
    assert!(
        array[0]["content"]
            .as_str()
            .is_some_and(|text| text.starts_with("classify: ")),
        "the first turn is what the subject was asked: {turns}"
    );
    assert_eq!(array[1]["role"], "assistant", "{turns}");
    assert_eq!(
        array[1]["content"], "billing",
        "the second turn is what it answered: {turns}"
    );
}

#[tokio::test]
async fn an_agent_run_subject_runs_through_the_executor() {
    let db = common::TestDb::fresh().await;
    let _ = fx::stub_base();
    let fixture = fx::fixture(&db, &["classify: refund"]).await;

    // The loop needs a real principal to act as (CONTRACT §17).
    let actor: Uuid = sqlx::query_scalar(
        "INSERT INTO app_user (display_name) VALUES ('eval actor') RETURNING id",
    )
    .fetch_one(&db.super_pool)
    .await
    .expect("an actor");
    sqlx::query("INSERT INTO membership (tenant_id, user_id, role) VALUES ($1, $2, 'admin')")
        .bind(fixture.tenant.as_uuid())
        .bind(actor)
        .execute(&db.super_pool)
        .await
        .expect("the tenant's actor");
    sqlx::query(
        "UPDATE eval SET subject_kind = 'agent_run', entry_action = 'agent.run'
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(fixture.tenant.as_uuid())
    .bind(fixture.eval_id)
    .execute(&db.super_pool)
    .await
    .expect("an agent_run eval");

    run_case(
        &db.runtime,
        "conveyor",
        fixture.tenant,
        fixture.run_id,
        fixture.cases[0],
        0,
    )
    .await
    .expect("the agent case ran");

    let rows = fx::results(&db, &fixture).await;
    assert_eq!(rows.len(), 1, "one row for the one case");
    assert_eq!(rows[0].status, "ok", "{rows:?}");
    assert_eq!(
        rows[0].model, "eval-model",
        "the served model comes from the ledger, never from the config: {rows:?}"
    );
    assert_eq!(
        rows[0].grade,
        json!({"label_accuracy": 1.0}),
        "the agent's answer is graded like any other subject: {rows:?}"
    );
    assert_eq!(fx::trace_count(&db, &fixture).await, 1);
}

#[tokio::test]
async fn a_failed_attempt_leaves_the_slot_empty_and_the_retry_fills_it() {
    let db = common::TestDb::fresh().await;
    let _ = fx::stub_base();
    let fixture = fx::fixture(&db, &["classify: FLAKY"]).await;
    let case = fixture.cases[0];

    let failure = run_case(
        &db.runtime,
        "conveyor",
        fixture.tenant,
        fixture.run_id,
        case,
        0,
    )
    .await
    .expect_err("a 5xx from the subject is a failed attempt");
    assert!(
        !failure.permanent,
        "a `serving` failure is retryable: {failure:?}"
    );

    assert!(
        fx::results(&db, &fixture).await.is_empty(),
        "⛔ the defining property: a failed attempt NEVER writes the slot"
    );
    let errors = fx::attempt_errors(&db, &fixture).await;
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert_eq!(errors[0].0, 1, "the first attempt is attempt 1");
    assert_eq!(errors[0].1, "serving", "a 5xx is the service's fault");

    // The same slot, again. The stub answers 200 this time.
    run_case(
        &db.runtime,
        "conveyor",
        fixture.tenant,
        fixture.run_id,
        case,
        0,
    )
    .await
    .expect("the retry filled the slot");

    let rows = fx::results(&db, &fixture).await;
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert_eq!(rows[0].status, "ok", "{rows:?}");
    assert_eq!(
        fx::attempt_errors(&db, &fixture).await.len(),
        1,
        "the error row is evidence, not state: a later success supersedes it and never deletes it"
    );

    // A third call is a no-op: the slot is filled, so the driver answers Ok and calls nothing.
    run_case(
        &db.runtime,
        "conveyor",
        fixture.tenant,
        fixture.run_id,
        case,
        0,
    )
    .await
    .expect("a filled slot is a no-op, not a second call");
    assert_eq!(fx::results(&db, &fixture).await.len(), 1);
}

#[tokio::test]
async fn the_served_model_is_the_one_the_run_named() {
    let db = common::TestDb::fresh().await;
    let _ = fx::stub_base();
    // The eval's `model_ref` is `eval-model`; this case makes the subject answer as another.
    let fixture = fx::fixture(&db, &["classify: WRONG"]).await;
    let case = fixture.cases[0];

    let failure = run_case(
        &db.runtime,
        "conveyor",
        fixture.tenant,
        fixture.run_id,
        case,
        0,
    )
    .await
    .expect_err("a substituted served model must fail the attempt loudly");
    assert!(
        failure.message.contains("served_model_mismatch"),
        "{failure:?}"
    );
    assert!(
        failure.permanent,
        "a substituted model is PERMANENT: retrying the same config would be served by the same \
         model, so a retry only burns the remaining attempts: {failure:?}"
    );
    assert!(
        fx::results(&db, &fixture).await.is_empty(),
        "no slot was written"
    );
    let errors = fx::attempt_errors(&db, &fixture).await;
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert_eq!(errors[0].1, "served_model_mismatch", "{errors:?}");
}

// ── S20 B4: the regrade driver ──────────────────────────────────────────────────────────
//
// A regrade re-grades a **stored** output under the eval's current version. The proof is not
// "a row appeared": it is that the number changed because the instrument changed, that the
// subject was never called again, and that the tick does not finalise the run before its jobs
// have run.

/// A second version of the fixture's eval with one case's answer key changed.
///
/// The stub answers `billing`; v1's key is `billing` (score 1.0). v2 asks for `refund`, so the
/// **same stored output** must score 0.0 — a regrade that re-invoked the subject, or that read
/// v1's key, would still say 1.0.
async fn second_version_asking_for_refund(db: &common::TestDb, fixture: &fx::Fixture) -> Uuid {
    let mut tx = begin_scoped(&db.owner, fixture.tenant)
        .await
        .expect("scope");
    let version = store::eval::create_version_tx(&mut tx, fixture.tenant, fixture.eval_id, None)
        .await
        .expect("a second version");
    let (case_id, input, tags): (Uuid, String, Vec<String>) = sqlx::query_as(
        "SELECT id, input, tags FROM eval_case WHERE tenant_id = $1 AND version_id = $2",
    )
    .bind(fixture.tenant.as_uuid())
    .bind(version.id)
    .fetch_one(&mut *tx)
    .await
    .expect("the cloned case");
    let expected = json!("refund");
    let attachments = json!([]);
    let meta = json!({});
    store::eval::update_case_tx(
        &mut tx,
        fixture.tenant,
        case_id,
        &store::eval::UpdateEvalCase {
            input: &input,
            tags: &tags,
            expected: Some(&expected),
            attachments: &attachments,
            source: "handwritten",
            gold_provenance: "human_written",
            gold_model: None,
            meta: &meta,
        },
    )
    .await
    .expect("update the answer key");
    tx.commit().await.expect("commit");
    version.id
}

/// A regrade run over one case of `version_id`, plus its one `eval.regrade` job.
async fn seed_regrade_run(
    db: &common::TestDb,
    fixture: &fx::Fixture,
    version_id: Uuid,
    source_run: Uuid,
    source_case: Uuid,
) -> (Uuid, Uuid) {
    let mut tx = begin_scoped(&db.owner, fixture.tenant)
        .await
        .expect("scope");
    let case_id: Uuid = sqlx::query_scalar(
        "SELECT id FROM eval_case WHERE tenant_id = $1 AND version_id = $2 ORDER BY ordinal",
    )
    .bind(fixture.tenant.as_uuid())
    .bind(version_id)
    .fetch_one(&mut *tx)
    .await
    .expect("the target case");
    let environment = json!({"regrade": {"from_run": source_run}});
    let run = store::eval::insert_run_tx(
        &mut tx,
        fixture.tenant,
        &store::eval::NewRun {
            eval_id: fixture.eval_id,
            version_id,
            variant: "v1",
            round: 0,
            mode: "full",
            reps: 1,
            case_count: 1,
            environment: &environment,
            cost_ceiling_cents: None,
        },
    )
    .await
    .expect("the regrade run");
    let dedupe = format!("{}:{}:0", run.id, case_id);
    let payload = json!({
        "run_id": run.id,
        "case_id": case_id,
        "rep": 0,
        "source_run_id": source_run,
        "source_case_id": source_case,
    });
    store::jobs::enqueue_tx(
        &mut tx,
        fixture.tenant,
        "eval.regrade",
        &dedupe,
        payload.clone(),
        None,
        5,
    )
    .await
    .expect("enqueue the regrade job");
    tx.commit().await.expect("commit");
    (run.id, case_id)
}

/// The content each result of a run says it was produced with, in case order.
async fn recorded_digests(db: &common::TestDb, run_id: Uuid) -> Vec<Option<String>> {
    sqlx::query_scalar(
        "SELECT instrument_digest FROM eval_case_result WHERE eval_run_id = $1 ORDER BY case_id",
    )
    .bind(run_id)
    .fetch_all(&db.super_pool)
    .await
    .expect("the results' digests")
}

/// The digest of the content a version has now.
async fn version_digest(db: &common::TestDb, fixture: &fx::Fixture, version_id: Uuid) -> String {
    let mut tx = begin_scoped(&db.owner, fixture.tenant)
        .await
        .expect("scope");
    store::eval::version_digest_tx(&mut tx, fixture.tenant, version_id)
        .await
        .expect("the version's digest")
}

/// The stored row's provenance: `(model, usage, latency_ms, action_invocation_id)`.
async fn provenance(
    db: &common::TestDb,
    fixture: &fx::Fixture,
    run_id: Uuid,
    case_id: Uuid,
) -> (String, Value, i32, Option<Uuid>) {
    let mut tx = begin_scoped(&db.owner, fixture.tenant)
        .await
        .expect("scope");
    let row: (String, Value, i32, Option<Uuid>) = sqlx::query_as(
        "SELECT model, usage, latency_ms, action_invocation_id FROM eval_case_result
          WHERE tenant_id = $1 AND eval_run_id = $2 AND case_id = $3 AND rep = 0",
    )
    .bind(fixture.tenant.as_uuid())
    .bind(run_id)
    .bind(case_id)
    .fetch_one(&mut *tx)
    .await
    .expect("read the result");
    tx.commit().await.expect("commit");
    row
}

/// A result records the content its case was run and graded with, and a regrade's result the
/// content it was graded with.
// @verify=T11-RQ09.49
#[tokio::test]
async fn a_result_records_the_instrument_that_produced_it() {
    let db = common::TestDb::fresh().await;
    let _ = fx::stub_base();
    let fixture = fx::fixture(&db, &["classify: refund"]).await;
    let case = fixture.cases[0];
    run_case(
        &db.runtime,
        "conveyor",
        fixture.tenant,
        fixture.run_id,
        case,
        0,
    )
    .await
    .expect("the source measurement");
    let source = version_digest(&db, &fixture, fixture.version_id).await;
    assert_eq!(
        recorded_digests(&db, fixture.run_id).await,
        [Some(source.clone())]
    );

    let version_id = second_version_asking_for_refund(&db, &fixture).await;
    let (run_id, target_case) =
        seed_regrade_run(&db, &fixture, version_id, fixture.run_id, case).await;
    conveyor_server::eval_runner::regrade_case(
        &db.runtime,
        "conveyor",
        fixture.tenant,
        run_id,
        target_case,
        0,
        fixture.run_id,
        case,
    )
    .await
    .expect("the regrade");
    let graded_with = version_digest(&db, &fixture, version_id).await;
    assert_ne!(graded_with, source);
    assert_eq!(recorded_digests(&db, run_id).await, [Some(graded_with)]);
}

/// The answer key is replaced while the subject is answering. That attempt would grade an answer
/// to the old question with the new key, so it stores nothing; the retry reads the new content.
// @verify=T11-RQ09.48
#[tokio::test]
async fn an_edit_between_the_question_and_the_grading_fails_the_attempt() {
    let db = common::TestDb::fresh().await;
    let _ = fx::stub_base();
    let fixture = fx::fixture(&db, &["classify: refund"]).await;
    let case = fixture.cases[0];
    // The subject call records its invocation after the case was read and before it is graded.
    for statement in [
        "CREATE FUNCTION edit_the_answer_key() RETURNS trigger LANGUAGE plpgsql SECURITY DEFINER
             SET search_path = public AS $$
         BEGIN
             UPDATE eval_case SET expected = '\"refund\"' WHERE expected = '\"billing\"';
             RETURN NULL;
         END $$",
        "CREATE TRIGGER edit_the_answer_key AFTER INSERT ON action_invocation
             FOR EACH ROW EXECUTE FUNCTION edit_the_answer_key()",
    ] {
        sqlx::query(statement)
            .execute(&db.super_pool)
            .await
            .expect("an edit during the subject call");
    }

    let failure = run_case(
        &db.runtime,
        "conveyor",
        fixture.tenant,
        fixture.run_id,
        case,
        0,
    )
    .await
    .expect_err("the question and its grading belong to different content");
    assert!(!failure.permanent, "the next attempt can pass: {failure:?}");
    assert!(fx::results(&db, &fixture).await.is_empty());
    let errors = fx::attempt_errors(&db, &fixture).await;
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert_eq!(errors[0].1, "harness", "{errors:?}");

    run_case(
        &db.runtime,
        "conveyor",
        fixture.tenant,
        fixture.run_id,
        case,
        0,
    )
    .await
    .expect("the retry reads the new content twice");
    let rows = fx::results(&db, &fixture).await;
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert_eq!(rows[0].grade["label_accuracy"], 0.0, "{rows:?}");
    assert_eq!(
        recorded_digests(&db, fixture.run_id).await,
        [Some(
            version_digest(&db, &fixture, fixture.version_id).await
        )]
    );
}

#[tokio::test]
async fn a_regrade_grades_the_stored_output_and_never_calls_the_subject() {
    let db = common::TestDb::fresh().await;
    let _ = fx::stub_base();
    let fixture = fx::fixture(&db, &["classify: refund"]).await;
    let case = fixture.cases[0];
    run_case(
        &db.runtime,
        "conveyor",
        fixture.tenant,
        fixture.run_id,
        case,
        0,
    )
    .await
    .expect("the source measurement");

    let score: f64 = {
        let mut tx = begin_scoped(&db.owner, fixture.tenant)
            .await
            .expect("scope");
        let grade: Value = sqlx::query_scalar(
            "SELECT grade FROM eval_case_result
              WHERE tenant_id = $1 AND eval_run_id = $2 AND case_id = $3 AND rep = 0",
        )
        .bind(fixture.tenant.as_uuid())
        .bind(fixture.run_id)
        .bind(case)
        .fetch_one(&mut *tx)
        .await
        .expect("the source grade");
        tx.commit().await.expect("commit");
        grade["label_accuracy"].as_f64().expect("a score")
    };
    assert_eq!(score, 1.0, "v1's key is the answer the stub gave");
    let (source_model, source_usage, source_latency, source_invocation) =
        provenance(&db, &fixture, fixture.run_id, case).await;
    assert!(!source_usage.as_object().expect("usage").is_empty());

    let version_id = second_version_asking_for_refund(&db, &fixture).await;
    let (run_id, target_case) =
        seed_regrade_run(&db, &fixture, version_id, fixture.run_id, case).await;

    conveyor_server::worker::run_kind(
        &db.runtime,
        &conveyor_server::Config::from_lookup(|_| None).expect("a default config"),
        None,
        fixture.tenant,
        "eval.regrade",
        &json!({
            "run_id": run_id,
            "case_id": target_case,
            "rep": 0,
            "source_run_id": fixture.run_id,
            "source_case_id": case,
        }),
    )
    .await
    .expect("the regrade job");

    let (model, usage, latency, invocation) = provenance(&db, &fixture, run_id, target_case).await;
    let grade: Value = {
        let mut tx = begin_scoped(&db.owner, fixture.tenant)
            .await
            .expect("scope");
        let grade: Value = sqlx::query_scalar(
            "SELECT grade FROM eval_case_result
              WHERE tenant_id = $1 AND eval_run_id = $2 AND case_id = $3 AND rep = 0",
        )
        .bind(fixture.tenant.as_uuid())
        .bind(run_id)
        .bind(target_case)
        .fetch_one(&mut *tx)
        .await
        .expect("the regraded row");
        tx.commit().await.expect("commit");
        grade
    };
    assert_eq!(
        grade["label_accuracy"].as_f64(),
        Some(0.0),
        "the SAME stored output scores 0 under v2's answer key — the instrument changed, not the \
         output"
    );
    assert_eq!(model, source_model, "the model is the one that answered");
    assert_eq!(latency, source_latency, "the latency belongs to that call");
    assert_eq!(
        usage.as_object().map(serde_json::Map::len),
        Some(0),
        "⛔ the subject's tokens were billed on the SOURCE run; copying them here would count the \
         same spend twice in the climb's summed total"
    );
    assert_eq!(
        invocation, source_invocation,
        "the same invocation is named, which is what proves no second call was made"
    );
}

#[tokio::test]
async fn the_tick_does_not_finalise_a_regrade_run_while_its_job_is_pending() {
    let db = common::TestDb::fresh().await;
    let _ = fx::stub_base();
    let fixture = fx::fixture(&db, &["classify: refund"]).await;
    let case = fixture.cases[0];
    run_case(
        &db.runtime,
        "conveyor",
        fixture.tenant,
        fixture.run_id,
        case,
        0,
    )
    .await
    .expect("the source measurement");
    let version_id = second_version_asking_for_refund(&db, &fixture).await;
    let (run_id, _target_case) =
        seed_regrade_run(&db, &fixture, version_id, fixture.run_id, case).await;

    conveyor_server::worker::run_kind(
        &db.runtime,
        &conveyor_server::Config::from_lookup(|_| None).expect("a default config"),
        None,
        fixture.tenant,
        "eval.run.tick",
        &json!({}),
    )
    .await
    .expect("the tick");

    let status: String = {
        let mut tx = begin_scoped(&db.owner, fixture.tenant)
            .await
            .expect("scope");
        let status: String =
            sqlx::query_scalar("SELECT status FROM eval_run WHERE tenant_id = $1 AND id = $2")
                .bind(fixture.tenant.as_uuid())
                .bind(run_id)
                .fetch_one(&mut *tx)
                .await
                .expect("the run");
        tx.commit().await.expect("commit");
        status
    };
    assert_eq!(
        status, "queued",
        "⛔ a regrade run's work is `eval.regrade`: an outstanding-count filtered to \
         `eval.case.run` reports zero and the tick voids the run before its first job runs"
    );
}

// ── Unit 5: a pinned prompt recipe is an eval subject ─────────────────────────────────────

#[tokio::test]
#[allow(clippy::type_complexity)]
// @verify=PROMPT-U5
async fn a_literal_prompt_subject_compiles_the_environment_prompt_and_calls() {
    let db = common::TestDb::fresh().await;
    let _ = fx::stub_base();
    let fixture = fx::fixture(&db, &["classify: refund"]).await;
    conveyor_store::seed::prompts_for_tenant(&db.super_pool, fixture.tenant.as_uuid())
        .await
        .expect("seed the prompt catalogue");

    // The eval names `copilot_system@1`, while the round's `environment.prompt` snapshots
    // `prompt_audit@1`: the runner must honour the environment snapshot, not the eval's column.
    sqlx::query(
        "UPDATE eval
            SET subject_kind = 'prompt', entry_action = 'completions.create',
                prompt_ref = 'copilot_system@1'
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(fixture.tenant.as_uuid())
    .bind(fixture.eval_id)
    .execute(&db.super_pool)
    .await
    .expect("a prompt eval");
    sqlx::query("UPDATE eval_run SET environment = $3 WHERE tenant_id = $1 AND id = $2")
        .bind(fixture.tenant.as_uuid())
        .bind(fixture.run_id)
        .bind(json!({
            "entry_action": "completions.create",
            "prompt": "prompt_audit@1",
        }))
        .execute(&db.super_pool)
        .await
        .expect("the round's environment snapshot");

    let compiled =
        conveyor_actions::prompt::compile_for_audit(&db.runtime, fixture.tenant, "prompt_audit@1")
            .await
            .expect("the pinned literal recipe compiles");

    run_case(
        &db.runtime,
        "conveyor",
        fixture.tenant,
        fixture.run_id,
        fixture.cases[0],
        0,
    )
    .await
    .expect("the prompt case ran");

    let rows = fx::results(&db, &fixture).await;
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert_eq!(rows[0].status, "ok", "{rows:?}");
    assert_eq!(
        rows[0].grade,
        json!({"label_accuracy": 1.0}),
        "the compiled prompt's answer is graded like any other subject: {rows:?}"
    );

    // The ledger row carries the compiled recipe's identity, not a synthetic eval label.
    type PromptCallRow = (
        Option<String>,
        Option<String>,
        Option<String>,
        Option<String>,
        String,
    );
    let calls: Vec<PromptCallRow> = sqlx::query_as(
        "SELECT prompt_ref, prompt_version, prompt_sha256, call_role, caller_kind
           FROM inference_call
          WHERE tenant_id = $1 AND eval_run_id = $2",
    )
    .bind(fixture.tenant.as_uuid())
    .bind(fixture.run_id)
    .fetch_all(&db.super_pool)
    .await
    .expect("read the ledger");
    assert_eq!(calls.len(), 1, "one subject call: {calls:?}");
    let (prompt_ref, prompt_version, prompt_sha256, call_role, caller_kind) = &calls[0];
    assert_eq!(
        prompt_ref.as_deref(),
        Some("prompt_audit@1"),
        "environment.prompt is the recipe compiled"
    );
    assert_eq!(prompt_version.as_deref(), Some("1"));
    assert_eq!(prompt_sha256.as_deref(), Some(compiled.sha256.as_str()));
    assert_eq!(call_role.as_deref(), Some("subject"));
    assert_eq!(caller_kind, "eval");

    // The prompt call is recorded in an eval-run anchored context manifest with its eval slot.
    let mut tx = begin_scoped(&db.owner, fixture.tenant)
        .await
        .expect("scope");
    let manifest_calls: Vec<(
        String,
        String,
        String,
        Option<Uuid>,
        Option<i32>,
        Option<i32>,
    )> = sqlx::query_as(
        "SELECT c.action, c.prompt_ref, c.prompt_sha256, c.eval_case_id, c.eval_rep,
                c.eval_attempt
           FROM run_context_manifest m
           JOIN run_context_call c
             ON c.manifest_id = m.id AND c.tenant_id = m.tenant_id
          WHERE m.tenant_id = $1 AND m.eval_run_id = $2 AND m.run_id IS NULL
          ORDER BY c.call_index",
    )
    .bind(fixture.tenant.as_uuid())
    .bind(fixture.run_id)
    .fetch_all(&mut *tx)
    .await
    .expect("read the eval context manifest");
    tx.commit().await.expect("commit");
    assert_eq!(manifest_calls.len(), 1, "{manifest_calls:?}");
    let (action, prompt_ref, prompt_sha256, case_id, rep, attempt) = &manifest_calls[0];
    assert_eq!(action, "eval.prompt_subject");
    assert_eq!(prompt_ref, "prompt_audit@1");
    assert_eq!(prompt_sha256, &compiled.sha256);
    assert_eq!(*case_id, Some(fixture.cases[0]));
    assert_eq!(*rep, Some(0));
    assert_eq!(*attempt, Some(1));

    // The transcript's first turn is the compiled system prompt.
    let mut tx = begin_scoped(&db.owner, fixture.tenant)
        .await
        .expect("scope");
    let turns: Value = sqlx::query_scalar(
        "SELECT turns FROM eval_trace
          WHERE tenant_id = $1 AND eval_run_id = $2 LIMIT 1",
    )
    .bind(fixture.tenant.as_uuid())
    .bind(fixture.run_id)
    .fetch_one(&mut *tx)
    .await
    .expect("read the transcript");
    tx.commit().await.expect("commit");
    let array = turns.as_array().expect("a turn list");
    assert_eq!(array[0]["role"], "system", "{turns}");
    assert!(
        array[0]["content"]
            .as_str()
            .is_some_and(|text| text.contains("You audit prompts")),
        "the compiled recipe is the system turn: {turns}"
    );
    assert_eq!(array[1]["role"], "user", "{turns}");
}

#[tokio::test]
async fn a_fact_bearing_prompt_subject_is_refused_before_any_call() {
    let db = common::TestDb::fresh().await;
    let _ = fx::stub_base();
    let fixture = fx::fixture(&db, &["classify: refund"]).await;
    conveyor_store::seed::prompts_for_tenant(&db.super_pool, fixture.tenant.as_uuid())
        .await
        .expect("seed the prompt catalogue");

    // `agent@1` carries a required process section: v1 compiles only literal all-System
    // recipes, so this is refused by name before any model call.
    sqlx::query(
        "UPDATE eval
            SET subject_kind = 'prompt', entry_action = 'completions.create',
                prompt_ref = 'agent@1'
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(fixture.tenant.as_uuid())
    .bind(fixture.eval_id)
    .execute(&db.super_pool)
    .await
    .expect("a fact-bearing prompt eval");
    sqlx::query("UPDATE eval_run SET environment = $3 WHERE tenant_id = $1 AND id = $2")
        .bind(fixture.tenant.as_uuid())
        .bind(fixture.run_id)
        .bind(json!({"entry_action": "completions.create", "prompt": "agent@1"}))
        .execute(&db.super_pool)
        .await
        .expect("the environment snapshot");

    let failure = run_case(
        &db.runtime,
        "conveyor",
        fixture.tenant,
        fixture.run_id,
        fixture.cases[0],
        0,
    )
    .await
    .expect_err("a fact-bearing recipe is refused at v1");
    assert!(
        failure.permanent,
        "the refusal is configuration, not a transient failure: {failure:?}"
    );
    assert!(
        failure.message.contains("prompt_fact_bearing_unsupported"),
        "the refusal carries the typed code: {failure:?}"
    );
    assert!(
        fx::results(&db, &fixture).await.is_empty(),
        "no slot was written"
    );
    let errors = fx::attempt_errors(&db, &fixture).await;
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert_eq!(errors[0].1, "harness", "{errors:?}");
    let calls: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM inference_call WHERE tenant_id = $1 AND eval_run_id = $2",
    )
    .bind(fixture.tenant.as_uuid())
    .bind(fixture.run_id)
    .fetch_one(&db.super_pool)
    .await
    .expect("count ledger rows");
    assert_eq!(calls, 0, "no model call was made for a refused recipe");
    let manifests: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM run_context_manifest WHERE tenant_id = $1 AND eval_run_id = $2",
    )
    .bind(fixture.tenant.as_uuid())
    .bind(fixture.run_id)
    .fetch_one(&db.super_pool)
    .await
    .expect("count manifests");
    assert_eq!(
        manifests, 0,
        "a fact-bearing refusal records no context manifest"
    );
}

/// A recipe whose only non-`System` section is OPTIONAL (no required Process/Capability) is still
/// fact-bearing: `compile_for_audit` refuses it with the typed error and the driver records a
/// permanent harness failure without making any model call.
#[tokio::test]
async fn an_optional_non_system_section_is_still_fact_bearing_and_refused_before_any_call() {
    let db = common::TestDb::fresh().await;
    let _ = fx::stub_base();
    let fixture = fx::fixture(&db, &["classify: refund"]).await;
    conveyor_store::seed::prompts_for_tenant(&db.super_pool, fixture.tenant.as_uuid())
        .await
        .expect("seed the prompt catalogue");

    // A literal System section plus an OPTIONAL `knowledge` section: nothing is required, but the
    // knowledge section renders from run facts the audit has none of.
    let prompt_id: Uuid = sqlx::query_scalar(
        "INSERT INTO prompt (tenant_id, key, version, status, title)
         VALUES ($1, 'optional_fact_probe', 1, 'active', 'Optional fact probe')
         RETURNING id",
    )
    .bind(fixture.tenant.as_uuid())
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the probe recipe");
    sqlx::query(
        "INSERT INTO prompt_section
             (tenant_id, prompt_id, position, source_kind, required, template, selector)
         VALUES ($1, $2, 1, 'system', true, 'You classify refund requests.', '{}'::jsonb),
                ($1, $2, 2, 'knowledge', false, '', '{}'::jsonb)",
    )
    .bind(fixture.tenant.as_uuid())
    .bind(prompt_id)
    .execute(&db.super_pool)
    .await
    .expect("insert the probe recipe's sections");

    let refusal = match conveyor_actions::prompt::compile_for_audit(
        &db.runtime,
        fixture.tenant,
        "optional_fact_probe@1",
    )
    .await
    {
        Ok(_) => panic!("an optional non-System section is still fact-bearing"),
        Err(error) => error,
    };
    assert!(
        matches!(
            &refusal,
            conveyor_actions::prompt::PromptError::AuditNeedsRunFacts { .. }
        ),
        "compile_for_audit refuses the recipe as fact-bearing: {refusal:?}"
    );
    assert!(
        refusal.to_string().contains("needs run facts"),
        "the refusal names the reason: {refusal}"
    );

    sqlx::query(
        "UPDATE eval
            SET subject_kind = 'prompt', entry_action = 'completions.create',
                prompt_ref = 'optional_fact_probe@1'
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(fixture.tenant.as_uuid())
    .bind(fixture.eval_id)
    .execute(&db.super_pool)
    .await
    .expect("a fact-bearing prompt eval");
    sqlx::query("UPDATE eval_run SET environment = $3 WHERE tenant_id = $1 AND id = $2")
        .bind(fixture.tenant.as_uuid())
        .bind(fixture.run_id)
        .bind(json!({"entry_action": "completions.create", "prompt": "optional_fact_probe@1"}))
        .execute(&db.super_pool)
        .await
        .expect("the environment snapshot");

    let failure = run_case(
        &db.runtime,
        "conveyor",
        fixture.tenant,
        fixture.run_id,
        fixture.cases[0],
        0,
    )
    .await
    .expect_err("an optional fact-bearing section is refused at v1");
    assert!(
        failure.permanent,
        "the refusal is configuration, not a transient failure: {failure:?}"
    );
    assert!(
        failure.message.contains("prompt_fact_bearing_unsupported"),
        "the refusal carries the typed code: {failure:?}"
    );
    assert!(
        fx::results(&db, &fixture).await.is_empty(),
        "no slot was written"
    );
    let errors = fx::attempt_errors(&db, &fixture).await;
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert_eq!(errors[0].1, "harness", "{errors:?}");
    let calls: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM inference_call WHERE tenant_id = $1 AND eval_run_id = $2",
    )
    .bind(fixture.tenant.as_uuid())
    .bind(fixture.run_id)
    .fetch_one(&db.super_pool)
    .await
    .expect("count ledger rows");
    assert_eq!(calls, 0, "no model call was made for a refused recipe");
}

/// The event append joins the slot's transaction: when the outbox refuses the row, the write
/// rolls back (no unreported result survives) and the failure is returned RETRYABLE, so the
/// worker retries without re-buying the subject call. Once the fault is gone the same slot
/// records normally.
#[tokio::test]
async fn an_outbox_failure_rolls_back_the_slot_and_returns_a_retryable_failure() {
    let db = common::TestDb::fresh().await;
    let _ = fx::stub_base();
    let fixture = fx::fixture(&db, &["classify: refund"]).await;
    let case = fixture.cases[0];

    let function = common::install_raising_trigger(
        &db.owner,
        "eval_result_recorded_failure",
        "event",
        "INSERT",
        Some("NEW.type = 'eval_result.recorded'"),
        "forced eval_result.recorded append failure",
    )
    .await;

    let failure = run_case(
        &db.runtime,
        "conveyor",
        fixture.tenant,
        fixture.run_id,
        case,
        0,
    )
    .await
    .expect_err("the event append failure is surfaced, never discarded");
    assert!(
        !failure.permanent,
        "an outbox failure is retryable: {failure:?}"
    );
    assert!(
        failure.message.contains("eval_result.recorded outbox"),
        "the failure names the event that could not be appended: {}",
        failure.message
    );

    assert!(
        fx::results(&db, &fixture).await.is_empty(),
        "the transaction rolled back: no result row survived"
    );
    assert_eq!(
        fx::trace_count(&db, &fixture).await,
        0,
        "the transcript rolled back with the result"
    );
    let events: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM event
          WHERE type = 'eval_result.recorded' AND aggregate_id = $1",
    )
    .bind(fixture.run_id)
    .fetch_one(&db.super_pool)
    .await
    .expect("count eval_result.recorded events");
    assert_eq!(events, 0, "no unannounced event row survives the rollback");

    common::drop_raising_trigger(
        &db.owner,
        "eval_result_recorded_failure",
        "event",
        &function,
    )
    .await;

    run_case(
        &db.runtime,
        "conveyor",
        fixture.tenant,
        fixture.run_id,
        case,
        0,
    )
    .await
    .expect("after the fault is removed, the same slot records");
    assert_eq!(fx::results(&db, &fixture).await.len(), 1);
    assert_eq!(fx::trace_count(&db, &fixture).await, 1);
    let events: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM event
          WHERE type = 'eval_result.recorded' AND aggregate_id = $1",
    )
    .bind(fixture.run_id)
    .fetch_one(&db.super_pool)
    .await
    .expect("count eval_result.recorded events");
    assert_eq!(events, 1, "the success announces the result exactly once");
    assert!(
        fx::attempt_errors(&db, &fixture).await.is_empty(),
        "a write-transaction retry is not an attempt failure"
    );
}

// ── context-manifest eval slot: idempotency and conflict mapping ─────────────────────────

/// A prompt-subject fixture whose run snapshots `prompt_audit@1`.
async fn prompt_subject_fixture(db: &common::TestDb, cases: &[&str]) -> fx::Fixture {
    let fixture = fx::fixture(db, cases).await;
    store::seed::prompts_for_tenant(&db.super_pool, fixture.tenant.as_uuid())
        .await
        .expect("seed the prompt catalogue");
    sqlx::query(
        "UPDATE eval
            SET subject_kind = 'prompt', entry_action = 'completions.create',
                prompt_ref = 'prompt_audit@1'
          WHERE tenant_id = $1 AND id = $2",
    )
    .bind(fixture.tenant.as_uuid())
    .bind(fixture.eval_id)
    .execute(&db.super_pool)
    .await
    .expect("a prompt eval");
    sqlx::query("UPDATE eval_run SET environment = $3 WHERE tenant_id = $1 AND id = $2")
        .bind(fixture.tenant.as_uuid())
        .bind(fixture.run_id)
        .bind(json!({"entry_action": "completions.create", "prompt": "prompt_audit@1"}))
        .execute(&db.super_pool)
        .await
        .expect("the environment snapshot");
    fixture
}

/// Pre-record one eval slot call on the fixture's eval-run manifest.
async fn insert_slot_manifest_call(
    db: &common::TestDb,
    fixture: &fx::Fixture,
    prompt_ref: &str,
    prompt_version: &str,
    prompt_sha256: &str,
) -> Uuid {
    let manifest: Uuid = sqlx::query_scalar(
        "INSERT INTO run_context_manifest (tenant_id, eval_run_id)
         VALUES ($1, $2) RETURNING id",
    )
    .bind(fixture.tenant.as_uuid())
    .bind(fixture.run_id)
    .fetch_one(&db.super_pool)
    .await
    .expect("insert the eval-run manifest");
    sqlx::query(
        "INSERT INTO run_context_call
             (tenant_id, manifest_id, call_index, action, prompt_ref, prompt_version,
              prompt_sha256, eval_case_id, eval_rep, eval_attempt)
         VALUES ($1, $2, 1, 'eval.prompt_subject', $3, $4, $5, $6, 0, 1)",
    )
    .bind(fixture.tenant.as_uuid())
    .bind(manifest)
    .bind(prompt_ref)
    .bind(prompt_version)
    .bind(prompt_sha256)
    .bind(fixture.cases[0])
    .execute(&db.super_pool)
    .await
    .expect("insert the eval slot call");
    manifest
}

/// Re-delivering an already-recorded eval slot with the same prompt identity is idempotent: the
/// runner continues normally, no second manifest call is inserted, and the case records.
#[tokio::test]
async fn a_redelivered_eval_slot_manifest_is_idempotent_and_the_case_continues() {
    let db = common::TestDb::fresh().await;
    let _ = fx::stub_base();
    let fixture = prompt_subject_fixture(&db, &["classify: refund"]).await;
    let compiled =
        conveyor_actions::prompt::compile_for_audit(&db.runtime, fixture.tenant, "prompt_audit@1")
            .await
            .expect("the pinned literal recipe compiles");
    let prompt_ref = format!("{}@{}", compiled.key, compiled.version);
    insert_slot_manifest_call(
        &db,
        &fixture,
        &prompt_ref,
        &compiled.version,
        &compiled.sha256,
    )
    .await;

    run_case(
        &db.runtime,
        "conveyor",
        fixture.tenant,
        fixture.run_id,
        fixture.cases[0],
        0,
    )
    .await
    .expect("an idempotent re-delivery is not a failure");

    let rows = fx::results(&db, &fixture).await;
    assert_eq!(rows.len(), 1, "{rows:?}");
    assert_eq!(rows[0].status, "ok", "{rows:?}");
    assert_eq!(rows[0].grade, json!({"label_accuracy": 1.0}), "{rows:?}");
    let manifest_calls: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM run_context_call c
           JOIN run_context_manifest m
             ON m.id = c.manifest_id AND m.tenant_id = c.tenant_id
          WHERE m.tenant_id = $1 AND m.eval_run_id = $2 AND c.eval_case_id = $3",
    )
    .bind(fixture.tenant.as_uuid())
    .bind(fixture.run_id)
    .bind(fixture.cases[0])
    .fetch_one(&db.super_pool)
    .await
    .expect("count manifest calls");
    assert_eq!(
        manifest_calls, 1,
        "the idempotent re-delivery inserts no second manifest call"
    );
    let ledger_calls: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM inference_call WHERE tenant_id = $1 AND eval_run_id = $2",
    )
    .bind(fixture.tenant.as_uuid())
    .bind(fixture.run_id)
    .fetch_one(&db.super_pool)
    .await
    .expect("count ledger rows");
    assert_eq!(ledger_calls, 1, "the subject call ran normally");
}

/// A same-slot manifest recorded with a different prompt identity is a permanent harness
/// conflict: the attempt is not retried, writes no result, and makes no model call.
#[tokio::test]
async fn a_conflicting_eval_slot_manifest_is_a_permanent_harness_failure() {
    let db = common::TestDb::fresh().await;
    let _ = fx::stub_base();
    let fixture = prompt_subject_fixture(&db, &["classify: refund"]).await;
    let conflicting_sha = "c".repeat(64);
    insert_slot_manifest_call(&db, &fixture, "copilot_system@1", "1", &conflicting_sha).await;

    let failure = run_case(
        &db.runtime,
        "conveyor",
        fixture.tenant,
        fixture.run_id,
        fixture.cases[0],
        0,
    )
    .await
    .expect_err("a conflicting eval slot manifest is a typed conflict, not a retry");
    assert!(
        failure.permanent,
        "a conflicting slot identity is permanent, never an endlessly retryable serving fault: \
         {failure:?}"
    );
    assert!(
        failure.message.contains("context_manifest_conflict"),
        "the failure names the manifest conflict: {}",
        failure.message
    );
    assert!(
        failure.message.contains("harness"),
        "the failure carries the harness class: {}",
        failure.message
    );
    assert!(
        failure.message.contains("eval slot"),
        "the failure carries the conflict detail: {}",
        failure.message
    );

    let errors = fx::attempt_errors(&db, &fixture).await;
    assert_eq!(errors.len(), 1, "{errors:?}");
    assert_eq!(
        errors[0].1, "harness",
        "a manifest conflict is harness, never serving: {errors:?}"
    );
    assert!(
        fx::results(&db, &fixture).await.is_empty(),
        "no slot was written"
    );
    let ledger_calls: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM inference_call WHERE tenant_id = $1 AND eval_run_id = $2",
    )
    .bind(fixture.tenant.as_uuid())
    .bind(fixture.run_id)
    .fetch_one(&db.super_pool)
    .await
    .expect("count ledger rows");
    assert_eq!(
        ledger_calls, 0,
        "no model call is made when the manifest slot conflicts"
    );
    let recorded: Vec<(String, String)> = sqlx::query_as(
        "SELECT c.prompt_ref, c.prompt_sha256
           FROM run_context_call c
           JOIN run_context_manifest m
             ON m.id = c.manifest_id AND m.tenant_id = c.tenant_id
          WHERE m.tenant_id = $1 AND m.eval_run_id = $2 AND c.eval_case_id = $3",
    )
    .bind(fixture.tenant.as_uuid())
    .bind(fixture.run_id)
    .bind(fixture.cases[0])
    .fetch_all(&db.super_pool)
    .await
    .expect("read the manifest calls");
    assert_eq!(
        recorded,
        vec![("copilot_system@1".to_owned(), conflicting_sha)],
        "the conflicting delivery inserts no second call and leaves the recorded row unchanged"
    );
}
