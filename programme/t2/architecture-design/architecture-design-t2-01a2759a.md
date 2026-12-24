---
document_id: "01a2759a-87c6-7092-98fa-0c7231351917"
version: 1
title: "Architecture Design — T2"
project: "T2"
unit: "T2"
category: "architecture-design"
published_at: "2026-12-14T17:45:54.294361+00:00"
---

# Architecture Design — T2

## Context and boundary
T2 installs the decision ladder: `decision`/`decision_option`/`decision_policy`/`decision_policy_refinement`, `laya_inference_config`, the laya client, policy evaluation and the generation split. It follows T1 and precedes T3; T4 after T3, T5 after T2 and V1's S16–S20, T7 after T2/T4 and T13, T13 after T2, T16 after T2 and T13, and T18/T19/T20 all depend on it. The design boundary is the ladder as rows plus one client: options and questions are authored rows, every decision is recorded with its versions, and a generation result is a draft artefact that cannot transition a card. The gate is that a rule, a laya decision and a human decision produce the same audit shape; a tenant refinement changes a threshold without a code change; every decision pins the refinement and laya-config versions; and a generated draft cannot transition a card.

## Aggregates, tables and actions
The slice creates `decision` (one L1 decision with probabilities, confidence, policy, latency and input hash), `decision_option` (authored, versioned option sets for choice/score questions), `decision_policy` (`fire_when`, `min_confidence`, `fail_policy ∈ closed|open`, `action ∈ handover|block|annotate`), `decision_policy_refinement` (tenant per-case threshold/rule override, fail action and optional laya config, versioned) and `laya_inference_config` (`model_ref`, `params`, `timeout_ms`, per tenant, optionally per case). The §10.4 action family is `ladder.record|evaluate|list|apply_draft` for the ladder's verbs, `decision_options.*`, `decision_policies.*`, `refinements.publish|list` and `laya_configs.*`; a human answer is `approvals.decide` and an escalation opens an approval, not a ladder action, and `decisions.*` is the ADR family and is deliberately not reused. The laya contract is `POST /v1/systemone` with `{model, state, questions}`, question types `noul|choice|score`, answers keyed by qid, probabilities where the type provides them, a 1500 ms default and 3 s hard budget. Options are rows, never free text from a prompt, and the conveyor owns every question and option set its jobs evaluate, including the internal agent's per-step gates.

## Decisions
D30 fixes the four rungs — rule, laya, generation, human — and the hard rule that L2 has no path to a state transition: a generated output is stored as a draft artefact (`governed_asset`, `document` or a code patch), applying it is an action, and the action's gate is L1 or L3, enforced by the Rust type system. D51 fixes per-tenant, per-case configuration: a platform `decision_policy` defines the case, a tenant `decision_policy_refinement` overrides the threshold or rule, the fail action and optionally the laya inference config, and every decision records the policy, refinement and config versions it used. Below threshold is an outcome, not an error — escalate or refuse per policy — and `Unavailable` is `gate_unavailable` following the fail policy, never silently a pass. Safety gates fail closed; routing and quality gates fail open to a human or a note. Every decision is reproducible from its row: option set version, answer, probabilities, confidence, policy, latency and input hash.

## Acceptance
The four gate properties are: a rule, a laya decision and a human decision over one case produce the same audit shape; a tenant refinement changes a threshold without a code change; every decision pins the refinement and laya-config versions; and a generated draft cannot transition a card. The risk register adds the negative test per surface for LLM decision creep (R4), so the split is checked rather than asserted, and a refinement is itself a versioned, gated policy change so tenant configuration cannot drift unrecorded. The decision is recomputable from the pinned versions, which is the property that lets one decision ledger explain all three rungs.

## Architecture artefacts
The design record is the `decision_*` and `laya_inference_config` schema, the laya client contract and the ladder action family. The `decision_option` and `decision_policy` rows are the authored policy artefacts, and `decision_policy_refinement`/`laya_inference_config` are the tenant configuration artefacts; every `decision` row is the audit artefact that pins them. §12 names no separate diagram or typed `architecture_artifact` row for T2; the tables, the client contract and the gate's four checks are the design evidence.

Sources: docs/SPEC_V2.md §12, §7, §10.2–§10.4, §14–§15.1
