#!/usr/bin/env node
/*
 * claim-screens.cjs — the signed-in screen probe behind `verify-claims.py --screens`.
 *
 * Signs in to the operator console as the designated approver (the password is read from
 * PASSWORD_FILE at run time and never printed), visits every destination named in SCREENS, and
 * writes one evidence record per screen: the API calls it made, whether rows came back, the
 * ribbon the page rendered, console errors and a screenshot.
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

async function signIn(page) {
  // `load`, then the console's own chip: the chip is inserted by console.js after it fetches
  // /config.json, so it is the one stable sign-in control (measured 2026-12-10).
  await page.goto(`${BASE}/design/studio.html`, { waitUntil: "load", timeout: 60000 });
  await page.waitForSelector("#console-chip", { timeout: 30000 });
  await page.click("#console-chip");
  await page.waitForURL(/auth\.nonagentic\.ai/, { timeout: 20000 });
  await page.fill("#username", USERNAME);
  await page.fill("#password", password);
  await Promise.all([
    page.waitForURL(/conveyor\.nonagentic\.ai\/design\//, { timeout: 30000 }),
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
      const shot = path.join(OUT, `${key.replace(/[^\w.-]/g, "_")}.png`);
      await page.screenshot({ path: shot, fullPage: false });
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
