import { defineConfig } from "@playwright/test";
import { t } from "./timeouts";

// The specs run against the wasm artifact this branch built: `web/pkg/` is the local build
// (gitignored, never committed). The platform spec is the exception in what it needs — a real
// conveyor server behind the host's `/api` proxy (WALK_API, default 127.0.0.1:8951) — because
// its subject is the real action contract, not a mocked one.
export default defineConfig({
  testDir: ".",
  testMatch: /(world|building|ui|platform|destinations|verify|look|board)\.spec\.ts/,
  // A measurement and triage knob (the workflow's `e2e_grep` dispatch input): run a subset by
  // title. Empty runs the suite the way every ordinary push does.
  grep: process.env.E2E_GREP ? new RegExp(process.env.E2E_GREP) : undefined,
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
    // SwiftShader shades every pixel on the CPU, so CI reduces the device scale: the backing
    // store becomes 320x180 (a sixteenth of the pixels) while the logical viewport — and every
    // rectangle the app publishes (it divides by `inverse_scale_factor`) — stays 1280x720.
    deviceScaleFactor: Number(process.env.E2E_DEVICE_SCALE ?? (process.env.CI ? 0.25 : 1)),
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
