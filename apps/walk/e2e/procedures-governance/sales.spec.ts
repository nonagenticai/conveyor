import { expect, test, type Page } from "@playwright/test";

// session-21 C3 (M3): the /sales Sales pipeline & SDR destination reads the SDR policy, the
// lead handovers and the typed contact-company links through the served sdr.policy_get,
// lead.handover_list and contact.links actions. Every read is stubbed, so the states asserted
// here are the destination's own.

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

const POLICY = {
  policy_id: "00000000-0000-4000-8000-000000000701",
  policy_key: "default",
  qualification_threshold: 70,
  allowed_channels: ["email"],
  required_criteria: ["budget"],
  no_outbound_send: true,
  version: 2,
};

const HANDOVER = {
  handover_id: "00000000-0000-4000-8000-000000000702",
  card_id: "00000000-0000-4000-8000-000000000703",
  score: 82,
  band: "hot",
  address: "buyer@example.com",
  owner_id: "00000000-0000-4000-8000-000000000704",
  created_at: "2026-12-01T09:00:00Z",
};

const LINK = {
  contact_card_id: "00000000-0000-4000-8000-000000000705",
  company_card_id: "00000000-0000-4000-8000-000000000706",
  relation: "employee",
  role_title: "CTO",
  is_primary: true,
};

test("the SDR policy, handovers and contact links render from the served reads", async ({ page }) => {
  await boot(page, ["sdr.policy_get", "lead.handover_list", "contact.links"]);
  const calls: string[] = [];
  await page.route("**/api/actions/sdr.policy_get/invocations", (route) => {
    calls.push("policy");
    return json(route, { output: POLICY });
  });
  await page.route("**/api/actions/lead.handover_list/invocations", (route) => {
    calls.push("handovers");
    return json(route, { output: { items: [HANDOVER] } });
  });
  await page.route("**/api/actions/contact.links/invocations", (route) => {
    calls.push("links");
    return json(route, { output: { items: [LINK] } });
  });

  await page.goto("/sales");
  await expect(page.getByRole("heading", { name: "Sales pipeline & SDR", level: 1 })).toBeVisible();
  await expect(page.getByTestId("sales-sdr-policy")).toContainText("default");
  await expect(page.getByTestId("sales-sdr-policy")).toContainText("70");
  await expect(page.getByTestId("sales-handovers")).toContainText("hot");
  await expect(page.getByTestId("sales-handovers")).toContainText("buyer@example.com");
  await expect(page.getByTestId("sales-contact-links")).toContainText("CTO");
  await expect(page.getByTestId("sales-contact-links")).toContainText("employee");
  await expect(page.locator(".problem")).toHaveCount(0);
  expect(calls).toEqual(["policy", "handovers", "links"]);
});

test("empty sales reads are the app's own messages", async ({ page }) => {
  await boot(page, ["sdr.policy_get", "lead.handover_list", "contact.links"]);
  await page.route("**/api/actions/sdr.policy_get/invocations", (route) =>
    route.fulfill({
      status: 404,
      contentType: "application/problem+json",
      body: JSON.stringify({
        status: 404,
        title: "Not Found",
        code: "not_found",
        detail: "no such policy in this tenant",
      }),
    }),
  );
  await page.route("**/api/actions/lead.handover_list/invocations", (route) =>
    json(route, { output: { items: [] } }),
  );
  await page.route("**/api/actions/contact.links/invocations", (route) =>
    json(route, { output: { items: [] } }),
  );

  await page.goto("/sales");
  await expect(page.getByTestId("sales-sdr-policy")).toContainText(
    "No SDR policy row was returned for this tenant.",
  );
  await expect(page.getByTestId("sales-handovers")).toContainText(
    "No lead handover row in this tenant.",
  );
  await expect(page.getByTestId("sales-contact-links")).toContainText(
    "No contact link returned for this tenant.",
  );
  await expect(page.locator(".problem")).toHaveCount(0);
});

test("a failed handover read is the problem panel", async ({ page }) => {
  await boot(page, ["sdr.policy_get", "lead.handover_list", "contact.links"]);
  await page.route("**/api/actions/sdr.policy_get/invocations", (route) =>
    json(route, { output: POLICY }),
  );
  await page.route("**/api/actions/lead.handover_list/invocations", (route) =>
    route.fulfill({
      status: 500,
      contentType: "application/problem+json",
      body: JSON.stringify({
        title: "Internal Server Error",
        status: 500,
        detail: "the handovers read failed",
      }),
    }),
  );

  await page.goto("/sales");
  await expect(page.locator(".problem")).toContainText("the handovers read failed");
  await expect(page.getByTestId("sales-contact-links")).toHaveCount(0);
});

test("a manifest without the sales reads names the missing family", async ({ page }) => {
  await boot(page, []);

  await page.goto("/sales");
  await expect(page.getByRole("heading", { name: "Sales pipeline & SDR", level: 1 })).toBeVisible();
  await expect(page.getByText(/sdr\.policy_get is not in this role's manifest/)).toBeVisible();
  await expect(page.locator(".problem")).toHaveCount(0);
});
