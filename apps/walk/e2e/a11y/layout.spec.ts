import { expect, test } from "@playwright/test";

// The responsive and contrast budgets of GEMBA-WALK-SPEC §8, measured rather than asserted from
// the design: the canvas is an image and not a focus trap, the palette is a keyboard path, a
// 390 px viewport and a 200 % zoom keep the page free of horizontal scroll, the controls meet the
// 44 px target, and ink on paper meets WCAG 2.2 AA.

async function settle(page: any) {
  await expect(page.locator("#world-canvas")).toHaveAttribute("data-engine", /ecs|fallback/, {
    timeout: 20_000,
  });
}

// Both responsive rows must measure a **populated** board: on the dev seed `/boards` is the empty
// state, so an unstubbed run proves nothing about the table that overflowed (measured 2026-11-29,
// #1024). The fixture is the V1 board spec's own projects read.
const PROJECT_ID = "00000000-0000-4000-8000-000000000090";
const BOARD_ID = "00000000-0000-4000-8000-000000000091";
const BOARD_PROJECT = {
  project: { id: PROJECT_ID, key: "S4-BOARD", name: "S4 board project", status: "active" },
  boards: [{ id: BOARD_ID, project_id: PROJECT_ID, name: "Delivery board", version: 2 }],
};

async function stubBoards(page: any) {
  await page.route(/\/api\/projects\?limit=50&include=boards$/, (route: any) =>
    route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({ items: [BOARD_PROJECT], next_cursor: null }),
    }),
  );
  await page.route("**/api/actions/catalogues.list/invocations", (route: any) =>
    route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({ output: { items: [{ code: "delivery", label: "Delivery" }] } }),
    }),
  );
  // The HUD's tenant select is sized by its longest option, and the live tenant's name is what
  // made the shell 205 px wide at 195 CSS px (measured live 2026-11-29). The dev seed's name is
  // short, so the spec stubs the live-length label or it could never see the defect.
  await page.route("**/api/me", (route: any) =>
    route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({
        principal: {
          id: "00000000-0000-4000-8000-0000000000a1",
          subject: "dev:alice",
          display_name: "conveyor-e2e",
        },
        active_tenant: {
          tenant_id: "00000000-0000-4000-8000-0000000000a2",
          slug: "nonagentic",
          name: "Non-Agentic AI",
          role: "admin",
        },
        memberships: [
          {
            tenant_id: "00000000-0000-4000-8000-0000000000a2",
            slug: "nonagentic",
            name: "Non-Agentic AI",
            role: "admin",
          },
        ],
        is_super_admin: false,
      }),
    }),
  );
}

test("the canvas is an image and is not in the tab order", async ({ page }) => {
  await page.goto("/");
  await settle(page);
  const canvas = page.locator("#world-canvas");
  await expect(canvas).toHaveAttribute("role", "img");
  await expect(canvas).toHaveAttribute("aria-label", /.+/);
  expect(await canvas.evaluate((node: HTMLElement) => node.tabIndex)).toBeLessThan(0);
});

// @verify=walk-e2e-stable.2 — the palette opens through the live node, the query box takes
// focus, and Escape returns focus to the opener; a late route render leaves an open sheet alone.
test("the palette is reachable by keyboard and closes on Escape", async ({ page }) => {
  await page.goto("/");
  await settle(page);
  const palette = page.getByRole("button", { name: "Palette" });
  // #1539. `press` resolves and focuses the live node at action time: the shell rebuilds the map
  // while the world settles, and focus-then-global-press can address a detached button (the same
  // flake the keyboard spec hardened against).
  await palette.press("Enter");
  const dialog = page.getByRole("dialog", { name: "Palette" });
  await expect(dialog).toBeVisible();
  // openPalette focuses the query box after the list is drawn; the auto-retrying matcher waits
  // for that focus instead of one raw evaluate that can run before the re-render lands.
  await expect(dialog.getByRole("searchbox", { name: "Search" })).toBeFocused();
  await page.keyboard.press("Escape");
  await expect(dialog).toHaveCount(0);
  await expect(palette).toBeFocused();
});

test("at 390 px there is no horizontal scroll and the controls meet 44 px", async ({ page }) => {
  await page.setViewportSize({ width: 390, height: 844 });
  await stubBoards(page);
  await page.goto("/boards");
  await expect(page.getByRole("heading", { name: "Boards", level: 1 })).toBeVisible();
  const overflow = await page.evaluate(
    () => document.documentElement.scrollWidth - window.innerWidth,
  );
  expect(overflow, "horizontal overflow in px").toBeLessThanOrEqual(1);

  // The palette is a control surface too: open it so its rows are measured with the rest.
  await page.getByRole("button", { name: "Palette" }).click();
  await expect(page.getByRole("dialog", { name: "Palette" })).toBeVisible();

  const controls = await page.evaluate(() =>
    [...document.querySelectorAll("button, a.button, .palette-row")]
      .filter((node) => (node as HTMLElement).offsetParent !== null)
      .map((node) => ({
        label: (node.textContent ?? "").trim().slice(0, 24),
        height: Math.round((node as HTMLElement).getBoundingClientRect().height),
      })),
  );
  test.info().annotations.push({
    type: "a11y.controls",
    description: JSON.stringify(controls),
  });
  expect(controls.length).toBeGreaterThan(0);
  const under = controls.filter((control) => control.height < 44);
  expect(under, `controls under 44 px: ${JSON.stringify(under)}`).toEqual([]);
});

test("at 200 % zoom there is no horizontal scroll", async ({ page }) => {
  // Browser zoom halves the CSS viewport: a 390 px device at 200 % lays out at 195 CSS px.
  // `document.documentElement.style.zoom = "2"` scales the paint without changing the layout
  // viewport, which is the protocol walk-a11y.md rejected on 2026-11-28 (#1024).
  await page.setViewportSize({ width: 195, height: 422 });
  await stubBoards(page);
  await page.goto("/boards");
  await expect(page.getByRole("heading", { name: "Boards", level: 1 })).toBeVisible();
  const result = await page.evaluate(() => {
    const width = window.innerWidth;
    const offenders = [...document.querySelectorAll("body *")]
      .map((node) => {
        const box = (node as HTMLElement).getBoundingClientRect();
        const classes = (node.getAttribute("class") ?? "").slice(0, 48);
        return {
          tag: node.tagName.toLowerCase(),
          cls: classes,
          right: Math.round(box.right),
          width: Math.round(box.width),
        };
      })
      .filter((row) => row.right > width)
      .sort((a, b) => b.right - a.right)
      .slice(0, 8);
    return { overflow: document.documentElement.scrollWidth - width, offenders };
  });
  expect(
    result.overflow,
    `horizontal overflow at 200 % zoom (195 CSS px): ${JSON.stringify(result.offenders)}`,
  ).toBeLessThanOrEqual(1);
});

test("ink on paper meets WCAG 2.2 AA", async ({ page }) => {
  await page.goto("/boards");
  await expect(page.getByRole("heading", { name: "Boards", level: 1 })).toBeVisible();
  const ratios = await page.evaluate(() => {
    function parse(value: string): number[] {
      const match = value.match(/rgba?\(([^)]+)\)/);
      if (!match) return [0, 0, 0, 1];
      const parts = match[1]!.split(",").map((part) => Number.parseFloat(part.trim()));
      return [parts[0] ?? 0, parts[1] ?? 0, parts[2] ?? 0, parts[3] ?? 1];
    }
    function channel(value: number): number {
      const c = value / 255;
      return c <= 0.03928 ? c / 12.92 : Math.pow((c + 0.055) / 1.055, 2.4);
    }
    function luminance(rgb: number[]): number {
      return 0.2126 * channel(rgb[0]!) + 0.7152 * channel(rgb[1]!) + 0.0722 * channel(rgb[2]!);
    }
    function background(node: HTMLElement | null): number[] {
      let current = node;
      while (current) {
        const value = parse(getComputedStyle(current).backgroundColor);
        if (value[3] > 0) return value;
        current = current.parentElement;
      }
      return [255, 255, 255, 1];
    }
    function ratio(node: HTMLElement | null): number {
      if (!node) return 0;
      const foreground = parse(getComputedStyle(node).color);
      const back = background(node);
      const a = luminance(foreground);
      const b = luminance(back);
      const light = Math.max(a, b);
      const dark = Math.min(a, b);
      return (light + 0.05) / (dark + 0.05);
    }
    const heading = document.querySelector("#screen h1") as HTMLElement | null;
    const body = document.querySelector("#screen p") as HTMLElement | null;
    const button = document.querySelector(".destination-actions .button") as HTMLElement | null;
    return { heading: ratio(heading), body: ratio(body), button: ratio(button) };
  });
  test.info().annotations.push({
    type: "a11y.contrast",
    description: JSON.stringify(ratios),
  });
  // 4.5:1 for body text; 3:1 for large text (the h1) and for a control's label at its size.
  expect(ratios.body).toBeGreaterThanOrEqual(4.5);
  expect(ratios.heading).toBeGreaterThanOrEqual(3);
  expect(ratios.button).toBeGreaterThanOrEqual(4.5);
});
