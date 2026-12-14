# Wave 4 — the evaluation floor acts on its cases, runs and benchmarks — unit #2392 evidence

Head of record: `issue/2392-eval-actions@3a041b2f9e`. Baseline `origin/main@9958b1a922`
(merge-base; the file was spliced onto the pre-edit text, not reformatted — diff +341/−4,
confined to the five `/evals*` routes). Scenario ids `W4.1`–`W4.4` in the unit issue. Parity:
`apps/walk/src/destinations/{evals,benchmarks}.js`.

## The gap, measured

The five evaluation routes carried no action surface: an eval could not be created, cases could
not be read or edited, runs could not start or be regraded, and a benchmark run could not be
compared or promoted — all console-only. Two reads the parity detail needs were absent
(`eval_cases.list` on the detail route, `evals.get` on the tab route).

## The change

- **`data/screens.json`** — `/evals` `evals.create` and `row_route`; `/evals/:eval_id` its eight
  ordered actions (retire destructive), the `eval_cases.list` read at index 1, and the case row
  actions; `/evals/:eval_id/:tab` its ten actions, `evals.get` at read index 2, `eval_cases.list`
  at index 3, the four `eval_runs` row actions and the case row actions; `/evals/benchmarks`
  `benchmark_runs.start` and `row_route`; `/evals/benchmarks/run/:run_id` compare/trend/promote/
  cancel. The `evals.get` column `version` corrected to `current_version_id` (the field the
  record and the prefills actually carry).
- **`tests/wave4_catalog.rs`** — two tests pinning the surfaces and read indexes (W4.1).
- **`e2e/wave4.spec.ts`** — W4.2–W4.4; `playwright.config.ts`'s interaction regex includes
  `wave4`.

## Verification

Head measured: `3a041b2f9e`. Run
[49235041483](https://github.com/nonagenticai/conveyor/actions/runs/49235041483)
(`bevy.yml`, `e2e_profile=full`, `e2e_project=interaction`, `e2e_grep=@verify=W4`):
**native success (67 s) · wasm success (7.5 m) · e2e success — 3 passed (5.5 m).**

| Scenario | Result |
|---|---|
| W4.1 | PASS — `wave4_catalog::the_wave4_eval_surfaces_parse_in_order` and `the_wave4_benchmark_surfaces_parse`; coverage `routes 71 · actions 931 · gaps 0` |
| W4.2 | PASS 3.7 m — Delete on the case row: no-approval submit refused in the shell's sentence with no invocation; with `apr-1` the invocation carries `id "case-1"`, `version_id "v-3"` (row prefills), the id at the body's top level, and **no** `If-Match` |
| W4.3 | PASS 1.3 m — with `evals.retire` ungranted, exactly the seven granted controls draw and nothing is issued against the retire |
| W4.4 | PASS 24.6 s — signed out, `/evals` draws the demo label, no action control, zero `/api` |

## The audit refused the first head (recorded, not hidden)

`validator-deep` refused `2c4a33afd2` and was right: the case row actions declared
`if_match_key: "version"` because the wave was drafted from the inventory's assumption, but
`CaseView` (`crates/actions/src/eval/mod.rs`) carries no version — the field could never fire,
and W4.2 passed only because its mock fabricated one. The same audit caught a wholesale
reformat of six unrelated routes from a JSON round-trip. Both fixed at `3a041b2f9e`; the issue's
W4.2 scenario was corrected (the delete's precondition is the row's `version_id`, prefilled, and
no `If-Match` is sent), and a fresh audit returned YES on the corrected head. If-Match remains
delivered and live-proven on `tool_bindings.*` (wave 3, #2391).

## Not this unit

- A draft eval (`current_version_id: null`) resolves `eval_cases.list` with `version_id: null`;
  the parity client shows an empty state. Recorded as an open question on #2392 for a follow-up
  unit (the fix is a shared null-input rule, not data).
- `eval_signoffs.decide` without a bindable signoff row stays console-only (as filed).
