---
document: merqi/M5B/acceptance/performance
version: 1
status: draft
project: M5B
category: acceptance
owner: solution-architect
reviewer: programme-architect
review_date: 2027-01-15
---

# M5B acceptance — campaign performance from recorded facts (M5B.3)

Status: local campaign-scoped diagnostics are built from the repository's recorded facts with a
required `analyse.*` invocation provenance (local source and registry wiring; compile/runtime
verdict and live state are pending). No live performance analysis is claimed; every live clause
is marked live-pending.

## User story

As a campaign owner, I want campaign-scoped diagnostics measured at read time from the recorded
lead, qualification, handover and usage facts and tied to a real successful `analyse.*` action
invocation, so that every reported figure names its source and window and no figure is invented.

## Gherkin acceptance criteria

```gherkin
Feature: Campaign performance is analysed from recorded facts

  @verify=CDIAG.1
  Scenario: a campaign diagnostic records measured facts with pinned analyse provenance
    Given a campaign with recorded leads, a qualification, a handover and a successful
      analyse.site invocation
    When campaign.diagnose runs with the campaign and that invocation id
    Then one append-only campaign_diagnostic row is recorded with period_start at the
      campaign's creation, period_end at the invocation's instant, measured lead, consented,
      qualified, handover, conversion, inference-call and cost figures, and the invocation's
      action and input_hash copied as provenance
    And campaign.diagnostics_get and campaign.diagnostics_list read the row back
    And a second diagnostic for the same invocation is refused and UPDATE/DELETE on the row is
      refused by the database

  @verify=CDIAG.2
  Scenario: a diagnostic fails closed on bad provenance or foreign rows
    Given a campaign diagnostic request
    When the analyse invocation is missing, belongs to another tenant, ended not ok, is not an
      analyse.* action, or was recorded before the campaign
    Then the request is refused with no campaign_diagnostic row written
    And a foreign or absent campaign is refused and foreign campaign/diagnostic ids cannot be
      read or linked across tenants

  @verify=CDIAG.3
  Scenario: measures are deterministic read-time facts and no metric comes from the caller
    Given the campaign's source rows are unchanged
    When campaign.diagnose runs against a second successful analyse.* invocation
    Then the measured counts are identical and no stored metric can be overridden by the caller
    And the campaign.diagnose input schema declares only campaign_id and
      analyse_action_invocation_id, refusing unknown fields such as metric or summary
```

## Design grounded in the repository

- **The recorded campaign facts already exist.** `migrations/0208_campaign_lead_sales.sql` defines
  the `campaign`, `lead` and `sales_transition` rows with tenant-isolation RLS;
  `migrations/0212_lead_qualification_handover.sql` adds the append-only qualification and
  handover records; `crates/actions/src/campaign.rs`, `crates/actions/src/lead.rs` and
  `crates/actions/src/lead_handover.rs` write those rows, and `crates/store/src/campaign.rs`
  reads them (including the derived lead counts pinned by `crates/actions/tests/campaign_join.rs`
  CU4.7). Runs, cards and action-invocation usage records are the existing run/ledger records
  (`crates/actions/src/invoke.rs`).
- **Benefit readings are already a measured record.** `crates/actions/tests/m4.rs` (`M4-MEASURE`,
  `m4_performance_measurement`) creates a benefit profile on a campaign programme, records a
  reading against it and reads the reading back; the `benefits.*` actions are registered in
  `crates/actions/src/spine/mod.rs` (`benefits.create`, `benefits.measure`,
  `benefits.measurement_list`). The usage/cost ledger is read through the budget gate
  (`crates/actions/src/invoke.rs`) and its tests (`crates/actions/tests/tool_budget.rs`).
- **Campaign-scoped diagnostics built locally (WP-M5, C2).**
  `migrations/0255_campaign_diagnostics.sql` adds the tenant-scoped append-only
  `campaign_diagnostic` table (RLS ENABLE + FORCE, tenant-composite FKs to `campaign` and
  `action_invocation`, unique `(tenant_id, analyse_action_invocation_id)`, an append-only
  before-update/delete trigger, and `ON DELETE SET NULL (analyse_action_invocation_id)` so
  `action_invocation.prune` detaches provenance without erasing the row).
  `crates/actions/src/campaign.rs` extends the `campaign.*` family with `campaign.diagnose`,
  `campaign.diagnostics_get` and `campaign.diagnostics_list` (registered in
  `docs/design/data/actions.json`); `crates/store/src/campaign.rs`
  holds `measure_campaign_tx` and the diagnostic insert/read queries.
- **Measured figures, never invented.** `campaign.diagnose` requires
  `analyse_action_invocation_id` pointing to an existing, successful `analyse.*` invocation in
  the caller's tenant (action, input_hash and outcome `ok` are copied from the invocation row),
  and refuses a missing/foreign/failed/non-`analyse.*` invocation or a predating invocation
  before writing any row. The window is `[campaign.created_at, invocation.created_at)`. The
  figures are read-time counts over the tenant's `lead`, `lead_qualification` (latest band),
  `lead_handover`, `sales_transition` (distinct campaign lead cards) and `inference_call` /
  `commercial_price` rows — `leads_count`, `consented_count`, `qualified_count`,
  `handovers_count`, `conversions`, `inference_calls` and `cost_usd` — and `summary` is the
  deterministic text derived from them. The input schema has only `campaign_id` and
  `analyse_action_invocation_id`; a caller-supplied `metric` or `summary` is refused as an
  unknown field, so no number is stored that was not measured from a recorded source.
- **The acceptance rule is explicit and evidence-bound.** The performance analysis document must
  name its data sources and the time window, and every figure must carry its source; an absent
  source is recorded as `unmeasured`, never estimated (`docs/plans/merqi/M0/briefs/M5B-content-analysis.md`;
  `docs/plans/merqi/M0/decisions/D7-content-capability-scope.md`). `crates/actions/tests/analyse_actions.rs`
  already pins the `unmeasured` marking behaviour on the analysis `fixes_rank` read
  (`fixes_rank_marks_unmeasured_and_empty`), and `crates/actions/tests/audit_family.rs` pins the
  `marketing_scorecard` and `growth_bundle` analysis blueprints storing their reports as
  documents. `crates/actions/tests/campaign_diagnostics.rs` pins the campaign-scoped measures as
  read-time counts over the source rows and refuses any caller metric (`CDIAG.1`–`CDIAG.3`).
- **Gap stated honestly.** The campaign-scoped diagnostic actions, migration, store and
  integration tests exist as local source and are wired into `docs/design/data/actions.json`
  (1273 actions / 219 families), the compiled registry, parity samples, migration ledger and
  `crates/actions/tests/all.rs`; their compile/runtime verdict belongs to preflight/CI, and no
  dedicated campaign-performance document generator or live performance run is claimed. The
  clause that a live performance document names its sources and window is live-pending.

## Sources

- `docs/plans/merqi/M0/briefs/M5B-content-analysis.md`
- `docs/plans/merqi/M0/decisions/D7-content-capability-scope.md`
- `docs/plans/merqi/M0/decisions/D9-autonomous-content-and-budget.md`
- `docs/plans/merqi/M2/architecture-design.md`
- `migrations/0255_campaign_diagnostics.sql`
- `crates/actions/src/campaign.rs`
- `crates/store/src/campaign.rs`
- `crates/actions/tests/campaign_diagnostics.rs`
- `scripts/ci/tests/merqi_campaign_diagnostics.sh`
- `crates/actions/src/lead.rs`
- `crates/actions/src/lead_handover.rs`
- `crates/actions/src/spine/mod.rs`
- `crates/actions/src/invoke.rs`
- `migrations/0208_campaign_lead_sales.sql`
- `migrations/0212_lead_qualification_handover.sql`
- `crates/actions/tests/campaign_join.rs`
- `crates/actions/tests/m4.rs`
- `crates/actions/tests/tool_budget.rs`
- `crates/actions/tests/analyse_actions.rs`
- `crates/actions/tests/audit_family.rs`

## Evidence status

The campaign records, benefit actions, migrations, campaign-scoped diagnostic source and tests
exist in the repository. Their compile and runtime verdict belongs to preflight/CI and is not
claimed here. The campaign diagnostics harness (`bash scripts/ci/tests/merqi_campaign_diagnostics.sh`)
is static source-reading only. No live performance document, diagnostic row or reading was
produced for this record.

## Live clauses

| Clause | State |
|---|---|
| A live performance analysis document names its recorded campaign data sources and its time window | live-pending |
| No live performance figure is reported without a source; an absent source is marked `unmeasured` | live-pending |
| Benefit profile readings and usage ledger rows are read back from the live campaign programme | live-pending |
| A live `campaign.diagnose` invocation records a campaign diagnostic pinned to a real `analyse.*` invocation in the deployed build | live-pending |
| `campaign.diagnostics_get` and `campaign.diagnostics_list` read the live diagnostic back in the caller's tenant | live-pending |
