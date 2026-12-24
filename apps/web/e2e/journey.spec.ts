import { expect, test, type Page } from "./fixture";

// S7.4: the acceptance journey on the canvas — request → intake form → submit → definition
// surface → approval approve → outputs on canvas. The copilot reads and the surface action route
// are route-doubled following `surface.spec.ts` / `intake.spec.ts`; the rail, canvas host and
// the A2UI renderer are the real components.
//
// The four states are the journey's own: empty (an outputs surface with no deliverables), error
// (a surface read problem), happy (the full journey) and refusal (a stale definition approval
// refused `422 surface_mismatch`), plus the 390px no-horizontal-scroll check.

const CONVERSATION_ID = "0195d000-d000-7000-8000-00000000c001";
const REQUEST_ID = "0195d000-d000-7000-8000-00000000c002";
const POSITION_ID = "0195d000-d000-7000-8000-00000000c003";
const APPROVAL_ID = "0195d000-d000-7000-8000-00000000c004";
const PROJECT_ID = "0195d000-d000-7000-8000-00000000c005";
const INTAKE_SURFACE_ID = `intake:project_request:${REQUEST_ID}`;
const DEFINITION_SURFACE_ID = `definition:project_request:${REQUEST_ID}`;
const OUTPUTS_SURFACE_ID = `outputs:project:${PROJECT_ID}`;
const CATALOG_ID = "https://a2ui.org/specification/v1_0/catalogs/basic/catalog.json";

type OutputRow = { name: string; selected: boolean };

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
    { name: "Business case", selected: true },
    { name: "Delivery plan", selected: true },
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
      surfaceId: INTAKE_SURFACE_ID,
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

type DefinitionData = {
  approvalId?: string;
  outputs?: string[];
};

/** The real `definition` surface document (`crates/actions/src/surface/emit/definition.rs`). */
function definitionDocument(data: DefinitionData = {}) {
  const approvalId = data.approvalId ?? APPROVAL_ID;
  const outputs = data.outputs ?? ["Business case", "Delivery plan"];
  const components: Record<string, unknown>[] = [
    { id: "root", component: "Card", child: "col" },
    { id: "title", component: "Text", text: "Launch the customer portal", variant: "body" },
    {
      id: "summary",
      component: "Text",
      text: "Launch the customer portal",
      variant: "caption",
    },
    { id: "section-0-title", component: "Text", text: "Objective", variant: "body" },
    {
      id: "section-0-body",
      component: "Text",
      text: "Launch the customer portal",
      variant: "caption",
    },
    {
      id: "section-0",
      component: "Column",
      children: ["section-0-title", "section-0-body"],
    },
    { id: "sections-panel", component: "Column", children: ["section-0"] },
  ];
  const assets: { title: string; meta: string }[] = [
    { title: "Project charter: Launch the customer portal", meta: "charter — draft" },
    { title: "Blueprint: Launch the customer portal", meta: "blueprint — draft" },
    { title: "Risk strategy: Launch the customer portal", meta: "risk_strategy — draft" },
  ];
  assets.forEach((asset, index) => {
    components.push({
      id: `asset-${index}-title`,
      component: "Text",
      text: asset.title,
      variant: "body",
    });
    components.push({
      id: `asset-${index}-meta`,
      component: "Text",
      text: asset.meta,
      variant: "caption",
    });
    components.push({
      id: `asset-${index}`,
      component: "Column",
      children: [`asset-${index}-title`, `asset-${index}-meta`],
    });
  });
  components.push({
    id: "assets-panel",
    component: "Column",
    children: assets.map((_, index) => `asset-${index}`),
  });
  components.push({
    id: "wbs-summary",
    component: "Text",
    text: "No WBS summary yet.",
    variant: "caption",
  });
  components.push({ id: "wbs-panel", component: "Column", children: ["wbs-summary"] });
  outputs.forEach((title, index) => {
    components.push({
      id: `output-${index}-title`,
      component: "Text",
      text: title,
      variant: "body",
    });
    components.push({
      id: `output-${index}`,
      component: "Column",
      children: [`output-${index}-title`],
    });
  });
  components.push({
    id: "outputs-panel",
    component: "Column",
    children: outputs.map((_, index) => `output-${index}`),
  });
  components.push({
    id: "tabs",
    component: "Tabs",
    tabs: [
      { title: "Sections", child: "sections-panel" },
      { title: "Assets", child: "assets-panel" },
      { title: "WBS", child: "wbs-panel" },
      { title: "Outputs", child: "outputs-panel" },
    ],
  });
  components.push({
    id: "feedback",
    component: "TextField",
    label: "Feedback",
    value: { "@path": "/feedback" },
    placeholder: "What should change in the definition?",
  });
  components.push({ id: "feedback-send-label", component: "Text", text: "Send feedback" });
  components.push({
    id: "feedback-send",
    component: "Button",
    child: "feedback-send-label",
    action: {
      event: {
        name: "feedback",
        context: { feedback: { "@path": "/feedback" } },
      },
    },
  });
  components.push({ id: "approve-label", component: "Text", text: "Approve definition" });
  components.push({
    id: "approve",
    component: "Button",
    child: "approve-label",
    action: {
      event: {
        name: "approve",
        context: { approval_id: approvalId },
      },
    },
  });
  components.push({ id: "reject-label", component: "Text", text: "Reject" });
  components.push({
    id: "reject",
    component: "Button",
    child: "reject-label",
    action: {
      event: {
        name: "reject",
        context: { approval_id: approvalId },
      },
    },
  });
  components.push({
    id: "col",
    component: "Column",
    children: [
      "title",
      "summary",
      "tabs",
      "feedback",
      "feedback-send",
      "approve",
      "reject",
    ],
  });
  return {
    version: "1.0",
    createSurface: {
      surfaceId: DEFINITION_SURFACE_ID,
      catalogId: CATALOG_ID,
      metadata: { locale: "en", direction: "ltr" },
      components,
      dataModel: { feedback: "" },
    },
  };
}

type Deliverable = { title: string; kind?: string; status: string; note?: string };

/** The real `outputs` surface document (`crates/actions/src/surface/emit/outputs.rs`). */
function outputsDocument(deliverables: Deliverable[]) {
  const components: Record<string, unknown>[] = [
    { id: "root", component: "Card", child: "col" },
    { id: "title", component: "Text", text: "Customer portal project", variant: "body" },
  ];
  const children = ["title"];
  if (deliverables.length === 0) {
    components.push({
      id: "deliverables-empty",
      component: "Text",
      text: "No deliverables yet.",
      variant: "caption",
    });
    children.push("deliverables-empty");
  } else {
    const ids: string[] = [];
    deliverables.forEach((deliverable, index) => {
      const titleId = `deliverable-${index}-title`;
      components.push({
        id: titleId,
        component: "Text",
        text: deliverable.title,
        variant: "body",
      });
      const itemChildren = [titleId];
      const metaParts: string[] = [];
      if (deliverable.kind) metaParts.push(deliverable.kind);
      metaParts.push(deliverable.status);
      const metaId = `deliverable-${index}-meta`;
      components.push({
        id: metaId,
        component: "Text",
        text: metaParts.join(" — "),
        variant: "caption",
      });
      itemChildren.push(metaId);
      if (deliverable.note) {
        const noteId = `deliverable-${index}-note`;
        components.push({
          id: noteId,
          component: "Text",
          text: deliverable.note,
          variant: "caption",
        });
        itemChildren.push(noteId);
      }
      const columnId = `deliverable-${index}`;
      components.push({ id: columnId, component: "Column", children: itemChildren });
      ids.push(columnId);
    });
    components.push({
      id: "deliverables",
      component: "List",
      direction: "vertical",
      children: ids,
    });
    children.push("deliverables");
  }
  components.push({ id: "col", component: "Column", children });
  return {
    version: "1.0",
    createSurface: {
      surfaceId: OUTPUTS_SURFACE_ID,
      catalogId: CATALOG_ID,
      metadata: { locale: "en", direction: "ltr" },
      components,
      dataModel: {},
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

function intakeEnvelope(data?: IntakeData): SurfaceEnvelope {
  return {
    surface_id: INTAKE_SURFACE_ID,
    kind: "intake",
    subject_kind: "project_request",
    subject_id: REQUEST_ID,
    document: intakeDocument(data),
  };
}

function definitionEnvelope(data?: DefinitionData): SurfaceEnvelope {
  return {
    surface_id: DEFINITION_SURFACE_ID,
    kind: "definition",
    subject_kind: "project_request",
    subject_id: REQUEST_ID,
    document: definitionDocument(data),
  };
}

function outputsEnvelope(deliverables: Deliverable[]): SurfaceEnvelope {
  return {
    surface_id: OUTPUTS_SURFACE_ID,
    kind: "outputs",
    subject_kind: "project",
    subject_id: PROJECT_ID,
    document: outputsDocument(deliverables),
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

/** Route doubles for the copilot reads (the `surface.spec.ts` / `intake.spec.ts` pattern). */
async function stubCopilot(
  page: Page,
  options: {
    agents?: unknown[];
    surface: () => SurfaceResult | Promise<SurfaceResult>;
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

/** A route double for the intake decision panel's `project_requests.get` read. */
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

test("[four-state][happy] the journey runs from intake form to definition approval and outputs on canvas", async ({
  page,
}) => {
  type Phase = "intake" | "definition" | "outputs";
  let phase: Phase = "intake";
  let surfaceReads = 0;
  const actionBodies: Record<string, unknown>[] = [];

  await stubCopilot(page, {
    agents: [
      {
        position_id: POSITION_ID,
        title: "Project manager",
        job_key: "project_manager",
        scope: { kind: "tenant", id: null },
      },
    ],
    surface: () => {
      surfaceReads += 1;
      if (phase === "intake") {
        return { status: 200, surface: intakeEnvelope() };
      }
      if (phase === "definition") {
        return { status: 200, surface: definitionEnvelope() };
      }
      return {
        status: 200,
        surface: outputsEnvelope([
          { title: "Business case", kind: "output", status: "expected" },
          { title: "Delivery plan", kind: "output", status: "expected" },
        ]),
      };
    },
  });
  await stubRequestGet(page, () => ({
    id: REQUEST_ID,
    status: phase === "intake" ? "draft" : "approved",
    stage: phase === "intake" ? "opened" : "accepted",
    objective: phase === "intake" ? null : "Launch the customer portal",
    version: phase === "intake" ? 1 : 3,
  }));
  await page.route("**/api/copilot/conversations/*/surface/actions", (route) => {
    const body = route.request().postDataJSON() as Record<string, unknown>;
    actionBodies.push(body);
    if (body.name === "submit") {
      phase = "definition";
      return route.fulfill({
        status: 200,
        contentType: "application/json",
        body: JSON.stringify({
          surface_id: INTAKE_SURFACE_ID,
          action: "submit",
          result: "decision",
          project_request: {
            id: REQUEST_ID,
            status: "draft",
            stage: "proposed",
          },
        }),
      });
    }
    if (body.name === "feedback") {
      // The server records the feedback as a user turn (`definition.feedback` → `result: turn`).
      const context = (body.context ?? {}) as Record<string, unknown>;
      return route.fulfill({
        status: 200,
        contentType: "application/json",
        body: JSON.stringify({
          surface_id: DEFINITION_SURFACE_ID,
          action: "feedback",
          result: "turn",
          conversation: CONVERSATION_ID,
          turn: {
            id: "0195d000-d000-7000-8000-00000000c0a1",
            seq: 3,
            role: "user",
            body: `surface action definition.feedback: ${JSON.stringify(context)}`,
            meta: {},
            created_at: null,
          },
          proposal_id: null,
        }),
      });
    }
    if (body.name === "approve") {
      phase = "outputs";
      return route.fulfill({
        status: 200,
        contentType: "application/json",
        body: JSON.stringify({
          surface_id: DEFINITION_SURFACE_ID,
          action: "approve",
          result: "decision",
          approval: { id: APPROVAL_ID, status: "approved" },
        }),
      });
    }
    return route.fulfill({
      status: 422,
      contentType: "application/problem+json",
      body: JSON.stringify({
        type: "unknown_surface_action",
        title: "Unprocessable Entity",
        status: 422,
        detail: "unexpected surface action",
      }),
    });
  });

  await page.goto("/copilot");
  await selectConversation(page);
  await expect(page.getByTestId("canvas-surface")).toBeVisible();
  await expect(page.getByText("Stage: opened")).toBeVisible();
  await expect(page.getByRole("checkbox", { name: "Business case" })).toBeChecked();
  await expect(page.getByRole("checkbox", { name: "Delivery plan" })).toBeChecked();

  // 1. intake form → submit.
  await page.getByLabel("Objective").fill("Launch the customer portal");
  await page.getByRole("radio", { name: "M", exact: true }).check();
  await page.getByRole("radio", { name: "Moderate", exact: true }).check();
  await page.getByRole("radio", { name: /Approval/ }).check();
  await page.getByRole("button", { name: "Update request" }).click();

  await expect.poll(() => actionBodies.length).toBe(1);
  expect(actionBodies[0]).toMatchObject({
    surface_id: INTAKE_SURFACE_ID,
    name: "submit",
    source_component_id: "submit",
    context: {
      objective: "Launch the customer portal",
      size_estimate: ["m"],
      complexity: ["moderate"],
      autonomy: ["approval"],
      outputs: [
        { name: "Business case", selected: true },
        { name: "Delivery plan", selected: true },
      ],
      stage: "opened",
    },
  });
  await expect(page.getByTestId("surface-status")).toContainText("Request saved");
  await expect(page.getByTestId("surface-status")).toContainText("stage proposed");

  // The decision bumped conversation_events: the canvas refetched and the definition surface
  // renders inside the same conversation.
  await expect(page.getByRole("button", { name: "Approve definition" })).toBeVisible();
  await expect(page.getByText("Launch the customer portal").first()).toBeVisible();
  // 2. definition feedback → the declared `feedback` event carries the typed note and records
  // a turn.
  await page.getByLabel("Feedback").fill("Name an owner for the rollback plan");
  await page.getByRole("button", { name: "Send feedback" }).click();
  await expect.poll(() => actionBodies.length).toBe(2);
  expect(actionBodies[1]).toMatchObject({
    surface_id: DEFINITION_SURFACE_ID,
    name: "feedback",
    source_component_id: "feedback-send",
    context: { feedback: "Name an owner for the rollback plan" },
  });
  const feedbackStatus = page.getByTestId("surface-status");
  await expect(feedbackStatus).toHaveText("Turn recorded.");
  await expect(feedbackStatus).toHaveAttribute("data-state", "turn");

  // 3. definition surface → approve.
  const readsBeforeApprove = surfaceReads;
  await page.getByRole("button", { name: "Approve definition" }).click();
  await expect.poll(() => actionBodies.length).toBe(3);
  expect(actionBodies[2]).toMatchObject({
    surface_id: DEFINITION_SURFACE_ID,
    name: "approve",
    source_component_id: "approve",
    context: { approval_id: APPROVAL_ID },
  });
  const status = page.getByTestId("surface-status");
  await expect(status).toContainText("Decision recorded");
  await expect(status).toContainText("approved");

  // 4. outputs surface on the canvas with the promoted project's deliverables.
  await expect(page.getByText("Customer portal project")).toBeVisible();
  await expect(page.getByText("Business case")).toBeVisible();
  await expect(page.getByText("Delivery plan")).toBeVisible();
  await expect.poll(() => surfaceReads).toBeGreaterThan(readsBeforeApprove);
});

test("[four-state][empty] an outputs surface with no deliverables shows the empty state", async ({
  page,
}) => {
  await stubCopilot(page, {
    surface: () => ({ status: 200, surface: outputsEnvelope([]) }),
  });
  await page.goto("/copilot");
  await selectConversation(page);
  await expect(page.getByTestId("canvas-surface")).toBeVisible();
  await expect(page.getByText("Customer portal project")).toBeVisible();
  await expect(page.getByText("No deliverables yet.")).toBeVisible();
});

test("[four-state][error] a surface read error is shown in the canvas with the server's detail", async ({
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

test("[four-state][refusal] a refused definition approval shows its code and the server's sentence", async ({
  page,
}) => {
  await stubCopilot(page, {
    surface: () => ({ status: 200, surface: definitionEnvelope() }),
  });
  await page.route("**/api/copilot/conversations/*/surface/actions", (route) =>
    route.fulfill({
      status: 422,
      contentType: "application/problem+json",
      body: JSON.stringify({
        type: "surface_mismatch",
        title: "Unprocessable Entity",
        status: 422,
        detail: `the conversation's current surface is ${DEFINITION_SURFACE_ID}`,
      }),
    }),
  );

  await page.goto("/copilot");
  await selectConversation(page);
  await expect(page.getByTestId("canvas-surface")).toBeVisible();
  await expect(page.getByRole("button", { name: "Approve definition" })).toBeVisible();

  const actionRequest = page.waitForRequest(
    (request) =>
      request.method() === "POST" && request.url().includes("/surface/actions"),
  );
  await page.getByRole("button", { name: "Approve definition" }).click();
  const posted = (await actionRequest).postDataJSON() as {
    surface_id: string;
    name: string;
    source_component_id: string;
    context: Record<string, unknown>;
  };
  expect(posted.surface_id).toBe(DEFINITION_SURFACE_ID);
  expect(posted.name).toBe("approve");
  expect(posted.source_component_id).toBe("approve");
  expect(posted.context).toMatchObject({ approval_id: APPROVAL_ID });

  const notice = page.getByTestId("surface-notice");
  await expect(notice).toContainText(
    `the conversation's current surface is ${DEFINITION_SURFACE_ID}`,
  );
  await expect(notice).toContainText("surface_mismatch");
  await expect(page.getByTestId("surface-status")).toHaveCount(0);
});

test("the journey canvas and rail have no horizontal page scroll at 390px", async ({
  page,
}) => {
  await page.setViewportSize({ width: 390, height: 844 });
  await stubCopilot(page, {
    surface: () => ({ status: 200, surface: definitionEnvelope() }),
  });
  await page.goto("/copilot");

  await expect(page.getByTestId("chat-rail")).not.toBeVisible();
  await page.getByTestId("chat-rail-toggle").click();
  const rail = page.getByTestId("chat-rail");
  await expect(rail).toBeVisible();
  await rail.locator('[data-testid="chat-conversation"]').first().click();
  await page.getByTestId("chat-rail-close").click();
  await expect(rail).not.toBeVisible();

  await expect(page.getByTestId("canvas-surface")).toBeVisible();
  await expect(page.getByRole("button", { name: "Approve definition" })).toBeVisible();
  await expect(page.getByLabel("Feedback")).toBeVisible();
  const overflow = await page.evaluate(
    () => document.documentElement.scrollWidth - document.documentElement.clientWidth,
  );
  expect(overflow).toBeLessThanOrEqual(0);
});
