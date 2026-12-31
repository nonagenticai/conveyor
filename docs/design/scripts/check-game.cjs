#!/usr/bin/env node
/*
 * check-game.cjs — the kept Gemba Walk building data.
 *
 * The studio's mock game page was removed with the mock UI; the Bevy Gemba Walk's building data
 * stays (`crates/walk-game/data/building.json` and `crates/walk-world/data/building.json`). This
 * check holds both files to valid JSON with their nine levels/floors and rooms arrays.
 *
 * Run: node docs/design/scripts/check-game.cjs
 */
"use strict";

const fs = require("node:fs");
const path = require("node:path");

const root = path.resolve(__dirname, "..", "..", "..");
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

function load(rel) {
  const file = path.join(root, rel);
  if (!fs.existsSync(file)) {
    bad(`${rel} is absent`);
    return null;
  }
  try {
    const data = JSON.parse(fs.readFileSync(file, "utf8"));
    ok(`${rel} parses as JSON`);
    return data;
  } catch (error) {
    bad(`${rel} does not parse: ${error.message}`);
    return null;
  }
}

const game = load("crates/walk-game/data/building.json");
if (game) {
  if (Array.isArray(game.levels) && game.levels.length === 9) ok("walk-game building has nine levels");
  else bad(`walk-game building has ${Array.isArray(game.levels) ? game.levels.length : "no"} levels, expected 9`);
  if (Array.isArray(game.zones) && game.zones.length > 0) ok(`walk-game building carries ${game.zones.length} zones`);
  else bad("walk-game building carries no zones");
  if (Array.isArray(game.rooms) && game.rooms.length > 0) ok(`walk-game building carries ${game.rooms.length} rooms`);
  else bad("walk-game building carries no rooms");
}

const world = load("crates/walk-world/data/building.json");
if (world) {
  if (Array.isArray(world.floors) && world.floors.length === 9) ok("walk-world building has nine floors");
  else bad(`walk-world building has ${Array.isArray(world.floors) ? world.floors.length : "no"} floors, expected 9`);
  if (Array.isArray(world.rooms) && world.rooms.length > 0) ok(`walk-world building carries ${world.rooms.length} rooms`);
  else bad("walk-world building carries no rooms");
  if (Array.isArray(world.links) && Array.isArray(world.cords)) ok("walk-world building carries its links and cords");
  else bad("walk-world building is missing links/cords");
}

if (failed) {
  console.error(`\ncheck-game: ${failed} failure(s)`);
  process.exit(1);
}
console.log(`\ncheck-game: ${checks} checks passed`);
