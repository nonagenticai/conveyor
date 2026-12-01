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

for (const marker of [
  "cardProgress",
  "projectRollup",
  "trancheRollup",
  "programmeRollup",
  "projectTimeline",
  "done_unproven",
  "scenario_keys",
  "Work package spec",
  // #1129: each project's plan and board sit together. `kanbanBoard` is the one project-scoped
  // board renderer, used by the Kanban room, the Project room and the portfolio project sheet.
  "kanbanBoard",
  'data-board="project"',
  "Kanban · ",
  "PROJECT KANBAN",
  "kanbanBoard(p)+form('newCard'",
]) {
  if (game.includes(marker)) ok(`carries ${marker}`);
  else bad(`missing ${marker}`);
}

// The load-order regression from #160: the register read wallState before it existed. The fixed
// page initialises wallState first; a file that regresses fails here.
const wall = game.indexOf("const wallState=");
const register = game.indexOf("const portfolioRegister=buildRegister()");
if (wall >= 0 && register > wall) ok("the derived register initialises after wallState");
else bad("the derived register does not initialise after wallState (load-order regression)");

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
