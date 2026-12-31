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
const INTERACTION = /(world|ui|platform|destinations|verify|board|tenant|auth_session|studio|storyboard|jobs|wave1|wave2|wave3|wave4|wave5|wave6|wave7|wave8)\.spec\.ts/;
const RENDER = /(look|building|profile)\.spec\.ts/;
const QUALITY = process.env.E2E_QUALITY ?? "low";
const LOW = QUALITY === "low" ? { extraHTTPHeaders: { "x-walk-profile": "low" } } : {};
// The scenarios whose subject is frame-rate-bound movement or a full keyboard traversal. At the
// runner's ~1 s/frame (SwiftShader): the three look movement/collision scenarios exceed their
// 720 s budgets (12.1 min each, run 47428364105); the two demo scenarios exceed their own 60/85 s
// budgets (WALK-DEMO.1 57.7 s, WALK-DEMO.2 1.4 min, run 47495091196) although they pass in 9.1 s
// and 43.6 s on GPU Chrome; and P4.2's 71-room traversal exceeded even a 90-min budget after
// 56 rooms took 60 min (run 47428364105) — it passes in ~48 s on GPU Chrome. The unit's goal names
// them with their budgets instead of leaving the dispatch red; `--project=frame` runs them at
// full quality on a GPU workstation, and the JSON report carries this metadata in
// `config.projects[]` (the recorded exclusion).
const FRAME_BOUND =
  /map stair directions|the top floor guard|walk beside the customer chair|a station stops the avatar|a wall slides instead of sticking|a floor change rebuilds the collision map|the published game walks down the stairwell|a colleague stops the avatar|every floor and room is reachable by keyboard/;
const FRAME_PROJECT = {
  name: "frame",
  testMatch: /(look|building|profile|demo\.world|ui)\.spec\.ts/,
  grep: FRAME_BOUND,
  default: false,
  metadata: {
    frameBound: true,
    verify: ["P1.1", "P1.2", "P1.3", "WALK-DEMO.1", "WALK-DEMO.2", "P4.2"],
    budgetsMs: { look: 720_000, demo: 85_000, keyboard: 5_400_000 },
    evidence: "runs 47428364105, 47495091196; local GPU Chrome passes",
  },
};
// A dispatch may run one project at a time (`E2E_PROJECT`, the workflow's `e2e_project` input).
// Measured post-fix the interaction set (22 tests) runs 1.5 h and the render set (15 tests) 48 min,
// each well inside the 240-min job; the split stays because the earlier measurement run 47495091196
// (21 of 40 tests in 236 min) and the ~2x run-to-run variance leave each half with large headroom
// and make a triage re-run cheap. The suite command stays exactly `npm run e2e`; the selection is
// an env constant, never a CLI flag.
const PROJECT = process.env.E2E_PROJECT ?? "all";
const INTERACTION_PROJECT = {
  name: "interaction",
  testMatch: INTERACTION,
  use: LOW,
  grepInvert: FRAME_BOUND,
};
const RENDER_PROJECT = { name: "render", testMatch: RENDER, grepInvert: FRAME_BOUND };
export default defineConfig({
  testDir: ".",
  // Playwright cleans its output directory at the start of every run. The measurement (#1581)
  // writes test-results/perf.json beside the report; with the default outputDir that file was
  // deleted when the suite started (measured: run 47421357876 uploaded only report.json). The
  // per-test artefacts (traces) keep their own subdirectory so nothing outside it is touched.
  outputDir: "test-results/artifacts",
  // One project per quality profile; a dispatch selects one at a time (E2E_PROJECT). Neither
  // project collects the frame-bound set (grepInvert); the `frame` project holds exactly those
  // titles and is never selected by a default run — it exists so the exclusion is recorded in
  // the report and the specs stay runnable (`--project=frame`) on a GPU workstation.
  projects: SMOKE
    ? [RENDER_PROJECT, FRAME_PROJECT]
    : PROJECT === "interaction"
      ? [INTERACTION_PROJECT, FRAME_PROJECT]
      : PROJECT === "render"
        ? [RENDER_PROJECT, FRAME_PROJECT]
        : [INTERACTION_PROJECT, RENDER_PROJECT, FRAME_PROJECT],
  // A measurement and triage knob (the workflow's `e2e_grep` dispatch input): run a subset by
  // title from either profile. Without it the smoke profile is its measured-green set — the
  // LOOK read specs, "the look is inspectable" and the two building specs. LOOK.1.2 (keyboard
  // movement) passes in the full profile (2.9 min, run 47428364105); the frame-bound scenarios
  // that do not fit the software renderer are the FRAME_BOUND set above.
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
  // (#1482), written where the job uploads `test-results/`. The JUnit report is the `test:web`
  // proof route `scenario-attest` reads at the PR head. A CLI --reporter would replace these,
  // so the jobs never pass one.
  reporter: [
    ["list"],
    ["json", { outputFile: "test-results/report.json" }],
    ["junit", { outputFile: "test-results/junit-touch.xml" }],
  ],
  use: {
    baseURL: "http://127.0.0.1:8977",
    channel: process.env.PLAYWRIGHT_CHANNEL ?? "chrome",
    viewport: { width: 1280, height: 720 },
    // Do not sub-scale the device here. The former CI default of 0.5 did not halve the rendered
    // pixels — Chrome's CDP emulation left the canvas pixel box at 1280x720 — it only made
    // Bevy's logical window physical/scale = 2560x1440, so `ui()` published every rectangle in
    // the doubled space while the specs treated it as CSS pixels: each full-width control's
    // centre became x=1280, the canvas's right edge, and the click landed outside the canvas
    // (measured in run 47428364105's traces: the lane picker `[56, 642, 2448, 38]`, the feedback
    // fields `[42, …, 2476, …]`; board P2.2, destinations P6.3 and ui P4.1 all failed on it).
    // At 1 the physical, logical and CSS spaces coincide, at no extra rendered cost.
    deviceScaleFactor: Number(process.env.E2E_DEVICE_SCALE ?? 1),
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
