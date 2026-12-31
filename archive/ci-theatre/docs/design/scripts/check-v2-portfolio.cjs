// #2557: the V2 responsive, screenshot and live-snapshot surfaces (every public destination at
// 1440/1024/390, the screenshot set, the live snapshot feedback/metering panels and the
// deployed-build freshness behaviour) and the portfolio/programme roll-up boards (sections
// 11-13). Split from check-v2.cjs so every design-pack surface checker fits the 300 s
// per-check deadline; each file is its own independent surface checker.
//
// Run: node docs/design/scripts/check-v2-portfolio.cjs
"use strict";

const { chromium } = require("playwright-core");
const assert = require("node:assert/strict");
const path = require("node:path");
const os = require("node:os");
const { pathToFileURL } = require("node:url");

const base = pathToFileURL(path.resolve(__dirname, "../studio.html")).href;
const shot = (name) => path.join(process.env.CONVEYOR_QA_OUTPUT || os.tmpdir(), name);
// #1568: the Build Control snapshot fixture, shared with the other V2 surface checkers.
const controlFixture = require("./control-fixture.cjs");
const controlStaleFixture = controlFixture.controlStaleFixture;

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

    await page.addInitScript((fixture) => {
      window.__CONTROL_FIXTURE__ = fixture;
    }, controlStaleFixture);
    // 8. Responsive: every public destination at 1440, 1024 and 390.
    const destinations = [
      "portfolio",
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
    // the dashboard renders the four panels, not the old L1 Gantt.
    // @verify=PORTFOLIO.2 the dashboard keeps the programme drill link and invents no membership.
    await installSnapshot(portfolioFixture(true));
    await nav("portfolio");
    await waitForText("no work packages");
    check(
      (await page.locator('#main [data-pf="duration"]').count()) === 1 &&
        (await page.locator('#main [data-pf="completion"]').count()) === 1 &&
        (await page.locator('#main [data-pf="issues"]').count()) === 1 &&
        (await page.locator('#main [data-pf="actions"]').count()) === 1 &&
        (await page.locator('#main [data-pf="hierarchy"]').count()) === 1,
      "PORTFOLIO.1 the portfolio page renders the four dashboard panels and the programme hierarchy panel",
    );
    const membershipShape = await page.evaluate(() => ({
      gantts: document.querySelectorAll("#main .gantt").length,
      groups: document.querySelectorAll("#main .gantt-group").length,
      text: document.querySelector("#main")?.innerText || "",
      programmeLinks: [...document.querySelectorAll('#main a[href^="#portfolio/"]')].map(
        (a) => a.getAttribute("href"),
      ),
      trancheRows: [...document.querySelectorAll("#main [data-pf-tranche]")].map((node) => ({
        marker: node.getAttribute("data-pf-tranche"),
        cells: [...node.querySelectorAll("td")].map((cell) => cell.innerText.trim()),
      })),
      truth: (() => {
        const panel = document.querySelector('#main [data-pf="programme-truth"]');
        const summary = panel?.querySelector("[data-truth-summary]");
        const chips = [...(panel?.querySelectorAll("[data-truth-class-chip]") || [])].map(
          (node) => ({
            key: node.getAttribute("data-truth-class-chip"),
            basis: node.getAttribute("data-truth-class-basis"),
            text: node.textContent.trim(),
          }),
        );
        return {
          panels: document.querySelectorAll('#main [data-pf="programme-truth"]').length,
          hasSummary: Boolean(summary),
          loaded: summary?.getAttribute("data-truth-ledger-loaded") || "",
          mismatch: summary?.getAttribute("data-truth-ledger-mismatch") || "",
          head: panel?.querySelector(".e-panel-head")?.innerText || "",
          summaryText: summary?.innerText || "",
          chips,
          rows: [...(panel?.querySelectorAll("[data-truth-project]") || [])].map((row) => ({
            key: row.getAttribute("data-truth-project"),
            noWp: row.getAttribute("data-truth-no-wp"),
            complete: row.getAttribute("data-truth-complete"),
            todo: row.querySelector("[data-truth-todo]")?.innerText || "",
          })),
        };
      })(),
    }));
    check(
      membershipShape.gantts === 0 && membershipShape.groups === 0,
      "PORTFOLIO.1 the dashboard no longer draws the L1 Gantt or membership groups",
    );
    check(
      membershipShape.programmeLinks.includes(`#portfolio/${PF_PROGRAMME}`),
      "PORTFOLIO.2 the dashboard keeps the programme drill link: " +
        JSON.stringify(membershipShape.programmeLinks),
    );
    check(
      membershipShape.text.includes("2 of 2 projects carry observed activity") &&
        membershipShape.trancheRows.length === 1 &&
        membershipShape.trancheRows[0].marker === "unassigned" &&
        membershipShape.trancheRows[0].cells[0] === "Unassigned" &&
        membershipShape.trancheRows[0].cells[1] === "2",
      "PORTFOLIO.2 the dashboard reads the snapshot's two projects and invents no portfolio membership: " +
        JSON.stringify(membershipShape.trancheRows),
    );
    // #3735: the programme-truth panel renders at runtime. The fixture snapshot sha does not
    // match the pinned audit ledger, so the summary must carry the mismatch flag and HISTORICAL
    // disclosure, keep the ledger's own HONEST_EMPTY class total, and name "no work package"
    // on every project row.
    const portfolioTruth = membershipShape.truth;
    check(
      portfolioTruth.panels === 1 && portfolioTruth.hasSummary && portfolioTruth.loaded === "true",
      "PORTFOLIO.3 the programme-truth panel renders its summary from the audit ledger: " +
        JSON.stringify(portfolioTruth),
    );
    check(
      portfolioTruth.mismatch === "true" &&
        portfolioTruth.head.includes("HISTORICAL") &&
        portfolioTruth.summaryText.includes("HISTORICAL") &&
        portfolioTruth.summaryText.includes("current snapshot aaaaaaaa has 2 projects"),
      "PORTFOLIO.3 a stale ledger renders HISTORICAL with a mismatch flag, never a current fully-done count: " +
        JSON.stringify({ head: portfolioTruth.head, summary: portfolioTruth.summaryText }),
    );
    const honestChip = portfolioTruth.chips.find((chip) => chip.key === "HONEST_EMPTY");
    check(
      Boolean(honestChip) &&
        honestChip.basis === "historical" &&
        honestChip.text.includes("3 honest empty"),
      "PORTFOLIO.3 the stale summary keeps the ledger's own HONEST_EMPTY=3 class total: " +
        JSON.stringify(honestChip),
    );
    check(
      portfolioTruth.rows.length === 2 &&
        portfolioTruth.rows.every(
          (row) => row.noWp === "true" && row.complete === "false" && row.todo.includes("no work package"),
        ),
      "PORTFOLIO.3 every fixture project row shows the no-work-package reason and is incomplete: " +
        JSON.stringify(portfolioTruth.rows),
    );

    // 11b. A snapshot published before the projection names no portfolio: the dashboard is the
    // same honest summary — no invented membership group and no Gantt.
    await installSnapshot(portfolioFixture(false));
    await nav("portfolio");
    await waitForText("no work packages");
    const legacyShape = await page.evaluate(() => ({
      gantts: document.querySelectorAll("#main .gantt").length,
      groups: document.querySelectorAll("#main .gantt-group").length,
      hierarchy: document.querySelectorAll('#main [data-pf="hierarchy"]').length,
      text: document.querySelector("#main")?.innerText || "",
      panels: ["duration", "completion", "issues", "actions"].filter(
        (key) => document.querySelectorAll(`#main [data-pf="${key}"]`).length === 1,
      ).length,
    }));
    check(
      legacyShape.gantts === 0 &&
        legacyShape.groups === 0 &&
        legacyShape.panels === 4 &&
        legacyShape.hierarchy === 1 &&
        legacyShape.text.includes("2 of 2 projects carry observed activity") &&
        legacyShape.text.includes("Membership programme"),
      "a snapshot without membership renders the same dashboard without inventing a group: " +
        JSON.stringify(legacyShape.groups),
    );
    const emptyHierarchy = await page.locator('#main [data-pf="hierarchy"]').innerText();
    check(
      emptyHierarchy.includes("Programme progress — tranche → project → work package") &&
        emptyHierarchy.includes("no work packages") &&
        emptyHierarchy.includes("2 projects") &&
        emptyHierarchy.includes("0 work packages") &&
        !emptyHierarchy.includes("%"),
      "PORTFOLIO.8 an empty hierarchy renders honest no-work-packages text and no percentage",
    );

    // 11c. The hierarchy panel: the published snapshot's tranche -> project -> work package
    // structure with evidence progress denominators and concrete gaps. The fixture carries two
    // declared tranches, an unassigned project, a project with work packages (one linked,
    // one linked to a completed issue, one without an issue), an unmeasured project, a project
    // with no work packages, a card progress row, a programme-level issue and a malformed label.
    const PH_PROG = "41414141-4141-4414-8414-414141414141";
    const PH_T1P1 = "42424242-4242-4424-8424-424242424241";
    const PH_T2P2 = "42424242-4242-4424-8424-424242424242";
    const PH_T2P3 = "42424242-4242-4424-8424-424242424243";
    const PH_LOOSE = "42424242-4242-4424-8424-424242424244";
    const PH_WP1 = "43434343-4343-4434-8434-434343434341";
    const PH_WP2 = "43434343-4343-4434-8434-434343434342";
    const PH_WP3 = "43434343-4343-4434-8434-434343434343";
    const PH_WP4 = "43434343-4343-4434-8434-434343434344";
    const PH_CARD = "44444444-4444-4444-8444-444444444444";
    const hierarchyFixture = {
      schema: "design-snapshot/v1",
      tenant: "nonagentic",
      generated_at: "2026-12-21T12:00:00Z",
      git_sha: "c".repeat(40),
      payload_sha256: "d".repeat(64),
      programme: {
        programme: [{ id: PH_PROG, name: "Hierarchy programme", status: "active" }],
        projects: [
          {
            id: PH_T1P1,
            key: "PH1A",
            name: "Hierarchy project one",
            programme_id: PH_PROG,
            status: "active",
            meta: { tranche: 1, issues: [] },
          },
          {
            id: PH_T2P2,
            key: "PH2B",
            name: "Hierarchy project two",
            programme_id: PH_PROG,
            status: "paused",
            meta: { tranche: 2, issues: [] },
          },
          {
            id: PH_T2P3,
            key: "PH2C",
            name: "Hierarchy unmeasured project",
            programme_id: PH_PROG,
            status: "active",
            meta: { tranche: 2, issues: [] },
          },
          {
            id: PH_LOOSE,
            key: "PHU",
            name: "Hierarchy loose project",
            programme_id: PH_PROG,
            status: "active",
            meta: {},
          },
        ],
        issue_registry: {
          issues: [
            { number: 7001, state: "OPEN", title: "Hierarchy issue one", labels: [{ name: `wp:${PH_WP1}` }, { name: "PH1A" }], prs: [] },
            { number: 7002, state: "CLOSED", state_reason: "completed", title: "Hierarchy issue two", labels: [{ name: `wp:${PH_WP2}` }, { name: "PH1A" }], prs: [] },
            { number: 7003, state: "OPEN", title: "Programme-level issue", labels: [], prs: [] },
            { number: 7004, state: "OPEN", title: "Malformed label issue", labels: [{ name: "wp:not-a-uuid" }], prs: [] },
            { number: 7005, state: "OPEN", title: "Project-level issue", labels: [{ name: "PH1A" }], prs: [] },
          ],
        },
      },
      work: {
        boards: [],
        lists: [],
        cards: [],
        project_activity: [],
        progress: {
          portfolio: {
            done: 1,
            total: 2,
            state: "in_progress",
            scenarios: { evidenced: 1, total: 2 },
            specs: { authored: 1, total: 1 },
            unproven: 1,
            inconsistent: 0,
          },
          project: {
            [PH_T1P1]: {
              done: 1,
              total: 2,
              state: "in_progress",
              scenarios: { evidenced: 1, total: 2 },
              specs: { authored: 1, total: 1 },
              unproven: 1,
              inconsistent: 0,
            },
            [PH_T2P2]: {
              done: 0,
              total: 0,
              state: "empty",
              scenarios: { evidenced: 0, total: 0 },
              specs: { authored: 0, total: 0 },
              unproven: 0,
              inconsistent: 0,
            },
          },
          card: {
            [PH_CARD]: {
              done: 1,
              total: 1,
              state: "done",
              scenarios: { evidenced: 1, total: 1 },
              specs: { authored: 1, total: 1 },
              unproven: 0,
              inconsistent: 0,
            },
          },
        },
      },
      msp: {
        tranches: [
          { id: "ph-tr-2", programme_id: PH_PROG, number: 2, name: "Tranche 2", state: "planned" },
          { id: "ph-tr-1", programme_id: PH_PROG, number: 1, name: "Tranche 1", state: "active", review_at: "2026-12-20T00:00:00Z" },
        ],
        wbs_nodes: [
          { id: PH_WP1, project_id: PH_T1P1, kind: "work_package", title: "Hierarchy work package one", status: "accepted", card_id: PH_CARD },
          { id: PH_WP2, project_id: PH_T1P1, kind: "work_package", title: "Hierarchy work package two", status: "open", card_id: null },
          { id: PH_WP3, project_id: PH_T2P2, kind: "work_package", title: "Hierarchy work package without issue", status: "open", card_id: null },
          { id: PH_WP4, project_id: PH_T1P1, kind: "deliverable", title: "Hierarchy deliverable", status: "accepted", card_id: null },
        ],
      },
      organisation: {},
      measure: {},
    };
    await installSnapshot(hierarchyFixture);
    await nav("portfolio");
    await waitForText("Hierarchy project one");
    const hState = await page.evaluate(() => {
      const panel = document.querySelector('#main [data-pf="hierarchy"]');
      const text = panel?.innerText || "";
      const rows = [...document.querySelectorAll('#main [data-pf="hierarchy"] [data-pf-hierarchy-project]')];
      const rowOf = (key) => rows.find((row) => row.getAttribute("data-pf-hierarchy-project") === key);
      return {
        panels: ["duration", "completion", "issues", "actions", "hierarchy"].map((key) => ({
          key,
          count: document.querySelectorAll(`#main [data-pf="${key}"]`).length,
        })),
        gantts: document.querySelectorAll("#main .gantt").length,
        groups: document.querySelectorAll("#main .gantt-group").length,
        header: panel?.querySelector("h2")?.innerText || "",
        text,
        tranches: [...document.querySelectorAll('#main [data-pf="hierarchy"] [data-pf-hierarchy-tranche]')].map((node) => ({
          marker: node.getAttribute("data-pf-hierarchy-tranche"),
          heading: node.querySelector("h3")?.innerText || "",
          projects: [...node.querySelectorAll("[data-pf-hierarchy-project]")].map((row) => row.getAttribute("data-pf-hierarchy-project")),
        })),
        projectKeys: rows.map((row) => row.getAttribute("data-pf-hierarchy-project")),
        rowText: Object.fromEntries(rows.map((row) => [row.getAttribute("data-pf-hierarchy-project"), row.innerText])),
        projectLink: rowOf("PH1A")?.querySelector('a[href^="#projects/"]')?.getAttribute("href") || "",
        wpCount: document.querySelectorAll('#main [data-pf="hierarchy"] [data-pf-hierarchy-wp]').length,
        wpText: [...document.querySelectorAll('#main [data-pf="hierarchy"] [data-pf-hierarchy-wp]')].map((node) => node.innerText),
        gaps: Object.fromEntries(
          [...document.querySelectorAll('#main [data-pf="hierarchy"] [data-pf-hierarchy-gap]')].map((node) => [
            node.getAttribute("data-pf-hierarchy-gap"),
            node.textContent.trim(),
          ]),
        ),
        summary: panel?.querySelector("[data-pf-hierarchy-summary]")?.innerText || "",
      };
    });
    check(
      hState.panels.every((panel) => panel.count === 1) &&
        hState.gantts === 0 &&
        hState.groups === 0,
      "PORTFOLIO.1 the hierarchy fixture renders exactly one hierarchy panel and the four existing panels, with no Gantt or membership groups: " +
        JSON.stringify(hState.panels),
    );
    check(
      hState.header === "Programme progress — tranche → project → work package" &&
        hState.tranches.map((row) => row.marker).join(",") === "1,2,unassigned" &&
        hState.tranches.map((row) => row.heading).join("|") === "Tranche 1|Tranche 2|Unassigned" &&
        hState.tranches[0].projects.join(",") === "PH1A" &&
        hState.tranches[1].projects.join(",") === "PH2B,PH2C" &&
        hState.tranches[2].projects.join(",") === "PHU",
      "PORTFOLIO.8 the hierarchy groups projects under ordered tranches and an unassigned bucket: " +
        JSON.stringify(hState.tranches),
    );
    check(
      hState.projectLink === `#projects/${PH_T1P1}` &&
        hState.rowText.PH1A.includes("1/2 accepted") &&
        hState.rowText.PH1A.includes("1/2 evidenced") &&
        hState.rowText.PH1A.includes("1/2 scenarios evidenced") &&
        hState.rowText.PH1A.includes("Open 2") &&
        hState.rowText.PH1A.includes("Completed 1") &&
        hState.rowText.PH2B.includes("unmeasured") &&
        hState.rowText.PH2C.includes("no work packages") &&
        hState.rowText.PHU.includes("Unassigned"),
      "PORTFOLIO.8 each project row shows status, tranche, accepted/total, exact evidence denominators, linked issue phases and honest empty text",
    );
    check(
      hState.wpCount === 3 &&
        hState.wpText.some((text) => text.includes("Hierarchy work package one") && text.includes("accepted") && text.includes("card 1/1 done") && text.includes("#7001") && text.includes("Open")) &&
        hState.wpText.some((text) => text.includes("Hierarchy work package two") && text.includes("open") && text.includes("#7002") && text.includes("Completed")) &&
        hState.wpText.some((text) => text.includes("Hierarchy work package without issue") && text.includes("no issue")),
      "PORTFOLIO.8 work packages show title, WBS status, card progress and linked issue numbers/phases or no issue: " +
        JSON.stringify(hState.wpText),
    );
    check(
      hState.gaps.noWorkPackages?.includes(": 2") &&
        hState.gaps.workPackagesWithoutIssue?.includes(": 1") &&
        hState.gaps.projectsWithoutTranche?.includes(": 1") &&
        hState.gaps.issuesWithoutProject?.includes(": 1") &&
        hState.gaps.issuesWithoutProject?.includes("#7003") &&
        hState.gaps.malformedWpLabels?.includes(": 1") &&
        hState.gaps.malformedWpLabels?.includes("#7004") &&
        hState.summary.includes("2 tranches") &&
        hState.summary.includes("4 projects") &&
        hState.summary.includes("3 work packages") &&
        hState.summary.includes("6 gaps"),
      "PORTFOLIO.8 the gaps section counts every concrete class with samples and the summary carries the totals: " +
        JSON.stringify(hState.gaps),
    );
    check(
      !(await page.locator('#main [data-pf="hierarchy"]').innerText()).includes("%"),
      "PORTFOLIO.8 the hierarchy panel never renders a percentage (no work packages/unmeasured is authoritative)",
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
    // #2966: the public L1 is the portfolio dashboard, so the old L1 portfolio roll-up board
    // (#1861) is no longer rendered there. The pure renderer stays in delivery.js (covered by
    // scripts/ci/tests/portfolio_board.sh) and the programme roll-up board stays at L2 (section 12).
    await installSnapshot(portfolioBoardFixture);
    await nav("portfolio");
    await waitForText("no work packages");
    const portfolioBoardAbsent = await page.evaluate(() => ({
      board: document.querySelectorAll("#main #portfolio-board").length,
      boards: document.querySelectorAll("#main .pb-portfolio, #main .pb-programme, #main .pb-card").length,
      gantt: document.querySelectorAll("#main .gantt").length,
      panels: ["duration", "completion", "issues", "actions"].filter(
        (key) => document.querySelectorAll(`#main [data-pf="${key}"]`).length === 1,
      ).length,
      text: document.querySelector("#main")?.innerText || "",
      programmeLinks: [...document.querySelectorAll('#main a[href^="#portfolio/"]')].map(
        (a) => a.getAttribute("href"),
      ),
    }));
    check(
      portfolioBoardAbsent.board === 0 && portfolioBoardAbsent.boards === 0,
      "PORTFOLIO.1 the public portfolio L1 no longer carries the roll-up board",
    );
    check(
      portfolioBoardAbsent.gantt === 0 && portfolioBoardAbsent.panels === 4,
      "PORTFOLIO.1 the public portfolio L1 is the dashboard, without the L1 Gantt",
    );
    check(
      portfolioBoardAbsent.text.includes("4 of 6 projects carry observed activity") &&
        portfolioBoardAbsent.programmeLinks.includes(`#portfolio/${PFB_PROG}`),
      "PORTFOLIO.2 the dashboard reads the fixture's six projects and keeps the programme link",
    );

    // 14. The A3 programme plan panel: `docs/design/programme-plan.js` (generated by
    // scripts/build-programme-plan.py) is rendered on the Portfolio dashboard with the plan's
    // Ready/Blocked work packages, tranches 0-13 + retired 14-17, the owner decisions and the
    // Projects board link; an absent projection renders the honest not-loaded note.
    const PLAN_FIXTURE = {
      schema: "programme-plan/v1",
      source: {
        path: "docs/plans/architecture/a3-remediation-plan.json",
        sha256: "c".repeat(64),
        plan_schema: "conveyor-remediation-plan/v1",
        measured_at: "2026-12-26",
      },
      generated_by: "scripts/build-programme-plan.py",
      board: { name: "conveyor programme", url: "https://github.com/orgs/nonagenticai/projects/2" },
      summary: {
        projects: 2,
        tranches: 1,
        retired_tranches: 1,
        work_packages: 3,
        ready: 2,
        blocked: 1,
        needs_edges: 1,
        wbs_nodes: 6,
        phases: 2,
        deliverables: 2,
        owner_decisions: 2,
        owner_decisions_decided: 1,
        owner_decisions_pending: 1,
        tranche_states: { planned: 1, retired: 1 },
      },
      tranches: [
        { number: 0, name: "Tranche 0", state: "planned", retired: false, depends_on_tranches: [], projects: ["PLAN-A"], work_packages: 3, ready: 2, blocked: 1 },
        { number: 14, name: "Tranche 14", state: "retired", retired: true, depends_on_tranches: [], projects: [], work_packages: 0, ready: 0, blocked: 0 },
      ],
      projects: [
        { key: "PLAN-A", name: "Plan A", display_name: "Plan A", tranche: 0, capability: "C-01", capability_name: "Test", disposition: "re-baselined", status: "open", work_packages: 3, ready: 2, blocked: 1 },
      ],
      work_packages: [
        { id: "11111111-1111-5111-8111-111111111111", wp8: "11111111", project: "PLAN-A", project_name: "Plan A", tranche: 0, tranche_name: "Tranche 0", index: 0, title: "architecture contract and scope baseline", anchor_title: "T0 - Tranche 0 - PLAN-A - Plan A - WP0 - architecture contract and scope baseline - 11111111", anchor_label: "wp:11111111-1111-5111-8111-111111111111", anchor_url: "https://github.com/nonagenticai/conveyor/issues?q=label%3A%22wp%3A11111111-1111-5111-8111-111111111111%22", state: "Ready", status: "open", needs: [], needs_count: 0, blocked_by: [] },
        { id: "22222222-2222-5222-8222-222222222222", wp8: "22222222", project: "PLAN-A", project_name: "Plan A", tranche: 0, tranche_name: "Tranche 0", index: 1, title: "typed acceptance", anchor_title: "T0 - Tranche 0 - PLAN-A - Plan A - WP1 - typed acceptance - 22222222", anchor_label: "wp:22222222-2222-5222-8222-222222222222", anchor_url: "https://github.com/nonagenticai/conveyor/issues?q=label%3A%22wp%3A22222222-2222-5222-8222-222222222222%22", state: "Ready", status: "open", needs: [], needs_count: 0, blocked_by: [] },
        { id: "33333333-3333-5333-8333-333333333333", wp8: "33333333", project: "PLAN-A", project_name: "Plan A", tranche: 0, tranche_name: "Tranche 0", index: 2, title: "delivery loop", anchor_title: "T0 - Tranche 0 - PLAN-A - Plan A - WP2 - delivery loop - 33333333", anchor_label: "wp:33333333-3333-5333-8333-333333333333", anchor_url: "https://github.com/nonagenticai/conveyor/issues?q=label%3A%22wp%3A33333333-3333-5333-8333-333333333333%22", state: "Blocked", status: "open", needs: ["11111111-1111-5111-8111-111111111111"], needs_count: 1, blocked_by: ["11111111-1111-5111-8111-111111111111"] },
      ],
      owner_decisions: [
        { id: "OD-01", topic: "GEMBA-WALK", question: "whether the Gemba Walk stays in scope", status: "decided", answer: "Keep GEMBA-WALK in scope, tranche 0", decided_at: "2026-12-27", source: "owner-direction-register", blocks: { summary: "blocks projects GEMBA-WALK", projects: ["GEMBA-WALK"], tranches: [0] } },
        { id: "OD-22", topic: "M6", question: "whether M6 stays paused", status: "pending-owner", answer: null, decided_at: null, source: "owner-direction-register", blocks: { summary: "blocks projects M6", projects: ["M6"], tranches: [3] } },
      ],
    };
    const installPlan = async (value) => {
      await page.addInitScript((plan) => {
        Object.defineProperty(window, "CONVEYOR_PROGRAMME_PLAN", {
          configurable: true,
          set() {},
          get() {
            return plan;
          },
        });
      }, value);
    };
    await installPlan(PLAN_FIXTURE);
    await nav("portfolio");
    await waitForText("A3 remediation plan");
    const planShape = await page.evaluate(() => {
      const panel = document.querySelector('#main [data-pf="programme-plan"]');
      const rows = (selector) => [...(panel?.querySelectorAll(selector) || [])];
      return {
        panels: document.querySelectorAll('#main [data-pf="programme-plan"]').length,
        schema: panel?.getAttribute("data-plan-schema") || "",
        head: panel?.querySelector(".e-panel-head")?.innerText || "",
        text: panel?.innerText || "",
        tranches: rows("[data-plan-tranche]").map((row) => ({
          number: row.getAttribute("data-plan-tranche"),
          state: row.getAttribute("data-plan-state"),
          retired: row.getAttribute("data-plan-retired"),
        })),
        ready: rows("[data-plan-ready-wp]").map((row) => ({
          id: row.getAttribute("data-plan-ready-wp"),
          href: row.querySelector("a")?.getAttribute("href") || "",
          text: row.innerText,
        })),
        all: rows("[data-plan-wp]").map((row) => ({
          id: row.getAttribute("data-plan-wp"),
          state: row.getAttribute("data-plan-state"),
        })),
        decisions: rows("[data-plan-decision]").map((row) => ({
          id: row.getAttribute("data-plan-decision"),
          status: row.getAttribute("data-plan-decision-status"),
          text: row.innerText,
        })),
        board: panel?.querySelector("[data-plan-board]")?.getAttribute("href") || "",
      };
    });
    check(
      planShape.panels === 1 &&
        planShape.schema === "programme-plan/v1" &&
        planShape.head.includes("2 Ready · 1 Blocked") &&
        planShape.text.includes("2 projects · 1 tranches (1 retired 14–17)") &&
        planShape.text.includes("3 work packages · 2 Ready · 1 Blocked"),
      "PORTFOLIO.PLAN.1 the portfolio renders the A3 programme-plan panel from window.CONVEYOR_PROGRAMME_PLAN: " +
        JSON.stringify({ schema: planShape.schema, head: planShape.head }),
    );
    check(
      planShape.tranches.length === 2 &&
        planShape.tranches[0].number === "0" &&
        planShape.tranches[0].state === "planned" &&
        planShape.tranches[0].retired === "false" &&
        planShape.tranches[1].number === "14" &&
        planShape.tranches[1].state === "retired" &&
        planShape.tranches[1].retired === "true",
      "PORTFOLIO.PLAN.2 the plan panel names the planned tranche and the retired tranche 14: " +
        JSON.stringify(planShape.tranches),
    );
    check(
      planShape.ready.length === 2 &&
        planShape.ready[0].id === "11111111-1111-5111-8111-111111111111" &&
        planShape.ready[0].text.includes("T0 - Tranche 0 - PLAN-A - Plan A - WP0 - architecture contract and scope baseline - 11111111") &&
        planShape.ready[0].text.includes("wp:11111111-1111-5111-8111-111111111111") &&
        planShape.ready[0].href.includes("label%3A%22wp%3A11111111-1111-5111-8111-111111111111%22") &&
        planShape.all.length === 3 &&
        planShape.all.filter((row) => row.state === "Blocked").length === 1,
      "PORTFOLIO.PLAN.3 the Ready list carries the anchor title and wp:<uuid> link; the Blocked work package is Blocked: " +
        JSON.stringify({ ready: planShape.ready.map((r) => r.id), all: planShape.all }),
    );
    check(
      planShape.decisions.length === 2 &&
        planShape.decisions[0].id === "OD-01" &&
        planShape.decisions[0].status === "decided" &&
        planShape.decisions[0].text.includes("Keep GEMBA-WALK in scope, tranche 0") &&
        planShape.decisions[1].status === "pending-owner" &&
        planShape.board === "https://github.com/orgs/nonagenticai/projects/2",
      "PORTFOLIO.PLAN.4 the owner decisions and the Projects board link render: " +
        JSON.stringify({ decisions: planShape.decisions, board: planShape.board }),
    );
    await installPlan(null);
    await nav("portfolio");
    await waitForText("A3 remediation plan");
    const noPlanShape = await page.evaluate(() => {
      const panel = document.querySelector('#main [data-pf="programme-plan"]');
      return {
        panels: document.querySelectorAll('#main [data-pf="programme-plan"]').length,
        text: panel?.innerText || "",
        tranches: panel?.querySelectorAll("[data-plan-tranche]").length || 0,
        ready: panel?.querySelectorAll("[data-plan-ready-wp]").length || 0,
      };
    });
    check(
      noPlanShape.panels === 1 &&
        noPlanShape.text.includes("plan not loaded") &&
        noPlanShape.text.includes("No A3 plan projection is loaded") &&
        noPlanShape.tranches === 0 &&
        noPlanShape.ready === 0,
      "PORTFOLIO.PLAN.5 an absent plan renders the honest not-loaded note and invents no counts: " +
        JSON.stringify(noPlanShape),
    );
    assert(errors.length === 0, "no browser runtime errors: " + errors.join(" | "));
    assert(failed.length === 0, "no failed assets: " + failed.join(" | "));
    assert(external.length === 0, "no external network dependencies: " + external.join(" | "));
    console.log(JSON.stringify({ checks: count, errors, failed, external }));
  } finally {
    await browser.close();
  }
})().catch((e) => {
  console.error(e);
  process.exit(1);
});
