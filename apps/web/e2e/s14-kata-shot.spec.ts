import { expect, test } from "./fixture";

// #2069 — the live screen-14 evidence. Runs only under the deployed OIDC harness with
// E2E_SHOT set; it is a one-shot evidence capture, not part of the CI web suite.
const KATA = process.env.E2E_KATA_TENANT ?? "01a226dd-1566-7571-afa7-70619160be27";

test("screen 14 in the kata tenant shows the baseline, the candidate and the verdict", async ({
  page,
}) => {
  test.skip(!process.env.E2E_SHOT, "live screenshot only (E2E_SHOT unset)");

  await page.goto("/evals/improvement");
  await expect(page.getByRole("heading", { name: "Improvement", exact: true })).toBeVisible();

  // The approver holds two memberships; the app's Active tenant select picks `kata` by id.
  // Wait for the kata tenant's own trend response (the app stamps `x-active-tenant` on every
  // call), so the screenshot cannot capture the previous tenant's stale tiles mid-refetch.
  const tenant = page.getByLabel("Active tenant");
  if ((await tenant.inputValue()) !== KATA) {
    const kataTrend = page.waitForResponse(
      (response) => {
        const request = response.request();
        return (
          request.url().includes("/api/actions/benchmark_runs.trend/invocations") &&
          request.headers()["x-active-tenant"] === KATA
        );
      },
      { timeout: 20_000 },
    );
    await tenant.selectOption(KATA);
    await kataTrend;
  }
  await expect(page.getByRole("heading", { name: "Improvement", exact: true })).toBeVisible();

  // The four tiles render only on an Ok trend. Before the S18 iteration the kata tenant has no
  // succeeded run, so there is no table row — the empty message is the "before" evidence.
  await expect(page.locator(".tiles .tile").first()).toBeVisible({ timeout: 20_000 });
  await page.waitForTimeout(500);
  await page.screenshot({
    path: process.env.SHOT_PATH ?? "/tmp/s14-kata.png",
    fullPage: true,
  });
});
