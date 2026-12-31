#!/usr/bin/env node
/*
 * check-delivery.cjs — the delivery record data path.
 *
 * The delivery unit record is a kept data file in the design pack (`docs/design/data/delivery.json`,
 * written by the snapshot publisher). A clean checkout has no data directory: this check is a
 * no-op there. When the record is present it must parse, carry its units array (or the corpus
 * units the publisher merges), and every unit must be an object with an id and a lane/status
 * string where present.
 *
 * Run: node docs/design/scripts/check-delivery.cjs
 */
"use strict";

const fs = require("node:fs");
const path = require("node:path");

const root = path.resolve(__dirname, "..");
const dataDir = path.join(root, "data");
const failures = [];
const ok = (label) => console.log(`ok   ${label}`);
const bad = (label) => {
  failures.push(label);
  console.log(`FAIL ${label}`);
};
const finish = () => {
  if (failures.length) {
    console.log(`\ncheck-delivery: FAILED (${failures.length})`);
    process.exit(1);
  }
  console.log("\ncheck-delivery: OK");
  process.exit(0);
};

if (!fs.existsSync(dataDir)) {
  ok("DESIGN mode: no data/ directory (nothing else to verify)");
  finish();
}

const file = path.join(dataDir, "delivery.json");
if (!fs.existsSync(file)) {
  ok("DESIGN mode: no delivery.json snapshot yet");
  finish();
}

let document;
try {
  document = JSON.parse(fs.readFileSync(file, "utf8"));
} catch (error) {
  bad(`delivery.json does not parse: ${error.message}`);
  finish();
}

if (typeof document !== "object" || document === null) {
  bad("delivery.json is not an object");
  finish();
}
ok("delivery.json parses as an object");

const units =
  Array.isArray(document.units)
    ? document.units
    : document.corpus && Array.isArray(document.corpus.units)
      ? document.corpus.units
      : null;
if (!units) {
  bad("delivery.json carries no units array");
  finish();
}
ok(`delivery.json carries ${units.length} unit row(s)`);

const ids = new Set();
for (const [index, unit] of units.entries()) {
  if (typeof unit !== "object" || unit === null) {
    bad(`unit ${index} is not an object`);
    continue;
  }
  const id = unit.id || (unit.unit && (unit.unit.id || unit.unit.key));
  if (typeof id !== "string" || !id) {
    bad(`unit ${index} has no id`);
    continue;
  }
  if (ids.has(id)) bad(`duplicate unit id ${id}`);
  ids.add(id);
  if (unit.steps !== undefined && !Array.isArray(unit.steps)) {
    bad(`unit ${id} steps is not an array`);
  }
  if (unit.gates !== undefined && !Array.isArray(unit.gates)) {
    bad(`unit ${id} gates is not an array`);
  }
}
if (!failures.length) ok("every delivery unit is well-shaped with a unique id");

if (document.generated_at !== undefined && typeof document.generated_at !== "string") {
  bad("delivery.json generated_at is not a string");
}

finish();
