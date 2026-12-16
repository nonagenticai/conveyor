import { expect, test } from "@playwright/test";

// conveyor#2377 U2: the Halt destination renders the tenant's halt history and opens the one
// halt control through the action schema sheet.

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
      if (!actions.some((entry: any) => entry.name === name)) {
        actions.push({ name, effect: name.endsWith("_set") ? "destructive" : "read" });
      }
    }
    body.actions = actions;
    await route.fulfill({ response, body: JSON.stringify(body) });
  });
}

test("the halt history renders beside the control", async ({ page }) => {
  await grant(page, ["events.list", "audit.list", "authority.halt_set"]);
  await page.route("**/api/actions/events.list/invocations", (route: any) =>
    json(route, {
      items: [
        {
          id: "evt-1",
          type: "authority.halted",
          payload: { reason: "operator drill" },
          created_at: "2026-12-14T10:00:00Z",
        },
      ],
    }),
  );
  await page.route("**/api/actions/audit.list/invocations", (route: any) =>
    json(route, {
      items: [
        {
          id: "audit-1",
          action: "authority.halt_set",
          status: "ok",
          actor_id: "00000000-0000-4000-8000-000000000001",
          created_at: "2026-12-14T10:00:00Z",
        },
      ],
    }),
  );
  await page.goto("/halt");
  await expect(page.getByRole("heading", { name: "Halt", level: 1 })).toBeVisible();
  await expect(page.getByTestId("halt-history")).toContainText("operator drill");
  await expect(page.getByTestId("halt-audit")).toContainText("authority.halt_set");
  await expect(page.getByRole("button", { name: "Set halt" })).toBeVisible();
});
