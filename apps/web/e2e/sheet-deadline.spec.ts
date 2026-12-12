import { expect, test, type Page } from "./fixture";

// The one stubbed seam in this file is the subject: a contract read that never answers, and a
// policy read that is slow. Every other call is the real server. The sheet must name the
// deadline instead of holding the operator on "Reading the action's contract…" (measured
// 2026-12-12: a stalled describe held a publish sheet for a 60 s test timeout).

/** Open one action's sheet from the root palette (the banner's Search control). */
async function openAction(page: Page, name: string) {
  await page.getByRole("button", { name: /^Search/ }).first().click();
  const search = page.getByPlaceholder("Search screens and actions…");
  await expect(search).toBeVisible();
  await search.fill(name);
  await page.getByRole("button", { name, exact: true }).first().click();
  await expect(page.getByTestId("action-sheet")).toBeVisible();
}

/** Open one action's sheet from the palette without waiting for its contract to arrive. */
async function openActionRaw(page: Page, name: string) {
  await page.getByRole("button", { name: /^Search/ }).first().click();
  const search = page.getByPlaceholder("Search screens and actions…");
  await expect(search).toBeVisible();
  await search.fill(name);
  await page.getByRole("button", { name, exact: true }).first().click();
}

/** A route handler that never answers in this test's lifetime; the client's deadline is the subject. */
async function stall(route: import("@playwright/test").Route) {
  await new Promise((resolve) => setTimeout(resolve, 25_000));
  await route
    .fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({ output: {} }),
    })
    .catch(() => {});
}

// @verify=sheet-deadline-1
test("a stalled describe names its timeout and renders no form", async ({ page, context }) => {
  await context.route("**/api/actions/actions.describe/invocations", stall);
  await page.goto("/");
  // The action is the one the existing action-sheet spec proves opens from the palette; the
  // stalled contract read is this test's subject. The sheet's root renders only once the
  // contract does, so the pending state is its "Reading…" paragraph.
  await openActionRaw(page, "evals.draw_split");
  await expect(page.getByText("Reading the action's contract…")).toBeVisible({
    timeout: 10_000,
  });

  await expect(page.getByRole("alert")).toContainText("did not answer within 15 s", {
    timeout: 25_000,
  });
  await expect(page.getByRole("button", { name: "Invoke" })).toHaveCount(0);
});

// @verify=sheet-deadline-2
test("the form renders before the destructive policy read resolves", async ({
  page,
  context,
}) => {
  await context.route("**/api/actions/approval_policies.get/invocations", stall);
  await page.goto("/");
  await openAction(page, "wbs.delete");

  const sheet = page.getByTestId("action-sheet");
  await expect(sheet.getByRole("button", { name: "Invoke" })).toBeVisible({
    timeout: 15_000,
  });
  await expect(sheet).not.toContainText("Reading the action's contract…");
  await expect(sheet.getByLabel("id *")).toBeVisible();
});
