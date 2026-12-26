import { execFileSync } from "node:child_process";

import { expect, test } from "./fixture";
import { repoRoot } from "./helpers";

// T18-1 P1/P2 + #1441 P1: the studio shell. The nav groups (including the Strategy & growth
// group added by the Merqi C3 console screens), the permitted destinations, the design pack's
// frame (sidebar / top bar / statusbar), the theme switch and the mobile off-canvas navigation.
// The shell is the one DOM the migration changes wholesale.

// @verify=1441-P1.1 — the signed-in shell is the pack's (with the frame test below): the nav
// groups, brand + tenant switch in the sidebar, breadcrumb + search in the top bar, a statusbar,
// and every destination today's sidebar announces is still a reachable link.
test("the shell shows the nav groups and the permitted destinations", async ({ page }) => {
  await page.goto("/");
  await expect(page.getByRole("heading", { name: "Today" })).toBeVisible();
  const groups = page.locator(".sidebar .nav-label");
  await expect(groups).toHaveText([
    "Portfolio & plan",
    "Organisation",
    "Procedures & authoring",
    "Govern & design",
    "Knowledge & memory",
    "Measure & improve",
    "Operations",
    "Research",
    "Strategy & growth",
  ]);
  // The destinations whose reads the tenant can make are links.
  await expect(page.getByRole("link", { name: "Portfolio" })).toBeVisible();
  await expect(page.getByRole("link", { name: "Programme" })).toBeVisible();
  // A gated destination (super-admin only) is not announced to this tenant admin.
  await expect(page.getByRole("link", { name: "Platform" })).toHaveCount(0);
});

// #2095 UI.13 — every T18 destination is reachable from the shell's own nav, not only by URL.
// The link's href is the assertion: a destination that exists as a route but is missing from the
// sidebar is unreachable for a signed-in member. Reachability is at least one link: the nav
// deliberately lists Organisation, Procedures, Authoring and Improve in two groups, and the
// sidebar renders after the manifest resolves, so the first visible link is the assertion.
test("@verify=UI.13 every T18 destination is reachable from the shell", async ({ page }) => {
  await page.goto("/");
  const destinations = [
    "/organisation",
    "/procedures",
    "/authoring",
    "/improve",
    "/portfolio",
    "/programme",
    "/meetings",
  ];
  for (const href of destinations) {
    await expect(
      page.locator(`.sidebar a[href="${href}"]`).first(),
      `${href} is in the shell nav`,
    ).toBeVisible();
  }
});

test("the shell carries the design pack's frame", async ({ page }) => {
  await page.goto("/");

  // The brand lives in the sidebar, not the top bar (studio.html's shell).
  const brand = page.locator(".sidebar .brand");
  await expect(brand).toBeVisible();
  await expect(brand.locator(".brand-word")).toHaveText("Conveyor");

  // The tenant switch is the sidebar's, still named for assistive tech.
  const tenant = page.locator(".sidebar").getByLabel("Active tenant");
  await expect(tenant).toBeVisible();

  // The top bar is a breadcrumb + actions; the page is the pack's `.page` inside `main`.
  await expect(page.locator(".topbar .breadcrumb")).toBeVisible();
  // The palette control's accessible name is the one main's action-sheet spec matches (/^Search/).
  await expect(page.locator(".topbar").getByRole("button", { name: "Search screens, objects and actions" })).toBeVisible();
  await expect(page.locator("main.content > .page[data-ds='studio']")).toBeVisible();
  await expect(page.locator("footer.statusbar")).toBeVisible();
});

// @verify=1441-P1.2 — the top-bar switch writes data-theme on html and the choice survives a
// reload (localStorage), while the sidebar keeps its dark nav tokens in both themes.
test("the theme switch flips the root attribute and survives a reload", async ({ page }) => {
  await page.goto("/");
  const root = page.locator("html");
  const before = (await root.getAttribute("data-theme")) ?? "light";
  const after = before === "dark" ? "light" : "dark";

  await page.getByRole("button", { name: "Switch color theme" }).click();
  await expect(root).toHaveAttribute("data-theme", after);

  await page.reload();
  await expect(root).toHaveAttribute("data-theme", after);
});

// @verify=1441-P1.3 — at 390px the sidebar is fully off-canvas, the menu button opens it with a
// .nav-scrim, and activating the scrim closes it again.
test("at 390px the sidebar is off-canvas and the menu button opens it", async ({ page }) => {
  await page.setViewportSize({ width: 390, height: 844 });
  await page.goto("/");

  const sidebar = page.locator(".sidebar");
  const box = async () => (await sidebar.boundingBox())!;
  // Fully translated off the left edge: nothing of it is on screen.
  expect((await box()).x + (await box()).width).toBeLessThanOrEqual(0);

  await page.getByRole("button", { name: "Toggle navigation" }).click();
  await expect.poll(async () => (await box()).x).toBe(0);
  await expect(page.locator(".nav-scrim")).toBeVisible();

  // The open sidebar covers the left 230px; click the scrim beyond it.
  await page.locator(".nav-scrim").click({ position: { x: 330, y: 420 } });
  await expect.poll(async () => (await box()).x + (await box()).width).toBeLessThanOrEqual(0);
});

test("at 1280px the sidebar is the design pack's 214px rail", async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto("/");
  const box = await page.locator(".sidebar").boundingBox();
  expect(box).not.toBeNull();
  expect(Math.round(box!.width)).toBe(214);
});

// SPEC_V2 §6.9 / §10.5.1 — the shell has three regions: left nav, canvas in the middle and the
// persistent chat rail on the right at desktop width.
test("at 1280px the chat rail is persistent beside the canvas", async ({ page }) => {
  await page.setViewportSize({ width: 1280, height: 900 });
  await page.goto("/");
  await expect(page.locator(".sidebar")).toBeVisible();
  const rail = page.getByTestId("chat-rail");
  await expect(rail).toBeVisible();
  const railBox = await rail.boundingBox();
  expect(railBox).not.toBeNull();
  expect(Math.round(railBox!.width)).toBe(380);
  const mainBox = await page.locator("#main").boundingBox();
  expect(mainBox).not.toBeNull();
  // The canvas sits to the left of the rail and to the right of the 214px nav.
  expect(mainBox!.x).toBeGreaterThanOrEqual(214);
  expect(mainBox!.x + mainBox!.width).toBeLessThanOrEqual(railBox!.x + 1);
  await expect(page.getByTestId("chat-rail-toggle")).not.toBeVisible();
});

// SPEC_V2 §6.9 / §10.5.6 — below 1100px the rail is a toggleable drawer; at 390px it opens
// from the toggle and closes again, with no horizontal page scroll.
test("at 390px the chat rail is a drawer opened by its toggle", async ({ page }) => {
  await page.setViewportSize({ width: 390, height: 844 });
  await page.goto("/");
  const rail = page.getByTestId("chat-rail");
  await expect(rail).not.toBeVisible();

  const toggle = page.getByTestId("chat-rail-toggle");
  await expect(toggle).toBeVisible();
  await toggle.click();
  await expect(rail).toBeVisible();
  const box = await rail.boundingBox();
  expect(box).not.toBeNull();
  expect(box!.x).toBeGreaterThanOrEqual(0);
  expect(box!.x + box!.width).toBeLessThanOrEqual(390 + 1);

  await page.getByTestId("chat-rail-close").click();
  await expect(rail).not.toBeVisible();

  const overflow = await page.evaluate(
    () => document.documentElement.scrollWidth - document.documentElement.clientWidth,
  );
  expect(overflow).toBeLessThanOrEqual(0);
});

test("a signed-out V2 route gets the sign-in gate", async ({ browser, baseURL }) => {
  const context = await browser.newContext({
    baseURL,
    storageState: { cookies: [], origins: [] },
  });
  const page = await context.newPage();
  await page.goto("/portfolio");
  await expect(page.getByRole("heading", { name: "Sign in" })).toBeVisible();
  await context.close();
});

test("the last gated V2 destination now renders its real screen", async ({ page }) => {
  // /organisation became the real screen in T18-2 and /tools in T18-4; /knowledge was the last
  // honest gate (T8 · T15) until T18-5 replaced it with the knowledge-design workbench. No V2
  // destination renders a "not yet live" gate now.
  await page.goto("/knowledge");
  await expect(page.locator('[data-testid="knowledge-design"]')).toBeVisible();
  for (const path of ["/design/adm", "/architecture", "/knowledge/sources", "/knowledge/memory", "/measure"]) {
    await page.goto(path);
    await expect(page.getByText("Not yet live")).toHaveCount(0);
  }
});

// #1441 P1.4 / P2.1: the two generated artefacts are checkable facts, not hand-copied files.
// Both probes shell the unit's own scripts from the repository root; a non-zero exit throws.

// @verify=1441-P1.4 — the route table still parses: build-v2-coverage.py --check re-derives the
// record from app.rs and exits 0 only when the committed bytes are identical.
test("the route table still parses", () => {
  const out = execFileSync("python3", ["scripts/build-v2-coverage.py", "--check"], {
    cwd: repoRoot(),
    encoding: "utf8",
  });
  expect(out).toContain("both outputs are current");
});

// @verify=1441-P2.1 @verify=RESTYLE.4 — the component pack is derived, not hand-copied: build-studio-css.py --check
// re-derives apps/web/public/studio.css from docs/design/studio.css and exits 0 on identical bytes.
test("the component pack is derived from the design source", () => {
  const out = execFileSync("python3", ["scripts/build-studio-css.py", "--check"], {
    cwd: repoRoot(),
    encoding: "utf8",
  });
  expect(out).toContain("studio.css is up to date");
});

// @verify=1441-P2.2 — an unported screen keeps the legacy panel rule (10px --radius, --rule
// border, --surface background); the migrated page takes the pack's [data-ds="studio"] .panel
// (8px radius, --line border, --panel background). The computed style is the proof, not the file.
test.describe("the legacy and studio panel rules stay separate", () => {
  test.use({ colorScheme: "light" });

  test("an unported screen keeps the legacy panel rule", async ({ page }) => {
    await page.goto("/evals");
    // The create form's panel, so a licence/problem panel can never stand in for it.
    await expect(page.getByRole("heading", { name: "Evals" })).toBeVisible();
    await expect(page.locator(".problem")).toHaveCount(0);
    const panel = page.locator(".panel", { hasText: "New eval" });
    await expect(panel).toBeVisible();
    const style = await panel.evaluate((el) => {
      const computed = getComputedStyle(el);
      return {
        radius: computed.borderTopLeftRadius,
        border: computed.borderTopColor,
        background: computed.backgroundColor,
        surface: computed.getPropertyValue("--surface").trim(),
        studio: el.closest('[data-ds="studio"]') !== null,
      };
    });
    expect(style.studio).toBe(false);
    expect(style.radius).toBe("10px"); // legacy --radius
    expect(style.border).toBe("rgb(215, 223, 223)"); // legacy --rule #d7dfdf
    expect(style.background).toBe("rgb(255, 255, 255)"); // legacy --surface #ffffff
    expect(style.surface).toBe("#ffffff");
  });

  test("the migrated page takes the studio panel rule", async ({ page }) => {
    await page.goto("/");
    const panel = page.locator('.page[data-ds="studio"] .panel').first();
    await expect(panel).toBeVisible();
    const style = await panel.evaluate((el) => {
      const computed = getComputedStyle(el);
      return {
        radius: computed.borderTopLeftRadius,
        border: computed.borderTopColor,
        background: computed.backgroundColor,
        panel: computed.getPropertyValue("--panel").trim(),
        studio: el.closest('[data-ds="studio"]') !== null,
      };
    });
    expect(style.studio).toBe(true);
    expect(style.radius).toBe("8px"); // the pack's .panel, not the legacy 10px --radius
    expect(style.border).toBe("rgb(217, 212, 197)"); // the pack's --line #D9D4C5
    expect(style.background).toBe("rgb(251, 249, 243)"); // the pack's --panel #FBF9F3
    expect(style.panel).toBe("#FBF9F3");
  });
});

// @verify=1441-P2.3 — the measured truth: the SHELL renders in IBM Plex (sidebar, top bar and the
// migrated page root under [data-ds="studio"]); body keeps the legacy system stack, which is what
// leaves an unported screen's layout unchanged. Both font sheets' woff2 files are served 200.
test("the shell's computed type is IBM Plex and body keeps the legacy stack", async ({ page }) => {
  await page.goto("/");
  // The shell and Today mount after hydration; computed style is read only once they are there.
  await expect(page.locator(".sidebar")).toBeVisible();
  await expect(page.locator('.page[data-ds="studio"]')).toBeVisible();
  const fonts = await page.evaluate(async () => {
    await document.fonts.ready;
    const family = (selector: string) => {
      const el = document.querySelector(selector);
      return el ? getComputedStyle(el).fontFamily : "";
    };
    return {
      sidebar: family(".sidebar"),
      topbar: family(".topbar"),
      page: family('[data-ds="studio"]'),
      body: family("body"),
    };
  });
  for (const part of ["sidebar", "topbar", "page"] as const) {
    expect(fonts[part], `${part}'s computed font-family`).toContain("IBM Plex Sans");
  }
  expect(fonts.body).not.toContain("IBM Plex");
  expect(fonts.body).toContain("-apple-system"); // the legacy --sans list, unchanged

  // Each woff2 the two font sheets request is served by this origin as font/woff2.
  for (const sheet of ["/assets/plex-sans.css", "/assets/plex-mono.css"]) {
    const response = await page.request.get(sheet);
    expect(response.status(), sheet).toBe(200);
    const urls = [...(await response.text()).matchAll(/url\(([^)]+)\)/g)].map((match) => match[1]);
    expect(urls.length, `${sheet} requests at least one woff2`).toBeGreaterThan(0);
    for (const url of urls) {
      const font = await page.request.get(new URL(url, new URL(sheet, page.url())).toString());
      expect(font.status(), `${sheet} -> ${url}`).toBe(200);
      expect(font.headers()["content-type"], url).toContain("font/woff2");
    }
  }
});

// @verify=delivery-console-1 — the nav groups carry each destination once, and the two
// consolidated destinations (Projects, Outputs) are real links (SPEC_V2 §10.5.1's order).
test("no destination appears twice in the sidebar, and Projects and Outputs are linked", async ({
  page,
}) => {
  await page.goto("/");
  const sidebar = page.locator(".sidebar");
  const hrefs = await sidebar
    .locator("a[href]")
    .evaluateAll((elements) => elements.map((element) => element.getAttribute("href")));
  const duplicates = hrefs.filter((href, index) => hrefs.indexOf(href) !== index);
  expect(duplicates, `duplicated hrefs: ${duplicates.join(", ")}`).toEqual([]);
  await expect(sidebar.getByRole("link", { name: "Outputs", exact: true })).toHaveAttribute(
    "href",
    "/outputs",
  );
  await expect(sidebar.getByRole("link", { name: "Projects", exact: true })).toHaveAttribute(
    "href",
    "/projects",
  );
});

// #2669 — the building directory (GEMBA-WALK-SPEC §4.1) and the conditional Gemba Walk link.

test("@verify=U2.1 every destination has exactly one home room in the building directory", async ({
  page,
}) => {
  await page.goto("/");
  await page.getByTestId("map-open").click();
  await page.getByTestId("destination-map-building").click();
  const building = page.getByTestId("building-directory");
  await expect(building).toBeVisible();
  // Only the room rows count as home-room anchors; the home-room banner above the floors
  // links to the same destination a second time and is not itself a room.
  const hrefs = await building
    .locator("li a[href]")
    .evaluateAll((els) => els.map((el) => el.getAttribute("href") ?? ""));
  expect(hrefs.length).toBe(new Set(hrefs).size);
  const sidebar = await page
    .locator("#sidebar nav a[href]")
    .evaluateAll((els) => els.map((el) => el.getAttribute("href") ?? ""));
  expect([...new Set(hrefs)].sort()).toEqual([...new Set(sidebar)].sort());
  // The home room is resolved from the caller's role (default role customer).
  await expect(page.getByTestId("home-room")).toContainText("role");
});

test("@verify=U2.2 a room with no route is named not yet live, and a routed room opens its destination", async ({
  page,
}) => {
  await page.goto("/");
  await page.getByTestId("map-open").click();
  await page.getByTestId("destination-map-building").click();
  const building = page.getByTestId("building-directory");
  const s2 = page.getByTestId("floor-S2");
  await expect(s2).not.toContainText("not yet live");
  await expect(s2.locator('a[href="/strategy/business-model-canvas"]')).toBeVisible();
  await expect(s2.locator('a[href="/strategy/operating-model"]')).toBeVisible();
  await expect(s2.locator('a[href="/strategy/go-to-market"]')).toBeVisible();
  await expect(s2.locator('a[href="/sales"]')).toBeVisible();
  await expect(s2.locator('a[href="/marketing"]')).toBeVisible();
  await expect(page.getByTestId("floor-B2")).toContainText("not yet live");
  const plan = building.locator('a[href="/plan"]');
  await expect(plan).toBeVisible();
  await plan.click();
  await expect(page).toHaveURL(/\/plan/);
});

test("@verify=U2.3 the Gemba Walk link appears only when the server names the game host", async ({
  page,
}) => {
  await page.goto("/");
  await expect(page.getByTestId("game-link")).toHaveCount(0);
  await page.route(/\/config\.json$/, (route) =>
    route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({
        issuer: "",
        client_id: "conveyor-web",
        dev_auth: true,
        game_url: "https://game.example/",
      }),
    }),
  );
  await page.reload();
  const link = page.getByTestId("game-link");
  await expect(link).toBeVisible();
  await expect(link).toHaveAttribute("href", "https://game.example/");
});
