# The game UI release receipt — #1283 (the unit's PR head)

Written for P7 (`bevy/verify`, F-UI9) at the unit's final PR head. It records what the merge would
put on `main`, what was verified, and what remains a person's signature — it does not sign for
anyone.

## Identity

| Item | Value |
|---|---|
| Source | `issue/1283-bevy-game` — the game branch head; parts `bevy/world`, `bevy/simulation`, `bevy/building`, `bevy/ui`, `bevy/platform`, `bevy/destinations`, `bevy/verify` |
| Artifact measured (F-UI0 / P7.2) | `web/pkg/walk_game_bg.wasm`, the local build of the game-branch head: sha256 `9d1969dc04c484c3ee3f66c576e8e4f46cbf71c59b259031184409410ae8d921`, 53,453,362 B raw, 11,080,998 B gzip -9; glue `walk_game.js` sha256 `9daedf93cce7f0f5b1454b6ce45de681f9735a44a1cd9f2f8ecd05959af8bd2c`, 106,377 B |
| The canonical artifact | the game branch's `bevy` workflow builds and uploads it on every push (`bevy.yml`, wasm-bindgen 0.2.130 pinned by sha256); the PR's full CI is the verdict |
| Deployed state | **not deployed by this PR.** The game host's serving rule is unchanged by this unit (the static tree is the same `web/` the host already serves); post-merge deploy verification is the release-manager's step, not this receipt's claim |

## What is released

- **The game UI**: `crates/walk-game` — the nine-floor world (scene, camera, picking, per-floor
  load), the building content, the token-driven UI (panels, tabs, lists, tables, schema forms,
  text input, scroll, modals, confirmations, refusals, toasts, HUD, palette, floor directory, UI
  lab), the platform bridge (PKCE/dev session in memory, manifest, describe, invoke, SSE,
  history), and the 56 destination screens with the action console.
- **Unchanged**: `apps/web` (the Leptos operator UI, the accessible product path) and the server
  contract. The JS walk client (`apps/walk`) remains the porting source and the comparison; it is
  retired at parity, which is the owner's decision (ADR 0027 decision 1), not this unit's.

## What was verified

| Gate | Evidence |
|---|---|
| Native | `cargo test -p walk-game -p walk-world --locked` — 68 + 19 tests, including the simulation's 17 §14 tests and the wasm JSON round-trip (native/wasm parity) |
| Wasm | `cargo clippy -p walk-game --locked --target wasm32-unknown-unknown -- -D warnings`; `cargo fmt --all -- --check` |
| The instrument | `python3 scripts/build-walk-coverage.py --check --game` — 56 screens = 56 census routes, every named action a census action, floors, honest notes, the action console; proven to bite |
| The browser suite | `npx playwright test` — 15 tests: P3.1–P3.2, P4.1–P4.2, P5.1–P5.3, P6.1–P6.3, P7.1 ×3 (empty / error / happy+write-surface for every literal route), and the two world specs |
| The refusal and write path | P6.3: `feedback.create` round-trips with the tenant header; `runs.cancel` refuses an empty approval id before any request, then shows the server's problem verbatim and carries the manifest's idempotency key |
| Budgets (P7.2) | `docs/evidence/walk-ui0.md`, the P7 re-measure section: bytes, requests, frames, long tasks, heap after the soak and 20 floor changes, against ADR 0026's runtime rows and CR-WALK-004's proposed transfer rows |

## Signatures this receipt does not carry

- **ADR 0027 — Accepted.** Proposed today, with the owner's 2026-12-02 direction recorded. The
  status change is the owner's.
- **CR-WALK-004 — the two transfer rows re-baselined.** Proposed; the record shows why the
  pre-registered pair cannot both hold for any artifact.
- **The JS client retirement at parity.** The owner's decision under ADR 0027 decision 1; the
  parity comparison (the JS suite on the same server) is the evidence, not this unit's merge.
- **The game UI's accessibility statement.** The Leptos app is the accessible product path (ADR
  0027 decision 2); the game's own a11y is recorded as a limitation/roadmap, not a claim.
