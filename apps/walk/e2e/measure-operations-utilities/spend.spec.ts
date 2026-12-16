import { expect, test } from "@playwright/test";

// conveyor#2377 U2: the Spend destination renders programme budgets and value-stream guardrails.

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

test("the programme budgets render", async ({ page }) => {
  await grant(page, ["programmes.list", "value_stream_budgets.list"]);
  await page.route("**/api/actions/programmes.list/invocations", (route: any) =>
    json(route, {
      items: [
        {
          id: "prog-1",
          name: "Merqi launch",
          status: "active",
          shared_config: { values: { budget_usd: 250 } },
        },
      ],
    }),
  );
  await page.route("**/api/actions/value_stream_budgets.list/invocations", (route: any) =>
    json(route, {
      items: [{ id: "vsb-1", value_stream_id: "vs-1", amount_cents: 10000, period: "monthly" }],
    }),
  );
  await page.goto("/spend");
  await expect(page.getByRole("heading", { name: "Spend", level: 1 })).toBeVisible();
  await expect(page.getByTestId("spend-programmes")).toContainText("Merqi launch");
  await expect(page.getByTestId("spend-programmes")).toContainText("$250.00");
  await expect(page.getByTestId("spend-budgets")).toContainText("$100.00");
});
