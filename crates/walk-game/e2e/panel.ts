import type { Page } from "@playwright/test";
import { t } from "./timeouts";

type Rect = [number, number, number, number];
type Published = { nodes: Record<string, Rect>; modal?: string | null };

// The header row of a destination panel (`src/destinations/screen.rs`).
const HEADER = ["dest.close", "dest.refresh", "dest.walls"];
// The distance from those buttons to the row's lower edge. The game publishes no rectangle for the
// row itself, so this is a copy of the `header` node in that file: its vertical padding,
// `tokens.space[1]` (8 px, `src/ui/tokens.rs`), and its bottom border (1 px).
const HEADER_EDGE = 9;

/**
 * The first y at which a click reaches `key`, or `edge` when no destination header is over it.
 *
 * A destination panel scrolls under its own header: the header is pinned, drawn above the
 * content and takes the pointer. The game still publishes the rectangle of a control that has
 * scrolled under it, so a control can be inside the panel and out of reach.
 *
 * The header's own buttons and the sign-in panel do not scroll with the content, and a modal is
 * drawn above the header. For those the caller's `edge` stands.
 */
export function visibleTop(ui: Published, key: string, edge: number): number {
  if (ui.modal || HEADER.includes(key) || key.startsWith("platform.")) return edge;
  const bottoms = HEADER.map((name) => ui.nodes[name])
    .filter((rect) => rect !== undefined)
    .map(([, y, , height]) => y + height + HEADER_EDGE);
  return Math.max(edge, ...bottoms);
}

/**
 * Waits for `key`, then reads its rectangle and the `visibleTop` that goes with it. Both come
 * from one frame, and it costs no more calls than reading the rectangle alone.
 */
async function placement(
  page: Page,
  key: string,
  { edge, timeout }: { edge: number; timeout: number },
): Promise<{ rect: Rect; top: number }> {
  type Shown = { __walkGame: { ui: () => Published } };
  await page.waitForFunction(
    (name) => (window as unknown as Shown).__walkGame.ui().nodes[name] !== undefined,
    key,
    { timeout },
  );
  const ui = await page.evaluate(() => {
    const { nodes, modal } = (window as unknown as Shown).__walkGame.ui();
    return { nodes, modal };
  });
  return { rect: ui.nodes[key], top: visibleTop(ui, key, edge) };
}

// The band a control has to be in, from the canvas's edges, when no header is over it.
const EDGE_TOP = 64;
const EDGE_BOTTOM = 8;
// How often the panel is scrolled, and how often a control in the band is read again until it
// holds still.
const SCROLLS = 12;
const READS = 9;

/**
 * Scrolls the panel until `key` is in its visible band and holds still, and returns the
 * rectangle to click.
 *
 * The panel is a `ScrollArea`: a control below the fold or under the header has a computed
 * rectangle, but a pointer there does not reach it. A panel that is laid out again republishes
 * its rectangles for a frame or two, so two reads in a row have to agree.
 *
 * It never returns a control that is out of reach; it fails and says where the control was.
 */
export async function reach(
  page: Page,
  key: string,
  { timeout = t(10_000) }: { timeout?: number } = {},
): Promise<Rect> {
  const canvas = await page.locator("#walk-game-canvas").boundingBox();
  if (canvas === null) throw new Error("the game canvas is not on the page");
  const limit = canvas.height - EDGE_BOTTOM;
  let scrolls = 0;
  let reads = 0;
  let still: Rect | undefined;
  for (;;) {
    const { rect, top } = await placement(page, key, { edge: EDGE_TOP, timeout });
    const [, y, , height] = rect;
    const bottom = y + height;
    const inside = y >= top && bottom <= limit;
    if (inside && still?.every((value, index) => value === rect[index])) return rect;
    still = inside ? rect : undefined;
    if (inside ? reads === READS : scrolls === SCROLLS) {
      throw new Error(
        `${key} ${inside ? "does not hold still" : "is out of reach"} after ${scrolls} scrolls and ` +
          `${reads} repeated reads: it is at y ${y} to ${bottom}, the visible band is ${top} to ` +
          `${limit}, rect=${JSON.stringify(rect)}`,
      );
    }
    if (inside) {
      reads += 1;
      await page.waitForTimeout(t(80));
      continue;
    }
    scrolls += 1;
    const delta =
      bottom > limit ? Math.min(bottom - (canvas.height - 60), 360) : -Math.min(top - y + 40, 360);
    // The panel's own gutter: no control is under the pointer there.
    await page.mouse.move(canvas.x + 40, canvas.y + canvas.height / 2);
    await page.mouse.wheel(0, delta);
    await page.waitForTimeout(t(120));
  }
}
