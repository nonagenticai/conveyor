import { expect, test, type APIRequestContext } from "../fixture";

import {
  activateJob,
  createActiveBinding,
  createBoardCard,
  invoke,
  isDevAuth,
} from "../helpers";

// conveyor#1966 P3 — the agent domain: the tenant authors a capability agent through its own
// actions, the agents screen lists it, and a run pinned to it reports the executor and binding.
// `agent.run` refuses a direct invocation by design (it executes inside a run step), so the run
// row is the observable outcome this spec can assert without a model.

type AgentOut = { id: string; key: string; status: string; model_ref: string };
type CapabilityRow = { id: string; code: string };

let sequence = 0;
function unique(prefix: string): string {
  sequence += 1;
  return `${prefix} ${Date.now()}-${sequence}`;
}

async function activeCapability(request: APIRequestContext): Promise<CapabilityRow> {
  const listed = await invoke<{ items: CapabilityRow[] }>(request, "capabilities.list", {
    limit: 100,
  });
  expect(listed.items.length, "the tenant carries a capability").toBeGreaterThan(0);
  return listed.items[0];
}

/** A capability agent, keyed to sort into the agents screen's first page (ORDER BY key). */
async function createAgent(
  request: APIRequestContext,
  capability: CapabilityRow,
  status: string,
): Promise<AgentOut> {
  // A leading `00` sorts before the seeded process-agent keys, so the screen's 50-row page shows
  // the row this spec created rather than a catalogue entry.
  return invoke<AgentOut>(request, "capability_agents.create", {
    capability_id: capability.id,
    key: `00-e2e-${Date.now()}-${sequence}`,
    status,
    model_ref: "stub-model",
    // An active internal_agent must name a prompt_ref (SPEC_V2 §7.7); `agent@1` is the seeded
    // recipe the process catalogue installs for every tenant.
    prompt_ref: "agent@1",
  });
}

test("@verify=D1.agent.1 a created agent is listed by the agents screen", async ({
  page,
  request,
}) => {
  const capability = await activeCapability(request);
  const agent = await createAgent(request, capability, "draft");
  expect(agent.key.startsWith("00-e2e-")).toBe(true);

  // The action's own answer: the row the tenant now owns.
  const read = await invoke<AgentOut>(request, "capability_agents.get", { agent_id: agent.id });
  expect(read.key).toBe(agent.key);
  expect(read.status).toBe("draft");

  await page.goto("/agents");
  await expect(page.getByRole("heading", { name: "Agents" })).toBeVisible();
  const row = page.locator('[data-testid="agents-table"] tr', { hasText: agent.key });
  await expect(row).toBeVisible();
  await expect(row).toContainText("draft");
  await expect(row).toContainText("stub-model");
});

test("@verify=D1.agent.2 a run pinned to the agent reports the executor and binding", async ({
  page,
  request,
}) => {
  // The binding fixture needs a second principal to decide the activation gates.
  test.skip(!isDevAuth(), "the deployed suite has one principal; the gates need the reviewer");
  const stamp = Date.now();
  const capability = await activeCapability(request);
  const agent = await createAgent(request, capability, "active");

  const industry = await invoke<{ id: string }>(request, "industries.create", {
    key: `e2e_domain_industry_${stamp}`.slice(0, 40),
    name: unique("e2e domain industry"),
  });
  const department = await invoke<{ id: string }>(request, "departments.create", {
    name: unique("e2e domain department"),
    industry_id: industry.id,
    ordinal: 1,
    is_primary: true,
  });
  const position = await invoke<{ id: string }>(request, "job_catalogue.create", {
    job_key: `e2e_domain_position_${stamp}`.slice(0, 60),
    industry_id: industry.id,
    family: "engineering",
    title: unique("e2e domain position"),
    definition: {
      charter: "The domain-proof fixture position.",
      grants: [{ op: "coding.jobs_get", max_side_effect: "read" }],
    },
    departments: [{ department_id: department.id, ordinal: 1, is_primary: true }],
  });
  await activateJob(request, position.id);
  const release = await invoke<{ id: string; release_hash: string }>(
    request,
    "job_releases.publish",
    { job_id: position.id },
  );
  const pinned = await createActiveBinding<{ id: string }>(request, {
    job_id: position.id,
    release_id: release.id,
    executor_kind: "internal_agent",
    capability_agent_id: agent.id,
    meta: { limits: { cost_budget_usd: 1 } },
  });

  const fixture = await createBoardCard(request, `agent domain run ${stamp}`);
  const run = await invoke<{ id: string }>(request, "runs.create", {
    card_id: fixture.card.id,
    job_binding_id: pinned.id,
    release_hash: release.release_hash,
  });

  await page.goto("/execution");
  await expect(page.getByRole("heading", { name: "Execution room" })).toBeVisible();
  const row = page
    .getByTestId("execution-runs")
    .locator("tr", { has: page.locator(`a[href="/runs/${run.id}"]`) });
  await expect(row).toBeVisible();
  await expect(row).toContainText("internal_agent");
  await expect(row).toContainText(pinned.id.slice(0, 8));
  await expect(row).toContainText(release.release_hash.slice(0, 8));
});
