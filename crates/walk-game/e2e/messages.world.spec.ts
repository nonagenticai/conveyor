import { expect, test, type Page } from "@playwright/test";
import { t } from "./timeouts";
import { pinned, sealApi } from "./fixture";

// #3629: the shared player conversation modal over the existing `messages.*` contract. The
// suite drives the real wasm app through `window.__walkGame.ui()` (keyed nodes and text lines)
// with `/api/me`, the action manifest and every invocation answered from fixtures.

type Rect = [number, number, number, number];

type Ui = {
  frame: number;
  modal: string | null;
  texts: Record<string, string>;
  nodes: Record<string, Rect>;
  scrolls: Record<string, number>;
};

type State = {
  floor: number;
  avatar: [number, number];
  firstPerson: boolean;
  selected: string | null;
  sheetOpen: boolean;
  frame: number;
};

type ShellPlatform = {
  status: string;
  manifestCount: number;
  route?: { hash?: string };
};

declare global {
  interface Window {
    __walkGame: {
      state: () => State;
      ui: () => Ui;
      platform: () => ShellPlatform;
    };
  }
}

const T1 = "11111111-1111-4111-8111-111111111111";
const C1 = "22222222-2222-4222-8222-222222222222";
const P1 = "33333333-3333-4333-8333-333333333333";
const C2 = "44444444-4444-4444-8444-444444444444";
const N1 = "55555555-5555-4555-8555-555555555555";
const T2 = "66666666-6666-4666-8666-666666666666";

const SHELL_TENANT = {
  tenant_id: "a1",
  slug: "nonagentic",
  name: "Nonagentic",
  role: "member",
};
const SHELL_PRINCIPAL = { id: "p1", display_name: "Alice", subject: "dev:alice" };

async function openGame(page: Page): Promise<void> {
  await page.goto("/");
  await page.waitForFunction(() => {
    const game = window.__walkGame;
    return game !== undefined && game.ui !== undefined && game.ui().frame > 10;
  });
  const canvas = await page.locator("#walk-game-canvas").boundingBox();
  expect(canvas).not.toBeNull();
  await page.mouse.click(canvas!.x + canvas!.width / 2, canvas!.y + canvas!.height - 40);
  await page.waitForTimeout(300);
}

async function snapshot(page: Page): Promise<Ui> {
  return page.evaluate(() => window.__walkGame.ui());
}

async function waitNode(page: Page, key: string): Promise<void> {
  await page.waitForFunction(
    (key) => {
      const game = window.__walkGame;
      return game !== undefined && game.ui !== undefined && key in game.ui().nodes;
    },
    key,
    { timeout: t(20_000) },
  );
}

async function nodeRect(page: Page, key: string): Promise<Rect> {
  const rect = await page.evaluate((key) => {
    const game = window.__walkGame;
    return game ? (game.ui().nodes[key] ?? null) : null;
  }, key);
  expect(rect, `node ${key} is on screen`).not.toBeNull();
  return rect as Rect;
}

async function clickNode(page: Page, key: string): Promise<void> {
  let rect = await nodeRect(page, key);
  for (let attempt = 0; attempt < 8; attempt += 1) {
    await page.waitForTimeout(80);
    const next = await nodeRect(page, key);
    if (next.every((value, index) => value === rect[index])) break;
    rect = next;
  }
  const x = rect[0] + rect[2] / 2;
  const y = rect[1] + rect[3] / 2;
  const canvas = await page.locator("#walk-game-canvas").boundingBox();
  expect(canvas).not.toBeNull();
  if (x < 0 || x >= canvas!.width || y < 0 || y >= canvas!.height) {
    throw new Error(
      `refusing a click outside the canvas: node=${key} rect=${JSON.stringify(rect)} point=(${x},${y})`,
    );
  }
  await page.mouse.move(canvas!.x + x, canvas!.y + y);
  await page.waitForTimeout(120);
  await page.mouse.down();
  await page.waitForTimeout(80);
  await page.mouse.up();
  await page.waitForTimeout(120);
}

/** Scrolls the modal's scroll area until the keyed node sits inside the viewport. */
async function bringIntoView(page: Page, key: string): Promise<void> {
  for (let attempt = 0; attempt < 14; attempt += 1) {
    const rect = await nodeRect(page, key);
    const y = rect[1] + rect[3] / 2;
    if ((y >= 40 || pinned(key)) && y <= 690) return;
    await page.mouse.move(640, 400);
    await page.mouse.wheel(0, y > 690 ? 220 : -220);
    await page.waitForTimeout(260);
  }
  throw new Error(`cannot bring ${key} into view: ${JSON.stringify(await nodeRect(page, key))}`);
}

async function clickVisible(page: Page, key: string): Promise<void> {
  await bringIntoView(page, key);
  await clickNode(page, key);
}

async function typeVisible(page: Page, key: string, text: string): Promise<void> {
  await clickVisible(page, key);
  await page.keyboard.type(text);
}

async function shellSignedIn(page: Page): Promise<ShellPlatform> {
  const status = async () => page.evaluate(() => window.__walkGame.platform());
  if ((await status()).status !== "signed-in") {
    await clickNode(page, "platform.signin");
    await page.waitForFunction(
      () => {
        const bridge = (
          window as unknown as { __walkGame?: { platform?: () => ShellPlatform } }
        ).__walkGame?.platform?.();
        return bridge !== undefined && bridge.status === "signed-in" && bridge.manifestCount > 0;
      },
      undefined,
      { timeout: t(30_000) },
    );
  }
  return status();
}

type ActionCall = { action: string; input: Record<string, unknown> };
type Failure = { action: string; status: number; body: unknown };

type ThreadRow = {
  id: string;
  subject_kind: string;
  subject_id: string;
  position_id: string;
  status: string;
  meta: Record<string, unknown>;
  version: number;
  created_at: string;
  updated_at: string;
};

type NoteRow = {
  id: string;
  channel_kind: string;
  from_position_id: string;
  to_position_id: string;
  thread_id: string;
  intent: string;
  kind: string;
  body: string;
  meta: Record<string, unknown>;
  created_at: string;
};

/**
 * Signs a page into a mocked dev tenant whose `messages.*` actions answer from an in-memory
 * thread list and note log. Returns the recorded calls and a hook to make the next call of one
 * action answer with a refusal.
 */
async function messagesFixture(
  page: Page,
  options: { manifest?: string[] } = {},
): Promise<{ calls: ActionCall[]; failNext: (failure: Failure) => void }> {
  const calls: ActionCall[] = [];
  const manifest = options.manifest ?? [
    "messages.list",
    "messages.post",
    "messages.open_thread",
    "messages.resolve",
  ];
  const threads: ThreadRow[] = [
    {
      id: T1,
      subject_kind: "card",
      subject_id: C1,
      position_id: P1,
      status: "open",
      meta: {},
      version: 1,
      created_at: "2026-12-24T05:00:00Z",
      updated_at: "2026-12-24T05:00:00Z",
    },
  ];
  let notes: NoteRow[] = [
    {
      id: N1,
      channel_kind: "collaboration",
      from_position_id: P1,
      to_position_id: P1,
      thread_id: T1,
      intent: "ask",
      kind: "text",
      body: "Can we split the review?",
      meta: {},
      created_at: "2026-12-24T05:30:00Z",
    },
  ];
  let failure: Failure | null = null;
  await sealApi(page);
  await page.context().addCookies([
    { name: "conveyor_dev", value: "messages-fixture", url: "http://127.0.0.1:8977" },
  ]);
  await page.route("**/config.json", (route) =>
    route.fulfill({ json: { client_id: "conveyor-game", dev_auth: true, issuer: "" } }),
  );
  await page.route("**/__dev/login", (route) => route.fulfill({ json: { ok: true } }));
  await page.route("**/api/me", (route) =>
    route.fulfill({
      json: {
        principal: SHELL_PRINCIPAL,
        memberships: [SHELL_TENANT],
        active_tenant: SHELL_TENANT,
      },
    }),
  );
  await page.route("**/api/actions", (route) =>
    route.fulfill({
      json: {
        actions: manifest.map((name) => ({
          name,
          idempotent: true,
          effect: name === "messages.list" ? "read" : "write",
        })),
      },
    }),
  );
  await page.route("**/api/actions/*/invocations", async (route) => {
    const request = route.request();
    const action = new URL(request.url()).pathname.split("/")[3];
    const body = request.postDataJSON() as { input?: Record<string, unknown> } | null;
    const input = body?.input ?? {};
    calls.push({ action, input });
    if (failure && failure.action === action) {
      const answer = failure;
      failure = null;
      await route.fulfill({ status: answer.status, json: answer.body });
      return;
    }
    let output: unknown = { items: [] };
    if (action === "messages.list") {
      if (typeof input.thread_id === "string") {
        const threadId = input.thread_id;
        output = {
          threads: [],
          messages: notes.filter((note) => note.thread_id === threadId),
          next_cursor: null,
        };
      } else {
        output = { threads: [...threads], messages: [], next_cursor: null };
      }
    } else if (action === "messages.post") {
      const note: NoteRow = {
        id: "77777777-7777-4777-8777-777777777777",
        channel_kind: "collaboration",
        from_position_id: P1,
        to_position_id: String(input.to_position_id),
        thread_id: String(input.thread_id),
        intent: String(input.intent),
        kind: "text",
        body: String(input.body),
        meta: {},
        created_at: "2026-12-24T06:05:00Z",
      };
      notes = [...notes, note];
      output = note;
    } else if (action === "messages.open_thread") {
      const opened: ThreadRow = {
        id: T2,
        subject_kind: String(input.subject_kind),
        subject_id: String(input.subject_id),
        position_id: String(input.position_id),
        status: "open",
        meta: {},
        version: 1,
        created_at: "2026-12-24T06:06:00Z",
        updated_at: "2026-12-24T06:06:00Z",
      };
      threads.push(opened);
      output = opened;
    } else if (action === "messages.resolve") {
      const found = threads.find((thread) => thread.id === input.id);
      if (found) found.status = "resolved";
      output = found ?? {};
    }
    await route.fulfill({ json: { output } });
  });
  return {
    calls,
    failNext: (next) => {
      failure = next;
    },
  };
}

test("the Messages modal lists tenant conversations and shows a thread's notes only when granted", async ({
  page,
}) => {
  test.setTimeout(t(150_000));
  const fixture = await messagesFixture(page);
  await openGame(page);
  await shellSignedIn(page);
  await waitNode(page, "hud.messages");
  await clickNode(page, "hud.messages");
  await waitNode(page, "messages.thread.0");
  await expect.poll(async () => (await snapshot(page)).modal).toBe("messages");
  const listing = await snapshot(page);
  expect(listing.texts["messages.scope"]).toContain("nonagentic");
  expect(listing.texts["messages.thread.0"]).toContain("Card 22222222");
  expect(listing.texts["messages.thread.0"]).toContain("open");
  expect(listing.texts["messages.thread.0"]).toContain("thread 11111111");
  await clickNode(page, "messages.thread.open.0");
  await page.waitForFunction(
    () => {
      const ui = window.__walkGame?.ui();
      return ui !== undefined && (ui.texts["messages.note.0"] ?? "").includes("Can we split the review?");
    },
    undefined,
    { timeout: t(20_000) },
  );
  const thread = await snapshot(page);
  expect(thread.texts["messages.selected"]).toContain("Card 22222222");
  expect(thread.texts["messages.note.0"]).toContain("Seat 33333333");
  expect(thread.texts["messages.note.0"]).toContain("ask");
  expect(thread.texts["messages.note.meta.0"]).toBe("2026-12-24T05:30:00Z");
  expect(
    fixture.calls.some((call) => call.action === "messages.list" && call.input.thread_id === T1),
  ).toBe(true);
});

test("the HUD hides Messages without the grant while the colleague inbox stays reachable", async ({
  page,
}) => {
  test.setTimeout(t(150_000));
  await messagesFixture(page, { manifest: ["events.list"] });
  await openGame(page);
  await shellSignedIn(page);
  await waitNode(page, "hud.journal");
  await waitNode(page, "hud.inbox");
  const ui = await snapshot(page);
  expect(ui.nodes["hud.messages"]).toBeUndefined();
});

test("a player posts a note, opens a card thread and resolves a thread through messages actions", async ({
  page,
}) => {
  test.setTimeout(t(180_000));
  const fixture = await messagesFixture(page);
  await openGame(page);
  await shellSignedIn(page);
  await clickNode(page, "hud.messages");
  await waitNode(page, "messages.thread.open.0");
  await clickNode(page, "messages.thread.open.0");
  await waitNode(page, "messages.compose.body");
  await expect.poll(async () => (await snapshot(page)).texts["messages.note.0"] ?? "").toContain(
    "Can we split the review?",
  );

  // An empty body is refused before any request leaves the client.
  await clickVisible(page, "messages.post.inform");
  await expect
    .poll(async () => (await snapshot(page)).texts["messages.outcome"])
    .toBe("Write a message before posting.");
  expect(fixture.calls.some((call) => call.action === "messages.post")).toBe(false);

  // A server refusal is shown verbatim, field errors included.
  fixture.failNext({
    action: "messages.post",
    status: 422,
    body: {
      type: "action-invalid-input",
      title: "Unprocessable Entity",
      status: 422,
      detail: "the input does not match the action schema",
      request_id: "r1",
      instance: "/api/actions/messages.post/invocations",
      errors: [{ field: "body", code: "required", detail: "must not be empty" }],
    },
  });
  await typeVisible(page, "messages.compose.body", "Ready for review");
  await clickVisible(page, "messages.post.ask");
  await expect
    .poll(async () => (await snapshot(page)).texts["messages.outcome"] ?? "")
    .toContain("body: must not be empty");

  // The chosen intent rides the request with the selected thread and seat ids.
  await typeVisible(page, "messages.compose.body", "Ready for review");
  await clickVisible(page, "messages.post.ask");
  await expect
    .poll(async () => {
      const call = fixture.calls.find(
        (item) => item.action === "messages.post" && item.input.intent === "ask" && item.input.body === "Ready for review",
      );
      return call?.input.body;
    })
    .toBe("Ready for review");
  const posted = fixture.calls.find(
    (call) => call.action === "messages.post" && call.input.intent === "ask" && call.input.body === "Ready for review",
  );
  expect(posted?.input.thread_id).toBe(T1);
  expect(posted?.input.to_position_id).toBe(P1);
  await expect.poll(async () => (await snapshot(page)).texts["messages.outcome"]).toBe("Note posted.");
  await expect
    .poll(async () => (await snapshot(page)).texts["messages.note.1"] ?? "")
    .toContain("Ready for review");

  // Open a card thread from card and seat UUIDs.
  await typeVisible(page, "messages.new.card", C2);
  await typeVisible(page, "messages.new.position", P1);
  await clickVisible(page, "messages.new.open");
  await expect
    .poll(async () => {
      const call = fixture.calls.find((item) => item.action === "messages.open_thread");
      return call?.input.subject_id;
    })
    .toBe(C2);
  const opened = fixture.calls.find((call) => call.action === "messages.open_thread");
  expect(opened?.input.subject_kind).toBe("card");
  expect(opened?.input.position_id).toBe(P1);
  await expect.poll(async () => (await snapshot(page)).texts["messages.outcome"]).toBe("Thread opened.");
  await expect
    .poll(async () => (await snapshot(page)).texts["messages.selected"] ?? "")
    .toContain("Card 44444444");

  // Resolve the selected thread and see the resolved status in the refreshed list.
  await clickVisible(page, "messages.resolve");
  await expect
    .poll(async () => {
      const call = fixture.calls.find((item) => item.action === "messages.resolve");
      return call?.input.id;
    })
    .toBe(T2);
  await expect.poll(async () => (await snapshot(page)).texts["messages.outcome"]).toBe("Thread resolved.");
  await expect
    .poll(async () => (await snapshot(page)).texts["messages.closed"] ?? "")
    .toContain("resolved");
});

test("a second click while a note is being posted sends nothing and the note lands once", async ({
  page,
}) => {
  test.setTimeout(t(150_000));
  await messagesFixture(page);
  let sent = 0;
  let release = (): void => undefined;
  const held = new Promise<void>((resolve) => {
    release = resolve;
  });
  await page.route("**/api/actions/messages.post/invocations", async (route) => {
    sent += 1;
    await held;
    await route.fallback();
  });
  await openGame(page);
  await shellSignedIn(page);
  await clickNode(page, "hud.messages");
  await waitNode(page, "messages.thread.open.0");
  await clickNode(page, "messages.thread.open.0");
  await waitNode(page, "messages.compose.body");
  await expect
    .poll(async () => (await snapshot(page)).texts["messages.note.0"] ?? "")
    .toContain("Can we split the review?");

  await typeVisible(page, "messages.compose.body", "Ready for review");
  await clickVisible(page, "messages.post.ask");
  await expect.poll(() => sent).toBe(1);
  await clickVisible(page, "messages.post.ask");
  const clicked = (await snapshot(page)).frame;
  await page.waitForFunction((frame) => window.__walkGame.ui().frame > frame + 5, clicked);
  expect(sent).toBe(1);
  expect((await snapshot(page)).texts["messages.outcome"]).toBeUndefined();

  release();
  await expect.poll(async () => (await snapshot(page)).texts["messages.outcome"]).toBe("Note posted.");
  await expect
    .poll(async () => (await snapshot(page)).texts["messages.note.1"] ?? "")
    .toContain("Ready for review");
  expect((await snapshot(page)).texts["messages.note.2"]).toBeUndefined();
  expect(sent).toBe(1);

  // Once answered, the same note is a new request.
  await typeVisible(page, "messages.compose.body", "Ready for review");
  await clickVisible(page, "messages.post.ask");
  await expect.poll(() => sent).toBe(2);
});
