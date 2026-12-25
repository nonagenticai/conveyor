---
document: architecture/services/AS-31-marketing-campaign-and-lead-intake
version: 1
status: draft
owner: programme-architect
reviewer: Board
review_date: 2027-01-15
category: architecture-design
related_project: M0, M1-M4
---

# AS-31 — Marketing campaign and lead intake

Layer: application · Capability: **C-10** Marketing · Business service: **BS-10** · Provider:
`apps/server` (R-A01), `crates/actions` (R-A05). Source:
[`capability-model.md`](../capability-model.md) §5, §6.

> **Action families served.** `campaign.*` (27, including `campaign.create`, `campaign.get`,
> `campaign.list`) and `lead.*` (7) exist in `docs/design/data/actions.json` (1419 actions,
> version 1) and are implemented in `crates/actions` (`campaign.rs`, `lead.rs`,
> `lead_handover.rs`). The four scenarios are tested by `crates/actions/tests/campaign_lead.rs`,
> a module of the `integration` test target (`cargo test -p conveyor-actions --test integration
> campaign_lead`). The M4 delivery project row in `docs/design/data/programme.json` is
> `proposed`. A lead can also be carried as a typed card: `cards.create` and
> `custom_fields.set_value`, with no outbound message.

## Action family

**Served families** — `campaign.*` (27, including `campaign.create`, `campaign.get`,
`campaign.list`) and `lead.*` (7). Adjacent typed-card rows: `cards.create`, `cards.update`,
`custom_fields.set_value`, `cards.list`.

## User story

As an **accountable marketing seat (M4/M6)**, I want **a campaign brief to become one campaign
record and pull-based lead intake whose leads are typed rows**, so that **marketing work produces
governed leads without a parallel CRM or an unconsented outbound message**.

## Gherkin acceptance

```gherkin
Feature: Marketing campaign and lead intake
  # source: capability-model.md §5.3 (AS-31: action families campaign.*, lead.*)

  @verify=svc-31.1
  Scenario: a brief becomes one campaign and one typed lead
    Given an authorised marketing seat and a reviewed campaign brief
    When the target campaign create is invoked with the brief and its accountable seat
    Then exactly one campaign row is written
    And the lead is written as one typed card with its custom fields

  @verify=svc-31.2
  Scenario: a lead without a recorded consent or owner is refused
    Given a lead with no consent record or no accountable seat
    When the target lead intake is invoked
    Then the call is refused with a 422
    And no campaign or lead row is written

  @verify=svc-31.3
  Scenario: a campaign with no contract fails closed
    Given no published campaign contract for the tenant
    When the target campaign create is invoked
    Then the call fails before any model call
    And the error names the missing contract

  @verify=svc-31.4
  Scenario: intake is pull-based
    Given a lead that has not consented to contact
    When any outbound step is requested
    Then the step is refused
    And no message is sent
```

## Verification

| @verify | Verify |
|---|---|
| `svc-31.1` | `cargo test -p conveyor-actions --test integration campaign_lead::a_brief_writes_one_campaign_and_one_typed_lead` |
| `svc-31.2` | `cargo test -p conveyor-actions --test integration campaign_lead::a_lead_without_consent_or_owner_is_refused` |
| `svc-31.3` | `cargo test -p conveyor-actions --test integration campaign_lead::a_missing_campaign_contract_fails_closed` |
| `svc-31.4` | `cargo test -p conveyor-actions --test integration campaign_lead::an_unconsented_outbound_step_is_refused` |

## INVEST

| Criterion | Evidence for this service |
|---|---|
| **Independent** | the campaign and lead rows are new; the interim card path reuses `cards.*` without editing AS-10's files |
| **Negotiable** | the outcome (one campaign, typed leads) is fixed; the family names and fields are the design decision this unit records |
| **Valuable** | realises C-10; the `campaign.*` and `lead.*` families are implemented in `crates/actions` and their acceptance tests are in `crates/actions/tests/campaign_lead.rs` |
| **Estimable** | the capability and project mapping exist (M0/M1–M4); the action families are in `actions.json` and the acceptance tests cover all four scenarios |
| **Small** | one service, one issue for the design, one follow-on issue for the build |
| **Testable** | four scenarios, each with a named test in `crates/actions/tests/campaign_lead.rs` (module `campaign_lead` of the `integration` target), run by `cargo test -p conveyor-actions --test integration campaign_lead` |

## Definition of done

| @verify | Evidence | Verify passed at PR head |
|---|---|---|
| `svc-31.1` | one campaign row and one typed lead card | `cargo test -p conveyor-actions --test integration campaign_lead::a_brief_writes_one_campaign_and_one_typed_lead` |
| `svc-31.2` | 422, no rows | `cargo test -p conveyor-actions --test integration campaign_lead::a_lead_without_consent_or_owner_is_refused` |
| `svc-31.3` | config refusal naming the contract | `cargo test -p conveyor-actions --test integration campaign_lead::a_missing_campaign_contract_fails_closed` |
| `svc-31.4` | outbound refusal, no message | `cargo test -p conveyor-actions --test integration campaign_lead::an_unconsented_outbound_step_is_refused` |

Invariant proved: **INV-SVC-4** (fail closed) and **INV-SVC-1** (one record per lead).
**Note:** the four acceptance tests live in `crates/actions/tests/campaign_lead.rs`; the M4
delivery project row in `docs/design/data/programme.json` remains `proposed`, and the typed-card
path is the declared interim.
