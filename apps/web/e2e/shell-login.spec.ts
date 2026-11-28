import { expect, test, type Page } from "./fixture";

import { isDevAuth } from "./helpers";

// S12 §6 step 1. Two real modes, no mocked API: the default context carries a credential (the
// dev cookie locally, a Keycloak SSO session against a deployed app), the second deliberately
// has none.

const oidc = !process.env.DEV_AUTH_TOKEN;
const baseURL = process.env.BASE_URL ?? "http://127.0.0.1:8931";

/** Swap the dev cookie. The file's storageState is alice; fr-test is the platform admin. */
async function as(page: Page, login: string) {
  const host = new URL(baseURL).hostname;
  await page.context().addCookies([
    { name: "conveyor_dev", value: login, domain: host, path: "/" },
  ]);
}

test("a credential lands on Today", async ({ page }) => {
  await page.goto("/");
  await expect(page.getByRole("heading", { name: "Today" })).toBeVisible();
  await expect(page.getByText("Waiting on you")).toBeVisible();
  await expect(page.getByText("Runs that stopped")).toBeVisible();
  // /api/me answered: the shell knows who is signed in.
  await expect(page.locator(".who")).not.toHaveText("");
  // A load failure is its own panel; the happy path must not show it.
  await expect(page.locator(".problem")).toHaveCount(0);
});

test("a browser without a credential gets the sign-in gate", async ({ browser, baseURL }) => {
  const context = await browser.newContext({ baseURL, storageState: { cookies: [], origins: [] } });
  const page = await context.newPage();
  await page.goto("/");
  await expect(page.getByRole("heading", { name: "Sign in" })).toBeVisible();
  if (oidc) {
    // A deployed config never offers the development form.
    await expect(page.getByRole("button", { name: "Continue with Keycloak" })).toBeVisible();
    await expect(page.getByLabel("Development login")).toHaveCount(0);
  } else {
    await expect(page.getByLabel("Development login")).toBeVisible();
    // The form is the real path a person takes: the server writes the dev cookie and the page
    // reloads into an authenticated boot (proved here, not assumed from the stored cookie).
    await page.getByLabel("Development login").fill("alice");
    await page.getByRole("button", { name: "Sign in (dev)" }).click();
    await expect(page.getByRole("heading", { name: "Today" })).toBeVisible({ timeout: 10_000 });
  }
  await context.close();
});

test("a tenant with nothing waiting says so on Today", async ({ page }) => {
  // fr-test's platform tenants (kata/execution) hold no approval and no failed/running run for
  // the whole suite: the copilot's turn writes a conversation and an inference row, never a run.
  test.skip(!isDevAuth(), "the deployed suite has one principal; fr-test is a dev seed");
  await as(page, "fr-test");
  await page.goto("/");
  await expect(page.getByRole("heading", { name: "Today" })).toBeVisible();
  // Each panel is the screen's own Empty, not a blank region.
  await expect(page.getByText("No pending decisions.")).toBeVisible();
  await expect(page.getByText("Nothing is stuck.")).toBeVisible();
  await expect(page.locator(".row-card")).toHaveCount(0);
  await expect(page.locator(".problem")).toHaveCount(0);
});
