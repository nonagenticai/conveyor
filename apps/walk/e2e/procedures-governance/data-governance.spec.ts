import { expect, test, type Page } from "@playwright/test";

// conveyor#2796 (C2-D5): the /data Data governance destination reads the metadata catalogue and
// glossary through the served data.catalog_list and data.glossary_list actions, and names the
// views that arrive with the C2 units (#2782 governance, #2783 lineage, #2784 master data).
// Every read is stubbed, so the states asserted here are the destination's own.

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

test("the catalogue and glossary render from the served reads", async ({ page }) => {
  await boot(page, ["data.catalog_list", "data.glossary_list"]);
  const calls: string[] = [];
  await page.route("**/api/actions/data.catalog_list/invocations", (route) => {
    calls.push("catalog");
    return json(route, {
      output: {
        schema_version: "data-entities/v2",
        tables: [
          {
            table: "orders",
            context: "commerce",
            owner: "data-team",
            classification: "internal",
            retention_class: "standard",
          },
        ],
      },
    });
  });
  await page.route("**/api/actions/data.glossary_list/invocations", (route) => {
    calls.push("glossary");
    return json(route, {
      output: {
        schema_version: "data-entities/v2",
        terms: [{ term: "Order", definition: "A customer purchase." }],
      },
    });
  });

  await page.goto("/data");
  await expect(page.getByRole("heading", { name: "Data governance", level: 1 })).toBeVisible();
  await expect(page.getByTestId("data-governance-catalogue")).toContainText("orders");
  await expect(page.getByTestId("data-governance-catalogue")).toContainText("data-team");
  await expect(page.getByTestId("data-governance-glossary")).toContainText("Order");
  await expect(page.getByTestId("data-governance-planned")).toContainText("#2782");
  await expect(page.locator(".problem")).toHaveCount(0);
  expect(calls).toEqual(["catalog", "glossary"]);
});

test("an empty catalogue and glossary are the app's own messages", async ({ page }) => {
  await boot(page, ["data.catalog_list", "data.glossary_list"]);
  await page.route("**/api/actions/data.catalog_list/invocations", (route) =>
    json(route, { output: { tables: [] } }),
  );
  await page.route("**/api/actions/data.glossary_list/invocations", (route) =>
    json(route, { output: { terms: [] } }),
  );

  await page.goto("/data");
  await expect(page.getByTestId("data-governance-catalogue")).toContainText(
    "No table is in the metadata catalogue yet.",
  );
  await expect(page.getByTestId("data-governance-glossary")).toContainText(
    "No glossary term is defined yet.",
  );
  await expect(page.locator(".problem")).toHaveCount(0);
});

test("a failed catalogue read is the problem panel", async ({ page }) => {
  await boot(page, ["data.catalog_list", "data.glossary_list"]);
  await page.route("**/api/actions/data.catalog_list/invocations", (route) =>
    route.fulfill({
      status: 500,
      contentType: "application/problem+json",
      body: JSON.stringify({
        title: "Internal Server Error",
        status: 500,
        detail: "the catalogue read failed",
      }),
    }),
  );

  await page.goto("/data");
  await expect(page.locator(".problem")).toContainText("the catalogue read failed");
  await expect(page.getByTestId("data-governance-glossary")).toHaveCount(0);
});

test("a manifest without the data reads names the missing family", async ({ page }) => {
  await boot(page, []);

  await page.goto("/data");
  await expect(page.getByRole("heading", { name: "Data governance", level: 1 })).toBeVisible();
  await expect(page.getByText(/data\.catalog_list is not in this role's manifest/)).toBeVisible();
  await expect(page.locator(".problem")).toHaveCount(0);
});
