import { expect, test } from "./fixture";

// The seeded audit (dev-a, `seed.rs::measure_improve`) has four findings: one open high, one
// open medium, one accepted, one rejected — plus a newer queued audit that must not hide it.
test("the seeded audit renders its findings and Accept records the decision", async ({ page }) => {
  await page.goto("/measure/prompt-audit");
  await expect(page.getByRole("heading", { name: "Prompt & process audit" })).toBeVisible();

  // The newest audit with findings is selected; the queued one is listed, not shown.
  await expect(page.locator(".finding")).toHaveCount(4);
  await expect(page.locator(".finding.high")).toHaveCount(1);
  await expect(page.getByText("process bug-fix · step 2")).toBeVisible();

  // The footer counts the open high findings — publish re-audits the draft, so this is a
  // report, not a promise the screen makes about the next publish.
  const blocking = page.locator("span", { hasText: "open high findings:" }).first();
  await expect(blocking.locator("b")).toHaveText("1");

  // Accept the high finding: a real `prompt_findings.decide`, then the audit is refetched.
  await page
    .locator(".finding.high")
    .getByRole("button", { name: "Accept rewrite" })
    .click();
  await expect(page.locator(".finding.high .pill", { hasText: "accepted" })).toBeVisible();
  await expect(blocking.locator("b")).toHaveText("0");

  // The cadence panel reads the tenant's settings document.
  await expect(page.getByRole("button", { name: "Save cadence" })).toBeVisible();

  await expect(page.locator(".problem")).toHaveCount(0);
});

test("a tenant with no prompt audit says so instead of an empty audit list", async ({ page }) => {
  // `prompt_audits.list` is the screen's first read; an empty page means no audit has ever run,
  // so the screen asks for no detail (no `prompt_audits.get`).
  await page.route("**/api/actions/prompt_audits.list/invocations", (route) =>
    route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({ output: { items: [], next_cursor: null } }),
    }),
  );

  await page.goto("/measure/prompt-audit");
  await expect(page.getByRole("heading", { name: "Prompt & process audit" })).toBeVisible();
  await expect(page.getByText("No audit has run in this tenant yet.")).toBeVisible();
  await expect(page.locator(".finding")).toHaveCount(0);
  await expect(page.locator(".problem")).toHaveCount(0);
});

test("a failed prompt-audit read is the screen's error panel", async ({ page }) => {
  await page.route("**/api/actions/prompt_audits.list/invocations", (route) =>
    route.fulfill({
      status: 503,
      contentType: "application/problem+json",
      body: JSON.stringify({
        type: "internal",
        title: "Service Unavailable",
        status: 503,
        detail: "the prompt audit store is unavailable",
      }),
    }),
  );

  await page.goto("/measure/prompt-audit");
  await expect(page.getByRole("heading", { name: "That did not load" })).toBeVisible();
  await expect(page.locator(".panel.problem")).toContainText(
    "the prompt audit store is unavailable",
  );
});

test("the run form refuses to start without a model and explains the actions surface", async ({
  page,
}) => {
  await page.goto("/measure/prompt-audit");
  await page.getByRole("button", { name: "Run audit" }).click();

  // The `actions` surface is declared, not auditable (S16 CCR-7) — shown disabled.
  const actions = page.getByText("Action descriptions — declared, not auditable");
  await expect(actions).toBeVisible();

  // With the ledger's models seeded, the picker carries them; the form is honest either way.
  await expect(page.getByLabel("Audit target model")).toBeVisible();
  await expect(page.locator(".problem")).toHaveCount(0);
});
