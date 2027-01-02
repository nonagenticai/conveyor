import { expect, test } from "@playwright/test";

// Memory: the plan gate, a recall's hot rows and digest hits, the empty state and a read failure.
// The three memory writes (#4776): write, end a validity, rebuild the digest.
// The lesson family is propose/review/promote; there is no list read to assert.

test.describe.configure({ mode: "serial" });

const CARD = "00000000-0000-4000-8000-000000003001";
const HOT = { id: "00000000-0000-4000-8000-000000003002", card_id: CARD, kind: "fact", source: "agent", body: "the requisition must be signed before the order" };
const COLD = { id: "00000000-0000-4000-8000-000000003003", source: "digest", text: "a signed requisition precedes every order" };

function json(route: any, body: unknown) {
  return route.fulfill({ status: 200, contentType: "application/json", body: JSON.stringify({ output: body }) });
}

test("without memory.recall the screen is the plan gate naming it", async ({ page }) => {
  await page.route(/\/api\/actions$/, async (route) => {
    const response = await route.fetch();
    const body = await response.json();
    body.actions = (body.actions ?? []).filter((entry: any) => entry.name !== "memory.recall");
    await route.fulfill({ response, body: JSON.stringify(body) });
  });
  await page.goto("/knowledge/memory");
  await expect(page.getByRole("heading", { name: "Memory is planned" })).toBeVisible();
  await expect(page.getByText(/memory\.recall is not in this role's manifest/)).toBeVisible();
});

test("a recall renders the hot rows and the digest hits", async ({ page }) => {
  await page.route("**/api/actions/memory.recall/invocations", (route: any) =>
    json(route, { card_id: CARD, hot: [HOT], cold: [COLD], degraded: false, warnings: [] }),
  );
  await page.goto("/knowledge/memory");
  await expect(page.getByRole("heading", { name: "Memory", level: 1 })).toBeVisible();
  await page.getByLabel("Work package").fill(CARD);
  await page.getByRole("button", { name: "Recall" }).click();
  await expect(page.getByTestId("memory-hot")).toContainText("the requisition must be signed");
  await expect(page.getByTestId("memory-cold")).toContainText("a signed requisition precedes every order");
});

test("a recall with no row is the empty state", async ({ page }) => {
  await page.route("**/api/actions/memory.recall/invocations", (route: any) =>
    json(route, { card_id: CARD, hot: [], cold: [], degraded: false, warnings: [] }),
  );
  await page.goto("/knowledge/memory");
  await page.getByLabel("Work package").fill(CARD);
  await page.getByRole("button", { name: "Recall" }).click();
  await expect(page.getByText("No memory row for this work package yet.")).toBeVisible();
});

test("a read failure is the problem panel", async ({ page }) => {
  await page.route("**/api/actions/memory.recall/invocations", (route: any) =>
    route.fulfill({
      status: 500,
      contentType: "application/problem+json",
      body: JSON.stringify({ title: "Internal Server Error", status: 500, detail: "the memory read failed" }),
    }),
  );
  await page.goto("/knowledge/memory");
  await page.getByLabel("Work package").fill(CARD);
  await page.getByRole("button", { name: "Recall" }).click();
  await expect(page.locator(".problem")).toContainText("the memory read failed");
});

const WRITES = ["memory.remember", "memory.record_expire", "memory.digest_rebuild"];

/** Mock one action and keep the input of every call the walk makes to it. */
async function capture(page: any, action: string, answer: (route: any) => unknown) {
  const sent: any[] = [];
  await page.route(`**/api/actions/${action}/invocations`, (route: any) => {
    sent.push(route.request().postDataJSON().input);
    return answer(route);
  });
  return sent;
}

async function openRecalled(page: any) {
  const recalls = await capture(page, "memory.recall", (route) =>
    json(route, { card_id: CARD, hot: [HOT], cold: [], degraded: false, warnings: [] }),
  );
  await page.goto("/knowledge/memory");
  await page.getByLabel("Work package").fill(CARD);
  await page.getByRole("button", { name: "Recall" }).click();
  await expect(page.getByTestId("memory-hot")).toBeVisible();
  return recalls;
}

const PREVIEW = {
  card_id: CARD,
  dry_run: true,
  changed: true,
  written: false,
  rows_offered: 1,
  rows_kept: 1,
  truncated: false,
  content_hash: null,
  digest_id: null,
};

test("@verify=WMEM.1.1 a person writes a memory for the chosen work package", async ({ page }) => {
  const sent = await capture(page, "memory.remember", (route) => json(route, { id: HOT.id }));
  const recalls = await openRecalled(page);
  await page.getByRole("button", { name: "Write a memory" }).click();
  const sheet = page.getByRole("dialog", { name: "Write a memory" });
  await expect(sheet.locator('input[name="card_id"]')).toHaveValue(CARD);
  await sheet.locator('input[name="body"]').fill("the order needs two signatures");
  await sheet.getByRole("button", { name: "Submit" }).click();
  await expect(sheet).toBeHidden();
  expect(sent).toEqual([{ card_id: CARD, body: "the order needs two signatures" }]);
  expect(recalls).toHaveLength(2);
});

test("@verify=WMEM.1.2 a person ends the validity of a memory in the list", async ({ page }) => {
  const sent = await capture(page, "memory.record_expire", (route) => json(route, { id: HOT.id }));
  const recalls = await openRecalled(page);
  await page.getByTestId("memory-hot").getByRole("button", { name: "End validity" }).click();
  const sheet = page.getByRole("dialog", { name: "End validity" });
  await expect(sheet.locator('input[name="record_id"]')).toHaveValue(HOT.id);
  await sheet.locator('input[name="valid_until"]').fill("2099-01-01T00:00:00Z");
  await sheet.locator('input[name="reason"]').fill("the rule was replaced");
  await sheet.getByRole("button", { name: "Submit" }).click();
  await expect(sheet).toBeHidden();
  expect(sent).toEqual([
    { record_id: HOT.id, valid_until: "2099-01-01T00:00:00Z", reason: "the rule was replaced" },
  ]);
  expect(recalls).toHaveLength(2);
});

test("@verify=WMEM.1.3 a refused expiry stays on the form", async ({ page }) => {
  const sent = await capture(page, "memory.record_expire", (route) =>
    route.fulfill({
      status: 422,
      contentType: "application/problem+json",
      body: JSON.stringify({ title: "Unprocessable", status: 422, detail: "reason must not be blank" }),
    }),
  );
  const recalls = await openRecalled(page);
  await page.getByTestId("memory-hot").getByRole("button", { name: "End validity" }).click();
  const sheet = page.getByRole("dialog", { name: "End validity" });
  await sheet.locator('input[name="valid_until"]').fill("2099-01-01T00:00:00Z");
  await sheet.locator('input[name="reason"]').fill(" ");
  await sheet.getByRole("button", { name: "Submit" }).click();
  await expect(sheet.locator(".form-error")).toContainText("reason must not be blank");
  await expect(sheet).toBeVisible();
  expect(sent).toHaveLength(1);
  expect(recalls).toHaveLength(1);
});

test("@verify=WMEM.1.4 a rebuild starts as a preview", async ({ page }) => {
  const sent = await capture(page, "memory.digest_rebuild", (route) => json(route, PREVIEW));
  await openRecalled(page);
  await page.getByRole("button", { name: "Rebuild the digest" }).click();
  const sheet = page.getByRole("dialog", { name: "Rebuild the digest" });
  await expect(sheet.locator('input[name="dry_run"]')).toBeChecked();
  await sheet.getByRole("button", { name: "Submit" }).click();
  await expect(
    page.getByText("Preview: the digest would change. Nothing was written."),
  ).toBeVisible();
  expect(sent).toHaveLength(1);
  expect(sent[0]).toMatchObject({ card_id: CARD, dry_run: true });
  expect(sent[0].confirm).not.toBe(true);
});

test("@verify=WMEM.1.5 a rebuild writes only after confirmation", async ({ page }) => {
  const sent = await capture(page, "memory.digest_rebuild", (route) =>
    json(route, { ...PREVIEW, dry_run: false, written: true }),
  );
  await openRecalled(page);
  await page.getByRole("button", { name: "Rebuild the digest" }).click();
  const sheet = page.getByRole("dialog", { name: "Rebuild the digest" });
  await sheet.locator('input[name="dry_run"]').uncheck();
  await sheet.locator('input[name="confirm"]').check();
  await sheet.getByRole("button", { name: "Submit" }).click();
  await expect(page.getByText("The digest was rebuilt and written.")).toBeVisible();
  expect(sent).toEqual([{ card_id: CARD, dry_run: false, confirm: true }]);
});

test("@verify=WMEM.1.6 an action outside the manifest is not offered", async ({ page }) => {
  await page.route(/\/api\/actions$/, async (route) => {
    const response = await route.fetch();
    const body = await response.json();
    body.actions = (body.actions ?? []).filter((entry: any) => !WRITES.includes(entry.name));
    await route.fulfill({ response, body: JSON.stringify(body) });
  });
  await openRecalled(page);
  for (const name of ["Write a memory", "Rebuild the digest", "End validity"]) {
    await expect(page.getByRole("button", { name })).toHaveCount(0);
  }
});
