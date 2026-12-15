import { expect, test } from "./fixture";

import { createBoardCard } from "./helpers";

// #563 T18-2 — Validation: the measured programme, read from the tenant's own project rows.

test("validation renders the measured programme", async ({ page, request }) => {
  const title = `e2e validation ${Date.now()}`;
  await createBoardCard(request, title);

  await page.goto("/validation");
  const table = page.locator('[data-testid="validation-table"]');
  await expect(table).toBeVisible();
  await expect(table).toContainText(title);
  // Every row carries the project's own status, not a fixture.
  await expect(table.locator("tbody tr").first()).toContainText(/draft|active|closed|paused/i);
});

// @verify=VAL1.1 conveyor#2729 — the validation coverage tabs render the gap list: the
// Programme, Screens and Actions tabs render the served coverage record's screens and actions
// coverage, project gaps and blocked_by, and an absent coverage record names itself.
test("@verify=VAL1.1 the validation coverage tabs render the gap list", async ({ page }) => {
  const coverage = {
    summary: {
      projects: {
        total: 2,
        by_status: { built: 1, partial: 1, proposed: 0 },
        uncovered: [],
      },
      screens: {
        total: 2,
        by_status: { live: 1, mixed: 1, proposed: 0, legacy: 0 },
        actions_invoked: 2,
      },
    },
    projects: [
      {
        key: "P0",
        name: "Programme definition",
        track: "programme",
        status: "built",
        tranche: 0,
        measured: { tables: [1, 1], actions: [2, 2], modules: [1, 1] },
        units: { open: 0, claimed: 0, blocked: 0 },
        blocked_by: [],
        gap: "",
      },
      {
        key: "S14",
        name: "Deployment",
        track: "software",
        status: "partial",
        tranche: 1,
        measured: { tables: [0, 1], actions: [1, 2], modules: [1, 1] },
        units: { open: 1, claimed: 0, blocked: 0 },
        blocked_by: ["S12"],
        gap: "unit open; gate pending",
      },
    ],
    screens: [
      {
        key: "validation",
        title: "Validation",
        status: "live",
        evidence: ["docs/design/v2.js"],
        gap: "",
      },
      {
        key: "standards",
        title: "Standards",
        status: "mixed",
        evidence: ["docs/design/v2.js"],
        gap: "public registers absent",
      },
    ],
    actions_invoked: [
      { name: "programmes.list", line: 327 },
      { name: "projects.close", line: 3814 },
    ],
  };

  let absent = false;
  await page.route("**/design/data/coverage.json", (route) => {
    if (absent) {
      return route.fulfill({
        status: 404,
        contentType: "application/json",
        body: JSON.stringify({ title: "not found", status: 404 }),
      });
    }
    return route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify(coverage),
    });
  });

  await page.goto("/validation?tab=screens");
  const tabs = page.getByTestId("validation-tabs");
  await expect(tabs).toBeVisible();
  await expect(tabs).toContainText("Programme");
  await expect(tabs).toContainText("Screens");
  await expect(tabs).toContainText("Actions");
  await expect(page.getByTestId("validation-tab-screens")).toHaveClass(/selected/);

  const screens = page.getByTestId("validation-coverage-screens");
  await expect(screens).toBeVisible();
  await expect(screens).toContainText("Validation");
  await expect(screens).toContainText("live");
  await expect(screens).toContainText("docs/design/v2.js");
  await expect(screens).toContainText("Standards");
  await expect(screens).toContainText("public registers absent");

  await page.getByTestId("validation-tab-actions").click();
  await expect(page).toHaveURL(/[?&]tab=actions(&|$)/);
  const actions = page.getByTestId("validation-coverage-actions");
  await expect(actions).toBeVisible();
  await expect(actions).toContainText("programmes.list");
  await expect(actions).toContainText("v2.js:327");
  await expect(actions).toContainText("projects.close");
  await expect(actions).toContainText("v2.js:3814");

  await page.getByTestId("validation-tab-programme").click();
  await expect(page).toHaveURL(/[?&]tab=programme(&|$)/);
  const programme = page.getByTestId("validation-coverage-programme");
  await expect(programme).toBeVisible();
  await expect(programme).toContainText("Programme definition");
  await expect(programme).toContainText("S14");
  await expect(programme).toContainText("0/1 · 1/2 · 1/1");
  await expect(programme).toContainText("S12");
  await expect(programme).toContainText("unit open; gate pending");

  absent = true;
  await page.goto("/validation?tab=screens");
  const absentPanel = page.getByTestId("validation-coverage-absent");
  await expect(absentPanel).toBeVisible();
  await expect(absentPanel).toContainText("docs/design/data/coverage.json");
  await expect(absentPanel).toContainText("No coverage data is loaded");
});
