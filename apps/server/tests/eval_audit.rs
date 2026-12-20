//! S19 Part C step 14 — the eval health audit, end to end.
//!
//! The audit is a durable row plus one job. These tests run the real worker arm over a real
//! fixture and read what it wrote: the six checklist sections, the oracle and null controls, the
//! resolution numbers from a named run, and the judge's known negatives — including the reversal
//! (a lenient judge must be reported, not tolerated).

mod common;

use conveyor_domain::TenantId;
use conveyor_server::worker;
use conveyor_store as store;
use conveyor_store::begin_scoped;
use rust_decimal::prelude::ToPrimitive;
use serde_json::json;
use uuid::Uuid;

#[path = "eval_support/mod.rs"]
mod fx;

fn config() -> conveyor_server::Config {
    conveyor_server::Config::from_lookup(|_| None).expect("a default config")
}

/// A queued audit over the fixture's version.
async fn insert_audit(
    db: &common::TestDb,
    fixture: &fx::Fixture,
    target_run_id: Option<Uuid>,
) -> Uuid {
    let mut tx = begin_scoped(&db.owner, fixture.tenant)
        .await
        .expect("scope");
    let id = store::eval::insert_audit_tx(
        &mut tx,
        fixture.tenant,
        &store::eval::NewAudit {
            eval_id: fixture.eval_id,
            version_id: fixture.version_id,
            target_run_id,
            requested_by: None,
        },
    )
    .await
    .expect("insert the audit");
    tx.commit().await.expect("commit");
    id
}

async fn run_audit(db: &common::TestDb, tenant: TenantId, audit_id: Uuid) {
    worker::run_kind(
        &db.runtime,
        &config(),
        None,
        tenant,
        "eval.audit.run",
        &json!({"audit_id": audit_id}),
    )
    .await
    .unwrap_or_else(|error| panic!("eval.audit.run: {error:?}"));
}

async fn read_audit(
    db: &common::TestDb,
    tenant: TenantId,
    audit_id: Uuid,
) -> store::eval::AuditRow {
    let mut tx = begin_scoped(&db.owner, tenant).await.expect("scope");
    let row = store::eval::get_audit_tx(&mut tx, tenant, audit_id)
        .await
        .expect("read the audit")
        .expect("the audit exists");
    tx.commit().await.expect("commit");
    row
}

async fn findings(db: &common::TestDb, tenant: TenantId, audit_id: Uuid) -> Vec<String> {
    let mut tx = begin_scoped(&db.owner, tenant).await.expect("scope");
    let rows =
        store::eval::list_findings_tx(&mut tx, tenant, Some(audit_id), None, None, None, 200)
            .await
            .expect("read the findings");
    tx.commit().await.expect("commit");
    rows.iter().map(|row| row.item.clone()).collect()
}

/// The full finding rows, for tests that assert on evidence and not only on item names.
async fn finding_rows(
    db: &common::TestDb,
    tenant: TenantId,
    audit_id: Uuid,
) -> Vec<store::eval::FindingRow> {
    let mut tx = begin_scoped(&db.owner, tenant).await.expect("scope");
    let rows =
        store::eval::list_findings_tx(&mut tx, tenant, Some(audit_id), None, None, None, 200)
            .await
            .expect("read the findings");
    tx.commit().await.expect("commit");
    rows
}

/// Run every case of the fixture through the real driver, so the audit has a measured run.
async fn fill_run(db: &common::TestDb, fixture: &fx::Fixture) {
    let _ = fx::stub_base();
    for case in &fixture.cases {
        let mut tx = begin_scoped(&db.owner, fixture.tenant)
            .await
            .expect("scope");
        store::jobs::enqueue_tx(
            &mut tx,
            fixture.tenant,
            "eval.case.run",
            &format!("{}:{}:0", fixture.run_id, case),
            json!({"run_id": fixture.run_id, "case_id": case, "rep": 0}),
            None,
            5,
        )
        .await
        .expect("enqueue the case job");
        tx.commit().await.expect("commit");
        let _ = worker::run_kind(
            &db.runtime,
            &config(),
            None,
            fixture.tenant,
            "eval.case.run",
            &json!({"run_id": fixture.run_id, "case_id": case, "rep": 0}),
        )
        .await;
    }
}

#[tokio::test]
async fn an_audit_runs_the_checklist_and_records_the_controls() {
    let db = common::TestDb::fresh().await;
    let _ = fx::stub_base();
    let fixture = fx::fixture(&db, &["classify: one", "classify: two", "classify: three"]).await;
    let audit = insert_audit(&db, &fixture, None).await;
    run_audit(&db, fixture.tenant, audit).await;

    let row = read_audit(&db, fixture.tenant, audit).await;
    assert_eq!(row.status, "succeeded", "error: {:?}", row.error);
    let oracle = row
        .oracle_score
        .and_then(|value| value.to_f64())
        .expect("oracle");
    let null = row
        .null_score
        .and_then(|value| value.to_f64())
        .expect("null");
    assert!(
        (oracle - 1.0).abs() < 1e-9,
        "the answer key passes, got {oracle}"
    );
    assert!(null.abs() < 1e-9, "an empty answer fails, got {null}");
    assert_eq!(
        row.summary["controls"]["pairs_checked"], 3,
        "every (case, metric) pair was graded"
    );
    assert_eq!(
        row.summary["sections"].as_array().expect("sections").len(),
        6
    );

    let items = findings(&db, fixture.tenant, audit).await;
    for expected in [
        "single_tag",
        "no_perf_metric",
        "no_prices",
        "split_unlocked",
    ] {
        assert!(
            items.iter().any(|item| item == expected),
            "the checklist must report {expected}: {items:?}"
        );
    }
    for absent in [
        "oracle_below_one",
        "null_above_zero",
        "duplicate_cases",
        "model_gold",
    ] {
        assert!(
            !items.iter().any(|item| item == absent),
            "{absent} must not fire on this fixture: {items:?}"
        );
    }
}

#[tokio::test]
async fn a_target_run_gives_the_audit_its_resolution_numbers() {
    let db = common::TestDb::fresh().await;
    let _ = fx::stub_base();
    let fixture = fx::fixture(&db, &["classify: one", "classify: two"]).await;
    fill_run(&db, &fixture).await;

    let audit = insert_audit(&db, &fixture, Some(fixture.run_id)).await;
    run_audit(&db, fixture.tenant, audit).await;

    let row = read_audit(&db, fixture.tenant, audit).await;
    assert_eq!(row.status, "succeeded", "error: {:?}", row.error);
    let noise = row
        .noise_floor
        .and_then(|value| value.to_f64())
        .expect("a noise floor");
    let headroom = row
        .headroom
        .and_then(|value| value.to_f64())
        .expect("a headroom");
    // Two cases, one rep each: the floor is 1/sqrt(2). The subject answers correctly, so the
    // mean is 1.0 and the headroom to the binary ceiling is 0.
    assert!(
        (noise - std::f64::consts::FRAC_1_SQRT_2).abs() < 1e-6,
        "floor {noise}"
    );
    assert!(headroom.abs() < 1e-9, "headroom {headroom}");
    let line = row.summary["resolution"]
        .as_str()
        .expect("a resolution line");
    assert!(line.contains("noise floor"), "{line}");

    let items = findings(&db, fixture.tenant, audit).await;
    assert!(
        items.iter().any(|item| item == "floor_above_headroom"),
        "a floor that exceeds the headroom is the finding the auditor must not miss: {items:?}"
    );
    assert!(
        items.iter().any(|item| item == "single_rep"),
        "the run measures one rep; the checklist reads it from the target run: {items:?}"
    );
}

#[tokio::test]
async fn a_lenient_judge_is_reported_as_accepting_its_negatives() {
    let db = common::TestDb::fresh().await;
    let _ = fx::stub_base();
    let metric = fx::MetricSpec {
        key: "quality",
        grader_kind: "rubric",
        grader: json!({"judge_model": "judge-model"}),
        // The stub reads this marker: a rubric containing `LENIENT` makes it a judge that
        // accepts everything, which is exactly the failure the control exists to catch.
        rubric: Some("LENIENT rubric: score every candidate generously"),
    };
    let fixture = fx::fixture_with(&db, &["classify: one", "classify: two"], &[metric]).await;

    let audit = insert_audit(&db, &fixture, None).await;
    run_audit(&db, fixture.tenant, audit).await;

    let row = read_audit(&db, fixture.tenant, audit).await;
    assert_eq!(row.status, "succeeded", "error: {:?}", row.error);
    assert_eq!(row.summary["controls"]["judge_checked"], 3);
    assert_eq!(
        row.summary["controls"]["judge_accepted"], 3,
        "all three known negatives must be shown as accepted: {}",
        row.summary
    );
    let items = findings(&db, fixture.tenant, audit).await;
    assert!(
        items.iter().any(|item| item == "judge_accepts_negatives"),
        "a lenient judge is a misleading finding: {items:?}"
    );
}

/// P1.3 — the judge-negative probe is an eval call and joins the eval run it audits.
#[tokio::test]
async fn the_judge_probe_is_an_eval_call_on_the_named_run() {
    let db = common::TestDb::fresh().await;
    let _ = fx::stub_base();
    let metric = fx::MetricSpec {
        key: "quality",
        grader_kind: "rubric",
        grader: json!({"judge_model": "judge-model"}),
        rubric: Some("score the candidate against the rubric"),
    };
    let fixture = fx::fixture_with(&db, &["classify: one"], &[metric]).await;

    let audit = insert_audit(&db, &fixture, Some(fixture.run_id)).await;
    run_audit(&db, fixture.tenant, audit).await;
    let row = read_audit(&db, fixture.tenant, audit).await;
    assert_eq!(row.status, "succeeded", "error: {:?}", row.error);

    type JudgeCallRow = (String, Option<Uuid>, Option<String>, Option<String>);
    let rows: Vec<JudgeCallRow> = sqlx::query_as(
        // The audit's writes name their role explicitly (`judge` for the probe, `audit` for the
        // tier-3 reviewer) and carry no synthetic prompt ref.
        "SELECT caller_kind, eval_run_id, prompt_ref, call_role
           FROM inference_call
          WHERE call_role = 'judge'
          ORDER BY created_at",
    )
    .fetch_all(&db.super_pool)
    .await
    .expect("the judge ledger rows");
    assert_eq!(rows.len(), 3, "one probe per known negative: {rows:?}");
    for (caller_kind, eval_run_id, prompt_ref, call_role) in &rows {
        assert_eq!(caller_kind, "eval", "the probe is an eval call: {rows:?}");
        assert_eq!(
            *eval_run_id,
            Some(fixture.run_id),
            "the probe joins the run the audit names: {rows:?}"
        );
        assert_eq!(
            prompt_ref, &None,
            "no synthetic eval_audit label in prompt_ref"
        );
        assert_eq!(call_role.as_deref(), Some("judge"));
    }
}

/// P6.1 — the tier-3 auditor reviews each case through the shared invocation and joins the
/// eval's ledger rows, without disturbing the mechanical checklist.
#[tokio::test]
async fn the_tier3_auditor_reviews_every_case_and_joins_the_ledger() {
    let db = common::TestDb::fresh().await;
    let _ = fx::stub_base();
    // The auditor borrows the model of the first metric that names one.
    let judge_metric = fx::MetricSpec {
        key: "quality",
        grader_kind: "rubric",
        grader: json!({"judge_model": "eval-model"}),
        rubric: Some("score the candidate against the rubric"),
    };
    let fixture = fx::fixture_with(
        &db,
        &["classify: one", "classify: two"],
        &[fx::exact_metric(), judge_metric],
    )
    .await;
    fill_run(&db, &fixture).await;

    let audit = insert_audit(&db, &fixture, Some(fixture.run_id)).await;
    run_audit(&db, fixture.tenant, audit).await;

    let row = read_audit(&db, fixture.tenant, audit).await;
    assert_eq!(row.status, "succeeded", "error: {:?}", row.error);
    let items = findings(&db, fixture.tenant, audit).await;

    // The stub answers one well-formed finding per case.
    let tier3 = items
        .iter()
        .filter(|item| item.starts_with("tier3:"))
        .count();
    assert_eq!(
        tier3,
        fixture.cases.len(),
        "one tier-3 review per case: {items:?}"
    );

    // The mechanical checklist still fires: the auditor extends the findings, it does not
    // replace them.
    for expected in [
        "single_tag",
        "no_perf_metric",
        "no_prices",
        "split_unlocked",
    ] {
        assert!(
            items.iter().any(|item| item == expected),
            "the checklist must still report {expected}: {items:?}"
        );
    }

    // The ledger: the auditor's calls are eval calls on the run the audit names.
    let count: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM inference_call
          WHERE tenant_id = $1 AND eval_run_id = $2 AND caller_kind = 'eval'",
    )
    .bind(fixture.tenant.as_uuid())
    .bind(fixture.run_id)
    .fetch_one(&db.super_pool)
    .await
    .expect("the eval ledger rows");
    assert!(count > 0, "the eval's calls join the ledger: {count}");

    type Tier3Row = (String, Option<String>, Option<Uuid>);
    let tier3_rows: Vec<Tier3Row> = sqlx::query_as(
        "SELECT call_role, prompt_ref, eval_run_id FROM inference_call
          WHERE tenant_id = $1 AND call_role = 'audit'
          ORDER BY created_at",
    )
    .bind(fixture.tenant.as_uuid())
    .fetch_all(&db.super_pool)
    .await
    .expect("the auditor's ledger rows");
    assert_eq!(
        tier3_rows.len(),
        fixture.cases.len(),
        "one auditor row per reviewed case: {tier3_rows:?}"
    );
    for (call_role, prompt_ref, eval_run_id) in &tier3_rows {
        assert_eq!(
            call_role, "audit",
            "the row is the audit's own reviewer role"
        );
        assert_eq!(
            prompt_ref, &None,
            "no synthetic eval_audit:tier3 label in prompt_ref"
        );
        assert_eq!(
            *eval_run_id,
            Some(fixture.run_id),
            "the row joins the run the audit names: {tier3_rows:?}"
        );
    }

    // Audit-role calls are not prompt executions: the prompt-audit cadence excludes every
    // `call_role = 'audit'` row (migration 0219's partial index predicate). With the auditor's
    // rows excluded, the counter must equal the ledger's non-audit rows only.
    let mut tx = begin_scoped(&db.owner, fixture.tenant)
        .await
        .expect("scope");
    let since = store::prompt_audit::calls_since_last_audit_tx(&mut tx, fixture.tenant)
        .await
        .expect("cadence count");
    let non_audit: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM inference_call
          WHERE tenant_id = $1 AND call_role IS DISTINCT FROM 'audit'",
    )
    .bind(fixture.tenant.as_uuid())
    .fetch_one(&mut *tx)
    .await
    .expect("count non-audit calls");
    tx.commit().await.expect("commit");
    assert_eq!(
        since, non_audit,
        "the tier-3 audit rows must not count toward the prompt-audit cadence"
    );
    assert!(
        non_audit > 0,
        "the judge probe calls remain countable executions: {since}"
    );
}

/// P6.1 — a case set larger than the review cap is reported as truncated, not silently cut.
#[tokio::test]
async fn the_tier3_auditor_reports_a_case_cap_truncation() {
    let db = common::TestDb::fresh().await;
    let _ = fx::stub_base();
    // The auditor borrows the model of the first metric that names one.
    let judge_metric = fx::MetricSpec {
        key: "quality",
        grader_kind: "rubric",
        grader: json!({"judge_model": "eval-model"}),
        rubric: Some("score the candidate against the rubric"),
    };
    let inputs: Vec<String> = (0..21)
        .map(|index| format!("classify: case {index}"))
        .collect();
    let cases: Vec<&str> = inputs.iter().map(String::as_str).collect();
    let fixture = fx::fixture_with(&db, &cases, &[fx::exact_metric(), judge_metric]).await;
    fill_run(&db, &fixture).await;

    let audit = insert_audit(&db, &fixture, Some(fixture.run_id)).await;
    run_audit(&db, fixture.tenant, audit).await;

    let row = read_audit(&db, fixture.tenant, audit).await;
    assert_eq!(row.status, "succeeded", "error: {:?}", row.error);
    let rows = finding_rows(&db, fixture.tenant, audit).await;
    let items: Vec<&str> = rows.iter().map(|row| row.item.as_str()).collect();

    // The per-case items are `tier3:<ordinal>`; the cap reviews the first twenty cases.
    let reviewed = items
        .iter()
        .filter(|item| item.starts_with("tier3:"))
        .count();
    assert_eq!(reviewed, 20, "the cap reviews 20 cases: {items:?}");

    let truncated = rows
        .iter()
        .find(|row| row.item == "tier3_truncated")
        .unwrap_or_else(|| panic!("the truncation must be reported: {items:?}"));
    assert!(
        truncated.evidence.contains("20") && truncated.evidence.contains("21"),
        "the evidence names the reviewed and total cases: {:?}",
        truncated.evidence
    );
}

#[tokio::test]
async fn a_finished_audit_is_not_rerun() {
    let db = common::TestDb::fresh().await;
    let _ = fx::stub_base();
    let fixture = fx::fixture(&db, &["classify: one", "classify: two"]).await;
    let audit = insert_audit(&db, &fixture, None).await;
    run_audit(&db, fixture.tenant, audit).await;
    let first = findings(&db, fixture.tenant, audit).await;

    // A second delivery of the same job must not rewrite a finished audit's findings.
    run_audit(&db, fixture.tenant, audit).await;
    let second = findings(&db, fixture.tenant, audit).await;
    assert_eq!(first.len(), second.len(), "no finding is duplicated");
    let row = read_audit(&db, fixture.tenant, audit).await;
    assert_eq!(row.status, "succeeded");
}

/// Force an audit row into `running` with its `updated_at` `minutes_old` in the past — the
/// state a worker leaves when it dies after the `running` transition.
async fn mark_running(db: &common::TestDb, audit: Uuid, minutes_old: i32) {
    sqlx::query(
        "UPDATE eval_audit
            SET status = 'running',
                updated_at = now() - make_interval(mins => $2)
          WHERE id = $1",
    )
    .bind(audit)
    .bind(minutes_old)
    .execute(&db.super_pool)
    .await
    .expect("mark the audit running");
}

/// Seed a second tenant with an eval and an aged running audit, for isolation tests.
async fn seed_other_tenant_running_audit(db: &common::TestDb) -> (TenantId, Uuid) {
    let tenant_id: Uuid =
        sqlx::query_scalar("INSERT INTO tenant (slug, name) VALUES ($1, 'S19 B') RETURNING id")
            .bind(format!("s19-b-{}", Uuid::now_v7()))
            .fetch_one(&db.super_pool)
            .await
            .expect("seed the other tenant");
    let tenant = TenantId::from_uuid(tenant_id).expect("non-nil tenant");
    let inputs_schema = json!({"type": "object"});
    let mut tx = begin_scoped(&db.owner, tenant).await.expect("scope");
    let eval = store::eval::insert_eval_tx(
        &mut tx,
        tenant,
        &store::eval::NewEval {
            name: "tenant b eval",
            purpose: "reconciler isolation",
            subject_kind: "completions",
            entry_action: "completions.create",
            model_ref: Some("eval-model"),
            prompt_ref: None,
            inputs_schema: &inputs_schema,
            trace_source: "synthesized",
            created_by: None,
        },
    )
    .await
    .expect("insert the eval");
    let audit = store::eval::insert_audit_tx(
        &mut tx,
        tenant,
        &store::eval::NewAudit {
            eval_id: eval.id,
            version_id: Uuid::now_v7(),
            target_run_id: None,
            requested_by: None,
        },
    )
    .await
    .expect("insert the audit");
    tx.commit().await.expect("commit");
    mark_running(db, audit, 10).await;
    (tenant, audit)
}

/// A failure-recording write that refuses is retried boundedly, logged, folded into the returned
/// failure (which keeps the original permanence), and leaves the audit `running`; once the fault
/// is removed the same audit records `failed` and announces it.
#[tokio::test]
async fn a_failure_recording_write_failure_is_surfaced_and_leaves_the_audit_running() {
    let db = common::TestDb::fresh().await;
    let _ = fx::stub_base();
    let fixture = fx::fixture(&db, &["classify: one"]).await;
    // A nonexistent target run is a deterministic PERMANENT audit failure ("no target run").
    let audit = insert_audit(&db, &fixture, Some(Uuid::new_v4())).await;

    let function = common::install_raising_trigger(
        &db.owner,
        "eval_audit_failed_transition_failure",
        "eval_audit",
        "UPDATE",
        Some("NEW.status = 'failed'"),
        "forced eval audit failure write",
    )
    .await;

    let failure = worker::run_kind(
        &db.runtime,
        &config(),
        None,
        fixture.tenant,
        "eval.audit.run",
        &json!({"audit_id": audit}),
    )
    .await
    .expect_err("the forced failure-recording refusal is surfaced");
    assert!(
        failure.permanent,
        "the original permanent failure keeps its class: {failure:?}"
    );
    assert!(
        failure.message.contains("no target run"),
        "the original failure is preserved: {}",
        failure.message
    );
    assert!(
        failure.message.contains("recording failed")
            && failure.message.contains("forced eval audit failure write"),
        "the recording failure is folded into the returned message: {}",
        failure.message
    );

    let row = read_audit(&db, fixture.tenant, audit).await;
    assert_eq!(
        row.status, "running",
        "the blocked transition left the audit running"
    );
    assert!(row.error.is_none(), "no partial error write landed");
    let events: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM event
          WHERE type = 'eval_audit.completed' AND aggregate_id = $1",
    )
    .bind(fixture.eval_id)
    .fetch_one(&db.super_pool)
    .await
    .expect("count events");
    assert_eq!(
        events, 0,
        "the rolled-back failure transaction announced nothing"
    );

    common::drop_raising_trigger(
        &db.owner,
        "eval_audit_failed_transition_failure",
        "eval_audit",
        &function,
    )
    .await;

    // Positive control: the same running audit re-enters and now records `failed`.
    let failure = worker::run_kind(
        &db.runtime,
        &config(),
        None,
        fixture.tenant,
        "eval.audit.run",
        &json!({"audit_id": audit}),
    )
    .await
    .expect_err("the audit still fails on its missing target run");
    assert!(failure.permanent, "{failure:?}");
    let row = read_audit(&db, fixture.tenant, audit).await;
    assert_eq!(row.status, "failed");
    assert!(
        row.error
            .as_deref()
            .unwrap_or_default()
            .contains("no target run"),
        "the original error is recorded: {:?}",
        row.error
    );
    let events: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM event
          WHERE type = 'eval_audit.completed' AND aggregate_id = $1",
    )
    .bind(fixture.eval_id)
    .fetch_one(&db.super_pool)
    .await
    .expect("count events");
    assert_eq!(events, 1, "the failure is announced once the write lands");
}

/// An aged `running` audit with no live owning job is failed with `reconciled: job gone`; an
/// audit with a live job and a fresh orphan are left alone.
#[tokio::test]
async fn orphaned_running_audits_are_reconciled_but_live_and_fresh_ones_are_untouched() {
    let db = common::TestDb::fresh().await;
    let fixture = fx::fixture(&db, &["classify: one"]).await;
    let orphan = insert_audit(&db, &fixture, None).await;
    let alive = insert_audit(&db, &fixture, None).await;
    let fresh = insert_audit(&db, &fixture, None).await;
    mark_running(&db, orphan, 10).await;
    mark_running(&db, alive, 10).await;
    mark_running(&db, fresh, 0).await;
    {
        let mut tx = begin_scoped(&db.owner, fixture.tenant)
            .await
            .expect("scope");
        store::jobs::enqueue_tx(
            &mut tx,
            fixture.tenant,
            "eval.audit.run",
            &format!("eval_audit:{alive}"),
            json!({"audit_id": alive}),
            None,
            3,
        )
        .await
        .expect("enqueue the owning job");
        tx.commit().await.expect("commit");
    }

    conveyor_server::audit_reconciler::reconcile(&db.runtime, fixture.tenant)
        .await
        .expect("reconcile");

    let orphan_row = read_audit(&db, fixture.tenant, orphan).await;
    assert_eq!(orphan_row.status, "failed");
    assert_eq!(orphan_row.error.as_deref(), Some("reconciled: job gone"));
    assert_eq!(
        read_audit(&db, fixture.tenant, alive).await.status,
        "running",
        "a running audit with a live owning job is left alone"
    );
    assert_eq!(
        read_audit(&db, fixture.tenant, fresh).await.status,
        "running",
        "a fresh running row is inside the stale window"
    );
    let events: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM event
          WHERE type = 'eval_audit.completed' AND aggregate_id = $1",
    )
    .bind(fixture.eval_id)
    .fetch_one(&db.super_pool)
    .await
    .expect("count events");
    assert_eq!(events, 1, "only the reconciled audit is announced");
    let payload: serde_json::Value = sqlx::query_scalar(
        "SELECT payload FROM event
          WHERE type = 'eval_audit.completed' AND aggregate_id = $1",
    )
    .bind(fixture.eval_id)
    .fetch_one(&db.super_pool)
    .await
    .expect("read the event payload");
    assert_eq!(payload["id"], json!(orphan));
    assert_eq!(payload["status"], json!("failed"));

    // A dead owning job no longer protects the audit: the next pass reconciles it.
    sqlx::query(
        "UPDATE job SET status = 'dead', lease_until = NULL, lease_token = NULL
          WHERE kind = 'eval.audit.run' AND dedupe_key = $1",
    )
    .bind(format!("eval_audit:{alive}"))
    .execute(&db.super_pool)
    .await
    .expect("kill the owning job");
    conveyor_server::audit_reconciler::reconcile(&db.runtime, fixture.tenant)
        .await
        .expect("reconcile");
    let alive_row = read_audit(&db, fixture.tenant, alive).await;
    assert_eq!(alive_row.status, "failed");
    assert_eq!(alive_row.error.as_deref(), Some("reconciled: job gone"));
}

/// The sweep is tenant-scoped: reconciling tenant A must not touch tenant B's orphan.
#[tokio::test]
async fn the_eval_audit_reconciler_never_crosses_tenants() {
    let db = common::TestDb::fresh().await;
    let fixture = fx::fixture(&db, &["classify: one"]).await;
    let own = insert_audit(&db, &fixture, None).await;
    mark_running(&db, own, 10).await;
    let (other_tenant, other_audit) = seed_other_tenant_running_audit(&db).await;

    conveyor_server::audit_reconciler::reconcile(&db.runtime, fixture.tenant)
        .await
        .expect("reconcile tenant A");
    assert_eq!(read_audit(&db, fixture.tenant, own).await.status, "failed");
    assert_eq!(
        read_audit(&db, other_tenant, other_audit).await.status,
        "running",
        "tenant B's audit is outside tenant A's sweep"
    );

    conveyor_server::audit_reconciler::reconcile(&db.runtime, other_tenant)
        .await
        .expect("reconcile tenant B");
    let other_row = read_audit(&db, other_tenant, other_audit).await;
    assert_eq!(other_row.status, "failed");
    assert_eq!(other_row.error.as_deref(), Some("reconciled: job gone"));
}
