import { expect, test, type Page } from "@playwright/test";
import { readFileSync } from "node:fs";
import { t } from "./timeouts";
import { pinned } from "./fixture";

// The storyboard destination in the Bevy client (conveyor#1839, blocked-by #1804; the write
// half conveyor#1904). The list reads `storyboards.list`, the detail reads `storyboards.get`
// with the route's id; a missing action is the plan gate naming it, never an empty tenant; the
// server's refusal is drawn verbatim. The write half — approve/reorder with the per-panel
// lock, the byte-exact line save and the bounded audition — is proved by SB.3–SB.5 below.
//
//   @verify=SB.1 the two routes are registered and the census agrees (the catalog + --check --game)
//   @verify=SB.2 the ordered panels and the per-line voice-over render from the reads
//   @verify=SB.3 approve and reorder carry the locks; a stale 409 is drawn verbatim
//   @verify=SB.4 a line is saved byte-exact with a bounded speed; a refusal is drawn verbatim
//   @verify=SB.5 the audition is bounded to 240 characters and persists nothing
//   @verify=SB.6 an ungranted action draws no control and issues no request
//
// The game's canvas is not a DOM: the screen's rendered values are asserted through the
// published read model (`window.__walkGame.destinations()`) and the keyed controls through
// `window.__walkGame.ui().nodes`; the invocations are stubbed at the action contract, exactly
// as the JS walk's own spec does at `apps/walk/e2e/measure-operations-utilities/storyboards.spec.ts`.

type Screen = { path: string; level?: number };
const SCREENS: Screen[] = (
  JSON.parse(
    readFileSync(new URL("../data/screens.json", import.meta.url), "utf8"),
  ) as { screens: Screen[] }
).screens;
const LEVEL = SCREENS.find((screen) => screen.path === "/storyboards")?.level ?? 3;

type ReadState = {
  action: string;
  title: string;
  status: "idle" | "loading" | "ready" | "denied" | "error";
  rows: number;
  error: string | null;
};

type Destinations = {
  open: string | null;
  path: string | null;
  title: string | null;
  level: number | null;
  reads: ReadState[];
  writes: number;
};

type Platform = { status: "booting" | "signed-out" | "signed-in" | "error"; manifestCount: number };
type Rect = [number, number, number, number];

declare global {
  interface Window {
    __walkGame: {
      destinations: () => Destinations;
      platform: () => Platform;
      ui: () => {
        nodes: Record<string, Rect>;
        // Every keyed Text node's drawn text, and every text field's live value, by UiKey
        // (ui/render/bridge.rs; the write outcome line and the editable fields read here).
        texts: Record<string, string>;
        values: Record<string, string>;
      };
    };
  }
}

const BOARD_ID = "00000000-0000-4000-8000-000000000180";

const BOOK = {
  id: BOARD_ID,
  key: "night-watch",
  title: "Night watch",
  status: "draft",
  version: 1,
  lock_version: 2,
  verbatim_items: [],
  scenes: [
    {
      id: "00000000-0000-4000-8000-000000000181",
      position: 0,
      title: "Scene 1",
      synopsis: "The rooftop",
      panels: [
        {
          id: "00000000-0000-4000-8000-000000000182",
          action_description: "Ada lifts the lantern",
          shot_size: "CU",
          shot_number: "12A",
          duration_seconds: 3.5,
          approved_by: null,
          vo_lines: [
            { text: "The city hums below.", seconds: 1.25, voice_pack: "af_heart", speed: 1.0 },
          ],
        },
      ],
    },
  ],
  assets: [],
  versions: [],
};

/** A 200 action response: the runtime unwraps `output`, exactly as the server answers. */
function output(route: any, body: unknown) {
  return route.fulfill({
    status: 200,
    contentType: "application/json",
    body: JSON.stringify({ output: body }),
  });
}

async function waitForBridge(page: Page): Promise<void> {
  await page.waitForFunction(
    () => {
      const game = window.__walkGame;
      if (game?.platform === undefined) return false;
      const status = game.platform().status;
      return status === "signed-out" || status === "signed-in" || status === "error";
    },
    undefined,
    { timeout: t(20_000) },
  );
}

async function signedIn(page: Page): Promise<void> {
  await waitForBridge(page);
  const status = (await page.evaluate(() => window.__walkGame.platform())).status;
  if (status === "signed-in") return;
  const rect = await waitForKey(page, "platform.signin");
  await clickRect(page, rect);
  await page.waitForFunction(
    () => {
      const bridge = window.__walkGame?.platform();
      return bridge !== undefined && bridge.status === "signed-in" && bridge.manifestCount > 0;
    },
    undefined,
    { timeout: t(20_000) },
  );
}

async function waitForKey(page: Page, key: string): Promise<Rect> {
  await page.waitForFunction(
    (name) => window.__walkGame.ui().nodes[name] !== undefined,
    key,
    { timeout: t(10_000) },
  );
  return page.evaluate((name) => window.__walkGame.ui().nodes[name], key);
}

async function nodeExists(page: Page, key: string): Promise<boolean> {
  return page.evaluate((name) => window.__walkGame.ui().nodes[name] !== undefined, key);
}

async function clickRect(page: Page, rect: Rect): Promise<void> {
  const [x, y, width, height] = rect;
  const canvas = await page.locator("#walk-game-canvas").boundingBox();
  expect(canvas).not.toBeNull();
  const pointX = canvas!.x + x + width / 2;
  const pointY = canvas!.y + y + height / 2;
  if (
    pointX < canvas!.x ||
    pointX >= canvas!.x + canvas!.width ||
    pointY < canvas!.y ||
    pointY >= canvas!.y + canvas!.height
  ) {
    throw new Error(
      `refusing a click outside the canvas: rect=${JSON.stringify(rect)} ` +
        `point=(${pointX},${pointY}) canvas=(${canvas!.x},${canvas!.y},${canvas!.width},${canvas!.height})`,
    );
  }
  await page.mouse.move(pointX, pointY);
  await page.waitForTimeout(120);
  await page.mouse.down();
  await page.waitForTimeout(120);
  await page.mouse.up();
}

/** Brings a keyed control into the panel's visible band (the panel is a ScrollArea). */
async function ensureVisible(page: Page, key: string): Promise<Rect> {
  const canvas = await page.locator("#walk-game-canvas").boundingBox();
  expect(canvas).not.toBeNull();
  for (let attempt = 0; attempt < 12; attempt++) {
    const rect = await waitForKey(page, key);
    const top = rect[1];
    const bottom = rect[1] + rect[3];
    if ((top >= 64 || pinned(key)) && bottom <= canvas!.height - 8) return rect;
    const delta =
      bottom > canvas!.height - 8
        ? Math.min(bottom - (canvas!.height - 60), 360)
        : -Math.min(64 - top + 40, 360);
    await page.mouse.move(canvas!.x + 40, canvas!.y + canvas!.height / 2);
    await page.mouse.wheel(0, delta);
    await page.waitForTimeout(120);
  }
  return waitForKey(page, key);
}

async function clickKey(page: Page, key: string): Promise<void> {
  let rect = await ensureVisible(page, key);
  for (let attempt = 0; attempt < 8; attempt += 1) {
    await page.waitForTimeout(80);
    const next = await waitForKey(page, key);
    if (next.every((value, index) => value === rect[index])) break;
    rect = next;
  }
  await clickRect(page, rect);
}

/** Opens the destination the way a deep link does (the bridge listens to the fragment). */
async function openDest(page: Page, path: string): Promise<Destinations> {
  await page.evaluate((value) => {
    window.location.hash = value;
  }, `#/floor/${LEVEL}/dest${path}`);
  await page.waitForFunction(
    (want) => window.__walkGame.destinations().open === want,
    path,
    { timeout: t(20_000) },
  );
  return page.evaluate(() => window.__walkGame.destinations());
}

/** Waits until every read has left idle/loading (the destination's settled state). */
async function settle(page: Page, expectedReads: number): Promise<Destinations> {
  await page.waitForFunction(
    (count) => {
      const state = window.__walkGame.destinations();
      return (
        state.reads.length === count &&
        state.reads.every((read) => read.status !== "idle" && read.status !== "loading")
      );
    },
    expectedReads,
    { timeout: t(60_000) },
  );
  return page.evaluate(() => window.__walkGame.destinations());
}

test("SB.6 without storyboards.list the destination is the plan gate naming it", async ({
  page,
}) => {
  // Every request the missing action would have issued, if the client had drawn it anyway.
  const issued: string[] = [];
  page.on("request", (request) => {
    const pathname = new URL(request.url()).pathname;
    if (pathname.startsWith("/api/actions/storyboards.")) issued.push(pathname);
  });
  await page.route("**/api/actions", async (route) => {
    const response = await route.fetch();
    const body = (await response.json()) as { actions?: { name: string }[] };
    body.actions = (body.actions ?? []).filter((entry) => entry.name !== "storyboards.list");
    await route.fulfill({ response, json: body });
  });

  await page.goto("/");
  await signedIn(page);
  const opened = await openDest(page, "/storyboards");
  expect(opened.title).toBe("Storyboards");
  const settled = await settle(page, 1);
  // The read model is denied — the loader never invoked it — and the panel draws the planned
  // heading, not a table or a row control.
  expect(settled.reads[0].action).toBe("storyboards.list");
  expect(settled.reads[0].status).toBe("denied");
  expect(await nodeExists(page, "dest.storyboards.planned")).toBe(true);
  expect(await nodeExists(page, "dest.storyboards.library")).toBe(false);
  expect(await nodeExists(page, "dest.storyboards.open.0")).toBe(false);
  expect(issued).toEqual([]);
});

test("SB.2 the list reads storyboards.list and the detail reads storyboards.get", async ({
  page,
}) => {
  const calls: { action: string; input: unknown }[] = [];
  await page.route("**/api/actions/storyboards.list/invocations", async (route) => {
    const body = route.request().postDataJSON() as { input?: unknown };
    calls.push({ action: "storyboards.list", input: body?.input });
    return output(route, {
      items: [
        {
          key: "night-watch",
          title: "Night watch",
          draft: { id: BOARD_ID, version: 1, status: "draft" },
          approved: null,
        },
      ],
    });
  });
  await page.route("**/api/actions/storyboards.get/invocations", async (route) => {
    const body = route.request().postDataJSON() as { input?: { id?: string } };
    calls.push({ action: "storyboards.get", input: body?.input });
    expect(body.input?.id).toBe(BOARD_ID);
    return output(route, BOOK);
  });

  await page.goto("/");
  await signedIn(page);
  await openDest(page, "/storyboards");
  const library = await settle(page, 1);
  expect(library.reads[0].action).toBe("storyboards.list");
  expect(library.reads[0].status).toBe("ready");
  expect(library.reads[0].rows).toBe(1);
  // The read's exact input: the page envelope the JS destination sends.
  expect(calls[0]).toEqual({ action: "storyboards.list", input: { page: { limit: 50 } } });
  // The library table and one open control per row with a live version. The table is drawn on
  // the frame after the read settles: poll for it, or a fast machine samples before the frame
  // that draws it has run (the same race the detail tables below document).
  await expect
    .poll(async () => await nodeExists(page, "dest.storyboards.library"), { timeout: t(10_000) })
    .toBe(true);
  await clickKey(page, "dest.storyboards.open.0");

  await page.waitForFunction(
    (want) => window.__walkGame.destinations().open === want,
    `/storyboards/${BOARD_ID}`,
    { timeout: t(20_000) },
  );
  const detail = await settle(page, 1);
  expect(detail.reads[0].action).toBe("storyboards.get");
  expect(detail.reads[0].status).toBe("ready");
  expect(detail.reads[0].rows).toBe(1);
  expect(calls.find((call) => call.action === "storyboards.get")?.input).toEqual({
    id: BOARD_ID,
  });
  // The board header and both flattened tables are drawn (the panel table and the VO table).
  // The detail is rebuilt when the get settles — a frame after the bridge reports the read
  // ready — so a fast machine can sample the node before the frame that draws it has run.
  // Poll for the first table; the VO table rides in the same spawn, so one check suffices.
  await expect
    .poll(async () => await nodeExists(page, "dest.storyboards.panels"), { timeout: t(10_000) })
    .toBe(true);
  expect(await nodeExists(page, "dest.storyboards.vo")).toBe(true);
});

test("the server's refusal is drawn verbatim", async ({ page }) => {
  await page.route("**/api/actions/storyboards.get/invocations", (route: any) =>
    route.fulfill({
      status: 409,
      contentType: "application/problem+json",
      body: JSON.stringify({
        status: 409,
        type: "conflict",
        title: "Conflict",
        detail: "storyboards.get: the board is not in this tenant",
        request_id: "req-sb-1",
      }),
    }),
  );

  await page.goto("/");
  await signedIn(page);
  await openDest(page, `/storyboards/${BOARD_ID}`);
  await page.waitForFunction(
    () => {
      const reads = window.__walkGame.destinations().reads;
      return reads.length === 1 && reads[0].status === "error";
    },
    undefined,
    { timeout: t(20_000) },
  );
  const refused = await page.evaluate(() => window.__walkGame.destinations());
  const error = refused.reads[0].error ?? "";
  // Verbatim: the mapped problem's type, detail and request id, in the server's order.
  expect(error).toContain("conflict");
  expect(error).toContain("storyboards.get: the board is not in this tenant");
  expect(error).toContain("req-sb-1");
  // A refused read draws no table.
  expect(await nodeExists(page, "dest.storyboards.panels")).toBe(false);
  expect(await nodeExists(page, "dest.storyboards.vo")).toBe(false);
});

// ── SB.3–SB.5: the storyboard write review (conveyor#1904) ─────────────────────────────────
//
//   @verify=SB.3 approve and reorder carry the panel locks; a stale reorder's 409 is drawn verbatim
//   @verify=SB.4 a line is saved byte-exact with a bounded speed; a refusal is drawn verbatim
//   @verify=SB.5 the audition is bounded to 240 characters and persists nothing
//
// The write screen draws one control family per panel (panel-<i>-approve/up/down and
// vo-<i>-text/seconds/speed/save/audition, i = panel order) and one outcome line keyed
// `storyboard-write-error`. The controls are the game's keyed nodes (`ui().nodes`); the requests
// are captured at the action contract, exactly as the reads are; the drawn outcome is the keyed
// Text node's text (`ui().texts`), and the editable fields' live values are `ui().values`.

type VoLine = { text: string; seconds: number; voice_pack: string; speed: number };

/** The write fixture's three panels, in order, with distinct locks. */
const WRITE = {
  p0: { id: "00000000-0000-4000-8000-000000000191", lock_version: 1 },
  p1: { id: "00000000-0000-4000-8000-000000000192", lock_version: 2 },
  p2: { id: "00000000-0000-4000-8000-000000000193", lock_version: 3 },
};

/** One voice-over line longer than the audition's 240-character bound (241 chars, the minimum
 * over the bound, so the typed audition line stays cheap on the CI's software renderer). */
const LONG_VO = "The city hums below and the watch begins. ".repeat(8).slice(0, 241);
/** Panel 0's saved line in WRITE_BOOK — what the editor seeds from, on first paint and on a rebuild. */
const SAVED_LINE = "Ada lifts the lantern";

function writePanel(
  id: string,
  lockVersion: number,
  actionDescription: string,
  voText = "",
  voLines: VoLine[] = [],
) {
  return {
    id,
    lock_version: lockVersion,
    action_description: actionDescription,
    shot_size: "CU",
    shot_number: "12A",
    duration_seconds: 3.5,
    dialogue: "",
    vo_text: voText,
    approved_by: null,
    vo_lines: voLines,
  };
}

const WRITE_BOOK = {
  id: BOARD_ID,
  key: "night-watch",
  title: "Night watch",
  status: "draft",
  version: 1,
  lock_version: 2,
  scenes: [
    {
      id: "00000000-0000-4000-8000-000000000181",
      position: 0,
      title: "Scene 1",
      panels: [
        // A short saved line: the editor seeds from it, and `clearAndType`'s select-all is
        // `Shift+Home`, which spans one VISUAL line — a wrapped value would only lose its tail
        // (measured: run 48524844196 left the 241-character line's last visual line unreplaced).
        writePanel(WRITE.p0.id, WRITE.p0.lock_version, "Ada lifts the lantern", SAVED_LINE, [
          { text: SAVED_LINE, seconds: 9.5, voice_pack: "af_heart", speed: 1.0 },
        ]),
        writePanel(WRITE.p1.id, WRITE.p1.lock_version, "Ada crosses the roof"),
        writePanel(WRITE.p2.id, WRITE.p2.lock_version, "The lantern goes out"),
      ],
    },
  ],
};

/** The same board with panel 0 carrying a line longer than the audition's 240-character bound. */
const WRITE_BOOK_LONG = {
  ...WRITE_BOOK,
  scenes: WRITE_BOOK.scenes.map((scene, index) =>
    index === 0
      ? {
          ...scene,
          panels: [
            writePanel(WRITE.p0.id, WRITE.p0.lock_version, "Ada lifts the lantern", LONG_VO, [
              { text: LONG_VO, seconds: 9.5, voice_pack: "af_heart", speed: 1.0 },
            ]),
            ...scene.panels.slice(1),
          ],
        }
      : scene,
  ),
};

/** The drawn text of the write outcome line (`storyboard-write-error`; `.0` if keyed as a child). */
async function writeOutcome(page: Page): Promise<string> {
  return page.evaluate(() => {
    const texts = window.__walkGame.ui().texts ?? {};
    if (texts["storyboard-write-error"] !== undefined) return texts["storyboard-write-error"];
    return Object.entries(texts)
      .filter(([name]) => name.startsWith("storyboard-write-error."))
      .map(([, value]) => value)
      .join(" ");
  });
}

/** A text field's live value, keyed by its UiKey (the UI bridge's `values`). */
async function fieldValue(page: Page, key: string): Promise<string> {
  return page.evaluate((name) => window.__walkGame.ui().values[name] ?? "", key);
}

/** Clicks a keyed field, replaces any current value, and types `text` exactly (no trim). */
async function clearAndType(page: Page, key: string, text: string): Promise<void> {
  await clickKey(page, key);
  // Home/End and Shift+selection are the widget's editing contract (ui/API.md), so a single-line
  // field is fully selected and the typed text is the whole value.
  // The game reads held modifiers once a frame, so Shift is held across frames, as a hand does.
  await page.keyboard.press("End");
  await page.keyboard.down("Shift");
  await page.waitForTimeout(80);
  await page.keyboard.press("Home");
  await page.waitForTimeout(80);
  await page.keyboard.up("Shift");
  await page.waitForTimeout(80);
  await page.keyboard.type(text);
  await expect.poll(async () => fieldValue(page, key), { timeout: t(20_000) }).toBe(text);
}

test("SB.3 approve and reorder carry the locks; a stale reorder's 409 is drawn verbatim", async ({
  page,
}) => {
  const approveCalls: any[] = [];
  const reorderCalls: any[] = [];
  let reorderConflict = false;

  await page.route("**/api/actions/storyboards.get/invocations", (route: any) =>
    output(route, WRITE_BOOK),
  );
  await page.route("**/api/actions/storyboards.approve/invocations", async (route: any) => {
    approveCalls.push(route.request().postDataJSON()?.input);
    return output(route, WRITE_BOOK);
  });
  await page.route("**/api/actions/storyboards.reorder/invocations", async (route: any) => {
    reorderCalls.push(route.request().postDataJSON()?.input);
    if (reorderConflict) {
      return route.fulfill({
        status: 409,
        contentType: "application/problem+json",
        body: JSON.stringify({
          type: "storyboard.version_mismatch",
          title: "Conflict",
          status: 409,
          detail: "the storyboard moved to lock version 9 before this call",
        }),
      });
    }
    return output(route, WRITE_BOOK);
  });

  await page.goto("/");
  await signedIn(page);
  await openDest(page, `/storyboards/${BOARD_ID}`);
  await settle(page, 1);
  await waitForKey(page, "panel-0-approve");
  await waitForKey(page, "panel-1-up");

  // Approve carries the board id and the panel it names; no If-Match header is in the contract.
  await clickKey(page, "panel-0-approve");
  await expect.poll(() => approveCalls.length, { timeout: t(20_000) }).toBeGreaterThan(0);
  expect(approveCalls[0].id).toBe(BOARD_ID);
  expect(approveCalls[0].panel_id).toBe(WRITE.p0.id);

  // Reorder carries every panel's lock, in the NEW order: panel 1 moves up above panel 0.
  // The approve above refreshes the read and rebuilds the screen, so the key can vanish
  // between the click and its delivery; retry until a reorder is observed.
  for (let attempt = 0; attempt < 20 && reorderCalls.length < 1; attempt += 1) {
    await waitForKey(page, "panel-1-up");
    await clickKey(page, "panel-1-up");
    await page.waitForTimeout(250);
  }
  expect(reorderCalls.length).toBeGreaterThan(0);
  const first = reorderCalls[0];
  expect(first.id).toBe(BOARD_ID);
  expect(first.panels.map((panel: any) => panel.id)).toEqual([
    WRITE.p1.id,
    WRITE.p0.id,
    WRITE.p2.id,
  ]);
  expect(first.panels.map((panel: any) => panel.lock_version)).toEqual([2, 1, 3]);

  // The next reorder is answered with a stale-version 409; its detail is drawn verbatim.
  // Let the succeeded write above resolve first (it refreshes the read); then the 409's detail
  // is the last outcome painted.
  await page.waitForTimeout(t(500));
  reorderConflict = true;
  for (let attempt = 0; attempt < 20 && reorderCalls.length < 2; attempt += 1) {
    await clickKey(page, "panel-1-up");
    await page.waitForTimeout(250);
  }
  expect(reorderCalls.length).toBeGreaterThan(1);
  await expect
    .poll(async () => writeOutcome(page), { timeout: t(30_000) })
    .toContain("the storyboard moved to lock version 9 before this call");
});

test("SB.4 a line is saved byte-exact with a bounded speed; a refusal is drawn verbatim", async ({
  page,
}) => {
  // The merged client types at ~2.9 s per character on the software renderer (measured from the
  // trace of run 48515389534: 25 characters took 73 s, one click 11–34 s). Three typed fields and
  // the refusal round no longer fit the suite's 60 s base budget — at 720 s this scenario ran out
  // mid-typing. It names its own: t(90_000) is 18 min on the CI runner, 90 s on a GPU machine.
  test.setTimeout(t(90_000));
  const setCalls: any[] = [];
  let setRefusal = false;
  // Leading and trailing spaces, a collapsible run, mixed case and a digit: the value must
  // survive un-normalised, so any trim or whitespace fold is caught. Twelve characters rather
  // than twenty-five: every discriminating property is kept, and the typing cost is halved.
  const SAVED_TEXT = "  Ada  12A  ";

  await page.route("**/api/actions/storyboards.get/invocations", (route: any) =>
    output(route, WRITE_BOOK),
  );
  await page.route("**/api/actions/vo_lines.set/invocations", async (route: any) => {
    setCalls.push(route.request().postDataJSON()?.input);
    if (setRefusal) {
      return route.fulfill({
        status: 422,
        contentType: "application/problem+json",
        body: JSON.stringify({
          type: "action-invalid-input",
          title: "Unprocessable Entity",
          status: 422,
          detail: "speed 2.5 is outside 0.5-2.0",
        }),
      });
    }
    return output(route, WRITE_BOOK);
  });

  await page.goto("/");
  await signedIn(page);
  await openDest(page, `/storyboards/${BOARD_ID}`);
  await settle(page, 1);
  await waitForKey(page, "vo-0-text");
  await waitForKey(page, "vo-0-seconds");
  await waitForKey(page, "vo-0-speed");
  await waitForKey(page, "vo-0-save");

  await clearAndType(page, "vo-0-text", SAVED_TEXT);
  await clearAndType(page, "vo-0-seconds", "4.5");
  await clearAndType(page, "vo-0-speed", "1.75");
  await clickKey(page, "vo-0-save");

  await expect.poll(() => setCalls.length, { timeout: t(20_000) }).toBeGreaterThan(0);
  const saved = setCalls[0];
  expect(saved.panel_id).toBe(WRITE.p0.id);
  expect(saved.lines[0].text).toBe(SAVED_TEXT); // byte-exact, no trim
  expect(saved.lines[0].seconds).toBe(4.5);
  expect(saved.lines[0].speed).toBe(1.75); // the typed number, not the string

  // A second save answers 422 with a bounded-speed refusal; the sentence is drawn verbatim.
  // The client-side values stay valid so the refusal is the server's, never a local validation.
  setRefusal = true;
  // A successful save refreshes the read and the panel is rebuilt from `storyboards.get`. The
  // rebuilt editor seeds from that read, so it comes back showing the SAVED line — not empty, as
  // it did when the editor opened blank. Wait for the rebuild to land, or the refetch would wipe
  // the values typed below and the save would refuse before it reached the server.
  await page.waitForFunction(
    (line) => (window.__walkGame.ui().values["vo-0-text"] ?? "") === line,
    SAVED_LINE,
    { timeout: t(20_000) },
  );
  await clearAndType(page, "vo-0-text", SAVED_TEXT);
  await clearAndType(page, "vo-0-seconds", "4.5");
  await clearAndType(page, "vo-0-speed", "1.75");
  for (let attempt = 0; attempt < 20 && setCalls.length < 2; attempt += 1) {
    await clickKey(page, "vo-0-save");
    await page.waitForTimeout(250);
  }
  expect(setCalls.length).toBeGreaterThan(1);
  await expect
    .poll(async () => writeOutcome(page), { timeout: t(30_000) })
    .toContain("speed 2.5 is outside 0.5-2.0");
});

test("SB.5 the audition is bounded to 240 characters and persists nothing", async ({ page }) => {
  const speechCalls: any[] = [];
  const setCalls: any[] = [];

  await page.route("**/api/actions/storyboards.get/invocations", (route: any) =>
    output(route, WRITE_BOOK_LONG),
  );
  await page.route("**/api/actions/produce.speech/invocations", async (route: any) => {
    speechCalls.push(route.request().postDataJSON()?.input);
    return output(route, { mime: "audio/wav", seconds: 9.5 });
  });
  await page.route("**/api/actions/vo_lines.set/invocations", async (route: any) => {
    setCalls.push(route.request().postDataJSON()?.input);
    return output(route, WRITE_BOOK);
  });

  await page.goto("/");
  await signedIn(page);
  await openDest(page, `/storyboards/${BOARD_ID}`);
  await settle(page, 1);
  await waitForKey(page, "vo-0-audition");
  await waitForKey(page, "vo-0-text");

  // Panel 0's line is longer than the audition's bound. The editor opens on the panel's saved
  // line (the screen seeds it from `vo_lines`), so the long line is already in the field the
  // audition reads — retyping 241 characters at ~2.9 s each is what timed this scenario out
  // (run 48515389534). Asserting the seed is also the stronger check: it proves the field shows
  // what the read delivered rather than what the test typed.
  await expect
    .poll(async () => fieldValue(page, "vo-0-text"), { timeout: t(20_000) })
    .toBe(LONG_VO);
  await clickKey(page, "vo-0-audition");
  await expect.poll(() => speechCalls.length, { timeout: t(20_000) }).toBeGreaterThan(0);
  const spoken = speechCalls[0].text as string;
  expect(spoken).toHaveLength(240);
  expect(spoken).toBe(LONG_VO.slice(0, 240));
  expect(LONG_VO.startsWith(spoken)).toBe(true);

  // Auditioning is a read: that click saved no line. The speech request was observed above;
  // give the response one bounded settle so a stray save fired on it cannot slip past the
  // assertion (the screen's outcome line is painted from the same response).
  await page.waitForTimeout(t(1_500));
  expect(setCalls).toEqual([]);
});
