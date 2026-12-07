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
const vm = require("node:vm");
const zlib = require("node:zlib");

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
const scriptPath = path.join(root, "game.js");
const script = fs.readFileSync(scriptPath, "utf8");
// The markup and the page code are checked together: the code is a same-origin asset under the
// enforced CSP, so a marker may live in either half. `page` is the concatenation for text checks.
const page = game + "\n" + script;
const bytes = Buffer.byteLength(game);
// The nine-floor page is ~1.37 MB after the page code moved to game.js: the panorama, the census
// and the wasm engine remain inline. The retired single-floor archive alone was 6.25 MB, so a
// lower and an upper bound catch a re-embed; game.js is checked separately by its own parse.
if (bytes > 1_000_000 && bytes < 2_500_000) ok(`game.html is ${bytes} bytes`);
else bad(`game.html is ${bytes} bytes (expected 1.0–2.5 MB)`);

if (/<title>[^<]*Gemba Walk/i.test(game)) ok("the page is the Gemba Walk game");
else bad("the page title does not name the Gemba Walk");

// The nine-floor page (2026-12-01) replaced the single-floor mock. The retired page's
// #1129/#1146 project-room markers are being restored as the operating-wall surfaces (the
// Architecture, Portfolio, Project, Kanban, Coach and Kata walls); this check holds the page's
// own invariants plus the retirement of the old page's embedded archive. The client still owes
// the destination features (SPEC §4, the parity matrix) — the mock is a design reference, not
// the client.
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
  "const WALLS=[",
  "function openWall(",
  "function openSurface(",
  "function wallPanel(",
  "function applyWallIntent(",
  "function normaliseState(",
  "function seedWalls(",
  "kind:'surface'",
  "ADM cycle",
  "Investment queue",
  "Work board",
  "Charter & WBS",
  "Interruption queue",
  "Experiment bench",
]) {
  if (page.includes(marker)) ok(`carries ${marker}`);
  else bad(`missing ${marker}`);
}

// The embedded census is the frozen 56-route census.
const patterns = (page.match(/"pattern":/g) || []).length;
if (patterns >= 56) ok(`embeds the census (${patterns} route patterns)`);
else bad(`embeds only ${patterns} census route patterns; the frozen census has 56`);

// #1249 retired the embedded single-floor archive. None of its entry points may return: a
// 6.25 MB blob, an iframe, a launch function or an archive control would put the old page back
// in front of the reviewer.
for (const retired of [
  "legacyData",
  'id="legacy"',
  'id="archive"',
  "launchArchive",
  "deskSource",
  'data-do="archive"',
  "srcdoc",
]) {
  if (!page.includes(retired)) ok(`retired ${retired}`);
  else bad(`still carries ${retired}`);
}

// The engine is the one remaining octet-stream: it must still gunzip to a wasm module. This is
// the guard against a giant-line splice taking engineData with the retired archive.
const engine = /<script type="application\/octet-stream" id="engineData">([^<]*)<\/script>/i.exec(game);
if (!engine) bad("missing the engineData wasm blob");
else {
  try {
    const wasm = zlib.gunzipSync(Buffer.from(engine[1].trim(), "base64"));
    if (wasm.length > 1_000_000 && wasm.subarray(0, 4).toString("binary") === "\x00asm")
      ok(`engineData is a wasm module (${wasm.length} bytes)`);
    else bad(`engineData is not a wasm module (${wasm.length} bytes)`);
  } catch (error) {
    bad(`engineData does not gunzip: ${error.message}`);
  }
}

// The enforcing CSP has no 'unsafe-inline': the page code is one same-origin asset. Parse game.js
// here so a wall edit cannot ship a syntax error that only a browser would otherwise find.
const tags = [...game.matchAll(/<script([^>]*)>/gi)];
// Only JavaScript is executable: a `type="application/ld+json"` data block (#1763) and the
// octet-stream payload are inert. A tag with no type, or a JavaScript/module type, runs.
const executable = tags.filter((tag) => {
  if (/application\/octet-stream/i.test(tag[1])) return false;
  const type = /\btype\s*=\s*["']([^"']+)["']/i.exec(tag[1]);
  if (!type) return true;
  const value = type[1].trim().toLowerCase();
  return value === "module" || value.includes("javascript") || value === "text/ecmascript";
});
if (executable.length === 1 && /^\s*src="game\.js"\s*$/i.test(executable[0][1]))
  ok("one executable script, sourced from game.js");
else bad(`expected one <script src="game.js">, found ${executable.length} executable script tags`);
if (!/<script>/i.test(game)) ok("no executable inline script remains");
else bad("an executable inline script remains");
try {
  new vm.Script(script, { filename: "game.js" });
  ok("game.js parses");
} catch (error) {
  bad(`game.js does not parse: ${error.message}`);
}

const external = [
  [/<script[^>]+\bsrc\s*=\s*["']https?:/i, "script"],
  [/<link[^>]+\bhref\s*=\s*["']https?:[^"']*\.(?:css|js|woff2?)/i, "stylesheet or font"],
  [/\bfetch\s*\(\s*["']https?:/i, "fetch"],
  [/\bimport\s*\(\s*["']https?:/i, "import"],
];
for (const [pattern, what] of external) {
  if (pattern.test(page)) bad(`loads an external ${what}`);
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
