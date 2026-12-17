import { expect, test } from "@playwright/test";

// conveyor#2377 U2: the Audit destination renders the tenant's action-invocation ledger.

test.describe.configure({ mode: "serial" });

function json(route: any, body: unknown) {
  return route.fulfill({ status: 200, contentType: "application/json", body: JSON.stringify({ output: body }) });
}

async function grant(page: any, names: string[]) {
  await page.route(/\/api\/actions$/, async (route: any) => {
    const response = await route.fetch();
    const body = await response.json();
    const actions = body.actions ?? [];
    for (const name of names) {
      if (!actions.some((entry: any) => entry.name === name)) actions.push({ name, effect: "read" });
    }
    body.actions = actions;
    await route.fulfill({ response, body: JSON.stringify(body) });
  });
}

test("the audit rows render", async ({ page }) => {
  await grant(page, ["audit.list"]);
  await page.route("**/api/actions/audit.list/invocations", (route: any) =>
    json(route, {
      items: [
        {
          id: "audit-1",
          actor_id: "00000000-0000-4000-8000-000000000001",
          action: "site.publish",
          status: "refused",
          created_at: "2026-12-14T10:00:00Z",
        },
      ],
    }),
  );
  await page.goto("/audit");
  await expect(page.getByRole("heading", { name: "Audit", level: 1 })).toBeVisible();
  await expect(page.getByTestId("audit-rows")).toContainText("site.publish");
  await expect(page.getByTestId("audit-rows")).toContainText("refused");
});
