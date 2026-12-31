import { expect, test, type Page } from "@playwright/test";
import { t } from "./timeouts";
import { pinned, sealApi } from "./fixture";

// #3683: the runtime rack chain on /operations and /platform, and the B1–B3 runtime stations
// that open it. The suite drives the real wasm app through `window.__walkGame.ui()` with
// `/api/me`, the action manifest and every invocation answered from fixtures: the selected run,
// the service queue, the app and its dependency health, the pod section state (withheld or ok)
// and the named host reads, with no cluster-only ops.k8s_* call issued.

type Rect = [number, number, number, number];

type Ui = {
  frame: number;
  modal: string | null;
  texts: Record<string, string>;
  nodes: Record<string, Rect>;
  scrolls: Record<string, number>;
};

type State = {
  floor: number;
  avatar: [number, number];
  firstPerson: boolean;
  selected: string | null;
  sheetOpen: boolean;
  frame: number;
};

type ShellPlatform = {
  status: string;
  manifestCount: number;
  route?: { hash?: string };
};

// Each scenario describes only the browser bridge methods it uses.
declare const window: Window & {
  __walkGame: {
    state: () => State;
    ui: () => Ui;
    platform: () => ShellPlatform;
  };
};

const SHELL_TENANT = {
  tenant_id: "a1",
  slug: "nonagentic",
  name: "Nonagentic",
  role: "member",
};
const SHELL_PRINCIPAL = { id: "p1", display_name: "Alice", subject: "dev:alice" };

async function openGame(page: Page): Promise<void> {
  await page.goto("/");
  await page.waitForFunction(() => {
    const game = window.__walkGame;
    return game !== undefined && game.ui !== undefined && game.ui().frame > 10;
  });
  const canvas = await page.locator("#walk-game-canvas").boundingBox();
  expect(canvas).not.toBeNull();
  await page.mouse.click(canvas!.x + canvas!.width / 2, canvas!.y + canvas!.height - 40);
  await page.waitForTimeout(300);
}

async function snapshot(page: Page): Promise<Ui> {
  return page.evaluate(() => window.__walkGame.ui());
}

async function waitNode(page: Page, key: string): Promise<void> {
  await page.waitForFunction(
    (key) => {
      const game = window.__walkGame;
      return game !== undefined && game.ui !== undefined && key in game.ui().nodes;
    },
    key,
    { timeout: t(20_000) },
  );
}

async function nodeRect(page: Page, key: string): Promise<Rect> {
  const rect = await page.evaluate((key) => {
    const game = window.__walkGame;
    return game ? (game.ui().nodes[key] ?? null) : null;
  }, key);
  expect(rect, `node ${key} is on screen`).not.toBeNull();
  return rect as Rect;
}

async function clickNode(page: Page, key: string): Promise<void> {
  let rect = await nodeRect(page, key);
  for (let attempt = 0; attempt < 8; attempt += 1) {
    await page.waitForTimeout(80);
    const next = await nodeRect(page, key);
    if (next.every((value, index) => value === rect[index])) break;
    rect = next;
  }
  const x = rect[0] + rect[2] / 2;
  const y = rect[1] + rect[3] / 2;
  const canvas = await page.locator("#walk-game-canvas").boundingBox();
  expect(canvas).not.toBeNull();
  if (x < 0 || x >= canvas!.width || y < 0 || y >= canvas!.height) {
    throw new Error(
      `refusing a click outside the canvas: node=${key} rect=${JSON.stringify(rect)} point=(${x},${y})`,
    );
  }
  await page.mouse.move(canvas!.x + x, canvas!.y + y);
  await page.waitForTimeout(120);
  await page.mouse.down();
  await page.waitForTimeout(80);
  await page.mouse.up();
  await page.waitForTimeout(120);
}

/** Scrolls the panel until the keyed node sits inside the viewport. */
async function bringIntoView(page: Page, key: string): Promise<void> {
  for (let attempt = 0; attempt < 16; attempt += 1) {
    const rect = await nodeRect(page, key);
    const y = rect[1] + rect[3] / 2;
    if ((y >= 40 || pinned(key)) && y <= 690) return;
    await page.mouse.move(640, 400);
    await page.mouse.wheel(0, y > 690 ? 240 : -240);
    await page.waitForTimeout(240);
  }
  throw new Error(`cannot bring ${key} into view: ${JSON.stringify(await nodeRect(page, key))}`);
}

async function clickVisible(page: Page, key: string): Promise<void> {
  await bringIntoView(page, key);
  await clickNode(page, key);
}

async function shellSignedIn(page: Page): Promise<ShellPlatform> {
  const status = async () => page.evaluate(() => window.__walkGame.platform());
  if ((await status()).status !== "signed-in") {
    await clickNode(page, "platform.signin");
    await page.waitForFunction(
      () => {
        const bridge = (
          window as unknown as { __walkGame?: { platform?: () => ShellPlatform } }
        ).__walkGame?.platform?.();
        return bridge !== undefined && bridge.status === "signed-in" && bridge.manifestCount > 0;
      },
      undefined,
      { timeout: t(30_000) },
    );
  }
  return status();
}

type ActionCall = { action: string; input: Record<string, unknown> };
type Failure = { action: string; status: number; body: unknown };

const RUN_ID = "11111111-1111-4111-8111-111111111111";
const CARD_ID = "22222222-2222-4222-8222-222222222222";

const CHAIN_READS = [
  "runs.list",
  "runs.get",
  "jobs.list",
  "workers.list",
  "ops.stack",
  "ops.dependency_health",
  "ops.host_status",
  "ops.host_logs",
  "ops.host_metrics",
  "ops.git_ci_status",
];

// Granted as well so the "no ops.k8s_* call is issued" assertion is meaningful: the screen has
// no such read and must never call one.
const ALL_CHAIN = [
  ...CHAIN_READS,
  "ops.k8s_pods",
  "ops.k8s_events",
  "ops.k8s_flux_status",
  "ops.k8s_deployments",
];

const RUN = {
  id: RUN_ID,
  card_id: CARD_ID,
  project_id: "p1",
  status: "running",
  attempt: 2,
  executor_kind: "agent",
};

const WITHHELD_STACK = {
  tier: "tenant",
  checked_at: "2026-12-25T10:00:00Z",
  app: {
    name: "conveyor",
    version: "0.1.0",
    git_sha: "abcdef1234567890",
    status: "up",
  },
  pods: {
    state: "withheld",
    reason: "no cluster credential in this process",
    items: [],
  },
  dependencies: {
    tier: "tenant",
    checked_at: "2026-12-25T10:00:00Z",
    dependencies: [],
    summary: { up: 2, down: 1, total: 3 },
  },
};

const DEFAULT_WORKERS = {
  queue: [{ kind: "run.execute", status: "pending", count: 4 }],
  hosts: [
    {
      name: "rack-01",
      role: "CI node",
      mechanism: "systemctl",
      units: ["conveyor-agent"],
      enabled: true,
    },
  ],
};

const OK_STACK = {
  tier: "platform",
  checked_at: "2026-12-25T10:00:00Z",
  app: {
    name: "conveyor",
    version: "0.1.0",
    git_sha: "abcdef1234567890",
    status: "up",
  },
  pods: {
    state: "ok",
    namespace: "conveyor",
    count: 2,
    items: [
      { metadata: { name: "conveyor-abc" }, status: { phase: "Running" } },
      { metadata: { name: "conveyor-def" }, status: { phase: "Pending" } },
    ],
  },
  dependencies: {
    tier: "platform",
    checked_at: "2026-12-25T10:00:00Z",
    dependencies: [{ key: "postgres", kind: "tcp", status: "up", checked_at: "2026-12-25T10:00:00Z" }],
  },
};

/**
 * Signs a page into a mocked dev tenant whose runtime reads answer from fixtures: one running
 * run with its job, one queued job, one registered host with one allowlisted unit, the app and
 * dependencies, the pod section (withheld by default) and the host reads.
 */
async function chainFixture(
  page: Page,
  options: { manifest?: string[]; stack?: unknown; workers?: unknown } = {},
): Promise<{ calls: ActionCall[]; failNext: (failure: Failure) => void }> {
  const calls: ActionCall[] = [];
  const manifest = options.manifest ?? ALL_CHAIN;
  const stack = options.stack ?? WITHHELD_STACK;
  const workers = options.workers ?? DEFAULT_WORKERS;
  let failure: Failure | null = null;
  await sealApi(page);
  await page.context().addCookies([
    { name: "conveyor_dev", value: "rack-chain-fixture", url: "http://127.0.0.1:8977" },
  ]);
  await page.route("**/config.json", (route) =>
    route.fulfill({ json: { client_id: "conveyor-game", dev_auth: true, issuer: "" } }),
  );
  await page.route("**/__dev/login", (route) => route.fulfill({ json: { ok: true } }));
  await page.route("**/api/me", (route) =>
    route.fulfill({
      json: {
        principal: SHELL_PRINCIPAL,
        memberships: [SHELL_TENANT],
        active_tenant: SHELL_TENANT,
      },
    }),
  );
  await page.route("**/api/actions", (route) =>
    route.fulfill({
      json: { actions: manifest.map((name) => ({ name, idempotent: true })) },
    }),
  );
  await page.route("**/api/actions/*/invocations", async (route) => {
    const request = route.request();
    const action = new URL(request.url()).pathname.split("/")[3];
    const body = request.postDataJSON() as { input?: Record<string, unknown> } | null;
    const input = body?.input ?? {};
    calls.push({ action, input });
    if (failure && failure.action === action) {
      const answer = failure;
      failure = null;
      await route.fulfill({ status: answer.status, json: answer.body });
      return;
    }
    let output: unknown = { items: [] };
    if (action === "runs.list") {
      output = { items: [RUN], next_cursor: null };
    } else if (action === "runs.get") {
      output = {
        run: RUN,
        job: { id: "job-123456789", kind: "run.execute", status: "running", attempts: 1 },
        steps: [{}, {}],
      };
    } else if (action === "jobs.list") {
      output = {
        items: [
          {
            id: "job-123456789",
            kind: "run.execute",
            status: "pending",
            attempts: 0,
            max_attempts: 3,
            dedupe_key: "run:11111111",
          },
        ],
        next_cursor: null,
      };
    } else if (action === "workers.list") {
      output = workers;
    } else if (action === "ops.stack") {
      output = stack;
    } else if (action === "ops.dependency_health") {
      output = {
        tier: "platform",
        checked_at: "2026-12-25T10:00:00Z",
        dependencies: [
          { key: "postgres", kind: "tcp", status: "up", checked_at: "2026-12-25T10:00:00Z" },
          {
            key: "minio",
            kind: "http",
            status: "down",
            checked_at: "2026-12-25T10:00:00Z",
            reason: "connection refused",
          },
        ],
      };
    } else if (action === "ops.host_status") {
      output = {
        host: "rack-01",
        unit: "conveyor-agent",
        mechanism: "systemctl",
        state: "active",
        detail: "pid 1234",
      };
    } else if (action === "ops.host_logs") {
      output = {
        host: "rack-01",
        unit: "conveyor-agent",
        mechanism: "systemctl",
        lines: 50,
        log: "booting\nready now\n\n",
      };
    } else if (action === "ops.host_metrics") {
      output = {
        host: "rack-01",
        mechanism: "systemctl",
        cpu: { load_1: 1.5, load_5: 1, load_15: 0.5, cores: 8 },
        memory: { total_bytes: 8589934592, used_bytes: 2147483648 },
        disk: {
          mount: "/",
          total_bytes: 107374182400,
          used_bytes: 21474836480,
          available_bytes: 85899345920,
        },
        captured_at_unix_ms: 1,
      };
    } else if (action === "ops.git_ci_status") {
      output = { items: [] };
    }
    await route.fulfill({ json: { output } });
  });
  return {
    calls,
    failNext: (next) => {
      failure = next;
    },
  };
}

async function openHash(page: Page, hash: string): Promise<void> {
  await page.evaluate((hash) => {
    window.location.hash = hash;
  }, hash);
}

async function expectText(page: Page, key: string, value: string): Promise<void> {
  await expect.poll(async () => (await snapshot(page)).texts[key]).toBe(value);
}

test("a run's chain shows the queue, the app and dependencies, the pod section state and the host reads without calling the cluster-only reads", async ({
  page,
}) => {
  test.setTimeout(t(240_000));
  const fixture = await chainFixture(page);
  await openGame(page);
  await shellSignedIn(page);
  await openHash(page, "#/floor/4/dest/operations");
  await waitNode(page, "rack.runs.0");
  await expectText(page, "dest.title", "Operations");

  await expectText(page, "rack.runs.0", "Run 11111111 - running - attempt 2 - card 22222222");
  await expectText(
    page,
    "rack.run.0",
    "Run - 11111111 - running - attempt 2 - card 22222222 - executor agent",
  );
  await expectText(page, "rack.run.1", "Run job - job-1234 - run.execute - running - attempts 1");
  await expectText(page, "rack.run.2", "Steps - 2 recorded");
  await expectText(page, "rack.jobs.0", "run.execute - pending - attempts 0/3 - job job-1234");
  await expectText(page, "rack.workers.0", "Queue run.execute - pending - 4 jobs");
  await expectText(
    page,
    "rack.workers.1",
    "Host rack-01 - systemctl - CI node - units conveyor-agent - enabled",
  );
  await expectText(page, "rack.host.target.0", "Host target - rack-01/conveyor-agent");
  await expectText(page, "rack.stack.0", "App - conveyor 0.1.0 - up - sha abcdef12");
  await expectText(page, "rack.stack.1", "Tier - tenant - checked 2026-12-25");
  await expectText(
    page,
    "rack.stack.2",
    "Pods - withheld - no cluster credential in this process",
  );
  await expectText(
    page,
    "rack.stack.3",
    "Stack dependencies - tenant - 2 up, 1 down, 3 total - checked 2026-12-25",
  );
  expect((await snapshot(page)).nodes["rack.stack.4"]).toBeUndefined();
  await expectText(
    page,
    "rack.dependencies.0",
    "Dependencies - platform - 2 probed - checked 2026-12-25",
  );
  await expectText(page, "rack.dependencies.1", "Dep postgres - up - tcp");
  await expectText(page, "rack.dependencies.2", "Dep minio - down - http - connection refused");
  await expectText(
    page,
    "rack.host.status.0",
    "Host status - rack-01/conveyor-agent - systemctl - active - pid 1234",
  );
  await expectText(
    page,
    "rack.host.logs.0",
    "Host logs - rack-01/conveyor-agent - 50 lines - last ready now",
  );
  await expectText(
    page,
    "rack.host.metrics.0",
    "Host metrics - rack-01 - load 1.50 on 8 cores - memory 2048 / 8192 MiB - disk / 20 / 100 GiB",
  );
  await expect.poll(async () => (await snapshot(page)).texts["rack.cluster"] ?? "").toContain(
    "ops.k8s_*",
  );

  // The selected run resolves through the list pointer; the host reads name the registry host.
  expect(fixture.calls).toContainEqual({ action: "runs.get", input: { id: RUN_ID } });
  expect(fixture.calls).toContainEqual({
    action: "ops.host_status",
    input: { host: "rack-01", unit: "conveyor-agent" },
  });
  expect(fixture.calls).toContainEqual({
    action: "ops.host_logs",
    input: { host: "rack-01", unit: "conveyor-agent", lines: 50 },
  });
  expect(fixture.calls).toContainEqual({
    action: "ops.host_metrics",
    input: { host: "rack-01" },
  });
  await page.screenshot({path:test.info().outputPath("runtime.png")});
  await clickVisible(page, "rack.filter.host");
  await expect.poll(async () => (await snapshot(page)).nodes["rack.run.heading"]?.[2] ?? 0).toBe(0);
  await page.screenshot({path:test.info().outputPath("host.png")});
  await clickVisible(page, "rack.filter.all");
  await expect.poll(async () => (await snapshot(page)).nodes["rack.run.heading"]?.[2]).toBeGreaterThan(0);
  // No cluster-only ops.k8s_* read is issued, and every call is one of the granted reads.
  // The platform bridge's boot always calls `decisions.list` (the platform read model); it is
  // not a chain read, so the chain-read assertion skips it.
  expect(fixture.calls.filter((call) => call.action.startsWith("ops.k8s_"))).toEqual([]);
  for (const call of fixture.calls.filter((call) => call.action !== "decisions.list")) {
    expect(CHAIN_READS, `${call.action} is a granted chain read`).toContain(call.action);
  }
});

test("the Platform screen shows an ok pod section with namespace and pods and a refused host read verbatim", async ({
  page,
}) => {
  test.setTimeout(t(240_000));
  const fixture = await chainFixture(page, { stack: OK_STACK });
  await openGame(page);
  await shellSignedIn(page);
  fixture.failNext({
    action: "ops.host_status",
    status: 403,
    body: {
      type: "forbidden",
      title: "Forbidden",
      status: 403,
      detail: "the host agent refused this role",
      request_id: "r1",
    },
  });
  await openHash(page, "#/floor/6/dest/platform");
  await waitNode(page, "rack.stack.2");
  await expectText(page, "dest.title", "Platform");
  // Neither the desktop title nor the first card heading should wrap vertically.
  for (const key of ["dest.title", "rack.run.heading"]) {
    await expect.poll(async () => {
      const height = (await nodeRect(page, key))[3];
      return height > 0 && height < 50;
    }, { message: `${key} fits a single desktop line` }).toBe(true);
  }
  await expect.poll(async () => (await snapshot(page)).texts["rack.signal.apps"])
    .toContain("1 up - 1 down");
  await expectText(page, "rack.stack.2", "Pods - ok - namespace conveyor - 2 pods");
  await expectText(page, "rack.stack.3", "Pod - conveyor-abc - Running");
  await expectText(page, "rack.stack.4", "Pod - conveyor-def - Pending");
  await expectText(
    page,
    "rack.stack.5",
    "Stack dependencies - platform - 1 probed - checked 2026-12-25",
  );
  // The refused host status read is shown verbatim; the other host reads and sections render.
  await expect
    .poll(async () => (await snapshot(page)).texts["rack.host.status.problem"] ?? "")
    .toContain("the host agent refused this role");
  expect((await snapshot(page)).nodes["rack.host.status.0"]).toBeUndefined();
  await expectText(
    page,
    "rack.host.logs.0",
    "Host logs - rack-01/conveyor-agent - 50 lines - last ready now",
  );
  await expectText(
    page,
    "rack.host.metrics.0",
    "Host metrics - rack-01 - load 1.50 on 8 cores - memory 2048 / 8192 MiB - disk / 20 / 100 GiB",
  );
  expect(fixture.calls.filter((call) => call.action.startsWith("ops.k8s_"))).toEqual([]);
  const layout = async () => {
    const { nodes } = await snapshot(page);
    const run = nodes["rack.run.heading"];
    const queue = nodes["rack.queue.heading"];
    if (!run?.[2] || !queue?.[2]) return "pending";
    if (queue[0] > run[0] + run[2] && Math.abs(run[1] - queue[1]) < 3) return "grid";
    if (Math.abs(run[0] - queue[0]) < 3 && queue[1] > run[1] + run[3]) return "stack";
    return "pending";
  };
  await expect.poll(layout).toBe("grid");
  await page.screenshot({ path: test.info().outputPath("platform.png") });
  await page.setViewportSize({ width: 390, height: 844 });
  await expect.poll(layout).toBe("stack");
  for (const key of ["dest.close", "dest.sections", "rack.filter.apps", "rack.filter.host"]) {
    const [x, y, w, h] = await nodeRect(page, key);
    expect(x).toBeGreaterThanOrEqual(0);
    expect(x + w).toBeLessThanOrEqual(391);
    expect(y + h).toBeLessThanOrEqual(844);
  }
  await page.screenshot({ path: test.info().outputPath("platform-mobile.png") });
  await page.setViewportSize({ width: 1505, height: 745 });
  await expect.poll(layout).toBe("grid");
  await page.screenshot({ path: test.info().outputPath("platform-wide.png") });
});

test("the runtime rack chain shows denied reads honestly when the role lacks the grants", async ({
  page,
}) => {
  test.setTimeout(t(180_000));
  const fixture = await chainFixture(page, { manifest: ["runs.list"] });
  await openGame(page);
  await shellSignedIn(page);
  await openHash(page, "#/floor/4/dest/operations");
  await waitNode(page, "rack.runs.0");
  await expectText(page, "rack.runs.0", "Run 11111111 - running - attempt 2 - card 22222222");
  await expect
    .poll(async () => (await snapshot(page)).texts["rack.jobs.denied"] ?? "")
    .toContain("Not granted for this role.");
  const ui = await snapshot(page);
  for (const key of [
    "rack.run.denied",
    "rack.jobs.denied",
    "rack.workers.denied",
    "rack.host.target.denied",
    "rack.stack.denied",
    "rack.dependencies.denied",
    "rack.host.status.denied",
    "rack.host.logs.denied",
    "rack.host.metrics.denied",
  ]) {
    expect(ui.texts[key], `${key} is drawn`).toContain("Not granted for this role.");
  }
  expect(ui.nodes["rack.run.0"]).toBeUndefined();
  expect(ui.nodes["rack.jobs.0"]).toBeUndefined();
  expect(ui.nodes["rack.stack.0"]).toBeUndefined();
  expect(ui.nodes["rack.host.status.0"]).toBeUndefined();
  expect(
    fixture.calls.map((call) => call.action).filter((action) => action !== "decisions.list"),
  ).toEqual(["runs.list"]);
});

test("the runtime rack chain refuses a hostile host name before any request", async ({ page }) => {
  test.setTimeout(t(180_000));
  const fixture = await chainFixture(page, {
    workers: {
      queue: [],
      hosts: [
        {
          name: "rack-01; reboot",
          role: "CI node",
          mechanism: "systemctl",
          units: ["conveyor-agent"],
          enabled: true,
        },
      ],
    },
  });
  await openGame(page);
  await shellSignedIn(page);
  await openHash(page, "#/floor/4/dest/operations");
  await waitNode(page, "rack.host.target.0");
  await expectText(page, "rack.host.target.0", "Host target - refused - invalid host name");
  await expect
    .poll(async () => (await snapshot(page)).texts["rack.host.status.refused"] ?? "")
    .toContain("Host name refused before any request");
  const ui = await snapshot(page);
  expect(ui.texts["rack.host.logs.refused"] ?? "").toContain(
    "Host name refused before any request",
  );
  expect(ui.texts["rack.host.metrics.refused"] ?? "").toContain(
    "Host name refused before any request",
  );
  expect(ui.nodes["rack.host.status.0"]).toBeUndefined();
  // The refused name was never sent: no ops.host_* invocation was made, and the other
  // sections still rendered their rows.
  expect(fixture.calls.filter((call) => call.action.startsWith("ops.host_"))).toEqual([]);
  expect(
    fixture.calls
      .map((call) => call.action)
      .filter((action) => action !== "decisions.list")
      .sort(),
  ).toEqual([
    "jobs.list",
    "ops.dependency_health",
    "ops.git_ci_status",
    "ops.stack",
    "runs.get",
    "runs.list",
    "workers.list",
  ]);
});

test("the runtime rack chain refuses a hostile unit name before any request", async ({ page }) => {
  test.setTimeout(t(180_000));
  const fixture = await chainFixture(page, {
    workers: {
      queue: [],
      hosts: [
        {
          name: "rack-01",
          role: "CI node",
          mechanism: "systemctl",
          units: ["../evil"],
          enabled: true,
        },
      ],
    },
  });
  await openGame(page);
  await shellSignedIn(page);
  await openHash(page, "#/floor/4/dest/operations");
  await waitNode(page, "rack.host.target.0");
  await expectText(page, "rack.host.target.0", "Host target - rack-01 - refused - invalid unit name");
  await expect
    .poll(async () => (await snapshot(page)).texts["rack.host.metrics.refused"] ?? "")
    .toContain("Unit name refused before any request");
  const ui = await snapshot(page);
  expect(ui.texts["rack.host.status.refused"] ?? "").toContain(
    "Unit name refused before any request",
  );
  expect(ui.nodes["rack.host.status.0"]).toBeUndefined();
  expect(fixture.calls.filter((call) => call.action.startsWith("ops.host_"))).toEqual([]);
});

test("the B1–B3 runtime stations name the rack chain and open it on Operations and Platform", async ({
  page,
}) => {
  test.setTimeout(t(240_000));
  await chainFixture(page);
  await openGame(page);
  await shellSignedIn(page);
  await openHash(page, "#/floor/6/room/run");
  await waitNode(page, "world.rack_chain");
  await expect
    .poll(async () => (await snapshot(page)).texts["world.rack_chain"] ?? "")
    .toContain("Runtime rack chain");
  await waitNode(page, "world.rack_chain.open");
  await clickVisible(page, "world.rack_chain.open");
  await expectText(page, "dest.title", "Operations");
  await waitNode(page, "rack.runs.0");

  // A service station's primary destination is Platform, which renders the same chain.
  await openHash(page, "#/floor/6/room/svc");
  await waitNode(page, "world.rack_chain");
  await waitNode(page, "world.workstation");
  await clickVisible(page, "world.workstation");
  await expectText(page, "dest.title", "Platform");
  await waitNode(page, "rack.stack.0");

  // The frozen /execution screen keeps its four wave-8 reads and draws no rack chain.
  await openHash(page, "#/floor/3/dest/execution");
  await expectText(page, "dest.title", "Execution room");
  expect((await snapshot(page)).nodes["rack.heading"]).toBeUndefined();
});
