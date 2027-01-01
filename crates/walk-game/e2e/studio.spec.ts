import { expect, test, type Page } from "@playwright/test";
import { readFileSync } from "node:fs";

import { placement } from "./panel";
import { t } from "./timeouts";

// The game's studio destination (conveyor#1824, W2V-UI): the `/studio` census route opens the
// content tool bench, its action console lists and runs a granted content action through
// `invoke_action` with the action's `actions.describe` schema, a job the console produces has its
// run artefacts listed with an authenticated download, and every honest gate is drawn:
//
//   @verify=walk-studio-2 a signed-in role granted produce.speech opens /studio, the console lists it,
//                renders its describe schema and submits through invoke_action
//   @verify=walk-studio-3 a job's artefacts are listed with their content type and size, each with an
//                authenticated download
//   @verify=walk-studio-4 a 404 (unknown job) and a 503 (unconfigured store) are shown verbatim
//   @verify=walk-studio-5 an ungranted action is a planned state naming the action, with no control and
//                no request
//   @verify=walk-studio-6 a server refusal is shown verbatim, never replaced with a client success
//
// The suite runs against the real conveyor server behind the host's `/api` proxy
// (`e2e/server.mjs` → WALK_API, default 127.0.0.1:8951), exactly as the destinations spec does.
// The grant is the manifest the server answers (`/api/actions`), which each case shapes with
// `page.route`; the describe and invocation answers are shaped the same way so the case's subject
// is the client's call, not a live content action's side effect.

type Screen = {
  path: string;
  title: string;
  level?: number;
  reads?: { action?: string; get?: string; title?: string }[];
  note?: string;
  console?: boolean;
  planned?: string[];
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

type Artefact = {
  name: string;
  content_type: string;
  bytes: number;
  sha256: string;
};

type Artefacts = {
  job_id: string;
  state: "loading" | "ready" | "error";
  items: Artefact[];
  error: string | null;
  outcome: string | null;
};

type Destinations = {
  open: string | null;
  path: string | null;
  title: string | null;
  level: number | null;
  reads: ReadState[];
  write: ActionForm | null;
  console: ActionForm | null;
  planned: { action: string; status: string }[];
  artefacts: Artefacts | null;
  writes: number;
  subscribed: string | null;
};

type Platform = { status: "booting" | "signed-out" | "signed-in" | "error"; manifestCount: number };

type Rect = [number, number, number, number];

type WalkBridge = {
  destinations: () => Destinations;
  platform: () => Platform;
  ui: () => { nodes: Record<string, Rect> };
};

/** The bridge, typed for this file without redeclaring the global the other specs own. */
function readDestinations(page: Page): Promise<Destinations> {
  return page.evaluate(() => {
    const bridge = (window as unknown as { __walkGame: WalkBridge }).__walkGame;
    return bridge.destinations();
  });
}

function readNodes(page: Page): Promise<Record<string, Rect>> {
  return page.evaluate(() => {
    const bridge = (window as unknown as { __walkGame: WalkBridge }).__walkGame;
    return bridge.ui().nodes;
  });
}

async function waitForBridge(page: Page): Promise<void> {
  await page.waitForFunction(
    () => {
      const game = (window as unknown as { __walkGame?: WalkBridge }).__walkGame;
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
  const status = await page.evaluate(
    () => (window as unknown as { __walkGame: WalkBridge }).__walkGame.platform().status,
  );
  if (status === "signed-in") return;
  const rect = await waitForKey(page, "platform.signin");
  await clickRect(page, rect);
  await page.waitForFunction(
    () => {
      // Signing in navigates: the predicate runs against the outgoing document for a moment,
      // where `__walkGame` does not exist yet. Returning false polls; throwing aborts the wait.
      const bridge = (window as unknown as { __walkGame?: WalkBridge }).__walkGame?.platform();
      return bridge !== undefined && bridge.status === "signed-in" && bridge.manifestCount > 0;
    },
    undefined,
    { timeout: t(20_000) },
  );
}

async function waitForKey(page: Page, key: string): Promise<Rect> {
  await page.waitForFunction(
    (name) => {
      const bridge = (window as unknown as { __walkGame: WalkBridge }).__walkGame;
      return bridge.ui().nodes[name] !== undefined;
    },
    key,
    { timeout: t(10_000) },
  );
  return page.evaluate(
    (name) => (window as unknown as { __walkGame: WalkBridge }).__walkGame.ui().nodes[name],
    key,
  );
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
      `refusing a click outside the canvas: rect=${JSON.stringify(rect)} point=(${pointX},${pointY}) ` +
        `canvas=(${canvas!.x},${canvas!.y},${canvas!.width},${canvas!.height})`,
    );
  }
  await page.mouse.move(pointX, pointY);
  await page.waitForTimeout(120);
  await page.mouse.down();
  await page.waitForTimeout(120);
  await page.mouse.up();
}

/** Brings a keyed control into the panel's visible band (the panel is a scroll area). */
async function ensureVisible(page: Page, key: string): Promise<Rect> {
  const canvas = await page.locator("#walk-game-canvas").boundingBox();
  expect(canvas).not.toBeNull();
  for (let attempt = 0; attempt < 12; attempt++) {
    const { rect, top: band } = await placement(page, key, { edge: 64, timeout: t(10_000) });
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

async function navigate(page: Page, hash: string): Promise<void> {
  await page.evaluate((value) => {
    window.location.hash = value;
  }, hash);
}

async function openScreen(page: Page, screen: Screen): Promise<Destinations> {
  await navigate(page, `#/floor/${screen.level ?? 0}/dest${screen.path}`);
  await page.waitForFunction(
    (want) => {
      const bridge = (window as unknown as { __walkGame: WalkBridge }).__walkGame;
      return bridge.destinations().open === want;
    },
    screen.path,
    { timeout: t(20_000) },
  );
  return readDestinations(page);
}

/** Waits for the console to have selected `action` and be ready to submit its schema. */
async function waitForConsole(page: Page, action: string): Promise<void> {
  await page.waitForFunction(
    (want) => {
      const bridge = (window as unknown as { __walkGame: WalkBridge }).__walkGame;
      const form = bridge.destinations().console;
      return form?.action === want && form.state === "ready";
    },
    action,
    { timeout: t(20_000) },
  );
}

/**
 * Replaces the role-filtered manifest with exactly `names` (an action absent from the real
 * manifest is added with the server's own defaults). The manifest is the grant contract, so
 * shaping it is how the case says "this role is granted this action and not that one".
 */
async function grantOnly(page: Page, names: string[]): Promise<void> {
  await page.route("**/api/actions", async (route) => {
    const response = await route.fetch();
    const body = (await response.json()) as {
      actions?: { name: string; kind?: string; idempotent?: boolean }[];
    };
    const existing = new Map((body.actions ?? []).map((action) => [action.name, action]));
    body.actions = names.map(
      (name) => existing.get(name) ?? { name, kind: "internal", idempotent: false },
    );
    await route.fulfill({ response, json: body });
  });
}

/** Answers `actions.describe` for one action with a deterministic, schema-shaped form. */
async function describeAs(
  page: Page,
  action: string,
  fields: Record<string, unknown>,
): Promise<void> {
  await page.route("**/api/actions/actions.describe/invocations", async (route) => {
    const body = JSON.parse(route.request().postData() ?? "{}") as {
      input?: { name?: string };
    };
    if (body.input?.name !== action) {
      await route.continue();
      return;
    }
    const output = {
      name: action,
      effect: "write",
      input: {
        type: "object",
        properties: fields,
        required: Object.keys(fields),
      },
    };
    await route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({ output }),
    });
  });
}

test("the studio destination lists and runs a granted action", async ({ page }) => {
  test.setTimeout(t(180_000));
  const invocations: { pathname: string; body: unknown; headers: Record<string, string> }[] = [];
  await grantOnly(page, ["produce.speech"]);
  await describeAs(page, "produce.speech", {
    text: { type: "string", title: "Narration" },
  });
  await page.route("**/api/actions/produce.speech/invocations", async (route) => {
    const request = route.request();
    invocations.push({
      pathname: new URL(request.url()).pathname,
      body: JSON.parse(request.postData() ?? "{}"),
      headers: request.headers(),
    });
    await route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({ output: { document_id: "doc-p1", content_type: "audio/wav" } }),
    });
  });

  await page.goto("/");
  await signedIn(page);
  const screen = SCREENS.find((row) => row.path === "/studio")!;
  const opened = await openScreen(page, screen);
  expect(opened.title).toBe("Content studio");

  // The console lists the granted action; clicking its own row selects and describes it (the
  // default row is drawn before its describe has been asked for).
  await clickKey(page, "dest.console.action.row.0");
  await waitForConsole(page, "produce.speech");
  const rows = Object.keys(await readNodes(page)).filter((key) =>
    key.startsWith("dest.console.action.row."),
  );
  expect(rows.length).toBeGreaterThan(0);

  const form = (await readDestinations(page)).console;
  expect(form?.action).toBe("produce.speech");
  expect(form?.fields?.map((field) => field.name)).toContain("text");

  await typeInto(page, "dest.console.form.text", "Narration through the game console");
  await clickKey(page, "dest.console.form.submit");
  await page.waitForFunction(
    () => {
      const bridge = (window as unknown as { __walkGame: WalkBridge }).__walkGame;
      return (bridge.destinations().console?.outcome ?? "").includes("produce.speech");
    },
    undefined,
    { timeout: t(20_000) },
  );

  expect(invocations.length).toBe(1);
  expect(invocations[0].pathname).toBe("/api/actions/produce.speech/invocations");
  // The client sends the invocation envelope; the response's `{output}` is what the console
  // records as the outcome (a direct action with no job has no artefact panel).
  expect(invocations[0].body).toEqual({
    input: { text: "Narration through the game console" },
  });
  expect(invocations[0].headers["x-active-tenant"]).toBeTruthy();
  expect(invocations[0].headers["content-type"]).toContain("application/json");

  const after = await readDestinations(page);
  expect(after.console?.outcome).toBe("produce.speech succeeded");
  expect(after.writes).toBeGreaterThanOrEqual(1);
});

test("a job's artefacts are listed with their type and size", async ({ page }) => {
  test.setTimeout(t(180_000));
  const job = "job-p2-0001";
  const artefacts: Artefact[] = [
    { name: "clip.mp4", content_type: "video/mp4", bytes: 3 * 1024 * 1024, sha256: "a".repeat(64) },
    { name: "narration.wav", content_type: "audio/wav", bytes: 2048, sha256: "b".repeat(64) },
    { name: "poster.png", content_type: "image/png", bytes: 512, sha256: "c".repeat(64) },
  ];
  await grantOnly(page, ["media.produce_video"]);
  await describeAs(page, "media.produce_video", {
    prompt: { type: "string", title: "Prompt" },
  });
  await page.route("**/api/actions/media.produce_video/invocations", async (route) => {
    await route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({ output: { job_id: job } }),
    });
  });
  await page.route(`**/api/jobs/${job}/artefacts`, async (route) => {
    await route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify(artefacts),
    });
  });
  await page.route(`**/api/jobs/${job}/artefacts/*`, async (route) => {
    const request = route.request();
    await route.fulfill({
      status: 200,
      contentType: "video/mp4",
      body: `bytes for ${new URL(request.url()).pathname}`,
    });
  });

  await page.goto("/");
  await signedIn(page);
  const screen = SCREENS.find((row) => row.path === "/studio")!;
  await openScreen(page, screen);
  await clickKey(page, "dest.console.action.row.0");
  await waitForConsole(page, "media.produce_video");
  await typeInto(page, "dest.console.form.prompt", "A short clip");
  await clickKey(page, "dest.console.form.submit");

  await page.waitForFunction(
    (want) => {
      const bridge = (window as unknown as { __walkGame: WalkBridge }).__walkGame;
      const state = bridge.destinations().artefacts;
      return state?.state === "ready" && state.items.length === want;
    },
    artefacts.length,
    { timeout: t(30_000) },
  );
  const listed = (await readDestinations(page)).artefacts;
  // The panel is rebuilt on the Update after the state flips; wait for its first control before
  // reading the node set, or the assertion races the rebuild.
  await waitForKey(page, "dest.artefact.0.download");
  expect(listed?.job_id).toBe(job);
  expect(listed?.items.map((item) => item.name)).toEqual([
    "clip.mp4",
    "narration.wav",
    "poster.png",
  ]);
  expect(listed?.items.map((item) => item.content_type)).toEqual([
    "video/mp4",
    "audio/wav",
    "image/png",
  ]);
  expect(listed?.items.map((item) => item.bytes)).toEqual([3 * 1024 * 1024, 2048, 512]);

  // Each artefact offers a download control, keyed by index.
  const controls = Object.keys(await readNodes(page))
    .filter((key) => /^dest\.artefact\.\d+\.download$/.test(key))
    .sort();
  expect(controls).toEqual([
    "dest.artefact.0.download",
    "dest.artefact.1.download",
    "dest.artefact.2.download",
  ]);

  // The download is authenticated: it carries the session's tenant header (and, in OIDC mode,
  // the bearer the dev cookie replaces), never a bare same-origin link.
  const downloaded = page.waitForRequest(
    (request) => new URL(request.url()).pathname === `/api/jobs/${job}/artefacts/clip.mp4`,
    { timeout: t(20_000) },
  );
  await clickKey(page, "dest.artefact.0.download");
  const request = await downloaded;
  expect(request.headers()["x-active-tenant"]).toBeTruthy();
  await page.waitForFunction(
    () => {
      const bridge = (window as unknown as { __walkGame: WalkBridge }).__walkGame;
      return (bridge.destinations().artefacts?.outcome ?? "").includes("clip.mp4");
    },
    undefined,
    { timeout: t(20_000) },
  );
  expect((await readDestinations(page)).artefacts?.outcome).toBe("saved clip.mp4");
});

test("a 404 or 503 from the artefact route is shown verbatim", async ({ page }) => {
  test.setTimeout(t(180_000));
  const jobIds = ["unknown-job-0001", "store-job-0001"];
  const notFound = {
    status: 404,
    title: "Not Found",
    type: "not-found",
    detail: "no such job unknown-job-0001 in this tenant",
  };
  const unavailable = {
    status: 503,
    title: "Service Unavailable",
    type: "service-unavailable",
    detail: "object storage is not configured (CONVEYOR_S3_*)",
  };
  await grantOnly(page, ["media.produce_video"]);
  await describeAs(page, "media.produce_video", {
    prompt: { type: "string", title: "Prompt" },
  });
  let call = 0;
  await page.route("**/api/actions/media.produce_video/invocations", async (route) => {
    const jobId = jobIds[Math.min(call, jobIds.length - 1)];
    call += 1;
    await route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({ output: { job_id: jobId } }),
    });
  });
  await page.route(/\/api\/jobs\/unknown-job-0001\/artefacts$/, async (route) => {
    await route.fulfill({
      status: 404,
      contentType: "application/problem+json",
      body: JSON.stringify(notFound),
    });
  });
  await page.route(/\/api\/jobs\/store-job-0001\/artefacts$/, async (route) => {
    await route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify([
        {
          name: "out.mp4",
          content_type: "video/mp4",
          bytes: 10,
          sha256: "d".repeat(64),
        },
      ]),
    });
  });
  await page.route(/\/api\/jobs\/store-job-0001\/artefacts\/out\.mp4$/, async (route) => {
    await route.fulfill({
      status: 503,
      contentType: "application/problem+json",
      body: JSON.stringify(unavailable),
    });
  });

  await page.goto("/");
  await signedIn(page);
  const screen = SCREENS.find((row) => row.path === "/studio")!;
  await openScreen(page, screen);
  await clickKey(page, "dest.console.action.row.0");
  await waitForConsole(page, "media.produce_video");

  // An unknown job: the list read's 404 is drawn verbatim.
  await typeInto(page, "dest.console.form.prompt", "the unknown job");
  await clickKey(page, "dest.console.form.submit");
  await page.waitForFunction(
    () => {
      const bridge = (window as unknown as { __walkGame: WalkBridge }).__walkGame;
      return bridge.destinations().artefacts?.state === "error";
    },
    undefined,
    { timeout: t(30_000) },
  );
  const rejected = (await readDestinations(page)).artefacts;
  expect(rejected?.job_id).toBe("unknown-job-0001");
  expect(rejected?.error).toContain("not-found");
  expect(rejected?.error).toContain("no such job unknown-job-0001 in this tenant");

  // An unconfigured object store: the list succeeds, the artefact read 503s, and the 503 is
  // drawn where the operator asked for it.
  await typeInto(page, "dest.console.form.prompt", "the unconfigured store");
  await clickKey(page, "dest.console.form.submit");
  await page.waitForFunction(
    (want) => {
      const bridge = (window as unknown as { __walkGame: WalkBridge }).__walkGame;
      const state = bridge.destinations().artefacts;
      return state?.job_id === want && state.state === "ready" && state.items.length === 1;
    },
    "store-job-0001",
    { timeout: t(30_000) },
  );
  await clickKey(page, "dest.artefact.0.download");
  await page.waitForFunction(
    () => {
      const bridge = (window as unknown as { __walkGame: WalkBridge }).__walkGame;
      return (bridge.destinations().artefacts?.outcome ?? "").includes("service-unavailable");
    },
    undefined,
    { timeout: t(20_000) },
  );
  const refused = (await readDestinations(page)).artefacts;
  expect(refused?.outcome).toContain("service-unavailable");
  expect(refused?.outcome).toContain("object storage is not configured");
});

test("an ungranted action is a planned state naming the action", async ({ page }) => {
  test.setTimeout(t(180_000));
  const sent: string[] = [];
  page.on("request", (request) => {
    const url = new URL(request.url());
    if (url.pathname.startsWith("/api/actions/")) sent.push(url.pathname);
  });
  await grantOnly(page, ["produce.speech"]);
  await describeAs(page, "produce.speech", {
    text: { type: "string", title: "Narration" },
  });

  await page.goto("/");
  await signedIn(page);
  const screen = SCREENS.find((row) => row.path === "/studio")!;
  await openScreen(page, screen);
  await clickKey(page, "dest.console.action.row.0");
  await waitForConsole(page, "produce.speech");

  const planned = (await readDestinations(page)).planned;
  const redesign = planned.find((row) => row.action === "produce.redesign");
  expect(redesign, "produce.redesign must be a planned state").toBeTruthy();
  expect(redesign?.status).toBe("planned");

  // It is drawn, by name, and nothing else is drawn for it: no button, no field, no submit.
  const rowKey = "dest.planned.produce-redesign";
  const nodes = await readNodes(page);
  expect(nodes[rowKey], "the planned row is drawn").toBeTruthy();
  expect(Object.keys(nodes).filter((key) => key.includes("produce-redesign"))).toEqual([rowKey]);

  // And no request is ever sent for it.
  expect(sent.some((path) => path.includes("produce.redesign"))).toBe(false);
});

test("a refusal is shown verbatim and no fake success", async ({ page }) => {
  test.setTimeout(t(180_000));
  const problem = {
    status: 422,
    title: "Unprocessable Content",
    type: "action-invalid-input",
    detail: "produce.speech: the narration text is empty",
  };
  await grantOnly(page, ["produce.speech"]);
  await describeAs(page, "produce.speech", {
    text: { type: "string", title: "Narration" },
  });
  await page.route("**/api/actions/produce.speech/invocations", async (route) => {
    await route.fulfill({
      status: 422,
      contentType: "application/problem+json",
      body: JSON.stringify(problem),
    });
  });

  await page.goto("/");
  await signedIn(page);
  const screen = SCREENS.find((row) => row.path === "/studio")!;
  await openScreen(page, screen);
  await clickKey(page, "dest.console.action.row.0");
  await waitForConsole(page, "produce.speech");
  await typeInto(page, "dest.console.form.text", "a line the server will refuse");
  await clickKey(page, "dest.console.form.submit");
  await page.waitForFunction(
    () => {
      const bridge = (window as unknown as { __walkGame: WalkBridge }).__walkGame;
      return (bridge.destinations().console?.outcome ?? "").includes("action-invalid-input");
    },
    undefined,
    { timeout: t(20_000) },
  );

  const after = await readDestinations(page);
  // The server's own type and detail, in order — never a client-side success.
  expect(after.console?.outcome).toContain("action-invalid-input");
  expect(after.console?.outcome).toContain("the narration text is empty");
  expect(after.console?.outcome).not.toContain("succeeded");
  expect(after.writes).toBe(0);
});
