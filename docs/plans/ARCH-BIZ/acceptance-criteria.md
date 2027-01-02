---
document: ARCH-BIZ/acceptance-criteria
version: 1
status: draft
project: ARCH-BIZ
category: acceptance-criteria
owner: business-analyst
reviewer: Board
review_date: 2027-01-15
phase: b
plateau: hld
---

# ARCH-BIZ — Acceptance criteria

The behavioural acceptance bound by `acceptance/programme/ARCH-BIZ.toml`. Each scenario has one
unique `@verify` id and runs `bash scripts/ci/tests/arch_projects_acceptance_proof.sh <id>`.

```gherkin
Feature: ARCH-BIZ Phase B business layer, strategy artefacts and live ADM gate

  @verify=ARCHBIZ.1
  Scenario: The Phase B business layer catalogue and matrix agree with the Phase B model
    Given the owner-decided Phase B business layer catalogues and the capability x stage matrix
    When business_layer_extension.sh BA1.1 runs
    Then the catalogue and matrix agree with the Phase B model

  @verify=ARCHBIZ.2
  Scenario: A draft or stale model binding on a typed ADM artefact is refused
    Given a typed ADM artefact whose model binding is draft or stale
    When the artefact is submitted for approval
    Then the action is refused and writes no row

  @verify=ARCHBIZ.3
  Scenario: The capability catalogue and domain vocabulary are served from the database
    Given the capability catalogue and the domain vocabulary are seeded
    When they are read through the governed action
    Then both are served from the database

  @verify=ARCHBIZ.4
  Scenario: ADM phase coverage carries the Phase D technology baseline, target and standards
    Given the ADM phase coverage is evaluated
    When the Phase D technology baseline and target and the technology_standards catalogue are read
    Then the Phase D coverage is present and catalogued
```

## Gate checks (12, from the manifest)

`ARCH-BIZ-project`, `ARCH-BIZ-baseline` (P0, approved baseline required), `ARCH-BIZ-contract`,
`ARCH-BIZ-review`, `ARCH-BIZ-waivers`, `ARCH-BIZ-pi-cadence`, `ARCH-BIZ-wsjf`,
`ARCH-BIZ-demo-credits`, `ARCH-BIZ-product`, `ARCH-BIZ-artefact-standard` (P1), `ARCH-BIZ-rework`,
`ARCH-BIZ-scope-coverage` (P0).

## Scope map

Requirement RQ-02, the deliverable node `8bb5c342-a2f2-5377-94b0-af1670f53d2f` and each of the 18
declared outputs map to all four scenarios in the manifest's `[[scope]]` entries. The 31 prior
`ARCH-CU*` ids are recorded as dropped: no test in the repository binds them.
