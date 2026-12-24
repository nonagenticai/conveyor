---
document_id: "01a2758f-8939-73d5-b6c1-68d54c3225a0"
version: 1
title: "Acceptance Criteria — T19F Decision-Forum Governance (retrospective, 2026-11-29)"
project: "T19F"
unit: ""
category: "acceptance-criteria"
published_at: "2026-12-14T17:36:56.629640+00:00"
---

# Acceptance criteria — T19F Decision-Forum Governance (retrospective, Phase G)
## Scenarios

The member's executable acceptance is `acceptance/programme/T19F.toml`: 16 checks over the project row, baseline, charter, closure output, contract, Phase-G review, closure gate, waivers, PI cadence and plan, WSJF, demo credit, lesson, product findings, artefact standard and rework resolution. Its product gate: The live gate is the acceptance: a policy v2 published through the authoring route while the pinned meeting still resolves v1; a board sitting whose approval carries one per-seat decision with `via.surface='meeting'` and a chair attribution; a cadence materialised twice yielding exactly one non-cancelled meeting bound to the cadence's type; and the direct board path still recording. The evidence is `docs/evidence/t19f/live-gate-check.txt` (13/13 PASS) and the state in `docs/evidence/t19f/live-ga…

## Verify commands

Each check is a named snapshot check or a command in the manifest; the verifier runs them against the tranche snapshot and writes one row per check into `docs/evidence/rework/T19F.json`. The acceptance ids are: T19F-project; T19F-baseline; T19F-charter; T19F-contract; T19F-review; T19F-waivers; T19F-pi-cadence; T19F-pi-plan; T19F-pi-objectives; T19F-wsjf; T19F-demo-credits; T19F-lessons; T19F-product; T19F-artefact-standard; T19F-rework; T19F-live-gate.

## Results

The receipt `docs/evidence/rework/T19F.json` records each check's result at the snapshot sha; a check that fails keeps the receipt red and the tranche exit refuses the review. The factory's acts and transcript are under `docs/evidence/rework/T19F/`.

## Status

Green only when every check in the manifest passes at the same snapshot the tranche exit reads; the tranche review consumes that exit, not this document.

The status is the receipt's verdict at the tranche snapshot; the tranche review records `continue` only on a green exit.

## Links

- The delivery-item standard: `docs/SPEC_V2.md` §5.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.
- The project's units in the issue registry:
  - #682 — plan: T19F — the meeting-policy authoring route and the T9/T10 binding (plan + MSP/TOGAF/SAFe artefacts)
  - #683 — add: T19F — forum-policy authoring, the board sitting and cadence materialisation
  - #684 — proof: T19F — the live gate, the published programme record and the closure review
  - #722 — proof: T19F close-out — the human authoring review, the 12/12 live gate and the refreshed record
- This document's published page: `docs/design/docs/output-01a228a1-0bf9-7365-be29-6c72fd84fdf9.html`.
