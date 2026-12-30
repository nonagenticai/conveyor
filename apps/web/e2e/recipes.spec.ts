import { expect, test } from "./fixture";

import {
  confirmWithWaiver,
  decideAsReviewer,
  invoke,
  isDevAuth,
  pendingGateFor,
  recordGateRequests,
} from "./helpers";

// A recipe version is immutable and its lifecycle is the gate: `create` lands a draft,
// `activate` makes new runs pin it, `retire` stops that without deleting history. The three
// mutations are ordinary actions, so the ordinary audit log is the trail — this test reads it
// back rather than trusting the screen's notice.
// @verify=console-prod-p3.1
test("@verify=PPSUR.1 create_activate_and_retire_a_recipe", async ({ page, request }) => {
  test.skip(
    !isDevAuth(),
    "the deployed suite does not author tenant content; this is the dev suite's proof",
  );
  test.setTimeout(120_000);
  const stamp = Date.now();
  const key = `e2e_recipe_${stamp}`;
  // The audit read is scoped to this test's own window: the dev tenant keeps earlier runs'
  // rows, and an assertion over the last 50 would pass on a previous session's history.
  const since = new Date(Date.now() - 60_000).toISOString();

  await page.goto("/recipes");
  await expect(page.getByRole("heading", { name: "Prompt recipes" })).toBeVisible();

  await page.getByRole("button", { name: "Create", exact: true }).click();
  await page.getByLabel("Recipe key").fill(key);
  await page.getByLabel("Recipe title").fill(`e2e recipe ${stamp}`);
  await page.getByLabel("Section system text").fill("Answer briefly and cite the process.");
  await page.getByRole("button", { name: "Create draft" }).click();
  await expect(page.getByText(`${key} v1 created as a draft.`)).toBeVisible();
  // The notice renders before the refetch moves the detail panel to the new draft; wait for
  // the detail to show it before acting on its Activate/Discard buttons.
  await expect(page.locator(".mono", { hasText: `${key} v1` })).toBeVisible();

  // A fresh draft is the selected version; activating it is the second, separate act.
  await page.getByRole("button", { name: "Activate" }).click();
  await expect(page.getByText("v1 activated.")).toBeVisible();
  await page.getByRole("button", { name: "Retire" }).click();
  await expect(page.getByText("v1 retired; history is kept.")).toBeVisible();

  // A retired version may be reactivated: the server supports it, and the screen offers
  // Activate for a retired version too.
  await page.getByRole("button", { name: "Activate" }).click();
  await expect(page.getByText("v1 activated.")).toBeVisible();

  // The trail the actions wrote, read back through the ordinary audit action.
  const audit = await invoke<{
    items: { action: string; status: string; resource_id: string | null }[];
  }>(request, "audit.list", { since, limit: 50 });
  const ours = audit.items
    .filter((row) => row.action.startsWith("prompt_recipes."))
    .map((row) => row.action);
  expect(ours).toContain("prompt_recipes.create");
  expect(ours).toContain("prompt_recipes.activate");
  expect(ours).toContain("prompt_recipes.retire");
  for (const row of audit.items.filter((row) => row.action.startsWith("prompt_recipes."))) {
    expect(row.status).toBe("ok");
  }

  await expect(page.locator(".problem")).toHaveCount(0);
});

test("discard_a_draft_through_the_destructive_gate_removes_the_row", async ({
  page,
  request,
}) => {
  test.skip(
    !isDevAuth(),
    "the deployed suite does not author tenant content; this is the dev suite's proof",
  );
  test.setTimeout(120_000);
  const stamp = Date.now();
  const key = `e2e_discard_${stamp}`;
  const since = new Date(Date.now() - 60_000).toISOString();
  const target = `prompt/${key}/1`;
  const gates = recordGateRequests(page);
  const reason = "e2e: discard the draft recipe version";

  await page.goto("/recipes");
  await expect(page.getByRole("heading", { name: "Prompt recipes" })).toBeVisible();
  await page.getByRole("button", { name: "Create", exact: true }).click();
  await page.getByLabel("Recipe key").fill(key);
  await page.getByLabel("Recipe title").fill(`e2e discard ${stamp}`);
  await page.getByLabel("Section system text").fill("Answer briefly and cite the process.");
  await page.getByRole("button", { name: "Create draft" }).click();
  await expect(page.getByText(`${key} v1 created as a draft.`)).toBeVisible();
  // The notice renders before the refetch moves the detail panel to the new draft; wait for
  // the detail to show it before acting on its Activate/Discard buttons.
  await expect(page.locator(".mono", { hasText: `${key} v1` })).toBeVisible();

  // Discard is destructive: the button arms the shared evidence dialog, nothing is deleted
  // before the person confirms, and the gate carries the exact recipe version as its target.
  await page.getByRole("button", { name: "Discard draft" }).click();
  const dialog = page.getByTestId("evidence-dialog");
  await expect(dialog).toBeVisible();
  await confirmWithWaiver(page, reason);
  await expect(page.locator(".toast")).toContainText("Waiting for approval");
  await expect.poll(() => gates.length).toBe(1);
  expect(gates[0].input).toMatchObject({
    gate: "prompt_recipes.discard",
    action: "prompt_recipes.discard",
    input: { key, version: 1 },
    evidence_waiver_reason: reason,
  });

  const gate = await pendingGateFor(request, target);
  expect(gate.gate).toBe("prompt_recipes.discard");
  // While the gate is pending the draft is still listed: self-approval is refused and a
  // distinct principal must decide it.
  await expect(page.locator("table.wtbl tbody tr", { hasText: key })).toHaveCount(1);
  await decideAsReviewer(request, "approvals.decide", gate.id);

  // The requester's retry spends the approved gate instead of opening a second one.
  await page.getByRole("button", { name: "Discard draft" }).click();
  await expect(page.getByTestId("evidence-dialog")).toBeVisible();
  await confirmWithWaiver(page, reason);
  await expect(page.getByText("v1 discarded.")).toBeVisible();
  await expect(page.locator("table.wtbl tbody tr", { hasText: key })).toHaveCount(0);
  // The discarded version is no longer selected, so the refetch never GETs it.
  await expect(page.locator(".problem")).toHaveCount(0);

  // One gate in total for that object, and the action itself is in the audit trail.
  const all = await invoke<{ items: { target?: string }[] }>(request, "approvals.list", {
    limit: 200,
  });
  expect(all.items.filter((row) => row.target === target)).toHaveLength(1);
  const audit = await invoke<{ items: { action: string; status: string }[] }>(
    request,
    "audit.list",
    { since, limit: 50 },
  );
  expect(audit.items.find((row) => row.action === "prompt_recipes.discard")?.status).toBe("ok");
});

test("compare_renders_non_template_section_changes", async ({ page, request }) => {
  test.skip(
    !isDevAuth(),
    "the deployed suite does not author tenant content; this is the dev suite's proof",
  );
  test.setTimeout(120_000);
  const stamp = Date.now();
  const key = `aa_compare_${stamp}`;
  const template = "Answer briefly and cite the process.";

  await invoke(request, "prompt_recipes.create", {
    key,
    title: `compare v1 ${stamp}`,
    sections: [
      { position: 1, source_kind: "system", required: true, template, budget_chars: 100 },
    ],
  });
  await invoke(request, "prompt_recipes.activate", { key, version: 1 });
  await invoke(request, "prompt_recipes.create", {
    key,
    title: `compare v2 ${stamp}`,
    sections: [
      { position: 1, source_kind: "system", required: false, template, budget_chars: 200 },
    ],
  });

  await page.goto("/recipes");
  await expect(page.getByRole("heading", { name: "Prompt recipes" })).toBeVisible();
  const v2Row = page.locator("table.wtbl tbody tr", { hasText: `compare v2 ${stamp}` });
  await expect(v2Row).toBeVisible();
  await v2Row.click();
  await expect(page.locator(".mono", { hasText: `${key} v2` })).toBeVisible();
  await page.getByRole("button", { name: "Compare with…" }).click();
  await expect(page.getByText("required: yes → no")).toBeVisible();
  await expect(page.getByText("budget_chars: 100 → 200")).toBeVisible();
  await expect(page.locator(".problem")).toHaveCount(0);
});

test("the measured budget panel renders compiled rows and miscalibrated sections", async ({
  page,
}) => {
  const listOutput = {
    items: [{ key: "budget_recipe", version: 1, title: "Budget recipe", status: "active" }],
    next_cursor: null,
  };
  const detailOutput = {
    key: "budget_recipe",
    version: 1,
    status: "active",
    title: "Budget recipe",
    sections: [{ position: 1, source_kind: "system", required: true, template: "Answer briefly." }],
    budget_chars: 5000,
  };
  await page.route("**/api/actions/prompt_recipes.list/invocations", (route) =>
    route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({ output: listOutput }),
    }),
  );
  await page.route("**/api/actions/prompt_recipes.get/invocations", (route) =>
    route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({ output: detailOutput }),
    }),
  );
  let seenInput: unknown;
  await page.route("**/api/actions/prompt_budgets.report/invocations", async (route) => {
    seenInput = (route.request().postDataJSON() as { input?: unknown }).input;
    await route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({
        output: {
          rows: [
            {
              prompt_ref: "budget_recipe@1",
              prompt_version: "1",
              prompt_sha256: "a".repeat(64),
              budget_ceiling_chars: 5000,
              rendered_chars: 4200,
              first_turn_prompt_tokens: 1100,
              turn_count: 3,
              cache_ratio: 0.75,
              calls: 4,
              miscalibrated_sections: [
                { source_kind: "knowledge", budget_chars: 400, rendered_chars: 450 },
              ],
            },
          ],
        },
      }),
    });
  });

  await page.goto("/recipes");
  const panel = page.locator("section.panel", { hasText: "Measured budget" });
  await expect(panel).toBeVisible();
  const row = panel.locator("tbody tr").first();
  await expect(row.locator("td").nth(1)).toHaveText("5000");
  await expect(row.locator("td").nth(2)).toHaveText("4200");
  await expect(row.locator("td").nth(3)).toHaveText("1100");
  await expect(row.locator("td").nth(4)).toHaveText("3");
  await expect(row.locator("td").nth(5)).toHaveText("75%");
  await expect(row.locator("td").nth(6)).toHaveText("4");
  await expect(row.locator("td").nth(7)).toContainText("knowledge: 450 rendered > 400 budget");
  await expect.poll(() => JSON.stringify(seenInput)).toBe(
    JSON.stringify({ prompt_ref: "budget_recipe@1" }),
  );
  await expect(page.locator(".problem")).toHaveCount(0);
});

test("activating a draft sends a trimmed deprecation note on both the attempt and its retry", async ({
  page,
}) => {
  const key = "draft_recipe";
  const listOutput = {
    items: [{ key, version: 1, title: "Draft recipe", status: "draft" }],
    next_cursor: null,
  };
  const detailOutput = {
    key,
    version: 1,
    status: "draft",
    title: "Draft recipe",
    sections: [{ position: 1, source_kind: "system", required: true, template: "Answer briefly." }],
  };
  await page.route("**/api/actions/prompt_recipes.list/invocations", (route) =>
    route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({ output: listOutput }),
    }),
  );
  await page.route("**/api/actions/prompt_recipes.get/invocations", (route) =>
    route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({ output: detailOutput }),
    }),
  );
  await page.route("**/api/actions/prompt_budgets.report/invocations", (route) =>
    route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({ output: { rows: [] } }),
    }),
  );
  const activateBodies: unknown[] = [];
  await page.route("**/api/actions/prompt_recipes.activate/invocations", async (route) => {
    const body = route.request().postDataJSON() as { input?: Record<string, unknown> };
    activateBodies.push(body);
    if (body.input?.acknowledge_findings !== true) {
      await route.fulfill({
        status: 422,
        contentType: "application/problem+json",
        body: JSON.stringify({
          type: "prompt_audit_findings",
          title: "Unprocessable Entity",
          status: 422,
          detail:
            "the recipe has high-confidence prompt-audit findings at section 1; fix them, or activate with acknowledge_findings=true",
          errors: [
            {
              field: "sections[1].template",
              code: "pattern_obsolete",
              detail: "Think step by step.",
            },
          ],
        }),
      });
      return;
    }
    await route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({ output: { ...detailOutput, status: "active" } }),
    });
  });

  await page.goto("/recipes");
  await expect(page.getByRole("heading", { name: "Prompt recipes" })).toBeVisible();
  await page.getByLabel("Deprecation note").fill("  Replaces v1 with a shorter template.  ");
  page.once("dialog", (dialog) => {
    void dialog.accept();
  });
  await page.getByRole("button", { name: "Activate" }).click();

  await expect.poll(() => activateBodies.length).toBe(2);
  expect(activateBodies).toEqual([
    { input: { key, version: 1, deprecation_note: "Replaces v1 with a shorter template." } },
    {
      input: {
        key,
        version: 1,
        acknowledge_findings: true,
        deprecation_note: "Replaces v1 with a shorter template.",
      },
    },
  ]);
  await expect(page.getByText("v1 activated (findings acknowledged).")).toBeVisible();
  await expect(page.locator(".problem")).toHaveCount(0);
});

test("activating a draft with a blank deprecation note omits the field", async ({ page }) => {
  const key = "draft_recipe";
  const listOutput = {
    items: [{ key, version: 1, title: "Draft recipe", status: "draft" }],
    next_cursor: null,
  };
  const detailOutput = {
    key,
    version: 1,
    status: "draft",
    title: "Draft recipe",
    sections: [{ position: 1, source_kind: "system", required: true, template: "Answer briefly." }],
    budget_chars: 5000,
  };
  await page.route("**/api/actions/prompt_recipes.list/invocations", (route) =>
    route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({ output: listOutput }),
    }),
  );
  await page.route("**/api/actions/prompt_recipes.get/invocations", (route) =>
    route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({ output: detailOutput }),
    }),
  );
  await page.route("**/api/actions/prompt_budgets.report/invocations", (route) =>
    route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({ output: { rows: [] } }),
    }),
  );
  const activateBodies: unknown[] = [];
  await page.route("**/api/actions/prompt_recipes.activate/invocations", async (route) => {
    activateBodies.push(route.request().postDataJSON());
    await route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({ output: { ...detailOutput, status: "active" } }),
    });
  });

  await page.goto("/recipes");
  await expect(page.getByRole("heading", { name: "Prompt recipes" })).toBeVisible();
  await page.getByLabel("Deprecation note").fill("   ");
  await page.getByRole("button", { name: "Activate" }).click();

  await expect.poll(() => activateBodies.length).toBe(1);
  expect(activateBodies).toEqual([{ input: { key, version: 1 } }]);
  await expect(page.getByText("v1 activated.")).toBeVisible();
  await expect(page.locator(".problem")).toHaveCount(0);
});

test("the detail shows the preparation policy and activate sends trimmed eval identifiers", async ({
  page,
}) => {
  const key = "prepare_recipe";
  const listOutput = {
    items: [{ key, version: 1, title: "Prepare recipe", status: "draft" }],
    next_cursor: null,
  };
  const detailOutput = {
    key,
    version: 1,
    status: "draft",
    title: "Prepare recipe",
    sections: [{ position: 1, source_kind: "system", required: true, template: "Answer briefly." }],
    prepare: { mode: "deterministic", compact: false, laya: false, max_compactions: 0 },
  };
  await page.route("**/api/actions/prompt_recipes.list/invocations", (route) =>
    route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({ output: listOutput }),
    }),
  );
  await page.route("**/api/actions/prompt_recipes.get/invocations", (route) =>
    route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({ output: detailOutput }),
    }),
  );
  await page.route("**/api/actions/prompt_budgets.report/invocations", (route) =>
    route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({ output: { rows: [] } }),
    }),
  );
  const activateBodies: unknown[] = [];
  await page.route("**/api/actions/prompt_recipes.activate/invocations", async (route) => {
    activateBodies.push(route.request().postDataJSON());
    await route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({ output: { ...detailOutput, status: "active" } }),
    });
  });

  await page.goto("/recipes");
  await expect(page.getByRole("heading", { name: "Prompt recipes" })).toBeVisible();
  await expect(
    page.getByText("Preparation: mode deterministic · compact no · laya no · max compactions 0"),
  ).toBeVisible();
  await page.getByLabel("Eval run id (optional)").fill("  11111111-1111-1111-1111-111111111111  ");
  await page
    .getByLabel("Eval sign-off id (optional)")
    .fill("22222222-2222-2222-2222-222222222222");
  await page.getByRole("button", { name: "Activate" }).click();

  await expect.poll(() => activateBodies.length).toBe(1);
  expect(activateBodies).toEqual([
    {
      input: {
        key,
        version: 1,
        eval_run_id: "11111111-1111-1111-1111-111111111111",
        signoff_id: "22222222-2222-2222-2222-222222222222",
      },
    },
  ]);
  await expect(page.getByText("v1 activated.")).toBeVisible();
  await expect(page.locator(".problem")).toHaveCount(0);
});

test("the detail creates the next draft from the selected version", async ({ page }) => {
  const key = "clone_recipe";
  const listOutput = {
    items: [{ key, version: 1, title: "Clone recipe", status: "active" }],
    next_cursor: null,
  };
  const detailOutput = {
    key,
    version: 1,
    status: "active",
    title: "Clone recipe",
    sections: [{ position: 1, source_kind: "system", required: true, template: "Answer briefly." }],
  };
  await page.route("**/api/actions/prompt_recipes.list/invocations", (route) =>
    route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({ output: listOutput }),
    }),
  );
  await page.route("**/api/actions/prompt_recipes.get/invocations", (route) =>
    route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({ output: detailOutput }),
    }),
  );
  await page.route("**/api/actions/prompt_budgets.report/invocations", (route) =>
    route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({ output: { rows: [] } }),
    }),
  );
  const updateBodies: unknown[] = [];
  await page.route("**/api/actions/prompt_recipes.update/invocations", async (route) => {
    updateBodies.push(route.request().postDataJSON());
    await route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({
        output: { ...detailOutput, version: 2, status: "draft", title: "Clone recipe v2" },
      }),
    });
  });

  await page.goto("/recipes");
  await expect(page.getByRole("heading", { name: "Prompt recipes" })).toBeVisible();
  await page.getByRole("button", { name: "New draft from v1" }).click();

  await expect.poll(() => updateBodies.length).toBe(1);
  expect(updateBodies).toEqual([{ input: { key, from_version: 1 } }]);
  await expect(page.getByText("Draft v2 created from v1.")).toBeVisible();
  await expect(page.locator(".problem")).toHaveCount(0);
});

test("the measured budget panel says when no compiled call exists", async ({ page }) => {
  const listOutput = {
    items: [{ key: "budget_recipe", version: 1, title: "Budget recipe", status: "active" }],
    next_cursor: null,
  };
  const detailOutput = {
    key: "budget_recipe",
    version: 1,
    status: "active",
    title: "Budget recipe",
    sections: [{ position: 1, source_kind: "system", required: true, template: "Answer briefly." }],
  };
  await page.route("**/api/actions/prompt_recipes.list/invocations", (route) =>
    route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({ output: listOutput }),
    }),
  );
  await page.route("**/api/actions/prompt_recipes.get/invocations", (route) =>
    route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({ output: detailOutput }),
    }),
  );
  await page.route("**/api/actions/prompt_budgets.report/invocations", (route) =>
    route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({ output: { rows: [] } }),
    }),
  );

  await page.goto("/recipes");
  const panel = page.locator("section.panel", { hasText: "Measured budget" });
  await expect(panel).toBeVisible();
  await expect(panel).toContainText("No compiled calls recorded for this version yet.");
  await expect(
    page.getByText("Preparation: mode auto · compact yes · laya yes · max compactions 2"),
  ).toBeVisible();
  await expect(page.locator(".problem")).toHaveCount(0);
});
// @verify=PMF.8
// @verify=PMF.12
