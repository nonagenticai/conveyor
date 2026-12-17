#!/usr/bin/env node
/*
 * check-roadmap.cjs — the studio's roadmap waves and deferred marker (REM.2).
 *
 * The logic is pure (`window.CONVEYOR_ROADMAP`), so this check loads it with a stubbed window
 * and drives fixtures: M3 deferred (badge + detail), shipped M8's wave, the 12 seed rows'
 * `meta.roadmap.waves` grouped under their owner/milestone/deliverable mapping, and the WBS
 * node lookup. It also asserts the wiring the pure functions cannot see: the pack loads
 * roadmap.js before v2.js and v2.js renders the deferred badge and the wave panels.
 *
 * Run: node docs/design/scripts/check-roadmap.cjs
 */
"use strict";

const fs = require("node:fs");
const path = require("node:path");

const ROOT = path.resolve(__dirname, "..", "..", "..");
const DESIGN = path.join(ROOT, "docs", "design");

global.window = {};
require(path.join(DESIGN, "roadmap.js"));
const R = global.window.CONVEYOR_ROADMAP;

const failures = [];
const ok = (label) => console.log(`ok   ${label}`);
const bad = (label) => {
  failures.push(label);
  console.log(`FAIL ${label}`);
};
const eq = (actual, expected, label) => {
  const a = JSON.stringify(actual);
  const e = JSON.stringify(expected);
  if (a === e) ok(label);
  else bad(`${label}: expected ${e}, got ${a}`);
};
const has = (haystack, needle, label) => {
  if (String(haystack).includes(needle)) ok(label);
  else bad(`${label}: missing ${JSON.stringify(needle)}`);
};

if (!R || typeof R.waveGroups !== "function") {
  console.log("FAIL window.CONVEYOR_ROADMAP.waveGroups is not exported");
  process.exit(1);
}

/* ------------------------------------------------------------------ fixtures */
const seed = JSON.parse(
  fs.readFileSync(path.join(ROOT, "seed", "programme.json"), "utf8"),
).projects;

const rows = seed
  .filter((row) => (row.meta || {}).roadmap || ["M3", "M8"].includes(row.key))
  .map((row) => ({
    id: `p-${row.key}`,
    key: row.key,
    name: row.name,
    status: row.status,
    meta: row.meta || {},
  }));

const wbs = [
  { id: "w-a", project_id: "p-M6", kind: "milestone", title: "Wave A — Foundation", status: "open" },
  { id: "w-m8", project_id: "p-M8", kind: "milestone", title: "Wave M8 — Strategy capability + studio roadmap", status: "done" },
  { id: "w-b", project_id: "p-W1", kind: "milestone", title: "Wave B — Content & web publishing", status: "open" },
  { id: "w-d", project_id: "p-M4", kind: "milestone", title: "Wave D — Pull demand generation", status: "open" },
  { id: "w-e", project_id: "p-M7", kind: "milestone", title: "Wave E — Deferred", status: "open" },
];

/* -------------------------------------------------------------- deferred M3 */
const m3 = rows.find((row) => row.key === "M3");
eq(R.projectDeferred(m3), true, "M3 is deferred from meta.deferred");
const m3detail = R.deferredDetail(m3);
eq(m3detail.deferred, true, "M3 deferred detail reports deferred");
eq(m3detail.to, 15, "M3 deferred detail names tranche 15");
has(R.deferralBadge(m3), 'data-deferred="true"', "M3 deferral badge carries the deferred marker");
has(R.deferralBadge(m3), "tranche 15", "M3 deferral badge names tranche 15");
eq(R.deferralBadge(rows.find((row) => row.key === "M8")), "", "M8 carries no deferred badge");

/* --------------------------------------------------- M8 shipped and waves */
const m8 = rows.find((row) => row.key === "M8");
eq(R.wavesOf(m8).map((w) => w.key), ["M8"], "M8 carries its wave M8");
const m8Panel = R.roadmapPanel(m8, rows, { esc: (v) => String(v), wbs });
has(m8Panel, 'data-wave="M8"', "M8 project panel renders Wave M8");
has(m8Panel, "Wave M8 — Strategy capability + studio roadmap", "M8 panel carries its milestone and WBS node");
has(m8Panel, "docs/plans/merqi/V2-ROADMAP.html", "M8 panel links the roadmap document");

const groups = R.waveGroups(rows, wbs);
eq(groups.map((g) => g.key), ["A", "M8", "B", "D", "E"], "waves render in roadmap order A/M8/B/D/E");
const byWave = Object.fromEntries(groups.map((g) => [g.key, g]));
eq(byWave.A.owner, "M6", "Wave A primary owner is M6");
eq(byWave.M8.owner, "M8", "Wave M8 primary owner is M8");
eq(byWave.B.owner, "W1", "Wave B primary owner is W1");
eq(byWave.D.owner, "M4", "Wave D primary owner is M4");
eq(byWave.E.owner, "M7", "Wave E primary owner is M7");
has(byWave.B.projects.join(","), "W1", "Wave B lists its owning project W1");
has(byWave.B.projects.join(","), "M5T", "Wave B lists M5T from meta.roadmap");
has(byWave.D.projects.join(","), "C1", "Wave D lists C1 from meta.roadmap");
eq(byWave.A.wbs.map((node) => node.id), ["w-a"], "Wave A maps its WBS milestone");
eq(byWave.B.wbs.map((node) => node.id), ["w-b"], "Wave B maps its WBS milestone");
has(byWave.B.deliverable, "blog pipeline", "Wave B names its deliverable");
const overview = R.overviewPanel(rows, { esc: (v) => String(v), wbs });
has(overview, 'data-testid="roadmap-waves"', "the overview table renders");
has(overview, 'data-wave="D"', "the overview table renders Wave D");
has(overview, "Wave D — Pull demand generation", "the overview table names the Wave D milestone");
has(overview, "data-wave-project=\"M5T\"", "the overview table renders member rows");
has(overview, "M6", "the overview table renders the Wave A owner");

/* ----------------------------------------------------------------- wiring */
const html = fs.readFileSync(path.join(DESIGN, "studio.html"), "utf8");
const iRoadmap = html.indexOf('src="roadmap.js"');
const iV2 = html.indexOf('src="v2.js"');
if (iRoadmap >= 0 && iV2 >= 0 && iRoadmap < iV2) {
  ok("studio.html loads roadmap.js before v2.js");
} else {
  bad("studio.html loads roadmap.js before v2.js");
}
const v2 = fs.readFileSync(path.join(DESIGN, "v2.js"), "utf8");
for (const needle of [
  "window.CONVEYOR_ROADMAP",
  "ROADMAP.deferralBadge(",
  "ROADMAP.projectDeferred(",
  "ROADMAP.roadmapPanel(",
  "ROADMAP.overviewPanel(",
]) {
  has(v2, needle, `v2.js calls ${needle}`);
}

if (failures.length) {
  console.log(`check-roadmap: FAILED (${failures.length})`);
  process.exit(1);
}
console.log(`check-roadmap: OK — ${failures.length} failures; M3 deferred, M8 wave, waves A/M8/B/D/E`);
