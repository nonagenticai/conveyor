---
document: merqi/M0-analysis-plan
version: 1
status: draft
project: M0
category: inception-analysis
owner: business-analyst
reviewer: SRO
review_date: 2027-01-15
---

# Analysis plan — M1 as-is capability audit

## 1. Purpose

M1 produces an **evidenced capability inventory and disposition register** for the sales
application, the marketing application, the growth application, the CRM and the w2v stack, plus
the measured benefit baselines. It is the current-state half of P0 §5's inception standard. It
does not build, migrate or decommission anything.

## 2. Method

For each application, inventory every surface and classify it:

1. **Surfaces:** HTTP routes, background jobs/workers, database tables, scheduled tasks, logic
   functions, UI screens, integrations and credentials.
2. **Evidence of use (where observable):** request/document counts, log volume, database row
   counts by table and recency, licence/metering records, call sites in other repositories. A
   surface with no observable use is `unknown`, never assumed working.
3. **Disposition:** one of **keep** (real, used, serves the objective), **refactor** (real and
   needed, wrong shape), **drop** (hallucinated, broken, unwanted or duplicated), **reuse** (already
   in conveyor or an external dependency), **unknown** (not enough evidence).
4. **Duplication map:** every capability present in more than one application, with the copies and
   the differences. This is the evidence behind the owner's duplication concern.
5. **Baselines:** measure the benefit candidates in `M0/programme-brief.md` while the old practice
   still runs; record the measurement method, the window and the source. `unmeasured` is not zero.
6. **Drop sign-off:** the drop list is reviewed with the owner; a dropped surface is recorded with
   its evidence. A surface is not carried "just in case".

## 3. Deliverables

| Output | Path (to create) | Category |
|---|---|---|
| Capability inventory | `docs/plans/merqi/M1/capability-inventory.md` | architecture-analysis |
| Disposition register | `docs/plans/merqi/M1/disposition-register.md` | architecture-analysis |
| Duplication map | `docs/plans/merqi/M1/duplication-map.md` | architecture-analysis |
| Benefit baselines | `docs/plans/merqi/M1/benefit-baselines.md` | benefit-profile (after benefits-manager) |
| Signed drop list | `docs/plans/merqi/M1/drop-register.md` | decision |

## 4. Acceptance (the M1 unit copies these as its Gherkin)

```gherkin
Feature: the as-is audit is complete and evidenced

  @verify=M1.1
  Scenario: every surface of every in-scope application is inventoried
    Given the five in-scope sources
    When the inventory is published
    Then every route, worker, table and screen has a row
    And every row cites a source or says unverified

  @verify=M1.2
  Scenario: every capability has a disposition
    Given the inventory
    When the disposition register is published
    Then every capability is keep, refactor, drop, reuse or unknown
    And every drop names its evidence and the owner who signed it

  @verify=M1.3
  Scenario: duplication is mapped across applications
    Given the applications that overlap
    When the duplication map is published
    Then every duplicated capability names each copy and the difference
    And the map is the input to M2's boundary decision

  @verify=M1.4
  Scenario: the benefit baselines are measured while the old practice runs
    Given the candidate measures in the programme brief
    When the baselines are published
    Then each has a value, a method, a window and a source
    And any unmeasured candidate is marked unmeasured, not zero
```

Verify: `test -f docs/plans/merqi/M1/capability-inventory.md` — M1.1
Verify: `test -f docs/plans/merqi/M1/disposition-register.md` — M1.2
Verify: `test -f docs/plans/merqi/M1/duplication-map.md` — M1.3
Verify: `test -f docs/plans/merqi/M1/benefit-baselines.md` — M1.4

The final issue's DoD carries one row per scenario with the command output at the PR head.

## 5. Exit criteria

The audit is done when the owner has signed the drop register, the baselines are published, and M2
can start: every capability M2 must design for is either kept/refactored or explicitly dropped.
