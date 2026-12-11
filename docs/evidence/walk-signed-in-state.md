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
| `/jobs` (`#/floor/2/dest/jobs`) | `job_catalogue.list` ready 26 rows · `job_releases.list` ready 1 · `job_bindings.list` ready 0 |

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

## The change

- `screen.rs`: a status gate before every read/write path — `Booting` line, `SignedOut` one sign-in
  control (`dest.signin`), `TenantRequired` the inline picker (`dest.tenant.<slug>`), `Error` the
  message plus retry/sign-in (`dest.retry`, `dest.signin`), `SignedIn` with an empty manifest one
  honest line, and `SignedIn` with a manifest unchanged. The panel's rebuild tuple now includes the
  session status and message, and a door change bypasses the typing/read rebuild guard.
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

| Scenario | Command / test | Result |
|---|---|---|
| GATE.1 | `crates/walk-game/e2e/tenant.spec.ts::@verify=GATE.1` | to fill |
| GATE.2 | `crates/walk-game/e2e/tenant.spec.ts::@verify=GATE.2` | to fill |
| GATE.3 | `crates/walk-game/e2e/tenant.spec.ts::@verify=GATE.3` | to fill |
| GATE.4 | `crates/walk-game/e2e/tenant.spec.ts::@verify=GATE.4` | to fill |
| GATE.5 | `crates/walk-game/e2e/tenant.spec.ts::@verify=GATE.5` | to fill |
| GATE.6 | `crates/walk-game/e2e/tenant.spec.ts::@verify=GATE.6` | to fill |
| GATE.7 | deployed sign-in → `#/floor/2/dest/jobs` | post-merge release receipt |

Non-compiling local gates at the unit head: `cargo fmt --all -- --check` 0 ·
`cargo metadata --locked` 0 · `python3 scripts/build-walk-coverage.py --check --game` 0
(routes 66, actions 870, gaps 0). The compile/lint verdict is `bevy.yml` (native + wasm).
