---
document_id: "01a2758f-0d9b-72f9-b69e-94842253679a"
version: 1
title: "Definition Of Done — S10 Copilot / AG-UI (retrospective, 2026-11-29)"
project: "S10"
unit: ""
category: "definition-of-done"
published_at: "2026-12-14T17:36:39.708431+00:00"
---

# Definition of done — S10 Copilot / AG-UI (retrospective)
## Acceptance criteria

The manifest's 17 checks are the acceptance criteria, and each is a row in `docs/evidence/rework/S10.json`: S10-project; S10-baseline; S10-charter; S10-closure-outputs; S10-contract; S10-review; S10-closure-gate; S10-waivers; S10-pi-cadence; S10-pi-plan; S10-pi-objectives; S10-wsjf; S10-demo-credits; S10-lessons; S10-product; S10-artefact-standard; S10-rework.

## Evidence at completion

The receipt `docs/evidence/rework/S10.json` with its per-check rows and `snapshot.git_sha`, the acts record and transcript under `docs/evidence/rework/S10/`, the batch journal `docs/evidence/rework/batch/tranche-6-live.jsonl`, and the tranche exit `docs/evidence/rework/tranche-6/tranche-exit.json`.

## Repo gate

The unit's docs-and-record changes pass `git diff --check` and the design gates; the repository's GitHub preflight is the compile/lint gate and the PR's CI is the final gate at the exact head.

## Merge and closure

The member closes through its own closure gate with a distinct approver; the closure review is published as the declared closure output.

The member carries no closure key; the tranche review owns the close decision and the record keeps the project active until it acts.

## Links

- The delivery-item standard: `docs/SPEC_V2.md` §5.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.
- The project's units in the issue registry:
  - no unit is recorded for this project in the registry.
- This document's published page: `docs/design/docs/output-01a22897-0a23-713d-a2af-987edf49e7aa.html`.
