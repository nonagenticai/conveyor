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
