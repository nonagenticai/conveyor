import { expect, test } from "./fixture";

// #2069 — the live screen-14 evidence. Runs only under the deployed OIDC harness with
// E2E_SHOT set; it is a one-shot evidence capture, not part of the CI web suite.
const KATA = process.env.E2E_KATA_TENANT ?? "01a226dd-1566-7571-afa7-70619160be27";

test("screen 14 in the kata tenant shows the baseline, the candidate and the verdict", async ({
  page,
}) => {
  test.skip(!process.env.E2E_SHOT, "live screenshot only (E2E_SHOT unset)");

  await page.goto("/evals/improvement");
  // A cold context can outlive the default 10s expect on the first load (run 2, 2026-12-10).
  // Retry the navigation once, then allow a longer window; the assertion itself is unchanged.
  const heading = page.getByRole("heading", { name: "Improvement", exact: true });
  try {
    await expect(heading).toBeVisible({ timeout: 20_000 });
  } catch {
    await page.goto("/evals/improvement");
    await expect(heading).toBeVisible({ timeout: 30_000 });
  }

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
  await expect(heading).toBeVisible();

  // The Suite picker's DOM value defaults to its first option before the app's own suite signal
  // is set, so a capture taken here races the trend: the tiles can still show the empty
  // `suite = None` state (run 3, 2026-12-11). Pin the suite with a change event and wait until
  // the Baseline tile leaves "none" — the screenshot must not capture the pre-fetch state.
  const suite = page.getByLabel("Suite");
  const firstSuite = suite.locator("option").first();
  await expect(firstSuite).toBeAttached({ timeout: 20_000 });
  const kataSuite = await firstSuite.getAttribute("value");
  if (kataSuite) await suite.selectOption(kataSuite);
  await page.waitForFunction(
    () => {
      const tile = document.querySelector(".tiles .tile");
      return tile !== null && !tile.textContent?.includes("none");
    },
    undefined,
    { timeout: 30_000 },
  );

  await expect(page.locator(".tiles .tile").first()).toBeVisible({ timeout: 20_000 });
  await page.waitForTimeout(1_000);
  await page.screenshot({
    path: process.env.SHOT_PATH ?? "/tmp/s14-kata.png",
    fullPage: true,
  });
});
