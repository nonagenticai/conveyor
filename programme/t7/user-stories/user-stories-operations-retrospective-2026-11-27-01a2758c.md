---
document_id: "01a2758c-ce3e-714c-802a-94664d14e0e9"
version: 1
title: "User stories — Operations (retrospective, 2026-11-27)"
project: "T7"
unit: ""
category: "user-stories"
published_at: "2026-12-14T17:35:15.055041+00:00"
---

# User stories

## Personas

The tenant user works operations through the ordinary action path; the approver decides the gates and reads who decided and through which channel; the operations user reads the record and its evidence; the rework owner runs the unit that restores the lifecycle record and its receipt.

## Stories

As a tenant user, I want operations to be usable through its declared actions, so that the capability the slice promised is real rather than recorded. As an approver, I want the project's gates to be decided on evidence, so that its contract, review and baselines are auditable. As a rework owner, I want every artefact-standard package for the project closed at one pinned snapshot, so that the tranche exit is measurable. As the programme, I want the lifecycle record to exist as documents, so that the retrospective does not rest on an assertion.

## Scenarios

```gherkin
@verify=T7-us-1
Scenario: the project's gate is the acceptance contract
  Given the manifest at acceptance/programme/T7.toml
  When the gate is read
  Then it states An injected pod failure is triaged, mitigated by an approved write, resolved and postmortemed; a destructive a…

@verify=T7-us-2
Scenario: every mandatory artefact exists and is linked
  Given the project's record at the snapshot
  When rework-project.py applies this pack
  Then every artefact-standard package for T7 closes and the artefact links resolve

@verify=T7-us-3
Scenario: the receipt tells the truth at one pinned snapshot
  Given the pack applied at the snapshot
  When verify-project.py renders the receipt
  Then every check result is recorded and no check is skipped to make it green

@verify=T7-us-4
Scenario: the lifecycle record is readable by the programme
  Given the published outputs
  When the record is read back
  Then the charter, contract, review and registers carry the facts this rework states
```

## Verify

The scenarios are the acceptance manifest's own checks (`T7-project`, `T7-baseline`, `T7-charter`, `T7-closure-outputs`, `T7-contract`, `T7-review`, …) run by `python3 scripts/verify-project.py --project T7 --snapshot <snap>/data`. At the 2026-11-27 snapshot no gate run is recorded for the slice; this rework reconstructs the lifecycle record and records that rather than claiming a pass.

## Links

- The delivery-item standard: `docs/SPEC_V2.md` §5.8 (D69) and `docs/plans/07-BDD-DELIVERY.md`.
- The project's units in the issue registry:
  - #78 — T7 — Operations
  - #170 — ops: the Kubernetes read family — a conveyor client and the ops.* reads
  - #171 — ops: the gated write set — restart, scale, rollback behind approvals
  - #172 — ops: host control — a fixed-verb agent and the systemctl actions
  - #1344 — record: S15 — the 2 open rework packages as one project work package
- This document's published page: `docs/design/docs/output-01a22850-fb1e-72ac-a4a4-0740236891ca.html`.

## Notes

- Scope: the stories of T7 — Operations; the programme-level definition, benefits and governance sit on P0 and are not restated here.
- This section was added from the standard's optional set on 2026-12-04 (#1491).
