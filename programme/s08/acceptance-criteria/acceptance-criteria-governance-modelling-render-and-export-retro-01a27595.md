---
document_id: "01a27595-3b6a-72ee-abbb-599d737ee74a"
version: 1
title: "Acceptance criteria — Governance, modelling, render and export (retrospective, 2026-11-27)"
project: "S08"
unit: ""
category: "acceptance-criteria"
published_at: "2026-12-14T17:45:54.922298+00:00"
---

# Acceptance criteria

## Scenarios

```gherkin
@verify=S08-a1
Scenario: the project row is present and in its declared status
  Given the record at the snapshot
  When the project check runs
  Then the S08 row exists and its status is the one the manifest expects

@verify=S08-a2
Scenario: the contract and the review are live and approved
  Given the delivery contract and the Phase-G review
  When the contract and review checks run
  Then both resolve, the contract is bound and the review cites a published delegation

@verify=S08-a3
Scenario: the tranche readiness exists for the member
  Given the tranche-5 cadences and the PI documents
  When the pi-cadence, pi-plan, pi-objectives and wsjf checks run
  Then the member's PI is published and its WSJF inputs are recorded

@verify=S08-a4
Scenario: the artefact-standard packages are closed
  Given the v4 register re-derived at the snapshot
  When the rework check runs
  Then no artefact-standard package for S08 remains open

@verify=S08-a5
Scenario: the demo credit and the lesson are recorded
  Given the tranche-5 demo cadence and retro
  When the demo-credits and lessons checks run
  Then a credited deliverable and an evidenced lesson exist for the member
```

## Verify commands

The manifest `acceptance/programme/S08.toml` is the contract: `python3 scripts/verify-project.py --project S08 --snapshot <snap>/data --evidence-dir docs/evidence/rework` runs its 17 checks (S08-project, S08-baseline, S08-charter, S08-closure-outputs, S08-contract, S08-review, S08-closure-gate, S08-waivers, …) and writes the receipt. The content is validated first by `python3 scripts/rework-content-check.py --project S08 --content docs/evidence/rework/tranche-5/rework-content-S08.json --snapshot <snap>/data --wsjf 6,8,8,7 --closes true`.

## Results

| Criterion | Result at the 2026-11-27 snapshot | Date | Status |
|---|---|---|---|
| A1 | the row exists; the manifest pins its expected status | 2026-11-27 | recorded |
| A2 | the contract and review are authored by this pack; their approval is recorded at the factory | 2026-11-27 | pending the factory |
| A3 | the tranche-5 PI and refinement exist; the WSJF is recorded for the member | 2026-11-27 | recorded |
| A4 | the pack closes the artefact-standard packages; the factory re-derives the register | 2026-11-27 | pending the factory |
| A5 | the demo credit and lesson are authored by this pack | 2026-11-27 | pending the factory |

## Status

Retrospective: the lifecycle record is reconstructed from the snapshot and does not attest contemporaneous intent. The receipt rendered at the factory's post-write snapshot is the only thing that calls the member green; this pack does not claim it.

## Links

- The delivery-item standard: `docs/SPEC_V2.md` §5.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.
- The project's units in the issue registry:
  - no unit is recorded for this project in the registry.
- This document's published page: `docs/design/docs/output-01a22835-665b-747f-8a8b-fb17ef9876ec.html`.
