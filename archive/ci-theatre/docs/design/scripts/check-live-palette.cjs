// @verify=RESTYLE.5 — live palette check: the deployed design pack carries the nonagentic.ai identity colours.
//
// Opt-in by design: without CONVEYOR_LIVE_BASE this check skips (exit 0), so an offline gate
// never reaches the network. Run it against the live origin with, e.g.:
//
//   CONVEYOR_LIVE_BASE=https://conveyor.nonagentic.ai node docs/design/scripts/check-live-palette.cjs
//
// The default target — when a caller asks for the live check without naming an origin — is
// https://conveyor.nonagentic.ai, hence the skip line names it.
const { chromium } = require("playwright-core");

const base = process.env.CONVEYOR_LIVE_BASE;
if (!base) {
  console.log(
    "SKIP check-live-palette: CONVEYOR_LIVE_BASE is unset (default target https://conveyor.nonagentic.ai)",
  );
  process.exit(0);
}

// A realistic desktop Chrome UA: the live edge (Cloudflare) serves the pack to browsers, and a
// bare headless token is refused or challenged.
const UA =
  "Mozilla/5.0 (Macintosh; Intel Mac OS X 10_15_7) AppleWebKit/537.36 (KHTML, like Gecko) Chrome/155.0.0.0 Safari/537.36";

const target = base.replace(/\/+$/, "") + "/design/studio.html";

let browser;
(async () => {
  browser = await chromium.launch({
    executablePath:
      process.env.CHROME_BIN ||
      (process.platform === "darwin"
        ? "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome"
        : undefined),
    headless: true,
  });
  const page = await browser.newPage({
    userAgent: UA,
    viewport: { width: 1440, height: 1000 },
    deviceScaleFactor: 1,
  });
  const origin = new URL(target).origin;
  const external = [];
  page.on("request", (r) => {
    const url = r.url();
    if (/^(blob:|data:)/.test(url)) return;
    if (new URL(url).origin !== origin) external.push(url);
  });

  const failures = [];
  const ok = (value, label) => {
    console.log((value ? "PASS " : "FAIL ") + label);
    if (!value) failures.push(label);
  };

  // The page sync-loads its data (measured 2026-12-14: snapshot.js 19.7 MB in 53 s and
  // standards.js 14.2 MB in 18 s from this box), so "load" is not achievable inside a
  // network-independent timeout. "commit" returns at the response, then we wait for the body to
  // exist and take the palette's computed style — which is all this check asserts.
  const response = await page.goto(target, {
    waitUntil: "commit",
    timeout: 60000,
  });
  ok(
    Boolean(response && response.status() === 200),
    `live ${target} responds 200`,
  );
  await page.waitForFunction(
    () => {
      const bg = getComputedStyle(document.body).backgroundColor;
      return document.body && bg && bg !== "rgba(0, 0, 0, 0)" && bg !== "transparent";
    },
    null,
    { timeout: 180000 },
  );
  const colours = await page.evaluate(() => {
    const body = getComputedStyle(document.body);
    return { background: body.backgroundColor, color: body.color };
  });
  ok(
    colours.background === "rgb(251, 249, 243)",
    `live body background is #FBF9F3 (got ${colours.background})`,
  );
  ok(
    colours.color === "rgb(28, 30, 25)",
    `live body colour is #1C1E19 (got ${colours.color})`,
  );
  ok(
    external.length === 0,
    "no request leaves the target origin: " + external.join("; "),
  );

  await browser.close();
  if (failures.length) {
    console.log(`FAIL check-live-palette: ${failures.length} failed check(s)`);
    process.exit(1);
  }
  console.log("check-live-palette: the live pack carries the identity palette");
})().catch(async (e) => {
  console.error("FAIL check-live-palette: " + (e && e.message ? e.message : e));
  if (browser) {
    try {
      await browser.close();
    } catch {}
  }
  process.exit(1);
});
