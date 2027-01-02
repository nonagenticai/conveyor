//! #2679 — the minimal BDD → Lean evidence path for a work-package card.
//!
//! The stored work-package feature is parsed by the domain parser and compiled by the #2649
//! acceptance-contract compiler; the card facts render through the `scenario_contract` facts
//! kind; a stub `lean4.check` answers and `proofs.record` stores the certificate; and the
//! `card_done` gate accepts `{scenario, proof_id}` only for a proven certificate that belongs to
//! that card and pins its stored spec digest.
//!
//! `cargo test -p conveyor-actions --test work_package_lean`.

use crate::support;

use std::path::{Path, PathBuf};

use conveyor_actions::proof::scenario;
use conveyor_domain::work_package_spec::parse_feature;
use conveyor_store::begin_scoped;
use serde_json::{Value, json};
use support::proof;
use support::work_package as wp;
use uuid::Uuid;

/// A feature whose steps are bound by the repository's embedded `proof/bindings/as-10-board.toml`.
const FEATURE: &str = "Feature: board move acceptance\n\n  @verify=WP-board.move-1\n  Scenario: an invalid transition is refused\n    Given a card in a state that cannot move to the requested state\n    When cards.move is invoked\n    Then the call is refused with a 409\n    And the card keeps its state\n";

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("crates/")
        .parent()
        .expect("the repository root")
        .to_path_buf()
}

fn is_lean_identifier(name: &str) -> bool {
    let mut chars = name.chars();
    matches!(chars.next(), Some(first) if first.is_ascii_alphabetic() || first == '_')
        && chars.all(|character| character.is_ascii_alphanumeric() || character == '_')
}

#[test]
// @verify=WPLEAN.1
fn a_work_package_scenario_compiles_to_a_lean_obligation() {
    let feature = format!(
        "{FEATURE}\n  @verify=WP-board-move-1\n  Scenario: another invalid transition is refused\n    Given a card in a state that cannot move to the requested state\n    When cards.move is invoked\n    Then the call is refused with a 409\n    And the card keeps its state\n"
    );
    let scenarios = parse_feature(&feature).expect("the domain parser accepts the feature");
    assert_eq!(scenarios.len(), 2);
    let bindings = conveyor_spec_ir::Bindings::from_dir(&repo_root().join("proof/bindings"))
        .expect("the committed bindings load");
    let compiled = conveyor_spec_ir::compile_work_package_scenarios(
        &conveyor_spec_ir::WorkPackageInput {
            service: Some("card-test"),
            feature: "board move acceptance",
            scenarios: &scenarios,
            source: Some("card:test"),
            verification: Some("cargo test -p conveyor-actions --test work_package_lean"),
        },
        &bindings,
    )
    .expect("the work-package feature compiles");
    assert_eq!(compiled.contracts.len(), 2);
    assert!(compiled.gaps.is_empty(), "{:?}", compiled.gaps);
    let first = compiled
        .contracts
        .iter()
        .find(|contract| contract.key == "an-invalid-transition-is-refused")
        .expect("the first scenario compiles");
    assert_eq!(first.verify, "WP-board.move-1");
    assert_eq!(first.contract.service, "card-test");
    assert_eq!(first.contract.action, "cards.move");
    assert_eq!(first.contract.feature, "board move acceptance");
    assert_eq!(first.contract.source, "card:test");
    assert_eq!(
        first.contract.verification,
        "cargo test -p conveyor-actions --test work_package_lean"
    );
    assert_eq!(first.contract.given.len(), 1);
    assert_eq!(first.contract.then.len(), 2);

    // The two arbitrary @verify ids sanitize to the same base; their identifiers are still
    // stable, Lean-safe and unique within the card/spec.
    let identifiers: Vec<&str> = compiled
        .contracts
        .iter()
        .map(|contract| contract.lean_ident.as_str())
        .collect();
    assert!(
        identifiers.iter().all(|name| is_lean_identifier(name)),
        "{identifiers:?}"
    );
    assert_ne!(identifiers[0], identifiers[1], "{identifiers:?}");
    assert!(identifiers.iter().all(|name| name.starts_with("scenario_")));

    let lean = &compiled.lean_source;
    assert!(lean.contains("import Conveyor.Contract"), "{lean}");
    for contract in &compiled.contracts {
        assert!(
            lean.contains(&format!("def {} : Scenario :=", contract.lean_ident)),
            "{lean}"
        );
        assert!(
            lean.contains(&format!(
                "def {}_wellFormed : Prop := Scenario.WellFormed {}",
                contract.lean_ident, contract.lean_ident
            )),
            "{lean}"
        );
    }
    for forbidden in ["sorry", "native_decide", "axiom "] {
        assert!(
            !lean.contains(forbidden),
            "generated source carries {forbidden}"
        );
    }
}

#[test]
fn unbound_work_package_steps_are_reported_as_gaps_not_a_card_failure() {
    let feature = format!(
        "{FEATURE}\n  @verify=WP-gap-1\n  Scenario: an unbound step is a gap\n    Given a card in a state that cannot move to the requested state\n    When an unbound action happens\n    Then the call is refused with a 409\n"
    );
    let scenarios = parse_feature(&feature).expect("the feature parses");
    let bindings = conveyor_spec_ir::Bindings::from_embedded().expect("embedded bindings load");
    let compiled = conveyor_spec_ir::compile_work_package_scenarios(
        &conveyor_spec_ir::WorkPackageInput {
            service: None,
            feature: "board move acceptance",
            scenarios: &scenarios,
            source: None,
            verification: None,
        },
        &bindings,
    )
    .expect("an unbound step is a gap, not an error");
    assert_eq!(compiled.contracts.len(), 1);
    assert_eq!(compiled.gaps.len(), 1);
    assert_eq!(compiled.gaps[0].verify, "WP-gap-1");
    assert_eq!(
        compiled.gaps[0].reason,
        "no binding for when step \"an unbound action happens\""
    );
    assert_eq!(compiled.contracts[0].contract.source, "");
    assert_eq!(compiled.contracts[0].contract.verification, "");
    assert!(
        !compiled.lean_source.contains("WP-gap-1"),
        "a gap is not emitted as a Lean definition: {}",
        compiled.lean_source
    );
}

async fn proof_fixture() -> (support::Pg, support::Seeded) {
    let (pg, seeded) = wp::fixture().await;
    proof::prover().await;
    proof::seal_lean4(&pg, seeded.tenant).await;
    (pg, seeded)
}

async fn derive(
    pg: &support::Pg,
    seeded: &support::Seeded,
    card: &str,
) -> scenario::DerivedCardFacts {
    let mut tx = begin_scoped(&pg.runtime, seeded.tenant)
        .await
        .expect("scope the facts read");
    let derived = scenario::derive_card_facts(
        &mut tx,
        seeded.tenant,
        Uuid::parse_str(card).expect("the card id"),
    )
    .await
    .expect("derive the card's scenario-contract facts");
    tx.commit().await.expect("commit the facts read");
    derived
}

async fn record_card_proof(
    pg: &support::Pg,
    seeded: &support::Seeded,
    card: &str,
) -> (String, String, scenario::DerivedCardFacts) {
    let derived = derive(pg, seeded, card).await;
    let (key, input) = proof::check(pg, seeded, &derived.lean_source).await;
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
                "subject_type": "card",
                "subject_id": card,
                "spec_name": derived.spec_name,
                "spec_sha256": derived.spec_sha256,
                "facts_canonical": derived.facts_canonical,
                "theorem": derived.theorem,
                "trust": "kernel",
            }),
            None,
        ),
    )
    .await
    .expect("proofs.record runs");
    assert_eq!(outcome.status, 201, "{}", outcome.body);
    let body = &outcome.body["output"];
    (
        body["id"].as_str().expect("the proof id").to_owned(),
        body["certificate_sha256"]
            .as_str()
            .expect("the certificate digest")
            .to_owned(),
        derived,
    )
}

/// A certificate is checked over the stored spec text, so it never closes a scenario by itself
/// (owner ruling 2026-12-30, conveyor#4591): a request and an approval that rest on it alone are
/// refused. Beside an executed step it is kept, and `cards.spec_get` shows it on the row.
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
// @verify=WPLEAN.2
// @verify=RUNEXEC.14
async fn a_stub_lean4_check_records_proof_evidence_and_spec_get_shows_it_verified() {
    let (pg, seeded) = proof_fixture().await;
    wp::seed_delivery_card_type(&pg, &seeded).await;
    let (board, active, done) = wp::board_and_lanes(&pg, &seeded).await;
    let (card, version) = wp::create_card_of_type(&pg, &seeded, &board, &active, "delivery").await;
    let spec = wp::put_spec(&pg, &seeded, &card, FEATURE, None).await;
    assert_eq!(spec.status, 200, "{}", spec.body);

    let (proof_id, _certificate, derived) = record_card_proof(&pg, &seeded, &card).await;
    assert!(
        derived.lean_source.contains(
            "theorem scenario_contract_ok : Conveyor.ScenarioContract.checkScenarios facts = true := by decide"
        ),
        "{}",
        derived.lean_source
    );
    assert!(
        derived.lean_source.contains("def checkScenarios"),
        "the embedded checker is rendered: {}",
        derived.lean_source
    );
    let facts: Value =
        serde_json::from_str(&derived.facts_canonical).expect("the facts are canonical JSON");
    assert_eq!(facts["kind"], "scenario_contract");
    assert_eq!(facts["spec_sha256"], derived.spec_sha256);
    for field in ["story_sha256", "feature_sha256", "dor_sha256"] {
        assert_eq!(
            facts[field].as_str().map(str::len),
            Some(64),
            "the facts carry a 64-hex {field}: {facts}"
        );
    }

    let certificate = json!({
        "scenario": "an-invalid-transition-is-refused",
        "proof_id": proof_id,
    });
    let refused = wp::request_scenario_gate(&pg, &seeded, &card, json!([certificate]))
        .await
        .expect_err("a certificate alone did not run the scenario");
    assert_eq!(refused.status, 422, "{}", refused.detail);
    assert_eq!(
        refused.code, "gate_evidence_proof_not_executed",
        "{refused:?}"
    );
    let old =
        wp::insert_pending_gate(&pg, &seeded, &card, json!({"evidence": [certificate]})).await;
    let refused = wp::decide_as_reviewer_agent(&pg, &seeded, &old)
        .await
        .expect_err("a gate requested on a certificate alone cannot be approved");
    assert_eq!(
        refused.code, "gate_evidence_proof_not_executed",
        "{refused:?}"
    );

    let key = "an-invalid-transition-is-refused";
    let run = wp::run_to_success(&pg, &seeded, &card, &[key]).await;
    let step = wp::record_runner_step(&pg, &seeded, &card, &run, key).await;
    let gate = wp::request_scenario_gate(
        &pg,
        &seeded,
        &card,
        json!([{"scenario": key, "step_id": step}, certificate]),
    )
    .await
    .expect("the gate accepts a certificate beside an executed step");
    assert_eq!(gate.status, 200, "{}", gate.body);
    wp::approve(&pg, &seeded, &wp::text(wp::output(&gate.body), "id")).await;

    let spec_get = wp::call(
        &pg,
        &seeded,
        wp::request(seeded.user_id, "cards.spec_get", json!({ "card_id": card })),
    )
    .await
    .expect("cards.spec_get");
    assert_eq!(spec_get.status, 200, "{}", spec_get.body);
    let rows = wp::output(&spec_get.body)["dod"]
        .as_array()
        .expect("the DoD rows");
    let row = rows
        .iter()
        .find(|row| row["scenario"] == "an-invalid-transition-is-refused")
        .unwrap_or_else(|| panic!("no DoD row in {}", spec_get.body));
    assert_eq!(row["verified"], json!(true), "{row}");
    assert!(
        row["evidence"]
            .as_array()
            .expect("the row's evidence")
            .iter()
            .any(|item| item["proof_id"] == json!(proof_id)),
        "the row cites the certificate: {row}"
    );

    let moved = wp::move_to_done(&pg, &seeded, &card, version, &done)
        .await
        .expect("the executed step closes the DoD");
    assert_eq!(moved.status, 200, "{}", moved.body);
}

async fn record_error(
    pg: &support::Pg,
    seeded: &support::Seeded,
    card: &str,
    derived: &scenario::DerivedCardFacts,
    facts_canonical: String,
    spec_sha256: String,
) -> conveyor_actions::ActionError {
    conveyor_actions::invoke(
        &pg.runtime,
        conveyor_actions::registry(),
        seeded.tenant,
        proof::request(
            "proofs.record",
            seeded.user_id,
            json!({
                "action": "lean4.check",
                "idempotency_key": "never-called",
                "invocation_input": {"source": "unused"},
                "subject_type": "card",
                "subject_id": card,
                "spec_name": derived.spec_name,
                "spec_sha256": spec_sha256,
                "facts_canonical": facts_canonical,
                "theorem": derived.theorem,
                "trust": "kernel",
            }),
            None,
        ),
    )
    .await
    .expect_err("the forged record must be refused")
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn forged_facts_digests_and_proofs_are_refused() {
    let (pg, seeded) = proof_fixture().await;
    wp::seed_delivery_card_type(&pg, &seeded).await;
    let (board, active, _done) = wp::board_and_lanes(&pg, &seeded).await;
    let (card, _version) = wp::create_card_of_type(&pg, &seeded, &board, &active, "delivery").await;
    let (other, _other_version) =
        wp::create_card_of_type(&pg, &seeded, &board, &active, "delivery").await;
    for target in [card.as_str(), other.as_str()] {
        let spec = wp::put_spec(&pg, &seeded, target, FEATURE, None).await;
        assert_eq!(spec.status, 200, "{}", spec.body);
    }
    let derived = derive(&pg, &seeded, &card).await;

    // Caller-authored facts are refused before the invocation lookup: the engine re-derives
    // them from the stored spec.
    let mut forged: Value =
        serde_json::from_str(&derived.facts_canonical).expect("the derived facts are JSON");
    forged["scenarios"][0]["action"] = json!("cards.delete");
    let error = record_error(
        &pg,
        &seeded,
        &card,
        &derived,
        forged.to_string(),
        derived.spec_sha256.clone(),
    )
    .await;
    assert_eq!(error.status, 422, "{error:?}");
    assert_eq!(error.code, "proof_facts_not_derived", "{error:?}");

    // A certificate pinning another spec digest is refused even with the derived facts.
    let error = record_error(
        &pg,
        &seeded,
        &card,
        &derived,
        derived.facts_canonical.clone(),
        "0".repeat(64),
    )
    .await;
    assert_eq!(error.status, 422, "{error:?}");
    assert_eq!(error.code, "proof_spec_mismatch", "{error:?}");

    let (proof_id, certificate, derived) = record_card_proof(&pg, &seeded, &card).await;

    // Another card's certificate is refused even when its spec digest happens to match.
    let refused = wp::request_scenario_gate(
        &pg,
        &seeded,
        &other,
        json!([{
            "scenario": "an-invalid-transition-is-refused",
            "proof_id": proof_id,
        }]),
    )
    .await
    .expect_err("another card's proof is not evidence for this card");
    assert_eq!(refused.status, 422, "{}", refused.detail);
    assert_eq!(refused.code, "gate_evidence_proof_subject", "{refused:?}");

    // An unproven certificate cannot verify the scenario.
    proof::prover().await.refute(&derived.lean_source);
    let (key, input) = proof::check(&pg, &seeded, &derived.lean_source).await;
    let unproven = conveyor_actions::invoke(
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
                "subject_type": "card",
                "subject_id": card,
                "spec_name": derived.spec_name,
                "spec_sha256": derived.spec_sha256,
                "facts_canonical": derived.facts_canonical,
                "theorem": derived.theorem,
                "trust": "kernel",
            }),
            None,
        ),
    )
    .await
    .expect("proofs.record records the prover's unproven answer");
    assert_eq!(unproven.status, 201, "{}", unproven.body);
    assert_eq!(unproven.body["output"]["verdict"], "unproven");
    let unproven_id = unproven.body["output"]["id"]
        .as_str()
        .expect("the unproven proof id")
        .to_owned();
    proof::prover().await.accept(&derived.lean_source);
    let refused = wp::request_scenario_gate(
        &pg,
        &seeded,
        &card,
        json!([{
            "scenario": "an-invalid-transition-is-refused",
            "proof_id": unproven_id,
        }]),
    )
    .await
    .expect_err("an unproven certificate cannot verify a scenario");
    assert_eq!(refused.status, 422, "{}", refused.detail);
    assert_eq!(refused.code, "gate_evidence_proof_unproven", "{refused:?}");

    // A rewritten certificate digest is refused.
    let proof_uuid = Uuid::parse_str(&proof_id).expect("the proof id");
    sqlx::query("UPDATE proof SET certificate_sha256 = $1 WHERE id = $2")
        .bind("0".repeat(64))
        .bind(proof_uuid)
        .execute(&pg.super_pool)
        .await
        .expect("tamper the certificate digest");
    let refused = wp::request_scenario_gate(
        &pg,
        &seeded,
        &card,
        json!([{
            "scenario": "an-invalid-transition-is-refused",
            "proof_id": proof_id,
        }]),
    )
    .await
    .expect_err("a tampered certificate digest is refused");
    assert_eq!(refused.code, "gate_evidence_proof_digest", "{refused:?}");

    // A rewritten link grade is refused even though link metadata is outside the digest.
    sqlx::query("UPDATE proof SET certificate_sha256 = $1, link_grade = 'traced' WHERE id = $2")
        .bind(&certificate)
        .bind(proof_uuid)
        .execute(&pg.super_pool)
        .await
        .expect("restore the digest and rewrite the link grade");
    let refused = wp::request_scenario_gate(
        &pg,
        &seeded,
        &card,
        json!([{
            "scenario": "an-invalid-transition-is-refused",
            "proof_id": proof_id,
        }]),
    )
    .await
    .expect_err("a scenario-contract proof must carry the producer's assumed link grade");
    assert_eq!(
        refused.code, "gate_evidence_proof_link_grade",
        "{refused:?}"
    );

    // A rewritten spec pin is refused.
    sqlx::query("UPDATE proof SET link_grade = 'assumed', spec_sha256 = $1 WHERE id = $2")
        .bind("b".repeat(64))
        .bind(proof_uuid)
        .execute(&pg.super_pool)
        .await
        .expect("restore the link grade and rewrite the spec pin");
    let refused = wp::request_scenario_gate(
        &pg,
        &seeded,
        &card,
        json!([{
            "scenario": "an-invalid-transition-is-refused",
            "proof_id": proof_id,
        }]),
    )
    .await
    .expect_err("a certificate pinning another spec digest is refused");
    assert_eq!(
        refused.code, "gate_evidence_proof_wrong_spec",
        "{refused:?}"
    );
}

fn fake_lean(dir: &Path, stdout: &str, exit_code: i32) -> PathBuf {
    use std::os::unix::fs::PermissionsExt;

    let path = dir.join(format!("fake-lean-{exit_code}-{}", stdout.len()));
    let script = format!(
        "#!/bin/sh\ncat <<'VERIFY_LEAN_EOF'\n{stdout}\nVERIFY_LEAN_EOF\nexit {exit_code}\n"
    );
    std::fs::write(&path, script).expect("write the fake Lean script");
    let mut permissions = std::fs::metadata(&path)
        .expect("fake Lean metadata")
        .permissions();
    permissions.set_mode(0o755);
    std::fs::set_permissions(&path, permissions).expect("make the fake Lean executable");
    path
}

fn run_verifier(source: &str, lean_output: &str, lean_exit: i32) -> (bool, Value) {
    let dir = tempfile::tempdir().expect("temp dir");
    let script = repo_root().join("proof/scripts/verify-lean.py");
    let source_path = dir.path().join("Check.lean");
    std::fs::write(&source_path, source).expect("write the Lean source");
    let lean = fake_lean(dir.path(), lean_output, lean_exit);
    let output = std::process::Command::new("python3")
        .arg("-I")
        .arg(&script)
        .arg("--theorem")
        .arg("scenario_contract_ok")
        .arg("--lean-cmd")
        .arg(&lean)
        .arg(&source_path)
        .output()
        .expect("run proof/scripts/verify-lean.py");
    let verdict: Value = serde_json::from_slice(&output.stdout).unwrap_or_else(|error| {
        panic!(
            "verifier output is not JSON ({error}): stdout={} stderr={}",
            String::from_utf8_lossy(&output.stdout),
            String::from_utf8_lossy(&output.stderr)
        )
    });
    (output.status.success(), verdict)
}

#[test]
// @verify=WPLEAN.3
fn the_lean_verifier_refuses_sorry_and_nonstandard_axioms() {
    let clean = "theorem scenario_contract_ok : True := by trivial\n";
    let (success, verdict) = run_verifier(
        clean,
        "'scenario_contract_ok' does not depend on any axioms",
        0,
    );
    assert!(success, "{verdict}");
    assert_eq!(verdict["valid"], json!(true), "{verdict}");

    // `sorry` in the source is refused even when the Lean invocation claims a clean answer.
    let (success, verdict) = run_verifier(
        "theorem scenario_contract_ok : True := by sorry\n",
        "'scenario_contract_ok' does not depend on any axioms",
        0,
    );
    assert!(!success, "{verdict}");
    assert_eq!(verdict["valid"], json!(false), "{verdict}");
    assert!(
        verdict["reasons"]
            .as_array()
            .expect("reasons")
            .iter()
            .any(|reason| reason.as_str().is_some_and(|text| text.contains("sorry"))),
        "{verdict}"
    );

    // A non-standard axiom in `#print axioms` is named and refused.
    let (success, verdict) = run_verifier(
        clean,
        "'scenario_contract_ok' depends on axioms: [sorryAx]",
        0,
    );
    assert!(!success, "{verdict}");
    assert_eq!(verdict["valid"], json!(false), "{verdict}");
    assert!(
        verdict["reasons"]
            .as_array()
            .expect("reasons")
            .iter()
            .any(|reason| reason.as_str().is_some_and(|text| text.contains("sorryAx"))),
        "{verdict}"
    );

    let (success, verdict) = run_verifier(
        clean,
        "'scenario_contract_ok' depends on axioms: [cheat]",
        0,
    );
    assert!(!success, "{verdict}");
    assert_eq!(verdict["valid"], json!(false), "{verdict}");
    assert!(
        verdict["reasons"]
            .as_array()
            .expect("reasons")
            .iter()
            .any(|reason| reason.as_str().is_some_and(|text| text.contains("cheat"))),
        "{verdict}"
    );
}
