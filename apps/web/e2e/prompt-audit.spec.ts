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

test("Apply on an accepted recipe finding retries a stale conflict after confirmation", async ({
  page,
}) => {
  const auditId = "0195f4b1-0000-7000-8000-0000000000a1";
  const findingId = "0195f4b1-0000-7000-8000-0000000000b1";
  const appliedPromptId = "0195f4b1-0000-7000-8000-0000000000c1";
  const now = new Date().toISOString();
  const audit = {
    id: auditId,
    scope: { surfaces: ["recipe"], process_ids: [], prompt_refs: [] },
    target_model: "tier-medium",
    prompt_ref: "prompt_audit@1",
    status: "succeeded",
    finding_count: 1,
    error: null,
    requested_by: null,
    created_at: now,
    updated_at: now,
  };
  let applied = false;
  const finding = () => ({
    id: findingId,
    audit_id: auditId,
    location: "recipe agent@1 · section 1",
    evidence: "Think step by step.",
    pattern: "1a",
    why_obsolete: "The text restates a completion instruction.",
    confidence: "high",
    action: "rewrite",
    replacement: "Answer concisely.",
    prompt_key: "agent",
    prompt_version: 1,
    section_position: 1,
    section_sha256: "a".repeat(64),
    status: applied ? "applied" : "accepted",
    decided_by: null,
    decided_at: now,
    applied_by: applied ? "0195f4b1-0000-7000-8000-0000000000d1" : null,
    applied_at: applied ? now : null,
    applied_prompt_id: applied ? appliedPromptId : null,
    created_at: now,
  });

  await page.route("**/api/actions/prompt_audits.list/invocations", (route) =>
    route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({ output: { items: [audit], next_cursor: null } }),
    }),
  );
  await page.route("**/api/actions/prompt_audits.get/invocations", (route) =>
    route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({ output: { audit, findings: [finding()] } }),
    }),
  );
  const applyBodies: unknown[] = [];
  await page.route("**/api/actions/prompt_findings.apply/invocations", async (route) => {
    const body = route.request().postDataJSON() as { input?: Record<string, unknown> };
    applyBodies.push(body);
    if (body.input?.allow_stale !== true) {
      await route.fulfill({
        status: 409,
        contentType: "application/problem+json",
        body: JSON.stringify({
          type: "prompt_finding.stale",
          title: "Conflict",
          status: 409,
          detail: "section 1 of agent@1 changed since version 1",
        }),
      });
      return;
    }
    applied = true;
    await route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({ output: finding() }),
    });
  });

  await page.goto("/measure/prompt-audit");
  await expect(page.getByRole("heading", { name: "Prompt & process audit" })).toBeVisible();
  const card = page.locator(".finding").first();
  await expect(card).toContainText("recipe agent@1 · section 1");
  await expect(card.getByRole("button", { name: "Apply to recipe" })).toBeVisible();

  const dialogs: string[] = [];
  page.once("dialog", (dialog) => {
    dialogs.push(dialog.message());
    void dialog.accept();
  });
  await card.getByRole("button", { name: "Apply to recipe" }).click();

  await expect.poll(() => applyBodies.length).toBe(2);
  expect(applyBodies).toEqual([
    { input: { finding_id: findingId } },
    { input: { finding_id: findingId, allow_stale: true } },
  ]);
  expect(dialogs).toHaveLength(1);
  expect(dialogs[0]).toContain("changed since version 1");
  const appliedCard = page.locator(".finding").first();
  await expect(appliedCard.locator(".pill", { hasText: "applied" })).toBeVisible();
  await expect(appliedCard.getByText(`draft ${appliedPromptId}`)).toBeVisible();
  // The success notice is owned above the resource, so it survives the refetch the apply
  // triggered.
  await expect(page.locator(".callout[role='status']")).toContainText(
    `finding applied to draft ${appliedPromptId}.`,
  );
  await expect(page.locator(".problem")).toHaveCount(0);
});
