# The signed-in game — unit #2264 evidence

Head of record: `issue/2264-signed-in-state`. Baseline `origin/main@a1c2463f22` (2026-12-11).
Scenario ids: `GATE.1`–`GATE.7` in the unit issue.

## The defect, measured

**Deployed diagnostic, 2026-12-11** (Chromium, `https://game.nonagentic.ai/`, real
`conveyor-game` PKCE sign-in as `conveyor-e2e`):

| Fact | Value |
|---|---|
| Pre-sign-in | `status: signed-out`, `manifestCount: 0` |
| Post-sign-in | `status: signed-in`, tenant `nonagentic` (admin, 1 membership), `/api/me` 200, `/api/actions` 200 with **870** entries |
| `/jobs` (`#/floor/2/dest/jobs`) — **2026-12-11 measurement (historical)** | `job_catalogue.list` ready 26 rows · `job_releases.list` ready 1 · `job_bindings.list` ready 0 |

So the **single-membership happy path was already green**: the wall the owner saw is the states
the panel did not gate. Three code paths produced it at `a1c2463f22`:

1. `destinations/screen.rs:spawn` drew one hint only when `manifest_len() == 0 && status !=
   SignedIn`; every other state fell through to the read/write blocks. `TenantRequired` (a
   multi-membership sign-in) therefore drew the per-action `Denied` wall instead of the picker.
2. `platform/runtime.rs:choose_tenant` cleared the manifest on a tenant change and set
   `Status::SignedIn` **before** `load_manifest`; a failed load left `SignedIn` with an empty
   manifest.
3. `platform/runtime.rs:refresh_me_with` mapped every 401 to `SignedOut`, so a rejected credential
   looked identical to never having signed in.

## Current tenant counts — measured 2026-12-22

The `26 / 1 / 0` row above is the dated **2026-12-11** historical measurement and is no longer
the current tenant state. Live read-only SQL counts on the `nonagentic` tenant, measured
**2026-12-22** (matching the 2026-12-21 survey comment in #3181):

| Table | Count | Note |
|---|---|---|
| `job_catalogue` | 36 | |
| `job_release` | 14 | |
| `job_binding` | 7 | 3 active: `pm`, `kanban_coach`, `sre` |

Source: read-only SQL counts against the `nonagentic` tenant on 2026-12-22; no writes.

## The change

- `screen.rs`: a status gate before every read/write path — `Booting` line, `SignedOut` one sign-in
  control (`dest.signin`), `TenantRequired` the inline picker (`dest.tenant.<slug>`), `Error` the
  message plus retry/sign-in (`dest.retry`, `dest.signin`), `SignedIn` with an empty manifest one
  honest line, and `SignedIn` with a manifest unchanged. Every gate line carries a key
  (`dest.gate.booting` / `.signed-out` / `.tenant` / `.error` / `.empty`) so the suite asserts what
  the player reads, not only the buttons. The panel's rebuild tuple now includes the session status
  and message, and a door change bypasses the typing/read rebuild guard.
- `runtime.rs`: `choose_tenant` makes the choice the session (`SignedIn`, which is what lets
  `session_key` permit the `/api/actions` call) and ends in `Error` with the message — manifest
  cleared — when the load fails; a 401 with any credential presented is `Error` with a readable
  message;
  `load_manifest` clears the error; three read-only accessors (`error_message`, `memberships`,
  `principal_label`).
- `e2e/tenant.spec.ts`: `GATE.1`–`GATE.6`; `e2e/destinations.spec.ts`: `tenant-required` added to
  the published `Platform` type and `waitForBridge` (a tenant-required boot no longer hangs that
  helper).

## Verification

Head measured: `f2543c27df`. Run [48775570241](https://github.com/nonagenticai/conveyor/actions/runs/48775570241)
(`bevy.yml`, `e2e_profile=full`, `e2e_project=interaction`, `e2e_grep=@verify=(GATE|TENANT)`):
jobs **native success · wasm success · e2e success**.

| Scenario | Command / test | Result |
|---|---|---|
| GATE.1 | `crates/walk-game/e2e/tenant.spec.ts::@verify=GATE.1` | PASS 44.3 s — the keyed sign-in hint and 1 control, no read/write nodes, reads denied, no `/api/actions` |
| GATE.2 | `crates/walk-game/e2e/tenant.spec.ts::@verify=GATE.2` | PASS 3.2 min — no manifest before the choice; the choice names the tenant and the three reads settle |
| GATE.3 | `crates/walk-game/e2e/tenant.spec.ts::@verify=GATE.3` | PASS 2.1 min — the keyed error line + retry control, no read/write nodes |
| GATE.4 | `crates/walk-game/e2e/tenant.spec.ts::@verify=GATE.4` | PASS 2.0 min — signed-in with 0 manifest entries draws the keyed honest line (`dest.gate.empty`), no read/write nodes |
| GATE.5 | `crates/walk-game/e2e/tenant.spec.ts::@verify=GATE.5` | PASS 3.1 min — the keyed error line + retry control, no read/write nodes |
| GATE.6 | `crates/walk-game/e2e/tenant.spec.ts::@verify=GATE.6` | PASS 2.4 min — the keyed error line is drawn for a 401 with a credential |

The **deployed receipt** is post-merge and is not an acceptance id: the 2026-12-11 measurement
above, plus a happy-path re-run (`conveyor-e2e` → `#/floor/2/dest/jobs`) once the image that
carries this merge is published. This PR deploys nothing to the game host.

The three pre-existing `TENANT.1`–`TENANT.3` scenarios passed at the same head (1.7 / 2.5 / 1.7 min),
so the #1546 pre-choice guard is unchanged. Two defects were caught by this loop before the PR:
`choose_tenant` had lost the synchronous `SignedIn` that `session_key()` requires (the manifest
call became a silent no-op), and the destination picker passed the slug where `choose_tenant`
re-checks the id.

Non-compiling local gates at the unit head: `cargo fmt --all -- --check` 0 ·
`cargo metadata --locked` 0 · `python3 scripts/build-walk-coverage.py --check --game` 0
(routes 66, actions 870, gaps 0). The compile/lint verdict is `bevy.yml` (native + wasm).
