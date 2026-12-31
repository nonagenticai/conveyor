// Install recovery before fetching any of the game's dependencies.
const loading = document.querySelector("#game-loading");
const status = document.querySelector("#game-loading-status");
const retry = document.querySelector("#game-retry");
retry.addEventListener("click", () => window.location.reload());
document.querySelector("#game-boot-fallback")?.remove();

const characters = document.querySelector("#game-characters");
let failed = false;
let slowTimer;
function showFailure(message) {
  if (failed) return;
  failed = true;
  clearTimeout(slowTimer);
  if (characters) characters.hidden = true;
  loading.hidden = false;
  status.textContent = message;
  loading.classList.add("game-loading--failed");
  retry.hidden = false;
}

// Slow connections can still finish. Offer a way out without cancelling a
// large transfer or permanently covering a game that starts a few frames late.
function stage(message) {
  if (failed) return;
  clearTimeout(slowTimer);
  status.textContent = message;
  retry.hidden = true;
  slowTimer = setTimeout(() => {
    status.textContent = message + " is taking longer than usual. Keep waiting or reload.";
    retry.hidden = false;
  }, 60_000);
}

const canvas = document.querySelector("#walk-game-canvas");
canvas.addEventListener("webglcontextcreationerror", () => {
  showFailure("WebGL 2 couldn’t start. Enable hardware acceleration or try another browser.");
});
canvas.addEventListener("webglcontextlost", () => {
  showFailure("The browser lost its graphics connection. Reload to restart the game.");
});

// The building can be playable while character rigs are still downloading.
// Observe Bevy's published facts without starting a second model request.
function watchCharacters(game) {
  if (!characters) return;
  const started = performance.now();
  const reload = document.querySelector("#game-characters-retry");
  const dismiss = document.querySelector("#game-characters-dismiss");
  function hide() {
    if (characters.contains(document.activeElement)) canvas.focus({ preventScroll: true });
    characters.hidden = true;
  }
  function check() {
    if (failed) return;
    try {
      const { look } = game.state();
      if (look?.gltf && look.graph && look.players === game.inventory().figures + 1
          && look.targets > 0 && look.targets === look.wired) {
        hide();
        return;
      }
    } catch (error) {
      // A diagnostic read should never prevent the player from moving.
      console.warn("Character status unavailable", error);
      hide();
      return;
    }
    characters.hidden = false;
    const slow = performance.now() - started >= 60_000;
    if (slow && reload.hidden) {
      characters.querySelector("span").textContent = "Characters are still loading.";
      reload.hidden = false;
    }
    timer = setTimeout(check, slow ? 5_000 : 1_000);
  }
  let timer = setTimeout(check, 3_000);
  dismiss.addEventListener("click", () => {
    clearTimeout(timer);
    hide();
  });
  reload.addEventListener("click", () => window.location.reload());
}

async function start() {
  if (typeof WebAssembly === "undefined" || typeof WebGL2RenderingContext === "undefined") {
    showFailure("Gemba Walk requires a browser with WebAssembly and WebGL 2 enabled.");
    return;
  }

  stage("Loading the game");
  // Start the large transfer alongside both small modules. Pass the untouched
  // response to wasm-bindgen for streaming compilation, without a second fetch.
  const [platform, audio, game, response] = await Promise.all([
    import("./platform.js"),
    // A game without sound still plays. The Rust side skips an absent module.
    import("./audio.js").catch((error) => console.warn("Sound unavailable", error)),
    import("./pkg/walk_game.js"),
    fetch(new URL("./pkg/walk_game_bg.wasm", import.meta.url)),
  ]);
  if (!response.ok) throw new Error(`Game download failed (HTTP ${response.status})`);
  window.__platform = platform;
  window.__audio = audio;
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
  } = game;
  await init({ module_or_path: response });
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
    // The synthesiser's read-only facts: the context's state, the audible layers and how many
    // footsteps have sounded (the e2e audio spec reads it).
    audio: () => audio?.snapshot() ?? { state: "unavailable" },
  };

  stage("Opening the building");
  // This flag is only set by the interaction test server. Production boots at full quality.
  run(window.__walkGameProfile === "low" ? "low" : "full");

  // Keep the frame reads inside the async error boundary, including the
  // first read after a browser resumes a suspended tab.
  while (!failed) {
    await new Promise(requestAnimationFrame);
    if (!failed && JSON.parse(state_json()).frame > 1) {
      clearTimeout(slowTimer);
      loading.hidden = true;
      watchCharacters(window.__walkGame);
      return;
    }
  }
}

start().catch((error) => {
  console.error(error);
  showFailure("The game couldn’t load. Reload to try again.");
});
