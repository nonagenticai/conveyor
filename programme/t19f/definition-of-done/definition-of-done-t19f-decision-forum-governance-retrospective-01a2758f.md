---
document_id: "01a2758f-68f8-7563-a29d-90247acfd70a"
version: 1
title: "Definition Of Done — T19F Decision-Forum Governance (retrospective, 2026-11-29)"
project: "T19F"
unit: ""
category: "definition-of-done"
published_at: "2026-12-14T17:36:55.923856+00:00"
---

# Definition of done — T19F Decision-Forum Governance (retrospective)
## Acceptance criteria

The manifest's 16 checks are the acceptance criteria, and each is a row in `docs/evidence/rework/T19F.json`: T19F-project; T19F-baseline; T19F-charter; T19F-contract; T19F-review; T19F-waivers; T19F-pi-cadence; T19F-pi-plan; T19F-pi-objectives; T19F-wsjf; T19F-demo-credits; T19F-lessons; T19F-product; T19F-artefact-standard; T19F-rework; T19F-live-gate.

## Evidence at completion

The receipt `docs/evidence/rework/T19F.json` with its per-check rows and `snapshot.git_sha`, the acts record and transcript under `docs/evidence/rework/T19F/`, the batch journal `docs/evidence/rework/batch/tranche-6-live.jsonl`, and the tranche exit `docs/evidence/rework/tranche-6/tranche-exit.json`.

## Repo gate

The unit's docs-and-record changes pass `git diff --check` and the design gates; the repository's GitHub preflight is the compile/lint gate and the PR's CI is the final gate at the exact head.

## Merge and closure

The member stays active; its closure is deferred to the tranche review, and no closure key is carried.

The member carries no closure key; the tranche review owns the close decision and the record keeps the project active until it acts.

## Links

- The delivery-item standard: `docs/SPEC_V2.md` §5.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.
- The project's units in the issue registry:
  - #682 — plan: T19F — the meeting-policy authoring route and the T9/T10 binding (plan + MSP/TOGAF/SAFe artefacts)
  - #683 — add: T19F — forum-policy authoring, the board sitting and cadence materialisation
  - #684 — proof: T19F — the live gate, the published programme record and the closure review
  - #722 — proof: T19F close-out — the human authoring review, the 12/12 live gate and the refreshed record
- This document's published page: `docs/design/docs/output-01a2289c-581e-7395-899f-adc05fb75197.html`.
