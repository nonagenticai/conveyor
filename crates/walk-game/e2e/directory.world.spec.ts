import { expect, test, type Page } from "@playwright/test";
import { t } from "./timeouts";
import { sealApi } from "./fixture";

type Game = {
  state(): {
    avatar: [number, number];
    floor: number;
    liftPhase: string;
    liftTarget: number;
    speakingRoom: string | null;
    sheetOpen: boolean;
    frame: number;
    camera: [number, number, number];
    yaw: number;
    colleagues: Record<string, [number, number]>;
    prompt: string;
    look: { targets: number; wired: number };
  };
  ui(): {
    nodes: Record<string, [number, number, number, number]>;
    texts: Record<string, string>;
  };
  platform(): { status: string; manifestCount: number };
};

const ui = (page: Page) => page.evaluate(() => (window as unknown as { __walkGame: Game }).__walkGame.ui());
const state = (page: Page) => page.evaluate(() => (window as unknown as { __walkGame: Game }).__walkGame.state());

async function open(page: Page) {
  await page.route("**/config.json", route => route.fulfill({ json: {} }));
  await page.goto("/");
  await page.waitForFunction(() =>
    (window as unknown as { __walkGame?: Game }).__walkGame?.platform().status === "signed-out",
  );
}

async function press(page: Page, key: string, touch = false) {
  // Bevy retains hidden pager nodes with zero size between layouts.
  await expect.poll(async () => {
    const rect = (await ui(page)).nodes[key];
    return rect && rect[2] > 0 && rect[3] > 0;
  }, { message: `Waiting for a visible ${key}` }).toBe(true);
  // A list that was just filtered or paged is still being laid out: aim once it holds still.
  let last = "";
  await expect.poll(async () => {
    const now = JSON.stringify((await ui(page)).nodes[key]);
    const still = now === last;
    last = now;
    return still;
  }, { message: `Waiting for ${key} to hold still`, intervals: [100] }).toBe(true);
  const [x, y, w, h] = (await ui(page)).nodes[key];
  const canvas = (await page.locator("#walk-game-canvas").boundingBox())!;
  expect(y + h).toBeLessThanOrEqual(canvas.height);
  expect(x + w).toBeLessThanOrEqual(canvas.width);
  const cx = canvas.x + x + w / 2;
  const cy = canvas.y + y + h / 2;
  if (touch) await page.touchscreen.tap(cx, cy);
  else {
    await page.mouse.move(cx, cy);
    await page.waitForTimeout(100);
    await page.mouse.click(cx, cy, { delay: 120 });
  }
}

test("people directory previews another floor and walks to Sofia Moss by lift", async ({ page }, testInfo) => {
  test.setTimeout(t(150_000));
  await open(page);
  const start = await state(page);
  expect(start.floor).toBe(5);
  await page.locator("#walk-game-canvas").focus();
  await page.keyboard.press("F3");
  await press(page, "directory.people");
  await press(page, "directory.floor.T2");
  await expect.poll(async () => (await ui(page)).texts["directory.people.floor"]).toContain("Tactical floor 2");
  await press(page, "directory.people.prev");
  await expect.poll(async () => (await ui(page)).texts["directory.name.lead3"]).toBe("Sofia Moss");
  expect((await ui(page)).texts["directory.role.lead3"]).toContain("IT Operations");
  expect((await state(page)).floor).toBe(start.floor);
  expect((await state(page)).avatar).toEqual(start.avatar);
  await page.screenshot({ path: testInfo.outputPath("directory-sofia.png") });
  await press(page, "directory.visit.lead3");
  await expect.poll(async () => (await ui(page)).nodes.directory).toBeUndefined();
  await expect.poll(async () => {
    const s = await state(page);
    return s.floor === 5 && s.liftPhase === "riding" && s.liftTarget === 2;
  }, { timeout: t(65_000), intervals: [100, 200] }).toBe(true);
  await page.screenshot({ path: testInfo.outputPath("directory-lift.png") });
  await expect.poll(async () => (await state(page)).speakingRoom, { timeout: t(65_000) }).toBe("lead3");
  expect(await state(page)).toMatchObject({ floor: 2, sheetOpen: false });
  await page.screenshot({ path: testInfo.outputPath("directory-arrival.png") });
});

test.describe("compact people directory", () => {
  test.use({ hasTouch: true, viewport: { width: 390, height: 844 } });

  test("find an approvals desk by workspace and visit by touch", async ({ page }, testInfo) => {
    await open(page);
    const tap = (key: string) => press(page, key, true);
    await tap("hud.directory");
    await tap("directory.people");
    await tap("directory.work");
    await tap("directory.people.next");
    await expect.poll(async () => (await ui(page)).nodes["directory.work/documents"]).toBeDefined();
    await tap("directory.people.prev");
    await expect.poll(async () => (await ui(page)).nodes["directory.work/approvals"]).toBeDefined();
    await page.screenshot({path:testInfo.outputPath("workspaces.png")});
    await tap("directory.work/approvals");
    await expect.poll(async () => (await ui(page)).texts["directory.job.op1"]).toContain("Main workspace");
    expect((await ui(page)).texts["directory.name.op1"]).toBe("Amal Ray");
    await page.screenshot({path:testInfo.outputPath("approvals-desks.png")});
    await tap("directory.visit.op1");
    await expect.poll(async () => (await state(page)).speakingRoom, {timeout:t(50_000)}).toBe("op1");
    expect((await ui(page)).nodes["hud.prompt.J"]).toBeUndefined();
    await tap("hud.prompt.E");
    await expect.poll(async () => (await state(page)).sheetOpen).toBe(true);
    await tap("world.workstation");
    await expect(page).toHaveURL(/#\/floor\/5\/dest\/approvals$/);
  });

  test("find a same-floor colleague by role and visit with touch", async ({ page }, testInfo) => {
    test.setTimeout(t(80_000));
    await open(page);
    await press(page, "hud.directory", true);
    await press(page, "directory.people", true);
    await expect.poll(async () => (await ui(page)).texts["directory.name.op1"]).toBe("Amal Ray");
    await press(page, "directory.people.next", true);
    await expect.poll(async () => (await ui(page)).texts["directory.name.op3"]).toBe("Hugo Marsh");
    await press(page, "directory.people.next", true);
    await expect.poll(async () => (await ui(page)).texts["directory.role.op9"]).toBe("Solution design agent");
    await page.screenshot({ path: testInfo.outputPath("compact-directory.png") });
    await press(page, "directory.visit.op9", true);
    await expect.poll(async () => (await state(page)).speakingRoom, { timeout: t(50_000) }).toBe("op9");
    expect(await state(page)).toMatchObject({ floor: 5, sheetOpen: false });
    await press(page, "hud.prompt.T", true);
    await expect.poll(async () => (await ui(page)).texts["world.toolkits"]).toContain("Sign in");
    await press(page, "world.toolbox.close", true);
    await expect.poll(async () => (await ui(page)).nodes["hud.prompt.T"]).toBeDefined();
    expect((await state(page)).speakingRoom).toBe("op9");
    await page.screenshot({ path: testInfo.outputPath("compact-conversation.png") });
  });
});

test("custom round pauses for a workstation before continuing by lift", async ({ page }, testInfo) => {
  test.setTimeout(t(190_000));
  await open(page);
  await page.locator("#walk-game-canvas").focus();
  await page.keyboard.press("F3");
  await press(page, "directory.people");
  await press(page, "directory.add.op1");
  await press(page, "directory.floor.T2");
  await press(page, "directory.people.prev");
  await press(page, "directory.add.lead3");
  await press(page, "directory.round");
  await expect.poll(async () => (await ui(page)).nodes["directory.remove.op1"]).toBeDefined();
  await expect.poll(async () => (await ui(page)).nodes["directory.remove.lead3"]).toBeDefined();
  await page.screenshot({ path: testInfo.outputPath("round.png") });
  await press(page, "directory.start");
  await expect.poll(async () => (await state(page)).speakingRoom, { timeout: t(50_000) }).toBe("op1");
  await expect.poll(async () => (await ui(page)).nodes["hud.prompt.N"]).toBeDefined();
  await page.waitForTimeout(900);
  await page.screenshot({ path: testInfo.outputPath("first-stop.png") });
  await press(page, "hud.prompt.E");
  await expect.poll(async () => (await state(page)).sheetOpen).toBe(true);
  await press(page, "world.sheet.next");
  await expect.poll(async () => (await state(page)).speakingRoom, { timeout: t(110_000) }).toBe("lead3");
  await page.waitForTimeout(900);
  expect((await ui(page)).nodes["hud.prompt.N"]).toBeUndefined();
  await page.screenshot({ path: testInfo.outputPath("round-complete.png") });
});

test.describe("touch rounds", () => {
  test.use({ hasTouch: true, viewport: { width: 390, height: 844 } });
  test("choose a preset, remove a stop and cancel without losing the plan", async ({ page }, testInfo) => {
    await open(page);
    const tap = (key: string) => press(page, key, true);
    await tap("hud.directory");
    await tap("directory.people");
    await tap("directory.round");
    await tap("directory.route.0");
    await expect.poll(async () => (await ui(page)).nodes["directory.remove.op4"]).toBeDefined();
    await tap("directory.people.next");
    await expect.poll(async () => (await ui(page)).nodes["directory.remove.lead3"]).toBeDefined();
    await tap("directory.people.prev");
    await tap("directory.remove.op4");
    await expect.poll(async () => (await ui(page)).nodes["directory.remove.op4"]).toBeUndefined();
    await page.screenshot({ path: testInfo.outputPath("mobile-round.png") });
    await tap("directory.start");
    await tap("hud.prompt.Esc");
    await tap("hud.directory");
    await tap("directory.people");
    await tap("directory.round");
    await expect.poll(async () => (await ui(page)).nodes["directory.remove.op6"]).toBeDefined();
    await tap("directory.clear");
    await expect.poll(async () => (await ui(page)).nodes["directory.route.0"]).toBeDefined();
  });
});

test("prioritize a stop and recover a paused round after reload", async ({ page }, testInfo) => {
  await open(page);
  await press(page, "hud.directory");
  await press(page, "directory.people");
  await press(page, "directory.jobs");
  await expect.poll(async () => (await ui(page)).texts["directory.jobs.empty"]).toContain("Sign in");
  expect((await ui(page)).nodes["directory.visit.op1"]).toBeUndefined();
  await press(page, "directory.round");
  await press(page, "directory.route.0");
  await press(page, "directory.people.next");
  await press(page, "directory.first.lead3");
  await expect.poll(async () => (await ui(page)).nodes["directory.first.op4"]).toBeDefined();
  await page.reload();
  await page.waitForFunction(() => (window as unknown as {__walkGame?: Game}).__walkGame?.platform().status === "signed-out");
  await press(page, "hud.directory");
  await press(page, "directory.people");
  await press(page, "directory.round");
  await expect.poll(async () => (await ui(page)).nodes["directory.first.op4"]).toBeDefined();
  expect((await ui(page)).nodes["directory.remove.lead3"]).toBeDefined();
  expect((await ui(page)).nodes["directory.first.lead3"]).toBeUndefined();
  await page.screenshot({path: testInfo.outputPath("restored.png")});
  await press(page, "directory.clear");
  await expect.poll(() => page.evaluate(() => sessionStorage.getItem("walk.round.v1"))).toBeNull();
});

test("Back and Escape restore the directory after browsing people", async ({ page }) => {
  await open(page);
  await press(page, "hud.directory");
  await press(page, "directory.people");
  await press(page, "directory.people.back");
  await expect.poll(async () => (await ui(page)).nodes["directory.roster"]).toBeUndefined();
  await press(page, "directory.people");
  await press(page, "directory.jobs");
  await page.keyboard.press("Escape");
  await expect.poll(async () => (await ui(page)).nodes["directory.roster"]).toBeUndefined();
  await press(page, "directory.people");
  await expect.poll(async () => (await ui(page)).nodes["directory.browse"]).toBeDefined();
});

async function openJobsFixture(page: Page) {
  const tenant = { tenant_id: "visit-tenant", slug: "visit", name: "Visit", role: "member" };
  const principal = { id: "walker", display_name: "Walker", subject: "dev:walker" };
  await sealApi(page);
  await page.context().addCookies([{ name: "conveyor_dev", value: "visit-fixture", url: "http://127.0.0.1:8977" }]);
  await page.route("**/config.json", route => route.fulfill({ json: { dev_auth: true } }));
  await page.route("**/api/me", route => route.fulfill({ json: { principal, memberships: [tenant], active_tenant: tenant } }));
  await page.route("**/api/actions", route => route.fulfill({ json: {
    actions: ["positions.list", "runs.list"].map(name => ({ name, idempotent: true })),
  } }));
  await page.route("**/api/actions/*/invocations", route => {
    const request = route.request();
    expect(request.headers()["x-active-tenant"]).toBe(tenant.tenant_id);
    const action = new URL(request.url()).pathname.split("/")[3];
    const send = (output: unknown) => route.fulfill({ json: { output } });
    if (action === "positions.list") return send(["op1", "lead3", "op9"].map(station => ({
      id: station, title: station, status: "active", binding_id: station + "-job", meta: { station },
    })));
    if (action === "runs.list") return send({ items: ["op1", "lead3", "unbound", "op9"].map((id, i) => ({
      id, job_binding_id: id + "-job", status: ["running", "waiting_approval", "failed", "failed"][i],
      attempt: 1, created_at: "2026-12-16T08:00:00Z",
    })) });
    return route.abort();
  });
  await page.goto("/");
  await page.waitForFunction(() => (window as unknown as {__walkGame?: Game}).__walkGame?.platform().manifestCount === 2);
  await page.locator("#walk-game-canvas").focus();
}

test.describe("touch job review", () => {
  test.use({ hasTouch: true, viewport: { width: 390, height: 844 } });
  test("review a failed job during a mobile visit (fixture)", async ({ page }, testInfo) => {
    test.setTimeout(t(80_000));
    await openJobsFixture(page);
    const tap = (key: string) => press(page, key, true);
    await tap("hud.directory");
    await tap("directory.people");
    await tap("directory.jobs");
    await tap("directory.triage");
    await tap("directory.first.op9");
    await expect.poll(async () => (await ui(page)).nodes["directory.first.lead3"]).toBeDefined();
    await tap("directory.start");
    await expect.poll(async () => (await state(page)).speakingRoom, { timeout: t(50_000) }).toBe("op9");
    await page.waitForTimeout(900);
    await expect.poll(async () => (await ui(page)).texts["hud.prompt.job"]).toContain("failed");
    await expect.poll(async () => (await ui(page)).texts["hud.prompt.round"]).toContain("Sofia Moss");
    await page.screenshot({ path: testInfo.outputPath("mobile-job.png") });
    await tap("hud.prompt.J");
    await expect.poll(async () => (await ui(page)).texts["world.activity.run"]).toContain("op9");
    await tap("world.activity.back");
    await expect.poll(async () => (await ui(page)).nodes["hud.prompt.N"]).toBeDefined();
  });
});

test("jobs guide the walker to a bound desk across floors (fixture)", async ({ page }, testInfo) => {
  test.setTimeout(t(160_000));
  await openJobsFixture(page);
  await expect.poll(async () => (await ui(page)).texts["hud.minimap.failed"]).toBe("1 failed");
  const hud = await ui(page);
  expect(hud.nodes["platform.create"]).toBeUndefined();
  expect(hud.nodes["platform.edit"]).toBeUndefined();
  await page.screenshot({path:testInfo.outputPath("lobby.png")});
  await page.keyboard.press("F3");
  await press(page, "directory.people");
  await press(page, "directory.jobs");
  await expect.poll(async () => (await ui(page)).texts["directory.job.lead3"]).toContain("waiting approval");
  const board = await ui(page);
  expect(board.texts["directory.job.lead3"]).toContain("T2");
  expect(board.nodes["directory.visit.lead3"][1]).toBeLessThan(board.nodes["directory.visit.op9"][1]);
  expect(board.nodes["directory.visit.op9"][1]).toBeLessThan(board.nodes["directory.visit.op1"][1]);
  expect(board.texts["directory.people.floor"]).toContain("of 3");
  await page.screenshot({path: testInfo.outputPath("jobs.png")});
  await press(page, "directory.triage");
  await expect.poll(async () => (await ui(page)).texts["directory.stop.lead3"]).toContain("waiting approval");
  const plan = await ui(page);
  expect(plan.texts["directory.stop.op9"]).toContain("failed");
  expect(plan.nodes["directory.remove.op1"]).toBeUndefined();
  expect(plan.nodes["directory.first.lead3"]).toBeUndefined();
  expect(plan.nodes["directory.first.op9"]).toBeDefined();
  await page.screenshot({path: testInfo.outputPath("attention.png")});
  await press(page, "directory.start");
  await page.waitForTimeout(2100);
  await page.screenshot({path: testInfo.outputPath("walk.png")});
  await expect.poll(async () => (await state(page)).speakingRoom, {timeout:t(115_000)}).toBe("lead3");
  await page.waitForTimeout(1000);
  const [sx, sy] = (await state(page)).colleagues.lead3;
  expect(sx).toBeGreaterThan(280);
  expect(sx).toBeLessThan(920);
  expect(sy).toBeGreaterThan(100);
  expect(sy).toBeLessThan(540);
  await expect.poll(async () => (await ui(page)).texts["hud.minimap.approval"]).toBe("1 approval");
  await expect.poll(async () => (await ui(page)).texts["hud.prompt.job"]).toContain("waiting approval");
  await page.screenshot({path: testInfo.outputPath("conversation.png")});
  await press(page, "hud.prompt.J");
  await expect.poll(async () => (await ui(page)).texts["world.activity.run"]).toContain("lead3");
  await expect.poll(async () => (await ui(page)).texts["world.activity.status"]).toContain("cannot use tool_calls.list");
  await page.screenshot({path: testInfo.outputPath("job-review.png")});
  await press(page, "world.activity.back");
  await expect.poll(async () => (await state(page)).speakingRoom).toBe("lead3");
  await expect.poll(async () => (await ui(page)).nodes["hud.prompt.N"]).toBeDefined();
  await page.keyboard.press("j");
  await expect.poll(async () => (await ui(page)).texts["world.activity.run"]).toContain("lead3");
  await press(page, "world.activity.back");
  await press(page, "hud.prompt.E");
  await expect.poll(async () => (await ui(page)).texts["world.sheet.job"]).toContain("waiting_approval");
  await page.waitForTimeout(800);
  const [dx, dy] = (await state(page)).colleagues.lead3;
  expect(Math.hypot(dx - sx, dy - sy)).toBeLessThan(100);
  await page.screenshot({path: testInfo.outputPath("workstation.png")});
});

test("walk from a design workstation to a related colleague", async ({page}, testInfo) => {
  test.setTimeout(t(90_000));
  await page.route("**/config.json", route => route.fulfill({ json: {} }));
  await page.goto("/#/floor/5/room/op9");
  await page.waitForFunction(() => {
    const s = (window as unknown as {__walkGame?: Game}).__walkGame?.state();
    return s?.sheetOpen && s.frame > 10 && s.look.targets > 0 && s.look.targets === s.look.wired;
  });
  await press(page, "world.sheet.tools");
  await press(page, "world.peers");
  await expect.poll(async () => (await ui(page)).nodes["world.peer.op8"]).toBeDefined();
  await page.screenshot({path:testInfo.outputPath("peers.png")});
  await press(page, "world.peer.op8");
  await expect.poll(async () => (await state(page)).speakingRoom, {timeout:t(60_000)}).toBe("op8");
  await page.waitForTimeout(1000);
  await page.screenshot({path:testInfo.outputPath("design.png")});
  const framed = await state(page);
  const [x, y] = framed.colleagues.op8;
  expect(x).toBeGreaterThan(300);
  expect(x).toBeLessThan(980);
  expect(y).toBeGreaterThan(100);
  expect(y).toBeLessThan(540);
  // A real drag must release the conversation camera, even while speaking.
  await page.mouse.move(350, 230);
  await page.mouse.down();
  await page.mouse.move(550, 230, { steps: 12 });
  await page.mouse.up();
  await expect.poll(async () => Math.abs((await state(page)).yaw - framed.yaw)).toBeGreaterThan(0.3);
  await expect.poll(async () => {
    const { camera } = await state(page);
    return Math.hypot(camera[0] - framed.camera[0], camera[2] - framed.camera[2]);
  }).toBeGreaterThan(0.45);
  expect((await state(page)).speakingRoom).toBe("op8");
  await page.keyboard.press("KeyR");
  await expect.poll(async () => (await state(page)).yaw).toBe(0);
});

test("approach a work package board and inspect its station", async ({page}, testInfo) => {
  test.setTimeout(t(90_000));
  await page.route("**/config.json", route => route.fulfill({ json: {} }));
  await page.goto("/#/floor/5/room/cellWP-101");
  await page.waitForFunction(() => {
    const s = (window as unknown as {__walkGame?: Game}).__walkGame?.state();
    return s?.sheetOpen && s.frame > 10 && s.look.targets > 0 && s.look.targets === s.look.wired;
  });
  await press(page, "world.sheet.visit");
  await expect.poll(async () => (await state(page)).prompt).toContain("Walking to");
  await expect.poll(async () => (await state(page)).speakingRoom, {timeout:t(60_000)}).toBe("cellWP-101");
  await page.waitForTimeout(1000);
  await page.screenshot({path:testInfo.outputPath("board.png")});
  await press(page, "hud.prompt.E");
  await expect.poll(async () => (await ui(page)).nodes["world.workstation"]).toBeDefined();
});

test("two accounts share a seat inbox and only its holder can request a card handoff (fixture)", async ({ browser, baseURL }, testInfo) => {
  test.setTimeout(t(170_000));
  const owner = "10000000-0000-4000-8000-000000000001";
  const guest = "20000000-0000-4000-8000-000000000002";
  const position = "30000000-0000-4000-8000-000000000003";
  const peer = "40000000-0000-4000-8000-000000000004";
  const card = "50000000-0000-4000-8000-000000000005";
  const binding = "60000000-0000-4000-8000-000000000006";
  const tenant = {tenant_id: "studio-fixture", slug: "studio", name: "Studio", role: "member"};
  const notes: Record<string, unknown>[] = [];
  const requests: Record<string, unknown>[] = [];
  const guidance: unknown[] = [];
  let hold: { action: string; until: Promise<void> } | undefined;
  const grants = ["positions.list", "messages.list", "messages.post", "runs.nudge", "queues.position", "collaboration.list", "collaboration.request", "collaboration.answer"];
  const created_at = "2026-12-29T11:00:00Z";
  const visit = async (id: string) => {
    const page = await browser.newPage({ baseURL, viewport: { width: 1440, height: 960 } });
    await sealApi(page);
    await page.context().addCookies([{name: "conveyor_dev", value: "seat-fixture", url: baseURL!}]);
    const principal = { id, display_name: id === owner ? "Devon" : "Rae", subject: "dev:" + id };
    await page.route("**/config.json", route => route.fulfill({ json: { dev_auth: true } }));
    await page.route("**/api/me", route => route.fulfill({ json: { principal, memberships: [tenant], active_tenant: tenant } }));
    await page.route("**/api/actions", route => route.fulfill({ json: {
      actions: grants.map(name => ({ name, idempotent: name.endsWith(".list") || name === "queues.position" })),
    } }));
    await page.route("**/api/actions/*/invocations", async route => {
      const req = route.request();
      const action = new URL(req.url()).pathname.split("/")[3];
      const input = req.postDataJSON().input;
      expect(req.headers()["x-active-tenant"]).toBe(tenant.tenant_id);
      const send = (output: unknown) => route.fulfill({ json: { output } });
      if (hold?.action === action) await hold.until;
      if (action === "positions.list") return send([
        {id: position, title:"Service design", status:"active", holder_user_id:owner, meta:{station:"op0"}},
        {id: peer, title:"Design review", status:"active", binding_id:binding, meta:{station:"op1"}},
      ]);
      if (action === "queues.position") {
        expect(input).toEqual({position_id:position});
        return send([{root_position_id:position, position_id:position, card_id:card, board_id:binding,
          assignee_id:owner, run_id:binding, run_status:"running", card_name:"Review the delivery brief", depth:0, leased:false, list_kind:"active"}]);
      }
      if (action === "messages.list") {
        expect(input.to_position_id).toBe(position);
        return send({messages:notes});
      }
      if (action === "messages.post") {
        expect(input).toEqual({to_position_id:position, intent:"ask", body:"Can you review the brief?"});
        notes.push({...input, id:card, sender_id:id, created_at});
        return send(notes[0]);
      }
      if (action === "runs.nudge") {
        expect(input).toEqual({ run_id: binding, message: "Check scope" });
        guidance.push(input);
        return send({ ...input, id: card, status: "pending", created_at });
      }
      if (action === "collaboration.request") {
        expect(id).toBe(owner);
        expect(input).toEqual({from_position_id:position,to_position_id:peer,subject_id:card,subject_kind:"card",kind:"handoff",card_id:card});
        requests.push({...input, id:binding, created_at});
        return send(requests[0]);
      }
      if (action === "collaboration.list") return send({items:input.from_position_id === position ? requests : []});
      return send({ items: [] });
    });
    await page.goto("/");
    await page.waitForFunction(() => (window as unknown as {__walkGame?:Game}).__walkGame?.platform().manifestCount);
    await page.locator("#walk-game-canvas").focus();
    await page.keyboard.press("F3");
    await press(page,"directory.people");
    await press(page,"directory.seats");
    await expect.poll(async () => (await ui(page)).texts["directory.seats.floor"]).toContain("O1");
    await press(page,"directory.seats.map.op0");
    await page.screenshot({path:testInfo.outputPath("seats.png")});
    await press(page,"directory.sit.op0");
    await expect.poll(async () => (await ui(page)).nodes["world.seat.stand"],{timeout:t(35_000)}).toBeDefined();
    return page;
  };
  const writer = await visit(guest);
  await press(writer,"world.seat.queue");
  await expect.poll(async () => (await ui(writer)).texts["world.seat-queue.title.0"]).toContain("Review the delivery brief");
  expect((await ui(writer)).nodes["world.seat-queue.handoff.0"]).toBeUndefined();
  await press(writer,"world.seat-queue.close");
  await press(writer,"world.seat.collaborate");
  await press(writer,"world.seat_collab.body");
  await writer.keyboard.type("Can you review the brief?");
  await press(writer,"world.seat_collab.post.ask");
  await expect.poll(() => notes.length).toBe(1);
  const holder = await visit(owner);
  await press(holder,"world.seat.collaborate");
  await expect.poll(async () => (await ui(holder)).texts["world.seat_collab.note.0"]).toContain("Can you review the brief?");
  await holder.screenshot({path:testInfo.outputPath("shared-inbox.png")});
  await press(holder,"world.seat_collab.close");
  await press(holder,"world.seat.queue");
  await expect.poll(async () => (await ui(holder)).nodes["world.seat-queue.handoff.0"]).toBeDefined();
  await holder.screenshot({path:testInfo.outputPath("queue.png")});
  await press(holder,"world.seat-queue.mine");
  const review = async () => {
    await press(holder,"world.seat-queue.steer.0");
    await press(holder,"world.steer.message");
    await holder.keyboard.type("Check scope");
    await press(holder,"world.steer.review");
    expect(guidance).toHaveLength(0);
  };
  /** Sends, then closes the dialog while the read before the write is still unanswered. */
  const closeWhileChecking = async (dialog: string, button: string, read: string) => {
    let release = () => {};
    hold = { action: read, until: new Promise<void>(resolve => { release = resolve; }) };
    const path = `/api/actions/${read}/invocations`;
    const asked = holder.waitForRequest(`**${path}`);
    await press(holder,`${dialog}.${button}`);
    await asked;
    await expect.poll(async () => (await ui(holder)).texts[`${dialog}.status`]).toContain("Checking");
    await press(holder,`${dialog}.close`);
    await expect.poll(async () => (await ui(holder)).nodes[`${dialog}.close`]).toBeUndefined();
    const checked = holder.waitForResponse(`**${path}`);
    hold = undefined;
    release();
    await (await checked).finished();
    // Several frames, so a write that was still going to happen has happened.
    await holder.waitForTimeout(t(900));
  };
  await review();
  await closeWhileChecking("world.steer", "send", "queues.position");
  expect(guidance).toHaveLength(0);
  await review();
  await press(holder,"world.steer.send");
  await expect.poll(async () => (await ui(holder)).texts["world.steer.status"]).toContain("pending");
  expect(guidance).toHaveLength(1);
  await press(holder,"world.steer.close");
  await press(holder,"world.seat-queue.handoff.0");
  await press(holder,"world.handoff.position.0");
  await closeWhileChecking("world.handoff", "handoff", "positions.list");
  expect(requests).toHaveLength(0);
  await press(holder,"world.seat-queue.handoff.0");
  await press(holder,"world.handoff.position.0");
  await holder.screenshot({path:testInfo.outputPath("handoff.png")});
  await press(holder,"world.handoff.handoff");
  await expect.poll(async () => (await ui(holder)).texts["world.handoff.status"]).toContain("Request sent");
  expect(requests).toHaveLength(1);
  await press(holder,"world.handoff.close");
  await press(holder,"world.seat-queue.close");
  await press(holder,"world.seat.requests");
  await press(holder,"world.handoff.out");
  await expect.poll(async () => Object.values((await ui(holder)).texts).join(" ")).toContain("Awaiting reply");
  await holder.close();
  await writer.close();
});

test("a rear council seat uses the lift, faces its console and retains guest gates", async ({page}, testInfo) => {
  test.setTimeout(t(110_000));
  await page.setViewportSize({width:1440, height:960});
  await open(page);
  await page.locator("#walk-game-canvas").focus();
  await page.keyboard.press("F3");
  for (const key of ["directory.people","directory.seats","directory.floor.T2","directory.seats.map.ccmo"]) {
    await press(page,key);
  }
  await expect.poll(async () => (await ui(page)).texts["directory.seats.selected"]).toContain("Central Change");
  await page.screenshot({path:testInfo.outputPath("council-plan.png")});
  await press(page,"directory.sit.ccmo.rear");
  await expect.poll(async () => (await state(page)).floor,{timeout:t(50_000)}).toBe(2);
  await expect.poll(async () => (await ui(page)).nodes["world.seat.stand"],{timeout:t(35_000)}).toBeDefined();
  await press(page,"world.seat.view");
  await expect.poll(async () => Math.cos((await state(page)).yaw)).toBeLessThan(-0.99);
  await page.screenshot({path:testInfo.outputPath("council-monitor.png")});
  await press(page,"world.seat.collaborate");
  await expect.poll(async () => (await ui(page)).texts["world.seat_collab.unavailable"]).toContain("Sign in");
  await press(page,"world.seat_collab.close");
  await press(page,"world.seat.stand");
  await expect.poll(async () => (await ui(page)).nodes["world.seat.stand"]).toBeUndefined();
});
