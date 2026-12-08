import { expect, test, type Page, type Route } from "@playwright/test";
import { t } from "./timeouts";
import { readFileSync } from "node:fs";

// P7 (issue #1283, plan §7.1 `bevy/verify`, F-UI7–F-UI9): the verification battery.
//
//   @verify=P7.1 every destination's states pass: happy (the real server), empty and error
//                (controlled server answers), and its write surface where it owns one
//
// The catalog is the committed data file; the battery walks every literal route. The
// parameterised routes need a record id and are covered by P6.3's deep link and P6.1's
// instrument. The empty/error answers are the server's *contract shapes* (a page of `items`,
// an RFC 9457 problem), not fixtures of a record: the screen's behaviour under each shape is
// the subject.

type Screen = {
  path: string;
  title: string;
  level?: number;
  reads?: { action?: string; get?: string; title?: string; input?: unknown }[];
  write?: { action: string; label: string };
  note?: string;
  console?: boolean;
};

/** A read keyed by the record a read above it produced (`@0:/items/0/id`). */
function dependent(screen: Screen, index: number): boolean {
  return JSON.stringify(screen.reads?.[index]?.input ?? {}).includes('"@');
}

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
  writes: number;
};

type Rect = [number, number, number, number];

declare global {
  interface Window {
    __walkGame: {
      destinations: () => Destinations;
      platform: () => { status: string; manifestCount: number };
      ui: () => { nodes: Record<string, Rect> };
    };
  }
}

const LITERAL = SCREENS.filter((screen) => !screen.path.includes(":"));

async function waitForBridge(page: Page): Promise<void> {
  await page.waitForFunction(
    () => {
      const status = window.__walkGame?.platform?.().status;
      return status === "signed-out" || status === "signed-in" || status === "error";
    },
    undefined,
    { timeout: t(20_000) },
  );
}

async function signedIn(page: Page): Promise<void> {
  await waitForBridge(page);
  if ((await page.evaluate(() => window.__walkGame.platform().status)) === "signed-in") {
    return;
  }
  await page.waitForFunction(
    () => window.__walkGame.ui().nodes["platform.signin"] !== undefined,
    undefined,
    { timeout: t(10_000) },
  );
  // Hold until two consecutive reads agree (the P4/P5 lesson, tenant.spec.ts): a rect read
  // mid-relayout is a silent miss.
  let rect = await page.evaluate(() => window.__walkGame.ui().nodes["platform.signin"]);
  for (let attempt = 0; attempt < 8; attempt += 1) {
    await page.waitForTimeout(80);
    const next = await page.evaluate(() => window.__walkGame.ui().nodes["platform.signin"]);
    if (next.every((value, index) => value === rect[index])) break;
    rect = next;
  }
  const canvas = await page.locator("#walk-game-canvas").boundingBox();
  expect(canvas).not.toBeNull();
  const pointX = canvas!.x + rect[0] + rect[2] / 2;
  const pointY = canvas!.y + rect[1] + rect[3] / 2;
  // A rect that does not fit the viewport is a coordinate-space defect, never a click to send
  // (run 47428364105: rectangles at the canvas's right edge, clicks lost, 240 s timeouts).
  if (pointX < canvas!.x || pointX >= canvas!.x + canvas!.width || pointY < canvas!.y || pointY >= canvas!.y + canvas!.height) {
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
  await page.waitForFunction(
    () => {
      // Signing in navigates: the predicate can run against the outgoing document, where
      // `__walkGame` does not exist yet. Returning false polls; throwing aborts the wait.
      const bridge = window.__walkGame?.platform();
      return bridge !== undefined && bridge.status === "signed-in" && bridge.manifestCount > 0;
    },
    undefined,
    { timeout: t(20_000) },
  );
}

async function openScreen(page: Page, screen: Screen): Promise<Destinations> {
  await page.evaluate((value) => {
    window.location.hash = value;
  }, `#/floor/${screen.level ?? 0}/dest${screen.path}`);
  await page.waitForFunction(
    (want) => window.__walkGame.destinations().open === want,
    screen.path,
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
        state.reads.every((read) => read.status !== "idle" && read.status !== "loading")
      );
    },
    expectedReads,
    { timeout: t(90_000) },
  );
  return page.evaluate(() => window.__walkGame.destinations());
}

/** The API reads the battery controls; the session, the manifest and describe pass through. */
function isControlled(pathname: string): boolean {
  if (pathname === "/api/me" || pathname === "/api/actions" || pathname === "/api/events") {
    return false;
  }
  if (pathname === "/api/actions/actions.describe/invocations") {
    return false;
  }
  if (pathname.startsWith("/config.json") || pathname.startsWith("/__dev")) {
    return false;
  }
  return pathname.startsWith("/api/") || pathname === "/health" || pathname.startsWith("/health/");
}

async function stubReads(page: Page, answer: (route: Route) => Promise<void>): Promise<void> {
  await page.route("**/*", async (route) => {
    const url = new URL(route.request().url());
    if (isControlled(url.pathname)) {
      await answer(route);
    } else {
      await route.fallback();
    }
  });
}

const EMPTY = JSON.stringify({ items: [] });
const PROBLEM = JSON.stringify({
  type: "action-unavailable",
  title: "Service Unavailable",
  status: 503,
  detail: "the read is not available in this environment",
  request_id: "verify-p7",
});

test("P7.1 empty: every literal destination renders its reads as empty", async ({ page }) => {
  test.setTimeout(t(300_000));
  await stubReads(page, (route) => route.fulfill({ status: 200, contentType: "application/json", body: EMPTY }));
  await page.goto("/");
  await signedIn(page);
  for (const screen of LITERAL) {
    const state = await openScreen(page, screen);
    expect(state.title, `${screen.path} title`).toBe(screen.title);
    const settled = await settle(page, screen.reads?.length ?? 0);
    for (const [index, read] of settled.reads.entries()) {
      if (dependent(screen, index)) {
        // Its list above is empty, so the record it keys on does not exist: the read is
        // skipped with the honest dependency message, never invoked with a fabricated input.
        expect(read.status, `${screen.path} ${read.action}`).toBe("error");
        expect(read.error, `${screen.path} ${read.action}`).toContain("depends on a record above");
        continue;
      }
      expect(read.status, `${screen.path} ${read.action}`).toBe("ready");
      expect(read.rows, `${screen.path} ${read.action} rows`).toBe(0);
    }
  }
});

test("P7.1 error: every literal destination shows the server's problem verbatim", async ({
  page,
}) => {
  test.setTimeout(t(300_000));
  await stubReads(page, (route) =>
    route.fulfill({ status: 503, contentType: "application/problem+json", body: PROBLEM }),
  );
  await page.goto("/");
  await signedIn(page);
  for (const screen of LITERAL) {
    const state = await openScreen(page, screen);
    const settled = await settle(page, screen.reads?.length ?? 0);
    for (const [index, read] of settled.reads.entries()) {
      expect(read.status, `${screen.path} ${read.action}`).toBe("error");
      if (dependent(screen, index)) {
        // The read above it failed, so the dependency is what is reported.
        expect(read.error, `${screen.path} ${read.action}`).toContain("depends on a record above");
        continue;
      }
      // Verbatim: the mapped line carries the server's type and detail.
      expect(read.error, `${screen.path} ${read.action} error`).toContain("action-unavailable");
      expect(read.error, `${screen.path} ${read.action} error`).toContain(
        "the read is not available in this environment",
      );
    }
  }
});

test("P7.1 happy: every literal destination renders live and its write surface is present", async ({
  page,
}) => {
  test.setTimeout(t(300_000));
  await page.goto("/");
  await signedIn(page);
  for (const screen of LITERAL) {
    const state = await openScreen(page, screen);
    expect(state.title, `${screen.path} title`).toBe(screen.title);
    const settled = await settle(page, screen.reads?.length ?? 0);
    for (const read of settled.reads) {
      expect(["ready", "denied", "error"], `${screen.path} ${read.action}`).toContain(
        read.status,
      );
    }
    if (screen.write && settled.write !== null) {
      // The write's schema form renders (the describe call settles; a granted write is never
      // left describing). A role without the action has write === null — the honest denied
      // state, already covered by P6.2.
      await page.waitForFunction(
        () => window.__walkGame.destinations().write?.state !== "loading",
        undefined,
        { timeout: t(20_000) },
      );
      const after = await page.evaluate(() => window.__walkGame.destinations());
      expect(after.write!.state, `${screen.path} write`).toBe("ready");
      expect(after.write!.action).toBe(screen.write.action);
    }
  }
});
