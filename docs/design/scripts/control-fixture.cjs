
// #1568: the Build Control page's publish-time snapshot. It is stubbed here because the page is
// opened over file:// (fetch of a local file is refused) — the same pattern the Standards live
// record uses. The fixture carries one REAL failure, one cancelled-only pull request, one
// still-running one, a clean one and a hold; the stale fixture marks the queue and units
// unreadable so "unknown" handling is exercised too.
"use strict";

const controlFixture = (() => {
  const sha = (letter) => letter.repeat(40);
  const at = new Date().toISOString();
  // Five minutes old: the ribbon must name the age ("5 min ago"), not the "just now" edge, so the
  // explicit-age assertion below is deterministic rather than dependent on how fast the check runs.
  const measuredAt = new Date(Date.now() - 5 * 60 * 1000).toISOString();
  const pass = { name: "checks", kind: "check", status: "completed", conclusion: "success", bucket: "success", completed_at: at, id: 1 };
  const counts = (extra) => ({ failure: 0, cancelled: 0, "in-progress": 0, skipped: 0, success: 1, unknown: 0, ...extra });
  return {
    schema: "conveyor-control/v1",
    measured_at: measuredAt,
    stale_after_seconds: 21600,
    source_sha: sha("c"),
    wip: {
      open_pull_requests: 5,
      holds: 1,
      open_units: 3,
      claim_branches: 2,
      queue_entries: 2,
      // #1776 P3: the owner's 2026-12-07 direction. Six lanes is the fixture's own evidence:
      // two claim branches plus five open PR heads, with #900 on both counted once.
      cap: 4,
      active_lanes: 6,
      over_cap: true,
      failing_pull_requests: 1,
      cancelled_only_pull_requests: 1,
      // #2029: a PR-less claim whose tip is a week old; the page names it, and an undateable
      // claim is badged "age unknown", never counted fresh.
      stale_claims: {
        count: 1,
        items: [
          { issue: 1568, ref: "issue/1568-control-page", last_commit_at: at, age_days: 8 },
        ],
      },
    },
    check_counts: { failure: 1, cancelled: 1, "in-progress": 1, skipped: 0, success: 4, unknown: 0 },
    pull_requests: [
      {
        number: 900, title: "the real red", head: "issue/900-real-red", head_sha: sha("a"),
        draft: false, labels: [], hold: false,
        checks: [{ name: "checks", kind: "check", status: "completed", conclusion: "failure", bucket: "failure", completed_at: at, id: 2 }, pass],
        counts: counts({ failure: 1 }), state: "failure",
      },
      {
        number: 901, title: "the cancelled run", head: "issue/901-cancelled", head_sha: sha("b"),
        draft: false, labels: [], hold: false,
        checks: [{ name: "label-contract", kind: "check", status: "completed", conclusion: "cancelled", bucket: "cancelled", completed_at: at, id: 3 }, pass],
        counts: counts({ cancelled: 1 }), state: "cancelled",
      },
      {
        number: 902, title: "the running check", head: "issue/902-running", head_sha: sha("d"),
        draft: false, labels: [], hold: false,
        checks: [{ name: "walk", kind: "check", status: "in_progress", conclusion: null, bucket: "in-progress", started_at: at, id: 4 }, pass],
        counts: counts({ "in-progress": 1 }), state: "in-progress",
      },
      {
        number: 903, title: "the clean pull request", head: "issue/903-clean", head_sha: sha("e"),
        draft: false, labels: [], hold: false, checks: [pass], counts: counts({}), state: "success",
      },
      {
        number: 904, title: "the hold", head: "issue/904-hold", head_sha: sha("f"),
        draft: false, labels: ["hold"], hold: true, checks: [pass], counts: counts({}), state: "success",
      },
    ],
    holds: [{ number: 904, title: "the hold", labels: ["hold"], head: "issue/904-hold", head_sha: sha("f") }],
    units: {
      open: 3,
      by_status: { "status:claimed": 2, "status:ready": 1 },
      items: [
        { number: 1568, title: "the control page", labels: ["unit", "status:claimed"], status: "status:claimed" },
        { number: 1569, title: "the reaper", labels: ["unit", "status:claimed"], status: "status:claimed" },
        { number: 1570, title: "the next unit", labels: ["unit", "status:ready"], status: "status:ready" },
      ],
    },
    claims: {
      branch_count: 2,
      branches: [
        { ref: "issue/1568-control-page", head_sha: sha("c"), issue: 1568 },
        { ref: "issue/900-real-red", head_sha: sha("a"), issue: 900 },
      ],
      // #2029: the stale reading the page badges beside the claim.
      stale: [
        { issue: 1568, ref: "issue/1568-control-page", last_commit_at: at, age_days: 8 },
      ],
    },
    merge_queue: {
      count: 2,
      entries: [
        { position: 1, state: "AWAITING_CHECKS", number: 1552, title: "queued one", head: "issue/1552", enqueued_at: at, wait_seconds: 1200 },
        { position: 2, state: "UNMERGEABLE", number: 1560, title: "queued two", head: "issue/1560", enqueued_at: at, wait_seconds: 600 },
      ],
    },
    merge_latency: { sample_size: 30, median_open_to_merge_seconds: 7200, source: "stub" },
    // #1776 P1/P4: the seed's categories against the record. Covered, with the three
    // hierarchy categories named as exempt zeros and owned by #1777.
    coverage: {
      schema: "standards-coverage/v1",
      ok: true,
      categories_total: 82,
      in_scope: 77,
      zero: [],
      exemptions: {
        decision: { reason: "the multi-level hierarchy is not instanced yet", owner: "#1777" },
        evidence: { reason: "the multi-level hierarchy is not instanced yet", owner: "#1777" },
        epic: { reason: "the multi-level hierarchy is not instanced yet", owner: "#1777" },
      },
    },
    // #1776 P2/P4: the canonical route leads its static export; the lag is the version gap.
    agreement: {
      schema: "record-agreement/v1",
      ok: true,
      live_count: 1814,
      fallback_count: 1801,
      lag: 1852,
      fallback_only: [],
      canonical_only: ["fixture-canonical-only"],
      reason: "ok: the canonical record leads the export by 13 artefacts",
    },
    errors: [],
  };
})();

// #2557: the stale control snapshot shared by the split V2 surface checkers, so the control and
// snapshot walks exercise the same stale shape. Non-enumerable: the page stub keeps its payload.
const controlStaleFixture = {
  schema: "conveyor-control/v1",
  measured_at: "2020-01-01T00:00:00Z",
  stale_after_seconds: 21600,
  source_sha: "d".repeat(40),
  wip: {
    open_pull_requests: 1,
    holds: null,
    open_units: null,
    claim_branches: null,
    queue_entries: null,
    // One readable source remains: the single PR head names one lane. Never a fabricated zero.
    cap: 4,
    active_lanes: 1,
    over_cap: false,
    failing_pull_requests: 0,
    cancelled_only_pull_requests: 0,
  },
  check_counts: { failure: 0, cancelled: 1, "in-progress": 0, skipped: 0, success: 1, unknown: 0 },
  pull_requests: controlFixture.pull_requests.filter((pr) => pr.number === 901),
  holds: null,
  units: null,
  claims: null,
  merge_queue: null,
  merge_latency: null,
  // #1776 P4: unread coverage and agreement arrive as null / ok:null; the page must say
  // unknown with the reason named, never green and never a fabricated count.
  coverage: null,
  agreement: { ok: null, reason: "the live record route did not answer" },
  errors: ["merge queue: the queue could not be read", "units: the unit list could not be read"],
};
Object.defineProperty(controlFixture, "controlStaleFixture", {
  value: controlStaleFixture,
  enumerable: false,
});

module.exports = controlFixture;
