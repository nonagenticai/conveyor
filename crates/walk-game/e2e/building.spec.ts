import { readFileSync } from "node:fs";
import { expect, test, type Page } from "@playwright/test";
import { t } from "./timeouts";

// P3.1/P3.2 (issue #1283, plan §7.1 `bevy/building`): every level's content is present and
// labelled, and the zone colours and floor identities match the mock's reference.
//
// The suite drives the real wasm app: `window.__walkGame.inventory()` is the inventory the
// renderer publishes each frame from the entities it actually spawned, never a plan replayed
// from the model. The expected tables below are the mock's `makeState()` room seed and its
// `F`/`zones` tables (crates/walk-game/data/building.json), fixed as the reference.

type Station = {
  room: string;
  kind: string;
  label: string;
  zone: string;
  colour: string;
  destination: string | null;
  device: boolean;
};
const building = JSON.parse(readFileSync(new URL("../data/building.json", import.meta.url), "utf8")) as {
  rooms: { id: string; level: number; agent: string; role: string }[];
};
const catalog = JSON.parse(readFileSync(new URL("../data/screens.json", import.meta.url), "utf8")) as {
  screens: { path: string }[];
};
const paths = new Set(catalog.screens.map((screen) => screen.path));
type Inventory = {
  floor: number;
  code: string;
  title: string;
  name: string;
  roomsOnFloor: number;
  stations: Station[];
  counts: Record<string, number>;
  fixtures: Record<string, boolean>;
  /** The figures the renderer spawned on the floor (one per station, #1379). */
  figures: number;
  people: { room: string; name: string; role: string }[];
};

/** The read-only surface the host page exposes; world.spec.ts owns its full declaration. */
type Game = {
  state: () => { floor: number; frame: number };
  inventory: () => Inventory;
};
/** Per level in this crate's top-down order (0 = S2): desk, board, council, server. */
const COUNTS: Array<Record<string, number>> = [
  { desk: 1, board: 2, council: 2, server: 0 },
  { desk: 0, board: 1, council: 2, server: 0 },
  { desk: 11, board: 1, council: 3, server: 0 },
  { desk: 5, board: 3, council: 2, server: 0 },
  { desk: 7, board: 3, council: 0, server: 0 },
  { desk: 13, board: 3, council: 0, server: 0 },
  { desk: 0, board: 2, council: 0, server: 2 },
  { desk: 0, board: 1, council: 0, server: 3 },
  { desk: 0, board: 1, council: 0, server: 3 },
];

/** The mock's `F` table: code, title, name. */
const IDENTITIES: Array<[string, string, string]> = [
  ["S2", "Strategic floor 2", "Executive strategy"],
  ["S1", "Strategic floor 1", "Leadership & architecture"],
  ["T2", "Tactical floor 2", "Departments & portfolios"],
  ["T1", "Tactical floor 1", "Staff & programmes"],
  ["O2", "Operations floor 2", "IT services & projects"],
  ["O1", "Operations floor 1", "Teams & work packages"],
  ["B1", "Basement −1", "Application intelligence"],
  ["B2", "Basement −2", "Cluster intelligence"],
  ["B3", "Basement −3", "Hardware intelligence"],
];

/** The mock's `zones` accent colours. */
const ZONES: Record<string, string> = {
  ops: "#a5dabb",
  change: "#f0c684",
  kata: "#b9acdc",
  strategy: "#eac28a",
  arch: "#a9cadd",
  runtime: "#87cfda",
};

async function openGame(page: Page): Promise<void> {
  await page.goto("/");
  await page.waitForFunction(
    () => {
      const current = (window as unknown as { __walkGame?: Game }).__walkGame;
      return current !== undefined && current.inventory().floor === 5;
    },
    undefined,
    { timeout: t(30_000) },
  );
  // Give the canvas the focus a player would give it, so the floor keys reach the app.
  const canvas = await page.locator("#walk-game-canvas").boundingBox();
  expect(canvas).not.toBeNull();
  await page.mouse.click(canvas!.x + canvas!.width / 2, canvas!.y + canvas!.height - 40);
}

/** Travels to `level` one storey at a time (PageUp ascends, PageDown descends). */
async function enterFloor(page: Page, level: number): Promise<Inventory> {
  const current = await page.evaluate(
    () => (window as unknown as { __walkGame: Game }).__walkGame.state().floor,
  );
  const steps = Math.abs(level - current);
  const key = level > current ? "PageDown" : "PageUp";
  for (let step = 1; step <= steps; step += 1) {
    const target = current + Math.sign(level - current) * step;
    await page.keyboard.press(key);
    await page.waitForFunction(
      (target) => {
        const current = (window as unknown as { __walkGame: Game }).__walkGame;
        return current.inventory().floor === target && current.state().floor === target;
      },
      target,
    );
  }
  return page.evaluate(
    () => (window as unknown as { __walkGame: Game }).__walkGame.inventory(),
  );
}

test("P3.1 every level's stations and fixtures are rendered and labelled", async ({ page }) => {
  // The nine-floor keyboard traversal is frame-bound on the CI runner's software renderer: it
  // took 10.3 min in the green smoke run 48782718814 and hit the suite's 720 s budget in run
  // 48829968380 (P3.2 passed at 12.0 min in the same run). Give the traversal room for the
  // documented ~2x run-to-run variance; the assertions are unchanged.
  test.setTimeout(t(90_000));
  await openGame(page);
  // Walk the building from the top floor to the bottom, checking each floor as it loads.
  const levels = [0, 1, 2, 3, 4, 5, 6, 7, 8];
  for (const level of levels) {
    const inventory = await enterFloor(page, level);
    const expected = COUNTS[level];
    const total = Object.values(expected).reduce((sum, count) => sum + count, 0);

    expect(inventory.counts).toEqual(expected);
    expect(inventory.stations.length).toBe(total);
    expect(inventory.roomsOnFloor).toBe(total);
    // #1379: every station has its figure, and the inventory counts the figures the renderer
    // actually spawned (not a plan restated).
    expect(inventory.figures).toBe(total);
    const roster = building.rooms.filter((room) => room.level === level).map((room) => [
      room.id, { name: room.agent, role: room.role },
    ]);
    expect(Object.fromEntries(inventory.people.map(({ room, name, role }) => [room, { name, role }])))
      .toEqual(Object.fromEntries(roster));

    const rooms = new Set(inventory.stations.map((station) => station.room));
    expect(rooms.size).toBe(total);
    for (const station of inventory.stations) {
      expect(station.label.length).toBeGreaterThan(0);
      expect(station.room.length).toBeGreaterThan(0);
      expect(["desk", "board", "council", "server"]).toContain(station.kind);
      expect(station.device, `${station.room} rendered a workstation target`).toBe(true);
      expect(paths.has(station.destination ?? ""), `${station.room} has a catalog destination`).toBe(true);
    }

    // The lift and the stairs stand on every floor; the andon cord only below the top
    // (the top floor has no Change Management side, SPEC §4.1).
    expect(inventory.fixtures.lift).toBe(true);
    expect(inventory.fixtures.stairs).toBe(true);
    expect(inventory.fixtures.cord).toBe(level > 0);
  }
});

test("P3.2 the zone colours and floor identities match the mock", async ({ page }) => {
  // Same frame-bound nine-floor traversal as P3.1 (see its budget note).
  test.setTimeout(t(90_000));
  await openGame(page);
  for (let level = 0; level < 9; level += 1) {
    const inventory = await enterFloor(page, level);
    const [code, title, name] = IDENTITIES[level];
    expect([inventory.code, inventory.title, inventory.name]).toEqual([code, title, name]);
    for (const station of inventory.stations) {
      expect(ZONES[station.zone], `${station.room} zone ${station.zone}`).toBeDefined();
      expect(station.colour).toBe(ZONES[station.zone]);
    }
  }
});
