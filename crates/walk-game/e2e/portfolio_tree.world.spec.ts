import { expect, test, type Page } from "@playwright/test";
import { t } from "./timeouts";
import { sealApi } from "./fixture";

type Game = {
  platform(): { manifestCount: number };
  ui(): { nodes: Record<string, [number, number, number, number]>; texts: Record<string, string> };
  inventory(): { stations: { room: string }[] };
};

const ui = (page: Page) => page.evaluate(() => (window as unknown as { __walkGame: Game }).__walkGame.ui());

async function press(page: Page, key: string) {
  await expect.poll(async () => {
    const rect = (await ui(page)).nodes[key];
    return rect && rect[2] > 0 && rect[3] > 0;
  }, { message: `Waiting for ${key}` }).toBe(true);
  // Resizing and switching tabs can both replace a button between frames.
  let previous = (await ui(page)).nodes[key];
  await expect.poll(async () => {
    await page.waitForTimeout(100);
    const rect = (await ui(page)).nodes[key];
    const stable = rect && rect[2] > 0 && rect.every((v, i) => previous?.[i] === v);
    previous = rect;
    return stable;
  }).toBe(true);
  const [x, y, w, h] = previous;
  const canvas = (await page.locator("#walk-game-canvas").boundingBox())!;
  expect(y + h).toBeLessThanOrEqual(canvas.height);
  expect(x + w).toBeLessThanOrEqual(canvas.width);
  const cx = canvas.x + x + w / 2;
  const cy = canvas.y + y + h / 2;
  await page.mouse.move(cx, cy);
  await page.waitForTimeout(100);
  await page.mouse.click(cx, cy, { delay: 120 });
}

async function label(page: Page, key: string, text: string) {
  await expect.poll(async () => (await ui(page)).texts[key], { message: key }).toContain(text);
}

test("tenant portfolio follows cursors, scopes staffing and focuses a line desk beyond floor capacity", async ({
  page, baseURL,
}, testInfo) => {
  test.setTimeout(t(140_000));
  await page.setViewportSize({ width: 1440, height: 1080 });
  const principal = { id: "ada", display_name: "Ada", subject: "dev:ada" };
  const tenant = { tenant_id: "studio", slug: "studio", name: "Studio", role: "member" };
  const grants = [
    "positions.list", "members.list", "job_catalogue.list", "job_bindings.get", "capabilities.list",
    "departments.list", "programmes.list", "portfolios.list", "messages.list",
  ];
  const line = Array.from({ length: 42 }, (_, i) => ({
    id: `line-${String(i).padStart(2, "0")}`, title: `Plant operator ${i}`, scope_kind: "department",
    scope_id: "plant", status: "active", chain: "line", holder_user_id: "ada",
    parent_position_id: i ? "line-00" : undefined,
  }));
  const continuation = "page+2/=&test";
  let refused = false;
  const followed = new Set<string>();
  await sealApi(page);
  await page.context().addCookies([{ name: "conveyor_dev", value: "portfolio", url: baseURL! }]);
  await page.route("**/config.json", route => route.fulfill({ json: { dev_auth: true } }));
  await page.route("**/api/me", route => route.fulfill({
    json: { principal, memberships: [tenant], active_tenant: tenant },
  }));
  await page.route("**/api/actions", route => route.fulfill({
    json: { actions: grants.map(name => ({ name, idempotent: true })) },
  }));
  await page.route("**/api/projects?*", route => {
    const req = route.request();
    expect(req.headers()["x-active-tenant"]).toBe(tenant.tenant_id);
    const cursor = new URL(req.url()).searchParams.get("cursor");
    if (cursor === continuation) {
      followed.add("projects");
      return route.fulfill({ json: { items: [
        { id: "p1", key: "P1", name: "Redesign", portfolio_id: "f", programme_id: "g", status: "active" },
        { id: "p3", key: "P3", name: "Pending link", portfolio_id: "f", status: "draft" },
      ] } });
    }
    return route.fulfill({ json: { items: [
      { id: "p2", key: "P2", name: "Migration", portfolio_id: "f", programme_id: null, status: "active" },
    ], next_cursor: continuation } });
  });
  await page.route("**/api/actions/*/invocations", route => {
    const req = route.request();
    expect(req.headers()["x-active-tenant"]).toBe(tenant.tenant_id);
    const action = new URL(req.url()).pathname.split("/")[3];
    const input = req.postDataJSON().input;
    const send = (output: unknown) => route.fulfill({ json: { output } });
    if (action === "programmes.list" && refused) {
      return route.fulfill({ status: 403, json: {
        type: "read-restricted", title: "Restricted", detail: "Programme access changed", status: 403,
      } });
    }
    if (action === "programmes.list" || action === "portfolios.list") {
      if (input.cursor === continuation) {
        followed.add(action);
        return send({ items: [action === "programmes.list"
          ? { id: "g", portfolio_id: "f", name: "Digital launch", status: "active" }
          : { id: "f", key: "CS", name: "Customer services", status: "active" }] });
      }
      return send({ items: [action === "programmes.list"
        ? { id: "z", portfolio_id: "z", name: "Winter plans", status: "active" }
        : { id: "z", key: "WT", name: "Winter", status: "active" }], next_cursor: continuation });
    }
    if (action === "messages.list") {
      const messages = input.to_position_id === "line-41" ? [{
        id: "handover", to_position_id: "line-41", from_position_id: "line-00", intent: "inform",
        body: "Shift handover for operator 41", created_at: "2026-12-30T06:00:00Z",
      }] : [];
      return send({ messages });
    }
    if (action === "positions.list") return send([
      { id: "sponsor", title: "Programme sponsor", scope_kind: "programme", scope_id: "g", chain: "change", status: "open" },
      { id: "designer", title: "Lead designer", scope_kind: "project", scope_id: "p1", chain: "change",
        status: "active", job_id: "job", binding_id: "binding", holder_user_id: "ada" },
      { id: "legacy", title: "Migration team", scope_kind: "project", scope_id: "p2", chain: "change", status: "open" },
      ...line,
    ]);
    if (action === "members.list") return send({ items: [{ user_id: "ada", display_name: "Ada" }] });
    if (action === "departments.list") return send([{ id: "plant", name: "Operations", code: "OPS" }]);
    if (action === "job_catalogue.list") return send({ items: [
      { id: "job", key: "designer", title: "Product designer", status: "active" },
    ] });
    if (action === "job_bindings.get") return send({
      id: "binding", job_id: "job", executor_kind: "internal_agent", status: "active", capability_id: "design",
    });
    if (action === "capabilities.list") return send({ items: [
      { id: "design", label: "Design", code: "DS", portfolio_id: "f", status: "active" },
    ] });
    return send({ items: [] });
  });

  await page.goto("/");
  await page.waitForFunction(() => (window as unknown as { __walkGame?: Game }).__walkGame?.platform().manifestCount);
  await page.locator("#walk-game-canvas").focus();
  await page.keyboard.press("F3");
  await press(page, "directory.portfolio");
  await label(page, "portfolio.name.0", "Digital launch");
  expect(followed.size).toBe(3);
  await press(page, "portfolio.details.0");
  await label(page, "portfolio.position.0", "Programme sponsor");
  await label(page, "portfolio.occupant.0", "Vacant");
  await press(page, "portfolio.children.projects");
  await label(page, "portfolio.name.0", "Redesign");
  expect((await ui(page)).texts["portfolio.name.1"]).toBeUndefined();
  await press(page, "portfolio.details.0");
  await label(page, "portfolio.position.0", "Lead designer");
  await label(page, "portfolio.occupant.0", "Ada");
  await label(page, "portfolio.occupant.0", "AI agent");
  await page.screenshot({ path: testInfo.outputPath("project-team.png") });
  await press(page, "portfolio.back");
  await label(page, "portfolio.name.0", "Redesign");
  await press(page, "portfolio.back");
  await press(page, "portfolio.projects");
  await label(page, "portfolio.scope.0", "Digital launch");
  await label(page, "portfolio.scope.1", "Standalone");
  await label(page, "portfolio.scope.2", "unknown");
  await page.screenshot({ path: testInfo.outputPath("portfolio-projects.png") });
  await page.setViewportSize({ width: 390, height: 844 });
  await expect.poll(async () => {
    const row = (await ui(page)).nodes["portfolio.details.0"];
    return row && row[0] + row[2] <= 390 && row[2] > 0;
  }).toBe(true);
  await page.screenshot({path:testInfo.outputPath("mobile-projects.png")});
  await press(page, "portfolio.standalone");
  await label(page, "portfolio.name.0", "Migration");
  await page.setViewportSize({ width: 1440, height: 1080 });
  await label(page, "portfolio.name.0", "Migration");
  expect((await ui(page)).texts["portfolio.name.1"]).toBeUndefined();
  await press(page, "portfolio.details.0");
  await label(page, "portfolio.position.0", "Migration team");
  await press(page, "portfolio.back");
  await press(page, "portfolio.projects");
  await label(page, "portfolio.scope.0", "Digital launch");
  refused = true;
  await press(page, "portfolio.refresh");
  await label(page, "portfolio.scope.0", "details unavailable");
  await label(page, "portfolio.scope.1", "Standalone");
  await press(page, "portfolio.capabilities");
  await label(page, "portfolio.name.0", "Design");
  await press(page, "portfolio.details.0");
  await label(page, "portfolio.position.0", "Lead designer");
  await press(page, "portfolio.back");
  await press(page, "portfolio.departments");
  await label(page, "portfolio.name.0", "Operations");
  await press(page, "portfolio.details.0");
  await label(page, "portfolio.count", "of 42");
  await press(page, "portfolio.search");
  await page.keyboard.type("Plant operator 41");
  await label(page, "portfolio.position.0", "Plant operator 41");
  await label(page, "portfolio.reports.0", "Plant operator 0");
  await page.screenshot({ path: testInfo.outputPath("operations-line.png") });
  await press(page, "portfolio.desk.0");
  await expect.poll(async () => page.evaluate(() => {
    const game = (window as unknown as { __walkGame: Game }).__walkGame;
    return game.inventory().stations.some(station => station.room === "position:line-41");
  }), { timeout: t(35_000) }).toBe(true);
  await expect.poll(async () => (await ui(page)).nodes["world.sheet.sit.desk"]).toBeDefined();
  await page.screenshot({ path: testInfo.outputPath("operations-desk.png") });
  await press(page, "world.sheet.sit.desk");
  await page.waitForTimeout(1400);
  await page.screenshot({path:testInfo.outputPath("guided-walk.png")});
  await expect.poll(async () => (await ui(page)).nodes["world.seat.stand"], { timeout: t(45_000) }).toBeDefined();
  await press(page, "world.seat.collaborate");
  await label(page, "world.seat_collab.scope", "Plant operator 41");
  await label(page, "world.seat_collab.note.0", "Shift handover for operator 41");
  await page.screenshot({ path: testInfo.outputPath("operations-inbox.png") });
});
