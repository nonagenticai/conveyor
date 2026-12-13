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

Head measured: `PENDING` (filled at the PR head). The official e2e verdict is the `bevy.yml`
interaction dispatch on the branch (`e2e_project=interaction`, `e2e_grep` = the W1 ids); the push
run's native/wasm/smoke jobs and `preflight.yml` are the compile half.

| Scenario | Result |
|---|---|
| W1.1 | the tagged integration test `crates/walk-game/tests/wave1_catalog.rs` in the native job; `python3 scripts/build-walk-coverage.py --check --game` reports routes 68, actions 916, gaps 0 |
| W1.2 | `wave1.spec.ts` — models.validate submits with the route's `model_id` |
| W1.3 | `wave1.spec.ts` — model_views.generate submits the clicked view row's `id` as `view_id` |
| W1.4 | `wave1.spec.ts` — the ungranted models.publish draws no control and issues no request |
| W1.5 | `wave1.spec.ts` — the signed-out demo draws none of the seven controls, zero `/api` requests |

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
