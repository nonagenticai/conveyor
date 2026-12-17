// #2557: the V2 programme and delivery surfaces — the design-study gates, programme and ADM
// destinations, public honesty, documents and Build Control, the delivery timeline and unit
// readiness (sections 10/10a-10g) and the live standards record freshness. Split from
// check-v2.cjs so every design-pack surface checker fits the 300 s per-check deadline; each
// file is its own independent surface checker.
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
// #1568: the Build Control snapshot fixture, shared with the other V2 surface checkers.
const controlFixture = require("./control-fixture.cjs");
const controlStaleFixture = controlFixture.controlStaleFixture;

const claimsFixture = {
  schema: "claims-feed/v1",
  generated_at: "2026-12-13T00:00:00Z",
  ledger_sha256: "0".repeat(64),
  counts: {
    output: { PROVEN: 7, FALSE: 3, UNPROVEN: 2, MISSING: 1, "HONEST-EMPTY": 0, total: 13, issue: "#2414" },
    "output-category": { PROVEN: 0, FALSE: 0, UNPROVEN: 4, MISSING: 0, "HONEST-EMPTY": 0, total: 4, issue: "#2408" },
    action: { PROVEN: 5, FALSE: 0, UNPROVEN: 6, MISSING: 1, "HONEST-EMPTY": 2, total: 14, issue: "#2408" },
    project: { PROVEN: 2, FALSE: 0, UNPROVEN: 8, MISSING: 0, "HONEST-EMPTY": 3, total: 13, issue: "#2408" },
    screen: { PROVEN: 12, FALSE: 0, UNPROVEN: 9, MISSING: 0, "HONEST-EMPTY": 0, total: 21, issue: "#2408" },
    instrument: { PROVEN: 3, FALSE: 0, UNPROVEN: 0, MISSING: 0, "HONEST-EMPTY": 0, total: 3, issue: null },
  },
  // #2495 audit fix: `proven` lists the PROVEN ids; an id in neither list is never PROVEN.
  proven: [{ id: "output:o-2", kind: "output" }],
  rows: [
    // A category claiming PROVEN beyond its sample must render UNPROVEN (the guard in
    // `claimVerdict`); this row exercises that downgrade instead of assuming it.
    { id: "output-cat:1", kind: "output-category", verdict: "PROVEN", reason: "the category's sample is not all proven", issue: "#2408", title: "Case study", category: "Case study", project_id: null, sample: { size: 5, proven: 2 } },
    // #2495 audit fix: no recorded sample — the row must say so, never 0/0.
    { id: "output-cat:2", kind: "output-category", verdict: "UNPROVEN", reason: "no sample recorded", issue: "#2408", title: "Process map", category: "Process map", project_id: null, sample: null },
    { id: "output:o-1", kind: "output", verdict: "FALSE", reason: "the pages it claims are absent", issue: "#2414", title: "Published note", category: "Note", project_id: "p-1", sample: null },
    // #2495 audit fix: the recorded issue closed; the live class unit replaced it, and the trace
    // stays visible.
    { id: "output:o-9", kind: "output", verdict: "UNPROVEN", reason: "re-authored under the live unit", issue: "#2414", recorded_issue: "#2408", issue_overridden: true, title: "Overridden note", category: "Note", project_id: null, sample: null },
    { id: "project:S02", kind: "project", verdict: "UNPROVEN", reason: "no built artefact proves the project", issue: "#2408", title: "Skeleton", category: null, project_id: null, sample: null },
    { id: "screen:outputs", kind: "screen", verdict: "UNPROVEN", reason: "the page reads a fixture", issue: "#2408", title: "Outputs", category: null, project_id: null, sample: null },
  ],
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
          let shown = "";
          try {
            shown = (await page.evaluate(() => (document.querySelector("#main")?.innerText || "").slice(0, 300))).replace(/\s+/g, " ");
          } catch {
            shown = "(page text unreadable)";
          }
          throw new Error(
            `timed out after ${timeout}ms (twice, once after a reload) waiting for ` +
              `${JSON.stringify(text)}; #main=${JSON.stringify(shown)}; pageErrors=${JSON.stringify(errors)}`);
        }
      }
    };
    const sidebar = async () => page.locator("#sidebar").innerText();
    const overflow = async () =>
      page.evaluate(() => document.documentElement.scrollWidth > innerWidth + 1);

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
    await nav("risk");
    check(
      (await content()).includes("No risk rows are published in this snapshot"),
      "the public Risk page is honest without a snapshot",
    );
    await nav("governance");
    check(
      (await content()).includes("No governance or compliance rows are published in this snapshot"),
      "the public Governance page is honest without a snapshot",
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
    // #2495 P2: inject the claims feed into the coverage document and re-render the Validation
    // page. The feed carries only the non-PROVEN rows; every row names its owning issue.
    // @verify=P2.1 — each kind shows its PROVEN, FALSE, UNPROVEN, MISSING and HONEST-EMPTY counts.
    // @verify=P2.2 — every unfinished claim row carries its e-project-link issue anchor.
    // @verify=P2.3 — a category row shows its sample size and never outranks the sample.
    await page.evaluate((claims) => {
      window.CONVEYOR_COVERAGE = Object.assign({}, window.CONVEYOR_COVERAGE || {}, { claims });
    }, claimsFixture);
    await page.locator('#sidebar [data-page="validation"]').first().click();
    await page.waitForTimeout(200);
    // P2.1: each kind shows its PROVEN, FALSE, UNPROVEN, MISSING and HONEST-EMPTY counts.
    const claimGrid = await page.evaluate(() => {
      const grid = {};
      document.querySelectorAll("#validation-claim-record tr[data-kind]").forEach((tr) => {
        const kind = tr.getAttribute("data-kind");
        grid[kind] = {};
        tr.querySelectorAll("td[data-verdict]").forEach((td) => {
          grid[kind][td.getAttribute("data-verdict")] = td.textContent.trim();
        });
      });
      return grid;
    });
    const verdictKeys = ["PROVEN", "FALSE", "UNPROVEN", "MISSING", "HONEST-EMPTY"];
    for (const kind of Object.keys(claimsFixture.counts)) {
      const record = claimsFixture.counts[kind];
      const shown = claimGrid[kind] || {};
      check(
        verdictKeys.every((verdict) => shown[verdict] === String(record[verdict])),
        `P2.1 the ${kind} kind shows its five verdict counts`,
      );
    }
    // P2.2 / P2.3: the Unfinished tab lists every row grouped by issue, each with its link.
    await page
      .locator('[data-v2="tab"][data-key="validation"][data-value="Unfinished"]')
      .first()
      .click();
    await page.waitForTimeout(200);
    const unfinishedAnchors = await page
      .locator("#validation-unfinished tbody a.e-project-link")
      .evaluateAll((links) => links.map((a) => a.getAttribute("href")));
    check(
      unfinishedAnchors.length === claimsFixture.rows.length,
      `P2.2 every unfinished row carries its issue link (${unfinishedAnchors.length} of ${claimsFixture.rows.length})`,
    );
    check(
      unfinishedAnchors.every((href) =>
        /^https:\/\/github\.com\/nonagenticai\/conveyor\/issues\/\d+$/.test(href),
      ),
      "P2.2 every unfinished row's issue link is the conveyor issues URL",
    );
    const unfinishedText = await page.locator("#validation-unfinished").innerText();
    check(
      unfinishedText.includes("sample of 5") && unfinishedText.includes("sample proven 2"),
      "P2.3 the category row shows its sample size and the proven part of it",
    );
    // #2495 audit fix: a null sample says "sample not recorded" and never a fabricated 0/0.
    check(
      unfinishedText.includes("sample not recorded"),
      "P2.3 a category with no recorded sample says sample not recorded",
    );
    check(
      !unfinishedText.includes("sample of 0") && !unfinishedText.includes("sample proven 0"),
      "P2.3 a null sample never renders 0/0",
    );
    const caseVerdict = await page
      .locator("#validation-unfinished tbody tr", { hasText: "Case study" })
      .first()
      .locator("td")
      .nth(2)
      .innerText();
    check(
      caseVerdict.trim() === "UNPROVEN",
      `P2.3 a category claiming PROVEN beyond its sample renders UNPROVEN (got ${caseVerdict.trim()})`,
    );
    const caseRowText = await page
      .locator("#validation-unfinished tbody tr", { hasText: "Case study" })
      .first()
      .innerText();
    check(
      caseRowText.includes("sample of 5") && caseRowText.includes("sample proven 2"),
      "P2.3 the case-study row shows its sample alongside the downgraded verdict",
    );
    // #2495 audit fix: an overridden issue keeps its recorded trace beside the live anchor.
    check(
      unfinishedText.includes("recorded #2408") && unfinishedText.includes("tracked in #2414"),
      "P2.2 an overridden row shows the recorded and the live issue",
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
    // @verify=RISK.5 — the Claude session record is indexed under Evidence by build-docs.py.
    const riskRecord = await page.evaluate(() => {
      const docs = (window.CONVEYOR_DOCUMENTS || {}).documents;
      return (Array.isArray(docs) ? docs : []).find(
        (doc) => doc.source === "docs/evidence/sessions/2026-12-17-risk-management-redesign.md",
      );
    });
    check(
      !!riskRecord && riskRecord.section === "Evidence" && riskRecord.path.endsWith(".html"),
      "the risk-management Claude session record is indexed as Evidence",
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
    // #2495 P3: the Outputs page joins each output's claim by id and shows its verdict. A
    // non-PROVEN output carries the owning issue; an id in `claims.proven` renders PROVEN; an id
    // in neither list says "no claim" and is never upgraded to PROVEN.
    // @verify=P3.1 — an output row shows its verdict and a non-PROVEN row links its owning issue.
    await page.evaluate(
      ({ claims, outputs }) => {
        window.CONVEYOR_COVERAGE = Object.assign({}, window.CONVEYOR_COVERAGE || {}, { claims });
        window.CONVEYOR_OUTPUTS = outputs;
      },
      {
        claims: claimsFixture,
        outputs: {
          schema: "design-outputs/v1",
          generated_at: "2026-11-13T00:00:00Z",
          outputs: [
            { id: "o-1", title: "Published note", project_id: "p-1", project_key: "S02", project_name: "Skeleton", path: "docs/output-o-1.html", updated_at: "2026-11-13T00:00:00Z" },
            { id: "o-2", title: "Proven note", project_id: "p-1", project_key: "S02", project_name: "Skeleton", path: "docs/output-o-2.html", updated_at: "2026-11-13T00:00:00Z" },
            { id: "o-3", title: "Unclaimed note", project_id: "p-1", project_key: "S02", project_name: "Skeleton", path: "docs/output-o-3.html", updated_at: "2026-11-13T00:00:00Z" },
          ],
        },
      },
    );
    await page.locator('#sidebar [data-page="outputs"]').first().click();
    await page.waitForTimeout(200);
    check(
      (await content()).includes("FALSE"),
      "P3.1 the output row shows its ledger verdict",
    );
    check(
      (await page
        .locator(
          '#main a.e-project-link[href="https://github.com/nonagenticai/conveyor/issues/2414"]',
        )
        .count()) >= 1,
      "P3.1 a non-PROVEN output shows its owning issue",
    );
    // #2495 audit fix (a): a PROVEN id from claims.proven renders PROVEN with no issue anchor.
    const provenRow = page.locator("#main tr", { hasText: "Proven note" });
    check(
      (await provenRow.innerText()).includes("PROVEN"),
      "P3.1 a PROVEN output from claims.proven renders PROVEN",
    );
    check(
      (await provenRow.locator('a.e-project-link[href*="/issues/"]').count()) === 0,
      "P3.1 a PROVEN output carries no issue anchor",
    );
    // #2495 audit fix (d): an output in neither list says "no claim", never PROVEN.
    const unclaimedText = await page.locator("#main tr", { hasText: "Unclaimed note" }).innerText();
    check(unclaimedText.includes("no claim"), "P3.1 an unclaimed output says no claim");
    check(!unclaimedText.includes("PROVEN"), "P3.1 an unclaimed output is never PROVEN");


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
      // #2512: each scenario row states the route its `Verify:` maps to and the proof state its
      // DoD row records; a refused route carries its reason.
      routes: [
        { id: "P3.1", route: "harness" },
        { id: "P3.2", route: "refused", reason: "inline code, not a repository artifact" },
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
                { id: "11111111-1111-4111-8111-111111111111", name: "Live programme", status: "active", created_at: "2026-11-12T14:46:02Z" },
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
                  specs: { authored: 2, total: 4 },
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
    // full load (no hash router), so the override rides the navigation query `qa-progress`
    // (reload-stable, and independent of file:// sessionStorage) — sessionStorage remains a
    // fallback — into an init script registered AFTER the fixture's, before v2.js reads it.
    // @verify=qa-override.1
    // The fixture defines CONVEYOR_SNAPSHOT as a getter returning a FRESH object, so a mutation
    // must wrap that getter: the override is applied to each instance just before v2.js reads it.
    await page.addInitScript(() => {
      try {
        const mode =
          new URLSearchParams(location.search).get("qa-progress") ||
          sessionStorage.getItem("qa-progress");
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

    // @verify=PORTFOLIO.1 the public portfolio L1 renders only the dashboard sections.
    // @verify=PORTFOLIO.3 completion is derived from work.progress with exact denominators.
    // @verify=PORTFOLIO.4 an empty or mutated progress level is never 0% or 100%.
    // @verify=PORTFOLIO.5 duration comes from programme dates and observed activity.
    // @verify=PORTFOLIO.6 portfolio-level issues list real blockers with links.
    // action items are prioritised, capped and link to their target.
    // 10a. L1: #2966 — the public portfolio is the focused dashboard (Duration, Completion,
    // Portfolio-level issues, Action items). The delivery timeline Gantt, programme queue,
    // 73-row Projects table, queue/claims, dependency edges, WSJF backlog, cadence, capacity,
    // metering and state-of-build band are not composed on L1; L2/L3/L4 below stay intact.
    await page.setViewportSize({ width: 1440, height: 1060 });
    await nav("portfolio");
    await waitForText("2 / 4 work packages");
    const l1 = await content();
    const l1Panels = await page.evaluate(() =>
      [...document.querySelectorAll('#main [data-pf]')]
        .map((node) => node.getAttribute("data-pf"))
        .filter((key) => ["duration", "completion", "issues", "actions"].includes(key)),
    );
    check(
      l1Panels.join(",") === "duration,completion,issues,actions",
      "PORTFOLIO.1 L1 renders Duration, Completion, Portfolio-level issues and Action items in order",
    );
    const l1Headings = await page.locator("#main .pf-panel h2").allInnerTexts();
    check(
      l1Headings.join("|") === "Duration|Completion|Portfolio-level issues|Action items",
      "PORTFOLIO.1 the four dashboard panels carry their headings: " + JSON.stringify(l1Headings),
    );
    check(
      (await page.locator("#main .gantt").count()) === 0 &&
        (await page.locator("#main .build-state").count()) === 0 &&
        (await page.locator("#main #portfolio-board").count()) === 0 &&
        (await page.locator("#main .std-rail").count()) === 0 &&
        !l1.includes("Delivery timeline · portfolio") &&
        !l1.includes("Programme queue") &&
        !l1.includes("WSJF backlog") &&
        !l1.includes("Metering by project") &&
        !l1.includes("Dependency edges") &&
        !l1Headings.includes("Projects") &&
        !l1Headings.includes("Cadence") &&
        !l1Headings.includes("Capacity"),
      "PORTFOLIO.1 L1 omits the timeline, projects, queue, dependency, WSJF, cadence, capacity, metering and build-state sections",
    );
    // Duration: programme dates and observed activity.
    const l1Duration = await page.locator('#main [data-pf="duration"]').innerText();
    check(l1Duration.includes("12 Nov 2026"), "PORTFOLIO.5 Duration states the programme start date");
    check(l1Duration.includes("20 Nov 2026"), "PORTFOLIO.5 Duration states the snapshot as-of date");
    check(l1Duration.includes("8 days"), "PORTFOLIO.5 Duration states the elapsed days");
    check(
      l1Duration.includes("1 Jun 2026 → 20 Nov 2026 · 172 days"),
      "PORTFOLIO.5 Duration states the observed activity span and its length",
    );
    check(
      l1Duration.includes(
        "6 of 7 projects carry observed activity · 1 without (1 closed)",
      ),
      "PORTFOLIO.5 Duration states activity coverage with the without-status counts",
    );
    check(
      (await page.locator('#main [data-pf="duration"] [data-pf-tranche]').count()) === 3,
      "PORTFOLIO.5 Duration draws the compact per-tranche table (T1, T2, Unassigned)",
    );
    // Completion: derived work.progress with denominators, from the live read model.
    const completionText = await page.locator('#main [data-pf="completion"] [data-pf-field="completion-headline"]').innerText();
    check(
      completionText.trim() === "2 / 4 work packages · 50%",
      "PORTFOLIO.3 Completion headline reads the derived total and rounded percentage: " + completionText,
    );
    const l1Completion = await page.locator('#main [data-pf="completion"]').innerText();
    check(
      l1Completion.includes("2/3 scenarios evidenced") &&
        l1Completion.includes("2/4 specs authored") &&
        l1Completion.includes("1 unproven"),
      "PORTFOLIO.3 Completion states the scenario, spec and unproven sub-line",
    );
    check(
      l1Completion.includes("The snapshot declares 1 WBS work packages; 4 are linked to cards") &&
        l1Completion.includes("4 of 7 projects carry no work package"),
      "PORTFOLIO.3 Completion names the WBS and card linkage counts",
    );
    const closureMeasure = await page.locator('#main [data-pf-measure="closure"]').innerText();
    const issueMeasure = await page.locator('#main [data-pf-measure="issues"]').innerText();
    const trancheMeasure = await page.locator('#main [data-pf-measure="tranches"]').innerText();
    const standardsMeasure = await page.locator('#main [data-pf-measure="standards"]').innerText();
    const benefitsMeasure = await page.locator('#main [data-pf-measure="benefits"]').innerText();
    check(closureMeasure.includes("4 / 7 · 57%"), "PORTFOLIO.3 project closure carries closed/delivery-scope and percent");
    check(
      issueMeasure.includes("1 / 2 closed · 50%") &&
        issueMeasure.includes("1 open: 0 claimed, 0 ready, 0 blocked, 0 needs-human, 0 not-ready, 1 no status"),
      "PORTFOLIO.3 issue closure carries closed/total and the open status breakdown",
    );
    check(
      trancheMeasure.includes("1 / 2 declared closed") &&
        trancheMeasure.includes("1 active project inside declared-closed tranches"),
      "PORTFOLIO.3 tranche state carries declared-closed/total and active projects inside closed tranches",
    );
    check(
      /Required-due \d[\d,]*\/\d[\d,]* evidenced/.test(standardsMeasure) &&
        /Whole record \d[\d,]*\/\d[\d,]* evidenced/.test(standardsMeasure),
      "PORTFOLIO.3 standards evidenced carries required-due and whole-record denominators",
    );
    check(benefitsMeasure.includes("benefits not published"), "PORTFOLIO.3 an absent benefits source says so, never 0%");
    // Issues panel groups (all six present, honest empty states).
    const l1Issues = await page.locator('#main [data-pf="issues"]').innerText();
    check(
      (await page.locator('#main [data-pf="issues"] [data-pf-group]').count()) === 6,
      "PORTFOLIO.6 the issues panel carries all six groups",
    );
    check(
      l1Issues.includes("No open blocked or needs-human issue.") &&
        l1Issues.includes("No declared outputs or closure debt."),
      "PORTFOLIO.6 absent groups render honest empty states",
    );
    // Queue unavailable on file:// (no registry queue) is named, never invented.
    const l1Actions = await page.locator('#main [data-pf="actions"]').innerText();
    check(
      l1Actions.includes("The queue is unavailable; no state is invented."),
      "PORTFOLIO.7 queue unavailable is named, never invented",
    );
    check(
      (await page.locator('#main [data-pf="actions"] tbody tr[data-pf-action]').count()) <= 12,
      "PORTFOLIO.7 Action items lists at most 12 rows",
    );

    // #1129: the L1 completion reads the snapshot's derived portfolio entry; a mutation in the
    // read model moves the displayed total, and an empty level says "no work packages" with no
    // percentage, never 0% or 100%.
    await nav("portfolio", "?qa-progress=mutated");
    await waitForText("3 / 5 work packages · 60%");
    const l1Mutated = await content();
    check(
      (await page.locator('#main [data-pf="completion"] [data-pf-field="completion-headline"]').innerText()).trim() ===
        "3 / 5 work packages · 60%",
      "PORTFOLIO.4 a change in the derived counts reaches the L1 headline (3 / 5 · 60%)",
    );
    check(l1Mutated.includes("3 / 5 work packages · 60%"), "PORTFOLIO.4 the mutated headline is rendered");
    await nav("portfolio", "?qa-progress=empty");
    await waitForText("no work packages");
    const l1Empty = await content();
    const emptyHeadline = (
      await page.locator('#main [data-pf="completion"] [data-pf-field="completion-headline"]').innerText()
    ).trim();
    check(emptyHeadline === "no work packages", "PORTFOLIO.4 an empty portfolio headline is 'no work packages'");
    check(
      !l1Empty.includes("%") &&
        !(await page.locator('#main [data-pf="completion"]').innerText()).includes("%"),
      "PORTFOLIO.4 an empty progress level renders no percentage anywhere on L1",
    );
    await nav("portfolio");
    await waitForText("2 / 4 work packages");

    // 10a-2. #2966 live-baseline fixture: the numbers measured on the live snapshot
    // (73 projects, 0/8 work packages, 1,291 issues, 17 tranches, 222 missing outputs,
    // 5 rework packages, 4/13 benefits, 2,286 standards artefacts) drive every panel.
    {
      const baselineContext = await browser.newContext({ viewport: { width: 1440, height: 1060 } });
      try {
        const baselinePage = await baselineContext.newPage();
        const baselineErrors = [];
        baselinePage.on("pageerror", (e) => baselineErrors.push(e.message));
        await baselinePage.route("**/data/snapshot.js", (route) =>
          route.fulfill({ status: 200, contentType: "application/javascript", body: "" }),
        );
        await baselinePage.route("**/data/standards.js", (route) =>
          route.fulfill({ status: 200, contentType: "application/javascript", body: "" }),
        );
        await baselinePage.route("**/docs/outputs.js", (route) =>
          route.fulfill({ status: 200, contentType: "application/javascript", body: "" }),
        );
        const uuid = (n) => `00000000-0000-4000-8000-${String(n).padStart(12, "0")}`;
        const PROJECT_ID = (i) => uuid(i + 1);
        const statuses = [
          ...Array(57).fill("active"),
          ...Array(11).fill("closed"),
          ...Array(2).fill("paused"),
          ...Array(2).fill("draft"),
          "archived",
        ];
        const projects = statuses.map((status, i) => {
          let tranche;
          if (status === "active") tranche = i < 47 ? i % 15 : 15;
          else if (status === "closed") tranche = i - 57; // closed in T0..T10
          else if (status === "paused") tranche = 15;
          else if (status === "draft") tranche = 16;
          else tranche = 0;
          return {
            id: PROJECT_ID(i),
            key: `J${String(i + 1).padStart(2, "0")}`,
            name: `Baseline project ${i + 1}`,
            programme_id: "11111111-1111-4111-8111-111111111111",
            status,
            meta:
              i === 57
                ? { tranche, issues: [], depends_on: [], closure_outputs: ["closure-review"], expected_outputs: [] }
                : { tranche, issues: [], depends_on: [] },
          };
        });
        // 58 projects with observed activity: 46 active, 9 closed, 1 paused, 1 draft, 1 archived;
        // 15 without: 11 active, 2 closed, 1 paused, 1 draft.
        const activityProjects = [];
        for (let i = 0; i < 46; i += 1) activityProjects.push(i);
        for (let i = 57; i < 66; i += 1) activityProjects.push(i);
        activityProjects.push(68, 70, 72); // paused, draft, archived
        const projectActivity = activityProjects.map((index, position) => ({
          project_id: PROJECT_ID(index),
          started_at:
            position === 0
              ? "2026-11-13T07:55:11Z"
              : "2026-11-14T09:00:00Z",
          last_activity_at:
            position === activityProjects.length - 1
              ? "2026-12-15T18:31:33Z"
              : "2026-12-10T12:00:00Z",
        }));
        const projectProgress = {};
        projects.forEach((project, i) => {
          const totals = [3, 2, 1, 1, 1];
          projectProgress[project.id] =
            i < 5
              ? {
                  done: 0,
                  total: totals[i],
                  state: "in_progress",
                  execution: { queued: 0, running: 0, succeeded: 0, failed: 0, cancelled: 0 },
                  scenarios: { evidenced: 0, total: 0 },
                  specs: { authored: 0, total: 0 },
                  unproven: 0,
                  inconsistent: 0,
                }
              : {
                  done: 0,
                  total: 0,
                  state: "empty",
                  execution: { queued: 0, running: 0, succeeded: 0, failed: 0, cancelled: 0 },
                  scenarios: { evidenced: 0, total: 0 },
                  specs: { authored: 0, total: 0 },
                  unproven: 0,
                  inconsistent: 0,
                };
        });
        const tranches = Array.from({ length: 17 }, (_, number) => ({
          id: uuid(1000 + number),
          programme_id: "11111111-1111-4111-8111-111111111111",
          number,
          name: `Tranche ${number}`,
          state: number < 15 ? "closed" : number === 15 ? "authorised" : "planned",
        }));
        const trancheReconciliation = Array.from({ length: 17 }, (_, number) => ({
          number,
          declared_state: number < 15 ? "closed" : number === 15 ? "authorised" : "planned",
          authorised: number !== 16,
          review: number !== 15 && number !== 16 ? { decision: "continue" } : null,
          projects: { total: 0, active: 0, closed: 0, archived: 0 },
          flags: number === 15 || number === 16 ? ["review_missing"] : [],
        }));
        const wbsNodes = Array.from({ length: 26 }, (_, i) => ({
          id: uuid(2000 + i),
          project_id: PROJECT_ID(i < 5 ? 0 : 5),
          kind: "work_package",
          title: `WBS package ${i + 1}`,
          status: "open",
          card_id: i < 8 ? uuid(3000 + i) : null,
        }));
        const benefitProfiles = Array.from({ length: 13 }, (_, i) => ({
          id: uuid(4000 + i),
          reference: `BEN-${i + 1}`,
          status: "tracking",
        }));
        const benefitRealisation = Array.from({ length: 13 }, (_, i) => ({
          reference: `BEN-${i + 1}`,
          state: i < 4 ? "realised" : "unbaselined",
        }));
        const registerProjects = projects.map((project, i) => ({
          id: project.id,
          key: project.key,
          name: project.name,
          status: project.status,
          class: i < 68 ? "delivery" : null,
          missing: {
            now: i < 39 ? Array.from({ length: 5 }, (_, n) => `now-${n + 1}`) : [],
            closure:
              i < 26 ? ["closure-review"] : i === 57 ? ["closure-review"] : [],
          },
        }));
        // Adjust the two closure sets so totals are 195 now and 27 closure across 27 rows:
        // rows 0..26 carry closure (27 rows total incl. closed project J58), rows 0..38 carry 195 now.
        const register = {
          schema: "conveyor-output-register/v1",
          standard_version: 4,
          projects: registerProjects,
          classes: [{ name: "delivery", declared: 1, projects: projects.slice(0, 68).map((p) => p.key) }],
          drift: [{ project: "J58", field: "closure_outputs", recorded: ["closure-review"], class: ["closure-review"] }],
          totals: {
            projects: 73,
            projects_without_class: 5,
            declared: 1151,
            documents: 2206,
            evidenced: 1322,
            missing: 222,
          },
        };
        const rework = {
          schema: "conveyor-rework/v1",
          summary: { open: 5, packages: 5 },
          packages: Array.from({ length: 5 }, (_, i) => ({
            key: `p2-rule-${i + 1}:J${i + 1}`,
            standard: "MSP",
            rule: `p2_rule_${i + 1}`,
            severity: "P2",
            status: "open",
            title: `P2 rework package ${i + 1}`,
          })),
        };
        const openIssues = [];
        const closedIssues = [];
        for (let n = 1; n <= 90; n += 1) {
          const labels = [{ name: "unit" }];
          if (n >= 1 && n <= 4) labels.push({ name: "status:blocked" });
          if (n >= 5 && n <= 9) labels.push({ name: "status:needs-human" });
          if (n >= 5 && n <= 7) labels.push({ name: "status:claimed" });
          if (n >= 10 && n <= 35) labels.push({ name: "status:ready" });
          if ((n >= 36 && n <= 69) && !(n >= 5 && n <= 7)) labels.push({ name: "status:claimed" });
          if (n >= 70 && n <= 72) labels.push({ name: "status:not-ready" });
          openIssues.push({
            number: n,
            title:
              n <= 4
                ? `Baseline blocked issue ${n}`
                : n <= 9
                  ? `Baseline owner decision ${n}`
                  : n <= 35
                    ? `Baseline ready unit ${n}`
                    : `Baseline open issue ${n}`,
            state: "OPEN",
            url: `https://github.com/nonagenticai/conveyor/issues/${n}`,
            updatedAt: "2026-12-10T00:00:00Z",
            labels,
          });
        }
        for (let n = 91; n <= 1291; n += 1) {
          closedIssues.push({
            number: n,
            title: `Baseline closed unit ${n}`,
            state: "CLOSED",
            url: `https://github.com/nonagenticai/conveyor/issues/${n}`,
            updatedAt: "2026-12-01T00:00:00Z",
            labels: [{ name: "unit" }, { name: "status:claimed" }],
          });
        }
        const issueRegistry = {
          schema: "issue-registry/v1",
          provenance: {
            tenant: "nonagentic",
            source: "github:nonagenticai/conveyor",
            generated_at: "2026-12-14T13:28:32Z",
          },
          issues: [...openIssues, ...closedIssues],
        };
        const artefacts = Array.from({ length: 2286 }, (_, i) => ({
          id: `std-${i + 1}`,
          standard: "MSP",
          category: `cat-${i + 1}`,
          status: i < 2248 ? "evidenced" : i < 2260 ? "partial" : "absent",
          mandatory: true,
          due_state: "due",
          subject: { title: `Artefact ${i + 1}` },
        }));
        const fixture = {
          snapshot: {
            schema: "design-snapshot/v1",
            tenant: "nonagentic",
            generated_at: "2026-12-16T22:26:36Z",
            git_sha: "3ec84052" + "a".repeat(32),
            deployed_at: "2026-12-17T05:39:29Z",
            payload_sha256: "f".repeat(64),
            feedback_url: "https://github.com/nonagenticai/conveyor/discussions",
            programme: {
              programme: [
                {
                  id: "11111111-1111-4111-8111-111111111111",
                  name: "conveyor buildout",
                  status: "active",
                  created_at: "2026-11-12T14:46:02Z",
                },
              ],
              projects,
              issue_registry: issueRegistry,
            },
            work: {
              progress: {
                portfolio: {
                  done: 0,
                  total: 8,
                  state: "in_progress",
                  execution: { queued: 0, running: 0, succeeded: 17, failed: 1, cancelled: 2 },
                  scenarios: { evidenced: 0, total: 18 },
                  specs: { authored: 8, total: 8 },
                  unproven: 0,
                  inconsistent: 0,
                },
                programme: {},
                tranche: {},
                project: projectProgress,
                card: {},
              },
              boards: [],
              lists: [],
              cards: [],
              project_activity: projectActivity,
            },
            msp: {
              tranches,
              tranche_reconciliation: trancheReconciliation,
              wbs_nodes: wbsNodes,
              benefit_profiles: benefitProfiles,
              benefit_realisation: benefitRealisation,
              tranche_reviews: [],
            },
            programme_health: {
              tranches: trancheReconciliation,
              benefits: { profiles: 13, transitions: 13, realised: 4 },
            },
            rework,
            register,
          },
          standards: {
            schema: "design-standards/v1",
            generated_at: "2026-12-16T22:26:36Z",
            git_sha: "3ec84052" + "a".repeat(32),
            summary: {
              artefacts: 2286,
              evidenced: 2248,
              partial: 12,
              absent: 26,
              mandatory: 2286,
              required_due: 2286,
              required_evidenced: 2248,
              required_partial: 12,
              required_absent: 26,
              standard_version: 4,
              scope_through_tranche: 8,
            },
            artefacts,
          },
          outputs: { schema: "design-outputs/v1", outputs: [] },
        };
        await baselinePage.addInitScript((data) => {
          window.CONVEYOR_QA_NO_SNAPSHOT = false;
          Object.defineProperty(window, "CONVEYOR_SNAPSHOT", {
            configurable: true,
            set() {},
            get() {
              return data.snapshot;
            },
          });
          Object.defineProperty(window, "CONVEYOR_STANDARDS", {
            configurable: true,
            set() {},
            get() {
              return data.standards;
            },
          });
          Object.defineProperty(window, "CONVEYOR_OUTPUTS", {
            configurable: true,
            set() {},
            get() {
              return data.outputs;
            },
          });
        }, fixture);
        await baselinePage.goto(`${base}?__nav=baseline#portfolio`);
        await baselinePage.waitForSelector("h1");
        await baselinePage.waitForFunction(() =>
          (document.querySelector('#main [data-pf="completion"]')?.innerText || "").includes(
            "0 / 8 work packages · 0%",
          ),
        );
        const bText = await baselinePage.locator("#main").innerText();
        const bDuration = await baselinePage.locator('#main [data-pf="duration"]').innerText();
        check(
          bDuration.includes("12 Nov 2026") &&
            bDuration.includes("16 Dec 2026") &&
            bDuration.includes("34 days") &&
            bDuration.includes("13 Nov 2026 → 15 Dec 2026 · 32 days") &&
            bDuration.includes(
              "58 of 73 projects carry observed activity · 15 without (11 active, 2 closed, 1 paused, 1 draft)",
            ),
          "PORTFOLIO.5 live-baseline Duration: 34 days elapsed, 58/73 coverage with buckets",
        );
        check(
          (await baselinePage.locator('#main [data-pf="duration"] [data-pf-tranche]').count()) === 17,
          "PORTFOLIO.5 live-baseline Duration draws 17 tranche rows",
        );
        check(
          (
            await baselinePage
              .locator('#main [data-pf="completion"] [data-pf-field="completion-headline"]')
              .innerText()
          ).trim() === "0 / 8 work packages · 0%",
          "PORTFOLIO.3 live-baseline Completion headline reads 0 / 8 work packages · 0%",
        );
        const bCompletion = await baselinePage.locator('#main [data-pf="completion"]').innerText();
        check(
          bCompletion.includes("0/18 scenarios evidenced") &&
            bCompletion.includes("8/8 specs authored") &&
            bCompletion.includes("8 declared work packages are 0% evidenced.") &&
            bCompletion.includes(
              "The snapshot declares 26 WBS work packages; 8 are linked to cards in the derived progress model, and 68 of 73 projects carry no work package.",
            ),
          "PORTFOLIO.3 live-baseline Completion states scenarios/specs and the WBS/card linkage sentence",
        );
        check(
          (await baselinePage.locator('#main [data-pf-measure="closure"]').innerText()).includes(
            "11 / 70 · 16%",
          ),
          "PORTFOLIO.3 live-baseline project closure is 11 / 70 · 16%",
        );
        const bIssuesMeasure = await baselinePage
          .locator('#main [data-pf-measure="issues"]')
          .innerText();
        check(
          bIssuesMeasure.includes("1,201 / 1,291 closed · 93%") &&
            bIssuesMeasure.includes(
              "90 open: 37 claimed, 26 ready, 4 blocked, 5 needs-human, 3 not-ready, 18 no status",
            ),
          "PORTFOLIO.3 live-baseline issue closure is 1,201 / 1,291 · 93% with the open breakdown",
        );
        const bTrancheMeasure = await baselinePage
          .locator('#main [data-pf-measure="tranches"]')
          .innerText();
        check(
          bTrancheMeasure.includes("15 / 17 declared closed") &&
            bTrancheMeasure.includes("47 active projects inside declared-closed tranches") &&
            bTrancheMeasure.includes("T15") &&
            bTrancheMeasure.includes("T16"),
          "PORTFOLIO.3 live-baseline tranche state is 15 / 17 with 47 active inside and T15/T16 flags",
        );
        const bStandardsMeasure = await baselinePage
          .locator('#main [data-pf-measure="standards"]')
          .innerText();
        check(
          bStandardsMeasure.includes("2,248/2,286 evidenced (12 partial, 26 absent)"),
          "PORTFOLIO.3 live-baseline standards evidenced is 2,248/2,286 with partial/absent",
        );
        check(
          (await baselinePage.locator('#main [data-pf-measure="benefits"]').innerText()).includes(
            "4 / 13 realised · 31%",
          ),
          "PORTFOLIO.3 live-baseline benefits realised is 4 / 13 · 31%",
        );
        const bIssues = await baselinePage.locator('#main [data-pf="issues"]').innerText();
        check(
          (await baselinePage.locator('#main [data-pf-group="blockers"] tr[data-pf-issue]').count()) === 9 &&
            bIssues.includes("4 blocked · 5 needs-human"),
          "PORTFOLIO.6 live-baseline blockers group lists the 4 blocked and 5 needs-human issues",
        );
        const firstBlockerHref = await baselinePage
          .locator('#main [data-pf-group="blockers"] tr[data-pf-issue] a')
          .first()
          .getAttribute("href");
        check(
          /^https:\/\/github\.com\/nonagenticai\/conveyor\/issues\/\d+$/.test(firstBlockerHref || ""),
          "PORTFOLIO.6 each blocker links its issue",
        );
        check(
          bIssues.includes("5 open rework package") && bIssues.includes("p2-rule-1"),
          "PORTFOLIO.6 live-baseline rework group counts 5 open packages and links one to a standards filter",
        );
        check(
          bIssues.includes("222 missing declared outputs (195 now + 27 closure)") &&
            bIssues.includes("5 projects without a class") &&
            bIssues.includes("1 drift row") &&
            bIssues.includes("0 outputs due · 1 closure output owed") &&
            bIssues.includes("missing: closure-review"),
          "PORTFOLIO.6 live-baseline outputs group states 222 missing (195+27), class-null, drift and closure debt",
        );
        const stdLinks = await baselinePage.evaluate(() =>
          [...document.querySelectorAll('#main [data-pf-group="standards"] a')].map((a) =>
            a.getAttribute("href"),
          ),
        );
        check(
          bIssues.includes("12 partial") &&
            bIssues.includes("26 absent") &&
            stdLinks.includes("#standards/all/partial/all/all") &&
            stdLinks.includes("#standards/all/absent/scheduled/all"),
          "PORTFOLIO.6 live-baseline standards gaps carry the partial/absent counts and filter links",
        );
        check(
          bIssues.includes("T15") &&
            bIssues.includes("T16") &&
            bIssues.includes("review_missing") &&
            bIssues.includes("47 active projects inside declared-closed tranches") &&
            bIssues.includes("18 unlinked WBS work packages (26 declared, 8 linked to cards)") &&
            bIssues.includes("STALE"),
          "PORTFOLIO.6 live-baseline integrity group names the tranche flags, active-in-closed, unlinked WBS and stale snapshot",
        );
        const actionRows = await baselinePage.locator('#main [data-pf="actions"] tbody tr[data-pf-action]');
        const actionCount = await actionRows.count();
        const actionTiers = await baselinePage.evaluate(() =>
          [...document.querySelectorAll('#main [data-pf="actions"] tbody tr[data-pf-action]')].map(
            (row) => Number(row.getAttribute("data-pf-action-tier")),
          ),
        );
        const actionText = await baselinePage.locator('#main [data-pf="actions"]').innerText();
        check(
          actionCount === 12,
          "PORTFOLIO.7 live-baseline Action items caps the table at 12 rows",
        );
        check(
          actionTiers.every((tier, i) => i === 0 || actionTiers[i - 1] <= tier) &&
            actionTiers.slice(0, 9).every((tier) => tier === 1) &&
            actionTiers[9] === 3 &&
            actionTiers[10] === 4,
          "PORTFOLIO.7 Action items are ordered blocked/needs-human first, then closure debt, rework and reviews: " +
            JSON.stringify(actionTiers),
        );
        check(
          actionText.includes("Decide / unblock") &&
            actionText.includes("publish closure outputs") &&
            actionText.includes("close the rework package") &&
            actionText.includes("top 12 shown") &&
            actionText.includes("The queue is unavailable; no state is invented."),
          "PORTFOLIO.7 Action items carry next actions, the total candidate badge and the queue-unavailable note",
        );
        const bActionLinks = await baselinePage.evaluate(() =>
          [...document.querySelectorAll('#main [data-pf="actions"] tbody tr[data-pf-action] a')].map(
            (a) => a.getAttribute("href") || "",
          ),
        );
        check(
          bActionLinks.some((href) => /^https:\/\/github\.com\/nonagenticai\/conveyor\/issues\//.test(href)) &&
            bActionLinks.some((href) => href.startsWith("#projects/")) &&
            bActionLinks.some((href) => href.startsWith("#standards/")),
          "PORTFOLIO.7 Action items link issues, projects and standards filters",
        );
        check(baselineErrors.length === 0, "no browser runtime errors on the live-baseline fixture: " + baselineErrors.join(" | "));
      } finally {
        await baselineContext.close();
      }
    }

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
      (await page.locator('#main [data-pf="duration"]').count()) === 1 &&
        badProgramme.includes("No programme") &&
        badProgramme.includes("showing the portfolio dashboard"),
      "an unknown programme id falls back to the portfolio dashboard by name",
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
      navSeq += 1;
      await page.goto(`${base}?__nav=${navSeq}#delivery/${number}`);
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
    // #2512 AROUTE.12: the routed row carries its route and its DoD-recorded proof state; a
    // refused row carries the refusal and is unprovable, never "open".
    check(detailPage.includes("route harness"), "the scenario row states its proof route");
    check(detailPage.includes("proof evidenced"), "an evidenced scenario states its proof state");
    check(detailPage.includes("route refused"), "a refused route is rendered as refused");
    check(
      detailPage.includes("proof unprovable") &&
        detailPage.includes("inline code, not a repository artifact"),
      "a refused route states its reason and reads unprovable",
    );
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
    const routed = DETAIL_READINESS.routes.filter(
      (row) => row.route && row.route !== "refused",
    ).length;
    check(
      (await readinessLink.first().textContent()) ===
        `story · ${DETAIL_READINESS.scenarios.length} scenarios · ${investMet}/6 INVEST · ${dodEvidenced}/${DETAIL_READINESS.dod.length} evidenced · ${routed}/${DETAIL_READINESS.routes.length} routed`,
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
