//! TOOL.17 — the job-path decision is recorded and the code matches it (package B, #2124).
//!
//! The owner decision of 2026-12-10 is ADR 0030 decision 5: the broker (`tools.call`) is the only
//! way a conveyor-internal run reaches a job backend, and the measured V1 external set is eight
//! product actions and four test doubles (amended 2026-12-15, #2293). The test reads the decision
//! row and asserts the code carries the chosen path: the broker action is registered, and the
//! migrated `retrieval.query` is a toolkit operation rather than a second engine path.
//!
//! @verify=TOOL.17

use conveyor_actions::registry::registry;
use conveyor_actions::toolkits::manifests;

const ADR: &str = include_str!(concat!(
    env!("CARGO_MANIFEST_DIR"),
    "/../../docs/decisions/0030-package-b-governance-contracts.md"
));

#[test]
fn the_job_path_decision_is_recorded() {
    // The ADR wraps at 88 columns, so a phrase can span lines; compare against the unwrapped
    // decision text. Its registered content hash is refreshed by the design-pack DB half.
    let decision = ADR.split_whitespace().collect::<Vec<_>>().join(" ");
    assert!(
        decision.contains("**The broker is the only job path.**"),
        "ADR 0030 carries no typed job-path decision row"
    );
    assert!(
        decision.contains(
            "`tools.call` (§11.3) is the only way a conveyor-internal run reaches a job backend"
        ),
        "the decision row does not name the chosen path"
    );
    assert!(
        decision.contains("eight product actions and four test doubles"),
        "the decision row does not record the measured V1 external set"
    );
    assert!(
        decision.contains(
            "`workers.list`, `providers.list`, `artifacts.list` and `billing.summary` are internal since #450"
        ),
        "the decision row does not name the internal V1 actions"
    );
    assert!(
        decision.contains("`graphs.list` is retired"),
        "the decision row does not record the retired V1 action"
    );
    assert!(
        decision.contains(
            "`coding_jobs.create|get` and `retrieval.query` are the External destinations"
        ),
        "the decision row does not name the External destinations"
    );
    assert!(
        decision.contains("`fixtures.echo|slow|fail|timeout` are test doubles"),
        "the decision row does not name the fixture test doubles"
    );

    assert!(
        registry().get("tools.call").is_some(),
        "the recorded path is not the code's path: tools.call is not registered"
    );

    let embedded = manifests().expect("the embedded toolkit manifests parse");
    let retrieval = embedded
        .iter()
        .find(|toolkit| toolkit.key == "retrieval")
        .expect("the retrieval toolkit is embedded");
    assert!(
        retrieval
            .tools
            .iter()
            .any(|tool| tool.action == "retrieval.query"),
        "the migrated V1 action is not published as a toolkit operation"
    );
}
