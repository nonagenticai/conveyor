---
document_id: "01a2660e-0e15-7357-b557-a71891951b93"
version: 1
title: "Evidence — T2 (retrospective, 2026-11-21)"
project: "T2"
unit: ""
category: "evidence"
published_at: "2026-12-11T17:54:50.765924+00:00"
---

# Evidence — T2 Decision ladder (retrospective, 2026-11-21)

## Claim

T2 delivered the decision ladder's one row shape across L0, L1 and L3; the policy, refinement and laya-config rows with their version pins; the person-only human rung; the gated `draft.apply` application; and the generated-class refusal on `documents.update` — proved by named tests against real Postgres 18. Six findings remain open; v1-t2-1 (a generated draft can be attached by `documents.compose` with no gate) blocks closure.

## Evidence

- **Delivery:** commit `39363ba8cfb532d415c9ad06b45e86421c5c86b6`, 2026-11-17 15:36:58 +0000, "#73 T2 — Decision ladder (#286)"; issue #73 is CLOSED (GitHub updatedAt 2026-11-17T15:37:01Z).
- **Schema:** `migrations/0046_decision_ladder.sql` adds the rung, answer, option-set and policy/refinement/laya-config version pins, `actor_kind`, `actor_id` and `approval_id` to `decision`; the CHECKs `decision_rung_check` (rule|laya|human), `decision_actor_kind_check` (system|user|agent|service) and the three positive-version CHECKs; `decision_approval_fk`; `decision_kind_idx` and `decision_rung_idx`; the one-refinement index and the one-policy-per-case index. The five decision tables are T0's, in `migrations/0040_organisation.sql:216–360`.
- **Tests:** `crates/actions/tests/decision_ladder.rs` — `a_rule_a_laya_and_a_human_decision_share_one_audit_shape` (three rows, identical columns), `a_refinement_changes_a_threshold_without_a_code_change` (0.7 refused at 0.8, accepted at 0.5, refinement pin 1), `every_decision_pins_the_refinement_and_laya_config_versions` (422 `pins_incomplete` with no laya config; pins 1/1/1; first row unchanged after policy v2), `a_generated_draft_cannot_transition_a_card` (refused L1 and accepted L1 are 422 `draft_requires_gate`; the human `draft.apply` applies; `documents.update` attaching the generated class is 409 `draft_requires_gate`); `crates/actions/tests/ladder_human_gate.rs` — `a_service_principal_cannot_record_a_human_decision` (403 `person_required`), `a_human_decision_without_an_approved_human_gate_is_refused`, `a_pending_approval_cannot_gate_a_draft`, `only_a_human_draft_apply_decision_can_gate_a_draft`, `a_human_draft_apply_decision_and_approval_applies_the_draft`.
- **Action surface:** `ladder.record|evaluate|list|apply_draft`, `decision_policies.create|update|list`, `refinements.publish|list`, `laya_configs.create|list`; the human check is `human_approved_gate_tx`, the dedicated gate is `DRAFT_APPLY_GATE = "draft.apply"`, and every mutation appends `decision.changed`.
- **Governance:** tranche 2 (`01a1e9e0-e2ac-786b-ac48-3b8bcdf12188`) is `planned`, with no authorisation review, no `authorised_at` and no baseline reference; its exit criteria name S03 and T2. T2 closed on 2026-11-17 before that authorisation; the live register records the out-of-sequence closure as the accepted P0 issue `U3-EXC-T2` (`01a1fbac-aeb9-7dea-a079-bf159140344a`) under the standing delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`.

## Verification

An independent reader can read the named test functions and run them against real Postgres 18 in the repository's harness: `crates/actions/tests/decision_ladder.rs` and `crates/actions/tests/ladder_human_gate.rs`. The compile/test verdict is the repository's GitHub-hosted `preflight.yml`; the local gate is `cargo fmt --all -- --check` and `cargo metadata --locked --format-version 1` (`docs/plans/03-DELIVERY.md`). The rework records the acceptance instrument as `acceptance/programme/T2.toml`; it does not assert a manifest run the facts do not record.

## Links

- Issue: https://github.com/nonagenticai/conveyor/issues/73
- Commit: `39363ba8cfb532d415c9ad06b45e86421c5c86b6`
- Specification: `docs/SPEC_V2.md` §7.1–§7.5 and §12 (T2)
- Schema: `migrations/0046_decision_ladder.sql`
- Tests: `crates/actions/tests/decision_ladder.rs`, `crates/actions/tests/ladder_human_gate.rs`
- Tranche 2: `01a1e9e0-e2ac-786b-ac48-3b8bcdf12188`
- Standing delegation: `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`

## Gap

- **v1-t2-1 (P0, blocks closure).** A generated draft can be attached by `documents.compose`: the action accepts `card_id` and `meta.generated = true` and creates an attached document with no `draft.apply` check; `ladder.apply_draft` and the `documents.update` refusal do not cover the create path.
- **v1-t2-2.** L1 never calls laya: the answer, confidence, probabilities and latency are caller-supplied; no T2 path issues `POST /v1/systemone`.
- **v1-t2-3.** `refinements.publish` is ungated: `confirm = "none"` and no approval, although a refinement change is a gated policy change.
- **v1-t2-4.** Options and questions are inline free text: `ladder.evaluate` takes an `options` array and a `question` string; `decision_policy` has no authored question, `fire_when` or `min_confidence`.
- **v1-t2-5.** Budget code spelling: §7.5's `429 budget_exceeded` has no implementation; the only budget refusal is `429 tool_budget_exceeded` for tool spend.
- **v1-t2-6.** A human decision cites any approved approval, not its gate: `ladder.record` passes `None` for the gate to `human_approved_gate_tx`; only `ladder.apply_draft` checks `draft.apply`.
- No contemporaneous charter, Statement of Architecture Work, delivery contract or Phase-G review existed at the 2026-11-17 close; this set is retrospective and does not attest contemporaneous intent.
- T2 remains ACTIVE in this pass. The seven A–D artefacts, the charter and this evidence are published; no closure or closure review is authored because v1-t2-1 blocks the fourth gate clause.
