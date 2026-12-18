import { expect, test, type Page } from "./fixture";

// S3.2–S3.4: the shell canvas host and the chat rail's hydrated A2UI surface
// (SPEC_V2 §6.9, §10.5.1, §10.5.8, D90). The four states are the server's own rows: empty
// (`{"surface": null}`), error (the surface read's problem document), happy (a hydrated
// createSurface document) and one refusal (the action route's 422). Only the conversation
// fixtures are route doubles; the rail, turns, composer and surface renderer are real.

const CONVERSATION_ID = "0195f48b-d000-7000-8000-000000000099";
const SURFACE_ID = "progress:project:0195f48b-d000-7000-8000-0000000000a1";

function surfaceDocument(dataModel: Record<string, unknown> = {}) {
  return {
    version: "1.0",
    createSurface: {
      surfaceId: SURFACE_ID,
      catalogId: "https://a2ui.org/specification/v1_0/catalogs/basic/catalog.json",
      metadata: { locale: "en", direction: "ltr" },
      components: [
        { id: "root", component: "Card", child: "col" },
        { id: "col", component: "Column", children: ["title", "open-button"] },
        { id: "title", component: "Text", text: { "@path": "/objective" }, variant: "h2" },
        {
          id: "open-button",
          component: "Button",
          child: "open-label",
          action: {
            event: {
              name: "open",
              context: { url: "/approvals" },
            },
          },
        },
        { id: "open-label", component: "Text", text: "Open approval" },
      ],
      dataModel: { objective: "Launch the customer portal", ...dataModel },
    },
  };
}

function modalSurfaceDocument() {
  return {
    version: "1.0",
    createSurface: {
      surfaceId: SURFACE_ID,
      catalogId: "https://a2ui.org/specification/v1_0/catalogs/basic/catalog.json",
      metadata: { locale: "en", direction: "ltr" },
      components: [
        { id: "root", component: "Card", child: "col" },
        { id: "col", component: "Column", children: ["title", "dialog"] },
        { id: "title", component: "Text", text: { "@path": "/objective" }, variant: "h2" },
        { id: "dialog", component: "Modal", trigger: "dialog-trigger", content: "dialog-content" },
        { id: "dialog-trigger", component: "Text", text: "Open dialog" },
        { id: "dialog-content", component: "Text", text: "Dialog body" },
      ],
      dataModel: { objective: "Launch the customer portal" },
    },
  };
}

function modalDescendantSurfaceDocument() {
  return {
    version: "1.0",
    createSurface: {
      surfaceId: SURFACE_ID,
      catalogId: "https://a2ui.org/specification/v1_0/catalogs/basic/catalog.json",
      metadata: { locale: "en", direction: "ltr" },
      components: [
        { id: "root", component: "Card", child: "col" },
        { id: "col", component: "Column", children: ["title", "dialog"] },
        { id: "title", component: "Text", text: { "@path": "/objective" }, variant: "h2" },
        { id: "dialog", component: "Modal", trigger: "dialog-trigger", content: "dialog-content" },
        { id: "dialog-trigger", component: "Column", children: ["dialog-field"] },
        {
          id: "dialog-field",
          component: "TextField",
          label: "Name",
          value: { "@path": "/name" },
        },
        { id: "dialog-content", component: "Text", text: "Dialog body" },
      ],
      dataModel: { objective: "Launch the customer portal", name: "Alice" },
    },
  };
}

function inputSurfaceDocument() {
  return {
    version: "1.0",
    createSurface: {
      surfaceId: SURFACE_ID,
      catalogId: "https://a2ui.org/specification/v1_0/catalogs/basic/catalog.json",
      metadata: { locale: "en", direction: "ltr" },
      components: [
        { id: "root", component: "Card", child: "col" },
        { id: "col", component: "Column", children: ["title", "objective"] },
        { id: "title", component: "Text", text: "Intake form", variant: "h2" },
        {
          id: "objective",
          component: "TextField",
          label: "Objective",
          value: { "@path": "/objective" },
        },
      ],
      dataModel: { objective: "Server objective" },
    },
  };
}

async function stubConversation(
  page: Page,
  surface: { surface: unknown } | "error",
  onSurfaceRead?: () => void,
) {
  await page.route("**/api/copilot/agents", (route) =>
    route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({ agents: [] }),
    }),
  );
  await page.route("**/api/copilot/conversations**", (route) => {
    const request = route.request();
    const url = new URL(request.url());
    if (request.method() === "GET" && url.pathname === "/api/copilot/conversations") {
      return route.fulfill({
        status: 200,
        contentType: "application/json",
        body: JSON.stringify({
          items: [
            {
              id: CONVERSATION_ID,
              title: "Portal intake",
              subject_kind: null,
              subject_id: null,
              position_id: null,
              status: "active",
              updated_at: null,
            },
          ],
          next_before: null,
        }),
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
      onSurfaceRead?.();
      if (surface === "error") {
        return route.fulfill({
          status: 503,
          contentType: "application/problem+json",
          body: JSON.stringify({
            type: "surface_unavailable",
            title: "Service Unavailable",
            status: 503,
            detail: "the surface could not be read",
          }),
        });
      }
      // `GET …/surface` → `{"surface": null}` or the hydrated pointer envelope
      // `{surface_id, kind, subject_kind, subject_id, document}` (CONTRACT.md).
      const body =
        surface.surface === null
          ? { surface: null }
          : {
              surface: {
                surface_id: SURFACE_ID,
                kind: "progress",
                subject_kind: "project",
                subject_id: "0195f48b-d000-7000-8000-0000000000a1",
                document: surface.surface,
              },
            };
      return route.fulfill({
        status: 200,
        contentType: "application/json",
        body: JSON.stringify(body),
      });
    }
    return route.fallback();
  });
}

async function selectConversation(page: Page) {
  const rail = page.getByTestId("chat-rail");
  await expect(rail).toBeVisible();
  const item = rail.locator('[data-testid="chat-conversation"]').first();
  await expect(item).toBeVisible();
  await item.click();
  return rail;
}

test("@verify=S7.4.11 [four-state][empty] an empty surface leaves the destination canvas in place", async ({ page }) => {
  await stubConversation(page, { surface: null });
  await page.goto("/copilot");
  await selectConversation(page);
  await expect(page.getByRole("heading", { name: "Copilot" })).toBeVisible();
  await expect(page.getByTestId("canvas-surface")).toHaveCount(0);
});

test("@verify=S7.4.12 [four-state][error] a surface error is shown in the canvas with the server's detail", async ({ page }) => {
  await stubConversation(page, "error");
  await page.goto("/copilot");
  await selectConversation(page);
  await expect(page.getByRole("heading", { name: "That did not load" })).toBeVisible();
  await expect(page.getByText("the surface could not be read")).toBeVisible();
  await expect(page.getByTestId("canvas-surface")).toHaveCount(0);
});

test("@verify=S7.4.13 [four-state][happy] the active conversation renders its hydrated surface and back returns to the destination", async ({
  page,
}) => {
  await stubConversation(page, { surface: surfaceDocument() });
  await page.goto("/copilot");
  await selectConversation(page);

  await expect(page.getByTestId("canvas-surface")).toBeVisible();
  await expect(page.getByText("Launch the customer portal")).toBeVisible();
  await expect(page.getByTestId("surface-back")).toContainText("Back to Copilot");

  await page.getByTestId("surface-back").click();
  await expect(page.getByTestId("canvas-surface")).toHaveCount(0);
  await expect(page.getByRole("heading", { name: "Copilot" })).toBeVisible();
});

test("@verify=S7.4.14 a validated open action routes client-side through the server's route", async ({ page }) => {
  await stubConversation(page, { surface: surfaceDocument() });
  await page.route("**/api/copilot/conversations/*/surface/actions", (route) =>
    route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({
        surface_id: SURFACE_ID,
        action: "open",
        result: "route",
        route: "/approvals",
      }),
    }),
  );
  await page.goto("/copilot");
  await selectConversation(page);
  await expect(page.getByTestId("canvas-surface")).toBeVisible();

  await page.getByRole("button", { name: "Open approval" }).click();
  await expect(page).toHaveURL(/\/approvals$/);
  await expect(page.getByTestId("canvas-surface")).toHaveCount(0);
});

test("@verify=S7.4.15 [four-state][refusal] a refused surface action is shown with its code and the server's sentence", async ({
  page,
}) => {
  await stubConversation(page, { surface: surfaceDocument() });
  await page.route("**/api/copilot/conversations/*/surface/actions", (route) =>
    route.fulfill({
      status: 422,
      contentType: "application/problem+json",
      body: JSON.stringify({
        type: "unknown_surface_action",
        title: "Unprocessable Entity",
        status: 422,
        detail: 'surface progress does not declare event "open" on a Button "open-button"',
      }),
    }),
  );
  await page.goto("/copilot");
  await selectConversation(page);
  await expect(page.getByTestId("canvas-surface")).toBeVisible();

  const actionRequest = page.waitForRequest(
    (request) =>
      request.method() === "POST" && request.url().includes("/surface/actions"),
  );
  await page.getByRole("button", { name: "Open approval" }).click();
  const posted = (await actionRequest).postDataJSON() as {
    surface_id: string;
    name: string;
    source_component_id: string;
    context: Record<string, unknown>;
  };
  expect(posted.surface_id).toBe(SURFACE_ID);
  expect(posted.name).toBe("open");
  expect(posted.source_component_id).toBe("open-button");
  expect(posted.context).toMatchObject({ url: "/approvals" });

  const notice = page.getByTestId("surface-notice");
  await expect(notice).toContainText(
    'surface progress does not declare event "open" on a Button "open-button"',
  );
  await expect(notice).toContainText("unknown_surface_action");
});

test("@verify=S7.4.23 [four-state][happy] a Modal trigger opens on Enter or Space, closes on Escape and reflects aria-expanded and aria-controls", async ({
  page,
}) => {
  await stubConversation(page, { surface: modalSurfaceDocument() });
  await page.goto("/copilot");
  await selectConversation(page);
  await expect(page.getByTestId("canvas-surface")).toBeVisible();

  const trigger = page.locator(".a2ui-modal-trigger");
  await expect(trigger).toHaveAttribute("role", "button");
  await expect(trigger).toHaveAttribute("tabindex", "0");
  await expect(trigger).toHaveAttribute("aria-expanded", "false");
  const dialogId = (await trigger.getAttribute("aria-controls")) ?? "";
  expect(dialogId).toMatch(/^a2ui-modal-dialog-/);
  const dialog = page.locator(`[id="${dialogId}"]`);
  await expect(dialog).toHaveAttribute("role", "dialog");
  await expect(dialog).toBeHidden();

  await trigger.focus();
  await page.keyboard.press("Enter");
  await expect(trigger).toHaveAttribute("aria-expanded", "true");
  await expect(dialog).toBeVisible();
  await expect(dialog).toContainText("Dialog body");

  await page.keyboard.press("Escape");
  await expect(trigger).toHaveAttribute("aria-expanded", "false");
  await expect(dialog).toBeHidden();

  await trigger.focus();
  await page.keyboard.press("Space");
  await expect(trigger).toHaveAttribute("aria-expanded", "true");
  await expect(dialog).toBeVisible();

  await page.keyboard.press("Space");
  await expect(trigger).toHaveAttribute("aria-expanded", "false");
  await expect(dialog).toBeHidden();
});

test("@verify=S7.4.24 [four-state][happy] a Button label renders inline as a span with no paragraph inside the button", async ({
  page,
}) => {
  await stubConversation(page, { surface: surfaceDocument() });
  await page.goto("/copilot");
  await selectConversation(page);
  await expect(page.getByTestId("canvas-surface")).toBeVisible();

  const button = page.getByRole("button", { name: "Open approval" });
  await expect(button).toBeVisible();
  const label = button.locator(":scope > span");
  await expect(label).toHaveCount(1);
  await expect(label).toHaveText("Open approval");
  await expect(label).toHaveClass(/a2ui-text/);
  await expect(button.locator("p")).toHaveCount(0);
});

test("@verify=S7.4.25 [four-state][happy] a keydown from a descendant inside a Modal trigger does not toggle or close the modal", async ({
  page,
}) => {
  await stubConversation(page, { surface: modalDescendantSurfaceDocument() });
  await page.goto("/copilot");
  await selectConversation(page);
  await expect(page.getByTestId("canvas-surface")).toBeVisible();

  const trigger = page.locator(".a2ui-modal-trigger");
  const dialogId = (await trigger.getAttribute("aria-controls")) ?? "";
  expect(dialogId).toMatch(/^a2ui-modal-dialog-/);
  const dialog = page.locator(`[id="${dialogId}"]`);
  await expect(trigger).toHaveAttribute("aria-expanded", "false");
  await expect(dialog).toBeHidden();

  // The focusable descendant is inside the trigger; its bubbled keydowns must be ignored.
  const input = trigger.locator("input");
  await expect(input).toBeVisible();
  await input.focus();
  await page.keyboard.press("Enter");
  await expect(trigger).toHaveAttribute("aria-expanded", "false");
  await expect(dialog).toBeHidden();
  await page.keyboard.press("Space");
  await expect(trigger).toHaveAttribute("aria-expanded", "false");
  await expect(dialog).toBeHidden();

  // The trigger itself still opens on Enter and closes on Escape.
  await trigger.focus();
  await page.keyboard.press("Enter");
  await expect(trigger).toHaveAttribute("aria-expanded", "true");
  await expect(dialog).toBeVisible();
  await page.keyboard.press("Escape");
  await expect(trigger).toHaveAttribute("aria-expanded", "false");
  await expect(dialog).toBeHidden();
});

test("@verify=S7.4.26 [four-state][happy] a conversation SSE refetch keeps unsubmitted typed input on an unchanged surface", async ({
  page,
}) => {
  let surfaceReads = 0;
  await stubConversation(page, { surface: inputSurfaceDocument() }, () => {
    surfaceReads += 1;
  });
  let frameSent = false;
  let releaseFrame!: () => void;
  const frameGate = new Promise<void>((resolve) => {
    releaseFrame = resolve;
  });
  await page.route("**/api/events*", async (route) => {
    const topics = new URL(route.request().url()).searchParams.get("topics") ?? "";
    if (!topics.includes(`conversation:${CONVERSATION_ID}`)) return route.fallback();
    if (frameSent) {
      // The finite doubled body ends and the client reconnects: answer the reconnect with a
      // transient 503 so the subscription stays on the route double.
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
        `id: 2\nevent: conversation.updated\ndata: {"conversation_id":"${CONVERSATION_ID}"}\n\n`,
    });
  });

  await page.goto("/copilot");
  await selectConversation(page);
  await expect(page.getByTestId("canvas-surface")).toBeVisible();
  const input = page.getByLabel("Objective");
  await expect(input).toHaveValue("Server objective");
  await input.fill("Typed but not submitted");
  await expect(input).toHaveValue("Typed but not submitted");
  await expect.poll(() => surfaceReads).toBeGreaterThanOrEqual(1);
  const readsBefore = surfaceReads;

  releaseFrame();
  // The frame bumps `conversation_events`, so the canvas host refetches the surface document.
  await expect.poll(() => surfaceReads).toBeGreaterThan(readsBefore);
  // The refetch re-emitted the same document: the renderer keeps its local data model instead
  // of rebuilding from the server's dataModel and wiping the typed draft.
  await expect(input).toHaveValue("Typed but not submitted");
  await expect(page.getByTestId("canvas-surface")).toBeVisible();
});

test("@verify=S7.4.16 the surface canvas and rail have no horizontal page scroll at 390px", async ({ page }) => {
  await page.setViewportSize({ width: 390, height: 844 });
  await stubConversation(page, { surface: surfaceDocument() });
  await page.goto("/copilot");

  await expect(page.getByTestId("chat-rail")).not.toBeVisible();
  await page.getByTestId("chat-rail-toggle").click();
  const rail = page.getByTestId("chat-rail");
  await expect(rail).toBeVisible();
  await rail.locator('[data-testid="chat-conversation"]').first().click();
  await page.getByTestId("chat-rail-close").click();
  await expect(rail).not.toBeVisible();

  await expect(page.getByTestId("canvas-surface")).toBeVisible();
  await expect(page.getByText("Launch the customer portal")).toBeVisible();
  const overflow = await page.evaluate(
    () => document.documentElement.scrollWidth - document.documentElement.clientWidth,
  );
  expect(overflow).toBeLessThanOrEqual(0);
});
