---
document: merqi/M5B/acceptance/qc
version: 1
status: draft
project: M5B
category: acceptance
owner: solution-architect
reviewer: programme-architect
review_date: 2027-01-15
---

# M5B acceptance — the QC action is registered and records findings (M5B.1)

Status: acceptance verify record authored from existing repository evidence plus the local
`campaign.qc_findings_get` read model that makes recorded `produce.qc` verdicts and findings
reachable from the campaign record (local source; compile/runtime verdict belongs to
preflight/CI and is not claimed here). No live QC run or live campaign-record read-back is
claimed; every live clause is marked live-pending.

## Scenario (M5B.1)

From `docs/plans/merqi/M0/briefs/M5B-content-analysis.md`:

> **M5B.1 — the QC action is registered and records findings.** Given a produced asset and the QC
> criteria, when `produce.qc` runs, then the QC findings are recorded against the asset, and the
> result is reachable from the campaign record.

## User story

As a campaign owner, I want the recorded `produce.qc` verdicts and findings of my campaign's runs
read back from the campaign record with the linkage stated honestly, so that a QC fail is
visible against the campaign without inventing a linkage the records do not hold.

## Gherkin acceptance criteria (local read model)

```gherkin
Feature: QC findings are reachable from the campaign record

  @verify=CPERF.3
  Scenario: produce.qc verdicts and findings are read back through the campaign project runs
    Given a campaign anchored to a project with a produce.qc run_step carrying a verdict and
      findings
    When campaign.qc_findings_get runs with the campaign id
    Then the recorded verdict, findings and evidence are returned with the linkage basis
      campaign.project_id = run.project_id and run_step.action = 'produce.qc'
    And the source is marked unmeasured with its reason when the campaign has no project anchor
      or no produce.qc run_step exists
    And a direct produce.qc invocation outside a procedure run is reported as unmeasured
      because only action_invocation metadata is persisted
    And the input schema is closed to campaign_id and foreign campaigns are refused 404
```

## Design grounded in the repository

- **`produce.qc` is a registered internal action and its judging is deterministic.**
  `crates/actions/src/produce/qc.rs` registers `produce.qc` (`kind: internal`, scope
  `jobs:read`, idempotent, 30,000 ms, `effect: read`, tenancy tenant). It takes 1–32 media job
  ids whose latest runner attempt reported evidence (kinds `media.probe_video`,
  `media.analyze_video`, `media.analyze_audio`, statuses `reported`/`succeeded`) and optional
  requirements (`min_duration_s`, `max_duration_s`, `width`, `height`, `require_audio`). A
  missing/non-reported attempt is a 200 finding `evidence_unavailable`; a non-media job kind is
  `unsupported_evidence`. The pure judge in `crates/produce/src/qc.rs` checks duration, width,
  height and audio in a fixed order; a required measure that was not measured is a `not_measured`
  finding, so silence is not a pass.
- **Findings are returned against the evaluated job evidence and judged by the pure module.**
  `crates/produce/tests/qc.rs` pins the pure verdict and findings. `crates/actions/tests/produce_phases.rs`
  exercises `produce.qc` over completed probe-job evidence and the asset phases.
  `crates/actions/tests/produce_procedures.rs` P6.2.2 (`a_qc_fail_verdict_fails_the_run`) proves a
  QC fail verdict fails the run that invoked it; `seed/content-produce-procedures.json` carries
  the `produce.qc` stage rows (`merqi.produce.final_critique_gate`, `merqi.stages.audiobook.qa`
  and the `web_design_v2` verify stage), and `seed/content-stages.json` carries the folded
  `produce.qc` stage rows.
- **The recorded verdict/findings live on `run_step.output`.** `produce.qc` is an `effect: read`
  action; the procedure engine stores its returned `QcOut` (`verdict`, `findings`, `evidence`)
  on the `run_step.output` JSONB row of the step that invoked it (pinned by
  `crates/actions/tests/produce_procedures.rs` `a_qc_fail_verdict_fails_the_run`, P6.2.2). A
  verdict `fail` fails the step and the run, so failed steps still carry the findings. A direct
  `produce.qc` invocation outside a procedure run leaves only the `action_invocation` metadata
  row (action, outcome, input_hash) — the verdict/findings are not persisted in a read model.
- **Local read model `campaign.qc_findings_get` (WP-M5B-M4).** `crates/actions/src/campaign_performance.rs`
  registers `campaign.qc_findings_get` (read, `cards:read`, idempotent, closed input with only
  `campaign_id`, tenant-scoped). `crates/store/src/qc_read.rs` joins the campaign's project
  anchor (`campaign.project_id = run.project_id`) to `run_step` rows where
  `run_step.action = 'produce.qc'` and returns each row's `run_step.output` verdict, findings
  and evidence with its per-step source object (table `run_step`, column `output`, run and step
  ids). The response names its linkage basis explicitly, marks the source `unmeasured` with a
  reason when the campaign has no project anchor or no `produce.qc` run step exists, and records
  the direct-invocation persistence gap as an unmeasured entry. Foreign campaigns are refused
  404 and every query binds `tenant_id`. No invented campaign-level linkage is claimed: the
  result is reachable through the campaign's project runs and the response says so.
- **Gap stated honestly.** The read model, store, tests (`@verify=CPERF.3`) and static harness
  exist as locally built source, preflight pending, live-pending; the live campaign-record
  reachability clause is live-pending and not claimed as live.

## Sources

- `docs/plans/merqi/M0/briefs/M5B-content-analysis.md`
- `docs/plans/merqi/M0/decisions/D7-content-capability-scope.md`
- `docs/plans/merqi/M2/architecture-design.md`
- `crates/actions/src/produce/qc.rs`
- `crates/produce/src/qc.rs`
- `crates/produce/tests/qc.rs`
- `crates/actions/tests/produce_phases.rs`
- `crates/actions/tests/produce_procedures.rs`
- `seed/content-produce-procedures.json`
- `seed/content-stages.json`
- `docs/plans/merqi/M1/procedure-inventory.md`
- `crates/actions/src/campaign_performance.rs`
- `crates/store/src/qc_read.rs`
- `crates/actions/tests/campaign_performance.rs`
- `scripts/ci/tests/merqi_campaign_performance.sh`

## Evidence status

The action, pure judge, seed rows, tests and the local `campaign.qc_findings_get` read model
exist in the repository. Their compile and runtime verdict belongs to preflight/CI and is not
claimed here. No live QC execution or campaign-record read-back was performed.

## Live clauses

| Clause | State |
|---|---|
| A live `produce.qc` run over a produced asset records its findings against that asset on a deployed build | live-pending |
| The QC result is reachable from the live campaign record through `campaign.qc_findings_get` on a deployed build | live-pending |
| A required measure that was not measured is reported as a finding in the live record, never assumed a pass | live-pending |
