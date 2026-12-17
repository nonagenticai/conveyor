#!/usr/bin/env node
/*
 * claim-screens.cjs — the signed-in screen probe behind `verify-claims.py --screens`.
 *
 * Signs in to the operator console as the designated approver (the password is read from
 * PASSWORD_FILE at run time and never printed), visits every destination named in SCREENS, and
 * writes one evidence record per screen: the API calls it made, whether rows came back, the
 * ribbon the page rendered, the controls it exercised (each safe control clicked, its API
 * outcome and any failure), whether the page declares a published snapshot, console errors and a
 * screenshot.
 *
 * This is the behavioural half of a screen claim. `verify-claims.py --record screen:<key>` reads
 * the JSON this writes; a screen with no API read is not "live", whatever its ribbon says.
 *
 * Run under the browser lease (shell-launched Chrome is invisible to the lease hook):
 *   python3 ~/.claude/scripts/browser-lease.py run --owner claim-screens-$$ --wait 900 -- \
 *     node docs/design/scripts/claim-screens.cjs
 *
 * Env:
 *   BASE           https://conveyor.nonagentic.ai
 *   USERNAME       conveyor-approver
 *   PASSWORD_FILE  a 0600 file holding the password (required)
 *   SCREENS        comma-separated page keys (required; `verify-claims.py --screens` prints them)
 *   OUT            evidence directory (default: a fresh mkdtemp)
 *   INVENTORY      the control inventory from scripts/ci/tests/claim_screens_inventory.py (JSON):
 *                  every `data-v2` control, the manifest action(s) it invokes and its safety
 *                  class (`read`/`write`/`client`). Only `read` controls are clicked for proof;
 *                  a write control is observed as present, never triggered.
 *   CHROME_BIN     override the Chrome binary
 */
"use strict";

const { chromium } = require("playwright-core");
const fs = require("node:fs");
const os = require("node:os");
const path = require("node:path");

const BASE = process.env.BASE || "https://conveyor.nonagentic.ai";
const USERNAME = process.env.USERNAME || "conveyor-approver";
const PASSWORD_FILE = process.env.PASSWORD_FILE;
// The lease owner the runner acquired from browser-lease.py; recorded in the evidence so the
// machine-wide lease that serialised the run is part of the record (SCR.P4.1).
const LEASE_OWNER = process.env.LEASE_OWNER || "";
const SCREENS = (process.env.SCREENS || "").split(",").map((key) => key.trim()).filter(Boolean);
const OUT = process.env.OUT || fs.mkdtempSync(path.join(os.tmpdir(), "claim-screens-"));
const CHROME =
  process.env.CHROME_BIN ||
  (process.platform === "darwin"
    ? "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"
    : undefined);

if (!PASSWORD_FILE || !fs.existsSync(PASSWORD_FILE)) {
  console.error("claim-screens: PASSWORD_FILE is required and must exist");
  process.exit(2);
}
if (SCREENS.length === 0) {
  console.error("claim-screens: SCREENS is required");
  process.exit(2);
}
fs.mkdirSync(OUT, { recursive: true });

const password = fs.readFileSync(PASSWORD_FILE, "utf8").trim();

// The control inventory comes from the manifest (docs/design/data/actions.json) through
// `scripts/ci/tests/claim_screens_inventory.py`, never a hand name list. Only a control whose
// every manifest action is a read verb is clicked against the live tenant; a write control is
// observed as present and never triggered; a client-only control (a tab, a filter, a selection)
// invokes no API and proves nothing, so it is not clicked.
const INVENTORY = (() => {
  try {
    return JSON.parse(process.env.INVENTORY || "{}");
  } catch (error) {
    console.error("claim-screens: INVENTORY is not valid JSON");
    process.exit(2);
  }
})();
const READ_CONTROLS = Object.keys(INVENTORY).filter(
  (token) => INVENTORY[token] && INVENTORY[token].safety === "read",
);
if (READ_CONTROLS.length === 0) {
  console.error("claim-screens: the inventory carries no read-safe control");
  process.exit(2);
}
const MAX_CONTROLS = 8;

const actionsOf = (kind) => (INVENTORY[kind] && INVENTORY[kind].actions) || [];

// A control that opens a detail dialog would leave the modal over the next control and the next
// screen, so every click on it would fail on an intercepting `<dialog>`. Dismiss any open dialog
// after each control and between screens; a blocked click then reflects the control, not the
// previous screen's leftover.
async function dismissDialogs(page) {
  try {
    await page.evaluate(() => {
      for (const dialog of document.querySelectorAll("dialog[open]")) {
        try {
          dialog.close();
        } catch (_) {
          dialog.removeAttribute("open");
        }
      }
    });
  } catch (_) {
    // A navigation may tear the DOM down between the click and this call; nothing to dismiss.
  }
  await page.keyboard.press("Escape").catch(() => {});
  await page.waitForTimeout(100);
}

async function exerciseControls(page) {
  const present = await page.evaluate(
    () => [...document.querySelectorAll("[data-v2]")].filter((el) => el.offsetParent !== null).length,
  );
  const failures = [];
  const exercised = [];
  const attempted = new Set();
  let apiCalls = 0;
  let apiOk = 0;
  for (let i = 0; i < MAX_CONTROLS; i += 1) {
    const candidate = await page.evaluate(
      ({ readSafe, attempted }) => {
        for (const el of document.querySelectorAll("[data-v2]")) {
          if (el.offsetParent === null || el.disabled) continue;
          const kind = el.dataset.v2;
          if (!readSafe.includes(kind)) continue;
          const label = (el.textContent || "").trim().slice(0, 60);
          const key = kind + "|" + label;
          if (attempted.includes(key)) continue;
          return { key, kind, label };
        }
        return null;
      },
      { readSafe: READ_CONTROLS, attempted: [...attempted] },
    );
    if (!candidate) break;
    attempted.add(candidate.key);
    const seen = [];
    const calledActions = new Set();
    const onResponse = (response) => {
      if (response.url().includes("/api/")) seen.push(response.status());
    };
    const onRequest = (request) => {
      const match = String(request.url()).match(/\/api\/actions\/([^/?#]+)\/invocations/);
      if (match) calledActions.add(decodeURIComponent(match[1]));
    };
    page.on("response", onResponse);
    page.on("request", onRequest);
    let threw = null;
    // The page may re-render while we click (async loads). A detached or intercepted element is a
    // probe race, not a screen defect: re-find the first visible control of the same kind and
    // retry once before recording a failure.
    for (let attempt = 0; attempt < 2; attempt += 1) {
      const handle = await page.evaluateHandle(
        ({ kind }) =>
          [...document.querySelectorAll('[data-v2="' + kind + '"]')].find(
            (el) => el.offsetParent !== null && !el.disabled,
          ) || null,
        { kind: candidate.kind },
      );
      const element = handle.asElement();
      if (!element) {
        threw = threw || "the control is not present";
        break;
      }
      try {
        // #2998: wait for the control's API response before ending the click observation. The
        // fixed 700 ms window missed slower actions (architecture.contracts_list, programmes.list
        // and others answered after the listener was removed, leaving a 2xx control recorded with
        // no status). A response settles the click; a client-only control falls back after 5 s.
        const responseWait = page
          .waitForResponse((response) => response.url().includes("/api/"), { timeout: 5000 })
          .catch(() => null);
        await element.click({ timeout: 3000 });
        await responseWait;
        await page.waitForTimeout(150);
        threw = null;
        break;
      } catch (error) {
        threw = String(error && error.message ? error.message : error);
        await page.waitForTimeout(500);
      }
    }
    await dismissDialogs(page);
    page.off("response", onResponse);
    page.off("request", onRequest);
    const ok = seen.filter((status) => status >= 200 && status < 300).length;
    const bad = seen.filter((status) => status >= 400).length;
    apiCalls += seen.length;
    apiOk += ok;
    // #2597: record the action(s) the click actually invoked when the request URL names them;
    // the static inventory mapping remains the fallback for a control that answers locally.
    const intendedActions = actionsOf(candidate.kind);
    const actions = calledActions.size ? [...calledActions].sort() : intendedActions;
    if (threw) {
      failures.push({ control: candidate.kind, label: candidate.label, actions, error: threw });
    } else if (bad) {
      failures.push({
        control: candidate.kind,
        label: candidate.label,
        actions,
        status: seen.find((status) => status >= 400),
        error: `API non-2xx (${seen.join(", ")})`,
      });
    } else {
      exercised.push({
        control: candidate.kind,
        label: candidate.label,
        actions,
        api_statuses: seen,
        api_ok: ok,
      });
    }
  }
  return { present, count: attempted.size, api_calls: apiCalls, api_ok: apiOk, exercised, failures };
}

async function signIn(page) {
  // `load`, then the console's own chip: the chip is inserted by console.js after it fetches
  // /config.json, so it is the one stable sign-in control (measured 2026-12-10).
  // #2998: studio.html loads data/snapshot.js (~21 MB) synchronously before `load`; measured
  // 2026-12-17 at ~200 KB/s over the tailnet, the 60 s goto timed out and overwrote a good probe
  // with a signed-out record. Allow the full snapshot download and the console chip to settle.
  await page.goto(`${BASE}/design/studio.html`, { waitUntil: "load", timeout: 180000 });
  await page.waitForSelector("#console-chip", { timeout: 60000 });
  await page.click("#console-chip");
  await page.waitForURL(/auth\.nonagentic\.ai/, { timeout: 30000 });
  await page.fill("#username", USERNAME);
  await page.fill("#password", password);
  await Promise.all([
    page.waitForURL(/conveyor\.nonagentic\.ai\/design\//, { timeout: 60000 }),
    page.click("#kc-login"),
  ]);
  await page.waitForTimeout(3000);
}

(async () => {
  const browser = await chromium.launch({ executablePath: CHROME, headless: true });
  const context = await browser.newContext({ viewport: { width: 1440, height: 900 } });
  const page = await context.newPage();
  const records = [];
  const globalErrors = [];
  let signedIn = false;
  try {
    await signIn(page);
    signedIn = !/sign in to operate/i.test(await page.content());
    for (const key of SCREENS) {
      const calls = [];
      const errors = [];
      const onResponse = (response) => {
        const url = response.url();
        if (url.includes("/api/")) calls.push({ url, status: response.status() });
      };
      const onError = (error) => errors.push(String(error && error.message ? error.message : error));
      page.on("response", onResponse);
      page.on("pageerror", onError);
      await page.evaluate((hashKey) => {
        window.location.hash = hashKey;
      }, key);
      await page.waitForTimeout(1800);
      // Clear any dialog the previous screen's controls left open before reading this screen.
      await dismissDialogs(page);
      const body = await page.content();
      const ribbon = body.includes("v2-ribbon live")
        ? "live"
        : body.includes("V2 · PROPOSED")
          ? "proposed"
          : body.includes("V1 SURFACE")
            ? "v1"
            : "none";
      const rows = (body.match(/<tr\b/g) || []).length;
      const snapshotPresent = await page.evaluate(() => window.CONVEYOR_SNAPSHOT != null);
      // A page that renders a published snapshot, not the live record, marks it visibly with
      // `data-source="snapshot"` AND names the snapshot revision it renders with
      // `data-snapshot-revision`. Presence alone is not a proof: #2498's open question 1 requires
      // a rendered declaration naming the revision, which the probe matches against the revision
      // of the snapshot actually served. The probe reads the machine-readable marks, never the
      // prose; a page with no revision declaration cannot be proven from a snapshot.
      const snapshot = await page.evaluate(() => {
        const served = window.CONVEYOR_SNAPSHOT;
        const servedRevision =
          served && typeof served === "object"
            ? String(served.git_sha || served.revision || served.payload_sha256 || served.generated_at || "")
            : "";
        const el = document.querySelector('[data-source="snapshot"]');
        const declared =
          el && el.getAttribute("data-snapshot-revision")
            ? String(el.getAttribute("data-snapshot-revision"))
            : "";
        return { declared: !!el, revision: declared, served_revision: servedRevision };
      });
      const snapshotDeclared = snapshot.declared;
      const shot = path.join(OUT, `${key.replace(/[^\w.-]/g, "_")}.png`);
      await page.screenshot({ path: shot, fullPage: false });
      // The load evidence is captured above; the controls are exercised after it so the API
      // count and rows describe the destination's own load, not the probe's clicks. Let the
      // destination's async loads settle first so a control is not clicked mid re-render.
      await page.waitForLoadState("networkidle", { timeout: 8000 }).catch(() => {});
      const controlsExercised = await exerciseControls(page);
      page.off("response", onResponse);
      page.off("pageerror", onError);
      records.push({
        key,
        api_calls: calls.length,
        api_ok: calls.filter((call) => call.status >= 200 && call.status < 300).length,
        api_statuses: calls.map((call) => call.status),
        rows,
        ribbon,
        snapshot_present: snapshotPresent,
        snapshot_declared: snapshotDeclared,
        snapshot_revision: snapshot.revision,
        served_revision: snapshot.served_revision,
        controls_exercised: controlsExercised,
        errors,
        screenshot: shot,
      });
    }
  } catch (error) {
    globalErrors.push(String(error && error.stack ? error.stack : error));
  } finally {
    await context.close();
    await browser.close();
  }
  const evidence = {
    base: BASE,
    username: USERNAME,
    lease_owner: LEASE_OWNER,
    signed_in: signedIn,
    probed_at: new Date().toISOString(),
    screens: records,
    errors: globalErrors,
  };
  const file = path.join(OUT, "screens.json");
  fs.writeFileSync(file, JSON.stringify(evidence, null, 2));
  console.log(`claim-screens: ${records.length} screen(s), signed_in=${signedIn} -> ${file}`);
  if (globalErrors.length) process.exitCode = 1;
})();
