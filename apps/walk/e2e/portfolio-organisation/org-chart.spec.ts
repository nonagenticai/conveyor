import { expect, test, type APIRequestContext } from "@playwright/test";

// T20 U5 (#1182) — the walk's org-chart destination: one read of one graph behind a scope
// switcher, a node that is a button and a URL, the ancestors and authority beside the tree,
// the exact empty message, and the server's own refusal.

test.describe.configure({ mode: "serial" });

async function invoke(request: APIRequestContext, name: string, input: unknown): Promise<any> {
  const response = await request.post(`/api/actions/${name}/invocations`, { data: { input } });
  if (!response.ok()) {
    throw new Error(`${name} refused: ${response.status()} ${await response.text()}`);
  }
  const body = await response.json();
  return body && typeof body === "object" && "output" in body ? body.output : body;
}

test("the chart renders the graph and a node is a URL", async ({ page }) => {
  const tag = Date.now();
  const programme = await invoke(page.request, "programmes.create", {
    name: `Walk chart ${tag}`,
  });
  const root = await invoke(page.request, "positions.create", {
    chain: "change",
    scope_kind: "programme",
    scope_id: programme.id,
    title: `Walk chart root ${tag}`,
  });
  const seat = await invoke(page.request, "positions.create", {
    chain: "change",
    scope_kind: "programme",
    scope_id: programme.id,
    parent_position_id: root.id,
    title: `Walk chart seat ${tag}`,
  });

  await page.goto("/organisation/chart");
  await expect(page.getByRole("heading", { name: "Org chart" })).toBeVisible();
  const node = page.getByRole("button", { name: `Walk chart seat ${tag}` });
  await expect(node).toBeVisible();
  const open = page.getByRole("link", { name: `open Walk chart seat ${tag}` });
  await expect(open).toHaveAttribute("href", `/organisation/positions/${seat.id}`);

  await node.click();
  await expect(page.getByRole("heading", { name: "Ancestors and authority" })).toBeVisible();
  await expect(page.locator(".detail-pane")).toContainText(root.id);

  await open.click();
  await expect(page).toHaveURL(new RegExp(`/organisation/positions/${seat.id}$`));
  await expect(page.getByRole("heading", { name: "Seat", exact: true })).toBeVisible();
});

test("a scope with no seat says what would create one", async ({ page }) => {
  const programme = await invoke(page.request, "programmes.create", {
    name: `Walk chart empty ${Date.now()}`,
  });
  await page.goto(`/organisation/chart?scope=programme&id=${programme.id}`);
  await expect(page.getByText("No seat serves this scope yet.")).toBeVisible();
});

test("a malformed scope is the server's 422 naming scope_id", async ({ page }) => {
  await page.goto("/organisation/chart?scope=programme");
  await expect(page.locator(".problem")).toContainText("scope_id");
});

test("a failed chart read is the problem panel", async ({ page }) => {
  await page.route("**/api/actions/positions.chart/invocations", (route) =>
    route.fulfill({
      status: 500,
      contentType: "application/problem+json",
      body: JSON.stringify({ status: 500, detail: "forced chart failure" }),
    }),
  );
  await page.goto("/organisation/chart");
  await expect(page.locator(".problem")).toContainText("forced chart failure");
});
