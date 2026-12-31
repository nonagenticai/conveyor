# Gemba Walk Bevy handoff · 2026-12-31

## Paste into the next session

> Continue the local Bevy game in `/Users/georgedekker/Movies/nonagenticai/conveyor/.worktrees/gemba-studio` on branch `gemba-studio`. Read this handoff and `docs/plans/inception/GEMBA-WALK/bevy-game-reference-gaps.md`, then inspect the tracked diff and untracked files before editing. Keep the existing worktree. Restart agents for distinct work on guest record identity, interactive architecture diagrams, and programme and strategy dependencies. Make Contract #813 a coherent playable scenario across Gherkin, BPMN, UML, ArchiMate, Gantt and Strategy. Keep sample data local and unmistakably labelled. Keep authenticated features scoped to real tenant data and granted actions. Run native and full-quality browser checks, inspect desktop and phone captures, and update the inventory. Keep changes local pending review.

## Starting point

- The local branch was at `3407a5cecb`, 36 commits behind the locally recorded `origin/main`. The uncommitted changes include earlier sessions and new untracked source, tests and data. A tracked diff alone misses several complete modules. No commits or pushes this session. Check for concurrent work before any integration.
- Run `git status -sb`, `git diff --stat`, `git ls-files --others --exclude-standard` and `git diff --check` from the worktree. Do not reset the tree. The earlier cinematic worktree is a separate branch.
- The [local game](http://127.0.0.1:9054/) starts on Operations 1. Choose **Demo** beside Activity and Walls. Switch among Gherkin, Gantt, Diagrams, Strategy and Library. Close resets the interactive exercise. The existing catalog's simulated writes last until reload.
- References include [game.html](../../../design/game.html), [game.js](../../../design/game.js), [the specification](../../../design/GEMBA-WALK-SPEC.md) and [the game README](../../../../crates/walk-game/README.md). The user's concept image was copied to `target/gemba-preview/director/contract-concept.png` for local reference only. The visual goal is an in-world contract board with pinned evidence, bright linked steps and an objective counter. The current implementation is a Bevy modal over the world. The concept art is not a game asset.

## What is in the tree

All source paths below are relative to `crates/walk-game/`.

| Area | Entry points and behavior |
| --- | --- |
| Demo shell | `src/shell/showcase.rs`, `src/shell/hud.rs`, `src/world/sheet.rs`, `src/destinations/screen.rs`. Guest buttons, shared exercise state, responsive modal, scrolling and a library of 96 routes. |
| Contract | `src/shell/showcase/bdd.rs`. Inspect Given, When and Then, switch between four login cases, simulate 3/4 to 4/4 and reset. The local examples accept no real credentials. |
| Strategy and delivery | `src/shell/showcase/{strategy,gantt}.rs`. Nine-block Business Model Canvas, operating handoffs and market funnel. Six activities, dependency connectors, float, critical path and a reversible week 10 to week 12 launch slip. |
| Architecture | `src/shell/showcase/architecture.rs`. Selectable ArchiMate layers, BPMN decision and UML sequence. These are fixed illustrations with inspectors. No import, editing or live model rendering. |
| Guest data | `src/platform/runtime.rs` contains `demo_available`. `src/destinations/{state,search,project_wall,rack_chain}.rs`, `src/destinations/demo/` and `data/demo/` serve bundled examples. Eight routes without catalog reads have example briefs. Search uses a local index. Unmodelled writes still require sign-in or show their limitation. |
| World | `src/world/{touch,input,lighting,trail,character}.rs` and `src/model/{camera,sky,navigation}.rs`. Pinch or wheel zoom with the HUD hidden, route markers with reduced motion, rain-responsive light, headphones and clothing variants. The cast still shares two base rigs. |

## Next work in priority order

1. **Fix sample identity before expanding the catalog.** Unknown card IDs currently fall back to 813. Any project or board ID returns the same Meridian example. Some detail actions select the first item. Resolve requested IDs from bundled rows, map the library templates to existing IDs and return a labelled missing record for unknown references. Check list → detail → back with two distinct records. Do not silently substitute samples for denied or failed tenant reads.
2. **Link the exercise across views.** Start with a locked account. Select the corresponding denial branch in BPMN, suppress signing in UML and highlight affected services in ArchiMate. Share one typed local scenario/result model across the board, work-package evidence and strategy readiness. A 4/4 result should release the quality gate. Reset must restore all views together. Keep the schedule delay independent from the verification result.
3. **Improve the presentations.** Use the supplied image to guide the next in-world station view. Preserve keyboard navigation and a readable compact alternative. Move the Gantt calculation to a native model with dependency order, missing links, cycle and milestone tests before connecting authenticated WBS data. Map each notation to explicit backend model semantics before enabling live diagrams.
4. **Prove isolation.** Test guest → sign-in → tenant change → logout, pending requests, stale forms, and offline boot. Check that no guest action invokes the platform, no previous tenant data survives, and no demo button appears for a signed-in principal with missing grants. Test actual phone gestures including diagram selection, scrolling, delay/restore and pinch cancellation. Physical phones, live tenant workflows, synchronized occupancy and cross-floor pedestrians remain open.

## Reproduce the checks

Use Rust 1.100.0 and wasm-bindgen 0.2.130. The CLI was available locally at `/private/tmp/gemba-director/wasm-bindgen`. Temporary files can expire. From the worktree root run the following.

```sh
cargo fmt -p walk-game -- --check
cargo test --locked -p walk-game --lib --tests
cargo clippy --locked -p walk-game --lib --tests -- -D warnings
cargo clippy --locked -p walk-game --target wasm32-unknown-unknown --lib -- -D warnings
RUSTFLAGS="-C opt-level=s -C codegen-units=1" RUSTC="$(rustup which rustc)" rustup run 1.100.0 cargo build --locked --release -p walk-game --target wasm32-unknown-unknown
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

- 486 native tests passed (413 library and 73 integration). Formatting, native and Wasm Clippy, TypeScript for the three affected browser specs and diff whitespace checks passed. The release artifact was 42,843,933 bytes after stripping and 9,734,255 bytes gzip.
- Five full-quality Chrome scenarios passed across the final run and a targeted rerun. They covered the desktop exercise, narrow offline touch tabs, eight representative guest destinations, an authenticated fixture with denied architecture grants and the 96-route guest tour. The tour first tried to click an off-screen library item. The rerun starts with the visible ADM entry and visits every generated route by fragment. It checks read readiness and no /api/ traffic. It does not prove that every displayed record matches the requested ID.
- Earlier in the session 17 world and camera scenarios passed before the demo work. The subsequent guest build also passed touch pinch, offline HUD and guided colleague checks. Re-run the complete set after further integration.
- Local captures are in `target/gemba-preview/meridian/` (15 screenshots including `contract.png`, `bdd-mobile.png`, `schedule.png`, `business.png`, `archimate.png`, `bpmn.png` and `uml.png`). The earlier world recording is `target/gemba-preview/director/promenade.mp4`. These files are ignored by Git. Test logs and traces are under `/private/tmp/gemba-director/` in `handoff.log`, `library-check.log`, `demo-native5.log` and `demo4-build.log`. Temporary artifacts may expire.
- Three agents were restarted for a final read-only review. Their findings are incorporated into the priority list above. No ongoing agent work is required to open this tree.
