#!/usr/bin/env bash
# documents_library.sh — the Documents library indexes the standards record, and the standards
# rails link the counts they report (#1522).
#
# The browser assertions live in `docs/design/scripts/check-v2.cjs`; this test binds the issue's
# `@verify` ids to a test-vocabulary file and checks the same renderers without a browser: the
# pack's own globals feed `docs/design/docs.js` and `docs/design/delivery.js` in a Node VM, and
# the HTML they return is asserted against the record. The pack is a build output, so this runs
# after `scripts/ci/build-design-pack.sh` (design-pack.sh's --data list does both).
#
# Run: bash scripts/ci/tests/documents_library.sh
set -euo pipefail

repo="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
cd "$repo"

for path in \
  docs/design/docs/documents.js \
  docs/design/docs/outputs.js \
  docs/design/data/standards.js \
  docs/design/data/snapshot.js; do
  test -f "$path" || {
    echo "documents_library: $path is missing; build the pack first" \
      "(bash scripts/ci/build-design-pack.sh)" >&2
    exit 1
  }
done

node - "$repo" <<'JS'
const fs = require("node:fs");
const path = require("node:path");
const vm = require("node:vm");

const root = process.argv[2];
const load = (relative) => fs.readFileSync(path.join(root, relative), "utf8");
const failures = [];
const check = (value, label) => {
  if (value) {
    console.log(`PASS ${label}`);
  } else {
    failures.push(label);
    console.log(`FAIL ${label}`);
  }
};

// One context the page would have: the two libraries, then the pack's own globals.
const ctx = { console };
ctx.window = ctx;
ctx.document = { addEventListener() {} };
vm.createContext(ctx);
const run = (relative) => vm.runInContext(load(relative), ctx, { filename: relative });
for (const file of [
  "docs/design/docs.js",
  "docs/design/docs/documents.js",
  "docs/design/docs/outputs.js",
  "docs/design/data/standards.js",
  "docs/design/data/snapshot.js",
  "docs/design/delivery.js",
]) {
  run(file);
}

const record = ctx.window.CONVEYOR_STANDARDS || {};
const artefacts = Array.isArray(record.artefacts) ? record.artefacts : [];
const documents = (ctx.window.CONVEYOR_DOCUMENTS || {}).documents || [];
const outputs = (ctx.window.CONVEYOR_OUTPUTS || {}).outputs || [];
const summary = record.summary || {};

// ── P1.1 (@verify=docs-standards-P1.1): the Documents group lists every standard, links its
// page, and counts in the total.
const html = ctx.window.DocsPack.page({ header: () => "" });
const group = html.match(/<section class="docs-group" id="docs-standards">[\s\S]*?<\/section>/);
const groupRows = group ? (group[0].match(/<li class="docs-item"/g) || []).length : 0;
const groupCount = group ? Number((group[0].match(/docs-count">(\d+)/) || [])[1]) : NaN;
const groupLinks = group ? (group[0].match(/<li class="docs-item"[^>]*><a href="docs\/standards\//g) || []).length : 0;
const toolbar = Number((html.match(/id="docs-shown">(\d+)/) || [])[1]);
check(artefacts.length > 0, "the pack publishes the standards record");
check(
  groupRows === artefacts.length,
  `the Documents Standards group lists every artefact (${groupRows} of ${artefacts.length})`,
);
check(
  groupCount === artefacts.length,
  `the Standards group header carries the record's count (${groupCount})`,
);
check(
  groupLinks === artefacts.length,
  `every standards row links its published page (${groupLinks} of ${artefacts.length})`,
);
check(
  toolbar === documents.length + outputs.length + artefacts.length,
  `the toolbar total includes the standards rows (${toolbar} = ${documents.length} + ${outputs.length} + ${artefacts.length})`,
);

// ── P1.2 (@verify=docs-standards-P1.2): an absent record says "index absent" and never
// breaks the other groups.
const saved = ctx.window.CONVEYOR_STANDARDS;
ctx.window.CONVEYOR_STANDARDS = null;
const absent = ctx.window.DocsPack.page({ header: () => "" });
ctx.window.CONVEYOR_STANDARDS = saved;
check(absent.includes("index absent"), 'an absent record says "index absent"');
check(!absent.includes('id="docs-standards"'), "an absent record renders no standards group");
check(
  (absent.match(/<li class="docs-item"/g) || []).length === documents.length + outputs.length,
  "the tracked and output groups still render without the record",
);

// ── P2.1 (@verify=docs-standards-P2.1): the Scheduled chip is an anchor to the destination
// listing its own rows.
const D = ctx.window.CONVEYOR_DELIVERY;
const summaryRail = D.standardsSummary(record);
const scheduledChip = summaryRail.match(
  /<a class="rail-chip" href="([^"]+)"><b>Scheduled<\/b> (\d+) not due<\/a>/,
);
const scheduledRows = artefacts.filter((artefact) => (artefact.due_state || "due") === "scheduled")
  .length;
check(Boolean(scheduledChip), "the Scheduled count is an anchor, not a dead count");
if (scheduledChip) {
  const [, href, shown] = scheduledChip;
  check(
    /^#standards\/all\/all\/scheduled\//.test(href),
    `the Scheduled chip opens the filtered destination (${href})`,
  );
  check(
    Number(shown) === scheduledRows && scheduledRows === summary.scheduled,
    `the Scheduled chip's count is the record's own (${shown} of ${scheduledRows})`,
  );
}

// ── P2.2 (@verify=docs-standards-P2.2): the project rollup's remainder is an anchor to the
// project-filtered destination.
const projects = (ctx.window.CONVEYOR_SNAPSHOT?.programme?.projects) || [];
const rollupRail = D.projectArtefactRollup(record, projects);
const rollup = rollupRail.match(
  /<a class="rail-chip" href="([^"]+)">\+(\d+) projects · filtered artefact record<\/a>/,
);
check(Boolean(rollup), "the project rollup's remainder is an anchor, not a dead count");
if (rollup) {
  const [, href, collapsed] = rollup;
  const keys = decodeURIComponent(String(href).split("/")[5] || "")
    .split(",")
    .filter(Boolean);
  check(
    /^#standards\/all\/all\/all\/all\/.+/.test(href),
    `the rollup opens a project-filtered destination (${keys.length} keys)`,
  );
  check(
    keys.length === Number(collapsed),
    `the rollup names every collapsed project (${keys.length} of ${collapsed})`,
  );
  const known = new Set(projects.map((project) => project.key));
  check(
    keys.every((key) => known.has(key)),
    "every rollup key is a published project key",
  );
  const rowsForKeys = artefacts.filter((artefact) =>
    keys.includes((artefact.subject || {}).project_key),
  ).length;
  check(
    rowsForKeys > 0,
    `the filtered destination has rows to list (${rowsForKeys} artefacts)`,
  );
}

if (failures.length) {
  console.log(`documents_library: ${failures.length} failure(s)`);
  process.exit(1);
}
console.log(
  `documents_library: ${artefacts.length} standards rows in the Documents group, ` +
    `toolbar ${toolbar}; ${scheduledRows} scheduled and ${rollup ? rollup[2] : 0} rolled-up projects linked`,
);
JS
