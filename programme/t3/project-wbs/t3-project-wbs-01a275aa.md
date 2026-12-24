---
document_id: "01a275aa-ab5f-76f9-899d-281917b0e923"
version: 1
title: "T3 — Project WBS"
project: "T3"
unit: "T3"
category: "project-wbs"
published_at: "2026-12-14T17:51:06.155224+00:00"
---

# T3 — Project WBS

## Work packages

| Node | Work package | BV | TC | RR | JS |
|---|---|---|---|---|---|
| 1 | The PM request-to-plan path: plan, WBS, baseline | 8 | 8 | 5 | 3 |
| 2 | Dual control on every PM gate | 9 | 7 | 6 | 3 |
| 3 | A baseline change travels as a change request | 9 | 6 | 6 | 2 |
| 4 | Closure against the frozen baseline | 7 | 5 | 4 | 2 |
| 5 | The T3 acceptance record: the manifest executes | 5 | 4 | 4 | 2 |

The T3 table lists five nodes: Node 1 'The PM request-to-plan path: plan, WBS, baseline' (BV 8, TC 8, RR 5, JS 3); Node 2 'Dual control on every PM gate' (BV 9, TC 7, RR 6, JS 3); Node 3 'A baseline change travels as a change request' (BV 9, TC 6, RR 6, JS 2); Node 4 'Closure against the frozen baseline' (BV 7, TC 5, RR 4, JS 2); and Node 5 'The T3 acceptance record: the manifest executes' (BV 5, TC 4, RR 4, JS 2).

## Acceptance

Each node is accepted with typed evidence on the row (tests `spine_gates.rs`, `closure_gate.rs`,
`programme_close.rs` and the manifest itself); the scope baseline `01a2052e-061f…` freezes the set.

Each of the five nodes is accepted with typed evidence on the row: tests `spine_gates.rs`, `closure_gate.rs`, `programme_close.rs` and the manifest itself. The scope baseline `01a2052e-061f…` freezes the set of five deliverables.

## Status

Five accepted deliverables, five demo credits at the tranche-3 demo; the baseline is approved and
frozen at v1.

The WBS records five accepted deliverables and five demo credits at the tranche-3 demo; the baseline is approved and frozen at v1. There are no open nodes listed in this table.
