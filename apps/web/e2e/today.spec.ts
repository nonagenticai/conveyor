import { expect, test, type Page } from "./fixture";

// Today is the reference page of the studio design-system migration: the root carries
// `data-ds="studio"` and the page follows the pack's `.page` / `.page-head` / `.metrics` /
// `.panel` idiom. These tests pin the idiom, not invented data: every number is asserted
// against the same read the screen renders.

const baseURL = process.env.BASE_URL ?? "http://127.0.0.1:8931";

/** Swap the dev cookie. The file's storageState is alice; bob is the empty tenant. */
async function as(page: Page, login: string) {
  const host = new URL(baseURL).hostname;
  await page.context().addCookies([
    { name: "conveyor_dev", value: login, domain: host, path: "/" },
  ]);
}

test("the page head carries the studio scaffold", async ({ page }) => {
  await page.goto("/");

  const root = page.locator('.page[data-ds="studio"]');
  await expect(root).toBeVisible();
  await expect(root.getByRole("heading", { name: "Today", level: 1 })).toBeVisible();

  // The eyebrow names the tenant line, and the greeting is the subtitle.
  const head = root.locator(".page-head");
  await expect(head).toHaveCount(1);
  await expect(head.locator(".eyebrow")).toBeVisible();
  await expect(head.locator(".eyebrow")).toContainText("Tenant workspace");
  await expect(head.locator("p")).toHaveText(/Good (morning|afternoon|evening), .+/);

  // The metrics strip is a real layout region with real tiles.
  const metrics = root.locator(".metrics");
  await expect(metrics).toHaveCount(1);
  await expect(metrics.locator(".metric")).toHaveCount(3);
  await expect(metrics.locator(".metric .metric-number").first()).toBeVisible();
});

test("the approvals and runs panels use the panel idiom", async ({ page }) => {
  await page.goto("/");
  await expect(page.locator('.page[data-ds="studio"]')).toBeVisible();

  const panels = page.locator(".page .panel");
  await expect(panels).toHaveCount(2);
  await expect(page.getByRole("heading", { name: "Waiting on you" })).toBeVisible();
  await expect(page.getByRole("heading", { name: "Runs that stopped or are in flight" })).toBeVisible();

  for (const name of ["Waiting on you", "Runs that stopped or are in flight"]) {
    const panel = page.locator(".panel", {
      has: page.getByRole("heading", { name }),
    });
    await expect(panel.locator(".panel-head")).toHaveCount(1);
    await expect(panel.locator(".panel-head .badge")).toHaveCount(1);
    await expect(panel.locator(".panel-body")).toHaveCount(1);
  }

  // Rows, when the read returns any, are expressed with studio type classes.
  const body = page
    .locator(".panel", { has: page.getByRole("heading", { name: "Waiting on you" }) })
    .locator(".panel-body");
  const rows = body.locator(".row-card");
  const empty = body.locator(".empty");
  await expect(rows.or(empty).first()).toBeVisible();
  if ((await rows.count()) > 0) {
    await expect(rows.first().locator(".mono, .muted").first()).toBeVisible();
  }
});

test("an empty read renders the honest empty state and no invented row", async ({ page }) => {
  await as(page, "bob"); // dev-b: the second seeded tenant, not the primary fixture tenant
  await page.goto("/");

  await expect(page.locator('.page[data-ds="studio"]')).toBeVisible();
  // The panels render only once the reads land; wait for them before counting.
  await expect(page.getByRole("heading", { name: "Waiting on you" })).toBeVisible();
  await expect(page.getByRole("heading", { name: "Runs that stopped or are in flight" })).toBeVisible();
  await expect(page.locator(".problem")).toHaveCount(0);

  // The invariant, whatever this tenant holds: a panel with no row renders the empty message,
  // a panel with rows renders none, and the panel's badge counts exactly its rows.
  for (const name of ["Waiting on you", "Runs that stopped or are in flight"]) {
    const panel = page.locator(".panel", { has: page.getByRole("heading", { name }) });
    const body = panel.locator(".panel-body");
    const rows = await body.locator(".row-card").count();
    const empty = await body.locator(".empty").count();
    expect(empty, `${name}: empty state iff no row`).toBe(rows === 0 ? 1 : 0);
    await expect(panel.locator(".panel-head .badge")).toHaveText(String(rows));
  }
});

test("Refresh refetches and the decisions metric matches the panel", async ({ page }) => {
  await page.goto("/");

  const refresh = page
    .locator(".page-head .row")
    .getByRole("button", { name: "Refresh" });
  await expect(refresh).toBeVisible();
  await refresh.click();
  await expect(page.locator(".problem")).toHaveCount(0);

  // The tile counts the same read the approvals panel renders: its badge.
  const panel = page.locator(".panel", {
    has: page.getByRole("heading", { name: "Waiting on you" }),
  });
  const badge = await panel.locator(".panel-head .badge").innerText();
  const decisions = page.locator(".metrics .metric").filter({
    has: page.locator(".label", { hasText: "Decisions waiting" }),
  });
  await expect(decisions.locator(".metric-number")).toHaveText(badge);
});
