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

Status: acceptance verify record authored from existing repository evidence. No live performance
analysis is claimed; every live clause is marked live-pending.

## Scenario (M5B.3)

From `docs/plans/merqi/M0/briefs/M5B-content-analysis.md`:

> **M5B.3 — campaign performance is analysed from recorded facts.** Given a campaign with recorded
> runs, cards and outcomes, when the performance analysis runs, then the document names its data
> sources and the window, and no figure is reported without a source. Where a performance source
> does not exist, the analysis says `unmeasured`; it never invents one.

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
- **The acceptance rule is explicit and evidence-bound.** The performance analysis document must
  name its data sources and the time window, and every figure must carry its source; an absent
  source is recorded as `unmeasured`, never estimated (`docs/plans/merqi/M0/briefs/M5B-content-analysis.md`;
  `docs/plans/merqi/M0/decisions/D7-content-capability-scope.md`). `crates/actions/tests/analyse_actions.rs`
  already pins the `unmeasured` marking behaviour on the analysis `fixes_rank` read
  (`fixes_rank_marks_unmeasured_and_empty`), and `crates/actions/tests/audit_family.rs` pins the
  `marketing_scorecard` and `growth_bundle` analysis blueprints storing their reports as
  documents.
- **Gap stated honestly.** No dedicated campaign-performance analysis action or performance
  document generator is evidenced in the repository sources cited here; the clause that a live
  performance run produces such a document is live-pending and not claimed.

## Sources

- `docs/plans/merqi/M0/briefs/M5B-content-analysis.md`
- `docs/plans/merqi/M0/decisions/D7-content-capability-scope.md`
- `docs/plans/merqi/M0/decisions/D9-autonomous-content-and-budget.md`
- `docs/plans/merqi/M2/architecture-design.md`
- `crates/actions/src/campaign.rs`
- `crates/actions/src/lead.rs`
- `crates/actions/src/lead_handover.rs`
- `crates/store/src/campaign.rs`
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

The campaign records, benefit actions, migrations and tests exist in the repository. Their
compile and runtime verdict belongs to preflight/CI and is not claimed here. No live performance
document or reading was produced for this record.

## Live clauses

| Clause | State |
|---|---|
| A live performance analysis document names its recorded campaign data sources and its time window | live-pending |
| No live performance figure is reported without a source; an absent source is marked `unmeasured` | live-pending |
| Benefit profile readings and usage ledger rows are read back from the live campaign programme | live-pending |
