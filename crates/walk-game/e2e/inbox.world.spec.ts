import { expect, test, type Page } from "@playwright/test";
import { t } from "./timeouts";

type Rect = [number, number, number, number];
type Ui = { nodes: Record<string, Rect>; texts: Record<string, string> };
const tenant = { tenant_id: "inbox-tenant", slug: "inbox-test", name: "Inbox test", role: "member" };
const principal = { id: "player", display_name: "Player", subject: "dev:player" };

async function ui(page: Page): Promise<Ui> {
  return page.evaluate(() => (window as unknown as {__walkGame?: {ui: () => Ui}}).__walkGame?.ui()
    ?? { nodes: {}, texts: {} });
}

async function click(page: Page, key: string) {
  await expect.poll(async () => (await ui(page)).nodes[key]).toBeDefined();
  const [x, y, width, height] = (await ui(page)).nodes[key];
  const canvas = (await page.locator("#walk-game-canvas").boundingBox())!;
  await page.mouse.move(canvas.x + x + width / 2, canvas.y + y + height / 2);
  await page.waitForTimeout(120);
  await page.mouse.down();
  await page.waitForTimeout(120);
  await page.mouse.up();
}

async function show(page: Page, key: string, value: string) {
  await expect.poll(async () => (await ui(page)).texts[key]).toContain(value);
}

async function fixture(page: Page, writable: boolean) {
  const calls: { action: string; input: unknown }[] = [];
  let pending = true;
  const question = { id: "question", gate: "Build choice", requires_answer: true,
    description: "Which build should the agent review?", allowed_decisions: ["approve"] };
  const note = { id: "note", from_position_id: "agent-seat", to_position_id: "player-seat",
    thread_id: "thread", intent: "ask", body: "Which release should I verify?", created_at: "2026-12-08T19:00:00Z" };
  await page.context().addCookies([{
    name: "conveyor_dev", value: "inbox-contract-fixture", url: "http://127.0.0.1:8977",
  }]);
  await page.route("**/config.json", route => route.fulfill({ json: { devAuth: true } }));
  await page.route("**/api/me", route => route.fulfill({
    json: { principal, memberships: [tenant], active_tenant: tenant },
  }));
  await page.route("**/api/actions", route => route.fulfill({ json: { actions: [
    ...["approvals.list", "positions.list", "messages.list"].map(name => ({ name, idempotent: true })),
    ...(writable ? ["approvals.decide", "messages.post"].map(name => ({ name, idempotent: false })) : []),
  ] } }));
  await page.route("**/api/actions/*/invocations", async route => {
    const request = route.request();
    const action = new URL(request.url()).pathname.split("/")[3];
    const input = request.postDataJSON().input;
    expect(request.headers()["x-active-tenant"]).toBe(tenant.tenant_id);
    const send = (output: unknown) => route.fulfill({ json: { output } });
    if (action === "approvals.list") {
      expect(input.status).toBe("pending");
      return send({ items: pending ? [question] : [] });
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
    expect(writable).toBe(true);
    expect(request.headers()["idempotency-key"]).toBeTruthy();
    calls.push({ action, input });
    if (action === "approvals.decide") pending = false;
    return send({ id: action === "approvals.decide" ? question.id : "reply", status: "recorded" });
  });
  return calls;
}

test("the inbox receives a decision question and sends real-shaped replies as the player", async ({ page }) => {
  test.setTimeout(t(90_000));
  const calls = await fixture(page, true);
  await page.goto("/");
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
  await click(page, "hud.inbox");
  await click(page, "inbox.list.row.0");
  await show(page, "inbox.body", "Which build should the agent review?");
  const { nodes } = await ui(page);
  expect(nodes["inbox.approve"]).toBeUndefined();
  expect(nodes["inbox.response"]).toBeUndefined();
  expect(calls).toEqual([]);
});
