import { expect, test, type APIRequestContext } from "@playwright/test";

// T20 U5 (#1182) — the walk's RACI destination: the matrix, the second A refused with the
// server's own 409 accountable_exists, the exact empty message and a failed read.

test.describe.configure({ mode: "serial" });

async function invoke(request: APIRequestContext, name: string, input: unknown): Promise<any> {
  const response = await request.post(`/api/actions/${name}/invocations`, { data: { input } });
  if (!response.ok()) {
    throw new Error(`${name} refused: ${response.status()} ${await response.text()}`);
  }
  const body = await response.json();
  return body && typeof body === "object" && "output" in body ? body.output : body;
}

function json(route: any, body: unknown) {
  return route.fulfill({
    status: 200,
    contentType: "application/json",
    body: JSON.stringify({ output: body }),
  });
}

test("the matrix renders and a second A is refused with the server's code", async ({ page }) => {
  const tag = Date.now();
  const programme = await invoke(page.request, "programmes.create", {
    name: `Walk RACI ${tag}`,
  });
  const accountable = await invoke(page.request, "positions.create", {
    chain: "change",
    scope_kind: "programme",
    scope_id: programme.id,
    title: `Walk RACI A ${tag}`,
  });
  const second = await invoke(page.request, "positions.create", {
    chain: "change",
    scope_kind: "programme",
    scope_id: programme.id,
    parent_position_id: accountable.id,
    title: `Walk RACI B ${tag}`,
  });
  await invoke(page.request, "raci.assign", {
    subject_kind: "programme",
    subject_id: programme.id,
    letter: "A",
    position_id: accountable.id,
  });

  await page.goto("/organisation/raci");
  await expect(page.getByRole("heading", { name: "RACI" })).toBeVisible();
  await expect(page.getByTestId("raci-matrix")).toContainText(programme.id);

  await page.getByRole("button", { name: "Assign a RACI letter" }).click();
  const dialog = page.getByRole("dialog", { name: "Assign a RACI letter" });
  await expect(dialog).toBeVisible();
  await dialog.getByLabel(/^Subject kind/).fill("programme");
  await dialog.getByLabel(/^Subject id/).fill(programme.id);
  await dialog.getByLabel(/^Letter/).fill("A");
  await dialog.getByLabel(/^Position id/).fill(second.id);
  await dialog.getByRole("button", { name: "Submit" }).click();

  const refusal = dialog.locator(".form-error");
  await expect(refusal).toContainText("accountable_exists");
  await expect(dialog).toBeVisible();
  await dialog.getByRole("button", { name: "Close" }).click();
});

test("an empty matrix is the exact message", async ({ page }) => {
  await page.route("**/api/actions/raci.matrix/invocations", (route) =>
    json(route, { sole_holder: false, positions: [], rows: [] }),
  );
  await page.route("**/api/actions/raci.list/invocations", (route) => json(route, { items: [] }));
  await page.goto("/organisation/raci");
  await expect(page.getByText("No RACI assignments in this tenant yet.")).toBeVisible();
});

test("a failed matrix read is the problem panel", async ({ page }) => {
  await page.route("**/api/actions/raci.matrix/invocations", (route) =>
    route.fulfill({
      status: 500,
      contentType: "application/problem+json",
      body: JSON.stringify({ status: 500, detail: "forced RACI failure" }),
    }),
  );
  await page.goto("/organisation/raci");
  await expect(page.locator(".problem")).toContainText("forced RACI failure");
});
