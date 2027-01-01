import { expect, test, type Page } from "@playwright/test";
import { placement } from "./panel";
import { t } from "./timeouts";

// D1 (issue #1387): the board destination at product depth, against the real conveyor server
// behind the host's `/api` proxy (e2e/server.mjs → WALK_API).
//
//   @verify=P2.1 the board renders its lanes and cards
//   @verify=P2.2 a move carries If-Match and lands
//   @verify=P2.3 a stale version is refused verbatim and the board refetches
//   @verify=P2.4 archive is destructively gated
//   @verify=P2.5 live updates refetch the board
//   @verify=P3.1 an empty lane is named
//   @verify=P3.2 a failed read is shown verbatim
//   @verify=P3.3 an ungranted action draws no control
//
// The board is seeded through the real action contract (`projects.create` gives a project its
// board, the template's lanes and a start card); nothing is a fixture of the page. The spec
// drives the game's own keyed controls through UI picking (`ui().nodes`) and reads the board's
// published state (`destinations().board`).

type Rect = [number, number, number, number];

type BoardCard = {
  id: string;
  name: string;
  list_id: string | null;
  version: number | null;
  status: string | null;
  card_type_code: string | null;
};

type BoardLane = {
  id: string;
  name: string;
  version: number | null;
  cards: BoardCard[];
};

type BoardActionView = {
  action: string;
  row: string;
  state: "loading" | "ready" | "error";
  destructive: boolean;
  move_to: string | null;
  attempts: number;
  outcome: string | null;
};

type Destinations = {
  open: string | null;
  path: string | null;
  title: string | null;
  level: number | null;
  reads: { action: string; title: string; status: string; rows: number; error: string | null }[];
  board: { lanes: BoardLane[]; action: BoardActionView | null } | null;
  writes: number;
};

type Platform = {
  status: "booting" | "signed-out" | "signed-in" | "error";
  manifestCount: number;
  tenant: { id: string; slug: string } | null;
};

declare global {
  interface Window {
    __walkGame: {
      destinations: () => Destinations;
      platform: () => Platform;
      ui: () => { nodes: Record<string, Rect> };
    };
  }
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

async function waitForKey(page: Page, key: string): Promise<Rect> {
  await page.waitForFunction(
    (name) => window.__walkGame.ui().nodes[name] !== undefined,
    key,
    { timeout: t(15_000) },
  );
  return page.evaluate((name) => window.__walkGame.ui().nodes[name], key);
}

async function clickRect(page: Page, rect: Rect): Promise<void> {
  const [x, y, width, height] = rect;
  const canvas = await page.locator("#walk-game-canvas").boundingBox();
  expect(canvas).not.toBeNull();
  const pointX = canvas!.x + x + width / 2;
  const pointY = canvas!.y + y + height / 2;
  // A rect that does not fit the viewport is a coordinate-space defect, never a click to send:
  // run 47428364105's clicked rectangles sat at the canvas's right edge (x=1280 of 1280) and the
  // event never reached the canvas — the silent 240 s timeout this guard turns into one error.
  if (
    pointX < canvas!.x ||
    pointX >= canvas!.x + canvas!.width ||
    pointY < canvas!.y ||
    pointY >= canvas!.y + canvas!.height
  ) {
    const facts = await page.evaluate(() => ({
      dpr: window.devicePixelRatio,
      innerWidth: window.innerWidth,
      innerHeight: window.innerHeight,
    }));
    throw new Error(
      `refusing a click outside the canvas: rect=${JSON.stringify(rect)} point=(${pointX},${pointY}) ` +
        `canvas=(${canvas!.x},${canvas!.y},${canvas!.width},${canvas!.height}) ` +
        `dpr=${facts.dpr} inner=(${facts.innerWidth},${facts.innerHeight})`,
    );
  }
  // A UI click must span frames: Bevy computes the hover map between events.
  await page.mouse.move(pointX, pointY);
  await page.waitForTimeout(120);
  await page.mouse.down();
  await page.waitForTimeout(120);
  await page.mouse.up();
}

/** Brings a keyed control into the panel's visible band (the panel scrolls). */
async function ensureVisible(page: Page, key: string): Promise<Rect> {
  const canvas = await page.locator("#walk-game-canvas").boundingBox();
  expect(canvas).not.toBeNull();
  for (let attempt = 0; attempt < 12; attempt++) {
    const { rect, top: band } = await placement(page, key, { edge: 64, timeout: t(15_000) });
    const top = rect[1];
    const bottom = rect[1] + rect[3];
    if (top >= band && bottom <= canvas!.height - 8) return rect;
    const delta =
      bottom > canvas!.height - 8
        ? Math.min(bottom - (canvas!.height - 60), 360)
        : -Math.min(band - top + 40, 360);
    await page.mouse.move(canvas!.x + 40, canvas!.y + canvas!.height / 2);
    await page.mouse.wheel(0, delta);
    await page.waitForTimeout(120);
  }
  return waitForKey(page, key);
}

async function clickKey(page: Page, key: string): Promise<void> {
  let rect = await ensureVisible(page, key);
  // The re-laid panel republishes its rectangles for a frame or two; a rect read mid-relayout
  // is the P4/P5 lesson (tenant.spec.ts settled it first): hold the click until two consecutive
  // reads agree.
  for (let attempt = 0; attempt < 8; attempt += 1) {
    await page.waitForTimeout(80);
    const next = await waitForKey(page, key);
    if (next.every((value, index) => value === rect[index])) break;
    rect = next;
  }
  await clickRect(page, rect);
}

async function typeInto(page: Page, key: string, text: string): Promise<void> {
  await clickKey(page, key);
  await page.keyboard.type(text);
}

async function signedIn(page: Page): Promise<void> {
  await waitForBridge(page);
  const status = (await page.evaluate(() => window.__walkGame.platform())).status;
  if (status === "signed-in") return;
  await clickKey(page, "platform.signin");
  // The dev sign-in reloads the page: the game is briefly absent, so the predicate must
  // tolerate it (the same rule as waitForBridge).
  await page.waitForFunction(
    () => {
      const bridge = window.__walkGame?.platform?.();
      return bridge !== undefined && bridge.status === "signed-in" && bridge.manifestCount > 0;
    },
    undefined,
    { timeout: t(20_000) },
  );
}

async function navigate(page: Page, hash: string): Promise<void> {
  await page.evaluate((value) => {
    window.location.hash = value;
  }, hash);
}

async function destinations(page: Page): Promise<Destinations> {
  return page.evaluate(() => window.__walkGame.destinations());
}

// ── seeding through the real action contract ────────────────────────────────────────────

async function activeTenant(page: Page): Promise<string> {
  const me = (await (await page.request.get("/api/me")).json()) as {
    active_tenant?: { tenant_id: string };
  };
  expect(me.active_tenant?.tenant_id, "the dev principal needs an active tenant").toBeTruthy();
  return me.active_tenant!.tenant_id;
}

async function invoke(
  page: Page,
  action: string,
  input: unknown,
  ifMatch?: number,
): Promise<any> {
  const headers: Record<string, string> = {
    "content-type": "application/json",
    "x-active-tenant": await activeTenant(page),
    "idempotency-key": `e2e-${action}-${Date.now()}-${Math.floor(Math.random() * 1e6)}`,
  };
  if (ifMatch !== undefined) headers["if-match"] = String(ifMatch);
  const response = await page.request.post(`/api/actions/${action}/invocations`, {
    headers,
    data: { input },
  });
  const body = await response.text();
  expect(response.ok(), `${action}: ${response.status()} ${body}`).toBe(true);
  return (JSON.parse(body) as { output: unknown }).output;
}

type Seeded = {
  boardId: string;
  lanes: { id: string; name: string; kind: string; version: number }[];
  cards: BoardCard[];
};

/** Creates a project through `projects.create` (it is born with its board, lanes and a card). */
async function seedBoard(page: Page): Promise<Seeded> {
  // A project with no project type has no legal move (the matrix refuses with
  // `card-move-not-allowed`), so the seed takes the tenant's live type.
  const catalogues = (await invoke(page, "catalogues.list", {
    kind: "project_type",
    include_inactive: false,
    limit: 50,
  })) as { items?: { code: string }[] } | { code: string }[];
  const types = Array.isArray(catalogues) ? catalogues : (catalogues.items ?? []);
  const projectType = types[0]?.code;
  expect(projectType, "the tenant needs a live project type").toBeTruthy();
  const project = (await invoke(page, "projects.create", {
    title: `Board depth e2e ${Date.now()}`,
    test_row: true,
    project_type_code: projectType,
  })) as { id: string };
  const view = (await invoke(page, "projects.get", { id: project.id })) as {
    boards: { id: string }[];
  };
  const boardId = view.boards?.[0]?.id;
  expect(boardId, "projects.create must give the project a board").toBeTruthy();
  const board = (await (await page.request.get(`/api/boards/${boardId}`)).json()) as {
    lists: { list: { id: string; name: string; kind: string; version: number } }[];
  };
  const lanes = (board.lists ?? []).map((entry) => entry.list ?? (entry as never));
  expect(lanes.length, "the template must give the board lanes").toBeGreaterThanOrEqual(3);
  const pageOfCards = (await (
    await page.request.get(`/api/boards/${boardId}/cards?limit=200`)
  ).json()) as { items: BoardCard[] };
  const cards = pageOfCards.items ?? [];
  expect(cards.length, "projects.create seeds a start card").toBeGreaterThanOrEqual(1);
  return { boardId, lanes, cards };
}

async function openBoard(page: Page, boardId: string): Promise<Destinations> {
  await navigate(page, `#/floor/4/dest/board/${boardId}`);
  await page.waitForFunction(
    (want) => window.__walkGame.destinations().open === want,
    `/board/${boardId}`,
    { timeout: t(20_000) },
  );
  await page.waitForFunction(
    () => {
      const state = window.__walkGame.destinations();
      return (
        state.board !== null &&
        state.board.lanes.length > 0 &&
        state.reads.length === 6 &&
        state.reads.slice(0, 2).every((read) => read.status === "ready") &&
        state.reads.every((read) => read.status !== "idle" && read.status !== "loading")
      );
    },
    undefined,
    { timeout: t(60_000) },
  );
  return destinations(page);
}

/** The lane a card currently sits in. */
function laneOf(state: Destinations, cardId: string): BoardLane | undefined {
  return state.board?.lanes.find((lane) => lane.cards.some((card) => card.id === cardId));
}

function cardOf(state: Destinations, cardId: string): BoardCard | undefined {
  for (const lane of state.board?.lanes ?? []) {
    const card = lane.cards.find((row) => row.id === cardId);
    if (card) return card;
  }
  return undefined;
}

test.describe.configure({ mode: "serial" });

test("P2.1/P3.1 the board renders its lanes and cards, and an empty lane is named", async ({
  page,
}) => {
  await page.goto("/");
  await signedIn(page);
  const seeded = await seedBoard(page);
  const state = await openBoard(page, seeded.boardId);

  expect(state.title).toBe("Board");
  const lanes = state.board!.lanes;
  expect(lanes.length).toBe(seeded.lanes.length);
  expect(lanes.map((lane) => lane.id)).toEqual(seeded.lanes.map((lane) => lane.id));

  // Every seeded card is under the lane its list_id names, with its version.
  for (const card of seeded.cards) {
    const lane = laneOf(state, card.id);
    expect(lane, `card ${card.name} must render under its lane`).toBeTruthy();
    expect(lane!.id).toBe(card.list_id);
    const rendered = cardOf(state, card.id)!;
    expect(rendered.version).toBe(card.version);
    // The card's own keyed node and its action controls are drawn.
    await waitForKey(page, `dest.board.card.${card.id}`);
    await waitForKey(page, `dest.board.card.${card.id}.cards.move`);
    await waitForKey(page, `dest.board.card.${card.id}.cards.update`);
  }

  // The start card's lane is not empty; another lane is — and that lane names it.
  const occupied = seeded.cards[0].list_id;
  const empty = lanes.find((lane) => lane.id !== occupied && lane.cards.length === 0);
  expect(empty, "the template leaves at least one lane empty").toBeTruthy();
  await waitForKey(page, `dest.board.empty.${empty!.id}`);
});

test("P2.2 a move carries If-Match and lands in the target lane", async ({ page }) => {
  const captured: { pathname: string; headers: Record<string, string>; body: string | null }[] =
    [];
  page.on("request", (request) => {
    const url = new URL(request.url());
    if (url.pathname.startsWith("/api/actions/")) {
      captured.push({
        pathname: url.pathname,
        headers: request.headers(),
        body: request.postData(),
      });
    }
  });

  await page.goto("/");
  await signedIn(page);
  const seeded = await seedBoard(page);
  const state = await openBoard(page, seeded.boardId);
  const card = seeded.cards[0];
  const target = state.board!.lanes.find(
    (lane) => lane.id !== card.list_id && lane.cards.length === 0 && lane.id !== seeded.lanes.find((row) => row.kind === "archive")?.id,
  );
  expect(target, "an empty non-archive lane to move into").toBeTruthy();

  await clickKey(page, `dest.board.card.${card.id}.cards.move`);
  await page.waitForFunction(
    (cardId) => {
      const action = window.__walkGame.destinations().board?.action;
      return action !== null && action !== undefined && action.action === "cards.move" && action.row === cardId;
    },
    card.id,
    { timeout: t(15_000) },
  );
  await clickKey(page, `dest.board.move.${target!.id}`);

  await page.waitForFunction(
    ({ cardId, laneId }) => {
      const board = window.__walkGame.destinations().board;
      return board?.lanes.some(
        (lane) => lane.id === laneId && lane.cards.some((row) => row.id === cardId),
      );
    },
    { cardId: card.id, laneId: target!.id },
    { timeout: t(20_000) },
  );
  const moved = await destinations(page);
  const landed = cardOf(moved, card.id)!;
  expect(landed.list_id).toBe(target!.id);
  expect(landed.version).toBe((card.version ?? 0) + 1);

  const request = captured.find(
    (entry) => entry.pathname === "/api/actions/cards.move/invocations",
  );
  expect(request, "cards.move must be invoked").toBeTruthy();
  expect(request!.headers["if-match"]).toBe(String(card.version));
  const input = JSON.parse(request!.body!).input;
  expect(input.id).toBe(card.id);
  expect(input.list_id).toBe(target!.id);
});

test("P2.3 a stale version is refused verbatim and the board refetches", async ({ page }) => {
  // The stream would refetch the board between the external update and the click (and so hide
  // the stale version); the scenario is the stale write, so the live half is parked.
  await page.route(/\/api\/events/, (route) => route.abort());

  await page.goto("/");
  await signedIn(page);
  const seeded = await seedBoard(page);
  const state = await openBoard(page, seeded.boardId);
  const card = seeded.cards[0];
  const target = state.board!.lanes.find(
    (lane) => lane.id !== card.list_id && lane.cards.length === 0,
  );
  expect(target).toBeTruthy();

  // Someone else writes the card after the board read it: the held version is now stale.
  await invoke(page, "cards.update", { id: card.id, name: `${card.name} (moved on)` }, card.version ?? undefined);

  await clickKey(page, `dest.board.card.${card.id}.cards.move`);
  await page.waitForFunction(
    () => window.__walkGame.destinations().board?.action?.action === "cards.move",
    undefined,
    { timeout: t(15_000) },
  );
  await clickKey(page, `dest.board.move.${target!.id}`);

  await page.waitForFunction(
    () => {
      const outcome = window.__walkGame.destinations().board?.action?.outcome ?? "";
      return outcome.includes("precondition") || outcome.includes("412");
    },
    undefined,
    { timeout: t(20_000) },
  );
  // The board refetched to the current rows: the external rename and its version are shown.
  await page.waitForFunction(
    ({ cardId, version }) => {
      const board = window.__walkGame.destinations().board;
      for (const lane of board?.lanes ?? []) {
        const row = lane.cards.find((card) => card.id === cardId);
        if (row) return row.version === version;
      }
      return false;
    },
    { cardId: card.id, version: (card.version ?? 0) + 1 },
    { timeout: t(20_000) },
  );
});

test("P2.4 archive is destructively gated", async ({ page }) => {
  const archiveRequests: { headers: Record<string, string>; body: string | null }[] = [];
  page.on("request", (request) => {
    const url = new URL(request.url());
    if (url.pathname === "/api/actions/cards.archive/invocations") {
      archiveRequests.push({ headers: request.headers(), body: request.postData() });
    }
  });

  await page.goto("/");
  await signedIn(page);
  const seeded = await seedBoard(page);
  const state = await openBoard(page, seeded.boardId);
  const card = seeded.cards[0];

  await clickKey(page, `dest.board.card.${card.id}.cards.archive`);
  await page.waitForFunction(
    () => window.__walkGame.destinations().board?.action?.action === "cards.archive",
    undefined,
    { timeout: t(15_000) },
  );
  await waitForKey(page, "dest.board.form.submit");
  // The confirmation gate refuses an empty approval id before any request is sent.
  await clickKey(page, "dest.board.form.submit");
  await page.waitForFunction(
    () =>
      (window.__walkGame.destinations().board?.action?.outcome ?? "") ===
      "an approval id is required for a destructive action",
    undefined,
    { timeout: t(10_000) },
  );
  expect(archiveRequests.length, "an empty approval id must refuse before any request").toBe(0);

  await typeInto(page, "dest.board.form.approval_id", "approval-d1-e2e");
  await clickKey(page, "dest.board.form.submit");
  await page.waitForFunction(
    () =>
      (window.__walkGame.destinations().board?.action?.outcome ?? "") !== "" &&
      (window.__walkGame.destinations().board?.action?.outcome ?? "") !==
        "an approval id is required for a destructive action",
    undefined,
    { timeout: t(20_000) },
  );
  expect(archiveRequests.length, "the gated write must reach the server").toBe(1);
  expect(archiveRequests[0].headers["if-match"]).toBe(String(card.version));
  const body = JSON.parse(archiveRequests[0].body!) as { approval_id?: string };
  expect(body.approval_id).toBe("approval-d1-e2e");
  expect(state.board!.lanes.length).toBeGreaterThan(0);
});

test("P2.5 live updates refetch the board", async ({ page }) => {
  await page.goto("/");
  await signedIn(page);
  const seeded = await seedBoard(page);
  await openBoard(page, seeded.boardId);
  const state = await destinations(page);

  // A card created outside the board (the action contract directly) arrives over the stream.
  const types = (await invoke(page, "card_types.list", {})) as
    | { code: string }[]
    | { items?: { code: string }[] };
  const rows = Array.isArray(types) ? types : (types.items ?? []);
  const code = rows[0]?.code;
  expect(code, "the tenant needs a card type to create a card").toBeTruthy();
  const lane = state.board!.lanes.find((row) => row.cards.length > 0) ?? state.board!.lanes[0];
  const name = `Live card ${Date.now()}`;
  await invoke(page, "cards.create", {
    board_id: seeded.boardId,
    list_id: lane.id,
    name,
    card_type_code: code,
  });

  await page.waitForFunction(
    (wanted) => {
      const board = window.__walkGame.destinations().board;
      return board?.lanes.some((lane) => lane.cards.some((card) => card.name === wanted));
    },
    name,
    { timeout: t(30_000) },
  );
});

test("P3.2 a failed board read is shown verbatim", async ({ page }) => {
  await page.route(/\/api\/boards\/[^/?]+(\?.*)?$/, async (route) => {
    if (route.request().method() !== "GET") {
      await route.fallback();
      return;
    }
    await route.fulfill({
      status: 500,
      contentType: "application/problem+json",
      body: JSON.stringify({
        type: "internal",
        title: "Internal error",
        status: 500,
        detail: "synthetic board failure",
      }),
    });
  });

  await page.goto("/");
  await signedIn(page);
  const missing = "00000000-0000-4000-8000-00000000d1d1";
  await navigate(page, `#/floor/4/dest/board/${missing}`);
  await page.waitForFunction(
    (want) => window.__walkGame.destinations().open === want,
    `/board/${missing}`,
    { timeout: t(20_000) },
  );
  await page.waitForFunction(
    () => {
      const reads = window.__walkGame.destinations().reads;
      return (
        reads.length === 6 &&
        reads[0]?.status === "error" &&
        reads.every((read) => read.status !== "idle" && read.status !== "loading")
      );
    },
    undefined,
    { timeout: t(30_000) },
  );
  const state = await destinations(page);
  expect(state.reads[0].status).toBe("error");
  expect(state.reads[0].error ?? "").toContain("synthetic board failure");
});

test("P3.3 an ungranted action draws no control", async ({ page }) => {
  await page.route(
    (url) => url.pathname === "/api/actions",
    async (route) => {
      const response = await route.fetch();
      const body = (await response.json()) as { actions?: { name: string }[] };
      body.actions = (body.actions ?? []).filter((action) => action.name !== "cards.move");
      await route.fulfill({ response, json: body });
    },
  );

  await page.goto("/");
  await signedIn(page);
  const seeded = await seedBoard(page);
  const state = await openBoard(page, seeded.boardId);
  const card = seeded.cards[0];
  expect(state.board!.lanes.length).toBeGreaterThan(0);

  // Edit is still drawn; Move is absent — not disabled, absent.
  await waitForKey(page, `dest.board.card.${card.id}.cards.update`);
  const keys = await page.evaluate(() => Object.keys(window.__walkGame.ui().nodes));
  expect(keys.some((key) => key.endsWith(".cards.move"))).toBe(false);
});
