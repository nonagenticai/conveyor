// The thin platform bridge (P5, F-UI6). The Rust side calls these functions through
// `js_sys`; the page installs the module's namespace before the wasm app starts.
import * as platform from "./platform.js";
window.__platform = platform;
// pkg/ is the wasm-bindgen output: built by bevy.yml (the branch compile loop), never
// committed. `init` is wasm-bindgen's default export; `run` is the app entry.
const loading = document.querySelector("#game-loading");
const status = document.querySelector("#game-loading-status");
const retry = document.querySelector("#game-retry");
retry.addEventListener("click", () => window.location.reload());

function showFailure(message) {
  status.textContent = message;
  loading.classList.add("game-loading--failed");
  retry.hidden = false;
}

async function start() {
  const {
    default: init,
    run,
    cancel_touches,
    profile_json,
    state_json,
    room_screen,
    building_inventory,
    collision_json,
    ui_json,
    platform_json,
    destinations_json,
  } = await import("./pkg/walk_game.js");
  await init();
  window.addEventListener("blur", cancel_touches);
  window.addEventListener("pagehide", cancel_touches);
  document.addEventListener("visibilitychange", () => {
    if (document.hidden) cancel_touches();
  });
  // The read-only status surface the e2e world spec reads: the latest frame's facts and a
  // room's viewport position. The game itself never reads it back.
  window.__walkGame = {
    state: () => JSON.parse(state_json()),
    // The render profile the app booted with (#1581): `low` on the e2e interaction project,
    // `full` everywhere else. The wasm sets it at boot; nothing reads it back into the app.
    profile: () => JSON.parse(profile_json()),
    roomScreen: (id) => JSON.parse(room_screen(id)),
    // The active floor's live content: the stations the renderer spawned, their counts
    // and the fixtures (the e2e building spec reads it).
    inventory: () => JSON.parse(building_inventory()),
    // The active floor's collision boxes: [minX, minZ, maxX, maxZ] per solid. The look spec
    // asserts the avatar never enters one (#1379).
    collision: () => JSON.parse(collision_json()),
    // The UI's read-only frame facts: focus, the open modal, the live widget families, the
    // text values, toasts, and each keyed node's rectangle (the e2e ui spec reads it).
    ui: () => JSON.parse(ui_json()),
    // The bridge's read-only frame facts: the session (never the token itself), the
    // manifest count, the read model, the route, the live stream and the last refusal
    // (the e2e platform spec reads it).
    platform: () => JSON.parse(platform_json()),
    // The destination screen's read-only facts: the open screen, every read's status,
    // the write's schema state and outcome (the e2e destinations spec reads it).
    destinations: () => JSON.parse(destinations_json()),
  };

  status.textContent = "Opening the game";
  // This flag is only set by the interaction test server. Production boots at full quality.
  run(window.__walkGameProfile === "low" ? "low" : "full");

  const started = performance.now();
  function reveal() {
    if (JSON.parse(state_json()).frame > 1) {
      loading.hidden = true;
      return;
    }
    if (performance.now() - started > 60_000) {
      showFailure("The game didn’t start. Reload to try again.");
      return;
    }
    requestAnimationFrame(reveal);
  }
  requestAnimationFrame(reveal);
}

start().catch((error) => {
  console.error(error);
  showFailure("The game couldn’t load. Reload to try again.");
});
