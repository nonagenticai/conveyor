# M4 — Marketing capability

- **Status:** draft
- **Version:** 1.0
- **Author / date:** conveyor programme session (business-analyst role) / 2026-12-13
- **Reviewer / review date:** SRO / 2027-01-15
- **Related project:** M4 — marketing capability · merqi programme row · brief `docs/plans/merqi/M0/briefs/M4-marketing-capability.md`
- **Rationale:** state the inception basis for M4: a tenant's pull-based marketing runs as MSP campaign programmes on conveyor's cards, procedures, runs, documents and metered actions, and hands a qualified lead to sales as a typed card with its evidence.
- **Published document:** not yet published — this record is the inception body; the live document id is recorded at publication.
- **Contract:** pending — blocked by M2's live architecture contract.
- **ADM phase / plateau:** A / PSA for the artefact.
- **Entries:** outcome, boundary, reuse sources, inception units, dependencies, acceptance, capabilities, plan, risks, links.
- **Derivation / realization / reuse / dependency:** derived from the M0 brief `M4-marketing-capability.md` and decisions D4, D5, D7 and D9; reuse sources below; depends on M2, M5A, M5B, M5C, M3 and (conditionally) M6.
- **Links:** `docs/plans/merqi/M0/briefs/M4-marketing-capability.md`; `docs/plans/merqi/M0/decisions/D4-fresh-build-posture.md`; `docs/plans/merqi/M0/decisions/D5-marketing-sales-operating-model.md`; `docs/plans/merqi/M0/decisions/D7-content-capability-scope.md`; `docs/plans/merqi/M0/decisions/D9-autonomous-content-and-budget.md`; `01-inception-analysis.md`; `02-architecture-design.md`.

## Outcome

A tenant's pull-based marketing runs inside conveyor: targets are discovered and enriched, campaigns
and sequences engage them through governed runs, leads are scored and handed to sales as typed cards
with the evidence and the linked contact/company cards attached, and every step is metered and
auditable. Campaign work rides the existing Portfolio & plan destinations (D5).

## Boundary

**In:** the marketing domain actions and procedures, their tables and RLS, the campaign/sequence
state, the lead-scoring and handover procedure, the destinations in both clients, the metering of
paid analysis and generation.

**Out:** the sales pipeline after handover (M3); any external CRM system of record (D4: none); the
production actions themselves (M5A); a second scheduler, queue or document store; new walk rooms
(D5).

## Reuse sources

| Source | Question the analysis answers |
|---|---|
| `analyse.*` (brand, content, site, app) | which marketing analysis is already an action? |
| `webscraper.*` | target discovery and enrichment |
| `inference.*` | model-backed qualification and content |
| Cards, runs, procedures, schedules | campaign and sequence execution |
| The old marketing application (M1 disposition) | which capabilities are kept, refactored or dropped |
| The growth application (input only, D4) | the handover and governance surfaces actually used |

## Inception units

`analysis` (the marketing current state and reuse) and `architecture` (the delivery design against
M2's contract).

## Dependencies

| Relation | Issue | Why |
|---|---|---|
| blocked-by | M2 | a live architecture contract |
| acceptance-blocked-by | M5A | paid content generation must be gated and metered |
| related | M5B, M5C | the analysis and website outputs marketing consumes |
| related | M3 | the lead handover contract |
| related | M6 | only if M1 confirms an autonomy-governance gap |

## Acceptance

```gherkin
Feature: pull-based marketing runs on conveyor's governed primitives

  @verify=M4.1
  Scenario: a target is discovered, enriched and recorded as typed cards
    Given a target profile
    When the discovery procedure runs
    Then the company and contact cards are recorded with their typed fields and sources
    And the run and its evidence are visible in both clients

  @verify=M4.2
  Scenario: a campaign engages through governed runs
    Given a campaign and its target set
    When the sequence runs
    Then each engagement step is a recorded action with its outcome
    And a refusal or suppression is recorded, not silently skipped

  @verify=M4.3
  Scenario: a qualified lead is handed to sales with evidence
    Given a lead that meets the qualification rule
    When the handover runs
    Then the lead card carries the score, the evidence and the source
    And the sales procedure can start from it

  @verify=M4.4
  Scenario: the marketing work is reachable on the existing destinations
    Given M2's client-surface reuse map
    When the capability is delivered
    Then the operator app renders it on the existing Portfolio & plan routes
    And no new walk room is required
```

Verify: `docs/plans/merqi/M4/architecture-design.md` (to create) — M4.1
Verify: `docs/plans/merqi/M4/acceptance/campaign-run.md` (to create) — M4.2
Verify: `docs/plans/merqi/M4/acceptance/handover.md` (to create) — M4.3
Verify: `docs/plans/merqi/M4/acceptance/destinations.md` (to create) — M4.4

## Capabilities

Solution architecture, Rust delivery, BDD, data protection (outreach compliance).

## Plan

Registers when its first unit is opened, after the tranche-14 review.

Session starter: `docs/plans/merqi/M0/session-playbook.md` §M4 — the first unit, skills and
registration.

## Risks

- M2's contract is not live → check: the first M4 unit refuses to start until the Board-approved
  contract is recorded.
- A contact/company or typed-link entity is assumed to exist → check: D5 records the absence today;
  M2's design is measured in the first unit before M4 writes a card.
- External publishing is claimed under the campaign path → check: D7 keeps outputs as conveyor
  documents; an engagement step is a recorded action, and no external publish leg is claimed.
- A per-asset approval queue is built → check: D9's control is the audit trail and the per-programme
  budget; no asset approval queue is introduced.
- Paid content crosses a budget silently → check: the licence/budget decision precedes the spend; a
  crossing is refused or routed to a person's approval (D9).
- Discovery or enrichment is run without a lawful basis or suppression → check: M4.2 records a
  refusal or suppression; data protection is a delivery capability.
- A second scheduler, queue or document store is introduced → check: procedures, runs, schedules and
  documents are reused; the out-of-scope list is read at the first unit.
- M5A content is treated as live → check: action existence is not function; M5A's live status is to
  measure in the first unit and M4 does not claim it.
- The M3 handover receiver is unbuilt → check: M4.3 exercises the handover contract with M3, or
  records the dependency as blocked; it does not claim M3 is live.

## Links

- Brief: `docs/plans/merqi/M0/briefs/M4-marketing-capability.md`.
- Decisions: `docs/plans/merqi/M0/decisions/D4-fresh-build-posture.md`,
  `docs/plans/merqi/M0/decisions/D5-marketing-sales-operating-model.md`,
  `docs/plans/merqi/M0/decisions/D7-content-capability-scope.md`,
  `docs/plans/merqi/M0/decisions/D9-autonomous-content-and-budget.md`.
- Governance: `docs/plans/merqi/M0/governance.md`.
- `01-inception-analysis.md`; `02-architecture-design.md`.
