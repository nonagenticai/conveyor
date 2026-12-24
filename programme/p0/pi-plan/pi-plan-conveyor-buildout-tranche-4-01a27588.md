---
document_id: "01a27588-05e8-7673-9257-68e9c6ab63dc"
version: 1
title: "PI Plan — conveyor buildout, tranche 4"
project: "P0"
unit: "tranche-4"
category: "pi-plan"
published_at: "2026-12-14T17:30:53.673335+00:00"
---

# PI Plan — conveyor buildout, tranche 4

The plan for tranche 4 (T9, T10, T4, T14, T16, S05, S07, S09): the objectives this increment is
judged against, the record sets it must evidence, and the constraints the order respects.

## Objectives

- **O1 (BV 10, committed).** The tranche-4 record sets are evidenced and their manifests green:
  T9 and T10 first (PI plan, PI objectives, retro lesson), then T4, T14, T16, S05, S07 and S09.
- **O2 (BV 9, committed).** The seven deep-review findings are packages and their fixes land: the
  governed_assets family, the action-registry and licensing projections, the shared_config and
  retro-lesson record writes, the register-field standard and the T18 harness.
- **O3 (BV 8, committed).** The v1 verdict is re-executed at the head: every absent or partial
  slice is packaged, and the eight record-only receipts gain an executed SPEC proof.
- **O4 (BV 7, committed).** The CODE P0 and P1 bundles execute: every closed package names a
  commit and a test, and the register's open CODE count falls.
- **O5 (BV 6, uncommitted).** The pack is republished from the live rows; all 74 output-standard
  categories are mapped and checked; viability is re-run.
- **O6 (BV 5, uncommitted).** The next tranche is prepared only where the record supports it.

## Plan

- T9 and T10: publish this plan and the objectives for tranche 4, record the retro lesson, and
  re-run both manifests at the tranche snapshot.
- T4: the coach's four flow producers are already proven; the remaining work is its record set.
- T14 and T16: charter and mandatory set; the governed_assets family supplies the MSP rows.
- S05, S07 and S09: change control, baseline and compliance review, then their artefact sets.
- The code bundles: the single CODE P0 (S06b, blocked on the agent connector) and the P1 CODE
  packages, in disjoint-file bundles with a named test each.

## WSJF order

Ordered by business value against the tranche's risk: O1 (10), O2 (9), O3 (8), O4 (7), O5 (6),
O6 (5). The score itself is computed from the four typed inputs wherever accepted WBS rows carry
them; it is never stored on the plan.

## Capacity and WIP

One live-record writer; one Rust build at a time in the shared target; at most six concurrent
read/audit agents; one open card per writer; two open batches.

## Evidence

- Cadence row `01a202a1-dbb9-7e49-b64a-cf97c3fab095` (kind `pi`, period `tranche-4`).
- Tranche row `01a1e9e0-f4c0-727d-9afb-bb5b1e9783ce` (authorised).
- The clean replay: 170 created / 25 skipped / 0 failed on a fresh restore migrated to 76.
- The board at `bf41733f`: 12 green / 35 red manifests; register 742; verdict 1/8/36/0.

## Dependencies

- T9 and T10 depend on this plan and the objectives being published.
- T14 depends on the governed_assets family for its MSP rows.
- T3's remaining P0s are record writes; they do not block the code bundles.
- S05 depends on the verdict re-executing after the batch's rows exist.

## Backlog refinement

The tr4 refinement cadence `01a202a2-2705-7392-a2d1-03ca2b3a174e` re-scores the backlog before
the plan is taken: the seven deep-review findings enter as packages, the action-registry and
licensing projections move from pointer to row-evidenced, and the S06b P0 stays blocked on the
agent connector rather than being re-scoped.
