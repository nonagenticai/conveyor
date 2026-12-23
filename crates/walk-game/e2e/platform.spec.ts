import { expect, test, type Page } from "@playwright/test";
import { t } from "./timeouts";

// P5 (issue #1283, plan §7.1 `bevy/platform`, F-UI6): the game talks to the server through the
// thin bridge in `web/platform.js`.
//
//   @verify=P5.1 the player signs in; `/api/me` loads; no token is written to storage or a URL
//   @verify=P5.2 a read and a write round-trip with the contract's headers, then the read model
//                is refetched
//   @verify=P5.3 the stream updates the screen; back/forward restores the room and its sheet
//
// The suite runs against the real conveyor server behind the host's `/api` proxy
// (`e2e/server.mjs`, WALK_API): the manifest, the refusals and the SSE frames are the server's,
// not a fixture's. The reads it drives are the real `decisions.list` / `decisions.create` /
// `decisions.update` actions from the frozen action contract, and the panel's every click goes
// through UI picking at the rectangle the app itself publishes (`ui().nodes`).

type Rect = [number, number, number, number];

type Platform = {
  version: number;
  status: "booting" | "signed-out" | "signed-in" | "error";
  authMode: "dev" | "oidc" | "none";
  tokenInMemory: boolean;
  principal: { displayName: string; subject: string } | null;
  tenant: { id: string; slug: string } | null;
  manifestCount: number;
  listed: number;
  decisions: { id: string; title: string; version: number }[];
  selected: { id: string; title: string; version: number } | null;
  route: { hash: string; level: number | null; room: string | null };
  sse: { topic: string | null; frames: number; last: string; lastId: string; open: boolean };
  problem: { status: number; kind: string; text: string } | null;
  error: string | null;
  writes: number;
};

type Ui = { nodes: Record<string, Rect> };

type GameState = {
  floor: number;
  selected: string | null;
  sheetOpen: boolean;
  frame: number;
};

type Captured = {
  method: string;
  pathname: string;
  headers: Record<string, string>;
  body: string | null;
};

declare global {
  interface Window {
    __walkGame: {
      state: () => GameState;
      roomScreen: (id: string) => { x: number; y: number } | null;
      platform: () => Platform;
      ui: () => Ui;
    };
  }
}

async function waitForBridge(page: Page): Promise<void> {
  // `platform_json()` is `{}` until the first published frame, so a status that is merely
  // "not booting" can be an empty snapshot: wait for a settled word, not for an absence.
  await page.waitForFunction(
    () => {
      const game = window.__walkGame;
      if (game === undefined || game.platform === undefined) return false;
      const status = game.platform().status;
      return status === "signed-out" || status === "signed-in" || status === "error";
    },
    undefined,
    { timeout: t(20_000) },
  );
}

async function platform(page: Page): Promise<Platform> {
  return page.evaluate(() => window.__walkGame.platform());
}

/** Waits for a keyed control to be laid out (the panel rebuilds a frame after a state move). */
async function waitForKey(page: Page, key: string): Promise<Rect> {
  await page.waitForFunction(
    (name) => window.__walkGame.ui().nodes[name] !== undefined,
    key,
    { timeout: t(10_000) },
  );
  return page.evaluate((name) => window.__walkGame.ui().nodes[name], key);
}

/** Waits for the page to render one more animation frame (the game's own loop drives rAF). */
async function nextFrame(page: Page): Promise<void> {
  await page.evaluate(
    () => new Promise<void>((resolve) => requestAnimationFrame(() => resolve())),
  );
}

/** Clicks a keyed control at the rectangle the app publishes for it. */
async function clickKey(page: Page, key: string): Promise<void> {
  // The gesture spans rendered frames: Bevy computes the hover map between events, so a move,
  // a down and an up in one frame never reach the button (measured in P4's ui spec). A genuine
  // stream event rebuilds the panel; the helpers below re-read the rectangle one frame later,
  // and `clickKeyUntil` covers a press that a rebuild still swallows.
  await waitForKey(page, key);
  await nextFrame(page);
  const [x, y, width, height] = (await waitForKey(page, key)) as Rect;
  const canvas = await page.locator("#walk-game-canvas").boundingBox();
  expect(canvas).not.toBeNull();
  const cx = canvas!.x + x + width / 2;
  const cy = canvas!.y + y + height / 2;
  await page.mouse.move(cx, cy);
  await nextFrame(page);
  await page.mouse.move(cx + 1, cy);
  await nextFrame(page);
  await page.mouse.down();
  await nextFrame(page);
  await page.mouse.up();
  // The dev sign-in navigates (cookie, then a reload); a frame wait after a navigating click
  // can race the new document's execution context. The caller's next wait re-establishes the
  // bridge on the new document, so a torn-down context here is pacing, not a failed step.
  await nextFrame(page).catch(() => undefined);
}

/**
 * Clicks a keyed control until the invocation it should send has left. The panel rebuilds on
 * every SSE frame (`touch()`), so a press and a release that straddle a rebuild are lost —
 * measured in runs 47540069521 and 47557160816 (frames p50 1.1–1.4 s) at the panel's edit
 * button. `sent` reads the captured requests, so a retry fires only when the previous click
 * provably sent nothing: it can never double-invoke the write.
 */
async function clickKeyUntil(page: Page, key: string, sent: () => boolean): Promise<void> {
  for (let attempt = 0; attempt < 3; attempt += 1) {
    await clickKey(page, key);
    for (let wait = 0; wait < 3; wait += 1) {
      await nextFrame(page);
      if (sent()) return;
    }
  }
}

/** Signs in through the panel's own button (the dev cookie, then the reload). */
async function signIn(page: Page): Promise<void> {
  await waitForBridge(page);
  const before = await platform(page);
  expect(before.status).toBe("signed-out");
  await clickKey(page, "platform.signin");
  // Signed in is the status flip; the session is loaded when the manifest is.
  await page.waitForFunction(
    () => {
      const bridge = window.__walkGame?.platform?.();
      return bridge !== undefined && bridge.status === "signed-in" && bridge.manifestCount > 0;
    },
    undefined,
    { timeout: t(20_000) },
  );
}

function capture(page: Page): Captured[] {
  const captured: Captured[] = [];
  page.on("request", (request) => {
    const url = new URL(request.url());
    if (url.pathname.startsWith("/api/")) {
      captured.push({
        method: request.method(),
        pathname: url.pathname,
        headers: request.headers(),
        body: request.postData(),
      });
    }
  });
  return captured;
}

test("P5.1 the player signs in and the principal loads without persisting a token", async ({
  page,
}) => {
  const errors: string[] = [];
  page.on("console", (message) => {
    if (message.type() === "error") errors.push(message.text());
  });
  page.on("pageerror", (error) => errors.push(String(error)));
  const captured = capture(page);

  await page.goto("/");
  await waitForBridge(page);

  const before = await platform(page);
  // The origin names the game's own client id and enables the dev door (`/config.json`).
  expect(before.authMode).toBe("dev");
  expect(before.status).toBe("signed-out");
  expect(before.principal).toBeNull();
  expect(before.tokenInMemory).toBe(false);

  await clickKey(page, "platform.signin");
  // Signed in is the status flip; the session is loaded when the manifest is.
  await page.waitForFunction(
    () => {
      const bridge = window.__walkGame?.platform?.();
      return bridge !== undefined && bridge.status === "signed-in" && bridge.manifestCount > 0;
    },
    undefined,
    { timeout: t(20_000) },
  );

  const after = await platform(page);
  expect(after.principal!.displayName).toBe("Alice");
  expect(after.principal!.subject).toBe("dev:alice");
  expect(after.tenant!.slug).toBe("dev-a");
  expect(after.manifestCount).toBeGreaterThan(100);
  // The dev session's credential is the server's HttpOnly-free cookie, not a bearer: the
  // bridge holds no token at all, so there is nothing it could have persisted.
  expect(after.tokenInMemory).toBe(false);
  const me = captured.find((request) => request.pathname === "/api/me");
  expect(me, "the bridge must read /api/me").toBeTruthy();
  // The dev session's credential is the cookie: no bearer is held, so none is sent.
  expect(me!.headers["authorization"]).toBeUndefined();
  // The manifest read happens after `/api/me`, so it carries the resolved tenant.
  const manifest = captured.find((request) => request.pathname === "/api/actions");
  expect(manifest, "the bridge must read the manifest").toBeTruthy();
  expect(manifest!.headers["x-active-tenant"]).toBe(after.tenant!.id);
  expect(manifest!.headers["authorization"]).toBeUndefined();

  // Nothing token-shaped reached storage or the address bar.
  const stored = await page.evaluate(() => {
    const dump = (storage: Storage) =>
      Object.keys(storage)
        .map((key) => `${key}=${storage.getItem(key) ?? ""}`)
        .join("&");
    return { session: dump(sessionStorage), local: dump(localStorage), href: location.href };
  });
  expect(stored.session).not.toMatch(/access_token|bearer|eyJ/);
  expect(stored.local).not.toMatch(/access_token|bearer|eyJ/);
  expect(stored.href).not.toMatch(/token=|code=/);
  expect(errors).toEqual([]);
});

test("P5.2 a read and a write round-trip with the contract's headers", async ({ page }) => {
  const captured = capture(page);
  await page.goto("/");
  await signIn(page);

  const before = await platform(page);
  const listedBefore = before.listed;

  // The primary write: the panel's own button, through the action contract.
  await clickKey(page, "platform.create");
  await page.waitForFunction(() => window.__walkGame.platform().writes === 1, undefined, {
    timeout: t(20_000),
  });
  const create = captured.find(
    (request) => request.pathname === "/api/actions/decisions.create/invocations",
  );
  expect(create, "decisions.create must be invoked").toBeTruthy();
  const input = JSON.parse(create!.body!).input;
  // The refetch is the proof the screen reloaded its read model: the new row appears in it.
  await page.waitForFunction(
    (title) => window.__walkGame.platform().decisions.some((row) => row.title === title),
    input.title,
    { timeout: t(20_000) },
  );

  const created = await platform(page);
  expect(created.listed).toBeGreaterThanOrEqual(listedBefore);
  expect(create!.method).toBe("POST");
  // The manifest declares decisions.create non-idempotent, so the bridge must send a key.
  expect(create!.headers["idempotency-key"]).toBeTruthy();
  expect(create!.headers["x-active-tenant"]).toBe(created.tenant!.id);
  expect(create!.headers["content-type"]).toBe("application/json");
  expect(input.title).toMatch(/^Bridge decision /);

  // The screen refetched its read model after the write, and the new row is in it.
  const createIndex = captured.indexOf(create!);
  const refetch = captured.findIndex(
    (request, index) =>
      index > createIndex &&
      request.pathname === "/api/actions/decisions.list/invocations",
  );
  expect(refetch, "the read model must be refetched after the write").toBeGreaterThan(createIndex);
  expect(created.decisions.some((row) => row.title === input.title)).toBe(true);
  expect(created.selected!.title).toBe(input.title);

  // The If-Match write: the version the read model holds travels as `if-match`. The stream's
  // replay frame rebuilds the panel, so the click is repeated only while no invocation left.
  await clickKeyUntil(
    page,
    "platform.edit",
    () => captured.some((request) => request.pathname === "/api/actions/decisions.update/invocations"),
  );
  await page.waitForFunction(() => window.__walkGame.platform().writes === 2, undefined, {
    timeout: t(20_000),
  });
  const edit = captured.find(
    (request) => request.pathname === "/api/actions/decisions.update/invocations",
  );
  expect(edit, "decisions.update must be invoked").toBeTruthy();
  expect(edit!.headers["if-match"]).toBe("1");
  expect(JSON.parse(edit!.body!).input.id).toBe(created.selected!.id);
  // The refetch after the write is what moves the row to its new version.
  await page.waitForFunction(
    (id) =>
      window.__walkGame
        .platform()
        .decisions.some((row) => row.id === id && row.version === 2),
    created.selected!.id,
    { timeout: t(20_000) },
  );
  const updated = await platform(page);
  const row = updated.decisions.find((item) => item.id === created.selected!.id);
  expect(row!.version).toBe(2);
  expect(row!.title).toBe(`${input.title} (edited)`);
  expect(updated.problem).toBeNull();
});

test("P5.3 the stream updates the screen and history restores the room and sheet", async ({
  page,
}) => {
  const captured = capture(page);
  await page.goto("/");
  await signIn(page);

  // Subscribe: the create opens a stream on the new record's own topic.
  await clickKey(page, "platform.create");
  await page.waitForFunction(
    () => {
      const bridge = window.__walkGame.platform();
      return bridge.writes === 1 && bridge.sse.open && bridge.sse.frames >= 1;
    },
    undefined,
    { timeout: t(20_000) },
  );
  const subscribed = await platform(page);
  expect(subscribed.sse.topic).toMatch(/^governed_asset:/);
  // The replay delivered the created frame before the live boundary.
  expect(subscribed.sse.last).toBe("governed_asset.created");

  // The topic updates live: the If-Match write emits governed_asset.updated on the stream.
  const frames = subscribed.sse.frames;
  await clickKeyUntil(
    page,
    "platform.edit",
    () => captured.some((request) => request.pathname === "/api/actions/decisions.update/invocations"),
  );
  await page.waitForFunction(
    (count) => {
      const bridge = window.__walkGame.platform();
      return bridge.sse.frames > count && bridge.sse.last === "governed_asset.updated";
    },
    frames,
    { timeout: t(20_000) },
  );
  const live = await platform(page);
  expect(live.sse.lastId).not.toBe("");

  // The world is the other half of the bridge: floor and room are history entries.
  await page.evaluate(() => window.__walkGame.state());
  await page.waitForFunction(() => window.__walkGame.state().frame > 10);
  const start = await page.evaluate(() => window.__walkGame.state());
  const floorLevel = start.floor;

  const canvas = await page.locator("#walk-game-canvas").boundingBox();
  expect(canvas).not.toBeNull();
  await page.mouse.click(canvas!.x + 100, canvas!.y + canvas!.height - 60);
  await page.keyboard.press("Escape");

  // Open a room's sheet by clicking the desk at the point the app computes for it. The room
  // is chosen so its desk is not under the bridge panel: UI picking is above the world's, so a
  // click there would press the panel instead of the desk.
  const panelBottom = await page.evaluate(() => {
    const nodes = window.__walkGame.ui().nodes;
    const rect = nodes["platform.create"] ?? nodes["platform.signin"];
    return rect === undefined ? 0 : rect[1] + rect[3];
  });
  let room: string | null = null;
  let point: { x: number; y: number } | null = null;
  // The trace board is in the foreground and hides the projected centre of
  // WP-101. The projection alone does not establish a clear line of sight.
  for (const candidate of ["cellWP-102", "cellWP-103", "cellWP-101", "op0", "op4", "team0"]) {
    const at = await page.evaluate((id) => window.__walkGame.roomScreen(id), candidate);
    if (at === null) continue;
    // On screen at all: `roomScreen` reports the projection, which can sit outside the canvas
    // for a desk behind the camera's edge (measured 2026-12-04: with the eye-level reference
    // camera `cellWP-103` projects to x = 1648 inside a 1280 px canvas, and clicking there hit
    // nothing at all).
    const onScreen = at.x > 0 && at.x < canvas!.width && at.y > 110 && at.y < canvas!.height;
    if (!onScreen) continue;
    const underPanel = at.x > canvas!.width - 260 && at.y < panelBottom + 20;
    if (underPanel) continue;
    room = candidate;
    point = at;
    break;
  }
  expect(room, "a desk outside the bridge panel must be on screen").not.toBeNull();
  expect(point).not.toBeNull();
  const roomHash = `#/floor/${floorLevel}/room/${room!}`;
  await page.mouse.move(canvas!.x + point!.x, canvas!.y + point!.y);
  await page.waitForTimeout(100);
  await page.mouse.down();
  await page.waitForTimeout(100);
  await page.mouse.up();
  await page.waitForFunction(() => window.__walkGame.state().selected !== null);
  await page.waitForFunction(
    (hash) => location.hash === hash,
    roomHash,
    { timeout: t(10_000) },
  );

  // One storey down: the sheet closes and the URL follows the floor.
  await page.keyboard.press("PageDown");
  await page.waitForFunction((level) => window.__walkGame.state().floor === level + 1, floorLevel);
  await page.waitForFunction(
    (level) => location.hash === `#/floor/${level}`,
    floorLevel + 1,
  );

  // Back restores the room and its sheet; forward returns to the bare floor.
  await page.goBack();
  await page.waitForFunction((level) => window.__walkGame.state().floor === level, floorLevel);
  await page.waitForFunction(
    (selected) => {
      const state = window.__walkGame.state();
      return state.selected === selected && state.sheetOpen;
    },
    room,
    { timeout: t(10_000) },
  );
  expect(await page.evaluate(() => location.hash)).toBe(roomHash);
  const restored = await platform(page);
  expect(restored.route).toEqual({ hash: roomHash, level: floorLevel, room });

  await page.goForward();
  await page.waitForFunction(
    (level) => window.__walkGame.state().floor === level,
    floorLevel + 1,
  );
  await page.waitForFunction(() => {
    const state = window.__walkGame.state();
    return state.selected === null && !state.sheetOpen;
  });
  expect(await page.evaluate(() => location.hash)).toBe(`#/floor/${floorLevel + 1}`);
});
