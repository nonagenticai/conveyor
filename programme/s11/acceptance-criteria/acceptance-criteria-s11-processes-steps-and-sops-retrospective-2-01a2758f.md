---
document_id: "01a2758f-4918-71b8-aae8-7afa09cdacf9"
version: 1
title: "Acceptance Criteria — S11 Processes, Steps and SOPs (retrospective, 2026-11-29)"
project: "S11"
unit: ""
category: "acceptance-criteria"
published_at: "2026-12-14T17:36:46.522586+00:00"
---

# Acceptance criteria — S11 Processes, Steps and SOPs (retrospective, Phase G)
## Scenarios

The member's executable acceptance is `acceptance/programme/S11.toml`: 17 checks over the project row, baseline, charter, closure output, contract, Phase-G review, closure gate, waivers, PI cadence and plan, WSJF, demo credit, lesson, product findings, artefact standard and rework resolution. Its product gate: The gate is author → publish → execute a process run: an SOP and a three-step process are created and published, a card starts the run, the second step parks on an approval, the approval resumes it, and the run finishes with three succeeded run_step rows, non-empty input and output, and one approval. The negative proofs are an unresolved template (422 refusal, never an empty string), an unknown action refused at publish, and a retry that appends a second attempt row. The local proof is the suite…

## Verify commands

Each check is a named snapshot check or a command in the manifest; the verifier runs them against the tranche snapshot and writes one row per check into `docs/evidence/rework/S11.json`. The acceptance ids are: S11-project; S11-baseline; S11-charter; S11-closure-outputs; S11-contract; S11-review; S11-closure-gate; S11-waivers; S11-pi-cadence; S11-pi-plan; S11-pi-objectives; S11-wsjf; S11-demo-credits; S11-lessons; S11-product; S11-artefact-standard; S11-rework.

## Results

The receipt `docs/evidence/rework/S11.json` records each check's result at the snapshot sha; a check that fails keeps the receipt red and the tranche exit refuses the review. The factory's acts and transcript are under `docs/evidence/rework/S11/`.

## Status

Green only when every check in the manifest passes at the same snapshot the tranche exit reads; the tranche review consumes that exit, not this document.

The status is the receipt's verdict at the tranche snapshot; the tranche review records `continue` only on a green exit.

## Links

- The delivery-item standard: `docs/SPEC_V2.md` §5.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.
- The project's units in the issue registry:
  - #5 — S11 — step 10: MCP projection and the served-spec lock
- This document's published page: `docs/design/docs/output-01a22899-a5b6-734b-bdf2-492b731a6458.html`.
