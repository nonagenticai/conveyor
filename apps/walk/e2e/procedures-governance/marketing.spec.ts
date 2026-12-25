import { expect, test, type Page } from "@playwright/test";

// session-21 C3 (M4): the /marketing Marketing & GTM destination reads the campaigns, GTM
// plans, cadences, loop runs and lead handovers through the served campaign.list,
// gtm.plan_list, gtm.cadence_list, gtm.run_list and lead.handover_list actions. Every read is
// stubbed, so the states asserted here are the destination's own.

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

const CAMPAIGN = {
  id: "00000000-0000-4000-8000-000000000711",
  name: "Spring launch",
  status: "active",
  strategy_set: { id: "s1", subject: "growth", title: "Strategy 2027" },
  programme: { id: "p1", name: "Growth" },
  lead_counts: { captured: 10, qualified: 4, handed_over: 2 },
};

const PLAN = {
  id: "00000000-0000-4000-8000-000000000712",
  title: "Q1 GTM plan",
  subject: "gtm",
  status: "active",
  strategy_set_id: "00000000-0000-4000-8000-000000000720",
  programme_id: "00000000-0000-4000-8000-000000000721",
  project_id: "00000000-0000-4000-8000-000000000722",
  version: 1,
};

const CADENCE = {
  id: "00000000-0000-4000-8000-000000000713",
  plan_id: "00000000-0000-4000-8000-000000000712",
  name: "weekly outreach",
  cron: "0 9 * * 1",
  enabled: true,
  next_run_at: "2026-12-28T09:00:00Z",
  last_run_at: null,
};

const RUN = {
  id: "00000000-0000-4000-8000-000000000714",
  status: "running",
  current_stage: "outreach",
  procedure_key: "gtm.loop",
  plan_id: "00000000-0000-4000-8000-000000000712",
  campaign_id: "00000000-0000-4000-8000-000000000711",
  started_at: "2026-12-20T09:00:00Z",
  completed_at: null,
};

const HANDOVER = {
  handover_id: "00000000-0000-4000-8000-000000000715",
  card_id: "00000000-0000-4000-8000-000000000716",
  score: 90,
  band: "hot",
  address: "buyer@example.com",
  source: "form",
};

test("the campaigns, GTM reads and handovers render from the served reads", async ({ page }) => {
  await boot(page, [
    "campaign.list",
    "gtm.plan_list",
    "gtm.cadence_list",
    "gtm.run_list",
    "lead.handover_list",
  ]);
  await page.route("**/api/actions/campaign.list/invocations", (route) =>
    json(route, { output: { items: [CAMPAIGN] } }),
  );
  await page.route("**/api/actions/gtm.plan_list/invocations", (route) =>
    json(route, { output: { items: [PLAN] } }),
  );
  await page.route("**/api/actions/gtm.cadence_list/invocations", (route) =>
    json(route, { output: { items: [CADENCE] } }),
  );
  await page.route("**/api/actions/gtm.run_list/invocations", (route) =>
    json(route, { output: { items: [RUN] } }),
  );
  await page.route("**/api/actions/lead.handover_list/invocations", (route) =>
    json(route, { output: { items: [HANDOVER] } }),
  );

  await page.goto("/marketing");
  await expect(page.getByRole("heading", { name: "Marketing & GTM", level: 1 })).toBeVisible();
  await expect(page.getByTestId("marketing-campaigns")).toContainText("Spring launch");
  await expect(page.getByTestId("marketing-campaigns")).toContainText("Strategy 2027");
  await expect(page.getByTestId("marketing-campaigns")).toContainText("4");
  await expect(page.getByTestId("marketing-gtm-plans")).toContainText("Q1 GTM plan");
  await expect(page.getByTestId("marketing-gtm-cadences")).toContainText("weekly outreach");
  await expect(page.getByTestId("marketing-gtm-cadences")).toContainText("0 9 * * 1");
  await expect(page.getByTestId("marketing-gtm-runs")).toContainText("outreach");
  await expect(page.getByTestId("marketing-gtm-runs")).toContainText("gtm.loop");
  await expect(page.getByTestId("marketing-handovers")).toContainText("hot");
  await expect(page.getByTestId("marketing-handovers")).toContainText("form");
  await expect(page.locator(".problem")).toHaveCount(0);
});

test("empty marketing reads are the app's own messages", async ({ page }) => {
  await boot(page, [
    "campaign.list",
    "gtm.plan_list",
    "gtm.cadence_list",
    "gtm.run_list",
    "lead.handover_list",
  ]);
  await page.route("**/api/actions/campaign.list/invocations", (route) =>
    json(route, { output: { items: [] } }),
  );
  await page.route("**/api/actions/gtm.plan_list/invocations", (route) =>
    json(route, { output: { items: [] } }),
  );
  await page.route("**/api/actions/gtm.cadence_list/invocations", (route) =>
    json(route, { output: { items: [] } }),
  );
  await page.route("**/api/actions/gtm.run_list/invocations", (route) =>
    json(route, { output: { items: [] } }),
  );
  await page.route("**/api/actions/lead.handover_list/invocations", (route) =>
    json(route, { output: { items: [] } }),
  );

  await page.goto("/marketing");
  await expect(page.getByTestId("marketing-campaigns")).toContainText(
    "No campaign row in this tenant.",
  );
  await expect(page.getByTestId("marketing-gtm-plans")).toContainText(
    "No GTM plan in this tenant.",
  );
  await expect(page.getByTestId("marketing-gtm-cadences")).toContainText(
    "No GTM cadence in this tenant.",
  );
  await expect(page.getByTestId("marketing-gtm-runs")).toContainText("No GTM run in this tenant.");
  await expect(page.getByTestId("marketing-handovers")).toContainText(
    "No lead handover row in this tenant.",
  );
  await expect(page.locator(".problem")).toHaveCount(0);
});

test("a failed campaign read is the problem panel", async ({ page }) => {
  await boot(page, [
    "campaign.list",
    "gtm.plan_list",
    "gtm.cadence_list",
    "gtm.run_list",
    "lead.handover_list",
  ]);
  await page.route("**/api/actions/campaign.list/invocations", (route) =>
    route.fulfill({
      status: 500,
      contentType: "application/problem+json",
      body: JSON.stringify({
        title: "Internal Server Error",
        status: 500,
        detail: "the campaign read failed",
      }),
    }),
  );

  await page.goto("/marketing");
  await expect(page.locator(".problem")).toContainText("the campaign read failed");
  await expect(page.getByTestId("marketing-gtm-plans")).toHaveCount(0);
});

test("a manifest without the marketing reads names the missing family", async ({ page }) => {
  await boot(page, []);

  await page.goto("/marketing");
  await expect(page.getByRole("heading", { name: "Marketing & GTM", level: 1 })).toBeVisible();
  await expect(page.getByText(/campaign\.list is not in this role's manifest/)).toBeVisible();
  await expect(page.locator(".problem")).toHaveCount(0);
});
