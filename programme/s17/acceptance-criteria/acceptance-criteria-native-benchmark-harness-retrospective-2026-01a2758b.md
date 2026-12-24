---
document_id: "01a2758b-d73b-7620-a523-bb422a456819"
version: 1
title: "Acceptance criteria — Native benchmark harness (retrospective, 2026-11-27)"
project: "S17"
unit: ""
category: "acceptance-criteria"
published_at: "2026-12-14T17:34:44.477692+00:00"
---

# Acceptance criteria

## Scenarios

```gherkin
@verify=S17-a1
Scenario: the project row is present and in its declared status
  Given the record at the snapshot
  When the project check runs
  Then the S17 row exists and its status is the one the manifest expects

@verify=S17-a2
Scenario: the contract and the review are live and approved
  Given the delivery contract and the Phase-G review
  When the contract and review checks run
  Then both resolve, the contract is bound and the review cites a published delegation

@verify=S17-a3
Scenario: the tranche readiness exists for the member
  Given the tranche-5 cadences and the PI documents
  When the pi-cadence, pi-plan, pi-objectives and wsjf checks run
  Then the member's PI is published and its WSJF inputs are recorded

@verify=S17-a4
Scenario: the artefact-standard packages are closed
  Given the v4 register re-derived at the snapshot
  When the rework check runs
  Then no artefact-standard package for S17 remains open

@verify=S17-a5
Scenario: the demo credit and the lesson are recorded
  Given the tranche-5 demo cadence and retro
  When the demo-credits and lessons checks run
  Then a credited deliverable and an evidenced lesson exist for the member
```

## Verify commands

The manifest `acceptance/programme/S17.toml` is the contract: `python3 scripts/verify-project.py --project S17 --snapshot <snap>/data --evidence-dir docs/evidence/rework` runs its 15 checks (S17-project, S17-baseline, S17-charter, S17-contract, S17-review, S17-waivers, S17-pi-cadence, S17-pi-plan, …) and writes the receipt. The content is validated first by `python3 scripts/rework-content-check.py --project S17 --content docs/evidence/rework/tranche-5/rework-content-S17.json --snapshot <snap>/data --wsjf 6,8,8,8 --closes false`.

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
  - #11 — S17 — live sandbox lifecycle and the gold/empty controls
  - #635 — fix(server): grade the baseline arm's produced patch
- This document's published page: `docs/design/docs/output-01a22840-ed5c-7090-b6e8-d4b578a78345.html`.
