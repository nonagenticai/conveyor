# GEMBA-WALK deployed clause retirement — 2026-12-17

## Verified facts (owner-confirmed 2026-12-17 after live verification)

- **Product direction.** ADR 0027 (`docs/decisions/0027-bevy-game-ui.md`, owner direction
  2026-12-02) fixes the game UI as Bevy-only and the normal web UI as Leptos. Lines 20–21:
  "The existing JS walk client (`apps/walk`) is the porting source and the comparison; it is
  retired when the Bevy game reaches parity." Line 32: "the JS walk client is the porting
  source and is retired at parity." Lines 108–109 exclude the JS walk client's rewrite from
  the Bevy build (it is the porting source and is retired at parity). Lines 133–134 record
  the consequence: `crates/walk-game` becomes the game, `apps/walk` is the porting source and
  is retired at parity, and `apps/web` stays the Leptos operator UI.
- **Deployed host.** `https://game.nonagentic.ai` serves the Bevy game: observed
  `<title>Gemba Walk — game</title>`, canvas `#walk-game-canvas`, `boot.js`; `/src/main.js`
  returns 404. The image's `/srv/site/walk` tree is unreachable on both public hosts.
  `conveyor.nonagentic.ai` is the Leptos operator console.
- **Two real product UIs.** Leptos `apps/web` and Bevy `crates/walk-game`. The demo
  `studio.html` / `game.html` pages are mocks.
- **Owner direction (2026-12-17 session).** The walk SPA is not a real product UI.
- **Consequence for the GEMBA-WALK gate.** The four stale JS-walk-SPA deployed refs cannot
  pass on the deployed host. Their deployed/OIDC run class is retired from the GEMBA-WALK
  gate, while all remaining shell, node and local-Playwright refs stay green.

## Retired from the gate

Four refs were removed from `scripts/check-gemba-walk-gate.py` `CLAUSES`:

1. `apps/walk/e2e/deployed/full-matrix.spec.ts` (clause 1: every destination and route has a
   walk route and a Playwright spec).
2. `apps/walk/e2e/deployed/perf.spec.ts::the shell and entrance stay within 250 KB gzip`.
3. `apps/walk/e2e/deployed/perf.spec.ts::no frame over 50 ms after the first two`.
4. `apps/walk/e2e/deployed/perf.spec.ts::a five-minute soak stays within 1.5x the first-load heap`.

The clause key and manifest text `accessibility and performance budgets are met` was renamed
to `accessibility budgets are met`; the `GEMBA-WALK-gate` description in
`acceptance/programme/GEMBA-WALK.toml` was updated to match.

The `deployed_oidc` run class was removed entirely from `scripts/check-gemba-walk-gate.py`:
live execution, E2E credentials, `--deployed-url`, `--deployed-report`, the `deployed_oidc`
evidence block, its exit condition, its combined-digest output and the deployed `ref_passed`
branches. `run_evidence_problems` now requires exactly the three run classes `shell`, `node`
and `playwright` and refuses any extra (including a retired `deployed_oidc`) entry. The
`.github/workflows/gate-evidence.yml` `gate-evidence-walk` job no longer defines `deployed_url`,
`DEPLOYED_URL`, `E2E_USER`, `E2E_PASS`, `--deployed-url` or `--deployed-report`; it keeps the
local server, wasm build, Playwright install, and the shell/node/local-Playwright run.

## What remains green

55 refs remain across 6 clauses: the offline shell checks, the node test files, and the local
Playwright suite against the walk dev server. The local Playwright configuration ignores
`e2e/deployed/` when `DEV_AUTH_TOKEN` is set, so the local run exercises only the retained
refs.

## Boundary

Deployed-game acceptance belongs to the Bevy game work (`crates/walk-game`), not to this
GEMBA-WALK JS-walk-client gate.
