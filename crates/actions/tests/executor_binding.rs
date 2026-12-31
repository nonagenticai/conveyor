//! conveyor#1693 — executed evidence comes only from a registered executor's own bound job.
//!
//! SPEC_V2 §5.8: a step's declaration is the workflow author's claim. Only the scenario
//! executor's own runner attempt turns it into `executed` evidence, and that attempt must have
//! run exactly the card's cited scenario. (An agent step's recorded keys never count: owner
//! ruling 2026-12-30, conveyor#4591.) The
//! registry is `crate::scenario_executor`; the binding is the attempt's instruction — `kind`,
//! `params.feature` and `params.scenario`.
//!
//! `cargo test -p conveyor-actions --test executor_binding`.

use crate::support;

use conveyor_store::begin_scoped;
use serde_json::json;
use support::work_package::*;
use uuid::Uuid;

fn assert_unmet(error: &conveyor_actions::ActionError, scenario: &str) {
    assert_eq!(error.status, 422, "{}", error.detail);
    assert_eq!(error.code, "work_package_evidence_unmet");
    assert!(
        error.detail.contains(scenario),
        "the refusal names the scenario: {}",
        error.detail
    );
}

/// A succeeded attempt whose instruction carries **no** binding — the shape every fabricated
/// runner row had before #1693. It proves nothing even with the right action, kind and report.
async fn record_unbound_runner_step(
    pg: &support::Pg,
    seeded: &support::Seeded,
    run: &str,
    key: &str,
    status: &str,
    report: Option<&str>,
) -> Uuid {
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope");
    let job_id = conveyor_store::jobs::enqueue_tx(
        &mut tx,
        seeded.tenant,
        conveyor_actions::media::RUN_GHERKIN,
        &Uuid::now_v7().to_string(),
        json!({}),
        None,
        2,
    )
    .await
    .expect("enqueue the media job")
    .expect("a fresh job");
    tx.commit().await.expect("commit");
    let step = record_step(
        pg,
        seeded,
        run,
        key,
        conveyor_actions::media::RUN_GHERKIN,
        json!({"job_id": job_id.to_string(), "kind": conveyor_actions::media::RUN_GHERKIN}),
    )
    .await;
    let result = match report {
        Some(name) => json!({"artefacts": [{"name": name}]}),
        None => json!(null),
    };
    sqlx::query(
        "INSERT INTO runner_run
             (tenant_id, job_id, attempt, image, namespace, job_name, instruction, status,
              progress, result)
         VALUES ($1, $2, 1, 'media', 'ns', 'job', '{}'::jsonb, $3, '{}'::jsonb, $4)",
    )
    .bind(seeded.tenant_id)
    .bind(job_id)
    .bind(status)
    .bind(result)
    .execute(&pg.super_pool)
    .await
    .expect("the runner attempt");
    step
}

/// @verify=exec-registry — a registered executor's attempt derives evidence and an unregistered
/// action never does, even when it names a real succeeded job.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_registered_executor_derives_evidence_and_an_unregistered_action_never_does() {
    let (pg, seeded) = fixture().await;
    seed_delivery_card_type(&pg, &seeded).await;
    let (board, active, _done) = board_and_lanes(&pg, &seeded).await;

    // Registered: media.run_gherkin, bound to this card's scenario, succeeded with the report.
    let (card, _version) = create_card_of_type(&pg, &seeded, &board, &active, "delivery").await;
    let spec = put_spec(&pg, &seeded, &card, ONE_SCENARIO, None).await;
    assert_eq!(spec.status, 200, "{}", spec.body);
    let run = run_to_success(&pg, &seeded, &card, &["one-spec-per-card"]).await;
    let step = record_runner_step(&pg, &seeded, &card, &run, "one-spec-per-card").await;

    let gate = request_scenario_gate(&pg, &seeded, &card, json!([]))
        .await
        .expect("the registered executor's bound attempt derives evidence");
    assert_eq!(gate.status, 200, "{}", gate.body);
    let (evidence, source) = approval_meta(&pg, &seeded, &text(output(&gate.body), "id")).await;
    let evidence = evidence.expect("the derived evidence is on the approval");
    let rows = evidence.as_array().expect("evidence is an array");
    assert_eq!(rows.len(), 1, "{evidence}");
    assert_eq!(rows[0]["scenario"], json!("one-spec-per-card"));
    assert_eq!(rows[0]["step_id"], json!(step.to_string()));
    assert_eq!(source.as_deref(), Some("executed"));

    // Unregistered: publish.status names a job that really succeeded, but the action is not a
    // scenario executor, so the attempt proves nothing.
    let (other, _version) = create_card_of_type(&pg, &seeded, &board, &active, "delivery").await;
    let spec = put_spec(&pg, &seeded, &other, ONE_SCENARIO, None).await;
    assert_eq!(spec.status, 200, "{}", spec.body);
    let run = run_to_success(&pg, &seeded, &other, &["one-spec-per-card"]).await;
    let _step = record_referenced_job_step(&pg, &seeded, &run, "one-spec-per-card").await;

    let refused = request_scenario_gate(&pg, &seeded, &other, json!([]))
        .await
        .expect_err("an unregistered action proves nothing, even with a succeeded job");
    assert_unmet(&refused, "one-spec-per-card");
}

/// @verify=exec-foreign-card — a job dispatched for another card proves nothing, even when the
/// two cards author byte-identical scenario text: the instruction's `card_id` is the binding.
/// A step on this card that cites an attempt dispatched for another card cannot close it.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_job_dispatched_for_another_card_proves_nothing() {
    let (pg, seeded) = fixture().await;
    seed_delivery_card_type(&pg, &seeded).await;
    let (board, active, _done) = board_and_lanes(&pg, &seeded).await;

    let (card, _version) = create_card_of_type(&pg, &seeded, &board, &active, "delivery").await;
    let spec = put_spec(&pg, &seeded, &card, ONE_SCENARIO, None).await;
    assert_eq!(spec.status, 200, "{}", spec.body);
    let run = run_to_success(&pg, &seeded, &card, &["one-spec-per-card"]).await;

    let (foreign, _version) = create_card_of_type(&pg, &seeded, &board, &active, "delivery").await;
    // Byte-identical authored text: only the instruction's card id can tell the two jobs apart,
    // so a gate that compares the feature and scenario name alone would accept this attempt.
    let spec = put_spec(&pg, &seeded, &foreign, ONE_SCENARIO, None).await;
    assert_eq!(spec.status, 200, "{}", spec.body);
    let foreign_params = single_scenario_params(&pg, &seeded, &foreign).await;
    let own_params = single_scenario_params(&pg, &seeded, &card).await;
    assert_eq!(
        foreign_params["feature"], own_params["feature"],
        "the two cards' selected features are byte-identical"
    );
    assert_eq!(foreign_params["scenario"], own_params["scenario"]);
    assert_ne!(foreign_params["card_id"], own_params["card_id"]);

    let _step = record_bound_runner_step(
        &pg,
        &seeded,
        &run,
        "one-spec-per-card",
        conveyor_actions::media::RUN_GHERKIN,
        conveyor_actions::media::RUN_GHERKIN,
        foreign_params,
        "succeeded",
        Some(conveyor_actions::media::GHERKIN_REPORT),
    )
    .await;

    let refused = request_scenario_gate(&pg, &seeded, &card, json!([]))
        .await
        .expect_err("another card's instructed scenario proves nothing");
    assert_unmet(&refused, "one-spec-per-card");
}

/// @verify=exec-report-name — a job that ran another scenario proves nothing.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_job_that_ran_another_scenario_proves_nothing() {
    let (pg, seeded) = fixture().await;
    seed_delivery_card_type(&pg, &seeded).await;
    let (board, active, _done) = board_and_lanes(&pg, &seeded).await;

    let (card, _version) = create_card_of_type(&pg, &seeded, &board, &active, "delivery").await;
    let spec = put_spec(&pg, &seeded, &card, TWO_SCENARIOS, None).await;
    assert_eq!(spec.status, 200, "{}", spec.body);
    let run = run_to_success(&pg, &seeded, &card, &["the-first-part"]).await;

    // The instruction ran the sibling scenario, not the one the step declares.
    let sibling = scenario_params(&pg, &seeded, &card, "the-second-part").await;
    let _step = record_bound_runner_step(
        &pg,
        &seeded,
        &run,
        "the-first-part",
        conveyor_actions::media::RUN_GHERKIN,
        conveyor_actions::media::RUN_GHERKIN,
        sibling,
        "succeeded",
        Some(conveyor_actions::media::GHERKIN_REPORT),
    )
    .await;

    let refused = request_scenario_gate(&pg, &seeded, &card, json!([]))
        .await
        .expect_err("a job instructed with a sibling scenario proves nothing");
    assert_unmet(&refused, "the-first-part");
}

/// @verify=exec-failed-attempt — a failed attempt carrying a report proves nothing.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_failed_attempt_carrying_a_report_proves_nothing() {
    let (pg, seeded) = fixture().await;
    seed_delivery_card_type(&pg, &seeded).await;
    let (board, active, _done) = board_and_lanes(&pg, &seeded).await;

    let (card, _version) = create_card_of_type(&pg, &seeded, &board, &active, "delivery").await;
    let spec = put_spec(&pg, &seeded, &card, ONE_SCENARIO, None).await;
    assert_eq!(spec.status, 200, "{}", spec.body);
    let run = run_to_success(&pg, &seeded, &card, &["one-spec-per-card"]).await;
    let params = scenario_params(&pg, &seeded, &card, "one-spec-per-card").await;

    // Correct binding, report present — but the attempt failed, and the status is the verdict.
    let _step = record_bound_runner_step(
        &pg,
        &seeded,
        &run,
        "one-spec-per-card",
        conveyor_actions::media::RUN_GHERKIN,
        conveyor_actions::media::RUN_GHERKIN,
        params,
        "failed",
        Some(conveyor_actions::media::GHERKIN_REPORT),
    )
    .await;

    let refused = request_scenario_gate(&pg, &seeded, &card, json!([]))
        .await
        .expect_err("a failed attempt proves nothing, report or no report");
    assert_unmet(&refused, "one-spec-per-card");
}

/// The binding itself: a succeeded attempt with the right action, kind and report but no
/// instructed scenario proves nothing. This is the boundary every pre-#1693 fabricated row sat
/// on, and it is what stops a succeeded job from being cited for any scenario it likes.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_attempt_without_the_scenario_binding_proves_nothing() {
    let (pg, seeded) = fixture().await;
    seed_delivery_card_type(&pg, &seeded).await;
    let (board, active, _done) = board_and_lanes(&pg, &seeded).await;

    let (card, _version) = create_card_of_type(&pg, &seeded, &board, &active, "delivery").await;
    let spec = put_spec(&pg, &seeded, &card, ONE_SCENARIO, None).await;
    assert_eq!(spec.status, 200, "{}", spec.body);
    let run = run_to_success(&pg, &seeded, &card, &["one-spec-per-card"]).await;
    let _step = record_unbound_runner_step(
        &pg,
        &seeded,
        &run,
        "one-spec-per-card",
        "succeeded",
        Some(conveyor_actions::media::GHERKIN_REPORT),
    )
    .await;

    let refused = request_scenario_gate(&pg, &seeded, &card, json!([]))
        .await
        .expect_err("an unbound instruction proves nothing");
    assert_unmet(&refused, "one-spec-per-card");
}

/// A `verify.command` attempt proves no scenario by itself, however completely it is bound.
///
/// The producer resolves the card's cited scenario, enqueues a `verify.command` job whose params
/// carry the selected feature and the scenario's own name, and the close gate refuses a succeeded
/// attempt instructed with exactly that payload. The instruction is built from the job's own
/// payload, never hand-written, so the producer and the gate cannot disagree about the binding.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_verify_command_attempt_alone_proves_no_scenario() {
    let (pg, seeded) = fixture().await;
    seed_delivery_card_type(&pg, &seeded).await;
    let (board, active, done) = board_and_lanes(&pg, &seeded).await;

    let (card, version) = create_card_of_type(&pg, &seeded, &board, &active, "delivery").await;
    let spec = put_spec(&pg, &seeded, &card, ONE_SCENARIO, None).await;
    assert_eq!(spec.status, 200, "{}", spec.body);
    let run = run_to_success(&pg, &seeded, &card, &["one-spec-per-card"]).await;

    let invoked = call(
        &pg,
        &seeded,
        request(
            seeded.user_id,
            "verify.command",
            json!({
                "card_id": card,
                "scenario": "one-spec-per-card",
                "command": ["cargo", "test", "-p", "conveyor-actions"],
                "timeout_ms": 60000,
            }),
        ),
    )
    .await
    .expect("verify.command resolves the card's scenario and enqueues");
    let out = output(&invoked.body);
    assert_eq!(out["kind"], json!("verify.command"));
    let job_id = text(out, "job_id");

    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope");
    let (payload,): (serde_json::Value,) = sqlx::query_as("SELECT payload FROM job WHERE id = $1")
        .bind(Uuid::parse_str(&job_id).expect("job id"))
        .fetch_one(&mut *tx)
        .await
        .expect("the action enqueued the verify.command job");
    tx.commit().await.expect("commit");

    let params = &payload["params"];
    assert_eq!(params["scenario"], json!("one spec per card"), "{payload}");
    assert_eq!(
        params["card_id"],
        json!(card),
        "the instruction names the card that asked for the run: {payload}"
    );
    let feature = params["feature"].as_str().unwrap_or_default();
    assert!(feature.contains("@verify=P2-one"), "{payload}");
    assert!(feature.contains("Scenario: one spec per card"), "{payload}");
    assert_eq!(
        params["command"],
        json!(["cargo", "test", "-p", "conveyor-actions"]),
        "{payload}"
    );
    assert_eq!(params["timeout_ms"], json!(60000), "{payload}");
    assert_eq!(
        payload["outputs"][0]["name"],
        json!("report.json"),
        "{payload}"
    );
    assert_eq!(
        payload["outputs"][0]["content_type"],
        json!("application/json"),
        "{payload}"
    );

    let step = record_step(
        &pg,
        &seeded,
        &run,
        "one-spec-per-card",
        "verify.command",
        json!({"job_id": job_id.clone(), "kind": "verify.command"}),
    )
    .await;
    let instruction = bound_instruction(
        Uuid::parse_str(&job_id).expect("job id"),
        "verify.command",
        params,
    );
    sqlx::query(
        "INSERT INTO runner_run
             (tenant_id, job_id, attempt, image, namespace, job_name, instruction, status,
              progress, result)
         VALUES ($1, $2, 1, 'verify', 'ns', 'job', $3, 'succeeded', '{}'::jsonb, $4)",
    )
    .bind(seeded.tenant_id)
    .bind(Uuid::parse_str(&job_id).expect("job id"))
    .bind(instruction)
    .bind(json!({"artefacts": [{"name": "report.json"}]}))
    .execute(&pg.super_pool)
    .await
    .expect("the runner attempt");

    // The caller chose the command, so its success never says which test ran.
    for (cited, code) in [
        (json!([]), "work_package_evidence_unmet"),
        (
            json!([{"scenario": "one-spec-per-card", "step_id": step}]),
            "gate_evidence_step_not_executed",
        ),
        (
            json!([{"scenario": "one-spec-per-card", "run_id": run}]),
            "gate_evidence_run_not_executed",
        ),
    ] {
        let refused = request_scenario_gate(&pg, &seeded, &card, cited)
            .await
            .expect_err("a chosen command proves nothing by itself");
        assert_eq!(refused.code, code, "{}", refused.detail);
        assert!(
            refused.detail.contains("a command its caller chose"),
            "{}",
            refused.detail
        );
    }

    // The same scenario, run by an executor that runs the scenario itself, is evidence.
    support::work_package::record_runner_step(&pg, &seeded, &card, &run, "one-spec-per-card").await;
    let gate = request_scenario_gate(&pg, &seeded, &card, json!([]))
        .await
        .expect("the scenario's own run is evidence beside the command");
    approve(&pg, &seeded, &text(output(&gate.body), "id")).await;
    let moved = move_to_done(&pg, &seeded, &card, version, &done)
        .await
        .expect("the executed scenario closes the card");
    assert_eq!(moved.status, 200, "{}", moved.body);
}
