# Wave 8 — the execution and settings floors act on their records — unit #2396 evidence

Code head of record: `issue/2396-wave8-actions@685bd1f872` (the renderer fix `39373fede7` and
the contract corrections `9da5abaff2`, refreshed evidence `b7e66007d8`; earlier lane commits
that repaired the then-red main ledgers were superseded when main's own green ledger was merged
through `origin/main@5a1b6912f2`; the final lane diff is 7 files). Baseline
`origin/main@08a4d91c1a`. Scenario ids `W8.1`–`W8.4` in the unit issue. Parity:
`apps/walk/src/destinations/{execution,meetings,runs,approvals,settings,programme,validation,platform,search}.js`
at `origin/main`.

## The gap, measured

The execution, meetings, runs, approvals and settings routes carried reads and a single
`write` only. A run could not be stopped or nudged from `/execution`, nor cancelled from its
queue row; a meeting could not be opened, closed or given a position from its detail; an
approval could not be requested or decided from its row; the sole-holder waiver had no control;
and the settings admin/members/roles/services controls (audit log, licence, billing summaries,
invites, member role/remove, role policy, service endpoints and their test) were absent.

## The change

- **`data/screens.json`** — 19 screen actions and 6 row actions across the wave's 13 routes,
  none of them destructive:
  - `/execution`: adds the `presence.list` read at index 3 (Agent/Run/Card/Executor/Status/
    Working/Started/Lease until); actions `runs.cancel` "Stop run" (input
    `{"id": "@0:/items/0/id"}`) and `runs.nudge` "Nudge run" (input
    `{"run_id": "@0:/items/0/id"}`).
  - `/meetings/:id`: actions `meetings.open` "Open meeting", `meetings.close` "Close meeting"
    and `meetings.position` "Record position", all prefilled with `{"meeting_id": "$id"}`; the
    existing write `meetings.open` stays. `/meetings` stays action-less.
  - `/runs`: row action `runs.cancel` "Cancel run" on `runs.list`, field `id`, key `id`,
    input `{}`, no `if_match_key`.
  - `/approvals`: action `approvals.request` "Request an approval"; row actions on
    `approvals.list` — `approvals.decide` "Approve" (`decision: "approve"`) and "Reject"
    (`decision: "reject"`), field `id`, key `approval_id`; and on `approval_policies.list` —
    `approval_policies.set` "Record the sole-holder waiver", field `action`, key `action`,
    input `{"approval": "required", "self_approval": "allowed"}`. The existing write
    `approvals.decide` stays.
  - `/settings/admin`: actions `tenants.update_settings` "Update settings" (input
    `{"settings": "@0:/settings"}`, `if_match_key: "version"`), `audit.list` "Audit log",
    `licences.get` "Licence", `billing.summary` "Billing summary", `billing.rollup` "Billing
    rollup"; the existing write stays.
  - `/settings/members`: actions `invites.create` "Invite a member", `invites.list`
    "Invitations", `invites.revoke` "Revoke an invitation"; row actions on `members.list` —
    `members.set_role` "Change role" (field `user_id`, key `user_id`, `if_match_key:
    "version"`, `prefill_from_row: [["role", "role"]]`) and `members.remove` "Remove" (field
    `user_id`, key `user_id`). The existing write `members.set_role` stays.
  - `/settings/roles`: actions `roles.policy_set` "Set the policy" and `roles.policy_reset`
    "Reset the policy"; the existing write stays.
  - `/settings/services`: actions `service_endpoint.set` "Register an endpoint",
    `service_endpoint.delete` "Remove the endpoint" and the `service_endpoint.test` "Test"
    probe; the probe is a screen action whose schema form collects `service` (the read's
    `{services: [...]}` wrapper cannot key a row action — see the boundaries); the existing
    write stays.
  - `/programme`, `/validation`, `/platform` and `/search` declare no actions.
- **`tests/wave8_catalog.rs`** — eight focused tests and the W8.1 acceptance node
  `the_execution_and_settings_surfaces_parse_in_parity_order`: the routes, read indices,
  labels, inputs, row-action keys, that no wave-8 action is destructive, and that only
  `tenants.update_settings` and `members.set_role` declare an `if_match_key` (`version`).
- **`e2e/wave8.spec.ts`** — W8.2–W8.4; `playwright.config.ts`'s interaction regex includes
  `wave8`.
- **`crates/walk-game/src/destinations/screen.rs`** — `prefill_initial` seeds a resolved
  non-string prefill as its JSON text (strings pass through, null seeds nothing), as the board
  sheet's row prefill already does; `/settings/admin`'s `tenants.update_settings` object prefill
  (`@0:/settings`) now fills the required Settings JSON editor (parity
  `JSON.stringify(tenant.settings)`), with a unit test.
- **`scripts/ci/tests/walk_wave8_e2e.sh`** — the scenario attestation's offline harness for
  W8.2–W8.4: each tagged spec test exists, is not skipped or focused, is selected by the
  interaction project, and carries its scenario's assertions (runs.cancel id, no If-Match and
  no approval id; withheld control; zero `/api` requests), printing `ok: W8.x`.

## Acceptance routes (scenario attestation)

- **W8.1** — `crates/walk-game/tests/wave8_catalog.rs::the_execution_and_settings_surfaces_parse_in_parity_order`:
  the nextest node in the `checks-shard` JUnit corpus (`walk-game::wave8_catalog`).
- **W8.2–W8.4** — `bash scripts/ci/tests/walk_wave8_e2e.sh W8.x`: the bounded offline harness
  printing `ok: W8.x`; the browser run is the `bevy.yml` interaction dispatch recorded below.

## The server contract measured at `origin/main` (issue correction recorded 2026-12-14)

The file's W8.1/W8.2 said `runs.cancel` sends `If-Match: 4` from the run row's `version`. The
handlers say otherwise, and the issue body was corrected to the measured contract:

- `runs.cancel`, `runs.nudge`, `approvals.decide`, `approvals.request`, `approval_policies.set`,
  `invites.*`, `members.remove`, `roles.policy_*`, `service_endpoint.*`, `meetings.close`,
  `meetings.position`, `meetings.open` and `runs.cancel` are state-guarded: none calls
  `require_precondition_with` (`crates/actions/src/control/runs.rs` and the family files), and
  only `tenants.update_settings` and `members.set_role` refuse without `ctx.version`. The
  wave's row actions therefore send no `If-Match`. (`meetings.open` forwards an *optional*
  `ctx.version` to `store::meetings::open_tx`; the catalog declares no `if_match_key` because
  the parity control sends none and the handler requires none.)
- **`tenants.update_settings`** (`crates/actions/src/handlers.rs:436`) and **`members.set_role`**
  (`handlers.rs:547`) require `If-Match`: both refuse with `precondition` when `ctx.version` is
  absent and compare it to the row's `version` (`TenantView.version`, `MemberView.version`). They
  are the only wave-8 catalog entries with `if_match_key: "version"`.
- `presence.list` returns `{long_running_after_s, items}` — a read, so it joins the `/execution`
  reads at index 3.
- `approval_policies.set`'s input is `{action, approval, self_approval}` (`approval` is
  `required|waived`, `self_approval` is `forbidden|allowed`); the waiver row action fixes
  `approval: "required", self_approval: "allowed"` and fills `action` from the row.
- `approvals.decide` takes `{approval_id, decision}`; the two row actions fill `approval_id`
  from the row's `id` and fix `decision` to `approve` / `reject`.
- `members.set_role` takes `{user_id, role}` and its row action fills both from the member row;
  `runs.cancel` takes `{id}`; `service_endpoint.test` takes `{service}`.
- **No wave-8 handler is destructive.** Every one declares `effect = "write"` (the probes
  `"read"`) with `confirm = "none"`; the manifest's `effect` decides the confirmation
  (`docs/design/GEMBA-WALK-ECS.md`: "the server's gate is the only gate") and parity derives
  destructive from `describe.effect === "destructive"` (`apps/walk/src/shell/shell.js`), false
  for all of them. The walk ORs the catalog `destructive` with the served effect
  (`crates/walk-game/src/destinations/state.rs`), so a catalog `true` here would demand an
  approval id the server ignores and the API parses as a uuid
  (`crates/api/src/actions.rs:parse_body`). The catalog marks none of the wave's entries
  destructive.
- `service_endpoint.list` outputs `{"services": [...]}` (`ServiceEndpointListOut`), while
  `screens::rows` unwraps only `items`, a bare array or a single object: the read renders the
  wrapper row, and a row action keyed off it finds no `service` and would sit dead. The probe
  is therefore catalogued as a screen action whose form collects `service`.

## Verification

Measured at the code heads through `685bd1f872`:

- `preflight.yml`
  [49591562238](https://github.com/nonagenticai/conveyor/actions/runs/49591562238)
  **success** at `433e966d3e` (fmt + clippy `--all-targets -D warnings`); earlier heads
  `df812ced92` (49560457860), `7aa9e6d5d2` (49544131846), `edc2ec2034` (49512302307) and
  `b7e66007d8` (49496328950) also passed.
- Push run (`bevy.yml`)
  [49496328513](https://github.com/nonagenticai/conveyor/actions/runs/49496328513) at
  `b7e66007d8`: **native success · wasm success · e2e success**.
- Interaction dispatch
  [49504439961](https://github.com/nonagenticai/conveyor/actions/runs/49504439961) at
  `0e255135ad` (`bevy.yml`, `e2e_profile=full`, `e2e_project=interaction`,
  `e2e_grep=@verify=W8`): **success**; the same dispatch on `b7e66007d8`
  ([49496379683](https://github.com/nonagenticai/conveyor/actions/runs/49496379683)) passed
  **3 scenarios in 7.8 m (W8.2 4.6 m, W8.3 2.4 m, W8.4 43.3 s)**.
- The PR's own run at the final head is the merge gate; at this writing no PR is open.

| Scenario | Result |
|---|---|
| W8.1 | PASS — `wave8_catalog` 9 tests in the native jobs of runs 49399821245, 49457906032 and 49496379683; coverage at the merged head `routes 75 · actions 1002 · gaps 0` |
| W8.2 | PASS — the `runs.cancel` row action sent the run row's `id`, drew no approval-id field and sent no `If-Match` and no `approval_id` |
| W8.3 | PASS — the withheld `invites.revoke` drew no control and issued nothing; exactly the granted screen actions drew |
| W8.4 | PASS — the signed-out demo drew no execution control and made zero `/api` requests |

## Known boundaries (recorded, not hidden)

- **Status gates are not expressible in the catalog.** Parity draws `meetings.open` only when
  the meeting is `scheduled`, `meetings.close` only when `live`, `approvals.decide` only on
  `pending` rows and the sole-holder waiver only when `self_approval !== "allowed"`. The screen
  schema has no row-state condition, so the controls draw on every row/route; the server's
  refusal (409/422) is shown verbatim. A status-gated action feature is its own unit.
- **Pre-existing `write` entries carry the destructive flag.** Earlier waves declared
  `destructive: true` on the legacy write of `/runs/:run_id` (`runs.cancel`), `/approvals`
  (`approvals.decide`), `/settings/admin` (`tenants.update_settings`), `/settings/members`
  (`members.set_role`), `/settings/roles` (`roles.policy_set`), `/settings/services`
  (`service_endpoint.set`) and `/settings/inference` (`approval_policies.set`), though each
  handler declares `effect = "write"`, `confirm = "none"`. This unit does not alter those
  entries and does not copy the flag into its new controls; a cleanup of the legacy writes is
  its own unit. (`approval_policies.set` gates only a `waived` approval or an `auto`
  approver server-side; the catalog's waiver input is `approval: "required", self_approval:
  "allowed"`, `approver_kind` defaulting to human, which is not gated.)
- **`/settings/services`' read renders its wrapper.** `service_endpoint.list` answers
  `{"services": [...]}` and the walk's row extractor has no wrapped-list selector (existing
  `screens::rows` behaviour), so the table shows one wrapper row and the existing `url` column
  does not match the view's `resolved_url`. The read predates this unit; the new Test probe
  is a screen action for that reason. A wrapped-list selector in the screen schema is its own
  unit.
- **`/execution`'s screen controls take the first row of `runs.list` (`@0:/items/0/id`), not a
  selected run.** The walk renderer draws screen actions off the first read row; parity's
  selected-run panel is approximated by the list's first row and the row action on `/runs`.
- **The meeting agenda-item actions remain out of scope.** `meetings.close_item` and
  `meetings.defer` address a nested item inside `meetings.get`'s `agenda` list the `@` pointer
  form cannot reach; they are their own unit (the issue's Out of scope).
- **`/platform` and `/search` stay dynamic consoles** (no parity openAction call sites), and the
  `/validation` GET read keeps its literal form (no named action to key rows on).
- **The settings read columns are unchanged.** `/settings/roles`' existing `roles.policy_get`
  columns (`role`, `scope`, `allowed`) read a `{scopes, roles, cells}` object as one row; that
  is the existing catalog shape and no part of this wave.

## Independent verdict

The first fresh `validator-deep` pass returned NO on the pre-correction head `f1542e78f3`
(two findings: the twelve destructive flags contradicted the handlers' `effect = "write"` and
the parity rule, and the `service_endpoint.test` row action was dead over the `{services}`
wrapper). Both were corrected at `9da5abaff2`. A fresh pass at `b7e66007d8` returned YES.
The wave-8 code is unchanged since that YES; main's green ledger was merged and the lane's
earlier ledger repairs were superseded. On the merged tree `verify-claims.py --check`
(3338 observations, all evidenced), `closure_reviews.sh` and `check-egress.py --check` pass;
the PR's CI run is the final gate at the PR head.

## Non-compiling local gates

`cargo fmt --all -- --check` 0 · `cargo metadata --locked` 0 · `bash
scripts/ci/tests/walk_game_e2e.sh` 0 · `bash scripts/ci/tests/walk_wave8_e2e.sh` 0 · `git diff
--check` 0 · `python3 scripts/build-walk-coverage.py --check --game` `routes 75 · actions 1002 ·
gaps 0` at the merged head · `python3 -I scripts/ci/walk-grounding-check.py --routes --record
docs/evidence/walk-census.json` 75 routes grounded · `bash scripts/ci/tests/walk_grounding.sh`
and `bash scripts/ci/tests/walk_coverage.sh` 0 · `python3 -I scripts/verify-claims.py --check`
and `bash scripts/ci/tests/closure_reviews.sh` 0 after the ledger repairs · `wave8_catalog` 9
passed in the native jobs of runs 49399821245, 49457906032 and 49496379683 (local compile
through cargo-guard not repeated after the merges; the GitHub preflight and native jobs are the
compile verdict).
