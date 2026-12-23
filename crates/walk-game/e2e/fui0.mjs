import { chromium } from "@playwright/test";
import { readFileSync, writeFileSync } from "node:fs";

// F-UI0 (ADR 0026, SPEC §12): the nine-floor spike under the pre-registered protocol.
//   - five cold runs (fresh context, cache disabled), median with min–max
//   - 4× CPU throttling and Slow 4G for the load metrics only
//   - steady frame p50/p95 measured unthrottled against the vsync baseline
//   - heap after a 5-minute soak and after 20 floor changes
//
// Usage:
//   FUI0_RUNS=3 FUI0_OUT=fui0-results.json node fui0.mjs     # append 3 runs
//   FUI0_RUNS=2 FUI0_OUT=fui0-results.json node fui0.mjs     # append 2 more (one lease hold per batch)
//   FUI0_NETWORK=normal FUI0_RUNS=1 FUI0_OUT=fui0-results.json node fui0.mjs
//   FUI0_SUMMARIZE=1 FUI0_VERIFY=1 FUI0_OUT=fui0-results.json node fui0.mjs
//
// The page must be served at FUI0_URL (the e2e server.mjs); the artifact is the CI build.

const URL = process.env.FUI0_URL ?? "http://127.0.0.1:8977/";
const OUT = process.env.FUI0_OUT ?? "fui0-results.json";
const SOAK_MS = Number(process.env.FUI0_SOAK_MS ?? 300_000);
const SLOW_LOAD = process.env.FUI0_NETWORK !== "normal";
const MODEL_BYTES = {
  "demo-maya.glb": 2_827_740,
  "demo-monitor.glb": 227_940,
  "demo-sam.glb": 3_531_228,
};

// Lighthouse's Slow 4G: 1.6 Mbps down, 750 kbps up, 150 ms RTT.
const SLOW_4G = {
  latency: 150,
  downloadThroughput: (1.6 * 1024 * 1024) / 8,
  uploadThroughput: (750 * 1024) / 8,
};

// CR-WALK-004 splits readiness from transfer. CR-WALK-005 sets the transfer ceiling.
const CEILINGS = {
  bytesGzip: 12_727_101,
  requests: 6,
  gameReadyMs: 60_000,
  frameP50: 16.9,
  frameP95: 33,
  longTasks: 0,
  heapRatio: 1.5,
};

function percentile(values, p) {
  if (values.length === 0) return null;
  const sorted = values.slice().sort((a, b) => a - b);
  return sorted[Math.min(sorted.length - 1, Math.floor(sorted.length * p))];
}

async function oneRun(index) {
  const browser = await chromium.launch({
    channel: process.env.PLAYWRIGHT_CHANNEL ?? "chrome",
    args: ["--enable-precise-memory-info", "--disable-dev-shm-usage"],
  });
  const context = await browser.newContext({ viewport: { width: 1280, height: 720 } });
  const page = await context.newPage();
  // The load itself is the measurement: a multi-MB wasm on Slow 4G needs minutes, not the
  // 30 s default.
  page.setDefaultTimeout(300_000);
  page.setDefaultNavigationTimeout(300_000);
  const logs = [];
  page.on("console", (message) => logs.push(`${message.type()}: ${message.text()}`));
  page.on("response", response => {
    if (response.status() >= 400) {
      // Keep errors attributable without copying query strings or credentials.
      logs.push(`error: HTTP ${response.status()} ${new globalThis.URL(response.url()).pathname}`);
    }
  });
  page.on("pageerror", (error) => logs.push(`pageerror: ${String(error)}`));

  const cdp = await context.newCDPSession(page);
  await cdp.send("Network.setCacheDisabled", { cacheDisabled: true });
  if (SLOW_LOAD) {
    await cdp.send("Network.emulateNetworkConditions", {
      offline: false,
      ...SLOW_4G,
      connectionType: "cellular4g",
    });
    await cdp.send("Emulation.setCPUThrottlingRate", { rate: 4 });
  }

  await page.addInitScript(() => {
    performance.setResourceTimingBufferSize(1_000);
    window.__fui0 = {
      firstFrame: null,
      longTasks: [],
      modelRequests: () => performance.getEntriesByType("resource")
        .filter((entry) => /\/assets\/models\/demo-[^/]+\.glb$/.test(entry.name))
        .map((entry) => ({
          name: entry.name.split("/").pop(),
          status: entry.responseStatus,
          bytes: entry.encodedBodySize,
          decoded: entry.decodedBodySize,
          startTime: entry.startTime,
          responseEnd: entry.responseEnd,
          duration: entry.duration,
        })),
    };
    new PerformanceObserver((list) => {
      for (const entry of list.getEntries()) window.__fui0.longTasks.push(entry.duration);
    }).observe({ type: "longtask", buffered: true });
    const tick = () => {
      const state = window.__walkGame?.state?.();
      if (state && state.frame > 0 && window.__fui0.firstFrame === null) {
        window.__fui0.firstFrame = performance.now();
        return;
      }
      requestAnimationFrame(tick);
    };
    requestAnimationFrame(tick);
  });

  await page.goto(URL, { waitUntil: "load" });
  await page.waitForFunction(() => window.__fui0.firstFrame !== null);
  // The frame can start before the demo's avatars finish loading. Take the memory baseline
  // when the game is playable, and leave the first-frame timestamp available for comparison.
  await page.waitForFunction((names) => {
    const game = window.__walkGame;
    const { look } = game.state();
    const complete = new Set(window.__fui0.modelRequests()
      .filter((request) => request.status === 200 && request.bytes > 0)
      .map((request) => request.name));
    return names.every((name) => complete.has(name)) && look.gltf && look.graph
      && look.players === game.inventory().figures + 1
      && look.targets > 0 && look.targets === look.wired;
  }, Object.keys(MODEL_BYTES), { polling: 250 });

  const load = await page.evaluate(() => {
    const playable = performance.now();
    const state = window.__walkGame.state();
    const entries = performance.getEntriesByType("resource");
    const resources = entries
      .filter((entry) => /\/pkg\/walk_game(?:_bg\.wasm|\.js)$/.test(entry.name))
      .map((entry) => ({
        name: entry.name.split("/").pop(),
        transfer: entry.encodedBodySize,
        decoded: entry.decodedBodySize,
        duration: entry.duration,
        responseEnd: entry.responseEnd,
      }));
    const wasm = resources.find((entry) => entry.name.endsWith(".wasm"));
    const nav = performance.getEntriesByType("navigation")[0];
    return {
      navigationToReadyMs: playable,
      firstInteractiveMs: window.__fui0.firstFrame,
      firstFrameAfterWasmMs: wasm ? window.__fui0.firstFrame - wasm.responseEnd : null,
      gameReadyMs: wasm ? playable - wasm.responseEnd : null,
      domContentLoadedMs: nav?.domContentLoadedEventEnd ?? null,
      loadEventMs: nav?.loadEventEnd ?? null,
      resources,
      requestCount: resources.length,
      transferTotal: resources.reduce((sum, entry) => sum + entry.transfer, 0),
      heapFirstLoad: performance.memory ? performance.memory.usedJSHeapSize : null,
      longTasks: window.__fui0.longTasks.filter((duration) => duration > 50).length,
      floor: state.floor,
      roomsOnFloor: state.roomsOnFloor,
      loadedLevels: state.loadedLevels,
    };
  });

  // The frame gate compares to a vsync baseline: measure unthrottled, as the ADR's basis does.
  await cdp.send("Emulation.setCPUThrottlingRate", { rate: 1 });
  if (SLOW_LOAD) {
    await cdp.send("Network.emulateNetworkConditions", {
      offline: false,
      latency: 0,
      downloadThroughput: -1,
      uploadThroughput: -1,
    });
  }
  const frames = await page.evaluate(
    () =>
      new Promise((resolve) => {
        const deltas = [];
        let longTasks = 0;
        const observer = new PerformanceObserver((list) => {
          longTasks += list.getEntries().length;
        });
        observer.observe({ type: "longtask" });
        const started = performance.now();
        let last = null;
        const tick = (now) => {
          if (last !== null) deltas.push(now - last);
          last = now;
          if (performance.now() - started < 10_000) requestAnimationFrame(tick);
          else {
            observer.disconnect();
            resolve({ deltas, longTasks });
          }
        };
        requestAnimationFrame(tick);
      }),
  );

  // The soak: the app keeps rendering; heap growth over five minutes is the leak subject.
  const soakStarted = Date.now();
  await page.waitForTimeout(SOAK_MS);
  const heapAfterSoak = await page.evaluate(() => performance.memory.usedJSHeapSize);
  const soakMs = Date.now() - soakStarted;

  // Use the keyboard directory for twenty verified floor changes around the lobby.
  await page.mouse.click(100, 660);
  await page.keyboard.press("Escape");
  const heapBeforeChanges = heapAfterSoak;
  const startingFloor = await page.evaluate(() => window.__walkGame.state().floor);
  const visited = [];
  const transitions = [];
  await page.keyboard.press("F3");
  await page.waitForFunction(() => window.__walkGame.ui().directory.open);
  for (let i = 0; i < 20; i += 1) {
    const down = i % 2 === 0;
    const floor = startingFloor + Number(down);
    const transitionStart = Date.now();
    await page.keyboard.press(down ? "ArrowDown" : "ArrowUp");
    await page.waitForTimeout(45);
    await page.keyboard.press("Enter");
    await page.waitForFunction((floor) => {
      const game = window.__walkGame;
      return game.state().floor === floor && game.inventory().floor === floor;
    }, floor);
    visited.push(floor);
    transitions.push({ floor, ms: Date.now() - transitionStart });
  }
  await page.keyboard.press("Escape");
  await page.waitForFunction(() => !window.__walkGame.ui().directory.open);
  await page.waitForFunction(() => {
    const game = window.__walkGame;
    const { look } = game.state();
    return look.players === game.inventory().figures + 1
      && look.targets > 0 && look.targets === look.wired;
  });
  const afterChanges = await page.evaluate(() => ({
    heap: performance.memory.usedJSHeapSize,
    state: window.__walkGame.state(),
    modelRequests: window.__fui0.modelRequests(),
  }));

  const adapter = logs.find((line) => line.includes("AdapterInfo")) ?? null;
  const errors = logs.filter((line) => line.startsWith("error:") || line.startsWith("pageerror:"));

  await context.close();
  await browser.close();

  const sorted = frames.deltas.slice();
  return {
    run: index,
    network: SLOW_LOAD ? "slow-4g" : "normal",
    load,
    frames: {
      samples: sorted.length,
      p50: percentile(sorted, 0.5),
      p95: percentile(sorted, 0.95),
      longTasks: frames.longTasks,
    },
    soak: {
      ms: soakMs,
      heap: heapAfterSoak,
      ratio: load.heapFirstLoad ? heapAfterSoak / load.heapFirstLoad : null,
    },
    floorChanges: {
      count: visited.length,
      visited,
      transitions,
      heapBefore: heapBeforeChanges,
      heapAfter: afterChanges.heap,
      // The ADR's row is "heap after 5 min and after 20 floor changes <= 1.5x first-load heap".
      ratio: load.heapFirstLoad ? afterChanges.heap / load.heapFirstLoad : null,
      floor: afterChanges.state.floor,
      loadedLevels: afterChanges.state.loadedLevels,
    },
    modelRequests: afterChanges.modelRequests,
    modelTransfer: afterChanges.modelRequests.reduce((sum, entry) => sum + entry.bytes, 0),
    adapter,
    errors,
  };
}

function summarize() {
  const results = JSON.parse(readFileSync(OUT, "utf8"));
  const runs = results.runs;
  const metric = (label, values, ceiling, unit, gate) => {
    const clean = values.filter((value) => value !== null && value !== undefined);
    if (clean.length === 0) {
      console.log(`${label}: no data`);
      return false;
    }
    const median = percentile(clean, 0.5);
    const min = Math.min(...clean);
    const max = Math.max(...clean);
    const verdict = gate ? (median <= ceiling ? "PASS" : "MISS") : "record";
    const limit = gate ? ` ceiling ${ceiling} ${unit}` : "";
    console.log(
      `${label}: median ${Number(median).toFixed(2)} ${unit} (min ${Number(min).toFixed(2)}, max ${Number(max).toFixed(2)})${limit} -> ${verdict}`,
    );
    return clean.length === values.length && median <= ceiling;
  };
  console.log(`F-UI0 — ${runs.length} run(s), out ${OUT}`);
  const slow = runs.filter((r) => r.network === "slow-4g");
  const normal = runs.filter((r) => r.network === "normal");
  const bytesPass = metric("bytes gzip (wasm+js)", runs.map((r) => r.load.transferTotal), CEILINGS.bytesGzip, "B", true);
  const requestsPass = metric("request count", runs.map((r) => r.load.requestCount), CEILINGS.requests, "", true);
  for (const [label, group] of [["Slow 4G", slow], ["ordinary connection", normal]]) {
    metric(`navigation to first frame (${label})`, group.map((r) => r.load.firstInteractiveMs), null, "ms", false);
    metric(`wasm fetched to first frame (${label})`, group.map((r) => r.load.firstFrameAfterWasmMs), null, "ms", false);
  }
  const readinessPass = metric("wasm fetched to game ready (Slow 4G)", slow.map((r) => r.load.gameReadyMs), CEILINGS.gameReadyMs, "ms", true);
  metric("wasm fetched to game ready (ordinary connection)", normal.map((r) => r.load.gameReadyMs), null, "ms", false);
  metric("demo models transferred", runs.map((r) => r.modelTransfer), null, "B", false);
  const frameP50Pass = metric("frame p50", slow.map((r) => r.frames.p50), CEILINGS.frameP50, "ms", true);
  const frameP95Pass = metric("frame p95", slow.map((r) => r.frames.p95), CEILINGS.frameP95, "ms", true);
  metric("long tasks over 50 ms (steady frames)", slow.map((r) => r.frames.longTasks), CEILINGS.longTasks, "", true);
  const soakPass = metric("heap ratio after 5-minute soak", slow.map((r) => r.soak.ms >= 300_000 ? r.soak.ratio : null), CEILINGS.heapRatio, "x", true);
  const floorHeapPass = metric("heap ratio after 20 floor changes", slow.map((r) => r.floorChanges.count === 20 ? r.floorChanges.ratio : null), CEILINGS.heapRatio, "x", true);
  const modelPasses = runs.map((run) => {
    const requests = run.modelRequests ?? [];
    const modelsOnce = requests.length === Object.keys(MODEL_BYTES).length
      && Object.entries(MODEL_BYTES).every(([name, bytes]) => requests.some(
        (request) => request.name === name && request.status === 200 && request.bytes > 0 && (request.decoded ?? request.bytes) === bytes,
      ));
    console.log(`run ${run.run}: one successful transfer per model ${modelsOnce ? "PASS" : "MISS"}, floor changes ${run.floorChanges.count}, errors ${run.errors.length}, adapter ${run.adapter ? "logged" : "missing"}`);
    return modelsOnce && run.floorChanges.count === 20;
  });
  const modelsPass = runs.length > 0 && modelPasses.every(Boolean);
  const runtimePass = slow.length >= 5 && normal.some((r) => Number.isFinite(r.load.gameReadyMs))
    && bytesPass && requestsPass && readinessPass && frameP50Pass && frameP95Pass && soakPass
    && floorHeapPass && slow.every((r) => r.frames.longTasks === CEILINGS.longTasks);
  console.log(`@verify=BEVY-STARTUP.1 asset transfers: ${modelsPass ? "PASS" : "MISS"}`);
  console.log(`@verify=BEVY-STARTUP.2 F-UI0 budgets: ${runtimePass ? "PASS" : "MISS"}`);
  if (process.env.FUI0_VERIFY === "1" && !(modelsPass && runtimePass)) process.exitCode = 1;
}

async function main() {
  if (process.env.FUI0_SUMMARIZE) {
    summarize();
    return;
  }
  const count = Number(process.env.FUI0_RUNS ?? 5);
  let results = { runs: [] };
  try {
    results = JSON.parse(readFileSync(OUT, "utf8"));
  } catch {
    // first batch
  }
  for (let i = 0; i < count; i += 1) {
    const run = await oneRun(results.runs.length + 1);
    results.runs.push(run);
    writeFileSync(OUT, JSON.stringify(results, null, 2));
    console.log(JSON.stringify(run));
  }
}

await main();
