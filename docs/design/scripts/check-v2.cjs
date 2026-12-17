// The public design pack's programme boundary.
//
// The public site carries the programme (Portfolio, Projects, Plan, Validation, Execution,
// Documents, Contribute, System architecture). The V2 product-design study is the operator
// console's: signed out it is neither in the sidebar nor reachable by a direct hash, except
// through the explicit reviewer mode `?design=1`.
//
// #2557: the delivery, responsive/snapshot and portfolio blocks were split into
// check-v2-delivery.cjs and check-v2-portfolio.cjs so every design-pack surface checker fits
// the 300 s per-check deadline; this file keeps the public shell, deep links, standards and
// landing-band assertions.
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
    // #2495: on a publish branch the data step installs the live `data/snapshot.js` (19.5 MB).
    // This page asserts the design fixtures (no-snapshot shape, #468), so the live payload is
    // parsed and thrown away on every navigation; serve an empty script instead so the check
    // stays inside its 300s surface deadline. A clean checkout has no snapshot.js anyway.
    await page.route("**/data/snapshot.js", (route) =>
      route.fulfill({ status: 200, contentType: "application/javascript", body: "" }),
    );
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
    let navSeq = 0;
    const nav = async (name, query = "") => {
      // A unique query makes goto a full document load. A hash-only goto is a same-document
      // navigation, and the extra reload loaded the pack twice per nav (110 loads here).
      navSeq += 1;
      await page.goto(`${base}${query}${query ? "&" : "?"}__nav=${navSeq}#${name}`);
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
      "delivery",
      "risk",
      "governance",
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
      ["delivery", "Delivery"],
      ["risk", "Risk"],
      ["governance", "Governance & compliance"],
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

    // 3a. The public Risk page is honest without a snapshot and never borrows a fixture (#2965).
    await nav("risk");
    check(
      (await content()).includes("No risk rows are published in this snapshot"),
      "the public Risk page is honest without a snapshot",
    );
    check(
      (await page.locator("#main .risk-heatmap").count()) === 0,
      "the Risk heatmap does not render without risk rows",
    );
    await nav("governance");
    check(
      (await content()).includes("No governance or compliance rows are published in this snapshot"),
      "the public Governance page is honest without a snapshot",
    );
    check(
      (await page.locator("#main [data-obligation-id], #main [data-waiver-id]").count()) === 0,
      "the Governance page renders no row without a snapshot",
    );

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
      // #2495: navigate through the SPA hashchange route the chip itself uses instead of
      // reloading the 14 MB standards record for each of the 70 chip destinations.
      const rendered = await page.evaluate(
        (target) =>
          new Promise((resolve) => {
            const main = document.querySelector("#main");
            const hash = target.replace(/^#/, "");
            if (!main) return resolve(false);
            // A chip whose destination is the route already rendered needs no hashchange.
            if (location.hash.slice(1) === hash) return resolve(true);
            let done = false;
            const obs = new MutationObserver(() => {
              if (done) return;
              done = true;
              obs.disconnect();
              resolve(true);
            });
            obs.observe(main, { childList: true, subtree: true });
            location.hash = hash;
            setTimeout(() => {
              if (done) return;
              done = true;
              obs.disconnect();
              resolve(false);
            }, 5000);
          }),
        href,
      );
      if (!rendered) await page.waitForSelector("h1");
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

    // 3d. #2965 RISK.4 — the Risk page renders from the published snapshot's register_items
    // (kind risk) and wbs_nodes: totals, the inherent 5×5 heatmap, top risks, mitigation plan,
    // linked work-package progress, unscored rows and the project scope filter.
    const riskContext = await browser.newContext({ viewport: { width: 1440, height: 1060 } });
    try {
      const riskPage = await riskContext.newPage();
      await riskPage.route("**/data/snapshot.js", (route) =>
        route.fulfill({ status: 200, contentType: "application/javascript", body: "" }),
      );
      const P1 = "11111111-1111-4111-8111-111111111111";
      const P2 = "22222222-2222-4222-8222-222222222222";
      const CARD1 = "33333333-3333-4333-8333-333333333333";
      const CARD2 = "44444444-4444-4444-8444-444444444444";
      const riskSnapshot = {
        schema: "design-snapshot/v1",
        tenant: "nonagentic",
        generated_at: "2026-12-17T00:00:00Z",
        deployed_at: "2026-12-17T06:00:00Z",
        git_sha: "a".repeat(40),
        payload_sha256: "b".repeat(64),
        programme: {
          feedback: [],
          projects: [
            { id: P1, key: "P1", name: "Alpha", status: "active", meta: {}, version: 1 },
            { id: P2, key: "P2", name: "Beta", status: "active", meta: {}, version: 1 },
          ],
        },
        work: { boards: [], lists: [], cards: [] },
        organisation: {},
        measure: {},
        msp: {
          register_items: [
            {
              id: "r1",
              kind: "risk",
              code: "R-01",
              title: "Vendor delay on the shared platform",
              project_id: P1,
              probability: "likely",
              impact: 5,
              status: "open",
              review_at: "2020-01-01",
              response: "Weekly vendor checkpoint and a fallback supplier",
              response_category: "reduce",
              residual_note: "A named fallback supplier absorbs the delay",
              probability_after: "low",
              impact_after: 2,
              action_owner_job_id: "owner-1",
              meta: { owner: "programme office", action_owner: "Mitigation lead" },
              links: { cards: [CARD1], requirements: [], decisions: [] },
            },
            {
              id: "r2",
              kind: "risk",
              code: "R-02",
              title: "Legacy free-text probability",
              project_id: P1,
              probability: "sometimes / unknown legacy scale",
              impact: 3,
              status: "accepted",
              review_at: "2999-01-01",
              meta: { owner: "architect" },
              links: { cards: [], requirements: [{ kind: "objective", ref: "keep up" }], decisions: [] },
            },
            {
              id: "r3",
              kind: "risk",
              code: "R-03",
              title: "Mitigated platform risk",
              project_id: P2,
              probability: "rare",
              impact: 2,
              status: "mitigated",
              review_at: "2999-01-01",
              meta: { owner: "operations" },
              links: { cards: [CARD2], requirements: [], decisions: [] },
            },
          ],
          wbs_nodes: [
            {
              id: "w1",
              project_id: P1,
              kind: "work_package",
              title: "Mitigate vendor delay",
              status: "accepted",
              card_id: CARD1,
            },
            {
              id: "w2",
              project_id: P1,
              kind: "work_package",
              title: "Contract fallback supplier",
              status: "open",
              card_id: CARD1,
            },
            {
              id: "w3",
              project_id: P2,
              kind: "work_package",
              title: "Reduce platform exposure",
              status: "active",
              card_id: CARD2,
            },
          ],
        },
      };
      await riskPage.addInitScript((snapshot) => {
        Object.defineProperty(window, "CONVEYOR_SNAPSHOT", {
          configurable: true,
          set() {},
          get() {
            return snapshot;
          },
        });
      }, riskSnapshot);
      await riskPage.goto(`${base}#risk`);
      await riskPage.waitForSelector("h1");
      check((await riskPage.locator("h1").innerText()) === "Risk", "RISK.4 Risk renders its title");
      const riskTotals = await riskPage.evaluate(() => {
        const out = {};
        document.querySelectorAll("#main dl.kv dt").forEach((dt) => {
          const dd = dt.nextElementSibling;
          out[dt.textContent.trim()] = dd ? dd.textContent.trim() : "";
        });
        return out;
      });
      check(
        riskTotals["Total risks"] === "3" &&
          riskTotals["Open"] === "1" &&
          riskTotals["Overdue reviews"] === "1" &&
          riskTotals["Accepted"] === "1" &&
          riskTotals["Mitigated"] === "1" &&
          riskTotals["Unscored"] === "1",
        "RISK.4 totals count the snapshot's risk rows: " + JSON.stringify(riskTotals),
      );
      const heat = await riskPage.evaluate(() => {
        const cells = [...document.querySelectorAll('#main [data-heatmap="inherent"] [data-heatmap-cell]')];
        const cell = (p, i) => {
          const found = cells.find(
            (node) => node.dataset.p === String(p) && node.dataset.i === String(i),
          );
          return found ? Number(found.dataset.count) : null;
        };
        return {
          count: cells.length,
          sum: cells.reduce((total, node) => total + Number(node.dataset.count), 0),
          p4i5: cell(4, 5),
          p1i2: cell(1, 2),
        };
      });
      check(
        heat.count === 25 && heat.sum === 2 && heat.p4i5 === 1 && heat.p1i2 === 1,
        "RISK.4 the inherent 5×5 heatmap counts the scored risks: " + JSON.stringify(heat),
      );
      const riskRows = await riskPage.evaluate(() =>
        [...document.querySelectorAll("#main tr[data-risk-id]")].map((row) => {
          const wp = row.querySelector("td[data-wp-total]");
          return {
            id: row.dataset.riskId,
            text: row.innerText,
            wpTotal: wp ? wp.dataset.wpTotal : null,
            wpDone: wp ? wp.dataset.wpDone : null,
            wpActive: wp ? wp.dataset.wpActive : null,
          };
        }),
      );
      check(
        riskRows.map((row) => row.id).join(",") === "r1,r3,r2",
        "RISK.4 top risks are ordered by score descending, unscored last",
      );
      const r1 = riskRows.find((row) => row.id === "r1") || { text: "", wpTotal: "", wpDone: "", wpActive: "" };
      check(
        r1.text.includes("R-01") &&
          r1.text.includes("20") &&
          r1.text.includes("critical") &&
          r1.text.includes("overdue") &&
          r1.text.includes("programme office") &&
          r1.text.includes("Response category reduce") &&
          r1.text.includes("Weekly vendor checkpoint") &&
          r1.text.includes("owner-1") &&
          r1.text.includes("A named fallback supplier absorbs the delay") &&
          r1.text.includes("4") &&
          r1.text.includes("low"),
        "RISK.4 the top risk row carries score, band, owner, overdue, mitigation plan and residual",
      );
      check(
        r1.wpTotal === "2" && r1.wpDone === "1" && r1.wpActive === "0" && r1.text.includes("1/2 done"),
        "RISK.4 linked mitigation work-package progress counts done and open nodes",
      );
      const r2 = riskRows.find((row) => row.id === "r2") || { text: "" };
      check(
        r2.text.includes("unscored") && r2.text.includes("Legacy free-text probability"),
        "RISK.4 a legacy free-text probability is unscored, not dropped",
      );
      const r3 = riskRows.find((row) => row.id === "r3") || { text: "", wpDone: "", wpActive: "" };
      check(
        r3.wpTotal === "1" && r3.wpDone === "0" && r3.wpActive === "1" && r3.text.includes("1 active"),
        "RISK.4 an active linked mitigation work package is counted as active",
      );
      await riskPage.locator(`#main a[data-risk-scope="${P1}"]`).click();
      await riskPage.waitForFunction(
        () => document.querySelectorAll("#main tr[data-risk-id]").length === 2,
      );
      const filtered = await riskPage.evaluate(() => ({
        ids: [...document.querySelectorAll("#main tr[data-risk-id]")].map(
          (row) => row.dataset.riskId,
        ),
        total:
          [...document.querySelectorAll("#main dl.kv dt")]
            .find((dt) => dt.textContent.trim() === "Total risks")
            ?.nextElementSibling?.textContent.trim() || "",
      }));
      check(
        filtered.ids.join(",") === "r1,r2" && filtered.total === "2",
        "RISK.4 the project filter scopes the dashboard to that project's risks",
      );
      await riskPage.locator('#main a[data-risk-scope="all"]').click();
      await riskPage.waitForFunction(
        () => document.querySelectorAll("#main tr[data-risk-id]").length === 3,
      );
      check(true, "RISK.4 the All risks scope restores every risk row");
    } finally {
      await riskContext.close();
    }

    // 3e2. #2983 GOV.3 — the public Governance & compliance page renders ONLY the published
    // snapshot: boards/board decisions, approvals, policies, architecture reviews/waivers,
    // obligations/controls/assessments/tests/findings/CAPA/exceptions and the commitments
    // calendar; it links the session record and shows the honest empty state with no rows.
    const govContext = await browser.newContext({ viewport: { width: 1440, height: 1060 } });
    try {
      const govPage = await govContext.newPage();
      await govPage.route("**/data/snapshot.js", (route) =>
        route.fulfill({ status: 200, contentType: "application/javascript", body: "" }),
      );
      const GP1 = "aaaaaaaa-1111-4111-8111-111111111111";
      const GP2 = "bbbbbbbb-2222-4222-8222-222222222222";
      const dayOffset = (days) =>
        new Date(Date.now() + days * 86400000).toISOString().slice(0, 10);
      const PAST = "2020-01-01";
      const FUTURE = "2999-01-01";
      const SOON = dayOffset(15);
      const govSnapshot = {
        schema: "design-snapshot/v1",
        tenant: "nonagentic",
        generated_at: "2026-12-17T00:00:00Z",
        deployed_at: "2026-12-17T06:00:00Z",
        git_sha: "a".repeat(40),
        payload_sha256: "b".repeat(64),
        programme: {
          feedback: [],
          projects: [
            { id: GP1, key: "G1", name: "Alpha", status: "active", programme_id: "prog-1", meta: {}, version: 1 },
            { id: GP2, key: "G2", name: "Beta", status: "active", programme_id: "prog-1", meta: {}, version: 1 },
          ],
        },
        work: {
          boards: [],
          lists: [],
          cards: [],
          approvals: [
            { id: "ap-board", gate: "architecture_board", kind: "gate", status: "approved", required_decisions: 1, project_id: GP1, meta: {}, version: 1, created_at: "2026-12-01T09:00:00Z" },
            { id: "ap-pending", gate: "release", kind: "gate", status: "pending", required_decisions: 2, project_id: GP1, requested_by: "user-1", expires_at: PAST + "T00:00:00Z", meta: {}, version: 1, created_at: "2026-12-02T09:00:00Z" },
            { id: "ap-exception", gate: "compliance_exception", kind: "gate", status: "approved", required_decisions: 1, project_id: GP1, meta: {}, version: 1, created_at: "2026-12-03T09:00:00Z" },
          ],
          approval_decisions: [
            { id: "ad-1", approval_id: "ap-board", approver_id: "u-1", approver_name: "Board Chair", decision: "approve", note: "approved the contract", decided_by_kind: "human", created_at: "2026-12-01T10:00:00Z" },
          ],
        },
        organisation: {},
        measure: {},
        architecture: {
          board: [
            { id: "board-1", kind: "architecture_board", key: "arch-board", name: "Architecture Board", charter: "Support the roadmap", commissioning_authority: "programme board", decision_limits: { budget: "none" }, members: ["architect"], status: "active", version: 2 },
          ],
          board_decisions: [
            { id: "ap-board", gate: "architecture_board", kind: "gate", status: "approved", required_decisions: 1, requested_by: "u-1", meta: {}, version: 1, created_at: "2026-12-01T09:00:00Z", updated_at: "2026-12-01T10:00:00Z", decisions: [{ id: "ad-1", approver_id: "u-1", approver_name: "Board Chair", decision: "approve", note: "approved the contract", decided_by_kind: "human", created_at: "2026-12-01T10:00:00Z" }] },
          ],
          contracts: [
            { id: "con-1", project_id: GP1, kind: "delivery_contract", phase_code: "G", status: "live", title: "Delivery contract", version: 1 },
          ],
          compliance_reviews: [
            { id: "cr-1", project_id: GP1, contract_id: "con-1", level: "non-conformant", findings: { summary: "missing control test" }, evidence: { ref: "ev-1" }, outcome: null, reviewed_by: "u-2", reviewed_by_name: "Reviewer Two", reviewed_at: "2026-12-05T09:00:00Z", version: 1 },
          ],
          waivers: [
            { id: "w-1", review_id: "cr-1", project_id: GP1, owner_user_id: "u-3", owner_name: "Asset Owner", reason: "Legacy gap accepted", cost_impact: "low", risk_impact: "medium", reassessment_at: SOON + "T00:00:00Z", status: "active", version: 1 },
          ],
        },
        msp: {
          register_items: [
            { id: "r-gov-1", kind: "risk", code: "R-10", title: "Overdue risk review", project_id: GP1, status: "open", review_at: PAST, meta: {} },
          ],
          tranches: [],
          tranche_reviews: [],
        },
        compliance: {
          obligations: [
            { id: "ob-1", framework: "ISO 27001", clause: "A.5.1", source_ref: "ISMS", title: "Policies for information security", statement: "Define and review security policy", owner_user_id: "u-1", programme_id: null, project_id: GP1, review_at: PAST, status: "active", version: 1 },
            { id: "ob-2", framework: "SOC 2", clause: "CC6.1", source_ref: "TSC", title: "Logical access", statement: "Restrict logical access", owner_user_id: "u-1", programme_id: null, project_id: GP2, review_at: FUTURE, status: "active", version: 1 },
          ],
          controls: [
            { id: "ctl-1", title: "Access review", description: "Quarterly access review", owner_user_id: "u-1", test_frequency: "quarterly", implementation_notes: "", evidence: { ref: "ev-1" }, status: "active", version: 1 },
            { id: "ctl-2", title: "Unmapped control", description: "", owner_user_id: "u-1", test_frequency: "annual", implementation_notes: "", evidence: [], status: "active", version: 1 },
          ],
          control_obligations: [{ id: "link-1", control_id: "ctl-1", obligation_id: "ob-1", version: 1 }],
          assessments: [
            { id: "as-1", programme_id: null, project_id: GP1, period_start: "2026-01-01", period_end: PAST, criteria: "Annual ISMS assessment", status: "in_progress", assessor_user_id: "u-4", started_at: "2026-01-01T00:00:00Z", completed_at: null, version: 1 },
          ],
          control_tests: [
            { id: "t-1", assessment_id: "as-1", control_id: "ctl-1", result: "pass", evidence_ref: "ev-1", evidence_notes: "", tested_by: "u-4", tested_at: "2026-01-02T00:00:00Z", version: 1 },
            { id: "t-2", assessment_id: "as-1", control_id: "ctl-2", result: "fail", evidence_ref: "ev-2", evidence_notes: "gap", tested_by: "u-4", tested_at: "2026-01-02T00:00:00Z", version: 1 },
          ],
          findings: [
            { id: "f-1", assessment_id: "as-1", control_id: "ctl-1", title: "Access review not evidenced", description: "", severity: "high", status: "open", owner_user_id: "u-1", due_on: PAST, root_cause: "Owner unassigned", closure_evidence: null, closed_by: null, closed_at: null, version: 1, created_at: "2026-11-01T00:00:00Z" },
          ],
          capa_actions: [
            { id: "capa-1", finding_id: "f-1", description: "Assign control owner", owner_user_id: "u-1", due_on: PAST, status: "open", work_package_id: null, card_id: null, evidence: null, verified_by: null, verified_at: null, version: 1 },
          ],
          exceptions: [
            { id: "ex-1", control_id: "ctl-1", obligation_id: "ob-1", accepting_owner_user_id: "u-3", requested_by: "u-1", reason: "Legacy system exception", compensating_control: "Manual review", risk_level: "medium", expires_on: SOON, status: "active", approval_id: "ap-exception", closure_evidence: null, closed_by: null, closed_at: null, version: 1 },
          ],
          policies: [
            { id: "approval_policy:documents.delete", kind: "approval_policy", key: "documents.delete", name: "documents.delete", status: "required", review_at: PAST, owner: "", meta: {}, version: 1 },
          ],
        },
      };
      const govDocs = {
        schema: "design-docs/v1",
        documents: [
          { title: "Governance & compliance — Claude session record (2026-12-17)", source: "docs/evidence/sessions/2026-12-17-governance-compliance.md", path: "docs/evidence/sessions/2026-12-17-governance-compliance.html", section: "Evidence" },
        ],
      };
      await govPage.addInitScript(
        ({ snapshot, docs }) => {
          Object.defineProperty(window, "CONVEYOR_SNAPSHOT", {
            configurable: true,
            set() {},
            get() {
              return snapshot;
            },
          });
          Object.defineProperty(window, "CONVEYOR_DOCUMENTS", {
            configurable: true,
            set() {},
            get() {
              return docs;
            },
          });
        },
        { snapshot: govSnapshot, docs: govDocs },
      );
      await govPage.goto(`${base}#governance`);
      await govPage.waitForSelector("h1");
      check(
        (await govPage.locator("h1").innerText()) === "Governance & compliance",
        "GOV.3 Governance renders its title",
      );
      check(
        (await govPage.locator("#crumb").innerText()) === "Governance & compliance",
        "GOV.3 Governance breadcrumb matches",
      );
      const govKv = await govPage.evaluate(() => {
        const out = {};
        document.querySelectorAll("#main dl.kv dt").forEach((dt) => {
          const dd = dt.nextElementSibling;
          out[dt.textContent.trim()] = dd ? dd.textContent.trim().replace(/\s+/g, " ") : "";
        });
        return out;
      });
      check(
        govKv["Boards"] === "1" &&
          govKv["Board decisions"] === "1 decided · 0 pending" &&
          govKv["Pending approvals"] === "1" &&
          govKv["Overdue approvals"] === "1" &&
          govKv["Policies"] === "1 · 1 overdue · 0 due soon" &&
          govKv["Waivers"] === "1" &&
          govKv["Waivers expiring"] === "1" &&
          govKv["Compliance exceptions"] === "1" &&
          govKv["Exceptions expiring"] === "1",
        "GOV.3 governance posture counts the snapshot rows: " + JSON.stringify(govKv),
      );
      check(
        govKv["Total obligations"] === "2" &&
          govKv["Live obligations"] === "2" &&
          govKv["Overdue obligation reviews"] === "1" &&
          govKv["Obligation coverage"] === "1/2 (50%)" &&
          govKv["Total controls"] === "2" &&
          govKv["Control coverage"] === "1/2 (50%)" &&
          govKv["Control gaps"] === "1" &&
          govKv["Dormant controls"] === "1" &&
          govKv["Tests total"] === "2" &&
          govKv["Tests pass"] === "1" &&
          govKv["Tests fail"] === "1" &&
          govKv["Assessments"] === "1" &&
          govKv["Assessments in progress"] === "1" &&
          govKv["Assessments overdue"] === "1" &&
          govKv["Assessments without tests"] === "0" &&
          govKv["Total findings"] === "1" &&
          govKv["Live findings"] === "1" &&
          govKv["Overdue findings"] === "1" &&
          govKv["Total CAPA"] === "1" &&
          govKv["CAPA overdue"] === "1" &&
          govKv["CAPA unlinked"] === "1",
        "GOV.3 compliance posture counts the snapshot rows: " + JSON.stringify(govKv),
      );
      const govRows = await govPage.evaluate(() => ({
        boards: [...document.querySelectorAll("#main [data-governance-board]")].map((row) => row.innerText),
        decisions: [...document.querySelectorAll("#main [data-board-decision-id]")].map((row) => row.innerText),
        policies: [...document.querySelectorAll("#main [data-policy-id]")].map((row) => row.innerText),
        reviews: [...document.querySelectorAll("#main [data-compliance-review-id]")].map((row) => row.innerText),
        waivers: [...document.querySelectorAll("#main [data-waiver-id]")].map((row) => row.innerText),
        obligations: [...document.querySelectorAll("#main [data-obligation-id]")].map((row) => row.dataset.obligationId),
        controls: [...document.querySelectorAll("#main [data-control-id]")].map((row) => row.dataset.controlId),
        findings: [...document.querySelectorAll("#main [data-finding-id]")].map((row) => row.innerText),
        capa: [...document.querySelectorAll("#main [data-capa-id]")].map((row) => row.innerText),
        exceptions: [...document.querySelectorAll("#main [data-exception-id]")].map((row) => row.innerText),
        tests: [...document.querySelectorAll("#main [data-test-result]")].map((cell) => [cell.dataset.testResult, cell.innerText.trim()]),
        commitments: [...document.querySelectorAll("#main [data-commitment-kind]")].map((row) => row.dataset.commitmentKind),
        sessionLinks: [...document.querySelectorAll("#main a[data-session-record]")].map((link) => link.getAttribute("href")),
      }));
      check(
        govRows.boards.length === 1 && govRows.boards[0].includes("Architecture Board") &&
          govRows.decisions.length === 1 &&
          govRows.decisions[0].includes("approved the contract"),
        "GOV.3 board rows and decision notes render from the snapshot",
      );
      check(
        govRows.policies.length === 1 && govRows.policies[0].includes("documents.delete") &&
          govRows.reviews.length === 1 && govRows.reviews[0].includes("non-conformant") &&
          govRows.reviews[0].includes("missing control test") &&
          govRows.waivers.length === 1 && govRows.waivers[0].includes("Asset Owner") &&
          govRows.waivers[0].includes("expiring"),
        "GOV.3 policies, compliance reviews and waivers render from the snapshot",
      );
      check(
        govRows.obligations.join(",") === "ob-1,ob-2" &&
          govRows.controls.join(",") === "ctl-1,ctl-2" &&
          govRows.findings.length === 1 && govRows.findings[0].includes("Access review not evidenced") &&
          govRows.capa.length === 1 && govRows.capa[0].includes("Assign control owner") &&
          govRows.exceptions.length === 1 && govRows.exceptions[0].includes("Legacy system exception") &&
          govRows.exceptions[0].includes("expiring"),
        "GOV.3 compliance register rows render from the snapshot",
      );
      check(
        JSON.stringify(govRows.tests) ===
          JSON.stringify([
            ["pass", "1"],
            ["fail", "1"],
            ["partial", "0"],
            ["not_tested", "0"],
            ["not_applicable", "0"],
            ["unmeasured", "0"],
          ]),
        "GOV.3 tests-by-result enumerates the six-value vocabulary: " + JSON.stringify(govRows.tests),
      );
      check(
        govRows.commitments.filter((kind) => kind === "obligation_review").length === 2 &&
          govRows.commitments.filter((kind) => kind === "waiver_reassessment").length === 1 &&
          govRows.commitments.filter((kind) => kind === "exception_expiry").length === 1 &&
          govRows.commitments.filter((kind) => kind === "risk_review").length === 1 &&
          govRows.commitments.filter((kind) => kind === "finding_due").length === 1 &&
          govRows.commitments.filter((kind) => kind === "capa_due").length === 1,
        "GOV.3 the commitments calendar collects every dated source: " + JSON.stringify(govRows.commitments),
      );
      check(
        govRows.sessionLinks.includes("docs/evidence/sessions/2026-12-17-governance-compliance.html"),
        "GOV.3 the governance page links the session record",
      );
      await govPage.locator(`#main a[data-governance-scope="${GP1}"]`).click();
      await govPage.waitForFunction(
        () => document.querySelectorAll("#main [data-obligation-id]").length === 1,
      );
      const govFiltered = await govPage.evaluate(() => {
        const out = {};
        document.querySelectorAll("#main dl.kv dt").forEach((dt) => {
          const dd = dt.nextElementSibling;
          out[dt.textContent.trim()] = dd ? dd.textContent.trim().replace(/\s+/g, " ") : "";
        });
        return {
          obligations: [...document.querySelectorAll("#main [data-obligation-id]")].map(
            (row) => row.dataset.obligationId,
          ),
          controls: [...document.querySelectorAll("#main [data-control-id]")].map(
            (row) => row.dataset.controlId,
          ),
          boards: document.querySelectorAll("#main [data-governance-board]").length,
          totalObligations: out["Total obligations"],
          obligationCoverage: out["Obligation coverage"],
          controlCoverage: out["Control coverage"],
        };
      });
      check(
        govFiltered.obligations.join(",") === "ob-1" &&
          govFiltered.controls.join(",") === "ctl-1" &&
          govFiltered.boards === 1 &&
          govFiltered.totalObligations === "1" &&
          govFiltered.obligationCoverage === "1/1 (100%)" &&
          govFiltered.controlCoverage === "1/1 (100%)",
        "GOV.3 the project filter scopes the posture to that project: " + JSON.stringify(govFiltered),
      );
      await govPage.locator('#main a[data-governance-scope="all"]').click();
      await govPage.waitForFunction(
        () => document.querySelectorAll("#main [data-obligation-id]").length === 2,
      );
      check(true, "GOV.3 the All projects scope restores every governance row");

      // The honest empty state: a published snapshot carrying no governance/compliance rows.
      const emptyContext = await browser.newContext({ viewport: { width: 1440, height: 1060 } });
      try {
        const emptyPage = await emptyContext.newPage();
        await emptyPage.route("**/data/snapshot.js", (route) =>
          route.fulfill({ status: 200, contentType: "application/javascript", body: "" }),
        );
        await emptyPage.addInitScript((snapshot) => {
          Object.defineProperty(window, "CONVEYOR_SNAPSHOT", {
            configurable: true,
            set() {},
            get() {
              return snapshot;
            },
          });
        }, {
          schema: "design-snapshot/v1",
          tenant: "nonagentic",
          generated_at: "2026-12-17T00:00:00Z",
          deployed_at: "2026-12-17T06:00:00Z",
          git_sha: "a".repeat(40),
          payload_sha256: "b".repeat(64),
          programme: { feedback: [], projects: [] },
          work: { boards: [], lists: [], cards: [], approvals: [], approval_decisions: [] },
          organisation: {},
          measure: {},
          architecture: { board: [], board_decisions: [], compliance_reviews: [], waivers: [] },
          compliance: {
            obligations: [],
            controls: [],
            control_obligations: [],
            assessments: [],
            control_tests: [],
            findings: [],
            capa_actions: [],
            exceptions: [],
          },
        });
        await emptyPage.goto(`${base}#governance`);
        await emptyPage.waitForSelector("h1");
        const emptyText = await emptyPage.locator("#main").innerText();
        check(
          emptyText.includes("No governance or compliance rows are published in this snapshot"),
          "GOV.3 an empty published snapshot shows the honest empty state",
        );
        check(
          (await emptyPage.locator("#main [data-obligation-id], #main [data-governance-board]").count()) === 0,
          "GOV.3 the empty state renders no governance row",
        );
      } finally {
        await emptyContext.close();
      }
    } finally {
      await govContext.close();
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
