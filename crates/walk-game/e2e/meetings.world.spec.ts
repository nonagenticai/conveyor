import { expect, test, type Page } from "@playwright/test";
import { mockBackgroundReads } from "./fixtures";
import { visibleTop } from "./panel";
import { t } from "./timeouts";

const tenant = { tenant_id: "a1", slug: "meeting-test", name: "Meeting test", role: "member" };
const principal = { id: "p1", display_name: "Player", subject: "dev:player" };
const meeting = {
  id: "m1", card_id: "c1", card_name: "Delivery review", meeting_type_name: "Forum", status: "live",
};
const meetingPath = "/#/floor/3/dest/meetings";
const reads = [
  "meetings.type_list", "meetings.list", "meetings.get", "job_catalogue.list",
  "job_bindings.list", "positions.list", "messages.list",
];
const writes = [
  "meetings.respond", "meetings.invite", "messages.open_thread", "messages.post",
  "meetings.agenda_add", "meetings.position", "meetings.defer", "meetings.close_item",
  "meetings.minutes_publish", "messages.resolve", "meetings.close",
  "approvals.request", "meetings.schedule",
];

type Rect = [number, number, number, number];
type ActionInput = Record<string, unknown>;
type Ui = {
  nodes: Record<string, Rect>;
  texts: Record<string, string>;
  values: Record<string, string>;
  modal: string | null;
};
type Game = { ui: () => Ui };

// The wasm boots and streams its models before the first published frame; clicking or reading
// text before that races a cold load and the 15 s poll expires on an empty node map. Mirror the
// passing navigation spec: wait for a published frame, then focus the canvas.
async function ready(page: Page) {
  await page.waitForFunction(() => {
    const game = (window as unknown as {__walkGame?: {state?: () => {frame?: number}}}).__walkGame;
    return (game?.state?.().frame ?? 0) > 10;
  });
  await page.locator("#walk-game-canvas").focus();
}

// The meeting room reads (meetings.list/get, positions.list, messages.list) fire only with a
// session; sign in through the panel's own button (the dev cookie, then the reload) exactly
// like board.spec.ts::signedIn. Tolerates the reload gap and an already-signed-in boot.
async function signIn(page: Page) {
  await ready(page);
  // The boot can still be reading the session at the first frames. Wait for its answer: a fixture
  // that is already signed in never draws the sign-in button.
  await page.waitForFunction(() => {
    const status = (window as unknown as {__walkGame?: {platform?: () => {status: string}}}).__walkGame?.platform?.().status;
    return status !== undefined && status !== "booting";
  }, undefined, { timeout: t(30_000) });
  const status = await page.evaluate(
    () => (window as unknown as {__walkGame?: {platform?: () => {status: string; manifestCount: number}}})
      .__walkGame?.platform?.().status ?? "signed-out",
  );
  if (status === "signed-in") return;
  await click(page, "platform.signin");
  await page.waitForFunction(
    () => {
      const bridge = (window as unknown as {__walkGame?: {platform?: () => {status: string; manifestCount: number}}}).__walkGame?.platform?.();
      return bridge !== undefined && bridge.status === "signed-in" && bridge.manifestCount > 0;
    },
    undefined,
    { timeout: t(30_000) },
  );
}

function ui(page: Page): Promise<Ui> {
  return page.evaluate(() => (window as unknown as {__walkGame?: Game }).__walkGame?.ui()
    ?? { nodes: {}, texts: {}, values: {}, modal: null });
}

async function click(page: Page, key: string) {
  await expect.poll(async () => (await ui(page)).nodes[key]).toBeDefined();
  const canvas = (await page.locator("#walk-game-canvas").boundingBox())!;
  for (let attempt = 0; attempt < 14; attempt += 1) {
    const shown = await ui(page);
    const [x, y, width, height] = shown.nodes[key];
    const top = visibleTop(shown, key, 64);
    if (y >= top && y + height <= canvas.height - 18) {
      await page.mouse.move(canvas.x + x + width / 2, canvas.y + y + height / 2);
      await page.waitForTimeout(120);
      await page.mouse.down();
      await page.waitForTimeout(120);
      await page.mouse.up();
      return;
    }
    await page.mouse.move(canvas.x + 45, canvas.y + canvas.height / 2);
    await page.mouse.wheel(0, y < top ? -300 : 300);
    await page.waitForTimeout(120);
  }
  throw new Error(`Meeting control is outside the visible panel: ${key}`);
}

async function text(page: Page, key: string, value: string) {
  await expect.poll(async () => (await ui(page)).texts[key]).toContain(value);
}

async function fixture(page: Page, { mayWrite = true, ownSeat = true, seat = "chair", openThread = false, board = false } = {}) {
  await page.context().addCookies([{
    name: "conveyor_dev", value: "meeting-contract-fixture", url: "http://127.0.0.1:8977",
  }]);
  await mockBackgroundReads(page);
  if (board) {
    // The board screen reads through REST (screens.json declares the two GETs), so the fixture
    // answers them: one lane, no cards — a lane whose action list names `meetings.schedule`.
    await page.route(/\/api\/boards\/b1$/, (route) => //
      route.fulfill({
        json: { lists: [{ list: { id: "list1", name: "Intake", kind: "intake", version: 3 } }] },
      }));
    await page.route(/\/api\/boards\/b1\/cards/, (route) => //
      route.fulfill({ json: { items: [] } }));
  }
  await page.route("**/config.json", route => // The wire shape platform.js reads: client_id / dev_auth / issuer (snake_case).
  // A camelCase devAuth here reads as false and the sign-in click falls through
  // to the OIDC branch with an empty client id — a 404 the specs cannot recover from.
  route.fulfill({ json: { client_id: "conveyor-game", dev_auth: true, issuer: "" } }));
  await page.route("**/api/me", route => route.fulfill({
    json: { principal, memberships: [tenant], active_tenant: tenant },
  }));
  await page.route("**/api/actions", route => route.fulfill({
    json: { actions: [
      ...reads.map(name => ({ name, idempotent: true })),
      ...(mayWrite ? writes.map(name => ({ name, idempotent: false })) : []),
    ] },
  }));
  const calls: { action: string; input: ActionInput }[] = [];
  const attendance = ownSeat ? [{
    participant_id: principal.id, participant_kind: "app_user",
    seat, response_state: "pending", invitation_state: "invited",
  }] : [];
  const agenda: ActionInput[] = [
    { id: "item1", sequence: 1, resolved_kind: "card", resolved_id: "c2", outcome: null },
  ];
  // Seeded only when a scenario needs an open thread to resolve; the other specs start with
  // none, so their thread list stays empty exactly as before.
  const threads: ActionInput[] = openThread
    ? [{ id: "thread1", subject_kind: "card", subject_id: meeting.card_id, position_id: "pos1", status: "open" }]
    : [];
  const notes: ActionInput[] = [];
  const positions: ActionInput[] = [];
  await page.route("**/api/actions/*/invocations", async route => {
    const request = route.request();
    const action = new URL(request.url()).pathname.split("/")[3];
    const input = request.postDataJSON().input as ActionInput;
    expect(request.headers()["x-active-tenant"]).toBe(tenant.tenant_id);
    if (writes.includes(action)) {
      expect(mayWrite).toBe(true);
      expect(request.headers()["idempotency-key"]).toBeTruthy();
      calls.push({ action, input });
    }
    const send = (output: unknown) => route.fulfill({ json: { output } });
    switch (action) {
      case "meetings.type_list": return send({ items: [] });
      case "meetings.list": return send({ items: [meeting] });
      case "meetings.get": return send({ meeting, agenda, attendance });
      case "meetings.respond": {
        expect(input).toEqual({ meeting_id: meeting.id, response: input.response });
        const seat = attendance.find(seat => seat.participant_id === principal.id)!;
        seat.response_state = String(input.response);
        seat.invitation_state = seat.response_state;
        return send(seat);
      }
      case "job_catalogue.list": return send({ items: [{ id: "job1", title: "Delivery agent" }] });
      case "job_bindings.list":
        expect(input).toEqual({ job_id: "job1" });
        return send([
          { id: "binding1", job_id: "job1", executor_kind: "internal_agent", status: "active" },
          { id: "binding2", job_id: "job1", executor_kind: "internal_agent", status: "retired" },
          { id: "binding3", job_id: "job1", executor_kind: "procedure", status: "active" },
        ]);
      case "meetings.invite": {
        const seat = { participant_id: String(input.participant_id), participant_kind: "job_binding",
          seat: String(input.seat), response_state: "pending", invitation_state: "invited" };
        attendance.push(seat);
        return send(seat);
      }
      case "positions.list":
        return send([{ id: "pos1", binding_id: "binding1", title: "Delivery agent" }]);
      case "messages.list":
        if (input.thread_id) return send({ threads: [], messages: notes });
        // The board screen reads its collaboration threads itself (data/screens.json); every
        // other list read is the room's.
        if (board) {
          expect(input).toEqual({ limit: 50 });
          return send({ threads: [], messages: [] });
        }
        // The room asks for closed threads too, so the server keeps a resolved thread in the
        // answer, with its new status. The room has to tell it from an open one.
        expect(input).toEqual({ subject_kind: "card", subject_id: meeting.card_id, include_closed: true });
        return send({ threads, messages: [] });
      case "messages.open_thread": {
        const thread = { ...input, id: "thread1", status: "open" };
        threads.push(thread);
        return send(thread);
      }
      case "messages.post": {
        const note = { ...input, id: "note1", sender_id: principal.id };
        notes.push(note);
        return send(note);
      }
      case "meetings.agenda_add": {
        const item = {
          id: `item${agenda.length + 1}`, meeting_id: meeting.id, sequence: agenda.length + 1,
          resolved_kind: String(input.resolved_kind), resolved_id: String(input.resolved_id), outcome: null,
        };
        agenda.push(item);
        return send(item);
      }
      case "meetings.position": {
        const record = {
          ...input, id: "posrec1", participant_kind: "app_user",
          participant_id: principal.id, surface: "web",
        };
        positions.push(record);
        return send(record);
      }
      case "meetings.defer": {
        const item = agenda.find(row => row.id === input.agenda_item_id)!;
        item.outcome = "deferred";
        item.defer_reason = String(input.reason);
        return send(item);
      }
      case "meetings.close_item": {
        const item = agenda.find(row => row.id === input.agenda_item_id)!;
        item.outcome = input.outcome ? String(input.outcome) : "decision";
        return send({ item, approval_status: null, decisions_written: 0, counted_positions: 0, quorum: 1 });
      }
      case "meetings.minutes_publish": {
        return send({ asset_id: "asset1", status: "approved", title: String(input.title) });
      }
      case "messages.resolve": {
        const thread = threads.find(row => row.id === input.id)!;
        thread.status = "resolved";
        return send(thread);
      }
      case "meetings.close": {
        // Deliberately does not mutate `meeting`: that object is module state shared by every
        // test in this file, and closing it here would leave later tests reading a closed meeting.
        return send({ ...meeting });
      }
      case "actions.describe": {
        // The board sheet builds its form from the server's own schema (describe is an
        // idempotent read, so it carries no idempotency key). The fixture mirrors the live
        // `meetings.schedule` describe of 2026-12-09 minus `$defs`: the nested `policy` is a
        // governance surface the lane convene does not use, and it falls to the JSON widget
        // unresolvable-but-harmless when `$defs` is absent.
        expect(String(input.name)).toBe("meetings.schedule");
        return send({
          approval: { gated: false, target: null },
          confirm: "none",
          effect: "write",
          idempotent: false,
          input: {
            type: "object",
            properties: {
              title: { type: "string" },
              list_id: { type: "string", format: "uuid" },
              board_id: { type: ["string", "null"], format: "uuid" },
              meeting_type_key: { type: "string" },
              convener_kind: { type: "string" },
              convener_id: { type: "string", format: "uuid" },
              description: { type: ["string", "null"] },
              policy: { $ref: "#/$defs/PolicyIn" },
              cadence_slot: { type: ["string", "null"], format: "uuid" },
            },
            required: ["title", "list_id", "meeting_type_key", "convener_kind", "convener_id"],
          },
        });
      }
      case "approvals.request": {
        // The exact four-key body: gate and kind name the decision, the meeting's card is the
        // parent, and the typed question is the description. The server names the requester
        // from the session — the client sends no identity.
        expect(input).toEqual({
          gate: "minutes", kind: "meeting_minutes", card_id: meeting.card_id,
          description: input.description,
        });
        expect(String(input.description)).not.toBe("");
        return send({ id: "ap1", status: "pending", required_decisions: 1 });
      }
      case "meetings.schedule": {
        // The lane's own id is the meeting's list; the player's identity and the seeded
        // meeting type are filled by the game — the input names no typed identifier.
        expect(input).toEqual({
          id: "list1",
          list_id: "list1",
          convener_kind: "app_user",
          convener_id: principal.id,
          meeting_type_key: "decision_review",
          title: String(input.title),
        });
        expect(String(input.title)).not.toBe("");
        return send({ id: "mtg1", status: "scheduled", title: String(input.title) });
      }
      default: return route.fulfill({ status: 404, json: { detail: `Unexpected action ${action}` } });
    }
  });
  return calls;
}

test("the meeting room joins the current seat, invites an active binding, and posts a card note", async ({ page }) => {
  test.setTimeout(t(100_000));
  const calls = await fixture(page);
  await page.goto(meetingPath);
  await signIn(page);
  await click(page, "dest.meeting.open.m1");
  await expect(page).toHaveURL(/#\/floor\/3\/dest\/meetings\/m1$/);
  await text(page, "dest.meeting.self", "pending");
  await click(page, "dest.meeting.join");
  await text(page, "dest.meeting.self", "accepted");
  await click(page, "dest.meeting.decline");
  await text(page, "dest.meeting.self", "declined");
  await click(page, "dest.meeting.join");
  await text(page, "dest.meeting.self", "accepted");
  await click(page, "dest.meeting.invite");
  await click(page, "dest.meeting.job.job1");
  await expect.poll(async () => (await ui(page)).nodes["dest.meeting.binding.binding1"]).toBeDefined();
  expect((await ui(page)).nodes["dest.meeting.binding.binding2"]).toBeUndefined();
  expect((await ui(page)).nodes["dest.meeting.binding.binding3"]).toBeUndefined();
  await click(page, "dest.meeting.binding.binding1");
  await click(page, "dest.meeting.invite.member");
  await text(page, "dest.meeting.seat.binding1", "member");
  await click(page, "dest.meeting.threads.new");
  await click(page, "dest.meeting.thread.new.pos1");
  await click(page, "dest.meeting.note.intent.option.1");
  await click(page, "dest.meeting.note.body");
  await page.keyboard.type("Can you review the delivery plan?");
  await click(page, "dest.meeting.note.submit");
  await text(page, "dest.meeting.message.note1", "Can you review the delivery plan?");
  expect(calls).toEqual([
    { action: "meetings.respond", input: { meeting_id: "m1", response: "accepted" } },
    { action: "meetings.respond", input: { meeting_id: "m1", response: "declined" } },
    { action: "meetings.respond", input: { meeting_id: "m1", response: "accepted" } },
    { action: "meetings.invite", input: { meeting_id: "m1", participant_kind: "job_binding", participant_id: "binding1", seat: "member" } },
    { action: "messages.open_thread", input: { subject_kind: "card", subject_id: "c1", position_id: "pos1" } },
    { action: "messages.post", input: { thread_id: "thread1", to_position_id: "pos1", intent: "ask", body: "Can you review the delivery plan?" } },
  ]);
  await page.reload();
  await signIn(page);
  await text(page, "dest.meeting.self", "accepted");
  await click(page, "dest.meeting.thread.thread1");
  await text(page, "dest.meeting.message.note1", "Can you review the delivery plan?");
});

test("meeting detail hides writes outside the manifest", async ({ page }) => {
  const calls = await fixture(page, { mayWrite: false });
  await page.goto(`${meetingPath}/m1`);
  await signIn(page);
  await text(page, "dest.meeting.self", "pending");
  const nodes = (await ui(page)).nodes;
  for (const key of ["join", "decline", "invite", "threads.new", "note"]) {
    expect(nodes[`dest.meeting.${key}`]).toBeUndefined();
  }
  expect(calls).toEqual([]);
});

test("a seated non-chair sees no chair-only control even with the grants", async ({ page }) => {
  const calls = await fixture(page, { seat: "observer" });
  await page.goto(`${meetingPath}/m1`);
  await signIn(page);
  await text(page, "dest.meeting.self", "observer");
  // The observer seat still drives the non-chair items (the agenda), but the chair-only
  // minutes publication and close controls are absent — and so is the generic meetings.close
  // action — even though the manifest grants both actions.
  await expect
    .poll(async () => (await ui(page)).nodes["dest.meeting.drive.agenda"], { timeout: t(20_000) })
    .toBeDefined();
  const nodes = (await ui(page)).nodes;
  for (const key of [
    "dest.meeting.drive.minutes",
    "dest.meeting.drive.close-meeting",
    "dest.action.meetings-close",
  ]) {
    expect(nodes[key], `${key} is hidden from an observer seat`).toBeUndefined();
  }
  expect(calls).toEqual([]);
});

test("an uninvited player can read a meeting without a Join control", async ({ page }) => {
  const calls = await fixture(page, { ownSeat: false });
  await page.goto(`${meetingPath}/m1`);
  await signIn(page);
  await text(page, "dest.meeting.name", meeting.card_name);
  const nodes = (await ui(page)).nodes;
  expect(nodes["dest.meeting.join"]).toBeUndefined();
  expect(nodes["dest.meeting.invite"]).toBeDefined();
  expect(calls).toEqual([]);
});

// Pins the agenda_add → position → minutes_publish contract shapes (fixture answers per
// crates/actions/src/meetings.rs) and asserts the exact call bodies against the drive
// controls in the meeting panel.
test("the seated player drives the meeting: agenda, position and minutes", async ({ page }) => {
  test.setTimeout(t(100_000));
  const calls = await fixture(page);
  await page.goto(`${meetingPath}/m1`);
  await signIn(page);
  await click(page, "dest.meeting.drive.agenda");
  await click(page, "dest.meeting.agenda.resolved_kind.option.3"); // cadence
  await click(page, "dest.meeting.agenda.resolved_id");
  await page.keyboard.type("c9");
  await click(page, "dest.meeting.agenda.submit");
  await text(page, "dest.meeting.outcome", "Agenda item added.");
  await click(page, "dest.meeting.item.item1.position");
  await click(page, "dest.meeting.position.stance.option.0"); // approve
  await click(page, "dest.meeting.position.rationale");
  await page.keyboard.type("The plan holds.");
  await click(page, "dest.meeting.position.submit");
  await text(page, "dest.meeting.outcome", "Position recorded.");
  await click(page, "dest.meeting.drive.minutes");
  await click(page, "dest.meeting.minutes.approval_id");
  await page.keyboard.type("ap1");
  await click(page, "dest.meeting.minutes.title");
  await page.keyboard.type("Delivery review minutes");
  await click(page, "dest.meeting.minutes.submit");
  await text(page, "dest.meeting.outcome", "Minutes published.");
  expect(calls).toEqual([
    { action: "meetings.agenda_add", input: { meeting_id: "m1", resolved_kind: "cadence", resolved_id: "c9" } },
    { action: "meetings.position", input: { meeting_id: "m1", agenda_item_id: "item1", stance: "approve", rationale: "The plan holds." } },
    { action: "meetings.minutes_publish", input: { meeting_id: "m1", approval_id: "ap1", title: "Delivery review minutes" } },
  ]);
});

test("@verify=W1970.P2.1 @verify=W1970.P2.2 the convener closes the meeting and resolves an open thread", async ({ page }) => {
  test.setTimeout(t(100_000));
  const calls = await fixture(page, { openThread: true });
  await page.goto(`${meetingPath}/m1`);
  await signIn(page);

  // A thread's controls belong to the selected thread, so the thread is opened first.
  await click(page, "dest.meeting.thread.thread1");
  await expect.poll(async () => (await ui(page)).nodes["dest.meeting.note.submit"]).toBeDefined();
  // A thread that can be answered can also be finished, and a meeting that can be driven can
  // also end. Neither had a control before: the room could open threads and drive items to the
  // last one, then leave both open forever.
  await click(page, "dest.meeting.drive.resolve");
  await text(page, "dest.meeting.outcome", "Thread resolved.");
  // The thread is no longer open: the room has read its list again and offers neither an answer
  // nor a resolve. "Choose a seat for a new thread" is drawn only with a loaded list, so the gap
  // while the list loads does not pass for the result.
  await expect
    .poll(
      async () => {
        const { nodes } = await ui(page);
        return {
          loaded: "dest.meeting.threads.new" in nodes,
          resolve: "dest.meeting.drive.resolve" in nodes,
          answer: "dest.meeting.note.submit" in nodes,
        };
      },
      { timeout: t(10_000) },
    )
    .toEqual({ loaded: true, resolve: false, answer: false });
  await click(page, "dest.meeting.drive.close-meeting");
  await text(page, "dest.meeting.outcome", "Meeting closed.");

  expect(calls).toEqual([
    { action: "messages.resolve", input: { id: "thread1" } },
    { action: "meetings.close", input: { meeting_id: "m1" } },
  ]);
});

// P2.3 (#1970): the player raises a gate for a reviewer other than themselves. The room's card
// is the approval's parent; the server refuses the requester's own decision (proved live: a
// 409 "requester cannot decide their own gate") — the contract half pins the exact body.
test("@verify=W1970.P2.3 the player asks for an approval on the minutes", async ({ page }) => {
  test.setTimeout(t(100_000));
  const calls = await fixture(page);
  await page.goto(`${meetingPath}/m1`);
  await signIn(page);
  await click(page, "dest.meeting.drive.request");
  await click(page, "dest.meeting.request.question");
  await page.keyboard.type("Do the minutes carry the decision?");
  await click(page, "dest.meeting.request.submit");
  await text(page, "dest.meeting.outcome", "Approval requested.");
  expect(calls).toContainEqual({
    action: "approvals.request",
    input: {
      gate: "minutes", kind: "meeting_minutes", card_id: "c1",
      description: "Do the minutes carry the decision?",
    },
  });
});

// P2.4 (#1970): the player convenes from a board lane — typing a title and no identifier. The
// lane's own id becomes the meeting's list and the player is the convener: both filled by the
// game (the ActionSpec's prefill mapping and its `$principal` autofill), never typed.
test("@verify=W1970.P2.4 the player convenes from a board lane, typing a title and no identifier", async ({ page }) => {
  test.setTimeout(t(120_000));
  const calls = await fixture(page, { board: true });
  await page.goto("/#/floor/4/dest/board/b1");
  await signIn(page);
  await expect
    .poll(async () => (await ui(page)).nodes["dest.board.lane.list1.meetings.schedule"], {
      timeout: t(30_000),
    })
    .toBeDefined();
  await click(page, "dest.board.lane.list1.meetings.schedule");
  await expect.poll(async () => (await ui(page)).nodes["dest.board.form.title"], {
    timeout: t(30_000),
  }).toBeDefined();
  // Keystrokes can drop or double under load, and Bevy's text input has no select-all
  // (Control+A types a literal "A", measured). A mismatch therefore convenes again from a
  // fresh form rather than typing into a dirty field: the retry types into an empty one.
  const titleRead = async () => (await ui(page)).values["dest.board.form.title"] ?? "";
  await click(page, "dest.board.form.title");
  await page.keyboard.type("Weekly delivery review", { delay: 25 });
  const landed = await titleRead()
    .then((value) => value === "Weekly delivery review")
    .catch(() => false);
  if (!landed) {
    await page.keyboard.press("Escape");
    await expect
      .poll(async () => (await ui(page)).nodes["dest.board.form.title"], { timeout: t(10_000) })
      .toBeUndefined();
    await click(page, "dest.board.lane.list1.meetings.schedule");
    await click(page, "dest.board.form.title");
    await page.keyboard.type("Weekly delivery review", { delay: 25 });
  }
  await expect.poll(titleRead, { timeout: t(10_000) }).toBe("Weekly delivery review");
  await click(page, "dest.board.form.submit");
  await expect.poll(async () => (await ui(page)).nodes["dest.board.outcome"], {
    timeout: t(30_000),
  }).toBeDefined();
  expect(calls).toContainEqual({
    action: "meetings.schedule",
    input: {
      id: "list1", list_id: "list1", convener_kind: "app_user",
      convener_id: "p1", meeting_type_key: "decision_review",
      title: "Weekly delivery review",
    },
  });
});
