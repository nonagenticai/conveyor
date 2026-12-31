#!/usr/bin/env node
/**
 * check-game-surfaces.cjs — the browser proof for the nine-floor mock's interactive surfaces.
 *
 * The page is a local simulation: no network, no API, one external same-origin script, an embedded
 * wasm engine. The script is served beside the page so the enforced CSP's `script-src 'self'` runs it.
 * This check serves it over HTTP (IndexedDB needs a real origin), drives the real UI, and asserts
 * the surfaces, the operating walls, the writes and the v3 -> v4 migration. It is the browser half
 * of `check-game.cjs`; both run in the design-pack gate.
 *
 * Run: node docs/design/scripts/check-game-surfaces.cjs [--check=P1.1]
 * Needs playwright-core and a system Chrome (CI's --surfaces install provides both).
 */
"use strict";

const { chromium } = require("playwright-core");
const assert = require("node:assert/strict");
const { REFUSAL, waitForRefusal } = require("./p32-refusal.cjs");
const fs = require("node:fs");
const http = require("node:http");
const os = require("node:os");
const path = require("node:path");

const pack = path.resolve(__dirname, "..");
const gamePath = path.join(pack, "game.html");
const scriptPath = path.join(pack, "game.js");
const requestedId = (process.argv.find((a) => a.startsWith("--check=")) || "").slice(8);
const tenant = "qa-surfaces-" + Date.now().toString(36);
const errors = [];
const external = [];
let checks = 0;
let failed = 0;

const ok = (message) => {
  checks += 1;
  console.log(`ok   ${message}`);
};
const bad = (message) => {
  checks += 1;
  failed += 1;
  console.error(`FAIL ${message}`);
};
const passes = async (id, label, fn) => {
  if (requestedId && requestedId !== id) return;
  try {
    await fn();
    ok(`${id} ${label}`);
  } catch (error) {
    bad(`${id} ${label}: ${error.message}`);
  }
};

function serve() {
  const server = http.createServer((req, res) => {
    const url = new URL(req.url, "http://127.0.0.1");
    if (url.pathname === "/game.html") {
      res.writeHead(200, { "content-type": "text/html; charset=utf-8", "cache-control": "no-store" });
      return res.end(fs.readFileSync(gamePath));
    }
    if (url.pathname === "/game.js") {
      res.writeHead(200, { "content-type": "text/javascript; charset=utf-8", "cache-control": "no-store" });
      return res.end(fs.readFileSync(scriptPath));
    }
    if (url.pathname === "/blank.html") {
      res.writeHead(200, { "content-type": "text/html; charset=utf-8" });
      return res.end("<!doctype html><title>blank</title><body>blank</body>");
    }
    if (url.pathname === "/favicon.ico") {
      res.writeHead(204);
      return res.end();
    }
    res.writeHead(404, { "content-type": "text/plain" });
    res.end("not found");
  });
  return new Promise((resolve) => server.listen(0, "127.0.0.1", () => resolve(server)));
}

async function openWall(page, id, scope = "") {
  await page.evaluate((arg) => window.__gemba.openSurface("wall:" + arg), `${id}~${scope}~0`);
  await page.waitForFunction(() => document.querySelector("#sheet")?.open === true);
  const [kicker, title] = await page.evaluate(() => [
    document.querySelector("#dk")?.textContent || "",
    document.querySelector("#dt")?.textContent || "",
  ]);
  assert.match(kicker, /Operating wall/i, `wall ${id} did not open (kicker: ${kicker}; title: ${title})`);
  return `${kicker} · ${title}`;
}

async function clickTab(page, index) {
  await page.evaluate((n) => {
    const tab = document.querySelector(`[data-do="wallTab"][data-arg="${n}"]`);
    if (!tab) throw new Error("tab " + n + " is absent");
    tab.click();
  }, index);
  await page.waitForFunction(() => document.querySelector("#sheet")?.open === true);
  const body = await page.evaluate(() => document.querySelector(".wallBody")?.innerText || "");
  assert.ok(body.trim().length > 0, "the wall tab rendered an empty body");
}

async function submitWall(page, op, fields) {
  await page.evaluate(
    ({ op, fields }) => {
      const form = [...document.querySelectorAll('form[data-form="wall"]')].find((f) => {
        const o = f.querySelector('input[name="op"]');
        return o && o.value === op;
      });
      if (!form) throw new Error("wall form " + op + " is absent");
      for (const [name, value] of Object.entries(fields)) {
        const input = form.querySelector(`[name="${name}"]`);
        if (!input) throw new Error("field " + name + " is absent in " + op);
        input.value = value;
        input.dispatchEvent(new Event("input", { bubbles: true }));
      }
      const button = form.querySelector('button[type="submit"]');
      if (!button) throw new Error("submit button absent in " + op);
      button.click();
    },
    { op, fields },
  );
  await page.waitForTimeout(250);
}

async function state(page) {
  return page.evaluate(() => window.__gemba.state());
}

let server, browser;
(async () => {
  server = await serve();
  const base = `http://127.0.0.1:${server.address().port}`;
  browser = await chromium.launch({
    executablePath:
      process.env.CHROME_BIN ||
      (process.platform === "darwin"
        ? "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"
        : undefined),
    headless: true,
  });
  const page = await browser.newPage({ viewport: { width: 1440, height: 1000 } });
  page.on("pageerror", (error) => errors.push(error.stack || String(error)));
  page.on("console", (message) => {
    if (message.type() === "error") errors.push(message.text());
  });
  page.on("request", (request) => {
    const url = request.url();
    if (!/^(data:|blob:|http:\/\/127\.0\.0\.1:)/.test(url)) external.push(url);
  });
  page.on("requestfailed", (request) => {
    if (request.failure()?.errorText !== "net::ERR_ABORTED") external.push(request.url());
  });

  await page.goto(`${base}/game.html?tenant=${tenant}`, { waitUntil: "domcontentloaded" });
  await page.waitForFunction(() => window.__gemba?.ready() === true, null, { timeout: 30000 });

  await passes("P1.1", "a surface route opens its wall", async () => {
    const title = await openWall(page, "architecture");
    assert.match(title, /Architecture/i);
  });

  await passes("P1.2", "the room sheet exposes the surface by keyboard", async () => {
    await page.evaluate(() => window.__gemba.open("room", "ea"));
    const has = await page.evaluate(() => Boolean(document.querySelector('[data-do="surface"]')));
    assert.ok(has, "the room sheet has no surface control");
    await page.evaluate(() => document.querySelector('[data-do="surface"]').click());
    await page.waitForFunction(() => document.querySelector("#sheet")?.open === true);
    const kicker = await page.evaluate(() => document.querySelector("#dk")?.textContent || "");
    assert.match(kicker, /Operating wall/i);
  });

  await passes("P1.3", "the floor plan keeps the surfaces pickable", async () => {
    await page.evaluate(() => document.querySelector('[data-do="view"][data-arg="floor"]').click());
    await page.waitForFunction(() => window.__gemba.hits().some((h) => h.type === "surface"));
    const hit = await page.evaluate(() => window.__gemba.hits().find((h) => h.type === "surface"));
    const rect = await page.evaluate(() => {
      const box = document.querySelector("#world").getBoundingClientRect();
      return { left: box.left, top: box.top };
    });
    await page.mouse.click(rect.left + hit.x, rect.top + hit.y);
    await page.waitForFunction(() => document.querySelector("#sheet")?.open === true);
    const kicker = await page.evaluate(() => document.querySelector("#dk")?.textContent || "");
    assert.match(kicker, /Operating wall/i);
    await page.evaluate(() => window.__gemba.view("walk"));
  });

  const wallGroups = {
    "P2.1": ["architecture", "portfolio"],
    "P2.2": ["kanban", "project"],
    "P2.3": ["coach", "kata"],
    "P2.4": ["council", "runtime", "strategy", "programme"],
  };
  for (const [id, walls] of Object.entries(wallGroups)) {
    await passes(id, `${walls.join(" + ")} render every tab`, async () => {
      for (const wall of walls) {
        const scope =
          wall === "kanban" || wall === "project" ? "j0" : wall === "programme" ? "g0" : wall === "council" ? "ceo" : wall === "runtime" ? "run" : wall === "strategy" ? "bmc" : "";
        await openWall(page, wall, scope);
        const tabs = await page.evaluate(() => [...document.querySelectorAll('[data-do="wallTab"]')].length);
        assert.ok(tabs >= 3, `${wall} rendered ${tabs} tabs`);
        for (let i = 0; i < tabs; i += 1) await clickTab(page, i);
      }
    });
  }

  await passes("P3.1", "a card moves within the WIP limit and persists", async () => {
    await openWall(page, "kanban", "j0");
    await submitWall(page, "move", { id: "WP-103", to: "1" });
    await page.waitForFunction(() => window.__gemba.state().jobs.find((j) => j.id === "WP-103").stage === 1);
    const s = await state(page);
    assert.ok(s.log.some((e) => e.text.includes("WP-103 moved to Doing")), "the move was not logged");
    await page.reload({ waitUntil: "domcontentloaded" });
    await page.waitForFunction(() => window.__gemba?.ready() === true, null, { timeout: 30000 });
    const after = await state(page);
    assert.equal(after.jobs.find((j) => j.id === "WP-103").stage, 1, "the move did not survive reload");
  });

  await passes("P3.2", "Doing refuses an unready spec", async () => {
    await openWall(page, "kanban", "j1");
    await submitWall(page, "move", { id: "WP-105", to: "1" });
    const after = (await state(page)).jobs.find((j) => j.id === "WP-105").stage;
    assert.equal(after, 0, "the unready card moved");
    // The refusal is written by mutate() after its IndexedDB transaction resolves, so a fixed
    // sleep can read an empty toast on a loaded shard. Wait for the rule, then assert it whole.
    // The wait is a shared, unit-tested helper (#1915): a timeout never throws, so the failure
    // below names the text actually read instead of being replaced by a Playwright timeout.
    const toast = await waitForRefusal(page);
    assert.match(toast, REFUSAL, "the refusal did not name the rule");
  });

  await passes("P3.3", "Done with an unevidenced scenario is done_unproven", async () => {
    await openWall(page, "project", "j0");
    await clickTab(page, 0);
    const body = await page.evaluate(() => document.querySelector(".wallBody")?.innerText || "");
    assert.match(body, /done_unproven/, "the project roll-up does not name done_unproven");
  });

  await passes("P3.4", "a tranche is authorised and a benefit reading recorded", async () => {
    await openWall(page, "portfolio");
    await clickTab(page, 1);
    await submitWall(page, "tranche", { id: "TR-2" });
    await page.waitForFunction(() => window.__gemba.state().tranches.find((t) => t.id === "TR-2").status === "Authorised");
    await clickTab(page, 2);
    const before = (await state(page)).benefits.find((b) => b.id === "BEN-1").readings.length;
    await submitWall(page, "benefit", { id: "BEN-1", value: "24", note: "Second observation" });
    await page.waitForFunction((n) => window.__gemba.state().benefits.find((b) => b.id === "BEN-1").readings.length > n, before);
  });

  await passes("P3.5", "an ADM artefact and a waiver are recorded", async () => {
    await openWall(page, "architecture");
    await clickTab(page, 1);
    const before = (await state(page)).artifacts.length;
    await submitWall(page, "artifact", { title: "QA artefact", phase: "B · Business", kind: "Interface catalog" });
    await page.waitForFunction((n) => window.__gemba.state().artifacts.length > n, before);
    await clickTab(page, 2);
    const waivers = (await state(page)).waivers.length;
    await submitWall(page, "waiver", { title: "QA waiver", reason: "The register is being replaced" });
    await page.waitForFunction((n) => window.__gemba.state().waivers.length > n, waivers);
  });

  await passes("P3.6", "the coach changes a limit and the council records a minute", async () => {
    await openWall(page, "coach");
    await clickTab(page, 1);
    await submitWall(page, "limits", { project: "j0", doing: "1", qa: "1" });
    await page.waitForFunction(() => window.__gemba.state().projects.find((p) => p.id === "j0").limits.DOING === 1);
    await openWall(page, "council", "ceo");
    await clickTab(page, 2);
    const before = (await state(page)).meetings[0].minutes.length;
    await submitWall(page, "minute", { meeting: (await state(page)).meetings[0].id, text: "QA minute" });
    await page.waitForFunction((n) => window.__gemba.state().meetings[0].minutes.length > n, before);
  });

  await passes("P4.1", "the page carries no legacy archive", async () => {
    const frame = await page.evaluate(() => document.querySelector("iframe"));
    assert.equal(frame, null, "an iframe is present");
    const html =
      fs.readFileSync(gamePath, "utf8") + "\n" + fs.readFileSync(scriptPath, "utf8");
    for (const retired of ["legacyData", "launchArchive", "deskSource", 'id="archive"'])
      assert.ok(!html.includes(retired), `the page still carries ${retired}`);
  });

  await passes("P4.2", "every wall has a reachable surface", async () => {
    const walls = await page.evaluate(() => window.__gemba.walls().map((w) => w.id));
    assert.equal(walls.length, 10, `expected 10 walls, got ${walls.length}`);
    const body = await page.evaluate(() => document.body.innerText);
    assert.match(body, /Operating walls|Operating wall/i);
  });

  await passes("P4.3", "the guide and the record tell the truth", async () => {
    await page.evaluate(() => window.__gemba.open("guide"));
    const guide = await page.evaluate(() => document.querySelector("#db")?.innerText || "");
    assert.ok(!/Original game|Studio atlas|Machinery hall/.test(guide), "the guide still advertises the archive");
    assert.match(guide, /Operating walls/);
    await page.evaluate(() => window.__gemba.open("assessment"));
    const assessment = await page.evaluate(() => document.querySelector("#db")?.innerText || "");
    assert.match(assessment, /658 schema-rendered actions/);
    assert.ok(!/original game remain inspectable/.test(assessment));
  });

  await passes("P5.1", "a v3 record normalises to schema 4", async () => {
    const v3tenant = tenant + "-v3";
    await page.goto(`${base}/blank.html`, { waitUntil: "domcontentloaded" });
    await page.evaluate(async (t) => {
      const key = "conveyor-building-202612-v3:" + t;
      const db = await new Promise((resolve, reject) => {
        const request = indexedDB.open("conveyor-gemba-building-v3", 1);
        request.onupgradeneeded = () => request.result.createObjectStore("worlds");
        request.onsuccess = () => resolve(request.result);
        request.onerror = () => reject(request.error);
      });
      const tx = db.transaction("worlds", "readwrite");
      tx.objectStore("worlds").put(
        {
          rooms: [
            { id: "ceo", level: 0, zone: "strategy", label: "Executive council", role: "CEO", task: "Review strategy.", kind: "council", dept: "", refs: [], fixed: true, agent: "Ada Chen" },
            { id: "pm0", level: 3, zone: "change", label: "Programme office", role: "Programme manager", task: "Govern.", kind: "board", dept: "", refs: ["g0"], fixed: true, agent: "Mira Shah" },
          ],
          portfolios: [{ id: "p0", name: "Enterprise development" }],
          programmes: [{ id: "g0", name: "Market intelligence", p: "p0" }],
          projects: [{ id: "j0", name: "Audience research", g: "g0" }],
          jobs: [{ id: "WP-1", title: "Legacy package", type: "Research", prog: "j0", brief: "Survive the migration.", stage: 1, owner: "team0", assignee: "pm0", art: [], decisions: [], created: Date.now(), asker: "QA" }],
          log: [{ at: Date.now(), by: "QA", text: "legacy record", ref: "" }],
          anda: null,
          katas: [],
          candidates: [],
          chats: {},
          serial: 1,
          revision: 1,
          improvements: {},
          publications: [],
          auto: false,
          lastPull: Date.now(),
          messages: [],
        },
        key,
      );
      await new Promise((resolve) => (tx.oncomplete = resolve));
      db.close();
    }, v3tenant);
    await page.goto(`${base}/game.html?tenant=${v3tenant}`, { waitUntil: "domcontentloaded" });
    await page.waitForFunction(() => window.__gemba?.ready() === true, null, { timeout: 30000 });
    const s = await state(page);
    assert.equal(s.schema, 4, "the record was not normalised to schema 4");
    assert.ok(s.jobs.some((j) => j.id === "WP-1" && j.spec), "the legacy job did not survive");
    assert.ok(s.tranches.length > 0 && s.org.positions.length > 0, "the wall fixtures were not seeded");
    await openWall(page, "kanban", "j0");
  });

  await page.close();
  await browser.close();
  await new Promise((resolve) => server.close(resolve));

  if (errors.length) {
    console.error("page errors:\n" + errors.join("\n"));
    failed += 1;
    checks += 1;
  }
  if (external.length) {
    console.error("external or failed requests:\n" + external.join("\n"));
    failed += 1;
    checks += 1;
  }
  if (failed) {
    console.error(`check-game-surfaces: ${failed} failed of ${checks} checks`);
    process.exit(1);
  }
  console.log(`check-game-surfaces: ${checks} checks passed`);
})().catch(async (error) => {
  console.error(error.stack || String(error));
  // A check that throws before the explicit close must still release the browser and the stub
  // server: Playwright detaches the browser into its own process group, so the design-pack
  // reaper cannot reach it and a failed run would otherwise leave it alive past the step.
  if (browser) {
    try { await browser.close(); } catch {}
  }
  if (server) {
    try { await new Promise((resolve) => server.close(resolve)); } catch {}
  }
  process.exit(1);
});
