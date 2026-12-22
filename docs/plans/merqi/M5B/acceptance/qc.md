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

Status: acceptance verify record authored from existing repository evidence. No live QC run is
claimed; every live clause is marked live-pending.

## Scenario (M5B.1)

From `docs/plans/merqi/M0/briefs/M5B-content-analysis.md`:

> **M5B.1 — the QC action is registered and records findings.** Given a produced asset and the QC
> criteria, when `produce.qc` runs, then the QC findings are recorded against the asset, and the
> result is reachable from the campaign record.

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
- **Gap stated honestly.** A direct "findings reachable from the campaign record" read model is
  not evidenced in the cited sources; the QC action returns the verdict, findings and evidence on
  the run/action record. The campaign-record reachability clause is live-pending and not claimed.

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

## Evidence status

The action, pure judge, seed rows and tests exist in the repository. Their compile and runtime
verdict belongs to preflight/CI and is not claimed here. No live QC execution or campaign-record
read-back was performed.

## Live clauses

| Clause | State |
|---|---|
| A live `produce.qc` run over a produced asset records its findings against that asset on a deployed build | live-pending |
| The QC result is reachable from the live campaign record | live-pending |
| A required measure that was not measured is reported as a finding in the live record, never assumed a pass | live-pending |
