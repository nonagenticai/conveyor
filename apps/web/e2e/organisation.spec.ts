import { expect, test, type APIRequestContext, type Page } from "./fixture";

import {
  answerWaiverPrompt,
  authFor,
  createBoardCard,
  FIXTURE_EVIDENCE_WAIVER,
  invoke,
} from "./helpers";

// #563 T18-2 — Organisation and Jobs: the tenant's positions, the catalogue and release, the
// binding, and the server's own refusals. The fixtures go through the real actions; no screen
// renders a fixture.

let sequence = 0;
function unique(prefix: string): string {
  sequence += 1;
  return `${prefix} ${Date.now()}-${sequence}`;
}

async function industry(
  request: APIRequestContext,
  key: string,
  name: string,
): Promise<string> {
  const row = await invoke<{ id: string }>(request, "industries.create", { key, name });
  return row.id;
}

async function department(
  request: APIRequestContext,
  name: string,
  industryId: string,
): Promise<string> {
  const row = await invoke<{ id: string }>(request, "departments.create", {
    name,
    industry_id: industryId,
    ordinal: 1,
    is_primary: true,
  });
  return row.id;
}

async function position(
  request: APIRequestContext,
  title: string,
  industryId: string,
  departmentId: string,
): Promise<string> {
  const row = await invoke<{ id: string }>(request, "job_catalogue.create", {
    job_key: `e2e_position_${Date.now()}`.slice(0, 60),
    industry_id: industryId,
    family: "engineering",
    title,
    departments: [{ department_id: departmentId, ordinal: 1, is_primary: true }],
  });
  return row.id;
}

// #2095 UI.1 — the four-state case beside the happy path. The reads the Organisation screen makes
// are action pages; both the empty and the error state are the server's own shapes (an empty page
// and a problem document), never a rendered fixture.
const ORG_READS = [
  "industries.list",
  "departments.list",
  "job_catalogue.list",
  "approval_policies.list",
  "decision_policies.list",
  "refinements.list",
  "laya_configs.list",
  "ladder.list",
  "job_authorities.get",
  "authority.list",
];

async function stubOrgReads(page: Page, status: number, body: unknown) {
  for (const name of ORG_READS) {
    await page.route(`**/api/actions/${name}/invocations`, (route) =>
      route.fulfill({
        status,
        contentType: status === 200 ? "application/json" : "application/problem+json",
        body: JSON.stringify(body),
      }),
    );
  }
}

test("[four-state][empty] an empty tenant says so, never a fixture", async ({ page }) => {
  await stubOrgReads(page, 200, { output: { items: [], next_cursor: null } });
  await page.goto("/organisation");
  await expect(page.getByRole("heading", { name: "Organisation", level: 1 })).toBeVisible();
  await expect(page.getByText(/No .+ in this tenant yet\./).first()).toBeVisible();
  await expect(page.locator(".problem")).toHaveCount(0);
});

test("[four-state][error] a failed organisation read is the error panel, with a retry", async ({
  page,
}) => {
  await stubOrgReads(page, 500, { detail: "forced by the spec" });
  await page.goto("/organisation");
  const panel = page.locator("div.panel.problem[role=alert]");
  await expect(panel.getByRole("heading", { name: "That did not load" })).toBeVisible();
  await expect(panel).toContainText("forced by the spec");
  await expect(panel.getByRole("button", { name: "Try again" })).toBeVisible();
});

test("@verify=UI.1 [four-state][happy] the organisation renders the tenant's positions", async ({ page, request }) => {
  const industryName = unique("e2e industry");
  const industryId = await industry(request, `e2e_industry_${Date.now()}`, industryName);
  const departmentName = unique("e2e department");
  const departmentId = await department(request, departmentName, industryId);
  const title = unique("e2e position");
  await position(request, title, industryId, departmentId);

  await page.goto("/organisation");

  await expect(page.locator('[data-testid="organisation-industries"]')).toContainText(industryName);
  await expect(page.locator('[data-testid="organisation-departments"]')).toContainText(
    departmentName,
  );
  await expect(page.locator('[data-testid="organisation-jobs"]')).toContainText(title);
});

test("@verify=D1.department.1 the organisation writes through its actions", async ({ page, request }) => {
  const industryName = unique("e2e form industry");
  await industry(request, `e2e_form_industry_${Date.now()}`, industryName);
  await invoke(request, "approval_policies.set", {
    action: "cards.archive",
    approval: "required",
    self_approval: "forbidden",
  });
  const departmentName = unique("e2e form department");

  await page.goto("/organisation");
  await page
    .locator('label.field:has-text("Name") input')
    .first()
    .fill(departmentName);
  await page
    .locator('label.field:has-text("Industry") select')
    .first()
    .selectOption({ label: industryName });
  await page.getByRole("button", { name: "Create department" }).click();

  await expect(page.locator("p.notice[role=alert]")).toContainText("Department created.");
  await expect(page.locator('[data-testid="organisation-departments"]')).toContainText(
    departmentName,
  );
  await page.getByTestId("organisation-tab-approval-policies").click();
  await expect(page).toHaveURL(/[?&]tab=approval-policies\b/);
  await expect(page.locator('[data-testid="organisation-approval-policies"]')).toContainText(
    "cards.archive",
  );
});

test("the organisation group's other destinations render", async ({ page }) => {
  for (const [path, heading] of [
    ["/agents", "Agents"],
    ["/decisions", "Decisions"],
    ["/project-types", "Project types"],
  ] as const) {
    await page.goto(path);
    // Name matching is a case-insensitive substring: the Decisions screen also has an
    // "Recorded decisions" h2, so address the destination's own h1.
    await expect(page.getByRole("heading", { name: heading, level: 1 })).toBeVisible();
    await expect(page.locator(".problem[role=alert]")).toHaveCount(0);
  }
});

test("[four-state][refusal] a self-approval is refused", async ({ page, request }) => {
  await invoke(request, "approval_policies.set", {
    action: "cards.archive",
    approval: "required",
    self_approval: "forbidden",
  });
  const title = unique("e2e self-gate");
  const fixture = await createBoardCard(request, title);

  // SPEC_V2 §5.4: the gate refuses to open with no typed evidence. The fixture's subject is the
  // gate's self-approval rule, not a document, so the console's bridge records the waiver reason.
  answerWaiverPrompt(page, [FIXTURE_EVIDENCE_WAIVER]);
  await page.goto(`/board/${fixture.boardId}`);
  const card = page.locator(".card", { hasText: title });
  await expect(card).toBeVisible();
  await card.getByRole("button", { name: "Archive" }).click();
  await expect(page.locator(".toast")).toContainText("Waiting for approval");

  const target = `card/${fixture.card.id}/archive`;
  const gates = await invoke<{ items: { id: string; target?: string }[] }>(
    request,
    "approvals.list",
    { status: "pending", limit: 50 },
  );
  const gate = gates.items.find((row) => row.target === target);
  expect(gate, "the archive left a pending gate naming its target").toBeTruthy();

  // The screen names the missing second approver rather than hiding the control.
  await page.goto("/approvals");
  const row = page.locator("article").filter({ hasText: target }).first();
  await expect(row).toBeVisible();
  await expect(row.locator("button", { hasText: "Approve" })).toBeDisabled();
  await expect(row).toContainText(/self|approv/i);

  // And the server refuses the same act if the caller bypasses the control.
  const refusal = await request.post(`/api/actions/approvals.decide/invocations`, {
    headers: authFor("alice"),
    data: { input: { approval_id: gate!.id, decision: "approve" } },
  });
  expect(refusal.status()).toBeGreaterThanOrEqual(400);
  const body = await refusal.text();
  expect(body).toMatch(/self|approv/i);
});

// conveyor#1702 D4 — a structured request between two seats is created through the typed
// sheet and answered with the server's verdict rendered on the row.
test("@verify=D4.2 a structured request renders and its answer is recorded", async ({
  page,
  request,
}) => {
  const tag = Date.now();
  const people = await invoke<{ items: { user_id: string }[] }>(request, "members.list", {
    limit: 50,
  });
  const programme = await invoke<{ id: string }>(request, "programmes.create", {
    name: `Request programme ${tag}`,
  });
  const from = await invoke<{ id: string }>(request, "positions.create", {
    chain: "change",
    scope_kind: "programme",
    scope_id: programme.id,
    holder_user_id: people.items[0].user_id,
    title: `Requester ${tag}`,
  });
  const to = await invoke<{ id: string }>(request, "positions.create", {
    chain: "change",
    scope_kind: "programme",
    scope_id: programme.id,
    holder_user_id: people.items[0].user_id,
    parent_position_id: from.id,
    title: `Addressee ${tag}`,
  });

  await page.goto("/organisation");
  await page.getByTestId("request-collaboration").click();
  const sheet = page.getByTestId("action-sheet");
  await expect(sheet).toBeVisible();
  await sheet.locator("label.form-row").filter({ hasText: /^kind\b/ }).locator("input").fill("review");
  await sheet
    .locator("label.form-row")
    .filter({ hasText: /^from_position_id\b/ })
    .locator("input")
    .fill(from.id);
  await sheet
    .locator("label.form-row")
    .filter({ hasText: /^to_position_id\b/ })
    .locator("input")
    .fill(to.id);
  await sheet
    .locator("label.form-row")
    .filter({ hasText: /^subject_kind\b/ })
    .locator("input")
    .fill("programme");
  await sheet
    .locator("label.form-row")
    .filter({ hasText: /^subject_id\b/ })
    .locator("input")
    .fill(programme.id);
  await sheet.getByRole("button", { name: "Invoke" }).click();
  await sheet.getByRole("button", { name: "Close" }).click();

  const table = page.getByTestId("organisation-requests");
  const row = table.locator("tr", { hasText: programme.id });
  await expect(row).toContainText("review");
  await row.getByTestId("answer-request").click();
  const answer = page.getByTestId("action-sheet");
  await answer.locator("label.form-row").filter({ hasText: /^verdict\b/ }).locator("input").fill("accepted");
  await answer.getByRole("button", { name: "Invoke" }).click();
  await answer.getByRole("button", { name: "Close" }).click();
  await expect(table.locator("tr", { hasText: programme.id })).toContainText("accepted");
});

// conveyor#1810 — the screen follows the action's next_cursor: the Load more control sends the
// cursor and appends the second page rather than replacing the first.
test("the request list follows next_cursor", async ({ page, request }) => {
  const tag = Date.now();
  const people = await invoke<{ items: { user_id: string }[] }>(request, "members.list", {
    limit: 50,
  });
  const programme = await invoke<{ id: string }>(request, "programmes.create", {
    name: `Paging programme ${tag}`,
  });
  const from = await invoke<{ id: string }>(request, "positions.create", {
    chain: "change",
    scope_kind: "programme",
    scope_id: programme.id,
    holder_user_id: people.items[0].user_id,
    title: `Paging requester ${tag}`,
  });
  const to = await invoke<{ id: string }>(request, "positions.create", {
    chain: "change",
    scope_kind: "programme",
    scope_id: programme.id,
    holder_user_id: people.items[0].user_id,
    parent_position_id: from.id,
    title: `Paging addressee ${tag}`,
  });
  for (let index = 0; index < 51; index += 1) {
    await invoke(request, "collaboration.request", {
      kind: "review",
      from_position_id: from.id,
      to_position_id: to.id,
      subject_kind: "programme",
      subject_id: programme.id,
    });
  }

  await page.goto("/organisation");
  const rows = page.getByTestId("organisation-requests").locator("tbody tr");
  await expect(rows).toHaveCount(50);

  const [pageTwo] = await Promise.all([
    page.waitForResponse(
      (response) =>
        response.url().includes("/collaboration.list/invocations") &&
        (response.request().postData() ?? "").includes('"cursor"'),
    ),
    page.getByRole("button", { name: "Load more" }).click(),
  ]);
  const output = (await pageTwo.json()).output as { items: unknown[] };
  expect(output.items.length).toBeGreaterThan(0);
  await expect.poll(async () => rows.count()).toBe(50 + output.items.length);
});

// @verify=ORG1.1 conveyor#2730 — the organisation page carries the studio's five tabs: the
// authority matrix renders from the tenant rows, the decision ledger and job performance render
// from their own reads, and an absent authority read names its gate instead of an empty matrix.
test("@verify=ORG1.1 the authority matrix renders from tenant rows and an absent read names its gate", async ({
  page,
  request,
}) => {
  // Given a tenant with positions and decisions.
  const industryName = unique("e2e authority industry");
  const industryId = await industry(request, `e2e_authority_${Date.now()}`, industryName);
  const departmentName = unique("e2e authority department");
  const departmentId = await department(request, departmentName, industryId);
  const title = unique("e2e authority position");
  await position(request, title, industryId, departmentId);
  const caseKind = `e2e_org_case_${Date.now()}`;
  await invoke(request, "decision_policies.create", {
    kind: caseKind,
    threshold: 0.5,
    fail_policy: "closed",
    action: "handover",
  });

  // The screen asks the tenant-scoped authority matrix and ladder reads when it mounts.
  const matrixRead = page.waitForResponse((response) =>
    response.url().includes("/api/actions/job_authorities.get/invocations"),
  );
  const ladderRead = page.waitForResponse((response) =>
    response.url().includes("/api/actions/ladder.list/invocations"),
  );

  // When the operator opens /organisation?tab=authority ...
  await page.goto("/organisation?tab=authority");
  await expect(page.getByRole("heading", { name: "Organisation", level: 1 })).toBeVisible();
  await expect(
    page.getByRole("tab", { name: "Authority matrix", exact: true }),
  ).toHaveAttribute("aria-selected", "true");
  expect((await matrixRead).ok()).toBeTruthy();
  expect((await ladderRead).ok()).toBeTruthy();

  // Then the authority matrix renders from the tenant rows.
  const matrix = page.getByTestId("organisation-authority-matrix");
  await expect(matrix).toBeVisible();
  await expect(matrix).toContainText("PM");
  await expect(matrix).toContainText("Delivery job");
  await expect(matrix.locator("tbody tr").first()).toContainText(/granted|withheld/);
  await expect(matrix).toContainText("cards.create");

  // The decision ladder tab renders the decision ledger from the tenant's ladder rows.
  await page.getByRole("tab", { name: "Decision ladder", exact: true }).click();
  await expect(page).toHaveURL(/[?&]tab=ladder\b/);
  await expect(page.getByRole("heading", { name: "Decision ledger" })).toBeVisible();
  await expect(
    page
      .getByTestId("organisation-decision-ledger")
      .or(page.getByText(/No ladder decisions in this tenant yet/)),
  ).toBeVisible();

  // Refinements & laya config renders the tenant's decision policies, refinements and laya rows.
  await page.getByRole("tab", { name: "Refinements & laya config", exact: true }).click();
  await expect(page).toHaveURL(/[?&]tab=refinements\b/);
  await expect(page.getByTestId("organisation-decision-policies")).toContainText(caseKind);
  await expect(
    page
      .getByTestId("organisation-laya-configs")
      .or(page.getByText(/No laya configurations in this tenant yet/)),
  ).toBeVisible();

  // Job performance renders the execution rows and the positions from the tenant's own reads.
  await page.getByRole("tab", { name: "Job performance", exact: true }).click();
  await expect(page).toHaveURL(/[?&]tab=performance\b/);
  await expect(
    page
      .getByTestId("organisation-performance")
      .or(page.getByText(/No job execution rows in this tenant yet/)),
  ).toBeVisible();
  await expect(page.getByTestId("organisation-performance-jobs")).toContainText(title);
  await expect(page.getByRole("link", { name: "Open metering" })).toBeVisible();

  // And an absent read names its gate: with job_authorities.get off the manifest the matrix is
  // replaced by the gate naming it, never an empty table.
  await page.route(/\/api\/actions$/, async (route) => {
    const response = await route.fetch();
    const body = (await response.json()) as { actions?: { name: string }[] };
    body.actions = (body.actions ?? []).filter((entry) => entry.name !== "job_authorities.get");
    await route.fulfill({ response, body: JSON.stringify(body) });
  });
  await page.goto("/organisation?tab=authority");
  const gate = page.getByTestId("organisation-authority-gate");
  await expect(gate).toBeVisible();
  await expect(gate).toContainText("job_authorities.get is not in this role's manifest");
  await expect(page.getByTestId("organisation-authority-matrix")).toHaveCount(0);
});
