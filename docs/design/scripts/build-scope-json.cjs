// Generate `docs/design/scope.json` from `docs/design/scope.js` — the one authored source of
// the capability envelope (`design-scope/v1`). The console reads the JSON over a same-origin
// GET; this script keeps the two byte-identical.
//
//   node docs/design/scripts/build-scope-json.cjs          write scope.json
//   node docs/design/scripts/build-scope-json.cjs --check  exit 1 when scope.json is stale
"use strict";

const fs = require("node:fs");
const path = require("node:path");
const vm = require("node:vm");

const root = path.resolve(__dirname, "../../..");
const source = path.join(root, "docs/design/scope.js");
const target = path.join(root, "docs/design/scope.json");

const sandbox = { window: {} };
vm.createContext(sandbox);
vm.runInContext(fs.readFileSync(source, "utf8"), sandbox, { filename: source });
const data = sandbox.window.ScopePack && sandbox.window.ScopePack.data;
if (!data || data.schema !== "design-scope/v1") {
  console.error("build-scope-json: scope.js does not export a design-scope/v1 document");
  process.exit(1);
}
const expected = JSON.stringify(data, null, 2) + "\n";

if (process.argv.includes("--check")) {
  const actual = fs.existsSync(target) ? fs.readFileSync(target, "utf8") : "";
  if (actual !== expected) {
    console.error("build-scope-json: docs/design/scope.json is STALE — run node docs/design/scripts/build-scope-json.cjs");
    process.exit(1);
  }
  console.log("build-scope-json: docs/design/scope.json is current");
  process.exit(0);
}

fs.writeFileSync(target, expected);
console.log(`build-scope-json: wrote ${path.relative(root, target)} (${expected.length} bytes)`);
