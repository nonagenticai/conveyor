import { expect, test, type APIRequestContext } from "./fixture";

import { activateJob, createActiveBinding, createBoardCard, invoke, isDevAuth } from "./helpers";

// #563 T18-2 — Jobs: the catalogue, the release, the binding, and the server's stale-pin
// refusal. The start control sends the caller's expected hash; the 409 is the server's own.

let sequence = 0;
function unique(prefix: string): string {
  sequence += 1;
  return `${prefix} ${Date.now()}-${sequence}`;
}

async function fixture(
  request: APIRequestContext,
  title: string,
): Promise<{ jobId: string; releaseId: string; releaseHash: string; bindingId: string }> {
  const industry = await invoke<{ id: string }>(request, "industries.create", {
    key: `e2e_jobs_industry_${Date.now()}`.slice(0, 40),
    name: unique("e2e jobs industry"),
  });
  const department = await invoke<{ id: string }>(request, "departments.create", {
    name: unique("e2e jobs department"),
    industry_id: industry.id,
    ordinal: 1,
    is_primary: true,
  });
  const position = await invoke<{ id: string }>(request, "job_catalogue.create", {
    job_key: `e2e_jobs_position_${Date.now()}`.slice(0, 60),
    industry_id: industry.id,
    family: "engineering",
    title,
    definition: {
      charter: "The e2e fixture position; publish and bind its release.",
      limits: { max_iterations: 4 },
    },
    departments: [{ department_id: department.id, ordinal: 1, is_primary: true }],
  });
  // A job is born a draft (v1-w1a-4): activation opens a gate, and a second principal must
  // approve it before a release may publish or a binding may pin it.
  await activateJob(request, position.id);
  const release = await invoke<{ id: string; release_hash: string }>(
    request,
    "job_releases.publish",
    { job_id: position.id },
  );
  const agents = await invoke<{ items: { id: string }[] }>(request, "capability_agents.list", {
    page: { limit: 1 },
  });
  const agent = agents.items[0];
  expect(agent, "the dev seed carries one fixture capability agent").toBeTruthy();
  const binding = await createActiveBinding<{ id: string }>(request, {
    job_id: position.id,
    release_id: release.id,
    executor_kind: "internal_agent",
    capability_agent_id: agent!.id,
    // #833's spend-budget gate refuses an internal-agent run whose binding declares no
    // ceiling; the fixture declares the smallest honest one.
    // #1921 P5: the meta-role is what the Role wiring panel reads its authority cells for.
    meta: { meta_role: "ops", limits: { cost_budget_usd: 1 } },
  });
  return {
    jobId: position.id,
    releaseId: release.id,
    releaseHash: release.release_hash,
    bindingId: binding.id,
  };
}

// @verify=AGWIRE.5.2 conveyor#1921 P5: the operator sees each binding's role wiring from the
// screen, not only from hand-written SQL.
test("a stale binding refuses with the server code", async ({ page, request }) => {
  test.skip(
    !isDevAuth(),
    "activating a job needs the dev seed's second principal to approve the gate",
  );
  const title = unique("e2e job");
  const built = await fixture(request, title);
  const card = await createBoardCard(request, unique("e2e stale run"));

  await page.goto("/jobs");
  const row = page.locator('[data-testid="jobs-catalogue"] tr', { hasText: title });
  await expect(row).toBeVisible();
  await row.getByRole("button", { name: "Open" }).click();

  await page.getByTestId("jobs-tab-releases").click();
  await expect(page.locator('[data-testid="jobs-releases"]')).toContainText(
    built.releaseHash.slice(0, 14),
  );

  await page.getByTestId("jobs-tab-bindings").click();
  await expect(page.locator('[data-testid="jobs-bindings"]')).toContainText("internal_agent");

  // The role wiring panel: the binding's meta-role, its authority cells and its executor agent's
  // role-prompt readiness.
  const wiring = page.locator('[data-testid="jobs-wiring"]');
  await expect(wiring).toBeVisible();
  await expect(wiring).toContainText("ops");
  await expect(wiring).toContainText("active");
  await expect(wiring).toContainText("allowed");
  await expect(page.locator('[data-testid="job-prompt"]')).toHaveText(
    /^(ready|missing|procedure|unknown)$/,
  );

  // The card is not assigned to the binding; the requested binding and a wrong pin are enough
  // for the server to refuse the run as stale, before it writes anything.
  await page.locator('label.field:has-text("Card id") input').fill(card.card.id);
  await page
    .locator('label.field:has-text("Expected release hash") input')
    .fill("0".repeat(64));
  await page
    .locator('[data-testid="jobs-bindings"] tr', { hasText: "internal_agent" })
    .getByRole("button", { name: "Start run" })
    .click();

  const alert = page.locator("p.notice[role=alert]");
  await expect(alert).toContainText("pins release");
});

// @verify=JOB1.1 conveyor#2731 — the Anatomy tab renders the release fields from the
// immutable release snapshot; the Legacy import tab labels the 92 historical agent job seeds
// as import material, not the live model.
test("@verify=JOB1.1 the anatomy renders the release fields and the legacy tab labels the 92 historical seeds as import material", async ({
  page,
  request,
}) => {
  test.skip(
    !isDevAuth(),
    "publishing a release needs the dev seed's second principal to approve the gate",
  );
  const title = unique("e2e anatomy job");
  const built = await fixture(request, title);

  await page.goto(`/jobs?tab=anatomy&job=${built.jobId}`);
  await expect(page.getByTestId("jobs-anatomy-release")).toContainText(
    built.releaseHash.slice(0, 14),
  );
  const anatomy = page.locator('[data-testid="jobs-anatomy"]');
  await expect(anatomy).toBeVisible();
  await expect(anatomy).toContainText(title);
  await expect(anatomy).toContainText(
    "The e2e fixture position; publish and bind its release.",
  );
  await expect(anatomy).toContainText("max_iterations");

  await page.getByTestId("jobs-tab-legacy-import").click();
  await expect(page).toHaveURL(/[?&]tab=legacy-import(&|$)/);
  const legacy = page.locator('[data-testid="jobs-legacy-import"]');
  await expect(legacy).toContainText("92 historical");
  await expect(legacy).toContainText("import material");
});
