// Dedicated executable check for gap unit #3411 (MED.REC.6): execute the production frame script
// template embedded in apps/media/src/browser/record.rs under Node with a stubbed DOM.
//
// The raw `<script>` template is extracted from `inject_record_script`, configured with the
// public `__CONVEYOR_CFG__` JSON shape, and run in a vm context. It must complete and set
// `window.__conveyorFrameApplied` to the configured time (the marker the dedicated Rust test
// asserts on the written frame document). Offline and deterministic.
//
// Usage: node scripts/ci/tests/keybind_gap_3411/record_frame_script_check.mjs
// Exit 0 when the embedded script runs and marks the frame; 1 otherwise.

import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";
import vm from "node:vm";

const HERE = dirname(fileURLToPath(import.meta.url));
const RECORD_RS = resolve(HERE, "../../../../apps/media/src/browser/record.rs");

function fail(message) {
  console.error(`record_frame_script_check: ${message}`);
  process.exit(1);
}

try {
  const source = readFileSync(RECORD_RS, "utf8");
  const startMarker = 'let template = r###"';
  const start = source.indexOf(startMarker);
  if (start < 0) fail("record.rs does not declare the frame script template");
  const bodyStart = start + startMarker.length;
  const end = source.indexOf('"###;', bodyStart);
  if (end < 0) fail("record.rs frame script template is not closed");
  const template = source.slice(bodyStart, end);
  if (!template.includes("__CONVEYOR_CFG__")) {
    fail("the frame script template has no __CONVEYOR_CFG__ placeholder");
  }
  if (!template.includes("window.__conveyorFrameApplied=cfg.t;")) {
    fail("the frame script template does not set __conveyorFrameApplied");
  }
  const scriptMatch = /^<script>([\s\S]*)<\/script>$/.exec(template);
  if (!scriptMatch) fail("the frame script template is not wrapped in <script>...</script>");

  const cfg = {
    t: 42,
    post_load_delay_ms: 0,
    slow_mo_ms: 0,
    scroll: null,
    steps: [],
  };
  const script = scriptMatch[1].replace("__CONVEYOR_CFG__", JSON.stringify(cfg));
  const attributes = {};
  const document = {
    readyState: "complete",
    documentElement: {
      setAttribute(key, value) {
        attributes[key] = value;
      },
      style: {},
      scrollHeight: 1000,
    },
    body: { scrollHeight: 1000 },
    querySelector() {
      return null;
    },
    querySelectorAll() {
      return [];
    },
    addEventListener() {},
  };
  const window = { innerHeight: 800 };
  const context = {
    document,
    window,
    setTimeout,
    encodeURIComponent,
    console,
    JSON,
    Math,
  };
  vm.createContext(context);
  vm.runInContext(script, context);
  assert.equal(window.__conveyorFrameApplied, 42);
  assert.equal(typeof attributes["data-conveyor-warnings"], "string");
  console.log(
    `record_frame_script_check: embedded frame script ran and set __conveyorFrameApplied=${
      window.__conveyorFrameApplied
    }`,
  );
} catch (error) {
  fail(error && error.stack ? error.stack : String(error));
}
