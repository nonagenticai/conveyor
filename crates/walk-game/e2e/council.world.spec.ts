import { expect, test, type Page } from "@playwright/test";
import { mockBackgroundReads } from "./fixtures";
import { visibleTop } from "./panel";
import { t } from "./timeouts";

// #3675: the Council view at the Executive council (`ceo`, floor 0) and Architecture Board
// (`board`, floor 1) stations. The suite drives the real wasm app through
// `window.__walkGame.ui()` with `/api/me`, the action manifest and every invocation answered
// from fixtures: the meeting detail (agenda, attendance seats, recorded positions), the
// governance decision records, the ladder decisions scoped to the meeting's card and the
// minutes scoped to the meeting id. The chair controls are shown only to the server's recorded
// chair seat, and an ungranted, non-chair or refused action shows its denied or verbatim
// refusal state.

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

/** Scrolls the panel until the keyed node sits inside the viewport. */
async function bringIntoView(page: Page, key: string): Promise<void> {
  for (let attempt = 0; attempt < 24; attempt += 1) {
    const shown = await snapshot(page);
    const rect = shown.nodes[key];
    expect(rect, `node ${key} is on screen`).toBeDefined();
    const y = rect[1] + rect[3] / 2;
    if (rect[1] >= visibleTop(shown, key, 0) && y >= 40 && y <= 690) return;
    await page.mouse.move(640, 400);
    await page.mouse.wheel(0, y > 690 ? 240 : -240);
    await page.waitForTimeout(240);
  }
  throw new Error(`cannot bring ${key} into view: ${JSON.stringify(await nodeRect(page, key))}`);
}

async function clickVisible(page: Page, key: string): Promise<void> {
  await bringIntoView(page, key);
  await clickNode(page, key);
}

async function text(page: Page, key: string, expected: string): Promise<void> {
  await waitNode(page, key);
  await expect.poll(async () => (await snapshot(page)).texts[key]).toBe(expected);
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

const ALL_COUNCIL = [
  "meetings.get",
  "meetings.list",
  "meetings.type_list",
  "decisions.list",
  "ladder.list",
  "governed_assets.list",
  "meetings.minutes_publish",
  "meetings.close",
];

const MEETING = {
  id: "m1",
  card_id: "c1",
  card_name: "Quarterly portfolio council",
  meeting_type: "executive_council",
  meeting_type_name: "Executive council",
  meeting_type_version: 1,
  decision_rule: "majority",
  status: "live",
  convener_kind: "app_user",
  convener_id: SHELL_PRINCIPAL.id,
  version: 1,
};

/**
 * Signs a page into a mocked dev tenant whose council reads answer from fixtures: one live
 * meeting with two agenda items, two seats (the principal's `seat` option and an agent) and one
 * recorded position, one governance decision record, two ladder decisions (one on the meeting's
 * card, one on another card) and two minutes records (one for this meeting, one for another).
 */
async function councilFixture(
  page: Page,
  options: { manifest?: string[]; seat?: string | null } = {},
): Promise<{ calls: ActionCall[]; failNext: (failure: Failure) => void }> {
  const calls: ActionCall[] = [];
  const manifest = options.manifest ?? ALL_COUNCIL;
  const seat = options.seat === undefined ? "chair" : options.seat;
  let failure: Failure | null = null;
  const attendance = [
    ...(seat === null
      ? []
      : [
          {
            id: "att1",
            meeting_id: MEETING.id,
            participant_kind: "app_user",
            participant_id: SHELL_PRINCIPAL.id,
            seat,
            invitation_state: "accepted",
            response_state: "accepted",
            version: 1,
          },
        ]),
    {
      id: "att2",
      meeting_id: MEETING.id,
      participant_kind: "job_binding",
      participant_id: "binding123456",
      seat: "member",
      invitation_state: "invited",
      response_state: "pending",
      version: 1,
    },
  ];
  const agenda = [
    {
      id: "item1",
      meeting_id: MEETING.id,
      sequence: 1,
      resolved_kind: "card",
      resolved_id: "c2",
      outcome: null,
      version: 1,
    },
    {
      id: "item2",
      meeting_id: MEETING.id,
      sequence: 2,
      resolved_kind: "approval",
      resolved_id: "a1",
      outcome: "commitment",
      version: 1,
    },
  ];
  const positions = [
    {
      id: "pos1",
      meeting_id: MEETING.id,
      agenda_item_id: "item1",
      participant_kind: "app_user",
      participant_id: "p2",
      stance: "approve",
      rationale: "The evidence is complete.",
      recorded_at: "2026-12-20T10:00:00Z",
      version: 1,
    },
  ];
  await page.context().addCookies([
    { name: "conveyor_dev", value: "council-fixture", url: "http://127.0.0.1:8977" },
  ]);
  await mockBackgroundReads(page);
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
      json: { actions: manifest.map((name) => ({ name, idempotent: true })) },
    }),
  );
  // The card screen reads its record with a plain GET (data/screens.json); the body is the
  // route's `CardView` (crates/actions/src/board/views.rs). Unanswered, the read reaches the real
  // server, whose 401 ends the session.
  await page.route(`**/api/cards/${MEETING.card_id}`, (route) => {
    if (route.request().method() !== "GET") return route.fallback();
    return route.fulfill({
      json: {
        card: {
          id: MEETING.card_id,
          board_id: "b1",
          list_id: "l1",
          name: MEETING.card_name,
          card_type_code: "task",
          version: 1,
        },
        labels: [],
        comments: [],
        task_lists: [],
        custom_field_values: [],
      },
    });
  });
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
    if (action === "meetings.get") {
      output = {
        meeting: MEETING,
        meeting_type: {
          id: "mt1",
          key: "executive_council",
          name: "Executive council",
          purpose: "Decide the portfolio direction.",
          quorum: 1,
          decision_rule: "majority",
          status: "active",
          version: 1,
        },
        agenda,
        attendance,
        positions,
        instruments: {},
      };
    } else if (action === "meetings.list") {
      output = { items: [MEETING], next_cursor: null };
    } else if (action === "meetings.type_list") {
      output = { items: [], next_cursor: null };
    } else if (action === "decisions.list") {
      output = {
        items: [
          {
            id: "d1",
            kind: "adr",
            key: "ADR-001",
            title: "Adopt the event spine",
            status: "approved",
            version: 1,
          },
        ],
        next_cursor: null,
      };
    } else if (action === "ladder.list") {
      output = {
        items: [
          {
            id: "ld1",
            kind: "portfolio_review",
            rung: "human",
            card_id: "c1",
            question: "Approve the Q4 portfolio?",
            answer: "accepted",
            outcome: "accepted",
          },
          {
            id: "ld2",
            kind: "delivery_review",
            rung: "rule",
            card_id: "c9",
            question: "Another card's decision",
            answer: "refused",
            outcome: "refused",
          },
        ],
        next_cursor: null,
      };
    } else if (action === "governed_assets.list") {
      expect(input.kind).toBe("minutes");
      output = {
        items: [
          {
            id: "min1",
            kind: "minutes",
            key: "minutes-m1",
            title: "Q4 council minutes",
            status: "approved",
            meta: { meeting_id: "m1", approval_id: "ap1" },
            updated_at: "2026-12-20T10:00:00Z",
          },
          {
            id: "min2",
            kind: "minutes",
            key: "minutes-m9",
            title: "Other meeting minutes",
            status: "approved",
            meta: { meeting_id: "m9" },
            updated_at: "2026-12-19T10:00:00Z",
          },
        ],
        next_cursor: null,
      };
    } else if (action === "meetings.close") {
      output = { ...MEETING, status: "closed" };
    } else if (action === "meetings.minutes_publish") {
      output = { asset_id: "min1", status: "approved", title: String(input.title) };
    } else if (action === "actions.describe") {
      output = {
        approval: { gated: false, target: null },
        confirm: "none",
        effect: "write",
        idempotent: false,
        input: { type: "object", properties: {} },
      };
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

async function openHash(page: Page, hash: string): Promise<void> {
  await page.evaluate((hash) => {
    window.location.hash = hash;
  }, hash);
}

test("the council shows the agenda, seats, decisions and minutes and distinguishes the chair from a participant", async ({
  page,
}) => {
  test.setTimeout(t(240_000));
  const fixture = await councilFixture(page);
  await openGame(page);
  await shellSignedIn(page);
  // The governance decision read is refused; the granted sections still render and the
  // refusal is shown verbatim.
  fixture.failNext({
    action: "decisions.list",
    status: 403,
    body: {
      type: "forbidden",
      title: "Forbidden",
      status: 403,
      detail: "decision records refused for this role",
      request_id: "r1",
    },
  });
  await openHash(page, "#/floor/3/dest/meetings/m1");
  await text(page, "council.heading", "Council");
  await text(page, "council.meeting", "Executive council - Quarterly portfolio council - live");
  await text(page, "council.rule", "Decision rule - majority");
  await text(page, "council.your_seat", "Your seat - chair - accepted");
  await text(page, "council.your_role", "You chair this council.");
  await text(page, "council.agenda.0", "1 - card c2 - open");
  await text(page, "council.agenda.1", "2 - approval a1 - commitment");
  await text(page, "council.seats.0", "chair - Player p1 - accepted - accepted");
  await text(page, "council.seats.1", "member - Agent binding1 - invited - pending");
  await text(
    page,
    "council.positions.0",
    "item 1 - approve - Player p2 - The evidence is complete.",
  );
  await expect
    .poll(async () => (await snapshot(page)).texts["council.decision.problem"] ?? "")
    .toContain("decision records refused for this role");
  expect((await snapshot(page)).nodes["council.decision.0"]).toBeUndefined();
  // The ladder decisions and minutes are scoped to this meeting's card and meeting id.
  await text(page, "council.ladder.0", "human: Approve the Q4 portfolio? - accepted - accepted");
  expect((await snapshot(page)).nodes["council.ladder.1"]).toBeUndefined();
  await text(page, "council.minute.0", "Q4 council minutes - approved - meeting m1");
  expect((await snapshot(page)).nodes["council.minute.1"]).toBeUndefined();
  // The record link opens the meeting's card.
  await waitNode(page, "council.card");
  await waitNode(page, "council.decisions");
  await clickVisible(page, "council.card");
  await expect
    .poll(async () => (await snapshot(page)).texts["dest.title"])
    .toBe("Card");
  // The record itself arrives, not only the screen's title.
  await text(page, "dest.read.0.table.row.0.cell.0", MEETING.card_name);
  expect(callsFor(fixture.calls, "decisions.list").length).toBeGreaterThan(0);

  // Back on the meeting room, the chair holds both chair controls.
  await openHash(page, "#/floor/3/dest/meetings/m1");
  await waitNode(page, "council.chair.close");
  await waitNode(page, "council.chair.minutes");
  // The chair also sees the existing chair-only controls: the meeting room's driving minutes
  // and close buttons and the generic meetings.close action.
  await waitNode(page, "dest.action.meetings-close");
  await waitNode(page, "dest.meeting.drive.minutes");
  await waitNode(page, "dest.meeting.drive.close-meeting");
  // A server refusal of the chair's close is shown verbatim.
  fixture.failNext({
    action: "meetings.close",
    status: 409,
    body: {
      type: "conflict",
      title: "Conflict",
      status: 409,
      detail: "only the convener may close this meeting",
      request_id: "r2",
    },
  });
  await clickVisible(page, "council.chair.close");
  await expect
    .poll(async () => (await snapshot(page)).texts["council.chair.outcome"] ?? "")
    .toContain("only the convener may close this meeting");
  expect(callsFor(fixture.calls, "meetings.close")).toContainEqual({
    action: "meetings.close",
    input: { meeting_id: "m1" },
  });

  // The chair publishes the minutes through the council form.
  await clickVisible(page, "council.chair.minutes");
  await waitNode(page, "dest.council.minutes.approval_id");
  await clickVisible(page, "dest.council.minutes.approval_id");
  await page.keyboard.type("ap1");
  await clickVisible(page, "dest.council.minutes.title");
  await page.keyboard.type("Q4 council minutes");
  await clickVisible(page, "dest.council.minutes.submit");
  await expect
    .poll(async () => (await snapshot(page)).texts["council.chair.outcome"] ?? "")
    .toBe("Minutes published.");
  expect(callsFor(fixture.calls, "meetings.minutes_publish")).toContainEqual({
    action: "meetings.minutes_publish",
    input: { meeting_id: "m1", approval_id: "ap1", title: "Q4 council minutes" },
  });
});

function callsFor(calls: ActionCall[], action: string): ActionCall[] {
  return calls.filter((call) => call.action === action);
}

test("the Executive council and Architecture Board stations open the scoped Council view", async ({
  page,
}) => {
  test.setTimeout(t(240_000));
  await councilFixture(page);
  await openGame(page);
  await shellSignedIn(page);
  await openHash(page, "#/floor/0/room/ceo");
  await waitNode(page, "world.council");
  await expect
    .poll(async () => (await snapshot(page)).texts["world.council.note"] ?? "")
    .toContain("Council - agenda, seats, decisions and minutes");
  await clickVisible(page, "world.council");
  await expect
    .poll(async () => (await snapshot(page)).texts["dest.title"])
    .toBe("Meetings");
  await text(page, "council.heading", "Council");
  await text(page, "council.current", "Current council - Quarterly portfolio council - live");
  await text(page, "council.decision.0", "ADR-001: Adopt the event spine - adr - approved");
  await text(page, "council.ladder.0", "human: Approve the Q4 portfolio? - accepted - accepted");
  await text(page, "council.minute.0", "Q4 council minutes - approved - meeting m1");
  await clickVisible(page, "council.open");
  await expect
    .poll(async () => (await snapshot(page)).texts["dest.title"])
    .toBe("Meeting");
  await text(page, "council.meeting", "Executive council - Quarterly portfolio council - live");
  await text(page, "council.agenda.0", "1 - card c2 - open");

  // The Architecture Board station opens the same Council destination.
  await openHash(page, "#/floor/1/room/board");
  await waitNode(page, "world.council");
  await clickVisible(page, "world.council");
  await expect
    .poll(async () => (await snapshot(page)).texts["dest.title"])
    .toBe("Meetings");
  await text(page, "council.current", "Current council - Quarterly portfolio council - live");
});

test("the Council view hides chair controls from a participant and shows denied reads honestly", async ({
  page,
}) => {
  test.setTimeout(t(240_000));
  // A member seat never receives the chair controls, even with both actions granted.
  await councilFixture(page, { seat: "member" });
  await openGame(page);
  await shellSignedIn(page);
  await openHash(page, "#/floor/3/dest/meetings/m1");
  await text(page, "council.your_seat", "Your seat - member - accepted");
  await text(page, "council.your_role", "You sit as member.");
  await text(page, "council.agenda.0", "1 - card c2 - open");
  await expect
    .poll(async () => (await snapshot(page)).texts["council.chair.not_chair"] ?? "")
    .toContain("Chair controls belong to the chair seat; your seat is member.");
  // No chair-only control of any key renders for a member seat with both actions granted:
  // not the Council panel's chair controls, not the meeting room's driving minutes/close, and
  // not the generic meetings.close action.
  const participant = await snapshot(page);
  for (const key of [
    "council.chair.close",
    "council.chair.minutes",
    "dest.action.meetings-close",
    "dest.meeting.drive.minutes",
    "dest.meeting.drive.close-meeting",
  ]) {
    expect(participant.nodes[key], `${key} is hidden from a member seat`).toBeUndefined();
  }
  // The seat's own attendance line still renders.
  expect(participant.texts["dest.meeting.self"] ?? "").toContain("member");
});

test("the Council view shows ungranted reads and chair actions denied", async ({ page }) => {
  test.setTimeout(t(240_000));
  await councilFixture(page, { manifest: ["meetings.get"] });
  await openGame(page);
  await shellSignedIn(page);
  await openHash(page, "#/floor/3/dest/meetings/m1");
  await text(page, "council.heading", "Council");
  await text(page, "council.your_seat", "Your seat - chair - accepted");
  await text(page, "council.agenda.0", "1 - card c2 - open");
  await text(page, "council.seats.0", "chair - Player p1 - accepted - accepted");
  await text(page, "council.chair.denied", "Not granted for this role.");
  for (const key of ["council.decision.denied", "council.ladder.denied", "council.minute.denied"]) {
    await text(page, key, "Not granted for this role.");
  }
  const ui = await snapshot(page);
  expect(ui.nodes["council.chair.close"]).toBeUndefined();
  expect(ui.nodes["council.chair.minutes"]).toBeUndefined();
  expect(ui.nodes["council.decision.0"]).toBeUndefined();
  expect(ui.nodes["council.ladder.0"]).toBeUndefined();
  expect(ui.nodes["council.minute.0"]).toBeUndefined();
});

test("the chair sees a per-action denial when only one chair grant is present", async ({
  page,
}) => {
  test.setTimeout(t(240_000));
  await councilFixture(page, { manifest: ["meetings.get", "meetings.minutes_publish"] });
  await openGame(page);
  await shellSignedIn(page);
  await openHash(page, "#/floor/3/dest/meetings/m1");
  await text(page, "council.your_role", "You chair this council.");
  await waitNode(page, "council.chair.minutes");
  await text(page, "council.chair.close.denied", "Not granted for this role.");
  const ui = await snapshot(page);
  expect(ui.nodes["council.chair.close"]).toBeUndefined();
  expect(ui.nodes["council.chair.denied"]).toBeUndefined();
  expect(ui.texts["council.chair.minutes.denied"]).toBeUndefined();
  // The existing meeting-room minutes control is chair-gated and granted; the generic
  // meetings.close action is ungranted and stays hidden.
  await waitNode(page, "dest.meeting.drive.minutes");
  expect(ui.nodes["dest.action.meetings-close"]).toBeUndefined();
});

test("the Council sections render when the meeting detail is denied and an aux read is refused", async ({
  page,
}) => {
  test.setTimeout(t(240_000));
  const fixture = await councilFixture(page, {
    manifest: ["decisions.list", "ladder.list", "governed_assets.list"],
  });
  fixture.failNext({
    action: "ladder.list",
    status: 403,
    body: {
      type: "forbidden",
      title: "Forbidden",
      status: 403,
      detail: "ladder read refused for this role",
      request_id: "r3",
    },
  });
  await openGame(page);
  await shellSignedIn(page);
  await openHash(page, "#/floor/3/dest/meetings/m1");
  await text(page, "council.meeting.denied", "Not granted for this role.");
  // The granted decision and minute sections still render; the refused ladder read is shown
  // verbatim and never fabricates a row.
  await text(page, "council.decision.0", "ADR-001: Adopt the event spine - adr - approved");
  await text(page, "council.minute.0", "Q4 council minutes - approved - meeting m1");
  await expect
    .poll(async () => (await snapshot(page)).texts["council.ladder.problem"] ?? "")
    .toContain("ladder read refused for this role");
  expect((await snapshot(page)).nodes["council.ladder.0"]).toBeUndefined();
});

test("the Council sections render when the meeting detail is refused", async ({ page }) => {
  test.setTimeout(t(240_000));
  const fixture = await councilFixture(page);
  fixture.failNext({
    action: "meetings.get",
    status: 403,
    body: {
      type: "forbidden",
      title: "Forbidden",
      status: 403,
      detail: "meeting detail refused for this role",
      request_id: "r4",
    },
  });
  await openGame(page);
  await shellSignedIn(page);
  await openHash(page, "#/floor/3/dest/meetings/m1");
  await expect
    .poll(async () => (await snapshot(page)).texts["council.meeting.problem"] ?? "")
    .toContain("meeting detail refused for this role");
  await text(page, "council.decision.0", "ADR-001: Adopt the event spine - adr - approved");
  await text(page, "council.ladder.0", "human: Approve the Q4 portfolio? - accepted - accepted");
  await text(page, "council.ladder.1", "rule: Another card's decision - refused - refused");
  await text(page, "council.minute.0", "Q4 council minutes - approved - meeting m1");
  expect((await snapshot(page)).nodes["council.minute.1"]).toBeUndefined();
});
