---
document_id: "01a2758f-d9b1-7684-bb28-d2e6d91cc132"
version: 1
title: "Definition of done — S06c MCP Tasks (retrospective, 2026-11-28)"
project: "S06c"
unit: ""
category: "definition-of-done"
published_at: "2026-12-14T17:37:12.030888+00:00"
---

# Definition of done — S06c MCP Tasks (retrospective)

## Acceptance criteria

The manifest's seventeen checks are the acceptance criteria, and each is a row in `docs/evidence/rework/S06c.json`: the closed row, the approved baseline, the charter asset, the closure output, the live contract, the Phase-G review, the closure gate, the waivers, the PI set, the WSJF, the demo credit, the lesson, the product findings, the artefact standard and the rework resolution.

## Evidence at completion

The receipt `docs/evidence/rework/S06c.json` (verdict, per-check rows, `snapshot.git_sha = 7e93a325f`), the acts record and transcript under `docs/evidence/rework/S06c/`, the batch journal `docs/evidence/rework/batch/tranche-7.jsonl`, and the tranche exit `docs/evidence/rework/tranche-7/tranche-exit.json`.

## Repo gate

The unit's docs-only changes pass `git diff --check` and the design gates (`build-docs.py --check`, `check-docs.cjs`, `check-data.cjs`); the repository's GitHub preflight and `ci-public` are the compile/lint and final gates at the exact PR head.

## Merge and closure

One pull request closes #951 and merges after the exit is green; the project row closes through its own closure gate with a distinct approver, and the closure review is published as the declared closure output. The next tranche's authorisation is #755's act, not this unit's.

## Links

- The delivery-item standard: `docs/SPEC_V2.md` §5.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.
- The project's units in the issue registry:
  - no unit is recorded for this project in the registry.
- This document's published page: `docs/design/docs/output-01a2290c-0785-76d4-9886-4f4053e35cb1.html`.
