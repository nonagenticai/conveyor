import { expect, test } from "./fixture";

import { invoke } from "./helpers";

// T20 U5 (#1182) — `/organisation/chart`: one read of one graph, a node is a button and a URL,
// the ancestors and their authority beside the tree, and the server's own refusals.

async function programme(request: Parameters<typeof invoke>[0], name: string): Promise<string> {
  const row = await invoke<{ id: string }>(request, "programmes.create", { name });
  return row.id;
}

async function seat(
  request: Parameters<typeof invoke>[0],
  input: Record<string, unknown>,
): Promise<string> {
  const row = await invoke<{ id: string }>(request, "positions.create", input);
  return row.id;
}

test("the chart renders the graph and a node is a URL", async ({ page, request }) => {
  const tag = `${Date.now()}`;
  const programmeId = await programme(request, `Chart programme ${tag}`);
  // One root per programme: `uq_position` is NULLS NOT DISTINCT, so two parentless tenant
  // seats with the same job collide across specs.
  const root = await seat(request, {
    chain: "change",
    scope_kind: "programme",
    scope_id: programmeId,
    title: `Chart root ${tag}`,
  });
  const child = await seat(request, {
    chain: "change",
    scope_kind: "programme",
    scope_id: programmeId,
    parent_position_id: root,
    title: `Chart seat ${tag}`,
  });

  await page.goto("/organisation/chart");
  await expect(page.getByRole("heading", { name: "Org chart" })).toBeVisible();

  const node = page.getByRole("button", { name: `Chart seat ${tag}` });
  await expect(node).toBeVisible();
  const open = page.getByRole("link", { name: `open Chart seat ${tag}` });
  await expect(open).toHaveAttribute("href", `/organisation/positions/${child}`);

  await node.click();
  await expect(page.getByRole("heading", { name: "Ancestors and authority" })).toBeVisible();
  await expect(page.locator("aside.detail-pane")).toContainText(root);

  await open.click();
  await expect(page).toHaveURL(new RegExp(`/organisation/positions/${child}$`));
  await expect(page.getByRole("heading", { name: `Chart seat ${tag}`, level: 2 })).toBeVisible();
});

test("a scope with no seat says what would create one", async ({ page, request }) => {
  const programmeId = await programme(request, `Chart empty ${Date.now()}`);
  await page.goto(`/organisation/chart?scope=programme&id=${programmeId}`);
  await expect(page.getByText("No seat serves this scope yet.")).toBeVisible();
});

test("a malformed scope is the server's 422 naming scope_id", async ({ page }) => {
  await page.goto("/organisation/chart?scope=programme");
  const panel = page.locator("div.panel.problem[role=alert]");
  await expect(panel).toContainText("scope_id");
});

test("a failed chart read is the problem panel with the server's text", async ({ page }) => {
  await page.route(/positions\.chart\/invocations/, (route) =>
    route.fulfill({
      status: 500,
      contentType: "application/problem+json",
      body: JSON.stringify({
        title: "Internal Server Error",
        status: 500,
        detail: "forced chart failure",
      }),
    }),
  );
  await page.goto("/organisation/chart");
  await expect(page.locator("div.panel.problem[role=alert]")).toContainText(
    "forced chart failure",
  );
});

test("a principal without positions.chart is the gate, not an empty chart", async ({ page }) => {
  await page.route(/\/api\/actions$/, async (route) => {
    const response = await route.fetch();
    const body = await response.json();
    body.actions = (body.actions ?? []).filter(
      (action: { name?: string }) => action.name !== "positions.chart",
    );
    await route.fulfill({ response, json: body });
  });
  await page.goto("/organisation/chart");
  await expect(page.getByRole("heading", { name: "Not yet live" })).toBeVisible();
});
