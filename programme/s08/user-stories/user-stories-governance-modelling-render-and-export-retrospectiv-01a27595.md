---
document_id: "01a27595-366b-7363-ab4d-b29ae9a2c743"
version: 1
title: "User stories — Governance, modelling, render and export (retrospective, 2026-11-27)"
project: "S08"
unit: ""
category: "user-stories"
published_at: "2026-12-14T17:45:50.597208+00:00"
---

# User stories

## Personas

The tenant user works governance, modelling, render and export through the ordinary action path; the approver decides the gates and reads who decided and through which channel; the operations user reads the record and its evidence; the rework owner runs the unit that restores the lifecycle record and its receipt.

## Stories

As a tenant user, I want governance, modelling, render and export to be usable through its declared actions, so that the capability the slice promised is real rather than recorded. As an approver, I want the project's gates to be decided on evidence, so that its contract, review and baselines are auditable. As a rework owner, I want every artefact-standard package for the project closed at one pinned snapshot, so that the tranche exit is measurable. As the programme, I want the lifecycle record to exist as documents, so that the retrospective does not rest on an assertion.

## Scenarios

```gherkin
@verify=S08-us-1
Scenario: the project's gate is the acceptance contract
  Given the manifest at acceptance/programme/S08.toml
  When the gate is read
  Then it states S08's gate is golden SVG/PNG/PDF/XMI fixtures, and Part A's round-trip is the governance floor.…

@verify=S08-us-2
Scenario: every mandatory artefact exists and is linked
  Given the project's record at the snapshot
  When rework-project.py applies this pack
  Then every artefact-standard package for S08 closes and the artefact links resolve

@verify=S08-us-3
Scenario: the receipt tells the truth at one pinned snapshot
  Given the pack applied at the snapshot
  When verify-project.py renders the receipt
  Then every check result is recorded and no check is skipped to make it green

@verify=S08-us-4
Scenario: the lifecycle record is readable by the programme
  Given the published outputs
  When the record is read back
  Then the charter, contract, review and registers carry the facts this rework states
```

## Verify

The scenarios are the acceptance manifest's own checks (`S08-project`, `S08-baseline`, `S08-charter`, `S08-closure-outputs`, `S08-contract`, `S08-review`, …) run by `python3 scripts/verify-project.py --project S08 --snapshot <snap>/data`. At the 2026-11-27 snapshot no gate run is recorded for the slice; this rework reconstructs the lifecycle record and records that rather than claiming a pass.

## Links

- The delivery-item standard: `docs/SPEC_V2.md` §5.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.
- The project's units in the issue registry:
  - no unit is recorded for this project in the registry.
- This document's published page: `docs/design/docs/output-01a22835-4642-762c-bc98-a96fe147c6bb.html`.

## Notes

- Scope: the stories of S08 — Governance, modelling, render and export; the programme-level definition, benefits and governance sit on P0 and are not restated here.
- This section was added from the standard's optional set on 2026-12-04 (#1491).
