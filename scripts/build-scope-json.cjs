// Generate `apps/web/public/scope.json` from `docs/design/scope.js` — the one authored source of
// the capability envelope (`design-scope/v1`). The console reads the JSON over a same-origin GET
// (`/scope.json`, served with the web bundle); this script keeps the two identical.
//
//   node scripts/build-scope-json.cjs          write apps/web/public/scope.json
//   node scripts/build-scope-json.cjs --check  exit 1 when the record is stale
"use strict";

const fs = require("node:fs");
const path = require("node:path");
const vm = require("node:vm");

const root = path.resolve(__dirname, "..");
const source = path.join(root, "docs/design/scope.js");
const target = path.join(root, "apps/web/public/scope.json");

let src = fs.readFileSync(source, "utf8");
// The design pack keeps its own closure private; expose the authored document to this generator
// without editing the pack source.
const marker = "return { page };";
if (!src.includes(marker)) {
  console.error("build-scope-json: scope.js no longer ends with `return { page };`");
  process.exit(1);
}
src = src.replace(marker, "return { page, data: { ...SCOPE, assessments: ASSESSMENTS } };");

const sandbox = { window: {} };
vm.createContext(sandbox);
vm.runInContext(src, sandbox, { filename: source });
const data = sandbox.window.ScopePack && sandbox.window.ScopePack.data;
if (!data || data.schema !== "design-scope/v1") {
  console.error("build-scope-json: scope.js does not yield a design-scope/v1 document");
  process.exit(1);
}
const expected = JSON.stringify(data, null, 2) + "\n";

if (process.argv.includes("--check")) {
  const actual = fs.existsSync(target) ? fs.readFileSync(target, "utf8") : "";
  if (actual !== expected) {
    console.error("build-scope-json: apps/web/public/scope.json is STALE — run node scripts/build-scope-json.cjs");
    process.exit(1);
  }
  console.log("build-scope-json: apps/web/public/scope.json is current");
  process.exit(0);
}

fs.writeFileSync(target, expected);
console.log(`build-scope-json: wrote ${path.relative(root, target)} (${expected.length} bytes)`);
