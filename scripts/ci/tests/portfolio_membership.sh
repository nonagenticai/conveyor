#!/usr/bin/env bash
# portfolio_membership.sh — the snapshot names each row's portfolio and the pack groups by it
# (#1778). Binds the unit's scenarios to executed checks:
#
#   @verify=portfolio-membership-pack  the L1 rows group under the portfolio the snapshot names;
#       a row naming no portfolio stays unassigned, and a snapshot with no membership at all
#       keeps the flat list — no grouping is invented from absent data
#   @verify=portfolio-membership-live  deployment-gated: with CONVEYOR_LIVE_BASE set, the served
#       design snapshot carries a portfolio id on every programme and project row; without it the
#       live check is said to be deployment-gated
#
# The offline half runs the same pure functions the page renders (`docs/design/delivery.js`) in
# node; the rendered page is asserted by `check-v2.cjs` section 11. The live half reads the
# served `/design/data/snapshot.js`, which the design-pack publish refreshes after the merge.
#
# Run: bash scripts/ci/tests/portfolio_membership.sh [--live]
set -euo pipefail

repo="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
cd "$repo"

live="${CONVEYOR_LIVE_BASE:-}"
if [ "${1:-}" = "--live" ] && [ -z "$live" ]; then
  live="https://conveyor.nonagentic.ai"
fi

echo "== @verify=portfolio-membership-pack node delivery.js portfolioRows"
node <<'NODE'
"use strict";
const assert = require("node:assert/strict");

// delivery.js is a browser IIFE that attaches its pure renderers to `window`.
global.window = {};
require("./docs/design/delivery.js");
const D = window.CONVEYOR_DELIVERY;

const P = "12121212-1212-4212-8212-121212121212";
const PROG = "14141414-1414-4414-8414-141414141414";
const SOLO = "15151515-1515-4515-8515-151515151515";
const LOOSE = "16161616-1616-4616-8616-161616161616";
const CLOCK = Date.parse("2026-12-07T12:00:00Z");

// One programme and two solo projects in the same tenant: one solo names the programme's
// portfolio, the other names none — it must stay unassigned rather than be invented into one.
const snapshot = (withMembership) => ({
  programme: {
    programme: [
      {
        id: PROG,
        name: "Membership programme",
        status: "active",
        ...(withMembership ? { portfolio_id: P } : {}),
      },
    ],
    projects: [
      {
        id: SOLO,
        key: "SOLO",
        name: "Membership solo project",
        programme_id: null,
        status: "active",
        meta: {},
        ...(withMembership ? { portfolio_id: P } : {}),
      },
      {
        id: LOOSE,
        key: "LOOSE",
        name: "Unassigned project",
        programme_id: null,
        status: "active",
        meta: {},
      },
    ],
  },
  work: {
    boards: [
      { id: "board-solo", project_id: SOLO },
      { id: "board-loose", project_id: LOOSE },
    ],
    lists: [],
    cards: [],
    project_activity: [
      {
        project_id: SOLO,
        started_at: "2026-11-01T00:00:00Z",
        last_activity_at: "2026-12-01T00:00:00Z",
      },
      {
        project_id: LOOSE,
        started_at: "2026-11-10T00:00:00Z",
        last_activity_at: "2026-12-02T00:00:00Z",
      },
    ],
  },
});

const rows = (data) => {
  const index = D.activityIndex(data.programme, data.work, {}, CLOCK);
  return D.portfolioRows(data.programme, index, CLOCK, null, null);
};

const grouped = rows(snapshot(true));
assert.ok(grouped.grouped, "a snapshot naming portfolios returns the grouped rows");
assert.deepEqual(
  grouped.grouped.map((row) => (row.group ? { group: row.label } : { row: row.name })),
  [
    { group: `Portfolio ${P.slice(0, 8)}` },
    { row: "Membership programme" },
    { row: "Membership solo project" },
    { group: "Unassigned" },
    { row: "Unassigned project" },
  ],
  "the programme and the solo project group under the portfolio; the bare row stays unassigned",
);
assert.equal(
  (grouped.programmes.find((row) => row.id === PROG) || {}).portfolioId,
  P,
  "the programme roll-up carries its portfolio",
);
assert.equal(
  (grouped.standalone.find((row) => row.id === SOLO) || {}).portfolioId,
  P,
  "the solo project row carries its portfolio",
);

const legacy = rows(snapshot(false));
assert.equal(legacy.grouped, null, "a snapshot with no membership keeps the flat shape");
assert.deepEqual(
  [...legacy.programmes, ...legacy.standalone].map((row) => row.name),
  ["Membership programme", "Membership solo project", "Unassigned project"],
  "the legacy flat list is every in-flight row, in the same order",
);

console.log("portfolio membership: grouped and legacy shapes OK");
NODE

if [ -z "$live" ]; then
  echo "== @verify=portfolio-membership-live deployment-gated — CONVEYOR_LIVE_BASE is unset; run"
  echo "   after the publish and deploy: CONVEYOR_LIVE_BASE=https://conveyor.nonagentic.ai \\"
  echo "   bash scripts/ci/tests/portfolio_membership.sh --live"
  exit 0
fi

echo "== @verify=portfolio-membership-live served snapshot at $live"
python3 - "$live" <<'PY'
import json
import re
import sys
import urllib.request

base = sys.argv[1].rstrip("/")
url = f"{base}/design/data/snapshot.js"
# The estate's edge answers a generic client with 403; name the probe.
request = urllib.request.Request(
    url, headers={"User-Agent": "conveyor-portfolio-membership-probe/1"}
)
with urllib.request.urlopen(request, timeout=30) as response:
    body = response.read().decode("utf-8")
match = re.search(r"window\.CONVEYOR_SNAPSHOT\s*=\s*(\{.*\})\s*;?\s*$", body, re.S)
if not match:
    print("portfolio_membership: the served snapshot.js is not the expected wrapper", file=sys.stderr)
    sys.exit(1)
data = json.loads(match.group(1))
programme = data.get("programme") or {}
programme_rows = list(programme.get("programme") or [])
project_rows = list(programme.get("projects") or [])
if not programme_rows and not project_rows:
    print("portfolio_membership: the served snapshot carries no programme or project rows", file=sys.stderr)
    sys.exit(1)
missing = [row.get("id") for row in programme_rows + project_rows if not row.get("portfolio_id")]
if missing:
    print(
        f"portfolio_membership: {len(missing)} of {len(programme_rows) + len(project_rows)} "
        f"served rows name no portfolio: {missing[:5]}",
        file=sys.stderr,
    )
    sys.exit(1)
print(
    f"portfolio membership: {len(programme_rows)} programme row(s) and "
    f"{len(project_rows)} project row(s) carry their portfolio"
)
PY
