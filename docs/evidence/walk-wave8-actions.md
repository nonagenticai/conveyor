# Wave 8 — the execution and settings floors act on their records — unit #2396 evidence

Code head of record: `issue/2396-wave8-actions@622a06604c` (the evidence commit follows it).
Baseline `origin/main@08a4d91c1a`. Scenario ids `W8.1`–`W8.4` in the unit issue. Parity:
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

- **`data/screens.json`** — 18 screen actions and 7 row actions across the wave's 13 routes:
  - `/execution`: adds the `presence.list` read at index 3 (Agent/Run/Card/Executor/Status/
    Working/Started/Lease until); actions `runs.cancel` "Stop run" (destructive, input
    `{"id": "@0:/items/0/id"}`) and `runs.nudge` "Nudge run" (input
    `{"run_id": "@0:/items/0/id"}`).
  - `/meetings/:id`: actions `meetings.open` "Open meeting", `meetings.close` "Close meeting"
    (destructive) and `meetings.position` "Record position", all prefilled with
    `{"meeting_id": "$id"}`; the existing write `meetings.open` stays. `/meetings` stays
    action-less.
  - `/runs`: row action `runs.cancel` "Cancel run" (destructive) on `runs.list`, field `id`,
    key `id`, input `{}`, no `if_match_key`.
  - `/approvals`: action `approvals.request` "Request an approval"; row actions on
    `approvals.list` — `approvals.decide` "Approve" (`decision: "approve"`) and "Reject"
    (`decision: "reject"`), field `id`, key `approval_id`, destructive; and on
    `approval_policies.list` — `approval_policies.set` "Record the sole-holder waiver", field
    `action`, key `action`, input `{"approval": "required", "self_approval": "allowed"}`,
    destructive. The existing write `approvals.decide` stays.
  - `/settings/admin`: actions `tenants.update_settings` "Update settings" (input
    `{"settings": "@0:/settings"}`, `if_match_key: "version"`, destructive), `audit.list`
    "Audit log", `licences.get` "Licence", `billing.summary` "Billing summary", `billing.rollup`
    "Billing rollup"; the existing write stays.
  - `/settings/members`: actions `invites.create` "Invite a member", `invites.list`
    "Invitations", `invites.revoke` "Revoke an invitation" (destructive); row actions on
    `members.list` — `members.set_role` "Change role" (field `user_id`, key `user_id`,
    `if_match_key: "version"`, `prefill_from_row: [["role", "role"]]`, destructive) and
    `members.remove` "Remove" (field `user_id`, key `user_id`, destructive). The existing write
    `members.set_role` stays.
  - `/settings/roles`: actions `roles.policy_set` "Set the policy" and `roles.policy_reset`
    "Reset the policy" (both destructive); the existing write stays.
  - `/settings/services`: actions `service_endpoint.set` "Register an endpoint" and
    `service_endpoint.delete` "Remove the endpoint" (both destructive); row action
    `service_endpoint.test` "Test" on `service_endpoint.list` (field `service`, key `service`,
    input `{}`); the existing write stays.
  - `/programme`, `/validation`, `/platform` and `/search` declare no actions.
- **`tests/wave8_catalog.rs`** — seven focused tests and the W8.1 acceptance node
  `the_execution_and_settings_surfaces_parse_in_parity_order`: the routes, read indices,
  labels, inputs, row-action keys, destructive flags, and that only `tenants.update_settings`
  and `members.set_role` declare an `if_match_key` (`version`).
- **`e2e/wave8.spec.ts`** — W8.2–W8.4; `playwright.config.ts`'s interaction regex includes
  `wave8`.
- **`scripts/ci/tests/walk_wave8_e2e.sh`** — the scenario attestation's offline harness for
  W8.2–W8.4: each tagged spec test exists, is not skipped or focused, is selected by the
  interaction project, and carries its scenario's assertions (runs.cancel id and no If-Match,
  withheld control, zero `/api` requests), printing `ok: W8.x`.

## Acceptance routes (scenario attestation)

- **W8.1** — `crates/walk-game/tests/wave8_catalog.rs::the_execution_and_settings_surfaces_parse_in_parity_order`:
  the nextest node in the `checks-shard` JUnit corpus (`walk-game::wave8_catalog`).
- **W8.2–W8.4** — `bash scripts/ci/tests/walk_wave8_e2e.sh W8.x`: the bounded offline harness
  printing `ok: W8.x`; the browser run is the `bevy.yml` interaction dispatch recorded below.

## The server contract measured at `origin/main` (issue correction recorded 2026-12-14)

The file's W8.1/W8.2 said `runs.cancel` sends `If-Match: 4` from the run row's `version`. The
handlers say otherwise, and the issue body was corrected to the measured contract:

- `runs.cancel`, `runs.nudge`, `approvals.decide`, `approvals.request`, `approval_policies.set`,
  `invites.*`, `members.remove`, `roles.policy_*`, `service_endpoint.*`, `meetings.close` and
  `meetings.position` are state-guarded: none calls `require_precondition_with` or reads
  `ctx.version` (`crates/actions/src/control/runs.rs` and the family files). The wave's row
  actions therefore send no `If-Match`.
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

## Verification

Measured at `622a06604c`:

- `preflight.yml`
  [49391169580](https://github.com/nonagenticai/conveyor/actions/runs/49391169580)
  **success** (fmt + clippy `--all-targets -D warnings`).
- Interaction dispatch
  [49391199685](https://github.com/nonagenticai/conveyor/actions/runs/49391199685)
  (`bevy.yml`, `e2e_profile=full`, `e2e_project=interaction`, `e2e_grep=@verify=W8`):
  **native success · wasm success · e2e success — 3 passed (5.3 m)**.
- Push run 49391168743 (`bevy.yml`): native success · wasm success · e2e smoke in progress at
  the time of writing.

| Scenario | Result |
|---|---|
| W8.1 | PASS — `wave8_catalog` 8 tests in the native job of run 49391199685; coverage `routes 71 · actions 932 · gaps 0` |
| W8.2 | PASS 3.5 m — `runs.cancel` row action sent the run row's `id` and no `If-Match`; the destructive gate carried the approval id on the envelope |
| W8.3 | PASS 1.3 m — the withheld `invites.revoke` drew no control and issued nothing; exactly the granted screen actions drew |
| W8.4 | PASS 25.1 s — the signed-out demo drew no execution control and made zero `/api` requests |

## Known boundaries (recorded, not hidden)

- **Status gates are not expressible in the catalog.** Parity draws `meetings.open` only when
  the meeting is `scheduled`, `meetings.close` only when `live`, `approvals.decide` only on
  `pending` rows and the sole-holder waiver only when `self_approval !== "allowed"`. The screen
  schema has no row-state condition, so the controls draw on every row/route; the server's
  refusal (409/422) is shown verbatim. A status-gated action feature is its own unit.
- **Destructive flags make the walk shell demand an approval id** although the server declares
  `confirm = "none"` for these actions (`effect = "write"`). The flags follow the drafted catalog
  and the parity confirmation controls (and match the existing writes: `runs.cancel` on
  `/runs/:run_id`, `approvals.decide`, `tenants.update_settings`, `members.set_role`,
  `roles.policy_set`, `service_endpoint.set`, `approval_policies.set` are already destructive).
  `approval_policies.set` does require an approved gate server-side for a waiver.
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

PENDING — a fresh verifier checks the diff, the catalog↔server contract, W8.1–W8.4 (native + CI
logs), the evidence/DoD and the scope boundaries before the PR is enqueued.

## Non-compiling local gates

`cargo fmt --all -- --check` 0 · `cargo metadata --locked` 0 · `bash
scripts/ci/tests/walk_game_e2e.sh` 0 · `bash scripts/ci/tests/walk_wave8_e2e.sh` 0 · `git diff
--check` 0 · `python3 scripts/build-walk-coverage.py --check --game` `routes 71 · actions 932 ·
gaps 0` · `python3 -I scripts/ci/walk-grounding-check.py --routes --record
docs/evidence/walk-census.json` 71 routes grounded · `cargo test -p walk-game --test
wave8_catalog` 8 passed (through cargo-guard).
