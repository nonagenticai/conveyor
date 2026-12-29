import { expect, test } from "@playwright/test";

// T18 (#3179) — the walk parity for the development surfaces: repository connect, the
// development-project charter list and the live issue backlog. Reads are served by the action
// endpoints and GET /api/issues; each destination renders its rows and no problem panel.

function output(body: unknown) {
  return {
    status: 200,
    contentType: "application/json",
    body: JSON.stringify({ output: body }),
  };
}

test("the repositories destination lists the tenant's repositories", async ({ page }) => {
  await page.route("**/api/actions/repositories.list/invocations", (route) =>
    route.fulfill(
      output({
        items: [
          {
            id: "00000000-0000-4000-8000-0000000e2f01",
            provider: "github",
            url: "https://github.com/nonagenticai/conveyor.git",
            default_branch: "main",
            installation_ref: "inst-walk",
            version: 1,
          },
        ],
      }),
    ),
  );
  await page.goto("/repositories");
  await expect(page.getByRole("heading", { name: "Repositories", level: 1 })).toBeVisible();
  await expect(page.getByTestId("walk-repositories-table")).toContainText(
    "https://github.com/nonagenticai/conveyor.git",
  );
  await expect(page.locator(".problem")).toHaveCount(0);
});

test("the development destination lists charter units with their latest step", async ({ page }) => {
  await page.route("**/api/actions/development_projects.list/invocations", (route) =>
    route.fulfill(
      output([
        {
          id: "00000000-0000-4000-8000-0000000e2f02",
          project_id: "00000000-0000-4000-8000-0000000e2f03",
          project_key: "WALK-UNIT",
          repo: "nonagenticai/conveyor",
          lane: "issue/1-walk",
          issue_ref: "nonagenticai/conveyor#1",
          status: "chartered",
          latest_step: "branch",
        },
      ]),
    ),
  );
  await page.goto("/development");
  await expect(page.getByRole("heading", { name: "Development", level: 1 })).toBeVisible();
  await expect(page.getByTestId("walk-development-table")).toContainText("issue/1-walk");
  await expect(page.locator(".problem")).toHaveCount(0);
});

test("the issue backlog reads the live registry and names the fallback stale", async ({ page }) => {
  await page.route("**/api/issues", (route) =>
    route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({
        schema: "issue-registry/v1",
        provenance: { source: "github:nonagenticai/conveyor" },
        source: "github",
        stale: false,
        age_seconds: 1,
        issues: [
          {
            number: 1,
            title: "live backlog issue",
            state: "OPEN",
            url: "https://github.com/nonagenticai/conveyor/issues/1",
            labels: [],
          },
        ],
      }),
    }),
  );
  await page.goto("/issues");
  await expect(page.getByRole("heading", { name: "Issue backlog", level: 1 })).toBeVisible();
  await expect(page.getByTestId("walk-issues-table")).toContainText("live backlog issue");
  await expect(page.getByTestId("walk-issues")).toContainText("Live registry");
  await expect(page.locator(".problem")).toHaveCount(0);
});

test("the issue backlog keeps its heading and a clear message for an unconfigured registry", async ({
  page,
}) => {
  await page.route("**/api/issues", (route) =>
    route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({
        type: "issue-registry-unconfigured",
        detail: "tenant public has no registered repository",
        issues: [],
      }),
    }),
  );
  await page.goto("/issues");
  await expect(page.getByRole("heading", { name: "Issue backlog", level: 1 })).toBeVisible();
  await expect(page.getByTestId("walk-issues")).toContainText(
    "The issue registry has no data to show: tenant public has no registered repository",
  );
});
