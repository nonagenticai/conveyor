import { chromium } from "@playwright/test";
import { mkdirSync, writeFileSync } from "node:fs";
import { dirname, resolve } from "node:path";

// #1581's measurement: what the game costs on the CI runner's software renderer, arm by arm.
//
// The F-UI0 harness (`fui0.mjs`) measures the product on a GPU machine and is the
// pre-registered ADR 0026 artefact — it is not changed here. This script answers a different
// question: how many milliseconds one app frame costs under SwiftShader, with and without the
// test-only low profile, and what one CDP protocol call costs while the renderer is busy.
//
// Frame cost is read from `state().frame` change timestamps, not rAF deltas: rAF keeps ticking
// at the vsync cadence even when the app is behind, so an rAF-only sampler flatters a slow
// renderer. Both are recorded; the app-frame number is the one the budget uses.
//
// Usage (the page must be served at PERF_URL; `e2e/server.mjs` does it):
//   PLAYWRIGHT_CHANNEL=chromium node perf.mjs
//   PERF_OUT=test-results/perf.json PERF_SAMPLE_MS=5000 PERF_PROBES=20 node perf.mjs

const URL = process.env.PERF_URL ?? "http://127.0.0.1:8977/";
const OUT = process.env.PERF_OUT ?? "test-results/perf.json";
const SAMPLE_MS = Number(process.env.PERF_SAMPLE_MS ?? 5000);
const BOOT_TIMEOUT_MS = Number(process.env.PERF_BOOT_TIMEOUT_MS ?? 600_000);
const PROBES = Number(process.env.PERF_PROBES ?? 20);
const DEVICE_SCALE = Number(process.env.E2E_DEVICE_SCALE ?? (process.env.CI ? 0.5 : 1));

// The arms the workflow measures: the product's full quality and the interaction project's
// low profile. Each arm is a fresh context, so nothing from one arm warms the next.
const ARMS = [
  { name: "full", profile: null },
  { name: "low", profile: "low" },
];

function percentile(values, p) {
  if (values.length === 0) return null;
  const sorted = values.slice().sort((a, b) => a - b);
  return Number(sorted[Math.min(sorted.length - 1, Math.floor(sorted.length * p))].toFixed(2));
}

function summarize(values) {
  return {
    count: values.length,
    p50: percentile(values, 0.5),
    p95: percentile(values, 0.95),
    min: percentile(values, 0),
    max: percentile(values, 1),
  };
}

async function boot(page) {
  await page.goto(URL);
  await page.waitForFunction(
    () => window.__walkGame !== undefined && window.__walkGame.state().frame > 0,
    undefined,
    { timeout: BOOT_TIMEOUT_MS },
  );
}

// One in-page sampler: app-frame period from `state().frame` changes, plus the raw rAF deltas
// for the cross-check. Both stop before the protocol probes so they do not compete with them.
async function sampleFrames(page, duration) {
  return page.evaluate((duration) => new Promise((resolve) => {
    const frameMs = [];
    const raf = [];
    let live = true;
    let last = null;
    const onRaf = (t) => {
      if (!live) return;
      raf.push(t);
      requestAnimationFrame(onRaf);
    };
    requestAnimationFrame(onRaf);
    const timer = setInterval(() => {
      const now = performance.now();
      const frame = window.__walkGame.state().frame;
      if (last === null) {
        last = { frame, at: now };
        return;
      }
      if (frame !== last.frame) {
        frameMs.push((now - last.at) / (frame - last.frame));
        last = { frame, at: now };
      }
    }, 250);
    setTimeout(() => {
      live = false;
      clearInterval(timer);
      const rafMs = [];
      for (let i = 1; i < raf.length; i += 1) rafMs.push(raf[i] - raf[i - 1]);
      resolve({ frameMs, rafMs });
    }, duration);
  }), duration);
}

// One CDP round trip per probe, Node-side timed: the cost the suite's assertions pay when the
// renderer owns the main thread.
async function protocol(page, probe) {
  const ms = [];
  for (let i = 0; i < PROBES; i += 1) {
    const started = performance.now();
    await page.evaluate(probe);
    ms.push(performance.now() - started);
  }
  return summarize(ms);
}

async function adapter(page) {
  return page.evaluate(() => {
    const canvas = document.createElement("canvas");
    const gl = canvas.getContext("webgl2");
    if (!gl) return "no-webgl2";
    const info = gl.getExtension("WEBGL_debug_renderer_info");
    return info ? gl.getParameter(info.UNMASKED_RENDERER_WEBGL) : gl.getParameter(gl.RENDERER);
  });
}

async function runArm(browser, arm) {
  const context = await browser.newContext({
    viewport: { width: 1280, height: 720 },
    deviceScaleFactor: DEVICE_SCALE,
    ...(arm.profile ? { extraHTTPHeaders: { "x-walk-profile": arm.profile } } : {}),
  });
  const page = await context.newPage();
  page.setDefaultTimeout(BOOT_TIMEOUT_MS);
  page.setDefaultNavigationTimeout(BOOT_TIMEOUT_MS);
  try {
    await boot(page);
    const profile = await page.evaluate(() => window.__walkGame.profile());
    // A silent injection failure would make both arms measure the same app.
    if ((arm.profile ?? "full") !== profile.profile) {
      throw new Error(`arm ${arm.name} asked for ${arm.profile ?? "full"}, the app booted ${profile.profile}`);
    }
    const renderer = await adapter(page);
    const frames = await sampleFrames(page, SAMPLE_MS);
    const state = await protocol(page, () => window.__walkGame.state());
    const ui = await protocol(page, () => window.__walkGame.ui());
    return {
      name: arm.name,
      profile: profile.profile,
      renderer,
      frame_ms: summarize(frames.frameMs),
      raf_ms: summarize(frames.rafMs),
      protocol_ms: { state, ui },
    };
  } finally {
    await context.close();
  }
}

const browser = await chromium.launch({
  channel: process.env.PLAYWRIGHT_CHANNEL ?? (process.env.CI ? "chromium" : "chrome"),
  args: ["--enable-precise-memory-info", "--disable-dev-shm-usage"],
});
try {
  const arms = [];
  for (const arm of ARMS) {
    const measured = await runArm(browser, arm);
    arms.push(measured);
    console.log(
      `arm ${measured.name}: frame p50 ${measured.frame_ms.p50} ms p95 ${measured.frame_ms.p95} ms ` +
        `(${measured.frame_ms.count} samples); state() p50 ${measured.protocol_ms.state.p50} ms; ` +
        `ui() p50 ${measured.protocol_ms.ui.p50} ms; ${measured.renderer}`,
    );
  }
  const report = {
    url: URL,
    measured_at: new Date().toISOString(),
    sample_ms: SAMPLE_MS,
    probes: PROBES,
    device_scale: DEVICE_SCALE,
    arms,
  };
  const out = resolve(OUT);
  mkdirSync(dirname(out), { recursive: true });
  writeFileSync(out, `${JSON.stringify(report, null, 2)}\n`);
  console.log(`wrote ${out}`);
} finally {
  await browser.close();
}
