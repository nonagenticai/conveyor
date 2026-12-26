---
document: merqi/wave-e/campaign-budget
version: 1
status: draft
project: M5A, M3
owner: solution-architect
reviewer: programme-architect
review_date: 2027-01-15
wave: E
live_status: live-pending
---

# Wave E (WP-CB) — campaign-programme spend budget, usage roll-up and crossing approval

## Status

WP-CB closes the stated M5A.5 / M3.3 acceptance gap (D9): the campaign-programme spend budget,
the read-time programme usage roll-up and the "crossing needs a person's approval" path are
**locally built source, merged in PR #3449 (`b9b96f9849`), deployed 2026-12-25, live-pending**. The implementation is in repository
source and the offline harness passes locally; the Rust tests are source-complete and their
compile and runtime verdict is from PR #3449 CI (`b9b96f9849`), deployed 2026-12-25. No live budget row, live
spend, refusal or approval was produced, and no approval or owner row is written here.

## BDD delivery item

**User story.** As a campaign operator, I want a campaign programme to carry one USD spend budget
whose paid generation is measured at read time from the existing ledgers and whose crossing needs
a person's approval, so that autonomous content runs within budget and cannot overspend silently.

**Definition of Ready (INVEST).**

| Criterion | Evidence |
|---|---|
| Independent | New migration `migrations/0258_campaign_budget.sql`, new store/action modules `crates/store/src/campaign_budget.rs` and `crates/actions/src/campaign_budget.rs`, the minimal invoke/broker gate hook and the new test/harness files; no peer-owned path is edited. |
| Negotiable | The outcome is fixed (one USD ceiling per campaign programme, read-time roll-up, refusal before dispatch, person-approved increase); storage and transport details are settled at delivery. |
| Valuable | Closes the named gap in `docs/plans/merqi/M5A/acceptance/budget.md` ("does not evidence a campaign-programme-level budget field, a programme usage roll-up or the 'requires a person's approval' path") and `docs/plans/merqi/M3/acceptance/paid-gate.md`, per `D9-autonomous-content-and-budget.md`. |
| Estimable | Baseline patterns named: `crates/actions/src/invoke.rs` `enforce_run_budget`, `crates/actions/src/broker.rs` `check_spend_budget`, `crates/store/src/inference.rs` `run_budget_tx`, `migrations/0179_usage_event.sql`, `migrations/0281_strategy_architecture_join.sql`, `migrations/0254_demand_sequences.sql`, `migrations/0255_campaign_diagnostics.sql`, `crates/actions/src/control/approvals.rs`. |
| Small | One work package: one migration, one store module, one action module, a small invoke/broker hook, one test file, one static harness, two acceptance docs and this note. |
| Testable | Every scenario below carries a unique `@verify=CBUDGET.<n>` tag; `scripts/ci/tests/merqi_campaign_budget.sh` verifies CBUDGET.1–3 offline with fail-closed negative fixtures, and `crates/actions/tests/campaign_budget.rs` carries the runtime tests (`@verify=CBUDGET.2`). |

```gherkin
Feature: a campaign programme respects its spend budget

  @verify=CBUDGET.1
  Scenario: the budget and crossing link are tenant-scoped and expand-only
    Given migration 0258_campaign_budget.sql
    When the migration is inspected
    Then campaign_budget and campaign_budget_approval carry ENABLE + FORCE row-level security
      and the tenant_isolation policy on app_current_tenant()
    And both carry tenant-composite FKs to campaign and approval
    And the crossing link is append-only and the pending approval index is unique
    And the migration is expand-only with no destructive statement

  @verify=CBUDGET.2
  Scenario: paid generation is refused at the crossed budget and an approved increase admits it
    Given a campaign programme with a USD budget and real ledger spend at the ceiling
    When a paid call tied to the campaign run is invoked
    Then it is refused before dispatch with campaign_budget_exceeded and writes no charge
    And raising the ceiling requires a person-approved approval opened through the existing
      approvals gate, decided by a distinct principal (the requester cannot decide)
    And after the person approves the increase the effective ceiling rises and the paid call runs
    And a campaign with no budget keeps the existing run-budget behaviour
    And a caller-supplied usage metric is refused as an unknown field

  @verify=CBUDGET.3
  Scenario: the local build is recorded honestly with live clauses pending
    Given the M5A budget and M3 paid-gate acceptance records and this design note
    When the documentation is inspected
    Then the local migration, store, actions, gate, tests and harness are named
    And every live clause stays live-pending with no fabricated live claim
```

## Local design

- **Migration `migrations/0258_campaign_budget.sql`.** Two new tenant-scoped tables:
  `campaign_budget` (one USD ceiling per campaign programme, optional earlier
  `approval_threshold_usd`, row version) and `campaign_budget_approval` (append-only crossing
  link to one existing `approval` row with the `ceiling` or `threshold` trigger, proposed
  ceiling, observed spend snapshot and exact target). Both carry `tenant_id` with ENABLE + FORCE
  row-level security and a `tenant_isolation` policy on `app_current_tenant()`, tenant-composite
  FKs to `campaign` and `approval`, and the additive `approval_tenant_id_key UNIQUE (tenant_id,
  id)`. `uq_approval_campaign_budget_pending` is the partial unique index that allows at most
  one pending `campaign.budget` gate per budget. The crossing link has an append-only trigger;
  the approval row's status remains the one approval state (never duplicated).
- **Store `crates/store/src/campaign_budget.rs`.** Budget create/get/list/update, the read-time
  usage roll-up, the budget assessment and the crossing/approval helpers with typed errors. The
  roll-up reuses the existing ledgers and adds no second meter: `inference_call` priced from
  `commercial_price` (the `run_budget_tx` formula), `tool_call.cost` for non-capturing handlers
  (so a capturing handler's money is not counted twice), and `usage_event` counts for the
  campaign's `tool_call`, `turn` and `sales_paid_step` units. Runs are attributed to the campaign
  through the campaign's project, its lead card or a `gtm_run` naming both. The effective ceiling
  is the base ceiling or the highest proposed ceiling of an approved, target-matching linked
  approval; a pending or rejected approval raises nothing.
- **Actions `crates/actions/src/campaign_budget.rs`.** `campaign.budget_set` (creation direct;
  raising an existing ceiling requires the `approval_id` of an approved exact-target
  `campaign.budget` gate), `campaign.budget_get`, `campaign.budget_list`, `campaign.usage_get`
  (closed input: `campaign_id` only — no caller-supplied metric) and
  `campaign.budget_approval_request` (opens the existing `approval` gate row through
  `store::approval::insert_approval_tx` and records the crossing link; the requester is the
  authenticated principal). Decisions remain the existing `approvals.decide`: the store refuses
  the requester and the gate defaults to a human; no action self-approves or writes an approved
  gate row.
- **Gate in `crates/actions/src/invoke.rs` and `crates/actions/src/broker.rs`.** `enforce_run_budget`
  (the existing pre-call spend gate for `captures_usage` actions) and the broker's
  `check_spend_budget` assess any campaign budget tied to the run beside the per-run ceiling and
  refuse before dispatch with `429 campaign_budget_exceeded` or `429
  campaign_budget_approval_required`. A run whose campaigns carry no budget yields an empty list
  and the existing behaviour is unchanged.
- **Tests and harness.** `crates/actions/tests/campaign_budget.rs` covers budget set/get/list,
  read-time roll-up from real `inference_call`/`tool_call`/`usage_event` rows, refusal before
  dispatch, the crossing-to-approval path with a distinct approver and requester refusal,
  threshold crossing, no-budget compatibility, tenant scoping under forced RLS with composite
  FK refusal, and the closed usage schema. `scripts/ci/tests/merqi_campaign_budget.sh` verifies
  CBUDGET.1–3 offline with in-memory tamper fixtures that must fail for the intended reason.

## Definition of Done

| Scenario | Evidence at completion | Verify: |
|---|---|---|
| CBUDGET.1 | Locally run harness accepted the migration shape, RLS, composite FKs, append-only guard and expand-only constraints; tampered migration fixtures refused for the intended reasons. | `bash scripts/ci/tests/merqi_campaign_budget.sh CBUDGET.1` |
| CBUDGET.2 | Locally run harness accepted the action/store/invoke/broker wiring, gate reachability, approval path and test presence; tampered fixtures refused. Runtime Rust tests are source-complete, merged in PR #3449 (`b9b96f9849`), deployed 2026-12-25; `rustfmt --edition 2024 --check` passes. | `bash scripts/ci/tests/merqi_campaign_budget.sh CBUDGET.2` |
| CBUDGET.3 | Locally run harness accepted the honest local record and live-pending clauses in the M5A and M3 acceptance docs and this note; tampered docs refused. | `bash scripts/ci/tests/merqi_campaign_budget.sh CBUDGET.3` |

## Live clauses (live-pending)

| Clause | State |
|---|---|
| A deployed tenant sets a campaign-programme budget, records live usage against it and reads the roll-up back | live-pending |
| A paid generation crossing the live budget is refused before spend, or routed to a person's approval, and an approved increase admits it | live-pending |
| Production runs against the deployed record carry the budget and approval state | live-pending |

No live budget, spend, refusal, approval or deployment is claimed; only local source, the offline
harness and rustfmt are evidenced here.
