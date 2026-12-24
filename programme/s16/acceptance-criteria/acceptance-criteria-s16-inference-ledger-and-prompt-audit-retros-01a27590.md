---
document_id: "01a27590-b162-7642-8ca1-6f2feffc7312"
version: 1
title: "Acceptance criteria — S16 Inference Ledger and Prompt Audit (retrospective, 2026-11-28)"
project: "S16"
unit: ""
category: "acceptance-criteria"
published_at: "2026-12-14T17:37:45.460487+00:00"
---

# Acceptance criteria — S16 Inference Ledger and Prompt Audit (retrospective, Phase G)

## Scenarios

The manifest `acceptance/programme/S16.toml` carries seventeen rows: the closed row, the approved frozen scope baseline, the charter asset and gate, the declared closure output, the live board-approved contract, the Phase-G review, the closure gate by a distinct approver, the waivers, the PI cadence, the published PI plan and objectives, the WBS WSJF inputs, the demo credit, the tranche lesson, the product findings, the artefact standard and the rework resolution.

## Verify commands

`python3 scripts/rework-content-check.py --project S16 --content docs/evidence/rework/tranche-7/rework-content-S16.json --snapshot /tmp/snap-7/data --wsjf 9,7,9,8 --closes true` proves the pack; the factory command applies it; `verify-project.py` renders `docs/evidence/rework/S16.json` from the post-write snapshot.

## Results

The receipt is the result of record: one row per manifest check with its detail, rendered at the pinned snapshot `7e93a325f`. The gate is green only when every row passes and the receipt's sha equals the pinned sha; a stale receipt is refused by the tranche exit.

## Status

Retrospective and closed. The live-router rehearsal remains unproved and is recorded as deferred rather than met; the closure review names it, and the ledger and audit their own checks do prove are what the receipt accepts.

## Links

- The delivery-item standard: `docs/SPEC_V2.md` §5.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.
- The project's units in the issue registry:
  - #10 — S16 — ledger coverage, compiled prompt identity, audit sources and retention
- This document's published page: `docs/design/docs/output-01a22917-fde7-755b-a19f-b174c4791610.html`.
