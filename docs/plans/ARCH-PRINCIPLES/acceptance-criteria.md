---
document: ARCH-PRINCIPLES/acceptance-criteria
version: 1
status: draft
project: ARCH-PRINCIPLES
category: acceptance-criteria
phase: G
plateau: capability
owner: business-analyst
reviewer: Board
review_date: 2027-01-15
---

# ARCH-PRINCIPLES — Acceptance criteria

The Gherkin scenarios of `acceptance/programme/ARCH-PRINCIPLES.toml`, one unique `@verify` id per
scenario. Each command runs `scripts/ci/tests/arch_projects_acceptance_proof.sh <id>`, which runs
the named committed harness or asserts the named Rust test is defined and not `#[ignore]`d.

```gherkin
Feature: ARCH-PRINCIPLES — PF-1 v5 principles and citation truth

  @verify=ARCHPRINCIPLES.1
  Scenario: The adopted principles catalogue is PF-1 v5 (AP-01…AP-33)
    Given the committed snapshot docs/architecture/principles/catalogue.v5.json
    And the docs/SPEC_V2.md section 3 projection
    And the live principles_catalog artefact 01a29265-dc42-7a32-9421-fda93f18518e
    When scripts/ci/tests/arch_pf1_v5.sh PU1.1 runs
    Then the snapshot names the v5 artefact id, artifact_version 1 and 33 distinct entry uids
    And the snapshot and SPEC section 3 agree on every AP-01…AP-33 id, short name, statement and enforcement
    And scripts/ci/check-principles.py passes

  @verify=ARCHPRINCIPLES.2
  Scenario: Every AP-01…AP-33 entry has a derivation edge and an existing realization path
    Given the PF-1 v5 catalogue snapshot and the authored derivation and realization views
    When scripts/ci/tests/arch_principles_derivation.sh PU3.1 runs
    Then every AP-01…AP-33 entry has at least one B1–B6 derivation edge
    And every entry has at least one realization evidence path that exists at HEAD

  @verify=ARCHPRINCIPLES.3
  Scenario: Dual control — a distinct approver decides the artefact gate the requester opened
    Given an architecture artefact created by the requester
    When a distinct approver calls architecture.artifacts_approve
    Then the artefact is approved with reviewer_id distinct from author_id
    And the author approving its own artefact is refused 409 requester_is_approver
    And the Rust test a_distinct_approver_approves_the_artefact is defined and not ignored

  @verify=ARCHPRINCIPLES.4
  Scenario: A model element carries a validated trace link to the operational record it governs
    Given a model element and the operational record it governs
    When scripts/ci/tests/arch_trace_ends.sh CU2.1 runs
    Then the model element traces to a benefit_profile (realises) and carries one outgoing edge
    And crates/actions/tests/trace_link_ends.rs carries the test
```

## Scenario commands (from the manifest)

| Scenario | Command |
|---|---|
| `ARCHPRINCIPLES.1` | `bash scripts/ci/tests/arch_projects_acceptance_proof.sh ARCHPRINCIPLES.1` |
| `ARCHPRINCIPLES.2` | `bash scripts/ci/tests/arch_projects_acceptance_proof.sh ARCHPRINCIPLES.2` |
| `ARCHPRINCIPLES.3` | `bash scripts/ci/tests/arch_projects_acceptance_proof.sh ARCHPRINCIPLES.3` |
| `ARCHPRINCIPLES.4` | `bash scripts/ci/tests/arch_projects_acceptance_proof.sh ARCHPRINCIPLES.4` |

## Gate checks declared in the manifest

`ARCH-PRINCIPLES-project`, `ARCH-PRINCIPLES-baseline`, `ARCH-PRINCIPLES-contract`,
`ARCH-PRINCIPLES-review`, `ARCH-PRINCIPLES-waivers`, `ARCH-PRINCIPLES-pi-cadence`,
`ARCH-PRINCIPLES-wsjf`, `ARCH-PRINCIPLES-demo-credits`, `ARCH-PRINCIPLES-product`,
`ARCH-PRINCIPLES-artefact-standard`, `ARCH-PRINCIPLES-rework`,
`ARCH-PRINCIPLES-scope-coverage`.

## Notes

The 31 prior `ARCH-CU*` ids recorded in the A3 plan's scenario inventory are dropped from the
manifest per the recorded decision (same as the T0 meta ids, conveyor#4299); the manifest comment
states no test in the repository binds them.

## Links

- Manifest: `acceptance/programme/ARCH-PRINCIPLES.toml`
- Proof harness: `scripts/ci/tests/arch_projects_acceptance_proof.sh`
- User stories: `docs/plans/ARCH-PRINCIPLES/user-stories.md`
- Definition of done: `docs/plans/ARCH-PRINCIPLES/definition-of-done.md`
