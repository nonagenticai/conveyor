# Gemba Walk Bevy demo

The demo opens on Operations 1. Use **WASD** to walk, hold **Shift** to jog, and step around colleagues whose bodies block the aisle. Walk up to a colleague and press **E** to talk, then press **E** again to open their workstation. A desk's **Open** button opens the Bevy workspace assigned to that floor. Press **Esc** to close the panel. **V** switches between first-person and shoulder views. Press **R** or choose **Reset view** in Controls to restore the camera angle and distance in either mode.

To walk downstairs from the lobby, keep the starting camera angle. Hold **S** to reach the aisle in front of the glazing columns, **D** to reach the east stair entrance, and **W** to descend. At B1, you can circle the stairwell via the east corridor to reach the lift entrance. Press **E** at the lift entrance, walk into the car when the doors open, use **Page Up** or **Page Down** to choose O1, and press **E** to ride. **F3** opens the directory for direct navigation.

## Visit a colleague

Press **F3** or open **Directory** and select **People**. Browse floors without moving, then choose **Visit** by a colleague. For example, from O1 select T2 and use **Previous** to find Sofia Moss. The walker calls the lift, boards, rides and walks to her workstation. Cancelling in the lift ends the guide and the car completes its ride.

To visit several desks, choose **Add** next to each colleague, then **My round → Start walk**. An empty round offers three preset walks. Use **Remove** to skip a planned stop. The walker waits at each desk while you talk or inspect tools. Select **Next stop** in the conversation or workstation, or press **N** during conversation. If you cancel, return to **My round** to resume. Choose **First** to move a later stop to the front. Unfinished rounds survive a reload in the same tab when session storage is available. You choose when to resume.

**Directory → People → Jobs** shows desks with a matching job in the latest 200 tenant runs. Jobs waiting for approval appear first, followed by failures, running jobs and other results. Use **Visit** to go straight there or **Add** to plan a round. A job may serve several desks.

Choose **Add to round** on the Jobs tab to append one desk per job needing attention. The game skips jobs already in the plan. Open **My round** to review the stops and start walking. During a visit, press **J** or tap **Job activity** to inspect the latest runs and permitted tool history. **Back to conversation** returns to the colleague. Job status can change during the walk, and visiting a desk never approves or retries a job.

From a workstation, choose **Tools → Meet related colleagues**. The game suggests up to three colleagues by shared workspaces and floor distance. Stand up before travelling. Visiting a colleague leaves your permissions unchanged and sends no messages.

For a shortcut, open **Search** and type a name such as **Lily Banks** or **Sofia Moss**. Pick a result to see the workstation on its floor. **Walk over** follows a route through the aisles and turns the camera toward the colleague on arrival. Follow the mint chevrons to the arrival ring. The north-up minimap shows the camera direction, estimated distance for this leg and the lift destination during travel. The shoulder camera follows bends and centres at the lift. During conversations, drag or use the arrow keys to take control of the view. Scroll to zoom in third person. In first person, drag vertically to look up or down. Move manually, press **Esc** or tap **Cancel** to stop. **Ask** shows up to six messages addressed to the seat. While open it checks for updates every ten seconds. Posting a question requires separate permission. **Tools** shows related workspaces and, when permitted, the job's enabled toolkits. The desk's primary button still opens its usual workspace.

Colleagues move between their desks and chairs or step along a board or rack. Walk up to a standing colleague to see them turn and wave. During a guided visit the selected person waits for you. If another colleague blocks your way, the walker tries to find a way around them twice before stopping.

These routines are local animations. Use the job status on the monitor to check tenant activity. The names and suggested workspaces come from the building design. Messages and toolkit grants require a matching tenant position and the relevant permissions. Visiting a desk leaves your account and permissions unchanged.

At a desk or council chair, take a seat and press **E** or tap **Use** to open that workstation. At a desk, press **V** while seated to look directly at the monitor. Click the screen to enter its assigned workspace. **Stand** returns you to the place you approached from. Changing floors also releases your seat.

### Follow a job

With permission to read positions and runs, the desk monitor and station sheet show the latest matching job status. Running jobs and requests for approval also appear above colleagues. The building checks the latest 200 tenant runs every 15 seconds. Several desks can share a job.

Choose **Tools → Runs and tool history** at a bound position. With the relevant tenant grants, browse matching jobs in the latest 200 runs, inspect the last five tool calls per run and open a run record. Reopen the panel for a fresh snapshot.

For a running job, **Explore job tools** finds published operations matching the job's enabled toolkit versions and effect ceilings. You can browse before the first tool call. Use **Prepare** on a suggestion or a successful past operation to start with blank inputs. Small object contracts from the catalogue get labelled fields. Enter JSON for nested values, complex contracts or calls from history. Leave optional fields blank to omit them. **Send tool call** submits a new request to the tenant broker. This can change records or incur costs. Use **Next** and **Previous** to read longer results. Open a row or field to inspect nested data, **Back** to return to its page and **JSON** to read the selected value. Choose **Browse** to return to the table and **Refresh run history** to return to the newest matching run. Past inputs are never replayed. A successful past call does not guarantee current permission.

## Run locally

From the checkout root, with the repository's Rust toolchain, its wasm target, and `wasm-bindgen-cli` 0.2.130 installed:

```sh
RUSTFLAGS="-C opt-level=s -C codegen-units=1" RUSTC="$(rustup which rustc)" rustup run 1.100.0 cargo build --locked --release -p walk-game --target wasm32-unknown-unknown
wasm-bindgen --target web --no-typescript --out-dir web/pkg target/wasm32-unknown-unknown/release/walk_game.wasm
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
