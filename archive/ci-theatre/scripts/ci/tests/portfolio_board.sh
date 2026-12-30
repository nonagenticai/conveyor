#!/usr/bin/env bash
# portfolio_board.sh — L1's portfolio roll-up board (#1861): the in-flight programmes and the solo
# projects grouped under the portfolio the snapshot names them in, each programme rolling its live
# members' cards up through the same tranche/project read the programme board uses (#1848). Binds
# the unit's read scenario to an executed check:
#
#   @verify=portfolio-board-read  the board wraps the in-flight programmes and the solo projects
#       in their portfolio; a programme links #portfolio/<id> and its tranche groups order by
#       number, each live member row carrying its open/done/archived counts and drill links; the
#       programme head sums its counted members; a member with no board says "no board in the
#       snapshot" and a pending console member says "not loaded", never "no board"; an archived
#       card is counted but never tiled; a closed programme, a closed programme's member and a
#       closed solo project are history and not listed; a group without solo rows says "no
#       in-flight solo project", never a 0 count; an empty snapshot renders its empty line.
#
#   @verify=portfolio-board-pack  the rendered portfolio view carries the board; the assertion is
#       check-v2.cjs section 13, run by the design-pack job.
#   @verify=portfolio-board-live  the served pack carries the board after the design-pack publish
#       (deployment-gated; the live receipt is recorded on the issue).
#
# The offline half runs the pure renderer the page uses — `portfolioBoard` in
# `docs/design/delivery.js` — in node under a minimal `window`/`document` stub: no browser, no
# network, no dependencies. The served pack is read by the deployment-gated live half after the
# design-pack publish.
#
# Run: bash scripts/ci/tests/portfolio_board.sh
set -euo pipefail

repo="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
cd "$repo"

live="${CONVEYOR_LIVE_BASE:-}"
case "${1:-}" in
  "") ;;
  --live) [ -n "$live" ] || live="https://conveyor.nonagentic.ai" ;;
  *)
    echo "portfolio_board: unknown argument: $1 (run with no argument, or --live)" >&2
    exit 2
    ;;
esac

echo "== @verify=portfolio-board-read node delivery.js portfolioBoard"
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
assert.equal(typeof D.portfolioBoard, "function", "delivery.js exports portfolioBoard");

// One portfolio: an in-flight programme with three live members across tranches 12 and 13, and a
// closed programme whose live member is history — plus two solo projects (one in flight, one
// closed). PF12A carries a board with three open cards, two done cards and one archived card;
// PF13B has no board in the snapshot; PF13C is a console member whose board has not been fetched
// yet (`loaded: false`). The rows are the snapshot's own shape (`programme_id`, `portfolio_id`,
// `meta.tranche`) with the console's lazy-board flag beside them.
const P = "31313131-3131-4131-8131-313131313131";
const PG = "32323232-3232-4232-8232-323232323232";
const PC = "33333333-3333-4333-8333-333333333333";
const PF12A = "34343434-3434-4434-8434-343434343434";
const PF13B = "35353535-3535-4535-8535-353535353535";
const PF13C = "36363636-3636-4636-8636-363636363636";
const PFX1 = "37373737-3737-4737-8737-373737373737";
const PS1 = "38383838-3838-4838-8838-383838383838";
const PS2 = "39393939-3939-4939-8939-393939393939";

const programme = [
  { id: PG, name: "Portfolio roll-up programme", status: "active", portfolio_id: P },
  { id: PC, name: "Closed roll-up programme", status: "closed", portfolio_id: P },
];
const projects = [
  {
    id: PF12A,
    key: "PF12A",
    name: "Alpha twelve project",
    status: "active",
    programme_id: PG,
    portfolio_id: P,
    meta: { tranche: 12 },
    loaded: true,
  },
  {
    id: PF13B,
    key: "PF13B",
    name: "Beta thirteen project",
    status: "active",
    programme_id: PG,
    portfolio_id: P,
    meta: { tranche: 13 },
    loaded: true,
  },
  {
    id: PF13C,
    key: "PF13C",
    name: "Gamma thirteen project",
    status: "paused",
    programme_id: PG,
    portfolio_id: P,
    meta: { tranche: 13 },
    loaded: false,
  },
  {
    id: PFX1,
    key: "PFX1",
    name: "Cross programme member",
    status: "active",
    programme_id: PC,
    portfolio_id: P,
    meta: { tranche: 13 },
    loaded: true,
  },
  {
    id: PS1,
    key: "PS1",
    name: "Solo one project",
    status: "active",
    programme_id: null,
    portfolio_id: P,
    meta: { tranche: 12 },
    loaded: true,
  },
  {
    id: PS2,
    key: "PS2",
    name: "Closed solo project",
    status: "closed",
    programme_id: null,
    portfolio_id: P,
    meta: { tranche: 12 },
    loaded: true,
  },
];
const programmeDoc = { programme, projects };
const work = {
  boards: [
    { id: "board-a", project_id: PF12A, name: "Alpha board", position: 1 },
    { id: "board-x", project_id: PFX1, name: "Cross board", position: 1 },
    { id: "board-s1", project_id: PS1, name: "Solo board", position: 1 },
    { id: "board-s2", project_id: PS2, name: "Closed solo board", position: 1 },
  ],
  lists: [
    { id: "list-a-backlog", board_id: "board-a", kind: "backlog", name: "Backlog", position: 1 },
    { id: "list-a-done", board_id: "board-a", kind: "done", name: "Done", position: 2 },
    { id: "list-x-backlog", board_id: "board-x", kind: "backlog", name: "Backlog", position: 1 },
    { id: "list-s1-backlog", board_id: "board-s1", kind: "backlog", name: "Backlog", position: 1 },
    { id: "list-s1-done", board_id: "board-s1", kind: "done", name: "Done", position: 2 },
    { id: "list-s2-backlog", board_id: "board-s2", kind: "backlog", name: "Backlog", position: 1 },
  ],
  cards: [
    { id: "card-open-1", board_id: "board-a", list_id: "list-a-backlog", key: "A-1", name: "Open card one" },
    { id: "card-open-2", board_id: "board-a", list_id: "list-a-backlog", key: "A-2", name: "Open card two" },
    { id: "card-open-3", board_id: "board-a", list_id: "list-a-backlog", key: "A-3", name: "Open card three" },
    { id: "card-done-1", board_id: "board-a", list_id: "list-a-done", key: "A-4", name: "Done card one" },
    { id: "card-done-2", board_id: "board-a", list_id: "list-a-done", key: "A-5", name: "Done card two" },
    // Archived: counted as archived, excluded from open, never tiled.
    {
      id: "card-archived",
      board_id: "board-a",
      list_id: "list-a-backlog",
      key: "A-6",
      name: "Archived card",
      archived_at: "2026-12-01T00:00:00Z",
    },
    { id: "card-x-open", board_id: "board-x", list_id: "list-x-backlog", key: "X-1", name: "Cross card" },
    { id: "card-s1-open", board_id: "board-s1", list_id: "list-s1-backlog", key: "S-1", name: "Solo open card" },
    { id: "card-s1-done", board_id: "board-s1", list_id: "list-s1-done", key: "S-2", name: "Solo done card" },
    { id: "card-s2-open", board_id: "board-s2", list_id: "list-s2-backlog", key: "C-1", name: "Closed solo card" },
  ],
};
const msp = {
  tranches: [
    { id: "tranche-12", number: 12, name: "Tranche 12", state: "in_progress" },
    { id: "tranche-13", number: 13, name: "Tranche 13", state: "in_progress" },
  ],
};

const html = D.portfolioBoard(programmeDoc, projects, work, msp);
assert.equal(typeof html, "string", "portfolioBoard returns rendered HTML");
assert.ok(html.includes('id="portfolio-board"'), "the panel carries id=portfolio-board");

// The portfolio wrapper: the snapshot's own portfolio field, labelled by its first 8 characters.
assert.ok(html.includes(`data-portfolio="${P}"`), "the portfolio wrapper names the portfolio uuid");
assert.ok(
  html.includes(`Portfolio ${P.slice(0, 8)}`),
  `the portfolio label is Portfolio ${P.slice(0, 8)}`,
);

// The in-flight programme links its own portfolio route.
assert.ok(html.includes(`data-programme="${PG}"`), "the in-flight programme section is rendered");
assert.ok(html.includes(`href="#portfolio/${PG}"`), "the programme links #portfolio/<id>");

// Tranche groups order by number, each live member under its own tranche.
const at12 = html.indexOf('data-tranche="12"');
const at13 = html.indexOf('data-tranche="13"');
assert.ok(at12 >= 0, "tranche 12 is rendered");
assert.ok(at13 >= 0, "tranche 13 is rendered");
assert.ok(at12 < at13, "the tranche groups order by number");
const atPF12A = html.indexOf('data-project-key="PF12A"');
const atPF13B = html.indexOf('data-project-key="PF13B"');
const atPF13C = html.indexOf('data-project-key="PF13C"');
assert.ok(atPF12A > at12 && atPF12A < at13, "PF12A sits under its tranche 12 group");
assert.ok(atPF13B > at13, "PF13B sits under its tranche 13 group");
assert.ok(atPF13C > at13, "PF13C sits under its tranche 13 group");

// The counts: PF12A has 3 open, 2 done and 1 archived card (the archived card sits in the
// backlog lane, so it is archived only — never also counted open); the programme head sums its
// counted members.
const headOf = (marker) => {
  const at = html.indexOf(marker);
  assert.ok(at >= 0, `${marker} is rendered`);
  return html.slice(at, html.indexOf("</header>", at));
};
assert.ok(
  headOf('data-project-key="PF12A"').includes("3 open · 2 done · 1 archived"),
  "PF12A's row carries 3 open · 2 done · 1 archived",
);
assert.ok(
  headOf(`data-programme="${PG}"`).includes("3 open · 2 done · 1 archived"),
  "the programme head sums 3 open · 2 done · 1 archived",
);

// Tranche 13 holds a pending console member and a boardless member: its head is "not loaded",
// never a count.
assert.ok(headOf('data-tranche="13"').includes("not loaded"), "tranche 13's head reads not loaded");

// A member with no board is stated as such; a pending member is "not loaded", never "no board".
const rowOf = (key) => {
  const at = html.indexOf(`data-project-key="${key}"`);
  assert.ok(at >= 0, `${key}'s row is rendered`);
  return html.slice(at, html.indexOf("</div>", at) + 6);
};
assert.ok(rowOf("PF13B").includes("no board in the snapshot"), "PF13B says no board in the snapshot");
const pendingRow = rowOf("PF13C");
assert.ok(pendingRow.includes("not loaded"), 'PF13C says "not loaded"');
assert.ok(!pendingRow.includes("no board in the snapshot"), "PF13C is never misread as boardless");

// The archived card is counted but absent from the tiles and from the drill links; an open card
// drills to #projects/<id>/wp/<card>.
assert.ok(!html.includes("Archived card"), "an archived card is never tiled");
assert.ok(!html.includes(`#projects/${PF12A}/wp/card-archived`), "the archived card carries no drill link");
assert.ok(html.includes(`#projects/${PF12A}/wp/card-open-1`), "an open card drills to #projects/<id>/wp/<card>");

// The solo projects: PS1 is named in the solo section with its own 1 open · 1 done count.
const soloAt = html.indexOf('<section class="pb-solo">');
assert.ok(soloAt >= 0, "the solo section is rendered");
const solo = html.slice(soloAt, html.indexOf("</section>", soloAt));
assert.ok(solo.includes('data-project-key="PS1"'), "the solo section names PS1");
assert.ok(solo.includes("1 open · 1 done"), "PS1's row carries 1 open · 1 done");

// The closed programme, its live member and the closed solo project are history: not listed.
assert.ok(!html.includes(PC), "the closed programme appears nowhere");
assert.ok(!html.includes("Closed roll-up programme"), "the closed programme's name appears nowhere");
assert.ok(!html.includes("PFX1"), "the closed programme's live member appears nowhere");
assert.ok(!html.includes("Cross programme member"), "the closed programme's member name appears nowhere");
assert.ok(!html.includes("PS2"), "the closed solo project appears nowhere");
assert.ok(!html.includes("Closed solo project"), "the closed solo project's name appears nowhere");

// With no solo rows the group still renders the solo header note, never a 0 count.
const withoutSolo = projects.filter((row) => row.key !== "PS1" && row.key !== "PS2");
const second = D.portfolioBoard(programmeDoc, withoutSolo, work, msp);
const secondSoloAt = second.indexOf('<section class="pb-solo">');
assert.ok(secondSoloAt >= 0, "the solo section still renders without solo rows");
const secondSolo = second.slice(secondSoloAt, second.indexOf("</section>", secondSoloAt));
assert.ok(secondSolo.includes("no in-flight solo project"), 'the solo header reads "no in-flight solo project"');
assert.ok(!secondSolo.includes("pb-count"), "the solo header is a note, never a 0 count");

// Every programme closed and no solo project: the board renders its empty line.
const closedProgrammes = programme.map((row) => ({ ...row, status: "closed" }));
const third = D.portfolioBoard({ programme: closedProgrammes, projects: [] }, [], work, msp);
assert.ok(
  third.includes("No in-flight programme or solo project in the snapshot."),
  "an empty snapshot renders the board's empty line",
);
assert.ok(!third.includes("data-portfolio"), "an empty snapshot renders no portfolio wrapper");

console.log(
  "portfolio board: portfolio wrapper + label, programme link, tranche order, summed and per-project .pb-count numbers, the not-loaded and no-board lines, archived exclusion, solo rows, the no-solo note and the empty snapshot line OK",
);
NODE

if [ -z "$live" ]; then
  echo "== @verify=portfolio-board-live deployment-gated — CONVEYOR_LIVE_BASE is unset; run after"
  echo "   the publish and deploy: CONVEYOR_LIVE_BASE=https://conveyor.nonagentic.ai \\"
  echo "   bash scripts/ci/tests/portfolio_board.sh --live"
  exit 0
fi

echo "== @verify=portfolio-board-live served pack at $live"
node - "$live" <<'NODE'
"use strict";
const assert = require("node:assert/strict");
const vm = require("node:vm");

const base = process.argv[2].replace(/\/+$/, "");
const UA = { "User-Agent": "conveyor-portfolio-board-probe/1" };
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
    D && typeof D.portfolioBoard === "function",
    "the served pack must carry portfolioBoard (the deployment gate)",
  );
  const match = /window\.CONVEYOR_SNAPSHOT\s*=\s*(\{[\s\S]*\})\s*;?\s*$/.exec(snapshotSrc);
  assert.ok(match, "the served snapshot.js must be the expected wrapper");
  const snapshot = JSON.parse(match[1]);
  const programmeDoc = snapshot.programme || {};
  const projects = programmeDoc.projects || [];
  const work = snapshot.work || {};
  const msp = snapshot.msp || {};
  const html = D.portfolioBoard(programmeDoc, projects, work, msp);
  assert.ok(html.includes('id="portfolio-board"'), "the served renderer must emit the portfolio board");

  // The snapshot's record: every board names an existing project row — no board above project
  // level.
  const projectIds = new Set(projects.map((project) => project.id));
  for (const board of work.boards || []) {
    assert.ok(
      projectIds.has(board.project_id),
      `board ${board.id || "?"} names an existing project (got ${board.project_id})`,
    );
  }

  // Every in-flight programme's boarded live member is listed with its own count.
  const programmeIds = new Set(
    (programmeDoc.programme || [])
      .filter((row) => row.status !== "closed" && row.status !== "archived")
      .map((row) => row.id),
  );
  assert.ok(programmeIds.size > 0, "the served snapshot must carry an in-flight programme");
  const live = projects.filter(
    (project) =>
      programmeIds.has(project.programme_id) &&
      ["active", "paused"].includes(String(project.status || "").toLowerCase()),
  );
  assert.ok(live.length > 0, "the served snapshot must have a live programme member");
  const boards = new Set((work.boards || []).map((board) => board.project_id));
  const boarded = live.filter((project) => boards.has(project.id));
  assert.ok(boarded.length > 0, "the served snapshot must have a boarded live member");
  for (const project of boarded) {
    const key = project.key || project.id;
    assert.ok(html.includes(`data-project-key="${key}"`), `the served board must list ${key}`);
    const at = html.indexOf(`data-project-key="${key}"`);
    const row = html.slice(at, html.indexOf("</div>", at));
    assert.ok(/class="[^"]*\bpb-count\b/.test(row), `the served board must count ${key}'s cards`);
  }

  // The solo half: with no in-flight solo project the header carries the note, never a count.
  const soloLive = projects.filter(
    (project) =>
      project.programme_id == null &&
      ["active", "paused"].includes(String(project.status || "").toLowerCase()),
  );
  if (soloLive.length === 0) {
    assert.ok(html.includes("no in-flight solo project"), "the solo header reads no in-flight solo project");
  }
  const soloBoarded = soloLive.filter((project) => boards.has(project.id));

  console.log(
    `portfolio board live: ${programmeIds.size} programme(s), ${live.length} live member(s), ${boarded.length} boarded, ${soloBoarded.length} solo, rendered at ${base}`,
  );
})().catch((error) => {
  console.error("portfolio_board live:", error.message);
  process.exit(1);
});
NODE
