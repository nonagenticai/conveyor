# The game UI release receipt — #1283 (the unit's PR head)

Written for P7 (`bevy/verify`, F-UI9) at the unit's final PR head. It records what the merge would
put on `main`, what was verified, and what remains a person's signature — it does not sign for
anyone.

## Identity

| Item | Value |
|---|---|
| Source | `issue/1283-bevy-game` — the game branch head; parts `bevy/world`, `bevy/simulation`, `bevy/building`, `bevy/ui`, `bevy/platform`, `bevy/destinations`, `bevy/verify` |
| Artifact measured (F-UI0 / P7.2) | `web/pkg/walk_game_bg.wasm`, the local build of the final PR head (after the P6.1 fix): sha256 `ea943aa6bf16e81ebdf51b04a451b7db608c8198cac1e17fb596f922a505a6dd`, 53,456,630 B raw, 11,081,911 B gzip -9; glue `walk_game.js` sha256 `9daedf93cce7f0f5b1454b6ce45de681f9735a44a1cd9f2f8ecd05959af8bd2c`, 106,377 B (15,368 B gzip -9). The pre-fix P7 head `34096a841` was `9d1969dc…e8d921`, 53,453,362 B raw / 11,080,998 B gzip |
| The canonical artifact | the game branch's `bevy` workflow builds and uploads it on every push (`bevy.yml`, wasm-bindgen 0.2.130 pinned by sha256); the PR's full CI is the verdict |
| Deployed state | **not deployed by this PR.** The game host's serving rule is unchanged by this unit (the static tree is the same `web/` the host already serves); post-merge deploy verification is the release-manager's step, not this receipt's claim |

## What is released

- **The game UI**: `crates/walk-game` — the nine-floor world (scene, camera, picking, per-floor
  load), the building content, the token-driven UI (panels, tabs, lists, tables, schema forms,
  text input, scroll, modals, confirmations, refusals, toasts, HUD, palette, floor directory, UI
  lab), the platform bridge (PKCE/dev session in memory, manifest, describe, invoke, SSE,
  history), and the 59 destination screens with the action console.
- **Unchanged**: `apps/web` (the Leptos operator UI, the accessible product path) and the server
  contract. The JS walk client (`apps/walk`) remains the porting source and the comparison; it is
  retired at parity, which is the owner's decision (ADR 0027 decision 1), not this unit's.

## What was verified

| Gate | Evidence |
|---|---|
| Native | `cargo test -p walk-game -p walk-world --locked` — 68 + 19 tests, including the simulation's 17 §14 tests and the wasm JSON round-trip (native/wasm parity) |
| Wasm | `cargo clippy -p walk-game --locked --target wasm32-unknown-unknown -- -D warnings`; `cargo fmt --all -- --check` |
| The instrument | `python3 scripts/build-walk-coverage.py --check --game` — 59 screens = 59 census routes, every named action a census action, floors, honest notes, the action console; proven to bite. Since this fix it runs in `bevy.yml` (game-side changes) and `walk.yml`'s census job (census-side changes) |
| The browser suite | `npx playwright test` — 15 tests: P3.1–P3.2, P4.1–P4.2, P5.1–P5.3, P6.1–P6.3, P7.1 ×3 (empty / error / happy+write-surface for every literal route), and the two world specs |
| The refusal and write path | P6.3: `feedback.create` round-trips with the tenant header; `runs.cancel` refuses an empty approval id before any request, then shows the server's problem verbatim and carries the manifest's idempotency key |
| Budgets (P7.2) | `docs/evidence/walk-ui0.md`, the P7 re-measure section: bytes, requests, frames, long tasks, heap after the soak and 20 floor changes, against ADR 0026's runtime rows and CR-WALK-004's proposed transfer rows |

## The merge-head repair (2026-12-03)

- **The census moved under the catalog.** The merge of `origin/main` (`5bc72bfe9`) brought the
  census from 56 to 59 routes (#1323 added `/organisation/chart`,
  `/organisation/positions/:id` and `/organisation/raci`). The game's registry and screen
  catalog were still 56: P6.1's acceptance command exited 1 at the merge head while every CI
  check was green, because no workflow ran `--check --game`. The three T20 screens (ported from
  `apps/walk/src/destinations/{org-chart,seat,raci}.js`) close the gap; the same command now
  runs in `bevy.yml` on game changes and in `walk.yml`'s census job on census changes.
- **The served-spec lock was stale on main.** Main's #1330 changed the `tranches.review` and
  `tranches.review_list` operations after #1359 regenerated the lock, so main's required
  `image` smoke failed and blocked every merge. The lock is regenerated with this tree's own
  binary: the diff is exactly those two operations and `--print-openapi --check-lock` exits 0.
- **A published advisory.** RUSTSEC-2026-0628 (calamine 0.38.0: crafted `.xls/.xlsb/.ods` files
  panic or allocate unboundedly; high) fails the required `checks` context on every branch. The
  workspace pin moves to 0.39.0, the advisory's fix version; `conveyor-sheets` compiles with its
  5 tests green and its dependents check clean.

## Signatures this receipt does not carry

- **ADR 0027 — Accepted.** Proposed today, with the owner's 2026-12-02 direction recorded. The
  status change is the owner's.
- **CR-WALK-004 — the two transfer rows re-baselined.** Proposed; the record shows why the
  pre-registered pair cannot both hold for any artifact.
- **The JS client retirement at parity.** The owner's decision under ADR 0027 decision 1; the
  parity comparison (the JS suite on the same server) is the evidence, not this unit's merge.
- **The game UI's accessibility statement.** The Leptos app is the accessible product path (ADR
  0027 decision 2); the game's own a11y is recorded as a limitation/roadmap, not a claim.
