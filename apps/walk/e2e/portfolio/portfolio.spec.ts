import { expect, test } from "@playwright/test";

// The exemplar destination: the read, the empty state, a create with Idempotency-Key, an
// update with If-Match, and the server's refusal shown verbatim. Serial: the rows accumulate.

test.describe.configure({ mode: "serial" });

const unique = () => `Walk programme ${Date.now()}-${Math.floor(Math.random() * 1000)}`;

// @verify=walk-e2e-stable.1 — the populated room renders the Programmes and the Solo projects
// tables together, so the read asserts a visible table rather than exactly one.
test("the Portfolio read renders with its empty or populated state", async ({ page }) => {
  await page.goto("/portfolio");
  await expect(page.getByRole("heading", { name: "Portfolio", exact: true })).toBeVisible();
  await expect(page.locator(".problem")).toHaveCount(0);
  const empty = page.getByText(
    /No programmes yet|No portfolios yet|No programmes in this portfolio/,
  );
  if ((await empty.count()) > 0 && (await empty.first().isVisible())) {
    await expect(empty.first()).toBeVisible();
  } else {
    // #1539. The populated room renders the Programmes table and the Solo projects table
    // (portfolio.js), so the role resolves two legitimate tables; the read asserts a visible
    // table, not exactly one.
    await expect(page.getByRole("table").first()).toBeVisible();
  }
});

test("the portfolio room lists portfolios and the selected portfolio's members", async ({ page }) => {
  await page.goto("/portfolio");
  await expect(page.getByRole("heading", { name: "Portfolios" })).toBeVisible();
  const empty = page.getByText("No portfolios yet", { exact: false });
  if (await empty.isVisible()) {
    await expect(empty).toBeVisible();
    return;
  }
  await expect(page.getByRole("heading", { name: "Programmes" })).toBeVisible();
  await expect(page.getByRole("heading", { name: "Solo projects" })).toBeVisible();
});

test("a create carries Idempotency-Key, refetches, and a duplicate is refused verbatim", async ({
  page,
}) => {
  const name = unique();
  await page.goto("/portfolio");
  await page.getByRole("button", { name: /New programme|Create the first programme/ }).first().click();
  const dialog = page.getByRole("dialog", { name: "New programme" });
  await expect(dialog).toBeVisible();
  // #1028: a sheet with fields starts at its first field, not at the Close button.
  await expect(dialog.getByLabel(/Name/)).toBeFocused();
  const created = page.waitForRequest(
    (request) => request.url().includes("/api/actions/programmes.create/invocations"),
  );
  await dialog.getByLabel(/Name/).fill(name);
  await dialog.getByRole("button", { name: "Submit" }).click();
  const request = await created;
  expect(request.headers()["idempotency-key"]).toBeTruthy();
  await expect(page.getByRole("link", { name })).toBeVisible();

  // The same create again: the server's refusal is displayed, the sheet stays open.
  await page.getByRole("button", { name: "New programme" }).click();
  const duplicate = page.getByRole("dialog", { name: "New programme" });
  await duplicate.getByLabel(/Name/).fill(name);
  await duplicate.getByRole("button", { name: "Submit" }).click();
  const error = duplicate.locator(".form-error");
  await expect(error).not.toHaveText("");
  await expect(duplicate).toBeVisible();
  await duplicate.getByRole("button", { name: "Close" }).click();
});

test("an update carries If-Match and refetches the new name", async ({ page }) => {
  const name = unique();
  await page.goto("/portfolio");
  await page.getByRole("button", { name: /New programme|Create the first programme/ }).first().click();
  const create = page.getByRole("dialog", { name: "New programme" });
  await create.getByLabel(/Name/).fill(name);
  await create.getByRole("button", { name: "Submit" }).click();
  const row = page.getByRole("row", { name: new RegExp(name) });
  await expect(row).toBeVisible();

  await row.getByRole("button", { name: "Edit" }).click();
  const edit = page.getByRole("dialog", { name: new RegExp(`Edit ${name}`) });
  await expect(edit).toBeVisible();
  const updated = page.waitForRequest(
    (request) => request.url().includes("/api/actions/programmes.update/invocations"),
  );
  const renamed = `${name} v2`;
  await edit.getByLabel(/Name/).fill(renamed);
  await edit.getByRole("button", { name: "Submit" }).click();
  expect((await updated).headers()["if-match"]).toBeTruthy();
  await expect(page.getByRole("link", { name: renamed })).toBeVisible();
});

// #1028: the client's detail links are plain anchors. Before the router intercepted them the
// document reloaded, and on the game host the memory-only token meant the sign-in gate returned.
test("a detail link navigates inside the SPA without a document load", async ({ page }) => {
  await page.addInitScript(() => {
    (window as any).__docLoads = ((window as any).__docLoads ?? 0) + 1;
  });
  const name = unique();
  await page.goto("/portfolio");
  await page.getByRole("button", { name: /New programme|Create the first programme/ }).first().click();
  const dialog = page.getByRole("dialog", { name: "New programme" });
  await dialog.getByLabel(/Name/).fill(name);
  await dialog.getByRole("button", { name: "Submit" }).click();
  const link = page.getByRole("link", { name });
  await expect(link).toBeVisible();
  const before = await page.evaluate(() => (window as any).__docLoads);
  await link.click();
  await expect(page).toHaveURL(/\/portfolio\/[0-9a-f-]{36}$/);
  const after = await page.evaluate(() => (window as any).__docLoads);
  expect(after).toBe(before);

  // A target=_blank link belongs to the browser; the router must not swallow it.
  await page.evaluate(() => {
    const anchor = document.createElement("a");
    anchor.id = "blank-link";
    anchor.href = "/portfolio";
    anchor.target = "_blank";
    anchor.textContent = "blank";
    document.body.append(anchor);
  });
  const mainUrl = page.url();
  const [popup] = await Promise.all([page.waitForEvent("popup"), page.click("#blank-link")]);
  expect(page.url()).toBe(mainUrl);
  await popup.close();
});

test("a signed-out 401 is a sign-in gate, not a blank screen", async ({ page }) => {
  await page.goto("/portfolio");
  await page.evaluate(() => {
    document.cookie = "conveyor_dev=; Max-Age=0; Path=/";
  });
  await page.goto("/portfolio");
  await expect(page.getByRole("heading", { name: "Sign in" })).toBeVisible();
});
