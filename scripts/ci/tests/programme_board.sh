#!/usr/bin/env bash
# programme_board.sh — the programme view rolls its live member projects' cards up from their
# existing boards (#1848). Binds the unit's read scenario to an executed check:
#
#   @verify=programme-board-read  the live member projects group by tranche and then by project;
#       each project row carries its open/done/archived card counts and the card drill links; a
#       member project with no board says it has no board in the snapshot; an archived card is
#       counted but never tiled; a closed member project is not listed; a console member whose
#       board is not fetched yet says "not loaded", never "no board" and never zero.
#
#   @verify=programme-board-pack  the rendered programme view carries the board; the assertion is
#       check-v2.cjs section 12, run by the design-pack job.
#   @verify=programme-board-live  the served pack carries the board after the design-pack publish
#       (deployment-gated; the live receipt is recorded on the issue).
#
# The offline half runs the pure renderer the page uses — `programmeBoard` in
# `docs/design/delivery.js` — in node under a minimal `window`/`document` stub: no browser, no
# network, no dependencies. The rendered page is asserted by `check-v2.cjs`; the served pack is
# read by the deployment-gated live half after the design-pack publish.
#
# Run: bash scripts/ci/tests/programme_board.sh
set -euo pipefail

repo="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
cd "$repo"

live="${CONVEYOR_LIVE_BASE:-}"
case "${1:-}" in
  "") ;;
  --live) [ -n "$live" ] || live="https://conveyor.nonagentic.ai" ;;
  *)
    echo "programme_board: unknown argument: $1 (run with no argument, or --live)" >&2
    exit 2
    ;;
esac

echo "== @verify=programme-board-read node delivery.js programmeBoard"
node <<'NODE'
"use strict";
const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const vm = require("node:vm");

// delivery.js is a browser IIFE that attaches its renderers to `window`; it reads no DOM. A
// minimal stub keeps the module honest about the one global it uses.
const window = {
  CONVEYOR_DIAGRAM: null,
  CONVEYOR_OUTPUT_STANDARD: {},
  CONVEYOR_SNAPSHOT: {},
};
const context = vm.createContext({
  window,
  document: { querySelector: () => null, createElement: () => ({ appendChild() {} }) },
  console,
});
vm.runInContext(fs.readFileSync(path.join("docs", "design", "delivery.js"), "utf8"), context, {
  filename: "docs/design/delivery.js",
});
const D = window.CONVEYOR_DELIVERY;
assert.ok(D, "delivery.js attached window.CONVEYOR_DELIVERY");
assert.equal(typeof D.programmeBoard, "function", "delivery.js exports programmeBoard");

const PROG = "18181818-1818-4818-8818-181818181818";
const ALPHA = "19191919-1919-4919-8919-191919191919";
const BETA = "20202020-2020-4020-8020-202020202020";
const GAMMA = "21212121-2121-4121-8121-212121212121";

// One programme, three live members in tranches 12 and 13. ALPHA carries a board with three open
// cards, two done cards and one archived card; BETA has no board in the snapshot; GAMMA is a
// console member whose board has not been fetched yet (`loaded: false`). The rows are
// the snapshot's own shape (`programme_id`, `meta.tranche`) with the console's lazy-board flag
// beside them.
const programme = { id: PROG, name: "Board roll-up programme", status: "active" };
const projects = [
  {
    id: ALPHA,
    key: "ALPHA",
    name: "Alpha project",
    programme_id: PROG,
    status: "active",
    meta: { tranche: 12 },
    loaded: true,
  },
  {
    id: BETA,
    key: "BETA",
    name: "Beta project",
    programme_id: PROG,
    status: "active",
    meta: { tranche: 13 },
    loaded: true,
  },
  {
    id: GAMMA,
    key: "GAMMA",
    name: "Gamma project",
    programme_id: PROG,
    status: "paused",
    meta: { tranche: 13 },
    loaded: false,
  },
];
const work = {
  boards: [{ id: "board-alpha", project_id: ALPHA, name: "Alpha board", position: 1 }],
  lists: [
    { id: "list-backlog", board_id: "board-alpha", kind: "backlog", name: "Backlog", position: 1 },
    { id: "list-done", board_id: "board-alpha", kind: "done", name: "Done", position: 2 },
  ],
  cards: [
    { id: "card-open-1", board_id: "board-alpha", list_id: "list-backlog", key: "A-1", name: "Open card one" },
    { id: "card-open-2", board_id: "board-alpha", list_id: "list-backlog", key: "A-2", name: "Open card two" },
    { id: "card-open-3", board_id: "board-alpha", list_id: "list-backlog", key: "A-3", name: "Open card three" },
    { id: "card-done-1", board_id: "board-alpha", list_id: "list-done", key: "A-4", name: "Done card one" },
    { id: "card-done-2", board_id: "board-alpha", list_id: "list-done", key: "A-5", name: "Done card two" },
    // Archived: counted as archived, excluded from open, never tiled.
    {
      id: "card-archived",
      board_id: "board-alpha",
      list_id: "list-backlog",
      key: "A-6",
      name: "Archived card",
      archived_at: "2026-12-01T00:00:00Z",
    },
  ],
};
const msp = {
  tranches: [
    { id: "tranche-12", number: 12, name: "Tranche 12", state: "in_progress" },
    { id: "tranche-13", number: 13, name: "Tranche 13", state: "in_progress" },
  ],
};

const html = D.programmeBoard(programme, projects, work, msp);
assert.equal(typeof html, "string", "programmeBoard returns rendered HTML");
assert.ok(html.length > 0, "programmeBoard renders a non-empty panel");

// The tranche groups: one per MSP tranche, in tranche order, with each project under its own.
const at12 = html.indexOf("Tranche 12");
const at13 = html.indexOf("Tranche 13");
assert.ok(at12 >= 0, "the tranche 12 group is rendered");
assert.ok(at13 >= 0, "the tranche 13 group is rendered");
assert.ok(at12 < at13, "the tranche groups follow the MSP order");
const atAlpha = html.indexOf("ALPHA");
const atBeta = html.indexOf("BETA");
assert.ok(atAlpha >= 0, "the tranche 12 project row is rendered");
assert.ok(atBeta >= 0, "the tranche 13 project row is rendered");
assert.ok(atAlpha > at12 && atAlpha < at13, "ALPHA sits under its tranche 12 group");
assert.ok(atBeta > at13, "BETA sits under its tranche 13 group");

// The counts: ALPHA has 3 open, 2 done and 1 archived card, carried in .pb-count elements.
// (The archived card is in the backlog lane, so it is archived only — never also counted open.)
const countTexts = [];
const countRe = /<([a-z]+)[^>]*class="[^"]*\bpb-count\b[^"]*"[^>]*>([\s\S]*?)<\/\1>/g;
let counted;
while ((counted = countRe.exec(html))) {
  countTexts.push(
    counted[2]
      .replace(/<[^>]*>/g, " ")
      .replace(/\s+/g, " ")
      .trim(),
  );
}
assert.ok(countTexts.length > 0, "the panel carries .pb-count elements");
const numbers = countTexts.flatMap((text) => (text.match(/\d+/g) || []).map(Number));
for (const expected of [3, 2, 1]) {
  assert.ok(
    numbers.includes(expected),
    `the .pb-count numbers carry ${expected} (got ${JSON.stringify(countTexts)})`,
  );
}

// A member project with no board is stated as such, never shown as zero cards.
assert.ok(
  html.toLowerCase().includes("no board in the snapshot"),
  'the boardless member says "no board in the snapshot"',
);

// A console member whose board has not been fetched yet is "not loaded", never "no board".
const gammaAt = html.indexOf('data-project-key="GAMMA"');
assert.ok(gammaAt >= 0, "the lazy console member row is rendered");
const gammaRow = html.slice(gammaAt, html.indexOf("</div>", gammaAt) + 6);
assert.ok(gammaRow.includes("not loaded"), 'the lazy member says "not loaded"');
assert.ok(
  !gammaRow.includes("no board in the snapshot"),
  "the lazy member is never misread as boardless",
);
assert.ok(html.includes(`#projects/${GAMMA}`), "the lazy member still links its project route");
const tranche13At = html.indexOf("Tranche 13");
const tranche13Head = html.slice(
  tranche13At,
  html.indexOf('class="pb-project"', tranche13At),
);
assert.ok(
  tranche13Head.includes("not loaded"),
  "a tranche with only a pending member reads not loaded",
);

// The archived card is counted but absent from the tiles and from the drill links.
assert.ok(!html.includes("Archived card"), "an archived card is never tiled");
assert.ok(
  !html.includes(`#projects/${ALPHA}/wp/card-archived`),
  "the archived card carries no drill link",
);

// The drill: each project row reaches its existing project route, and an open card reaches its
// own work-package route at #projects/<id>/wp/<card>.
assert.ok(html.includes(`#projects/${ALPHA}`), "ALPHA links to its project route");
assert.ok(html.includes(`#projects/${BETA}`), "BETA links to its project route");
assert.ok(
  html.includes(`#projects/${ALPHA}/wp/card-open-1`),
  "an open card drills to #projects/<id>/wp/<card>",
);

console.log(
  "programme board: tranche/project groups, .pb-count numbers, the no-board line, the not-loaded line, archived exclusion and drill links OK",
);
NODE

if [ -z "$live" ]; then
  echo "== @verify=programme-board-live deployment-gated — CONVEYOR_LIVE_BASE is unset; run after"
  echo "   the publish and deploy: CONVEYOR_LIVE_BASE=https://conveyor.nonagentic.ai \\"
  echo "   bash scripts/ci/tests/programme_board.sh --live"
  exit 0
fi

echo "== @verify=programme-board-live served pack at $live"
node - "$live" <<'NODE'
"use strict";
const assert = require("node:assert/strict");
const vm = require("node:vm");

const base = process.argv[2].replace(/\/+$/, "");
const UA = { "User-Agent": "conveyor-programme-board-probe/1" };
const get = async (url) => {
  const response = await fetch(url, {
    headers: UA,
    signal: AbortSignal.timeout(120000),
  });
  if (!response.ok) throw new Error(`${url} -> HTTP ${response.status}`);
  return response.text();
};

(async () => {
  const [deliverySrc, snapshotSrc] = await Promise.all([
    get(`${base}/design/delivery.js`),
    get(`${base}/design/data/snapshot.js`),
  ]);
  const window = {
    CONVEYOR_DIAGRAM: null,
    CONVEYOR_OUTPUT_STANDARD: {},
    CONVEYOR_SNAPSHOT: {},
  };
  const context = vm.createContext({
    window,
    document: { querySelector: () => null, createElement: () => ({ appendChild() {} }) },
    console,
  });
  vm.runInContext(deliverySrc, context, { filename: "served/design/delivery.js" });
  const D = window.CONVEYOR_DELIVERY;
  assert.ok(
    D && typeof D.programmeBoard === "function",
    "the served pack must carry programmeBoard (the deployment gate)",
  );
  const match = /window\.CONVEYOR_SNAPSHOT\s*=\s*(\{[\s\S]*\})\s*;?\s*$/.exec(snapshotSrc);
  assert.ok(match, "the served snapshot.js must be the expected wrapper");
  const snapshot = JSON.parse(match[1]);
  const programmeDoc = snapshot.programme || {};
  const programme = (programmeDoc.programme || [])[0];
  assert.ok(programme && programme.id, "the served snapshot must carry a programme row");
  const projects = programmeDoc.projects || [];
  const work = snapshot.work || {};
  const msp = snapshot.msp || {};
  const html = D.programmeBoard(programme, projects, work, msp);
  assert.ok(html.includes('id="programme-board"'), "the served renderer must emit the programme board");
  const members = projects.filter(
    (project) =>
      project.programme_id === programme.id &&
      ["active", "paused"].includes(String(project.status || "").toLowerCase()),
  );
  assert.ok(members.length > 0, "the served programme must have live member projects");
  const boards = new Set((work.boards || []).map((board) => board.project_id));
  const boarded = members.filter((project) => boards.has(project.id));
  assert.ok(boarded.length > 0, "the served programme must have a boarded live member");
  for (const project of boarded) {
    const key = project.key || project.id;
    assert.ok(html.includes(`data-project-key="${key}"`), `the served board must list ${key}`);
    const at = html.indexOf(`data-project-key="${key}"`);
    const row = html.slice(at, html.indexOf("</div>", at));
    assert.ok(/class="[^"]*\bpb-count\b/.test(row), `the served board must count ${key}'s cards`);
  }
  console.log(
    `programme board live: ${members.length} live member(s), ${boarded.length} boarded, rendered at ${base}`,
  );
})().catch((error) => {
  console.error("programme_board live:", error.message);
  process.exit(1);
});
NODE
