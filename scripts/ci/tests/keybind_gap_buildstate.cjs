#!/usr/bin/env node
/*
 * Dedicated closed-unit scenario tests for #2570 (design-pack BUILDSTATE.4), carried by gap
 * unit #3415 (lane/prompt-management-followup).
 *
 * #2570 was closed when the landing's manifest-coverage check stopped pinning the stale 2,180
 * denominator and read the served index's own total. The successor check lives in
 * docs/design/scripts/check-delivery.cjs (@verify=BUILDSTATE.4); the strict owner ruling of
 * 2026-12-22 forbids adding the old keys to that test, so these are dedicated new checks over
 * the same renderer:
 *   - BUILDSTATE.4-coverage-reads-index: the band renders "lists 2,131 of N" with N read from
 *     the supplied coverage object (manifestCoverage and stateOfBuild), never a pinned total,
 *     and never the dead-link claim "name no page".
 *   - BUILDSTATE.4-no-pinned-total: the rendered total follows the index count (2,248 and
 *     4,000 both render), the exact listed/total fraction stays asserted, and the stale
 *     literal "2,180" is not pinned in docs/design/scripts/check-v2.cjs.
 *
 * Offline: loads the pure renderer docs/design/delivery.js with a stubbed window; no browser,
 * no network, no clock.
 *
 * Usage: node scripts/ci/tests/keybind_gap_buildstate.cjs [<key>]   (no arg = both)
 */
"use strict";

const fs = require("node:fs");
const path = require("node:path");

const ROOT = path.resolve(__dirname, "..", "..", "..");
global.window = {};
require(path.join(ROOT, "docs/design/delivery.js"));
const D = global.window.CONVEYOR_DELIVERY;

const KEY_INDEX = "BUILDSTATE.4-coverage-reads-index";
const KEY_TOTAL = "BUILDSTATE.4-no-pinned-total";

function fail(message) {
  throw new Error(message);
}

function assert(condition, message) {
  if (!condition) fail(message);
}

if (!D || typeof D.stateOfBuild !== "function" || typeof D.manifestCoverage !== "function") {
  console.error("FAIL window.CONVEYOR_DELIVERY.stateOfBuild/manifestCoverage are not exported");
  process.exit(1);
}

// A complete design-pack assessment fixture (the shape stateOfBuild reads); the outputs family
// is intentionally unrelated to the coverage object passed beside it.
function assessment() {
  return {
    schema: "design-pack-assessment/v1",
    generated_at: "2026-12-12T10:34:53Z",
    clocks: {
      snapshot: { generated_at: "2026-12-11T21:03:38Z" },
      control: { measured_at: "2026-12-12T10:30:00Z" },
    },
    tiers: {
      merged: { state: "measured", count: 118, total: 1054, sampled: 120, unproven: 2 },
      verified: {
        state: "not_measured",
        count: 0,
        reason: "delivery.units is empty: the record carries no unit closure rows",
      },
      active: { state: "measured", count: 12 },
      claimed_only: { state: "measured", count: 14 },
      blocked: { state: "measured", count: 6 },
      documented_only: { state: "measured", count: 0 },
    },
    plan: {
      baseline: false,
      planned_rows: 0,
      schedule_baseline_rows: 44,
      dated_baselines: 0,
      kanban: {
        state: "measured",
        effort: {
          state: "measured",
          nodes: 111,
          sized: 111,
          unsized: 0,
          points: 430,
          open_points: 120,
        },
        sequence: {
          state: "measured",
          edges: 176,
          cycle: false,
          chain_length: 2,
          chain: ["S02", "S01", "S00"],
          projects: 14,
        },
        parallel: { state: "measured", cycle: false, width: 4, depth: 8, projects: 14 },
      },
    },
    flags: [],
    record: {
      families: [
        {
          id: "standards",
          label: "Standards artefacts",
          source: "data/standards.json",
          record: 2281,
          indexed: 2281,
          pages: 2282,
          dead: 0,
          orphans: 1,
          state: "measured",
          reason: null,
        },
        {
          id: "outputs",
          label: "Platform outputs",
          source: "docs/outputs.js",
          record: 2131,
          indexed: 2131,
          pages: 2131,
          dead: 0,
          orphans: 0,
          state: "measured",
          reason: null,
        },
        {
          id: "documents",
          label: "Tracked documents",
          source: "docs/documents.js",
          record: 1367,
          indexed: 1367,
          pages: 1367,
          dead: 0,
          orphans: 0,
          state: "measured",
          reason: null,
        },
      ],
      totals: [],
      dead_links: { count: 0, sample: [] },
      duplicates: { shared_titles: 0, rows: 2131, content_groups: 0 },
    },
  };
}

function coverage(indexed) {
  return {
    state: "measured",
    indexed,
    listed: 2131,
    unlisted: indexed - 2131,
    generated_at: "2026-12-11T21:03:38Z",
  };
}

function checkCoverageReadsIndex() {
  // The band's total is the coverage object's indexed count, never a pinned 2,180.
  const grown = D.stateOfBuild(assessment(), coverage(2248));
  assert(
    grown.includes("lists 2,131 of 2,248"),
    "a grown 2,248-row index must render 'lists 2,131 of 2,248'",
  );
  assert(!grown.includes("2,180"), "the band still names the stale 2,180 total");
  assert(!/name no page/.test(grown), "the band states the dead-link claim 'name no page'");
  assert(!/dead link/i.test(grown), "the band states a dead-link claim");

  // A second N proves the denominator tracks the supplied index, not a snapshot constant.
  const larger = D.stateOfBuild(assessment(), coverage(4000));
  assert(
    larger.includes("lists 2,131 of 4,000"),
    "a 4,000-row index must render 'lists 2,131 of 4,000'",
  );
  assert(!larger.includes("2,248"), "the band failed to follow the supplied index total");
  assert(!/name no page/.test(larger), "the larger band states 'name no page'");

  // manifestCoverage itself reads the manifest and the index: 2 of 3 paths listed => 3 indexed,
  // 2 listed, 1 unlisted. The denominator is the index length, never a literal.
  const measured = D.manifestCoverage(
    ["a.html", "b.html", "c.html"],
    { files: [{ path: "a.html" }, { path: "b.html" }], generated_at: "2026-12-11T21:03:38Z" },
  );
  assert(measured.state === "measured", `manifestCoverage state was ${measured.state}`);
  assert(measured.indexed === 3, `manifestCoverage indexed was ${measured.indexed}, expected 3`);
  assert(measured.listed === 2, `manifestCoverage listed was ${measured.listed}, expected 2`);
  assert(measured.unlisted === 1, `manifestCoverage unlisted was ${measured.unlisted}, expected 1`);
  assert(
    Array.isArray(measured.sample) && measured.sample.length === 1 && measured.sample[0] === "c.html",
    `manifestCoverage sample was ${JSON.stringify(measured.sample)}`,
  );
  console.log(`ok: ${KEY_INDEX} the coverage band reads the supplied index total and states no dead-link claim`);
}

function checkNoPinnedTotal() {
  // Every supplied total must render verbatim; a pinned constant would ignore one of them.
  for (const [indexed, rendered] of [
    [2248, "2,248"],
    [4000, "4,000"],
  ]) {
    const band = D.stateOfBuild(assessment(), coverage(indexed));
    assert(
      band.includes(`lists 2,131 of ${rendered}`),
      `the band did not render the supplied total ${rendered}`,
    );
  }

  // The exact listed/total fraction is still asserted from the coverage object (not weakened to
  // a bare "lists" or a dead-link claim).
  const delivery = fs.readFileSync(path.join(ROOT, "docs/design/scripts/check-delivery.cjs"), "utf8");
  assert(
    delivery.includes("D.stateOfBuild(buildAssessment,") &&
      delivery.includes("indexed: 2180") &&
      delivery.includes("/lists 2,131 of 2,180/.test(buildBand)"),
    "check-delivery.cjs no longer asserts the exact listed/total fraction from a supplied coverage object",
  );
  assert(
    delivery.includes("/name no page/.test(buildBand)"),
    "check-delivery.cjs no longer refuses the dead-link claim 'name no page'",
  );

  // The stale snapshot total is not pinned in the old v2 check either.
  const v2 = fs.readFileSync(path.join(ROOT, "docs/design/scripts/check-v2.cjs"), "utf8");
  assert(!v2.includes("2,180"), "check-v2.cjs pins the stale literal '2,180'");
  assert(
    !/lists 2,131 of 2,180/.test(v2),
    "check-v2.cjs pins the stale 'lists 2,131 of 2,180' assertion",
  );
  console.log(`ok: ${KEY_TOTAL} no snapshot total is pinned; the exact listed/total fraction is asserted from the index`);
}

const only = process.argv[2] || "";
try {
  if (!only || only === KEY_INDEX) checkCoverageReadsIndex();
  if (!only || only === KEY_TOTAL) checkNoPinnedTotal();
  if (only && only !== KEY_INDEX && only !== KEY_TOTAL) {
    console.error(`keybind_gap_buildstate: unknown key: ${only}`);
    process.exit(2);
  }
} catch (error) {
  console.error(`FAIL: ${only || "BUILDSTATE.4"} ${error.message}`);
  process.exit(1);
}
