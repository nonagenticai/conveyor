import { expect, test, type Page } from "./fixture";

// S7.1 + S7.2: the rail's recipient roster and the async board question.
//
// S7.1 — the roster (`GET /api/copilot/agents` → `{agents:[{position_id,title,job_key,scope}]}`)
// preselects the subject's default manager (`project` → project_manager, `programme` →
// programme_manager, `project_request` → the manager of its `scope_kind`, `meeting`/`card`/
// `approval` → project_manager) while the user stays free to override it, and a conversation
// bound to a seat (`position_id`) names the recipient agent's `title` in the list.
//
// S7.2 — "Ask via board" POSTs `POST /api/copilot/conversations/{id}/ask` (`{body}`, plus
// `position_id` only as an override for an unseated conversation or a picked different agent),
// shows the queued state, and the answer turn arrives on the conversation's `conversation:{id}`
// SSE frame — no polling. Refusals and failures are notices; the draft is kept.
//
// S4.4 — when the conversation POST fails after `project_requests.create`, the request id stays
// visible and the retry anchors a conversation to that same request instead of creating another.
//
// The copilot reads and the ask route are route doubles (surface.spec.ts / intake.spec.ts
// pattern); the rail, the composer, the roster default and the SSE client are the real code.

const CONVERSATION_ID = "0195f48b-d000-7000-8000-0000000000e1";
const REQUEST_ID = "0195f48b-d000-7000-8000-0000000000e2";
const PROJECT_ID = "0195f48b-d000-7000-8000-0000000000e3";
const PM_POSITION = "0195f48b-d000-7000-8000-0000000000e4";
const PGM_POSITION = "0195f48b-d000-7000-8000-0000000000e5";
const UNKNOWN_POSITION = "f0f0f0f0-d000-7000-8000-0000000000e6";
const CARD_ID = "0195f48b-d000-7000-8000-0000000000e7";
const RUN_ID = "0195f48b-d000-7000-8000-0000000000e8";
const OTHER_CONVERSATION_ID = "0195f48b-d000-7000-8000-0000000000f1";

/** The real roster row shape served by `GET /api/copilot/agents`. */
const ROSTER = [
  {
    position_id: PGM_POSITION,
    title: "Programme manager",
    job_key: "programme_manager",
    scope: { kind: "tenant", id: null },
  },
  {
    position_id: PM_POSITION,
    title: "Project manager",
    job_key: "project_manager",
    scope: { kind: "tenant", id: null },
  },
];

function conversationRow(overrides: Record<string, unknown> = {}) {
  return {
    id: CONVERSATION_ID,
    title: "Project check-in",
    subject_kind: "project",
    subject_id: PROJECT_ID,
    position_id: PM_POSITION,
    status: "active",
    updated_at: null,
    ...overrides,
  };
}

type AskResult = { status: number; body: Record<string, unknown> };
type CreateResult = { status: number; body: Record<string, unknown> };

type RailStubOptions = {
  agents?: unknown[] | "error";
  conversations?:
    | Record<string, unknown>[]
    | ((url: URL) => Record<string, unknown>[]);
  turns?: () => unknown[];
  onAsk?: (conversationId: string, body: Record<string, unknown>) => AskResult;
  onCreate?: (body: Record<string, unknown>) => CreateResult;
  scopeKind?: string | null;
  onScopeGet?: (id: string) => { status: number; body: Record<string, unknown> };
};

/** Route doubles for the copilot reads, the ask route and the conversation create. */
async function stubRail(page: Page, options: RailStubOptions = {}) {
  if (options.agents === "error") {
    await page.route("**/api/copilot/agents", (route) =>
      route.fulfill({
        status: 503,
        contentType: "application/problem+json",
        body: JSON.stringify({
          type: "unavailable",
          title: "Service Unavailable",
          status: 503,
          detail: "the roster could not be read",
        }),
      }),
    );
  } else {
    await page.route("**/api/copilot/agents", (route) =>
      route.fulfill({
        status: 200,
        contentType: "application/json",
        body: JSON.stringify({ agents: options.agents ?? [] }),
      }),
    );
  }

  const turns = options.turns ?? (() => []);
  await page.route("**/api/copilot/conversations**", async (route) => {
    const request = route.request();
    const url = new URL(request.url());
    const path = url.pathname;

    if (request.method() === "GET" && path === "/api/copilot/conversations") {
      const items =
        typeof options.conversations === "function"
          ? options.conversations(url)
          : options.conversations ?? [conversationRow()];
      return route.fulfill({
        status: 200,
        contentType: "application/json",
        body: JSON.stringify({
          items,
          next_before: null,
        }),
      });
    }
    if (request.method() === "POST" && path === "/api/copilot/conversations") {
      const body = request.postDataJSON() as Record<string, unknown>;
      const result: CreateResult = options.onCreate
        ? options.onCreate(body)
        : {
            status: 201,
            body: conversationRow({
              title: typeof body.title === "string" ? body.title : "New project request",
              subject_kind: body.subject_kind ?? null,
              subject_id: body.subject_id ?? null,
              position_id: body.position_id ?? null,
            }),
          };
      return route.fulfill({
        status: result.status,
        contentType:
          result.status < 300 ? "application/json" : "application/problem+json",
        body: JSON.stringify(result.body),
      });
    }
    const ask = path.match(/^\/api\/copilot\/conversations\/([^/]+)\/ask$/);
    if (request.method() === "POST" && ask) {
      const body = request.postDataJSON() as Record<string, unknown>;
      const result: AskResult = options.onAsk
        ? options.onAsk(ask[1], body)
        : {
            status: 202,
            body: {
              conversation_id: ask[1],
              card_id: CARD_ID,
              run_id: RUN_ID,
              status: "queued",
            },
          };
      return route.fulfill({
        status: result.status,
        contentType:
          result.status < 300 ? "application/json" : "application/problem+json",
        body: JSON.stringify(result.body),
      });
    }
    const turnsMatch = path.match(/^\/api\/copilot\/conversations\/([^/]+)\/turns$/);
    if (request.method() === "GET" && turnsMatch) {
      return route.fulfill({
        status: 200,
        contentType: "application/json",
        body: JSON.stringify({ items: turns(), next_seq: null }),
      });
    }
    const surfaceMatch = path.match(/^\/api\/copilot\/conversations\/([^/]+)\/surface$/);
    if (request.method() === "GET" && surfaceMatch) {
      return route.fulfill({
        status: 200,
        contentType: "application/json",
        body: JSON.stringify({ surface: null }),
      });
    }
    return route.fallback();
  });

  // The project_request manager default reads `scope_kind` through the real action.
  await page.route("**/api/actions/project_requests.get/invocations", (route) => {
    const body = route.request().postDataJSON() as { input?: { id?: string } };
    const id = body.input?.id ?? REQUEST_ID;
    if (options.onScopeGet) {
      const result = options.onScopeGet(id);
      return route.fulfill({
        status: result.status,
        contentType:
          result.status < 300 ? "application/json" : "application/problem+json",
        body: JSON.stringify(result.body),
      });
    }
    return route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({
        output: {
          id,
          status: "draft",
          stage: "opened",
          scope_kind: options.scopeKind ?? null,
          objective: null,
          version: 1,
        },
      }),
    });
  });
}

/** Serve the manifest without the named actions so `ctx.has_action` sees them absent. */
async function hideActions(page: Page, names: string[]) {
  const hidden = new Set(names);
  await page.route(/\/api\/actions$/, async (route) => {
    const response = await route.fetch();
    const body = (await response.json()) as { actions?: { name: string }[] };
    body.actions = (body.actions ?? []).filter((entry) => !hidden.has(entry.name));
    await route.fulfill({ response, body: JSON.stringify(body) });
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

test("@verify=S7.1.1 [four-state][empty] an empty roster and conversation list leave only the generic recipient and state the empty list", async ({
  page,
}) => {
  await stubRail(page, { agents: [], conversations: [] });
  await page.goto("/copilot");
  const rail = page.getByTestId("chat-rail");
  await expect(rail).toBeVisible();
  const recipient = rail.getByTestId("chat-recipient");
  await expect(recipient).toHaveValue("");
  await expect(recipient.locator("option")).toHaveCount(1);
  await expect(rail.getByText("No conversations yet. Start one above.")).toBeVisible();
  await expect(rail.locator('[data-testid="chat-conversation"]')).toHaveCount(0);
  await expect(rail.getByTestId("chat-ask-board")).toHaveCount(0);
});

test("@verify=S7.2.1 [four-state][error] a failed board question shows the server's problem detail", async ({
  page,
}) => {
  await stubRail(page, {
    agents: ROSTER,
    onAsk: () => ({
      status: 500,
      body: {
        type: "internal",
        title: "Internal Server Error",
        status: 500,
        detail: "the board lane could not be resolved",
      },
    }),
  });
  await page.goto("/copilot");
  const rail = await selectConversation(page);
  const composer = rail.getByPlaceholder("Ask the copilot to do something in this tenant.");
  await composer.fill("What is blocking the release?");
  await rail.getByTestId("chat-ask-board").click();

  const notice = rail.getByTestId("chat-notice");
  await expect(notice).toContainText("the board lane could not be resolved");
  await expect(notice).toContainText("internal");
  await expect(rail.getByTestId("chat-ask-state")).toHaveCount(0);
  await expect(composer).toHaveValue("What is blocking the release?");
});

test("@verify=S7.1.2 [four-state][happy] the roster preselects the subject's manager and the list names the recipient agent", async ({
  page,
}) => {
  await stubRail(page, {
    agents: ROSTER,
    conversations: [
      conversationRow(),
      conversationRow({
        id: OTHER_CONVERSATION_ID,
        title: "Seat not in roster",
        position_id: UNKNOWN_POSITION,
      }),
    ],
  });
  await page.goto("/copilot");
  const rail = await selectConversation(page);
  const recipient = rail.getByTestId("chat-recipient");
  await expect(recipient).toHaveValue(PM_POSITION);
  await expect(recipient.locator(`option[value="${PM_POSITION}"]`)).toHaveText(
    "Project manager · project_manager",
  );
  const first = rail.locator('[data-testid="chat-conversation"]').first();
  await expect(first.getByTestId("chat-list-recipient")).toHaveText("Project manager");
  const second = rail.locator('[data-testid="chat-conversation"]').nth(1);
  await expect(second.getByTestId("chat-list-recipient")).toHaveText(
    UNKNOWN_POSITION.slice(0, 8),
  );
});

test("@verify=S7.1.6 [four-state][happy] a conversation seat absent from the roster clears the recipient picker cleanly", async ({
  page,
}) => {
  await stubRail(page, {
    agents: ROSTER,
    conversations: [conversationRow({ position_id: UNKNOWN_POSITION })],
  });
  await page.goto("/copilot");
  const rail = await selectConversation(page);
  const recipient = rail.getByTestId("chat-recipient");
  // The seat is not in the roster: the selection is cleared to the generic option instead of
  // pointing at a value the picker cannot render. Assert the actually selected option — a
  // select set to a missing value has `value === ""` with `selectedIndex === -1`, so the value
  // alone would pass the broken old code too.
  await expect(recipient).toHaveValue("");
  await expect(recipient.locator("option")).toHaveCount(ROSTER.length + 1);
  await expect(recipient.locator(`option[value="${UNKNOWN_POSITION}"]`)).toHaveCount(0);
  await expect(recipient.locator("option:checked")).toHaveCount(1);
  await expect(recipient.locator("option:checked")).toHaveText("Generic copilot");
  expect(await recipient.evaluate((select) => (select as HTMLSelectElement).selectedIndex)).toBe(0);
  // The conversation list still names the bound seat by its short id.
  await expect(rail.getByTestId("chat-list-recipient")).toHaveText(
    UNKNOWN_POSITION.slice(0, 8),
  );
});

test("@verify=S7.1.3 [four-state][happy] a seated conversation's own seat wins over the subject default and is asked without an override", async ({
  page,
}) => {
  const posted: Record<string, unknown>[] = [];
  await stubRail(page, {
    agents: ROSTER,
    // The project subject would default to the project manager; the conversation's own seat is
    // the programme manager, and the server uses that seat when no position_id override is sent.
    conversations: [conversationRow({ position_id: PGM_POSITION })],
    onAsk: (_conversationId, body) => {
      posted.push(body);
      return {
        status: 202,
        body: {
          conversation_id: CONVERSATION_ID,
          card_id: CARD_ID,
          run_id: RUN_ID,
          status: "queued",
        },
      };
    },
  });
  await page.goto("/copilot");
  const rail = await selectConversation(page);
  await expect(rail.getByTestId("chat-recipient")).toHaveValue(PGM_POSITION);

  const composer = rail.getByPlaceholder("Ask the copilot to do something in this tenant.");
  await composer.fill("Who owns the programme?");
  await rail.getByTestId("chat-ask-board").click();
  await expect.poll(() => posted.length).toBe(1);
  expect(posted[0]).toEqual({ body: "Who owns the programme?" });
});

test("@verify=S7.1.4 [four-state][happy] a programme-scoped project request preselects the programme manager", async ({
  page,
}) => {
  await stubRail(page, {
    agents: ROSTER,
    scopeKind: "programme",
    conversations: [
      conversationRow({
        title: "Programme intake",
        subject_kind: "project_request",
        subject_id: REQUEST_ID,
        // Unseated: the roster's scope_kind default must select the programme manager.
        position_id: null,
      }),
    ],
  });
  await page.goto("/copilot");
  const rail = await selectConversation(page);
  await expect(rail.getByTestId("chat-recipient")).toHaveValue(PGM_POSITION);
  // The conversation carries no bound seat, so the list names no recipient agent; the
  // scope_kind default is shown in the picker (asserted above), not as a bound seat.
  await expect(rail.locator('[data-testid="chat-list-recipient"]')).toHaveCount(0);
});

test("@verify=S7.1.7 [four-state][error] a failed project_requests.get read shows a recoverable scope notice and retries", async ({
  page,
}) => {
  let scopeReads = 0;
  await stubRail(page, {
    agents: ROSTER,
    conversations: [
      conversationRow({
        title: "Programme intake",
        subject_kind: "project_request",
        subject_id: REQUEST_ID,
        position_id: null,
      }),
    ],
    onScopeGet: (id) => {
      scopeReads += 1;
      if (scopeReads === 1) {
        return {
          status: 500,
          body: {
            type: "internal",
            title: "Internal Server Error",
            status: 500,
            detail: "the project request could not be read",
          },
        };
      }
      return {
        status: 200,
        body: {
          output: {
            id,
            status: "draft",
            stage: "opened",
            scope_kind: "programme",
            objective: null,
            version: 1,
          },
        },
      };
    },
  });
  await page.goto("/copilot");
  const rail = await selectConversation(page);
  const recipient = rail.getByTestId("chat-recipient");
  // The failed read keeps the project-manager fallback but says so.
  await expect(recipient).toHaveValue(PM_POSITION);
  const scopeNotice = rail.getByTestId("chat-scope-notice");
  await expect(scopeNotice).toContainText("the project request could not be read");
  await expect(scopeNotice).toContainText("project manager");
  // Retrying the read recovers the real scope and selects the programme manager.
  await rail.getByTestId("chat-scope-retry").click();
  await expect.poll(() => scopeReads).toBeGreaterThanOrEqual(2);
  await expect(scopeNotice).toHaveCount(0);
  await expect(recipient).toHaveValue(PGM_POSITION);
});

test("@verify=S7.1.8 [four-state][error] an absent project_requests.get shows a scope notice that a recipient override clears", async ({
  page,
}) => {
  await hideActions(page, ["project_requests.get"]);
  await stubRail(page, {
    agents: ROSTER,
    conversations: [
      conversationRow({
        title: "Programme intake",
        subject_kind: "project_request",
        subject_id: REQUEST_ID,
        position_id: null,
      }),
    ],
  });
  await page.goto("/copilot");
  const rail = await selectConversation(page);
  const recipient = rail.getByTestId("chat-recipient");
  await expect(recipient).toHaveValue(PM_POSITION);
  const scopeNotice = rail.getByTestId("chat-scope-notice");
  await expect(scopeNotice).toContainText("project_requests.get");
  await expect(scopeNotice).toContainText("project manager");
  // Picking a recipient is the local recovery: the notice clears and the picker keeps the choice.
  await recipient.selectOption(PGM_POSITION);
  await expect(scopeNotice).toHaveCount(0);
  await expect(recipient).toHaveValue(PGM_POSITION);
});

test("@verify=S7.1.9 [four-state][happy] a conversation seated in the roster keeps its seat without a scope fallback notice", async ({
  page,
}) => {
  await stubRail(page, {
    agents: ROSTER,
    conversations: [
      conversationRow({
        title: "Unseated intake",
        subject_kind: "project_request",
        subject_id: REQUEST_ID,
        position_id: null,
      }),
      conversationRow({
        id: OTHER_CONVERSATION_ID,
        title: "Seated intake",
        subject_kind: "project_request",
        subject_id: REQUEST_ID,
        position_id: PGM_POSITION,
      }),
    ],
    onScopeGet: () => ({
      status: 500,
      body: {
        type: "internal",
        title: "Internal Server Error",
        status: 500,
        detail: "the project request could not be read",
      },
    }),
  });
  await page.goto("/copilot");
  const rail = page.getByTestId("chat-rail");
  await expect(rail).toBeVisible();
  const items = rail.locator('[data-testid="chat-conversation"]');
  await expect(items).toHaveCount(2);
  // The unseated request really does consult the scope and show the failure notice.
  await items.nth(0).click();
  await expect(rail.getByTestId("chat-scope-notice")).toContainText(
    "the project request could not be read",
  );
  // The seated conversation's own in-roster seat wins: its scope cannot change the recipient,
  // so the fallback notice must not claim the recipient fell back to the project manager.
  await items.nth(1).click();
  await expect(rail.getByTestId("chat-recipient")).toHaveValue(PGM_POSITION);
  await expect(rail.getByTestId("chat-scope-notice")).toHaveCount(0);
});

test("@verify=S7.2.2 [four-state][happy] ask via board queues the question and the answer arrives on a conversation SSE frame", async ({
  page,
}) => {
  const asked: { conversationId: string; body: Record<string, unknown> }[] = [];
  let turns: unknown[] = [];
  let resolveAsked!: () => void;
  const askCompleted = new Promise<void>((resolve) => {
    resolveAsked = resolve;
  });
  await stubRail(page, {
    agents: ROSTER,
    turns: () => turns,
    onAsk: (conversationId, body) => {
      asked.push({ conversationId, body });
      turns = [
        {
          id: "turn-user",
          seq: 1,
          role: "user",
          body: String(body.body),
          meta: {},
          created_at: null,
        },
      ];
      resolveAsked();
      return {
        status: 202,
        body: {
          conversation_id: conversationId,
          card_id: CARD_ID,
          run_id: RUN_ID,
          status: "queued",
        },
      };
    },
  });

  let frameSent = false;
  let answerDelivered = false;
  await page.route("**/api/events*", async (route) => {
    const topics = new URL(route.request().url()).searchParams.get("topics") ?? "";
    if (!topics.includes(`conversation:${CONVERSATION_ID}`)) {
      return route.fallback();
    }
    if (!frameSent) {
      frameSent = true;
      await askCompleted;
      answerDelivered = true;
      turns = [
        ...turns,
        {
          id: "turn-answer",
          seq: 2,
          role: "assistant",
          body: "The release is waiting on the security review.",
          meta: { card_id: CARD_ID, run_id: RUN_ID },
          created_at: null,
        },
      ];
      return route.fulfill({
        status: 200,
        contentType: "text/event-stream",
        body: `id: 1\nevent: conversation_turn.created\ndata: ${JSON.stringify({
          conversation_id: CONVERSATION_ID,
        })}\n\n`,
      });
    }
    // Later reconnects get a live marker, which does not bump the rail's refetch counter.
    return route.fulfill({
      status: 200,
      contentType: "text/event-stream",
      body: "event: stream.live\ndata: {}\n\n",
    });
  });

  await page.goto("/copilot");
  const rail = await selectConversation(page);
  const composer = rail.getByPlaceholder("Ask the copilot to do something in this tenant.");
  await composer.fill("What is blocking the release?");
  const askRequest = page.waitForRequest(
    (request) =>
      request.method() === "POST" &&
      request.url().endsWith(`/api/copilot/conversations/${CONVERSATION_ID}/ask`),
  );
  await rail.getByTestId("chat-ask-board").click();
  const posted = (await askRequest).postDataJSON() as Record<string, unknown>;

  // The conversation is already seated on the project manager seat the roster default
  // selected, so no position override is sent.
  expect(posted).toEqual({ body: "What is blocking the release?" });
  expect(asked).toHaveLength(1);
  expect(asked[0].conversationId).toBe(CONVERSATION_ID);
  expect(asked[0].body).toEqual({ body: "What is blocking the release?" });

  const state = rail.getByTestId("chat-ask-state");
  await expect(state).toContainText("Queued on the board");
  await expect(state).toContainText(CARD_ID.slice(0, 8));
  await expect(state).toContainText(RUN_ID.slice(0, 8));
  await expect(composer).toHaveValue("");
  await expect(rail.getByText("What is blocking the release?")).toBeVisible();

  // The answer turn is not polled for: it arrives after the doubled SSE frame.
  await expect(rail.getByText("The release is waiting on the security review.")).toBeVisible({
    timeout: 10_000,
  });
  expect(answerDelivered).toBe(true);
});

test("@verify=S7.2.3 [four-state][refusal] a refused board question shows the problem's code and sentence and keeps the draft", async ({
  page,
}) => {
  await stubRail(page, {
    agents: ROSTER,
    onAsk: () => ({
      status: 403,
      body: {
        type: "seat_unresolved",
        title: "Forbidden",
        status: 403,
        detail: "no conversational seat is bound to this conversation",
      },
    }),
  });
  await page.goto("/copilot");
  const rail = await selectConversation(page);
  const composer = rail.getByPlaceholder("Ask the copilot to do something in this tenant.");
  await composer.fill("Who owns the risk register?");
  await rail.getByTestId("chat-ask-board").click();

  const notice = rail.getByTestId("chat-notice");
  await expect(notice).toContainText("seat_unresolved");
  await expect(notice).toContainText("no conversational seat is bound to this conversation");
  await expect(rail.getByTestId("chat-ask-state")).toHaveCount(0);
  await expect(composer).toHaveValue("Who owns the risk register?");
});

test("@verify=S7.2.6 [four-state][refusal] a member's board question is refused action-forbidden and suggests the live conversation", async ({
  page,
}) => {
  await stubRail(page, {
    agents: ROSTER,
    onAsk: () => ({
      status: 403,
      body: {
        type: "action-forbidden",
        title: "Forbidden",
        status: 403,
        detail: 'the caller\'s role does not hold the scopes "cards.create" declares',
      },
    }),
  });
  await page.goto("/copilot");
  const rail = await selectConversation(page);
  const composer = rail.getByPlaceholder("Ask the copilot to do something in this tenant.");
  await composer.fill("Who owns the risk register?");
  await rail.getByTestId("chat-ask-board").click();

  const notice = rail.getByTestId("chat-notice");
  await expect(notice).toContainText("action-forbidden");
  await expect(notice).toContainText("cards.create");
  await expect(notice).toContainText("live conversation");
  await expect(notice).toContainText("Send");
  await expect(rail.getByTestId("chat-ask-state")).toHaveCount(0);
  await expect(composer).toHaveValue("Who owns the risk register?");
});

test("@verify=S7.1.10 [four-state][happy] a scoped project manager serves a meeting, card or approval subject over a tenant-wide seat", async ({
  page,
}) => {
  const SCOPED_PM = "0195f48b-d000-7000-8000-0000000000ea";
  const OTHER_CONVERSATION = "0195f48b-d000-7000-8000-0000000000eb";
  const THIRD_CONVERSATION = "0195f48b-d000-7000-8000-0000000000ec";
  const MEETING_ID = "0195f48b-d000-7000-8000-0000000000ed";
  const APPROVAL_ID = "0195f48b-d000-7000-8000-0000000000ee";
  await stubRail(page, {
    agents: [
      {
        position_id: PM_POSITION,
        title: "Tenant project manager",
        job_key: "project_manager",
        scope: { kind: "tenant", id: null },
      },
      {
        position_id: SCOPED_PM,
        title: "Scoped project manager",
        job_key: "project_manager",
        scope: { kind: "project", id: PROJECT_ID },
      },
    ],
    conversations: [
      conversationRow({
        title: "Meeting check-in",
        subject_kind: "meeting",
        subject_id: MEETING_ID,
        position_id: null,
      }),
      conversationRow({
        id: OTHER_CONVERSATION,
        title: "Card check-in",
        subject_kind: "card",
        subject_id: CARD_ID,
        position_id: null,
      }),
      conversationRow({
        id: THIRD_CONVERSATION,
        title: "Approval check-in",
        subject_kind: "approval",
        subject_id: APPROVAL_ID,
        position_id: null,
      }),
    ],
  });
  await page.goto("/copilot");
  const rail = page.getByTestId("chat-rail");
  await expect(rail).toBeVisible();
  const items = rail.locator('[data-testid="chat-conversation"]');
  await expect(items).toHaveCount(3);
  const recipient = rail.getByTestId("chat-recipient");
  for (let index = 0; index < 3; index += 1) {
    await items.nth(index).click();
    // meeting/card/approval default to the project manager; the roster seat serving an
    // informative project scope is preferred over the tenant-wide seat listed first.
    await expect(recipient).toHaveValue(SCOPED_PM);
  }
});

test("@verify=S7.1.5 a picked recipient overrides the subject default and the board question names that seat", async ({
  page,
}) => {
  const posted: Record<string, unknown>[] = [];
  await stubRail(page, {
    agents: ROSTER,
    scopeKind: null,
    conversations: [
      conversationRow({
        subject_kind: "project_request",
        subject_id: REQUEST_ID,
        position_id: PM_POSITION,
      }),
    ],
    onAsk: (_conversationId, body) => {
      posted.push(body);
      return {
        status: 202,
        body: {
          conversation_id: CONVERSATION_ID,
          card_id: CARD_ID,
          run_id: RUN_ID,
          status: "queued",
        },
      };
    },
  });
  await page.goto("/copilot");
  const rail = await selectConversation(page);
  const recipient = rail.getByTestId("chat-recipient");
  // A project_request without a programme scope defaults to the project manager.
  await expect(recipient).toHaveValue(PM_POSITION);

  await recipient.selectOption(PGM_POSITION);
  await expect(recipient).toHaveValue(PGM_POSITION);

  const composer = rail.getByPlaceholder("Ask the copilot to do something in this tenant.");
  await composer.fill("Ask the programme manager");
  await rail.getByTestId("chat-ask-board").click();
  await expect.poll(() => posted.length).toBe(1);
  expect(posted[0]).toEqual({
    body: "Ask the programme manager",
    position_id: PGM_POSITION,
  });
});

test("@verify=S7.2.4 a failed conversation create after project_requests.create keeps the request id and retries without a second request", async ({
  page,
}) => {
  let requestCreates = 0;
  const conversationPosts: Record<string, unknown>[] = [];
  await page.route("**/api/actions/project_requests.create/invocations", (route) => {
    requestCreates += 1;
    return route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({
        request_id: "stub-request",
        duration_ms: 1,
        output: {
          id: REQUEST_ID,
          external_ref: "",
          external_origin: "conveyor.web",
          status: "draft",
          stage: "opened",
          objective: null,
          version: 1,
        },
      }),
    });
  });
  await stubRail(page, {
    agents: [],
    conversations: [],
    onCreate: (body) => {
      conversationPosts.push(body);
      if (conversationPosts.length === 1) {
        return {
          status: 500,
          body: {
            type: "internal",
            title: "Internal Server Error",
            status: 500,
            detail: "the conversation could not be stored",
          },
        };
      }
      return {
        status: 201,
        body: conversationRow({
          title: typeof body.title === "string" ? body.title : "New project request",
          subject_kind: body.subject_kind ?? null,
          subject_id: body.subject_id ?? null,
          position_id: body.position_id ?? null,
        }),
      };
    },
  });

  await page.goto("/copilot");
  const rail = page.getByTestId("chat-rail");
  await expect(rail).toBeVisible();
  await rail.getByTestId("chat-new-request").click();

  const recovery = rail.getByTestId("chat-request-recovery");
  await expect(recovery).toBeVisible();
  await expect(recovery).toHaveAttribute("data-request-id", REQUEST_ID);
  await expect(recovery).toContainText(REQUEST_ID.slice(0, 8));
  await expect(rail.getByTestId("chat-notice")).toContainText(
    "the conversation could not be stored",
  );
  expect(requestCreates).toBe(1);
  expect(conversationPosts).toHaveLength(1);
  expect(conversationPosts[0]).toMatchObject({
    subject_kind: "project_request",
    subject_id: REQUEST_ID,
  });

  await rail.getByTestId("chat-request-retry").click();
  await expect.poll(() => conversationPosts.length).toBe(2);
  expect(requestCreates).toBe(1);
  expect(conversationPosts[1]).toMatchObject({
    subject_kind: "project_request",
    subject_id: REQUEST_ID,
  });
  await expect(recovery).toHaveCount(0);
  await expect(rail.getByTestId("chat-notice")).toHaveCount(0);
});

test("@verify=S7.1.11 [four-state][happy] a conversation selected on one subject route is cleared when the route names another subject", async ({
  page,
}) => {
  const otherProject = "0195f48b-d000-7000-8000-0000000000e9";
  await stubRail(page, {
    agents: ROSTER,
    conversations: (url) => {
      const kind = url.searchParams.get("subject_kind");
      const id = url.searchParams.get("subject_id");
      if (kind === "project" && id === PROJECT_ID) {
        return [conversationRow({ title: "Project A check-in" })];
      }
      if (kind === "project" && id === otherProject) {
        return [
          conversationRow({
            id: OTHER_CONVERSATION_ID,
            title: "Project B check-in",
            subject_id: otherProject,
          }),
        ];
      }
      return [];
    },
  });
  await page.goto(`/projects/${PROJECT_ID}`);
  const rail = page.getByTestId("chat-rail");
  const selected = rail.locator('[data-testid="chat-conversation"].selected');
  await expect(selected).toHaveAttribute("data-conversation-id", CONVERSATION_ID);

  // A client-side route change to another subject row (the router's popstate path; the same
  // `pathname` signal a sidebar link or `navigate` updates), not a full page reload.
  await page.evaluate((path) => {
    window.history.pushState({}, "", path);
    window.dispatchEvent(new PopStateEvent("popstate"));
  }, `/projects/${otherProject}`);

  await expect.poll(() => page.url()).toContain(`/projects/${otherProject}`);
  await expect(selected).toHaveAttribute("data-conversation-id", OTHER_CONVERSATION_ID);
  await expect(rail.locator('[data-testid="chat-conversation"]')).toHaveCount(1);
});

test("@verify=S7.2.5 the ask rail has no horizontal page scroll at 390px", async ({ page }) => {
  await page.setViewportSize({ width: 390, height: 844 });
  await stubRail(page, { agents: ROSTER });
  await page.goto("/copilot");

  await expect(page.getByTestId("chat-rail")).not.toBeVisible();
  await page.getByTestId("chat-rail-toggle").click();
  const rail = page.getByTestId("chat-rail");
  await expect(rail).toBeVisible();
  await rail.locator('[data-testid="chat-conversation"]').first().click();
  await expect(rail.getByTestId("chat-ask-board")).toBeVisible();
  await expect(rail.getByTestId("chat-ask-board")).toHaveText("Ask via board");
  await rail.getByTestId("chat-rail-close").click();
  await expect(rail).not.toBeVisible();

  const overflow = await page.evaluate(
    () => document.documentElement.scrollWidth - document.documentElement.clientWidth,
  );
  expect(overflow).toBeLessThanOrEqual(0);
});
