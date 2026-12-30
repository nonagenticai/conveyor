//! The work-package Definition of Done binds to the run's pinned spec and to the `@verify`
//! citation (SPEC_V2 §5.8, D69; conveyor#1459, DG.1 and DG.5).
//!
//! A run records the spec version it started from. Editing the spec bumps the row's version in
//! place, so the old run's evidence is stale and the card cannot enter `done` against it. And
//! evidence may cite the scenario's `@verify` id as well as its name slug: the request-time
//! resolver maps the id to the key, and the projection matches either.
//!
//! `cargo test -p conveyor-actions --test work_package_dod`.

use crate::support;

use conveyor_actions::Precondition;
use conveyor_store::begin_scoped;
use serde_json::json;
use support::work_package::*;
use uuid::Uuid;

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn done_uses_the_pinned_spec_version() {
    let (pg, seeded) = fixture().await;
    seed_delivery_card_type(&pg, &seeded).await;
    let (board, active, done) = board_and_lanes(&pg, &seeded).await;
    let (card, version) = create_card_of_type(&pg, &seeded, &board, &active, "delivery").await;

    let spec = put_spec(&pg, &seeded, &card, TWO_SCENARIOS, None).await;
    assert_eq!(spec.status, 200, "{}", spec.body);
    let run = run_to_success(&pg, &seeded, &card, &["the-first-part", "the-second-part"]).await;
    for scenario in ["the-first-part", "the-second-part"] {
        record_runner_step(&pg, &seeded, &card, &run, scenario).await;
    }

    // The gate is opened while the run's pinned version is current.
    let gate = request_scenario_gate(
        &pg,
        &seeded,
        &card,
        json!([
            {"scenario": "the-first-part", "run_id": run},
            {"scenario": "the-second-part", "run_id": run},
        ]),
    )
    .await
    .expect("the gate opens against the current spec");
    assert_eq!(gate.status, 200, "{}", gate.body);
    approve(&pg, &seeded, &text(output(&gate.body), "id")).await;

    // The spec is edited afterwards, removing the second scenario; the row's version bumps.
    let edited = put_spec(
        &pg,
        &seeded,
        &card,
        ONE_OF_TWO,
        Some(Precondition::Version(1)),
    )
    .await;
    assert_eq!(edited.status, 200, "{}", edited.body);
    let stored: i64 = sqlx::query_scalar(
        "SELECT version FROM work_package_spec WHERE tenant_id = $1 AND card_id = $2::uuid",
    )
    .bind(seeded.tenant_id)
    .bind(&card)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the spec version");
    assert_eq!(stored, 2, "the edit bumps the spec version in place");

    let refused = move_to_done(&pg, &seeded, &card, version, &done)
        .await
        .expect_err("evidence from the superseded spec version cannot close the edited DoD");
    assert_eq!(refused.status, 409, "{}", refused.detail);
    assert_eq!(refused.code, "work_package_evidence_unmet");
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_verify_id_citation_verifies_the_scenario() {
    let (pg, seeded) = fixture().await;
    seed_delivery_card_type(&pg, &seeded).await;
    let (board, active, done) = board_and_lanes(&pg, &seeded).await;
    let (card, version) = create_card_of_type(&pg, &seeded, &board, &active, "delivery").await;

    let spec = put_spec(&pg, &seeded, &card, ONE_SCENARIO, None).await;
    assert_eq!(spec.status, 200, "{}", spec.body);
    let run = run_to_success(&pg, &seeded, &card, &["one-spec-per-card"]).await;
    record_runner_step(&pg, &seeded, &card, &run, "one-spec-per-card").await;

    // The evidence cites the author's @verify id, not the scenario-name slug.
    let gate = request_scenario_gate(
        &pg,
        &seeded,
        &card,
        json!([{"scenario": "P2-one", "run_id": run}]),
    )
    .await
    .expect("the request-time resolver accepts the @verify id");
    assert_eq!(gate.status, 200, "{}", gate.body);
    approve(&pg, &seeded, &text(output(&gate.body), "id")).await;

    let moved = move_to_done(&pg, &seeded, &card, version, &done)
        .await
        .expect("the verified scenario closes the DoD");
    assert_eq!(moved.status, 200, "{}", moved.body);
}

/// @verify=bdd-evidence-derived — evidence is derived from the steps that verified the scenarios.
///
/// The served snapshot's own projection (the record P4 reads) is proven in
/// `crates/store/tests/snapshot_scope.rs::the_public_dod_row_states_the_evidence_source`; this
/// action read is the application projection, not the served record.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
/// @verify=P11.2.3
async fn evidence_is_derived_from_the_steps_that_verified_the_scenarios() {
    let (pg, seeded) = fixture().await;
    seed_delivery_card_type(&pg, &seeded).await;
    let (board, active, _done) = board_and_lanes(&pg, &seeded).await;
    let (card, _version) = create_card_of_type(&pg, &seeded, &board, &active, "delivery").await;
    let spec = put_spec(&pg, &seeded, &card, TWO_SCENARIOS, None).await;
    assert_eq!(spec.status, 200, "{}", spec.body);
    let run = run_to_success(&pg, &seeded, &card, &["the-first-part", "the-second-part"]).await;
    let first = record_runner_step(&pg, &seeded, &card, &run, "the-first-part").await;
    let second = record_runner_step(&pg, &seeded, &card, &run, "the-second-part").await;

    let gate = request_scenario_gate(&pg, &seeded, &card, json!([]))
        .await
        .expect("the request derives its evidence");
    assert_eq!(gate.status, 200, "{}", gate.body);

    let (evidence, source) = approval_meta(&pg, &seeded, &text(output(&gate.body), "id")).await;
    let evidence = evidence.expect("the derived evidence is on the approval");
    let rows = evidence.as_array().expect("evidence is an array");
    assert_eq!(rows.len(), 2, "{evidence}");
    assert_eq!(rows[0]["scenario"], json!("the-first-part"));
    assert_eq!(rows[0]["step_id"], json!(first.to_string()));
    assert_eq!(rows[1]["scenario"], json!("the-second-part"));
    assert_eq!(rows[1]["step_id"], json!(second.to_string()));
    assert_eq!(source.as_deref(), Some("executed"));
    // The DoD read model is the approved gate's projection, so the gate is decided first.
    approve(&pg, &seeded, &text(output(&gate.body), "id")).await;

    // The DoD read model (what the served record and the web view read) states the source, so
    // `executed` is a fact a reader can act on rather than a write-only marker.
    let read = call(
        &pg,
        &seeded,
        request(seeded.user_id, "cards.spec_get", json!({"card_id": card})),
    )
    .await
    .expect("read the spec");
    assert_eq!(read.status, 200, "{}", read.body);
    assert_eq!(
        output(&read.body)["evidence_source"],
        json!("executed"),
        "the DoD read model states executed evidence"
    );
    assert_eq!(
        output(&read.body)["dod"][0]["source"],
        json!("executed"),
        "the DoD row itself states it was executed"
    );
}

/// @verify=bdd-evidence-unmet — an unverified scenario blocks the close request by name.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
/// @verify=P11.2.3
async fn an_unverified_scenario_blocks_the_request() {
    let (pg, seeded) = fixture().await;
    seed_delivery_card_type(&pg, &seeded).await;
    let (board, active, _done) = board_and_lanes(&pg, &seeded).await;
    let (card, _version) = create_card_of_type(&pg, &seeded, &board, &active, "delivery").await;
    let spec = put_spec(&pg, &seeded, &card, TWO_SCENARIOS, None).await;
    assert_eq!(spec.status, 200, "{}", spec.body);
    let run = run_to_success(&pg, &seeded, &card, &["the-first-part", "the-second-part"]).await;
    let _first = record_runner_step(&pg, &seeded, &card, &run, "the-first-part").await;

    let refused = request_scenario_gate(&pg, &seeded, &card, json!([]))
        .await
        .expect_err("the second scenario has no succeeded step");
    assert_eq!(refused.status, 422, "{}", refused.detail);
    assert_eq!(refused.code, "work_package_evidence_unmet");
    assert!(
        refused.detail.contains("the-second-part"),
        "{}",
        refused.detail
    );
    let approvals: i64 = sqlx::query_scalar(
        "SELECT count(*) FROM approval WHERE tenant_id = $1 AND card_id = $2::uuid",
    )
    .bind(seeded.tenant_id)
    .bind(&card)
    .fetch_one(&pg.super_pool)
    .await
    .expect("count approvals");
    assert_eq!(approvals, 0, "a refused derivation writes no approval");
}

/// @verify=bdd-evidence-asserted — a hand-typed citation is accepted and marked asserted.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_hand_typed_citation_is_accepted_and_marked_asserted() {
    let (pg, seeded) = fixture().await;
    seed_delivery_card_type(&pg, &seeded).await;
    let (board, active, _done) = board_and_lanes(&pg, &seeded).await;
    let (card, _version) = create_card_of_type(&pg, &seeded, &board, &active, "delivery").await;
    let spec = put_spec(&pg, &seeded, &card, TWO_SCENARIOS, None).await;
    assert_eq!(spec.status, 200, "{}", spec.body);
    let run = run_to_success(&pg, &seeded, &card, &["the-first-part", "the-second-part"]).await;
    let first = record_runner_step(&pg, &seeded, &card, &run, "the-first-part").await;

    let gate = request_scenario_gate(
        &pg,
        &seeded,
        &card,
        json!([{"scenario": "the-first-part", "step_id": first}]),
    )
    .await
    .expect("the hand-typed citation is this card's step");
    assert_eq!(gate.status, 200, "{}", gate.body);
    let (_, source) = approval_meta(&pg, &seeded, &text(output(&gate.body), "id")).await;
    assert_eq!(source.as_deref(), Some("asserted"));
    // The DoD read model is the approved gate's projection, so the gate is decided first.
    approve(&pg, &seeded, &text(output(&gate.body), "id")).await;

    // The read model is where the override is counted: a DoD served from hand-typed evidence
    // says `asserted`, so a reader can tell an override from an execution.
    let read = call(
        &pg,
        &seeded,
        request(seeded.user_id, "cards.spec_get", json!({"card_id": card})),
    )
    .await
    .expect("read the spec");
    assert_eq!(read.status, 200, "{}", read.body);
    assert_eq!(
        output(&read.body)["evidence_source"],
        json!("asserted"),
        "the DoD read model states asserted evidence"
    );
    assert_eq!(
        output(&read.body)["dod"][0]["source"],
        json!("asserted"),
        "the DoD row itself states it was asserted"
    );
    assert!(
        output(&read.body)["dod"][1].get("source").is_none(),
        "an unverified row states no source"
    );
}

/// @verify=bdd-evidence-asserted — a waiver is accepted and marked asserted without `require_evidence`.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_waiver_is_recorded_and_marked_asserted_without_require_evidence() {
    let (pg, seeded) = fixture().await;
    seed_delivery_card_type(&pg, &seeded).await;
    let (board, active, _done) = board_and_lanes(&pg, &seeded).await;
    let (card, _version) = create_card_of_type(&pg, &seeded, &board, &active, "delivery").await;
    let spec = put_spec(&pg, &seeded, &card, TWO_SCENARIOS, None).await;
    assert_eq!(spec.status, 200, "{}", spec.body);
    let _run = run_to_success(&pg, &seeded, &card, &["the-first-part", "the-second-part"]).await;

    // No `require_evidence`: a `card_done` waiver is stored regardless, because the done move
    // requires one either way.
    let requested = call(
        &pg,
        &seeded,
        request(
            seeded.user_id,
            "approvals.request",
            json!({
                "card_id": card,
                "gate": "card_done",
                "kind": "card_dod",
                "evidence_waiver_reason": "verified by inspection",
            }),
        ),
    )
    .await
    .expect("the waiver opens the gate");
    assert_eq!(requested.status, 200, "{}", requested.body);
    let approval = text(output(&requested.body), "id");
    let (source, waiver): (Option<String>, Option<String>) = sqlx::query_as(
        "SELECT meta ->> 'evidence_source', meta ->> 'evidence_waiver'
           FROM approval WHERE tenant_id = $1 AND id = $2::uuid",
    )
    .bind(seeded.tenant_id)
    .bind(&approval)
    .fetch_one(&pg.super_pool)
    .await
    .expect("the approval meta");
    assert_eq!(source.as_deref(), Some("asserted"));
    assert_eq!(waiver.as_deref(), Some("verified by inspection"));
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_browser_step_needs_a_succeeded_attempt_with_the_report() {
    let (pg, seeded) = fixture().await;
    seed_delivery_card_type(&pg, &seeded).await;
    let (board, active, _done) = board_and_lanes(&pg, &seeded).await;
    let (card, _version) = create_card_of_type(&pg, &seeded, &board, &active, "delivery").await;
    let spec = put_spec(&pg, &seeded, &card, ONE_SCENARIO, None).await;
    assert_eq!(spec.status, 200, "{}", spec.body);
    let run = run_to_success(&pg, &seeded, &card, &["one-spec-per-card"]).await;
    // The attempt's instruction must carry the scenario the close gate judges (conveyor#1693).
    let params = scenario_params(&pg, &seeded, &card, "one-spec-per-card").await;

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
        &pg,
        &seeded,
        &run,
        "one-spec-per-card",
        conveyor_actions::media::RUN_GHERKIN,
        json!({"job_id": job_id.to_string(), "kind": conveyor_actions::media::RUN_GHERKIN}),
    )
    .await;
    sqlx::query(
        "INSERT INTO runner_run
             (tenant_id, job_id, attempt, image, namespace, job_name, instruction, status,
              progress, result)
         VALUES ($1, $2, 1, 'media', 'ns', 'job', $3, 'running', '{}'::jsonb, NULL)",
    )
    .bind(seeded.tenant_id)
    .bind(job_id)
    .bind(bound_instruction(
        job_id,
        conveyor_actions::media::RUN_GHERKIN,
        &params,
    ))
    .execute(&pg.super_pool)
    .await
    .expect("the dispatched attempt");

    // A running attempt proves nothing.
    let refused = request_scenario_gate(&pg, &seeded, &card, json!([]))
        .await
        .expect_err("a running attempt proves nothing");
    assert_eq!(refused.status, 422, "{}", refused.detail);
    assert_eq!(refused.code, "work_package_evidence_unmet");

    // A failed attempt proves nothing either — even when it carries the report: the runner
    // uploads the report on the failure path, so the status, not the artefact, is the verdict.
    sqlx::query(
        "UPDATE runner_run
            SET status = 'failed',
                result = '{\"artefacts\": [{\"name\": \"report.json\"}]}'::jsonb
          WHERE tenant_id = $1 AND job_id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(job_id)
    .execute(&pg.super_pool)
    .await
    .expect("the failed attempt with the report");
    let refused = request_scenario_gate(&pg, &seeded, &card, json!([]))
        .await
        .expect_err("a failed attempt proves nothing, report or no report");
    assert_eq!(refused.code, "work_package_evidence_unmet");

    // A succeeded attempt with no report is not the verdict either: the artefact is what the
    // scenario's declaration is checked against, so success alone proves nothing.
    sqlx::query(
        "UPDATE runner_run SET status = 'succeeded', result = '{\"artefacts\": []}'::jsonb
          WHERE tenant_id = $1 AND job_id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(job_id)
    .execute(&pg.super_pool)
    .await
    .expect("the succeeded attempt without the report");
    let refused = request_scenario_gate(&pg, &seeded, &card, json!([]))
        .await
        .expect_err("a succeeded attempt without the report proves nothing");
    assert_eq!(refused.code, "work_package_evidence_unmet");

    // Only a succeeded attempt carrying the report is the scenario's verdict.
    sqlx::query(
        "UPDATE runner_run SET status = 'succeeded', result = $3
          WHERE tenant_id = $1 AND job_id = $2",
    )
    .bind(seeded.tenant_id)
    .bind(job_id)
    .bind(json!({"artefacts": [{"name": conveyor_actions::media::GHERKIN_REPORT}]}))
    .execute(&pg.super_pool)
    .await
    .expect("the succeeded attempt");
    let gate = request_scenario_gate(&pg, &seeded, &card, json!([]))
        .await
        .expect("the report proves the scenario");
    assert_eq!(gate.status, 200, "{}", gate.body);
    let (evidence, source) = approval_meta(&pg, &seeded, &text(output(&gate.body), "id")).await;
    let evidence = evidence.expect("the derived evidence");
    let rows = evidence.as_array().expect("evidence is an array");
    assert_eq!(rows.len(), 1, "{evidence}");
    assert_eq!(rows[0]["scenario"], json!("one-spec-per-card"));
    assert_eq!(rows[0]["step_id"], json!(step.to_string()));
    assert_eq!(source.as_deref(), Some("executed"));
}

/// A step that succeeded under an older spec version proves nothing about the current one: the
/// run pins the version it started from, and moving the spec moves the plan the close gate reads.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_stale_spec_version_does_not_prove_a_scenario() {
    let (pg, seeded) = fixture().await;
    seed_delivery_card_type(&pg, &seeded).await;
    let (board, active, _done) = board_and_lanes(&pg, &seeded).await;
    let (card, _version) = create_card_of_type(&pg, &seeded, &board, &active, "delivery").await;
    let spec = put_spec(&pg, &seeded, &card, TWO_SCENARIOS, None).await;
    assert_eq!(spec.status, 200, "{}", spec.body);
    let run = run_to_success(&pg, &seeded, &card, &["the-first-part", "the-second-part"]).await;
    let _first = record_runner_step(&pg, &seeded, &card, &run, "the-first-part").await;
    let _second = record_runner_step(&pg, &seeded, &card, &run, "the-second-part").await;

    // The spec moves after the run pinned version 1: the run's steps are now stale evidence.
    let bumped = put_spec(
        &pg,
        &seeded,
        &card,
        TWO_SCENARIOS,
        Some(Precondition::Version(1)),
    )
    .await;
    assert_eq!(bumped.status, 200, "{}", bumped.body);

    let refused = request_scenario_gate(&pg, &seeded, &card, json!([]))
        .await
        .expect_err("a step under the old spec version proves nothing");
    assert_eq!(refused.status, 422, "{}", refused.detail);
    assert_eq!(refused.code, "work_package_evidence_unmet");
    assert!(
        refused.detail.contains("the-first-part") && refused.detail.contains("the-second-part"),
        "the refusal names the scenarios: {}",
        refused.detail
    );
}

/// @verify=bdd-evidence-runner-required — a step that ran nothing on the runner proves nothing.
///
/// The owner's 2026-12-06 rule: a step's declaration is the workflow author's claim; only a
/// runner invocation turns it into executed evidence. A succeeded in-process `cards.get` step
/// that declares the scenario is refused at close instead of counting as executed — and the
/// same declaration with a succeeded runner attempt behind it derives the evidence. (The
/// 2026-12-15 owner amendment admits a bound `internal_agent` step's recorded keys as
/// `asserted` evidence; this in-process `cards.get` step is not that either.)
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_declared_step_without_a_runner_invocation_proves_nothing() {
    let (pg, seeded) = fixture().await;
    seed_delivery_card_type(&pg, &seeded).await;
    let (board, active, _done) = board_and_lanes(&pg, &seeded).await;
    let (card, _version) = create_card_of_type(&pg, &seeded, &board, &active, "delivery").await;
    let spec = put_spec(&pg, &seeded, &card, ONE_SCENARIO, None).await;
    assert_eq!(spec.status, 200, "{}", spec.body);
    let run = run_to_success(&pg, &seeded, &card, &["one-spec-per-card"]).await;
    let _step = record_step(
        &pg,
        &seeded,
        &run,
        "one-spec-per-card",
        "cards.get",
        json!({"ok": true}),
    )
    .await;

    let refused = request_scenario_gate(&pg, &seeded, &card, json!([]))
        .await
        .expect_err("a declaration without a runner invocation proves nothing");
    assert_eq!(refused.status, 422, "{}", refused.detail);
    assert_eq!(refused.code, "work_package_evidence_unmet");
    assert!(
        refused.detail.contains("one-spec-per-card"),
        "the refusal names the scenario: {}",
        refused.detail
    );

    // The same declaration with a runner attempt behind it derives the evidence.
    let _runner = record_runner_step(&pg, &seeded, &card, &run, "one-spec-per-card").await;
    let gate = request_scenario_gate(&pg, &seeded, &card, json!([]))
        .await
        .expect("a runner-backed declaration derives the evidence");
    assert_eq!(gate.status, 200, "{}", gate.body);
}

/// @verify=bdd-evidence-runner-required — a step that names a job some other action returned
/// proves nothing: only the scenario executor's own runner attempt is evidence. The publish job
/// here really succeeded; the step that references it dispatched nothing.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_referenced_job_outside_the_scenario_executor_proves_nothing() {
    let (pg, seeded) = fixture().await;
    seed_delivery_card_type(&pg, &seeded).await;
    let (board, active, _done) = board_and_lanes(&pg, &seeded).await;
    let (card, _version) = create_card_of_type(&pg, &seeded, &board, &active, "delivery").await;
    let spec = put_spec(&pg, &seeded, &card, ONE_SCENARIO, None).await;
    assert_eq!(spec.status, 200, "{}", spec.body);
    let run = run_to_success(&pg, &seeded, &card, &["one-spec-per-card"]).await;
    let _step = record_referenced_job_step(&pg, &seeded, &run, "one-spec-per-card").await;

    let refused = request_scenario_gate(&pg, &seeded, &card, json!([]))
        .await
        .expect_err("a referenced job is not a dispatch by the scenario executor");
    assert_eq!(refused.status, 422, "{}", refused.detail);
    assert_eq!(refused.code, "work_package_evidence_unmet");
    assert!(
        refused.detail.contains("one-spec-per-card"),
        "the refusal names the scenario: {}",
        refused.detail
    );
}
