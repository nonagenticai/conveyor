import { expect, test, type Page } from "./fixture";

import { createBoardCard } from "./helpers";

// #1458 (T13 I7) — a permission limit is not an empty tenant, a planned feature or a missing
// control. Each test removes actions from the caller's manifest (the server still grants them;
// the UI must not see them) and asserts the screen names the action that is unavailable.
//
// docs/design/GEMBA-WALK-SPEC.md §5: an action absent from the caller's manifest is not offered
// as a control. The read panels stay, the write control is absent with its reason, and the
// empty-tenant copy is reserved for a granted read that returns zero rows.

let sequence = 0;
function unique(prefix: string): string {
  sequence += 1;
  return `${prefix} ${Date.now()}-${sequence}`;
}

/** Remove actions from `GET /api/actions`: the manifest the console renders from. */
async function hideActions(page: Page, names: string[]): Promise<void> {
  const hidden = new Set(names);
  await page.route(/\/api\/actions$/, async (route) => {
    const response = await route.fetch();
    const body = (await response.json()) as { actions?: { name: string }[] };
    body.actions = (body.actions ?? []).filter((entry) => !hidden.has(entry.name));
    await route.fulfill({ response, body: JSON.stringify(body) });
  });
}

function procedureRow() {
  return {
    id: "00000000-0000-4000-8000-00000000e601",
    key: "e2e-publish-procedure",
    title: "E2E publish procedure",
    status: "draft",
    version: 1,
    source_asset_id: null,
    knowledge_pack_ref: null,
  };
}

function assetRow() {
  return {
    id: "00000000-0000-4000-8000-00000000e602",
    kind: "department",
    key: "e2e-publish-asset",
    title: "E2E publish asset",
    status: "reviewed",
    version: 1,
  };
}

test("permission-absent.1 /operations renders its reads without ops.incident", async ({ page }) => {
  await hideActions(page, ["ops.incident"]);
  await page.goto("/operations");
  await expect(page.getByRole("heading", { name: "Operations" })).toBeVisible();
  await expect(page.getByTestId("operations-incident-queue")).toBeVisible();
  await expect(page.getByText(/ops\.incident is not in this role's manifest/)).toBeVisible();
  await expect(page.getByRole("button", { name: "Open the incident" })).toHaveCount(0);
  await expect(page.getByText(/Operations is planned/)).toHaveCount(0);
});

test("permission-absent.2 /improve renders its reads without kata.open and coach.triage", async ({
  page,
}) => {
  await hideActions(page, ["kata.open", "coach.triage"]);
  await page.goto("/improve");
  await expect(page.getByRole("heading", { name: "Improve" })).toBeVisible();
  await expect(page.getByText(/kata\.open is not in this role's manifest/)).toBeVisible();
  await page.getByRole("tab", { name: "Coach" }).click();
  await expect(page.getByText(/coach\.triage is not in this role's manifest/)).toBeVisible();
  await expect(page.getByRole("button", { name: "Triage" })).toHaveCount(0);
  await expect(page.getByText(/Improve is planned/)).toHaveCount(0);
});

test("permission-absent.3 /authoring with the asset read renders the surface", async ({ page }) => {
  await page.goto("/authoring");
  await expect(page.getByRole("heading", { name: "Authoring" })).toBeVisible();
  await expect(page.getByRole("tab", { name: "Draft catalogue" })).toBeVisible();
  await expect(page.getByText(/Authoring is planned/)).toHaveCount(0);
});

test("permission-absent.4 /authoring without the asset read names it", async ({ page }) => {
  await hideActions(page, ["authoring.assets"]);
  await page.goto("/authoring");
  await expect(
    page.getByText(/authoring\.assets is not in this role's manifest/),
  ).toBeVisible();
  await expect(page.getByText(/Authoring is planned/)).toHaveCount(0);
  await expect(page.getByText(/appears when it lands/)).toHaveCount(0);
});

test("permission-absent.5 absent publish actions are explained", async ({ page }) => {
  await hideActions(page, ["procedures.publish", "processes.publish", "authoring.publish"]);
  await page.goto("/procedures");
  await expect(page.getByRole("heading", { name: "Procedures" })).toBeVisible();
  await expect(
    page.getByText(/procedures\.publish is not in this role's manifest/),
  ).toBeVisible();
  await expect(
    page.getByText(/processes\.publish is not in this role's manifest/),
  ).toBeVisible();
  await page.goto("/authoring");
  await expect(page.getByRole("heading", { name: "Authoring" })).toBeVisible();
  await expect(
    page.getByText(/authoring\.publish is not in this role's manifest/),
  ).toBeVisible();
});

test("permission-absent.6 granted publish actions render the controls", async ({ page }) => {
  await page.route("**/api/actions/procedures.list/invocations", (route) =>
    route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({ output: { items: [procedureRow()], next_cursor: null } }),
    }),
  );
  await page.route("**/api/actions/authoring.assets/invocations", (route) =>
    route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({ output: { items: [assetRow()], next_cursor: null } }),
    }),
  );

  await page.goto("/procedures");
  await expect(page.getByRole("heading", { name: "Procedures" })).toBeVisible();
  await page.getByRole("button", { name: "Select" }).first().click();
  await expect(page.getByRole("button", { name: "Publish the judge" })).toBeVisible();

  await page.goto("/authoring");
  await page.getByRole("tab", { name: "Draft catalogue" }).click();
  await page.getByRole("button", { name: "Select" }).first().click();
  await page.getByRole("tab", { name: "Review & publish" }).click();
  await expect(page.getByRole("button", { name: "Publish the asset" })).toBeVisible();
});

test("permission-absent.7 absent reads are unavailable, never empty", async ({ page, request }) => {
  const projectTitle = unique("e2e permission project");
  await createBoardCard(request, projectTitle);
  await hideActions(page, ["wbs.list", "procedures.list", "departments.list"]);

  await page.goto("/plan");
  const row = page
    .locator('[data-testid="plan-projects"] tr')
    .filter({ hasText: projectTitle })
    .first();
  await expect(row).toBeVisible();
  await row.getByRole("button", { name: "Open" }).click();
  await expect(page.getByText(/wbs\.list is not in this role's manifest/)).toBeVisible();
  await expect(page.getByText("This project has no WBS yet.")).toHaveCount(0);

  await page.goto("/procedures");
  await expect(page.getByText(/procedures\.list is not in this role's manifest/)).toBeVisible();
  await expect(page.getByText(/No procedure in this tenant yet/)).toHaveCount(0);

  await page.goto("/organisation");
  await expect(page.getByText(/departments\.list is not in this role's manifest/)).toBeVisible();
  await expect(page.getByText(/No departments in this tenant yet/)).toHaveCount(0);
});

test("permission-absent.8 a granted read with zero rows still reads empty", async ({
  page,
  request,
}) => {
  const projectTitle = unique("e2e empty project");
  await createBoardCard(request, projectTitle);
  await page.goto("/plan");
  const row = page
    .locator('[data-testid="plan-projects"] tr')
    .filter({ hasText: projectTitle })
    .first();
  await expect(row).toBeVisible();
  await row.getByRole("button", { name: "Open" }).click();
  await expect(page.getByText("This project has no WBS yet.")).toBeVisible();
});

test("permission-absent.9 /knowledge/sources without authoring.assets names the catalogue gate", async ({
  page,
}) => {
  await hideActions(page, ["authoring.assets"]);
  await page.goto("/knowledge/sources");
  await expect(page.getByTestId("sources-catalogue")).toBeVisible();
  await expect(page.getByTestId("sources-catalogue-gate")).toBeVisible();
  await expect(page.getByTestId("sources-catalogue-gate")).toContainText(
    "authoring.assets is not in this role's manifest",
  );
  await expect(page.getByText(/No authored asset yet/)).toHaveCount(0);
});
