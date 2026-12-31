import { expect, test, type Page } from "./fixture";

import { getJson, invoke } from "./helpers";

// #2737 — the console shell carries the same two HUD surfaces as the walk: the notifications
// inbox (`notifications.list`, the caller's own delivery rows) and a role view preset chosen
// from the tenant's configured roles (`positions.list` / `departments.list`). A role is a view
// preset, never a privilege: assuming one changes the view only and the manifest still gates
// every control.

const baseURL = process.env.BASE_URL ?? "http://127.0.0.1:8931";

/** Swap the dev cookie. The file's storage state is alice. */
async function as(page: Page, login: string) {
  const host = new URL(baseURL).hostname;
  await page.context().addCookies([
    { name: "conveyor_dev", value: login, domain: host, path: "/" },
  ]);
}

let sequence = 0;
function unique(prefix: string): string {
  sequence += 1;
  return `${prefix} ${Date.now()}-${sequence}`;
}

// @verify=SHELL1.1
test("@verify=SHELL1.1 @verify=LEADRET.12 the inbox renders notifications and the role preset never grants authority", async ({
  page,
  context,
  request,
}) => {
  const roleTitle = unique("Shell role");

  // Given notifications for the principal and a configured role: one real delivery addressed to
  // the signed-in principal, and one configured role (a vacant seat) in the tenant's catalogue.
  const me = await getJson<{ principal: { id: string } }>(request, "/api/me");
  const programme = await invoke<{ id: string }>(request, "programmes.create", {
    name: unique("Shell programme"),
  });
  await invoke<{ id: string }>(request, "positions.create", {
    chain: "change",
    scope_kind: "programme",
    scope_id: programme.id,
    title: roleTitle,
  });
  const notification = unique("shell inbox notification");
  const sent = await invoke<{ message_id: string; delivery_ids: string[] }>(
    request,
    "messages.send",
    {
      recipients: [me.principal.id],
      channel_kind: "web",
      body: notification,
    },
  );
  expect(sent.delivery_ids).toHaveLength(1);
  const deliveryId = sent.delivery_ids[0];

  await as(page, "alice");
  await page.goto("/");
  await expect(page.getByRole("heading", { name: "Today" })).toBeVisible();

  // The authority role the shell reports from /api/me, before any view preset.
  const authority = page.locator("footer.statusbar > span").first();
  const authorityBefore = await authority.innerText();
  expect(authorityBefore).toContain("role:");

  // When the operator assumes a role preset chosen from the tenant's configured roles.
  const preset = page.getByTestId("role-preset");
  await expect(preset).toBeVisible();
  await expect(preset.locator("option", { hasText: roleTitle })).toHaveCount(1);
  await preset.selectOption({ label: roleTitle });

  // The preset changes only the view: the indicator, the root attribute and the per-viewer
  // preference show the role, while the authority role is unchanged and the manifest's gates
  // still decide every control (the super-admin-only destination stays absent).
  await expect(page.getByTestId("assumed-role")).toContainText(roleTitle);
  await expect(page.locator("html")).toHaveAttribute("data-view-role", roleTitle);
  await expect
    .poll(() => page.evaluate(() => window.localStorage.getItem("conveyor.view_role")))
    .toBe(roleTitle);
  await expect(authority).toHaveText(authorityBefore);
  await expect(page.locator('.sidebar a[href="/platform"]')).toHaveCount(0);
  await expect(page.locator('.sidebar a[href="/approvals"]')).toHaveCount(1);

  // When the operator opens the inbox, notifications.list rows render.
  await page.getByTestId("inbox-open").click();
  const panel = page.getByTestId("inbox-panel");
  await expect(panel).toBeVisible();
  const row = panel.locator(`[data-testid="inbox-row"][data-id="${deliveryId}"]`);
  await expect(row).toBeVisible();
  await expect(row).toHaveAttribute("data-channel", "web");
  // LEADRET.12: the inbox shows what a notice says, not only that one arrived.
  await expect(row.getByTestId("inbox-body")).toHaveText(notification);
  await expect(row).toHaveAttribute("data-state", /pending|sent|delivered/);
  await expect(page.getByTestId("assumed-role")).toContainText(roleTitle);

  // The manifest still gates every control, the new inbox included: remove notifications.list
  // from the served manifest and reload; the control disappears while the view preset persists.
  await context.route(/\/api\/actions$/, async (route) => {
    if (route.request().method() !== "GET") {
      await route.continue();
      return;
    }
    const response = await route.fetch();
    const manifest = await response.json();
    manifest.actions = (manifest.actions ?? []).filter(
      (entry: { name?: string }) => entry.name !== "notifications.list",
    );
    await route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify(manifest),
    });
  });
  await page.reload();
  await expect(page.getByRole("heading", { name: "Today" })).toBeVisible();
  await expect(page.getByTestId("inbox-open")).toHaveCount(0);
  await expect(page.getByTestId("assumed-role")).toContainText(roleTitle);
  await expect(page.locator('.sidebar a[href="/platform"]')).toHaveCount(0);
});
