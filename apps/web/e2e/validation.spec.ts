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

// #2668 — the Control tab reads the published control snapshot: latest run per check name,
// cancelled is not a failure, unknown readings stay unknown, stale is labelled.

function controlSnapshot(overrides: Record<string, unknown> = {}) {
  return {
    schema: "conveyor-control/v1",
    measured_at: new Date().toISOString(),
    stale_after_seconds: 21600,
    wip: {
      open_pull_requests: 2,
      failing_pull_requests: 0,
      cancelled_only_pull_requests: 0,
      holds: 0,
      open_units: 3,
      claim_branches: 1,
      cap: 30,
      active_lanes: 5,
      over_cap: false,
    },
    coverage: { ok: null },
    agreement: { ok: null },
    errors: [],
    pull_requests: [
      {
        number: 101,
        title: "mixed checks",
        state: "success",
        head: "issue/101-x",
        checks: [
          { kind: "check", name: "lint", status: "completed", conclusion: "cancelled", started_at: "2026-12-01T00:00:00Z", completed_at: "2026-12-01T00:01:00Z", id: 1 },
          { kind: "check", name: "lint", status: "completed", conclusion: "success", started_at: "2026-12-01T00:02:00Z", completed_at: "2026-12-01T00:03:00Z", id: 2 },
          { kind: "check", name: "label", status: "completed", conclusion: "cancelled", started_at: "2026-12-01T00:00:00Z", completed_at: "2026-12-01T00:01:00Z", id: 3 },
        ],
      },
    ],
    ...overrides,
  };
}

test("@verify=U1.4 checks collapse to the latest run and a cancelled run is not a failure", async ({
  page,
}) => {
  await page.route(/\/design\/docs\/control\.json/, (route) =>
    route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify(controlSnapshot()),
    }),
  );
  await page.goto("/validation?tab=control");
  const table = page.getByTestId("control-checks-success");
  await expect(table).toContainText("lint: success");
  await expect(table).toContainText("label: cancelled");
  await expect(page.locator("body")).not.toContainText("lint: cancelled");
  await expect(page.locator("body")).not.toContainText("lint: failure");
});

test("@verify=U1.5 a stale snapshot and an unknown coverage reading are labelled", async ({
  page,
}) => {
  await page.route(/\/design\/docs\/control\.json/, (route) =>
    route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify(
        controlSnapshot({
          measured_at: "2000-01-01T00:00:00Z",
          stale_after_seconds: 3600,
          coverage: { ok: null },
          agreement: { ok: null },
        }),
      ),
    }),
  );
  await page.goto("/validation?tab=control");
  await expect(page.getByTestId("control-freshness")).toContainText("STALE");
  await expect(page.getByTestId("control-coverage")).toHaveText("unknown");
  await expect(page.getByTestId("control-agreement")).toHaveText("unknown");
});
