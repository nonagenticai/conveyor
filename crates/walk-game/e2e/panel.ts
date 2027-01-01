import type { Page } from "@playwright/test";

type Rect = [number, number, number, number];
type Published = { nodes: Record<string, Rect>; modal?: string | null };

// The header row of a destination panel (`src/destinations/screen.rs`).
const HEADER = ["dest.close", "dest.refresh", "dest.walls"];
// The row's bottom padding (`tokens.space[1]`) and its one-pixel rule.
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
export async function placement(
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
