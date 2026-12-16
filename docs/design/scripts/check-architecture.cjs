// System architecture page checks. Same optional local Playwright + Chrome setup as the other
// studio passes. The page is a local design study: no backend, no network, no runtime Mermaid.
const { chromium } = require("playwright-core");
const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const os = require("node:os");
const { pathToFileURL } = require("node:url");
const dir = path.resolve(__dirname, "..");
const base = pathToFileURL(path.join(dir, "studio.html")).href + "?design=1";
const shot = (name) =>
  path.join(process.env.CONVEYOR_QA_OUTPUT || os.tmpdir(), name);

(async () => {
  const diagramsDir = path.join(dir, "architecture", "diagrams");
  const sources = fs
    .readdirSync(diagramsDir)
    .filter((name) => name.endsWith(".mmd"))
    .sort();
  assert(sources.length > 0, "the architecture page has Mermaid sources");
  for (const name of sources) {
    const stem = name.replace(/\.mmd$/, "");
    for (const theme of ["light", "dark"]) {
      assert(
        fs.existsSync(path.join(diagramsDir, `${stem}.${theme}.svg`)),
        `${stem}.${theme}.svg exists`,
      );
    }
  }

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
    const page = await browser.newPage({
      viewport: { width: 1440, height: 1060 },
    });
    const errors = [],
      failed = [],
      external = [];
    page.on("pageerror", (e) => errors.push(e.message));
    page.on("requestfailed", (r) => {
      if (r.failure()?.errorText !== "net::ERR_ABORTED")
        failed.push(r.url() + ": " + r.failure()?.errorText);
    });
    page.on("request", (r) => {
      if (!/^(file:|data:|blob:)/.test(r.url())) external.push(r.url());
    });
    const check = (v, label) => {
      assert(v, label);
      count++;
      console.log("PASS " + label);
    };
    const nav = async (name) => {
      await page.goto(base + "#" + name);
      await page.reload();
      await page.waitForSelector("h1");
    };
    const tab = async (value) => {
      await page
        .locator(`.arch-tabs [data-arch-tab="${value}"]`)
        .first()
        .click();
      if (value !== "High level") await waitImages();
    };
    const content = async () => page.locator("#main").textContent();
    const waitImages = async () => {
      await page.waitForFunction(
        () => {
          const imgs = [...document.querySelectorAll("figure[data-diagram] img")];
          return (
            imgs.length > 0 &&
            imgs.every((img) => img.complete && img.naturalHeight > 0)
          );
        },
        null,
        { timeout: 15000 },
      );
      check(
        await page.$$eval("figure[data-diagram] img", (imgs) =>
          imgs.every((img) => img.complete && img.naturalHeight > 0),
        ),
        "every diagram image loaded",
      );
    };
    const overflow = async () =>
      page.evaluate(() => document.documentElement.scrollWidth > innerWidth + 1);

    // 1. The destination itself.
    await nav("architecture");
    check((await page.locator("h1").innerText()) === "System architecture", "h1 is System architecture");
    check((await page.locator("#crumb").innerText()) === "System architecture", "breadcrumb matches");
    check(
      (await page.locator('#sidebar [data-page="architecture"]').count()) === 1,
      "sidebar has exactly one architecture destination",
    );
    check(
      (await content()).includes("V2 · PROPOSED"),
      "the page carries the V2 proposed ribbon",
    );
    check(
      (await content()).includes("ArchiMate 3.2"),
      "the page names ArchiMate 3.2",
    );
    for (const value of [
      "High level",
      "Capability envelope",
      "Runtime",
      "Data & knowledge",
      "Improvement & delivery",
      "UI map",
    ])
      check(
        (await page.locator(`.arch-tabs [data-arch-tab="${value}"]`).count()) ===
          1,
        "tab " + value,
      );
    check(
      (await page.locator('#main [data-arch-tab="UI map"]').count()) === 2,
      "the header UI map action and the tab are both present",
    );

    // 2. The Mermaid source embedded in the page must match the .mmd files (no drift).
    const embedded = await page.evaluate(() => window.ArchitecturePack.sources);
    check(
      Object.keys(embedded).length === sources.length,
      `the page embeds ${sources.length} Mermaid sources`,
    );
    for (const name of sources) {
      const key = name.replace(/\.mmd$/, "");
      const file = fs.readFileSync(path.join(diagramsDir, name), "utf8").trim();
      check(
        (embedded[key] || "").trim() === file,
        `${key} source matches its .mmd`,
      );
    }

    // 3. High level: three ArchiMate views and the notation legend.
    await tab("High level");
    check(
      (await page.locator(".arch-archimate svg.arch-svg").count()) === 3,
      "three ArchiMate views",
    );
    for (const view of ["org", "app", "tech"])
      check(
        (await page.locator(`[data-view="${view}"] svg.arch-svg`).count()) === 1,
        "ArchiMate view " + view,
      );
    check(
      (await page.locator('.arch-el[data-status="V2"]').count()) > 10,
      "the views distinguish proposed V2 elements",
    );
    check(
      (await page.locator('.arch-el[data-status="V1"]').count()) > 10,
      "the views distinguish implemented V1 elements",
    );
    check(
      (await page.locator(".arch-legend").count()) === 1,
      "the ArchiMate legend is present",
    );
    const high = await content();
    for (const phrase of [
      "Job release",
      "Job binding",
      "Decision ladder",
      "Tool broker",
      "conveyor Service :8930",
      "Postgres 19",
    ])
      // @verify=MDREC.4 the page names the database the estate runs
      check(high.includes(phrase), "high-level view names " + phrase);

    // 3b. Model record: one row per family, an absent family named, and the two study figures.
    // @verify=SVREC.3 the Model record tab lists the seven families and names an absent one
    // @verify=SVREC.4 each new Mermaid source has its light and dark render and matches its .mmd
    check(
      (await page.locator('.arch-tabs [data-arch-tab="Model record"]').count()) === 1,
      "tab Model record",
    );
    await tab("Model record");
    const record = await content();
    for (const family of ["ArchiMate", "UML", "BPMN", "BDD", "Benefit", "Project", "Risk"])
      check(record.includes(family), "model record names " + family);
    check(
      (await page.locator(".arch-record tbody tr").count()) === 7,
      "the model record has one row per family",
    );
    check(
      record.includes("a family with no row is named"),
      "the record states an absent family is named, never a blank panel",
    );
    check(
      (await page.locator('figure[data-diagram="uml-model"]').count()) === 1 &&
        (await page.locator('figure[data-diagram="bpmn-delivery"]').count()) === 1,
      "the UML and BPMN study figures render",
    );

    // 3c. The families resolve from the published snapshot. A family the snapshot can fill lists
    // its rows and never carries its absence sentence; every link resolves to a committed render.
    // The name/count checks above pass with three empty rows (#2056), so they are not the gate.
    // @verify=MDREC.1 the BDD, project and risk rows list the documents the snapshot carries
    // @verify=MDREC.3 the check refuses a family the snapshot can fill and the page leaves empty
    const recordRows = page.locator(".arch-record tbody tr");
    const rowFor = async (family) => {
      const n = await recordRows.count();
      for (let i = 0; i < n; i++) {
        const strong = recordRows.nth(i).locator("td").first().locator("strong").first();
        if ((await strong.innerText()).trim() === family) return recordRows.nth(i);
      }
      throw new Error("no model-record row for " + family);
    };
    const familyCount = async (family) =>
      Number((await (await rowFor(family)).locator("td").nth(1).innerText()).trim());
    const familyAbsent = async (family) =>
      (await (await rowFor(family)).locator("li.muted").count()) > 0;
    for (const [family, least] of [
      ["ArchiMate", 1],
      ["BPMN", 1],
      ["BDD", 4],
      ["Benefit", 1],
      ["Project", 5],
      ["Risk", 1],
    ]) {
      const count = await familyCount(family);
      check(count >= least, `${family} lists at least ${least} row(s) (${count})`);
      check(!(await familyAbsent(family)), `${family} is not named absent while the pack carries it`);
    }
    const umlInPack = await page.evaluate(() => {
      const S = window.CONVEYOR_SNAPSHOT;
      if (!S || !S.architecture) return false;
      const spec = ((S.programme && S.programme.projects) || []).find((p) => p.key === "SPEC-V2");
      if (!spec) return false;
      const keys = {};
      (S.architecture.standard || []).forEach((t) => {
        keys[t.id] = t.key;
      });
      return (S.architecture.artifacts || []).some(
        (a) =>
          a.project_id === spec.id &&
          ["business_use_case", "application_use_case"].includes(keys[a.artifact_type_id]),
      );
    });
    // @verify=MDREC.2 a family the snapshot cannot fill is named, never rendered blank
    check(
      umlInPack
        ? (await familyCount("UML")) >= 1 && !(await familyAbsent("UML"))
        : await familyAbsent("UML"),
      umlInPack
        ? "the UML row lists the use case the snapshot carries"
        : "the UML row names the absence the snapshot justifies",
    );    const hrefs = await page.$$eval('.arch-record a[href^="docs/output-"]', (as) =>
      as.map((a) => a.getAttribute("href")),
    );
    check(hrefs.length > 0, "the record links at least one published page");
    const missing = hrefs.filter((h) => !fs.existsSync(path.join(dir, h)));
    check(
      missing.length === 0,
      `every record link resolves to a committed render (${missing.length} missing)`,
    );

    // 3b. The capability envelope: the programme-level diagrams (§0, D80–D86).
    await tab("Capability envelope");
    check(
      (await page.locator("figure[data-diagram]").count()) === 10,
      "ten capability-envelope diagrams",
    );
    for (const key of [
      "capability-envelope",
      "programme-capability-map",
      "outcome-chain",
      "capability-resource-map",
      "layered-services",
      "current-state-domains",
      "current-state-data",
      "future-state-domains",
      "future-state-transition",
      "plateau-roadmap",
    ])
      check(
        (await page.locator(`figure[data-diagram="${key}"]`).count()) === 1,
        `the ${key} diagram is present`,
      );

    // 4. Runtime: the five low-level diagrams.
    await tab("Runtime");
    check(
      (await page.locator('figure[data-diagram]').count()) === 5,
      "five runtime diagrams",
    );
    for (const key of [
      "context",
      "run-sequence",
      "broker-sequence",
      "run-state",
      "decision-ladder",
    ])
      check(
        (await page.locator(`figure[data-diagram="${key}"]`).count()) === 1,
        "runtime diagram " + key,
      );
    const runtime = await content();
    for (const phrase of [
      "409 job_binding_stale",
      "409 tool_not_ready",
      "403 tool_effect_forbidden",
      "422 tool_input_invalid",
      "429 tool_budget_exceeded",
      "L2",
    ])
      check(runtime.includes(phrase), "runtime content names " + phrase);

    // 5. Data & knowledge: four ER diagrams (the canonical one is generated from the data
    // catalogue) plus the two pipelines.
    await tab("Data & knowledge");
    check(
      (await page.locator('figure[data-diagram]').count()) === 10,
      "ten data and knowledge diagrams",
    );
    for (const key of [
      "er-organisation-work",
      "er-execution-decisions",
      "er-knowledge-tools",
      "er-canonical",
      "knowledge-pipeline",
      "memory-lifecycle",
      "data-full-scope",
      "data-lineage-chain",
      "data-master-metadata",
      "data-maturity-roadmap",
    ])
      check(
        (await page.locator(`figure[data-diagram="${key}"]`).count()) === 1,
        "data diagram " + key,
      );
    check(
      (await content()).includes("NEW IN V2"),
      "the new-versus-reused table is present",
    );

    // 6. Improvement and delivery.
    await tab("Improvement & delivery");
    check(
      (await page.locator('figure[data-diagram]').count()) === 2,
      "two improvement and delivery diagrams",
    );
    const improvement = await content();
    for (const phrase of ["TOGAF ADM", "SAFe", "PMP", "T0", "T17"])
      check(improvement.includes(phrase), "improvement content names " + phrase);

    // 7. The UI map covers every sidebar destination.
    await tab("UI map");
    check(
      (await page.locator('figure[data-diagram="ui-map"]').count()) === 1,
      "the UI map diagram is present",
    );
    const sidebarIds = await page.$$eval("#sidebar [data-page]", (els) =>
      [...new Set(els.map((el) => el.dataset.page))],
    );
    const mappedIds = await page.$$eval("[data-ui-page]", (els) =>
      els.map((el) => el.dataset.uiPage),
    );
    check(sidebarIds.length >= 30, "the sidebar has at least 30 destinations");
    for (const id of sidebarIds)
      check(mappedIds.includes(id), "UI map covers sidebar destination " + id);
    check(
      (await page.locator("[data-admin-surface]").count()) === 4,
      "the four tenant-administration surfaces are listed",
    );
    const map = await content();
    check(map.includes("Providers & credentials"), "the admin table names providers");
    check(map.includes("Model tiers"), "the admin table names model tiers");
    check(
      (await page.locator(".arch-ui-table tbody tr").count()) >= 35,
      "the UI map table has at least 35 rows",
    );

    // @verify=STUDIOF.10 — every architecture UI-map destination is navigable and the caption is true
    check(map.includes("V1 SURFACE ribbon"), "the caption names the V1 SURFACE ribbon");
    check(
      map.includes("names and links their V2 successor"),
      "the caption says the ribbon names and links the V2 successor",
    );
    check(
      !map.includes("V1 surfaces carry no ribbon"),
      "the caption no longer claims V1 surfaces carry no ribbon",
    );
    for (const fragment of [
      "R = V1-implemented surface",
      "P = V2-proposed destination",
      "L = legacy study",
      "not the page's data source",
      "each page's ribbon states its source",
    ])
      check(map.includes(fragment), "the UI map legend states: " + fragment);
    const uiRowCount = await page.locator("[data-ui-page]").count();
    check(uiRowCount >= 35, `the UI map lists every destination row (${uiRowCount})`);
    for (let i = 0; i < uiRowCount; i++) {
      const row = page.locator("[data-ui-page]").nth(i);
      const pageId = await row.getAttribute("data-ui-page");
      const control = row.locator('button[data-action="navigate"][data-page]');
      check(
        (await control.count()) === 1 &&
          (await control.first().getAttribute("data-page")) === pageId,
        `UI map row ${pageId} has exactly one navigate control to its page`,
      );
    }
    for (const surface of await page.$$eval("[data-admin-surface]", (els) =>
      els.map((el) => el.dataset.adminSurface),
    )) {
      const row = page.locator(`[data-admin-surface="${surface}"]`).first();
      check(
        (await row.locator("[data-action]").count()) === 0 &&
          (await row.locator("a").count()) === 0,
        `admin surface ${surface} is plain text with no control or anchor`,
      );
    }

    // Sample navigation: a non-admin row opens its page and updates the hash.
    await page
      .locator('[data-ui-page="projects"] button[data-action="navigate"][data-page="projects"]')
      .first()
      .click();
    await page.waitForFunction(
      () => (document.querySelector("h1") || {}).textContent.trim() === "Projects",
    );
    check(
      (await page.locator("h1").first().innerText()).trim() === "Projects",
      "the Projects row navigates to the Projects page",
    );
    check(
      (await page.evaluate(() => location.hash)) === "#projects",
      "the Projects row sets the hash to #projects",
    );
    await page.locator('#sidebar [data-page="architecture"]').first().click();
    await page.waitForFunction(
      () => (document.querySelector("h1") || {}).textContent.trim() === "System architecture",
    );
    await tab("UI map");
    await page
      .locator('[data-ui-page="scope"] button[data-action="navigate"][data-page="scope"]')
      .first()
      .click();
    await page.waitForFunction(
      () => (document.querySelector("h1") || {}).textContent.trim() === "Capability scope",
    );
    check(
      (await page.locator("h1").first().innerText()).trim() === "Capability scope",
      "the Capability scope row navigates to its page",
    );
    check(
      (await page.evaluate(() => location.hash)) === "#scope",
      "the Capability scope row sets the hash to #scope",
    );
    await page.locator('#sidebar [data-page="architecture"]').first().click();
    await page.waitForFunction(
      () => (document.querySelector("h1") || {}).textContent.trim() === "System architecture",
    );
    await tab("UI map");
    await page
      .locator('[data-ui-page="overview"] button[data-action="navigate"][data-page="overview"]')
      .first()
      .click();
    await page.waitForFunction(
      () => (document.querySelector("h1") || {}).textContent.trim() === "Programme control",
    );
    check(
      (await page.locator("h1").first().innerText()).trim() === "Programme control",
      "the Programme control row navigates to its V1 surface",
    );
    check((await content()).includes("V1 SURFACE"), "the V1 surface keeps its ribbon");
    await nav("architecture");

    // The public boundary: without ?design=1 the architecture page is public, a study-only row
    // opens the sign-in gate, and a public destination renders directly.
    const publicBase = pathToFileURL(path.join(dir, "studio.html")).href;
    const publicPage = await browser.newPage({
      viewport: { width: 1440, height: 1060 },
    });
    publicPage.on("pageerror", (e) => errors.push(e.message));
    publicPage.on("requestfailed", (r) => {
      if (r.failure()?.errorText !== "net::ERR_ABORTED")
        failed.push(r.url() + ": " + r.failure()?.errorText);
    });
    publicPage.on("request", (r) => {
      if (!/^(file:|data:|blob:)/.test(r.url())) external.push(r.url());
    });
    try {
      await publicPage.goto(publicBase + "#architecture");
      await publicPage.waitForSelector("h1");
      check(
        (await publicPage.locator("h1").first().innerText()).trim() === "System architecture",
        "the public architecture page renders without ?design=1",
      );
      await publicPage.locator('.arch-tabs [data-arch-tab="UI map"]').first().click();
      await publicPage.waitForSelector("[data-ui-page]");
      await publicPage
        .locator('[data-ui-page="jobs"] button[data-action="navigate"][data-page="jobs"]')
        .first()
        .click();
      await publicPage.waitForFunction(
        () => (document.querySelector("h1") || {}).textContent.trim() === "Jobs",
      );
      check(
        (await publicPage.locator("#main").textContent()).includes(
          "part of the conveyor design study",
        ),
        "a study-only row opens the design-study sign-in gate publicly",
      );
      await publicPage.locator('#sidebar [data-page="architecture"]').first().click();
      await publicPage.waitForFunction(
        () => (document.querySelector("h1") || {}).textContent.trim() === "System architecture",
      );
      await publicPage.locator('.arch-tabs [data-arch-tab="UI map"]').first().click();
      await publicPage.waitForSelector("[data-ui-page]");
      await publicPage
        .locator('[data-ui-page="projects"] button[data-action="navigate"][data-page="projects"]')
        .first()
        .click();
      await publicPage.waitForFunction(
        () => (document.querySelector("h1") || {}).textContent.trim() === "Projects",
      );
      check(
        (await publicPage.locator("h1").first().innerText()).trim() === "Projects",
        "a public destination row renders directly without ?design=1",
      );
      check(
        !(await publicPage.locator("#main").textContent()).includes(
          "part of the conveyor design study",
        ),
        "the public destination is not the sign-in gate",
      );
    } finally {
      await publicPage.close();
    }

    // 8. Responsive: no page-level overflow on any tab at three widths.
    for (const width of [1440, 1024, 390]) {
      await page.setViewportSize({ width, height: 1000 });
      for (const value of [
        "High level",
        "Runtime",
        "Data & knowledge",
        "Improvement & delivery",
        "UI map",
      ]) {
        await tab(value);
        check(!(await overflow()), `${value} fits at ${width}`);
      }
    }

    // 9. Dark theme swaps the pre-rendered variants and leaves the ArchiMate views readable.
    await page.setViewportSize({ width: 1440, height: 1060 });
    await tab("Runtime");
    await page.evaluate(() =>
      document.documentElement.setAttribute("data-theme", "dark"),
    );
    check(
      (await page.evaluate(
        () =>
          getComputedStyle(
            document.querySelector('figure[data-diagram="context"] .arch-dark'),
          ).display,
      )) !== "none",
      "dark theme shows the dark diagram variant",
    );
    check(
      (await page.evaluate(
        () =>
          getComputedStyle(
            document.querySelector('figure[data-diagram="context"] .arch-light'),
          ).display,
      )) === "none",
      "dark theme hides the light diagram variant",
    );
    await page.evaluate(() =>
      document.documentElement.removeAttribute("data-theme"),
    );
    await page.evaluate(() =>
      document.documentElement.setAttribute("data-theme", "dark"),
    );
    await nav("architecture");
    await tab("High level");
    check(
      (await page.locator(".arch-svg").count()) === 3,
      "ArchiMate views render in dark theme",
    );
    await page.evaluate(() =>
      document.documentElement.removeAttribute("data-theme"),
    );

    // 10. No runtime errors, failed assets or external requests.
    check(errors.length === 0, "no runtime errors");
    check(failed.length === 0, "no failed local assets");
    check(external.length === 0, "no external page requests");

    // 11. Screenshots.
    await nav("architecture");
    await tab("High level");
    await page.evaluate(() => document.fonts.ready);
    await page.screenshot({ path: shot("conveyor-architecture-high.png") });
    await tab("UI map");
    await page.screenshot({ path: shot("conveyor-architecture-ui-map.png") });
    await page.setViewportSize({ width: 390, height: 1000 });
    await tab("Runtime");
    await page.screenshot({ path: shot("conveyor-architecture-mobile.png") });
    await page.setViewportSize({ width: 1440, height: 1060 });
    await nav("architecture");
    await tab("Data & knowledge");
    await page.evaluate(() =>
      document.documentElement.setAttribute("data-theme", "dark"),
    );
    await page.screenshot({ path: shot("conveyor-architecture-dark.png") });
    await page.evaluate(() =>
      document.documentElement.removeAttribute("data-theme"),
    );

    console.log(`Completed ${count} system architecture checks.`);
  } finally {
    await browser.close();
  }
})().catch((error) => {
  console.error(error);
  process.exit(1);
});
