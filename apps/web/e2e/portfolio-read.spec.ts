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

// #2735 PORT1.1 — the portfolio's metering panel renders the programme's measured spend and
// names its manifest gate when the read is absent; it never renders a zero dollar.
test("@verify=PORT1.1 the portfolio metering panel renders programme spend and names an absent read", async ({
  page,
  request,
}) => {
  const tag = Date.now();
  const programme = await invoke<{ id: string }>(request, "programmes.create", {
    name: `Metering programme ${tag}`,
  });
  const other = await invoke<{ id: string }>(request, "programmes.create", {
    name: `Other metering programme ${tag}`,
  });
  const until = new Date().toISOString();
  const since = new Date(Date.now() - 30 * 24 * 60 * 60 * 1000).toISOString();
  const row = (
    bucket: string,
    calls: number,
    priced: number,
    unpriced: number,
    cost: string,
  ) => ({
    bucket,
    calls,
    prompt_tokens: 0,
    completion_tokens: 0,
    hits: 0,
    writes: 0,
    misses: 0,
    unknown: 0,
    hit_ratio: 0,
    cost_usd: cost,
    priced_calls: priced,
    unpriced_calls: unpriced,
    latency_ms: 0,
    tool_calls: 0,
    tool_cost_usd: "0.000000",
    unit: null,
    units: null,
  });

  // Given inference usage rows for a programme (and another programme plus an unattributed
  // bucket), the screen reads the programme dimension from inference_usage.report.
  await page.route("**/api/actions/inference_usage.report/invocations", async (route) => {
    const body = route.request().postDataJSON() as { input?: { group_by?: string } } | null;
    if (body?.input?.group_by === "programme") {
      await route.fulfill({
        status: 200,
        contentType: "application/json",
        body: JSON.stringify({
          output: {
            group_by: "programme",
            since,
            until,
            rows: [
              row(programme.id, 4, 4, 0, "12.340000"),
              row(other.id, 2, 2, 0, "99.000000"),
              row("unattributed", 2, 0, 2, "0.000000"),
            ],
          },
        }),
      });
      return;
    }
    await route.continue();
  });

  // When the operator opens the selected programme's portfolio ...
  await page.goto(`/portfolio/${programme.id}`);
  await expect(page.getByRole("heading", { name: "Portfolio", exact: true })).toBeVisible();

  // Then the metering panel renders the measured spend, scoped to that programme.
  const panel = page.getByTestId("portfolio-metering-panel");
  await expect(panel).toBeVisible();
  const meteringRow = panel.locator(`tr[data-programme-id="${programme.id}"]`);
  await expect(meteringRow).toBeVisible();
  await expect(meteringRow).toContainText("$12.340000");
  await expect(meteringRow).toContainText("4 priced");
  await expect(panel).not.toContainText(`Other metering programme ${tag}`);
  await expect(panel).not.toContainText("$99.000000");
  await expect(panel).not.toContainText("$0");

  // And an absent read names its gate, never zero.
  await page.unroute("**/api/actions/inference_usage.report/invocations");
  await withoutAction(page, "inference_usage.report");
  await page.goto(`/portfolio/${programme.id}`);
  const gate = page.getByTestId("portfolio-metering-gate");
  await expect(gate).toBeVisible();
  await expect(gate).toContainText("inference_usage.report is not in this role's manifest");
  await expect(page.getByTestId("portfolio-metering")).toHaveCount(0);
  await expect(page.getByTestId("portfolio-metering-panel")).not.toContainText("$0");
});

// #4649 PORTFOLIO422.1 — the unscoped Portfolio view opens in a workspace with a portfolio and
// makes no 422 action call; the supplementary read is the walk screen's programmes.list.
test("@verify=PORTFOLIO422.1 the unscoped Portfolio view opens with a portfolio and no 422 action call", async ({
  page,
  request,
}) => {
  const tag = Date.now();
  await invoke(request, "portfolios.create", {
    key: `e2e-pf-${tag}`,
    name: `E2E portfolio ${tag}`,
  });

  const refused: string[] = [];
  page.on("response", (response) => {
    if (/\/api\/actions\/.+\/invocations$/.test(response.url()) && response.status() === 422) {
      refused.push(`${response.url()} ${response.status()}`);
    }
  });

  await page.goto("/portfolio");
  await expect(page.getByTestId("portfolio-overview")).toBeVisible();
  await expect(page.getByText("Loading…")).toHaveCount(0);

  // The portfolio is shown, not an empty tenant.
  await page.getByTestId("portfolio-tab-programme").click();
  const portfoliosPanel = page.getByTestId("portfolio-programme");
  await expect(
    portfoliosPanel.getByRole("heading", { name: "Portfolios", exact: true }),
  ).toBeVisible();
  await expect(portfoliosPanel).not.toContainText("No first-class portfolios in this tenant yet.");
  await expect(portfoliosPanel.locator("table").first().locator("tbody tr").first()).toBeVisible();

  // The supplementary walk read is programmes.list, never a schema-refused programmes.get.
  const reads = page.getByTestId("walk-reads");
  await expect(reads.getByTestId("walk-read-row")).toContainText("programmes.list ·");
  await expect(reads).not.toContainText("programmes.get");
  expect(refused).toEqual([]);
});

// #4649 PORTFOLIO422.2 — the programme-scoped Portfolio view reads programmes.get with the
// route's programme id, answered 200, and no action call is answered 422.
test("@verify=PORTFOLIO422.2 the scoped Portfolio view reads programmes.get with the route's programme id", async ({
  page,
  request,
}) => {
  const tag = Date.now();
  const programme = await invoke<{ id: string }>(request, "programmes.create", {
    name: `Scoped portfolio programme ${tag}`,
  });

  const calls: { input: unknown; status: number }[] = [];
  const refused: string[] = [];
  page.on("response", (response) => {
    const url = response.url();
    if (!/\/api\/actions\/.+\/invocations$/.test(url)) return;
    if (response.status() === 422) refused.push(`${url} ${response.status()}`);
    if (url.endsWith("/api/actions/programmes.get/invocations")) {
      const body = (response.request().postDataJSON() ?? {}) as { input?: unknown };
      calls.push({ input: body.input, status: response.status() });
    }
  });

  await page.goto(`/portfolio/${programme.id}`);
  await expect(page.getByTestId("portfolio-overview")).toBeVisible();
  await expect(page.getByText("Loading…")).toHaveCount(0);

  const reads = page.getByTestId("walk-reads");
  // programmes.get answers one ProgrammeOut object, not a page: rows() yields [], so a
  // successful read renders `programmes.get · 0 row(s)` and a refusal renders its message.
  await expect(reads.getByTestId("walk-read-row")).toContainText("programmes.get · 0 row(s)");
  expect(calls).toEqual([{ input: { id: programme.id }, status: 200 }]);
  expect(refused).toEqual([]);
});

// #4649 PORTFOLIO422.3 — a programmes.get that still answers 422 shows the error with the field
// named beside the rendered portfolio; the view never stays on Loading.
test("@verify=PORTFOLIO422.3 a failing programmes.get shows the error state beside the rendered portfolio", async ({
  page,
  request,
}) => {
  const tag = Date.now();
  const programme = await invoke<{ id: string }>(request, "programmes.create", {
    name: `Failing portfolio programme ${tag}`,
  });

  await page.route("**/api/actions/programmes.get/invocations", async (route) => {
    await route.fulfill({
      status: 422,
      contentType: "application/problem+json",
      body: JSON.stringify({
        type: "action-invalid-input",
        title: "invalid action input",
        status: 422,
        detail: "the input does not match the action schema",
        errors: [{ field: "id", code: "required", detail: "is required [required]" }],
      }),
    });
  });

  await page.goto(`/portfolio/${programme.id}`);
  await expect(page.getByTestId("portfolio-overview")).toBeVisible();
  await expect(page.getByText("Loading…")).toHaveCount(0);

  const row = page.getByTestId("walk-reads").getByTestId("walk-read-row");
  await expect(row).toContainText("programmes.get");
  await expect(row).toContainText("the input does not match the action schema");
  await expect(row).toContainText("id: is required");
});
