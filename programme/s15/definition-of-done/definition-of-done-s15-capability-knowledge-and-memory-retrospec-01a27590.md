---
document_id: "01a27590-4f1e-7057-87f5-cd22e59331d3"
version: 1
title: "Definition of done — S15 Capability, Knowledge and Memory (retrospective, 2026-11-28)"
project: "S15"
unit: ""
category: "definition-of-done"
published_at: "2026-12-14T17:37:30.375787+00:00"
---

# Definition of done — S15 Capability, Knowledge and Memory (retrospective)

## Acceptance criteria

The manifest's sixteen checks are the acceptance criteria and each is a row in `docs/evidence/rework/S15.json`: the active project row, the approved baseline, the charter, the contract, the review, the waivers, the PI set, the WSJF, the demo credit, the lesson, the product findings, the artefact standard and the rework resolution. No closure row exists.

## Evidence at completion

The receipt `docs/evidence/rework/S15.json` (verdict, per-check rows, `snapshot.git_sha = 7e93a325f`), the acts record and transcript under `docs/evidence/rework/S15/`, the batch journal, the tranche exit, and the review prose that names the open step-5 actions and the two unproved gate properties.

## Repo gate

The unit's docs-only changes pass `git diff --check` and the design gates (`build-docs.py --check`, `check-docs.cjs`, `check-data.cjs`); the repository's GitHub preflight and `ci-public` are the compile/lint and final gates at the exact PR head.

## Merge and closure

One pull request closes #951 and merges after the exit is green. S15 stays active: closure is the product lane's future act, not this pack's, and the pack deliberately carries no closure content so the factory cannot close it by accident.

## Links

- The delivery-item standard: `docs/SPEC_V2.md` §5.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.
- The project's units in the issue registry:
  - #9 — S15 — live strata proof and native memory provenance
  - #969 — S15: prove the memory write'\''s transaction boundary and amend the gate
- This document's published page: `docs/design/docs/output-01a22911-7613-70a4-8f18-0a0c1e1a6422.html`.
