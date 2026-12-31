---
document: T2/evidence
version: 1
status: draft
project: T2
category: evidence
owner: programme-manager
reviewer: Architecture Board
review_date: 2026-12-21
artifact_kind: evidence
phase: G
plateau: capability
---

# T2 — Decision ladder: declared-rule evidence (issue #3140)

## Claim

The §7.3 mandatory decisions run through laya under seeded default `decision_policy` rows: the
repository seed and a freshly seeded tenant carry the seven cases (request classification,
project type, job/capability routing, coach triage/remedy, severity, gate pre-check and kata
candidate selection) with published option sets and a default laya inference config
(`RULESP4.1`). Request classification, project type, job routing, coach triage/remedy, incident
severity and kata candidate selection are recorded on the decision ladder through the real
three-call `ladder.prepare` → `laya.classify` → `ladder.evaluate` path with the option set and
pinned policy, refinement and laya config versions; keyword substrings and caller/agent-supplied
classes no longer decide them, and the fail policy is applied on low-confidence or unavailable
answers (`RULESP4.2`). A named gate pre-check is never skipped: a tenant with no effective
`gate.precheck` policy is refused `gate_unavailable` before any model call, while a configured
tenant records a pinned laya-backed pre-check decision (`RULESP4.3`).

This page records the rule proofs of issue #3140. It does not alter the T2 acceptance manifest's
declared gate or the live T2 acceptance receipt.

## Evidence

- `crates/actions/tests/t1_t2_declared_rules.rs::the_seeded_default_decision_policies_exist_for_freshly_seeded_tenants`
- `crates/actions/tests/t1_t2_declared_rules.rs::mandatory_decisions_are_made_by_laya_and_recorded_on_the_decision_ladder`
- `crates/actions/tests/t1_t2_declared_rules.rs::a_low_confidence_decision_is_handed_to_a_person`
- `crates/actions/tests/t1_t2_declared_rules.rs::an_unavailable_project_type_decision_is_an_error_not_a_question`
- `crates/actions/tests/internal_agent_runtime.rs::no_policy_refuses_the_named_gate_precheck_instead_of_skipping_it`
- `crates/actions/tests/internal_agent_runtime.rs::a_configured_gate_precheck_records_a_laya_decision_with_its_pins`
- `seed/decision-policies.json` and `crates/store/src/seed_ladder.rs`
- `crates/actions/src/decision_case.rs`
- `scripts/ci/tests/t1_t2_declared_rules.sh` (`RULESP4.1`, `RULESP4.2`, `RULESP4.3`)

## Verification

The offline verifier for each scenario is:

```sh
bash scripts/ci/tests/t1_t2_declared_rules.sh RULESP4.1
bash scripts/ci/tests/t1_t2_declared_rules.sh RULESP4.2
bash scripts/ci/tests/t1_t2_declared_rules.sh RULESP4.3
```

The Rust proofs run in the PR's `ci-public` suite (`conveyor-actions`). The offline harness
asserts the named proving tests, the seeded policy document, the production decision hooks and
the T2 gate self-test exist; no cargo, database or network is needed.

## Links

- Issue #3140; `docs/SPEC_V2.md` §7.3 and §12 (T2).
- `acceptance/programme/T2.toml`, `scripts/check-t2-decision-ladder-gate.py` and
  `docs/evidence/rework/T2-gate.json`.
- `crates/actions/tests/decision_ladder.rs`,
  `crates/actions/tests/t1_t2_declared_rules.rs`,
  `crates/actions/tests/internal_agent_runtime.rs`.
