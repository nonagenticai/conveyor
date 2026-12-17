import { expect, test } from "./fixture";

import { confirmWithWaiver, recordGateRequests } from "./helpers";

// #2377 U2: the autonomy console's Modes screen reads the tenant's domains, capabilities,
// programmes and derived dial state through existing actions. An empty tenant names the
// absence; the screen never renders a static fixture.

test("the modes destination renders the derived dial read", async ({ page }) => {
  await page.goto("/modes");
  await expect(page.getByRole("heading", { name: "Modes", exact: true })).toBeVisible();

  const domains = page.getByTestId("modes-domains");
  const capabilities = page.getByTestId("modes-capabilities");
  await expect(domains).toBeVisible();
  await expect(capabilities).toBeVisible();
  await expect(page.locator(".problem")).toHaveCount(0);
});

test("setting an autonomy ceiling opens the typed-evidence dialog and carries the waiver", async ({
  page,
}) => {
  const reason = "e2e: the autonomy ceiling is the gate subject";
  const gates = recordGateRequests(page);
  await page.goto("/modes");
  await expect(page.getByRole("heading", { name: "Modes", exact: true })).toBeVisible();
  await expect(page.getByTestId("modes-capabilities-table")).toBeVisible();
  const enabled = page.locator('button[data-testid^="set-"]:not([disabled])').first();
  test.skip((await enabled.count()) === 0, "every capability is prohibited on this tenant");
  await enabled.click();
  const dialog = page.getByTestId("evidence-dialog");
  await expect(dialog).toBeVisible();
  await expect(dialog.getByTestId("evidence-picker")).toBeVisible();
  await confirmWithWaiver(page, reason);

  await expect.poll(() => gates.length).toBeGreaterThan(0);
  const request = gates[gates.length - 1].input;
  expect(request.gate).toBe("authority.autonomy_set");
  expect(request.action).toBe("authority.autonomy_set");
  expect(request.evidence_waiver_reason).toBe(reason);
  expect(request.input).toMatchObject({ ceiling: expect.any(String) });
});
