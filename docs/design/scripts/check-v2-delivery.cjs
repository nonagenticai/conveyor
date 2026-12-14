// #2557: the V2 delivery view, L1-L4 views, deep links, readiness, artefact repository
// and roll-up board surfaces. Split from check-v2.cjs so the combined browser walk stays
// inside the design-pack surfaces runner's 300 s per-check deadline; each file is its own
// independent surface checker.
//
// Run: node docs/design/scripts/check-v2-delivery.cjs
//
// The public site carries the programme (Portfolio, Projects, Plan, Validation, Execution,
// Documents, Contribute, System architecture). The V2 product-design study is the operator
// console's: signed out it is neither in the sidebar nor reachable by a direct hash, except
// through the explicit reviewer mode `?design=1`.
//
// Run: node docs/design/scripts/check-v2-delivery.cjs
"use strict";

const { chromium } = require("playwright-core");
const assert = require("node:assert/strict");
const path = require("node:path");
const os = require("node:os");
const { pathToFileURL } = require("node:url");

const base = pathToFileURL(path.resolve(__dirname, "../studio.html")).href;
const shot = (name) => path.join(process.env.CONVEYOR_QA_OUTPUT || os.tmpdir(), name);
// #1568: the Build Control snapshot fixture, shared with check-v2-revisions.cjs.
const controlFixture = require("./control-fixture.cjs");


// #2388: the landing band's fixtures. The assessment mirrors the issue's scenario (1,054
// closed / 120 sampled / 118 linked / 2 unproven; verified NOT MEASURED; 0 of 44 dated) so the
// landing assertion binds the same contract as the pure-renderer fixtures in check-delivery.
const bandAssessment = {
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
  plan: { baseline: false, planned_rows: 0, schedule_baseline_rows: 44, dated_baselines: 0 },
  flags: [
    {
      id: "over_cap",
      label: "WIP over cap",
      value: "33 lanes vs cap 24",
      tone: "bad",
      source: "control.wip",
    },
  ],
  record: {
    families: [
      {
        id: "standards",
        label: "Standards artefacts",
        source: "data/standards.json",
        record: 2281,
        indexed: 2281,
        pages: 2281,
        dead: 0,
        orphans: 0,
        state: "measured",
        reason: null,
      },
      {
        id: "outputs",
        label: "Platform outputs",
        source: "docs/outputs.js",
        record: 2180,
        indexed: 2180,
        pages: 2180,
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
    duplicates: { shared_titles: 0, rows: 2180, content_groups: 0 },
  },
};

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

(async () => {
  const browser = await chromium.launch({
    executablePath:
      process.env.CHROME_BIN ||
      (process.platform === "darwin"
        ? "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"
        : undefined),
    headless: true,
  });
  let count = 0;
  try {
    const page = await browser.newPage({ viewport: { width: 1440, height: 1060 } });
    // #468: on a publish branch `data/snapshot.js` is the live pack; this check asserts the
    // design fixtures, so it asks the app for the no-snapshot shape before any page script.
    await page.addInitScript(() => {
      window.CONVEYOR_QA_NO_SNAPSHOT = true;
    });
    // #1568: serve the control snapshot to the page. Registered before the Standards stub so a
    // later wrapper delegates to this one; a test can replace the payload by setting
    // window.__CONTROL_FIXTURE__ in a later init script.
    await page.addInitScript((fixture) => {
      const realFetch = window.fetch;
      window.fetch = (url, options) => {
        if (String(url).includes("control.json")) {
          const body = window.__CONTROL_FIXTURE__ || fixture;
          return Promise.resolve(
            new Response(JSON.stringify(body), {
              status: 200,
              headers: { "content-type": "application/json" },
            }),
          );
        }
        return realFetch ? realFetch(url, options) : Promise.reject(new Error("no fetch"));
      };
    }, controlFixture);
    const errors = [],
      failed = [],
      external = [];
    page.on("pageerror", (e) => errors.push(e.message));
    page.on("requestfailed", (r) => {
      if (r.failure()?.errorText === "net::ERR_ABORTED") return;
      // #1167: the Standards destination asks for the publisher's live record and falls back to
      // the pack's static global when the fetch fails. Under file:// it always fails; that is the
      // tested fallback path, not a missing asset.
      // #2372/#2388: the Delivery page and the landing band ask for the publisher's assessment
      // and package manifest the same way; under file:// those fetches fail and the pages render
      // NOT MEASURED with the reason — also the tested fallback, not a missing asset.
      try {
        const path = new URL(r.url()).pathname;
        if (
          path.endsWith("/data/standards.json") ||
          path.endsWith("/data/assessment.json") ||
          path.endsWith("/data/manifest.json")
        ) {
          return;
        }
      } catch {
        // An unparseable URL is a real failure; fall through to the report below.
      }
      failed.push(r.url() + ": " + r.failure()?.errorText);
    });
    page.on("request", (r) => {
      if (!/^(file:|data:|blob:)/.test(r.url())) external.push(r.url());
    });
    const check = (value, label) => {
      assert(value, label);
      count++;
      console.log("PASS " + label);
    };
    const nav = async (name, query = "") => {
      await page.goto(`${base}${query}#${name}`);
      await page.reload();
      await page.waitForSelector("h1");
    };
    const action = async (name, filter = "") =>
      page.locator(`[data-v2="${name}"]${filter}`).first().click();
    const content = async () => page.locator("#main").innerText();
    // The L1 summary is rendered after the shell's h1; on a cold runner the read below can
    // outrun it (measured: design-pack red on #1176 while 392/392 passed locally; again on the
    // #1328 merge group, run 47038138459, where the 5 s bound lost while the same check passed
    // on the PR run). Wait, bounded, for the expected text; a genuine failure still fails the
    // check that follows.
    // @verify=qa-override.2
    // The bound is 45 s, and a timeout reloads once before it fails. Raised from 20 s on
    // 2026-12-10: `design-pack` redded on #2102 and #2130 within 16 minutes of each other, both
    // at this wait, while the same pack content passed on a merge-group run at 18:25 — and
    // neither branch touches `docs/design/`. The surfaces runner drives FOUR browser workers at
    // once (219 s wall for 8 commands), so the shell's h1 lands long before the route's text and
    // a cold, contended runner can lose a 20 s race. A reload re-runs the SPA boot against a
    // warm bundle, which is the difference between the #1176/#1328/#1962 class of false reds and
    // a real one: a genuine failure still fails every assertion that follows.
    const waitForText = async (text, timeout = 45000) => {
      const seen = () =>
        page.waitForFunction(
          (t) => (document.querySelector("#main")?.innerText || "").includes(t),
          text,
          { timeout },
        );
      try {
        await seen();
      } catch {
        // A swallowed timeout is indistinguishable from success and the next read then sees
        // stale text — the #1176, #1328 and #1962 false reds. Retry once on a fresh boot, then
        // name exactly what was waited for.
        await page.reload();
        await page.waitForSelector("h1");
        try {
          await seen();
        } catch {
          throw new Error(
            `timed out after ${timeout}ms (twice, once after a reload) waiting for ` +
              `${JSON.stringify(text)}`);
        }
      }
    };
    const sidebar = async () => page.locator("#sidebar").innerText();
    const overflow = async () =>
      page.evaluate(() => document.documentElement.scrollWidth > innerWidth + 1);

    // 10. The delivery view's positive path: a published snapshot carrying work in progress and
    // completed work, a two-tranche programme, a project board with cards, a work package with
    // child cards, and priced / unpriced-only spend. Every fixture id that a route uses is a
    // UUID, because the page validates route ids before lookup.
    const LIVE_PROG = "11111111-1111-4111-8111-111111111111";
    const DONE_PROG = "22222222-2222-4222-8222-222222222222";
    const P_T1 = "33333333-3333-4333-8333-333333333331";
    const P_T2 = "33333333-3333-4333-8333-333333333332";
    const P_DONE_A = "44444444-4444-4444-8444-444444444441";
    const P_DONE_B = "44444444-4444-4444-8444-444444444442";
    const P_LONE = "55555555-5555-4555-8555-555555555551";
    const P_LONE_DONE = "66666666-6666-4666-8666-666666666661";
    const P_LONE_QUIET = "77777777-7777-4777-8777-777777777771";
    const CARD_WP = "aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaa1";
    const CARD_CHILD_1 = "aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaa2";
    const CARD_CHILD_2 = "aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaa3";
    const CARD_LOOSE = "aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaa4";
    const CARD_LONE = "bbbbbbbb-bbbb-4bbb-8bbb-bbbbbbbbbbb1";
    const CARD_LONE_DONE = "bbbbbbbb-bbbb-4bbb-8bbb-bbbbbbbbbbb2";
    const UNKNOWN = "99999999-9999-4999-8999-999999999999";
    const UNKNOWN_CARD = "99999999-9999-4999-8999-999999999998";
    // #1097 P3: one unit row carries the typed readiness detail (story, Gherkin scenarios with
    // their @verify keys, six INVEST rows, DoD rows) and an older row carries the summary shape,
    // so both renderings the registry can publish are asserted. The snapshot stub below serves
    // the rows; the console's file:// page never fetches data/issues.json, so this is the same
    // `programme.issue_registry` the published pack embeds.
    const UNIT_DETAIL = 1097;
    const UNIT_SUMMARY = 1098;
    const DETAIL_READINESS = {
      schema: "unit-readiness-detail/v1",
      story:
        "As a fixture owner, I want the unit page to carry the typed artefacts, so that the check can assert each one.",
      scenarios: [
        {
          key: "P3.1",
          name: "the story sentence is rendered",
          part: "P3",
          given: ["a unit row carrying the readiness detail"],
          when: ["#delivery/<number> is rendered"],
          then: ["the story sentence is shown"],
        },
        {
          key: "P3.2",
          name: "the scenario carries its verify key",
          part: "P3",
          given: ["a scenario with an @verify key"],
          when: ["the unit page renders"],
          then: ["the key is shown beside the scenario name"],
        },
      ],
      invest: [
        { criterion: "Independent", evidence: "fixture evidence · Independent", met: true },
        { criterion: "Negotiable", evidence: "fixture evidence · Negotiable", met: true },
        { criterion: "Valuable", evidence: "fixture evidence · Valuable", met: true },
        { criterion: "Estimable", evidence: "fixture evidence · Estimable", met: false },
        { criterion: "Small", evidence: "fixture evidence · Small", met: true },
        { criterion: "Testable", evidence: "fixture evidence · Testable", met: true },
      ],
      dod: [
        { scenario: "P3.1", evidence: "fixture DoD evidence · P3.1", evidenced: true },
        { scenario: "P3.2", evidence: "fixture DoD evidence · P3.2", evidenced: false },
      ],
    };
    const SUMMARY_READINESS = {
      schema: "unit-readiness/v1",
      story: true,
      parts: 2,
      scenarios: 3,
      verified: 1,
      dor: {
        independent: true,
        negotiable: true,
        valuable: true,
        estimable: true,
        small: false,
        testable: true,
      },
      dod: { rows: 3, evidenced: 1 },
    };
    const registryIssues = [
      {
        number: UNIT_DETAIL,
        title: "Fixture detail unit",
        state: "OPEN",
        url: `https://github.com/nonagenticai/conveyor/issues/${UNIT_DETAIL}`,
        labels: [],
        readiness: DETAIL_READINESS,
      },
      {
        number: UNIT_SUMMARY,
        title: "Fixture summary unit",
        state: "CLOSED",
        url: `https://github.com/nonagenticai/conveyor/issues/${UNIT_SUMMARY}`,
        labels: [],
        readiness: SUMMARY_READINESS,
      },
    ];
    const deliveryUnits = [
      {
        issue_ref: String(UNIT_DETAIL),
        repo: "nonagenticai/conveyor",
        lane: "issue/1097-fixture",
        status: "active",
        steps: [],
        gates: [],
        closure: null,
      },
      {
        issue_ref: String(UNIT_SUMMARY),
        repo: "nonagenticai/conveyor",
        lane: "issue/1098-fixture",
        status: "completed",
        steps: [],
        gates: [],
        closure: null,
      },
    ];
    await page.addInitScript((fixtures) => {
      window.CONVEYOR_QA_NO_SNAPSHOT = false;
      Object.defineProperty(window, "CONVEYOR_SNAPSHOT", {
        configurable: true,
        set() {},
        get() {
          return {
            schema: "design-snapshot/v1",
            tenant: "nonagentic",
            generated_at: "2026-11-20T12:00:00Z",
            git_sha: "a".repeat(40),
            payload_sha256: "b".repeat(64),
            programme: {
              programme: [
                { id: "11111111-1111-4111-8111-111111111111", name: "Live programme", status: "active" },
                { id: "22222222-2222-4222-8222-222222222222", name: "Closed programme", status: "closed" },
              ],
              projects: [
                { id: "33333333-3333-4333-8333-333333333331", key: "T1", name: "Tranche one project", programme_id: "11111111-1111-4111-8111-111111111111", status: "active", meta: { tranche: 1, issues: [fixtures.linked], depends_on: [] } },
                { id: "33333333-3333-4333-8333-333333333332", key: "T2", name: "Tranche two project", programme_id: "11111111-1111-4111-8111-111111111111", status: "active", meta: { tranche: 2, issues: [], depends_on: [] } },
                { id: "44444444-4444-4444-8444-444444444441", key: "DA", name: "Closed programme project A", programme_id: "22222222-2222-4222-8222-222222222222", status: "closed", meta: { tranche: 1, issues: [], depends_on: [] } },
                { id: "44444444-4444-4444-8444-444444444442", key: "DB", name: "Closed programme project B", programme_id: "22222222-2222-4222-8222-222222222222", status: "closed", meta: { tranche: 2, issues: [], depends_on: [] } },
                { id: "55555555-5555-4555-8555-555555555551", key: "LONE", name: "Standalone live initiative", programme_id: null, status: "active", meta: { issues: [], depends_on: [] } },
                { id: "66666666-6666-4666-8666-666666666661", key: "DONE-LONE", name: "Standalone completed initiative", programme_id: null, status: "closed", meta: { issues: [], depends_on: [] } },
                { id: "77777777-7777-4777-8777-777777777771", key: "QUIET-LONE", name: "Standalone quiet completed initiative", programme_id: null, status: "closed", meta: { issues: [], depends_on: [] } },
              ],
              issue_registry: {
                schema: "issue-registry/v1",
                issues: fixtures.registryIssues,
              },
            },
            work: {
              // #1112: the app's derived read model. Portfolio = the counted programmes (live and
              // closed) + the standalone projects; tranche by `meta.tranche`; a project counts its
              // ROOT work packages only; a card entry is a work package, not a child card.
              progress: {
                portfolio: {
                  done: 2,
                  total: 4,
                  state: "in_progress",
                  execution: { queued: 0, running: 0, succeeded: 3, failed: 0, cancelled: 0 },
                  scenarios: { evidenced: 2, total: 3 },
                  unproven: 1,
                  inconsistent: 0,
                },
                programme: {
                  "11111111-1111-4111-8111-111111111111": {
                    done: 1,
                    total: 2,
                    state: "in_progress",
                    execution: { queued: 0, running: 0, succeeded: 0, failed: 0, cancelled: 0 },
                    scenarios: { evidenced: 2, total: 3 },
                    unproven: 1,
                    inconsistent: 0,
                  },
                  "22222222-2222-4222-8222-222222222222": {
                    done: 0,
                    total: 0,
                    state: "empty",
                    execution: { queued: 0, running: 0, succeeded: 0, failed: 0, cancelled: 0 },
                    scenarios: { evidenced: 0, total: 0 },
                    unproven: 0,
                    inconsistent: 0,
                  },
                },
                tranche: {
                  "tr-1": {
                    done: 1,
                    total: 2,
                    state: "in_progress",
                    execution: { queued: 0, running: 0, succeeded: 0, failed: 0, cancelled: 0 },
                    scenarios: { evidenced: 2, total: 3 },
                    specs: { authored: 2, total: 4 },
                    unproven: 1,
                    inconsistent: 0,
                  },
                  "tr-2": {
                    done: 0,
                    total: 0,
                    state: "empty",
                    execution: { queued: 0, running: 0, succeeded: 0, failed: 0, cancelled: 0 },
                    scenarios: { evidenced: 0, total: 0 },
                    unproven: 0,
                    inconsistent: 0,
                  },
                },
                project: {
                  "33333333-3333-4333-8333-333333333331": {
                    done: 1,
                    total: 2,
                    state: "in_progress",
                    execution: { queued: 0, running: 0, succeeded: 0, failed: 0, cancelled: 0 },
                    scenarios: { evidenced: 2, total: 3 },
                    unproven: 1,
                    inconsistent: 0,
                  },
                  "33333333-3333-4333-8333-333333333332": {
                    done: 0,
                    total: 0,
                    state: "empty",
                    execution: { queued: 0, running: 0, succeeded: 0, failed: 0, cancelled: 0 },
                    scenarios: { evidenced: 0, total: 0 },
                    unproven: 0,
                    inconsistent: 0,
                  },
                  "44444444-4444-4444-8444-444444444441": {
                    done: 0,
                    total: 0,
                    state: "empty",
                    execution: { queued: 0, running: 0, succeeded: 0, failed: 0, cancelled: 0 },
                    scenarios: { evidenced: 0, total: 0 },
                    unproven: 0,
                    inconsistent: 0,
                  },
                  "44444444-4444-4444-8444-444444444442": {
                    done: 0,
                    total: 0,
                    state: "empty",
                    execution: { queued: 0, running: 0, succeeded: 0, failed: 0, cancelled: 0 },
                    scenarios: { evidenced: 0, total: 0 },
                    unproven: 0,
                    inconsistent: 0,
                  },
                  "55555555-5555-4555-8555-555555555551": {
                    done: 0,
                    total: 1,
                    state: "in_progress",
                    execution: { queued: 0, running: 0, succeeded: 0, failed: 0, cancelled: 0 },
                    scenarios: { evidenced: 0, total: 0 },
                    unproven: 0,
                    inconsistent: 0,
                  },
                  "66666666-6666-4666-8666-666666666661": {
                    done: 1,
                    total: 1,
                    state: "completed",
                    execution: { queued: 0, running: 0, succeeded: 1, failed: 0, cancelled: 0 },
                    scenarios: { evidenced: 0, total: 0 },
                    unproven: 0,
                    inconsistent: 0,
                  },
                  "77777777-7777-4777-8777-777777777771": {
                    done: 0,
                    total: 0,
                    state: "empty",
                    execution: { queued: 0, running: 0, succeeded: 0, failed: 0, cancelled: 0 },
                    scenarios: { evidenced: 0, total: 0 },
                    unproven: 0,
                    inconsistent: 0,
                  },
                },
                card: {
                  "aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaa1": {
                    done: 0,
                    total: 1,
                    state: "in_progress",
                    execution: { queued: 0, running: 0, succeeded: 0, failed: 0, cancelled: 0 },
                    scenarios: { evidenced: 1, total: 2 },
                    unproven: 1,
                    inconsistent: 0,
                  },
                  "aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaa4": {
                    done: 1,
                    total: 1,
                    state: "completed",
                    execution: { queued: 0, running: 0, succeeded: 0, failed: 0, cancelled: 0 },
                    scenarios: { evidenced: 1, total: 1 },
                    unproven: 0,
                    inconsistent: 0,
                  },
                  "bbbbbbbb-bbbb-4bbb-8bbb-bbbbbbbbbbb1": {
                    done: 0,
                    total: 1,
                    state: "in_progress",
                    execution: { queued: 0, running: 0, succeeded: 0, failed: 0, cancelled: 0 },
                    scenarios: { evidenced: 0, total: 0 },
                    unproven: 0,
                    inconsistent: 0,
                  },
                  "bbbbbbbb-bbbb-4bbb-8bbb-bbbbbbbbbbb2": {
                    done: 1,
                    total: 1,
                    state: "completed",
                    execution: { queued: 0, running: 0, succeeded: 1, failed: 0, cancelled: 0 },
                    scenarios: { evidenced: 0, total: 0 },
                    unproven: 0,
                    inconsistent: 0,
                  },
                },
              },
              boards: [
                { id: "board-t1", project_id: "33333333-3333-4333-8333-333333333331" },
                { id: "board-lone", project_id: "55555555-5555-4555-8555-555555555551" },
                { id: "board-lone-done", project_id: "66666666-6666-4666-8666-666666666661" },
                { id: "board-lone-quiet", project_id: "77777777-7777-4777-8777-777777777771" },
              ],
              lists: [
                { id: "lane-t1-todo", board_id: "board-t1", name: "To do", kind: "active", position: 1 },
                { id: "lane-t1-done", board_id: "board-t1", name: "Done", kind: "done", position: 2 },
                { id: "lane-lone-todo", board_id: "board-lone", name: "To do", kind: "active", position: 1 },
                { id: "lane-lone-done-todo", board_id: "board-lone-done", name: "To do", kind: "active", position: 1 },
                { id: "lane-lone-quiet-todo", board_id: "board-lone-quiet", name: "To do", kind: "active", position: 1 },
              ],
              cards: [
                { id: "aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaa1", board_id: "board-t1", list_id: "lane-t1-todo", name: "Work package alpha", card_type_id: "ct-delivery", position: 1, created_at: "2026-11-01T00:00:00Z", updated_at: "2026-11-20T00:00:00Z" },
                { id: "aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaa2", board_id: "board-t1", list_id: "lane-t1-todo", parent_card_id: "aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaa1", name: "Child one", card_type_id: "ct-delivery", position: 2, created_at: "2026-11-02T00:00:00Z", updated_at: "2026-11-10T00:00:00Z" },
                { id: "aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaa3", board_id: "board-t1", list_id: "lane-t1-todo", parent_card_id: "aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaa1", name: "Child two", card_type_id: "ct-delivery", position: 3, created_at: "2026-11-03T00:00:00Z", updated_at: "2026-11-12T00:00:00Z", archived_at: "2026-11-12T00:00:00Z" },
                { id: "aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaa4", board_id: "board-t1", list_id: "lane-t1-todo", name: "Loose card", card_type_id: "ct-delivery", position: 4, created_at: "2026-11-04T00:00:00Z", updated_at: "2026-11-15T00:00:00Z" },
                { id: "bbbbbbbb-bbbb-4bbb-8bbb-bbbbbbbbbbb1", board_id: "board-lone", list_id: "lane-lone-todo", name: "Standalone card", card_type_id: "ct-delivery", position: 1, created_at: "2026-11-02T00:00:00Z", updated_at: "2026-11-19T00:00:00Z" },
                { id: "bbbbbbbb-bbbb-4bbb-8bbb-bbbbbbbbbbb2", board_id: "board-lone-done", list_id: "lane-lone-done-todo", name: "Completed initiative card", card_type_id: "ct-delivery", position: 1, created_at: "2026-06-01T00:00:00Z", updated_at: "2026-07-01T00:00:00Z" },
              ],
              card_types: [
                { id: "ct-delivery", code: "delivery_task", label: "Delivery task", definition: { acceptance: ["accept one"] } },
              ],
              project_activity: [
                { project_id: "33333333-3333-4333-8333-333333333331", started_at: "2026-11-01T00:00:00Z", last_activity_at: "2026-11-20T00:00:00Z" },
                { project_id: "33333333-3333-4333-8333-333333333332", started_at: "2026-11-05T00:00:00Z", last_activity_at: "2026-11-18T00:00:00Z" },
                { project_id: "44444444-4444-4444-8444-444444444441", started_at: "2026-08-01T00:00:00Z", last_activity_at: "2026-09-15T00:00:00Z" },
                { project_id: "44444444-4444-4444-8444-444444444442", started_at: "2026-08-10T00:00:00Z", last_activity_at: "2026-09-30T00:00:00Z" },
                { project_id: "55555555-5555-4555-8555-555555555551", started_at: "2026-11-02T00:00:00Z", last_activity_at: "2026-11-19T00:00:00Z" },
                { project_id: "66666666-6666-4666-8666-666666666661", started_at: "2026-06-01T00:00:00Z", last_activity_at: "2026-07-01T00:00:00Z" },
              ],
              runs: [],
              run_steps: [],
              approvals: [],
            },
            delivery: { units: fixtures.deliveryUnits },
            measure: {
              inference: {
                by_project: [
                  { project_id: "33333333-3333-4333-8333-333333333331", total_tokens: 1000000, cost_usd: "0.100000", priced_calls: 1, unpriced_calls: 0 },
                  { project_id: "44444444-4444-4444-8444-444444444441", total_tokens: 1500000, cost_usd: "0.420000", priced_calls: 2, unpriced_calls: 1 },
                  { project_id: "44444444-4444-4444-8444-444444444442", total_tokens: 500000, cost_usd: "0.080000", priced_calls: 1, unpriced_calls: 0 },
                  { project_id: "55555555-5555-4555-8555-555555555551", total_tokens: 250000, cost_usd: "0.035000", priced_calls: 1, unpriced_calls: 0 },
                  { project_id: "66666666-6666-4666-8666-666666666661", total_tokens: 42000, cost_usd: "0.000000", priced_calls: 0, unpriced_calls: 1 },
                ],
                by_card: [
                  { card_id: "aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaa1", total_tokens: 960000, cost_usd: "0.270000", priced_calls: 1, unpriced_calls: 0 },
                  { card_id: "aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaa2", total_tokens: 1000, cost_usd: "0.001000", priced_calls: 1, unpriced_calls: 0 },
                  { card_id: "aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaa4", total_tokens: 5000, cost_usd: "0.000000", priced_calls: 0, unpriced_calls: 1 },
                ],
              },
            },
            msp: {
              tranches: [
                { id: "tr-1", programme_id: "11111111-1111-4111-8111-111111111111", number: 1, state: "closed" },
                { id: "tr-2", programme_id: "11111111-1111-4111-8111-111111111111", number: 2, state: "active" },
              ],
              benefit_profiles: [],
              benefit_links: [],
              benefit_transitions: [],
              stakeholder_profiles: [],
              cadences: [],
              wbs_nodes: [
                { id: "wbs-1", project_id: "33333333-3333-4333-8333-333333333331", kind: "work_package", title: "Ship the delivery view", status: "open", acceptance: ["renders"] },
              ],
              tranche_reviews: [],
              register_items: [],
              project_baselines: [],
            },
            // #1106: the standard's diagram types and two diagram artefacts — one typed with a
            // recorded viewpoint and document, one untyped with neither notation nor document.
            architecture: {
              standard: [
                { id: "at-1", key: "solution_concept", name: "Solution Concept Diagram", artifact_kind: "diagram", phase_code: "A", plateau: "psa", mandatory: true, position: 1 },
                { id: "at-2", key: "benefits_diagram", name: "Benefits Diagram", artifact_kind: "diagram", phase_code: "E", plateau: "hld", mandatory: true, position: 2 },
              ],
              artifacts: [
                {
                  id: "art-1",
                  artifact_type_id: "at-1",
                  artifact_kind: "diagram",
                  title: "Solution concept",
                  status: "approved",
                  artifact_version: 2,
                  phase_code: "A",
                  plateau: "psa",
                  document_id: "doc-9",
                  purpose: "the claimed solution",
                  scope: "tenant",
                  contract_id: null,
                  meta: { viewpoint: "ArchiMate 3.2 / Motivation" },
                  entries: [
                    { axis_a: "Citizen", axis_b: "submits a claim", value: { note: "one record" }, position: 0 },
                    { axis_a: "Assessor", axis_b: "decides the claim", value: {}, position: 1 },
                  ],
                },
                {
                  id: "art-2",
                  artifact_type_id: null,
                  artifact_kind: "diagram",
                  title: "Unrecorded diagram",
                  status: "draft",
                  artifact_version: 1,
                  phase_code: "B",
                  plateau: "hld",
                  document_id: null,
                  purpose: "",
                  scope: "",
                  contract_id: null,
                  meta: {},
                  entries: [
                    { axis_a: "Only element", axis_b: "", value: { note: "a single recorded entry" }, position: 0 },
                  ],
                },
              ],
            },
          };
        },
      });
    }, { linked: UNIT_DETAIL, registryIssues, deliveryUnits });
    // #1129: a reload-time mutation of the served snapshot. The studio renders each route from a
    // full load (no hash router), so the override rides sessionStorage — which survives the
    // reload — into an init script registered AFTER the fixture's, before v2.js reads it.
    // @verify=qa-override.1
    // The fixture defines CONVEYOR_SNAPSHOT as a getter returning a FRESH object, so a mutation
    // must wrap that getter: the override is applied to each instance just before v2.js reads it.
    await page.addInitScript(() => {
      try {
        const mode = sessionStorage.getItem("qa-progress");
        if (!mode) return;
        // The snapshot fixture installs its getter AFTER this init script runs, so a single read
        // here can find nothing and silently leave the progress unmoved — exactly the false red
        // the wait below cannot repair. Poll briefly for the getter, then wrap it.
        const install = (attempt = 0) => {
          const descriptor = Object.getOwnPropertyDescriptor(window, "CONVEYOR_SNAPSHOT");
          const base = descriptor && descriptor.get;
          if (!base) {
            if (attempt < 250) setTimeout(() => install(attempt + 1), 20);
            return;
          }
          Object.defineProperty(window, "CONVEYOR_SNAPSHOT", {
            configurable: true,
            set() {},
            get() {
              const snapshot = base();
              const progress = snapshot && snapshot.work ? snapshot.work.progress : null;
              if (progress) {
                const empty = {
                  execution: { queued: 0, running: 0, succeeded: 0, failed: 0, cancelled: 0 },
                  scenarios: { evidenced: 0, total: 0 },
                  unproven: 0,
                  inconsistent: 0,
                };
                if (mode === "mutated") {
                  progress.portfolio = { ...empty, done: 3, total: 5, state: "in_progress" };
                }
                if (mode === "empty") {
                  progress.portfolio = { ...empty, done: 0, total: 0, state: "empty" };
                }
              }
              return snapshot;
            },
          });
        };
        install();
      } catch {}
    });

    // 10a. L1: in-flight first, completed history below it, with the observed span and spend.
    await page.setViewportSize({ width: 1440, height: 1060 });
    await nav("portfolio");
    const l1 = await content();
    const historyText = await page.locator("#main .gantt-history").textContent();
    check(l1.includes("Delivery timeline · portfolio"), "L1 renders the portfolio timeline");
    check(l1.includes("Live programme"), "L1 lists the in-flight programme");
    check(l1.includes("Standalone live initiative"), "L1 lists the in-flight standalone initiative");
    check(
      (await page.locator("#main .gantt").count()) === 2,
      "L1 draws the in-flight Gantt and one completed-history Gantt",
    );
    check(
      (await page.locator("#main .gantt-history").count()) === 1,
      "the completed section is its own Gantt",
    );
    check(
      (await page.locator("#main .gantt-history .gantt-head-label").first().textContent()) ===
        "Completed · history",
      "the completed section is labelled as history",
    );
    const sectionOrder = await page.evaluate(() =>
      [...document.querySelectorAll("#main .gantt")].map((el) =>
        el.classList.contains("gantt-history") ? "history" : "live",
      ),
    );
    check(sectionOrder.join(",") === "live,history", "in-flight work renders before completed history");
    check(
      (await page.locator('#main .gantt-history .gantt-row[data-state="completed"]').count()) === 2,
      "both completed L1 rows carry the completed state",
    );
    check(
      (await page.locator("#main .gantt-history .gantt-state.completed").count()) === 2,
      "each completed row states completed in visible text",
    );
    check(historyText.includes("Closed programme"), "L1 lists the completed programme");
    check(
      historyText.includes("Standalone completed initiative"),
      "L1 lists the completed standalone project",
    );
    const ganttText = (await page.locator("#main .gantt").allTextContents()).join("\n");
    check(
      !ganttText.includes("Standalone quiet completed initiative"),
      "a completed row with no observed activity stays absent from the timeline",
    );
    check(
      historyText.includes("1 Aug 2026 → 30 Sep 2026"),
      "the completed programme shows its observed span",
    );
    check(
      historyText.includes("2.0M tok · $0.50*"),
      "a priced completed row shows tokens and money, marked unpriced",
    );
    check(
      historyText.includes("42.0k tok · —*"),
      "an unpriced-only completed row shows —*, never a dollar figure",
    );
    check(!l1.includes("$0.00"), "no L1 row prices an unpriced call as $0.00");

    // #1129: the L1 summary reads the snapshot's portfolio entry and each programme row carries
    // its integrity counts; a mutation in the read model moves the displayed total, and an empty
    // portfolio says exactly that — never 0% or 100%.
    check(l1.includes("2/4 work packages"), "L1 carries the portfolio's derived total");
    check(l1.includes("1 done_unproven"), "a programme row names its unproven work packages");
    await page.evaluate(() => sessionStorage.setItem("qa-progress", "mutated"));
    await nav("portfolio");
    await waitForText("3/5 work packages");
    const l1Mutated = await content();
    check(
      l1Mutated.includes("3/5 work packages"),
      "a change in the derived counts reaches the L1 summary",
    );
    await page.evaluate(() => sessionStorage.setItem("qa-progress", "empty"));
    await nav("portfolio");
    await waitForText("no work packages");
    const l1Empty = await content();
    check(l1Empty.includes("no work packages"), "an empty portfolio is an explicit empty state");
    check(
      !l1Empty.includes("0%") && !l1Empty.includes("100%"),
      "an empty portfolio authors no percentage",
    );
    await page.evaluate(() => sessionStorage.removeItem("qa-progress"));
    await nav("portfolio");

    // 10b. L2: a programme with two tranches.
    await nav(`portfolio/${LIVE_PROG}`);
    const l2 = await content();
    check(l2.includes("Delivery timeline · programme"), "the programme deep link opens L2");
    check(
      l2.includes("Tranche one project") && l2.includes("Tranche two project"),
      "L2 renders both of the programme's projects",
    );
    check(
      /TRANCHES? 1 · CLOSED/i.test(l2) && /TRANCHES? 2 · ACTIVE/i.test(l2),
      "a two-tranche programme groups its projects under both tranches",
    );
    check(
      l2.includes("T1 closed") && l2.includes("T2 active"),
      "the tranche rail carries both tranche states",
    );
    const l2Rows = await page.locator("#main .gantt-row .gantt-name").allInnerTexts();
    check(
      l2Rows.includes("Tranche one project") && l2Rows.includes("Tranche two project"),
      "L2's timeline carries both of the programme's projects",
    );
    check(
      !l2Rows.includes("Standalone live initiative"),
      "L2's timeline lists only this programme's projects",
    );
    // #1112 P1.2: the tranche group carries the snapshot's derived counts, and an empty level is
    // an explicit zero, never a percentage. #1231: the group also carries the delivery standard's
    // own measure — its scenarios and specs — beside the work-package count.
    check(
      l2.includes(
        "1 project · 0 completed · 1/2 work packages · 2/3 scenarios · 2/4 specs · 1 done_unproven",
      ),
      "a tranche group carries the derived work-package count, its scenarios and specs, and the unproven name",
    );
    check(
      l2.includes("1 project · 0 completed · 0/0 work packages"),
      "an empty tranche level is an explicit zero, not a percentage",
    );
    // #1322: the table view lists the tranche level too, with the same record measure — a
    // table-only reader otherwise sees no tranche row at all.
    const tableGroups = await page.locator("#main .gantt-table-group").allTextContents();
    check(
      tableGroups.some(
        (text) =>
          text.includes("Tranche 1 · closed") &&
          text.includes("2/3 scenarios") &&
          text.includes("2/4 specs"),
      ),
      "the table view lists the closed tranche with its record measure",
    );

    // 10c. L3: the project kanban with a work package and a loose card.
    await nav(`projects/${P_T1}`);
    const l3 = await content();
    check(l3.includes("T1 · Tranche one project"), "the project deep link opens that project");
    check(l3.includes("Work package alpha"), "L3 renders the work-package card");
    check(l3.includes("WORK PACKAGE · 2"), "the work-package tile carries its child count");
    check(l3.includes("Loose card"), "L3 renders the loose card");
    check(
      (await page.locator("#main .kanban-col").count()) >= 2,
      "L3 renders its board lanes as columns",
    );
    check(l3.includes("961.0k tok · $0.27"), "a priced card shows tokens and money");
    check(l3.includes("5.0k tok · —*"), "an unpriced-only card shows —*, never $0.00");
    check(!l3.includes("$0.00"), "the project board never prices an unpriced call as $0.00");
    check(
      (await page
        .locator(`#main a.kanban-open[href="#projects/${P_T1}/wp/${CARD_WP}"]`)
        .count()) === 1,
      "the work-package card links to its L4 route",
    );
    // #1112 P1.1/P1.3: the project page renders its own Gantt over the ROOT work packages — the
    // child cards are not drawn as separate units — and every count is the snapshot's derived
    // `work.progress`, with the unproven card named rather than silently counted.
    check(l3.includes("T1 · Work package Gantt"), "the project page renders its work-package Gantt");
    check(
      (await page
        .locator(`#main a.gantt-name[href="#projects/${P_T1}/wp/${CARD_LOOSE}"]`)
        .count()) === 1,
      "a Gantt row opens its work package",
    );
    const projectGanttNames = await page.locator("#main .gantt-row .gantt-name").allInnerTexts();
    check(
      projectGanttNames.includes("Work package alpha") && !projectGanttNames.includes("Child one"),
      "the project Gantt draws the root work packages, never their children",
    );
    check(
      l3.includes("0/1 work packages") && l3.includes("1/1 work packages"),
      "each work-package row carries the derived count",
    );
    check(
      l3.includes("1 done_unproven"),
      "a done lane without its evidence is named, never counted silently",
    );
    check(
      (await page.locator('#main .gantt-row[data-state="completed"]').count()) === 1,
      "the completed work package row states completed",
    );

    // 10d. L4: the work package's own board with its child cards.
    await nav(`projects/${P_T1}/wp/${CARD_WP}`);
    const l4 = await content();
    check(l4.includes("T1 · Work package"), "the card deep link opens the work-package level");
    check(l4.includes("Work package alpha"), "L4 names the work package");
    check(l4.includes("Child one"), "L4 renders the open child card");
    check(l4.includes("1/2 cards done"), "L4 shows the child-card progress");
    check(l4.includes("No run is recorded"), "L4's empty execution is honest");
    check(
      (await page.locator('#main .kanban-col[data-lane="archived"] .kanban-card').count()) === 1,
      "the archived child renders once, in the archived column",
    );

    // 10e. Deep links: an unknown id must not silently fabricate a level. The programme id falls
    // back to the named portfolio level; the project id shows a real project's identity, never
    // the unknown id; an unknown card id is refused in words rather than rendered as a board.
    await nav(`portfolio/${UNKNOWN}`);
    const badProgramme = await content();
    check(
      badProgramme.includes("Delivery timeline · portfolio"),
      "an unknown programme id lands on the named portfolio level",
    );
    check(
      !badProgramme.includes("Delivery timeline · programme"),
      "an unknown programme id never fabricates a programme drill",
    );
    await nav(`projects/${UNKNOWN}`);
    const badProject = await content();
    check(
      badProject.includes("Unknown project") &&
        badProject.includes(UNKNOWN) &&
        badProject.split(UNKNOWN).length - 1 === 1,
      "the unknown project id appears only in the Unknown project note",
    );
    check(
      (await page.locator("#main h2").filter({ hasText: UNKNOWN }).count()) === 0,
      "an unknown project id is never rendered as a project heading",
    );
    check(
      badProject.includes("T1 · Tranche one project"),
      "an unknown project id falls back to a real project's named identity",
    );
    check(
      !badProject.includes("T1 · Work package</h2>"),
      "an unknown project id does not fabricate a work-package level",
    );
    // #1112 P1.3: a project with no work package says so; no bar is invented for it.
    await nav(`projects/${P_T2}`);
    const quietProject = await content();
    check(
      quietProject.includes("No work package is recorded for this project"),
      "a project with no work package says so rather than inventing a bar",
    );
    await nav(`projects/${P_T1}/wp/${UNKNOWN_CARD}`);
    const badCard = await content();
    check(
      badCard.includes("This card is not on this project's boards in the published snapshot."),
      "an unknown card id is refused explicitly, not silently rendered",
    );
    check(
      (await page.locator("#main .kanban-col").count()) === 0,
      "the refused card renders no board columns",
    );

    // 10f. #1097 P3: the unit page renders the registry's typed readiness — the story, the
    // Gherkin scenarios with their @verify keys, the six INVEST rows and the DoD rows — and the
    // linked-issues readiness cell opens that page. The older summary shape keeps its one line.
    // The unit route carries no h1, so it waits for the readiness panel itself.
    const unitNav = async (number) => {
      await page.goto(`${base}#delivery/${number}`);
      await page.reload();
      await page.waitForFunction(() =>
        (document.querySelector("#main")?.innerText || "").includes("Readiness · SPEC_V2 §5.8"),
      );
    };
    await unitNav(UNIT_DETAIL);
    const detailPage = await content();
    check(
      detailPage.includes(DETAIL_READINESS.story),
      "the unit page renders the readiness story sentence",
    );
    for (const scenario of DETAIL_READINESS.scenarios) {
      check(
        detailPage.includes(`Scenario: ${scenario.name}`),
        `the unit page names the scenario: ${scenario.key}`,
      );
      check(
        detailPage.includes(`@verify=${scenario.key}`),
        `the unit page carries the scenario's @verify key: ${scenario.key}`,
      );
      for (const [label, values] of [
        ["Given", scenario.given],
        ["When", scenario.when],
        ["Then", scenario.then],
      ])
        check(
          detailPage.includes(`${label} ${values.join("; ")}`),
          `the unit page carries the scenario's ${label} line: ${scenario.key}`,
        );
    }
    for (const row of DETAIL_READINESS.invest)
      check(
        detailPage.includes(row.criterion) && detailPage.includes(row.evidence),
        `the unit page carries the INVEST row: ${row.criterion}`,
      );
    check(detailPage.includes("not met"), "an unmet INVEST row carries its marker");
    // The table headers render uppercase via CSS (innerText reflects it).
    check(/DOD SCENARIO/i.test(detailPage), "the DoD rows are their own table");
    for (const row of DETAIL_READINESS.dod)
      check(
        detailPage.includes(row.scenario) && detailPage.includes(row.evidence),
        `the unit page carries the DoD row: ${row.scenario}`,
      );
    check(detailPage.includes("not evidenced"), "an unevidenced DoD row carries its marker");
    check(
      detailPage.includes("The body itself is never published; only these typed fields are."),
      "the readiness panel states that only the typed fields are published",
    );
    await unitNav(UNIT_SUMMARY);
    check(
      (await content()).includes(
        "story ✓ · 2 parts · 3 scenarios (1 verified) · DoR 5/6 · DoD 1/3 evidenced",
      ),
      "an older summary row keeps its one-line readiness summary",
    );
    // The Plan boards join T1's linked issue to the snapshot's registry; the readiness cell is
    // the anchor to the unit page and carries the compact detail line.
    await nav("plan");
    const readinessLink = page.locator(
      `#main a.unit-readiness-link[href="#delivery/${UNIT_DETAIL}"]`,
    );
    check(
      (await readinessLink.count()) === 1,
      "the linked-issues readiness cell is an anchor to the unit page",
    );
    const investMet = DETAIL_READINESS.invest.filter((row) => row.met === true).length;
    const dodEvidenced = DETAIL_READINESS.dod.filter((row) => row.evidenced === true).length;
    check(
      (await readinessLink.first().textContent()) ===
        `story · ${DETAIL_READINESS.scenarios.length} scenarios · ${investMet}/6 INVEST · ${dodEvidenced}/${DETAIL_READINESS.dod.length} evidenced`,
      "the linked-issues readiness cell carries the compact detail line",
    );

    // 10g. #1106: the Artefact repository draws a diagram from its own entries and names the
    // standard's diagram types; an unrecorded notation and an unlinked document are said so.
    await nav("adm");
    await page.click('[data-v2="tab"][data-value="Artefact repository"]');
    await page.waitForFunction(() =>
      (document.querySelector("#main")?.innerText || "").includes("Diagram types and notations"),
    );
    const galleryText = await content();
    check(
      galleryText.includes("Diagram types and notations"),
      "the standard's diagram types have a gallery",
    );
    const solutionCard = page.locator('.diagram-type-card[data-type="solution_concept"]');
    check(
      (await solutionCard.count()) === 1 &&
        (await solutionCard.first().innerText()).includes("1 artefact"),
      "a typed diagram artefact is counted on its type card",
    );
    const untypedCard = page.locator(".diagram-type-card.untyped");
    check(
      (await untypedCard.count()) === 1 &&
        (await untypedCard.first().innerText()).includes("1 artefact"),
      "a diagram with no standard type is counted separately",
    );
    check(
      ["ArchiMate 3.2", "UML 2.5.1", "BPMN 2.0"].every((name) => galleryText.includes(name)),
      "the notation legend names ArchiMate, UML and BPMN",
    );
    await page.click('[data-v2="adm-artifact"][data-id="art-1"]');
    await page.waitForFunction(() => document.querySelector("#main svg.diagram-view") !== null);
    const drawn = await content();
    check(
      (await page.locator("#main svg.diagram-view").count()) === 1,
      "the selected diagram is drawn as an inline SVG from its entries",
    );
    const drawnSvg = await page.locator("#main svg.diagram-view").first();
    const svgText = await drawnSvg.textContent();
    check(
      svgText.includes("Citizen") &&
        svgText.includes("submits a claim") &&
        svgText.includes("Assessor"),
      "the SVG carries the entries' elements and descriptions, not just a frame",
    );
    check(
      (await page.locator("#main svg.diagram-view .diagram-node").count()) >= 4,
      "the SVG lays out a node per element and per entry",
    );
    check(
      drawn.includes("Type Solution Concept Diagram") &&
        drawn.includes("phase A") &&
        drawn.includes("plateau psa"),
      "the caption names the type through the standard, its phase and its plateau",
    );
    check(drawn.includes("notation ArchiMate 3.2"), "the caption names the recorded viewpoint's notation");
    check(
      drawn.includes("submits a claim") && /Axis A/i.test(drawn),
      "the entries table remains beside the drawing",
    );
    await page.click('[data-v2="adm-artifact"][data-id="art-2"]');
    await page.waitForFunction(() =>
      (document.querySelector("#main")?.innerText || "").includes("no document linked"),
    );
    const unrecorded = await content();
    check(
      unrecorded.includes("notation not recorded") && unrecorded.includes("no document linked"),
      "an unrecorded notation and an unlinked document are said so, never guessed",
    );

    // 9. The destination prefers the live record (#1167 P4.1). `data/standards.js` is the build's
    // static copy; `/design/data/standards.json` is the publisher's rolling record. The stub
    // stands in for the server here (the harness loads file://): a newer record must replace the
    // static global and re-render. The sections above ran with the fetch failing — that is the
    // fallback path, and the static record rendered.
    await page.addInitScript(() => {
      // This page asks for the fixtures' shape and a stubbed live record; it must not also render
      // the snapshot's data panel, which would add a table beside the record (#1167).
      window.CONVEYOR_QA_NO_SNAPSHOT = true;
      const realFetch = window.fetch;
      window.fetch = (url, options) => {
        if (String(url).includes("standards.json")) {
          const live = {
            schema: "design-standards/v1",
            generated_at: "2099-01-01T00:00:00Z",
            git_sha: "probe",
            summary: {
              artefacts: 1,
              mandatory: 1,
              evidenced: 1,
              partial: 0,
              absent: 0,
              due: 1,
              required_due: 1,
              required_evidenced: 1,
              required_partial: 0,
              required_absent: 0,
              optional_due: 0,
              optional_absent: 0,
              scheduled: 0,
              standard_version: 4,
              scope_through_tranche: 8,
            },
            artefacts: [
              {
                id: "std-probe-liveness",
                standard: "MSP",
                category: "liveness probe",
                level: "programme",
                mandatory: true,
                due_state: "due",
                status: "evidenced",
                subject: { title: "probe" },
                sections: [{ heading: "Provenance", status: "evidenced" }],
                package_key: "",
              },
            ],
          };
          return Promise.resolve(
            new Response(JSON.stringify(live), {
              status: 200,
              headers: { "content-type": "application/json" },
            }),
          );
        }
        return realFetch ? realFetch(url, options) : Promise.reject(new Error("no fetch"));
      };
    });
    await nav("standards");
    await page.waitForFunction(
      () => (document.querySelector("#main")?.innerText || "").includes("liveness probe"),
      null,
      { timeout: 5000 },
    );
    const freshnessState = await page.evaluate(() => ({
      stamp: (window.CONVEYOR_STANDARDS || {}).generated_at || "",
      rows: document.querySelectorAll("#main table.e-table tbody tr").length,
      hasText: (document.querySelector("#main")?.innerText || "").includes("liveness probe"),
    }));
    check(
      freshnessState.hasText && freshnessState.rows === 1,
      "a newer live record replaces the static global and re-renders",
    );

    // 11. #1778: the portfolio page groups its programmes and solo projects by the membership the
    // snapshot carries — a row that names no portfolio stays unassigned rather than being invented
    // into one. Ids are UUIDs because the page validates route ids before lookup.
    const PF_PORTFOLIO = "12121212-1212-4212-8212-121212121212";
    const PF_PROGRAMME = "14141414-1414-4414-8414-141414141414";
    const PF_SOLO = "15151515-1515-4515-8515-151515151515";
    const PF_UNASSIGNED = "16161616-1616-4616-8616-161616161616";
    const portfolioFixture = (withMembership) => ({
      schema: "design-snapshot/v1",
      tenant: "nonagentic",
      generated_at: "2026-12-07T12:00:00Z",
      git_sha: "a".repeat(40),
      payload_sha256: "b".repeat(64),
      programme: {
        programme: [
          {
            id: PF_PROGRAMME,
            name: "Membership programme",
            status: "active",
            ...(withMembership ? { portfolio_id: PF_PORTFOLIO } : {}),
          },
        ],
        projects: [
          {
            id: PF_SOLO,
            key: "SOLO",
            name: "Membership solo project",
            programme_id: null,
            status: "active",
            meta: {},
            ...(withMembership ? { portfolio_id: PF_PORTFOLIO } : {}),
          },
          {
            id: PF_UNASSIGNED,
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
          { id: "board-solo", project_id: PF_SOLO },
          { id: "board-loose", project_id: PF_UNASSIGNED },
        ],
        lists: [],
        cards: [],
        project_activity: [
          {
            project_id: PF_SOLO,
            started_at: "2026-11-01T00:00:00Z",
            last_activity_at: "2026-12-01T00:00:00Z",
          },
          {
            project_id: PF_UNASSIGNED,
            started_at: "2026-11-10T00:00:00Z",
            last_activity_at: "2026-12-02T00:00:00Z",
          },
        ],
      },
      organisation: {},
      measure: {},
    });
    const installSnapshot = async (fixture) => {
      await page.addInitScript((value) => {
        window.CONVEYOR_QA_NO_SNAPSHOT = false;
        Object.defineProperty(window, "CONVEYOR_SNAPSHOT", {
          configurable: true,
          set() {},
          get() {
            return value;
          },
        });
      }, fixture);
    };
    await installSnapshot(portfolioFixture(true));
    await nav("portfolio");
    await waitForText("Membership solo project");
    const membershipShape = await page.evaluate(() =>
      [...(document.querySelector("#main .gantt-body")?.children || [])].map((node) =>
        node.classList.contains("gantt-group")
          ? { group: node.querySelector("span")?.innerText || "" }
          : { row: node.querySelector(".gantt-name")?.innerText || "" },
      ),
    );
    // The group labels are uppercased by the stylesheet; compare them case-insensitively and keep
    // the row names exact.
    const groupNamed = (entry, label) =>
      Boolean(entry && entry.group && entry.group.toLowerCase() === label.toLowerCase());
    check(
      membershipShape.length === 5 &&
        groupNamed(membershipShape[0], `Portfolio ${PF_PORTFOLIO.slice(0, 8)}`) &&
        membershipShape[1].row === "Membership programme" &&
        membershipShape[2].row === "Membership solo project" &&
        groupNamed(membershipShape[3], "Unassigned") &&
        membershipShape[4].row === "Unassigned project",
      "the portfolio groups its programme and solo project and leaves the unassigned row unassigned: " +
        JSON.stringify(membershipShape),
    );
    check(
      (await page.locator(`#main .gantt-body a[href="#projects/${PF_SOLO}"]`).count()) === 1 &&
        (await page.locator(`#main .gantt-body a[href="#portfolio/${PF_PROGRAMME}"]`).count()) === 1,
      "the grouped rows keep their drill links",
    );

    // 11b. A snapshot published before the projection names no portfolio: the page keeps the flat
    // list instead of inventing a group for every row.
    await installSnapshot(portfolioFixture(false));
    await nav("portfolio");
    await waitForText("Membership solo project");
    const legacyShape = await page.evaluate(() => ({
      groups: document.querySelectorAll("#main .gantt-group").length,
      text: document.querySelector("#main")?.innerText || "",
    }));
    check(
      legacyShape.groups === 0 &&
        legacyShape.text.includes("Membership programme") &&
        legacyShape.text.includes("Membership solo project"),
      "a snapshot without membership keeps the flat portfolio list: " +
        JSON.stringify(legacyShape.groups),
    );

    // 12. #1848: the programme view's roll-up board. The board is a VIEW over the live member
    // projects' existing boards, never a second work model: it groups the live projects' cards
    // by MSP tranche and project, counts open/done/archived per project (the archived card named
    // but excluded from open), says "no board in the snapshot" for a live member with none, and
    // lists neither a closed nor an archived member. The live set is the in-flight statuses
    // (active, paused). Ids are UUIDs because the page validates route ids before lookup.
    const PB_PROG = "19191919-1919-4919-8919-191919191919";
    const PB_A = "29292929-2929-4929-8929-292929292921";
    const PB_B = "29292929-2929-4929-8929-292929292922";
    const PB_CLOSED = "29292929-2929-4929-8929-292929292923";
    const PB_ARCHIVED = "29292929-2929-4929-8929-292929292924";
    const PB_CARD_ONE = "c1c1c1c1-c1c1-4c1c-8c1c-c1c1c1c1c1c1";
    const PB_CARD_TWO = "c2c2c2c2-c2c2-4c2c-8c2c-c2c2c2c2c2c2";
    const PB_CARD_THREE = "c3c3c3c3-c3c3-4c3c-8c3c-c3c3c3c3c3c3";
    const PB_CARD_DONE = "c4c4c4c4-c4c4-4c4c-8c4c-c4c4c4c4c4c4";
    const PB_CARD_ARCHIVED = "c5c5c5c5-c5c5-4c5c-8c5c-c5c5c5c5c5c5";
    const PB_CARD_CLOSED = "c6c6c6c6-c6c6-4c6c-8c6c-c6c6c6c6c6c6";
    const programmeBoardFixture = {
      schema: "design-snapshot/v1",
      tenant: "nonagentic",
      generated_at: "2026-12-08T12:00:00Z",
      git_sha: "e".repeat(40),
      payload_sha256: "f".repeat(64),
      programme: {
        programme: [{ id: PB_PROG, name: "Roll-up programme", status: "active" }],
        projects: [
          {
            id: PB_A,
            key: "PB12A",
            name: "Programme tranche 12 project",
            programme_id: PB_PROG,
            status: "active",
            meta: { tranche: 12, issues: [], depends_on: [] },
          },
          {
            id: PB_B,
            key: "PB13B",
            name: "Programme tranche 13 quiet project",
            programme_id: PB_PROG,
            status: "paused",
            meta: { tranche: 13, issues: [], depends_on: [] },
          },
          {
            id: PB_CLOSED,
            key: "PB12C",
            name: "Closed member project",
            programme_id: PB_PROG,
            status: "closed",
            meta: { tranche: 12, issues: [], depends_on: [] },
          },
          {
            id: PB_ARCHIVED,
            key: "PB13D",
            name: "Archived member project",
            programme_id: PB_PROG,
            status: "archived",
            meta: { tranche: 13, issues: [], depends_on: [] },
          },
        ],
      },
      work: {
        boards: [
          { id: "board-pb-a", project_id: PB_A },
          { id: "board-pb-closed", project_id: PB_CLOSED },
        ],
        lists: [
          { id: "lane-pb-intake", board_id: "board-pb-a", name: "Intake", kind: "intake", position: 1 },
          { id: "lane-pb-active", board_id: "board-pb-a", name: "In progress", kind: "active", position: 2 },
          { id: "lane-pb-done", board_id: "board-pb-a", name: "Done", kind: "done", position: 3 },
          { id: "lane-pb-closed", board_id: "board-pb-closed", name: "Done", kind: "done", position: 1 },
        ],
        cards: [
          { id: PB_CARD_ONE, board_id: "board-pb-a", list_id: "lane-pb-intake", name: "Roll-up card one", card_type_id: "ct-delivery", position: 1, created_at: "2026-12-01T00:00:00Z", updated_at: "2026-12-08T00:00:00Z" },
          { id: PB_CARD_TWO, board_id: "board-pb-a", list_id: "lane-pb-active", name: "Roll-up card two", card_type_id: "ct-delivery", position: 2, created_at: "2026-12-01T00:00:00Z", updated_at: "2026-12-08T00:00:00Z" },
          { id: PB_CARD_THREE, board_id: "board-pb-a", list_id: "lane-pb-active", name: "Roll-up card three", card_type_id: "ct-delivery", position: 3, created_at: "2026-12-01T00:00:00Z", updated_at: "2026-12-08T00:00:00Z" },
          { id: PB_CARD_DONE, board_id: "board-pb-a", list_id: "lane-pb-done", name: "Roll-up card shipped", card_type_id: "ct-delivery", position: 4, created_at: "2026-11-01T00:00:00Z", updated_at: "2026-11-20T00:00:00Z" },
          { id: PB_CARD_ARCHIVED, board_id: "board-pb-a", list_id: "lane-pb-active", name: "Roll-up card retired", card_type_id: "ct-delivery", position: 5, created_at: "2026-11-01T00:00:00Z", updated_at: "2026-11-10T00:00:00Z", archived_at: "2026-11-10T00:00:00Z" },
          { id: PB_CARD_CLOSED, board_id: "board-pb-closed", list_id: "lane-pb-closed", name: "Closed project card", card_type_id: "ct-delivery", position: 1, created_at: "2026-06-01T00:00:00Z", updated_at: "2026-07-01T00:00:00Z" },
        ],
        card_types: [
          { id: "ct-delivery", code: "delivery_task", label: "Delivery task", definition: { acceptance: ["accept one"] } },
        ],
        project_activity: [],
        runs: [],
        run_steps: [],
        approvals: [],
      },
      msp: {
        tranches: [
          { id: "pb-tr-12", programme_id: PB_PROG, number: 12, state: "active" },
          { id: "pb-tr-13", programme_id: PB_PROG, number: 13, state: "planned" },
        ],
      },
      organisation: {},
      measure: {},
    };
    await installSnapshot(programmeBoardFixture);
    await nav(`portfolio/${PB_PROG}`);
    await page.waitForSelector("#programme-board", { timeout: 20000 }).catch(() => {});
    const programmeBoard = page.locator("#programme-board");
    check(
      (await programmeBoard.count()) === 1,
      "the programme view carries the roll-up board",
    );
    const pbTranche12 = page.locator('#programme-board .pb-tranche[data-tranche="12"]');
    const pbTranche13 = page.locator('#programme-board .pb-tranche[data-tranche="13"]');
    check(
      (await pbTranche12.count()) === 1 && (await pbTranche13.count()) === 1,
      "the board groups its live projects under their MSP tranches",
    );
    const pbProjectA = page.locator('#programme-board .pb-project[data-project-key="PB12A"]');
    const pbProjectB = page.locator('#programme-board .pb-project[data-project-key="PB13B"]');
    check(
      (await pbProjectA.count()) === 1 && (await pbProjectB.count()) === 1,
      "each live project has its own group",
    );
    check(
      (await pbTranche12.innerText()).includes("Programme tranche 12 project") &&
        (await pbTranche13.innerText()).includes("Programme tranche 13 quiet project"),
      "each tranche group shows its live project",
    );
    // The counts read the live cards off the project's existing board: three open, one on the
    // done lane, one archived. Archived and done-lane cards are never counted as open.
    const pbCounts = (await pbProjectA.locator(".pb-count").allInnerTexts()).join(" ");
    const pbProjectText = await pbProjectA.innerText();
    check(
      /\b3\b/.test(pbCounts) && /open/i.test(pbProjectText),
      "the project's open count is its three live cards",
    );
    check(
      /\b1\b/.test(pbCounts) && /done/i.test(pbProjectText),
      "the done-lane card is counted as done",
    );
    check(
      /\b1\b/.test(pbCounts) && /archived/i.test(pbProjectText),
      "the archived card is named in the archived count",
    );
    check(
      !/\b(4|5)\b[^0-9]{0,6}open\b|\bopen\b[^0-9]{0,6}\b(4|5)\b/i.test(pbCounts),
      "the done-lane and archived cards are not counted as open",
    );
    const pbTrancheCounts = (await pbTranche12.locator(".pb-count").allInnerTexts()).join(" ");
    check(
      /\b3\b/.test(pbTrancheCounts),
      "the tranche group carries its live cards' counts",
    );
    check(
      (await pbProjectB.innerText()).includes("no board in the snapshot"),
      "a live member project without a board says exactly that, never zero",
    );
    const pbCardHrefs = await page.evaluate(() =>
      [...document.querySelectorAll("#programme-board a.pb-card")].map(
        (node) => node.getAttribute("href") || "",
      ),
    );
    check(
      pbCardHrefs.length >= 1 &&
        pbCardHrefs.every((href) => href.startsWith("#projects/") && href.includes("/wp/")),
      "every roll-up card links to a project work-package route",
    );
    check(
      pbCardHrefs.includes(`#projects/${PB_A}/wp/${PB_CARD_ONE}`),
      "a live card drills to #projects/<projectId>/wp/<cardId>",
    );
    const pbBoardText = await programmeBoard.innerText();
    check(
      !pbBoardText.includes("Closed member project") &&
        !pbBoardText.includes("Archived member project") &&
        !pbBoardText.includes("Closed project card"),
      "closed and archived member projects and their cards are not listed",
    );
    check(
      (await page.locator('#programme-board .pb-project[data-project-key="PB12C"]').count()) === 0 &&
        (await page.locator('#programme-board .pb-project[data-project-key="PB13D"]').count()) === 0,
      "no project group is drawn for a closed or archived member",
    );

    // 13. #1861: the portfolio view's roll-up board. Like the programme board it is a VIEW over
    // the live projects' existing boards, never a second work model: it groups an in-flight
    // programme's members by MSP tranche and project, counts open/done/archived per project (the
    // archived card named but never tiled or linked), says "no board in the snapshot" for a live
    // member with none, sums the programme head badge over its boarded members, lists the live
    // solo projects in their own group, and lists neither a closed programme, its member nor a
    // closed solo project. The live set is the in-flight statuses (active, paused). Ids are UUIDs
    // because the page validates route ids before lookup.
    const PFB_PORTFOLIO = "31313131-3131-4131-8131-313131313131";
    const PFB_PROG = "32323232-3232-4232-8232-323232323232";
    const PFB_CLOSED_PROG = "33333333-3333-4333-8333-333333333333";
    const PFB_12A = "34343434-3434-4434-8434-343434343434";
    const PFB_13B = "35353535-3535-4535-8535-353535353535";
    const PFB_13C = "36363636-3636-4636-8636-363636363636";
    const PFB_CLOSED_MEMBER = "37373737-3737-4737-8737-373737373737";
    const PFB_SOLO = "38383838-3838-4838-8838-383838383838";
    const PFB_CLOSED_SOLO = "39393939-3939-4939-8939-393939393939";
    const PFB_CARD_ONE = "d1d1d1d1-d1d1-4d1d-8d1d-d1d1d1d1d1d1";
    const PFB_CARD_TWO = "d2d2d2d2-d2d2-4d2d-8d2d-d2d2d2d2d2d2";
    const PFB_CARD_THREE = "d3d3d3d3-d3d3-4d3d-8d3d-d3d3d3d3d3d3";
    const PFB_CARD_DONE_ONE = "d4d4d4d4-d4d4-4d4d-8d4d-d4d4d4d4d4d4";
    const PFB_CARD_DONE_TWO = "d5d5d5d5-d5d5-4d5d-8d5d-d5d5d5d5d5d5";
    const PFB_CARD_ARCHIVED = "d6d6d6d6-d6d6-4d6d-8d6d-d6d6d6d6d6d6";
    const PFB_SOLO_CARD = "d7d7d7d7-d7d7-4d7d-8d7d-d7d7d7d7d7d7";
    const PFB_SOLO_DONE = "d8d8d8d8-d8d8-4d8d-8d8d-d8d8d8d8d8d8";
    const PFB_CLOSED_CARD = "d9d9d9d9-d9d9-4d9d-8d9d-d9d9d9d9d9d9";
    const PFB_CLOSED_SOLO_CARD = "dadadada-dada-4ada-8ada-dadadadadada";
    const portfolioBoardFixture = {
      schema: "design-snapshot/v1",
      tenant: "nonagentic",
      generated_at: "2026-12-08T13:00:00Z",
      git_sha: "7".repeat(40),
      payload_sha256: "8".repeat(64),
      programme: {
        programme: [
          {
            id: PFB_PROG,
            name: "Portfolio roll-up programme",
            status: "active",
            portfolio_id: PFB_PORTFOLIO,
          },
          {
            id: PFB_CLOSED_PROG,
            name: "PFB closed programme",
            status: "closed",
            portfolio_id: PFB_PORTFOLIO,
          },
        ],
        projects: [
          {
            id: PFB_12A,
            key: "PF12A",
            name: "PF12A tranche 12 project",
            programme_id: PFB_PROG,
            status: "active",
            portfolio_id: PFB_PORTFOLIO,
            meta: { tranche: 12, issues: [], depends_on: [] },
          },
          {
            id: PFB_13B,
            key: "PF13B",
            name: "PF13B tranche 13 quiet project",
            programme_id: PFB_PROG,
            status: "active",
            portfolio_id: PFB_PORTFOLIO,
            meta: { tranche: 13, issues: [], depends_on: [] },
          },
          {
            id: PFB_13C,
            key: "PF13C",
            name: "PF13C tranche 13 unboarded project",
            programme_id: PFB_PROG,
            status: "paused",
            portfolio_id: PFB_PORTFOLIO,
            meta: { tranche: 13, issues: [], depends_on: [] },
          },
          {
            id: PFB_CLOSED_MEMBER,
            key: "PFX1",
            name: "PFX1 closed programme member",
            programme_id: PFB_CLOSED_PROG,
            status: "closed",
            portfolio_id: PFB_PORTFOLIO,
            meta: { tranche: 12, issues: [], depends_on: [] },
          },
          {
            id: PFB_SOLO,
            key: "PS1",
            name: "PS1 portfolio solo project",
            programme_id: null,
            status: "active",
            portfolio_id: PFB_PORTFOLIO,
            meta: {},
          },
          {
            id: PFB_CLOSED_SOLO,
            key: "PS2",
            name: "PS2 closed solo project",
            programme_id: null,
            status: "closed",
            portfolio_id: PFB_PORTFOLIO,
            meta: {},
          },
        ],
      },
      work: {
        boards: [
          { id: "board-pfb-12a", project_id: PFB_12A },
          { id: "board-pfb-solo", project_id: PFB_SOLO },
          { id: "board-pfb-x1", project_id: PFB_CLOSED_MEMBER },
          { id: "board-pfb-s2", project_id: PFB_CLOSED_SOLO },
        ],
        lists: [
          { id: "lane-pfb-backlog", board_id: "board-pfb-12a", name: "Backlog", kind: "backlog", position: 1 },
          { id: "lane-pfb-done", board_id: "board-pfb-12a", name: "Done", kind: "done", position: 2 },
          { id: "lane-pfb-solo-backlog", board_id: "board-pfb-solo", name: "Backlog", kind: "backlog", position: 1 },
          { id: "lane-pfb-solo-done", board_id: "board-pfb-solo", name: "Done", kind: "done", position: 2 },
          { id: "lane-pfb-x1-done", board_id: "board-pfb-x1", name: "Done", kind: "done", position: 1 },
          { id: "lane-pfb-s2-done", board_id: "board-pfb-s2", name: "Done", kind: "done", position: 1 },
        ],
        cards: [
          { id: PFB_CARD_ONE, board_id: "board-pfb-12a", list_id: "lane-pfb-backlog", name: "Roll-up card one", card_type_id: "ct-delivery", position: 1, created_at: "2026-12-01T00:00:00Z", updated_at: "2026-12-08T00:00:00Z" },
          { id: PFB_CARD_TWO, board_id: "board-pfb-12a", list_id: "lane-pfb-backlog", name: "Roll-up card two", card_type_id: "ct-delivery", position: 2, created_at: "2026-12-01T00:00:00Z", updated_at: "2026-12-08T00:00:00Z" },
          { id: PFB_CARD_THREE, board_id: "board-pfb-12a", list_id: "lane-pfb-backlog", name: "Roll-up card three", card_type_id: "ct-delivery", position: 3, created_at: "2026-12-01T00:00:00Z", updated_at: "2026-12-08T00:00:00Z" },
          { id: PFB_CARD_DONE_ONE, board_id: "board-pfb-12a", list_id: "lane-pfb-done", name: "Roll-up card shipped", card_type_id: "ct-delivery", position: 4, created_at: "2026-11-01T00:00:00Z", updated_at: "2026-11-20T00:00:00Z" },
          { id: PFB_CARD_DONE_TWO, board_id: "board-pfb-12a", list_id: "lane-pfb-done", name: "Roll-up card accepted", card_type_id: "ct-delivery", position: 5, created_at: "2026-11-02T00:00:00Z", updated_at: "2026-11-21T00:00:00Z" },
          { id: PFB_CARD_ARCHIVED, board_id: "board-pfb-12a", list_id: "lane-pfb-backlog", name: "Roll-up card retired", card_type_id: "ct-delivery", position: 6, created_at: "2026-11-01T00:00:00Z", updated_at: "2026-11-10T00:00:00Z", archived_at: "2026-11-10T00:00:00Z" },
          { id: PFB_SOLO_CARD, board_id: "board-pfb-solo", list_id: "lane-pfb-solo-backlog", name: "Solo card live", card_type_id: "ct-delivery", position: 1, created_at: "2026-12-01T00:00:00Z", updated_at: "2026-12-08T00:00:00Z" },
          { id: PFB_SOLO_DONE, board_id: "board-pfb-solo", list_id: "lane-pfb-solo-done", name: "Solo card done", card_type_id: "ct-delivery", position: 2, created_at: "2026-11-01T00:00:00Z", updated_at: "2026-11-20T00:00:00Z" },
          { id: PFB_CLOSED_CARD, board_id: "board-pfb-x1", list_id: "lane-pfb-x1-done", name: "Closed programme card", card_type_id: "ct-delivery", position: 1, created_at: "2026-06-01T00:00:00Z", updated_at: "2026-07-01T00:00:00Z" },
          { id: PFB_CLOSED_SOLO_CARD, board_id: "board-pfb-s2", list_id: "lane-pfb-s2-done", name: "Closed solo card", card_type_id: "ct-delivery", position: 1, created_at: "2026-06-01T00:00:00Z", updated_at: "2026-07-01T00:00:00Z" },
        ],
        card_types: [
          { id: "ct-delivery", code: "delivery_task", label: "Delivery task", definition: { acceptance: ["accept one"] } },
        ],
        project_activity: [
          { project_id: PFB_12A, started_at: "2026-11-01T00:00:00Z", last_activity_at: "2026-12-06T00:00:00Z" },
          { project_id: PFB_13B, started_at: "2026-11-15T00:00:00Z", last_activity_at: "2026-12-05T00:00:00Z" },
          { project_id: PFB_13C, started_at: "2026-11-20T00:00:00Z", last_activity_at: "2026-12-07T00:00:00Z" },
          { project_id: PFB_SOLO, started_at: "2026-11-10T00:00:00Z", last_activity_at: "2026-12-07T00:00:00Z" },
        ],
        runs: [],
        run_steps: [],
        approvals: [],
      },
      msp: {
        tranches: [
          { id: "pfb-tr-12", programme_id: PFB_PROG, number: 12, state: "in_progress" },
          { id: "pfb-tr-13", programme_id: PFB_PROG, number: 13, state: "in_progress" },
        ],
      },
      organisation: {},
      measure: {},
    };
    await installSnapshot(portfolioBoardFixture);
    await nav("portfolio");
    await page.waitForSelector("#portfolio-board", { timeout: 20000 }).catch(() => {});
    await waitForText("PF12A tranche 12 project");
    const portfolioBoard = page.locator("#portfolio-board");
    const boardPlacement = await page.evaluate(() => {
      const board = document.querySelector("#portfolio-board");
      const gantt = document.querySelector("#main .gantt-body");
      if (!board || !gantt) return null;
      return {
        follows: (gantt.compareDocumentPosition(board) & Node.DOCUMENT_POSITION_FOLLOWING) !== 0,
      };
    });
    check(
      (await portfolioBoard.count()) === 1 && boardPlacement !== null && boardPlacement.follows,
      "the portfolio view carries the roll-up board below the Gantt",
    );
    const pbPortfolio = page.locator(
      `#portfolio-board .pb-portfolio[data-portfolio="${PFB_PORTFOLIO}"]`,
    );
    check(
      (await pbPortfolio.count()) === 1 &&
        (await pbPortfolio.innerText())
          .toLowerCase()
          .includes(`portfolio ${PFB_PORTFOLIO.slice(0, 8)}`),
      "the board groups its live rows under the id-derived portfolio label",
    );
    const pbProgramme = page.locator(
      `#portfolio-board .pb-programme[data-programme="${PFB_PROG}"]`,
    );
    check(
      (await pbProgramme.count()) === 1 &&
        (await page
          .locator(
            `#portfolio-board .pb-programme[data-programme="${PFB_PROG}"] .pb-programme-head a[href="#portfolio/${PFB_PROG}"]`,
          )
          .count()) === 1,
      "the live programme has its own group and its head drills to the programme view",
    );
    const pbTrancheOrder = await page.evaluate(
      (programmeId) =>
        [...document.querySelectorAll(
          `#portfolio-board .pb-programme[data-programme="${programmeId}"] .pb-tranche`,
        )].map((node) => node.getAttribute("data-tranche")),
      PFB_PROG,
    );
    check(
      pbTrancheOrder.join(",") === "12,13",
      "the live members are grouped under their MSP tranches in order: " +
        JSON.stringify(pbTrancheOrder),
    );
    const pbPortfolioTranche12 = page.locator(
      `#portfolio-board .pb-programme[data-programme="${PFB_PROG}"] .pb-tranche[data-tranche="12"]`,
    );
    const pbPortfolioTranche13 = page.locator(
      `#portfolio-board .pb-programme[data-programme="${PFB_PROG}"] .pb-tranche[data-tranche="13"]`,
    );
    check(
      (await pbPortfolioTranche12.count()) === 1 && (await pbPortfolioTranche13.count()) === 1,
      "tranche 12 and tranche 13 are each drawn",
    );
    check(
      (await pbPortfolioTranche12.innerText()).includes("PF12A tranche 12 project"),
      "tranche 12 names its boarded member project",
    );
    const pbTranche13Text = await pbPortfolioTranche13.innerText();
    check(
      pbTranche13Text.includes("PF13B tranche 13 quiet project") &&
        pbTranche13Text.includes("PF13C tranche 13 unboarded project"),
      "tranche 13 names both of its live member projects",
    );
    check(
      (pbTranche13Text.match(/no board in the snapshot/g) || []).length === 2,
      "each boardless member row says exactly that, never zero",
    );
    // The counts read the live cards off the member's existing board: three open on the backlog
    // lane, two on the done lane, one archived. Archived and done-lane cards are never open.
    const pbPortfolioCounts = (await pbPortfolioTranche12.locator(".pb-count").allInnerTexts()).join(" ");
    const pbTranche12Text = await pbPortfolioTranche12.innerText();
    check(
      /\b3\b/.test(pbPortfolioCounts) && /open/i.test(pbTranche12Text),
      "the member's open count is its three live backlog cards",
    );
    check(
      /\b2\b/.test(pbPortfolioCounts) && /done/i.test(pbTranche12Text),
      "both done-lane cards are counted as done",
    );
    check(
      /\b1\b/.test(pbPortfolioCounts) && /archived/i.test(pbTranche12Text),
      "the archived card is named in the archived count",
    );
    check(
      !/\b(4|5|6)\b[^0-9]{0,6}open\b|\bopen\b[^0-9]{0,6}\b(4|5|6)\b/i.test(pbPortfolioCounts),
      "the done-lane and archived cards are not counted as open",
    );
    const pbPortfolioCardHrefs = await page.evaluate(() =>
      [...document.querySelectorAll("#portfolio-board a.pb-card")].map(
        (node) => node.getAttribute("href") || "",
      ),
    );
    check(
      pbPortfolioCardHrefs.length >= 1 &&
        pbPortfolioCardHrefs.every((href) => href.startsWith("#projects/") && href.includes("/wp/")),
      "every roll-up card links to a project work-package route",
    );
    check(
      pbPortfolioCardHrefs.includes(`#projects/${PFB_12A}/wp/${PFB_CARD_ONE}`),
      "a live card drills to #projects/<projectId>/wp/<cardId>",
    );
    check(
      !pbPortfolioCardHrefs.some((href) => href.includes(PFB_CARD_ARCHIVED)),
      "the archived card is not tiled as a link",
    );
    const pbPortfolioText = await portfolioBoard.innerText();
    const pbTiledText = await page.evaluate(() =>
      [...document.querySelectorAll("#portfolio-board .pb-card")]
        .map((node) => node.textContent || "")
        .join(" | "),
    );
    check(
      !pbTiledText.includes("Roll-up card retired"),
      "the archived card's name is not tiled",
    );
    const pbSolo = page.locator("#portfolio-board .pb-solo", {
      hasText: "PS1 portfolio solo project",
    });
    const pbSoloCounts = (await pbSolo.locator(".pb-count").allInnerTexts()).join(" ");
    const pbSoloText = (await pbSolo.allInnerTexts()).join(" ");
    check(
      (await pbSolo.count()) === 1 &&
        /\b1\b/.test(pbSoloCounts) &&
        /open/i.test(pbSoloText) &&
        /done/i.test(pbSoloText),
      "the solo group names its live project with its one open and one done card",
    );
    check(
      !pbPortfolioText.includes("PFB closed programme") &&
        !pbPortfolioText.includes("PFX1 closed programme member") &&
        !pbPortfolioText.includes("PS2 closed solo project") &&
        !pbPortfolioText.includes("Closed programme card") &&
        !pbPortfolioText.includes("Closed solo card"),
      "a closed programme, its member, a closed solo project and their cards are not listed",
    );
    const pbClosedHrefs = await page.evaluate(
      (ids) =>
        [...document.querySelectorAll("#portfolio-board a")].filter((node) =>
          ids.some((id) => (node.getAttribute("href") || "").includes(id)),
        ).length,
      [PFB_CLOSED_PROG, PFB_CLOSED_MEMBER, PFB_CLOSED_SOLO],
    );
    check(pbClosedHrefs === 0, "no closed row carries a drill link");
    const pbProgrammeHead = page.locator(
      `#portfolio-board .pb-programme[data-programme="${PFB_PROG}"] .pb-programme-head`,
    );
    const pbHeadCounts = (await pbProgrammeHead.locator(".pb-count").allInnerTexts()).join(" ");
    check(
      (await pbProgrammeHead.count()) === 1 &&
        /\b3\b/.test(pbHeadCounts) &&
        /\b2\b/.test(pbHeadCounts) &&
        /\b1\b/.test(pbHeadCounts) &&
        /open/i.test(pbHeadCounts) &&
        /done/i.test(pbHeadCounts) &&
        /archived/i.test(pbHeadCounts),
      "the programme head badge sums its boarded members' open, done and archived cards",
    );
    check(errors.length === 0, "no browser runtime errors: " + errors.join(" | "));
    check(failed.length === 0, "no failed assets: " + failed.join(" | "));
    check(external.length === 0, "no external network dependencies: " + external.join(" | "));
    console.log(JSON.stringify({ checks: count, errors, failed, external }));
  } finally {
    await browser.close();
  }
})().catch((e) => {
  console.error(e);
  process.exit(1);
});
