import { expect, test, type Page } from "@playwright/test";
import { t } from "./timeouts";

// Issue #2265: the signed-out demo. A visitor with no account and no dev cookie walks the
// prospect routes, and every catalog screen is filled from the demo dataset without touching
// `/api` at all. The label `dest.demo.label` ("Demo data — sign in for your tenant") and its
// `dest.signin` CTA are the signed-out affordances; signing in through the CTA replaces the
// demo with the tenant-backed panel.
//
//   @verify=DEMO.1 a signed-out visitor opens Jobs with rows and no API traffic
//   @verify=DEMO.2 every prospect route renders its catalog columns from realistic data
//   @verify=DEMO.5 the demo label and CTA are permanent, and sign-in leaves the demo
//
// The harness is tenant.spec.ts's: the canvas is `#walk-game-canvas`, a click is sent only
// after two rectangle reads 80 ms apart agree, and a screen is opened by setting the fragment
// the bridge listens to. The demo must be network-free on its own — this spec never mocks a
// request.

type Rect = [number, number, number, number];

type PlatformStatus = "booting" | "signed-out" | "tenant-required" | "signed-in" | "error";

type Platform = { status: PlatformStatus; manifestCount: number };

type ReadStatus = "idle" | "loading" | "ready" | "denied" | "error";

type ScreenRead = { action: string; status: ReadStatus; rows: number; error: string | null };

type DestinationState = {
  open: string | null;
  path: string | null;
  title: string | null;
  level: number | null;
  reads: ScreenRead[];
  write: unknown;
  console: unknown;
  writes: number;
};

type ProspectRoute = { path: string; level: number };

// The prospect catalog and the floor each destination sits on.
const PROSPECT_ROUTES: ProspectRoute[] = [
  { path: "/", level: 5 },
  { path: "/portfolio", level: 5 },
  { path: "/programme", level: 5 },
  { path: "/boards", level: 5 },
  { path: "/jobs", level: 2 },
  { path: "/documents", level: 5 },
  { path: "/decisions", level: 5 },
  { path: "/approvals", level: 5 },
  { path: "/agents", level: 5 },
  { path: "/runs", level: 5 },
];

declare global {
  interface Window {
    __walkGame: {
      platform: () => Platform;
      destinations: () => DestinationState;
      ui: () => { nodes: Record<string, Rect>; texts: Record<string, string> };
    };
  }
}

async function platform(page: Page): Promise<Platform> {
  return page.evaluate(() => window.__walkGame.platform());
}

/** Reads the destination panel's published state. */
async function destinationState(page: Page): Promise<DestinationState> {
  return page.evaluate(() => window.__walkGame.destinations());
}

/** Reads the canvas nodes the panel currently draws. */
async function uiNodes(page: Page): Promise<Record<string, Rect>> {
  return page.evaluate(() => window.__walkGame.ui().nodes);
}

/** Reads the canvas text values the panel currently draws, by UiKey. */
async function uiTexts(page: Page): Promise<Record<string, string>> {
  return page.evaluate(() => window.__walkGame.ui().texts);
}

async function waitForSignedOut(page: Page): Promise<void> {
  await page.waitForFunction(
    () => window.__walkGame?.platform?.()?.status === "signed-out",
    undefined,
    { timeout: t(20_000) },
  );
}

/** Waits for a keyed canvas control to exist (assert-only; `clickKey` also clicks it). */
async function waitForNode(page: Page, key: string): Promise<void> {
  await page.waitForFunction(
    (name) => window.__walkGame?.ui?.()?.nodes?.[name] !== undefined,
    key,
    { timeout: t(10_000) },
  );
}

/** Opens a catalog screen by fragment, exactly as destinations.spec.ts's `openScreen` does. */
async function openDestination(page: Page, path: string, level: number): Promise<void> {
  await page.evaluate(
    ({ target, floor }) => {
      window.location.hash = `#/floor/${floor}/dest${target}`;
    },
    { target: path, floor: level },
  );
  await page.waitForFunction(
    (want) => window.__walkGame?.destinations?.()?.open === want,
    path,
    { timeout: t(20_000) },
  );
}

/** Waits for a keyed control's rectangle to settle, then clicks it (the P4/P5 lesson). */
async function clickKey(page: Page, key: string): Promise<void> {
  await waitForNode(page, key);
  let rect: Rect = await page.evaluate((name) => window.__walkGame.ui().nodes[name], key);
  for (let attempt = 0; attempt < 8; attempt += 1) {
    await page.waitForTimeout(t(80));
    const next: Rect = await page.evaluate((name) => window.__walkGame.ui().nodes[name], key);
    if (next.every((value, index) => value === rect[index])) {
      break;
    }
    rect = next;
  }
  const canvas = await page.locator("#walk-game-canvas").boundingBox();
  expect(canvas).not.toBeNull();
  const [x, y, width, height] = rect;
  await page.mouse.move(canvas!.x + x + width / 2, canvas!.y + y + height / 2);
  await page.waitForTimeout(t(160));
  await page.mouse.down();
  await page.waitForTimeout(t(160));
  await page.mouse.up();
}

test("@verify=DEMO.1 a signed-out visitor opens Jobs with rows and no API traffic", async ({
  page,
}) => {
  test.setTimeout(t(180_000));
  const apiRequests: string[] = [];
  page.on("request", (request) => {
    if (request.url().includes("/api/")) apiRequests.push(request.url());
  });

  await page.goto("/");
  await waitForSignedOut(page);
  expect((await platform(page)).status).toBe("signed-out");

  await openDestination(page, "/jobs", 2);
  await waitForNode(page, "dest.demo.label");

  // The three reads settle from the demo dataset before the rows are asserted.
  await page.waitForFunction(
    (want) => {
      const state = window.__walkGame?.destinations?.();
      return (
        state !== undefined &&
        state.open === want &&
        state.reads.length === 3 &&
        state.reads.every((read) => read.status === "ready")
      );
    },
    "/jobs",
    { timeout: t(30_000) },
  );

  const nodes = await uiNodes(page);
  expect(nodes["dest.demo.label"]).toBeDefined();
  expect(nodes["dest.read.0"]).toBeDefined();
  expect(nodes["dest.read.1"]).toBeDefined();
  expect(nodes["dest.read.2"]).toBeDefined();

  const state = await destinationState(page);
  expect(state.reads).toHaveLength(3);
  expect(state.reads.every((read) => read.status === "ready")).toBe(true);
  expect(state.reads.some((read) => read.rows > 0)).toBe(true);

  // The whole point of the demo: a fresh signed-out context never calls `/api`.
  expect(apiRequests).toHaveLength(0);
});

test("@verify=DEMO.2 every prospect route renders its catalog columns from realistic data", async ({
  page,
}, testInfo) => {
  test.setTimeout(t(180_000));
  await page.goto("/");
  await waitForSignedOut(page);

  const recorded: {
    route: string;
    level: number;
    reads: { action: string; rows: number; status: ReadStatus }[];
  }[] = [];

  for (const route of PROSPECT_ROUTES) {
    await openDestination(page, route.path, route.level);
    await waitForNode(page, "dest.demo.label");
    // Every read reaches a settled, ready state from the demo data (never idle/loading).
    await page.waitForFunction(
      (want) => {
        const state = window.__walkGame?.destinations?.();
        return (
          state !== undefined &&
          state.open === want &&
          state.reads.length > 0 &&
          state.reads.every((read) => read.status === "ready")
        );
      },
      route.path,
      { timeout: t(30_000) },
    );

    const state = await destinationState(page);
    expect(state.reads.length, `${route.path} read count`).toBeGreaterThan(0);
    for (const read of state.reads) {
      expect(read.status, `${route.path} ${read.action} status`).toBe("ready");
      expect(read.rows, `${route.path} ${read.action} rows`).toBeGreaterThanOrEqual(1);
    }

    // Every read draws exactly its own catalog columns; the drawn node count matches the model.
    const nodes = await uiNodes(page);
    const readNodes = Object.keys(nodes).filter((key) => /^dest\.read\.\d+$/.test(key));
    expect(readNodes, `${route.path} drawn read nodes`).toHaveLength(state.reads.length);

    recorded.push({
      route: route.path,
      level: route.level,
      reads: state.reads.map((read) => ({
        action: read.action,
        rows: read.rows,
        status: read.status,
      })),
    });
  }

  await testInfo.attach("demo-rows", {
    body: JSON.stringify(recorded, null, 2),
    contentType: "application/json",
  });
});

test("@verify=DEMO.5 the demo label and CTA are permanent, and sign-in leaves the demo", async ({
  page,
}) => {
  test.setTimeout(t(180_000));
  await page.goto("/");
  await waitForSignedOut(page);

  const visited = PROSPECT_ROUTES.filter((route) =>
    ["/jobs", "/documents", "/runs"].includes(route.path),
  );
  for (const route of visited) {
    await openDestination(page, route.path, route.level);
    await waitForNode(page, "dest.demo.label");
    const nodes = await uiNodes(page);
    expect(nodes["dest.demo.label"], `${route.path} demo label`).toBeDefined();
    expect(nodes["dest.signin"], `${route.path} sign-in CTA`).toBeDefined();
  }

  // The loop ends on `/runs`; the CTA beside the label signs the visitor in.
  await clickKey(page, "dest.signin");
  await page.waitForFunction(
    () => {
      // Signing in navigates: the predicate runs against the outgoing document for a moment,
      // where `__walkGame` does not exist yet. Returning false polls; throwing aborts the wait.
      const bridge = window.__walkGame?.platform?.();
      return bridge !== undefined && bridge.status === "signed-in" && bridge.manifestCount > 0;
    },
    undefined,
    { timeout: t(60_000) },
  );

  // Wait for the first draw of the signed-in document before asserting the demo is gone.
  await page.waitForFunction(
    () => Object.keys(window.__walkGame?.ui?.().nodes ?? {}).length > 0,
    undefined,
    { timeout: t(20_000) },
  );
  const signedInNodes = await uiNodes(page);
  expect(signedInNodes["dest.demo.label"]).toBeUndefined();
});

// ---- The write half of the signed-out demo (issue #2265) -------------------------
//
// `DestinationState.write` is opaque in the harness type, so these tests narrow the panel's
// published write state at the point they read it.
type DemoWriteState =
  | {
      action: string;
      state: "loading" | "ready" | "error";
      destructive: boolean;
      effect: string;
      attempts: number;
      outcome: string | null;
      fields: unknown;
    }
  | null;

async function demoWrite(page: Page): Promise<DemoWriteState> {
  return (await destinationState(page)).write as DemoWriteState;
}

test("@verify=DEMO.3 a modelled demo action round-trips in memory", async ({ page }) => {
  test.setTimeout(t(180_000));
  const apiRequests: string[] = [];
  page.on("request", (request) => {
    if (request.url().includes("/api/")) apiRequests.push(request.url());
  });

  await page.goto("/");
  await waitForSignedOut(page);

  await openDestination(page, "/jobs", 2);
  await waitForNode(page, "dest.demo.label");
  await page.waitForFunction(
    () => {
      const write = window.__walkGame?.destinations?.()?.write as
        | { state?: string }
        | null
        | undefined;
      return write?.state === "ready";
    },
    undefined,
    { timeout: t(30_000) },
  );

  // The demo lists its releases from memory; a publish adds exactly one row.
  const listed = (await destinationState(page)).reads.find(
    (read) => read.action === "job_releases.list",
  );
  expect(listed, "the demo must list job releases before the write").toBeDefined();
  const rowsBefore = listed!.rows;

  // `/jobs` slugifies to `-jobs`: `dest.-jobs.write.<field>` and `dest.-jobs.write.submit`.
  await clickKey(page, "dest.-jobs.write.version");
  await page.keyboard.type("2");
  await clickKey(page, "dest.-jobs.write.submit");

  await page.waitForFunction(
    () => {
      const write = window.__walkGame?.destinations?.()?.write as
        | { outcome?: string | null }
        | null
        | undefined;
      return typeof write?.outcome === "string" && /Demo data/i.test(write.outcome);
    },
    undefined,
    { timeout: t(30_000) },
  );

  // The publish refetches the list from the demo store; wait for the settled read, then count.
  await page.waitForFunction(
    ({ action, rows }) => {
      const state = window.__walkGame?.destinations?.();
      if (state === undefined) return false;
      const read = state.reads.find((entry) => entry.action === action);
      return read !== undefined && read.status === "ready" && read.rows === rows;
    },
    { action: "job_releases.list", rows: rowsBefore + 1 },
    { timeout: t(30_000) },
  );
  const listedAfter = (await destinationState(page)).reads.find(
    (read) => read.action === "job_releases.list",
  );
  expect(listedAfter, "the demo refetch must still list job releases").toBeDefined();
  expect(listedAfter!.rows).toBe(rowsBefore + 1);

  // The round-trip is in memory: a modelled action never reaches `/api`.
  expect(apiRequests).toHaveLength(0);
});

test("@verify=DEMO.4 an unmodelled action refuses honestly", async ({ page }) => {
  test.setTimeout(t(180_000));
  const apiRequests: string[] = [];
  page.on("request", (request) => {
    if (request.url().includes("/api/")) apiRequests.push(request.url());
  });

  await page.goto("/");
  await waitForSignedOut(page);

  await openDestination(page, "/approvals", 5);
  await waitForNode(page, "dest.demo.label");

  // `approvals.decide` is not in the demo's model, so describe answers an error state.
  await page.waitForFunction(
    () => {
      const write = window.__walkGame?.destinations?.()?.write as
        | { state?: string }
        | null
        | undefined;
      return write !== null && write !== undefined;
    },
    undefined,
    { timeout: t(30_000) },
  );
  const write = await demoWrite(page);
  expect(write).not.toBeNull();
  expect(write!.state).toBe("error");
  expect(write!.outcome).toBeNull();

  // The refusal is the write's alone: the reads still render.
  await waitForNode(page, "dest.read.0");
  const nodes = await uiNodes(page);
  expect(nodes["dest.read.0"]).toBeDefined();

  // Nothing was sent, and the demo kept its promise to stay off the network.
  expect(apiRequests).toHaveLength(0);
});

test("@verify=DEMO.6 the demo tour is network-free", async ({ page }, testInfo) => {
  test.setTimeout(t(180_000));
  const apiRequests: string[] = [];
  page.on("request", (request) => {
    if (request.url().includes("/api/")) apiRequests.push(request.url());
  });

  // The boot path, first: the document loads WITH the deep link, so the screen opens while the
  // session is still `Booting`. The withheld read must load from the demo — and `/boards` is a
  // raw GET read, so a leak here would be a real `/api/projects` request while signed out.
  await page.goto("/#/floor/5/dest/boards");
  await waitForSignedOut(page);
  await page.waitForFunction(
    () => window.__walkGame?.destinations?.()?.open === "/boards",
    undefined,
    { timeout: t(30_000) },
  );
  await waitForNode(page, "dest.demo.label");
  await page.waitForFunction(
    () => {
      const state = window.__walkGame?.destinations?.();
      return (
        state !== undefined &&
        state.reads.length > 0 &&
        state.reads.every((read) => read.status === "ready")
      );
    },
    undefined,
    { timeout: t(30_000) },
  );

  await page.goto("/");
  await waitForSignedOut(page);

  for (const route of PROSPECT_ROUTES) {
    await openDestination(page, route.path, route.level);
    await waitForNode(page, "dest.demo.label");
    await page.waitForFunction(
      (want) => {
        const state = window.__walkGame?.destinations?.();
        return (
          state !== undefined &&
          state.open === want &&
          state.reads.length > 0 &&
          state.reads.every((read) => read.status === "ready")
        );
      },
      route.path,
      { timeout: t(30_000) },
    );
    const state = await destinationState(page);
    for (const read of state.reads) {
      expect(read.status, `${route.path} ${read.action} status`).toBe("ready");
    }
  }

  // The whole ten-route tour draws from the demo store and never calls `/api`.
  expect(apiRequests).toHaveLength(0);

  const resources = await page.evaluate(() =>
    performance.getEntriesByType("resource").map((entry) => entry.name),
  );
  await testInfo.attach("demo-tour-resources", {
    body: JSON.stringify(resources, null, 2),
    contentType: "application/json",
  });
});

// #4772: the demo's Boards answer takes the real list route's form — items of
// `{project, boards}` — so each row names its project and status instead of a dash.
test("@verify=PROJREAD.7 the_demo_boards_screen_names_each_project", async ({ page }) => {
  test.setTimeout(t(180_000));
  await page.goto("/");
  await waitForSignedOut(page);
  await openDestination(page, "/boards", 5);
  await waitForNode(page, "dest.demo.label");
  await page.waitForFunction(
    () => {
      const state = window.__walkGame?.destinations?.();
      return (
        state !== undefined &&
        state.open === "/boards" &&
        state.reads.length > 0 &&
        state.reads.every((read) => read.status === "ready")
      );
    },
    undefined,
    { timeout: t(30_000) },
  );

  // The first read is the Boards list (the literal GET of `/api/projects?include=boards`).
  await expect
    .poll(async () => (await uiTexts(page))["dest.read.0.table.row.0.cell.0"])
    .toBe("Meridian access");
  await expect
    .poll(async () => (await uiTexts(page))["dest.read.0.table.row.0.cell.1"])
    .toBe("active");
  await expect
    .poll(async () => (await uiTexts(page))["dest.read.0.table.row.1.cell.0"])
    .toBe("Branch onboarding");
  await expect
    .poll(async () => (await uiTexts(page))["dest.read.0.table.row.1.cell.1"])
    .toBe("paused");

  // Every row the demo list draws names a project and a status — never a dash or a blank.
  const rows = (await destinationState(page)).reads[0].rows;
  expect(rows, "the demo Boards list draws several projects").toBeGreaterThanOrEqual(2);
  const texts = await uiTexts(page);
  for (let row = 0; row < rows; row += 1) {
    const name = texts[`dest.read.0.table.row.${row}.cell.0`];
    const status = texts[`dest.read.0.table.row.${row}.cell.1`];
    expect(name, `boards row ${row} project name`).toBeTruthy();
    expect(name, `boards row ${row} project name`).not.toBe("—");
    expect(status, `boards row ${row} project status`).toBeTruthy();
    expect(status, `boards row ${row} project status`).not.toBe("—");
  }
});
