//! conveyor#1693 — a known runner kind with no configured image is refused permanently by name,
//! and the worker routes it to the dispatcher instead of the ordinary handler.
//!
//! `verify.command` runs in a pod like every runner kind. The deployment's
//! `CONVEYOR_RUNNER_IMAGES` map decides which image; a deployment without an entry must fail the
//! dispatch by name before any Kubernetes object exists. Routing on the build's known kinds is
//! what makes that refusal reachable: a kind absent from the map but known to the build is still
//! a runner kind.

#[path = "common/mod.rs"]
mod common;
#[path = "runner_harness/mod.rs"]
mod runner_harness;

use conveyor_actions::verify::VERIFY_COMMAND;
use conveyor_server::runner_dispatch;
use runner_harness::{a_claimed_job_with, a_tenant, cluster, config, start_stub};
use serde_json::json;

/// @verify=exec-command-no-image — a kind with no configured image is refused by name.
#[tokio::test]
async fn a_verify_command_kind_without_an_image_is_permanent_and_creates_no_job() {
    let db = common::TestDb::fresh().await;
    let tenant = a_tenant(&db.runtime).await;
    let (stub, api_url) = start_stub().await;
    let cluster = cluster(&api_url);
    let config = config();

    assert!(
        runner_dispatch::routes_to_runner(&config, VERIFY_COMMAND),
        "a known runner kind is routed to the dispatcher even with no image"
    );
    assert!(
        !runner_dispatch::handles(&config, VERIFY_COMMAND),
        "this config maps no image for the kind"
    );

    let job = a_claimed_job_with(
        &db.runtime,
        tenant,
        VERIFY_COMMAND,
        json!({
            "params": {
                "feature": "Feature: the work package\n\n  Scenario: the first part\n    Given a work package\n",
                "scenario": "the first part",
                "command": ["cargo", "test", "-p", "conveyor-actions"],
                "timeout_ms": 60000,
            },
            "outputs": [{
                "name": "report.json",
                "content_type": "application/json",
                "max_bytes": 1024,
            }],
            "limits": {
                "cpu_millis": 500,
                "memory_bytes": 536870912,
                "wall_secs": 900,
                "max_output_bytes": 1024,
            },
        }),
    )
    .await;

    let failure = runner_dispatch::step_with(&db.runtime, &config, tenant, &job, &cluster)
        .await
        .expect_err("no image, no dispatch");
    assert!(failure.permanent, "a missing image is never retried");
    assert!(
        failure.message.contains("no image"),
        "the failure names what is missing: {}",
        failure.message
    );
    assert!(
        failure.message.contains(VERIFY_COMMAND),
        "the failure names the kind: {}",
        failure.message
    );
    assert!(
        stub.job_names().is_empty(),
        "an unconfigured kind never creates a Kubernetes Job"
    );
}
