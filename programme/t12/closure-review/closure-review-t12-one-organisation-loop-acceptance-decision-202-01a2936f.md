---
document_id: "01a2936f-6c0c-75c1-938f-500d92eed3ac"
version: 1
title: "Closure review — T12 One organisation loop (acceptance decision, 2026-12-20)"
project: "T12"
unit: "T12"
category: "closure-review"
published_at: "2026-12-20T12:31:54.326933+00:00"
---

# Closure review — T12 One organisation loop (acceptance decision, 2026-12-20)

## Outcome vs acceptance

The gate is SPEC_V2 §12 T12: one tenant runs request → PM → delivery jobs → coach interruption → kata → development project → deploy → operations incident → lesson, all audited, within budget; one benefit is baselined before its transition and measured after it, with the delta attributable to the operational area.

The 2026-12-20 acceptance decision (issue #3132) on the four recorded open items:

- P7's live half was exercised on 2026-12-04 → 2026-12-06 (docs/evidence/t12-live-953ee444.md; issue #1471, PR #1638) — DISCHARGED.
- The rollback exercise: the one-digest rollback ran twice, but the receipt does not record the command run and the production rollback through the deployment repository and GitOps remains GATED (docs/evidence/receipts/2094/P4-runtime-rollback.md) — OPEN.
- The budget refusal is conveyor-side: `tools.call` → `429 tool_budget_exceeded` on `speech.synthesize` before any destination call (run 01a249cc-06f0-7cad-902d-d23ace90d522, binding 01a249cc-1e1a-7a23-a066-ff10a2c2e6fe); the budget binding is decided by ADR 0032 (2026-12-10) — DISCHARGED.
- The live benefit delta: the B-LOOP baseline is withdrawn as unsupported, the measured post is 34.51 h against the 15 h target (missed, benefit row draft); B8 and B7 measured deltas are sound, but the T12/BCM owners' acceptance verdict on the benefit clause is not recorded — OPEN.

The acceptance therefore remains open on two recorded items, and T12 is reopened.

## Evidence

- docs/evidence/t12-live-953ee444.md — the 2026-12-04 → 2026-12-06 live run (issue #1471, PR #1638): failed deploy, incident 01a24255-5f16-77b0-babe-502652edd438, triage, promoted lesson 01a24258-585e-7c3b-b932-a191e31117df, rollback T12.P2.1, engine-gated mitigation, postmortem 01a249bd-34a6-7f6f-aaa6-3ea2aab6ec46, resolution, spend-gate refusal T12.P3.2.
- docs/plans/T12/evidence.md — Correction (2026-12-11): B-LOOP baseline withdrawn; post measurement 01a249be-43e0-7fd6-b9b7-e87836dadb71 (34.51 h); B8 and B7 deltas; accountable seat 01a24266-9cad-7336-ab8f-e3d0cd70febc.
- docs/evidence/receipts/2094/P4-runtime-rollback.md — production applier gap GATED; budget binding decided by ADR 0032 (docs/decisions/0032-budget-binding.md, 2026-12-10).
- acceptance/programme/T12.toml; docs/evidence/rework/T12.json; docs/evidence/claims.json; docs/evidence/rework/T12/2026-12-20-closure/evidence.md.

## Open items

- The rollback exercise receipt does not record the command run and the production rollback exercise through the deployment repository and GitOps remains GATED — carried by #3136.
- The T12 benefit clause: the B-LOOP baseline is withdrawn (post 34.51 h against the 15 h target, benefit row draft) and the T12/BCM owners' acceptance verdict on the live benefit delta is not recorded — carried by #3134.

## Decision

Reopen T12: the acceptance remains open on the two items above, carried by the open issues #3136 and #3134. Recorded 2026-12-20 under the published standing delegation 01a2757d-d272-74c5-ba5e-0c063c799f5b (rule decision by conveyor-approver; issue #3132). The live project row is `active`; acceptance/programme/T12.toml, docs/plans/T12/evidence.md, docs/evidence/rework/T12.json and docs/evidence/claims.json record the same decision.
