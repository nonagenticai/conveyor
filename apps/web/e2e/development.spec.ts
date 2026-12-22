import { expect, test, type APIRequestContext, type Page } from "./fixture";
import { authFor, getJson, invoke, isDevAuth } from "./helpers";

// #3179 (T18) — the development-project charter, ordered steps and gate-decision screen over
// the real `development_projects.*` actions and `approvals.decide`. The screen never decides who
// may approve; the server refuses the implementer and the refusal is shown verbatim.

const baseURL = process.env.BASE_URL ?? "http://127.0.0.1:8931";

/** Swap the dev cookie. The file's storageState is alice (admin of dev-a). */
async function as(page: Page, login: string) {
  const host = new URL(baseURL).hostname;
  await page.context().addCookies([
    { name: "conveyor_dev", value: login, domain: host, path: "/" },
  ]);
}

let sequence = 0;
function unique(prefix: string): string {
  sequence += 1;
  return `${prefix} ${Date.now()}-${sequence}`;
}

function uniqueIssueRef(): string {
  sequence += 1;
  return `nonagenticai/conveyor#${Date.now()}${sequence}`;
}

async function principalId(request: APIRequestContext): Promise<string> {
  const me = await getJson<{ principal: { id: string } }>(request, "/api/me");
  return me.principal.id;
}

test("[four-state][empty] an empty development register shows the empty state", async ({
  page,
}) => {
  await page.route("**/api/actions/development_projects.list/invocations", (route) =>
    route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({ output: [] }),
    }),
  );
  await page.goto("/development");
  await expect(page.getByRole("heading", { name: "Development", level: 1 })).toBeVisible();
  await expect(
    page.getByText("No development unit is chartered in this tenant yet."),
  ).toBeVisible({ timeout: 30_000 });
  await expect(page.locator(".problem")).toHaveCount(0);
});

test("[four-state][error] a failed development read is the error panel, with a retry", async ({
  page,
}) => {
  await page.route("**/api/actions/development_projects.list/invocations", (route) =>
    route.fulfill({
      status: 500,
      contentType: "application/problem+json",
      body: JSON.stringify({ detail: "forced by the spec" }),
    }),
  );
  await page.goto("/development");
  const panel = page.locator("div.panel.problem[role=alert]");
  await expect(panel.getByRole("heading", { name: "That did not load" })).toBeVisible({ timeout: 30_000 });
  await expect(panel).toContainText("forced by the spec");
  await expect(panel.getByRole("button", { name: "Try again" })).toBeVisible();
});

test("@verify=DEVUIP2.1 [four-state][happy] chartering a unit shows its ordered steps from the record", async ({
  page,
  request,
}) => {
  const projectRow = await invoke<{ id: string }>(request, "projects.create", {
    title: unique("e2e development project"),
    project_type_code: "delivery",
  });
  const repoSlug = `nonagenticai/dev-${Date.now()}`;
  const repository = await invoke<{ id: string }>(request, "repositories.create", {
    url: `https://github.com/${repoSlug}.git`,
  });
  // repositories.link answers 204 (no body), so post it directly rather than through the
  // JSON-returning invoke helper.
  const linked = await request.post("/api/actions/repositories.link/invocations", {
    headers: { ...authFor("alice") },
    data: { input: { project_id: projectRow.id, repository_id: repository.id } },
  });
  expect(linked.ok(), `repositories.link answered ${linked.status()}`).toBeTruthy();
  const implementer = await principalId(request);
  const lane = `issue/${Date.now()}-dev`;
  const title = unique("e2e development unit");

  await page.goto("/development");
  await expect(page.getByRole("heading", { name: "Development", level: 1 })).toBeVisible();
  await page.getByTestId("development-title-input").fill(title);
  await page.getByTestId("development-repo").fill(repoSlug);
  await page.getByTestId("development-lane").fill(lane);
  await page.getByTestId("development-issue-ref").fill(uniqueIssueRef());
  await page.getByTestId("development-implementer").fill(implementer);
  await page.getByTestId("development-acceptance").fill("true");
  await page.getByTestId("development-charter").click();

  await expect(page.getByTestId("development-notice")).toContainText("chartered", {
    timeout: 30_000,
  });
  const unit = page.getByTestId("development-unit");
  await expect(unit).toBeVisible({ timeout: 30_000 });
  await expect(unit).toContainText(repoSlug);
  await expect(unit).toContainText(lane);
  await expect(unit).toContainText("true");
  const steps = page.getByTestId("development-steps").locator('[data-testid="development-step"]');
  await expect(steps).toHaveCount(8);
  await expect(
    page.locator('[data-testid="development-step"][data-step="branch"]'),
  ).toHaveAttribute("data-state", "pending");

  // Record the branch step from the screen; the state is read back from the record.
  await page.getByTestId("development-step-name").selectOption("branch");
  await page
    .getByTestId("development-step-evidence")
    .fill(JSON.stringify({ name: lane, base: "main" }));
  await page.getByTestId("development-record-step").click();
  await expect(page.getByTestId("development-notice")).toContainText("Step recorded", {
    timeout: 30_000,
  });
  await expect(
    page.locator('[data-testid="development-step"][data-step="branch"]'),
  ).toHaveAttribute("data-state", "recorded");
});

test("@verify=DEVUIP2.2 [four-state][refusal] the implementer cannot decide its own gate and the approver records the decision", async ({
  page,
  request,
}) => {
  test.skip(!isDevAuth(), "the gates need a second principal; the dev seed carries dev:reviewer");
  const implementer = await principalId(request);
  const lane = `issue/${Date.now()}-gate`;
  const unit = await invoke<{ id: string }>(request, "development_projects.charter", {
    title: unique("e2e gate unit"),
    repo: "nonagenticai/conveyor",
    lane,
    issue_ref: uniqueIssueRef(),
    implementer_id: implementer,
    acceptance_command: "true",
  });
  const head = "a".repeat(40);
  await invoke(request, "development_projects.record_step", {
    development_project_id: unit.id,
    step: "branch",
    evidence: { name: lane, base: "main" },
  });
  await invoke(request, "development_projects.record_step", {
    development_project_id: unit.id,
    step: "pull_request",
    evidence: {
      number: 1,
      url: "https://github.com/nonagenticai/conveyor/pull/1",
      head_sha: head,
    },
  });
  await invoke(request, "development_projects.record_step", {
    development_project_id: unit.id,
    step: "ci",
    evidence: { run_id: "e2e-run-1", sha: head, verdict: "green" },
  });

  await page.goto(`/development?unit=${unit.id}`);
  await expect(page.getByTestId("development-unit")).toBeVisible({ timeout: 40_000 });
  await page.getByTestId("development-open-review").click();
  await expect(page.getByTestId("development-notice")).toContainText("review_gate", {
    timeout: 30_000,
  });
  const reviewRow = page.locator(
    '[data-testid="development-gate"][data-gate="development_projects.review"]',
  );
  await expect(reviewRow).toHaveAttribute("data-status", "pending");

  // The implementer attempts to decide its own gate: the action refuses and the screen shows it.
  await reviewRow.getByTestId("development-gate-approve").click();
  const notice = page.getByTestId("development-notice");
  await expect(notice).toContainText("approvals.decide refused", { timeout: 30_000 });
  await expect(notice).toContainText(/cannot decide/i);
  const stillPending = await invoke<{ gates: { gate: string; status: string }[] }>(
    request,
    "development_projects.get",
    { development_project_id: unit.id },
  );
  expect(
    stillPending.gates.find((gate) => gate.gate === "development_projects.review")?.status,
  ).toBe("pending");

  // The designated approver (dev:reviewer) decides it from the screen.
  await as(page, "reviewer");
  await page.goto(`/development?unit=${unit.id}`);
  await expect(page.getByTestId("development-unit")).toBeVisible({ timeout: 40_000 });
  const reviewRowReviewer = page.locator(
    '[data-testid="development-gate"][data-gate="development_projects.review"]',
  );
  await expect(reviewRowReviewer).toHaveAttribute("data-status", "pending");
  await reviewRowReviewer.getByTestId("development-gate-approve").click();
  await expect(page.getByTestId("development-notice")).toContainText("Gate decision recorded", {
    timeout: 30_000,
  });
  await expect(reviewRowReviewer).toHaveAttribute("data-status", "approved", {
    timeout: 30_000,
  });
  const decided = await invoke<{ gates: { gate: string; status: string }[] }>(
    request,
    "development_projects.get",
    { development_project_id: unit.id },
  );
  expect(
    decided.gates.find((gate) => gate.gate === "development_projects.review")?.status,
  ).toBe("approved");
});
