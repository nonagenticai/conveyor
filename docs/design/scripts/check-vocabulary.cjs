#!/usr/bin/env node
/*
 * check-vocabulary.cjs — the unit/project lifecycle word (#992).
 *
 * A finished unit of work reads Completed; a unit closed without delivery reads Not planned. The
 * wire values on the record stay OPEN/CLOSED and a project's status stays `closed`. This gate
 * refuses a unit or project render that maps a closed state to the literal `Closed`.
 *
 * Out of scope, by design: incident rows keep `Closed`/`Resolved` (an incident is not a unit of
 * work) and an ADM phase keeps its study states. Those are data literals (`state: "Closed"`), not
 * a closed-state comparison, so the patterns below do not match them.
 *
 * Run: node docs/design/scripts/check-vocabulary.cjs [--self-test]
 */
"use strict";

const fs = require("node:fs");
const path = require("node:path");

const ROOT = path.resolve(__dirname, "..", "..", "..");

const TARGETS = [
  {
    file: "docs/design/v2.js",
    rules: [
      {
        re: /["'](?:CLOSED|closed)["'][^\n]*["']Closed["']/,
        why: "a closed state is compared and rendered as the literal Closed on one line",
      },
      {
        re: /\bclosed\s*:\s*["']Closed["']/,
        why: "the project status map maps closed to the literal Closed",
      },
    ],
  },
  {
    file: "apps/web/src/screens/validation.rs",
    rules: [
      {
        re: /label\s*=\s*"Closed"/,
        why: "the Validation tile is labelled the literal Closed",
      },
    ],
  },
];

function scan(text, file, rules) {
  const hits = [];
  text.split("\n").forEach((line, index) => {
    rules.forEach((rule) => {
      if (rule.re.test(line)) {
        hits.push({ file, line: index + 1, why: rule.why, text: line.trim() });
      }
    });
  });
  return hits;
}

function assert(condition, message) {
  if (!condition) throw new Error(message);
}

function selfTest() {
  const rules = TARGETS[0].rules;
  const flagged = scan(
    'x = issue.state === "CLOSED" ? "Closed" : "Open";\n' +
      'const map = { closed: "Closed" };\n',
    "selftest.js",
    rules,
  );
  assert(flagged.length === 2, `self-test expected 2 hits, got ${flagged.length}`);
  const clean = scan(
    '{ id: "INC-042", state: "Closed" };\n' +
      'state === "Approved" || state === "Closed";\n',
    "selftest.js",
    rules,
  );
  assert(clean.length === 0, `self-test flagged an incident/ADM literal: ${JSON.stringify(clean)}`);
  console.log("check-vocabulary: self-test ok");
  return 0;
}

function main(argv) {
  if (argv.includes("--self-test")) return selfTest();
  let hits = [];
  for (const target of TARGETS) {
    const file = path.join(ROOT, target.file);
    if (!fs.existsSync(file)) {
      console.error(`check-vocabulary: missing ${target.file}`);
      return 2;
    }
    hits = hits.concat(scan(fs.readFileSync(file, "utf8"), target.file, target.rules));
  }
  if (hits.length) {
    for (const hit of hits) {
      console.error(`FAIL ${hit.file}:${hit.line}: ${hit.why}\n  ${hit.text}`);
    }
    console.error(`check-vocabulary: ${hits.length} forbidden render(s)`);
    return 1;
  }
  console.log("check-vocabulary: no unit or project render maps a closed state to Closed");
  return 0;
}

process.exit(main(process.argv.slice(2)));
