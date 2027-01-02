//! conveyor#1969 — the executed-evidence chain is proven through the real dispatch path.
//!
//! #1693's release record defers `bdd-served-executed` to "the first live delivery closed by an
//! executed run". Every segment of that chain is tested in isolation — the actions tests derive
//! evidence from hand-written runner attempts, the dispatcher test drives a generic `media.compile`
//! job, the job-route tests fence one result — but no test composes them. This one does, from
//! `workflow_runs.start` to `approvals.request`:
//!
//! 1. a published workflow's action nodes invoke `verify.command` and `media.run_gherkin`, each
//!    declaring its own §5.8 scenario key;
//! 2. the workflow executor records each step and enqueues the runner job;
//! 3. the real `runner_dispatch` turns the job into a `runner/v1` instruction (card id, selected
//!    scenario feature, scenario name) and creates the Job in a stub Kubernetes API;
//! 4. the pod's token, the `report.json` upload and the result are carried by the real job routes;
//! 5. the poll re-validates the result against the stored instruction and marks the attempt
//!    succeeded; the lease holder finishes the job; the run settles succeeded;
//! 6. `approvals.request` on `card_done`, naming no evidence, records
//!    `meta.evidence_source="executed"` citing each scenario's own step.
//!
//! The Kubernetes API is a stub (`runner_harness`): the dispatcher's state machine, the job token,
//! the HTTP routes, the store and the gate are real. The executor binary is deployment-supplied
//! (`CONVEYOR_RUNNER_IMAGES`) and never runs here; the test plays the pod and reports the same
//! `runner/v1` document the image reports. The live probe still needs the deployment to pin an
//! image — #1693's deployment prerequisite, not this unit's acceptance.

use crate::runner_harness;
use crate::support;

use chrono::Utc;
use conveyor_actions::media::RUN_GHERKIN;
use conveyor_actions::verify::VERIFY_COMMAND;
use conveyor_api::Config;
use conveyor_domain::TenantId;
use conveyor_server::runner_dispatch;
use conveyor_store as store;
use serde_json::{Value, json};
use uuid::Uuid;

use runner_harness::{JOB_KEY_HEX, cluster, start_stub};
use support::work_package::{
    approval_meta, approve, board_and_lanes, call, create_card_of_type, fixture, move_to_done,
    output, put_spec, request, request_scenario_gate, scenario_params, seed_delivery_card_type,
    text,
};

/// The report every scenario executor declares and the close gate requires by name.
const REPORT: &str = "report.json";

/// The scenario keys the authored feature yields (the slug of each scenario's name).
const VERIFY_KEY: &str = "the-verify-command-proves-its-scenario";
const GHERKIN_KEY: &str = "the-gherkin-executor-proves-its-scenario";

const TWO_SCENARIO_FEATURE: &str = "Feature: the executed delivery\n\n  @verify=fixture-verify-command\n  Scenario: the verify command proves its scenario\n    Given a delivery card with a work-package spec\n    When the verify command runs the scenario\n    Then the scenario is proven\n\n  @verify=fixture-run-gherkin\n  Scenario: the gherkin executor proves its scenario\n    Given a delivery card with a work-package spec\n    When the gherkin executor runs the scenario\n    Then the scenario is proven\n";

const ONE_SCENARIO_FEATURE: &str = "Feature: the executed delivery\n\n  @verify=fixture-verify-command\n  Scenario: the verify command proves its scenario\n    Given a delivery card with a work-package spec\n    When the verify command runs the scenario\n    Then the scenario is proven\n";

/// The deployment config the served app and the dispatcher share: one database, one job-token
/// key, and an image for each registered scenario executor — what a deployment must supply for
/// these kinds to be dispatched at all (`CONVEYOR_RUNNER_IMAGES`).
fn deployment_config(pg: &support::Pg) -> Config {
    let runtime_url = pg.runtime_url.clone();
    let owner_url = pg.owner_url.clone();
    Config::from_lookup(move |key| match key {
        "DATABASE_URL" | "DATABASE_LISTEN_URL" => Some(runtime_url.clone()),
        "DATABASE_MIGRATE_URL" => Some(owner_url.clone()),
        "CONVEYOR_DEV_AUTH" => Some("1".into()),
        "BIND_ADDR" => Some("127.0.0.1:0".into()),
        "APP_KEY" => Some("conveyor".into()),
        "CONVEYOR_JOB_TOKEN_KEY" => Some(JOB_KEY_HEX.into()),
        "CONVEYOR_RUNNER_BASE_URL" => Some("http://conveyor.invalid".into()),
        "CONVEYOR_RUNNER_IMAGES" => Some(format!(
            "{VERIFY_COMMAND}=registry.invalid/conveyor-verify:test,\
             {RUN_GHERKIN}=registry.invalid/conveyor-gherkin:test"
        )),
        _ => None,
    })
    .expect("test config")
}

/// The project the board belongs to (`workflow_runs.start` requires it).
async fn project_of(pg: &support::Pg, seeded: &support::Seeded, board: &str) -> Uuid {
    sqlx::query_scalar("SELECT project_id FROM board WHERE tenant_id = $1 AND id = $2")
        .bind(seeded.tenant_id)
        .bind(Uuid::parse_str(board).expect("the board id"))
        .fetch_one(&pg.super_pool)
        .await
        .expect("the board's project")
}

/// Create and publish a workflow document; publish is the gate `workflow_runs.start` reads.
async fn publish_workflow(pg: &support::Pg, seeded: &support::Seeded, definition: Value) -> String {
    let created = call(
        pg,
        seeded,
        request(
            seeded.user_id,
            "workflows.create",
            json!({
                "key": format!("executed-delivery-{}", Uuid::now_v7().simple()),
                "title": "the executed delivery",
                "definition": definition,
            }),
        ),
    )
    .await
    .expect("workflows.create runs");
    assert_eq!(created.status, 201, "{}", created.body);
    let workflow = text(output(&created.body), "workflow_id");
    let published = call(
        pg,
        seeded,
        request(
            seeded.user_id,
            "workflows.publish",
            json!({ "workflow_id": workflow }),
        ),
    )
    .await
    .expect("workflows.publish runs");
    assert_eq!(published.status, 200, "{}", published.body);
    assert_eq!(
        output(&published.body)["workflow"]["status"],
        json!("published"),
        "{}",
        published.body
    );
    workflow
}

/// Start the run on the card: the plan is validated against the stored spec and its version
/// pinned, and the first `workflow.node` tick is enqueued.
async fn start_run(
    pg: &support::Pg,
    seeded: &support::Seeded,
    workflow: &str,
    project: Uuid,
    card: &str,
    plan: &[&str],
) -> String {
    let started = call(
        pg,
        seeded,
        request(
            seeded.user_id,
            "workflow_runs.start",
            json!({ "workflow_id": workflow, "project_id": project, "card_id": card }),
        ),
    )
    .await
    .expect("workflow_runs.start runs");
    assert_eq!(started.status, 201, "{}", started.body);
    let out = output(&started.body);
    assert_eq!(out["status"], json!("running"), "{}", started.body);
    assert_eq!(
        out["scenario_keys"],
        json!(plan),
        "the run records the spec's plan: {}",
        started.body
    );
    assert_eq!(
        out["work_package_spec_version"],
        json!(1),
        "the run pins the spec version: {}",
        started.body
    );
    text(out, "id")
}

/// One tick of the run's workflow engine — the same entry the `workflow.node` worker arm calls.
async fn tick(pg: &support::Pg, tenant: TenantId, run: &str) {
    conveyor_actions::workflow::node::execute_node(
        &pg.runtime,
        tenant,
        "conveyor",
        Uuid::parse_str(run).expect("the run id"),
    )
    .await
    .expect("the workflow tick");
}

/// Claim exactly the executor's job (never a `workflow.node` tick), dispatch it, and read the pod
/// token the dispatch itself minted into the Job's Secret — the test plays the pod with the
/// dispatcher's token, not a re-mint of the same claims.
async fn claim_executor_job(
    pg: &support::Pg,
    tenant: TenantId,
    config: &Config,
    cluster: &conveyor_runner::Cluster,
    stub: &runner_harness::Stub,
    kind: &str,
) -> (store::jobs::Job, store::runner::Run, String) {
    let job = store::jobs::claim_with(&pg.runtime, tenant, 300, Some(&[kind]))
        .await
        .expect("claim the executor job")
        .expect("the executor job is due");
    assert_eq!(job.kind, kind, "the claim is kind-filtered");
    let first = runner_dispatch::step_with(&pg.runtime, config, tenant, &job, cluster).await;
    let failure = first.expect_err("the first step dispatches and defers");
    assert!(failure.deferred, "a dispatch defers: {}", failure.message);
    let attempt = store::runner::attempt(&pg.runtime, tenant, job.id, job.attempts)
        .await
        .expect("read the attempt")
        .expect("the dispatch recorded the attempt");
    assert_eq!(attempt.status, "dispatched");
    // A stored attempt with no Job would leave the pod unstarted; prove the dispatch created it.
    let created = stub.job_names();
    assert_eq!(
        created.last(),
        Some(&attempt.job_name),
        "the dispatch created the attempt's Job in the API server"
    );
    let token = stub
        .pod_token(&attempt.job_name)
        .expect("the dispatch wrote the pod token into the Job's Secret");
    (job, attempt, token)
}

/// Upload the declared report and post the pod's succeeded result through the real job routes,
/// then let the poll consume it and the lease holder finish the job.
async fn report_and_finish(
    pg: &support::Pg,
    tenant: TenantId,
    config: &Config,
    running: &support::Running,
    cluster: &conveyor_runner::Cluster,
    job: &store::jobs::Job,
    token: &str,
) {
    let (status, stored) = running
        .http(
            reqwest::Method::POST,
            &format!("/api/jobs/{}/outputs/{REPORT}", job.id),
            Some(token),
            &[],
            Some(json!({ "passed": true })),
        )
        .await;
    assert_eq!(status, 201, "the report upload: {stored}");
    let sha256 = text(&stored, "sha256");
    let bytes = stored["bytes"].as_i64().expect("the route's byte count");

    let started = Utc::now();
    let result = json!({
        "schema": "runner/v1",
        "job_id": job.id,
        "attempt": job.attempts,
        "status": "succeeded",
        "error": null,
        "artefacts": [{
            "name": REPORT,
            "sha256": sha256,
            "bytes": bytes,
            "content_type": "application/json",
        }],
        "metrics": {},
        "started_at": started.to_rfc3339(),
        "finished_at": (started + chrono::Duration::seconds(1)).to_rfc3339(),
    });
    let (status, body) = running
        .http(
            reqwest::Method::POST,
            &format!("/api/jobs/{}/result", job.id),
            Some(token),
            &[],
            Some(result),
        )
        .await;
    assert_eq!(status, 202, "the result is recorded: {body}");

    runner_dispatch::step_with(&pg.runtime, config, tenant, job, cluster)
        .await
        .expect("the poll accepts the reported result");
    let attempt = store::runner::attempt(&pg.runtime, tenant, job.id, job.attempts)
        .await
        .expect("read the attempt")
        .expect("the attempt exists");
    assert_eq!(attempt.status, "succeeded");
    let finished = store::jobs::finish_succeeded(
        &pg.runtime,
        tenant,
        job.id,
        job.lease_token.expect("the claim's lease"),
    )
    .await
    .expect("finish the job");
    assert!(finished, "the lease holder finishes the job");
}

/// The instruction a dispatch stored must bind the card, the selected-scenario feature and the
/// scenario's own name — the exact values the close gate compares (conveyor#1693).
fn assert_instruction_binding(attempt: &store::runner::Run, kind: &str, expected: &Value) {
    let instruction = &attempt.instruction;
    assert_eq!(instruction["schema"], json!("runner/v1"));
    assert_eq!(instruction["kind"], json!(kind));
    assert_eq!(
        instruction["params"]["card_id"], expected["card_id"],
        "the instruction binds the card: {instruction}"
    );
    assert_eq!(
        instruction["params"]["feature"], expected["feature"],
        "the instruction binds the selected-scenario feature: {instruction}"
    );
    assert_eq!(
        instruction["params"]["scenario"], expected["scenario"],
        "the instruction binds the scenario's own name: {instruction}"
    );
    assert_eq!(
        instruction["outputs"][0]["name"],
        json!(REPORT),
        "the executor's report is declared: {instruction}"
    );
}

fn page_fixture() -> std::path::PathBuf {
    let path = std::env::temp_dir().join(format!(
        "executed-delivery-{}.html",
        Uuid::now_v7().simple()
    ));
    std::fs::write(&path, "<!doctype html><title>the executed delivery</title>")
        .expect("write the page fixture");
    path
}

/// A dispatched verify.command runs and proves nothing by itself: here its command is `true`.
/// @verify=exec-e2e-browser — a dispatched media.run_gherkin proves its scenario.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_dispatched_gherkin_job_closes_the_card_done_gate_and_a_verify_command_does_not() {
    let (pg, seeded) = fixture().await;
    seed_delivery_card_type(&pg, &seeded).await;
    let (board, active, done) = board_and_lanes(&pg, &seeded).await;
    let (card, version) = create_card_of_type(&pg, &seeded, &board, &active, "delivery").await;
    let spec = put_spec(&pg, &seeded, &card, TWO_SCENARIO_FEATURE, None).await;
    assert_eq!(spec.status, 200, "{}", spec.body);

    let project = project_of(&pg, &seeded, &board).await;
    let config = deployment_config(&pg);
    let running = support::Running::start_with_config(config.clone()).await;
    let (stub, api_url) = start_stub().await;
    let cluster = cluster(&api_url);
    let page = page_fixture();

    let definition = json!({
        "schema": 1,
        "nodes": [
            {
                "id": "verify-command",
                "kind": "action",
                "action": VERIFY_COMMAND,
                "input_template": {
                    "card_id": "{{ run.card_id }}",
                    "scenario": VERIFY_KEY,
                    "command": ["true"],
                    "timeout_ms": 60000,
                },
                "scenario_keys": [VERIFY_KEY],
            },
            {
                "id": "run-gherkin",
                "kind": "action",
                "action": RUN_GHERKIN,
                "input_template": {
                    "card_id": "{{ run.card_id }}",
                    "scenario": GHERKIN_KEY,
                    "target_url": format!("file://{}", page.display()),
                    "timeout_per_test_ms": 60000,
                },
                "scenario_keys": [GHERKIN_KEY],
            },
        ],
        "edges": [{ "from": "verify-command", "to": "run-gherkin" }],
    });
    let workflow = publish_workflow(&pg, &seeded, definition).await;
    let run = start_run(
        &pg,
        &seeded,
        &workflow,
        project,
        &card,
        &[VERIFY_KEY, GHERKIN_KEY],
    )
    .await;

    // Tick 1 runs verify.command: the step succeeds and the runner job is enqueued.
    tick(&pg, seeded.tenant, &run).await;
    let (verify_job, verify_attempt, verify_token) =
        claim_executor_job(&pg, seeded.tenant, &config, &cluster, &stub, VERIFY_COMMAND).await;
    let verify_expected = scenario_params(&pg, &seeded, &card, VERIFY_KEY).await;
    assert_instruction_binding(&verify_attempt, VERIFY_COMMAND, &verify_expected);
    report_and_finish(
        &pg,
        seeded.tenant,
        &config,
        &running,
        &cluster,
        &verify_job,
        &verify_token,
    )
    .await;

    // Tick 2 runs media.run_gherkin; tick 3 finds no ready node and settles the run.
    tick(&pg, seeded.tenant, &run).await;
    let (gherkin_job, gherkin_attempt, gherkin_token) =
        claim_executor_job(&pg, seeded.tenant, &config, &cluster, &stub, RUN_GHERKIN).await;
    let gherkin_expected = scenario_params(&pg, &seeded, &card, GHERKIN_KEY).await;
    assert_instruction_binding(&gherkin_attempt, RUN_GHERKIN, &gherkin_expected);
    report_and_finish(
        &pg,
        seeded.tenant,
        &config,
        &running,
        &cluster,
        &gherkin_job,
        &gherkin_token,
    )
    .await;
    tick(&pg, seeded.tenant, &run).await;

    let trace = call(
        &pg,
        &seeded,
        request(seeded.user_id, "runs.get", json!({ "id": run })),
    )
    .await
    .expect("runs.get runs");
    assert_eq!(trace.status, 200, "{}", trace.body);
    let out = output(&trace.body);
    assert_eq!(out["run"]["status"], json!("succeeded"), "{}", trace.body);
    let steps = out["steps"].as_array().expect("the run's trace");
    assert_eq!(steps.len(), 2, "{}", trace.body);
    assert_eq!(steps[0]["action"], json!(VERIFY_COMMAND));
    assert_eq!(steps[0]["status"], json!("succeeded"));
    assert_eq!(steps[0]["scenario_keys"], json!([VERIFY_KEY]));
    assert_eq!(steps[1]["action"], json!(RUN_GHERKIN));
    assert_eq!(steps[1]["status"], json!("succeeded"));
    assert_eq!(steps[1]["scenario_keys"], json!([GHERKIN_KEY]));

    // The command `true` ran and succeeded, and it tested nothing.
    let refused = request_scenario_gate(&pg, &seeded, &card, json!([]))
        .await
        .expect_err("a chosen command proves nothing by itself");
    assert_eq!(refused.code, "work_package_evidence_unmet");
    assert!(
        refused.detail.contains(VERIFY_KEY)
            && refused.detail.contains("a command its caller chose")
            && !refused.detail.contains(GHERKIN_KEY),
        "{}",
        refused.detail
    );

    // The gherkin executor runs that scenario too, in a run of its own.
    let workflow = publish_workflow(
        &pg,
        &seeded,
        json!({
            "schema": 1,
            "nodes": [{
                "id": "run-gherkin",
                "kind": "action",
                "action": RUN_GHERKIN,
                "input_template": {
                    "card_id": "{{ run.card_id }}",
                    "scenario": VERIFY_KEY,
                    "target_url": format!("file://{}", page.display()),
                    "timeout_per_test_ms": 60000,
                },
                "scenario_keys": [VERIFY_KEY],
            }],
            "edges": [],
        }),
    )
    .await;
    let second = start_run(
        &pg,
        &seeded,
        &workflow,
        project,
        &card,
        &[VERIFY_KEY, GHERKIN_KEY],
    )
    .await;
    tick(&pg, seeded.tenant, &second).await;
    let (job, _attempt, token) =
        claim_executor_job(&pg, seeded.tenant, &config, &cluster, &stub, RUN_GHERKIN).await;
    report_and_finish(
        &pg,
        seeded.tenant,
        &config,
        &running,
        &cluster,
        &job,
        &token,
    )
    .await;
    tick(&pg, seeded.tenant, &second).await;
    let trace_of_second = call(
        &pg,
        &seeded,
        request(seeded.user_id, "runs.get", json!({ "id": second })),
    )
    .await
    .expect("runs.get runs");
    let second_step = text(&output(&trace_of_second.body)["steps"][0], "id");

    // The close request names no evidence and no waiver: the derivation is the only source.
    let gate = request_scenario_gate(&pg, &seeded, &card, json!([]))
        .await
        .expect("the request derives its evidence");
    assert_eq!(gate.status, 200, "{}", gate.body);
    let gate_id = text(output(&gate.body), "id");
    let (evidence, source) = approval_meta(&pg, &seeded, &gate_id).await;
    assert_eq!(
        source.as_deref(),
        Some("executed"),
        "the evidence was derived from the run, not asserted"
    );
    let rows = evidence
        .expect("the derived evidence")
        .as_array()
        .cloned()
        .expect("an array");
    assert_eq!(rows.len(), 2, "{rows:?}");
    let cited: std::collections::BTreeMap<String, String> = rows
        .iter()
        .map(|row| (text(row, "scenario"), text(row, "step_id")))
        .collect();
    assert_eq!(cited.get(VERIFY_KEY), Some(&second_step));
    assert_eq!(cited.get(GHERKIN_KEY), Some(&text(&steps[1], "id")));

    // A reader sees the same fact once the gate is decided, and the move to done re-verifies it.
    approve(&pg, &seeded, &gate_id).await;
    let read = call(
        &pg,
        &seeded,
        request(seeded.user_id, "cards.spec_get", json!({ "card_id": card })),
    )
    .await
    .expect("cards.spec_get runs");
    assert_eq!(read.status, 200, "{}", read.body);
    assert_eq!(
        output(&read.body)["evidence_source"],
        json!("executed"),
        "the DoD read model states executed evidence: {}",
        read.body
    );
    let moved = move_to_done(&pg, &seeded, &card, version, &done)
        .await
        .expect("cards.move runs");
    assert_eq!(moved.status, 200, "{}", moved.body);

    let _ = std::fs::remove_file(&page);
}

/// @verify=exec-e2e-refused — a failed pod result proves no scenario.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_failed_pod_result_proves_no_scenario() {
    let (pg, seeded) = fixture().await;
    seed_delivery_card_type(&pg, &seeded).await;
    let (board, active, _done) = board_and_lanes(&pg, &seeded).await;
    let (card, _version) = create_card_of_type(&pg, &seeded, &board, &active, "delivery").await;
    let spec = put_spec(&pg, &seeded, &card, ONE_SCENARIO_FEATURE, None).await;
    assert_eq!(spec.status, 200, "{}", spec.body);

    let project = project_of(&pg, &seeded, &board).await;
    let config = deployment_config(&pg);
    let running = support::Running::start_with_config(config.clone()).await;
    let (stub, api_url) = start_stub().await;
    let cluster = cluster(&api_url);
    let page = page_fixture();

    let definition = json!({
        "schema": 1,
        "nodes": [{
            "id": "run-gherkin",
            "kind": "action",
            "action": RUN_GHERKIN,
            "input_template": {
                "card_id": "{{ run.card_id }}",
                "scenario": VERIFY_KEY,
                "target_url": format!("file://{}", page.display()),
                "timeout_per_test_ms": 60000,
            },
            "scenario_keys": [VERIFY_KEY],
        }],
        "edges": [],
    });
    let workflow = publish_workflow(&pg, &seeded, definition).await;
    let run = start_run(&pg, &seeded, &workflow, project, &card, &[VERIFY_KEY]).await;
    tick(&pg, seeded.tenant, &run).await;

    let (job, _attempt, token) =
        claim_executor_job(&pg, seeded.tenant, &config, &cluster, &stub, RUN_GHERKIN).await;
    let started = Utc::now();
    let result = json!({
        "schema": "runner/v1",
        "job_id": job.id,
        "attempt": job.attempts,
        "status": "failed",
        "error": {
            "class": "permanent",
            "code": "scenario_failed",
            "message": "the scenario failed",
        },
        "artefacts": [],
        "metrics": {},
        "started_at": started.to_rfc3339(),
        "finished_at": (started + chrono::Duration::seconds(1)).to_rfc3339(),
    });
    let (status, body) = running
        .http(
            reqwest::Method::POST,
            &format!("/api/jobs/{}/result", job.id),
            Some(token.as_str()),
            &[],
            Some(result),
        )
        .await;
    assert_eq!(status, 202, "the result is recorded: {body}");

    let failure = runner_dispatch::step_with(&pg.runtime, &config, seeded.tenant, &job, &cluster)
        .await
        .expect_err("a failed result is not a success");
    assert!(
        failure.permanent,
        "the failure is permanent: {}",
        failure.message
    );
    let attempt = store::runner::attempt(&pg.runtime, seeded.tenant, job.id, job.attempts)
        .await
        .expect("read the attempt")
        .expect("the attempt exists");
    assert_eq!(attempt.status, "failed");
    let dead = store::jobs::finish_dead(
        &pg.runtime,
        seeded.tenant,
        job.id,
        job.lease_token.expect("the claim's lease"),
        &failure.message,
    )
    .await
    .expect("dead-letter the job");
    assert!(dead, "the lease holder dead-letters the job");

    // The action step succeeded, so the run itself settles succeeded — and still proves nothing.
    tick(&pg, seeded.tenant, &run).await;
    let refreshed = call(
        &pg,
        &seeded,
        request(seeded.user_id, "runs.get", json!({ "id": run })),
    )
    .await
    .expect("runs.get runs");
    assert_eq!(
        output(&refreshed.body)["run"]["status"],
        json!("succeeded"),
        "{}",
        refreshed.body
    );

    let refused = request_scenario_gate(&pg, &seeded, &card, json!([]))
        .await
        .expect_err("a failed attempt proves no scenario");
    assert_eq!(refused.status, 422, "{}", refused.detail);
    assert_eq!(refused.code, "work_package_evidence_unmet");
    assert!(
        refused.detail.contains(VERIFY_KEY),
        "the refusal names the scenario: {}",
        refused.detail
    );

    let _ = std::fs::remove_file(&page);
}

/// A succeeded result that omits the declared `report.json` artefact proves nothing: `runner/v1`
/// refuses it, the attempt is failed, and the gate refuses with the scenario named.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn a_succeeded_result_without_the_declared_report_proves_no_scenario() {
    let (pg, seeded) = fixture().await;
    seed_delivery_card_type(&pg, &seeded).await;
    let (board, active, _done) = board_and_lanes(&pg, &seeded).await;
    let (card, _version) = create_card_of_type(&pg, &seeded, &board, &active, "delivery").await;
    let spec = put_spec(&pg, &seeded, &card, ONE_SCENARIO_FEATURE, None).await;
    assert_eq!(spec.status, 200, "{}", spec.body);

    let project = project_of(&pg, &seeded, &board).await;
    let config = deployment_config(&pg);
    let running = support::Running::start_with_config(config.clone()).await;
    let (stub, api_url) = start_stub().await;
    let cluster = cluster(&api_url);
    let page = page_fixture();

    let definition = json!({
        "schema": 1,
        "nodes": [{
            "id": "run-gherkin",
            "kind": "action",
            "action": RUN_GHERKIN,
            "input_template": {
                "card_id": "{{ run.card_id }}",
                "scenario": VERIFY_KEY,
                "target_url": format!("file://{}", page.display()),
                "timeout_per_test_ms": 60000,
            },
            "scenario_keys": [VERIFY_KEY],
        }],
        "edges": [],
    });
    let workflow = publish_workflow(&pg, &seeded, definition).await;
    let run = start_run(&pg, &seeded, &workflow, project, &card, &[VERIFY_KEY]).await;
    tick(&pg, seeded.tenant, &run).await;

    let (job, _attempt, token) =
        claim_executor_job(&pg, seeded.tenant, &config, &cluster, &stub, RUN_GHERKIN).await;
    let started = Utc::now();
    let result = json!({
        "schema": "runner/v1",
        "job_id": job.id,
        "attempt": job.attempts,
        "status": "succeeded",
        "error": null,
        "artefacts": [],
        "metrics": {},
        "started_at": started.to_rfc3339(),
        "finished_at": (started + chrono::Duration::seconds(1)).to_rfc3339(),
    });
    let (status, body) = running
        .http(
            reqwest::Method::POST,
            &format!("/api/jobs/{}/result", job.id),
            Some(token.as_str()),
            &[],
            Some(result),
        )
        .await;
    assert_eq!(
        status, 422,
        "a success without the declared report is refused: {body}"
    );
    let detail = text(&body, "detail");
    assert!(
        detail.contains("must carry every declared output"),
        "the refusal names the declared output: {detail}"
    );
    let attempt = store::runner::attempt(&pg.runtime, seeded.tenant, job.id, job.attempts)
        .await
        .expect("read the attempt")
        .expect("the attempt exists");
    assert_eq!(
        attempt.status, "dispatched",
        "the invalid result was never recorded"
    );
    let dead = store::jobs::finish_dead(
        &pg.runtime,
        seeded.tenant,
        job.id,
        job.lease_token.expect("the claim's lease"),
        &detail,
    )
    .await
    .expect("dead-letter the job");
    assert!(dead, "the lease holder dead-letters the job");

    // The action step succeeded, so the run itself settles succeeded — and still proves nothing.
    tick(&pg, seeded.tenant, &run).await;
    let refused = request_scenario_gate(&pg, &seeded, &card, json!([]))
        .await
        .expect_err("an invalid result proves no scenario");
    assert_eq!(refused.status, 422, "{}", refused.detail);
    assert_eq!(refused.code, "work_package_evidence_unmet");
    assert!(
        refused.detail.contains(VERIFY_KEY),
        "the refusal names the scenario: {}",
        refused.detail
    );

    let _ = std::fs::remove_file(&page);
}
