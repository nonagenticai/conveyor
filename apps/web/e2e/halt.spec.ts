import { expect, test } from "./fixture";

import { confirmWithWaiver, recordGateRequests } from "./helpers";

// #2377 U2: the Halt screen exposes the one authority.halt_set control and its audit history.

test("the halt destination renders one control and its history", async ({ page }) => {
  await page.goto("/halt");
  await expect(page.getByRole("heading", { name: "Halt", exact: true })).toBeVisible();

  await expect(page.getByTestId("halt-control")).toBeVisible();
  await expect(page.getByTestId("halt-history")).toBeVisible();
  await expect(page.locator(".problem")).toHaveCount(0);
});

test("the halt control opens the typed-evidence dialog and carries the waiver", async ({
  page,
}) => {
  const reason = "e2e: the tenant halt is the gate subject";
  const gates = recordGateRequests(page);
  await page.goto("/halt");
  await expect(page.getByRole("heading", { name: "Halt", exact: true })).toBeVisible();
  const toggle = page.getByTestId("halt-toggle");
  test.skip((await toggle.count()) === 0, "authority.halt_set is not granted to this role");
  await expect(toggle).toBeVisible();
  await page.getByLabel("Halt reason").fill("e2e halt gate");
  await toggle.click();
  const dialog = page.getByTestId("evidence-dialog");
  await expect(dialog).toBeVisible();
  await expect(dialog.getByTestId("evidence-picker")).toBeVisible();
  await confirmWithWaiver(page, reason);

  await expect.poll(() => gates.length).toBeGreaterThan(0);
  const request = gates[gates.length - 1].input;
  expect(request.gate).toBe("authority.halt_set");
  expect(request.action).toBe("authority.halt_set");
  expect(request.input).toMatchObject({ reason: "e2e halt gate" });
  expect(request.evidence_waiver_reason).toBe(reason);
  await expect(page.locator(".notice")).toContainText("Waiting for approval");
});
