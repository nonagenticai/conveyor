---
document: T1/evidence
version: 1
status: draft
project: T1
category: evidence
owner: programme-manager
reviewer: Architecture Board
review_date: 2026-12-21
artifact_kind: evidence
phase: G
plateau: capability
---

# T1 — Plan spine: declared-rule evidence (issue #3140)

## Claim

The T1 declared rules are enforced on their production paths, not in dead helpers: programme
`shared_config` inheritance is resolved on the project, binding, policy, budget and cadence reads
with locked keys kept (`RULESP1.1`, `RULESP1.2`); the §8.5 trace chain admits
`architecture_contract`, `wbs_node` and `approval` ends and walks the full chain from the
requirement root (`RULESP2.1`), and ADM-phase cards under an ADM phase WBS node are refused
`409 card_trace_link_required` without a trace link (`RULESP2.2`); the app-side INVEST DoR
validates the rule evidence (no open blocked-by, named baseline and files, named benefit) rather
than the caller's `met` boolean, and `cards.spec_put` and run start refuse
`422 work_package_dor_unmet` naming the criterion (`RULESP3.1`, `RULESP3.2`).

This page records the rule proofs of issue #3140. It does not alter the T1 acceptance manifest's
declared gate or the live T1 acceptance receipt.

## Evidence

- `crates/store/tests/programme_shared_config.rs::a_production_read_resolves_the_project_config_and_keeps_locked_keys`
- `crates/actions/tests/t1_t2_declared_rules.rs::programme_shared_config_is_consumed_on_project_binding_policy_budget_and_cadence_paths`
- `crates/store/tests/trace_chain_3140.rs::the_trace_view_walks_the_full_chain_from_requirement_to_evidence`
- `crates/actions/tests/trace_link_ends.rs::end_types_admit_the_twenty_one_ends_with_their_tables`
- `crates/actions/tests/t1_t2_declared_rules.rs::an_adm_phase_card_is_born_traced_under_a_wbs_phase_node`
- `crates/domain/src/work_package_spec.rs::an_invest_criterion_marked_met_without_its_rule_evidence_is_refused`
- `crates/actions/tests/t1_t2_declared_rules.rs::cards_spec_put_refuses_met_true_criteria_without_rule_evidence`
- `crates/actions/tests/t1_t2_declared_rules.rs::a_run_starts_only_from_a_spec_whose_rule_evidence_is_complete`
- `scripts/ci/tests/t1_t2_declared_rules.sh` (`RULESP1.1`, `RULESP1.2`, `RULESP2.1`, `RULESP2.2`, `RULESP3.1`, `RULESP3.2`)

## Verification

The offline verifier for each scenario is:

```sh
bash scripts/ci/tests/t1_t2_declared_rules.sh RULESP1.1
bash scripts/ci/tests/t1_t2_declared_rules.sh RULESP1.2
bash scripts/ci/tests/t1_t2_declared_rules.sh RULESP2.1
bash scripts/ci/tests/t1_t2_declared_rules.sh RULESP2.2
bash scripts/ci/tests/t1_t2_declared_rules.sh RULESP3.1
bash scripts/ci/tests/t1_t2_declared_rules.sh RULESP3.2
```

The Rust proofs run in the PR's `ci-public` suite (`conveyor-store`, `conveyor-domain`,
`conveyor-actions`). The offline harness asserts the named proving tests, production hooks and
the T1 gate self-test exist; no cargo, database or network is needed.

## Links

- Issue #3140; `docs/SPEC_V2.md` §5.1, §5.8, §8.5 and §12 (T1).
- `acceptance/programme/T1.toml` and `scripts/check-t1-spine-gate.py`.
- `crates/store/tests/programme_shared_config.rs`, `crates/store/tests/trace_chain_3140.rs`,
  `crates/actions/tests/t1_t2_declared_rules.rs`.
