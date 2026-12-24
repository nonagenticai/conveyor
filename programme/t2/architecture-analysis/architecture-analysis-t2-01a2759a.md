---
document_id: "01a2759a-5545-7337-9aea-36bd249ea6fb"
version: 1
title: "Architecture Analysis — T2"
project: "T2"
unit: "T2"
category: "architecture-analysis"
published_at: "2026-12-14T17:45:36.480178+00:00"
---

# Architecture Analysis — T2

## Current state

Section 12 defines T2 as the decision ladder: `decision`/`decision_option`/`decision_policy`/`decision_policy_refinement`, `laya_inference_config`, the laya client, policy evaluation and the generation split. The slice installs the four-rung model — rule, laya, generation, human — as rows and a client, so routing and threshold choices are recorded rather than embedded in prompts. The gate is that a rule, a laya decision and a human decision produce the same audit shape; a tenant refinement changes a threshold without a code change; every decision pins the refinement and laya-config versions; and a generated draft cannot transition a card.

## Options considered

Generation is split from decision: an LLM never selects, routes, classifies or approves, a generated output is a draft artefact, and applying it is an action whose gate is laya or human (D30). Thresholds are tenant configuration per decision case — a platform `decision_policy` defines the case, a tenant `decision_policy_refinement` overrides the threshold or rule, fail action and optionally the laya config, and `laya_inference_config` pins model, params and timeout per tenant (D51). The option is configuration over code: a refinement changes behaviour without a deployment, at the cost of every decision having to pin the policy, refinement and config versions it used. The audit shape is unified across rule, laya and human decisions rather than three record types, which is what lets one decision ledger explain all three.

## Risks

The first risk is LLM decision creep — routing logic reappearing in prompts — so generation has no transition path and each surface carries a negative test (R4). The second is tenant-configuration sprawl: refinements diverge until nobody can explain a decision, so defaults are platform rows, every refinement and policy is versioned and gated, and every decision row pins the versions it used (R18). A generated draft that can transition a card would collapse the split, which the gate refuses directly. A laya decision below threshold must be an outcome that escalates or refuses per policy, never an error and never a silent pass. The first check for all four is the same: a rule, laya and human decision over one case must produce the same audit shape, recomputable from the pinned versions.

## Dependency map

T2 follows T1 and precedes T3; T4 after T3; T5 after T2 and V1's S16–S20; T6 after T5 and T13; T7 after T2/T4 and T13; T13 after T2; T16 after T2 and T13; T18 after T0–T3; T19 after T1–T3; T20 after T0, T1 and T2. The direction is the ladder → every job that decides: PM, coach, kata, development, operations, authoring and meetings bind to the `decision_*` rows and the laya client rather than embedding thresholds. `laya_inference_config` is per tenant, and T11 reads the decision rows as part of its recomputation from rows. No later slice owns a second decision store — T0's no-duplicate-store gate is the edge that keeps T2 authoritative.

Sources: docs/SPEC_V2.md (§12, §14, §15.1)
