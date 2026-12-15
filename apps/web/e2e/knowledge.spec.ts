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
        output: { prompt_sha256: "deadbeefcafe", model_ref: "claude-sonnet-5-5" },
        scenario_keys: [],
      },
    ],
    approvals: [],
    process: null,
    tree: { parent_run_id: null, step_id: null, depth: 0, children: [] },
    inputs: {},
  };
  await page.route("**/api/actions/runs.get/invocations", (route) =>
    route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({ output: fixture }),
    }),
  );

  await page.goto(`/runs/${runId}`);
  const panel = page.getByTestId("run-context");
  await expect(panel).toBeVisible({ timeout: 40_000 });
  await expect(page.getByTestId("run-context-executor")).toHaveText("internal_agent");
  await expect(page.getByTestId("run-context-binding")).toHaveText("binding-1");
  await expect(page.getByTestId("run-context-release")).toHaveText("release-sha-1");
  await expect(page.getByTestId("run-context-prompts")).toContainText("deadbeefcafe");
  await expect(page.getByTestId("run-context-gate")).toContainText("runs.context_get");
  await expect(page.getByTestId("run-context-gate")).toContainText("not in this action manifest");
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
