import { expect, test, type Page } from "./fixture";

import { authFor, createBoardCard, invoke, isDevAuth } from "./helpers";

const baseURL = process.env.BASE_URL ?? "http://127.0.0.1:8931";

/** Swap the dev cookie. The file's storageState is alice (admin of dev-a). */
async function as(page: Page, login: string) {
  const host = new URL(baseURL).hostname;
  await page.context().addCookies([
    { name: "conveyor_dev", value: login, domain: host, path: "/" },
  ]);
}

// @verify=RECORDS.1 conveyor#1641 P2: the Records inspector derives its kinds from the served manifest and reads
// each kind through its own list/get actions. The admin tab and the palette command are the two
// entries; neither adds a route.

test("the admin Records tab lists a kind and opens its record by id", async ({ page, request }) => {
  const name = `e2e records ${Date.now()}`;
  const programme = await invoke<{ id: string; portfolio_id: string }>(
    request,
    "programmes.create",
    { name },
  );

  await page.goto("/settings/admin");
  await expect(page.getByRole("heading", { name: "Admin" })).toBeVisible();
  await page.getByRole("button", { name: "Records", exact: true }).click();

  const panel = page.locator(".records-panel");
  await expect(panel).toBeVisible();
  const kind = panel.locator("select").first();
  await kind.selectOption("programmes");

  const row = panel.locator("tbody tr", { hasText: name });
  await expect(row).toBeVisible();
  await row.getByTestId("record-open").click();

  const detail = page.getByTestId("record-detail");
  await expect(detail).toBeVisible();
  await expect(detail).toContainText(name);
  await expect(detail).toContainText(programme.id.slice(0, 8));
  await expect(detail.getByTestId("record-actions")).toBeVisible();
  // The detail is the server's row, not a second sketch: its fields, its raw document, and the
  // relationship id that resolves to another kind are all on the surface.
  await expect(detail.getByRole("heading", { name: "Fields" })).toBeVisible();
  await expect(detail.getByRole("heading", { name: "Record", exact: true })).toBeVisible();
  await expect(detail.locator("pre.code")).toBeVisible();
  await expect(detail.getByRole("button", { name: programme.portfolio_id })).toBeVisible();
  await expect(page.locator(".problem")).toHaveCount(0);

  // A second kind with no bespoke screen: the same generic list, its own Empty if the tenant
  // holds none. This is the inspector's breadth, not a second hand-written surface.
  await kind.selectOption("documents");
  await expect(
    panel
      .locator("tbody tr")
      .first()
      .or(panel.getByText("No documents row in this tenant.")),
  ).toBeVisible();
});

test("a record opens by id even when its list needs a parent", async ({ page, request }) => {
  const fixture = await createBoardCard(request, `e2e records card ${Date.now()}`);

  await page.goto("/settings/admin");
  await page.getByRole("button", { name: "Records", exact: true }).click();
  const panel = page.locator(".records-panel");
  await panel.locator("select").first().selectOption("cards");
  // `cards.list` requires a board: the panel shows the server's refusal, never a silent empty.
  await expect(panel.locator(".problem[role=alert]")).toBeVisible();

  await page.getByPlaceholder("record id…").fill(fixture.card.id);
  await panel.getByTestId("record-open-by-id").click();

  const detail = page.getByTestId("record-detail");
  await expect(detail).toBeVisible();
  await expect(detail).toContainText(fixture.card.id);
  await expect(detail.getByTestId("record-actions")).toBeVisible();
});

test("a missing record shows the server's refusal verbatim", async ({ page }) => {
  await page.goto("/settings/admin");
  await page.getByRole("button", { name: "Records", exact: true }).click();
  const panel = page.locator(".records-panel");
  await panel.locator("select").first().selectOption("programmes");
  await page.getByPlaceholder("record id…").fill("00000000-0000-0000-0000-000000000000");
  await panel.getByTestId("record-open-by-id").click();

  const problem = panel.locator(".problem[role=alert]");
  await expect(problem).toBeVisible();
  await expect(problem).not.toBeEmpty();
});

// @verify=RECORDS.2
test("a member's Records command lists only the kinds their manifest carries", async ({
  page,
  request,
}) => {
  test.skip(!isDevAuth(), "the deployed suite has one principal; bob is a dev seed");
  await as(page, "bob");
  const response = await request.get("/api/actions", { headers: authFor("bob") });
  expect(response.ok()).toBe(true);
  const manifest = (await response.json()) as { actions: { name: string }[] };
  const names = new Set(manifest.actions.map((action) => action.name));

  await page.goto("/");
  // The palette command is shell furniture; wait for the authenticated shell (and its manifest)
  // before the shortcut, as the palette's own specs do.
  await expect(page.getByRole("heading", { name: "Today" })).toBeVisible();
  await page.keyboard.press("ControlOrMeta+k");
  await page.getByTestId("palette-records").click();

  const panel = page.locator(".records-panel");
  await expect(panel).toBeVisible();
  const options = panel.locator("select option");
  await expect(options.first()).toBeAttached();
  const kinds = await options.evaluateAll((rows) =>
    rows.map((row) => (row as HTMLOptionElement).value),
  );
  expect(kinds.length).toBeGreaterThan(0);
  for (const kind of kinds) {
    expect(names.has(`${kind}.list`), `${kind}.list is in bob's manifest`).toBe(true);
    expect(names.has(`${kind}.get`), `${kind}.get is in bob's manifest`).toBe(true);
  }
});
