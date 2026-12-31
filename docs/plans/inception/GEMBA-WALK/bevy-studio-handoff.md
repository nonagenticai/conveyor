# Gemba Walk Bevy handoff · 2026-12-31

## Paste into the next session

> Continue the local Bevy game in `/Users/georgedekker/Movies/nonagenticai/conveyor/.worktrees/gemba-studio` on branch `gemba-studio`. Read this handoff and `docs/plans/inception/GEMBA-WALK/bevy-game-reference-gaps.md`, then inspect the tracked diff and untracked files before editing. Keep the existing worktree. Start from the Still open list. Keep sample data local and unmistakably labelled. Keep authenticated features scoped to real tenant data and granted actions. Run native and full-quality browser checks, inspect desktop and phone captures, and update the inventory. Keep changes local pending review.

## Starting point

- The work is committed on the local branch `gemba-studio`, merged with `origin/main` at `3c3d47d430`. Nothing has been pushed. Check for concurrent work before any integration.
- Run `git status -sb`, `git diff --stat`, `git ls-files --others --exclude-standard` and `git diff --check` from the worktree. Do not reset the tree. The earlier cinematic worktree is a separate branch.
- The [local game](http://127.0.0.1:9054/) starts on Operations 1. Choose **Demo** beside Activity and Walls. Switch among Gherkin, Gantt, Diagrams, Strategy and Library. Close resets the interactive exercise. The existing catalog's simulated writes last until reload.
- References include [game.html](../../../design/game.html), [game.js](../../../design/game.js), [the specification](../../../design/GEMBA-WALK-SPEC.md) and [the game README](../../../../crates/walk-game/README.md). The user's concept image was copied to `target/gemba-preview/director/contract-concept.png` for local reference only. The visual goal is an in-world contract board with pinned evidence, bright linked steps and an objective counter. The board now stands on Operations 1 and opens the full view. The concept art is not a game asset.

## What is in the tree

All source paths below are relative to `crates/walk-game/`.

| Area | Entry points and behavior |
| --- | --- |
| Demo shell | `src/shell/showcase.rs`, `src/shell/hud.rs`, `src/world/sheet.rs`, `src/destinations/screen.rs`. Guest buttons, shared exercise state, responsive modal, scrolling and a library of 96 routes. |
| Contract | `src/shell/showcase/bdd.rs`. Inspect Given, When and Then, switch between four login cases, simulate 3/4 to 4/4 and reset. The local examples accept no real credentials. |
| Strategy and delivery | `src/shell/showcase/{strategy,gantt}.rs`. Nine-block Business Model Canvas, operating handoffs and market funnel. Six activities, dependency connectors, float, critical path and a reversible week 10 to week 12 launch slip. |
| Architecture | `src/shell/showcase/architecture.rs`. Selectable ArchiMate layers, BPMN decision and UML sequence. These are fixed illustrations with inspectors that follow the simulated outcome. No import, editing or live model rendering. |
| Guest data | `src/platform/runtime.rs` contains `demo_available`. `src/destinations/{state,search,project_wall,rack_chain}.rs`, `src/destinations/demo/` and `data/demo/` serve bundled examples. Eight routes without catalog reads have example briefs. Search uses a local index. Unmodelled writes still require sign-in or show their limitation. |
| World | `src/world/{touch,input,lighting,trail,character}.rs` and `src/model/{camera,sky,navigation}.rs`. Pinch or wheel zoom with the HUD hidden, route markers with reduced motion, rain-responsive light, headphones and clothing variants. The cast still shares two base rigs. |

## Still open

- Physical phones, the live tenant, real multi-user occupancy and how the sound mix is heard have not been tested.
- The cast shares two base rigs. Seats are claimed locally and are not synchronized between players.
- At 200% text on a 390 px phone the minimap, zone filters, touch stick and the Activity / Messages / Walls / Demo / Role row are hidden to keep the other controls reachable. Tapping the floor still walks. A smaller text size brings them back.
- The diagrams are fixed illustrations. Live BPMN, UML or ArchiMate models need a mapping to the backend semantics first.

## Reproduce the checks

Use Rust 1.101.0 and wasm-bindgen 0.2.130. The CLI was available locally at `/private/tmp/gemba-director/wasm-bindgen`. Temporary files can expire. From the worktree root run the following.

```sh
cargo fmt -p walk-game -- --check
cargo test --locked -p walk-game --lib --tests
cargo clippy --locked -p walk-game --lib --tests -- -D warnings
cargo clippy --locked -p walk-game --target wasm32-unknown-unknown --lib -- -D warnings
RUSTFLAGS="-C opt-level=s -C codegen-units=1" RUSTC="$(rustup which rustc)" rustup run 1.101.0 cargo build --locked --release -p walk-game --target wasm32-unknown-unknown
wasm-bindgen --target web --no-typescript --out-dir web/pkg target/wasm32-unknown-unknown/release/walk_game.wasm
python3 scripts/ci/strip-wasm.py web/pkg/walk_game_bg.wasm
git diff --check
```

If port 9054 is idle, run `PORT=9054 node crates/walk-game/e2e/server.mjs`. The Playwright configuration manages its own server on port 8977. Use a fresh output directory to avoid overwriting captures.

```sh
E2E_QUALITY=full E2E_TIMEOUT_SCALE=2 crates/walk-game/e2e/node_modules/.bin/playwright test \
  --config crates/walk-game/e2e/playwright.config.ts --project=interaction --workers=1 \
  --grep 'Meridian|extended guest|guest library|Architecture wall shows denied' \
  --output /private/tmp/gemba-next-session
```

Inspect screenshots as well as assertions. The first Gherkin layout passed text checks while the actual cards sat below the viewport. The latest build sets explicit widths and heights. The macOS toolchain warned that rust-objcopy could not load libLLVM when stripping host build helpers. The separate browser strip step succeeded.

## Last verified state

- 584 native tests (511 library, 73 integration), formatting, native lint and Wasm lint passed.
- The full local Chrome suite ran 366 tests on the final optimized build and 365 passed. The other was a race in the spec's click helper. It is corrected and passed six of six repeats, and all 23 tests in that file passed again.
- A guest capture held 60 frames per second on Operations 1 and B3 with no browser errors and no `/api/` requests.
