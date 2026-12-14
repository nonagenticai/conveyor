# The design room's action surface — unit #2381 evidence

Head of record: `issue/2381-wave1-catalog`. Baseline `origin/main@90532f9dfc` (2026-12-12).
Scenario ids: `W1.1`–`W1.5` in the unit issue.

## The defect, measured

The six governance/design routes carried one primary write or none (`ScreenSpec.write`) while the
parity client (`apps/walk/src/destinations/{architecture,adm,models,requirements}.js`) offers
sixteen controls plus the per-view generate row action: the design workflow — advance a phase,
validate a model, record a review — was unreachable from the game's design room.

## The change

- **`data/screens.json`** — the six routes declare their parity actions in the schema's order,
  additively (the #2352 Jobs precedent: the write form and the action row coexist):
  - `/design/adm` — the seven architecture controls: advance, artefact, contract, review, board,
    maturity, tailor.
  - `/design/models` — `models.create`, `models.import_xmi` (empty prefill).
  - `/design/models/:model_id` — `models.update`, `models.validate`, `models.publish`, each
    prefilled with the route's `$model_id`; the `model_views.list` read carries the row action
    `model_views.generate` (`field = id`, `key = view_id`).
  - `/design/requirements` — `requirements.create`.
  - `/design/requirements/:id` — `requirements.update`, `requirements.transition`,
    `requirements.compare`, each prefilled with the route's `$id`.
  - `/architecture` — no action: the parity client is read-only there (every `ctx.hasAction`
    gates a read), and the catalog must not invent a control.
- **`screens.rs` / `state.rs`** — the precondition channel the schema already names:
  `RowActionSpec` gains `if_match_key`; `ActionFormState` carries the resolved `if_match`; a
  screen action resolves the held version from the read row the action is about, a row action
  from the clicked row, and `action_submit` sends it as the invocation's `If-Match`. The
  version-guarded actions (`models.update/publish`, `requirements.update`,
  `model_views.generate`) declare `"if_match_key": "version"`; `models.validate`,
  `requirements.transition` and `requirements.compare` are not gated and declare none.
  Without this, those four actions were catalogued but would answer `412` live.
- **`tests/wave1_catalog.rs`** — `@verify=W1.1`, the native catalog contract: routes load, order
  and labels match parity, the detail routes' prefills are present, the row action sits on the
  views read with its field/key and version channel, the version-guarded actions declare their
  `if_match_key`, and `/architecture` carries none.
- **`e2e/wave1.spec.ts`** — `@verify=W1.2`–`W1.5`: the detail route's control carries its model
  id, the row action carries the clicked view row's id, an ungranted design action draws nothing
  and issues nothing, and the signed-out demo draws no design control and makes no `/api` request.
- **`e2e/playwright.config.ts`** — the interaction project's match gains `wave1`.

## Verification

Head measured: `e36a9d8d22`. Runs at that head: `preflight.yml`
[49075379941](https://github.com/nonagenticai/conveyor/actions/runs/49075379941) **success**; the
push run [49075379652](https://github.com/nonagenticai/conveyor/actions/runs/49075379652)
(`bevy.yml`, paths-filtered) **native success · wasm success · e2e (render/boot smoke) success**;
the interaction dispatch
[49075393030](https://github.com/nonagenticai/conveyor/actions/runs/49075393030)
(`e2e_profile=full`, `e2e_project=interaction`, `e2e_grep=@verify=W1\.`) ran exactly the four W1
specs — **4 passed (9.6 min)**.

| Scenario | Result |
|---|---|
| W1.1 | PASS — the tagged native test `crates/walk-game/tests/wave1_catalog.rs` in the native job; `python3 scripts/build-walk-coverage.py --check --game` reports routes 68, actions 916, gaps 0 |
| W1.2 | PASS 3.5 min — models.validate described under its own name, submits the route's `model_id`, no precondition sent |
| W1.3 | PASS 3.6 min — the clicked view row's id rides as `view_id`, its held version as `If-Match: 7` |
| W1.4 | PASS 1.8 min — on `/design/adm` without `architecture.profile_tailor`, no control is drawn and no describe/invoke names it |
| W1.5 | PASS 33.5s — the signed-out demo draws none of the seven controls and makes zero `/api` requests |

Non-compiling local gates: `cargo fmt --all -- --check` 0 · `cargo metadata --locked` 0 ·
`bash scripts/ci/tests/walk_game_e2e.sh` 0 · `git diff --check` 0 · coverage instrument 0 gaps.

## Known boundary, recorded not hidden

- The version-guarded actions now send `If-Match` resolved from the record's held version (the
  read row for a screen action, the clicked row for a row action), matching the parity client's
  `ifMatch`. The e2e answers `200` to every invocation and asserts the `If-Match` header the
  client sends (W1.3 requires the clicked view's version; W1.2 asserts validation sends none), so
  the version channel is proved without a live server.
- The detail routes keep their existing `write` (Edit) and add their ordered actions, exactly as
  `/jobs` did in #2352; the renderer draws both the write form and the action row.

## Deployed receipt (post-merge, not an acceptance id)

After the image publishes: signed in on `game.nonagentic.ai`, `/design/adm` draws the seven
controls, `/design/models/m-1` draws Validate/Publish with the model prefilled, the views table
draws Generate per row, and signed out the room draws no design control with no `/api` traffic.
