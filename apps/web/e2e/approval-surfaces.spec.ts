import { expect, test, type Page } from "./fixture";

// S7.3: approval and question surfaces in the shell canvas host. An `approval` surface renders
// its subject/kind/decision and `approve`/`reject` buttons; a `question` surface renders its
// declared TextField inputs and `answer` button; both POST through
// `POST /api/copilot/conversations/{id}/surface/actions` (the server re-emits and validates the
// surface, then invokes `approvals.decide` with the normal dual control). The canvas shows the
// distinct result states — a recorded decision, a dual-control quorum still pending, and an
// RFC 9457 refusal with its code and detail — and a subject-`approval` conversation on
// `/approvals` renders its approval surface. Only the conversation reads/actions are route
// doubles (as in surface.spec.ts / intake.spec.ts); the canvas host, renderer and rail are real.

const CONVERSATION_ID = "0195f48b-d000-7000-8000-0000000000d1";
const APPROVAL_ID = "0195f48b-d000-7000-8000-0000000000d2";
const APPROVAL_SURFACE_ID = `approval:approval:${APPROVAL_ID}`;
const CLARIFY_CONVERSATION_ID = "0195f48b-d000-7000-8000-0000000000d3";
const REQUEST_ID = "0195f48b-d000-7000-8000-0000000000d4";
const CLARIFY_APPROVAL_ID = "0195f48b-d000-7000-8000-0000000000d5";
const QUESTION_SURFACE_ID = `question:project_request:${REQUEST_ID}`;
const CATALOG_ID = "https://a2ui.org/specification/v1_0/catalogs/basic/catalog.json";

/** The real `approval` surface document (`crates/actions/src/surface/emit/approval.rs`). */
function approvalDocument() {
  return {
    version: "1.0",
    createSurface: {
      surfaceId: APPROVAL_SURFACE_ID,
      catalogId: CATALOG_ID,
      metadata: { locale: "en", direction: "ltr" },
      components: [
        { id: "root", component: "Card", child: "col" },
        {
          id: "subject",
          component: "Text",
          text: "Approve the portal definition",
          variant: "body",
        },
        {
          id: "kind",
          component: "Text",
          text: "Approval kind: project_request.definition",
          variant: "caption",
        },
        {
          id: "decision",
          component: "Text",
          text: "Decide the portal.definition gate (project_request.definition)",
          variant: "body",
        },
        {
          id: "detail",
          component: "Text",
          text: `status: pending; target: project_request:${REQUEST_ID}`,
          variant: "caption",
        },
        { id: "approve-label", component: "Text", text: "Approve" },
        {
          id: "approve",
          component: "Button",
          child: "approve-label",
          action: {
            event: {
              name: "approve",
              context: {
                kind: "project_request.definition",
                approval_id: APPROVAL_ID,
              },
            },
          },
        },
        { id: "reject-label", component: "Text", text: "Reject" },
        {
          id: "reject",
          component: "Button",
          child: "reject-label",
          action: {
            event: {
              name: "reject",
              context: {
                kind: "project_request.definition",
                approval_id: APPROVAL_ID,
              },
            },
          },
        },
        {
          id: "col",
          component: "Column",
          children: ["subject", "kind", "decision", "detail", "approve", "reject"],
        },
      ],
      dataModel: {},
    },
  };
}

/**
 * The real `question` surface document for a `project_request.clarify` approval
 * (`crates/actions/src/surface/emit/question.rs`): each declared question field is a TextField
 * bound to `/<key>` and the `answer` button resolves every field at click time plus the literal
 * approval id the server declared.
 */
function questionDocument() {
  return {
    version: "1.0",
    createSurface: {
      surfaceId: QUESTION_SURFACE_ID,
      catalogId: CATALOG_ID,
      metadata: { locale: "en", direction: "ltr" },
      components: [
        { id: "root", component: "Card", child: "col" },
        {
          id: "prompt",
          component: "Text",
          text: "Clarify the project request: Launch the portal",
          variant: "body",
        },
        {
          id: "context",
          component: "Text",
          text: "Request objective: Launch the portal",
          variant: "caption",
        },
        {
          id: "field-0",
          component: "TextField",
          label: "objective",
          value: { "@path": "/objective" },
          variant: "longText",
        },
        {
          id: "field-1",
          component: "TextField",
          label: "size estimate",
          value: { "@path": "/size_estimate" },
          variant: "shortText",
        },
        { id: "answer-label", component: "Text", text: "Answer" },
        {
          id: "answer",
          component: "Button",
          child: "answer-label",
          action: {
            event: {
              name: "answer",
              context: {
                objective: { "@path": "/objective" },
                size_estimate: { "@path": "/size_estimate" },
                approval_id: CLARIFY_APPROVAL_ID,
              },
            },
          },
        },
        {
          id: "col",
          component: "Column",
          children: ["prompt", "context", "field-0", "field-1", "answer"],
        },
      ],
      dataModel: { objective: "", size_estimate: "" },
    },
  };
}

type SurfaceEnvelope = {
  surface_id: string;
  kind: string;
  subject_kind: string;
  subject_id: string;
  document: unknown;
};

function approvalEnvelope(): SurfaceEnvelope {
  return {
    surface_id: APPROVAL_SURFACE_ID,
    kind: "approval",
    subject_kind: "approval",
    subject_id: APPROVAL_ID,
    document: approvalDocument(),
  };
}

function questionEnvelope(): SurfaceEnvelope {
  return {
    surface_id: QUESTION_SURFACE_ID,
    kind: "question",
    subject_kind: "project_request",
    subject_id: REQUEST_ID,
    document: questionDocument(),
  };
}

type SurfaceResult =
  | { status: 200; surface: SurfaceEnvelope | null }
  | { status: number; problem: Record<string, unknown> };

function approvalConversation() {
  return {
    id: CONVERSATION_ID,
    title: "Portal definition gate",
    subject_kind: "approval",
    subject_id: APPROVAL_ID,
    position_id: null,
    status: "active",
    updated_at: null,
  };
}

function clarifyConversation() {
  return {
    id: CLARIFY_CONVERSATION_ID,
    title: "Portal clarification",
    subject_kind: "project_request",
    subject_id: REQUEST_ID,
    position_id: null,
    status: "active",
    updated_at: null,
  };
}

interface StubOptions {
  conversations: unknown[];
  surface: (conversationId: string) => SurfaceResult | Promise<SurfaceResult>;
  onSurfaceRead?: () => void;
}

/** Route doubles for the copilot reads the rail and canvas host make (surface.spec.ts pattern). */
async function stubCopilot(page: Page, options: StubOptions) {
  await page.route("**/api/copilot/agents", (route) =>
    route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({ agents: [] }),
    }),
  );
  // The rail's scope read for a project_request subject (the clarification conversation).
  await page.route("**/api/actions/project_requests.get/invocations", (route) =>
    route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({
        output: {
          id: REQUEST_ID,
          status: "draft",
          stage: "clarifying",
          scope_kind: null,
          objective: null,
          version: 1,
        },
      }),
    }),
  );
  await page.route("**/api/copilot/conversations**", async (route) => {
    const request = route.request();
    const url = new URL(request.url());
    if (request.method() === "GET" && url.pathname === "/api/copilot/conversations") {
      return route.fulfill({
        status: 200,
        contentType: "application/json",
        body: JSON.stringify({ items: options.conversations, next_before: null }),
      });
    }
    const turns = url.pathname.match(/^\/api\/copilot\/conversations\/([^/]+)\/turns$/);
    if (request.method() === "GET" && turns) {
      return route.fulfill({
        status: 200,
        contentType: "application/json",
        body: JSON.stringify({ items: [], next_seq: null }),
      });
    }
    const surface = url.pathname.match(/^\/api\/copilot\/conversations\/([^/]+)\/surface$/);
    if (request.method() === "GET" && surface) {
      options.onSurfaceRead?.();
      const result = await options.surface(surface[1]);
      if ("problem" in result) {
        return route.fulfill({
          status: result.status,
          contentType: "application/problem+json",
          body: JSON.stringify(result.problem),
        });
      }
      return route.fulfill({
        status: 200,
        contentType: "application/json",
        body: JSON.stringify({ surface: result.surface }),
      });
    }
    return route.fallback();
  });
}

/** The `/approvals` destination's own reads, so the empty state does not wait on the server. */
async function stubEmptyApprovals(page: Page) {
  for (const action of ["approvals.list", "documents.list"]) {
    await page.route(
      (url) => url.pathname === `/api/actions/${action}/invocations`,
      (route) =>
        route.fulfill({
          status: 200,
          contentType: "application/json",
          body: JSON.stringify({ output: { items: [], next_cursor: null } }),
        }),
    );
  }
}

async function selectConversation(page: Page) {
  const rail = page.getByTestId("chat-rail");
  await expect(rail).toBeVisible();
  const item = rail.locator('[data-testid="chat-conversation"]').first();
  await expect(item).toBeVisible();
  await item.click();
  return rail;
}

function decisionResult(action: string, approval: Record<string, unknown>) {
  return {
    status: 200,
    contentType: "application/json",
    body: JSON.stringify({
      surface_id: APPROVAL_SURFACE_ID,
      action,
      result: "decision",
      approval: { id: APPROVAL_ID, kind: "project_request.definition", ...approval },
    }),
  };
}

test("@verify=S7.3.1 [four-state][empty] an approval-subject conversation with no surface leaves the Approvals destination in place", async ({
  page,
}) => {
  await stubEmptyApprovals(page);
  await stubCopilot(page, {
    conversations: [approvalConversation()],
    surface: () => ({ status: 200, surface: null }),
  });
  await page.goto("/approvals");
  await expect(page.getByRole("heading", { name: "Approvals" })).toBeVisible();
  await selectConversation(page);
  await expect(page.getByTestId("canvas-surface")).toHaveCount(0);
  await expect(page.getByRole("heading", { name: "Approvals" })).toBeVisible();
  await expect(page.getByTestId("surface-notice")).toHaveCount(0);
  await expect(page.getByTestId("surface-status")).toHaveCount(0);
});

test("@verify=S7.3.2 [four-state][error] a failed approval surface read shows the canvas error with the server's detail", async ({
  page,
}) => {
  await stubCopilot(page, {
    conversations: [approvalConversation()],
    surface: () => ({
      status: 503,
      problem: {
        type: "surface_unavailable",
        title: "Service Unavailable",
        status: 503,
        detail: "the approval surface could not be read",
      },
    }),
  });
  await page.goto("/approvals");
  await selectConversation(page);
  await expect(page.getByRole("heading", { name: "That did not load" })).toBeVisible();
  await expect(page.getByText("the approval surface could not be read")).toBeVisible();
  await expect(page.getByTestId("canvas-surface")).toHaveCount(0);
});

test("@verify=S7.3.3 [four-state][happy] an approval surface approves through the surface action and reports the recorded decision", async ({
  page,
}) => {
  let surfaceReads = 0;
  let actionBody: Record<string, unknown> | null = null;
  await stubCopilot(page, {
    conversations: [approvalConversation()],
    onSurfaceRead: () => {
      surfaceReads += 1;
    },
    surface: () => ({ status: 200, surface: approvalEnvelope() }),
  });
  await page.route("**/api/copilot/conversations/*/surface/actions", (route) => {
    actionBody = route.request().postDataJSON() as Record<string, unknown>;
    return route.fulfill(
      decisionResult("approve", {
        gate: "portal.definition",
        status: "approved",
        approvals: 1,
        required_decisions: 1,
      }),
    );
  });

  await page.goto("/approvals");
  await expect(page.getByTestId("chat-subject")).toContainText("Subject: approval");
  await selectConversation(page);
  await expect(page.getByTestId("canvas-surface")).toBeVisible();
  await expect(page.getByText("Approve the portal definition")).toBeVisible();
  await expect(page.getByText("Approval kind: project_request.definition")).toBeVisible();
  await expect(page.getByTestId("surface-status")).toHaveCount(0);
  await expect(page.getByTestId("surface-notice")).toHaveCount(0);
  const readsBefore = surfaceReads;

  await page.getByRole("button", { name: "Approve", exact: true }).click();
  await expect.poll(() => actionBody !== null).toBe(true);
  expect(actionBody).toMatchObject({
    surface_id: APPROVAL_SURFACE_ID,
    name: "approve",
    source_component_id: "approve",
    context: { kind: "project_request.definition", approval_id: APPROVAL_ID },
  });

  const status = page.getByTestId("surface-status");
  await expect(status).toContainText("Decision recorded");
  await expect(status).toContainText("approved");
  await expect(status).toHaveAttribute("data-state", "decision-recorded");
  await expect(page.getByTestId("surface-notice")).toHaveCount(0);
  // The decision bumped `conversation_events`: the hydrated surface refetched from the server.
  await expect.poll(() => surfaceReads).toBeGreaterThan(readsBefore);
});

test("@verify=S7.3.4 [four-state][happy] an approval surface rejects through the surface action", async ({
  page,
}) => {
  let actionBody: Record<string, unknown> | null = null;
  await stubCopilot(page, {
    conversations: [approvalConversation()],
    surface: () => ({ status: 200, surface: approvalEnvelope() }),
  });
  await page.route("**/api/copilot/conversations/*/surface/actions", (route) => {
    actionBody = route.request().postDataJSON() as Record<string, unknown>;
    return route.fulfill(
      decisionResult("reject", {
        gate: "portal.definition",
        status: "rejected",
        approvals: 1,
        required_decisions: 1,
      }),
    );
  });

  await page.goto("/approvals");
  await selectConversation(page);
  await expect(page.getByTestId("canvas-surface")).toBeVisible();
  await page.getByRole("button", { name: "Reject", exact: true }).click();
  await expect.poll(() => actionBody !== null).toBe(true);
  expect(actionBody).toMatchObject({
    surface_id: APPROVAL_SURFACE_ID,
    name: "reject",
    source_component_id: "reject",
    context: { kind: "project_request.definition", approval_id: APPROVAL_ID },
  });
  const status = page.getByTestId("surface-status");
  await expect(status).toContainText("Decision recorded");
  await expect(status).toContainText("rejected");
  await expect(status).toHaveAttribute("data-state", "decision-recorded");
  await expect(page.getByTestId("surface-notice")).toHaveCount(0);
});

test("@verify=S7.3.5 [four-state][happy] a dual-control first decision leaves the quorum pending and the canvas says so", async ({
  page,
}) => {
  let actionBody: Record<string, unknown> | null = null;
  await stubCopilot(page, {
    conversations: [approvalConversation()],
    surface: () => ({ status: 200, surface: approvalEnvelope() }),
  });
  await page.route("**/api/copilot/conversations/*/surface/actions", (route) => {
    actionBody = route.request().postDataJSON() as Record<string, unknown>;
    return route.fulfill(
      decisionResult("approve", {
        gate: "portal.definition",
        status: "pending",
        approvals: 1,
        required_decisions: 2,
      }),
    );
  });

  await page.goto("/approvals");
  await selectConversation(page);
  await expect(page.getByTestId("canvas-surface")).toBeVisible();
  await page.getByRole("button", { name: "Approve", exact: true }).click();
  await expect.poll(() => actionBody !== null).toBe(true);

  const status = page.getByTestId("surface-status");
  await expect(status).toContainText("Decision recorded");
  await expect(status).toContainText("quorum still pending (1 of 2)");
  await expect(status).toHaveAttribute("data-state", "quorum-pending");
  await expect(page.getByTestId("surface-notice")).toHaveCount(0);
});

test("@verify=S7.3.12 [four-state][refusal] a voided approval is refused with 409 conflict", async ({
  page,
}) => {
  await stubCopilot(page, {
    conversations: [approvalConversation()],
    surface: () => ({ status: 200, surface: approvalEnvelope() }),
  });
  // The real `approvals.decide` refuses a non-pending gate with 409 `conflict`
  // (`ApprovalError::NotPending`), not a 200 carrying the voided status.
  await page.route("**/api/copilot/conversations/*/surface/actions", (route) =>
    route.fulfill({
      status: 409,
      contentType: "application/problem+json",
      body: JSON.stringify({
        type: "conflict",
        title: "Conflict",
        status: 409,
        detail: "approval is voided; only a pending gate can change",
      }),
    }),
  );

  await page.goto("/approvals");
  await selectConversation(page);
  await expect(page.getByTestId("canvas-surface")).toBeVisible();
  await page.getByRole("button", { name: "Approve", exact: true }).click();

  const notice = page.getByTestId("surface-notice");
  await expect(notice).toContainText("approval is voided; only a pending gate can change");
  await expect(notice).toContainText("conflict");
  await expect(notice).toHaveAttribute("data-code", "conflict");
  await expect(page.getByTestId("surface-status")).toHaveCount(0);
});

test("@verify=S7.3.13 [four-state][refusal] an expired approval is refused with 409 conflict", async ({
  page,
}) => {
  await stubCopilot(page, {
    conversations: [approvalConversation()],
    surface: () => ({ status: 200, surface: approvalEnvelope() }),
  });
  // The real `approvals.decide` refuses a non-pending gate with 409 `conflict`
  // (`ApprovalError::NotPending`), not a 200 carrying the expired status.
  await page.route("**/api/copilot/conversations/*/surface/actions", (route) =>
    route.fulfill({
      status: 409,
      contentType: "application/problem+json",
      body: JSON.stringify({
        type: "conflict",
        title: "Conflict",
        status: 409,
        detail: "approval is expired; only a pending gate can change",
      }),
    }),
  );

  await page.goto("/approvals");
  await selectConversation(page);
  await expect(page.getByTestId("canvas-surface")).toBeVisible();
  await page.getByRole("button", { name: "Approve", exact: true }).click();

  const notice = page.getByTestId("surface-notice");
  await expect(notice).toContainText("approval is expired; only a pending gate can change");
  await expect(notice).toContainText("conflict");
  await expect(notice).toHaveAttribute("data-code", "conflict");
  await expect(page.getByTestId("surface-status")).toHaveCount(0);
});

test("@verify=S7.3.6 [four-state][happy] a clarification question surface answers with its declared fields", async ({
  page,
}) => {
  let surfaceReads = 0;
  let actionBody: Record<string, unknown> | null = null;
  await stubCopilot(page, {
    conversations: [clarifyConversation()],
    onSurfaceRead: () => {
      surfaceReads += 1;
    },
    surface: () => ({ status: 200, surface: questionEnvelope() }),
  });
  await page.route("**/api/copilot/conversations/*/surface/actions", (route) => {
    actionBody = route.request().postDataJSON() as Record<string, unknown>;
    return route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({
        surface_id: QUESTION_SURFACE_ID,
        action: "answer",
        result: "decision",
        approval: {
          id: CLARIFY_APPROVAL_ID,
          kind: "project_request.clarify",
          status: "approved",
          approvals: 1,
          required_decisions: 1,
        },
      }),
    });
  });

  await page.goto("/copilot");
  await selectConversation(page);
  await expect(page.getByTestId("canvas-surface")).toBeVisible();
  await expect(page.getByText("Clarify the project request", { exact: false })).toBeVisible();
  await expect(page.getByLabel("objective")).toBeVisible();
  await expect(page.getByLabel("size estimate")).toBeVisible();
  const readsBefore = surfaceReads;

  await page.getByLabel("objective").fill("Ship only the intake flow");
  await page.getByLabel("size estimate").fill("m");
  await page.getByRole("button", { name: "Answer", exact: true }).click();
  await expect.poll(() => actionBody !== null).toBe(true);
  expect(actionBody).toMatchObject({
    surface_id: QUESTION_SURFACE_ID,
    name: "answer",
    source_component_id: "answer",
    context: {
      objective: "Ship only the intake flow",
      size_estimate: "m",
      approval_id: CLARIFY_APPROVAL_ID,
    },
  });

  const status = page.getByTestId("surface-status");
  await expect(status).toContainText("Decision recorded");
  await expect(status).toContainText("approved");
  await expect(status).toHaveAttribute("data-state", "decision-recorded");
  await expect(page.getByTestId("surface-notice")).toHaveCount(0);
  await expect.poll(() => surfaceReads).toBeGreaterThan(readsBefore);
});

test("@verify=S7.3.7 [four-state][refusal] a stale approval surface is refused surface_mismatch with its code and detail", async ({
  page,
}) => {
  await stubCopilot(page, {
    conversations: [approvalConversation()],
    surface: () => ({ status: 200, surface: approvalEnvelope() }),
  });
  await page.route("**/api/copilot/conversations/*/surface/actions", (route) =>
    route.fulfill({
      status: 422,
      contentType: "application/problem+json",
      body: JSON.stringify({
        type: "surface_mismatch",
        title: "Unprocessable Entity",
        status: 422,
        detail:
          "the conversation's current surface is approval:approval:0195f48b-d000-7000-8000-0000000000ff",
      }),
    }),
  );

  await page.goto("/approvals");
  await selectConversation(page);
  await expect(page.getByTestId("canvas-surface")).toBeVisible();
  await page.getByRole("button", { name: "Approve", exact: true }).click();

  const notice = page.getByTestId("surface-notice");
  await expect(notice).toContainText(
    "the conversation's current surface is approval:approval:0195f48b-d000-7000-8000-0000000000ff",
  );
  await expect(notice).toContainText("surface_mismatch");
  await expect(notice).toHaveAttribute("role", "alert");
  await expect(notice).toHaveAttribute("data-state", "refused");
  await expect(notice).toHaveAttribute("data-code", "surface_mismatch");
  await expect(page.getByTestId("surface-status")).toHaveCount(0);
});

test("@verify=S7.3.8 [four-state][refusal] an undeclared surface event is refused unknown_surface_action", async ({
  page,
}) => {
  await stubCopilot(page, {
    conversations: [approvalConversation()],
    surface: () => ({ status: 200, surface: approvalEnvelope() }),
  });
  await page.route("**/api/copilot/conversations/*/surface/actions", (route) =>
    route.fulfill({
      status: 422,
      contentType: "application/problem+json",
      body: JSON.stringify({
        type: "unknown_surface_action",
        title: "Unprocessable Entity",
        status: 422,
        detail: 'surface approval does not declare event "approve" on a Button "approve"',
      }),
    }),
  );

  await page.goto("/approvals");
  await selectConversation(page);
  await expect(page.getByTestId("canvas-surface")).toBeVisible();
  await page.getByRole("button", { name: "Approve", exact: true }).click();

  const notice = page.getByTestId("surface-notice");
  await expect(notice).toContainText(
    'surface approval does not declare event "approve" on a Button "approve"',
  );
  await expect(notice).toContainText("unknown_surface_action");
  await expect(notice).toHaveAttribute("data-code", "unknown_surface_action");
  await expect(page.getByTestId("surface-status")).toHaveCount(0);
});

test("@verify=S7.3.9 [four-state][refusal] a forged approval id is refused invalid_context", async ({
  page,
}) => {
  await stubCopilot(page, {
    conversations: [approvalConversation()],
    surface: () => ({ status: 200, surface: approvalEnvelope() }),
  });
  await page.route("**/api/copilot/conversations/*/surface/actions", (route) =>
    route.fulfill({
      status: 422,
      contentType: "application/problem+json",
      body: JSON.stringify({
        type: "invalid_context",
        title: "Unprocessable Entity",
        status: 422,
        detail: "approval_id in the context does not match the approval the surface displays",
      }),
    }),
  );

  await page.goto("/approvals");
  await selectConversation(page);
  await expect(page.getByTestId("canvas-surface")).toBeVisible();
  await page.getByRole("button", { name: "Approve", exact: true }).click();

  const notice = page.getByTestId("surface-notice");
  await expect(notice).toContainText(
    "approval_id in the context does not match the approval the surface displays",
  );
  await expect(notice).toContainText("invalid_context");
  await expect(notice).toHaveAttribute("data-code", "invalid_context");
  await expect(page.getByTestId("surface-status")).toHaveCount(0);
});

test("@verify=S7.3.10 [four-state][refusal] a dual-control second decision is refused by approvals.decide with its code and detail", async ({
  page,
}) => {
  await stubCopilot(page, {
    conversations: [approvalConversation()],
    surface: () => ({ status: 200, surface: approvalEnvelope() }),
  });
  await page.route("**/api/copilot/conversations/*/surface/actions", (route) =>
    route.fulfill({
      status: 409,
      contentType: "application/problem+json",
      body: JSON.stringify({
        type: "conflict",
        title: "Conflict",
        status: 409,
        detail: '"approvals.decide": this approver already decided this approval',
      }),
    }),
  );

  await page.goto("/approvals");
  await selectConversation(page);
  await expect(page.getByTestId("canvas-surface")).toBeVisible();
  await page.getByRole("button", { name: "Approve", exact: true }).click();

  const notice = page.getByTestId("surface-notice");
  await expect(notice).toContainText("this approver already decided this approval");
  await expect(notice).toContainText("conflict");
  await expect(notice).toHaveAttribute("role", "alert");
  await expect(notice).toHaveAttribute("data-code", "conflict");
  await expect(page.getByTestId("surface-status")).toHaveCount(0);
});

test("@verify=S7.3.11 the approval surface canvas and rail have no horizontal page scroll at 390px", async ({
  page,
}) => {
  await page.setViewportSize({ width: 390, height: 844 });
  await stubEmptyApprovals(page);
  await stubCopilot(page, {
    conversations: [approvalConversation()],
    surface: () => ({ status: 200, surface: approvalEnvelope() }),
  });
  await page.goto("/approvals");

  await expect(page.getByTestId("chat-rail")).not.toBeVisible();
  await page.getByTestId("chat-rail-toggle").click();
  const rail = page.getByTestId("chat-rail");
  await expect(rail).toBeVisible();
  await rail.locator('[data-testid="chat-conversation"]').first().click();
  await page.getByTestId("chat-rail-close").click();
  await expect(rail).not.toBeVisible();

  await expect(page.getByTestId("canvas-surface")).toBeVisible();
  await expect(page.getByText("Approve the portal definition")).toBeVisible();
  await expect(page.getByRole("button", { name: "Approve", exact: true })).toBeVisible();
  const overflow = await page.evaluate(
    () => document.documentElement.scrollWidth - document.documentElement.clientWidth,
  );
  expect(overflow).toBeLessThanOrEqual(0);
});

// #4725: a change gate puts one line per covered id; the surface keeps them apart.
test("an approval surface keeps the line breaks of its question", async ({ page }) => {
  const document = approvalDocument();
  document.createSurface.components[1].text = [
    "Approve the scope move. The approval covers these ids:",
    '- 00000000-0000-4000-8000-000000000001: deliverable "First"',
    '- 00000000-0000-4000-8000-000000000002: deliverable "Second"',
  ].join("\n");
  await stubEmptyApprovals(page);
  await stubCopilot(page, {
    conversations: [approvalConversation()],
    surface: () => ({ status: 200, surface: { ...approvalEnvelope(), document } }),
  });
  await page.goto("/approvals");
  await selectConversation(page);
  const question = page.locator(".a2ui-text", { hasText: "Approve the scope move." });
  await expect(question).toBeVisible();
  await expect.poll(async () => (await question.innerText()).split("\n").length).toBe(3);
});
