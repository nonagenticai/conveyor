import { expect, test, type Page } from "@playwright/test";
import { t } from "./timeouts";

type Rect = [number, number, number, number];
type Walk = {
  avatar: [number, number];
  avatarY: number;
  floor: number;
  floorBase: number;
  frame: number;
  liftPhase: string;
  liftTarget: number;
  prompt: string;
  selected: string | null;
};
type Game = {
  state: () => Walk;
  ui: () => { nodes: Record<string, Rect>; texts: Record<string, string>; focus: string | null };
  platform: () => {
    status: string;
    authMode: string;
    manifestCount: number;
    tenant: { id: string; slug: string } | null;
  };
};

const CANVAS = "#walk-game-canvas";
const FLOORS = ["S2", "S1", "T2", "T1", "O2", "O1", "B1", "B2", "B3"];

function read<K extends keyof Game>(page: Page, name: K): Promise<ReturnType<Game[K]>> {
  return page.evaluate((name) =>
    (window as unknown as { __walkGame: Game }).__walkGame[name](), name,
  ) as Promise<ReturnType<Game[K]>>;
}

async function node(page: Page, name: string) {
  return (await read(page, "ui")).nodes?.[name];
}

async function click(page: Page, name: string) {
  await expect.poll(() => node(page, name)).toBeDefined();
  const [x, y, w, h] = (await node(page, name))!;
  const canvas = (await page.locator(CANVAS).boundingBox())!;
  await page.mouse.move(canvas.x + x + w / 2, canvas.y + y + h / 2);
  await page.waitForTimeout(t(140));
  await page.mouse.down();
  await page.waitForTimeout(t(140));
  await page.mouse.up();
}

async function ready(page: Page) {
  await page.waitForFunction(() => {
    const game = (window as unknown as { __walkGame?: Game }).__walkGame;
    return (game?.state().frame ?? 0) > 10;
  });
  await page.locator(CANVAS).focus();
}

async function walkUntil(page: Page, key: string, reaches: (state: Walk) => boolean) {
  await page.keyboard.down(key);
  try {
    await expect.poll(async () => reaches(await read(page, "state")), {
      intervals: [35, 40, 50],
      timeout: t(12_000),
    }).toBe(true);
  } finally {
    await page.keyboard.up(key);
  }
}

test("the building map previews floors and opens a room record", async ({ page }, testInfo) => {
  await page.goto("/");
  await ready(page);
  await page.keyboard.press("KeyM");
  await expect.poll(async () => (await read(page, "ui")).focus).toBe("map.floors");
  const keys = Object.keys((await read(page, "ui")).nodes);
  expect(keys.filter((key) => key.startsWith("map.floor.")).sort())
    .toEqual(FLOORS.map((code) => "map.floor." + code).sort());

  await page.keyboard.press("Home");
  await page.keyboard.press("Enter");
  await expect.poll(async () => (await read(page, "ui")).texts["map.preview"])
    .toContain("S2");
  expect((await read(page, "state")).floor).toBe(5);
  await expect(page).toHaveURL(/#\/floor\/5$/);
  await testInfo.attach("building-map", { body: await page.screenshot(), contentType: "image/png" });
  await click(page, "map.room.ceo");
  await expect(page).toHaveURL(/#\/floor\/0\/room\/ceo$/);
  await expect.poll(async () => (await read(page, "state")).selected).toBe("ceo");
  await page.keyboard.press("Escape");

  await click(page, "hud.map");
  await expect.poll(async () => (await read(page, "ui")).focus).toBe("map.floors");
  await page.keyboard.press("End");
  await page.keyboard.press("Enter");
  await expect.poll(async () => (await read(page, "ui")).texts["map.preview"]).toContain("B3");
  expect((await read(page, "state")).floor).toBe(0);
  await click(page, "map.travel");
  await expect(page).toHaveURL(/#\/floor\/8$/);
});

test("the in-car floor selector rides directly to a nonadjacent stop", async ({ page }, testInfo) => {
  test.setTimeout(t(95_000));
  await page.goto("/");
  await ready(page);

  await walkUntil(page, "KeyS", ({ avatar }) => avatar[1] > 7.72);
  await walkUntil(page, "KeyD", ({ avatar }) => avatar[0] > 6.40);
  await walkUntil(page, "KeyW", ({ avatar }) => avatar[1] < 5.55);
  await expect.poll(async () => (await read(page, "state")).prompt).toContain("Call lift");
  await page.keyboard.press("KeyE");
  await expect.poll(async () => (await read(page, "state")).liftPhase).toBe("open");
  const frame = (await read(page, "state")).frame;
  await page.keyboard.press("KeyF");
  await expect.poll(async () => (await read(page, "state")).frame).toBeGreaterThan(frame + 2);
  expect(await node(page, "lift-panel")).toBeUndefined();

  await walkUntil(page, "KeyW", ({ avatar }) => avatar[1] < 3.70);
  const base = (await read(page, "state")).floorBase;
  await page.keyboard.press("KeyF");
  await expect.poll(() => node(page, "lift.stop.S2")).toBeDefined();
  const keys = Object.keys((await read(page, "ui")).nodes);
  expect(keys.filter((key) => key.startsWith("lift.stop.")).sort())
    .toEqual(FLOORS.map((code) => "lift.stop." + code).sort());
  await testInfo.attach("lift-selector", { body: await page.screenshot(), contentType: "image/png" });
  await click(page, "lift.stop.S2");
  await expect.poll(async () => {
    const live = await read(page, "state");
    return live.floor === 5 && live.liftTarget === 0 && live.liftPhase === "riding"
      && live.avatarY > base + 0.3;
  }).toBe(true);
  await expect(page).toHaveURL(/#\/floor\/0$/);
  await expect.poll(async () => (await read(page, "state")).liftPhase).toBe("open");
});

test("the physical Andon cord confirms a reason and displays a tenant refusal (controlled fixture)", async ({ page }, testInfo) => {
  test.setTimeout(t(95_000));
  const requests: { action: string; tenant: string | undefined; input: unknown }[] = [];
  const history: { kind: string; at: string; actor: string; reason: string | null }[] = [];
  const at = "2026-12-08T10:00:00Z";
  let engaged = false;
  let reason = "";
  let refuseRelease = true;
  // The actual dev sign-in supplies the manifest and active-tenant header. All cord invocations
  // are fulfilled here so the test cannot stop any real tenant's queue.
  await page.route(/\/api\/actions\/andon\.(state|history|engage|release)\/invocations$/, async (route) => {
    const request = route.request();
    const action = new URL(request.url()).pathname.split("/")[3];
    const { input } = request.postDataJSON();
    requests.push({ action, tenant: request.headers()["x-active-tenant"], input });
    if (action === "andon.release" && refuseRelease) {
      await route.fulfill({
        status: 403,
        contentType: "application/problem+json",
        body: JSON.stringify({
          status: 403,
          type: "person_required",
          title: "Forbidden",
          detail: "The controlled fixture requires a person to release the cord.",
          request_id: "fixture-release",
        }),
      });
      return;
    }
    if (action === "andon.engage" || action === "andon.release") {
      engaged = action === "andon.engage";
      if (engaged) reason = input.reason;
      history.push({ kind: engaged ? "andon.engaged" : "andon.released", at,
        actor: "Fixture operator", reason: engaged ? reason : null });
    }
    const output = action === "andon.history" ? { transitions: history } : {
      scope_kind: "tenant", scope_id: null, engaged, reason,
      version: history.length, engaged_at: history.length > 0 ? at : null,
    };
    await route.fulfill({ json: { output } });
  });

  await page.goto("/");
  await ready(page);
  await expect.poll(async () => (await read(page, "platform")).status).toBe("signed-out");
  await click(page, "platform.signin");
  await page.waitForFunction(() => {
    const game = (window as unknown as { __walkGame?: Game }).__walkGame;
    const platform = game?.platform();
    return platform?.status === "signed-in" && platform.manifestCount > 0;
  });
  await ready(page);
  const { tenant, authMode } = await read(page, "platform");
  expect(authMode).toBe("dev");
  expect(tenant?.id).toBeTruthy();

  await walkUntil(page, "KeyD", ({ avatar }) => avatar[0] > -0.5);
  await expect.poll(async () => (await read(page, "state")).prompt).toContain("Inspect the andon cord");
  await page.keyboard.press("KeyE");
  const text = async (name: string) => (await read(page, "ui")).texts[name];
  await expect.poll(() => text("andon.state")).toBe("Released");
  await expect.poll(() => text("andon.scope")).toContain(tenant!.slug);
  await click(page, "andon.review");
  await expect.poll(() => text("andon.outcome")).toContain("Enter a reason");
  await click(page, "andon.reason");
  await page.keyboard.type("Controlled fixture drill");
  await click(page, "andon.review");
  await expect.poll(() => text("andon.confirm.summary")).toContain("Controlled fixture drill");
  await click(page, "andon.cancel");
  await expect.poll(() => node(page, "andon-confirm")).toBeUndefined();
  expect(requests.some(({ action }) => action === "andon.engage")).toBe(false);
  await click(page, "andon.review");
  await click(page, "andon.confirm");
  await expect.poll(() => text("andon.state")).toContain("Engaged");
  await expect.poll(() => node(page, "andon.history")).toBeDefined();
  await click(page, "andon.review");
  await click(page, "andon.confirm");
  await expect.poll(() => text("andon.outcome")).toContain("person_required");
  await expect.poll(() => text("andon.state")).toContain("Controlled fixture drill");
  await testInfo.attach("andon-refusal", { body: await page.screenshot(), contentType: "image/png" });

  refuseRelease = false;
  await click(page, "andon.review");
  await click(page, "andon.confirm");
  await expect.poll(() => text("andon.state")).toBe("Released");
  const writes = requests.filter(({ action }) => action === "andon.engage" || action === "andon.release");
  expect(writes).toEqual([
    { action: "andon.engage", tenant: tenant!.id, input: { scope_kind: "tenant", reason: "Controlled fixture drill" } },
    { action: "andon.release", tenant: tenant!.id, input: { scope_kind: "tenant" } },
    { action: "andon.release", tenant: tenant!.id, input: { scope_kind: "tenant" } },
  ]);
  expect(requests.every(({ tenant: active }) => active === tenant!.id)).toBe(true);
});
