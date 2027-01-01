import { expect, test, type Page } from "@playwright/test";
import { mockBackgroundReads } from "./fixtures";
import { t } from "./timeouts";

type Rect = [number, number, number, number];
type Ui = { nodes: Record<string, Rect>; texts: Record<string, string> };
const tenant = { tenant_id: "inbox-tenant", slug: "inbox-test", name: "Inbox test", role: "member" };
const principal = { id: "player", display_name: "Player", subject: "dev:player" };

async function ui(page: Page): Promise<Ui> {
  return page.evaluate(() => (window as unknown as {__walkGame?: {ui: () => Ui}}).__walkGame?.ui()
    ?? { nodes: {}, texts: {} });
}

// The wasm boots and streams its models before the first HUD frame exists; clicking before
// that races a cold load and the 15 s poll expires on an empty node map. Mirror the passing
// navigation spec: wait for a published frame, then focus the canvas so keys land on the game.
async function ready(page: Page) {
  await page.waitForFunction(() => {
    const game = (window as unknown as {__walkGame?: {state?: () => {frame?: number}}}).__walkGame;
    return (game?.state?.().frame ?? 0) > 10;
  });
  await page.locator("#walk-game-canvas").focus();
}

// The dialog is centred and as tall as its content, so a rebuilt body moves every control, the
// tabs included. The pointer follows the control until two successive reads agree; the button
// goes down directly after the second one.
async function click(page: Page, key: string) {
  await expect.poll(async () => (await ui(page)).nodes[key]).toBeDefined();
  const canvas = (await page.locator("#walk-game-canvas").boundingBox())!;
  let aimed: Rect | undefined;
  await expect.poll(async () => {
    const rect = (await ui(page)).nodes[key];
    if (rect !== undefined && aimed !== undefined && rect.every((value, index) => value === aimed![index])) {
      return true;
    }
    aimed = rect;
    if (rect !== undefined) {
      const [x, y, width, height] = rect;
      await page.mouse.move(canvas.x + x + width / 2, canvas.y + y + height / 2);
    }
    return false;
  }, { message: `${key} holds still`, intervals: [t(120)] }).toBe(true);
  await page.mouse.down();
  await page.waitForTimeout(120);
  await page.mouse.up();
}

async function show(page: Page, key: string, value: string) {
  await expect.poll(async () => (await ui(page)).texts[key]).toContain(value);
}

// The inbox poll fires only with a session (shell/inbox.rs requires the read AND the session);
// a signed-out game renders the panel but never calls approvals.list. Sign in through the
// panel's own button (the dev cookie, then the reload) exactly like board.spec.ts::signedIn.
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
  // The dev sign-in reloads the page: the game is briefly absent, so the predicate must
  // tolerate it (the same rule as ready).
  await page.waitForFunction(
    () => {
      const bridge = (window as unknown as {__walkGame?: {platform?: () => {status: string; manifestCount: number}}}).__walkGame?.platform?.();
      return bridge !== undefined && bridge.status === "signed-in" && bridge.manifestCount > 0;
    },
    undefined,
    { timeout: t(30_000) },
  );
}

const question = { id: "question", gate: "Build choice", requires_answer: true,
  description: "Which build should the agent review?", allowed_decisions: ["approve"] };

async function fixture(page: Page, writable: boolean, approvals: unknown[] = [question]) {
  const calls: { action: string; input: unknown }[] = [];
  let pending = true;
  const note = { id: "note", from_position_id: "agent-seat", to_position_id: "player-seat",
    thread_id: "thread", intent: "ask", body: "Which release should I verify?", created_at: "2026-12-08T19:00:00Z" };
  await page.context().addCookies([{
    name: "conveyor_dev", value: "inbox-contract-fixture", url: "http://127.0.0.1:8977",
  }]);
  await mockBackgroundReads(page);
  await page.route("**/config.json", route => // The wire shape platform.js reads: client_id / dev_auth / issuer (snake_case).
  // A camelCase devAuth here reads as false and the sign-in click falls through
  // to the OIDC branch with an empty client id — a 404 the specs cannot recover from.
  route.fulfill({ json: { client_id: "conveyor-game", dev_auth: true, issuer: "" } }));
  await page.route("**/api/me", route => route.fulfill({
    json: { principal, memberships: [tenant], active_tenant: tenant },
  }));
  await page.route("**/api/actions", route => route.fulfill({ json: { actions: [
    ...["approvals.list", "positions.list", "messages.list", "notifications.list"].map(name => ({ name, idempotent: true })),
    ...(writable ? [
      ...["approvals.decide", "messages.post"].map(name => ({ name, idempotent: false })),
      // The panel's open fires this channel-preference upsert (the server's idempotent = true);
      // the fall-through below answers it and it never enters `calls` — the 3-call contract is
      // the player's own writes only.
      { name: "notifications.update", idempotent: true },
    ] : []),
  ] } }));
  await page.route("**/api/actions/*/invocations", async route => {
    const request = route.request();
    const action = new URL(request.url()).pathname.split("/")[3];
    const input = request.postDataJSON().input;
    expect(request.headers()["x-active-tenant"]).toBe(tenant.tenant_id);
    const send = (output: unknown) => route.fulfill({ json: { output } });
    if (action === "approvals.list") {
      expect(input.status).toBe("pending");
      return send({ items: pending ? approvals : [] });
    }
    if (action === "positions.list") return send([
      { id: "player-seat", title: "Operations", holder_user_id: principal.id, status: "active" },
      { id: "agent-seat", title: "Delivery agent", binding_id: "agent-binding", status: "active" },
      { id: "other-seat", title: "Other player", holder_user_id: "other", status: "active" },
    ]);
    if (action === "messages.list") {
      expect(input).toEqual({ to_position_id: "player-seat" });
      return send({ threads: [], messages: [note] });
    }
    // Only the fixture's own writes carry the manifest's idempotency rule. The game also
    // calls reads this manifest does not name (boot's `decisions.list`) — those are reads:
    // answer them and never assert a key (the meetings spec's writes-list pattern).
    if (["approvals.decide", "messages.post"].includes(action)) {
      expect(writable).toBe(true);
      expect(request.headers()["idempotency-key"]).toBeTruthy();
      calls.push({ action, input });
      if (action === "approvals.decide") pending = false;
      return send({ id: action === "approvals.decide" ? question.id : "reply", status: "recorded" });
    }
    return send({ items: [] });
  });
  return calls;
}

test("the inbox receives a decision question and sends real-shaped replies as the player", async ({ page }) => {
  test.setTimeout(t(90_000));
  const calls = await fixture(page, true);
  await page.goto("/");
  await signIn(page);
  await click(page, "hud.inbox");
  await click(page, "inbox.list.row.0");
  await show(page, "inbox.body", "Which build should the agent review?");
  await click(page, "inbox.approve");
  await show(page, "inbox.feedback", "Enter an answer before responding.");
  expect(calls).toEqual([]);
  await click(page, "inbox.response");
  await page.keyboard.type("Use the signed candidate.");
  await click(page, "inbox.approve");
  await show(page, "inbox.feedback", "Response recorded.");
  // The answered request leaves the list with the next read, and the dialog shrinks.
  await expect.poll(async () => (await ui(page)).nodes["inbox.list.row.0"]).toBeUndefined();
  await click(page, "inbox.messages");
  await click(page, "inbox.list.row.0");
  await show(page, "inbox.body", "Which release should I verify?");
  await click(page, "inbox.response");
  await page.keyboard.type("Verify the signed release.");
  await click(page, "inbox.reply");
  await show(page, "inbox.feedback", "Message sent.");
  await click(page, "inbox.compose");
  await click(page, "inbox.recipients.row.0");
  await click(page, "inbox.response");
  await page.keyboard.type("Which verification step is next?");
  await click(page, "inbox.compose.ask");
  await show(page, "inbox.feedback", "Message sent.");
  expect(calls).toEqual([
    { action: "approvals.decide", input: { approval_id: "question", decision: "approve", note: "Use the signed candidate." } },
    { action: "messages.post", input: { to_position_id: "agent-seat", thread_id: "thread", intent: "answer", body: "Verify the signed release." } },
    { action: "messages.post", input: { to_position_id: "agent-seat", intent: "ask", body: "Which verification step is next?" } },
  ]);
});

test("the read-only inbox shows questions without write controls", async ({ page }) => {
  const calls = await fixture(page, false);
  await page.goto("/");
  await signIn(page);
  await click(page, "hud.inbox");
  await click(page, "inbox.list.row.0");
  await show(page, "inbox.body", "Which build should the agent review?");
  const { nodes } = await ui(page);
  expect(nodes["inbox.approve"]).toBeUndefined();
  expect(nodes["inbox.response"]).toBeUndefined();
  expect(calls).toEqual([]);
});

// #2147 G1970.P3.1 — the panel offers every decision the stage allows: the gate's
// allowed_decisions drives the offered buttons, and the chosen one is submitted bound
// to the request's id.
test("@verify=G1970.P3.1 a rework-allowed approval presents rework and delegate", async ({ page }) => {
  test.setTimeout(t(90_000));
  const calls = await fixture(page, true, [{
    id: "gate-2147", gate: "Stage-2 sign-off",
    description: "Re-run the floor build?",
    allowed_decisions: ["approve", "reject", "rework", "delegate"],
  }]);
  await page.goto("/");
  await signIn(page);
  await click(page, "hud.inbox");
  await click(page, "inbox.list.row.0");
  await show(page, "inbox.body", "Re-run the floor build?");
  for (const key of ["inbox.approve", "inbox.reject", "inbox.decide.rework", "inbox.decide.delegate"]) {
    await expect.poll(async () => (await ui(page)).nodes[key]).toBeDefined();
  }
  await click(page, "inbox.response");
  await page.keyboard.type("Re-run the floor build.");
  await click(page, "inbox.decide.rework");
  await show(page, "inbox.feedback", "Response recorded.");
  expect(calls).toEqual([
    { action: "approvals.decide", input: { approval_id: "gate-2147", decision: "rework", note: "Re-run the floor build." } },
  ]);
});
