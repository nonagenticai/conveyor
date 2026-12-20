//! #1472 — the release gate resolves a programme bundle's leaf certificates.
//!
//! A bundle's Lean theorem proves only the expected-set statement (the leaf *names* cover the set
//! and their digests are distinct). The gate must additionally refuse a bundle whose leaf
//! certificate is `unproven`, missing, tampered or off-spec; otherwise `proven` on a bundle would
//! launder an unproven leaf. `@verify=proof-bundle.1` and `@verify=proof-bundle.2` are the issue's
//! two scenarios; `every_bad_leaf_is_refused` covers the fail-closed branches.
//!
//! `rbuild -- test -p conveyor-actions --test programme_bundle_verdict`.

#[path = "support/mod.rs"]
mod support;

use conveyor_actions::proof::programme::{self, Leaf};
use serde_json::{Value, json};
use uuid::Uuid;

use support::proof;

fn output(body: &Value) -> &Value {
    body.get("output").unwrap_or(body)
}

async fn fixture() -> (support::Pg, support::Seeded) {
    let pg = support::Pg::fresh().await;
    let seeded = support::seed(&pg, "dev-a", "alice", "Alice").await;
    conveyor_store::seed::catalogue(&pg.owner)
        .await
        .expect("the catalogue seed");
    proof::prover().await;
    proof::seal_lean4(&pg, seeded.tenant).await;
    (pg, seeded)
}

/// A delivery project the gate can hang on.
async fn project(pg: &support::Pg, seeded: &support::Seeded) -> String {
    let outcome = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        proof::request(
            "projects.create",
            seeded.user_id,
            json!({"title": "proof bundle", "project_type_code": "delivery"}),
            None,
        ),
    )
    .await
    .expect("projects.create");
    assert_eq!(outcome.status, 201, "{}", outcome.body);
    output(&outcome.body)["id"]
        .as_str()
        .expect("the project id")
        .to_owned()
}

/// A release gate citing one certificate, pinned to the programme specification.
fn gate(project_id: &str, proof_id: &str) -> Value {
    json!({
        "project_id": project_id,
        "gate": "release",
        "kind": "programme",
        "description": "the release gate",
        "require_evidence": true,
        "required_kinds": ["lean_proof"],
        "pinned_spec_sha256": programme::SPEC_V2_SHA256,
        "evidence": [{ "kind": "lean_proof", "id": proof_id }],
    })
}

async fn request_gate(
    pg: &support::Pg,
    seeded: &support::Seeded,
    input: Value,
) -> Result<conveyor_actions::InvokeOutcome, conveyor_actions::ActionError> {
    conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        proof::request("approvals.request", seeded.user_id, input, None),
    )
    .await
}

/// Record one certificate over `facts` with the given subject kind, theorem and specification.
async fn record(
    pg: &support::Pg,
    seeded: &support::Seeded,
    facts: &Value,
    theorem: &str,
    subject_type: &str,
    spec_sha256: &str,
) -> (String, String) {
    let source = conveyor_actions::proof::render::render(facts, theorem).expect("the facts render");
    let (key, input) = proof::check(pg, seeded, &source).await;
    let outcome = conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        proof::request(
            "proofs.record",
            seeded.user_id,
            json!({
                "action": "lean4.check",
                "idempotency_key": key,
                "invocation_input": input,
                "subject_type": subject_type,
                "subject_id": Uuid::now_v7(),
                "spec_name": "SPEC_V2",
                "spec_sha256": spec_sha256,
                "facts_canonical": facts.to_string(),
                "theorem": theorem,
                "trust": "kernel",
            }),
            None,
        ),
    )
    .await
    .expect("proofs.record");
    assert_eq!(outcome.status, 201, "{}", outcome.body);
    let body = &outcome.body["output"];
    (
        body["id"].as_str().expect("the certificate id").to_owned(),
        body["certificate_sha256"]
            .as_str()
            .expect("the certificate digest")
            .to_owned(),
    )
}

/// A leaf's facts, naming the specification the certificate pins. `proofs.record` refuses a
/// certificate whose facts name a different spec than the pin, so the leaf must be rendered on the
/// same digest the bundle uses.
fn leaf_facts(marker: &str, spec_sha256: &str) -> Value {
    json!({
        "kind": "slice",
        "spec_sha256": spec_sha256,
        "model_sha256": conveyor_actions::proof::render::model_sha256(),
        "state": "closed",
        "required": ["gate", marker],
        "present": ["gate", marker],
    })
}

/// A leaf certificate the stub prover accepts (verdict `proven`).
async fn proven_leaf(pg: &support::Pg, seeded: &support::Seeded, marker: &str) -> (String, String) {
    let facts = leaf_facts(marker, programme::SPEC_V2_SHA256);
    record(
        pg,
        seeded,
        &facts,
        proof::THEOREM,
        "unit_ledger",
        programme::SPEC_V2_SHA256,
    )
    .await
}

/// A leaf certificate the stub prover refutes (verdict `unproven`).
async fn unproven_leaf(
    pg: &support::Pg,
    seeded: &support::Seeded,
    marker: &str,
) -> (String, String) {
    let facts = leaf_facts(marker, programme::SPEC_V2_SHA256);
    proof::prover().await.refute(&proof::source(&facts));
    record(
        pg,
        seeded,
        &facts,
        proof::THEOREM,
        "unit_ledger",
        programme::SPEC_V2_SHA256,
    )
    .await
}

/// A proven programme bundle over `(slice, certificate digest)` pairs.
async fn bundle(
    pg: &support::Pg,
    seeded: &support::Seeded,
    leaves: &[(&str, &str)],
) -> (String, String) {
    let expected: Vec<String> = leaves
        .iter()
        .map(|(slice, _)| (*slice).to_owned())
        .collect();
    let leaves: Vec<Leaf> = leaves
        .iter()
        .map(|(slice, digest)| Leaf::new(*slice, *digest))
        .collect();
    let facts = programme::facts(&expected, &leaves);
    record(
        pg,
        seeded,
        &facts,
        "programme_bundle",
        "programme",
        programme::SPEC_V2_SHA256,
    )
    .await
}

async fn assert_refused(
    pg: &support::Pg,
    seeded: &support::Seeded,
    project_id: &str,
    bundle_id: &str,
    code: &str,
) -> conveyor_actions::ActionError {
    let error = request_gate(pg, seeded, gate(project_id, bundle_id))
        .await
        .expect_err("a bundle with a bad leaf does not open the release gate");
    assert_eq!(error.status, 422, "{error:?}");
    assert_eq!(error.code, code, "{error:?}");
    error
}

/// `@verify=proof-bundle.1` — a bundle whose leaf certificate is `unproven` is refused, and the
/// refusal names the leaf and its verdict.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_unproven_leaf_refuses_the_bundle() {
    let (pg, seeded) = fixture().await;
    let project_id = project(&pg, &seeded).await;
    let (_leaf_id, leaf_digest) = unproven_leaf(&pg, &seeded, "bundle-1-leaf").await;
    let (bundle_id, _) = bundle(&pg, &seeded, &[("T0", &leaf_digest)]).await;

    let error = assert_refused(
        &pg,
        &seeded,
        &project_id,
        &bundle_id,
        "gate_evidence_proof_leaf_unproven",
    )
    .await;
    assert!(
        error.detail.contains("T0"),
        "the refusal names the leaf slice: {error:?}"
    );
    assert!(
        error.detail.contains("unproven"),
        "the refusal names the verdict: {error:?}"
    );
}

/// `@verify=proof-bundle.2` — a bundle whose leaves are all proven still opens the gate, and the
/// approval cites the bundle's certificate.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn an_all_proven_bundle_passes() {
    let (pg, seeded) = fixture().await;
    let project_id = project(&pg, &seeded).await;
    let (_leaf_id, leaf_digest) = proven_leaf(&pg, &seeded, "bundle-2-leaf").await;
    let (bundle_id, bundle_digest) = bundle(&pg, &seeded, &[("T0", &leaf_digest)]).await;

    let outcome = request_gate(&pg, &seeded, gate(&project_id, &bundle_id))
        .await
        .expect("an all-proven bundle opens the release gate");
    assert_eq!(outcome.status, 200, "{}", outcome.body);

    let approval_id = output(&outcome.body)["id"]
        .as_str()
        .expect("the approval id")
        .to_owned();
    let meta: Value = sqlx::query_scalar("SELECT meta FROM approval WHERE id = $1")
        .bind(Uuid::parse_str(&approval_id).expect("the approval id"))
        .fetch_one(&pg.super_pool)
        .await
        .expect("the approval row");
    assert_eq!(meta["evidence"][0]["certificate_sha256"], bundle_digest);
}

/// A leaf that is missing, off-spec, tampered or itself a programme bundle is refused with its own
/// code — never silently skipped and never accepted.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn every_bad_leaf_is_refused() {
    let (pg, seeded) = fixture().await;
    let project_id = project(&pg, &seeded).await;

    // A digest the store does not hold.
    let missing = "d".repeat(64);
    let (missing_bundle, _) = bundle(&pg, &seeded, &[("T0", &missing)]).await;
    let error = assert_refused(
        &pg,
        &seeded,
        &project_id,
        &missing_bundle,
        "gate_evidence_proof_leaf_missing",
    )
    .await;
    assert!(
        error.detail.contains("T0"),
        "the refusal names the leaf slice: {error:?}"
    );

    // A proven leaf on a different specification than the bundle. Its own certificate is
    // consistent (facts and pin agree); the bundle is what disagrees.
    let off_spec_spec = proof::spec_sha256();
    let off_spec_facts = leaf_facts("bundle-off-spec-leaf", &off_spec_spec);
    let (_off_spec_id, off_spec_digest) = record(
        &pg,
        &seeded,
        &off_spec_facts,
        proof::THEOREM,
        "unit_ledger",
        &off_spec_spec,
    )
    .await;
    let (off_spec_bundle, _) = bundle(&pg, &seeded, &[("T0", &off_spec_digest)]).await;
    assert_refused(
        &pg,
        &seeded,
        &project_id,
        &off_spec_bundle,
        "gate_evidence_proof_leaf_spec",
    )
    .await;

    // A leaf whose stored columns no longer describe its certificate digest.
    let (tampered_id, tampered_digest) = proven_leaf(&pg, &seeded, "bundle-tampered-leaf").await;
    let (tampered_bundle, _) = bundle(&pg, &seeded, &[("T0", &tampered_digest)]).await;
    sqlx::query("UPDATE proof SET lean_source = lean_source || E'\\n-- tampered' WHERE id = $1")
        .bind(Uuid::parse_str(&tampered_id).expect("the leaf id"))
        .execute(&pg.super_pool)
        .await
        .expect("tamper the leaf source");
    assert_refused(
        &pg,
        &seeded,
        &project_id,
        &tampered_bundle,
        "gate_evidence_proof_leaf_digest",
    )
    .await;

    // A programme bundle used as a leaf: nested bundles could hide unproven leaves.
    let (_inner_leaf_id, inner_leaf_digest) =
        proven_leaf(&pg, &seeded, "bundle-nested-inner-leaf").await;
    let (inner_bundle_id, inner_bundle_digest) =
        bundle(&pg, &seeded, &[("T0", &inner_leaf_digest)]).await;
    let (nested_bundle, _) = bundle(&pg, &seeded, &[("T0", &inner_bundle_digest)]).await;
    let error = assert_refused(
        &pg,
        &seeded,
        &project_id,
        &nested_bundle,
        "gate_evidence_proof_leaf_nested",
    )
    .await;
    assert!(
        error.detail.contains("another programme bundle"),
        "{error:?}"
    );
    // The inner bundle itself still opens the gate; only the nesting is refused.
    let inner = request_gate(&pg, &seeded, gate(&project_id, &inner_bundle_id))
        .await
        .expect("the inner all-proven bundle opens the gate");
    assert_eq!(inner.status, 200, "{}", inner.body);
}
