import { expect, test, type Page } from "@playwright/test";
import { mockBackgroundReads } from "./fixtures";
import { reach, visibleTop } from "./panel";
import { t } from "./timeouts";

// The rule every panel spec clicks by (`panel.ts`): a control that has scrolled under the pinned
// header of a destination panel is out of reach, although the game still publishes its rectangle.

type Rect = [number, number, number, number];
type Ui = {
  frame: number;
  nodes: Record<string, Rect>;
  texts: Record<string, string>;
  modal: string | null;
};
type Game = { ui: () => Ui; platform: () => { status: string; manifestCount: number } };
type Shown = { __walkGame?: Game };
type ActionCall = { action: string; input: Record<string, unknown> };

const CLOSE = "dest.meeting.drive.close-meeting";
const OUTCOME = "dest.meeting.outcome";
// The limit the specs used before the rule.
const OLD_TOP = 64;

const tenant = { tenant_id: "a1", slug: "panel-test", name: "Panel test", role: "member" };
const principal = { id: "p1", display_name: "Player", subject: "dev:player" };
const meeting = {
  id: "m1", card_id: "c1", card_name: "Delivery review", meeting_type_name: "Forum", status: "live",
};
// The player's grants on a live meeting. They also make the room longer than the panel, so its
// close control can be scrolled past the upper edge.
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

async function ui(page: Page): Promise<Ui> {
  return page.evaluate(() => (window as unknown as Shown).__walkGame!.ui());
}

/** Opens a live meeting the player chairs; returns the writes the game sends. */
async function openMeeting(page: Page): Promise<ActionCall[]> {
  await page.context().addCookies([{
    name: "conveyor_dev", value: "panel-contract-fixture", url: "http://127.0.0.1:8977",
  }]);
  await mockBackgroundReads(page);
  await page.route("**/config.json", (route) =>
    route.fulfill({ json: { client_id: "conveyor-game", dev_auth: true, issuer: "" } }));
  await page.route("**/api/me", (route) =>
    route.fulfill({ json: { principal, memberships: [tenant], active_tenant: tenant } }));
  await page.route("**/api/actions", (route) =>
    route.fulfill({
      json: {
        actions: [
          ...reads.map((name) => ({ name, idempotent: true })),
          ...writes.map((name) => ({ name, idempotent: false })),
        ],
      },
    }));
  const answers: Record<string, unknown> = {
    "meetings.type_list": { items: [] },
    "meetings.list": { items: [meeting] },
    "meetings.get": {
      meeting,
      agenda: [{ id: "item1", sequence: 1, resolved_kind: "card", resolved_id: "c2", outcome: null }],
      attendance: [{
        participant_id: principal.id, participant_kind: "app_user",
        seat: "chair", response_state: "pending", invitation_state: "invited",
      }],
    },
    "messages.list": { threads: [], messages: [] },
    "meetings.close": meeting,
  };
  const calls: ActionCall[] = [];
  await page.route("**/api/actions/*/invocations", async (route) => {
    const action = new URL(route.request().url()).pathname.split("/")[3];
    if (writes.includes(action)) calls.push({ action, input: route.request().postDataJSON().input });
    if (action in answers) return route.fulfill({ json: { output: answers[action] } });
    return route.fulfill({ status: 404, json: { detail: `Unexpected action ${action}` } });
  });
  await page.goto("/#/floor/3/dest/meetings/m1");
  await page.waitForFunction(
    () => {
      const platform = (window as unknown as Shown).__walkGame?.platform?.();
      return platform !== undefined && platform.status === "signed-in" && platform.manifestCount > 0;
    },
    undefined,
    { timeout: t(30_000) },
  );
  await expect.poll(async () => (await ui(page)).nodes[CLOSE], { timeout: t(20_000) }).toBeDefined();
  return calls;
}

/** Scrolls until the control is under the header, still below the old limit, and holds still. */
async function coverWithHeader(page: Page, key: string): Promise<Ui> {
  let before: number | undefined;
  for (let attempt = 0; attempt < 20; attempt += 1) {
    const shown = await ui(page);
    const [, y, , height] = shown.nodes[key];
    const refresh = shown.nodes["dest.refresh"];
    // Level with the header's own buttons: its middle is then certainly behind the header. This
    // does not ask the rule under test.
    const covered =
      y >= OLD_TOP && Math.abs(y + height / 2 - (refresh[1] + refresh[3] / 2)) <= refresh[3] / 2;
    if (covered && before === y) return shown;
    before = y;
    if (!covered) {
      await page.mouse.move(40, 360);
      await page.mouse.wheel(0, Math.max(-360, Math.min(360, y - refresh[1])));
    }
    await page.waitForTimeout(t(120));
  }
  throw new Error(`${key} cannot be scrolled under the header: ${JSON.stringify((await ui(page)).nodes[key])}`);
}

async function press(page: Page, [x, y, width, height]: Rect): Promise<void> {
  const canvas = (await page.locator("#walk-game-canvas").boundingBox())!;
  await page.mouse.move(canvas.x + x + width / 2, canvas.y + y + height / 2);
  await page.waitForTimeout(t(120));
  await page.mouse.down();
  await page.waitForTimeout(t(120));
  await page.mouse.up();
}

test("a control under the pinned panel header is out of reach until it is scrolled clear", async ({ page }) => {
  test.setTimeout(t(100_000));
  const calls = await openMeeting(page);

  // The old limit accepts this position.
  const shown = await coverWithHeader(page, CLOSE);
  const covered = shown.nodes[CLOSE];
  expect(covered[1]).toBeGreaterThanOrEqual(OLD_TOP);

  // What a spec with the old limit did: it clicked here. The header takes the click, so the
  // meeting is not closed. The last line checks the calls again, so a late one is not missed.
  await press(page, covered);
  const pressed = (await ui(page)).frame;
  await expect.poll(async () => (await ui(page)).frame, { timeout: t(20_000) }).toBeGreaterThan(pressed + 5);
  const after = await ui(page);
  expect(after.texts[OUTCOME]).toBeUndefined();
  expect(calls).toEqual([]);

  // The rule refuses the position, scrolls the control clear of the header, and the same press
  // then sends the request.
  expect(covered[1]).toBeLessThan(visibleTop(shown, CLOSE, OLD_TOP));
  const clear = await reach(page, CLOSE);
  const header = (await ui(page)).nodes["dest.refresh"];
  expect(clear[1]).toBeGreaterThan(header[1] + header[3]);
  await press(page, clear);
  await expect.poll(async () => (await ui(page)).texts[OUTCOME]).toContain("Meeting closed.");
  expect(calls).toEqual([{ action: "meetings.close", input: { meeting_id: "m1" } }]);
});
