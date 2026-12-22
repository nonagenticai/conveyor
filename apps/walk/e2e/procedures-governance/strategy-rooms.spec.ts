import { expect, test, type Page } from "@playwright/test";

// session-21 C3 (M8): the three strategy rooms — /strategy/business-model-canvas,
// /strategy/operating-model and /strategy/go-to-market — read the tenant's architecture models
// through models.list, offer the strategy set lookup through strategy.set_get, and on
// Go-To-Market read the campaign anchors through campaign.list. Every read is stubbed, so the
// states asserted here are the destination's own.

const TENANT = "00000000-0000-4000-8000-000000000001";

const ME = {
  principal: {
    id: "00000000-0000-4000-8000-000000000002",
    subject: "dev:alice",
    display_name: "Alice",
  },
  active_tenant: { tenant_id: TENANT, slug: "dev", name: "Dev", role: "owner" },
  memberships: [{ tenant_id: TENANT, slug: "dev", name: "Dev", role: "owner" }],
};

function json(route: any, body: unknown) {
  return route.fulfill({
    status: 200,
    contentType: "application/json",
    body: JSON.stringify(body),
  });
}

async function boot(page: Page, actions: string[]) {
  await page.route("**/config.json", (route) =>
    json(route, { issuer: "", client_id: "conveyor-game", dev_auth: true }),
  );
  await page.route(/\/api\/me$/, (route) => json(route, ME));
  await page.route(/\/api\/actions$/, (route) =>
    json(route, {
      actions: actions.map((name) => ({ name, version: 1, kind: "internal", effect: "read" })),
    }),
  );
}

const ROOMS = [
  { path: "/strategy/business-model-canvas", title: "Business Model Canvas", gtm: false },
  { path: "/strategy/operating-model", title: "Operating Model", gtm: false },
  { path: "/strategy/go-to-market", title: "Go-To-Market", gtm: true },
];

const SET = {
  id: "00000000-0000-4000-8000-000000000731",
  subject: "growth",
  title: "Strategy set A",
  document_id: "00000000-0000-4000-8000-000000000732",
  document_version: 3,
  programme_id: null,
  portfolio_id: null,
  version: 5,
  claims: [],
};

const MODEL = {
  id: "00000000-0000-4000-8000-000000000733",
  title: "The estate capability model",
  language: "ArchiMate",
  language_version: "3.2",
  head_revision: 7,
};

const CAMPAIGN = {
  id: "00000000-0000-4000-8000-000000000734",
  name: "Spring launch",
  status: "active",
  lead_counts: { captured: 10, qualified: 4, handed_over: 2 },
};

function roomActions(gtm: boolean) {
  return gtm ? ["strategy.set_get", "models.list", "campaign.list"] : ["strategy.set_get", "models.list"];
}

for (const room of ROOMS) {
  test(`${room.path} renders its reads and the strategy set lookup`, async ({ page }) => {
    await boot(page, roomActions(room.gtm));
    let sawInput: any;
    await page.route("**/api/actions/models.list/invocations", (route) =>
      json(route, { output: { items: [MODEL] } }),
    );
    if (room.gtm) {
      await page.route("**/api/actions/campaign.list/invocations", (route) =>
        json(route, { output: { items: [CAMPAIGN] } }),
      );
    }
    await page.route("**/api/actions/strategy.set_get/invocations", (route) => {
      sawInput = route.request().postDataJSON();
      return json(route, { output: SET });
    });

    await page.goto(room.path);
    await expect(page.getByRole("heading", { name: room.title, level: 1 })).toBeVisible();
    await expect(page.getByTestId("strategy-models")).toContainText("The estate capability model");
    if (room.gtm) {
      await expect(page.getByTestId("strategy-gtm-campaigns")).toContainText("Spring launch");
    } else {
      await expect(page.getByTestId("strategy-gtm-campaigns")).toHaveCount(0);
    }
    await page.getByLabel("Strategy set id").fill("set-1");
    await page.getByTestId("strategy-set-read").click();
    await expect(page.getByTestId("strategy-set-detail")).toContainText("Strategy set A");
    expect(sawInput?.input?.strategy_set_id).toBe("set-1");
    await expect(page.locator(".problem")).toHaveCount(0);
  });

  test(`${room.path} renders its empty states`, async ({ page }) => {
    await boot(page, roomActions(room.gtm));
    await page.route("**/api/actions/models.list/invocations", (route) =>
      json(route, { output: { items: [] } }),
    );
    if (room.gtm) {
      await page.route("**/api/actions/campaign.list/invocations", (route) =>
        json(route, { output: { items: [] } }),
      );
    }
    await page.route("**/api/actions/strategy.set_get/invocations", (route) =>
      route.fulfill({
        status: 404,
        contentType: "application/problem+json",
        body: JSON.stringify({
          status: 404,
          title: "Not Found",
          code: "not_found",
          detail: "no such strategy set in this tenant",
        }),
      }),
    );

    await page.goto(room.path);
    await expect(page.getByTestId("strategy-models")).toContainText(
      "No architecture model exists in this tenant.",
    );
    if (room.gtm) {
      await expect(page.getByTestId("strategy-gtm-campaigns")).toContainText(
        "No campaign anchors a GTM plan in this tenant.",
      );
    }
    await page.getByLabel("Strategy set id").fill("set-empty");
    await page.getByTestId("strategy-set-read").click();
    await expect(page.getByTestId("strategy-set-detail")).toContainText(
      "No strategy set content was returned.",
    );
    await expect(page.locator(".problem")).toHaveCount(0);
  });

  test(`${room.path} names the missing strategy family without a manifest`, async ({ page }) => {
    await boot(page, []);

    await page.goto(room.path);
    await expect(page.getByRole("heading", { name: room.title, level: 1 })).toBeVisible();
    await expect(page.getByText(/strategy\.set_get is not in this role's manifest/)).toBeVisible();
    await expect(page.locator(".problem")).toHaveCount(0);
  });
}

test("a failed models read is the problem panel", async ({ page }) => {
  await boot(page, ["strategy.set_get", "models.list"]);
  await page.route("**/api/actions/models.list/invocations", (route) =>
    route.fulfill({
      status: 500,
      contentType: "application/problem+json",
      body: JSON.stringify({
        title: "Internal Server Error",
        status: 500,
        detail: "the models read failed",
      }),
    }),
  );

  await page.goto("/strategy/business-model-canvas");
  await expect(page.locator(".problem")).toContainText("the models read failed");
  await expect(page.getByTestId("strategy-models")).toHaveCount(0);
});
