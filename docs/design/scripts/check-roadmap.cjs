#!/usr/bin/env node
/*
 * check-roadmap.cjs — the kept roadmap data in the seed and the roadmap document.
 *
 * The studio's roadmap renderer was removed with the mock UI; the seed rows' roadmap metadata,
 * M3's deferral, M8's shipped wave and the roadmap document stay. This check reads the committed
 * seed and the roadmap/index documents and asserts those facts.
 *
 * Run: node docs/design/scripts/check-roadmap.cjs
 */
"use strict";

const fs = require("node:fs");
const path = require("node:path");

const root = path.resolve(__dirname, "..", "..", "..");
const failures = [];
const ok = (label) => console.log(`ok   ${label}`);
const bad = (label) => {
  failures.push(label);
  console.log(`FAIL ${label}`);
};
const check = (condition, label) => {
  if (condition) ok(label);
  else bad(label);
};

const seed = JSON.parse(
  fs.readFileSync(path.join(root, "seed", "programme.json"), "utf8"),
).projects;
const byKey = Object.fromEntries(seed.map((row) => [row.key, row]));

const m3 = byKey.M3 || {};
check((m3.meta || {}).deferred === true, "M3 is deferred from meta.deferred");
check(Number(m3.meta && m3.meta.deferred_tranche) === 15 || JSON.stringify(m3.meta || {}).includes("15"), "M3 deferred metadata names tranche 15");

const m8 = byKey.M8 || {};
check(
  Array.isArray((m8.meta || {}).roadmap && (m8.meta.roadmap.waves || [])) &&
    (m8.meta.roadmap.waves || []).includes("M8"),
  "M8 carries its shipped wave M8",
);

const waveOwners = { A: "M6", B: "W1", D: "M4", E: "M7" };
for (const [wave, owner] of Object.entries(waveOwners)) {
  const row = byKey[owner] || {};
  const waves = (row.meta && row.meta.roadmap && row.meta.roadmap.waves) || [];
  check(waves.includes(wave), `${owner} carries wave ${wave}`);
}

const roadmap = path.join(root, "docs", "plans", "merqi", "V2-ROADMAP.md");
check(fs.existsSync(roadmap), "docs/plans/merqi/V2-ROADMAP.md exists");
const index = fs.readFileSync(path.join(root, "docs", "plans", "merqi", "00-INDEX.md"), "utf8");
check(index.includes("V2-ROADMAP.md"), "the merqi index links the roadmap document");

if (failures.length) {
  console.log(`\ncheck-roadmap: FAILED (${failures.length})`);
  process.exit(1);
}
console.log("\ncheck-roadmap: OK");
