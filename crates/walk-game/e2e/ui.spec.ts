import { expect, test, type Page } from "@playwright/test";
import { t } from "./timeouts";
import { sealApi } from "./fixture";

// P4.1/P4.2 (issue #1283, plan §7.1 `bevy/ui`): the widget families render and accept input,
// and the shell reaches every floor and room by keyboard without walking the avatar.
//
// The suite drives the real wasm app through the read-only `window.__walkGame.ui()` surface: the
// focused control, the open modal, the live widget families (read from spawned entities), the
// text values, the toasts, and every keyed node's rectangle, so clicks land on the real control
// through UI picking. Keyboard steps go through the same focused-input path a player uses.

type Rect = [number, number, number, number];

type Ui = {
  frame: number;
  version: number;
  focus: string | null;
  focusVisible: boolean;
  modal: string | null;
  widgets: string[];
  values: Record<string, string>;
  texts: Record<string, string>;
  toasts: { kind: string; text: string }[];
  zoom: number;
  contrast: string;
  hudBackground: string;
  floor: number;
  lab: {
    tab: string | null;
    list: number | null;
    table: number | null;
    submitted: Record<string, unknown> | null;
    refusal: string | null;
    attempts: number;
  };
  palette: { open: boolean; query: string; active: number; results: string[] };
  directory: { open: boolean; floor: number; rooms: string[] };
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

declare global {
  interface Window {
    __walkGame: {
      state: () => State;
      ui: () => Ui;
    };
  }
}

/** The per-level room counts (the mock's seed, in this crate's top-down level order). */
const ROOMS: number[] = [5, 3, 15, 11, 10, 17, 4, 4, 4];

async function openGame(page: Page): Promise<void> {
  await page.goto("/");
  await page.waitForFunction(() => {
    const game = window.__walkGame;
    return game !== undefined && game.ui !== undefined && game.ui().frame > 10;
  });
  // Give the canvas the focus a player would give it.
  const canvas = await page.locator("#walk-game-canvas").boundingBox();
  expect(canvas).not.toBeNull();
  await page.mouse.click(canvas!.x + canvas!.width / 2, canvas!.y + canvas!.height - 40);
  // The canvas gains DOM focus from that click; winit only forwards device (key) events while
  // it sees the canvas focused, and that focus flag flips a task after the click. A key pressed
  // in the same instant loses its modifiers to the gate (measured: Ctrl+Shift+P arrived without
  // Ctrl), so let the focus settle before the first shortcut.
  await page.waitForTimeout(300);
}

async function snapshot(page: Page): Promise<Ui> {
  return page.evaluate(() => window.__walkGame.ui());
}

async function state(page: Page): Promise<State> {
  return page.evaluate(() => window.__walkGame.state());
}

type Want = {
  focus?: string | null;
  modal?: string | null;
  floor?: number;
  value?: { key: string; text: string };
  selected?: string | null;
  sheetOpen?: boolean;
  submitted?: Record<string, unknown> | null;
  refusalIncludes?: string;
  attempts?: number;
  toastEmpty?: boolean;
  toastText?: string;
  paletteOpen?: boolean;
  paletteQuery?: string;
  directoryOpen?: boolean;
  directoryFloor?: number;
  directoryRooms?: number;
  tab?: string;
  list?: number;
  table?: number;
  scrollAboveZero?: boolean;
  contrast?: string;
  zoomAbove?: number;
  zoomBelow?: number;
  hudBackground?: string;
  hudBackgroundNot?: string;
};

// The default must carry the runner's scale like every other budget in the suite (#1581): the
// raw 20 s was the only unscaled wait left and it reddened P4.1 on SwiftShader.
async function waitUi(page: Page, want: Want, timeout = t(20_000)): Promise<void> {
  await page.waitForFunction(
    (want: Want) => {
      const game = window.__walkGame;
      if (!game || !game.ui) return false;
      const ui = game.ui();
      const current = game.state();
      if (want.modal !== undefined && ui.modal !== want.modal) return false;
      if (want.focus !== undefined && ui.focus !== want.focus) return false;
      if (want.floor !== undefined && ui.floor !== want.floor) return false;
      if (want.value !== undefined && (ui.values[want.value.key] ?? null) !== want.value.text) {
        return false;
      }
      if (want.selected !== undefined && (current.selected ?? null) !== want.selected) return false;
      if (want.sheetOpen !== undefined && current.sheetOpen !== want.sheetOpen) return false;
      if (want.submitted !== undefined) {
        const same = (a: unknown, b: unknown): boolean => {
          if (a === b) return true;
          if (typeof a !== "object" || typeof b !== "object" || a === null || b === null) {
            return false;
          }
          const left = a as Record<string, unknown>;
          const right = b as Record<string, unknown>;
          const keys = Object.keys(left).sort();
          if (keys.length !== Object.keys(right).length) return false;
          return keys.every((key) => key in right && same(left[key], right[key]));
        };
        if (ui.lab.submitted === null || !same(ui.lab.submitted, want.submitted)) return false;
      }
      if (want.refusalIncludes !== undefined) {
        if (!(ui.lab.refusal ?? "").includes(want.refusalIncludes)) return false;
      }
      if (want.attempts !== undefined && ui.lab.attempts !== want.attempts) return false;
      if (want.toastEmpty === true && ui.toasts.length !== 0) return false;
      if (want.toastText !== undefined && !ui.toasts.some((toast) => toast.text === want.toastText)) {
        return false;
      }
      if (want.paletteOpen !== undefined && ui.palette.open !== want.paletteOpen) return false;
      if (want.paletteQuery !== undefined && ui.palette.query !== want.paletteQuery) return false;
      if (want.directoryOpen !== undefined && ui.directory.open !== want.directoryOpen) return false;
      if (want.directoryFloor !== undefined && ui.directory.floor !== want.directoryFloor) {
        return false;
      }
      if (want.directoryRooms !== undefined && ui.directory.rooms.length !== want.directoryRooms) {
        return false;
      }
      if (want.tab !== undefined && ui.lab.tab !== want.tab) return false;
      if (want.list !== undefined && ui.lab.list !== want.list) return false;
      if (want.table !== undefined && ui.lab.table !== want.table) return false;
      if (want.scrollAboveZero === true && !((ui.scrolls["lab.scroll"] ?? 0) > 0)) return false;
      if (want.contrast !== undefined && ui.contrast !== want.contrast) return false;
      if (want.zoomAbove !== undefined && !(ui.zoom > want.zoomAbove)) return false;
      if (want.zoomBelow !== undefined && !(ui.zoom < want.zoomBelow)) return false;
      if (want.hudBackground !== undefined && ui.hudBackground !== want.hudBackground) return false;
      if (want.hudBackgroundNot !== undefined && ui.hudBackground === want.hudBackgroundNot) {
        return false;
      }
      return true;
    },
    want,
    { timeout },
  );
}

async function waitNode(page: Page, key: string): Promise<void> {
  await page.waitForFunction((key) => {
    const game = window.__walkGame;
    return game !== undefined && game.ui !== undefined && key in game.ui().nodes;
  }, key, { timeout: t(20_000) });
}

async function nodeRect(page: Page, key: string): Promise<Rect> {
  const rect = await page.evaluate((key) => {
    const game = window.__walkGame;
    return game ? (game.ui().nodes[key] ?? null) : null;
  }, key);
  expect(rect, `node ${key} is on screen`).not.toBeNull();
  return rect as Rect;
}

/** Clicks the real control at the rectangle the app itself computes for it. */
async function clickNode(page: Page, key: string): Promise<void> {
  // Hold until two consecutive reads agree: the panel republishes its rectangles for a frame or
  // two after a relayout (the P4/P5 lesson, tenant.spec.ts).
  let rect = await nodeRect(page, key);
  for (let attempt = 0; attempt < 8; attempt += 1) {
    await page.waitForTimeout(80);
    const next = await nodeRect(page, key);
    if (next.every((value, index) => value === rect[index])) break;
    rect = next;
  }
  const x = rect[0] + rect[2] / 2;
  const y = rect[1] + rect[3] / 2;
  // A rect that does not fit the viewport is a coordinate-space defect, never a click to send
  // (run 47428364105 clicked at x=1280 of a 1280-wide canvas and the event was lost).
  const canvas = await page.locator("#walk-game-canvas").boundingBox();
  expect(canvas).not.toBeNull();
  if (x < 0 || x >= canvas!.width || y < 0 || y >= canvas!.height) {
    const facts = await page.evaluate(() => ({
      dpr: window.devicePixelRatio,
      innerWidth: window.innerWidth,
      innerHeight: window.innerHeight,
    }));
    throw new Error(
      `refusing a click outside the canvas: node=${key} rect=${JSON.stringify(rect)} point=(${x},${y}) ` +
        `canvas=(${canvas!.x},${canvas!.y},${canvas!.width},${canvas!.height}) ` +
        `dpr=${facts.dpr} inner=(${facts.innerWidth},${facts.innerHeight})`,
    );
  }
  await page.mouse.move(canvas!.x + x, canvas!.y + y);
  await page.waitForTimeout(120);
  await page.mouse.down();
  await page.waitForTimeout(80);
  await page.mouse.up();
  await page.waitForTimeout(120);
}

async function typeInto(page: Page, key: string, text: string): Promise<void> {
  await clickNode(page, key);
  await page.keyboard.type(text);
}

/** One key press with enough time for the next frames to consume it. */
async function tap(page: Page, key: string): Promise<void> {
  await page.keyboard.press(key);
  await page.waitForTimeout(45);
}

test.use({ permissions: ["clipboard-read", "clipboard-write"] });

test("@verify=GEMBA-TOUCH.3 the walk HUD keeps navigation and display controls reachable in a compact viewport", async ({ page }) => {
  await page.setViewportSize({ width: 540, height: 720 });
  await openGame(page);
  await expect(page.locator("#game-loading")).toBeHidden();

  for (const key of ["hud.directory", "hud.inbox", "hud.palette", "hud.settings", "hud.map", "platform.signin"]) {
    await waitNode(page, key);
    const [x, y, width, height] = await nodeRect(page, key);
    expect(x).toBeGreaterThanOrEqual(0);
    expect(y).toBeGreaterThanOrEqual(0);
    expect(x + width).toBeLessThanOrEqual(540);
    expect(y + height).toBeLessThanOrEqual(720);
  }

  await clickNode(page, "hud.settings");
  await waitUi(page, { modal: "controls", focus: "controls.close" });
  await expect.poll(async () => (await snapshot(page)).texts["controls.guide"]).toBe("Campus guide");
  await clickNode(page, "hud.view");
  await expect.poll(async () => (await state(page)).firstPerson).toBe(true);
  await clickNode(page, "hud.zoom-in");
  await expect.poll(async () => (await snapshot(page)).texts["controls.display"]).toContain("110% zoom");
  await tap(page, "Escape");
  await waitUi(page, { modal: null });
  await tap(page, "[");
  await clickNode(page, "hud.map");
  await waitUi(page, { modal: "building-map", focus: "map.floors" });
  await tap(page, "Escape");

  const before = await nodeRect(page, "hud.minimap.player");
  await page.keyboard.down("KeyW");
  try {
    await expect.poll(async () => (await nodeRect(page, "hud.minimap.player"))[1]).toBeLessThan(before[1] - 1);
  } finally {
    await page.keyboard.up("KeyW");
  }

  await tap(page, "KeyM");
  await waitUi(page, { modal: "building-map" });
  await waitNode(page, "map.plan");
  let plan = await nodeRect(page, "map.plan");
  for (let attempt = 0; attempt < 8; attempt += 1) {
    await page.waitForTimeout(80);
    const nextRect = await nodeRect(page, "map.plan");
    if (nextRect.every((value, index) => value === plan[index])) break;
    plan = nextRect;
  }
  const [x, y, width, height] = plan;
  const [avatarX, avatarZ] = (await state(page)).avatar;
  // Aim for open floor by the west aisle, clear of the lift, the stairs and the Andon cord.
  const targetX = avatarX - 6;
  const targetZ = avatarZ + 2;
  await page.mouse.move(x + width * (targetX + 16) / 32, y + height * (targetZ + 9) / 21.6);
  await page.waitForTimeout(140);
  await page.mouse.down();
  await page.waitForTimeout(140);
  await page.mouse.up();
  await waitUi(page, { modal: null });
  await expect.poll(async () => (await state(page)).avatar[1]).toBeGreaterThan(avatarZ + 1);
});

// @verify=BGG.2 (#3527): at 390 CSS pixels and 200 percent game zoom the HUD and the shell
// dialogs stay inside the viewport, content remains reachable, and closing a dialog returns
// focus to the control that opened it.
test("@verify=BGG.2 the zoomed narrow viewport keeps dialogs reachable and returns focus", async ({ page }, testInfo) => {
  test.setTimeout(t(150_000));
  await page.setViewportSize({ width: 390, height: 844 });
  await openGame(page);
  await expect(page.locator("#game-loading")).toBeHidden();

  const inside = async (key: string): Promise<void> => {
    await waitNode(page, key);
    const [x, y, width, height] = await nodeRect(page, key);
    expect(x, `${key} starts on screen`).toBeGreaterThanOrEqual(0);
    expect(y, `${key} starts on screen`).toBeGreaterThanOrEqual(0);
    expect(x + width, `${key} ends inside 390 px`).toBeLessThanOrEqual(390);
    expect(y + height, `${key} ends inside 844 px`).toBeLessThanOrEqual(844);
  };

  for (const key of ["hud.directory", "hud.inbox", "hud.palette", "hud.settings", "hud.map"]) {
    await inside(key);
  }

  await clickNode(page, "hud.settings");
  await waitUi(page, { modal: "controls", focus: "controls.close" });
  for (let step = 0; step < 10; step += 1) {
    // Larger text wraps the buttons, so the dialog's list has to be scrolled to reach this one.
    for (let attempt = 0; attempt < 10; attempt += 1) {
      const [, y, , height] = await nodeRect(page, "hud.zoom-in");
      const [x, floor, width] = await nodeRect(page, "controls.close");
      if (y + height <= floor) break;
      await page.mouse.move(x + width / 2, floor - 40);
      await page.mouse.wheel(0, 80);
      await page.waitForTimeout(120);
    }
    await clickNode(page, "hud.zoom-in");
  }
  await expect.poll(async () => (await snapshot(page)).texts["controls.display"]).toContain("200% zoom");
  await inside("controls");
  await expect.poll(async () => (await snapshot(page)).texts["controls.guide"]).toBe("Campus guide");
  for (const key of ["hud.view", "hud.contrast", "hud.zoom-out", "hud.clean"]) {
    const [, , width, height] = await nodeRect(page, key);
    expect(width, `${key} keeps a 44 px target`).toBeGreaterThanOrEqual(44);
    expect(height, `${key} keeps a 44 px target`).toBeGreaterThanOrEqual(44);
  }
  await tap(page, "Escape");
  await waitUi(page, { modal: null });
  await expect.poll(async () => (await snapshot(page)).focus).toBe("hud.settings");
  await testInfo.attach("HUD at 200 percent", { body: await page.screenshot(), contentType: "image/png" });

  await clickNode(page, "hud.map");
  await waitUi(page, { modal: "building-map", focus: "map.floors" });
  await inside("building-map");
  await inside("map.floors");
  await tap(page, "Escape");
  await waitUi(page, { modal: null });
  await expect.poll(async () => (await snapshot(page)).focus).toBe("hud.map");

  await clickNode(page, "hud.inbox");
  await waitUi(page, { modal: "inbox" });
  await inside("inbox");
  await inside("inbox.requests");
  await inside("inbox.messages");
  await tap(page, "Escape");
  await waitUi(page, { modal: null });
  await expect.poll(async () => (await snapshot(page)).focus).toBe("hud.inbox");
});

// @verify=BGG.5 (#3527): Controls opens a notices modal listing the served notice paths and
// closes back to Controls with focus restored.
test("@verify=BGG.5 the notices button opens the notices modal and returns to Controls", async ({ page }) => {
  test.setTimeout(t(90_000));
  await openGame(page);
  await clickNode(page, "hud.settings");
  await waitUi(page, { modal: "controls", focus: "controls.close" });
  await clickNode(page, "controls.notices");
  await waitUi(page, { modal: "notices", focus: "notices.close" });
  for (const key of [
    "notices.open.manifest",
    "notices.open.cesium",
    "notices.open.demo",
    "notices.open.barlow",
    "notices.open.dmserif",
  ]) {
    await waitNode(page, key);
  }
  await expect.poll(async () => (await snapshot(page)).texts["notices.intro"]).toContain("SIL OFL");
  await tap(page, "Escape");
  await waitUi(page, { modal: "controls" });
  await expect.poll(async () => (await snapshot(page)).focus).toBe("controls.notices");
  await tap(page, "Escape");
  await waitUi(page, { modal: null });
});

test("P4.1 every widget family renders and accepts input", async ({ page }) => {
  test.setTimeout(t(180_000));
  await openGame(page);

  // The palette: Ctrl/Cmd+Shift+P opens it, typing filters, Enter activates, Esc closes.
  // (Ctrl/Cmd+K is Chrome's omnibox shortcut and never reaches the page.)
  await tap(page, "Control+Shift+P");
  await waitUi(page, { paletteOpen: true, modal: "palette" });
  await page.keyboard.type("b3");
  await page.waitForFunction(() => {
    const ui = window.__walkGame.ui();
    return ui.palette.query === "b3" && ui.palette.results[0] === "floor:8";
  });
  await tap(page, "Escape");
  await waitUi(page, { paletteOpen: false, modal: null });

  // The UI lab: every family is on screen (read from spawned entities, not a plan).
  await tap(page, "F2");
  await waitUi(page, { modal: "lab", tab: "lab.tab.widgets" });
  await waitNode(page, "lab.list.row.0");
  await waitNode(page, "lab.scroll");
  const widgets = (await snapshot(page)).widgets;
  for (const family of ["hud", "modal", "lab", "panel", "tabs", "list", "table", "scroll"]) {
    expect(widgets, `family ${family}`).toContain(family);
  }

  // The list takes pointer input (row 2) and keyboard input (Down, Enter).
  await clickNode(page, "lab.list.row.1");
  await waitUi(page, { list: 1 });
  await tap(page, "ArrowDown");
  await tap(page, "Enter");
  await waitUi(page, { list: 2 });

  // The table takes pointer input.
  await clickNode(page, "lab.table.row.2");
  await waitUi(page, { table: 2 });

  // The scroll area takes keyboard input.
  await clickNode(page, "lab.scroll");
  await tap(page, "PageDown");
  await waitUi(page, { scrollAboveZero: true });

  // Tabs switch the lab's content.
  await clickNode(page, "lab.tab.form");
  await waitUi(page, { tab: "lab.tab.form", modal: "lab" });
  await waitNode(page, "lab.form.name");
  expect((await snapshot(page)).widgets).toEqual(expect.arrayContaining(["form", "textinput"]));

  // A refusal is shown verbatim beside the fields.
  await clickNode(page, "lab.form.submit");
  await waitUi(page, { attempts: 1, refusalIncludes: "name: required" });

  // Fill the schema form: text, integer, checkbox and enum, then submit.
  await typeInto(page, "lab.form.name", "Ada");
  await typeInto(page, "lab.form.count", "3");
  await clickNode(page, "lab.form.acknowledge");
  await clickNode(page, "lab.form.mode.option.1");
  await clickNode(page, "lab.form.submit");
  await waitUi(page, {
    submitted: { name: "Ada", count: 3, acknowledge: true, mode: "slow" },
    attempts: 2,
  });
  expect((await snapshot(page)).toasts.some((toast) => toast.kind === "success")).toBe(true);

  // Text editing: typing, a keyboard selection, replacement, and a multiline newline.
  // The clipboard chords are not exercisable under Chrome/macOS — the native menu consumes
  // Cmd+A/C/V before the page, and the web backend does not deliver logical modifier keys, so
  // the widget's Key-based modifier detection cannot fire (recorded in ui/API.md).
  await clickNode(page, "lab.tab.input");
  await waitUi(page, { tab: "lab.tab.input" });
  await waitNode(page, "lab.input.first");
  await typeInto(page, "lab.input.first", "hello");
  await waitUi(page, { value: { key: "lab.input.first", text: "hello" } });
  await page.keyboard.down("Shift");
  for (let step = 0; step < 5; step += 1) {
    await tap(page, "ArrowLeft");
  }
  await page.keyboard.up("Shift");
  await page.keyboard.type("hi");
  await waitUi(page, { value: { key: "lab.input.first", text: "hi" } });
  await clickNode(page, "lab.input.note");
  await page.keyboard.type("line one");
  await tap(page, "Enter");
  await page.keyboard.type("line two");
  await waitUi(page, { value: { key: "lab.input.note", text: "line one\nline two" } });

  // Toasts: an info toast appears and clears itself.
  await clickNode(page, "lab.tab.feedback");
  await waitUi(page, { tab: "lab.tab.feedback" });
  await waitNode(page, "lab.toast.info");
  await clickNode(page, "lab.toast.info");
  await waitUi(page, { toastText: "a toast from the shell" });
  await waitUi(page, { toastEmpty: true }, t(30_000));

  // A destructive confirmation refuses without the approval id, verbatim, and then confirms.
  // (The Feedback tab's "Open confirm" is the plain, non-destructive confirm; the approval
  // gate lives on the Form tab's destructive path.)
  await clickNode(page, "lab.tab.form");
  await waitUi(page, { tab: "lab.tab.form" });
  await waitNode(page, "lab.destructive");
  await clickNode(page, "lab.destructive");
  await waitUi(page, { modal: "lab.confirm" });
  await clickNode(page, "lab.confirm.confirm");
  await waitUi(page, { toastText: "an approval id is required for a destructive action" });
  expect((await snapshot(page)).modal).toBe("lab.confirm");
  await typeInto(page, "lab.confirm.approval", "AP-1");
  await clickNode(page, "lab.confirm.confirm");
  await waitUi(page, { modal: "lab", toastText: "destructive action approved" });

  // Escape closes the lab. The tab is clicked first because the nested confirm's close left
  // the focus on a dead entity, and a focused input is how Escape reaches the dialog barrier.
  await clickNode(page, "lab.tab.form");
  await tap(page, "Escape");
  await waitUi(page, { modal: null });

  // Zoom and contrast change the painted shell.
  const before = await snapshot(page);
  await tap(page, "]");
  await waitUi(page, { zoomAbove: before.zoom });
  await tap(page, "[");
  await waitUi(page, { zoomBelow: before.zoom + 0.001 });
  await tap(page, "F4");
  await waitUi(page, { contrast: "high", hudBackgroundNot: before.hudBackground });
  await tap(page, "F4");
  await waitUi(page, { contrast: "normal", hudBackground: before.hudBackground });
});

// #1970 P4.3: the framework and shell keys yield to a focused text field. A bracket typed into a
// field is that field's character — never a zoom step, and never a palette or directory toggle.
//
// The palette's search box is the surface that takes focus without a walk to a destination
// screen, and it is the same path a destination form takes: `InputFocus` landing on an entity
// that carries `TextInput`. The lab's input tab then repeats the proof inside a modal that owns
// fields, and the closing steps prove the gate is not so broad that the keys stop working.
test("@verify=W1970.P4.3 a bracket typed into a field is not a zoom", async ({ page }) => {
  test.setTimeout(t(120_000));
  await openGame(page);
  const before = await snapshot(page);

  // The palette opens with its search box focused. `[` and `]` belong to the query.
  await tap(page, "Control+Shift+P");
  await waitUi(page, { paletteOpen: true, modal: "palette" });
  await page.keyboard.type("[]");
  await waitUi(page, { value: { key: "palette.search", text: "[]" } });
  // The palette's published query converges a frame behind the field it reads: wait for it,
  // or a fast machine snapshots the stale state between the field's update and the palette's
  // next sync (measured: the field held "[]" while palette.query still read "[").
  await waitUi(page, { paletteQuery: "[]" });
  let after = await snapshot(page);
  expect(after.palette.query).toBe("[]");
  expect(after.zoom, "a bracket typed into the palette is not a zoom").toBe(before.zoom);

  // The toggle over the open surface stays live: the palette is up and its field holds focus,
  // and Ctrl/Cmd+Shift+P still closes it rather than being swallowed by the field.
  await tap(page, "Control+Shift+P");
  await waitUi(page, { paletteOpen: false, modal: null });

  // The same inside a modal that owns fields. F4 is silenced by the same gate as the brackets.
  await tap(page, "F2");
  await waitUi(page, { modal: "lab", tab: "lab.tab.widgets" });
  await clickNode(page, "lab.tab.input");
  await waitUi(page, { tab: "lab.tab.input" });
  await waitNode(page, "lab.input.first");
  await typeInto(page, "lab.input.first", "[]");
  await waitUi(page, { value: { key: "lab.input.first", text: "[]" } });
  await tap(page, "F4");
  after = await snapshot(page);
  expect(after.zoom, "a bracket typed into the lab's field is not a zoom").toBe(before.zoom);
  expect(after.contrast, "F4 over a focused field is not a contrast toggle").toBe(before.contrast);

  // With the field gone the keys work exactly as before: P4.1 asserts the same `]`/`[`/`F4`
  // sequence, and this is its control.
  await tap(page, "Escape");
  await waitUi(page, { modal: null });
  await tap(page, "]");
  await waitUi(page, { zoomAbove: before.zoom });
});

test("P4.2 every floor and room is reachable by keyboard without walking", async ({ page }) => {
  // 9 floors and 72 rooms, each reopening the directory: the traversal is cost-bound at
  // ~1 s/frame (56 rooms took 60 min in run 47428364105) and missed even a 90-min budget on
  // the software renderer, so it is in the FRAME_BOUND set and runs only in the `frame`
  // project (default: false); it passes in ~48 s on GPU Chrome. The enforced budget is below.
  test.setTimeout(t(450_000));
  await openGame(page);
  const start = await state(page);

  for (let floor = 0; floor < 9; floor += 1) {
    await tap(page, "F3");
    await waitUi(page, { directoryOpen: true });

    // Move the floor list from the active floor to this one, then select it.
    const current = (await snapshot(page)).floor;
    const key = floor > current ? "ArrowDown" : "ArrowUp";
    for (let step = 0; step < Math.abs(floor - current); step += 1) {
      await tap(page, key);
    }
    await tap(page, "Enter");
    await waitUi(page, { floor, directoryFloor: floor, directoryRooms: ROOMS[floor] });
    await page.waitForTimeout(150);

    // Every room on the floor opens its record: Tab to the room list, Down to the row, Enter.
    const rooms = (await snapshot(page)).directory.rooms;
    expect(rooms.length).toBe(ROOMS[floor]);
    let inDirectory = true;
    for (let room = 0; room < rooms.length; room += 1) {
      if (!inDirectory) {
        await tap(page, "F3");
        await waitUi(page, {
          directoryOpen: true,
          directoryFloor: floor,
          directoryRooms: rooms.length,
        });
        await page.waitForTimeout(150);
      }
      await tap(page, "Tab");
      // The widget's focus handler makes row 0 the active row when the list takes focus.
      for (let step = 0; step < room; step += 1) {
        await tap(page, "ArrowDown");
      }
      await tap(page, "Enter");
      await waitUi(page, { selected: rooms[room], sheetOpen: true, directoryOpen: false });
      inDirectory = false;
    }
  }

  const end = await state(page);
  expect(end.avatar).toEqual(start.avatar);
});

// ── #3547: HUD connection/activity, tenant search and the assumed role ──────────────────────

type ActionCall = { action: string; input: Record<string, unknown> };

type ShellPlatform = {
  status: string;
  manifestCount: number;
  route?: { hash?: string };
};

const SHELL_TENANT = {
  tenant_id: "a1",
  slug: "nonagentic",
  name: "Nonagentic",
  role: "member",
};
const SHELL_PRINCIPAL = { id: "p1", display_name: "Alice", subject: "dev:alice" };

/**
 * Signs a page into a mocked dev tenant: `/api/me`, the manifest and every action invocation
 * answer from fixtures, so the signed-in HUD, Search and Role surfaces can be driven without a
 * live server. Returns the recorded invocation list.
 */
async function shellFixture(
  page: Page,
  options: { manifest?: string[]; outputs?: Record<string, unknown> } = {},
): Promise<ActionCall[]> {
  const calls: ActionCall[] = [];
  const manifest = options.manifest ?? [
    "departments.list",
    "positions.list",
    "events.list",
    "approvals.list",
    "meetings.list",
    "search.query",
  ];
  const outputs: Record<string, unknown> = {
    "departments.list": [
      { id: "d1", name: "Finance" },
      { id: "d2", name: "Operations" },
    ],
    "positions.list": [{ id: "p1", title: "Analyst" }],
    "events.list": {
      items: [
        {
          seq: 2,
          id: "e2",
          topic: "run:r1",
          type: "run.finished",
          aggregate_type: "run",
          aggregate_id: "r1",
          payload: {},
          created_at: "2026-12-24T06:00:00Z",
        },
        {
          seq: 1,
          id: "e1",
          topic: "card:c1",
          type: "card.status_changed",
          aggregate_type: "card",
          aggregate_id: "c1",
          payload: {},
          created_at: "2026-12-24T05:59:00Z",
        },
      ],
      next_cursor: null,
    },
    "approvals.list": {
      items: [
        { id: "a1", gate: "cards.update", kind: "action", status: "pending" },
        { id: "a2", gate: "cards.archive", kind: "action", status: "pending" },
        { id: "a3", gate: "runs.cancel", kind: "action", status: "approved" },
      ],
      next_cursor: null,
    },
    "meetings.list": {
      items: [
        {
          id: "m1",
          card_id: "c1",
          card_name: "Delivery review",
          meeting_type_name: "Forum",
          status: "scheduled",
        },
        {
          id: "m2",
          card_id: "c2",
          card_name: "Closed forum",
          meeting_type_name: "Forum",
          status: "closed",
        },
      ],
      next_cursor: null,
    },
    "search.query": {
      items: [
        {
          entity_type: "governed_asset",
          id: "r1",
          title: "REQ-1 Delivery evidence",
          key: "REQ-1",
          kind: "requirement",
          status: "approved",
          score: 0.9,
          snippet: "The requirement.",
        },
        {
          entity_type: "card",
          id: "c1",
          title: "WP-101 Delivery",
          key: "WP-101",
          status: "in_progress",
          score: 0.8,
          snippet: "The work package.",
        },
        {
          entity_type: "catalogue_entry",
          id: "cat1",
          title: "Analyst",
          key: "analyst",
          score: 0.5,
        },
      ],
      next_cursor: null,
    },
    "notifications.list": { items: [] },
    "messages.list": { items: [] },
    "runs.list": { items: [] },
    ...options.outputs,
  };
  await sealApi(page);
  await page.context().addCookies([
    { name: "conveyor_dev", value: "shell-gaps-fixture", url: "http://127.0.0.1:8977" },
  ]);
  await page.route("**/config.json", (route) =>
    route.fulfill({
      json: { client_id: "conveyor-game", dev_auth: true, issuer: "" },
    }),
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
    calls.push({ action, input: body?.input ?? {} });
    await route.fulfill({ json: { output: outputs[action] ?? { items: [] } } });
  });
  return calls;
}

async function shellSignedIn(page: Page): Promise<ShellPlatform> {
  const status = async () =>
    page.evaluate(
      () =>
        (window as unknown as { __walkGame: { platform: () => ShellPlatform } }).__walkGame.platform(),
    );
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

test("the activity journal opens from the HUD with connection state, queues and event links", async ({ page }) => {
  test.setTimeout(t(150_000));
  await shellFixture(page);
  await openGame(page);
  await shellSignedIn(page);
  await expect
    .poll(async () => (await snapshot(page)).texts["hud.connection"])
    .toContain("Alice @ nonagentic");
  await clickNode(page, "hud.journal");
  await waitUi(page, { modal: "journal" });
  await waitNode(page, "journal.connection");
  await expect
    .poll(async () => (await snapshot(page)).texts["journal.connection"])
    .toContain("Alice @ nonagentic");
  await expect
    .poll(async () => (await snapshot(page)).texts["journal.connection"])
    .toContain("Idle");
  await expect
    .poll(async () => (await snapshot(page)).texts["journal.approvals"])
    .toBe("Approvals (2)");
  await expect
    .poll(async () => (await snapshot(page)).texts["journal.meetings"])
    .toBe("Meetings (1)");
  await waitNode(page, "journal.event.2");
  await expect
    .poll(async () => (await snapshot(page)).texts["journal.event.2"])
    .toContain("Run finished");
  await expect
    .poll(async () => (await snapshot(page)).texts["journal.event.2"])
    .toContain("run r1");
  await waitNode(page, "journal.event.open.2");
  await clickNode(page, "journal.event.open.2");
  await waitUi(page, { modal: null });
  await expect.poll(async () => page.url()).toContain("/dest/runs/r1");
});

test("the Search screen sends one search.query and links the records that have pages", async ({ page }) => {
  test.setTimeout(t(150_000));
  const calls = await shellFixture(page);
  await openGame(page);
  await shellSignedIn(page);
  await page.evaluate(() => {
    window.location.hash = "#/floor/5/dest/search";
  });
  await waitNode(page, "dest.search.query");
  // An empty query is a local notice and sends nothing.
  await clickNode(page, "dest.search.submit");
  await waitNode(page, "dest.search.notice");
  expect(calls.filter((call) => call.action === "search.query")).toHaveLength(0);
  await typeInto(page, "dest.search.query", "WP-101");
  await clickNode(page, "dest.search.submit");
  await waitNode(page, "dest.search.count");
  await expect
    .poll(async () => (await snapshot(page)).texts["dest.search.count"])
    .toContain("3 results");
  const queries = calls.filter((call) => call.action === "search.query");
  expect(queries).toHaveLength(1);
  expect(queries[0].input).toEqual({ q: "WP-101", limit: 50 });
  await waitNode(page, "dest.search.group.0");
  expect((await snapshot(page)).texts["dest.search.group.0"]).toBe("Governed assets");
  expect((await snapshot(page)).texts["dest.search.group.1"]).toBe("Cards");
  expect((await snapshot(page)).texts["dest.search.group.2"]).toBe("Catalogue entries");
  await waitNode(page, "dest.search.open.0");
  await waitNode(page, "dest.search.open.1");
  expect((await snapshot(page)).nodes["dest.search.open.2"]).toBeUndefined();
  await clickNode(page, "dest.search.open.1");
  await expect.poll(async () => page.url()).toContain("/dest/card/c1");
});

test("a player assumes a configured role and the saved viewpoint returns on reload", async ({ page }) => {
  test.setTimeout(t(150_000));
  const calls = await shellFixture(page);
  await openGame(page);
  const before = await shellSignedIn(page);
  await waitNode(page, "hud.role.open");
  await clickNode(page, "hud.role.open");
  await waitUi(page, { modal: "role" });
  await waitNode(page, "role.choose.0");
  await expect
    .poll(async () => (await snapshot(page)).texts["role.current"])
    .toContain("No role assumed");
  const callsBefore = calls.length;
  await clickNode(page, "role.choose.0");
  await waitUi(page, { modal: null });
  await expect
    .poll(async () => (await snapshot(page)).texts["hud.role"])
    .toBe("Role: Finance");
  await expect.poll(async () => (await state(page)).floor).toBe(0);
  const after = await page.evaluate(
    () =>
      (window as unknown as { __walkGame: { platform: () => ShellPlatform } }).__walkGame.platform(),
  );
  expect(after.manifestCount).toBe(before.manifestCount);
  const afterClick = calls.slice(callsBefore).map((call) => call.action);
  expect(
    afterClick.filter((action) => !["approvals.list", "notifications.list", "messages.list"].includes(action)),
  ).toEqual([]);
  // A fresh document at the bare address restores the saved role and viewpoint from localStorage.
  await page.waitForTimeout(300);
  await openGame(page);
  await waitNode(page, "hud.connection");
  await expect
    .poll(async () => (await snapshot(page)).texts["hud.role"])
    .toBe("Role: Finance");
  await expect.poll(async () => (await state(page)).floor).toBe(0);
});

// ── #3586: work-package gallery, Andon–Kata case chain and the Kata tower lift ───────────────

test("@verify=PROJREAD.1 the_work_package_gallery_names_its_project", async ({ page }) => {
  test.setTimeout(t(180_000));
  await shellFixture(page, {
    manifest: ["runs.list", "cards.spec_get", "search.query"],
    outputs: {
      "runs.list": {
        items: [{ id: "r1", card_id: "WP-101", project_id: "p1", status: "succeeded" }],
      },
      "cards.spec_get": {
        spec: {
          card_id: "WP-101",
          story_persona: "gemba walker",
          story_action: "open a work package from its station",
          story_benefit: "delivery evidence is visible in the building",
          feature: "a work package is browsable from its O1 station",
          dor: {
            independent: { met: true, evidence: "new files only" },
            negotiable: { met: true, evidence: "outcome fixed" },
            valuable: { met: true, evidence: "named gap" },
            estimable: { met: true, evidence: "files named" },
            small: { met: false, evidence: "one issue" },
            testable: { met: true, evidence: "BGG.9" },
          },
          version: 1,
        },
        scenarios: [
          {
            key: "P1.1",
            name: "the gallery lists the story",
            given: ["a signed-in player on O1"],
            when: ["the player opens the package"],
            then: ["the story is listed"],
            verify: "BGG.9",
          },
        ],
        dod: [{ scenario: "P1.1", verified: true, evidence: [{ run_id: "r1" }] }],
        evidence_waiver: null,
      },
    },
  });
  // The route answers `{project, boards, repositories}` — the nested project record, never a
  // flat project at the top of the body (#4772).
  await page.route("**/api/projects/p1", (route) =>
    route.fulfill({
      json: {
        project: { id: "p1", name: "Delivery", key: "PRJ-1", status: "active" },
        boards: [],
        repositories: [],
      },
    }),
  );
  await page.goto("/#/floor/5/room/cellWP-101");
  await page.waitForFunction(() => {
    const game = (
      window as unknown as {
        __walkGame?: {
          platform?: () => ShellPlatform;
          ui?: () => Ui;
          state?: () => { sheetOpen: boolean };
        };
      }
    ).__walkGame;
    if (game === undefined || game.ui === undefined || game.state === undefined) return false;
    const platform = game.platform?.();
    return game.ui().frame > 10 && platform?.status === "signed-in" && game.state().sheetOpen;
  });
  await waitNode(page, "world.workstation");
  await clickNode(page, "world.workstation");
  await expect
    .poll(async () => page.url(), { timeout: t(30_000) })
    .toContain("/dest/projects/p1/wp/WP-101");
  await waitNode(page, "wp.story");
  await expect
    .poll(async () => (await snapshot(page)).texts["wp.project"])
    .toContain("Delivery");
  await expect
    .poll(async () => (await snapshot(page)).texts["wp.story"])
    .toBe(
      "As a gemba walker, I want open a work package from its station, so that delivery evidence is visible in the building.",
    );
  await expect
    .poll(async () => (await snapshot(page)).texts["wp.invest.independent"])
    .toContain("new files only");
  await expect
    .poll(async () => (await snapshot(page)).texts["wp.invest.independent"])
    .toContain("met");
  await expect
    .poll(async () => (await snapshot(page)).texts["wp.invest.small"])
    .toContain("unmet");
  await expect
    .poll(async () => (await snapshot(page)).texts["wp.scenario.0"])
    .toContain("BGG.9");
  await expect
    .poll(async () => (await snapshot(page)).texts["wp.scenario.0"])
    .toContain("the gallery lists the story");
  await expect
    .poll(async () => (await snapshot(page)).texts["wp.evidence.0"])
    .toContain("Verified");
  await expect
    .poll(async () => (await snapshot(page)).texts["wp.evidence.0"])
    .toContain("run r1");
  await expect.poll(async () => (await snapshot(page)).texts["wp.readiness"]).toBe("5 of 6 criteria met");
  await expect.poll(async () => (await snapshot(page)).texts["wp.verification"]).toBe("1 of 1 scenarios verified");
  await waitNode(page, "wp.link.run.r1");
  await page.screenshot({ path: test.info().outputPath("work-package.png") });
  // The evidence and links sit below the fold on the 720 px canvas: scroll the panel first.
  await page.mouse.move(640, 400);
  await page.mouse.wheel(0, 500);
  await expect
    .poll(async () => (await snapshot(page)).scrolls["dest.screen"] ?? 0)
    .toBeGreaterThan(50);
  await clickNode(page, "wp.link.run.r1");
  await expect.poll(async () => page.url()).toContain("/dest/runs/r1");
  // A station without a package still opens its catalogue destination.
  await page.evaluate(() => {
    window.location.hash = "#/floor/5/room/team0";
  });
  await waitNode(page, "world.workstation");
  await clickNode(page, "world.workstation");
  await expect
    .poll(async () => page.url(), { timeout: t(20_000) })
    .toContain("/dest/knowledge/sources");
});

test("an Andon case is followed through its coach inspection, linked Kata and release", async ({ page }) => {
  test.setTimeout(t(180_000));
  await shellFixture(page, {
    manifest: ["coach.list", "lessons.list", "kata.list", "kata.get", "andon.history"],
    outputs: {
      "coach.list": {
        items: [
          {
            id: "i1",
            signature: "run.timeout|agent",
            state: "remedied",
            interrupted_card_id: "c1",
            triage_class: "conveyor_defect",
            confidence: 0.82,
            narrative: "The worker pool starved.",
            kata_candidate_id: "k1",
            remedy: {
              id: "rm1",
              remedy_class: "systemic",
              detail: { kata_id: "k1" },
              created_at: "2026-12-24T01:00:00Z",
            },
            created_at: "2026-12-24T00:00:00Z",
          },
        ],
      },
      "lessons.list": { items: [] },
      "kata.list": [
        {
          id: "k1",
          title: "Worker pool starvation",
          signature: "run.timeout|agent",
          status: "measured",
          gets: [{ get: "observe" }, { get: "analyse" }],
          measurement: {
            verdict: "improved",
            delta: 0.08,
            candidate_score: 0.9,
            baseline_score: 0.82,
            candidate_run_id: "r1",
            baseline_run_id: "r2",
          },
          adoption: null,
        },
      ],
      "kata.get": {
        id: "k1",
        title: "Worker pool starvation",
        signature: "run.timeout|agent",
        status: "measured",
        gets: [{ get: "observe" }, { get: "analyse" }, { get: "measure" }],
        measurement: {
          verdict: "improved",
          delta: 0.08,
          candidate_score: 0.9,
          baseline_score: 0.82,
          candidate_run_id: "r1",
          baseline_run_id: "r2",
        },
        adoption: {
          adopted_by: "u1",
          note: "Adopt the pool fix",
          recorded_at: "2026-12-24T04:00:00Z",
        },
      },
      "andon.history": {
        transitions: [
          { kind: "andon.engaged", at: "2026-12-24T00:00:00Z", actor: "a1", reason: "Timeouts" },
          { kind: "andon.released", at: "2026-12-24T03:00:00Z", actor: "a2", reason: "Mitigated" },
        ],
      },
    },
  });
  await openGame(page);
  await shellSignedIn(page);
  await page.evaluate(() => {
    window.location.hash = "#/floor/5/dest/improve";
  });
  await waitNode(page, "improve.case.0");
  await expect
    .poll(async () => (await snapshot(page)).texts["improve.case.0"])
    .toContain("triage conveyor_defect");
  await waitNode(page, "improve.kata.0");
  await expect
    .poll(async () => (await snapshot(page)).texts["improve.kata.0"])
    .toContain("Worker pool starvation");
  await clickNode(page, "improve.case.open.0");
  await waitNode(page, "improve.chain.inspect");
  await expect
    .poll(async () => (await snapshot(page)).texts["improve.chain.inspect"])
    .toContain("The worker pool starved.");
  await expect
    .poll(async () => (await snapshot(page)).texts["improve.chain.remedy"])
    .toContain("systemic");
  await expect
    .poll(async () => (await snapshot(page)).texts["improve.chain.kata"])
    .toContain("Worker pool starvation");
  await expect
    .poll(async () => (await snapshot(page)).texts["improve.chain.phases"])
    .toContain("measure");
  await expect
    .poll(async () => (await snapshot(page)).texts["improve.chain.measurement"])
    .toContain("delta +0.080");
  await expect
    .poll(async () => (await snapshot(page)).texts["improve.chain.adoption"])
    .toContain("Adopted by u1");
  await expect
    .poll(async () => (await snapshot(page)).texts["improve.chain.release"])
    .toContain("Released");
  await expect
    .poll(async () => (await snapshot(page)).texts["improve.chain.release"])
    .toContain("Mitigated");
  await expect
    .poll(async () => (await snapshot(page)).texts["improve.chain.cord.0"])
    .toContain("Engaged");
  await expect
    .poll(async () => (await snapshot(page)).texts["improve.chain.cord.1"])
    .toContain("Released");
  await page.screenshot({ path: test.info().outputPath("improve.png") });
  await clickNode(page, "improve.kata.open.0");
  await waitNode(page, "improve.kata.detail");
  await expect
    .poll(async () => (await snapshot(page)).texts["improve.kata.detail"])
    .toContain("Worker pool starvation");
  await expect
    .poll(async () => (await snapshot(page)).texts["improve.kata.measurement"])
    .toContain("improved");
  await expect
    .poll(async () => (await snapshot(page)).texts["improve.kata.adoption"])
    .toContain("Adopted by u1");
});

test("the Kata tower lift is offered only at its stops and opens its own car", async ({ page }) => {
  test.setTimeout(t(150_000));
  await page.route("**/config.json", (route) => route.fulfill({ json: {} }));
  const world = () =>
    page.evaluate(
      () =>
        (window as unknown as { __walkGame: { state: () => Record<string, unknown> } }).__walkGame.state(),
    );
  await openGame(page);
  // O1 is not a Kata tower stop: the map offers only the main lift.
  await waitNode(page, "hud.map");
  await clickNode(page, "hud.map");
  await waitNode(page, "map.lift");
  expect((await snapshot(page)).nodes["map.kata_lift"]).toBeUndefined();
  await clickNode(page, "map.close");
  await expect.poll(async () => (await snapshot(page)).nodes["map.plan"]).toBeUndefined();
  // T2 Kata Office is a tower stop: the map offers the Kata lift landmark.
  await page.evaluate(() => {
    window.location.hash = "#/floor/2";
  });
  await expect.poll(async () => (await world()).floor, { timeout: t(20_000) }).toBe(2);
  await waitNode(page, "hud.map");
  await clickNode(page, "hud.map");
  await waitNode(page, "map.kata_lift");
  await clickNode(page, "map.kata_lift");
  await expect
    .poll(async () => (await world()).prompt, { timeout: t(30_000) })
    .toContain("Call Kata lift");
  await waitNode(page, "hud.prompt.E");
  await clickNode(page, "hud.prompt.E");
  await expect
    .poll(async () => (await world()).kataLiftPhase, { timeout: t(20_000) })
    .toBe("open");
  expect((await world()).liftPhase).toBe("closed");
});
