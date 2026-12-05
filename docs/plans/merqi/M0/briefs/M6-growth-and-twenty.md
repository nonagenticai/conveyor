---
document: merqi/briefs/M6-growth-and-twenty
version: 2
status: draft
project: M6
category: project-brief
owner: solution-architect
reviewer: SRO
review_date: 2027-01-15
---

# M6 — Native CRM cards and the confirmed autonomy-governance gap

## Outcome

The CRM facts the sales and marketing flows use are carried by conveyor's native typed cards and
documents, and any autonomy-governance gap the evidence confirms — effective autonomy, a capability
matrix, policy history, or the agent RACI linkage — is either closed in conveyor or explicitly
dispositioned. No Twenty or growth runtime is introduced. If M1 and the coverage note confirm no
gap, this project is retired and its remaining card work is delivered by M3/M4.

## Boundary

**In:** the reopen decision on measured evidence; the design and build of a confirmed
autonomy-governance gap over the existing `approvals.*`, `authority.*`, `raci.*` and
`job_authorities.*` primitives; the native card model's coverage of the CRM facts actually used;
the acceptance evidence.

**Out:** refactoring growth in place; the Twenty fork, its SSO overlay and workspace provisioning;
any external CRM system of record; the marketing/sales domain actions (M3/M4); new walk rooms (D5)
or new org units (D5).

## Reuse sources

| Source | Question the analysis answers |
|---|---|
| M1's disposition of the growth application and CRM facts | which governance surfaces and CRM facts are real and used? |
| `M0/autonomy-governance-coverage.md` | which claims are covered, partial or absent, and which gap is worth closing? |
| M2's contract and client-surface reuse map | the boundary this project implements and the card model it extends |
| `approvals.*`, `authority.*`, `raci.*`, `job_authorities.*` | which gap rides on an existing primitive and which needs a new read or linkage? |
| Conveyor licences and metering | how each capability authenticates per tenant |

## Inception units

`analysis` (the measured growth/CRM facts and the gap) and `architecture` (the gap-closure design).
The **reopen decision is made here**, informed by M1 and M2, and is expected to be "no reopen"
unless the evidence names a gap.

## Dependencies

| Relation | Issue | Why |
|---|---|---|
| blocked-by | M1 | the measured growth/CRM surfaces and facts |
| blocked-by | M2 | the design frame and the card model |
| related | M3, M4 | the lead/handover data boundary and the native card build |

## Acceptance

```gherkin
Feature: the CRM facts are native and any governance gap is closed or dispositioned

  @verify=M6.1
  Scenario: the reopen is decided on measured evidence
    Given M1's usage inventory and the coverage note
    When the inception closes
    Then a confirmed gap is selected for delivery, or the project is retired
    And the reason and the measured cost are recorded with who approved it

  @verify=M6.2
  Scenario: a confirmed gap closes on an existing conveyor primitive
    Given a confirmed autonomy-governance gap
    When the unit lands
    Then the read or linkage exists and is covered by tests
    And no Twenty or growth runtime is added

  @verify=M6.3
  Scenario: the native card model carries the CRM facts actually used
    Given the CRM facts M1 measures as used
    When M3 and M4 deliver
    Then each fact is represented by the typed card model, a link or a document
    And no external CRM is introduced
```

Verify: `docs/plans/merqi/M6/reopen-decision.md` (to create) — M6.1
Verify: `docs/plans/merqi/M6/gap-closure.md` (to create) — M6.2
Verify: `docs/plans/merqi/M1/disposition-register.md` and the M3/M4 acceptance evidence — M6.3

## Capabilities

Solution architecture, Rust delivery, governance and authority, identity and licensing.

## Plan

Registers when its first unit is opened, after the tranche-14 review. If the reopen decision is "no
gap", the project closes without a build and the dossier records the retirement.

Session starter: `docs/plans/merqi/M0/session-playbook.md` §M6 — the first unit, skills and
registration.
