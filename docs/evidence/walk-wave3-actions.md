# Wave 3 — the organisation and tools floors, and a versioned row action — unit #2391 evidence

Head of record: `issue/2391-org-tools-actions@9266745a8d`. Baseline `origin/main@0e64230ebc`
(2026-12-13). Scenario ids: `W3.1`–`W3.4` in the unit issue. Parity reference:
`apps/walk/src/destinations/{organisation,org-chart,seat,raci,tools}.js`.

## The gap, measured

Wave 2 gave every destination a screen-level action row. Two shapes were still missing: a row
action that carries the row's **held version** (so a stale edit is refused by the server instead
of overwriting someone else's change), and the **destructive confirmation gate** on the action
form (the one the write form already had). Without them the parity controls for
`tool_bindings.update|retire` and `raci.revoke` could not be ported, and the twelve `/tools`
controls had no surface at all.

## The change

- **`destinations/screens.rs`** — `RowActionSpec` gained `if_match_key: Option<String>` and
  `prefill_from_row: Vec<(String, String)>` (serde defaults, so wave 1/2 data parses unchanged).
- **`data/screens.json`** — `/organisation` 3 screen actions; `/organisation/raci` `raci.assign`
  plus the `raci.revoke` row action on `if_match_key: "version"`; `/tools` 12 screen actions and
  the `tool_bindings.update|retire` row actions (versioned; `update` prefills
  `effect_ceiling`/`credential_alias` from its row).
- **`destinations/state.rs`** — `row_action_open` resolves the row, the `If-Match` value and the
  extra prefill; `action_submit` strips `approval_id` out of the input and **refuses a destructive
  submit with no approval id** in the shell's own words, before any request; `action_open_spec`
  marks a form destructive from the spec or the describe's effect.
- **`destinations/screen.rs`** — the open form appends the approval-id field when destructive;
  `dest.action.close` closes it; row-action keys are the **drawn** cell ordinal (the callback
  keeps the spec's own index).
- **`tests/wave3_catalog.rs`** — the catalog parse tests (W3.2).
- **`e2e/wave3.spec.ts`** — W3.3/W3.4; `playwright.config.ts`'s interaction regex includes
  `wave3`.

## Verification

Head measured: `9266745a8d`. Run
[49148172912](https://github.com/nonagenticai/conveyor/actions/runs/49148172912)
(`bevy.yml`, `e2e_profile=full`, `e2e_project=interaction`, `e2e_grep=@verify=W3`):
**native success (78 s) · wasm success (7.1 m) · e2e success — 2 passed (5.7 m).**

| Scenario | Result |
|---|---|
| W3.1 | PASS — the schema carries the version slot (`RowActionSpec.if_match_key`); the live proof is W3.3's asserted `If-Match: 4` header |
| W3.2 | PASS — `wave3_catalog::the_wave3_organisation_action_surface_and_raci_revoke_parse_in_order` and `the_wave3_tools_actions_and_bindings_row_actions_parse_in_order`; coverage `routes 71 · actions 925 · gaps 0` |
| W3.3 | PASS 4.3 m — the retire control opens from the binding row; a submit with no approval id shows the shell's sentence and sends **no** invocation; with `apr-1` the invocation carries `If-Match: 4` and the id at the body's top level, absent from `input` |
| W3.4 | PASS 1.3 m — with `approval_policies.set` ungranted, `/organisation` draws no control for it and issues no describe or invocation |

## Defects the instrument caught (recorded, not hidden)

The unit's acceptance was red three times before green; each red was a real defect in the
instrument, fixed on the branch:

| Run | Red | Cause | Fix |
|---|---|---|---|
| [49132125875](https://github.com/nonagenticai/conveyor/actions/runs/49132125875) | W3.3 timed out | a row-action cell keyed by its **pre-filter** catalog index; on `/tools` the ungranted `tool_bindings.update` (index 0) shifted Retire to `dest.row.1.1.0…`, so the contract key never appeared | key by drawn ordinal, callback keeps the spec index (`084e5b5045`) |
| [49141073578](https://github.com/nonagenticai/conveyor/actions/runs/49141073578) | W3.3 timed out | the spec asserted the Rust constant's *name* (`APPROVAL_REQUIRED`); the player's copy is `shell.js`'s verbatim sentence | assert the sentence exactly (`4435b310ec`) |
| [49145722378](https://github.com/nonagenticai/conveyor/actions/runs/49145722378) | W3.3 `ReferenceError: bodyOf` | Playwright transpiles without type-checking; the helper was called but never defined | define it; the spec now type-checks with `tsc --noEmit` (`9266745a8d`) |

Regression note: every green run also executed W3.4 and, on the first fix run, JOBS.2–JOBS.6; no
regression was observed in either.

## Not this unit

- The missing catalogue reads (`approval_policies` on `/organisation`, the `tool_calls.list`
  ledger on `/tools`) — their own unit.
- A CI type-check for `crates/walk-game/e2e` (Playwright does not type-check; `tsc --noEmit`
  before a dispatch is the current guard) — an observation for the CI owner, not a schema change.
