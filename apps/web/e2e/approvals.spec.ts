import { expect, test } from "./fixture";

import { createBoardCard } from "./helpers";

// D77 (#1198): the approvals screen reads each gate's effective self-approval policy and a
// holder of `approvals:write` can record the sole-holder waiver. The policy semantics themselves
// are the server's (proven by #1197); this spec proves the screen's three states.

// The server's `ApprovalOut` always emits `version` and `decisions` (an empty list when no
// decision is recorded); the web model keeps them required so a rename is a Schema error.
const GATE = {
  id: "00000000-0000-4000-8000-000000009198",
  gate: "charter",
  kind: "process",
  status: "pending",
  required_decisions: 1,
  requested_by_label: "Alice",
  created_at: "2026-12-01T10:00:00Z",
  evidence: [],
  target: "project-1",
  approvals: 0,
  requires_answer: false,
  version: 1,
  decisions: [],
};

const POLICY = {
  action: "charter",
  approval: "required",
  self_approval: "forbidden",
  approver_kind: "human",
  conditions: {},
  expires_at: null,
  required_decisions: 1,
};

function json(route: any, body: unknown) {
  return route.fulfill({
    status: 200,
    contentType: "application/json",
    body: JSON.stringify({ output: body }),
  });
}

test("a gate shows its effective policy and the waiver control", async ({ page }) => {
  await page.route("**/api/actions/approvals.list/invocations", (route: any) =>
    json(route, { items: [GATE], next_cursor: null }),
  );
  await page.route("**/api/actions/approval_policies.get/invocations", (route: any) =>
    json(route, POLICY),
  );

  await page.goto("/approvals");
  await expect(page.getByRole("heading", { name: "Approvals" })).toBeVisible();
  await expect(page.getByTestId("policy-self-approval")).toContainText("forbidden");
  await expect(page.getByTestId("record-sole-holder-waiver")).toBeVisible();
});

test("recording the waiver posts the policy and the refetch shows allowed", async ({ page }) => {
  let allowed = false;
  let sent: any;
  await page.route("**/api/actions/approvals.list/invocations", (route: any) =>
    json(route, { items: [GATE], next_cursor: null }),
  );
  await page.route("**/api/actions/approval_policies.get/invocations", (route: any) =>
    json(route, { ...POLICY, self_approval: allowed ? "allowed" : "forbidden" }),
  );
  await page.route("**/api/actions/approval_policies.set/invocations", async (route: any) => {
    sent = route.request().postDataJSON();
    allowed = true;
    await json(route, { ...POLICY, self_approval: "allowed" });
  });

  await page.goto("/approvals");
  await expect(page.getByTestId("policy-self-approval")).toContainText("forbidden");
  await page.getByTestId("record-sole-holder-waiver").click();

  await expect.poll(() => sent?.input?.action).toBe("charter");
  await expect.poll(() => sent?.input?.approval).toBe("required");
  await expect.poll(() => sent?.input?.self_approval).toBe("allowed");
  await expect(page.getByTestId("policy-self-approval")).toContainText("allowed");
  await expect(page.getByTestId("record-sole-holder-waiver")).toHaveCount(0);
});

test("an ineligible tenant's refusal is shown with the server's field", async ({ page }) => {
  await page.route("**/api/actions/approvals.list/invocations", (route: any) =>
    json(route, { items: [GATE], next_cursor: null }),
  );
  await page.route("**/api/actions/approval_policies.get/invocations", (route: any) =>
    json(route, POLICY),
  );
  await page.route("**/api/actions/approval_policies.set/invocations", (route: any) =>
    route.fulfill({
      status: 422,
      contentType: "application/problem+json",
      body: JSON.stringify({
        title: "Unprocessable Entity",
        status: 422,
        detail: "the policy is invalid",
        errors: [
          {
            field: "self_approval",
            code: "invalid_value",
            detail:
              "the sole-holder waiver (D77) requires a tenant with exactly one active human member; this tenant has more",
          },
        ],
      }),
    }),
  );

  await page.goto("/approvals");
  await page.getByTestId("record-sole-holder-waiver").click();
  await expect(page.getByText(/exactly one active human member/)).toBeVisible();
  await expect(page.getByText(/self_approval/)).toBeVisible();
});

// #4725: a change gate puts one line per covered id; run together, the ids cannot be checked.
const QUESTION = [
  "Approve change 1. The approval covers these ids:",
  '- 00000000-0000-4000-8000-000000000001: deliverable "First"',
  '- 00000000-0000-4000-8000-000000000002: deliverable "Second"',
].join("\n");

const MISSING = "The question of this gate is missing, so it cannot be decided here.";
const NEXT = "Request a new gate for the same change with a description.";

test("the missing question names a new gate only where one helps", async ({ page }) => {
  // A new gate does not resume a waiting run.
  const change = { ...GATE, gate: "change", kind: "pm" };
  const run = "00000000-0000-4000-8000-000000004727";
  await page.route("**/api/actions/approvals.list/invocations", (route: any) =>
    json(route, {
      items: [
        { ...change, run_id: null },
        { ...change, id: run, run_id: run },
      ],
      next_cursor: null,
    }),
  );
  await page.route("**/api/actions/approval_policies.get/invocations", (route: any) =>
    json(route, POLICY),
  );

  await page.goto("/approvals");
  await expect(
    page.locator(`.approval-row[data-approval="${change.id}"]`).getByText(`${MISSING} ${NEXT}`, { exact: true }),
  ).toBeVisible();
  await expect(
    page.locator(`.approval-row[data-approval="${run}"]`).getByText(MISSING, { exact: true }),
  ).toBeVisible();
});

test("a gate's question keeps its line breaks", async ({ page }) => {
  await page.route("**/api/actions/approvals.list/invocations", (route: any) =>
    json(route, { items: [{ ...GATE, description: QUESTION }], next_cursor: null }),
  );
  await page.route("**/api/actions/approval_policies.get/invocations", (route: any) =>
    json(route, POLICY),
  );

  await page.goto("/approvals");
  const question = page.locator(".approval-row p", { hasText: "Approve change 1." });
  await expect(question).toBeVisible();
  await expect.poll(async () => (await question.innerText()).split("\n").length).toBe(3);
});

test("a change gate without its question is not offered for a decision", async ({ page }) => {
  await page.route("**/api/actions/approvals.list/invocations", (route: any) =>
    json(route, { items: [{ ...GATE, gate: "change", kind: "pm" }], next_cursor: null }),
  );
  await page.route("**/api/actions/approval_policies.get/invocations", (route: any) =>
    json(route, POLICY),
  );

  await page.goto("/approvals");
  const row = page.locator(".approval-row");
  await expect(row.getByText("The question of this gate is missing")).toBeVisible();
  await expect(row.getByRole("button", { name: "Approve", exact: true })).toBeDisabled();
  await expect(row.getByRole("button", { name: "Reject", exact: true })).toBeDisabled();
});

// #4725: a person who decides on the card reads the gate's own question there.
test("the cockpit shows a gate's question and withholds a change gate without one", async ({
  page,
  request,
}) => {
  const fixture = await createBoardCard(request, `e2e cockpit question ${Date.now()}`);
  const gate = {
    id: "00000000-0000-4000-8000-000000004726",
    card_id: fixture.card.id,
    gate: "change",
    kind: "pm",
    status: "pending",
    description: QUESTION as string | null,
    requires_answer: false,
    required_decisions: 1,
    approvals: 0,
    version: 1,
    decisions: [],
  };
  await page.route("**/api/actions/approvals.list/invocations", (route) =>
    route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({ output: { items: [gate], next_cursor: null } }),
    }),
  );

  await page.goto(`/card/${fixture.card.id}`);
  const shown = page.locator(".approval-question");
  await expect(shown).toBeVisible();
  await expect
    .poll(async () => (await shown.innerText()).split("\n"))
    .toEqual(QUESTION.split("\n"));
  await expect(page.getByRole("button", { name: "Approve" })).toBeEnabled();

  gate.description = null;
  await page.goto(`/card/${fixture.card.id}`);
  await expect(page.getByText("The question of this gate is missing")).toBeVisible();
  await expect(page.getByRole("button", { name: "Approve" })).toBeDisabled();
  await expect(page.getByRole("button", { name: "Reject" })).toBeDisabled();
});
