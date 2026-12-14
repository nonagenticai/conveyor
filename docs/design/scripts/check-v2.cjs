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
