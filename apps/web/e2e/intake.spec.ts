import { expect, test, type Page } from "./fixture";

import { getJson, invoke } from "./helpers";

// S4.4: the intake UI — the rail's "New request" entry, the hydrated `intake` surface with
// bound inputs (TextField / ChoicePicker / CheckBox) whose submit posts the W1
// `intake.submit` context and refetches, the accept/decline controls (`project_requests.approve`
// / `project_requests.reject`) and the clarification question surface (`question.answer`).
// The copilot route doubles follow `surface.spec.ts`; the real-action case follows
// `project-types.spec.ts` / `helpers.invoke`.

const CONVERSATION_ID = "0195f48b-d000-7000-8000-0000000000c1";
const REQUEST_ID = "0195f48b-d000-7000-8000-0000000000c2";
const POSITION_ID = "0195f48b-d000-7000-8000-0000000000c3";
const APPROVAL_ID = "0195f48b-d000-7000-8000-0000000000c4";
const SURFACE_ID = `intake:project_request:${REQUEST_ID}`;
const QUESTION_SURFACE_ID = `question:project_request:${REQUEST_ID}`;
const CATALOG_ID = "https://a2ui.org/specification/v1_0/catalogs/basic/catalog.json";

/** One output row as the intake emitter's data model stores it. */
type OutputRow = { name: string; selected: boolean };

/** The intake data model seeded into the `intake` surface document. */
type IntakeData = {
  objective?: string;
  size_estimate?: string[];
  complexity?: string[];
  autonomy?: string[];
  outputs?: OutputRow[];
  stage?: string;
};

/** The real `intake` surface document (`crates/actions/src/surface/emit/intake.rs`). */
function intakeDocument(data: IntakeData = {}) {
  const stage = data.stage ?? "opened";
  const outputs: OutputRow[] = data.outputs ?? [
    { name: "Delivery brief", selected: true },
    { name: "Project charter", selected: true },
  ];
  const children = [
    "title",
    "stage",
    "objective",
    "size-estimate",
    "complexity",
    "autonomy",
    "outputs-heading",
  ];
  const components: Record<string, unknown>[] = [
    { id: "root", component: "Card", child: "col" },
    { id: "title", component: "Text", text: "Project request", variant: "body" },
    { id: "stage", component: "Text", text: `Stage: ${stage}`, variant: "caption" },
    {
      id: "objective",
      component: "TextField",
      label: "Objective",
      value: { "@path": "/objective" },
      placeholder: "What should this programme or project achieve?",
    },
    {
      id: "size-estimate",
      component: "ChoicePicker",
      label: "Estimated size",
      options: [
        { label: "XS", value: "xs" },
        { label: "S", value: "s" },
        { label: "M", value: "m" },
        { label: "L", value: "l" },
        { label: "XL", value: "xl" },
      ],
      value: { "@path": "/size_estimate" },
      variant: "mutuallyExclusive",
    },
    {
      id: "complexity",
      component: "ChoicePicker",
      label: "Complexity",
      options: [
        { label: "Low", value: "low" },
        { label: "Moderate", value: "moderate" },
        { label: "High", value: "high" },
        { label: "Unknown", value: "unknown" },
      ],
      value: { "@path": "/complexity" },
      variant: "mutuallyExclusive",
    },
    {
      id: "autonomy",
      component: "ChoicePicker",
      label: "Autonomy",
      options: [
        { label: "Off — drafts and proposals only", value: "off" },
        { label: "Assist — write effects become proposals", value: "assist" },
        { label: "Approval — approvals required", value: "approval" },
        { label: "Automatic — proceed within grants", value: "automatic" },
      ],
      value: { "@path": "/autonomy" },
      variant: "mutuallyExclusive",
    },
    { id: "outputs-heading", component: "Text", text: "Outputs", variant: "body" },
  ];
  outputs.forEach((_, index) => {
    components.push({
      id: `output-${index}`,
      component: "CheckBox",
      label: { "@path": `/outputs/${index}/name` },
      value: { "@path": `/outputs/${index}/selected` },
    });
  });
  components.push({
    id: "outputs",
    component: "List",
    direction: "vertical",
    children: outputs.map((_, index) => `output-${index}`),
  });
  children.push("outputs");
  components.push({ id: "submit-label", component: "Text", text: "Update request" });
  components.push({
    id: "submit",
    component: "Button",
    child: "submit-label",
    action: {
      event: {
        name: "submit",
        context: {
          objective: { "@path": "/objective" },
          size_estimate: { "@path": "/size_estimate" },
          complexity: { "@path": "/complexity" },
          autonomy: { "@path": "/autonomy" },
          outputs: { "@path": "/outputs" },
          stage: { "@path": "/stage" },
        },
      },
    },
  });
  children.push("submit");
  components.push({ id: "col", component: "Column", children });
  return {
    version: "1.0",
    createSurface: {
      surfaceId: SURFACE_ID,
      catalogId: CATALOG_ID,
      metadata: { locale: "en", direction: "ltr" },
      components,
      dataModel: {
        objective: data.objective ?? "",
        size_estimate: data.size_estimate ?? [],
        complexity: data.complexity ?? [],
        autonomy: data.autonomy ?? [],
        outputs,
        stage,
      },
    },
  };
}

/** The real `question` surface document for a project_request clarification. */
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
          text: "Clarify the project request: which outputs are required?",
          variant: "body",
        },
        {
          id: "field-0",
          component: "TextField",
          label: "Objective",
          value: { "@path": "/objective" },
          variant: "longText",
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
                approval_id: APPROVAL_ID,
              },
            },
          },
        },
        { id: "col", component: "Column", children: ["prompt", "field-0", "answer"] },
      ],
      dataModel: { objective: "" },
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

function intakeEnvelope(data?: Parameters<typeof intakeDocument>[0]): SurfaceEnvelope {
  return {
    surface_id: SURFACE_ID,
    kind: "intake",
    subject_kind: "project_request",
    subject_id: REQUEST_ID,
    document: intakeDocument(data),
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

function conversationRow(overrides: Record<string, unknown> = {}) {
  return {
    id: CONVERSATION_ID,
    title: "Portal intake",
    subject_kind: "project_request",
    subject_id: REQUEST_ID,
    position_id: POSITION_ID,
    status: "active",
    updated_at: null,
    ...overrides,
  };
}

/** Route doubles for the copilot reads and the conversation create (surface.spec.ts pattern). */
async function stubCopilot(
  page: Page,
  options: {
    agents?: unknown[];
    surface: () => SurfaceResult | Promise<SurfaceResult>;
    onCreate?: (body: Record<string, unknown>) => void;
  },
) {
  await page.route("**/api/copilot/agents", (route) =>
    route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({ agents: options.agents ?? [] }),
    }),
  );
  // The rail's scope read for the project_request subject; `stubRequestGet` registered later
  // overrides this when a test needs its own row.
  await page.route("**/api/actions/project_requests.get/invocations", (route) =>
    route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({
        output: {
          id: REQUEST_ID,
          status: "draft",
          stage: "opened",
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
        body: JSON.stringify({ items: [conversationRow()], next_before: null }),
      });
    }
    if (request.method() === "POST" && url.pathname === "/api/copilot/conversations") {
      const body = request.postDataJSON() as Record<string, unknown>;
      options.onCreate?.(body);
      return route.fulfill({
        status: 201,
        contentType: "application/json",
        body: JSON.stringify(
          conversationRow({
            title: typeof body.title === "string" ? body.title : "New project request",
            subject_kind: body.subject_kind ?? null,
            subject_id: body.subject_id ?? null,
            position_id: body.position_id ?? null,
          }),
        ),
      });
    }
    if (
      request.method() === "GET" &&
      url.pathname === `/api/copilot/conversations/${CONVERSATION_ID}/turns`
    ) {
      return route.fulfill({
        status: 200,
        contentType: "application/json",
        body: JSON.stringify({ items: [], next_seq: null }),
      });
    }
    if (
      request.method() === "GET" &&
      url.pathname === `/api/copilot/conversations/${CONVERSATION_ID}/surface`
    ) {
      const result = await options.surface();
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

/** A route double for the accept/decline panel's `project_requests.get` read. */
async function stubRequestGet(page: Page, row: () => Record<string, unknown>) {
  await page.route("**/api/actions/project_requests.get/invocations", (route) =>
    route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({ output: row() }),
    }),
  );
}

async function selectConversation(page: Page) {
  const rail = page.getByTestId("chat-rail");
  await expect(rail).toBeVisible();
  const item = rail.locator('[data-testid="chat-conversation"]').first();
  await expect(item).toBeVisible();
  await item.click();
  return rail;
}

test("@verify=S7.4.1 [four-state][empty] new request creates a project_request conversation and leaves the canvas empty", async ({
  page,
}) => {
  const sequence: string[] = [];
  const requestInputs: Record<string, unknown>[] = [];
  const createdConversations: Record<string, unknown>[] = [];
  let surfaceReads = 0;
  await page.route("**/api/actions/project_requests.create/invocations", (route) => {
    const body = route.request().postDataJSON() as { input: Record<string, unknown> };
    sequence.push("project_request.create");
    requestInputs.push(body.input ?? {});
    return route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({
        request_id: "stub-request",
        duration_ms: 1,
        output: {
          id: REQUEST_ID,
          external_ref: body.input?.external_ref ?? "",
          external_origin: body.input?.external_origin ?? "",
          status: "draft",
          stage: "opened",
          objective: null,
          version: 1,
        },
      }),
    });
  });
  await stubCopilot(page, {
    agents: [
      {
        position_id: POSITION_ID,
        title: "Programme manager",
        job_key: "programme_manager",
        scope: { kind: "tenant", id: null },
      },
    ],
    surface: () => {
      surfaceReads += 1;
      // A fresh request conversation has no turn yet, so no surface has been shown.
      return { status: 200, surface: null };
    },
    onCreate: (body) => {
      sequence.push("conversation.create");
      createdConversations.push(body);
    },
  });

  await page.goto("/copilot");
  const rail = page.getByTestId("chat-rail");
  await expect(rail).toBeVisible();
  const recipient = rail.getByTestId("chat-recipient");
  await expect(recipient.locator(`option[value="${POSITION_ID}"]`)).toHaveCount(1);
  await recipient.selectOption(POSITION_ID);
  await rail.getByTestId("chat-new-request").click();

  await expect.poll(() => createdConversations.length).toBe(1);
  // The subject row must exist before the conversation can be anchored to it.
  expect(sequence).toEqual(["project_request.create", "conversation.create"]);
  expect(requestInputs[0].requested_by).toBeTruthy();
  expect(String(requestInputs[0].external_ref)).toMatch(/^conveyor-web-/);
  expect(requestInputs[0].external_origin).toBe("conveyor.web");
  expect(createdConversations[0]).toMatchObject({
    subject_kind: "project_request",
    subject_id: REQUEST_ID,
    position_id: POSITION_ID,
  });

  // `{"surface": null}` leaves the destination canvas (`/copilot`) in place.
  await expect(page.getByRole("heading", { name: "Copilot" })).toBeVisible();
  await expect(page.getByTestId("canvas-surface")).toHaveCount(0);
  await expect.poll(() => surfaceReads).toBeGreaterThan(0);
});

test("@verify=S7.4.2 [four-state][error] an intake surface read error is shown in the canvas with the server's detail", async ({
  page,
}) => {
  await stubCopilot(page, {
    surface: () => ({
      status: 503,
      problem: {
        type: "surface_unavailable",
        title: "Service Unavailable",
        status: 503,
        detail: "the surface could not be read",
      },
    }),
  });
  await page.goto("/copilot");
  await selectConversation(page);
  await expect(page.getByRole("heading", { name: "That did not load" })).toBeVisible();
  await expect(page.getByText("the surface could not be read")).toBeVisible();
  await expect(page.getByTestId("canvas-surface")).toHaveCount(0);
});

test("@verify=S7.4.3 [four-state][happy] intake surface inputs bind, submit posts the context and the surface refetches", async ({
  page,
}) => {
  let submitted = false;
  let surfaceReads = 0;
  await stubCopilot(page, {
    surface: () => {
      surfaceReads += 1;
      if (!submitted) {
        return { status: 200, surface: intakeEnvelope() };
      }
      return {
        status: 200,
        surface: intakeEnvelope({
          objective: "Ship the intake flow",
          size_estimate: ["m"],
          complexity: ["moderate"],
          autonomy: ["assist"],
          outputs: [
            { name: "Delivery brief", selected: true },
            { name: "Project charter", selected: false },
          ],
          stage: "proposed",
        }),
      };
    },
  });
  await stubRequestGet(page, () => ({
    id: REQUEST_ID,
    status: "draft",
    stage: submitted ? "proposed" : "opened",
    objective: submitted ? "Ship the intake flow" : null,
    version: 1,
  }));
  let actionBody: Record<string, unknown> | null = null;
  await page.route("**/api/copilot/conversations/*/surface/actions", (route) => {
    actionBody = route.request().postDataJSON() as Record<string, unknown>;
    submitted = true;
    return route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({
        surface_id: SURFACE_ID,
        action: "submit",
        result: "decision",
        project_request: { id: REQUEST_ID, status: "draft", stage: "proposed" },
      }),
    });
  });

  await page.goto("/copilot");
  await selectConversation(page);
  await expect(page.getByTestId("canvas-surface")).toBeVisible();
  await expect(page.getByText("Stage: opened")).toBeVisible();
  await expect(page.getByRole("checkbox", { name: "Delivery brief" })).toBeChecked();
  await expect(page.getByRole("checkbox", { name: "Project charter" })).toBeChecked();
  const readsBefore = surfaceReads;

  await page.getByLabel("Objective").fill("Ship the intake flow");
  await page.getByRole("radio", { name: "M", exact: true }).check();
  await page.getByRole("radio", { name: "Moderate", exact: true }).check();
  await page.getByRole("radio", { name: /Assist/ }).check();
  await page.getByRole("checkbox", { name: "Project charter" }).uncheck();
  await page.getByRole("button", { name: "Update request" }).click();

  await expect.poll(() => actionBody !== null).toBe(true);
  expect(actionBody!.surface_id).toBe(SURFACE_ID);
  expect(actionBody!.name).toBe("submit");
  expect(actionBody!.source_component_id).toBe("submit");
  expect(actionBody!.context).toEqual({
    objective: "Ship the intake flow",
    size_estimate: ["m"],
    complexity: ["moderate"],
    autonomy: ["assist"],
    outputs: [
      { name: "Delivery brief", selected: true },
      { name: "Project charter", selected: false },
    ],
    stage: "opened",
  });

  const status = page.getByTestId("surface-status");
  await expect(status).toContainText("Request saved");
  await expect(status).toContainText("stage proposed");
  await expect(page.getByTestId("surface-notice")).toHaveCount(0);
  // The decision bumped conversation_events: the hydrated intake surface refetched and the
  // updated stage renders.
  await expect.poll(() => surfaceReads).toBeGreaterThan(readsBefore);
  await expect(page.getByText("Stage: proposed")).toBeVisible();
  await expect(page.getByTestId("intake-request-state")).toContainText("stage proposed");
});

test("@verify=S7.4.4 [four-state][happy] accepting a project request calls project_requests.approve", async ({
  page,
}) => {
  let requestStatus = "draft";
  let stage = "proposed";
  const decisions: { name: string; input: Record<string, unknown> }[] = [];
  await stubCopilot(page, {
    surface: () => ({ status: 200, surface: intakeEnvelope({ stage }) }),
  });
  await stubRequestGet(page, () => ({
    id: REQUEST_ID,
    status: requestStatus,
    stage,
    objective: "Ship the intake flow",
    size_estimate: "m",
    complexity: "moderate",
    autonomy: "approval",
    outputs: [{ title: "Business case" }],
    version: 2,
  }));
  await page.route("**/api/actions/project_requests.approve/invocations", (route) => {
    const body = route.request().postDataJSON() as { input: Record<string, unknown> };
    decisions.push({ name: "approve", input: body.input });
    requestStatus = "approved";
    stage = "accepted";
    return route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({
        output: {
          id: REQUEST_ID,
          status: requestStatus,
          stage,
          version: 3,
        },
      }),
    });
  });

  await page.goto("/copilot");
  await selectConversation(page);
  await expect(page.getByTestId("intake-decision")).toBeVisible();
  await expect(page.getByTestId("intake-request-state")).toContainText("draft · stage proposed");

  await page.getByTestId("intake-accept").click();
  await expect.poll(() => decisions.length).toBe(1);
  expect(decisions[0]).toEqual({ name: "approve", input: { id: REQUEST_ID } });
  await expect(page.getByTestId("surface-status")).toContainText("Request accepted");
  await expect(page.getByTestId("surface-status")).toContainText("stage accepted");
  await expect(page.getByTestId("intake-request-state")).toContainText(
    "approved · stage accepted",
  );
  await expect(page.getByText("Stage: accepted")).toBeVisible();
  // An approved request is no longer decidable.
  await expect(page.getByTestId("intake-accept")).toBeDisabled();
});

test("@verify=S7.4.5 [four-state][happy] declining a project request calls project_requests.reject", async ({
  page,
}) => {
  let requestStatus = "draft";
  let stage = "proposed";
  const decisions: { name: string; input: Record<string, unknown> }[] = [];
  await stubCopilot(page, {
    surface: () => ({ status: 200, surface: intakeEnvelope({ stage }) }),
  });
  await stubRequestGet(page, () => ({
    id: REQUEST_ID,
    status: requestStatus,
    stage,
    objective: "Ship the intake flow",
    size_estimate: "m",
    complexity: "moderate",
    autonomy: "approval",
    outputs: [{ title: "Business case" }],
    version: 2,
  }));
  await page.route("**/api/actions/project_requests.reject/invocations", (route) => {
    const body = route.request().postDataJSON() as { input: Record<string, unknown> };
    decisions.push({ name: "reject", input: body.input });
    requestStatus = "rejected";
    stage = "declined";
    return route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({
        output: {
          id: REQUEST_ID,
          status: requestStatus,
          stage,
          version: 3,
        },
      }),
    });
  });

  await page.goto("/copilot");
  await selectConversation(page);
  await expect(page.getByTestId("intake-decision")).toBeVisible();

  await page.getByTestId("intake-decline").click();
  await expect.poll(() => decisions.length).toBe(1);
  expect(decisions[0]).toEqual({ name: "reject", input: { id: REQUEST_ID } });
  await expect(page.getByTestId("surface-status")).toContainText("Request declined");
  await expect(page.getByTestId("intake-request-state")).toContainText(
    "rejected · stage declined",
  );
  await expect(page.getByText("Stage: declined")).toBeVisible();
});

test("@verify=S7.4.6 [four-state][happy] a clarification question surface answers through question.answer", async ({
  page,
}) => {
  await stubCopilot(page, {
    surface: () => ({ status: 200, surface: questionEnvelope() }),
  });
  await stubRequestGet(page, () => ({
    id: REQUEST_ID,
    status: "draft",
    stage: "clarifying",
    objective: null,
    version: 1,
  }));
  let actionBody: Record<string, unknown> | null = null;
  await page.route("**/api/copilot/conversations/*/surface/actions", (route) => {
    actionBody = route.request().postDataJSON() as Record<string, unknown>;
    return route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({
        surface_id: QUESTION_SURFACE_ID,
        action: "answer",
        result: "decision",
        approval: { id: APPROVAL_ID, status: "approved" },
      }),
    });
  });

  await page.goto("/copilot");
  await selectConversation(page);
  await expect(page.getByTestId("canvas-surface")).toBeVisible();
  await expect(page.getByText("Clarify the project request", { exact: false })).toBeVisible();
  // A question surface is answered by its declared button, not by accept/decline.
  await expect(page.getByTestId("intake-decision")).toHaveCount(0);

  await page.getByLabel("Objective").fill("Ship only the intake flow");
  await page.getByRole("button", { name: "Answer" }).click();

  await expect.poll(() => actionBody !== null).toBe(true);
  expect(actionBody!.surface_id).toBe(QUESTION_SURFACE_ID);
  expect(actionBody!.name).toBe("answer");
  expect(actionBody!.source_component_id).toBe("answer");
  expect(actionBody!.context).toEqual({
    objective: "Ship only the intake flow",
    approval_id: APPROVAL_ID,
  });
  await expect(page.getByTestId("surface-status")).toContainText("Decision recorded");
});

test("@verify=S7.4.7 [four-state][refusal] a refused intake submit shows its code and the server's sentence", async ({
  page,
}) => {
  await stubCopilot(page, {
    surface: () => ({ status: 200, surface: intakeEnvelope() }),
  });
  await stubRequestGet(page, () => ({
    id: REQUEST_ID,
    status: "draft",
    stage: "opened",
    objective: null,
    version: 1,
  }));
  await page.route("**/api/copilot/conversations/*/surface/actions", (route) =>
    route.fulfill({
      status: 422,
      contentType: "application/problem+json",
      body: JSON.stringify({
        type: "invalid_context",
        title: "Unprocessable Entity",
        status: 422,
        detail: "the objective is required before the request can be proposed",
      }),
    }),
  );

  await page.goto("/copilot");
  await selectConversation(page);
  await expect(page.getByTestId("canvas-surface")).toBeVisible();

  const actionRequest = page.waitForRequest(
    (request) => request.method() === "POST" && request.url().includes("/surface/actions"),
  );
  await page.getByRole("button", { name: "Update request" }).click();
  const posted = (await actionRequest).postDataJSON() as {
    surface_id: string;
    name: string;
    source_component_id: string;
  };
  expect(posted.surface_id).toBe(SURFACE_ID);
  expect(posted.name).toBe("submit");
  expect(posted.source_component_id).toBe("submit");

  const notice = page.getByTestId("surface-notice");
  await expect(notice).toContainText(
    "the objective is required before the request can be proposed",
  );
  await expect(notice).toContainText("invalid_context");
  await expect(page.getByTestId("surface-status")).toHaveCount(0);
});

test("@verify=S7.4.8 [four-state][refusal] a refused accept shows its code and the server's sentence", async ({
  page,
}) => {
  await stubCopilot(page, {
    surface: () => ({ status: 200, surface: intakeEnvelope() }),
  });
  await stubRequestGet(page, () => ({
    id: REQUEST_ID,
    status: "draft",
    stage: "proposed",
    objective: "Ship the intake flow",
    size_estimate: "m",
    complexity: "moderate",
    autonomy: "approval",
    outputs: [{ title: "Business case" }],
    version: 2,
  }));
  await page.route("**/api/actions/project_requests.approve/invocations", (route) =>
    route.fulfill({
      status: 409,
      contentType: "application/problem+json",
      body: JSON.stringify({
        type: "conflict",
        title: "Conflict",
        status: 409,
        detail: "approve requires a non-blank objective",
      }),
    }),
  );

  await page.goto("/copilot");
  await selectConversation(page);
  await expect(page.getByTestId("intake-decision")).toBeVisible();
  await page.getByTestId("intake-accept").click();

  const notice = page.getByTestId("surface-notice");
  await expect(notice).toContainText("approve requires a non-blank objective");
  await expect(notice).toContainText("conflict");
  await expect(notice).toHaveAttribute("data-code", "conflict");
});

test("@verify=S7.4.9 the new request entry creates a project request and its conversation through the real actions", async ({
  page,
  request,
}) => {
  const me = await getJson<{ principal: { id: string } }>(request, "/api/me");
  const created = page.waitForResponse(
    (response) =>
      response.request().method() === "POST" &&
      new URL(response.url()).pathname === "/api/copilot/conversations",
  );

  await page.goto("/copilot");
  const rail = page.getByTestId("chat-rail");
  await expect(rail).toBeVisible();
  await expect(rail.getByTestId("chat-new-request")).toBeVisible();
  await rail.getByTestId("chat-new-request").click();

  const response = await created;
  expect(response.status()).toBe(201);
  const conversation = (await response.json()) as {
    id: string;
    subject_kind: string | null;
    subject_id: string | null;
  };
  expect(conversation.subject_kind).toBe("project_request");
  expect(conversation.subject_id).toBeTruthy();

  const row = await invoke<{
    id: string;
    status: string;
    stage: string;
    requested_by: string | null;
  }>(request, "project_requests.get", { id: conversation.subject_id });
  expect(row.id).toBe(conversation.subject_id);
  expect(row.status).toBe("draft");
  expect(row.stage).toBe("opened");
  expect(row.requested_by).toBe(me.principal.id);

  // A thread without a shown surface leaves the destination canvas in place.
  await expect(page.getByRole("heading", { name: "Copilot" })).toBeVisible();
  await expect(page.getByTestId("canvas-surface")).toHaveCount(0);

  // Leave the tenant tidy: the draft request is rejected through the real action.
  await invoke(request, "project_requests.reject", {
    id: row.id,
    reason: `e2e cleanup ${Date.now()}`,
  });
});

test("@verify=S7.4.27 [four-state][happy] a project_request conversation on /copilot refetches the canvas on a project_request subject frame", async ({
  page,
}) => {
  let surfaceReads = 0;
  await stubCopilot(page, {
    surface: () => {
      surfaceReads += 1;
      return {
        status: 200,
        surface: intakeEnvelope({
          stage: surfaceReads === 1 ? "opened" : "clarifying",
        }),
      };
    },
  });
  await stubRequestGet(page, () => ({
    id: REQUEST_ID,
    status: "draft",
    stage: "opened",
    objective: null,
    version: 1,
  }));
  let topicSet: string | null = null;
  let frameSent = false;
  let releaseFrame!: () => void;
  const frameGate = new Promise<void>((resolve) => {
    releaseFrame = resolve;
  });
  await page.route("**/api/events*", async (route) => {
    const topics = new URL(route.request().url()).searchParams.get("topics") ?? "";
    if (!topics.includes(`conversation:${CONVERSATION_ID}`)) return route.fallback();
    topicSet = topics;
    if (!topics.includes(`project_request:${REQUEST_ID}`) || frameSent) {
      // A missing subject topic, or a reconnect after the doubled body ended: a transient 503
      // keeps the subscription on the route double (the frame is never delivered).
      return route.fulfill({
        status: 503,
        contentType: "application/problem+json",
        body: JSON.stringify({
          type: "overloaded",
          title: "Service Unavailable",
          status: 503,
          detail: "event stream temporarily overloaded",
        }),
      });
    }
    frameSent = true;
    await frameGate;
    return route.fulfill({
      status: 200,
      contentType: "text/event-stream",
      body:
        'id: 1\nevent: stream.live\ndata: {"last_event_id":0}\n\n' +
        `id: 2\nevent: project_request.updated\ndata: ${JSON.stringify({
          project_request_id: REQUEST_ID,
        })}\n\n`,
    });
  });

  await page.goto("/copilot");
  await selectConversation(page);
  await expect(page.getByTestId("canvas-surface")).toBeVisible();
  await expect(page.getByText("Stage: opened")).toBeVisible();
  await expect.poll(() => surfaceReads).toBeGreaterThanOrEqual(1);
  // The active conversation's subject supplies `project_request:{id}` beside conversation:{id}:
  // `/copilot` has no route subject for the rail to derive it from.
  await expect.poll(() => topicSet ?? "").toContain(`project_request:${REQUEST_ID}`);
  expect(topicSet ?? "").toContain(`conversation:${CONVERSATION_ID}`);
  const readsBefore = surfaceReads;

  releaseFrame();
  // The subject frame bumps `conversation_events`, so the canvas refetches the surface.
  await expect.poll(() => surfaceReads).toBeGreaterThan(readsBefore);
  await expect(page.getByText("Stage: clarifying")).toBeVisible();
});

test("@verify=S7.4.10 the intake surface canvas and rail have no horizontal page scroll at 390px", async ({
  page,
}) => {
  await page.setViewportSize({ width: 390, height: 844 });
  await stubCopilot(page, {
    surface: () => ({ status: 200, surface: intakeEnvelope() }),
  });
  await stubRequestGet(page, () => ({
    id: REQUEST_ID,
    status: "draft",
    stage: "opened",
    objective: null,
    version: 1,
  }));
  await page.goto("/copilot");

  await expect(page.getByTestId("chat-rail")).not.toBeVisible();
  await page.getByTestId("chat-rail-toggle").click();
  const rail = page.getByTestId("chat-rail");
  await expect(rail).toBeVisible();
  await rail.locator('[data-testid="chat-conversation"]').first().click();
  await page.getByTestId("chat-rail-close").click();
  await expect(rail).not.toBeVisible();

  await expect(page.getByTestId("canvas-surface")).toBeVisible();
  await expect(page.getByLabel("Objective")).toBeVisible();
  await expect(page.getByRole("button", { name: "Update request" })).toBeVisible();
  await expect(page.getByTestId("intake-decision")).toBeVisible();
  const overflow = await page.evaluate(
    () => document.documentElement.scrollWidth - document.documentElement.clientWidth,
  );
  expect(overflow).toBeLessThanOrEqual(0);
});
