import { defineConfig } from "@playwright/test";

// The world spec runs against the wasm artifact bevy.yml built for this branch:
// `web/pkg/` is downloaded from the run's `walk-game-wasm` artifact before the suite starts
// (gitignored, never committed). The suite proves the app, not a fixture.
export default defineConfig({
  testDir: ".",
  testMatch: /(world|building|ui)\.spec\.ts/,
  timeout: 60_000,
  expect: { timeout: 15_000 },
  fullyParallel: false,
  workers: 1,
  reporter: [["list"]],
  use: {
    baseURL: "http://127.0.0.1:8977",
    channel: process.env.PLAYWRIGHT_CHANNEL ?? "chrome",
    viewport: { width: 1280, height: 720 },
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
