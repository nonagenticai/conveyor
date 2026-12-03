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
//   FUI0_SUMMARIZE=1 FUI0_OUT=fui0-results.json node fui0.mjs
//
// The page must be served at FUI0_URL (the e2e server.mjs); the artifact is the CI build.

const URL = process.env.FUI0_URL ?? "http://127.0.0.1:8977/";
const OUT = process.env.FUI0_OUT ?? "fui0-results.json";
const SOAK_MS = Number(process.env.FUI0_SOAK_MS ?? 300_000);

// Lighthouse's Slow 4G: 1.6 Mbps down, 750 kbps up, 150 ms RTT.
const SLOW_4G = {
  latency: 150,
  downloadThroughput: (1.6 * 1024 * 1024) / 8,
  uploadThroughput: (750 * 1024) / 8,
};

// The pre-registered ceilings (ADR 0026, F-UI0 pre-registration).
const CEILINGS = {
  bytesGzip: 6.0 * 1024 * 1024,
  requests: 6,
  coldLoadMs: 4000,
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
  page.on("pageerror", (error) => logs.push(`pageerror: ${String(error)}`));

  const cdp = await context.newCDPSession(page);
  await cdp.send("Network.setCacheDisabled", { cacheDisabled: true });
  await cdp.send("Network.emulateNetworkConditions", {
    offline: false,
    latency: SLOW_4G.latency,
    downloadThroughput: SLOW_4G.downloadThroughput,
    uploadThroughput: SLOW_4G.uploadThroughput,
    connectionType: "cellular4g",
  });
  await cdp.send("Emulation.setCPUThrottlingRate", { rate: 4 });

  await page.addInitScript(() => {
    window.__fui0 = { firstFrame: null, longTasks: [] };
    new PerformanceObserver((list) => {
      for (const entry of list.getEntries()) window.__fui0.longTasks.push(entry.duration);
    }).observe({ type: "longtask", buffered: true });
    const tick = () => {
      const state = window.__walkGame?.state?.();
      if (state && state.frame > 0 && window.__fui0.firstFrame === null) {
        window.__fui0.firstFrame = performance.now();
      }
      requestAnimationFrame(tick);
    };
    requestAnimationFrame(tick);
  });

  await page.goto(URL, { waitUntil: "load" });
  await page.waitForFunction(() => window.__walkGame?.state?.().frame > 0);

  const load = await page.evaluate(() => {
    const state = window.__walkGame.state();
    const resources = performance
      .getEntriesByType("resource")
      .filter((entry) => entry.name.endsWith(".wasm") || entry.name.endsWith(".js"))
      .map((entry) => ({
        name: entry.name.split("/").pop(),
        transfer: entry.transferSize,
        decoded: entry.decodedBodySize,
        duration: entry.duration,
      }));
    const nav = performance.getEntriesByType("navigation")[0];
    return {
      firstInteractiveMs: window.__fui0.firstFrame,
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

  // Give the canvas the focus a player's first click would (winit-web keyboard needs it), clear
  // any accidental selection, then 20 effective floor changes: ten down/up pairs around O1.
  await page.mouse.click(100, 660);
  await page.keyboard.press("Escape");
  const heapBeforeChanges = heapAfterSoak;
  for (let i = 0; i < 10; i += 1) {
    await page.keyboard.press("PageDown");
    await page.waitForTimeout(150);
    await page.keyboard.press("PageUp");
    await page.waitForTimeout(150);
  }
  const afterChanges = await page.evaluate(() => ({
    heap: performance.memory.usedJSHeapSize,
    state: window.__walkGame.state(),
  }));

  const adapter = logs.find((line) => line.includes("AdapterInfo")) ?? null;
  const errors = logs.filter((line) => line.startsWith("error:") || line.startsWith("pageerror:"));

  await context.close();
  await browser.close();

  const sorted = frames.deltas.slice();
  return {
    run: index,
    load,
    frames: {
      samples: sorted.length,
      p50: percentile(sorted, 0.5),
      p95: percentile(sorted, 0.95),
      longTasks: frames.longTasks,
    },
    soak: {
      ms: Date.now() - soakStarted,
      heap: heapAfterSoak,
      ratio: load.heapFirstLoad ? heapAfterSoak / load.heapFirstLoad : null,
    },
    floorChanges: {
      heapBefore: heapBeforeChanges,
      heapAfter: afterChanges.heap,
      // The ADR's row is "heap after 5 min and after 20 floor changes <= 1.5x first-load heap".
      ratio: load.heapFirstLoad ? afterChanges.heap / load.heapFirstLoad : null,
      floor: afterChanges.state.floor,
      loadedLevels: afterChanges.state.loadedLevels,
    },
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
      return;
    }
    const median = percentile(clean, 0.5);
    const min = Math.min(...clean);
    const max = Math.max(...clean);
    const verdict = gate ? (median <= ceiling ? "PASS" : "MISS") : "record";
    console.log(
      `${label}: median ${Number(median).toFixed(2)} ${unit} (min ${Number(min).toFixed(2)}, max ${Number(max).toFixed(2)}) ceiling ${ceiling} ${unit} -> ${verdict}`,
    );
  };
  console.log(`F-UI0 — ${runs.length} run(s), out ${OUT}`);
  metric("bytes gzip (wasm+js)", runs.map((r) => r.load.transferTotal), CEILINGS.bytesGzip, "B", true);
  metric("request count", runs.map((r) => r.load.requestCount), CEILINGS.requests, "", true);
  metric("cold load -> first interactive", runs.map((r) => r.load.firstInteractiveMs), CEILINGS.coldLoadMs, "ms", true);
  metric("frame p50", runs.map((r) => r.frames.p50), CEILINGS.frameP50, "ms", true);
  metric("frame p95", runs.map((r) => r.frames.p95), CEILINGS.frameP95, "ms", true);
  metric("long tasks over 50 ms (after first frames)", runs.map((r) => r.frames.longTasks), CEILINGS.longTasks, "", true);
  metric("heap ratio after same-run soak", runs.map((r) => r.soak.ratio), CEILINGS.heapRatio, "x", true);
  metric("heap ratio after 20 floor changes", runs.map((r) => r.floorChanges.ratio), CEILINGS.heapRatio, "x", true);
  for (const run of runs) {
    console.log(`run ${run.run}: floor ${run.load.floor} (${run.load.roomsOnFloor} rooms), errors ${run.errors.length}, adapter ${run.adapter ? "logged" : "missing"}`);
  }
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
