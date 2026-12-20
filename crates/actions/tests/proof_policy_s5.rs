//! #3002 REM.3 — the S5 proof gate policy is live, visible and refuses close without a
//! certificate.
//!
//! The seeded unit is chartered through the engine's own `development_projects.charter`
//! (`support::proof::charter_unit(..., required=true)`), so its `proof_policy` row pins
//! `docs/SPEC_V2.md` with `required: true`. Closing the unit without a certificate is refused
//! with the typed `gate_evidence_missing` refusal naming `lean_proof` and its policy, and the
//! proof surfaces show the gap: `proofs.list` for the unit returns no certificate while
//! `proofs.catalogue` carries one named `policy_gap` entry classified from the same evaluation
//! the close gate uses. Recording a valid certificate clears the gap and lets the close open.
//!
//! `cargo test -p conveyor-actions --test proof_policy_s5`.

#[path = "support/mod.rs"]
mod support;

use serde_json::{Value, json};
use uuid::Uuid;

use support::proof;

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

async fn fixture() -> (support::Pg, support::Seeded) {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    proof::prover().await;
    proof::seal_lean4(&pg, seeded.tenant).await;
    (pg, seeded)
}

async fn close(
    pg: &support::Pg,
    seeded: &support::Seeded,
    development_project_id: &str,
) -> Result<conveyor_actions::InvokeOutcome, conveyor_actions::ActionError> {
    // #1480: the close resolves the project's CI run against GitHub. The stub registers the run
    // the evidence names; a close that refuses before the resolution (the required proof
    // policy) simply never asks it.
    let github = support::GitHubStub::start("ahead").await;
    if let Some((run_id, head)) =
        support::ci_evidence(pg, seeded.tenant, development_project_id).await
    {
        github.add_run(&run_id, "success", &head);
    }
    // #2310 Design A: the close re-observes the public digest route; the fixture's probe serves
    // the recorded digest.
    let _probe = support::seed_live_check_probe(pg, seeded.tenant, development_project_id).await;
    conveyor_actions::invoke_with_build(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        proof::request(
            "development_projects.close",
            seeded.user_id,
            json!({"development_project_id": development_project_id}),
            None,
        ),
        Default::default(),
        github.sources(),
    )
    .await
}

async fn catalogue(pg: &support::Pg, seeded: &support::Seeded) -> Value {
    let outcome = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        proof::request(
            "proofs.catalogue",
            seeded.user_id,
            json!({"limit": 200}),
            None,
        ),
    )
    .await
    .expect("proofs.catalogue");
    assert_eq!(outcome.status, 200, "{}", outcome.body);
    output(&outcome.body).clone()
}

/// The `policy_gap` entries the catalogue reports for one development project.
fn policy_gaps(catalogue: &Value, development_project_id: &str) -> Vec<Value> {
    catalogue["gaps"]
        .as_array()
        .cloned()
        .unwrap_or_default()
        .into_iter()
        .filter(|gap| {
            gap["classification"] == "policy_gap"
                && gap["development_project_id"] == development_project_id
        })
        .collect()
}

async fn policy_required(pg: &support::Pg, tenant_id: Uuid, development_project_id: &str) -> bool {
    sqlx::query_scalar(
        "SELECT required FROM proof_policy
          WHERE tenant_id = $1 AND development_project_id = $2",
    )
    .bind(tenant_id)
    .bind(Uuid::parse_str(development_project_id).expect("a development project id"))
    .fetch_one(&pg.super_pool)
    .await
    .expect("the proof_policy row")
}

/// Scenario: a project with a required proof policy refuses close without a valid certificate.
/// Given a seeded project carrying required proof_policy, when the unit close is attempted
/// without a certificate, then the close is refused and the proof surfaces show the gap.
// @verify=REM.3
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn required_proof_policy_refuses_close_and_surfaces_the_gap() {
    let (pg, seeded) = fixture().await;

    // Given a seeded project carrying required proof_policy.
    let unit = proof::charter_unit(&pg, &seeded, 3002, true).await;
    proof::drive_unit_to_live(&pg, &seeded, &unit).await;
    assert!(
        policy_required(&pg, seeded.tenant_id, &unit.development_project_id).await,
        "the seeded project carries a required proof_policy"
    );

    // Before any certificate exists, the proof surface names the policy gap.
    let before = catalogue(&pg, &seeded).await;
    let gaps_before = policy_gaps(&before, &unit.development_project_id);
    assert_eq!(
        gaps_before.len(),
        1,
        "one policy gap for the required unit: {before}"
    );
    assert_eq!(gaps_before[0]["verify"], "PROOF-POLICY", "{gaps_before:?}");
    assert_eq!(
        gaps_before[0]["classification"], "policy_gap",
        "{gaps_before:?}"
    );
    assert_eq!(
        gaps_before[0]["code"], "gate_evidence_missing",
        "the surface reports the same refusal code the close gate returns: {gaps_before:?}"
    );
    assert_eq!(
        gaps_before[0]["spec_sha256"],
        proof::spec_sha256(),
        "the gap names the pinned specification: {gaps_before:?}"
    );
    assert_eq!(
        gaps_before[0]["required_link_grade"], "assumed",
        "the gap names the policy's link-grade floor: {gaps_before:?}"
    );
    assert!(
        gaps_before[0]["reason"]
            .as_str()
            .is_some_and(|reason| reason.contains("certificate")),
        "the gap names the missing certificate: {gaps_before:?}"
    );

    // When the unit close is attempted without a certificate, it is refused.
    let refused = close(&pg, &seeded, &unit.development_project_id)
        .await
        .expect_err("a required proof_policy refuses a close without a certificate");
    assert_eq!(refused.status, 422, "{refused:?}");
    assert_eq!(refused.code, "gate_evidence_missing", "{refused:?}");
    assert!(
        refused.detail.contains("lean_proof") && refused.detail.contains("proof_policy"),
        "the refusal names the missing lean_proof certificate and its policy: {refused:?}"
    );

    // The proof list for the unit subject shows no certificate recorded yet.
    let listed = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        proof::request(
            "proofs.list",
            seeded.user_id,
            json!({
                "subject_type": "unit",
                "subject_id": unit.development_project_id.as_str(),
            }),
            None,
        ),
    )
    .await
    .expect("proofs.list");
    assert_eq!(listed.status, 200, "{}", listed.body);
    assert!(
        output(&listed.body)
            .as_array()
            .is_some_and(|rows| rows.is_empty()),
        "no certificate is recorded for the unit: {}",
        listed.body
    );

    // Recording the certificate clears the gap and the unit then closes.
    let (proof_id, _) = proof::record_unit(&pg, &seeded, &unit).await;
    let after = catalogue(&pg, &seeded).await;
    assert!(
        policy_gaps(&after, &unit.development_project_id).is_empty(),
        "a valid certificate clears the policy gap: {after}"
    );
    let closed = close(&pg, &seeded, &unit.development_project_id)
        .await
        .expect("a certified unit closes");
    assert_eq!(closed.status, 201, "{}", closed.body);
    let dod = &output(&closed.body)["closure"]["dod"];
    assert_eq!(dod["required"], true);
    assert_eq!(dod["lean_proof"], "proven");
    assert_eq!(dod["proof_id"], proof_id);
}
