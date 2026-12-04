import { defineConfig } from "@playwright/test";
import { t } from "./timeouts";

// The specs run against the wasm artifact this branch built: `web/pkg/` is the local build
// (gitignored, never committed). The platform spec is the exception in what it needs — a real
// conveyor server behind the host's `/api` proxy (WALK_API, default 127.0.0.1:8951) — because
// its subject is the real action contract, not a mocked one.
// Two profiles, sized from measurement (#1482). The runner has no GPU, so Chrome renders on
// ANGLE/SwiftShader: protocol calls cost 5–20 s and the full suite needs 2.5–4 h with three
// interaction specs still timing out at 20x budgets (measured 2026-12-04, runs 47343118647 and
// 47356343823). The per-push profile is the render/boot smoke — the look and building specs,
// which passed every CI run — and the full suite runs on demand (`E2E_PROFILE=full`, the
// workflow's dispatch). A spec failing in either profile fails the job — the harness's second
// case pins the exit propagation.
//
// #1581 splits the full profile into projects. The interaction specs assert ECS/UI state, not
// pixels, so they boot the app's test-only low render profile (no MSAA, no fragment passes, no
// shadows, unlit materials); the look and building specs assert what the renderer draws and
// stay full quality. The project's header is the only switch: `e2e/server.mjs` turns it into
// the page global, and a request without it boots full. `E2E_QUALITY=full` turns the low
// profile off for one run (triage), never on for the render project.
const SMOKE = (process.env.E2E_PROFILE ?? "full") === "smoke";
const INTERACTION = /(world|ui|platform|destinations|verify|board|tenant)\.spec\.ts/;
const RENDER = /(look|building|profile)\.spec\.ts/;
const QUALITY = process.env.E2E_QUALITY ?? "low";
const LOW = QUALITY === "low" ? { extraHTTPHeaders: { "x-walk-profile": "low" } } : {};
export default defineConfig({
  testDir: ".",
  // Playwright cleans its output directory at the start of every run. The measurement (#1581)
  // writes test-results/perf.json beside the report; with the default outputDir that file was
  // deleted when the suite started (measured: run 47421357876 uploaded only report.json). The
  // per-test artefacts (traces) keep their own subdirectory so nothing outside it is touched.
  outputDir: "test-results/artifacts",
  // One project per quality profile, so a dispatch runs both in one suite and the report keeps
  // each spec's duration under its own project.
  projects: SMOKE
    ? [{ name: "render", testMatch: RENDER }]
    : [
        { name: "interaction", testMatch: INTERACTION, use: LOW },
        { name: "render", testMatch: RENDER },
      ],
  // A measurement and triage knob (the workflow's `e2e_grep` dispatch input): run a subset by
  // title from either profile. Without it the smoke profile is its measured-green set — the
  // LOOK read specs, "the look is inspectable" and the two building specs. LOOK.1.2 (keyboard
  // movement) and every interaction spec stay in the full profile: they need a GPU and time out
  // at 20x budgets even on SwiftShader.
  grep: process.env.E2E_GREP
    ? new RegExp(process.env.E2E_GREP)
    : SMOKE
      ? /@verify=LOOK\.(1\.1|2\.1|3\.1|4\.1)|the look is inspectable|P3\.1 every level|P3\.2 the zone/
      : undefined,
  // Both budgets are scaled by `timeouts.ts`: the CI runner has no GPU and its frames cost an
  // order of magnitude more (#1482's first run measured 6–16 s per protocol call).
  timeout: t(60_000),
  expect: { timeout: t(15_000) },
  fullyParallel: false,
  workers: 1,
  // The list output is the run's log; the JSON report is the artefact the bevy workflow records
  // (#1482), written where the job uploads `test-results/`. A CLI --reporter would replace this
  // pair, so the job never passes one.
  reporter: [["list"], ["json", { outputFile: "test-results/report.json" }]],
  use: {
    baseURL: "http://127.0.0.1:8977",
    channel: process.env.PLAYWRIGHT_CHANNEL ?? "chrome",
    viewport: { width: 1280, height: 720 },
    // SwiftShader shades every pixel on the CPU, so CI halves the device scale: the backing
    // store becomes 640x360 while the logical viewport — and every rectangle the app publishes
    // (it divides by `inverse_scale_factor`) — stays 1280x720. Measured 2026-12-04: 0.25 was
    // slower than 0.5, so the pixel count is not the dominant CI cost and 0.5 stays.
    deviceScaleFactor: Number(process.env.E2E_DEVICE_SCALE ?? (process.env.CI ? 0.5 : 1)),
    launchOptions: { args: ["--enable-precise-memory-info"] },
    trace: "retain-on-failure",
  },
  webServer: {
    command: "node server.mjs",
    url: "http://127.0.0.1:8977/index.html",
    reuseExistingServer: !process.env.CI,
    // The server pre-compresses the wasm (49 MB) before it listens: the compression is paid
    // once at startup, never inside a measured load.
    timeout: 120_000,
  },
});
