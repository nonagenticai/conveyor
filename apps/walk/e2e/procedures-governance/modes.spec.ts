import { expect, test } from "@playwright/test";

// conveyor#2377 U2: the Modes destination reads the seven default domains, the capabilities and their
// derived autonomy mode, and offers the ceiling write as the action's schema sheet.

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

test("the modes list and dials render", async ({ page }) => {
  await grant(page, ["capability_domains.list", "capabilities.list", "authority.autonomy", "authority.autonomy_set"]);
  await page.route("**/api/actions/capability_domains.list/invocations", (route: any) =>
    json(route, { items: [{ id: "dom-1", code: "website", label: "Website" }] }),
  );
  await page.route("**/api/actions/capabilities.list/invocations", (route: any) =>
    json(route, {
      items: [
        {
          id: "cap-1",
          code: "website",
          label: "Website",
          domain_id: "dom-1",
          action_patterns: ["site.*"],
        },
      ],
    }),
  );
  await page.route("**/api/actions/authority.autonomy/invocations", (route: any) =>
    json(route, { mode: "assist", ceiling: "assist", decided_by: "grant" }),
  );
  await page.goto("/modes");
  await expect(page.getByRole("heading", { name: "Modes", level: 1 })).toBeVisible();
  await expect(page.getByTestId("modes-domains")).toContainText("website");
  await expect(page.getByTestId("modes-capabilities")).toContainText("Website");
  await expect(page.getByTestId("modes-capabilities")).toContainText("assist");
  await expect(page.getByRole("button", { name: "Set autonomy" })).toBeVisible();
});
