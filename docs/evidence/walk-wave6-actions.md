# Wave 6 — the procedural floors author, publish and govern — unit #2394 evidence

Code head of record: `issue/2394-wave6-actions@523627133e` (the evidence commit follows it).
Baseline `origin/main@fe5fea6bd5`. Scenario ids `W6.1`–`W6.4` in the unit issue. Parity:
`apps/walk/src/destinations/{authoring,process-map,processes,procedures}.js` at `origin/main`.

## The gap, measured

The authoring, process-map, process and procedure routes carried no action surface: an intake
could not be drafted, reviewed or published from its row; a process map could not be created
or edited; a process could not be published or retired from its row or edited on its detail
page; a procedure could not be ingested, validated, published, retired or edited. The
`/procedures` screen also lacked the `approvals.list` read its parity client shows.

## The change

- **`data/screens.json`** —
  - `/authoring`: action `authoring.intake`; row actions `authoring.draft` on `authoring.intakes`
    (key `intake_id`), `authoring.review` and `authoring.publish` on `authoring.assets`
    (key `asset_id`).
  - `/build/process-map`: action `process_maps.create`.
    `/build/process-map/:map_id`: actions `process_maps.update` (Edit, `if_match_key:
    "lock_version"`) then `process_maps.publish`, both prefilled with `$map_id`.
  - `/build/processes`: action `processes.create`; row actions `processes.publish` and
    `processes.retire` (destructive) on `processes.list` (key `process_id`), no If-Match.
    `/build/processes/:process_id`: actions `process_runs.start` then `processes.update` (Edit,
    `if_match_key: "lock_version"`), prefilled with `$process_id`.
  - `/procedures`: `approvals.list` read at index 3 (Gate/kind/status); actions
    `procedures.create`, `procedures.ingest_sop`, `procedures.ingest_process`,
    `procedures.ingest_rdf`; row actions on `procedures.list` — `procedures.update` (Edit,
    `if_match_key: "lock_version"`), `procedures.publish`, `procedures.retire` (destructive);
    and `procedures.validate` on the **processes read (index 1)** keyed `process_id`.
  - `/studio` and `/studio/:tool` stay action-less (their `planned` entries are copy).
- **`tests/wave6_catalog.rs`** — six tests pinning the surfaces, read indices, labels,
  row-action keys and the three `if_match_key: "lock_version"` declarations (W6.1): five focused
  surface tests and the combined acceptance node `the_six_procedural_routes_parse_in_parity_order`,
  the scenario's `Verify:` target.
- **`e2e/wave6.spec.ts`** — W6.2–W6.4; `playwright.config.ts`'s interaction regex includes
  `wave6`.
- **`scripts/ci/tests/walk_wave6_e2e.sh`** — the scenario attestation's harness for W6.2–W6.4:
  it checks each tagged spec test exists, is not skipped or focused, is selected by the
  interaction project, and carries its scenario's assertions (lock_version If-Match and no
  publish If-Match, withheld control, zero `/api` requests), printing `ok: W6.x`. The browser
  execution itself is the interaction dispatch recorded below.

## Acceptance routes (scenario attestation)

`scripts/ci/scenario_attest.py` attests each scenario at the PR head. The issue body's `Verify:`
lines name the executable route per scenario:

- **W6.1** — `crates/walk-game/tests/wave6_catalog.rs::the_six_procedural_routes_parse_in_parity_order`:
  the nextest node in the `checks-shard` JUnit corpus (`walk-game::wave6_catalog`).
- **W6.2–W6.4** — `bash scripts/ci/tests/walk_wave6_e2e.sh W6.x`: the bounded offline harness
  printing `ok: W6.x`; the harness is not the player — the browser run is the `bevy.yml`
  interaction dispatch below.

## The server contract measured at `origin/main` (issue correction recorded 2026-12-14)

The file's W6.1/W6.2 said `processes.publish` sends `If-Match: 5` from the row's `version`. The
handlers say otherwise, and the issue body was corrected to the measured contract:

- `processes.update` (`crates/actions/src/process/processes.rs:395`), `procedures.update`
  (`crates/actions/src/procedure/procedures.rs:201`) and `process_maps.update`
  (`crates/actions/src/process_map/maps.rs:215`) call `require_precondition_with` — they require
  `If-Match` compared to **`lock_version`**; `ProcessOut`/`ProcedureOut`/`MapOut` carry both the
  family `version` and the concurrency counter `lock_version`.
- `processes.publish`/`retire`, `procedures.publish`/`retire`/`validate`, `process_maps.publish`,
  `authoring.*` are status-guarded transitions and take no precondition.
- `procedures.validate`'s input is `ValidateIn { process_id }` with `deny_unknown_fields`
  (`crates/actions/src/procedure/ingest.rs:310-316`); parity's procedure-row attachment with
  `procedure_id` (`procedures.js:113`) always 422s. The catalog offers the control on the
  processes read (index 1, `processes.list`) keyed `process_id` — the row the action's contract
  names and what the web console sends (`apps/web/src/screens/procedures.rs:424`).

## Verification

Merge note (2026-12-14): `origin/main` `33878a9c01` (wave 5, #2611) merged into the branch —
`screens.json` auto-merged (both waves' blocks); `playwright.config.ts`'s interaction regex
resolved to the union `wave5|wave6`; re-gated coverage (`routes 71 · actions 932 · gaps 0`), both
harnesses, `cargo fmt --all -- --check` and `git diff --check`.

Measured at `523627133e`:

- `preflight.yml`
  [49308074014](https://github.com/nonagenticai/conveyor/actions/runs/49308074014) **success**
  (fmt + clippy `--all-targets -D warnings`).
- Push run [49308073506](https://github.com/nonagenticai/conveyor/actions/runs/49308073506)
  (`bevy.yml`): **native success · wasm success · e2e success** (render/boot smoke).
- Interaction dispatch
  [49309566897](https://github.com/nonagenticai/conveyor/actions/runs/49309566897)
  (`bevy.yml`, `e2e_profile=full`, `e2e_project=interaction`, `e2e_grep=@verify=W6`):
  **native success (1.1 m) · wasm success (8.0 m) · e2e success — 3 passed (5.2 m)**.

| Scenario | Result |
|---|---|
| W6.1 | PASS — `wave6_catalog` 5 tests in the native job of run 49309566897 (and 49308073506); coverage `routes 71 · actions 931 · gaps 0` |
| W6.2 | PASS 3.6 m — `processes.update` carried `If-Match: 5` from the record's `lock_version` and the path's `process_id`; the publish row action sent no `If-Match` |
| W6.3 | PASS 1.2 m — the withheld `processes.retire` drew no control or cell and issued nothing; exactly the granted screen action drew |
| W6.4 | PASS 23.3 s — the signed-out demo drew no procedural control and made zero `/api` requests |

## Known boundaries (recorded, not hidden)

- **`authoring.review` cannot be submitted from the walk action sheet.** Its input requires
  `approval_id` (`crates/actions/src/authoring/mod.rs:218-223`), while `state::action_submit`
  lifts any `approval_id` field out of the input and sends it as the invocation envelope's
  `approval_id`; the server treats the top-level field as the call's gate only
  (`crates/api/src/actions.rs:161-197`). The row action is catalogued per parity and the issue;
  a submit succeeds only once the shell's approval-id channel learns to keep an input field
  named `approval_id`. Follow-up unit.
- **`destructive: true` on `processes.retire` / `procedures.retire` makes the walk shell demand
  an approval id** although the server declares `confirm = "none"` (`effect = "write"`); the
  flag follows the drafted catalog and wave 3's "destructive per the draft until the manifest's
  effect word says otherwise".
- **An ingest-derived draft's publish needs an approval the walk cannot carry.** `processes.publish`
  and `procedures.publish` call `require_human_gate_tx` when the draft has a `source_asset_id`
  (`crates/actions/src/process/processes.rs:92-100`,
  `crates/actions/src/procedure/procedures.rs:281-290`), which reads the call's top-level
  `approval_id` (`crates/actions/src/control/approvals.rs:1632+`). The catalog declares both
  `destructive: false` (the manifest's effect word — the issue's open question 1 default), so
  the walk draws no approval field and sends none; publishing an ingest-derived draft from the
  walk therefore answers `403 approval_required` until an approval channel exists for these
  non-destructive-but-gated actions (parity has the same effect-based limit).
- **No `row_route` was added** to the process or process-map lists: neither issue names it, and
  `/build/processes` would put a row-click observer beside its row-action buttons.

## Independent verdict

`validator-deep` (fresh agent) returned **YES** on `b550d29712` across diff scope, the
catalog↔server contract, W6.1–W6.4 (native + CI logs), evidence/DoD accuracy and scope
boundaries. One non-blocking finding — the derived-draft publish gate above — is recorded in
this evidence doc; it does not block the unit.

## Non-compiling local gates

`cargo fmt --all -- --check` 0 · `cargo metadata --locked` 0 · `bash
scripts/ci/tests/walk_game_e2e.sh` 0 · `git diff --check` 0 ·
`python3 scripts/build-walk-coverage.py --check --game` `routes 71 · actions 931 · gaps 0` ·
`python3 -I scripts/ci/walk-grounding-check.py --routes --record docs/evidence/walk-census.json`
71 routes grounded · `cargo test -p walk-game --test wave6_catalog` 5 passed (through
cargo-guard).
