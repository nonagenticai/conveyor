# B8 — the walk run that proves the target met

The instrument is the walk suite's P6 gate, which marks a destination `verified` only when its
Playwright spec ran and passed in the same job.

- Run: https://github.com/nonagenticai/conveyor/actions/runs/47209893212
- Commit: `54f68ade537e5cd3fc63015c4e54ef6b94cfc706` (main, 2026-12-03T21:44Z push)
- The `walk` job's P6 step (2026-12-03T21:59:35Z):
  `walk coverage: routes 59 (absent 0, registered 0, verified 59); actions 683 (absent 0,
  reachable 0, schema-rendered 683); gaps 0`
- The same run's `publish` job wrote the report-less claim snapshot (verified 0); #1428 fixes that
  wire so the published record carries the verification from now on.
- Baseline: B8 profile v3, 0 of 56 verified at 2026-11-27 (`10e6531`), target 52.
- Transition enacted 2026-11-29 (G0, the Gemba Walk deliverable). The walk suite became the merge
  gate on 2026-12-02 (#1307); the legacy practice retired then.

This file is the evidence attached to the post-measurement, the transition row and the
realisation. It records the run that exists; it does not claim the published walk-live record yet
carries it — that is #1428's merge.
