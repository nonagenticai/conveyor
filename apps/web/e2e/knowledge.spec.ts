import { expect, test, type APIRequestContext } from "./fixture";

import { authFor, createBoardCard, invoke } from "./helpers";

// #566 T18-5 (W5) — Knowledge design, sources & retrieval, and the memory/lesson workbench. The
// fixtures go through the real actions; the refusals are the server's own codes, shown verbatim.

let sequence = 0;
function unique(prefix: string): string {
  sequence += 1;
  return `${prefix} ${Date.now()}-${sequence}`;
}

type JobRow = { id: string; key: string; title: string };

async function position(
  request: APIRequestContext,
  title: string,
  industryId: string,
  departmentId: string,
  modelRef: string,
): Promise<JobRow> {
  return invoke<JobRow>(request, "job_catalogue.create", {
    job_key: `e2e_knowledge_${Date.now()}_${sequence}`.slice(0, 60),
    industry_id: industryId,
    family: "engineering",
    title,
    definition: {
      charter: "The knowledge-design fixture position.",
      model_ref: modelRef,
      knowledge: "base → software → delivery",
      memory: "work-package hot + one digest",
      executor_kind: "internal_agent",
    },
    departments: [{ department_id: departmentId, ordinal: 1, is_primary: true }],
  });
}

test("knowledge design shows the effective configuration and the department conflict", async ({
  page,
  request,
}) => {
  const industry = await invoke<{ id: string }>(request, "industries.create", {
    key: `e2e_knowledge_industry_${Date.now()}`,
    name: unique("e2e knowledge industry"),
  });
  const department = await invoke<{ id: string; name: string }>(request, "departments.create", {
    name: unique("e2e knowledge department"),
    industry_id: industry.id,
    ordinal: 1,
    is_primary: true,
  });
  const small = await position(
    request,
    unique("e2e knowledge small"),
    industry.id,
    department.id,
    "tier-small",
  );
  const large = await position(
    request,
    unique("e2e knowledge large"),
    industry.id,
    department.id,
    "tier-large",
  );

  await page.goto("/knowledge");
  await page
    .locator('label.filter:has-text("Position") select')
    .selectOption({ label: `${small.key} · ${small.title}` });

  await expect(page.locator('[data-testid="knowledge-effective"]')).toContainText("tier-small");
  await expect(page.locator('[data-testid="knowledge-departments"]')).toContainText(department.name);
  const conflicts = page.locator('[data-testid="knowledge-conflicts"]');
  await expect(conflicts).toContainText(large.title);
  await expect(conflicts).toContainText("model_ref");
});

test("@verify=SRC.1 sources & retrieval asks the packs and shows the server's refusal", async ({
  page,
  request,
}) => {
  await page.goto("/knowledge/sources");
  await expect(page.locator('[data-testid="sources-retrieval"]')).toBeVisible();
  // The source catalogue is the real authoring.assets read; an empty tenant says what creates one.
  await expect(page.locator('[data-testid="sources-catalogue"]')).toBeVisible();

  // conveyor#1967: each option names the capability by its own fields — `capabilities.list`
  // returns code/label, and the screen read key/name until this unit, so every option read "— · —".
  const listed = await invoke<{ items: { id: string; code: string; label: string }[] }>(
    request,
    "capabilities.list",
    { limit: 100 },
  );
  // The tenant is seeded: an empty list would make the loop below vacuous.
  expect(listed.items.length).toBeGreaterThan(0);
  const select = page.locator('label.field:has-text("Capability") select');
  await expect(select).toBeVisible();
  for (const row of listed.items) {
    await expect(select.locator(`option[value="${row.id}"]`)).toHaveText(
      `${row.code} · ${row.label}`,
    );
  }
  // The exact placeholder the old key/name read produced — not any em-dash in a label.
  await expect(select.locator('option:text-is("— · —")')).toHaveCount(0);

  // An empty capability is refused by the server's input validation, and the screen shows it.
  await page.getByRole("button", { name: "Ask the packs" }).click();
  await expect(page.locator(".problem[role=alert]")).toContainText(/invalid|capability|uuid|input/i);
});

test("memory recalls a work package and refuses a lesson with one evidence ref", async ({
  page,
  request,
}) => {
  const fixture = await createBoardCard(request, unique("e2e memory card"));

  await page.goto("/knowledge/memory");
  await expect(page.locator('[data-testid="memory-workbench"]')).toBeVisible();
  await page.locator('label.field:has-text("Card id") input').fill(fixture.card.id);
  await page.getByRole("button", { name: "Recall" }).click();
  await expect(page.locator('[data-testid="memory-counts"]')).toContainText("0 hot row");

  // One evidence reference is the server's `422 lesson_evidence_insufficient`, never a stored
  // lesson: the notice carries the refusal and the lifecycle table stays absent.
  await page.locator('label.field:has-text("Statement") input').fill(unique("e2e one-ref lesson"));
  await page.locator('label.field:has-text("Evidence 1") input').fill(fixture.card.id);
  await page.getByRole("button", { name: "Propose" }).click();
  await expect(page.locator('[data-testid="memory-notice"]')).toContainText("Refused");
});

// conveyor#2736 — the knowledge workbench carries the source inspector (the seven-state chain
// and passages) and the memory record lifecycle (Current / History / Derivation, successor and
// exclusion reason). The record read model (`sources.list`, `memory.records_list`,
// `memory.record_get`) and the curation actions are on this branch; the test still injects the
// manifest entries and the read responses at the network seam so the screen's rendering is the
// subject, with the exact output shapes those actions serve.
test("@verify=KN1.1 the source inspector and memory lifecycle views render their records", async ({
  page,
}) => {
  const originalId = "00000000-0000-4000-8000-000000002736";
  const successorId = "00000000-0000-4000-8000-000000002737";
  const cardId = "00000000-0000-4000-8000-000000002738";
  const source = {
    id: "00000000-0000-4000-8000-000000002739",
    key: "e2e-source-2736",
    title: "Delivery handbook",
    kind: "document",
    origin: { url: "https://example.test/handbook" },
    licence: "internal",
    verifier: "A. Reviewer",
    next_review_at: "2027-01-15T00:00:00Z",
    extraction_state: "extracted",
    extraction_error: null,
    passages: [
      {
        id: "00000000-0000-4000-8000-000000002740",
        ordinal: 0,
        locator: "p.42 §3.2",
        content: "A rollback restores the previous release pin.",
        extract_state: "extracted",
        review_state: "reviewed",
        enabled: true,
      },
    ],
    chain: {
      imported: true,
      extracted: true,
      reviewed: true,
      published: true,
      eligible: true,
      retrieved: true,
      included: false,
    },
  };
  const record = {
    id: originalId,
    record_kind: "work_package_memory",
    taxonomy: "claim",
    status: "superseded",
    body: "Original claim text",
    origin: { card_id: cardId },
    validity: {
      recorded_at: "2026-12-15T08:00:00Z",
      valid_from: "2026-12-15T08:00:00Z",
      valid_until: null,
    },
    supersession: { supersedes_id: null, superseded_by: successorId },
    exclusion: {
      id: "00000000-0000-4000-8000-000000002741",
      reason: "superseded by a corrected work-package claim",
      excluded_at: "2026-12-15T09:00:00Z",
    },
    card_id: cardId,
    created_at: "2026-12-15T08:00:00Z",
    source: "agent",
  };
  const successor = {
    id: successorId,
    record_kind: "work_package_memory",
    taxonomy: "claim",
    status: "active",
    body: "Successor claim text",
    origin: { card_id: cardId },
    validity: {
      recorded_at: "2026-12-15T09:30:00Z",
      valid_from: "2026-12-15T09:30:00Z",
      valid_until: null,
    },
    supersession: {
      supersedes_id: originalId,
      supersedes_reason: "the corrected evidence changed the claim",
    },
    card_id: cardId,
    created_at: "2026-12-15T09:30:00Z",
    source: "agent",
  };

  await page.route(/\/api\/actions$/, async (route) => {
    const response = await route.fetch();
    const body = (await response.json()) as { actions?: { name: string }[] };
    body.actions ??= [];
    const present = new Set(body.actions.map((entry) => entry.name));
    for (const name of [
      "sources.list",
      "authoring.assets",
      "memory.records_list",
      "memory.record_get",
      "memory.record_supersede",
      "memory.record_exclude",
      "lessons.propose",
      "lessons.review",
      "lessons.promote",
    ]) {
      if (!present.has(name)) body.actions.push({ name });
    }
    await route.fulfill({ response, body: JSON.stringify(body) });
  });
  await page.route("**/api/actions/sources.list/invocations", (route) =>
    route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({ output: { items: [source], next_cursor: null } }),
    }),
  );
  await page.route("**/api/actions/authoring.assets/invocations", (route) =>
    route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({
        output: {
          items: [
            {
              id: "00000000-0000-4000-8000-000000002742",
              key: "e2e-asset-2736",
              kind: "document",
              status: "draft",
              intake_id: "00000000-0000-4000-8000-000000002743",
            },
          ],
          next_cursor: null,
        },
      }),
    }),
  );
  await page.route("**/api/actions/memory.records_list/invocations", (route) =>
    route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({ output: { items: [record], next_cursor: null } }),
    }),
  );
  await page.route("**/api/actions/memory.record_get/invocations", (route) =>
    route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({
        output: {
          record,
          successor,
          successors: [successor],
          exclusion_reason: "superseded by a corrected work-package claim",
          exclusion: record.exclusion,
        },
      }),
    }),
  );

  await page.goto("/knowledge/sources");
  await expect(page.locator('[data-testid="source-inspector"]')).toBeVisible();
  const chain = page.locator('[data-testid="source-chain"]');
  for (const state of [
    "imported",
    "extracted",
    "reviewed",
    "published",
    "eligible",
    "retrieved",
    "included",
  ]) {
    await expect(page.getByTestId(`source-chain-${state}`)).toBeVisible();
  }
  await expect(chain).toContainText("Imported");
  await expect(page.getByTestId("source-chain-imported")).toContainText("reached");
  await expect(page.getByTestId("source-chain-included")).toContainText("not reached");
  const passages = page.locator('[data-testid="source-passages"]');
  await expect(passages).toContainText("p.42 §3.2");
  await expect(passages).toContainText("A rollback restores the previous release pin.");
  await expect(passages).toContainText("reviewed");
  await expect(passages).toContainText("enabled");
  // The authored asset row carries a muted note: no eval subject kind covers authored assets.
  const assetRow = page
    .locator('[data-testid="sources-catalogue"] tbody tr')
    .filter({ hasText: "e2e-asset-2736" });
  await expect(assetRow).toBeVisible();
  await expect(assetRow.getByTestId("source-asset-eval-none")).toBeVisible();
  await expect(
    page.locator('a[href^="/evals?subject=copilot"], a[href^="/evals?subject=completions"]'),
  ).toHaveCount(0);

  await page.goto("/knowledge/memory");
  await expect(page.locator('[data-testid="memory-record-lifecycle"]')).toBeVisible();
  await page.getByTestId("memory-record-row").first().getByRole("button", { name: "Inspect" }).click();
  await expect(page.locator('[data-testid="memory-record-inspector"]')).toBeVisible();
  await page.getByRole("tab", { name: "History" }).click();
  const history = page.locator('[data-testid="memory-record-history"]');
  await expect(history).toBeVisible();
  await expect(history).toContainText("Original claim text");
  await expect(history).toContainText("Successor claim text");
  await expect(history).toContainText("superseded by a corrected work-package claim");
  await expect(page.getByTestId("memory-record-successor")).toContainText("Successor claim text");
  await expect(page.getByTestId("memory-record-exclusion-reason")).toContainText(
    "superseded by a corrected work-package claim",
  );
});

test("memory workbench remembers, expires and rebuilds the digest (preview → confirm)", async ({
  page,
}) => {
  const recordId = "00000000-0000-4000-8000-00000000a001";
  const secondId = "00000000-0000-4000-8000-00000000a004";
  const cardId = "00000000-0000-4000-8000-00000000a002";
  const remembered = "00000000-0000-4000-8000-00000000a003";
  const record = {
    id: recordId,
    record_kind: "work_package_memory",
    taxonomy: "claim",
    status: "active",
    body: "The release pin is the binding's pin.",
    origin: { card_id: cardId },
    validity: {
      recorded_at: "2026-12-15T08:00:00Z",
      valid_from: "2026-12-15T08:00:00Z",
      valid_until: null,
    },
    supersession: { supersedes_id: null, superseded_by: null },
    exclusion: null,
    card_id: cardId,
    created_at: "2026-12-15T08:00:00Z",
    source: "human",
  };
  const secondRecord = {
    id: secondId,
    record_kind: "work_package_memory",
    taxonomy: "claim",
    status: "active",
    body: "A second claim for another record.",
    origin: { card_id: cardId },
    validity: {
      recorded_at: "2026-12-15T10:00:00Z",
      valid_from: "2026-12-15T10:00:00Z",
      valid_until: null,
    },
    supersession: { supersedes_id: null, superseded_by: null },
    exclusion: null,
    card_id: cardId,
    created_at: "2026-12-15T10:00:00Z",
    source: "human",
  };
  const rememberInputs: unknown[] = [];
  const expireInputs: unknown[] = [];
  const digestInputs: unknown[] = [];
  const excludeInputs: unknown[] = [];
  const supersedeInputs: unknown[] = [];
  let recordGetCalls = 0;
  const lessonReplyId = "00000000-0000-4000-8000-00000000a006";

  await page.route(/\/api\/actions$/, async (route) => {
    const response = await route.fetch();
    const body = (await response.json()) as { actions?: { name: string }[] };
    body.actions ??= [];
    const present = new Set(body.actions.map((entry) => entry.name));
    for (const name of [
      "memory.recall",
      "memory.remember",
      "memory.records_list",
      "memory.record_get",
      "memory.record_expire",
      "memory.record_exclude",
      "memory.record_supersede",
      "memory.digest_rebuild",
      "lessons.propose",
      "lessons.review",
      "lessons.promote",
    ]) {
      if (!present.has(name)) body.actions.push({ name });
    }
    await route.fulfill({ response, body: JSON.stringify(body) });
  });
  await page.route("**/api/actions/lessons.propose/invocations", (route) =>
    route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({
        output: {
          id: lessonReplyId,
          statement: "A lesson from the workbench",
          state: "proposed",
          independent_count: 2,
        },
      }),
    }),
  );
  await page.route("**/api/actions/memory.recall/invocations", (route) =>
    route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({
        output: {
          hot: [],
          cold: [],
          degraded: false,
          truncated: false,
          warnings: ["digest_stale: the card's digest does not match its active hot rows"],
        },
      }),
    }),
  );
  await page.route("**/api/actions/memory.records_list/invocations", (route) =>
    route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({ output: { items: [record, secondRecord], next_cursor: null } }),
    }),
  );
  await page.route("**/api/actions/memory.record_get/invocations", (route) => {
    recordGetCalls += 1;
    const input = (route.request().postDataJSON() as { input?: { record_id?: string } }).input;
    const selected = input?.record_id === secondId ? secondRecord : record;
    return route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({
        output: {
          record: selected,
          successor: null,
          successors: [],
          exclusion: null,
          exclusion_reason: null,
        },
      }),
    });
  });
  await page.route("**/api/actions/memory.record_exclude/invocations", (route) => {
    excludeInputs.push((route.request().postDataJSON() as { input?: unknown }).input);
    return route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({
        output: {
          id: "00000000-0000-4000-8000-00000000a005",
          record_kind: "work_package_memory",
          record_id: recordId,
          reason: "the claim is no longer current",
          excluded_at: "2026-12-15T10:30:00Z",
        },
      }),
    });
  });
  await page.route("**/api/actions/memory.record_supersede/invocations", (route) => {
    supersedeInputs.push((route.request().postDataJSON() as { input?: unknown }).input);
    return route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({ output: record }),
    });
  });
  await page.route("**/api/actions/memory.remember/invocations", (route) => {
    rememberInputs.push((route.request().postDataJSON() as { input?: unknown }).input);
    return route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({ output: { id: remembered } }),
    });
  });
  await page.route("**/api/actions/memory.record_expire/invocations", (route) => {
    expireInputs.push((route.request().postDataJSON() as { input?: unknown }).input);
    return route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({ output: record }),
    });
  });
  await page.route("**/api/actions/memory.digest_rebuild/invocations", (route) => {
    const input = (route.request().postDataJSON() as { input?: { dry_run?: boolean } }).input;
    digestInputs.push(input);
    const dryRun = input?.dry_run === true;
    return route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({
        output: {
          card_id: cardId,
          dry_run: dryRun,
          changed: true,
          written: !dryRun,
          rows_offered: 1,
          rows_kept: 1,
          truncated: false,
          content_hash: "abcdef1234567890abcdef",
          digest_id: dryRun
            ? "11111111-2222-4333-8444-555555555555"
            : "66666666-7777-4888-8999-aaaaaaaaaaaa",
        },
      }),
    });
  });

  await page.goto("/knowledge/memory");
  await expect(page.getByTestId("memory-workbench")).toBeVisible();

  // Recall renders the action's warnings list when the server emits one.
  await page.locator('label.field:has-text("Card id") input').fill(cardId);
  await page.getByRole("button", { name: "Recall" }).click();
  await expect(page.getByTestId("memory-warnings")).toContainText("digest_stale");

  // Remember writes one hot row; the notice names the id the server returned.
  const rememberPanel = page.getByTestId("memory-remember");
  await expect(rememberPanel).toBeVisible();
  await rememberPanel.locator('label.field:has-text("Remember card") input').fill(cardId);
  await rememberPanel
    .locator('label.field:has-text("Text") input')
    .fill("The rollback pin moved");
  await rememberPanel.getByRole("button", { name: "Remember", exact: true }).click();
  await expect(page.getByTestId("memory-remember-notice")).toContainText(
    `Memory row recorded · ${remembered}`,
  );
  expect(rememberInputs).toEqual([
    { card_id: cardId, body: "The rollback pin moved", kind: "fact", source: "human" },
  ]);

  // The record list opens the inspector through memory.record_get.
  const lifecycle = page.getByTestId("memory-record-lifecycle");
  await expect(lifecycle).toBeVisible();
  const listRow = lifecycle.getByTestId("memory-record-row").first();
  await expect(listRow).toContainText("The release pin is the binding's pin.");
  await listRow.getByRole("button", { name: "Inspect" }).click();
  const inspector = page.getByTestId("memory-record-inspector");
  await expect(inspector).toBeVisible();
  await expect(inspector).toContainText("The release pin is the binding's pin.");

  // Remembering a successor for the selected record refreshes the inspector detail.
  const recordGetCallsBeforeRemember = recordGetCalls;
  await rememberPanel
    .locator('label.field:has-text("Text") input')
    .fill("The release pin is the binding's pin, corrected.");
  await rememberPanel
    .locator('label.field:has-text("Supersedes id (optional)") input')
    .fill(recordId);
  await rememberPanel.getByRole("button", { name: "Remember", exact: true }).click();
  await expect
    .poll(() => recordGetCalls)
    .toBeGreaterThan(recordGetCallsBeforeRemember);

  // Set validity sends the record, the RFC 3339 bounds and the reason.
  await inspector
    .locator('label.field:has-text("Valid until") input')
    .fill("2026-12-31T00:00:00Z");
  await inspector
    .locator('label.field:has-text("Valid from") input')
    .fill("2026-12-16T00:00:00Z");
  await inspector
    .locator('label.field:has-text("Validity reason") input')
    .fill("the fact expires at year end");
  await inspector.getByRole("button", { name: "Set validity" }).click();
  await expect(page.getByTestId("memory-record-notice")).toContainText(
    "Validity window updated",
  );
  expect(expireInputs).toEqual([
    {
      record_id: recordId,
      valid_until: "2026-12-31T00:00:00Z",
      valid_from: "2026-12-16T00:00:00Z",
      reason: "the fact expires at year end",
    },
  ]);

  // Exclude and supersede send the exact lifecycle payloads.
  await inspector
    .locator('label.field:has-text("Exclusion reason") input')
    .fill("the claim is no longer current");
  await inspector.getByRole("button", { name: "Exclude from recall" }).click();
  await expect(page.getByTestId("memory-record-notice")).toContainText(
    "Excluded from recall",
  );
  expect(excludeInputs).toEqual([
    { record_id: recordId, reason: "the claim is no longer current" },
  ]);

  await inspector
    .locator('label.field:has-text("Successor body") input')
    .fill("The release pin is the successor's pin.");
  await inspector
    .locator('label.field:has-text("Supersession reason") input')
    .fill("the evidence changed");
  await inspector.getByRole("button", { name: "Add successor" }).click();
  await expect(page.getByTestId("memory-record-notice")).toContainText("Successor recorded");
  expect(supersedeInputs).toEqual([
    {
      record_id: recordId,
      body: "The release pin is the successor's pin.",
      reason: "the evidence changed",
    },
  ]);

  // Derivation rebuilds the digest: a dry-run preview unlocks the explicit confirm.
  await page.getByRole("tab", { name: "Derivation" }).click();
  await expect(page.getByTestId("memory-digest-rebuild")).toBeVisible();
  const preview = page.getByTestId("memory-digest-preview");
  const confirm = page.getByTestId("memory-digest-confirm");
  await expect(confirm).toBeDisabled();
  await preview.click();
  const digestNotice = page.getByTestId("memory-digest-notice");
  await expect(digestNotice).toContainText("Dry-run preview — nothing written");
  await expect(digestNotice).toContainText("changed true");
  await expect(digestNotice).toContainText("content hash abcdef123456");
  await expect(confirm).toBeEnabled();
  await confirm.click();
  await expect(digestNotice).toContainText("Digest rebuilt");
  await expect(digestNotice).toContainText("written true");
  await expect(digestNotice).toContainText("rows_offered 1");
  expect(digestInputs).toEqual([
    { card_id: cardId, dry_run: true, confirm: false },
    { card_id: cardId, dry_run: false, confirm: true },
  ]);

  // Choosing another record resets the view to Current and clears per-record form state.
  await page.getByRole("tab", { name: "History" }).click();
  await expect(page.getByTestId("memory-record-history")).toBeVisible();
  await inspector
    .locator('label.field:has-text("Exclusion reason") input')
    .fill("stale form state from the first record");
  await lifecycle
    .getByTestId("memory-record-row")
    .filter({ hasText: "A second claim for another record." })
    .getByRole("button", { name: "Inspect" })
    .click();
  await expect(inspector).toContainText("A second claim for another record.");
  await expect(page.getByTestId("memory-record-current")).toBeVisible();
  await expect(page.getByTestId("memory-record-history")).toHaveCount(0);
  await expect(page.getByTestId("memory-record-view-current")).toHaveAttribute(
    "aria-selected",
    "true",
  );
  await expect(
    inspector.locator('label.field:has-text("Exclusion reason") input'),
  ).toHaveValue("");

  // A lesson row offers no Evaluate link: no eval subject kind covers lessons yet.
  await page.locator('label.field:has-text("Statement") input').fill("A lesson from the workbench");
  await page.locator('label.field:has-text("Evidence 1") input').fill(cardId);
  await page.locator('label.field:has-text("Evidence 2") input').fill(secondId);
  await page.getByRole("button", { name: "Propose" }).click();
  await expect(page.getByTestId("memory-lesson")).toContainText("proposed");
  await expect(page.getByTestId("memory-lesson-eval-none")).toBeVisible();
  await expect(
    page.locator('a[href^="/evals?subject=copilot"], a[href^="/evals?subject=completions"]'),
  ).toHaveCount(0);
});

test("a truncated recall and digest rebuild render the truncation notices", async ({ page }) => {
  const recordId = "00000000-0000-4000-8000-00000000c001";
  const cardId = "00000000-0000-4000-8000-00000000c002";
  const record = {
    id: recordId,
    record_kind: "work_package_memory",
    taxonomy: "summary",
    status: "active",
    body: "The digest summarises the card's hot rows.",
    origin: { card_id: cardId },
    validity: {
      recorded_at: "2026-12-15T08:00:00Z",
      valid_from: "2026-12-15T08:00:00Z",
      valid_until: null,
    },
    supersession: { supersedes_id: null, superseded_by: null },
    exclusion: null,
    card_id: cardId,
    created_at: "2026-12-15T08:00:00Z",
    source: "system",
  };

  await page.route(/\/api\/actions$/, async (route) => {
    const response = await route.fetch();
    const body = (await response.json()) as { actions?: { name: string }[] };
    body.actions ??= [];
    const present = new Set(body.actions.map((entry) => entry.name));
    for (const name of [
      "memory.recall",
      "memory.records_list",
      "memory.record_get",
      "memory.digest_rebuild",
      "lessons.propose",
      "lessons.review",
      "lessons.promote",
    ]) {
      if (!present.has(name)) body.actions.push({ name });
    }
    await route.fulfill({ response, body: JSON.stringify(body) });
  });
  await page.route("**/api/actions/memory.recall/invocations", (route) =>
    route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({
        output: {
          hot: [{ id: recordId, kind: "fact", source: "human", body: "A recalled fact." }],
          cold: ["a cold hit from the shortened digest"],
          degraded: false,
          truncated: true,
          warnings: [],
        },
      }),
    }),
  );
  await page.route("**/api/actions/memory.records_list/invocations", (route) =>
    route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({ output: { items: [record], next_cursor: null } }),
    }),
  );
  await page.route("**/api/actions/memory.record_get/invocations", (route) =>
    route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({
        output: {
          record,
          successor: null,
          successors: [],
          exclusion: null,
          exclusion_reason: null,
        },
      }),
    }),
  );
  await page.route("**/api/actions/memory.digest_rebuild/invocations", (route) => {
    const input = (route.request().postDataJSON() as { input?: { dry_run?: boolean } }).input;
    const dryRun = input?.dry_run === true;
    return route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({
        output: {
          card_id: cardId,
          dry_run: dryRun,
          changed: true,
          written: !dryRun,
          rows_offered: 2,
          rows_kept: 1,
          truncated: true,
          content_hash: "abcdef1234567890abcdef",
          digest_id: "11111111-2222-4333-8444-555555555555",
        },
      }),
    });
  });

  await page.goto("/knowledge/memory");
  await expect(page.getByTestId("memory-workbench")).toBeVisible();
  await page.locator('label.field:has-text("Card id") input').fill(cardId);
  await page.getByRole("button", { name: "Recall" }).click();
  await expect(page.getByTestId("memory-counts")).toContainText("1 hot row(s) · 1 cold hit(s)");
  await expect(page.getByTestId("memory-counts")).toContainText("the digest was truncated");
  await expect(page.getByTestId("memory-truncated")).toBeVisible();
  await expect(page.getByTestId("memory-truncated")).toContainText(
    "shortened to fit its byte cap",
  );
  await expect(page.getByTestId("memory-recall")).toContainText("A recalled fact.");

  await page
    .getByTestId("memory-record-row")
    .first()
    .getByRole("button", { name: "Inspect" })
    .click();
  await expect(page.getByTestId("memory-record-inspector")).toBeVisible();
  await page.getByRole("tab", { name: "Derivation" }).click();
  await page.getByTestId("memory-digest-preview").click();
  const notice = page.getByTestId("memory-digest-notice");
  await expect(notice).toContainText("Dry-run preview — nothing written");
  await expect(page.getByTestId("memory-digest-summary")).toContainText("truncated true");
});

test("a derived digest record renders the digest gates instead of successor, exclude or expiry forms", async ({
  page,
}) => {
  const recordId = "00000000-0000-4000-8000-00000000d001";
  const cardId = "00000000-0000-4000-8000-00000000d002";
  const record = {
    id: recordId,
    record_kind: "work_package_memory",
    kind: "digest",
    taxonomy: "summary",
    status: "active",
    body: "work-package: 00000000-0000-4000-8000-00000000d002\n- [fact/human#row] A derived digest.",
    origin: { card_id: cardId },
    validity: {
      recorded_at: "2026-12-15T08:00:00Z",
      valid_from: "2026-12-15T08:00:00Z",
      valid_until: null,
    },
    supersession: { supersedes_id: null, superseded_by: null },
    exclusion: null,
    card_id: cardId,
    created_at: "2026-12-15T08:00:00Z",
    source: "system",
  };

  await page.route(/\/api\/actions$/, async (route) => {
    const response = await route.fetch();
    const body = (await response.json()) as { actions?: { name: string }[] };
    body.actions ??= [];
    const present = new Set(body.actions.map((entry) => entry.name));
    for (const name of [
      "memory.records_list",
      "memory.record_get",
      "memory.record_supersede",
      "memory.record_exclude",
      "memory.record_expire",
    ]) {
      if (!present.has(name)) body.actions.push({ name });
    }
    await route.fulfill({ response, body: JSON.stringify(body) });
  });
  await page.route("**/api/actions/memory.records_list/invocations", (route) =>
    route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({ output: { items: [record], next_cursor: null } }),
    }),
  );
  await page.route("**/api/actions/memory.record_get/invocations", (route) =>
    route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({
        output: {
          record,
          successor: null,
          successors: [],
          exclusion: null,
          exclusion_reason: null,
        },
      }),
    }),
  );

  await page.goto("/knowledge/memory");
  const lifecycle = page.getByTestId("memory-record-lifecycle");
  await expect(lifecycle).toBeVisible();
  await lifecycle
    .getByTestId("memory-record-row")
    .first()
    .getByRole("button", { name: "Inspect" })
    .click();
  const inspector = page.getByTestId("memory-record-inspector");
  await expect(inspector).toBeVisible();
  await expect(inspector).toContainText("A derived digest.");
  // All three curation actions are in the manifest, yet a digest is not superseded, excluded or
  // expired: the gates explain why and the successor, exclusion and expiry forms stay absent.
  await expect(inspector.getByTestId("memory-record-supersede-digest-gate")).toContainText(
    "cannot be superseded",
  );
  await expect(inspector.getByTestId("memory-record-exclude-digest-gate")).toContainText(
    "cannot be excluded",
  );
  await expect(inspector.getByTestId("memory-record-expire-digest-gate")).toContainText(
    "cannot be expired",
  );
  await expect(inspector.getByTestId("memory-record-supersede-gate")).toHaveCount(0);
  await expect(inspector.getByTestId("memory-record-exclude-gate")).toHaveCount(0);
  await expect(inspector.getByTestId("memory-record-expire-gate")).toHaveCount(0);
  await expect(inspector.locator('label.field:has-text("Successor body") input')).toHaveCount(0);
  await expect(inspector.locator('label.field:has-text("Exclusion reason") input')).toHaveCount(0);
  await expect(inspector.locator('label.field:has-text("Valid until") input')).toHaveCount(0);
  await expect(inspector.getByRole("button", { name: "Add successor" })).toHaveCount(0);
  await expect(inspector.getByRole("button", { name: "Exclude from recall" })).toHaveCount(0);
  await expect(inspector.getByRole("button", { name: "Set validity" })).toHaveCount(0);
});

test("a stale-success memory mutation still refreshes the list without touching the newly selected record", async ({
  page,
}) => {
  const recordAId = "00000000-0000-4000-8000-00000000b001";
  const recordBId = "00000000-0000-4000-8000-00000000b002";
  const cardId = "00000000-0000-4000-8000-00000000b003";
  const recordA = {
    id: recordAId,
    record_kind: "work_package_memory",
    taxonomy: "claim",
    status: "active",
    body: "First claim for record A.",
    origin: { card_id: cardId },
    validity: {
      recorded_at: "2026-12-15T08:00:00Z",
      valid_from: "2026-12-15T08:00:00Z",
      valid_until: null,
    },
    supersession: { supersedes_id: null, superseded_by: null },
    exclusion: null,
    card_id: cardId,
    created_at: "2026-12-15T08:00:00Z",
    source: "human",
  };
  const recordB = {
    id: recordBId,
    record_kind: "work_package_memory",
    taxonomy: "claim",
    status: "active",
    body: "Second claim for record B.",
    origin: { card_id: cardId },
    validity: {
      recorded_at: "2026-12-15T09:00:00Z",
      valid_from: "2026-12-15T09:00:00Z",
      valid_until: null,
    },
    supersession: { supersedes_id: null, superseded_by: null },
    exclusion: null,
    card_id: cardId,
    created_at: "2026-12-15T09:00:00Z",
    source: "human",
  };
  let recordAExcluded = false;
  let recordBSuperseded = false;
  let recordsListCalls = 0;
  let recordGetCalls = 0;
  let excludeArrivedResolve: () => void = () => {};
  const excludeArrived = new Promise<void>((resolve) => {
    excludeArrivedResolve = resolve;
  });
  let releaseExclude: () => void = () => {};
  const excludeReleased = new Promise<void>((resolve) => {
    releaseExclude = resolve;
  });
  let supersedeArrivedResolve: () => void = () => {};
  const supersedeArrived = new Promise<void>((resolve) => {
    supersedeArrivedResolve = resolve;
  });
  let releaseSupersede: () => void = () => {};
  const supersedeReleased = new Promise<void>((resolve) => {
    releaseSupersede = resolve;
  });

  await page.route(/\/api\/actions$/, async (route) => {
    const response = await route.fetch();
    const body = (await response.json()) as { actions?: { name: string }[] };
    body.actions ??= [];
    const present = new Set(body.actions.map((entry) => entry.name));
    for (const name of [
      "memory.records_list",
      "memory.record_get",
      "memory.record_exclude",
      "memory.record_supersede",
    ]) {
      if (!present.has(name)) body.actions.push({ name });
    }
    await route.fulfill({ response, body: JSON.stringify(body) });
  });
  await page.route("**/api/actions/memory.records_list/invocations", (route) => {
    recordsListCalls += 1;
    const first = recordAExcluded
      ? {
          ...recordA,
          status: "excluded",
          exclusion: {
            id: "00000000-0000-4000-8000-00000000b004",
            reason: "A is stale",
            excluded_at: "2026-12-15T10:30:00Z",
          },
        }
      : recordA;
    const second = recordBSuperseded
      ? {
          ...recordB,
          status: "superseded",
          supersession: {
            supersedes_id: null,
            superseded_by: "00000000-0000-4000-8000-00000000b005",
          },
        }
      : recordB;
    return route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({ output: { items: [first, second], next_cursor: null } }),
    });
  });
  await page.route("**/api/actions/memory.record_get/invocations", (route) => {
    recordGetCalls += 1;
    const input = (route.request().postDataJSON() as { input?: { record_id?: string } }).input;
    const selected = input?.record_id === recordBId ? recordB : recordA;
    return route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({
        output: {
          record: selected,
          successor: null,
          successors: [],
          exclusion: null,
          exclusion_reason: null,
        },
      }),
    });
  });
  await page.route("**/api/actions/memory.record_exclude/invocations", async (route) => {
    excludeArrivedResolve();
    await excludeReleased;
    recordAExcluded = true;
    return route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({
        output: {
          id: "00000000-0000-4000-8000-00000000b004",
          record_kind: "work_package_memory",
          record_id: recordAId,
          reason: "A is stale",
          excluded_at: "2026-12-15T10:30:00Z",
        },
      }),
    });
  });
  await page.route("**/api/actions/memory.record_supersede/invocations", async (route) => {
    supersedeArrivedResolve();
    await supersedeReleased;
    recordBSuperseded = true;
    return route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({ output: { ...recordB, status: "superseded" } }),
    });
  });

  await page.goto("/knowledge/memory");
  const lifecycle = page.getByTestId("memory-record-lifecycle");
  const rowA = lifecycle
    .getByTestId("memory-record-row")
    .filter({ hasText: "First claim for record A." });
  const rowB = lifecycle
    .getByTestId("memory-record-row")
    .filter({ hasText: "Second claim for record B." });
  await expect(rowA).toBeVisible();

  await rowA.getByRole("button", { name: "Inspect" }).click();
  const inspector = page.getByTestId("memory-record-inspector");
  await expect(inspector).toContainText("First claim for record A.");
  await inspector
    .locator('label.field:has-text("Exclusion reason") input')
    .fill("A is stale");
  const callsBefore = recordsListCalls;
  await inspector.getByRole("button", { name: "Exclude from recall" }).click();
  await excludeArrived;

  // Select record B while A's exclude response is still in flight.
  await rowB.getByRole("button", { name: "Inspect" }).click();
  await expect(inspector).toContainText("Second claim for record B.");
  const bReason = inspector.locator('label.field:has-text("Exclusion reason") input');
  await bReason.fill("B's own draft reason");
  const recordGetCallsBeforeStaleSuccess = recordGetCalls;
  releaseExclude();

  // The stale success refreshes the list to A's new state, but B's notice and form stay untouched,
  // and B's detail is not fetched again.
  await expect(rowA).toContainText("excluded");
  expect(recordsListCalls).toBeGreaterThan(callsBefore);
  expect(recordGetCalls).toBe(recordGetCallsBeforeStaleSuccess);
  await expect(inspector).toContainText("Second claim for record B.");
  await expect(page.getByTestId("memory-record-notice")).toHaveCount(0);
  await expect(bReason).toHaveValue("B's own draft reason");

  // A stale supersede success on B likewise refreshes the list without touching A's notice or
  // successor draft.
  await inspector
    .locator('label.field:has-text("Successor body") input')
    .fill("B's own successor draft");
  await inspector
    .locator('label.field:has-text("Supersession reason") input')
    .fill("B's own supersession reason");
  const callsBeforeSupersede = recordsListCalls;
  await inspector.getByRole("button", { name: "Add successor" }).click();
  await supersedeArrived;

  // Select record A while B's supersede response is still in flight.
  await rowA.getByRole("button", { name: "Inspect" }).click();
  await expect(inspector).toContainText("First claim for record A.");
  const aSuccessor = inspector.locator('label.field:has-text("Successor body") input');
  await aSuccessor.fill("A's own successor draft");
  const recordGetCallsBeforeStaleSupersede = recordGetCalls;
  releaseSupersede();

  await expect(rowB).toContainText("superseded");
  expect(recordsListCalls).toBeGreaterThan(callsBeforeSupersede);
  expect(recordGetCalls).toBe(recordGetCallsBeforeStaleSupersede);
  await expect(inspector).toContainText("First claim for record A.");
  await expect(page.getByTestId("memory-record-notice")).toHaveCount(0);
  await expect(aSuccessor).toHaveValue("A's own successor draft");
});

test("measure renders the retained instruments", async ({ page }) => {
  await page.goto("/measure");
  await expect(page.locator('[data-testid="measure"]')).toBeVisible();
  for (const id of ["measure-usage", "measure-inference", "measure-prompt-audit", "measure-benchmarks", "measure-evals"]) {
    await expect(page.locator(`[data-testid="${id}"]`)).toBeVisible();
  }
  await expect(page.locator(".problem[role=alert]")).toHaveCount(0);
});

// #2670 — the knowledge and memory workbench: one URL-tabbed surface over the six flows, the
// run's Context panel, and the Evaluate link from an object into the filtered instrument list.

test("@verify=U3.1 the workbench URL names the flow and survives reload and back", async ({
  page,
}) => {
  await page.goto("/knowledge?tab=sources");
  await expect(page.getByTestId("knowledge-workbench")).toBeVisible();
  await expect(page.getByTestId("sources-retrieval")).toBeVisible();
  await expect(page.getByTestId("knowledge-tab-sources")).toHaveClass(/selected/);

  await page.reload();
  await expect(page.getByTestId("sources-retrieval")).toBeVisible();
  expect(page.url()).toContain("tab=sources");

  await page.getByTestId("knowledge-tab-memory").click();
  await expect(page.getByTestId("memory-workbench")).toBeVisible();
  expect(page.url()).toContain("tab=memory");

  await page.goBack();
  await expect(page.getByTestId("sources-retrieval")).toBeVisible();
  expect(page.url()).toContain("tab=sources");

  // The two old routes keep working and open the matching tab.
  await page.goto("/knowledge/sources");
  await expect(page.getByTestId("sources-retrieval")).toBeVisible();
  await page.goto("/knowledge/memory");
  await expect(page.getByTestId("memory-workbench")).toBeVisible();
});

test("@verify=U3.2 the run's Context panel shows the recorded fields and names the gate", async ({
  page,
  request,
}) => {
  const runId = "11111111-1111-7111-8111-111111111111";
  const fixture = {
    run: {
      id: runId,
      card_id: null,
      project_id: "22222222-2222-7222-8222-222222222222",
      status: "succeeded",
      attempt: 1,
      version: 1,
      executor_kind: "internal_agent",
      job_binding_id: "binding-1",
      release_hash: "release-sha-1",
      created_at: "2026-12-15T10:00:00Z",
      scenario_keys: [],
    },
    steps: [
      {
        id: "33333333-3333-7333-8333-333333333333",
        position: 0,
        attempt: 1,
        action: "agent.run",
        status: "succeeded",
        input: {},
        output: { prompt_sha256: "deadbeefcafe", model_ref: "local-llm" },
        scenario_keys: [],
      },
    ],
    approvals: [],
    process: null,
    tree: { parent_run_id: null, step_id: null, depth: 0, children: [] },
    inputs: {},
  };
  const manifest = {
    run_id: runId,
    has_manifest: true,
    reconstructable: true,
    missing: [],
    calls: [
      {
        id: "44444444-4444-7444-8444-444444444444",
        call_index: 1,
        action: "agent.run",
        prompt_ref: "knowledge_read@1",
        prompt_version: "1",
        prompt_sha256: "deadbeefcafe",
        eligible_sources: [],
        eligible_memory: [],
        entries: [{ kind: "source", decision: "included", reason: "passage_reviewed" }],
        policy: {},
        budget: {},
        reconstructable: true,
        missing: [],
        created_at: "2026-12-15T10:00:00Z",
      },
    ],
  };
  const contextInputs: unknown[] = [];
  await page.route("**/api/actions/runs.get/invocations", (route) =>
    route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({ output: fixture }),
    }),
  );
  await page.route("**/api/actions/runs.context_get/invocations", (route) => {
    contextInputs.push((route.request().postDataJSON() as { input?: unknown }).input);
    return route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({ output: manifest }),
    });
  });

  await page.goto(`/runs/${runId}`);
  const panel = page.getByTestId("run-context");
  await expect(panel).toBeVisible({ timeout: 40_000 });
  await expect(page.getByTestId("run-context-executor")).toHaveText("internal_agent");
  await expect(page.getByTestId("run-context-binding")).toHaveText("binding-1");
  await expect(page.getByTestId("run-context-release")).toHaveText("release-sha-1");
  await expect(page.getByTestId("run-context-prompts")).toContainText("deadbeefcafe");
  await expect(page.getByTestId("run-context-manifest")).toContainText("knowledge_read@1");
  await expect(page.getByTestId("run-context-manifest")).toContainText("passage_reviewed");
  // The panel's resource tracks the tenant signal, which resolves after the first render, so
  // the read may run more than once; every call must carry the schema id.
  expect(contextInputs.length).toBeGreaterThan(0);
  for (const input of contextInputs) expect(input).toEqual({ id: runId });

  // A manifest without the action names the gate instead of inventing entries.
  const manifestResponse = await request.get("/api/actions", { headers: authFor("alice") });
  expect(manifestResponse.ok()).toBeTruthy();
  const body = (await manifestResponse.json()) as { actions?: { name: string }[] };
  body.actions = (body.actions ?? []).filter((action) => action.name !== "runs.context_get");
  await page.route(/\/api\/actions$/, (route) =>
    route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify(body),
    }),
  );
  await page.reload();
  await expect(page.getByTestId("run-context")).toBeVisible({ timeout: 40_000 });
  await expect(page.getByTestId("run-context-gate")).toContainText("runs.context_get");
  await expect(page.getByTestId("run-context-gate")).toContainText("not in this role's manifest");
});

test("@verify=U3.3 an object opens evaluation filtered to its subject", async ({ page }) => {
  const tag = Date.now();
  const procedureId = `44444444-4444-7444-8444-${String(tag).slice(-12).padStart(12, "0")}`;
  await page.route("**/api/actions/procedures.list/invocations", (route) =>
    route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({
        output: {
          items: [
            {
              id: procedureId,
              key: `PR-${tag}`,
              title: `Evaluated procedure ${tag}`,
              status: "draft",
              version: 1,
            },
          ],
          next_cursor: null,
        },
      }),
    }),
  );
  await page.route("**/api/actions/evals.list/invocations", (route) =>
    route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({
        output: {
          items: [
            {
              id: "55555555-5555-7555-8555-555555555555",
              name: `Process instrument ${tag}`,
              subject_kind: "process",
              entry_action: "procedures.publish",
              status: "draft",
            },
            {
              id: "66666666-6666-7666-8666-666666666666",
              name: `Completions instrument ${tag}`,
              subject_kind: "completions",
              entry_action: "completions.create",
              status: "draft",
            },
          ],
          next_cursor: null,
        },
      }),
    }),
  );

  await page.goto("/procedures");
  const link = page.locator(`a[href="/evals?subject=process&id=${procedureId}"]`);
  await expect(link).toBeVisible({ timeout: 40_000 });
  await link.click();
  await expect(page).toHaveURL(/\/evals\?subject=process&id=/);
  await expect(page.getByTestId("evals-subject-filter")).toContainText("process");
  await expect(page.getByText(`Process instrument ${tag}`)).toBeVisible();
  await expect(page.getByText(`Completions instrument ${tag}`)).toHaveCount(0);
});
