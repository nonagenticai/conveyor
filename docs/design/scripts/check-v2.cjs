// The public design pack's programme boundary.
//
// The public site carries the programme (Portfolio, Projects, Plan, Validation, Execution,
// Documents, Contribute, System architecture). The V2 product-design study is the operator
// console's: signed out it is neither in the sidebar nor reachable by a direct hash, except
// through the explicit reviewer mode `?design=1`.
//
// Run: node docs/design/scripts/check-v2.cjs
"use strict";

const { chromium } = require("playwright-core");
const assert = require("node:assert/strict");
const path = require("node:path");
const os = require("node:os");
const { pathToFileURL } = require("node:url");

const base = pathToFileURL(path.resolve(__dirname, "../studio.html")).href;
const shot = (name) => path.join(process.env.CONVEYOR_QA_OUTPUT || os.tmpdir(), name);

// #1568: the Build Control page's publish-time snapshot. It is stubbed here because the page is
// opened over file:// (fetch of a local file is refused) — the same pattern the Standards live
// record uses. The fixture carries one REAL failure, one cancelled-only pull request, one
// still-running one, a clean one and a hold; the stale fixture marks the queue and units
// unreadable so "unknown" handling is exercised too.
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

    // 1. The public default is Portfolio, not the design study's fiction.
    await page.goto(base);
    await page.waitForSelector("h1");
    check((await page.locator("h1").innerText()) === "Portfolio", "the default page is Portfolio");

    // 2. The public sidebar announces the programme only.
    await nav("portfolio");
    const side = await sidebar();
    check(side.includes("PROGRAMME"), "sidebar group PROGRAMME");
    for (const id of [
      "portfolio",
      "projects",
      "outputs",
      "plan",
      "validation",
      "standards",
      "procedures",
      "execution",
      "control",
      "documents",
      "contribute",
      "architecture",
      "scope",
    ])
      check(
        (await page.locator(`#sidebar [data-page="${id}"]`).count()) === 1,
        "public sidebar destination " + id,
      );
    for (const id of [
      "overview",
      "organisation",
      "jobs",
      "authoring",
      "improve",
      "operations",
      "toolkits",
      "metering",
      "evals",
      "knowledge",
      "jobtypes",
      "tools",
      "constraints",
      "programme",
      "adm",
    ])
      check(
        (await page.locator(`#sidebar [data-page="${id}"]`).count()) === 0,
        "design destination is not announced: " + id,
      );

    // 3. Deep links and titles for the public programme pages.
    for (const [id, title] of [
      ["portfolio", "Portfolio"],
      ["projects", "Projects"],
      ["outputs", "Outputs"],
      ["plan", "Plan & WBS"],
      ["validation", "Validation"],
      ["standards", "Standards"],
      ["procedures", "Procedures"],
      ["execution", "Execution room"],
      ["control", "Build control"],
      ["documents", "Documents"],
      ["contribute", "Contribute"],
      ["architecture", "System architecture"],
      ["scope", "Capability scope"],
    ]) {
      await nav(id);
      check((await page.locator("h1").innerText()) === title, `${id} renders its title`);
      check((await page.locator("#crumb").innerText()) === title, `${id} breadcrumb matches`);
    }

    // 3a. The Standards destination enumerates the whole record (#1167). The pack's own record is
    // the source here; the deployed page serves the same schema from the live publisher.
    await nav("standards");
    const standardsRecord = await page.evaluate(() => {
      const record = window.CONVEYOR_STANDARDS || {};
      const artefacts = Array.isArray(record.artefacts) ? record.artefacts : [];
      const requiredAbsent = artefacts.find(
        (artefact) => artefact.mandatory !== false && artefact.status === "absent",
      );
      return {
        total: artefacts.length,
        mandatory: artefacts.filter((artefact) => artefact.mandatory !== false).length,
        scheduled: artefacts.filter((artefact) => (artefact.due_state || "due") === "scheduled")
          .length,
        required_due: artefacts.filter(
          (artefact) => artefact.mandatory !== false && (artefact.due_state || "due") === "due",
        ).length,
        required_scheduled: artefacts.filter(
          (artefact) =>
            artefact.mandatory !== false && (artefact.due_state || "due") === "scheduled",
        ).length,
        summary: record.summary || {},
        required_absent_id: requiredAbsent ? requiredAbsent.id : null,
      };
    });
    check(standardsRecord.total > 0, "the pack publishes a standards record");
    const standardsRows = await page.locator("#main table.e-table tbody tr").count();
    check(
      standardsRows === standardsRecord.total,
      `the Standards page lists every artefact (${standardsRows} of ${standardsRecord.total})`,
    );
    const standardsText = await content();
    const stdSummary = standardsRecord.summary;
    check(
      standardsText.includes(
        `${stdSummary.artefacts} · ${stdSummary.evidenced} evidenced · ${stdSummary.partial} partial · ${stdSummary.absent} absent`,
      ),
      "the destination's counts equal the record's own summary",
    );
    check(
      standardsText.includes(`${stdSummary.required_evidenced}/${stdSummary.required_due} evidenced`),
      "the required-due count equals the record's summary",
    );
    const optionalChip = await page
      .locator(".rail-chip", { hasText: "Optional · due" })
      .first()
      .innerText();
    check(
      optionalChip.includes(`/${stdSummary.optional_due} evidenced`) &&
        optionalChip.includes(`${stdSummary.optional_absent} absent`),
      "the optional tier is enumerated, not collapsed to a bare total",
    );

    // 3b. The filters are deep links and the absent class is findable — the symptom that started
    // this unit: an absent artefact was only discoverable through a stale static index.
    await nav("standards/all/absent/all/all");
    const absentRows = await page.locator("#main table.e-table tbody tr").count();
    check(
      absentRows === stdSummary.absent,
      `the absent filter lists every absent artefact (${absentRows})`,
    );
    if (standardsRecord.required_absent_id) {
      check(
        (await page
          .locator(`#main a[href="docs/standards/${standardsRecord.required_absent_id}.html"]`)
          .count()) === 1,
        "the required absence is findable by filter",
      );
    }
    await nav("standards/all/all/scheduled/all");
    const scheduledRows = await page.locator("#main table.e-table tbody tr").count();
    check(
      scheduledRows === stdSummary.scheduled,
      `the scheduled filter lists every not-due artefact (${scheduledRows})`,
    );
    await nav("standards/all/all/all/optional");
    const optionalRows = await page.locator("#main table.e-table tbody tr").count();
    check(
      optionalRows === standardsRecord.total - standardsRecord.mandatory,
      `the optional filter lists every optional artefact (${optionalRows})`,
    );

    // 3d. Every filter chip labels the rows it would show, and the label is the destination
    // (#1350): the count is computed under the other active filters, the class chips carry the
    // all-due-state counts the summary names its scope around, and the label equals the table
    // the reader lands on.
    const chips = async () =>
      page.evaluate(() =>
        [...document.querySelectorAll("#main a.rail-chip")].map((chip) => ({
          text: (chip.textContent || "").replace(/\s+/g, " ").trim(),
          href: chip.getAttribute("href") || "",
        })),
      );
    const rowsAt = async (href) => {
      await page.goto(base + href);
      await page.reload();
      await page.waitForSelector("h1");
      const rows = await page.locator("#main table.e-table tbody tr").count();
      const showing = await page.evaluate(() => {
        const text = document.querySelector("#main")?.innerText || "";
        const match = text.match(/Showing\s+(\d+)\s+of\s+(\d+)\s+artefacts/);
        return match ? Number(match[1]) : null;
      });
      return { rows, showing };
    };
    const labelCount = (text) => {
      const match = text.match(/(\d+)\s*$/);
      return match ? Number(match[1]) : NaN;
    };
    const everyChipIsItsDestination = async (route, label) => {
      await nav(route);
      const listed = await chips();
      check(listed.length > 0, `${label}: the destination renders filter chips`);
      for (const chip of listed) {
        const wanted = labelCount(chip.text);
        const { rows, showing } = await rowsAt(chip.href);
        check(Number.isFinite(wanted) && rows === wanted, `${label}: "${chip.text}" lists ${rows}`);
        check(showing === wanted, `${label}: "${chip.text}" says Showing ${showing}`);
      }
    };
    await everyChipIsItsDestination("standards", "every standards chip counts its destination");
    await everyChipIsItsDestination(
      "standards/all/absent/all/all",
      "a status filter still counts every chip's destination",
    );
    await nav("standards/all/all/all/required");
    const requiredChips = await chips();
    const dueChip = requiredChips.find((chip) => /^due \d+$/.test(chip.text));
    const scheduledChip = requiredChips.find((chip) => /^scheduled \d+$/.test(chip.text));
    check(
      dueChip && labelCount(dueChip.text) === stdSummary.required_due,
      "the class required view labels the required-and-due count",
    );
    check(
      scheduledChip && labelCount(scheduledChip.text) === standardsRecord.required_scheduled,
      "the class required view labels the required-but-scheduled count",
    );
    check(
      standardsText.includes("Required · due only") &&
        standardsText.includes("Optional · due only"),
      "the summary states its due scope",
    );
    check(
      standardsText.match(/Scheduled\s+(\d+)\s+not due/)?.[1] ===
        String(standardsRecord.scheduled),
      "the Scheduled summary counts the record's scheduled rows",
    );

    // P3.2's Given: a record that actually carries a third `due_state`. The probe page loads the
    // pack's record through a setter that appends one deferred row, so the Scheduled summary and
    // the Due=scheduled chip must agree by excluding it — not because the fixture happens to
    // contain only two values.
    const probeContext = await browser.newContext({ viewport: { width: 1440, height: 1060 } });
    try {
      const probePage = await probeContext.newPage();
      await probePage.addInitScript(() => {
        let record;
        Object.defineProperty(window, "CONVEYOR_STANDARDS", {
          configurable: true,
          get: () => record,
          set: (value) => {
            if (
              value &&
              Array.isArray(value.artefacts) &&
              value.artefacts.length &&
              !value.artefacts.some((artefact) => artefact.id === "std-third-state-probe")
            ) {
              value.artefacts.push({
                ...value.artefacts[0],
                id: "std-third-state-probe",
                due_state: "deferred",
              });
            }
            record = value;
          },
        });
      });
      await probePage.goto(`${base}#standards`);
      await probePage.waitForFunction(
        () => (document.querySelector("#main")?.innerText || "").includes("Scheduled"),
        { timeout: 20000 },
      );
      const probe = await probePage.evaluate(() => {
        const text = document.querySelector("#main")?.innerText || "";
        const summary = text.match(/Scheduled\s+(\d+)\s+not due/);
        const chip = [...document.querySelectorAll("#main a.rail-chip")]
          .map((element) => (element.textContent || "").replace(/\s+/g, " ").trim())
          .find((label) => /^scheduled \d+$/.test(label));
        const current = window.CONVEYOR_STANDARDS || {};
        return {
          summary: summary ? Number(summary[1]) : null,
          chip: chip ? Number(chip.match(/(\d+)$/)[1]) : null,
          expected: (current.artefacts || []).filter(
            (artefact) => (artefact.due_state || "due") === "scheduled",
          ).length,
          hasProbe: (current.artefacts || []).some(
            (artefact) => artefact.id === "std-third-state-probe",
          ),
        };
      });
      check(probe.hasProbe, "the probe record carries a third due_state");
      check(
        probe.summary === probe.expected && probe.chip === probe.expected,
        "a third due_state leaves the Scheduled summary and the Due chip equal",
      );
    } finally {
      await probeContext.close();
    }

    // 3c. One stamp: the summary rail and the destination state the same provenance (#1167 P2.1).
    // The QA init script above suppresses the snapshot (the fixtures' shape), and the programme
    // rail renders from the snapshot, so this pair is asserted on a page without that flag.
    const liveContext = await browser.newContext({ viewport: { width: 1440, height: 1060 } });
    try {
      const livePage = await liveContext.newPage();
      await livePage.goto(`${base}#portfolio`);
      await livePage.waitForSelector("h1");
      const railStampCount = await livePage.locator("#main .std-stamp").count();
      const railStamp = railStampCount
        ? await livePage.locator("#main .std-stamp").first().innerText()
        : "";
      check(railStampCount > 0, "the programme rail carries the record's stamp");
      check(
        (await livePage.locator('#main a[href="#standards"]').count()) >= 1,
        "the standards rail links the full record",
      );
      await livePage.goto(`${base}#standards`);
      await livePage.waitForSelector("#main .std-stamp");
      const pageStamp = await livePage.locator("#main .std-stamp").first().innerText();
      check(
        railStamp.length > 0 && railStamp === pageStamp,
        "the rail and the destination share one stamp",
      );

      // 3e. Every standards rail count is a destination (#1522 P2). The Scheduled chip names the
      // filtered route that lists exactly its rows, and the project rollup's remainder carries the
      // remaining projects' keys so its destination is the project-filtered record, never the
      // unfiltered one. Both are asserted by following the chip, not by re-deriving its count.
      // The @verify binding is scripts/ci/tests/documents_library.sh.
      await livePage.goto(`${base}#portfolio`);
      await livePage.waitForSelector("h1");
      const scheduledChip = livePage.locator("#main .rail-chip", { hasText: "Scheduled" }).first();
      const scheduledTag = await scheduledChip.evaluate((node) => node.tagName);
      const scheduledHref = await scheduledChip.getAttribute("href");
      check(
        scheduledTag === "A" && /^#standards\/all\/all\/scheduled\//.test(scheduledHref || ""),
        "the Scheduled chip is an anchor into its filtered destination",
      );
      const scheduledCount = await livePage.evaluate(
        () =>
          ((window.CONVEYOR_STANDARDS || {}).artefacts || []).filter(
            (artefact) => (artefact.due_state || "due") === "scheduled",
          ).length,
      );
      await livePage.goto(`${base}${scheduledHref}`);
      await livePage.waitForSelector("#main table.e-table");
      // One `a.std-link` per artefact row; the page also carries a three-row pack-sources
      // table in #main, so a bare `table tbody tr` count would include it.
      const scheduledShown = await livePage.locator("#main a.std-link").count();
      check(
        scheduledCount > 0 && scheduledShown === scheduledCount,
        `the Scheduled chip opens exactly the rows it counts (${scheduledShown} of ${scheduledCount})`,
      );

      await livePage.goto(`${base}#portfolio`);
      await livePage.waitForSelector("h1");
      const programmeHref = await livePage.evaluate(() => {
        const link = document.querySelector('#main a[href^="#portfolio/"]');
        return link ? link.getAttribute("href") : "";
      });
      check(Boolean(programmeHref), "the portfolio links a programme with its artefact rollup");
      if (programmeHref) {
        await livePage.goto(`${base}${programmeHref}`);
        await livePage.waitForSelector("#main .std-rail");
        const rollup = livePage
          .locator("#main .rail-chip", { hasText: "projects · filtered artefact record" })
          .first();
        const rollupTag = (await rollup.count())
          ? await rollup.evaluate((node) => node.tagName)
          : "";
        const rollupHref = (await rollup.count()) ? await rollup.getAttribute("href") : "";
        check(
          rollupTag === "A" && /^#standards\/all\/all\/all\/all\/./.test(rollupHref || ""),
          "the project rollup remainder is an anchor into a project-filtered destination",
        );
        if (rollupTag === "A") {
          const keys = decodeURIComponent(String(rollupHref).split("/")[5] || "").split(",");
          const expected = await livePage.evaluate(
            (wanted) =>
              ((window.CONVEYOR_STANDARDS || {}).artefacts || []).filter((artefact) =>
                wanted.includes((artefact.subject || {}).project_key),
              ).length,
            keys,
          );
          await livePage.goto(`${base}${rollupHref}`);
          await livePage.waitForSelector("#main table.e-table");
          const rendered = await livePage.locator("#main a.std-link").count();
          check(
            expected > 0 && rendered === expected,
            `the project-filtered destination lists every row it names (${rendered} of ${expected})`,
          );
        }
      }
    } finally {
      await liveContext.close();
    }

    // 3f. #2388: the studio landing states the build's measured state. Without an assessment
    // (the file:// pack carries none) the band is NOT MEASURED; with the assessment and the
    // manifest served, the band states the measured numbers and the coverage provenance.
    const bandContext = await browser.newContext({ viewport: { width: 1440, height: 1060 } });
    try {
      const bandPage = await bandContext.newPage();
      await bandPage.goto(`${base}#portfolio`);
      await bandPage.waitForSelector("h1");
      const band = bandPage.locator("#main .build-state");
      check((await band.count()) === 1, "the landing carries the state band");
      const emptyBand = (await band.first().innerText()).replace(/\s+/g, " ");
      check(
        /NOT MEASURED/.test(emptyBand) && /assessment is not loaded/.test(emptyBand),
        "an absent assessment is NOT MEASURED on the landing",
      );
      await bandPage.addInitScript((fixtures) => {
        const realFetch = window.fetch;
        const json = (body) =>
          Promise.resolve(
            new Response(JSON.stringify(body), {
              status: 200,
              headers: { "content-type": "application/json" },
            }),
          );
        window.fetch = (url, options) => {
          const name = String(url);
          if (name.includes("data/assessment.json")) return json(fixtures.assessment);
          if (name.includes("data/manifest.json")) {
            // The pack's own index names its pages; the fixture manifest lists its first 2,131
            // so the band reports coverage, never a fabricated dead link.
            const outputs = ((window.CONVEYOR_OUTPUTS || {}).outputs || [])
              .slice(0, 2131)
              .map((row) => ({ path: row && row.path }));
            return json({
              schema: "design-snapshot/v1",
              generated_at: "2026-12-11T21:03:38Z",
              files: outputs,
            });
          }
          return realFetch ? realFetch(url, options) : Promise.reject(new Error("no fetch"));
        };
      }, { assessment: bandAssessment });
      await bandPage.reload();
      // The refresh resolves after the first paint; wait for the measured verdict, not presence.
      await bandPage.waitForFunction(
        () =>
          /1,054 closed unit issues/.test(
            (document.querySelector("#main .build-state") || {}).innerText || "",
          ),
        null,
        { timeout: 15000 },
      );
      const measuredBand = (await bandPage.locator("#main .build-state").first().innerText()).replace(
        /\s+/g,
        " ",
      );
      check(/1,054 closed unit issues/.test(measuredBand), "BUILDSTATE.1 the landing states the closed-unit total");
      check(
        /118 of 120 sampled link a merged PR/.test(measuredBand) && /2 unproven/.test(measuredBand),
        "BUILDSTATE.1 the landing states the sample and the unproven count",
      );
      check(
        /NOT MEASURED/.test(measuredBand) && /delivery\.units is empty/.test(measuredBand),
        "BUILDSTATE.1 verified is NOT MEASURED with its reason",
      );
      // #2570: the served index grows between packs (2,180 when the fixture was written, 2,248
      // from bundle 27a9ea13). The listed slice stays exact; the denominator is the index's own
      // row count, so a grown pack cannot turn this red — and neither number is a snapshot claim.
      const indexedOutputs = await bandPage.evaluate(() => {
        const norm = (value) =>
          String(value == null ? "" : value)
            .replace(/\\/g, "/")
            .replace(/^(\.\.\/|\.\/)+/, "");
        return ((window.CONVEYOR_OUTPUTS || {}).outputs || [])
          .map((row) => norm(row && row.path))
          .filter(Boolean).length;
      });
      check(
        indexedOutputs > 2131 &&
          new RegExp(`lists 2,131 of ${indexedOutputs.toLocaleString("en-US")}`).test(measuredBand) &&
          !/name no page/.test(measuredBand),
        "BUILDSTATE.4 manifest coverage is provenance, not a dead-link claim",
      );
      check(
        measuredBand.includes("All 2,281 artefacts"),
        "BUILDSTATE.1 the band links the artefact record",
      );
    } finally {
      await bandContext.close();
    }

    // 4. A design-study hash is a sign-in gate publicly; ?design=1 is the reviewer's mode.
    await nav("organisation");
    check(
      (await content()).includes("part of the conveyor design study"),
      "a design destination is a sign-in gate publicly",
    );
    await nav("jobtypes");
    check(
      (await content()).includes("part of the conveyor design study"),
      "a legacy study page is a sign-in gate publicly",
    );
    for (const id of [
      "organisation",
      "jobs",
      "authoring",
      "improve",
      "operations",
      "toolkits",
      "metering",
      "jobtypes",
      "programme",
      "adm",
    ]) {
      await nav(id, "?design=1");
      check(
        (await page.locator("h1").count()) === 1,
        `the reviewer mode renders ${id} with one heading`,
      );
      check(
        !(await content()).includes("part of the conveyor design study"),
        `the reviewer mode is not the gate for ${id}`,
      );
    }

    // 4a. The programme-definition destination carries the MSP layer end to end.
    await nav("programme", "?design=1");
    check((await content()).includes("Definition set"), "the programme definition set renders");
    await page
      .locator('[data-v2="tab"][data-value="Benefits map & profiles"]')
      .first()
      .click();
    check((await content()).includes("Benefits map"), "the benefits map renders");
    await page
      .locator('[data-v2="tab"][data-value="Tranches & reviews"]')
      .first()
      .click();
    check((await content()).includes("Review · tranche 0"), "the tranche review renders");
    await page
      .locator('[data-v2="tab"][data-value="Benefits map & profiles"]')
      .first()
      .click();
    await page.locator('[data-v2="benefit"][data-id="BEN-03"]').first().click();
    await page
      .locator('[data-v2="tab"][data-value="Benefits realization"]')
      .first()
      .click();
    check(
      (await content()).includes("not measured"),
      "a benefit without a measured baseline is visible",
    );
    await page.locator('[data-v2="transition-record"]').first().click();
    check(
      (await content()).includes("benefit_baseline_missing"),
      "a transition without a baseline is refused",
    );
    for (const width of [1440, 1024, 390]) {
      await page.setViewportSize({ width, height: 1000 });
      await nav("programme", "?design=1");
      check(
        (await page.locator("h1").count()) === 1,
        `programme definition renders at ${width}`,
      );
      check(!(await overflow()), `programme definition has no page overflow at ${width}`);
    }
    await page.setViewportSize({ width: 1440, height: 1060 });
    await nav("programme");
    check(
      (await content()).includes("part of the conveyor design study"),
      "the programme destination is a sign-in gate publicly",
    );

    // 4b. The architecture-capability destination carries the TOGAF ADM layer end to end.
    await nav("adm", "?design=1");
    check((await content()).includes("Principles catalog"), "the principles catalog renders");
    check((await content()).includes("Tailored ADM profile"), "the tailored ADM profile renders");
    await page.locator('[data-v2="tab"][data-value="ADM phases"]').first().click();
    check((await content()).includes("Phase rail"), "the ADM phase rail renders");
    check((await content()).includes("Contracts across the ADM"), "the four contract kinds render");
    await page.locator('[data-v2="adm-advance"]').first().click();
    check(
      (await content()).includes("phase_artifacts_missing"),
      "a phase with a draft mandatory artefact is refused",
    );
    await page.locator('[data-v2="tab"][data-value="Artefact repository"]').first().click();
    await page.locator('[data-v2="adm-artifact"][data-id="ART-005"]').first().click();
    check((await content()).includes("Requirements catalog"), "a catalog opens with its entries");
    check((await content()).includes("REQ-011"), "the catalog's entries are rows");
    await page.locator('[data-v2="adm-artifact"][data-id="ART-003"]').first().click();
    check((await content()).includes("Stakeholder map"), "a matrix opens with its axes");
    await page.locator('[data-v2="adm-approve"]').first().click();
    check(
      (await content()).includes("a new version supersedes"),
      "an approval supersedes the version",
    );
    await page.locator('[data-v2="tab"][data-value="Board & compliance"]').first().click();
    check((await content()).includes("Compliance reviews"), "the compliance register renders");
    await page.locator('[data-v2="adm-waiver"]').first().click();
    check(
      (await content()).includes("waiver_owner_required"),
      "a waiver without an owner and date is refused",
    );
    await page.locator('[data-v2="adm-h-change"]').first().click();
    check((await content()).includes("Change request recorded"), "phase H records a change");
    await page.locator('[data-v2="adm-h-kata"]').first().click();
    check(
      (await content()).includes("phase_h_outcome_exists"),
      "phase H records exactly one outcome per review",
    );
    for (const width of [1440, 1024, 390]) {
      await page.setViewportSize({ width, height: 1000 });
      await nav("adm", "?design=1");
      check((await page.locator("h1").count()) === 1, `architecture capability renders at ${width}`);
      check(!(await overflow()), `architecture capability has no page overflow at ${width}`);
    }
    await page.setViewportSize({ width: 1440, height: 1060 });
    await nav("adm");
    check(
      (await content()).includes("part of the conveyor design study"),
      "the architecture capability is a sign-in gate publicly",
    );

    // 5. Without a snapshot every public page is honest; the coverage pack is still real.
    await nav("portfolio");
    check(
      (await content()).includes("No published snapshot is loaded"),
      "the public portfolio is honest without a snapshot",
    );
    // #528: a timeline is never drawn from a fixture — no snapshot, no `.gantt`, and no MSP/TOGAF
    // artefact rail either (the rails read the snapshot's rows, never the study fixtures).
    check(
      (await page.locator("#main .gantt").count()) === 0,
      "the portfolio timeline does not render without a snapshot",
    );
    check(
      (await page.locator("#main .delivery-rail").count()) === 0,
      "no tranche or benefit rail renders without a snapshot",
    );
    check(
      (await page.locator("#main .delivery-scorecard").count()) === 0,
      "no standards scorecard renders without a snapshot",
    );
    // The generated standards record is published beside the snapshot; without the snapshot the
    // view has no subject to attach it to and says nothing, rather than listing artefacts.
    check(
      (await page.locator("#main .std-rail").count()) === 0,
      "no standards artefact rail renders without a snapshot",
    );
    await nav("projects");
    check(
      (await content()).includes("No published snapshot is loaded"),
      "the public projects page is honest without a snapshot",
    );
    check(
      (await page.locator("#main .kanban").count()) === 0,
      "the project board does not render without a snapshot",
    );
    check(
      (await page.locator("#main .kanban-rework").count()) === 0,
      "the rework lane does not render without a snapshot",
    );
    await nav("plan");
    check(
      (await content()).includes("No published snapshot is loaded"),
      "the public Boards tab is live-only and says so",
    );
    check(
      (await page.locator('[data-v2-input="plan-seed-project"]').count()) === 0,
      "no plan seed is loaded",
    );
    await nav("execution");
    check(
      (await content()).includes("No published snapshot is loaded"),
      "the public execution room is honest without a snapshot",
    );
    await nav("procedures");
    check(
      (await content()).includes("not published on this pack"),
      "the public Procedures page is honest without a snapshot",
    );
    await nav("validation");
    const validation = await content();
    const measuredTotal = require(
      path.resolve(__dirname, "../data/coverage.json"),
    ).summary.projects.total;
    check(
      validation.includes(String(measuredTotal)),
      `the Validation page carries the measured ${measuredTotal} projects`,
    );
    await nav("contribute");
    check(
      (await content()).includes("No ready unit is published right now"),
      "the public contribute page is honest without a registry",
    );
    await nav("outputs");
    check(
      (await content()).includes("No output is published yet"),
      "the public outputs page is honest without a published row",
    );

    // 6. No fictional enterprise programme text renders on any public page.
    for (const id of [
      "portfolio",
      "projects",
      "outputs",
      "plan",
      "validation",
      "standards",
      "procedures",
      "execution",
      "control",
      "documents",
      "contribute",
      "architecture",
      "scope",
    ]) {
      await nav(id);
      const text = await content();
      for (const fiction of [
        "Connected public services",
        "Harvest identity baseline architecture",
        "Sample programme snapshot",
        "Citizen services",
      ])
        check(!text.includes(fiction), `${id} carries no fiction: ${fiction}`);
    }

    // 7. Documents reads the generated index, and platform outputs add their group.
    await nav("documents");
    check((await content()).includes("SPEC_V2"), "documents index lists SPEC_V2");
    check(
      (await page.locator('a[href="docs/SPEC_V2.html"]').count()) === 1,
      "documents index links SPEC_V2 as HTML",
    );
    await page.evaluate(() => {
      window.CONVEYOR_OUTPUTS = {
        schema: "design-outputs/v1",
        generated_at: "2026-11-13T00:00:00Z",
        outputs: [
          {
            id: "o-1",
            title: "Published note",
            project_id: "p-1",
            project_key: "S02",
            project_name: "Skeleton",
            path: "docs/output-o-1.html",
            updated_at: "2026-11-13T00:00:00Z",
          },
        ],
      };
    });
    await page.locator('#sidebar [data-page="documents"]').first().click();
    await page.waitForTimeout(200);
    check(
      (await page.locator("#main").textContent()).includes("Platform outputs"),
      "documents show the platform-outputs group",
    );
    check((await content()).includes("Published note"), "documents list the published output");
    check(
      (await page.locator('a[href="docs/output-o-1.html"]').count()) === 1,
      "the published output links its standalone page",
    );

    // 7a. The Documents library indexes the standards record (#1522 P1): one row per artefact,
    // each linking its published page, and the toolbar total counts them. The counts are read from
    // the same globals the page reads, so the assertion follows the record rather than a copy.
    // The @verify binding is scripts/ci/tests/documents_library.sh.
    const library = await page.evaluate(() => {
      const docs = (window.CONVEYOR_DOCUMENTS || {}).documents;
      const outputs = (window.CONVEYOR_OUTPUTS || {}).outputs;
      const record = window.CONVEYOR_STANDARDS || {};
      const artefacts = Array.isArray(record.artefacts) ? record.artefacts : [];
      return {
        docs: Array.isArray(docs) ? docs.length : 0,
        outputs: Array.isArray(outputs) ? outputs.length : 0,
        standards: artefacts.length,
        paths: artefacts.filter((artefact) => artefact.document && artefact.document.path).length,
      };
    });
    check(library.standards > 0, "the pack publishes the standards record the library indexes");
    const standardRows = await page.locator("#docs-standards .docs-item").count();
    check(
      standardRows === library.standards,
      `the Documents Standards group lists every artefact (${standardRows} of ${library.standards})`,
    );
    check(
      Number(await page.locator("#docs-standards .docs-count").innerText()) === library.standards,
      "the Standards group header carries the record's count",
    );
    check(
      (await page.locator("#docs-standards .docs-item a").count()) === library.paths,
      "every standards row links its published page",
    );
    const toolbarTotal = Number(
      ((await page.locator("#docs-shown").innerText()) || "").match(/^\d+/)?.[0],
    );
    check(
      toolbarTotal === library.docs + library.outputs + library.standards,
      `the Documents toolbar total includes the standards rows (${toolbarTotal})`,
    );

    await page.evaluate(() => {
      window.__standardsSaved = window.CONVEYOR_STANDARDS;
      window.CONVEYOR_STANDARDS = null;
    });
    await page.locator('#sidebar [data-page="documents"]').first().click();
    await page.waitForTimeout(200);
    check(
      (await content()).includes("index absent"),
      "an absent standards record says index absent",
    );
    check(
      (await page.locator("#docs-standards").count()) === 0,
      "an absent standards record renders no standards group",
    );
    check(
      (await page.locator(".docs-item").count()) === library.docs + library.outputs,
      "the tracked and output groups still render without the standards record",
    );
    await page.evaluate(() => {
      window.CONVEYOR_STANDARDS = window.__standardsSaved;
    });

    await page.locator('#sidebar [data-page="outputs"]').first().click();
    await page.waitForTimeout(200);
    check(
      (await content()).includes("Published note"),
      "the public Outputs page lists the published index",
    );
    check(
      (await page.locator('a[href="docs/output-o-1.html"]').count()) === 1,
      "the public Outputs page links the output's page",
    );

    // 7b. Build Control (#1568) reads the publish-time snapshot: open pull requests grouped by
    // terminal state, with a cancelled run kept out of the failure group, holds, units by status,
    // claims and the queue; a stale snapshot is named and an unread field is unknown, never zero.
    await nav("control");
    await page.waitForFunction(
      () => (document.querySelector("#control-body")?.innerText || "").includes("Cancelled"),
      null,
      { timeout: 10000 },
    );
    check((await page.locator("h1").innerText()) === "Build control", "control renders its title");
    const controlText = await content();
    check(
      (await page.locator("#control-group-cancelled").count()) === 1,
      "control renders the cancelled group",
    );
    check(
      (await page.locator("#control-group-cancelled").innerText()).includes("#901"),
      "a cancelled-only pull request is in the cancelled group",
    );
    check(
      !(await page.locator("#control-group-failure").innerText()).includes("#901"),
      "a cancelled-only pull request is not in the failure group",
    );
    check(
      (await page.locator("#control-group-failure").innerText()).includes("#900"),
      "a real failing check is in the failure group",
    );
    check(
      (await page.locator("#control-group-in-progress").innerText()).includes("#902"),
      "a still-running pull request is in the in-progress group",
    );
    check(
      (await page.locator("#control-group-success").innerText()).includes("#903"),
      "a green pull request is in the success group",
    );
    check(controlText.includes("hold"), "the hold label is shown");
    check(
      controlText.includes("status:claimed") && controlText.includes("status:ready"),
      "units are grouped by status",
    );
    check(controlText.includes("issue/1568-control-page"), "claim branches name their heads");
    check(controlText.includes("stale 8 d"), "the claims table badges the stale claim with its age");
    check(
      controlText.includes("AWAITING_CHECKS") && controlText.includes("#1552"),
      "merge-queue entries are shown",
    );
    check(controlText.includes("2.0 h"), "merge latency is rendered");
    check(
      (await page.locator("#control-state").innerText()) === "MEASURED",
      "a fresh snapshot is marked measured",
    );
    check(
      (await page.locator("#control-age").innerText()).includes("ago"),
      "the snapshot age is explicit",
    );

    // 7b-0. #1776 P4: the page carries the capped WIP, the category coverage and the record
    // agreement readings beside the queue.
    const wipPanelText = await page.locator("#control-wip").innerText();
    check(wipPanelText.includes("cap 4"), "the WIP panel names the 4-lane cap");
    check(
      wipPanelText.includes("6 active lanes") && wipPanelText.includes("over by 2"),
      "the WIP panel names the over-cap state",
    );
    check(
      wipPanelText.includes("Stale claims (7 d, no PR)"),
      "the WIP panel names the stale-claim row",
    );
    const coveragePanelText = await page.locator("#control-coverage").innerText();
    check(
      coveragePanelText.includes("covered"),
      "the coverage panel says the categories are covered",
    );
    check(
      coveragePanelText.includes("#1777"),
      "the exempt zero categories name their owner",
    );
    const agreementPanelText = await page.locator("#control-agreement").innerText();
    check(
      agreementPanelText.includes("1814") &&
        agreementPanelText.includes("1801") &&
        agreementPanelText.includes("1852"),
      "the agreement panel names both record counts and the lag",
    );

    // 7b-1. Phone width: the control page must not scroll horizontally at 390 px.
    await page.setViewportSize({ width: 390, height: 1060 });
    await nav("control");
    await page.waitForFunction(
      () => (document.querySelector("#control-body")?.innerText || "").includes("Cancelled"),
      null,
      { timeout: 10000 },
    );
    check(!(await overflow()), "control has no page overflow at 390px");
    await page.screenshot({ path: shot("conveyor-v2-control-390.png") });
    await page.setViewportSize({ width: 1440, height: 1060 });

    // 7b-2. A stale snapshot is named; an unread section is unknown, never a fabricated zero.
    await page.addInitScript((fixture) => {
      window.__CONTROL_FIXTURE__ = fixture;
    }, controlStaleFixture);
    await nav("control");
    await page.waitForSelector("#control-stale");
    const staleText = await content();
    check(
      (await page.locator("#control-state").innerText()) === "STALE",
      "a stale snapshot is marked STALE",
    );
    check(
      staleText.includes("STALE READING") && staleText.includes("older than"),
      "a stale reading is named, not presented as current",
    );
    check(staleText.includes("2020-01-01T00:00:00Z"), "the stale snapshot states its measurement time");
    check(
      (await page.locator("#control-body").innerText()).includes("unknown — could not be read"),
      "an unread section is unknown, never zero",
    );
    check(staleText.includes("KNOWN UNKNOWN"), "the unread fields are listed");

    // #1776 P4: an absent coverage or agreement reading is unknown with its reason named,
    // never green and never a fabricated zero.
    const staleCoverage = await page.locator("#control-coverage").innerText();
    check(
      staleCoverage.includes("unknown") &&
        !staleCoverage.includes("covered") &&
        !/\b0\b/.test(staleCoverage),
      "an absent coverage reading is unknown, never covered and never a fabricated zero",
    );
    const staleAgreement = await page.locator("#control-agreement").innerText();
    check(
      staleAgreement.includes("unknown") &&
        staleAgreement.includes("did not answer") &&
        !staleAgreement.includes("1814") &&
        !/\b0\b/.test(staleAgreement),
      "an absent agreement reading names its reason and fabricates no count",
    );

    // 8. Responsive: every public destination at 1440, 1024 and 390.
    const destinations = [
      "portfolio",
      "projects",
      "outputs",
      "plan",
      "validation",
      "standards",
      "procedures",
      "execution",
      "control",
      "documents",
      "contribute",
      "architecture",
    ];
    for (const width of [1440, 1024, 390]) {
      await page.setViewportSize({ width, height: 1060 });
      for (const id of destinations) {
        await nav(id);
        check(
          (await page.locator("h1").count()) === 1,
          `${id} renders one heading at ${width}px`,
        );
        check(!(await overflow()), `${id} has no page overflow at ${width}px`);
      }
    }

    // 9. Screenshots of the public page set.
    await page.setViewportSize({ width: 1440, height: 1060 });
    for (const id of destinations) {
      await nav(id);
      await page.evaluate(() => document.fonts.ready);
      await page.screenshot({ path: shot(`conveyor-v2-${id}.png`) });
    }

    // 9b. On a live snapshot every public page carries the feedback affordance, and the data
    // panel names only files the window actually serves. The snapshot is injected before the
    // page scripts so `live` is true without an HTTP server or a real publish.
    await page.addInitScript(() => {
      // #468: this section wants the live shape; the design-fixture flag above must stand down.
      window.CONVEYOR_QA_NO_SNAPSHOT = false;
      Object.defineProperty(window, "CONVEYOR_SNAPSHOT", {
        configurable: true,
        set() {},
        get() {
          return {
            schema: "design-snapshot/v1",
            tenant: "nonagentic",
            generated_at: "2026-11-16T00:00:00Z",
            git_sha: "a".repeat(40),
            deployed_at: "2026-11-16T06:00:00Z",
            payload_sha256: "b".repeat(64),
            programme: { feedback: [], projects: [] },
            work: { boards: [], lists: [], cards: [] },
            organisation: {},
            measure: {
              inference: {
                by_caller: [{ caller_kind: "agent_run", calls: 7, total_tokens: 900 }],
                by_model: [
                  {
                    model: "stub-model",
                    calls: 7,
                    prompt_tokens: 600,
                    completion_tokens: 300,
                    total_tokens: 900,
                    cache_hits: 2,
                  },
                ],
                totals: {
                  calls: 7,
                  prompt_tokens: 600,
                  completion_tokens: 300,
                  total_tokens: 900,
                  cache_hit_calls: 2,
                  cache_miss_calls: 5,
                  cache_write_calls: 0,
                  unknown_cache_calls: 0,
                  non_ok_calls: 0,
                },
              },
              note: "tokens are stored; cost is derived by the pinned price version",
            },
          };
        },
      });
    });
    for (const id of destinations) {
      await nav(id);
      const text = await content();
      check(text.includes("Live data & feedback"), `${id} carries the live data and feedback panel`);
      check(
        text.includes("STALE") && text.includes("2026-11-16T06:00:00Z"),
        `${id} marks data older than the deployed build STALE`,
      );
      check(
        (await page
          .locator('#main a[href="https://github.com/nonagenticai/conveyor/discussions"]')
          .count()) >= 1,
        `${id} links Discussions`,
      );
      check(
        (await page
          .locator('#main a[href*="/issues/new?labels=feedback"]')
          .count()) === 1,
        `${id} links the prefilled report`,
      );
      check(!text.includes("data/manifest.json"), `${id} carries no dead data link`);
      check(!text.includes("data/programme.json"), `${id} carries no dead programme link`);
    }

    // #470: a live snapshot must not make the signed-out sidebar announce the
    // Programme-definition design destination. The public site carries the programme pages; the
    // V2 design study's own sidebar (signed in, or `?design=1`) is the only one that names it.
    await nav("portfolio");
    check(
      (await page.locator('#sidebar [data-page="programme"]').count()) === 0,
      "a live snapshot does not announce the programme destination publicly",
    );

    // 9c. Metering reads the live measurement (#458). It is a design destination — `?design=1`
    // is the reviewer's mode the public visitor never gets — so the live shape is exercised here
    // with the snapshot injected above: the by-caller/by-model rows and totals come from the
    // payload, no fixture figure survives, and the snapshot's own cost note is shown.
    await nav("metering", "?design=1");
    const metered = await page.locator("#main").innerText();
    check(metered.includes("agent_run"), "metering renders the live caller rows");
    check(metered.includes("stub-model"), "metering renders the live model rows");
    check(metered.includes("Cache hits"), "metering renders the cache-hit total");
    check(metered.includes("5 misses"), "the cache figures are the payload's");
    check(
      !metered.includes("18.4M") && !metered.includes("$412.80"),
      "metering shows no fixture number",
    );
    check(
      metered.includes("cost is derived by the pinned price version"),
      "metering carries the snapshot's cost note",
    );

    // 9d. A snapshot without `measure` says so; it never borrows a fixture roll-up.
    await page.addInitScript(() => {
      Object.defineProperty(window, "CONVEYOR_SNAPSHOT", {
        configurable: true,
        set() {},
        get() {
          return {
            schema: "design-snapshot/v1",
            tenant: "nonagentic",
            generated_at: "2026-11-16T00:00:00Z",
            git_sha: "a".repeat(40),
            payload_sha256: "b".repeat(64),
            programme: { feedback: [], projects: [] },
            work: { boards: [], lists: [], cards: [] },
            organisation: {},
            measure: {},
          };
        },
      });
    });
    await nav("metering", "?design=1");
    const unmetered = await page.locator("#main").innerText();
    check(
      unmetered.includes("No measurement published"),
      "a snapshot without measure.inference says the measurement is not published",
    );
    check(
      !unmetered.includes("18.4M") && !unmetered.includes("$412.80"),
      "the no-measure page shows no fixture number",
    );
    // #867 / #782 P3.2: a pack from before the deployed-build stamp (or a local build) makes no
    // staleness claim; the 9d fixture carries no `deployed_at`.
    check(
      !unmetered.includes("STALE") && !unmetered.includes("deployed build"),
      "a pack with no deployed stamp makes no staleness claim",
    );

    // 9e. The same data served by a build that is older than it: no STALE badge, and the
    // deployed build is named.
    await page.addInitScript(() => {
      Object.defineProperty(window, "CONVEYOR_SNAPSHOT", {
        configurable: true,
        set() {},
        get() {
          return {
            schema: "design-snapshot/v1",
            tenant: "nonagentic",
            generated_at: "2026-11-16T00:00:00Z",
            git_sha: "a".repeat(40),
            deployed_at: "2026-11-15T00:00:00Z",
            payload_sha256: "b".repeat(64),
            programme: { feedback: [], projects: [] },
            work: { boards: [], lists: [], cards: [] },
            organisation: {},
            measure: {},
          };
        },
      });
    });
    await nav("contribute");
    const freshRibbon = await page.locator("#main").innerText();
    check(
      freshRibbon.includes("deployed build 2026-11-15T00:00:00Z") &&
        !freshRibbon.includes("STALE"),
      "data newer than the deployed build is fresh and names the build",
    );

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

    // @verify=STUDIOF.1 — the shell and About state the active mode instead of a hard-coded sandbox
    // A fresh context per mode: the init scripts above accumulate (the live snapshot fixture is
    // the latest one), so the sandbox shape needs its own page with only the QA flag.
    {
      const sandboxContext = await browser.newContext({
        viewport: { width: 1440, height: 1060 },
      });
      try {
        const sandboxPage = await sandboxContext.newPage();
        await sandboxPage.addInitScript(() => {
          window.CONVEYOR_QA_NO_SNAPSHOT = true;
        });
        await sandboxPage.goto(`${base}?design=1#portfolio`);
        await sandboxPage.waitForSelector("h1");
        check(
          (await sandboxPage.locator("#mode-label").innerText()).includes("DESIGN SANDBOX"),
          "the sandbox shell label names the design sandbox",
        );
        check(
          (await sandboxPage.locator("#site-status").innerText()).includes("Design sandbox"),
          "the sandbox footer names the design sandbox",
        );
        await sandboxPage.click('.statusbar [data-action="about"]');
        await sandboxPage.waitForSelector("#dialog[open]");
        const sandboxAbout = await sandboxPage.locator("#dialog").innerText();
        check(
          sandboxAbout.includes("local, interactive design study"),
          "sandbox About keeps the local design study copy",
        );
        check(
          sandboxAbout.includes("resets on reload"),
          "sandbox About states work data resets on reload",
        );
        check(
          sandboxAbout.includes("No backend"),
          "sandbox About states no backend is connected",
        );
        await sandboxPage.click('#dialog .dialog-head [data-action="close-dialog"]');
        await sandboxPage.waitForFunction(() => !document.getElementById("dialog").open);
      } finally {
        await sandboxContext.close();
      }
    }
    // The published snapshot is read-only: the shell says PUBLISHED SNAPSHOT, a payload older
    // than the deployed build is marked STALE, and About makes no local-study or no-backend claim.
    {
      const snapshotContext = await browser.newContext({
        viewport: { width: 1440, height: 1060 },
      });
      try {
        const snapshotPage = await snapshotContext.newPage();
        const snapshotErrors = [];
        const snapshotExternal = [];
        snapshotPage.on("pageerror", (error) => snapshotErrors.push(error.message));
        snapshotPage.on("request", (request) => {
          if (!/^(file:|data:|blob:)/.test(request.url()))
            snapshotExternal.push(request.url());
        });
        await snapshotPage.addInitScript(() => {
          window.CONVEYOR_QA_NO_SNAPSHOT = false;
          Object.defineProperty(window, "CONVEYOR_SNAPSHOT", {
            configurable: true,
            set() {},
            get() {
              return {
                schema: "design-snapshot/v1",
                tenant: "nonagentic",
                generated_at: "2026-11-16T00:00:00Z",
                git_sha: "a".repeat(40),
                deployed_at: "2026-11-16T06:00:00Z",
                payload_sha256: "b".repeat(64),
                programme: { feedback: [], projects: [] },
                work: { boards: [], lists: [], cards: [] },
                organisation: {},
                measure: {},
              };
            },
          });
        });
        await snapshotPage.goto(`${base}?design=1#portfolio`);
        await snapshotPage.waitForSelector("h1");
        check(
          (await snapshotPage.locator("#mode-label").innerText()).includes(
            "PUBLISHED SNAPSHOT",
          ),
          "the snapshot shell label names the published snapshot",
        );
        check(
          (await snapshotPage.locator("#site-status").innerText()).includes(
            "STALE snapshot",
          ),
          "a snapshot older than the deployed build is marked STALE in the footer",
        );
        check(
          !(await snapshotPage.locator("#sidebar .sidebar-bottom").innerText()).includes(
            "SPEC_V2 design study",
          ),
          "the study sidebar footer states the mode, not a hard-coded design study",
        );
        await snapshotPage.click('.statusbar [data-action="about"]');
        await snapshotPage.waitForSelector("#dialog[open]");
        const snapshotAbout = await snapshotPage.locator("#dialog").innerText();
        check(
          snapshotAbout.includes("published programme snapshot"),
          "snapshot About names the published programme snapshot",
        );
        check(
          snapshotAbout.includes("read-only"),
          "snapshot About says the page is read-only",
        );
        check(
          !snapshotAbout.includes("No backend"),
          "snapshot About makes no no-backend claim",
        );
        check(
          !snapshotAbout.includes("resets on reload"),
          "snapshot About makes no resets-on-reload claim",
        );
        check(
          !snapshotAbout.includes("DESIGN SANDBOX"),
          "snapshot About does not claim the design sandbox",
        );
        check(
          !snapshotAbout.includes("UI simulations"),
          "snapshot About does not claim UI simulations",
        );
        check(
          snapshotErrors.length === 0,
          "no page error in the snapshot mode: " + snapshotErrors.join(" | "),
        );
        check(
          snapshotExternal.length === 0,
          "no external network dependency in the snapshot mode: " +
            snapshotExternal.join(" | "),
        );
      } finally {
        await snapshotContext.close();
      }
    }

    // @verify=STUDIOF.3 — the Decision inbox reads the tenant's approvals instead of fixtures
    {
      // The snapshot shape the inbox joins: four approvals (two pending, one approved, one
      // rejected) and the two decision rows that prove the join. `meta.target` / `meta.description`
      // are the store's own approval columns; `via.channel` is the transport the writer recorded.
      const decisionsSnapshot = {
        schema: "design-snapshot/v1",
        tenant: "nonagentic",
        generated_at: "2026-11-16T00:00:00Z",
        git_sha: "a".repeat(40),
        deployed_at: "2026-11-16T06:00:00Z",
        payload_sha256: "b".repeat(64),
        programme: { projects: [], feedback: [] },
        work: {
          boards: [],
          lists: [],
          cards: [],
          approvals: [
            {
              id: "ap-snap-1",
              project_id: "p-snap",
              gate: "merge",
              kind: "release",
              status: "pending",
              required_decisions: 2,
              meta: {
                target: "change/snap-42",
                description: "Snapshot gate: approve the change request",
              },
              created_at: "2026-12-01T09:00:00Z",
            },
            {
              id: "ap-snap-2",
              project_id: "p-snap",
              gate: "cards.publish",
              kind: "workflow",
              status: "pending",
              required_decisions: 2,
              meta: {
                target: "board/snap-1",
                description: "Snapshot gate: publish the board's cards",
              },
              created_at: "2026-12-01T09:05:00Z",
            },
            {
              id: "ap-snap-3",
              project_id: "p-snap",
              gate: "project.close",
              kind: "release",
              status: "approved",
              required_decisions: 1,
              meta: {
                target: "project/snap-7",
                description: "Snapshot gate: close the project",
              },
              created_at: "2026-12-01T08:00:00Z",
            },
            {
              id: "ap-snap-4",
              project_id: "p-snap",
              gate: "tool.publish",
              kind: "workflow",
              status: "rejected",
              required_decisions: 1,
              meta: {
                target: "tool/snap-3",
                description: "Snapshot gate: publish the toolkit",
              },
              created_at: "2026-12-01T08:30:00Z",
            },
          ],
          approval_decisions: [
            {
              id: "ad-snap-1",
              approval_id: "ap-snap-3",
              approver_name: "Snapshot Reviewer",
              decision: "approve",
              decided_by_kind: "human",
              via: { channel: "web" },
              created_at: "2026-12-01T08:15:00Z",
            },
            {
              id: "ad-snap-2",
              approval_id: "ap-snap-4",
              approver_name: "Snapshot Rule",
              decision: "reject",
              decided_by_kind: "rule",
              via: { channel: "internal" },
              created_at: "2026-12-01T08:45:00Z",
            },
          ],
        },
        organisation: {},
        measure: {},
      };
      const fixtureSentinels = [
        "Review workspace invitations",
        "Confirm service-account delegation",
        "Sign off contract-parity grading",
        "Implementation review",
        "Scope question",
        "Eval grading",
        "waiting 12 min",
        "waiting 26 min",
        "waiting 41 min",
      ];
      const openDecisions = async (snapshot) => {
        const context = await browser.newContext({ viewport: { width: 1440, height: 1060 } });
        const page = await context.newPage();
        const pageErrors = [];
        const pageExternal = [];
        page.on("pageerror", (error) => pageErrors.push(error.message));
        page.on("request", (request) => {
          if (!/^(file:|data:|blob:)/.test(request.url())) pageExternal.push(request.url());
        });
        if (snapshot) {
          await page.addInitScript((payload) => {
            window.CONVEYOR_QA_NO_SNAPSHOT = false;
            Object.defineProperty(window, "CONVEYOR_SNAPSHOT", {
              configurable: true,
              set() {},
              get() {
                return payload;
              },
            });
          }, snapshot);
        } else {
          await page.addInitScript(() => {
            window.CONVEYOR_QA_NO_SNAPSHOT = true;
          });
        }
        return { context, page, pageErrors, pageExternal };
      };

      // The public boundary: #decisions is a design-study destination, so signed out it is the
      // same sign-in gate every other study hash gets — no fixture decision leaks through it.
      {
        const { context, page, pageErrors, pageExternal } = await openDecisions(null);
        try {
          await page.goto(`${base}#decisions`);
          await page.waitForSelector("h1");
          const gateText = await page.locator("#main").innerText();
          check(
            gateText.includes("part of the conveyor design study"),
            "the public Decision inbox is the design-study sign-in gate",
          );
          check(
            gateText.includes("available after sign-in"),
            "the public gate names the sign-in boundary",
          );
          check(
            !gateText.includes("Review workspace invitations"),
            "the public gate renders no fixture decision",
          );
          check(
            pageErrors.length === 0,
            "no page error on the public Decision gate: " + pageErrors.join(" | "),
          );
          check(
            pageExternal.length === 0,
            "no external request on the public Decision gate: " + pageExternal.join(" | "),
          );
        } finally {
          await context.close();
        }
      }

      // The reviewer's study mode: the local fixture remains, labelled as one, and the real
      // ladder route is linked instead of drawing a second fixture of it.
      {
        const { context, page, pageErrors } = await openDecisions(null);
        try {
          await page.goto(`${base}?design=1#decisions`);
          await page.waitForSelector("h1");
          const studyText = await page.locator("#main").innerText();
          check(
            studyText.includes("Review workspace invitations"),
            "?design=1 keeps the labelled study fixture on the Decision inbox",
          );
          check(
            studyText.includes("SPEC_V2 draft · local fixture"),
            "the study inbox carries the fixture ribbon",
          );
          check(
            studyText.includes(
              "Decision inbox: pending gates and decision history from the local study fixtures",
            ),
            "the study ribbon says the inbox is the study's fixture, not the tenant's record",
          );
          check(
            (await page.locator('#main a[href="/decisions"]').count()) >= 1,
            "the study inbox links the app's ladder route",
          );
          check(
            pageErrors.length === 0,
            "no page error in the study Decision inbox: " + pageErrors.join(" | "),
          );
        } finally {
          await context.close();
        }
      }

      // The published snapshot: the inbox is the pack's own approvals, joined to their decisions,
      // and is read-only. Every fixture row and every fabricated wait is absent.
      {
        const { context, page, pageErrors, pageExternal } = await openDecisions(decisionsSnapshot);
        try {
          await page.goto(`${base}?design=1#decisions`);
          await page.waitForSelector("h1");
          check(
            (await page.locator("h1").innerText()) === "Decisions",
            "the snapshot Decision inbox heading is Decisions",
          );
          const text = await page.locator("#main").innerText();
          check(text.includes("LIVE"), "the snapshot inbox carries the LIVE ribbon");
          check(
            text.includes("published snapshot"),
            "the ribbon states the source is the published snapshot",
          );
          check(
            text.includes("Needs your judgment") &&
              text.includes("Snapshot gate: approve the change request") &&
              text.includes("change/snap-42"),
            "a pending gate renders with its description and target",
          );
          check(
            text.includes("board/snap-1") && text.includes("2 required"),
            "the second pending gate renders its target and the quorum",
          );
          check(text.includes("Decision history"), "the decided gates render their history panel");
          check(
            text.includes("approve · Snapshot Reviewer · human · web"),
            "the approved gate joins its decision row: approver, channel and decision",
          );
          check(
            text.includes("reject · Snapshot Rule · rule · internal"),
            "the rejected gate joins its rule decision: approver, channel and decision",
          );
          check(
            (await page
              .locator('[data-v2="inbox-approval-approve"], [data-v2="inbox-approval-reject"]')
              .count()) === 0,
            "the published snapshot is read-only: no decide control",
          );
          const badge = page.locator(
            '#sidebar .nav-link[data-page="decisions"] .nav-count',
          );
          check(
            (await badge.count()) === 1 && (await badge.innerText()) === "2",
            "the sidebar badge counts the snapshot's two pending gates",
          );
          check(
            (await page.locator('#main a[href="/decisions"]').innerText()).includes(
              "Ladder decisions",
            ),
            "the snapshot inbox links the app's ladder route",
          );
          for (const sentinel of fixtureSentinels)
            check(
              !text.includes(sentinel),
              `the snapshot inbox carries no study fixture: ${sentinel}`,
            );
          check(
            pageErrors.length === 0,
            "no page error in the snapshot Decision inbox: " + pageErrors.join(" | "),
          );
          check(
            pageExternal.length === 0,
            "no external request in the snapshot Decision inbox: " + pageExternal.join(" | "),
          );
        } finally {
          await context.close();
        }
      }

      // A pack that publishes no approval at all: the inbox says NOT MEASURED, shows no zero and
      // no badge, and still names its heading and the ladder route.
      {
        const emptySnapshot = JSON.parse(JSON.stringify(decisionsSnapshot));
        emptySnapshot.work = { boards: [], lists: [], cards: [] };
        const { context, page, pageErrors } = await openDecisions(emptySnapshot);
        try {
          await page.goto(`${base}?design=1#decisions`);
          await page.waitForSelector("h1");
          const text = await page.locator("#main").innerText();
          check(
            text.includes("NOT MEASURED") &&
              text.includes("No approvals are published on this pack"),
            "an empty pack says NOT MEASURED instead of drawing an empty inbox",
          );
          check(
            !text.includes("Needs your judgment") && !text.includes("Decision history"),
            "an empty pack draws no pending or history panel",
          );
          check(
            !/\b0 waiting\b/.test(text) && !/\b0 pending\b/.test(text),
            "an empty pack fabricates no zero count",
          );
          check(
            (await page.locator('#sidebar .nav-link[data-page="decisions"] .nav-count').count()) === 0,
            "an empty pack renders no Decision inbox badge",
          );
          check(
            (await page.locator("h1").innerText()) === "Decisions" &&
              (await page.locator('#main a[href="/decisions"]').count()) >= 1,
            "an empty pack keeps the heading and the ladder route",
          );
          check(
            pageErrors.length === 0,
            "no page error on the empty Decision inbox: " + pageErrors.join(" | "),
          );
        } finally {
          await context.close();
        }
      }

      // Scale: 101 decided gates, emitted oldest-first like the snapshot's ORDER BY. The note
      // promises "the latest 100", so the newest must render and the oldest must drop.
      {
        const scaleAt = (minute) => {
          const d = new Date(Date.UTC(2026, 11, 1, 0, minute, 0));
          return d.toISOString().replace(".000Z", "Z");
        };
        const scaleSnapshot = JSON.parse(JSON.stringify(decisionsSnapshot));
        const scaleApprovals = [];
        const scaleDecisions = [];
        for (let i = 1; i <= 101; i += 1) {
          const tag = String(i).padStart(3, "0");
          const approvalId = `ap-scale-${tag}`;
          scaleApprovals.push({
            id: approvalId,
            project_id: "p-scale",
            gate: "change",
            kind: "pm",
            status: "approved",
            required_decisions: 1,
            meta: {
              target: `change/s-${i}`,
              description: `Scale gate ${tag}`,
            },
            created_at: scaleAt(i),
            updated_at: scaleAt(i),
          });
          scaleDecisions.push({
            id: `ad-scale-${tag}`,
            approval_id: approvalId,
            approver_name: "Scale Reviewer",
            decision: "approve",
            decided_by_kind: "human",
            via: { channel: "web" },
            created_at: scaleAt(i + 60),
          });
        }
        scaleSnapshot.work.approvals = scaleApprovals;
        scaleSnapshot.work.approval_decisions = scaleDecisions;
        const { context, page, pageErrors } = await openDecisions(scaleSnapshot);
        try {
          await page.goto(`${base}?design=1#decisions`);
          await page.waitForSelector("h1");
          await page.waitForFunction(() =>
            (document.querySelector("#main")?.innerText || "").includes("Decision history"),
          );
          const text = await page.locator("#main").innerText();
          check(
            text.includes("Scale gate 101"),
            "the 101-gate history keeps the newest decided gate",
          );
          check(
            !text.includes("Scale gate 001"),
            "the 101-gate history drops the oldest decided gate, not the newest",
          );
          check(
            text.includes("Showing the latest 100 of 101 decided gates."),
            "the 101-gate history states it shows the latest 100 of 101",
          );
          check(
            pageErrors.length === 0,
            "no page error on the 101-gate Decision history: " + pageErrors.join(" | "),
          );
        } finally {
          await context.close();
        }
      }
    }

    /* #2557 C3: a study-only destination states the one fixture boundary and its live route;
       a live-wired destination carries no notice. Supporting assertions (the tagged scenario
       is STUDIOF.5 in check-console.cjs). */
    {
      const APP_ORIGIN = "https://conveyor.nonagentic.ai";
      const REPRESENTATIVE = [
        ["types", "/project-types"],
        ["models", "/design/models"],
        ["runs", "/runs"],
        ["project", "/projects"],
        ["work", "/plan"],
        ["assurance", null],
        ["organisation", "/organisation"],
        ["jobs", "/jobs"],
        ["authoring", "/authoring"],
        ["improve", "/improve"],
        ["toolkits", "/tools"],
        ["evals", "/evals"],
        ["usage", "/measure/usage"],
        ["benchmarks", "/evals/benchmarks"],
        ["memory", "/knowledge/memory"],
        ["knowledge-design", "/knowledge"],
        ["overview", "/portfolio"],
        ["jobtypes", "/jobs"],
        ["improvement", "/evals/improvement"],
        ["tools", "/tools"],
        ["knowledge", "/knowledge"],
        ["agents", "/agents"],
        ["constraints", null],
      ];
      const LIVE_WIRED = [
        "portfolio",
        "delivery",
        "programme",
        "adm",
        "plan",
        "projects",
        "outputs",
        "contribute",
        "control",
        "execution",
        "procedures",
        "metering",
        "meetings",
        "validation",
        "standards",
        "documents",
        "architecture",
        "scope",
      ];
      const context = await browser.newContext({ viewport: { width: 1440, height: 1060 } });
      const page = await context.newPage();
      const c3Errors = [],
        c3Failed = [],
        c3External = [];
      page.on("pageerror", (e) => c3Errors.push(e.message));
      page.on("requestfailed", (r) => {
        if (r.failure()?.errorText === "net::ERR_ABORTED") return;
        try {
          const pathname = new URL(r.url()).pathname;
          if (
            pathname.endsWith("/data/standards.json") ||
            pathname.endsWith("/data/assessment.json") ||
            pathname.endsWith("/data/manifest.json")
          ) {
            return;
          }
        } catch {
          // An unparseable URL is a real failure; fall through to the report below.
        }
        c3Failed.push(r.url() + ": " + r.failure()?.errorText);
      });
      page.on("request", (r) => {
        if (!/^(file:|data:|blob:)/.test(r.url())) c3External.push(r.url());
      });
      await page.addInitScript(() => {
        window.CONVEYOR_QA_NO_SNAPSHOT = true;
      });
      await page.addInitScript((fixture) => {
        const realFetch = window.fetch;
        window.fetch = (url, options) => {
          if (String(url).includes("control.json")) {
            return Promise.resolve(
              new Response(JSON.stringify(fixture), {
                status: 200,
                headers: { "content-type": "application/json" },
              }),
            );
          }
          return realFetch ? realFetch(url, options) : Promise.reject(new Error("no fetch"));
        };
      }, controlFixture);
      try {
        for (const [key, route] of REPRESENTATIVE) {
          await page.goto(`${base}?design=1#${key}`);
          await page.reload();
          await page.waitForSelector("#main h1");
          const boundary = page.locator(`#main [data-fixture-boundary="${key}"]`);
          check(
            (await boundary.count()) === 1,
            `#${key} carries exactly one fixture boundary`,
          );
          const notice = await boundary.innerText();
          check(
            notice.toLowerCase().includes("local fixture") &&
              notice.includes("not the tenant's record") &&
              notice.includes("reset on reload"),
            `#${key}'s boundary states the local fixture, the not-the-record boundary and the reload reset`,
          );
          if (route) {
            check(
              (await boundary.getAttribute("data-route")) === route &&
                (await page.locator(`#main a[href="${APP_ORIGIN}${route}"]`).count()) === 1,
              `#${key}'s boundary links the live app route ${route}`,
            );
          } else {
            check(
              (await boundary.getAttribute("data-route")) === "" &&
                notice.includes("No live app route"),
              `#${key}'s boundary says no live app route exists`,
            );
          }
          check(
            (await page.locator("#main h1").count()) === 1,
            `#${key} renders exactly one h1`,
          );
        }
        for (const key of LIVE_WIRED) {
          await page.goto(`${base}?design=1#${key}`);
          await page.reload();
          await page.waitForSelector("#main .page");
          check(
            (await page.locator("#main [data-fixture-boundary]").count()) === 0,
            `live-wired #${key} carries no fixture boundary`,
          );
        }
        check(
          c3Errors.length === 0,
          "no page error across the fixture-boundary walk: " + c3Errors.join(" | "),
        );
        check(
          c3Failed.length === 0,
          "no failed asset across the fixture-boundary walk: " + c3Failed.join(" | "),
        );
        check(
          c3External.length === 0,
          "no external request across the fixture-boundary walk: " + c3External.join(" | "),
        );
      } finally {
        await context.close();
      }
    }

    // @verify=STUDIOF.6 — search returns the active snapshot's records and labels study fixtures
    {
      const SEARCH_UUID = "6f1c2d3e-4a5b-4c6d-8e7f-90a1b2c3d4e5";
      const searchSnapshot = {
        schema: "design-snapshot/v1",
        tenant: "nonagentic",
        generated_at: "2026-11-16T00:00:00Z",
        deployed_at: "2026-11-16T06:00:00Z",
        git_sha: "a".repeat(40),
        payload_sha256: "b".repeat(64),
        programme: {
          feedback: [],
          projects: [
            {
              id: SEARCH_UUID,
              key: "SRCH",
              name: "Search snapshot project",
              description: "",
              status: "active",
              meta: {},
              version: 1,
            },
          ],
        },
        work: {
          boards: [],
          lists: [],
          cards: [],
          runs: [],
          approvals: [],
          approval_decisions: [],
        },
        msp: {
          wbs_nodes: [],
          programme_baselines: [],
          project_baselines: [],
          register_items: [],
          project_dependencies: [],
        },
        organisation: {},
        measure: {},
        ops: {},
        config: {
          procedures: [
            {
              id: "sp-1",
              key: "srch-proc",
              title: "Search snapshot procedure",
              status: "published",
              version: 1,
            },
            {
              id: "sp-2",
              key: "other-proc",
              title: "Other snapshot procedure",
              status: "published",
              version: 1,
            },
          ],
          processes: [
            {
              id: "spr-0",
              key: "first-proc",
              title: "First snapshot process",
              status: "published",
              version: 1,
            },
            {
              id: "spr-1",
              key: "SRCH-PROC",
              title: "Search snapshot process",
              status: "published",
              version: 1,
            },
            {
              id: "spr-2",
              key: "OTHER-PROC",
              title: "Other snapshot process",
              status: "published",
              version: 1,
            },
          ],
          process_steps: [],
        },
      };
      const searchOutputs = {
        outputs: [
          {
            id: "out-srch-1",
            title: "Search snapshot output",
            project_id: SEARCH_UUID,
            path: "docs/output-out-srch-1.html",
            publishable: true,
          },
        ],
      };
      const fixtureSentinels = [
        "Customer portal",
        "Billing API migration",
        "Identity & access",
        "Usage insights",
        "Tenant isolation by construction",
      ];
      const openSearchDialog = async (page) => {
        await page.click('.top-actions [data-action="search"]');
        await page.waitForSelector("#global-search");
      };
      const searchText = async (page, query) => {
        await page.fill("#global-search", query);
        await page.waitForFunction(
          () => (document.querySelector("#search-results")?.innerText || "").length > 0,
        );
        return page.locator("#search-results").innerText();
      };

      // The published snapshot: search returns the snapshot's own project, output and
      // procedure rows, each labelled by its source; no study fixture row leaks in.
      {
        const context = await browser.newContext({ viewport: { width: 1440, height: 1060 } });
        try {
          const page = await context.newPage();
          const searchErrors = [];
          const searchFailed = [];
          const searchExternal = [];
          page.on("pageerror", (error) => searchErrors.push(error.message));
          page.on("requestfailed", (request) => {
            if (request.failure()?.errorText === "net::ERR_ABORTED") return;
            try {
              const pathname = new URL(request.url()).pathname;
              if (
                pathname.endsWith("/data/standards.json") ||
                pathname.endsWith("/data/assessment.json") ||
                pathname.endsWith("/data/manifest.json")
              ) {
                return;
              }
            } catch {
              // An unparseable URL is a real failure; fall through to the report below.
            }
            searchFailed.push(request.url() + ": " + request.failure()?.errorText);
          });
          page.on("request", (request) => {
            if (!/^(file:|data:|blob:)/.test(request.url())) searchExternal.push(request.url());
          });
          await page.addInitScript((fixtures) => {
            window.CONVEYOR_QA_NO_SNAPSHOT = false;
            Object.defineProperty(window, "CONVEYOR_SNAPSHOT", {
              configurable: true,
              set() {},
              get() {
                return fixtures.snapshot;
              },
            });
            Object.defineProperty(window, "CONVEYOR_OUTPUTS", {
              configurable: true,
              set() {},
              get() {
                return fixtures.outputs;
              },
            });
          }, { snapshot: searchSnapshot, outputs: searchOutputs });
          await page.goto(`${base}?design=1#portfolio`);
          await page.waitForSelector("h1");

          await openSearchDialog(page);
          let resultsText = await searchText(page, "Search snapshot project");
          check(
            resultsText.includes("Search snapshot project") &&
              resultsText.includes("Published snapshot"),
            "the snapshot project result carries its name and its source",
          );
          check(
            (await page.locator('#search-results [data-source="snapshot"]').count()) >= 1,
            "the snapshot project result is marked data-source=snapshot",
          );
          for (const sentinel of fixtureSentinels) {
            check(
              !resultsText.includes(sentinel),
              `no study fixture row in the snapshot search: ${sentinel}`,
            );
          }
          await page.locator('#search-results [data-action="search-go"]').first().click();
          await page.waitForFunction(() => !document.getElementById("dialog").open);
          await page.waitForFunction(
            (id) => location.hash === "#projects/" + id,
            SEARCH_UUID,
          );
          await page.waitForFunction(() =>
            (document.querySelector("#main")?.innerText || "").includes(
              "Search snapshot project",
            ),
          );
          check(
            (await page.locator("#main").innerText()).includes("SRCH"),
            "a snapshot project result opens the snapshot's own project",
          );

          await openSearchDialog(page);
          await page.fill("#global-search", "Search snapshot output");
          await page.waitForSelector(
            'a.search-result[data-source="snapshot"][href="docs/output-out-srch-1.html"]',
          );
          check(
            (await page.locator(
              'a.search-result[data-source="snapshot"][href="docs/output-out-srch-1.html"]',
            ).count()) === 1,
            "a published output is one href result pointing at its static page",
          );
          check(
            (await page
              .locator('a.search-result[href="docs/output-out-srch-1.html"]')
              .getAttribute("data-action")) === null,
            "a published output result is an anchor, not a navigation control",
          );

          await page.fill("#global-search", "Search snapshot procedure");
          await page.waitForFunction(() =>
            (document.querySelector("#search-results")?.innerText || "").includes(
              "Search snapshot procedure",
            ),
          );
          resultsText = await page.locator("#search-results").innerText();
          check(
            resultsText.includes("Published snapshot") && resultsText.includes("Procedure"),
            "the snapshot procedure result is labelled by its source and kind",
          );
          await page.locator('#search-results [data-action="search-go"]').first().click();
          await page.waitForFunction(() => !document.getElementById("dialog").open);
          await page.waitForFunction(() => location.hash === "#procedures");
          await page.waitForFunction(() =>
            (document.querySelector("#main")?.innerText || "").includes(
              "Search snapshot procedure",
            ),
          );
          check(
            (await page.locator("#main").innerText()).includes("Search snapshot procedure"),
            "a snapshot procedure result opens the procedures destination on its row",
          );
          check(
            (await page.evaluate(() => location.hash)) === "#procedures",
            "the procedure search result lands on #procedures",
          );
          const searchedProcClass =
            (await page.locator('#main [data-procedure-id="sp-1"]').getAttribute("class")) || "";
          const otherProcClass =
            (await page.locator('#main [data-procedure-id="sp-2"]').getAttribute("class")) || "";
          check(
            searchedProcClass.split(/\s+/).includes("selected"),
            "the searched procedure row is selected",
          );
          check(
            !otherProcClass.split(/\s+/).includes("selected"),
            "the other procedure row is not selected",
          );
          const selectedProcess = page.locator('#main tr.selected [data-v2="proc-process"]');
          check(
            (await selectedProcess.count()) === 1 &&
              (await selectedProcess.getAttribute("data-id")) === "spr-1",
            "the process matched by key, not the first process, is selected",
          );

          await openSearchDialog(page);
          await page.fill("#global-search", "no-such-record-zz");
          await page.waitForFunction(() =>
            (document.querySelector("#search-results")?.innerText || "").includes(
              "No matching record in this source.",
            ),
          );
          check(
            (await page.locator("#search-results .empty").innerText()).includes(
              "No matching record in this source.",
            ),
            "an unmatched snapshot query says no record in this source",
          );
          check(
            searchErrors.length === 0,
            "no page error on the snapshot search: " + searchErrors.join(" | "),
          );
          check(
            searchFailed.length === 0,
            "no failed asset on the snapshot search: " + searchFailed.join(" | "),
          );
          check(
            searchExternal.length === 0,
            "no external request on the snapshot search: " + searchExternal.join(" | "),
          );
        } finally {
          await context.close();
        }
      }

      // The study: search returns labelled study fixtures, and the destinations the shell
      // serves — every result says which source it came from.
      {
        const context = await browser.newContext({ viewport: { width: 1440, height: 1060 } });
        try {
          const page = await context.newPage();
          const searchErrors = [];
          const searchExternal = [];
          page.on("pageerror", (error) => searchErrors.push(error.message));
          page.on("request", (request) => {
            if (!/^(file:|data:|blob:)/.test(request.url()))
              searchExternal.push(request.url());
          });
          await page.addInitScript(() => {
            window.CONVEYOR_QA_NO_SNAPSHOT = true;
          });
          await page.goto(`${base}?design=1#overview`);
          await page.waitForSelector("h1");

          await openSearchDialog(page);
          const knowledgeText = await searchText(page, "Knowledge");
          // #2557 C6: the retained V1 knowledge surface is withdrawn from the destination list;
          // its V2 successor is what the search finds. The old "Knowledge & memory" expectation
          // is replaced by the stronger pair (successor present, V1 peer absent).
          check(
            knowledgeText.includes("Knowledge design"),
            "the study search finds the V2 Knowledge design successor",
          );
          check(
            !knowledgeText.includes("Knowledge & memory"),
            "the study search excludes the retained V1 knowledge surface",
          );

          const fixtureText = await searchText(page, "Customer portal");
          check(
            fixtureText.includes("Customer portal") && fixtureText.includes("Study fixture"),
            "a study project result is labelled as a study fixture",
          );
          check(
            (await page.locator('#search-results [data-source="study"]').count()) >= 1,
            "the study project result is marked data-source=study",
          );
          await page.locator('#search-results [data-action="search-go"]').first().click();
          await page.waitForFunction(() => !document.getElementById("dialog").open);
          await page.waitForFunction(() =>
            (document.querySelector("#main")?.innerText || "").includes("Customer portal"),
          );
          check(
            (await page.locator('#main [data-fixture-boundary="project"]').count()) === 1,
            "a study project result opens the legacy fixture with its fixture boundary",
          );

          await openSearchDialog(page);
          await page.fill("#global-search", "no-such-record-zz");
          await page.waitForFunction(() =>
            (document.querySelector("#search-results")?.innerText || "").includes(
              "No matching record in this source.",
            ),
          );
          check(
            (await page.locator("#search-results .empty").innerText()).includes(
              "No matching record in this source.",
            ),
            "an unmatched study query says no record in this source",
          );

          await page.fill("#global-search", "Portfolio");
          await page.waitForFunction(() =>
            (document.querySelector("#search-results")?.innerText || "").includes("Portfolio"),
          );
          const destinationText = await page.locator("#search-results").innerText();
          check(
            destinationText.includes("Destination") &&
              (await page.locator('#search-results [data-source="destination"]').count()) >= 1,
            "a destination result is labelled Destination from the destination source",
          );
          check(
            searchErrors.length === 0,
            "no page error on the study search: " + searchErrors.join(" | "),
          );
          check(
            searchExternal.length === 0,
            "no external request on the study search: " + searchExternal.join(" | "),
          );
        } finally {
          await context.close();
        }
      }
    }

    // @verify=STUDIOF.9 — retained V1 surfaces link to their V2 successor and stop appearing as peers
    {
      // (a) Static completeness: the v2.js map and the wrapped page set are the same seven keys,
      // and the six non-null successors are the expected destinations with constraints null. An
      // unmapped or missing key fails here, before a page is opened.
      const source = require("node:fs").readFileSync(
        path.resolve(__dirname, "../v2.js"),
        "utf8",
      );
      const mapStart = source.indexOf("const LEGACY_SUCCESSOR = {");
      const mapEnd = mapStart < 0 ? -1 : source.indexOf("\n  };", mapStart);
      check(mapStart >= 0 && mapEnd > mapStart, "v2.js declares the LEGACY_SUCCESSOR map");
      const successors = {};
      for (const match of source
        .slice(mapStart, mapEnd)
        .matchAll(/([a-z][a-z-]*):\s*(?:"([a-z][a-z-]*)"|(null))/g))
        successors[match[1]] = match[2] || null;
      const mapKeys = Object.keys(successors).sort();
      check(mapKeys.length === 7, "the retained V1 surface map names seven keys");
      const wrappedKeys = [
        ...new Set(
          [...source.matchAll(/wrapLegacy\(\s*"([a-z][a-z-]*)"/g)].map(
            (match) => match[1],
          ),
        ),
      ].sort();
      check(
        JSON.stringify(wrappedKeys) === JSON.stringify(mapKeys),
        "every retained V1 surface is wrapped and mapped, with no unmapped wrapped key: " +
          "wrapped=" +
          wrappedKeys.join(",") +
          " mapped=" +
          mapKeys.join(","),
      );
      for (const [key, successor] of [
        ["overview", "portfolio"],
        ["jobtypes", "jobs"],
        ["improvement", "improve"],
        ["tools", "toolkits"],
        ["knowledge", "knowledge-design"],
        ["agents", "jobs"],
      ])
        check(
          successors[key] === successor,
          `the retained ${key} surface links the ${successor} successor`,
        );
      check(
        successors.constraints === null,
        "constraints is retained with no V2 successor",
      );
      check(
        JSON.stringify(
          mapKeys
            .map((key) => successors[key])
            .filter(Boolean)
            .sort(),
        ) ===
          JSON.stringify([
            "improve",
            "jobs",
            "jobs",
            "knowledge-design",
            "portfolio",
            "toolkits",
          ]),
        "the six non-null successors are exactly portfolio, jobs, improve, toolkits, knowledge-design and jobs",
      );

      const context = await browser.newContext({ viewport: { width: 1440, height: 1060 } });
      const page = await context.newPage();
      const c6Errors = [],
        c6Failed = [],
        c6External = [];
      page.on("pageerror", (error) => c6Errors.push(error.message));
      page.on("requestfailed", (request) => {
        if (request.failure()?.errorText === "net::ERR_ABORTED") return;
        try {
          const pathname = new URL(request.url()).pathname;
          if (
            pathname.endsWith("/data/standards.json") ||
            pathname.endsWith("/data/assessment.json") ||
            pathname.endsWith("/data/manifest.json")
          )
            return;
        } catch {
          // An unparseable URL is a real failure; fall through to the report below.
        }
        c6Failed.push(request.url() + ": " + request.failure()?.errorText);
      });
      page.on("request", (request) => {
        if (!/^(file:|data:|blob:)/.test(request.url())) c6External.push(request.url());
      });
      await page.addInitScript(() => {
        window.CONVEYOR_QA_NO_SNAPSHOT = true;
      });
      const BANNER = '#main .v2-ribbon:has-text("V1 SURFACE")';
      try {
        // (b) Each wrapped page renders in ?design=1 with its banner; the six mapped surfaces
        // open their successor on its own hash, and constraints offers no navigation at all.
        for (const [key, successor, title] of [
          ["overview", "portfolio", "Portfolio"],
          ["jobtypes", "jobs", "Jobs"],
          ["improvement", "improve", "Improve"],
          ["tools", "toolkits", "Tools"],
          ["knowledge", "knowledge-design", "Knowledge design"],
          ["agents", "jobs", "Jobs"],
        ]) {
          await page.goto(`${base}?design=1#${key}`);
          await page.reload();
          await page.waitForSelector("#main h1");
          const banner = page.locator(BANNER);
          check(
            (await banner.count()) === 1,
            `#${key} carries exactly one V1 surface banner`,
          );
          check(
            (await banner.first().innerText()).includes("V1 SURFACE"),
            `#${key}'s banner says V1 SURFACE`,
          );
          const link = banner
            .first()
            .locator(`[data-action="navigate"][data-page="${successor}"]`);
          check(
            (await link.count()) === 1,
            `#${key}'s banner links its ${successor} successor`,
          );
          await link.click();
          await page.waitForFunction(
            (wanted) => (document.querySelector("#main h1")?.innerText || "") === wanted,
            title,
          );
          check(
            (await page.evaluate(() => location.hash)) === "#" + successor,
            `#${key}'s banner opens the ${successor} destination on its own hash`,
          );
        }
        await page.goto(`${base}?design=1#constraints`);
        await page.reload();
        await page.waitForSelector("#main h1");
        const constraintsBanner = page.locator(BANNER);
        check(
          (await constraintsBanner.count()) === 1 &&
            (await constraintsBanner.first().innerText()).includes("no V2 successor"),
          "#constraints states its retained surface has no V2 successor",
        );
        check(
          (await constraintsBanner.first().locator("[data-action]").count()) === 0,
          "#constraints' banner offers no navigation, because no successor exists",
        );
        check(
          (await page.locator('#main [data-e="toc-tab"]').count()) >= 1,
          "#constraints still renders its TOC tabs",
        );

        // (c) The study sidebar no longer presents the retained surfaces as peers; their deep
        // links still render the page and its banner, and a legacy interaction still works.
        await page.goto(`${base}?design=1#portfolio`);
        await page.reload();
        await page.waitForSelector("#sidebar nav");
        for (const id of ["overview", "agents", "knowledge"])
          check(
            (await page.locator(`#sidebar [data-page="${id}"]`).count()) === 0,
            `the study sidebar does not present the retained ${id} surface as a peer`,
          );
        check(
          (await page.locator('#sidebar [data-page="constraints"]').count()) === 1,
          "the study sidebar keeps constraints, which has no successor",
        );
        await page.goto(`${base}?design=1#overview`);
        await page.reload();
        await page.waitForSelector("#main h1");
        check(
          (await page.locator("#main h1").innerText()) === "Programme control",
          "a direct #overview deep link still renders the retained programme surface",
        );
        check(
          (await page.locator(BANNER).count()) === 1,
          "a direct #overview deep link still carries the V1 surface banner",
        );
        const programmeTabs = page.locator('#main [data-e="programme-tab"]');
        check(
          (await programmeTabs.count()) >= 1,
          "the retained programme surface still renders its tab strip",
        );
        await programmeTabs.nth(1).click();
        await page.waitForFunction(() =>
          (document.querySelector("#main")?.innerText || "").includes(
            "Integrated delivery plan",
          ),
        );
        check(
          (await page.locator("#main").innerText()).includes("Integrated delivery plan"),
          "a legacy programme tab still switches the retained surface",
        );

        // (d) Search: the successor is discoverable; the retained surfaces are not peers.
        await page.click('.top-actions [data-action="search"]');
        await page.waitForSelector("#global-search");
        await page.fill("#global-search", "Knowledge");
        await page.waitForFunction(() =>
          (document.querySelector("#search-results")?.innerText || "").includes(
            "Knowledge design",
          ),
        );
        const resultsText = await page.locator("#search-results").innerText();
        check(
          resultsText.includes("Knowledge design"),
          "search finds the V2 Knowledge design successor",
        );
        check(
          !resultsText.includes("Knowledge & memory"),
          "search does not return the retained V1 knowledge surface",
        );
        for (const id of ["knowledge", "overview", "agents", "tools"])
          check(
            (await page.locator(`#search-results [data-page="${id}"]`).count()) === 0,
            `search returns no destination entry for the retained ${id} surface`,
          );
        await page.fill("#global-search", "Jobs");
        await page.waitForFunction(() =>
          [...document.querySelectorAll('#search-results [data-action="search-go"]')].some(
            (el) => (el.querySelector("span")?.innerText || "") === "Jobs",
          ),
        );
        const jobNames = await page.evaluate(() =>
          [...document.querySelectorAll('#search-results [data-action="search-go"]')]
            .map((el) => el.querySelector("span")?.innerText || "")
            .filter((name) => name === "Jobs"),
        );
        check(
          jobNames.length === 1,
          "the jobtypes and agents surfaces contribute one Jobs successor, not two: got " +
            jobNames.length,
        );
        await page.fill("#global-search", "Knowledge");
        await page.waitForFunction(() =>
          (document.querySelector("#search-results")?.innerText || "").includes(
            "Knowledge design",
          ),
        );
        await page
          .locator('#search-results [data-action="search-go"]')
          .filter({ hasText: "Knowledge design" })
          .first()
          .click();
        await page.waitForFunction(() => !document.getElementById("dialog").open);
        await page.waitForFunction(() => location.hash === "#knowledge-design");
        await page.waitForFunction(
          () => (document.querySelector("#main h1")?.innerText || "") === "Knowledge design",
        );
        check(
          (await page.locator("#main h1").innerText()) === "Knowledge design",
          "the Knowledge design search result opens its destination",
        );

        // (e) The walk stays offline and error-free.
        check(
          c6Errors.length === 0,
          "no page error across the retained-surface walk: " + c6Errors.join(" | "),
        );
        check(
          c6Failed.length === 0,
          "no failed asset across the retained-surface walk: " + c6Failed.join(" | "),
        );
        check(
          c6External.length === 0,
          "no external request across the retained-surface walk: " + c6External.join(" | "),
        );
      } finally {
        await context.close();
      }
    }

    // @verify=STUDIOF.11 — Outputs filters from the record route and project views link back to it
    {
      const PROJECT_A = "aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaa1";
      const PROJECT_B = "aaaaaaaa-aaaa-4aaa-8aaa-aaaaaaaaaaa2";
      const projectRow = (id, key, name) => ({
        id,
        key,
        name,
        description: "",
        status: "active",
        meta: { plan: "docs/plans/x.md", issues: [], depends_on: [] },
        version: 1,
      });
      const c8Snapshot = {
        schema: "design-snapshot/v1",
        tenant: "nonagentic",
        generated_at: "2026-11-16T00:00:00Z",
        deployed_at: "2026-11-16T06:00:00Z",
        git_sha: "a".repeat(40),
        payload_sha256: "b".repeat(64),
        programme: {
          feedback: [],
          projects: [
            projectRow(PROJECT_A, "PA", "Project alpha"),
            projectRow(PROJECT_B, "PB", "Project beta"),
          ],
        },
        work: {
          boards: [],
          lists: [],
          cards: [],
          runs: [],
          approvals: [],
          approval_decisions: [],
        },
        msp: {
          wbs_nodes: [],
          programme_baselines: [],
          project_baselines: [],
          register_items: [],
          project_dependencies: [],
        },
        organisation: {},
        measure: {},
        ops: {},
        config: { procedures: [], processes: [], process_steps: [] },
      };
      const outputRow = (id, title, projectId, key, name) => ({
        id,
        title,
        project_id: projectId,
        project_key: key,
        project_name: name,
        path: "docs/output-" + id + ".html",
        updated_at: "2026-11-16T00:00:00Z",
      });
      const c8Outputs = {
        schema: "design-outputs/v1",
        generated_at: "2026-11-16T00:00:00Z",
        outputs: [
          outputRow("o-a1", "Alpha brief", PROJECT_A, "PA", "Project alpha"),
          outputRow("o-a2", "Alpha evidence", PROJECT_A, "PA", "Project alpha"),
          outputRow("o-b1", "Beta brief", PROJECT_B, "PB", "Project beta"),
        ],
      };
      const context = await browser.newContext({ viewport: { width: 1440, height: 1060 } });
      try {
        const page = await context.newPage();
        const c8Errors = [];
        const c8Failed = [];
        const c8External = [];
        page.on("pageerror", (error) => c8Errors.push(error.message));
        page.on("requestfailed", (request) => {
          if (request.failure()?.errorText === "net::ERR_ABORTED") return;
          try {
            const pathname = new URL(request.url()).pathname;
            if (
              pathname.endsWith("/data/standards.json") ||
              pathname.endsWith("/data/assessment.json") ||
              pathname.endsWith("/data/manifest.json")
            )
              return;
          } catch {
            // An unparseable URL is a real failure; fall through to the report below.
          }
          c8Failed.push(request.url() + ": " + request.failure()?.errorText);
        });
        page.on("request", (request) => {
          if (!/^(file:|data:|blob:)/.test(request.url())) c8External.push(request.url());
        });
        await page.addInitScript(
          (fixtures) => {
            window.CONVEYOR_QA_NO_SNAPSHOT = false;
            Object.defineProperty(window, "CONVEYOR_SNAPSHOT", {
              configurable: true,
              set() {},
              get() {
                return fixtures.snapshot;
              },
            });
            Object.defineProperty(window, "CONVEYOR_OUTPUTS", {
              configurable: true,
              set() {},
              get() {
                return fixtures.outputs;
              },
            });
          },
          { snapshot: c8Snapshot, outputs: c8Outputs },
        );
        const go = async (hash) => {
          await page.goto(`${base}#${hash}`);
          await page.reload();
          await page.waitForSelector("#main h1");
        };
        const mainText = () => page.locator("#main").innerText();
        const hashIs = (expected) =>
          page.waitForFunction((h) => location.hash === h, "#" + expected);
        const headingIs = (title) =>
          page.waitForFunction(
            (t) => (document.querySelector("#main h1")?.innerText || "") === t,
            title,
          );

        // 1. The route filters the register to the named project and offers a clearable chip.
        await go("outputs/" + PROJECT_A);
        await headingIs("Outputs");
        const scoped = await mainText();
        check(scoped.includes("Alpha brief"), "the project route lists its own Alpha brief");
        check(scoped.includes("Alpha evidence"), "the project route lists its own Alpha evidence");
        check(!scoped.includes("Beta brief"), "the project route hides another project's output");
        const chipText = await page.locator(".rail-chip").innerText();
        check(chipText.includes("PA · Project alpha"), "the route filter names PA · Project alpha");
        check(
          (await page.locator('[data-v2="outputs-clear-project"]').count()) === 1,
          "the route filter carries one Clear control",
        );

        // 2. Clear returns to the unfiltered register and drops the chip.
        await page.click('[data-v2="outputs-clear-project"]');
        await hashIs("outputs");
        await page.waitForFunction(() =>
          (document.querySelector("#main")?.innerText || "").includes("Beta brief"),
        );
        const cleared = await mainText();
        check(
          cleared.includes("Alpha brief") &&
            cleared.includes("Alpha evidence") &&
            cleared.includes("Beta brief"),
          "Clear shows every output",
        );
        check(
          (await page.locator(".rail-chip").count()) === 0 &&
            (await page.locator('[data-v2="outputs-clear-project"]').count()) === 0,
          "Clear removes the project chip",
        );

        // 3. An unknown project id is named and shows every output rather than an empty page.
        await go("outputs/not-a-project");
        await headingIs("Outputs");
        const unknown = await mainText();
        check(unknown.includes("Unknown project"), "an unknown project route says Unknown project");
        check(unknown.includes("not-a-project"), "the unknown note names the id that missed");
        check(
          unknown.includes("showing every output"),
          "the unknown note says every output is shown",
        );
        check(
          unknown.includes("Alpha brief") &&
            unknown.includes("Alpha evidence") &&
            unknown.includes("Beta brief"),
          "the unknown project route shows every output",
        );
        check(
          (await page.locator(".rail-chip").count()) === 0 &&
            (await page.locator('[data-v2="outputs-clear-project"]').count()) === 0,
          "an unknown project route renders no chip",
        );

        // 4. A project view links its Outputs route, Delivery project level and Plan.
        await go("projects/" + PROJECT_A);
        await headingIs("Projects");
        check(
          (await page.locator(`#main a[href="#outputs/${PROJECT_A}"]`).count()) >= 1,
          "the project view links its Outputs route",
        );
        check(
          (await page.locator(`#main a[href="#delivery/project/${PROJECT_A}"]`).count()) >= 1,
          "the project view links its Delivery project level",
        );
        check(
          (await page.locator('#main a[href="#plan"]').count()) >= 1,
          "the project view links Plan",
        );
        await page.locator(`#main a[href="#outputs/${PROJECT_A}"]`).first().click();
        await hashIs("outputs/" + PROJECT_A);
        await headingIs("Outputs");
        const fromProject = await mainText();
        check(
          fromProject.includes("Alpha brief") &&
            fromProject.includes("Alpha evidence") &&
            !fromProject.includes("Beta brief"),
          "the project's Outputs link opens its filtered register",
        );
        await page.goBack();
        await hashIs("projects/" + PROJECT_A);
        await headingIs("Projects");
        await page.locator(`#main a[href="#delivery/project/${PROJECT_A}"]`).first().click();
        await hashIs("delivery/project/" + PROJECT_A);
        await headingIs("Delivery");
        await page.waitForFunction(() =>
          (document.querySelector("#main")?.innerText || "").includes("PA"),
        );
        const deliveryText = await mainText();
        check(deliveryText.includes("PA"), "the Delivery project route names PA");
        check(
          (await page.locator(`#main a[href="#delivery/project/${PROJECT_A}"].on`).count()) >= 1,
          "the Delivery picker selects the linked project",
        );
        await page.goBack();
        await hashIs("projects/" + PROJECT_A);
        await headingIs("Projects");
        await page.locator('#main a[href="#plan"]').first().click();
        await hashIs("plan");
        await headingIs("Plan & WBS");
        check(
          (await page.locator("#main h1").innerText()) === "Plan & WBS",
          "the project's Plan link opens Plan & WBS",
        );

        // 5. The walk stays offline and error-free.
        check(
          c8Errors.length === 0,
          "no page error across the deep-link walk: " + c8Errors.join(" | "),
        );
        check(
          c8Failed.length === 0,
          "no failed asset across the deep-link walk: " + c8Failed.join(" | "),
        );
        check(
          c8External.length === 0,
          "no external request across the deep-link walk: " + c8External.join(" | "),
        );
      } finally {
        await context.close();
      }
    }

    // @verify=STUDIOF.12 — Validation and Scope link to the record and state its measured identity
    {
      const sentence =
        "No published snapshot projects are loaded; project keys are shown without links to project pages.";
      const coverage = require(path.resolve(__dirname, "../data/coverage.json"));
      const summary = coverage.summary;
      const screenKeys = coverage.screens.map((screen) => screen.key);
      const projectRow = (id, key, name) => ({
        id,
        key,
        name,
        description: "",
        status: "active",
        meta: { plan: "docs/plans/x.md", issues: [], depends_on: [] },
        version: 1,
      });
      const attachErrors = (page, bucket) => {
        page.on("pageerror", (error) => bucket.errors.push(error.message));
        page.on("requestfailed", (request) => {
          if (request.failure()?.errorText === "net::ERR_ABORTED") return;
          try {
            const pathname = new URL(request.url()).pathname;
            if (
              pathname.endsWith("/data/standards.json") ||
              pathname.endsWith("/data/assessment.json") ||
              pathname.endsWith("/data/manifest.json")
            )
              return;
          } catch {
            // An unparseable URL is a real failure; fall through to the report below.
          }
          bucket.failed.push(request.url() + ": " + request.failure()?.errorText);
        });
        page.on("request", (request) => {
          if (!/^(file:|data:|blob:)/.test(request.url())) bucket.external.push(request.url());
        });
      };
      const openPage = async (page) => {
        const go = async (hash) => {
          await page.goto(`${base}#${hash}`);
          await page.reload();
          await page.waitForSelector("#main h1");
        };
        return { go, mainText: () => page.locator("#main").innerText() };
      };

      // 1. No snapshot: the real coverage record still measures both pages, project keys stay
      // plain and both pages name the absent snapshot.
      {
        const context = await browser.newContext({ viewport: { width: 1440, height: 1060 } });
        try {
          const page = await context.newPage();
          const bucket = { errors: [], failed: [], external: [] };
          attachErrors(page, bucket);
          await page.addInitScript(() => {
            window.CONVEYOR_QA_NO_SNAPSHOT = true;
          });
          const { go, mainText } = await openPage(page);
          await go("validation");
          const validationText = await mainText();
          check(
            validationText.includes(sentence),
            "Validation names the absent snapshot on project keys",
          );
          check(
            (await page.locator('#main a[href^="#projects/"]').count()) === 0,
            "Validation renders no project links without a snapshot",
          );
          check(
            validationText.includes(String(summary.projects.total)),
            `Validation still shows the measured ${summary.projects.total} projects`,
          );
          await go("scope");
          const scopeText = await mainText();
          check(scopeText.includes(sentence), "Scope names the absent snapshot on project keys");
          check(
            (await page.locator('#main a[href^="#projects/"]').count()) === 0,
            "Scope renders no project links without a snapshot",
          );
          const ribbonText = await page.locator("#main .v2-ribbon .v2-src").first().innerText();
          check(
            ribbonText.includes(`${summary.projects.total} projects`),
            `Scope's ribbon reports ${summary.projects.total} projects from the record`,
          );
          check(
            ribbonText.includes(`${summary.screens.total} screens`),
            `Scope's ribbon reports ${summary.screens.total} screens from the record`,
          );
          check(
            ribbonText.includes(`${summary.screens.actions_invoked} actions invoked`),
            `Scope's ribbon reports ${summary.screens.actions_invoked} actions invoked from the record`,
          );
          check(
            ribbonText.includes("scope reviewed 2026-12-13"),
            "Scope's ribbon labels the authored date as scope reviewed",
          );
          check(
            !scopeText.includes("coverage record loaded — 2026-12-13"),
            "Scope does not present the authored date as the record's date",
          );
          check(
            bucket.errors.length === 0,
            "no page error on the no-snapshot record walk: " + bucket.errors.join(" | "),
          );
          check(
            bucket.failed.length === 0,
            "no failed asset on the no-snapshot record walk: " + bucket.failed.join(" | "),
          );
          check(
            bucket.external.length === 0,
            "no external request on the no-snapshot record walk: " + bucket.external.join(" | "),
          );
        } finally {
          await context.close();
        }
      }

      // 2. Snapshot: the fixture's two real coverage keys link to their project routes; every
      // screen row links its known page; Scope links the same two keys.
      {
        const PROJECT_A = "cccccccc-cccc-4ccc-8ccc-ccccccccccc0";
        const PROJECT_B = "cccccccc-cccc-4ccc-8ccc-ccccccccccc1";
        const covRow = (key) => coverage.projects.find((row) => row.key === key);
        const projectA = covRow("T0");
        const projectB = covRow("T3");
        const c9Snapshot = {
          schema: "design-snapshot/v1",
          tenant: "nonagentic",
          generated_at: "2026-11-16T00:00:00Z",
          deployed_at: "2026-11-16T06:00:00Z",
          git_sha: "a".repeat(40),
          payload_sha256: "b".repeat(64),
          programme: {
            feedback: [],
            projects: [
              projectRow(PROJECT_A, projectA.key, projectA.name),
              projectRow(PROJECT_B, projectB.key, projectB.name),
            ],
          },
          work: {
            boards: [],
            lists: [],
            cards: [],
            runs: [],
            approvals: [],
            approval_decisions: [],
          },
          msp: {
            wbs_nodes: [],
            programme_baselines: [],
            project_baselines: [],
            register_items: [],
            project_dependencies: [],
          },
          organisation: {},
          measure: {},
          ops: {},
          config: { procedures: [], processes: [], process_steps: [] },
        };
        const context = await browser.newContext({ viewport: { width: 1440, height: 1060 } });
        try {
          const page = await context.newPage();
          const bucket = { errors: [], failed: [], external: [] };
          attachErrors(page, bucket);
          await page.addInitScript(
            (fixture) => {
              window.CONVEYOR_QA_NO_SNAPSHOT = false;
              Object.defineProperty(window, "CONVEYOR_SNAPSHOT", {
                configurable: true,
                set() {},
                get() {
                  return fixture;
                },
              });
            },
            c9Snapshot,
          );
          const { go, mainText } = await openPage(page);

          await go("validation");
          const validationText = await mainText();
          check(
            !validationText.includes(sentence),
            "Validation omits the absent-snapshot sentence when a snapshot loads",
          );
          const cells = await page.evaluate(
            (keys) => {
              const findCell = (key) =>
                [...document.querySelectorAll("#main td")].find(
                  (td) => (td.querySelector("strong")?.textContent || "").trim() === key,
                );
              const info = (key) => {
                const td = findCell(key);
                if (!td) return null;
                const anchor = td.querySelector("a.e-project-link");
                return {
                  href: anchor ? anchor.getAttribute("href") : null,
                  anchorText: anchor ? anchor.textContent.trim() : null,
                  hasStrong: !!(anchor && anchor.querySelector("strong")),
                };
              };
              return {
                a: info(keys.a),
                b: info(keys.b),
                other: info(keys.other),
                links: [...document.querySelectorAll('#main a[href^="#projects/"]')].map(
                  (anchor) => anchor.getAttribute("href"),
                ),
              };
            },
            { a: projectA.key, b: projectB.key, other: "T1" },
          );
          check(
            cells.a &&
              cells.a.href === "#projects/" + PROJECT_A &&
              cells.a.anchorText === projectA.key &&
              cells.a.hasStrong,
            `Validation's ${projectA.key} row links #projects/${PROJECT_A}`,
          );
          check(
            cells.b &&
              cells.b.href === "#projects/" + PROJECT_B &&
              cells.b.anchorText === projectB.key &&
              cells.b.hasStrong,
            `Validation's ${projectB.key} row links #projects/${PROJECT_B}`,
          );
          check(
            cells.other && cells.other.href === null,
            "Validation's row for a key absent from the snapshot has no project link",
          );
          check(
            cells.links.length === 2, // only the two fixture keys link
            "Validation links only the snapshot's own project keys",
          );

          await page.click('[data-v2="tab"][data-key="validation"][data-value="Screens"]');
          await page.waitForFunction(() =>
            [...document.querySelectorAll("#main tbody tr")].some(
              (tr) => (tr.querySelector("td small")?.textContent || "").trim() === "adm",
            ),
          );
          const screenRows = await page.evaluate(
            (keys) =>
              [...document.querySelectorAll("#main tbody tr")]
                .map((tr) => {
                  const first = tr.querySelector("td");
                  const anchor = first ? first.querySelector("a.e-project-link") : null;
                  return {
                    key: (first?.querySelector("small")?.textContent || "").trim(),
                    href: anchor ? anchor.getAttribute("href") : null,
                    hasStrong: !!(anchor && anchor.querySelector("strong")),
                  };
                })
                .filter((row) => keys.includes(row.key)),
            screenKeys,
          );
          check(
            screenRows.length === screenKeys.length,
            `the Screens tab renders all ${screenKeys.length} measured screens`,
          );
          check(
            screenRows.every(
              (row) => screenKeys.includes(row.key) && row.href === "#" + row.key && row.hasStrong,
            ),
            "every screen row links its known page",
          );
          check(
            screenRows.some((row) => row.key === "adm" && row.href === "#adm"),
            "the adm screen links #adm",
          );
          await page.locator('#main a.e-project-link[href="#projects"]').first().click();
          await page.waitForFunction(() => location.hash === "#projects");
          await page.waitForFunction(
            () => (document.querySelector("#main h1")?.innerText || "") === "Projects",
          );
          check(
            (await page.locator("#main h1").innerText()) === "Projects",
            "the projects screen link opens the Projects page",
          );

          await go("scope");
          const scopeText = await mainText();
          check(
            !scopeText.includes(sentence),
            "Scope omits the absent-snapshot sentence when a snapshot loads",
          );
          const scopeLinks = await page.evaluate(() =>
            [...document.querySelectorAll('#main a[href^="#projects/"]')].map((anchor) => ({
              href: anchor.getAttribute("href"),
              text: anchor.textContent.trim(),
            })),
          );
          check(
            scopeLinks.some(
              (link) =>
                link.href === "#projects/" + PROJECT_A && link.text === projectA.key,
            ) &&
              scopeLinks.some(
                (link) =>
                  link.href === "#projects/" + PROJECT_B && link.text === projectB.key,
              ),
            "Scope's two fixture project keys link their project routes",
          );
          check(
            scopeLinks.every(
              (link) =>
                (link.href === "#projects/" + PROJECT_A && link.text === projectA.key) ||
                (link.href === "#projects/" + PROJECT_B && link.text === projectB.key),
            ),
            "Scope links no project key outside the snapshot",
          );
          await page.locator(`#main a[href="#projects/${PROJECT_A}"]`).first().click();
          await page.waitForFunction((id) => location.hash === "#projects/" + id, PROJECT_A);
          await page.waitForFunction(
            () => (document.querySelector("#main h1")?.innerText || "") === "Projects",
          );
          await page.waitForFunction(
            ({ key, name }) =>
              (document.querySelector("#main")?.innerText || "").includes(`${key} · ${name}`),
            { key: projectA.key, name: projectA.name },
          );
          const projectText = await mainText();
          check(
            projectText.includes(`${projectA.key} · ${projectA.name}`),
            "Scope's project link opens that project's record",
          );
          check(
            bucket.errors.length === 0,
            "no page error on the snapshot record walk: " + bucket.errors.join(" | "),
          );
          check(
            bucket.failed.length === 0,
            "no failed asset on the snapshot record walk: " + bucket.failed.join(" | "),
          );
          check(
            bucket.external.length === 0,
            "no external request on the snapshot record walk: " + bucket.external.join(" | "),
          );
        } finally {
          await context.close();
        }
      }

      // 3. Absent coverage: both pages keep their existing gate wording and invent no totals.
      {
        const context = await browser.newContext({ viewport: { width: 1440, height: 1060 } });
        try {
          const page = await context.newPage();
          const bucket = { errors: [], failed: [], external: [] };
          attachErrors(page, bucket);
          await page.addInitScript(() => {
            window.CONVEYOR_QA_NO_SNAPSHOT = true;
            Object.defineProperty(window, "CONVEYOR_COVERAGE", {
              configurable: true,
              set() {},
              get() {
                return null;
              },
            });
          });
          const { go, mainText } = await openPage(page);
          await go("scope");
          const scopeText = await mainText();
          check(
            scopeText.includes(
              "no coverage record in this checkout — the gate owns every status",
            ),
            "Scope keeps the gate wording when no coverage record is loaded",
          );
          check(
            !scopeText.includes("coverage record loaded"),
            "Scope does not claim a coverage record when none is loaded",
          );
          const ribbonText = await page.locator("#main .v2-ribbon .v2-src").first().innerText();
          check(
            !/\b\d+\s+(projects|screens|actions invoked)\b/.test(ribbonText),
            "Scope fabricates no coverage totals without a record",
          );
          check(!/\b0\b/.test(ribbonText), "Scope fabricates no zero without a record");
          await go("validation");
          const validationText = await mainText();
          check(
            validationText.includes("No coverage data is loaded."),
            "Validation keeps the absent-coverage note",
          );
          check(
            bucket.errors.length === 0,
            "no page error on the absent-coverage walk: " + bucket.errors.join(" | "),
          );
          check(
            bucket.failed.length === 0,
            "no failed asset on the absent-coverage walk: " + bucket.failed.join(" | "),
          );
          check(
            bucket.external.length === 0,
            "no external request on the absent-coverage walk: " + bucket.external.join(" | "),
          );
        } finally {
          await context.close();
        }
      }
    }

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
