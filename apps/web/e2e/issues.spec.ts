import { expect, test, type Page } from "./fixture";
import { getJson, invoke } from "./helpers";

// #3179 (T18) — the issue backlog screen reads the live registry through GET /api/issues and
// joins each issue to the tenant's project and development unit. An older stored copy
// (`stale: true`) is named stale and never presented as live data; a list that is not loaded
// yet is a neutral notice, never an error or an empty list.

let sequence = 0;
function unique(prefix: string): string {
  sequence += 1;
  return `${prefix} ${Date.now()}-${sequence}`;
}

function registryBody(
  issues: { number: number; title: string; state: string }[],
  overrides: Record<string, unknown> = {},
) {
  return {
    schema: "issue-registry/v1",
    provenance: {
      tenant: "nonagentic",
      source: "github:nonagenticai/conveyor",
      generated_at: new Date().toISOString(),
    },
    issues: issues.map((issue) => ({
      number: issue.number,
      title: issue.title,
      state: issue.state,
      url: `https://github.com/nonagenticai/conveyor/issues/${issue.number}`,
      labels: [{ name: "unit" }],
      updatedAt: new Date().toISOString(),
    })),
    source: "github",
    stale: false,
    age_seconds: 1,
    ...overrides,
  };
}

async function stubIssues(page: Page, body: unknown, status = 200) {
  await page.route("**/api/issues", (route) =>
    route.fulfill({
      status,
      contentType: status === 200 ? "application/json" : "application/problem+json",
      body: JSON.stringify(body),
    }),
  );
}

test("[four-state][empty] an empty registry renders an honest empty state", async ({ page }) => {
  await stubIssues(page, registryBody([]));
  await page.goto("/issues");
  await expect(page.getByRole("heading", { name: "Issue backlog", level: 1 })).toBeVisible();
  await expect(page.getByText("No issue is reported by the live registry.")).toBeVisible({ timeout: 30_000 });
  await expect(page.locator(".problem")).toHaveCount(0);
});

test("[four-state][error] a failed issue-registry read is the error panel, with a retry", async ({
  page,
}) => {
  await stubIssues(page, { detail: "forced by the spec" }, 500);
  await page.goto("/issues");
  await expect(page.getByRole("heading", { name: "Issue backlog", level: 1 })).toBeVisible();
  const panel = page.locator("div.panel.problem[role=alert]");
  await expect(panel.getByRole("heading", { name: "That did not load" })).toBeVisible({ timeout: 30_000 });
  await expect(panel).toContainText("forced by the spec");
  await expect(panel.getByRole("button", { name: "Try again" })).toBeVisible();
});

test("[four-state][empty] an error/unconfigured registry payload still shows the heading and a clear message", async ({
  page,
}) => {
  await stubIssues(page, {
    type: "issue-registry-unconfigured",
    detail: "tenant public has no registered repository",
  });
  await page.goto("/issues");
  await expect(page.getByRole("heading", { name: "Issue backlog", level: 1 })).toBeVisible();
  await expect(page.getByTestId("issues-empty")).toContainText(
    "The issue registry has no data to show: tenant public has no registered repository",
    { timeout: 30_000 },
  );
});

test("[partial] a partial sweep keeps the heading, shows the rows and names the missing pages", async ({
  page,
}) => {
  await stubIssues(
    page,
    registryBody([{ number: 830001, title: unique("kept row"), state: "OPEN" }], {
      partial: true,
      missing: ["issues page 15"],
    }),
  );
  await page.goto("/issues");
  await expect(page.getByRole("heading", { name: "Issue backlog", level: 1 })).toBeVisible();
  await expect(page.getByTestId("issues-partial")).toContainText("issues page 15", {
    timeout: 30_000,
  });
  await expect(page.locator(`[data-testid="issues-row"][data-number="830001"]`)).toBeVisible();
});

test("@verify=DEVUIP3.1 [four-state][happy] the backlog lists live issues for the repository", async ({
  page,
}) => {
  const firstNumber = 810001;
  const secondNumber = 810002;
  const firstTitle = unique("e2e backlog issue one");
  const secondTitle = unique("e2e backlog issue two");
  await stubIssues(
    page,
    registryBody([
      { number: firstNumber, title: firstTitle, state: "open" },
      { number: secondNumber, title: secondTitle, state: "closed" },
    ]),
  );
  await page.goto("/issues");
  await expect(page.getByTestId("issues-provenance")).toContainText("Live registry", {
    timeout: 30_000,
  });
  const first = page.locator(`[data-testid="issues-row"][data-number="${firstNumber}"]`);
  const second = page.locator(`[data-testid="issues-row"][data-number="${secondNumber}"]`);
  await expect(first).toContainText(firstTitle);
  await expect(first).toContainText("open");
  await expect(second).toContainText(secondTitle);
  await expect(second).toContainText("closed");
});

test("@verify=DEVUIP3.2 [four-state][refusal] selecting an issue opens its linked unit and an older stored copy is not shown as live", async ({
  page,
  request,
}) => {
  const number = 820000 + (Date.now() % 100000);
  const projectRow = await invoke<{ id: string; key: string; version: number }>(
    request,
    "projects.create",
    {
      title: unique("e2e backlog project"),
      project_type_code: "delivery",
    },
  );
  await invoke(
    request,
    "projects.update",
    { id: projectRow.id, meta: { issues: [number] } },
    projectRow.version,
  );
  const me = await getJson<{ principal: { id: string } }>(request, "/api/me");
  const lane = `issue/${number}-backlog`;
  const unit = await invoke<{ id: string }>(request, "development_projects.charter", {
    title: unique("e2e backlog unit"),
    repo: "nonagenticai/conveyor",
    lane,
    issue_ref: `nonagenticai/conveyor#${number}`,
    implementer_id: me.principal.id,
    acceptance_command: "true",
  });
  const title = unique("e2e backlog linked issue");
  await stubIssues(
    page,
    registryBody([{ number, title, state: "OPEN" }]),
  );

  await page.goto("/issues");
  const row = page.locator(`[data-testid="issues-row"][data-number="${number}"]`);
  await expect(row).toContainText(title, { timeout: 30_000 });
  await expect(row).toContainText(projectRow.key);
  await row.getByTestId("issue-open").click();

  const detail = page.getByTestId("issue-detail");
  await expect(detail).toContainText(`#${number}`, { timeout: 30_000 });
  await expect(detail).toContainText(title);
  const linkedUnit = page.getByTestId("issue-linked-unit");
  await expect(linkedUnit).toContainText(lane);
  await expect(linkedUnit).toContainText("chartered");
  await expect(linkedUnit.locator("a")).toHaveAttribute(
    "href",
    `/development?unit=${unit.id}`,
  );

  // An older stored copy is never shown as live data: the banner names it stale.
  await page.unroute("**/api/issues");
  await stubIssues(
    page,
    registryBody([{ number, title, state: "open" }], {
      stale: true,
      age_seconds: 120,
      provenance: {
        tenant: "nonagentic",
        source: "github:nonagenticai/conveyor",
        generated_at: new Date().toISOString(),
      },
    }),
  );
  await page.reload();
  const provenance = page.getByTestId("issues-provenance");
  await expect(provenance).toContainText("last good registry copy", { timeout: 30_000 });
  await expect(provenance).not.toContainText("Live registry");
  await expect(provenance).toHaveAttribute("role", "status");
});

test("@verify=ISSCOLD.10 [four-state][refusal] a not-loaded issue list shows a neutral notice, no error and no zero", async ({
  page,
}) => {
  await stubIssues(
    page,
    {
      type: "issue-registry-not-loaded",
      title: "Service Unavailable",
      status: 503,
      detail: "the issue list is not loaded yet; retry shortly",
    },
    503,
  );
  await page.goto("/issues");
  await expect(page.getByRole("heading", { name: "Issue backlog", level: 1 })).toBeVisible();
  const notice = page.getByTestId("issues-not-loaded");
  await expect(notice).toContainText("The issue list is not loaded yet", { timeout: 30_000 });
  await expect(notice).toHaveAttribute("role", "status");
  await expect(page.locator(".problem")).toHaveCount(0);
  await expect(page.getByText("No issue is reported by the live registry.")).toHaveCount(0);
  await expect(page.getByTestId("issues-empty")).toHaveCount(0);
});
