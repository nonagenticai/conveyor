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
required `analyse.*` invocation provenance, and the local governed campaign-performance
document generator composes them into a stored document over a named window (local source;
compile and runtime verdict is from PR #3449 CI (`b9b96f9849`), deployed 2026-12-25 and live state is pending). No live performance
analysis or live performance document is claimed; every live clause is marked live-pending.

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

  @verify=CPERF.1
  Scenario: a governed performance document names its sources and window from diagnostics
    Given a campaign with an append-only campaign_diagnostic row inside a requested period
    When campaign.performance_generate runs with the campaign, period_start and period_end
    Then a governed document is stored through create_document_tx with the Markdown report
      naming every data source and the window, and an append-only
      campaign_performance_report row links the document
    And every figure carries its source (the diagnostic row, action, invocation and input_hash)
    And the action returns the document id and measured payload, and
      campaign.performance_report_get and campaign.performance_report_list read the report back
    And UPDATE and DELETE on the report row are refused by the database

  @verify=CPERF.2
  Scenario: a performance document records absent sources unmeasured and refuses caller figures
    Given a campaign with no campaign_diagnostic row inside the requested period
    When campaign.performance_generate runs
    Then every figure is recorded unmeasured with its reason and source table, never estimated
    And the input schema declares only campaign_id, period_start and period_end and refuses
      caller fields such as metric or summary
    And an invalid window is refused, and absent or foreign campaigns and reports are refused
      404 in the caller's tenant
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
  (1419 actions / 221 families), the compiled registry, parity samples, migration ledger and
  `crates/actions/tests/all.rs`; their compile and runtime verdict is from PR #3449 CI (`b9b96f9849`), deployed 2026-12-25. The
  dedicated campaign-performance document generator described below is locally built source,
  merged in PR #3449 (`b9b96f9849`), deployed 2026-12-25, live-pending; no live performance run or live performance document is
  claimed. The clause that a live performance document names its sources and window is
  live-pending.

## Local implementation — governed performance document generator (WP-M5B-M4)

Status: locally built source, merged in PR #3449 (`b9b96f9849`), deployed 2026-12-25, live-pending. Runtime/compile verdict is from
PR #3449 CI.

- **Action family** (`crates/actions/src/campaign_performance.rs`), all `kind = "internal"`,
  `tenancy = "tenant"`, closed input schemas:
  - `campaign.performance_generate` (write, `cards:write`) takes only `campaign_id`,
    `period_start` and `period_end`; no metric, count, cost or summary field exists. It reads
    the campaign's append-only `campaign_diagnostic` rows whose measured window is contained in
    `[period_start, period_end]` through the store, derives the fixed figure set
    (`leads_count`, `consented_count`, `qualified_count`, `handovers_count`, `conversions`,
    `inference_calls`, `cost_usd`), and composes a deterministic Markdown document plus
    governed meta (`meta.kind = 'campaign_performance_report'`, `version = 1`) naming the data
    sources (`campaign_diagnostic` rows, `action_invocation` provenance, `lead`,
    `lead_qualification`, `lead_handover`, `sales_transition`, `inference_call`,
    `commercial_price`) and the requested window explicitly. Every figure carries its source
    object (diagnostic id, column, measured table/basis, action, analyse invocation id,
    input_hash and measured window). When no diagnostic lies in the window every figure and
    source is recorded `unmeasured` with its reason (`no_estimation: true`); a detached
    provenance invocation is recorded as unmeasured provenance with the pinned action/input_hash
    still named. The document is stored through `create_document_tx` (kind `document`,
    `content_hash` of the body, linked to the campaign project when anchored) with
    `write_document_revision_tx` and a `document.created` event; an append-only
    `campaign_performance_report` row records the same payload, counts and document id in the
    same transaction. Returns the report id, document id, counts, figures, sources, unmeasured
    entries, summary and payload.
  - `campaign.performance_report_get` and `campaign.performance_report_list` (read,
    `cards:read`) read the append-only report rows back in the caller's tenant, newest first,
    refusing absent/foreign campaigns and reports 404.
- **Migration `migrations/0261_campaign_performance_discovery.sql`.** Expand-only: additive
  `document_tenant_id_key` on `document` and the append-only `campaign_performance_report`
  table with tenant-composite FKs to `campaign` and `document`, ENABLE + FORCE RLS with a
  `tenant_isolation` policy on `app_current_tenant()`, shape CHECKs, a unique
  `(tenant_id, document_id)` key and an append-only trigger refusing UPDATE/DELETE with
  SQLSTATE 23514.
- **Store.** `crates/store/src/campaign_performance.rs` holds
  `list_campaign_diagnostics_in_window_tx` and the insert/get/list report queries, every
  statement binding `tenant_id` explicitly.
- **Tests and harness.** `crates/actions/tests/campaign_performance.rs` binds
  `@verify=CPERF.1`–`@verify=CPERF.3` (performance document sources/window/measured/unmeasured,
  closed schema and tenant scope, and the QC findings read model recorded in
  `docs/plans/merqi/M5B/acceptance/qc.md`). `scripts/ci/tests/merqi_campaign_performance.sh` is
  the offline static harness for `CPERF.1`–`CPERF.3` with negative fixtures.

## Definition of Ready (INVEST)

| Criterion | Evidence |
|---|---|
| Independent | New modules `crates/actions/src/campaign_performance.rs`, `crates/store/src/campaign_performance.rs`, `crates/store/src/qc_read.rs`, migration 0261 and tests; no peer-owned campaign module edited |
| Negotiable | The outcome (governed document naming sources/window, sourced figures, unmeasured absences) is fixed; wording of the body and helper structure are settled at delivery |
| Valuable | Removes the M5B.3 gap: the campaign performance analysis is a governed stored document with explicit sources and no estimated figure |
| Estimable | Baseline, files and verify commands are named (`bash scripts/ci/tests/merqi_campaign_performance.sh`, CI for runtime tests: PR #3449 `b9b96f9849`) |
| Small | One action family, two store modules, one migration file (shared with discovery), one test file, one harness, docs |
| Testable | Every scenario carries `@verify=CPERF.1`–`@verify=CPERF.3` and a harness scenario |

## Definition of Done

| Scenario | Evidence at completion | Verify: |
|---|---|---|
| CPERF.1 | local source + static harness green (merged in PR #3449 (`b9b96f9849`), deployed 2026-12-25) | `bash scripts/ci/tests/merqi_campaign_performance.sh CPERF.1` |
| CPERF.2 | local source + static harness green (merged in PR #3449 (`b9b96f9849`), deployed 2026-12-25) | `bash scripts/ci/tests/merqi_campaign_performance.sh CPERF.2` |
| CPERF.3 | local source + static harness green (merged in PR #3449 (`b9b96f9849`), deployed 2026-12-25) | `bash scripts/ci/tests/merqi_campaign_performance.sh CPERF.3` |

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
- `migrations/0261_campaign_performance_discovery.sql`
- `crates/actions/src/campaign_performance.rs`
- `crates/store/src/campaign_performance.rs`
- `crates/store/src/qc_read.rs`
- `crates/actions/tests/campaign_performance.rs`
- `scripts/ci/tests/merqi_campaign_performance.sh`
- `docs/plans/merqi/M5B/acceptance/qc.md`

## Evidence status

The campaign records, benefit actions, migrations, campaign-scoped diagnostic source,
governed performance document generator source and tests exist in the repository. Their compile and runtime verdict is from PR #3449 CI (`b9b96f9849`), deployed 2026-12-25. The campaign diagnostics
harness (`bash scripts/ci/tests/merqi_campaign_diagnostics.sh`) and the campaign performance
harness (`bash scripts/ci/tests/merqi_campaign_performance.sh`) are static source-reading only.
No live performance document, diagnostic row, performance report or reading was produced for
this record.

## Live clauses

| Clause | State |
|---|---|
| A live performance analysis document names its recorded campaign data sources and its time window | live-pending |
| No live performance figure is reported without a source; an absent source is marked `unmeasured` | live-pending |
| Benefit profile readings and usage ledger rows are read back from the live campaign programme | live-pending |
| A live `campaign.diagnose` invocation records a campaign diagnostic pinned to a real `analyse.*` invocation in the deployed build | live-pending |
| `campaign.diagnostics_get` and `campaign.diagnostics_list` read the live diagnostic back in the caller's tenant | live-pending |
| A live `campaign.performance_generate` invocation stores a governed document and append-only `campaign_performance_report` row in the deployed build | live-pending |
| `campaign.performance_report_get` and `campaign.performance_report_list` read the live report back in the caller's tenant | live-pending |
