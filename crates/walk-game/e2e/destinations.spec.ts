import { expect, test, type Page } from "@playwright/test";
import { t } from "./timeouts";
import { readFileSync } from "node:fs";
import { pinned } from "./fixture";

// P6 (issue #1283, plan §7.1 `bevy/destinations`, F-UI5): every census route is a game
// screen; the manifest gates its controls; a primary write round-trips with the contract's
// headers and a refusal is shown with the server's own words.
//
//   @verify=P6.1 every census route opens its screen and every read reaches a settled state
//   @verify=P6.2 a manifest without an action draws no control for it
//   @verify=P6.3 a destination's primary write round-trips; a refusal is verbatim
//
// The suite runs against the real conveyor server behind the host's `/api` proxy
// (`e2e/server.mjs` → WALK_API, default 127.0.0.1:8951), exactly as the platform spec does.
// The screen catalog is read from the committed data file, not retyped here.

type Screen = {
  path: string;
  title: string;
  level?: number;
  reads?: { action?: string; get?: string; title?: string }[];
  write?: { action: string; label: string };
  note?: string;
  console?: boolean;
};

const SCREENS: Screen[] = (
  JSON.parse(
    readFileSync(new URL("../data/screens.json", import.meta.url), "utf8"),
  ) as { screens: Screen[] }
).screens;

type ReadState = {
  action: string;
  title: string;
  status: "idle" | "loading" | "ready" | "denied" | "error";
  rows: number;
  error: string | null;
};

type ActionForm = {
  action: string;
  state: "loading" | "ready" | "error";
  destructive: boolean;
  effect: string;
  attempts: number;
  outcome: string | null;
  fields?: { name: string; required: boolean; kind: string }[];
};

type Destinations = {
  open: string | null;
  path: string | null;
  title: string | null;
  level: number | null;
  reads: ReadState[];
  write: ActionForm | null;
  console: ActionForm | null;
  writes: number;
  subscribed: string | null;
};

type Rect = [number, number, number, number];

type Platform = {
  status: "booting" | "signed-out" | "tenant-required" | "signed-in" | "error";
  manifestCount: number;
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
      return (
        status === "signed-out" ||
        status === "tenant-required" ||
        status === "signed-in" ||
        status === "error"
      );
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
      // Signing in navigates: the predicate runs against the outgoing document for a moment,
      // where `__walkGame` does not exist yet. Returning false polls; throwing aborts the wait.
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
  await page.mouse.move(pointX, pointY);
  await page.waitForTimeout(120);
  await page.mouse.down();
  await page.waitForTimeout(120);
  await page.mouse.up();
}

/**
 * Brings a keyed control into the panel's visible band. The panel scrolls (it is a
 * `ScrollArea`); a control below the fold has a computed rectangle, but a pointer at that
 * rectangle lands outside the clip and is lost. Wheel over the panel's own gutter.
 */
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

/** Types into a keyed text field (the widget's own editing contract). */
async function typeInto(page: Page, key: string, text: string): Promise<void> {
  await clickKey(page, key);
  await page.keyboard.type(text);
}

/** Sets the fragment the way the browser does on a hash link (the bridge listens to it). */
async function navigate(page: Page, hash: string): Promise<void> {
  await page.evaluate((value) => {
    window.location.hash = value;
  }, hash);
}

function keyFor(path: string): string {
  const slug = path.replace(/[^a-zA-Z0-9]/g, "-");
  return `dest.${slug}.write`;
}

async function openScreen(page: Page, screen: Screen, instance?: string): Promise<Destinations> {
  const path = instance ?? screen.path;
  await navigate(page, `#/floor/${screen.level ?? 0}/dest${path}`);
  await page.waitForFunction(
    (want) => window.__walkGame.destinations().open === want,
    path,
    { timeout: t(20_000) },
  );
  return page.evaluate(() => window.__walkGame.destinations());
}

async function settle(page: Page, expectedReads: number): Promise<Destinations> {
  await page.waitForFunction(
    (count) => {
      const state = window.__walkGame.destinations();
      return (
        state.reads.length === count &&
        state.reads.every((read) => read.status !== "idle" && read.status !== "loading") &&
        // The write form's schema arrives on its own request (`actions.describe`), a few
        // milliseconds behind the reads under load. A test that needs it waits here, not after.
        (state.write === null || state.write.state !== "loading")
      );
    },
    expectedReads,
    { timeout: t(90_000) },
  );
  return page.evaluate(() => window.__walkGame.destinations());
}

test("P6.1 every census route opens its screen and every read settles", async ({ page }) => {
  test.setTimeout(t(600_000));
  const errors: string[] = [];
  page.on("console", (message) => {
    // A refused read (the local container serves some ops actions with 403/503) is a fact the
    // screen renders verbatim; the browser's own "Failed to load resource" line is not an app
    // error. Every other console error and every page error is.
    if (message.type() === "error" && !message.text().includes("Failed to load resource")) {
      errors.push(message.text());
    }
  });
  page.on("pageerror", (error) => errors.push(String(error)));

  await page.goto("/");
  await signedIn(page);

  // The literal routes walk the live app; the parameterised ones need a record id and are
  // covered by P6.3's deep link and by the catalog instrument (--check --game).
  const routes = SCREENS.filter((screen) => !screen.path.includes(":"));
  expect(routes.length).toBeGreaterThan(30);
  for (const screen of routes) {
    const state = await openScreen(page, screen);
    expect(state.title, `${screen.path} title`).toBe(screen.title);
    const settled = await settle(page, screen.reads?.length ?? 0);
    for (const read of settled.reads) {
      expect(["ready", "denied", "error"]).toContain(read.status);
    }
  }
  expect(errors).toEqual([]);
});

test("P6.2 a manifest without an action draws no control for it", async ({ page }) => {
  await page.route("**/api/actions", async (route) => {
    const response = await route.fetch();
    const body = (await response.json()) as { actions?: { name: string }[] };
    body.actions = (body.actions ?? []).filter((action) => action.name !== "feedback.create");
    await route.fulfill({ response, json: body });
  });
  await page.goto("/");
  await signedIn(page);

  const screen = SCREENS.find((row) => row.path === "/feedback")!;
  const state = await openScreen(page, screen);
  expect(state.title).toBe("Feedback");
  const settled = await settle(page, screen.reads?.length ?? 0);
  // The read still renders (feedback.list is granted)…
  expect(settled.reads[0].status).toBe("ready");
  // …but the write's control is absent, not disabled: the manifest is the contract.
  expect(settled.write).toBeNull();
  const submit = await page.evaluate(
    (key) => window.__walkGame.ui().nodes[`${key}.submit`] ?? null,
    keyFor(screen.path),
  );
  expect(submit).toBeNull();
});

test("P6.3 a destination's primary write round-trips and a refusal is verbatim", async ({
  page,
}) => {
  test.setTimeout(t(180_000));
  const captured: { pathname: string; headers: Record<string, string> }[] = [];
  const refusals: { pathname: string; body: string }[] = [];
  page.on("request", (request) => {
    const url = new URL(request.url());
    if (url.pathname.startsWith("/api/actions/")) {
      captured.push({ pathname: url.pathname, headers: request.headers() });
    }
  });
  page.on("response", async (response) => {
    const url = new URL(response.url());
    if (url.pathname.startsWith("/api/actions/") && response.status() >= 400) {
      refusals.push({ pathname: url.pathname, body: await response.text() });
    }
  });

  await page.goto("/");
  await signedIn(page);

  // The happy path: feedback.create is a real write with a real schema.
  const feedback = SCREENS.find((row) => row.path === "/feedback")!;
  await openScreen(page, feedback);
  const ready = await settle(page, feedback.reads?.length ?? 0);
  expect(ready.write?.state).toBe("ready");
  expect(ready.write?.destructive).toBe(false);
  const form = keyFor(feedback.path);
  await typeInto(page, `${form}.kind`, "bug");
  await typeInto(page, `${form}.title`, "P6 e2e feedback");
  await typeInto(page, `${form}.body`, "written by the destinations spec through the game");
  await clickKey(page, `${form}.submit`);

  await page.waitForFunction(
    () => (window.__walkGame.destinations().write?.outcome ?? "").includes("feedback.create"),
    undefined,
    { timeout: t(20_000) },
  );
  const afterWrite = await page.evaluate(() => window.__walkGame.destinations());
  expect(afterWrite.write?.outcome).toBe("feedback.create succeeded");
  expect(afterWrite.writes).toBeGreaterThanOrEqual(1);

  const write = captured.find((request) =>
    request.pathname === "/api/actions/feedback.create/invocations",
  );
  expect(write, "the write must go through the action contract").toBeTruthy();
  // The dev session's credential is the server's cookie, which the browser attaches and
  // Playwright does not surface in `headers()` (P5.1 measured that the dev mode holds no
  // bearer); the tenant header is the contract's own, and `feedback.create` is declared
  // idempotent, so the manifest rule asks for no idempotency key.
  expect(write!.headers["authorization"]).toBeUndefined();
  expect(write!.headers["x-active-tenant"]).toBeTruthy();
  expect(write!.headers["content-type"]).toContain("application/json");
  expect(write!.headers["idempotency-key"]).toBeUndefined();

  // The refusal path: runs.cancel against a run id the server does not have. It is declared
  // non-idempotent, so the manifest rule puts a fresh key on the write — and it is
  // destructive, so the client refuses an empty approval id before any request is sent.
  const runs = SCREENS.find((row) => row.path === "/runs/:run_id")!;
  await openScreen(page, runs, "/runs/00000000-0000-4000-8000-000000000000");
  const detail = await settle(page, runs.reads?.length ?? 0);
  expect(detail.reads[0].status).toBe("error");
  expect(detail.reads[0].error).toBeTruthy();
  expect(detail.write?.state).toBe("ready");
  expect(detail.write?.destructive).toBe(true);
  const runForm = keyFor(runs.path);
  await typeInto(page, `${runForm}.id`, "00000000-0000-4000-8000-000000000000");
  await clickKey(page, `${runForm}.submit`);
  await page.waitForFunction(
    () =>
      (window.__walkGame.destinations().write?.outcome ?? "") ===
      "an approval id is required for a destructive action",
    undefined,
    { timeout: t(10_000) },
  );
  expect(
    captured.some((request) => request.pathname === "/api/actions/runs.cancel/invocations"),
    "an empty approval id must refuse before any request is sent",
  ).toBe(false);

  await typeInto(page, `${runForm}.approval_id`, "approval-p6-e2e");
  await clickKey(page, `${runForm}.submit`);

  await page.waitForFunction(
    () =>
      (window.__walkGame.destinations().write?.attempts ?? 0) > 0 &&
      (window.__walkGame.destinations().write?.outcome ?? "") !== "" &&
      (window.__walkGame.destinations().write?.outcome ?? "") !==
        "an approval id is required for a destructive action",
    undefined,
    { timeout: t(20_000) },
  );
  const refused = await page.evaluate(() => window.__walkGame.destinations());
  const refusal = refusals.find((entry) =>
    entry.pathname === "/api/actions/runs.cancel/invocations",
  );
  expect(refusal, "the server must have refused the write").toBeTruthy();
  const cancel = captured.find((request) =>
    request.pathname === "/api/actions/runs.cancel/invocations",
  );
  expect(cancel!.headers["idempotency-key"]).toBeTruthy();
  const problem = JSON.parse(refusal!.body) as {
    type?: string;
    detail?: string;
    request_id?: string;
  };
  // Verbatim: the client's line carries the server's own type and detail, in order.
  const outcome = refused.write?.outcome ?? "";
  if (problem.type) expect(outcome).toContain(problem.type);
  if (problem.detail) expect(outcome).toContain(problem.detail);
});

test("@verify=W1970.P1.1 @verify=W1970.P1.3 a read-table row opens the record it names", async ({ page }) => {
  test.setTimeout(t(180_000));
  // The dev seed holds no programmes, so the read is answered with the one row that names a
  // record. The route is the point under test, not the tenant's contents.
  const id = "7c9e6577-0b3a-4cfd-9d1a-6f2a54a19c04";
  await page.route("**/api/actions/programmes.list/invocations", async (route) => {
    await route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({
        output: { items: [{ id, name: "A programme", status: "active" }] },
      }),
    });
  });
  await page.goto("/");
  await signedIn(page);

  const screen = SCREENS.find((row) => row.path === "/portfolio")!;
  await openScreen(page, screen);
  await settle(page, screen.reads?.length ?? 0);

  // programmes.list is the second read, so its table is dest.read.1.table. The panel is a
  // ScrollArea, so the row is scrolled into view before it is clicked.
  const rect = await ensureVisible(page, "dest.read.1.table.row.0");
  await clickRect(page, rect);
  await page.waitForFunction(
    (want) => window.__walkGame.destinations().open === want,
    `/portfolio/${id}`,
    { timeout: t(20_000) },
  );

  // W1970.P1.3: the header names the instance the row opened — the concrete path, never the
  // route template it was matched from.
  const identity = await page.evaluate(
    () =>
      (window as unknown as { __walkGame: { ui: () => { texts: Record<string, string> } } })
        .__walkGame.ui().texts["dest.identity"] ?? "",
  );
  expect(identity).toContain(`/portfolio/${id}`);
});

test("@verify=W1970.P4.2 a truncated table says it is truncated", async ({ page }) => {
  test.setTimeout(t(120_000));
  // The read answers with more rows than the table draws: the panel states how many of how
  // many it is showing, instead of the table silently ending at sixty.
  await page.route("**/api/actions/feedback.list/invocations", async (route) => {
    await route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({
        output: {
          items: Array.from({ length: 70 }, (_, index) => ({
            id: `note-${index}`,
            title: `Note ${index}`,
          })),
        },
      }),
    });
  });
  await page.goto("/");
  await signedIn(page);
  const feedback = SCREENS.find((row) => row.path === "/feedback")!;
  await openScreen(page, feedback);
  await settle(page, feedback.reads?.length ?? 0);
  await expect
    .poll(
      async () =>
        (await page.evaluate(
          () =>
            (window as unknown as { __walkGame: { ui: () => { texts: Record<string, string> } } })
              .__walkGame.ui().texts["dest.read.0.truncated"] ?? "",
        )),
      { timeout: t(10_000) },
    )
    .toBe("Showing 60 of 70");
});

test("@verify=W1970.P1.2 a row with no route to fill stays plain", async ({ page }) => {
  test.setTimeout(t(180_000));
  // Two-parameter templates are refused rather than guessed, so a row under one draws no
  // navigation. /evals/:eval_id/:tab reads eval_runs.list; the row is rendered and inert.
  await page.route("**/api/actions/eval_runs.list/invocations", async (route) => {
    await route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({
        output: { items: [{ id: "run-1", name: "a run", status: "succeeded" }] },
      }),
    });
  });
  await page.goto("/");
  await signedIn(page);

  const screen = SCREENS.find((row) => row.path === "/evals/:eval_id/:tab")!;
  await openScreen(page, screen, "/evals/eval-1/overview");
  await settle(page, screen.reads?.length ?? 0);

  // The row renders; nothing navigates when it is clicked.
  const rect = await ensureVisible(page, "dest.read.0.table.row.0");
  const before = (await page.evaluate(() => window.__walkGame.destinations().open)) as string;
  await clickRect(page, rect);
  await page.waitForTimeout(1500);
  expect(await page.evaluate(() => window.__walkGame.destinations().open)).toBe(before);
});

// P4.1 (#1970): a background refetch does not reset the panel. The screen's own Refresh
// button is a refetch that is not a write — the draft was never sent, so the rebuilt panel
// puts it back, and the identity line stays where the wheel left it instead of jumping home.
test("@verify=W1970.P4.1 a background refetch does not reset the panel", async ({ page }) => {
  test.setTimeout(t(120_000));
  await page.goto("/");
  await signedIn(page);
  const feedback = SCREENS.find((row) => row.path === "/feedback")!;
  await openScreen(page, feedback);
  const ready = await settle(page, feedback.reads?.length ?? 0);
  expect(ready.write?.state).toBe("ready");
  const form = keyFor(feedback.path);
  const readUi = () =>
    page.evaluate(() => {
      const game = window as unknown as {
        __walkGame: {
          ui: () => {
            values: Record<string, string>;
            nodes: Record<string, [number, number, number, number]>;
          };
        };
      };
      return game.__walkGame.ui();
    });

  // The player's place, before any refetch: the identity line at its natural top, then a
  // typed draft and a wheel scroll away from it.
  const top = await readUi();
  await typeInto(page, `${form}.title`, "a draft that must survive the refetch");
  const canvas = (await page.locator("#walk-game-canvas").boundingBox())!;
  await page.mouse.move(canvas.x + canvas.width / 2, canvas.y + canvas.height / 2);
  await page.mouse.wheel(0, 240);
  await page.waitForTimeout(300);
  const before = await readUi();
  expect(before.values[`${form}.title`]).toBe("a draft that must survive the refetch");

  // The scheduled refetch: the screen's own Refresh, then a wait for the reads to cycle.
  await clickKey(page, "dest.refresh");
  await page.waitForFunction(
    () => window.__walkGame.destinations().reads.some((read) => read.status === "loading"),
    undefined,
    { timeout: t(15_000) },
  );
  const after = await settle(page, feedback.reads?.length ?? 0);
  expect(after.reads.every((read) => read.status === "ready")).toBe(true);

  // The typed value survived: the form was rebuilt and the draft put back.
  const afterUi = await readUi();
  expect(afterUi.values[`${form}.title`]).toBe("a draft that must survive the refetch");
  const identity = afterUi.nodes["dest.identity"];
  expect(identity, "the panel still renders its identity line").toBeDefined();
  // The scroll-preservation clause moved to G1970.P1.1 (#2147), the scenario below. The ten
  // mechanism cycles were chasing the wrong loss: the measured trace shows the offset dying
  // inside the click window, not the refetch — Refresh sits at the top of the scrolled
  // content, so reaching it wheel-scrolled the panel back to the top first (34 -> 0). The
  // header is pinned there now (IgnoreScroll), and the clause lives in its own scenario.
});

// G1970.P1.1 (#2147): the deferred scroll clause. A scheduled refetch rebuilds the panel; the
// place the wheel left it must survive — offset and rendered rows alike. The header carries
// IgnoreScroll, so the Refresh click needs no scroll of its own and the measurement is the
// refetch's, not the helper's.
test("@verify=G1970.P1.1 a scrolled panel keeps its offset across a scheduled refetch", async ({
  page,
}) => {
  test.setTimeout(t(120_000));
  await page.goto("/");
  await signedIn(page);
  const feedback = SCREENS.find((row) => row.path === "/feedback")!;
  await openScreen(page, feedback);
  await settle(page, feedback.reads?.length ?? 0);
  // The screen must be fully settled — reads AND the write's describe — before the player's
  // place is taken. settle() waits for the reads only; the write's describe is a separate async
  // task, and a refetch clicked while it is still describing lets the describe's completion
  // rebuild race the refetch's (measured: the offset died 85 -> 0 across the pair). Wait for it.
  await page.waitForFunction(
    () => window.__walkGame.destinations().write?.state === "ready",
    undefined,
    { timeout: t(15_000) },
  );
  const form = keyFor(feedback.path);
  const readUi = () =>
    page.evaluate(() => {
      const game = window as unknown as {
        __walkGame: {
          ui: () => {
            values: Record<string, string>;
            nodes: Record<string, [number, number, number, number]>;
            scrolls: Record<string, number>;
          };
        };
      };
      return game.__walkGame.ui();
    });

  // The player's place: a typed draft, then a wheel scroll away from the identity line.
  await typeInto(page, `${form}.title`, "a draft that must survive the refetch");
  const canvas = (await page.locator("#walk-game-canvas").boundingBox())!;
  await page.mouse.move(canvas.x + canvas.width / 2, canvas.y + canvas.height / 2);
  await page.mouse.wheel(0, 240);
  await page.waitForTimeout(300);
  const placed = await readUi();
  // The wheel genuinely placed the panel — a zero offset would make the clause vacuous.
  expect(placed.scrolls["dest.screen"] ?? 0, "the wheel scrolled the panel").toBeGreaterThan(0);
  const placedY = placed.nodes["dest.identity"]![1];

  // The scheduled refetch: the screen's own Refresh, then the reads cycle back to ready. The
  // loading wait is what proves the refetch actually started — without it settle() can return on
  // the *previous* ready state before the Refresh observer fires (measured: a run reds on
  // "every read ready" because the refetch had not begun). It is observable here because the
  // screen is fully settled above, exactly as W1970.P4.1 waits the same transient.
  await clickKey(page, "dest.refresh");
  await page.waitForFunction(
    () => window.__walkGame.destinations().reads.some((read) => read.status === "loading"),
    undefined,
    { timeout: t(15_000) },
  );
  const after = await settle(page, feedback.reads?.length ?? 0);
  expect(after.reads.every((read) => read.status === "ready")).toBe(true);

  const afterUi = await readUi();
  expect(afterUi.values[`${form}.title`]).toBe("a draft that must survive the refetch");
  const identity = afterUi.nodes["dest.identity"];
  expect(identity, "the panel still renders its identity line").toBeDefined();
  expect(
    Math.abs(identity[1] - placedY),
    "the panel kept its scroll position across the refetch",
  ).toBeLessThanOrEqual(4);
  expect(afterUi.scrolls["dest.screen"] ?? 0, "the offset component survived").toBeGreaterThan(0);
});
