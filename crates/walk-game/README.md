# Gemba Walk Bevy demo

The demo opens on Operations 1. Use **WASD** to walk, hold **Shift** to jog, and step around colleagues whose bodies block the aisle. Walk up to a colleague and press **E** to talk, then press **E** again to open their workstation. A desk's **Open** button opens the Bevy workspace assigned to that floor. Press **Esc** to close the panel. **V** switches between first-person and shoulder views. Press **R** or choose **Reset view** in Controls to restore the camera angle and distance in either mode.

Hold **Z** for a 2.4× view. Drag or use the arrows to look more precisely. Release to return to the previous magnification. During a third-person conversation, hold **Z** or **Lens** for a close-up and release to see both people again. Press **X** in the third-person walking view to switch shoulders. **R** also restores the right shoulder.

On narrow screens, slide the round thumbstick to steer. Move a little to edge around a desk, about two thirds out to walk, or to the rim to jog. Slide back to the center or lift your thumb to stop. Drag elsewhere with a second finger to look around. Hold **Lens** and drag the same finger to look closer. Release to zoom out. Tap **Use** for the nearby action.

Press **C** or choose **Controls → Hide controls** to watch the floor without labels, route markers or the HUD. A guided walk continues. You can still drag to look, walk with the keyboard and hold **Z** for a close-up. Press **C** again or tap the view once to restore the controls. That tap does not open a workstation.

Press **M** on the current floor and choose **Down** or **Up** beside the destination code. The route ends on the landing. Walk between the rails to change floors. The prompt names both floors while you are on the stairs.

To walk downstairs from the lobby without the map, keep the starting camera angle. Hold **S** to reach the aisle in front of the glazing columns, **D** to reach the east stair entrance, and **W** to descend. At B1, you can circle the stairwell via the east corridor to reach the lift entrance. Press **E** at the lift entrance, walk into the car when the doors open, use **Page Up** or **Page Down** to choose O1, and press **E** to ride. **F3** opens the directory for direct navigation.

## Keep a field notebook

Press **O** or choose **Notes** while talking to a colleague. You can also open a station sheet and choose **Field notebook**. Enter up to 500 characters and choose **Save observation** to add an unpublished draft to the current workspace’s Documents. Anyone with the relevant document access can read it. Leave out secrets. Reopen the notebook to add another entry.

To record a change, choose **Follow up** on an earlier entry. Your new draft links to that document and leaves the original intact. **Remove link** switches back to an independent note. On a later visit the notebook loads the follow-up and the preceding entry together, subject to your current access. If a save is unconfirmed, retrying unchanged in the same open notebook reuses its request key. Check Documents before submitting again after closing the notebook.

From **Job activity**, choose **Record observation** on a tool call. Review the reference, enter your note and save it. The draft includes the tool, version, run ID and call ID. The game leaves out the inputs, results and evidence. **Back to calls** restores the ledger. **Open run** in the station notebook uses your existing run access.

**Latest** loads the most recently updated entry. **Older** follows the server’s cursor one entry at a time. Reading requires both `documents.list` and `documents.get`. Writing requires `documents.compose`. A signed-out visit stores nothing.

## Visit a colleague

Press **F3** or open **Directory** and select **People**. Browse floors without moving, then choose **Visit** by a colleague. For example, from O1 select T2 and use **Previous** to find Sofia Moss. The walker calls the lift, boards, rides and walks to her workstation. The route shows the next turn and distance left on the current leg. An amber chevron marks the next bend. Cancelling in the lift ends the guide and the car completes its ride.

If you know the task, select **Directory → People → Workspaces**. Pick a workspace such as Approvals to see desks across all floors. Main workspaces appear first, with nearby floors preferred. **Under Tools** means the workspace is on that desk’s Tools menu. Select **Visit** to walk there, or **Add** to queue the desk. Select **Workspaces** again to return to the list. The guide shows destinations and grants no permissions.

To visit several desks, choose **Add** next to each colleague, then **My round → Start walk**. An empty round offers three preset walks. Use **Remove** to skip a planned stop. The walker waits at each desk while you talk or inspect tools. Select **Next stop** in the conversation or workstation, or press **N** during conversation. If you cancel, return to **My round** to resume. Choose **First** to move a later stop to the front. Unfinished rounds survive a reload in the same tab when session storage is available. You choose when to resume.

**Directory → People → Jobs** shows desks with a matching job in the latest 200 tenant runs. Jobs waiting for approval appear first, followed by failures, running jobs and other results. Use **Visit** to go straight there or **Add** to plan a round. A job may serve several desks.

Choose **Add to round** on the Jobs tab to append one desk per job needing attention. The game skips jobs already in the plan. Open **My round** to review the stops and start walking. During a visit, press **J** or tap **Job activity** to inspect the latest runs and permitted tool history. **Back to conversation** returns to the colleague. Job status can change during the walk, and visiting a desk never approves or retries a job.

While talking to a colleague, press **T** or tap **Tools** to inspect their workspaces. Back returns to the conversation. Choose **Meet related colleagues** to continue to another desk. The game suggests up to three colleagues by shared workspaces and floor distance. Stand up before travelling. Visiting a colleague leaves your permissions unchanged and sends no messages.

For a shortcut, open **Search** and type a name such as **Lily Banks** or **Sofia Moss**. Pick a result to see the workstation on its floor. **Walk over** follows a route through the aisles and turns the camera toward the colleague on arrival. Follow the mint chevrons to the arrival ring. The north-up minimap shows the camera direction, estimated distance for this leg and the lift destination during travel. The shoulder camera follows bends and centres at the lift. During conversations, drag or use the arrow keys to take control of the view. Scroll to zoom in third person. In first person, drag vertically to look up or down. Move manually, press **Esc** or tap **Cancel** to stop. **Ask** shows up to six messages addressed to the seat. While open it checks for updates every ten seconds. Posting a question requires separate permission. **Tools** shows related workspaces and, when permitted, the job's enabled toolkits. The desk's primary button still opens its usual workspace.

Colleagues move between their desks and chairs or step along a board or rack. Walk up to a standing colleague to see them turn and wave. During a guided visit the selected person waits for you. If another colleague blocks your way, the walker tries to find a way around them twice before stopping.

In third person, the camera eases closer during a conversation. Colleagues can turn into a second aisle, pause, then retrace both legs to their stations. A guided visit pauses the person you selected. Colleagues look toward you before their heads finish turning, blink and shift their gaze. Listeners raise their brows before a nod. Smiles lift the cheeks, lower lids and mouth corners. These routines are silent local animations. Use the job status on the monitor to check tenant activity. The names and suggested workspaces come from the building design. Messages and toolkit grants require a matching tenant position and the relevant permissions. Visiting a desk leaves your account and permissions unchanged.

At a desk or council chair, take a seat and press **E** or tap **Use** to open that workstation. At a desk, press **V** while seated to look directly at the monitor. Click the screen to enter its assigned workspace. **Stand** returns you to the place you approached from. Changing floors also releases your seat.

### Follow a job

With permission to read positions and runs, the desk monitor and station sheet show the latest matching job status. Running jobs and requests for approval also appear above colleagues. The building checks the latest 200 tenant runs every 15 seconds. Several desks can share a job. On the minimap an amber ring marks a desk awaiting approval and a coral square marks a failed job. The counts refer to desks on this floor.

Choose **Tools → Runs and tool history** at a bound position. With the relevant tenant grants, browse matching jobs in the latest 200 runs, page through tool calls in groups of five and open a run record. **Evidence** opens a read-only view of the selected call’s evidence when available. Choose **Back to calls** to return to that page. **Refresh** keeps the selected run if it is still in the latest 200.

**Ask about call** drafts a question for the current seat using the selected tool name, version, run ID and call ID. The wording reflects the outcome. Review and edit the message before choosing **Send question**. Closing returns to the same history page. This requires permission to post messages, independently of permission to run tools. The draft omits evidence, inputs and credentials. A shared job can serve several seats.

For a second opinion, choose **Ask a colleague** on the call. Select a different desk by floor, name and tenant position. Review the draft, then choose **Send question** to post to that position. This shares the call reference without granting access to the run. Close the thread and choose **Back to calls** to resume your review.

For a running job, **Explore job tools** finds published operations matching the job's enabled toolkit versions and effect ceilings. You can browse before the first tool call. Use **Prepare** on a suggestion or a successful past operation to start with blank inputs. Small object contracts from the catalogue get labelled fields. Enter JSON for nested values, complex contracts or calls from history. Leave optional fields blank to omit them. **Send tool call** submits a new request to the tenant broker. This can change records or incur costs. Use **Next** and **Previous** to read longer results. Open a row or field to inspect nested data, **Back** to return to its page and **JSON** to read the selected value. Choose **Browse** to return to the table and **Refresh** to return to the selected run when available. Past inputs are never replayed. A successful past call does not guarantee current permission.

## Run locally

From the checkout root, with the repository's Rust toolchain, its wasm target, and `wasm-bindgen-cli` 0.2.130 installed:

```sh
RUSTFLAGS="-C opt-level=s -C codegen-units=1" RUSTC="$(rustup which rustc)" rustup run 1.100.0 cargo build --locked --release -p walk-game --target wasm32-unknown-unknown
wasm-bindgen --target web --no-typescript --out-dir web/pkg target/wasm32-unknown-unknown/release/walk_game.wasm
python3 scripts/ci/strip-wasm.py web/pkg/walk_game_bg.wasm
PORT=8981 node crates/walk-game/e2e/server.mjs
```

Open [the local demo](http://127.0.0.1:8981/) in a WebGL2 browser. The walk, stairs, lift, and local workstation interaction work signed out. Sign-in and live workspace data use the normal Conveyor server at `WALK_API` (default `http://127.0.0.1:8951`).

The preview server and the Conveyor game host serve gzip assets when supported. The production image precompresses its bundle. Keep the matching Wasm and JavaScript together when replacing a build. A delayed character download displays a notice while the world is playable. A failed startup or lost graphics context offers a retry or reload.

## Verify the demo

```sh
cargo test --locked -p walk-game --lib --tests
npm ci --prefix crates/walk-game/e2e
npm run --prefix crates/walk-game/e2e e2e -- demo.world.spec.ts
```

The browser spec drives real inputs and captures the lobby, stairwell, lift and conversation. Character and monitor credits and the import recipe are in [the asset record](../../web/assets/models/demo.LICENSE.md).
