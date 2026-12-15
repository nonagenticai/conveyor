import { expect, test, type Page } from "./fixture";

import { createBoardCard, invoke, isDevAuth } from "./helpers";

const baseURL = process.env.BASE_URL ?? "http://127.0.0.1:8931";

/** Swap the dev cookie. The file's storageState is alice (admin of dev-a). */
async function as(page: Page, login: string) {
  const host = new URL(baseURL).hostname;
  await page.context().addCookies([
    { name: "conveyor_dev", value: login, domain: host, path: "/" },
  ]);
}

/**
 * The action manifest with one action removed. The manifest IS the subject of the absent-state
 * scenarios (#1454 P3/P4): the screen must name the missing read, never render an empty success.
 */
async function withoutAction(page: Page, name: string) {
  await page.route(/\/api\/actions$/, async (route) => {
    const response = await route.fetch();
    const body = (await response.json()) as { actions: { name: string }[] };
    body.actions = body.actions.filter((action) => action.name !== name);
    await route.fulfill({ response, json: body });
  });
}

type InFlight = { items: { key: string; name: string }[] };

// read-truth.1 — the count and the set come from portfolio.in_flight, together.
test("the in-flight count and set come from portfolio.in_flight", async ({ page, request }) => {
  const title = `e2e in-flight ${Date.now()}`;
  await createBoardCard(request, title);

  const before = await invoke<InFlight>(request, "portfolio.in_flight", {});
  await page.goto("/portfolio");

  const tile = page.locator(".tile", { hasText: "In flight" }).locator(".tv");
  await expect(tile).toHaveText(String(before.items.length));

  // The set, not only the number: the panel names every server row. The key is matched
  // exactly — one seeded key can be a prefix of another (E2E-PAGING-PROJECT-…-5 vs -50).
  await page.getByTestId("portfolio-tab-in-flight").click();
  const panel = page.locator("#in-flight");
  for (const item of before.items) {
    await expect(panel.getByText(item.key, { exact: true })).toBeVisible();
  }

  // A new project joins the set: the server result and the screen move together.
  await createBoardCard(request, `e2e in-flight later ${Date.now()}`);
  const after = await invoke<InFlight>(request, "portfolio.in_flight", {});
  expect(after.items.length).toBe(before.items.length + 1);
  await page.reload();
  await page.getByTestId("portfolio-tab-overview").click();
  await expect(tile).toHaveText(String(after.items.length));
});

// read-truth.2 — a principal without the action sees the absent state, never a derived count.
test("a manifest without portfolio.in_flight names the absent read", async ({ page }) => {
  await withoutAction(page, "portfolio.in_flight");
  await page.goto("/portfolio");

  const tile = page.locator(".tile", { hasText: "In flight" }).locator(".tv");
  await expect(tile).toHaveText("—");
  await page.getByTestId("portfolio-tab-in-flight").click();
  const panel = page.locator("#in-flight");
  await expect(panel).toContainText("portfolio.in_flight is unavailable to this role");
  await expect(panel).toContainText("no client-derived count");
});

// read-truth.6 — programmes.list absent is "unavailable", granted-but-zero is "empty tenant".
test("programmes.list absent is unavailable, not an empty tenant", async ({ page }) => {
  test.skip(!isDevAuth(), "the deployed suite has one principal; fr-test is a dev seed");

  await withoutAction(page, "programmes.list");
  await page.goto("/programme");
  await expect(page.getByText("programmes.list is unavailable to this role")).toBeVisible();
  await expect(page.getByText("No programmes in this tenant yet.")).toHaveCount(0);

  // A principal WITH the read and zero programmes still sees the empty-tenant copy.
  await page.unroute(/\/api\/actions$/);
  await as(page, "fr-test");
  await page.goto("/programme");
  await expect(page.getByText("No programmes in this tenant yet.")).toBeVisible();
});
