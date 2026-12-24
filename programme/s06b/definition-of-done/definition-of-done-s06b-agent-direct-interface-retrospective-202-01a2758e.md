---
document_id: "01a2758e-c239-7181-90dd-9df60cc7e999"
version: 1
title: "Definition Of Done — S06b Agent Direct Interface (retrospective, 2026-11-29)"
project: "S06b"
unit: ""
category: "definition-of-done"
published_at: "2026-12-14T17:36:21.952510+00:00"
---

# Definition of done — S06b Agent Direct Interface (retrospective)
## Acceptance criteria

The manifest's 17 checks are the acceptance criteria, and each is a row in `docs/evidence/rework/S06b.json`: S06b-project; S06b-baseline; S06b-charter; S06b-closure-outputs; S06b-contract; S06b-review; S06b-closure-gate; S06b-waivers; S06b-pi-cadence; S06b-pi-plan; S06b-pi-objectives; S06b-wsjf; S06b-demo-credits; S06b-lessons; S06b-product; S06b-artefact-standard; S06b-rework.

## Evidence at completion

The receipt `docs/evidence/rework/S06b.json` with its per-check rows and `snapshot.git_sha`, the acts record and transcript under `docs/evidence/rework/S06b/`, the batch journal `docs/evidence/rework/batch/tranche-6-live.jsonl`, and the tranche exit `docs/evidence/rework/tranche-6/tranche-exit.json`.

## Repo gate

The unit's docs-and-record changes pass `git diff --check` and the design gates; the repository's GitHub preflight is the compile/lint gate and the PR's CI is the final gate at the exact head.

## Merge and closure

The member closes through its own closure gate with a distinct approver; the closure review is published as the declared closure output.

The member carries no closure key; the tranche review owns the close decision and the record keeps the project active until it acts.

## Links

- The delivery-item standard: `docs/SPEC_V2.md` §5.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.
- The project's units in the issue registry:
  - no unit is recorded for this project in the registry.
- This document's published page: `docs/design/docs/output-01a22894-6288-7378-83b5-202f8490bbdd.html`.
