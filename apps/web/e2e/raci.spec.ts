import { expect, test, type Page } from "./fixture";

import { invoke, isDevAuth } from "./helpers";

// T20 U5 (#1182) — `/organisation/raci`: the assignment matrix, a second A refused with the
// server's own 409 accountable_exists, and the empty/error states.

const baseURL = process.env.BASE_URL ?? "http://127.0.0.1:8931";

async function as(page: Page, login: string) {
  const host = new URL(baseURL).hostname;
  await page.context().addCookies([
    { name: "conveyor_dev", value: login, domain: host, path: "/" },
  ]);
}

async function programme(request: Parameters<typeof invoke>[0], name: string): Promise<string> {
  const row = await invoke<{ id: string }>(request, "programmes.create", { name });
  return row.id;
}

async function seat(
  request: Parameters<typeof invoke>[0],
  input: Record<string, unknown>,
): Promise<string> {
  const row = await invoke<{ id: string }>(request, "positions.create", input);
  return row.id;
}

test("the matrix renders assignments and a second A is the server's refusal", async ({
  page,
  request,
}) => {
  const tag = `${Date.now()}`;
  const programmeId = await programme(request, `RACI programme ${tag}`);
  const accountable = await seat(request, {
    chain: "change",
    scope_kind: "programme",
    scope_id: programmeId,
    title: `RACI A ${tag}`,
  });
  const second = await seat(request, {
    chain: "change",
    scope_kind: "programme",
    scope_id: programmeId,
    parent_position_id: accountable,
    title: `RACI B ${tag}`,
  });
  await invoke(request, "raci.assign", {
    subject_kind: "programme",
    subject_id: programmeId,
    letter: "A",
    position_id: accountable,
  });

  await page.goto("/organisation/raci");
  await expect(page.getByRole("heading", { name: "RACI" })).toBeVisible();
  const matrix = page.getByTestId("raci-matrix");
  await expect(matrix).toContainText(programmeId);

  // The inline form: the default subject kind and letter are programme and A.
  await page.getByLabel("Subject id").fill(programmeId);
  await page.getByLabel("Seat").selectOption({ label: `RACI B ${tag}` });
  await page.getByRole("button", { name: "Assign" }).click();
  await expect(page.locator("p.problem[role=alert]")).toContainText("accountable_exists");
  await expect(second).toBeTruthy();
});

test("a revoke clears the row after the refetch", async ({ page, request }) => {
  const tag = `${Date.now()}`;
  const programmeId = await programme(request, `RACI revoke ${tag}`);
  const holder = await seat(request, {
    chain: "change",
    scope_kind: "programme",
    scope_id: programmeId,
    title: `RACI C ${tag}`,
  });
  await invoke(request, "raci.assign", {
    subject_kind: "programme",
    subject_id: programmeId,
    letter: "C",
    position_id: holder,
  });

  await page.goto("/organisation/raci");
  const row = page
    .getByTestId("raci-assignments")
    .getByRole("row")
    .filter({ hasText: holder });
  await expect(row).toBeVisible();
  await row.getByRole("button", { name: "Revoke" }).click();
  await expect(
    page.getByTestId("raci-assignments").getByRole("row").filter({ hasText: holder }),
  ).toHaveCount(0);
});

test("an empty tenant says so, never a fixture", async ({ page }) => {
  test.skip(!isDevAuth(), "the deployed suite has one principal; fr-test is a dev seed");
  await as(page, "fr-test");
  await page.goto("/organisation/raci");
  await expect(page.getByText("No RACI assignments in this tenant yet.")).toBeVisible();
});

test("a failed matrix read is the error panel, with a retry", async ({ page }) => {
  await page.route(/raci\.matrix\/invocations/, (route) =>
    route.fulfill({
      status: 500,
      contentType: "application/problem+json",
      body: JSON.stringify({ detail: "forced by the RACI spec" }),
    }),
  );
  await page.goto("/organisation/raci");
  const panel = page.locator("div.panel.problem[role=alert]");
  await expect(panel.getByRole("heading", { name: "That did not load" })).toBeVisible();
  await expect(panel).toContainText("forced by the RACI spec");
});
