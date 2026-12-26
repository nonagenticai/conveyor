import { expect, test } from "./fixture";

// @verify=shell-status.5 — the destination map. It is an overlay over the same table the sidebar
// renders, so it adds no route: opening it leaves the location untouched, and the census/walk
// parity instrument is exactly what it was. A destination whose read action the manifest lacks is
// shown as unavailable, never hidden.

const GROUPS = [
  "Portfolio & plan",
  "Organisation",
  "Procedures & authoring",
  "Govern & design",
  "Knowledge & memory",
  "Measure & improve",
  "Operations",
  "Research",
  "Strategy & growth",
];

test("the map marks the current destination and keeps each group's first destination one click away", async ({
  page,
}) => {
  await page.goto("/boards");
  const before = page.url();

  await page.getByTestId("map-open").click();
  const map = page.getByTestId("destination-map");
  await expect(map).toBeVisible();

  await expect(map.locator(".nav-label")).toHaveText(GROUPS);

  // The route the shell is on is marked, and the marking is the map's own state.
  await expect(map.locator('[data-current="true"]')).toContainText("Board");

  // Every group's first destination is a link.
  const groups = map.locator(".map-group");
  await expect(groups).toHaveCount(GROUPS.length);
  for (let index = 0; index < GROUPS.length; index += 1) {
    const first = groups.nth(index).locator("li a").first();
    await expect(first).toBeVisible();
    expect(await first.getAttribute("href")).toBeTruthy();
  }

  // No route was added: the overlay is state, not a path.
  expect(page.url()).toBe(before);

  // One click navigates and closes the overlay.
  await groups.nth(4).locator("li a").first().click();
  await expect(page).toHaveURL(/\/search$/);
  await expect(map).toHaveCount(0);
});

test("a destination whose read action is missing is shown as unavailable, not hidden", async ({
  page,
  context,
}) => {
  await context.route("**/api/actions", async (route) => {
    const response = await route.fetch();
    const body = (await response.json()) as { actions: { name: string }[] };
    body.actions = body.actions.filter((action) => action.name !== "models.list");
    await route.fulfill({ response, json: body });
  });

  await page.goto("/");
  await page.getByTestId("map-open").click();
  const map = page.getByTestId("destination-map");
  await expect(map).toBeVisible();

  const unavailable = map.getByTestId("map-unavailable");
  await expect(unavailable.filter({ hasText: "Architecture" }).first()).toBeVisible();
  await expect(
    unavailable.filter({ hasText: "System architecture" }).first(),
  ).toBeVisible();

  // The sidebar omits what the manifest denies; the map is the inventory of it. Whole-name
  // matches: "Architecture capability" is gated by a different action and stays.
  const sidebar = page.locator(".sidebar");
  await expect(
    sidebar.getByRole("link", { name: "Architecture", exact: true }),
  ).toHaveCount(0);
  await expect(
    sidebar.getByRole("link", { name: "System architecture", exact: true }),
  ).toHaveCount(0);
  await expect(
    sidebar.getByRole("link", { name: "Architecture capability", exact: true }),
  ).toBeVisible();
});
