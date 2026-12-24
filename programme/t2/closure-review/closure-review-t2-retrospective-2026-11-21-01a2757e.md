---
document_id: "01a2757e-3843-73f6-942d-0952b75ec198"
version: 1
title: "Closure review — T2 (retrospective, 2026-11-21)"
project: "T2"
unit: ""
category: "closure-review"
published_at: "2026-12-14T17:04:37.062913+00:00"
---

# Closure review — T2 Decision ladder (retrospective, 2026-11-21)

## Outcome vs acceptance

T2's §12 gate asks that a rule, a laya decision and a human decision produce the same audit shape; that a tenant refinement changes a threshold without a code change; that every decision pins the refinement and laya config versions; and that a generated draft cannot transition a card. The first three hold at HEAD and were re-read for this review. The fourth did not: `documents.compose` attached a generated draft to a card with no gate. It now does not, and the gate is proved.

## Evidence

- `acceptance/programme/T2.toml` — the project's manifest.
- `docs/evidence/rework/tranche-2/findings.json` — the six findings, every quote verified against the tree.
- `crates/actions/tests/documents_compose_gate.rs` at `920a1dcbfa6427b59aada92a63b6c29eb6bdcde6` — 4/4, with `process_step` 20/20.
- the ledger's `resolved_by` on `v1-t2-1`.

## Open items

- `v1-t2-3` (P1) — `refinements.publish` is ungated although §7.2 calls a refinement change a gated policy change. Owned by T2, package scheduled behind this tranche.
- `v1-t2-6` (P1) — a human decision may cite any approved approval on the card rather than the gate that posed its question. Owned by T2.
- `v1-t2-5` (P2) — the budget refusal ships as `tool_budget_exceeded` where §7.5 names `budget_exceeded`.

None is waived.

## Decision

Close T2 on the P0-only product gate. Requested by the programme's service actor `conveyor-e2e` and decided by the distinct approver `conveyor-approver` under the standing delegation `01a1ff1f-e4ba-72dc-9c1a-13049933cf14`; the requester is not the approver. The three open items above are carried into the next tranche and must be disposed by a dated decision at the programme's viability review if still open.
