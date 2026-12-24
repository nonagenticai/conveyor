---
document_id: "01a27599-f6c4-7493-9503-b90761fabb5d"
version: 1
title: "Inception Analysis — T2"
project: "T2"
unit: "T2"
category: "inception-analysis"
published_at: "2026-12-14T17:45:12.727903+00:00"
---

# Inception Analysis — T2

## Current state

At T2's inception V1 treats approvals as the one human-escalation primitive: decisions appear as `approval` rows driven by people, with `run`, `action_invocation` and `event` as the audit trail. There are no `decision`, `decision_option`, `decision_policy`, `decision_policy_refinement` or `laya_inference_config` rows, so a choice is neither recorded with its option set and confidence nor reproducible from its inputs. `laya` itself is live on the DGX host behind a Jev-compatible bridge at `:9210`, at roughly 17–21 ms per request (measured 2026-10-10), and the agent platform's `job_gates.threshold` plus `job_gate_rule_refinement` have proven the shape the conveyor now needs. T2 depends on T0 and T1, and T13 depends on T2.

## Reuse sources

The laya service contract — `POST /v1/systemone {model, state, questions}` with `noul`, `choice` (2–255 labelled options) and `score` (2–10 ordered scale) questions, `answers.<qid>`, and probabilities where the type provides them — including the measured latency. The agent platform's proven threshold + refinement shape is reused as a design, reimplemented by the conveyor (D33), not imported as a dependency. V1's approval primitive is reused as the L3 rung and its `inference_call` ledger as the L2 record, while `action_invocation` remains the L0 record. The policy rows are the configuration: `decision_option` is authored and versioned, `decision_policy` carries `fire_when`, `min_confidence`, `fail_policy ∈ closed|open` and `action ∈ handover|block|annotate`, and a tenant's `decision_policy_refinement` overrides a threshold or fail action as a gated, versioned change.

## Build vs reuse

Build the `decision`, `decision_option`, `decision_policy` and `decision_policy_refinement` tables plus `laya_inference_config`, the laya client, policy evaluation and the rule → laya → generation → human split. L2 generation stays a draft with no path to a state transition; the type system refuses a generation result in any transition function. Do not reimplement laya's calibration, do not let an LLM select, route, classify or approve at L1, and do not let an option set come from free prompt text. The gate is fourfold: a rule decision, a laya decision and a human decision produce the same audit shape; a tenant refinement changes a threshold without a code change; every decision pins the refinement and laya config versions it used; and a generated draft cannot transition a card.

## Risks

- **LLM decision creep (R4)**: routing logic reappears in prompts. First check: the generation result type is not accepted by any transition and each surface has a negative test.
- **Below-threshold treated as an error or a pass**: it is an outcome. First check: it escalates (`approval`) or refuses per `fail_policy`, and `Unavailable` is `gate_unavailable` following the fail policy, never a silent pass.
- **Unpinned versions**: a decision cannot be reconstructed. First check: every `decision` row records the policy, refinement and laya config versions, the option-set version, the answer, probability/confidence, latency and input hash.
- **Tenant configuration sprawl (R18)**: thousands of refinements nobody can explain. First check: platform defaults, versioned gated refinements, a per-tenant configuration report, and unused refinements retired (P10).
- **Policy in code (P11)**: a hard-coded threshold or fail action is a review finding. First check: every policy value is a tenant-scoped versioned row with a platform default.
- **Laya latency or outage**: a 1500 ms default / 3 s hard budget with a per-tenant `laya_inference_config`. First check: the fail policy is exercised by a stub outage, not assumed.

Sources: docs/SPEC_V2.md §12 (T2 row), §7.1–§7.5, §14 (R4, R7, R18), §15.1 (D30, D33, D51)
