---
document_id: "01a2758f-515b-732b-b89a-e5d1c2dbdd9e"
version: 1
title: "Definition Of Done — S11 Processes, Steps and SOPs (retrospective, 2026-11-29)"
project: "S11"
unit: ""
category: "definition-of-done"
published_at: "2026-12-14T17:36:46.743972+00:00"
---

# Definition of done — S11 Processes, Steps and SOPs (retrospective)
## Acceptance criteria

The manifest's 17 checks are the acceptance criteria, and each is a row in `docs/evidence/rework/S11.json`: S11-project; S11-baseline; S11-charter; S11-closure-outputs; S11-contract; S11-review; S11-closure-gate; S11-waivers; S11-pi-cadence; S11-pi-plan; S11-pi-objectives; S11-wsjf; S11-demo-credits; S11-lessons; S11-product; S11-artefact-standard; S11-rework.

## Evidence at completion

The receipt `docs/evidence/rework/S11.json` with its per-check rows and `snapshot.git_sha`, the acts record and transcript under `docs/evidence/rework/S11/`, the batch journal `docs/evidence/rework/batch/tranche-6-live.jsonl`, and the tranche exit `docs/evidence/rework/tranche-6/tranche-exit.json`.

## Repo gate

The unit's docs-and-record changes pass `git diff --check` and the design gates; the repository's GitHub preflight is the compile/lint gate and the PR's CI is the final gate at the exact head.

## Merge and closure

The member closes through its own closure gate with a distinct approver; the closure review is published as the declared closure output.

The member carries no closure key; the tranche review owns the close decision and the record keeps the project active until it acts.

## Links

- The delivery-item standard: `docs/SPEC_V2.md` §5.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.
- The project's units in the issue registry:
  - #5 — S11 — step 10: MCP projection and the served-spec lock
- This document's published page: `docs/design/docs/output-01a22899-b8e0-7365-bb6a-66de278e77fd.html`.
