---
document_id: "01a2757f-a0ef-76ad-803c-9dfdd76bb1d5"
version: 1
title: "T4 — Change control (retrospective, 2026-11-24)"
project: "T4"
unit: "T4"
category: "change-control"
published_at: "2026-12-14T17:06:20.021693+00:00"
---

# T4 — Change control (retrospective, 2026-11-24)

## Change requests

| Change | Title | Status |
|---|---|---|
| CHG-T4-1 | Remediate T4's four Phase-G findings | approved |

The 2026-11-22 Phase-G review recorded T4 non_conformant and named four findings. The remediation
is a change against the frozen scope baseline: the coach loop's producers, the per-signature cap,
the measured kata and the public create path.

## Impact

- Scope: no scope change; the four findings are remediated and re-reviewed.
- Baseline: unchanged; the single accepted deliverable stands.
- Contract: the delivery contract is superseded by v2, which cites each resolution.

## Decisions

- Approved by the distinct approver `01a1e8a7-8b23-76a9-9114-aafb95f7a545` under the published standing delegation.
- The resolutions the change cites:
  - v1-p6-2 — `coach::a_systemic_class_opens_one_measured_kata` (commit `2fe0d30c`)
  - v1-p6-4 — `computed_set::a_distinct_signature_is_never_suppressed_by_a_card_level_count` (commit `8842195f`)
  - v1-p6-5 — `approval_expire::a_card_scoped_gate_timeout_opens_one_interruption` (commit `fc020437`), plus `lease_sweep`
  - v1-p6-6 — `coach::a_coach_card_cannot_be_created_through_the_public_path` (commit `8842195f`)
