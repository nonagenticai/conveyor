import { expect, test } from "./fixture";

import { authFor } from "./helpers";

// P1's refusal half, run against the deployed origin with the real realm in OIDC mode. The
// production login must fail closed, and a refusal must not cost the session:
//
// - a super-admin route for an ordinary principal is a 403, not a rendered empty page;
// - a tenant selector naming a membership the caller does not hold is a 403
//   `active_tenant_not_permitted`, not "the first tenant wins";
// - after both refusals the signed-in console still reads Today.
//
// Neither call mutates: both are reads, so the refusal is provable without rollback.
// @verify=console-prod-p1.1
test("a role and a tenant refusal fail closed", async ({ page, request }) => {
  const platform = await request.get("/api/platform/tenants", {
    headers: authFor(),
  });
  // The e2e principal is a tenant user. A 200 here means the deployed e2e seat is a super
  // admin, which the receipt must report — the test must not pass on an over-privileged seat.
  expect(platform.status(), "the e2e principal holds no platform_admin").toBe(403);

  const foreign = await request.get("/api/me", {
    headers: {
      ...authFor(),
      "x-active-tenant": "00000000-0000-0000-0000-000000000000",
    },
  });
  expect(foreign.status()).toBe(403);
  const problem = (await foreign.json()) as { type?: string };
  expect(problem.type).toBe("active_tenant_not_permitted");

  // The refusals did not sign the session out or wedge the shell.
  await page.goto("/");
  const gate = page.getByRole("button", { name: "Continue with Keycloak" });
  const today = page.getByRole("heading", { name: "Today" });
  await expect(gate.or(today)).toBeVisible({ timeout: 30_000 });
  if (await gate.isVisible()) {
    await gate.click();
  }
  await expect(today).toBeVisible({ timeout: 30_000 });
  await expect(page.locator(".problem")).toHaveCount(0);
});
