# Work-package lineage backfill report — 2026-12-26 (issue #3833)

Mapping of the existing unit issues and PRs onto the A3 re-derived plan
(`docs/plans/architecture/a3-remediation-plan.json`: 80 projects, 294 `work_package` nodes,
3,155 typed `needs` edges) and the committed issue registry (`docs/design/data/issues.json`:
1,934 issues, 1,821 `unit`). Full machine report:
`docs/evidence/architecture/wp-backfill-2026-12-26.json`; tool: `scripts/ci/wp_backfill.py`;
harness: `scripts/ci/tests/wp_backfill.sh`.

## Honest numbers (committed plan + registry)

| Measure | Value |
|---|---:|
| Projects / A3 work packages / typed needs edges | 80 / 294 / 3,155 |
| A3 work packages with an anchor issue | **0** |
| A3 work packages needing a new anchor issue | **294** |
| Unit issues | 1,821 |
| Unit issues matched to a project | 1,275 (`project_label` 1,129, `project_label_specific` 128, `title_prefix` 5, `closes_pr_evidence` 13) |
| Unit issues ambiguous at project level | 21 (`multiple_project_labels` 20, `pr_projects_disagree` 1) |
| Unit issues unmatched (no project signal) | 525 |
| Unit issues matched to an A3 work package | **0** |
| Unit issues with a stale `wp:` label (pre-A3 node) | 2 (`#3` 9 labels, `#3818` 1 label) |
| Linked PRs in the registry | 1,597 |
| PRs matched to a project / ambiguous / unmatched | 1,002 / 36 / 559 |
| PRs matched to an A3 work package | **0** |

All 294 A3 work packages need a new anchor issue: no existing unit issue carries an A3
`wp:<uuid>` label, a full A3 work-package UUID, a unique A3 output/work-package topic reference,
or a `Closes #n`/PR chain that resolves to one A3 work package. The two issues that do carry
`wp:` labels (`#3` with 9, `#3818` with 1) name nodes of the pre-A3 snapshot (the live
design-pack-data snapshot still carries 83 projects / 18 tranches / 54 work packages); those
labels are reported `stale_wp_label` and were not re-pointed or fabricated.

Distribution of the 294 needed anchor issues by tranche:
T0 56, T1 29, T2 25, T3 19, T4 47, T5 28, T6 27, T7 11, T8 13, T9 15, T10 8, T11 10, T12 3,
T13 3.

## Live GitHub check (open gh issues and PRs)

`python3 -I scripts/ci/wp_backfill.py --plan docs/plans/architecture/a3-remediation-plan.json
--issues docs/design/data/issues.json --gh-live` at 2026-12-26 (live state moves; this is a
timestamped observation, not part of the committed report digest):

- 1,828 unit issues: 1,282 matched to a project, 22 ambiguous, 524 unmatched, 0 matched to an
  A3 work package.
- 1,894 PRs (open + merged/closed): 999 matched to a project, 39 ambiguous, 856 unmatched,
  0 matched to an A3 work package.
- Dry-run apply set: **0 planned** (0 protected candidates, 18 closed issues would have needed a
  project label but are excluded by the open-issue-only policy; 0 open eligible candidates).

## What was applied

**Nothing.** The dry-run shows no clean unambiguous open set: 0 issues match an A3 work package
(so no `wp:<uuid>` label can be applied), and the 18 issues that would receive a project label
are all closed. Per the unit rule, GitHub labels were not mutated; no issue body was rewritten;
`#3` and `#3818` (stale pre-A3 `wp:` labels, both closed) were not touched.

## What remains

1. Create the 294 work-package anchor issues (one per A3 `work_package`, labelled
   `work-package` + `wp:<uuid>` + project key, per ADR 0043) — out of scope here.
2. Resolve the 21 ambiguous project labels and 525 unmatched unit issues by human/PMO decision
   or by adding the missing project evidence; the tool will pick them up on a re-run.
3. The live design-pack-data snapshot still lags the A3 plan (54 vs 294 work packages until A4
   records the re-baseline); until then `wp:<uuid>` labels naming A3 nodes would not resolve in
   the hierarchy gate. Apply must therefore wait for A4 and the anchor issues.
4. Re-run the report after any A4 record change; the committed report is a dated snapshot and
   the harness checks its internal accounting invariants (and exact-digest equality while the
   registry digest still matches).

## Reproduce

```bash
python3 -I scripts/ci/wp_backfill.py \
  --plan docs/plans/architecture/a3-remediation-plan.json \
  --issues docs/design/data/issues.json \
  --report-check docs/evidence/architecture/wp-backfill-2026-12-26.json
bash scripts/ci/tests/wp_backfill.sh all
```
