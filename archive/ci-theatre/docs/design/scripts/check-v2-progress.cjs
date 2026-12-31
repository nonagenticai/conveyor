// #2841: the programme progress surfaces — the P0 definition set with working output links,
// readable benefit profiles and measured realisation, truthful tranche states/reconciliation and
// the Progress tab (programme health, provenance, documentation links) in public snapshot,
// signed-in and design-study modes; plus the public output/dossier/project/dependency links.
//
// Run: node docs/design/scripts/check-v2-progress.cjs
"use strict";

const { chromium } = require("playwright-core");
const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const os = require("node:os");
const { pathToFileURL } = require("node:url");

const base = pathToFileURL(path.resolve(__dirname, "../studio.html")).href;
const shot = (name) => path.join(process.env.CONVEYOR_QA_OUTPUT || os.tmpdir(), name);
const dataDir = path.resolve(__dirname, "../data");
const docsDir = path.resolve(__dirname, "../docs");
for (const name of ["programme.json", "msp.json", "artefacts.json"]) {
  if (!fs.existsSync(path.join(dataDir, name))) {
    console.error(
      `check-v2-progress: docs/design/data/${name} is missing — run scripts/ci/fetch-design-pack.sh first`,
    );
    process.exit(2);
  }
}
const readJson = (name) => JSON.parse(fs.readFileSync(path.join(dataDir, name), "utf8"));

const programme = readJson("programme.json");
const mspData = readJson("msp.json");
const artefacts = readJson("artefacts.json");
const coverage = readJson("coverage.json");
const seedTotal =
  coverage.summary.projects.seed_total != null
    ? coverage.summary.projects.seed_total
    : coverage.summary.projects.total;
const outputsPath = path.join(docsDir, "outputs.js");
const outputsData = fs.existsSync(outputsPath)
  ? JSON.parse(
      fs.readFileSync(outputsPath, "utf8")
        .slice(fs.readFileSync(outputsPath, "utf8").indexOf("{"), fs.readFileSync(outputsPath, "utf8").lastIndexOf("}") + 1),
    )
  : { outputs: artefacts.documents };
const outputsCount = outputsData.outputs.length;
const archInstanceCount = artefacts.documents.filter((d) => d.category === "architecture-artifact-instance").length;
const snapRaw = fs.readFileSync(path.join(dataDir, "snapshot.js"), "utf8");
const snapshotData = JSON.parse(snapRaw.slice(snapRaw.indexOf("{"), snapRaw.lastIndexOf("}") + 1));
const truthLedgerRaw = fs.readFileSync(path.join(__dirname, "../programme-truth.js"), "utf8");
const truthLedger = JSON.parse(
  truthLedgerRaw.slice(truthLedgerRaw.indexOf("{"), truthLedgerRaw.lastIndexOf("}") + 1),
);
const truthLedgerMatches = truthLedger.snapshot_git_sha === snapshotData.git_sha;
const provenance = snapshotData.programme_health.provenance;
const trancheStates = mspData.tranches.reduce((acc, t) => {
  acc[t.state] = (acc[t.state] || 0) + 1;
  return acc;
}, {});
const FMT = (n) => Number(n).toLocaleString("en-US");
const outputsHaveProvenanceCommit = (outputsData.outputs || []).some(
  (row) => row && row.provenance && Object.prototype.hasOwnProperty.call(row.provenance, "commit"),
);
const outputsWithCommit = (outputsData.outputs || []).filter(
  (row) => row && row.provenance && String(row.provenance.commit || "").trim(),
).length;
const expectedProvenanceToken = outputsHaveProvenanceCommit
  ? `${FMT(outputsWithCommit)} of ${FMT(outputsCount)} outputs carry provenance.commit`
  : `${provenance.with_source_commit} of ${FMT(provenance.documents)} outputs carry a source commit`;
const expectedUnrecordedToken = outputsHaveProvenanceCommit
  ? `${FMT(outputsCount - outputsWithCommit)} unrecorded`
  : `${FMT(provenance.unrecorded)} unrecorded`;
const tranche0Recon = (mspData.tranche_reconciliation || []).find((row) => row.number === 0) || {};
const tranche0Projects = tranche0Recon.projects || {};
const tranche0Counts = `${tranche0Projects.total ?? 0} total · active ${tranche0Projects.active ?? 0} · paused ${tranche0Projects.paused ?? 0} · closed ${tranche0Projects.closed ?? 0}`;
const p0 = programme.projects.find((p) => p.key === "P0");
const p0Docs = artefacts.documents.filter((doc) => doc.project_id === p0.id);

const EXPECTED_DOC_LINKS = [
  "docs/plans/PROGRAMME-PROGRESS.html",
  "docs/plans/P0-programme-definition.html",
  "docs/plans/CAPABILITY-PROGRAMME-DOSSIER.html",
  "docs/plans/benefits/BENEFITS-STRATEGY.html",
  "docs/plans/benefits/REALIZATION-PLAN.html",
  "docs/design/Program_Architecture_and_Benefits_Realization.html",
  "docs/plans/architecture/current-state.html",
  "docs/plans/architecture/future-state.html",
  "docs/plans/architecture/capability-model.html",
  "docs/plans/architecture/plateau-plan.html",
  "docs/plans/architecture/service-catalogue.html",
  "docs/plans/architecture/resource-gap-analysis.html",
  "docs/plans/architecture/programme-architecture.html",
  "docs/plans/architecture/state-by-tranche.html",
];

const OUTPUT_LINK = /^docs\/output-[A-Za-z0-9_-]+\.html$/;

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
  let failure = null;
  try {
    const newPage = async (viewport = { width: 1440, height: 1060 }) => {
      const page = await browser.newPage({ viewport });
      const errors = [];
      const failed = [];
      const external = [];
      page.on("pageerror", (e) => errors.push(e.message));
      page.on("requestfailed", (r) => {
        if (r.failure()?.errorText === "net::ERR_ABORTED") return;
        try {
          const pathname = new URL(r.url()).pathname;
          if (
            pathname.endsWith("/data/standards.js") ||
            pathname.endsWith("/data/standards.json") ||
            pathname.endsWith("/data/output-standard.js") ||
            pathname.endsWith("/data/rework.js") ||
            pathname.endsWith("/data/assessment.json") ||
            pathname.endsWith("/data/manifest.json") ||
            pathname.endsWith("/docs/documents.js")
          ) {
            return;
          }
        } catch {
          // fall through to the failure list
        }
        failed.push(r.url() + ": " + r.failure()?.errorText);
      });
      page.on("request", (r) => {
        if (!/^(file:|data:|blob:)/.test(r.url())) external.push(r.url());
      });
      return { page, errors, failed, external };
    };
    const check = (value, label) => {
      assert(value, label);
      count++;
      console.log("PASS " + label);
    };
    const nav = async (page, name, query = "") => {
      await page.goto(`${base}${query}#${name}`);
      await page.reload();
      await page.waitForSelector("h1");
    };
    const content = async (page) => page.locator("#main").innerText();
    const waitForText = async (page, text, timeout = 45000) => {
      const seen = () =>
        page.waitForFunction(
          (t) => (document.querySelector("#main")?.innerText || "").includes(t),
          text,
          { timeout },
        );
      try {
        await seen();
      } catch {
        await page.reload();
        await page.waitForSelector("h1");
        try {
          await seen();
        } catch {
          throw new Error(
            `timed out after ${timeout}ms (twice, once after a reload) waiting for ${JSON.stringify(text)}`,
          );
        }
      }
    };
    const clickTab = async (page, value) => {
      await page.locator(`[data-v2="tab"][data-value="${value}"]`).first().click();
      await page.waitForTimeout(120);
    };
    const overflow = async (page) =>
      page.evaluate(() => document.documentElement.scrollWidth > innerWidth + 1);

    /* -------------------------------------------------- public snapshot mode */
    const snap = await newPage();
    const page = snap.page;

    // 1. Definition set: P0 definition documents only, grouped, linked, counted, no Public column.
    await nav(page, "programme");
    await waitForText(page, "Definition set");
    const defText = await content(page);
    check(defText.includes("Definition set"), "the definition set renders on the published snapshot");
    check(!defText.includes("[object Object]"), "the definition set renders no [object Object]");
    const defState = await page.evaluate(() => {
      const rows = [...document.querySelectorAll('[data-progress="definition-row"]')];
      const groups = [...document.querySelectorAll('[data-progress="definition-group"]')];
      const links = [...document.querySelectorAll('[data-progress="definition-doc"]')];
      const count = document.querySelector('[data-progress="definition-count"]')?.textContent || "";
      const headers = [...document.querySelectorAll("#main .e-table th")].map((th) =>
        th.textContent.trim(),
      );
      return {
        rows: rows.length,
        groups: groups.map((g) => g.getAttribute("data-category")),
        links: links.map((a) => a.getAttribute("href")),
        count,
        headers,
        rowCategories: rows.map((r) => r.getAttribute("data-category")),
      };
    });
    check(defState.rows > 0, "the definition set lists definition documents");
    check(
      defState.rows < artefacts.documents.length,
      `the definition set is filtered (${defState.rows} of ${artefacts.documents.length} documents)`,
    );
    check(
      defState.rows < p0Docs.length,
      `the definition set excludes non-definition P0 artefacts (${defState.rows} of ${p0Docs.length} P0 documents)`,
    );
    check(
      new Set(defState.groups).size > 10 && defState.groups.length > 0,
      `the definition set groups rows by category (${new Set(defState.groups).size} categories)`,
    );
    const countMatch = defState.count.match(
      /^showing (\d+) definition documents of (\d+) P0 documents$/,
    );
    check(Boolean(countMatch), `the definition set states its shown-of-total count: ${JSON.stringify(defState.count)}`);
    check(
      Number(countMatch[1]) === defState.rows && Number(countMatch[2]) > Number(countMatch[1]),
      `the definition count matches the rendered rows (${countMatch[1]} definition documents of ${countMatch[2]} P0 documents)`,
    );
    check(
      !defState.rowCategories.some((category) =>
        ["pi-plan", "pi-objectives", "system-demo", "inspect-adapt", "tranche-summary", "waiver"].includes(category),
      ),
      "the definition set excludes PI plans/objectives, demos, inspect-adapt, tranche summaries and waivers",
    );
    const dossier = fs.readFileSync(
      path.resolve(__dirname, "../../plans/PROGRAMME-PROGRESS.md"),
      "utf8",
    );
    const dossierSection = dossier.split("## 2. Definition set map")[1].split("## 3.")[0];
    const dossierRows = (dossierSection.match(/^\| `/gm) || []).length;
    check(
      defState.rows === dossierRows && Number(countMatch[2]) === p0Docs.length,
      `the definition set matches the dossier definition map (${defState.rows} rows, ${countMatch[2]} P0 documents)`,
    );
    check(
      defState.links.length === defState.rows &&
        defState.links.every((href) => OUTPUT_LINK.test(href || "")),
      "every listed definition document links its docs/output-<id>.html page",
    );
    const sampled = defState.links.slice(0, 8);
    for (const href of sampled) {
      const disk = path.join(docsDir, href.replace(/^docs\//, ""));
      check(fs.existsSync(disk), `definition link resolves to a rendered page: ${href}`);
    }
    check(
      defState.headers.includes("Document") &&
        defState.headers.includes("Category") &&
        defState.headers.includes("Published") &&
        defState.headers.includes("State") &&
        !defState.headers.includes("Public"),
      "the definition table has no placeholder Public column",
    );
    check(
      defState.groups.includes("vision") &&
        defState.groups.includes("mandate") &&
        defState.groups.includes("adr-register"),
      "the definition set groups include the declared and programme-definition categories",
    );
    check(
      !(await page.evaluate(() => /No definition-set document is published/.test(document.body.innerText))),
      "a populated definition set does not show the empty state",
    );

    // 2. Benefits: structured values read as text, realization/measurements from the snapshot,
    // and a profile with a published benefit-profile output links it.
    await clickTab(page, "Benefits map & profiles");
    await waitForText(page, "Benefits map");
    // The panel selects the first profile by default; pick the B-LOOP profile, whose baseline is a
    // structured reading (value 10, unit hours), so the structured-value rendering is measured.
    const loopProfile = (mspData.benefit_profiles || []).find((b) => b.reference === "B-LOOP");
    if (loopProfile) {
      await page.locator(`[data-v2="msp-benefit"][data-id="${loopProfile.id}"]`).first().click();
      await waitForText(page, "B-LOOP");
    }
    const benText = await content(page);
    check(!benText.includes("[object Object]"), "benefit profiles render no [object Object]");
    for (const label of ["Objectives", "KPIs", "Baseline", "Target", "Cost", "Capabilities", "Preconditions", "Risks"]) {
      check(benText.includes(label), `the benefit profile shows the ${label} field`);
    }
    check(/value:\s*10\b/.test(benText) && /unit:\s*hours/.test(benText), "the structured baseline renders as readable key: value text");
    const profileLinks = await page.evaluate(() =>
      [...document.querySelectorAll('[data-progress="benefit-profile-doc"]')].map((a) => ({
        ref: a.getAttribute("data-ref") || "",
        href: a.getAttribute("href") || "",
      })),
    );
    check(profileLinks.length >= 1, "a profile with a published benefit-profile output links its page");
    check(
      profileLinks.every((link) => OUTPUT_LINK.test(link.href)),
      "every benefit profile document link points at docs/output-<id>.html",
    );
    check(
      profileLinks.some((link) => link.ref === "B1") &&
        !profileLinks.some((link) => link.ref === "B-LOOP"),
      "a profile with no published output (B-LOOP) has no link while B1 does",
    );

    await clickTab(page, "Benefits realization");
    await waitForText(page, "Realisation");
    const realText = await content(page);
    check(!realText.includes("[object Object]"), "benefit realisation renders no [object Object]");
    const realLower = realText.toLowerCase();
    for (const label of ["baseline", "latest post", "delta", "target", "measurement method"]) {
      check(realLower.includes(label), `realisation shows the ${label} column`);
    }
    for (const token of [
      "Measurements",
      String(mspData.benefit_measurements.length) + " measurements",
      "not measured",
    ]) {
      check(realText.includes(token), `realisation shows ${JSON.stringify(token)}`);
    }
    const realState = await page.evaluate(() => ({
      rows: document.querySelectorAll('[data-progress="realisation-row"]').length,
      measurements: document.querySelectorAll('[data-progress="measurement-row"]').length,
      loop: document.querySelector('[data-progress="realisation-row"][data-ref="B-LOOP"]')?.innerText || "",
      b4: document.querySelector('[data-progress="realisation-row"][data-ref="B4"]')?.innerText || "",
      rowClasses: Object.fromEntries(
        [...document.querySelectorAll('[data-progress="realisation-row"]')].map((row) => [
          row.getAttribute("data-ref"),
          row.querySelector(".badge")?.className || "",
        ]),
      ),
    }));
    check(
      realState.rows === mspData.benefit_realisation.length,
      `realisation lists every snapshot realisation row (${realState.rows})`,
    );
    check(
      realState.measurements === mspData.benefit_measurements.length,
      `realisation lists every snapshot measurement row (${realState.measurements})`,
    );
    check(
      /34\.51/.test(realState.loop) && /24\.51/.test(realState.loop) && /hours/.test(realState.loop),
      "a realised benefit shows its latest post, delta and unit (B-LOOP)",
    );
    check(/not measured/.test(realState.b4), "a benefit without a post reading reads not measured (B4)");
    const isRealisedState = (state) =>
      ["realised", "realized"].includes(String(state || "").toLowerCase());
    const realisedRefs = mspData.benefit_realisation
      .filter((row) => isRealisedState(row.state))
      .map((row) => row.reference);
    const nonRealisedRefs = mspData.benefit_realisation
      .filter((row) => !isRealisedState(row.state))
      .map((row) => row.reference);
    check(
      nonRealisedRefs.length > 0 &&
        realisedRefs.every((ref) => /green/.test(realState.rowClasses[ref] || "")) &&
        nonRealisedRefs.every((ref) => !/green/.test(realState.rowClasses[ref] || "")),
      "realised rows are green while non-realised rows are not shown as realised",
    );

    // 3. Tranches: truthful tones, authorised_at, project counts, reconciliation flags.
    await clickTab(page, "Tranches & reviews");
    await waitForText(page, "Review · tranche 0");
    const trancheState = () =>
      page.evaluate(() => {
        const row = (n) => document.querySelector(`[data-progress="tranche-row"][data-tranche="${n}"]`);
        const detailState = document.querySelector("#main dl.kv [data-progress='tranche-state']");
        return {
          row0: row("0")?.innerText || "",
          row0Tone: row("0")?.querySelector('[data-progress="tranche-state"] .badge')?.className || "",
          row1: row("1")?.innerText || "",
          row1Tone: row("1")?.querySelector('[data-progress="tranche-state"] .badge')?.className || "",
          row15: row("15")?.innerText || "",
          row15Tone: row("15")?.querySelector('[data-progress="tranche-state"] .badge')?.className || "",
          row16: row("16")?.innerText || "",
          row16Tone: row("16")?.querySelector('[data-progress="tranche-state"] .badge')?.className || "",
          row17: row("17")?.innerText || "",
          row17Tone: row("17")?.querySelector('[data-progress="tranche-state"] .badge')?.className || "",
          detailState: detailState?.textContent || "",
          detailTone: detailState?.querySelector(".badge")?.className || "",
          detailText: document.querySelector("#main dl.kv")?.innerText || "",
          detailFlags: [...document.querySelectorAll("#main dl.kv [data-progress='tranche-flag']")].map(
            (el) => el.getAttribute("data-flag") || "",
          ),
          heading: document.querySelector("#main h2:last-of-type")?.textContent || "",
          review: document.querySelector('[data-progress="tranche-reconciliation-review"]')?.textContent || "",
        };
      });
    let tr = await trancheState();
    // After the 2026-12-29 tranche-0 authorisation tranche 0 is authorised (its badge reads
    // authorised and carries the green authorised tone); tranches 1-13 stay planned and 14-17
    // retired. A planned tranche state stays neither green nor a warning colour.
    check(/authorised/.test(tr.row0) && /\bgreen\b/.test(tr.row0Tone), "tranche 0 is authorised after the 2026-12-29 authorisation and reads as an authorised (green) badge");
    check(/planned/.test(tr.row1 || "") && !/\bgreen\b/.test(tr.row1Tone || "") && !/amber/.test(tr.row1Tone || ""), "a planned tranche state is neither green nor a warning colour");
    const t0Text = await content(page);
    check(
      t0Text.includes("Authorised at") &&
        t0Text.includes("Review at") &&
        t0Text.includes("Project counts") &&
        t0Text.includes("Reconciliation flags") &&
        t0Text.includes(tranche0Counts),
      "the tranche detail shows authorised_at, review, project counts and reconciliation flags",
    );
    await page.locator('[data-progress="tranche-row"][data-tranche="15"] [data-v2="msp-tranche"]').click();
    await waitForText(page, "Review · tranche 15");
    tr = await trancheState();
    check(/retired/.test(tr.row15) && !/\bgreen\b/.test(tr.row15Tone) && !/amber/.test(tr.row15Tone), "tranche 15 is retired after the re-baseline, neither green nor a warning colour");
    check(
      tr.detailText.includes("Authorised at") && tr.detailText.includes("—") && tr.detailFlags.includes("review_missing"),
      "tranche 15 shows its unset authorised_at and its review_missing flag in the detail",
    );
    check(
      (await page.locator('#main dl.kv [data-progress="tranche-flag"][data-flag="review_missing"]').count()) >= 1 &&
        /amber/.test(
          await page
            .locator('#main dl.kv [data-progress="tranche-flag"][data-flag="review_missing"] .badge')
            .first()
            .getAttribute("class") || "",
        ),
      "the review_missing flag is visibly marked as a warning",
    );
    await page.locator('[data-progress="tranche-row"][data-tranche="16"] [data-v2="msp-tranche"]').click();
    await waitForText(page, "Review · tranche 16");
    tr = await trancheState();
    check(
      /retired/.test(tr.row16) &&
        !/\bgreen\b/.test(tr.row16Tone) &&
        !/amber/.test(tr.row16Tone) &&
        /retired/.test(tr.detailState),
      "tranche 16 is retired after the re-baseline (its recorded continue review stays history)",
    );
    check(
      tr.detailFlags.length === 0 && /continue/.test(tr.review),
      "tranche 16 carries no review_missing flag and records the continue review",
    );
    await page.locator('[data-progress="tranche-row"][data-tranche="17"] [data-v2="msp-tranche"]').click();
    await waitForText(page, "Review · tranche 17");
    tr = await trancheState();
    check(
      /retired/.test(tr.row17) &&
        !/\bgreen\b/.test(tr.row17Tone) &&
        !/amber/.test(tr.row17Tone) &&
        tr.detailFlags.includes("review_missing"),
      "tranche 17 is retired and shows its review_missing flag rather than a false green",
    );
    const t17Text = await content(page);
    check(t17Text.includes("review_missing"), "tranche 17 shows its review_missing flag rather than a false green");
    check(
      t17Text.includes("Recorded reviews") && /decision/i.test(t17Text),
      "the review history table stays present",
    );

    // 4. Progress tab: programme health, provenance and documentation links; fixtures add
    // standards and claims verdict counts when present.
    await clickTab(page, "Progress");
    await waitForText(page, "Documentation links");
    const progressText = await content(page);
    check(progressText.includes("Programme status"), "the Progress tab renders its status panel");
    // #3735: the Progress tab programme-truth summary renders at runtime and discloses a stale
    // ledger (installed docs/design/data snapshot vs pinned audit ledger) as HISTORICAL.
    const progressTruth = await page.evaluate(() => {
      const host = document.querySelector('#main [data-progress="programme-truth"]');
      const summary = host?.querySelector("[data-truth-summary]");
      return {
        hosts: document.querySelectorAll('#main [data-progress="programme-truth"]').length,
        hasSummary: Boolean(summary),
        loaded: summary?.getAttribute("data-truth-ledger-loaded") || "",
        mismatch: summary?.getAttribute("data-truth-ledger-mismatch") || "",
        text: host?.innerText || "",
        chips: [...(host?.querySelectorAll("[data-truth-class-chip]") || [])].map((node) => ({
          key: node.getAttribute("data-truth-class-chip"),
          basis: node.getAttribute("data-truth-class-basis"),
          text: node.textContent.trim(),
        })),
      };
    });
    check(
      progressTruth.hosts === 1 && progressTruth.hasSummary && progressTruth.loaded === "true",
      "Progress renders the programme-truth summary from the audit ledger: " + JSON.stringify(progressTruth),
    );
    check(
      progressTruth.mismatch === String(!truthLedgerMatches) &&
        progressTruth.text.includes("0 of 162 work packages proven") &&
        (truthLedgerMatches || progressTruth.text.includes("HISTORICAL")),
      "Progress discloses the ledger/snapshot match state at runtime: " +
        JSON.stringify({
          matches: truthLedgerMatches,
          mismatch: progressTruth.mismatch,
          text: progressTruth.text.slice(0, 500),
        }),
    );
    if (!truthLedgerMatches) {
      const honestChip = progressTruth.chips.find((chip) => chip.key === "HONEST_EMPTY");
      check(
        progressTruth.text.includes(
          `current snapshot ${snapshotData.git_sha.slice(0, 8)} has ${programme.projects.length} projects`,
        ) &&
          Boolean(honestChip) &&
          honestChip.basis === "historical" &&
          honestChip.text.includes("3 honest empty") &&
          !progressTruth.text.includes("fully done (audit ledger"),
        "Progress stale-ledger summary is HISTORICAL, keeps HONEST_EMPTY=3 and names the current project count: " +
          JSON.stringify({ chip: honestChip, text: progressTruth.text.slice(0, 500) }),
      );
    } else {
      check(
        progressTruth.text.includes("fully done (audit ledger"),
        "Progress matched-ledger summary reads the audit ledger's fully-done count",
      );
    }
    // The A3 programme-plan panel renders on the Progress tab from the generated projection
    // (`docs/design/programme-plan.js`): summary counts, tranches 0-13 + retired 14-17, the
    // owner decisions and the Projects board link, read from the loaded projection itself.
    const progressPlan = await page.evaluate(() => {
      const plan = window.CONVEYOR_PROGRAMME_PLAN || null;
      const panel = document.querySelector('#main [data-pf="programme-plan"]');
      return {
        schema: plan?.schema || "",
        summary: plan?.summary || null,
        tranches: plan?.tranches?.length || 0,
        retired: (plan?.tranches || []).filter((t) => t.state === "retired").map((t) => t.number),
        decisions: plan?.owner_decisions?.length || 0,
        panels: document.querySelectorAll('#main [data-pf="programme-plan"]').length,
        trancheRows: panel?.querySelectorAll("[data-plan-tranche]").length || 0,
        readyRows: panel?.querySelectorAll("[data-plan-ready-wp]").length || 0,
        decisionRows: panel?.querySelectorAll("[data-plan-decision]").length || 0,
        board: panel?.querySelector("[data-plan-board]")?.getAttribute("href") || "",
        text: panel?.innerText || "",
      };
    });
    check(
      progressPlan.panels === 1 &&
        progressPlan.schema === "programme-plan/v1" &&
        progressPlan.trancheRows === progressPlan.tranches &&
        progressPlan.trancheRows >= 18 &&
        [14, 15, 16, 17].every((n) => progressPlan.retired.includes(n)) &&
        progressPlan.readyRows === progressPlan.summary.ready &&
        progressPlan.decisionRows === progressPlan.decisions &&
        progressPlan.board === "https://github.com/orgs/nonagenticai/projects/2" &&
        progressPlan.text.includes(
          `${progressPlan.summary.ready.toLocaleString("en-US")} Ready · ${progressPlan.summary.blocked.toLocaleString("en-US")} Blocked`,
        ),
      "Progress renders the A3 programme-plan panel from window.CONVEYOR_PROGRAMME_PLAN: " +
        JSON.stringify({
          schema: progressPlan.schema,
          trancheRows: progressPlan.trancheRows,
          readyRows: progressPlan.readyRows,
          decisionRows: progressPlan.decisionRows,
        }),
    );
    for (const token of [
      `${programme.projects.length} live`,
      `${seedTotal} seed`,
      `${mspData.tranches.length} tranches`,
      ...Object.entries(trancheStates)
        .sort((a, b) => a[0].localeCompare(b[0]))
        .map(([state, n]) => `${n} ${state}`),
      "review_missing",
      FMT(outputsCount),
      "architecture-artifact-instance",
      FMT(archInstanceCount),
      `${mspData.benefit_profiles.length} profiles`,
      `${mspData.benefit_measurements.length} measurements`,
      `${mspData.benefit_transitions.length} transitions`,
      `${mspData.project_dependencies.length} project dependency edges`,
      expectedProvenanceToken,
      expectedUnrecordedToken,
      "claims ledger not in this pack",
    ]) {
      check(progressText.includes(token), `Progress shows ${JSON.stringify(token)}`);
    }
    const standardsState = await page.evaluate(() => {
      const record = window.CONVEYOR_STANDARDS;
      const artefacts = record && Array.isArray(record.artefacts) ? record.artefacts : null;
      if (!artefacts) return null;
      return {
        evidenced: artefacts.filter((a) => a && a.status === "evidenced").length,
        partial: artefacts.filter((a) => a && a.status === "partial").length,
        absent: artefacts.filter((a) => a && a.status === "absent").length,
        total: artefacts.length,
      };
    });
    if (standardsState) {
      const expected = `${standardsState.evidenced.toLocaleString("en-US")} evidenced · ${standardsState.partial.toLocaleString("en-US")} partial · ${standardsState.absent.toLocaleString("en-US")} absent (${standardsState.total.toLocaleString("en-US")} artefacts)`;
      check(progressText.includes(expected), `Progress shows the standards record counts: ${expected}`);
    } else {
      check(
        progressText.includes("standards record not in this pack"),
        "Progress states an absent standards record honestly",
      );
    }
    const progressLinks = await page.evaluate(() =>
      [...document.querySelectorAll('#main a[href]')].map((a) => a.getAttribute("href")),
    );
    for (const href of EXPECTED_DOC_LINKS) {
      check(progressLinks.includes(href), `Progress links ${href}`);
    }
    await page.evaluate(() => {
      window.CONVEYOR_STANDARDS = {
        artefacts: [
          { status: "evidenced" },
          { status: "evidenced" },
          { status: "partial" },
          { status: "absent" },
        ],
      };
      window.CONVEYOR_CLAIMS = {
        rows: [{ verdict: "PROVEN" }, { verdict: "PROVEN" }, { verdict: "UNPROVEN" }],
      };
    });
    await clickTab(page, "Definition");
    await clickTab(page, "Progress");
    await waitForText(page, "2 evidenced");
    const fixtureText = await content(page);
    check(
      fixtureText.includes("2 evidenced · 1 partial · 1 absent (4 artefacts)"),
      "Progress renders evidenced/partial/absent counts from window.CONVEYOR_STANDARDS",
    );
    check(
      fixtureText.includes("PROVEN 2") && fixtureText.includes("UNPROVEN 1"),
      "Progress renders claims verdict counts when a claims ledger is supplied",
    );
    await page.evaluate(() => {
      window.CONVEYOR_STANDARDS = null;
      window.CONVEYOR_CLAIMS = null;
    });

    for (const width of [1440, 1024, 390]) {
      await page.setViewportSize({ width, height: 1000 });
      await clickTab(page, "Progress");
      await waitForText(page, "Programme status");
      check((await page.locator("h1").count()) === 1, `Progress renders one heading at ${width}`);
      check(!(await overflow(page)), `Progress has no horizontal overflow at ${width}`);
    }
    await page.setViewportSize({ width: 1440, height: 1060 });

    check(snap.errors.length === 0, `public snapshot: no page errors (${snap.errors.join("; ")})`);
    check(snap.failed.length === 0, `public snapshot: no failed requests (${snap.failed.join("; ")})`);
    check(snap.external.length === 0, `public snapshot: no external network dependency (${snap.external.join(", ")})`);

    // 5. Reachability on the public Project and Portfolio pages.
    const projectId = p0.id;
    await nav(page, `projects/${projectId}`);
    await waitForText(page, "Expected outputs");
    const outState = await page.evaluate(() => ({
      links: [...document.querySelectorAll('[data-progress="output-doc"]')].map((a) => ({
        href: a.getAttribute("href") || "",
        text: a.textContent.trim(),
      })),
      text: document.querySelector("#main")?.innerText || "",
    }));
    check(
      outState.links.length > 0 && outState.links.every((link) => OUTPUT_LINK.test(link.href)),
      `a published output title on the project page links docs/output-<id>.html (${outState.links.length})`,
    );
    check(
      outState.links.some((link) => link.text.length > 0),
      "the output link carries the document title",
    );

    await nav(page, "portfolio");
    await waitForText(page, "Action items");
    const portState = await page.evaluate(() => ({
      panels: ["duration", "completion", "issues", "actions"].filter(
        (key) => document.querySelector(`#main [data-pf="${key}"]`) !== null,
      ).length,
      provenance: document.querySelector('#main [data-pf="provenance"]') !== null,
      actionRows: document.querySelectorAll("#main [data-pf-action]").length,
      actionLinks: [...document.querySelectorAll('#main [data-pf-action] a.e-project-link')]
        .map((a) => a.getAttribute("href") || "")
        .filter((href) => /^#projects\/[0-9a-f-]{36}$/i.test(href)),
      actionHead: document.querySelector('#main [data-pf="actions"] .badge')?.textContent || "",
      text: document.querySelector("#main")?.innerText || "",
    }));
    check(
      portState.panels === 4 && portState.provenance,
      `the portfolio renders its four dashboard panels with provenance (${portState.panels}/4)`,
    );
    // The first 12 rows are the highest-priority candidates; when 12 or more blocked /
    // needs-human issues fill the panel no project row is shown, so the invariant is that
    // every shown row links its target type (project -> #projects/<id>, issue -> the issue
    // URL), never that a project row must appear in the top 12 of the live record.
    const actionTargets = await page.evaluate(() =>
      [...document.querySelectorAll("#main [data-pf-action]")].map((row) => ({
        target: row.getAttribute("data-pf-action") || "",
        href: row.querySelector("a.e-project-link")?.getAttribute("href") || "",
      })),
    );
    const badActionLinks = actionTargets.filter(({ target, href }) => {
      if (target.startsWith("project:")) return !/^#projects\/[0-9a-f-]{36}$/i.test(href);
      if (target.startsWith("issue:")) {
        return !/^https:\/\/github\.com\/nonagenticai\/conveyor\/issues\/\d+$/.test(href);
      }
      return !href;
    });
    check(
      portState.actionRows > 0 &&
        portState.actionRows <= 12 &&
        actionTargets.length === portState.actionRows &&
        badActionLinks.length === 0,
      `the portfolio action items link projects to #projects/<projectId> and each row its target (${portState.actionRows} rows, ${badActionLinks.length} bad link(s))`,
    );
    check(
      /action item/.test(portState.actionHead) &&
        !(portState.actionRows > 12),
      `the action-items panel states its count honestly: ${JSON.stringify(portState.actionHead)}`,
    );

    check(snap.errors.length === 0, `public pages: no page errors (${snap.errors.join("; ")})`);
    check(snap.failed.length === 0, `public pages: no failed requests (${snap.failed.join("; ")})`);
    check(snap.external.length === 0, `public pages: no external network dependency (${snap.external.join(", ")})`);
    await page.close();

    // 6. Signed-in mode: the same Progress tab renders from the store reads.
    const signed = await newPage();
    const fixture = {
      programme,
      msp: mspData,
      p0docs: p0Docs.slice(0, 100),
      p0docsTotal: p0Docs.length,
    };
    await signed.page.addInitScript((data) => {
      let value;
      let storedReal = null;
      Object.defineProperty(window, "ConveyorConsole", {
        configurable: true,
        get() {
          return value;
        },
        set(real) {
          storedReal = real;
          const wrapped = Object.create(real || {});
          wrapped.signedIn = () => true;
          wrapped.status = () => ({
            ready: true,
            signedIn: true,
            name: "Check operator",
            tenant: "nonagentic",
            role: "admin",
            manifestError: null,
            error: null,
          });
          wrapped.me = () => ({ principal: { display_name: "Check operator" } });
          wrapped.tenant = () => "nonagentic";
          wrapped.config = () => ({ client_id: "check" });
          wrapped.can = () => false;
          wrapped.onChange = () => () => {};
          wrapped.action = async (name) => {
            const M = data.msp;
            const tables = {
              "programmes.list": { items: data.programme.programme },
              "benefits.list": { items: M.benefit_profiles },
              "benefits.link_list": { items: M.benefit_links },
              "benefits.transition_list": { items: M.benefit_transitions },
              "tranches.list": { items: M.tranches },
              "tranches.review_list": { items: M.tranche_reviews },
              "stakeholders.profile_list": { items: M.stakeholder_profiles },
              "cadences.list": { items: M.cadences },
              "wbs.list": { items: M.wbs_nodes },
              "baselines.list": { items: M.project_baselines },
              "registers.list": { items: M.register_items },
              "project_dependencies.list": { items: M.project_dependencies },
              "documents.list": { items: data.p0docs, total: data.p0docsTotal },
            };
            return tables[name] || { items: [] };
          };
          wrapped.get = async (url) => {
            if (String(url).startsWith("/api/projects")) {
              return { items: data.programme.projects };
            }
            return { items: [] };
          };
          wrapped.issues = async () =>
            (data.programme.issue_registry && data.programme.issue_registry.issues) || [];
          wrapped.registry = async () => ({ items: [] });
          wrapped.queue = async () => ({ pulls: [], claims: [] });
          wrapped.signOut = () => {};
          wrapped.signIn = () => {};
          wrapped.notify = () => {};
          value = wrapped;
        },
      });
      void storedReal;
    }, fixture);
    await nav(signed.page, "programme");
    await waitForText(signed.page, "Definition set");
    const signedDef = await content(signed.page);
    check(
      signedDef.includes("showing ") && /definition documents of \d+ P0 documents/.test(signedDef),
      "signed-in Definition set renders its filtered count",
    );
    await clickTab(signed.page, "Progress");
    await waitForText(signed.page, "Programme status");
    const signedText = await content(signed.page);
    check(!signedText.includes("[object Object]"), "signed-in Progress renders no [object Object]");
    for (const token of [
      `${programme.projects.length} live`,
      `${seedTotal} seed`,
      `${mspData.tranches.length} tranches`,
      "review_missing",
      FMT(outputsCount),
      `${mspData.benefit_profiles.length} profiles`,
      `${mspData.benefit_measurements.length} measurements`,
      `${mspData.benefit_transitions.length} transitions`,
      `${mspData.project_dependencies.length} project dependency edges`,
      expectedProvenanceToken,
    ]) {
      check(signedText.includes(token), `signed-in Progress shows ${JSON.stringify(token)}`);
    }
    for (const href of EXPECTED_DOC_LINKS) {
      check(
        (await signed.page.locator(`#main a[href="${href}"]`).count()) >= 1,
        `signed-in Progress links ${href}`,
      );
    }
    check(!(await overflow(signed.page)), "signed-in Progress has no horizontal overflow");
    check(signed.errors.length === 0, `signed-in: no page errors (${signed.errors.join("; ")})`);
    check(signed.failed.length === 0, `signed-in: no failed requests (${signed.failed.join("; ")})`);
    check(signed.external.length === 0, `signed-in: no external network dependency (${signed.external.join(", ")})`);
    await signed.page.close();

    // 7. Design-study mode: Progress renders honestly with the study fixtures and doc links.
    const study = await newPage();
    await study.page.addInitScript(() => {
      window.CONVEYOR_QA_NO_SNAPSHOT = true;
    });
    await nav(study.page, "programme", "?design=1");
    await waitForText(study.page, "Definition set");
    await clickTab(study.page, "Progress");
    await waitForText(study.page, "Programme status");
    const studyText = await content(study.page);
    check(studyText.includes("Design study"), "design-study Progress names its fixture mode");
    check(studyText.includes("Project") && studyText.includes("Tranches"), "design-study Progress renders the status rows");
    check(
      studyText.includes("Documentation links") &&
        (await study.page.locator('#main a[href="docs/plans/PROGRAMME-PROGRESS.html"]').count()) === 1,
      "design-study Progress links the documentation pages",
    );
    check(!(await overflow(study.page)), "design-study Progress has no horizontal overflow");
    check((await study.page.locator("h1").count()) === 1, "design-study Progress renders one heading");
    check(study.errors.length === 0, `design study: no page errors (${study.errors.join("; ")})`);
    check(study.failed.length === 0, `design study: no failed requests (${study.failed.join("; ")})`);
    check(study.external.length === 0, `design study: no external network dependency (${study.external.join(", ")})`);
    await study.page.close();
  } catch (error) {
    failure = error;
    try {
      const pages = await browser.contexts().flatMap((ctx) => ctx.pages());
      if (pages[0]) await pages[0].screenshot({ path: shot("check-v2-progress-failure.png") }).catch(() => {});
    } catch {
      // best-effort screenshot only
    }
    console.error("FAIL: " + (error && error.message ? error.message : String(error)));
    if (error && error.stack) console.error(error.stack);
  } finally {
    await browser.close();
  }
  if (failure) {
    console.error(`check-v2-progress: FAILED after ${count} passed checks`);
    process.exit(1);
  }
  console.log(`check-v2-progress: OK — ${count} checks passed`);
})().catch((error) => {
  console.error("check-v2-progress: FAILED to start: " + (error && error.stack ? error.stack : error));
  process.exit(1);
});
