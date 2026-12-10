# Gemba Walk Bevy demo

The demo opens on Operations 1. Use **WASD** to walk, hold **Shift** to jog, and step around colleagues whose bodies block the aisle. Walk up to a colleague and press **E** to talk, then press **E** again to open their workstation. A desk's **Open** button opens the Bevy workspace assigned to that floor. Press **Esc** to close the panel. **V** switches between first-person and shoulder views.

To walk downstairs from the lobby, keep the starting camera angle. Hold **S** to reach the aisle in front of the glazing columns, **D** to reach the east stair entrance, and **W** to descend. At B1, you can circle the stairwell via the east corridor to reach the lift entrance. Press **E** at the lift entrance, walk into the car when the doors open, use **Page Up** or **Page Down** to choose O1, and press **E** to ride. **F3** opens the directory for direct navigation.

## Run locally

From the checkout root, with the repository's Rust toolchain, its wasm target, and `wasm-bindgen-cli` 0.2.130 installed:

```sh
RUSTC="$(rustup which rustc)" rustup run 1.100.0 cargo build --locked --profile wasm -p walk-game --target wasm32-unknown-unknown
wasm-bindgen --target web --no-typescript --out-dir web/pkg target/wasm32-unknown-unknown/wasm/walk_game.wasm
python3 scripts/ci/strip-wasm.py web/pkg/walk_game_bg.wasm
PORT=8981 node crates/walk-game/e2e/server.mjs
```

Open [the local demo](http://127.0.0.1:8981/) in a WebGL2 browser. The walk, stairs, lift, and local workstation interaction work signed out. Sign-in and live workspace data use the normal Conveyor server at `WALK_API` (default `http://127.0.0.1:8951`).

## Verify the demo

```sh
cargo test --locked -p walk-game --lib --tests
npm ci --prefix crates/walk-game/e2e
npm run --prefix crates/walk-game/e2e e2e -- demo.world.spec.ts
```

The browser spec drives real inputs and captures the lobby, stairwell, lift and conversation. Character and monitor credits and the import recipe are in [the asset record](../../web/assets/models/demo.LICENSE.md).
