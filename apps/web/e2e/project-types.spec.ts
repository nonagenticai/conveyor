import { expect, test, type Page } from "./fixture";

// conveyor#1641 P4: `/project-types` was a real route with no spec opening it. The screen reads
// the tenant's project requests and their promotion path; an empty tenant says so.
//
// CD-5.11 (S7.4): approving a draft moves it to `stage = "proposed"` first and then calls
// `project_requests.approve`. The screen never fabricates intake fields, refuses an incomplete
// request before any write, and shows every refusal in the notice. The route-doubled cases stub
// the action invocations; the first case reads the real tenant.

const REQUEST_ID = "0195f48b-d000-7000-8000-0000000001a1";

function requestRow(overrides: Record<string, unknown> = {}) {
  return {
    id: REQUEST_ID,
    external_ref: "e2e-project-types",
    external_origin: "conveyor.web",
    status: "draft",
    stage: "clarifying",
    objective: "Ship the intake flow",
    size_estimate: "m",
    complexity: "moderate",
    autonomy: "approval",
    outputs: [{ title: "Business case", note: "" }],
    repository_url: null,
    project_id: null,
    version: 4,
    ...overrides,
  };
}

async function stubRequestList(page: Page, rows: Record<string, unknown>[]) {
  await page.route("**/api/actions/project_requests.list/invocations", (route) =>
    route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({ output: { items: rows, next_cursor: null } }),
    }),
  );
}

async function stubRequests(page: Page, row: Record<string, unknown>) {
  await stubRequestList(page, [row]);
}

function actionInput(body: unknown): Record<string, unknown> {
  return (body as { input?: Record<string, unknown> }).input ?? {};
}

test("the project-types destination renders its request read", async ({ page }) => {
  await page.goto("/project-types");
  await expect(page.getByRole("heading", { name: "Project types", exact: true })).toBeVisible();

  const rows = page.locator("table.table tbody tr");
  const empty = page.getByText("No project request in this tenant yet.");
  await expect(rows.first().or(empty)).toBeVisible();
  await expect(page.locator(".problem")).toHaveCount(0);
});

test("@verify=S7.4.21 [four-state][empty] an empty tenant says so, never a fixture", async ({ page }) => {
  await stubRequestList(page, []);
  await page.goto("/project-types");
  await expect(page.getByText("No project request in this tenant yet.")).toBeVisible();
  await expect(page.getByTestId("project-types-table")).toHaveCount(0);
  await expect(page.locator(".problem")).toHaveCount(0);
});

test("@verify=S7.4.22 [four-state][error] a failed request read is the error panel with a retry", async ({
  page,
}) => {
  await page.route("**/api/actions/project_requests.list/invocations", (route) =>
    route.fulfill({
      status: 500,
      contentType: "application/problem+json",
      body: JSON.stringify({
        type: "internal",
        title: "Internal Server Error",
        status: 500,
        detail: "the project requests could not be read",
      }),
    }),
  );
  await page.goto("/project-types");
  const panel = page.locator("div.panel.problem[role=alert]");
  await expect(panel.getByRole("heading", { name: "That did not load" })).toBeVisible();
  await expect(panel).toContainText("the project requests could not be read");
  await expect(panel.getByRole("button", { name: "Try again" })).toBeVisible();
});

test("@verify=S7.4.17 [four-state][refusal] a complete draft's approve writes only the proposed stage and shows a 422 refusal in the notice", async ({
  page,
}) => {
  await stubRequests(page, requestRow());
  const sequence: string[] = [];
  const updates: Record<string, unknown>[] = [];
  let approveBody: Record<string, unknown> | undefined;
  let updateIfMatch: string | undefined;

  await page.route("**/api/actions/project_requests.update/invocations", async (route) => {
    const request = route.request();
    updates.push(actionInput(request.postDataJSON()));
    updateIfMatch = request.headers()["if-match"];
    sequence.push("update");
    await route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({ output: requestRow({ stage: "proposed", version: 5 }) }),
    });
  });
  await page.route("**/api/actions/project_requests.approve/invocations", async (route) => {
    approveBody = actionInput(route.request().postDataJSON());
    sequence.push("approve");
    await route.fulfill({
      status: 422,
      contentType: "application/problem+json",
      body: JSON.stringify({
        type: "invalid_value",
        title: "Unprocessable Entity",
        status: 422,
        detail: "approve requires a non-blank objective",
        errors: [
          {
            field: "objective",
            code: "required",
            detail: "approve requires a non-blank objective",
          },
        ],
      }),
    });
  });

  await page.goto("/project-types");
  await expect(page.getByTestId("project-types-table")).toBeVisible();
  await page.getByRole("button", { name: "Approve" }).click();

  const notice = page.locator(".notice");
  await expect(notice).toContainText("approve requires a non-blank objective");
  expect(updates).toHaveLength(1);
  // The stage update carries the request id and the target stage only: no fabricated intake
  // defaults overwrite the stored request.
  expect(updates[0]).toEqual({ id: REQUEST_ID, stage: "proposed" });
  expect(Object.keys(updates[0]).sort()).toEqual(["id", "stage"]);
  expect(updateIfMatch).toBe("4");
  expect(approveBody).toEqual({ id: REQUEST_ID });
  expect(sequence).toEqual(["update", "approve"]);
});

test("@verify=S7.4.18 [four-state][happy] approving a complete draft moves it to proposed and reports the approved request", async ({
  page,
}) => {
  await stubRequests(page, requestRow());
  const sequence: string[] = [];

  await page.route("**/api/actions/project_requests.update/invocations", (route) => {
    sequence.push("update");
    return route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({ output: requestRow({ stage: "proposed", version: 5 }) }),
    });
  });
  await page.route("**/api/actions/project_requests.approve/invocations", (route) => {
    sequence.push("approve");
    return route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({
        output: requestRow({ status: "approved", stage: "accepted", version: 6 }),
      }),
    });
  });

  await page.goto("/project-types");
  await expect(page.getByTestId("project-types-table")).toBeVisible();
  await page.getByRole("button", { name: "Approve" }).click();

  await expect(page.locator(".notice")).toContainText(`Request ${REQUEST_ID} approved.`);
  expect(sequence).toEqual(["update", "approve"]);
});

test("@verify=S7.4.19 [four-state][refusal] a 409 request_not_editable update stops before project_requests.approve is called", async ({
  page,
}) => {
  await stubRequests(page, requestRow());
  const sequence: string[] = [];

  await page.route("**/api/actions/project_requests.update/invocations", (route) => {
    sequence.push("update");
    return route.fulfill({
      status: 409,
      contentType: "application/problem+json",
      body: JSON.stringify({
        type: "request_not_editable",
        title: "Conflict",
        status: 409,
        detail: "the project request is approved and no longer editable",
      }),
    });
  });
  await page.route("**/api/actions/project_requests.approve/invocations", (route) => {
    sequence.push("approve");
    return route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({ output: requestRow() }),
    });
  });

  await page.goto("/project-types");
  await expect(page.getByTestId("project-types-table")).toBeVisible();
  await page.getByRole("button", { name: "Approve" }).click();

  const notice = page.locator(".notice");
  await expect(notice).toContainText("request_not_editable");
  await expect(notice).toContainText("no longer editable");
  expect(sequence).toEqual(["update"]);
});

test("@verify=S7.4.20 [four-state][refusal] an incomplete draft is refused before any update or approve is sent", async ({
  page,
}) => {
  await stubRequests(
    page,
    requestRow({
      objective: "   ",
      outputs: [],
      size_estimate: null,
      complexity: null,
      autonomy: null,
    }),
  );
  const calls: string[] = [];

  await page.route("**/api/actions/project_requests.update/invocations", (route) => {
    calls.push("update");
    return route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({ output: requestRow({ stage: "proposed", version: 5 }) }),
    });
  });
  await page.route("**/api/actions/project_requests.approve/invocations", (route) => {
    calls.push("approve");
    return route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({ output: requestRow({ status: "approved", version: 6 }) }),
    });
  });

  await page.goto("/project-types");
  await expect(page.getByTestId("project-types-table")).toBeVisible();
  await page.getByRole("button", { name: "Approve" }).click();

  const notice = page.locator(".notice");
  await expect(notice).toContainText("cannot be approved yet");
  for (const field of ["objective", "outputs", "size_estimate", "complexity", "autonomy"]) {
    await expect(notice).toContainText(field);
  }
  expect(calls).toEqual([]);
});
