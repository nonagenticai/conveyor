// Temporary: three screenshots of the studio shell for #1441's PR body. Not committed.
import { chromium } from "playwright";

const BASE = process.env.BASE_URL ?? "http://127.0.0.1:8930";
const login = (process.env.DEV_AUTH_TOKEN ?? "dev:alice").replace(/^dev:/, "");

const browser = await chromium.launch();
const state = {
  cookies: [{ name: "conveyor_dev", value: login, domain: "127.0.0.1", path: "/" }],
  origins: [],
};

async function shot(name, viewport, prep) {
  const ctx = await browser.newContext({ baseURL: BASE, viewport, storageState: state });
  const page = await ctx.newPage();
  await page.goto("/");
  await page.locator("main.content > .page").waitFor({ state: "visible" });
  await page.waitForTimeout(600);
  if (prep) await prep(page);
  await page.screenshot({ path: `/tmp/${name}.png`, fullPage: false });
  await ctx.close();
}

await shot("studio-light", { width: 1280, height: 900 });
await shot("studio-dark", { width: 1280, height: 900 }, async (page) => {
  await page.getByRole("button", { name: "Switch color theme" }).click();
  await page.waitForTimeout(400);
});
await shot("studio-390", { width: 390, height: 844 }, async (page) => {
  await page.getByRole("button", { name: "Toggle navigation" }).click();
  await page.waitForTimeout(400);
});

await browser.close();
console.log("wrote /tmp/studio-light.png /tmp/studio-dark.png /tmp/studio-390.png");
