import { expect, test } from "./fixture";

// T18-1 P1/P2 + #1441 P1: the studio shell. The seven nav groups, the permitted destinations,
// the design pack's frame (sidebar / top bar / statusbar), the theme switch and the mobile
// off-canvas navigation. The shell is the one DOM the migration changes wholesale.

test("the shell shows the seven nav groups and the permitted destinations", async ({ page }) => {
  await page.goto("/");
  await expect(page.getByRole("heading", { name: "Today" })).toBeVisible();
  const groups = page.locator(".sidebar .nav-label");
  await expect(groups).toHaveText([
    "Portfolio & plan",
    "Organisation",
    "Procedures & authoring",
    "Govern & design",
    "Knowledge & memory",
    "Measure & improve",
    "Operations",
  ]);
  // The destinations whose reads the tenant can make are links.
  await expect(page.getByRole("link", { name: "Portfolio" })).toBeVisible();
  await expect(page.getByRole("link", { name: "Programme" })).toBeVisible();
  // A gated destination (super-admin only) is not announced to this tenant admin.
  await expect(page.getByRole("link", { name: "Platform" })).toHaveCount(0);
});

test("the shell carries the design pack's frame", async ({ page }) => {
  await page.goto("/");

  // The brand lives in the sidebar, not the top bar (studio.html's shell).
  const brand = page.locator(".sidebar .brand");
  await expect(brand).toBeVisible();
  await expect(brand.locator(".brand-word")).toHaveText("Conveyor");

  // The tenant switch is the sidebar's, still named for assistive tech.
  const tenant = page.locator(".sidebar").getByLabel("Active tenant");
  await expect(tenant).toBeVisible();

  // The top bar is a breadcrumb + actions; the page is the pack's `.page` inside `main`.
  await expect(page.locator(".topbar .breadcrumb")).toBeVisible();
  await expect(page.locator(".topbar").getByRole("button", { name: "Open the command palette" })).toBeVisible();
  await expect(page.locator("main.content > .page[data-ds='studio']")).toBeVisible();
  await expect(page.locator("footer.statusbar")).toBeVisible();
});

test("the theme switch flips the root attribute and survives a reload", async ({ page }) => {
  await page.goto("/");
  const root = page.locator("html");
  const before = (await root.getAttribute("data-theme")) ?? "light";
  const after = before === "dark" ? "light" : "dark";

  await page.getByRole("button", { name: "Switch color theme" }).click();
  await expect(root).toHaveAttribute("data-theme", after);

  await page.reload();
  await expect(root).toHaveAttribute("data-theme", after);
});

test("at 390px the sidebar is off-canvas and the menu button opens it", async ({ page }) => {
  await page.setViewportSize({ width: 390, height: 844 });
  await page.goto("/");

  const sidebar = page.locator(".sidebar");
  const box = async () => (await sidebar.boundingBox())!;
  // Fully translated off the left edge: nothing of it is on screen.
  expect((await box()).x + (await box()).width).toBeLessThanOrEqual(0);

  await page.getByRole("button", { name: "Toggle navigation" }).click();
  await expect.poll(async () => (await box()).x).toBe(0);
  await expect(page.locator(".nav-scrim")).toBeVisible();

  // The open sidebar covers the left 230px; click the scrim beyond it.
  await page.locator(".nav-scrim").click({ position: { x: 330, y: 420 } });
  await expect.poll(async () => (await box()).x + (await box()).width).toBeLessThanOrEqual(0);
});

test("at 1280px the sidebar is the design pack's 214px rail", async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto("/");
  const box = await page.locator(".sidebar").boundingBox();
  expect(box).not.toBeNull();
  expect(Math.round(box!.width)).toBe(214);
});

test("a signed-out V2 route gets the sign-in gate", async ({ browser, baseURL }) => {
  const context = await browser.newContext({
    baseURL,
    storageState: { cookies: [], origins: [] },
  });
  const page = await context.newPage();
  await page.goto("/portfolio");
  await expect(page.getByRole("heading", { name: "Sign in" })).toBeVisible();
  await context.close();
});

test("the last gated V2 destination now renders its real screen", async ({ page }) => {
  // /organisation became the real screen in T18-2 and /tools in T18-4; /knowledge was the last
  // honest gate (T8 · T15) until T18-5 replaced it with the knowledge-design workbench. No V2
  // destination renders a "not yet live" gate now.
  await page.goto("/knowledge");
  await expect(page.locator('[data-testid="knowledge-design"]')).toBeVisible();
  for (const path of ["/design/adm", "/architecture", "/knowledge/sources", "/knowledge/memory", "/measure"]) {
    await page.goto(path);
    await expect(page.getByText("Not yet live")).toHaveCount(0);
  }
});
