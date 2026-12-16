import { expect, test, type APIRequestContext } from "./fixture";

import { createBoardCard, invoke } from "./helpers";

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
// exclusion reason). The reads are the #2671 record model; while that is in flight the manifest
// and the two read responses are injected at the network seam so the screen's rendering is the
// subject, with the exact output shapes #2671 serves (`sources.list`, `memory.records_list`,
// `memory.record_get`). Once the actions are on main the manifest entries are already present
// and the same assertions hold.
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
    status: "current",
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
      "memory.records_list",
      "memory.record_get",
      "memory.record_supersede",
      "memory.record_exclude",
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

test("measure renders the retained instruments", async ({ page }) => {
  await page.goto("/measure");
  await expect(page.locator('[data-testid="measure"]')).toBeVisible();
  for (const id of ["measure-usage", "measure-inference", "measure-prompt-audit", "measure-benchmarks", "measure-evals"]) {
    await expect(page.locator(`[data-testid="${id}"]`)).toBeVisible();
  }
  await expect(page.locator(".problem[role=alert]")).toHaveCount(0);
});
