// #2557 C1-C9 / STUDIOF: the V2 product-design revision surfaces — the shell mode and About,
// the decision inbox, the study fixture boundary, search, the retained V1 successor banners,
// Outputs deep links, validation and scope record identity. Split from check-v2.cjs so the
// combined browser walk stays inside the design-pack surfaces runner's 300 s per-check
// deadline; each file is its own independent surface checker.
//
// Run: node docs/design/scripts/check-v2-revisions.cjs
"use strict";

const { chromium } = require("playwright-core");
const assert = require("node:assert/strict");
const path = require("node:path");
const { pathToFileURL } = require("node:url");
const controlFixture = require("./control-fixture.cjs");

const base = pathToFileURL(path.resolve(__dirname, "../studio.html")).href;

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
    const check = (value, label) => {
      assert(value, label);
      count += 1;
      console.log("PASS " + label);
    };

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
        "risk",
        "governance",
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
    console.log(JSON.stringify({ checks: count, errors: [], failed: [], external: [] }));
  } finally {
    await browser.close();
  }
})().catch((e) => {
  console.error(e);
  process.exit(1);
});
