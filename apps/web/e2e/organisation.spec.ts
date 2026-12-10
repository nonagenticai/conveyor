// @verify=UI.1 — the organisation spec asserts all four states.
import { expect, test, type APIRequestContext, type Page } from "./fixture";

import {
  answerWaiverPrompt,
  authFor,
  createBoardCard,
  FIXTURE_EVIDENCE_WAIVER,
  invoke,
  isDevAuth,
} from "./helpers";

// #563 T18-2 — Organisation and Jobs: the tenant's positions, the catalogue and release, the
// binding, and the server's own refusals. The fixtures go through the real actions; no screen
// renders a fixture.

let sequence = 0;
function unique(prefix: string): string {
  sequence += 1;
  return `${prefix} ${Date.now()}-${sequence}`;
}

const baseURL = process.env.BASE_URL ?? "http://127.0.0.1:8931";

/** Swap the dev cookie. The file's storageState is alice; bob is the empty tenant. */
async function as(page: Page, login: string) {
  const host = new URL(baseURL).hostname;
  await page.context().addCookies([
    { name: "conveyor_dev", value: login, domain: host, path: "/" },
  ]);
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

test("(happy) the organisation renders the tenant's positions", async ({ page, request }) => {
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

test("(refusal) a self-approval is refused", async ({ page, request }) => {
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

// #2115 UI.1 — the four states: the empty tenant, the failed read, the happy path and a refusal.
test("(empty) an empty tenant says so, never a fixture", async ({ page }) => {
  test.skip(!isDevAuth(), "the deployed suite has one principal; bob is a dev seed");
  await as(page, "bob");
  await page.goto("/organisation");
  await expect(page.getByText("No catalogue positions in this tenant yet.")).toBeVisible();
  await expect(page.locator('[data-testid="organisation-jobs"]')).toHaveCount(0);
});

test("(error) a failed organisation read is the error panel, with a retry", async ({ page }) => {
  await page.route(/\/api\/actions\/industries\.list\/invocations/, (route) =>
    route.fulfill({
      status: 500,
      contentType: "application/problem+json",
      body: JSON.stringify({ detail: "forced by the spec" }),
    }),
  );
  await page.goto("/organisation");
  const panel = page.locator("div.panel.problem[role=alert]");
  await expect(panel.getByRole("heading", { name: "That did not load" })).toBeVisible();
  await expect(panel).toContainText("forced by the spec");
  await expect(panel.getByRole("button", { name: "Try again" })).toBeVisible();
});
