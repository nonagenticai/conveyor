import { expect, test, type Page } from "@playwright/test";
import { t } from "./timeouts";
import { pinned } from "./fixture";

// A guest's links are exact: a row opens its own bundled record, two records never share a
// page, Back returns to the list, and a link to a record the samples do not hold says so.
// Nothing here is mocked except `/config.json`; the samples must never need the platform.

type Rect = [number, number, number, number];
type Game = {
  platform(): { status: string };
  ui(): { nodes: Record<string, Rect>; texts: Record<string, string> };
  destinations(): { open: string | null; reads: { action: string; status: string; rows: number; error: string | null }[] };
};

const ui = (page: Page) => page.evaluate(() => (window as unknown as { __walkGame: Game }).__walkGame.ui());
const destinations = (page: Page) =>
  page.evaluate(() => (window as unknown as { __walkGame: Game }).__walkGame.destinations());

/** Boots as a guest and records every platform request the page makes. */
async function boot(page: Page, offline = false): Promise<string[]> {
  const calls: string[] = [];
  page.on("request", request => {
    if (new URL(request.url()).pathname.startsWith("/api/")) calls.push(request.url());
  });
  await page.route("**/config.json", route => route.fulfill(offline ? { status: 503, body: "" } : { json: {} }));
  await page.goto("/");
  await page.waitForFunction(() =>
    (window as unknown as { __walkGame?: Game }).__walkGame?.ui()?.nodes?.["hud.demo"], undefined, { timeout: t(20_000) });
  return calls;
}

/** Opens a destination by its fragment and waits until every read has answered. */
async function open(page: Page, path: string) {
  await page.evaluate(path => { location.hash = `#/floor/5/dest${path}`; }, path);
  await settled(page, path);
}

async function settled(page: Page, path: string) {
  await page.waitForFunction(path => {
    const screen = (window as unknown as { __walkGame: Game }).__walkGame.destinations();
    return screen.open === path && screen.reads.every(read => read.status === "ready" || read.status === "error");
  }, path, { timeout: t(15_000) });
  await expect.poll(async () => (await ui(page)).texts["dest.identity"] ?? "").toContain(path);
  // The panel draws an answer the frame after the read reports it.
  await expect.poll(async () => Object.entries((await ui(page)).texts)
    .filter(([key, text]) => /^dest\.read\.\d+\.status$/.test(key) && text.startsWith("Waiting"))).toEqual([]);
}

/** Scrolls a control into view, waits for it to hold still, then clicks it. */
async function press(page: Page, key: string) {
  await expect.poll(async () => (await ui(page)).nodes[key], { message: key }).toBeDefined();
  const canvas = (await page.locator("#walk-game-canvas").boundingBox())!;
  for (let attempt = 0; attempt < 12; attempt += 1) {
    const [, y, , h] = (await ui(page)).nodes[key];
    if ((y >= 64 || pinned(key)) && y + h <= canvas.height - 8) break;
    await page.mouse.move(canvas.x + 40, canvas.y + canvas.height / 2);
    await page.mouse.wheel(0, y < 64 ? -200 : 200);
    await page.waitForTimeout(t(120));
  }
  let previous: Rect = (await ui(page)).nodes[key];
  await expect.poll(async () => {
    await page.waitForTimeout(t(100));
    const rect = (await ui(page)).nodes[key];
    const still = rect !== undefined && rect.every((value, index) => value === previous?.[index]);
    previous = rect;
    return still;
  }, { message: `${key} holds still` }).toBe(true);
  const [x, y, w, h] = previous;
  await page.mouse.move(canvas.x + x + w / 2, canvas.y + y + h / 2);
  await page.waitForTimeout(t(120));
  await page.mouse.click(canvas.x + x + w / 2, canvas.y + y + h / 2, { delay: 120 });
}

/** The table text a page shows, by cell. */
async function cells(page: Page): Promise<string> {
  await expect.poll(async () => Object.keys((await ui(page)).texts).some(key => key.includes(".table.row."))).toBe(true);
  const { texts } = await ui(page);
  return JSON.stringify(Object.entries(texts).filter(([key]) => key.includes(".table.row.")).sort());
}

test.use({ viewport: { width: 1440, height: 1080 } });

test("two rows of a guest list open their own records and Back returns to the list", async ({ page }) => {
  test.setTimeout(t(150_000));
  const calls = await boot(page);
  for (const [list, base, ids] of [
    ["/design/models", "/design/models/", ["models-813-1", "models-813-2"]],
    ["/runs", "/runs/", ["a1b2c3d4-5e6f-4a7b-8c9d-0e1f2a3b4c5d", "b2c3d4e5-6f7a-4b8c-9d0e-1f2a3b4c5d6e"]],
    ["/projects", "/projects/", ["meridian", "onboarding"]],
  ] as const) {
    await test.step(list, async () => {
      const pages: string[] = [];
      for (const [row, id] of ids.entries()) {
        await open(page, list);
        await press(page, `dest.read.0.table.row.${row}.cell.0`);
        await settled(page, base + id);
        expect((await destinations(page)).reads.every(read => read.status === "ready")).toBe(true);
        pages.push(await cells(page));
        await page.goBack();
        await settled(page, list);
      }
      expect(pages[0]).not.toBe(pages[1]);
    });
  }
  expect(calls).toEqual([]);
});

// One pair per parameter route the rows above do not reach.
const PAIRS: [string, string][] = [
  ["/board/access", "/board/branch"],
  ["/card/813", "/card/821"],
  ["/projects/meridian/wp/813", "/projects/onboarding/wp/822"],
  ["/portfolio/22222222-2222-4222-8222-222222222222", "/portfolio/2f6b1c40-5a3d-4e18-9b72-0c4d8e1f6a02"],
  ["/design/requirements/requirements-813-1", "/design/requirements/requirements-813-2"],
  ["/evals/evals-813-1", "/evals/evals-813-2"],
  ["/evals/benchmarks/run/baseline-813", "/evals/benchmarks/run/pilot-813"],
  ["/build/process-map/process-maps-813-1", "/build/process-map/process-maps-813-2"],
  ["/build/processes/processes-813-1", "/build/processes/processes-813-2"],
  ["/organisation/positions/lead", "/organisation/positions/qa"],
  ["/storyboards/onboarding", "/storyboards/recovery"],
];

test("a guest deep link shows the record it names, never a neighbour", async ({ page }) => {
  test.setTimeout(t(180_000));
  const calls = await boot(page);
  for (const pair of PAIRS) {
    await test.step(pair.join("  "), async () => {
      const pages: string[] = [];
      for (const path of pair) {
        await open(page, path);
        const { reads } = await destinations(page);
        expect(reads.map(read => read.error)).toEqual(reads.map(() => null));
        expect((await ui(page)).nodes["dest.demo.missing"]).toBeUndefined();
        // A board draws its lanes and cards as controls named by id; every other page has texts.
        const { nodes, texts } = await ui(page);
        delete texts["dest.identity"];
        pages.push(JSON.stringify([
          Object.entries(texts).filter(([key]) => /^(dest|wp)\./.test(key)).sort(),
          Object.keys(nodes).filter(key => key.startsWith("dest.board.")).sort(),
        ]));
      }
      expect(pages[0]).not.toBe(pages[1]);
    });
  }
  expect(calls).toEqual([]);
});

test("a guest link to an unknown record is labelled missing and leads back to its list", async ({ page }) => {
  test.setTimeout(t(150_000));
  const calls = await boot(page);
  for (const [path, list] of [
    ["/design/models/no-such-record", "/design/models"],
    ["/projects/no-such-record", "/projects"],
    ["/board/no-such-record", "/boards"],
    ["/portfolio/no-such-record", "/portfolio"],
    ["/runs/no-such-record", "/runs"],
    ["/studio/no-such-record", "/studio"],
  ]) {
    await test.step(path, async () => {
      await open(page, path);
      await expect.poll(async () => (await ui(page)).texts["dest.demo.missing"] ?? "").toContain("no-such-record");
      const { reads } = await destinations(page);
      expect(reads.filter(read => read.status !== "error")).toEqual([]);
      expect(Object.keys((await ui(page)).nodes).filter(key => key.includes(".table"))).toEqual([]);
      await press(page, "dest.demo.list");
      await settled(page, list);
    });
  }
  // A real card under somebody else's project is not that project's work package.
  await open(page, "/projects/onboarding/wp/813");
  await expect.poll(async () => (await ui(page)).texts["dest.demo.missing"] ?? "").toContain("813");
  expect(calls).toEqual([]);
});

test("an offline guest opens the same exact records without the platform", async ({ page }) => {
  test.setTimeout(t(90_000));
  const calls = await boot(page, true);
  await open(page, "/design/models/models-813-2");
  expect((await ui(page)).nodes["dest.demo.label"]).toBeDefined();
  expect(await cells(page)).toContain("BPMN");
  await open(page, "/design/models/no-such-record");
  await expect.poll(async () => (await ui(page)).texts["dest.demo.missing"] ?? "").toContain("no-such-record");
  expect(calls).toEqual([]);
});
