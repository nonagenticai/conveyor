import { expect, test, type Page } from "@playwright/test";
import { readFileSync } from "node:fs";
import { t } from "./timeouts";

// The storyboard destination in the Bevy client (conveyor#1839, blocked-by #1804). The list
// reads `storyboards.list`, the detail reads `storyboards.get` with the route's id; a missing
// action is the plan gate naming it, never an empty tenant; the server's refusal is drawn
// verbatim. The panel-level edits, approvals, the per-line save and the audition are the
// review screen's until the write half lands — this spec proves the destination and its reads.
//
//   @verify=SB.1 the two routes are registered and the census agrees (the catalog + --check --game)
//   @verify=SB.2 the ordered panels and the per-line voice-over render from the reads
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
      ui: () => { nodes: Record<string, Rect> };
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
    if (top >= 64 && bottom <= canvas!.height - 8) return rect;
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
