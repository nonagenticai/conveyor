---
document_id: "01a2758f-049c-7665-be94-33ed47edd45b"
version: 1
title: "Acceptance Criteria — S10 Copilot / AG-UI (retrospective, 2026-11-29)"
project: "S10"
unit: ""
category: "acceptance-criteria"
published_at: "2026-12-14T17:36:36.902922+00:00"
---

# Acceptance criteria — S10 Copilot / AG-UI (retrospective, Phase G)
## Scenarios

The member's executable acceptance is `acceptance/programme/S10.toml`: 17 checks over the project row, baseline, charter, closure output, contract, Phase-G review, closure gate, waivers, PI cadence and plan, WSJF, demo credit, lesson, product findings, artefact standard and rework resolution. Its product gate: The gate is a scripted session: open a conversation, ask for a card move, receive a proposal and one pending approval with zero action invocations; approve as an authorized member and see exactly one invocation, the card moved and the turn completed citing that invocation; reconnect with `Last-Event-ID` and receive the turn once; see a low-scope principal's two surfaces omit the same tool; see an unavailable router fail the turn with zero invocations; and see the coverage gate fail an unmapped o…

## Verify commands

Each check is a named snapshot check or a command in the manifest; the verifier runs them against the tranche snapshot and writes one row per check into `docs/evidence/rework/S10.json`. The acceptance ids are: S10-project; S10-baseline; S10-charter; S10-closure-outputs; S10-contract; S10-review; S10-closure-gate; S10-waivers; S10-pi-cadence; S10-pi-plan; S10-pi-objectives; S10-wsjf; S10-demo-credits; S10-lessons; S10-product; S10-artefact-standard; S10-rework.

## Results

The receipt `docs/evidence/rework/S10.json` records each check's result at the snapshot sha; a check that fails keeps the receipt red and the tranche exit refuses the review. The factory's acts and transcript are under `docs/evidence/rework/S10/`.

## Status

Green only when every check in the manifest passes at the same snapshot the tranche exit reads; the tranche review consumes that exit, not this document.

The status is the receipt's verdict at the tranche snapshot; the tranche review records `continue` only on a green exit.

## Links

- The delivery-item standard: `docs/SPEC_V2.md` §5.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.
- The project's units in the issue registry:
  - no unit is recorded for this project in the registry.
- This document's published page: `docs/design/docs/output-01a22896-fa4a-7043-90fc-2be57b36f524.html`.
