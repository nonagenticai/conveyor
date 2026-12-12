# The Jobs action surface — unit #2352 evidence

Head of record: `issue/2352-jobs-actions`. Baseline `origin/main@b7b66ef1ef` (2026-12-12).
Scenario ids: `JOBS.1`–`JOBS.6` in the unit issue.

## The defect, measured

A destination carried one write (`ScreenSpec.write`) and a console over the manifest: `/jobs`
could publish a release and nothing else, while the parity client (`apps/walk/src/destinations/
jobs.js`) runs the whole workflow — publish, create a binding, and start a run from the binding's
own row.

## The change

- **`screens.rs`** — `ScreenSpec.actions: Vec<ActionSpec>` (in catalog order) and
  `ReadSpec.row_actions: Vec<RowActionSpec>`; `ActionSpec` (already the board's type) gained the
  resolved `input`; `RowActionSpec { action, label, field, key, input, destructive }` binds a row
  field to an input key. Native test `the_jobs_actions_parse_in_order`.
- **`state.rs`** — `ActionFormState`, `action_open`/`action_submit`/`action_state`/`action_close`
  and `row_action_open`: the prefill resolves against the screen's read outputs exactly as a read
  input does; live gates on `runtime::granted` and describes asynchronously; the demo answers from
  its store; `snapshot()` publishes `action: {action, state, outcome}`.
- **`screen.rs`** — the ordered action row (`dest.action.<slug>`), the open action's form
  (fields from describe, the resolved prefill **seeded** so a required id the player never types
  validates), and the per-read row-action cells (`dest.row.<read>.<cell>.<row>.<slug>`).
- **`table.rs`** — the optional row-action cell: one control per entry per row, activating a
  callback with `(row_index, action_index)`.
- **`plugin.rs`** — the action form's submit is consumed and routed to `state::action_submit`.
- **`data/screens.json`** — `/jobs` declares Publish release then Create binding, and the
  bindings read carries the per-binding Start run.
- **`e2e/playwright.config.ts`** — the interaction project's match now includes `jobs`.

## Verification

Head measured: `b8ab210f44`. Run [48969243570](https://github.com/nonagenticai/conveyor/actions/runs/48969243570)
(`bevy.yml`, `e2e_profile=full`, `e2e_project=interaction`, `e2e_grep=@verify=(JOBS|DEMO|GATE|TENANT)`):
jobs **native success · wasm success · e2e success** — 20 passed (58.8 min).

| Scenario | Result |
|---|---|
| JOBS.1 | PASS — the tagged integration test `crates/walk-game/tests/jobs_actions.rs` in the native job; the coverage instrument reports 0 gaps |
| JOBS.2 | PASS 2.2 min — the granted action draws; the ungranted screen action and the ungranted row action (`runs.create`) draw none and issue no request |
| JOBS.3 | PASS 6.2 min — the form describes and the invocation carries the catalogue row's `job_id` |
| JOBS.4 | PASS 5.0 min — each binding row draws Start run; the second row's invocation carries `binding-b` |
| JOBS.5 | PASS 2.4 min — Publish release left of Create binding, both above the row action |
| JOBS.2/5 | the row action is grant-filtered like a screen action (`action_available`), and the table header reserves the action column |
| JOBS.6 | PASS 3.8 min — signed out the demo publishes in memory (one new row) with zero `/api` |

Regression set at the same head: DEMO.1–DEMO.6, GATE.1–GATE.6 and TENANT.1–TENANT.3 all PASS.

Non-compiling local gates: `cargo fmt --all -- --check` 0 · `cargo metadata --locked` 0 ·
`python3 scripts/build-walk-coverage.py --check --game` 0 (routes 67, actions 878, gaps 0).

## Defects the loop caught before the PR

0. The final audit returned NO on the grant gate: row actions were never filtered by the manifest,
   so an ungranted Start run drew a button whose click no-oped; the fix filters the cells exactly
   as the screen actions are filtered (JOBS.2 now asserts it). The same review caught the form's
   missing close control, the table header not reserving the action column, and `spawn_actions`
   not running when only a row-opened form existed.
1. `ActionSpec` already existed for board actions — the schema reuses it (no duplicate type).
2. `shell/lab.rs`'s `TableSpec` literal missed the two new fields (wasm E0063).
3. A clippy `question_mark` suggest in the prefill resolver.
4. `spawn_actions` returned before drawing the open form when the screen had no screen-level
   actions — a row-opened action drew no form.
5. The action form's resolved prefill was merged only at submit, so a required row id failed the
   widget's validation and the form never submitted; the prefill now seeds the fields.
6. The e2e row keys are five segments (read, cell, row, slug) and JOBS.2/JOBS.5 needed a catalogue
   row for the dependent bindings read to resolve; the screen-action order is horizontal.

## Deployed receipt (post-merge, not an acceptance id)

After the image publishes: signed in as a tenant on `game.nonagentic.ai`, `/jobs` draws Publish
release, Create binding and a per-binding Start run; signed out, the demo's publish still
round-trips in memory with no `/api` traffic.
