import { expect, test, type Page, type Route } from "./fixture";

import { isDevAuth } from "./helpers";

const baseURL = process.env.BASE_URL ?? "http://127.0.0.1:8931";

/** Swap the dev cookie. The file's storageState is alice (admin of dev-a, NOT platform). */
async function as(page: Page, login: string) {
  const host = new URL(baseURL).hostname;
  await page.context().addCookies([
    { name: "conveyor_dev", value: login, domain: host, path: "/" },
  ]);
}

function output(route: Route, body: unknown) {
  return route.fulfill({
    status: 200,
    contentType: "application/json",
    body: JSON.stringify({ output: body }),
  });
}

/** The action manifest with one action removed: the subject of the absent-state scenario. */
async function withoutAction(page: Page, name: string) {
  await page.route(/\/api\/actions$/, async (route) => {
    const response = await route.fetch();
    const body = (await response.json()) as { actions: { name: string }[] };
    body.actions = body.actions.filter((action) => action.name !== name);
    await route.fulfill({ response, json: body });
  });
}

const updated = new Date(Date.now() - 2 * 60 * 1000).toISOString();

const RUNS = {
  repo: "nonagenticai/conveyor",
  branch: null,
  count: 2,
  runs: [
    {
      name: "ci",
      display_title: "Lint the workspace",
      status: "completed",
      conclusion: "failure",
      html_url: "https://example.invalid/run/1",
      updated_at: updated,
    },
    {
      name: "ci",
      display_title: "Build the image",
      status: "completed",
      conclusion: "success",
      html_url: "https://example.invalid/run/2",
      updated_at: updated,
    },
  ],
};

const FLUX = {
  namespace: "flux-system",
  resource: "kustomizations",
  count: 1,
  items: [
    {
      metadata: { name: "conveyor" },
      status: {
        conditions: [
          {
            type: "Ready",
            status: "False",
            message: "apply failed: forbidden",
            lastTransitionTime: updated,
          },
        ],
      },
    },
  ],
};

// read-truth.3 / read-truth.4 — CI and Flux state come from their actions, on load.
test("a failing CI run is named and the Flux panel carries state and freshness", async ({
  page,
}) => {
  test.skip(!isDevAuth(), "the super-admin persona is a dev seed");
  await page.route("**/api/actions/ops.git_ci_status/invocations", (route) =>
    output(route, RUNS),
  );
  await page.route("**/api/actions/ops.k8s_flux_status/invocations", (route) =>
    output(route, FLUX),
  );
  await as(page, "fr-test");
  await page.goto("/platform");

  const ci = page.locator("#ci-status");
  await expect(ci).toContainText("Lint the workspace");
  await expect(ci).toContainText("failure");
  await expect(ci.getByRole("link", { name: "run" })).toBeVisible();

  const flux = page.locator("#flux-status");
  await expect(flux).toContainText("conveyor");
  await expect(flux).toContainText("apply failed: forbidden");
  // The state carries a last-updated time, so freshness cannot be guessed.
  await expect(flux).toContainText(/\d+ min/);
});

// read-truth.5 — a manifest without ops.git_ci_status leaves CI unavailable and the page intact.
test("a manifest without ops.git_ci_status leaves the rest of the page intact", async ({
  page,
}) => {
  test.skip(!isDevAuth(), "the super-admin persona is a dev seed");
  await withoutAction(page, "ops.git_ci_status");
  await page.route("**/api/actions/ops.k8s_flux_status/invocations", (route) =>
    output(route, FLUX),
  );
  await as(page, "fr-test");
  await page.goto("/platform");

  const ci = page.locator("#ci-status");
  await expect(ci).toContainText("ops.git_ci_status is unavailable to this role");
  await expect(ci.locator("li")).toHaveCount(0);

  // The tenant list and the Flux panel still render.
  await expect(page.locator("table.table tbody tr", { hasText: "kata" })).toHaveCount(1);
  await expect(page.locator("#flux-status")).toContainText("conveyor");
});
