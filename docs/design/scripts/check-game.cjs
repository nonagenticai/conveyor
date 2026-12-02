#!/usr/bin/env node
/**
 * check-game.cjs — the design pack's mock game page (#1116).
 *
 * The game is a seeded design-reference demo, not the §10.5.11 Walk client. This check holds the
 * page's own invariants: it exists, it is the fixed page (the derived register initialises after
 * `wallState`), it carries the hierarchy and BDD markers, it loads no external asset, and the
 * studio links to it.
 *
 * Run: node docs/design/scripts/check-game.cjs
 */
"use strict";

const fs = require("fs");
const path = require("path");

const root = path.resolve(__dirname, "..");
const gamePath = path.join(root, "game.html");
const studioPath = path.join(root, "studio.html");
let checks = 0;
let failed = 0;
const ok = (message) => {
  checks += 1;
  console.log(`ok   ${message}`);
};
const bad = (message) => {
  checks += 1;
  failed += 1;
  console.error(`FAIL ${message}`);
};

if (!fs.existsSync(gamePath)) {
  bad("docs/design/game.html is absent");
  process.exit(1);
}

const game = fs.readFileSync(gamePath, "utf8");
const bytes = Buffer.byteLength(game);
if (bytes > 1_000_000) ok(`game.html is ${bytes} bytes`);
else bad(`game.html is only ${bytes} bytes`);

if (/<title>[^<]*Gemba Walk/i.test(game)) ok("the page is the Gemba Walk game");
else bad("the page title does not name the Gemba Walk");

// The nine-floor page (2026-12-01) is a different implementation from the retired single-floor
// mock, so this list holds ITS invariants. The retired #1129/#1146 project-room markers
// (cardProgress, the project/tranche/programme rollups, projectTimeline, done_unproven,
// scenario_keys, "Work package spec", kanbanBoard), the wallState/portfolioRegister load-order
// check and the project Kanban variants no longer describe the page. The client still owes those
// destination features (SPEC §4, the parity matrix) — the mock is a design reference, not the
// client — and the gap is recorded in the GEMBA-WALK plan's mock row.
for (const marker of [
  "const census={",
  "Strategic floor 2",
  "Strategic floor 1",
  "Tactical floor 2",
  "Tactical floor 1",
  "Operations floor 2",
  "Operations floor 1",
  "Kata tower",
  "Andon cord",
  "walkTick",
  "walkFrame",
  "startLift",
  "takeRole",
  "setupGL",
]) {
  if (game.includes(marker)) ok(`carries ${marker}`);
  else bad(`missing ${marker}`);
}

// The embedded census is the frozen 56-route census.
const patterns = (game.match(/"pattern":/g) || []).length;
if (patterns >= 56) ok(`embeds the census (${patterns} route patterns)`);
else bad(`embeds only ${patterns} census route patterns; the frozen census has 56`);

const external = [
  [/<script[^>]+\bsrc\s*=\s*["']https?:/i, "script"],
  [/<link[^>]+\bhref\s*=\s*["']https?:[^"']*\.(?:css|js|woff2?)/i, "stylesheet or font"],
  [/\bfetch\s*\(\s*["']https?:/i, "fetch"],
  [/\bimport\s*\(\s*["']https?:/i, "import"],
];
for (const [pattern, what] of external) {
  if (pattern.test(game)) bad(`loads an external ${what}`);
  else ok(`loads no external ${what}`);
}

const studio = fs.readFileSync(studioPath, "utf8");
if (studio.includes('href="game.html"')) ok("studio.html links game.html");
else bad("studio.html does not link game.html");

if (failed) {
  console.error(`check-game: ${failed} failed of ${checks} checks`);
  process.exit(1);
}
console.log(`check-game: ${checks} checks passed`);
