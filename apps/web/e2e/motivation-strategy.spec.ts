import { expect, test, type APIRequestContext } from "./fixture";

import { decideAsReviewer, getJson, invoke, isDevAuth } from "./helpers";

// conveyor#3163 — C-U8: the Motivation & Strategy tab on the Architecture destination
// (`/design/adm`), the L2 / programme benefit rail stating `unlinked` and deriving campaign
// lead counts from rows (`benefits.trace`), and this four-state destination spec. Every
// fixture is created through the real actions; the screen renders no fixture row.

let sequence = 0;
function unique(prefix: string): string {
  sequence += 1;
  return `${prefix} ${Date.now()}-${sequence}`;
}

/** A benefit profile needs its owner job; create the catalogue chain the action validates. */
async function ownerJob(request: APIRequestContext): Promise<string> {
  const stamp = `${Date.now()}_${Math.floor(Math.random() * 1000)}`;
  const industry = await invoke<{ id: string }>(request, "industries.create", {
    key: `mot_benefit_${stamp}`,
    name: `Motivation benefit industry ${stamp}`,
  });
  const department = await invoke<{ id: string }>(request, "departments.create", {
    name: `Motivation benefit department ${stamp}`,
    industry_id: industry.id,
    ordinal: 1,
    is_primary: true,
  });
  const job = await invoke<{ id: string }>(request, "job_catalogue.create", {
    job_key: `mot_benefit_${stamp}`,
    industry_id: industry.id,
    family: "engineering",
    title: `Motivation benefit owner ${stamp}`,
    departments: [{ department_id: department.id, ordinal: 1, is_primary: true }],
  });
  return job.id;
}

async function createBenefit(
  request: APIRequestContext,
  programmeId: string,
  reference: string,
): Promise<{ id: string }> {
  const owner = await ownerJob(request);
  return invoke<{ id: string }>(request, "benefits.create", {
    programme_id: programmeId,
    reference,
    description: "clearer handoffs",
    category: "delivery",
    objectives: ["deliver the measured improvement"],
    observable_outcome: "operators see the motivation-to-benefit path",
    kpis: ["cycle time"],
    baseline: { value: 14, measured_at: "2026-11-01" },
    target: { value: 8 },
    measurement_method: "card and run timestamps, weekly",
    cost: { realization: "the existing delivery loop" },
    capabilities: ["delivery"],
    preconditions: ["the delivery loop keeps running"],
    risks: ["the measurement stops"],
    owner_job_id: owner,
    benefit_owner_job_id: owner,
    operational_area: "delivery",
    status: "draft",
  });
}

type PublishedModel = {
  modelId: string;
  viewId: string;
  contentHash: string;
  elementIds: Record<string, string>;
};

/** Create, lay out and publish an ArchiMate 3.2 model with the given elements and edges. */
async function createPublishedModel(
  request: APIRequestContext,
  title: string,
  elements: { key: string; kind: string; name: string }[],
  relationships: { kind: string; from: string; to: string }[] = [],
): Promise<PublishedModel> {
  const model = await invoke<{ id: string }>(request, "models.create", {
    title,
    language: "archimate",
    language_version: "3.2",
  });
  const elementIds: Record<string, string> = {};
  for (const element of elements) {
    const created = await invoke<{ id: string }>(request, "model_elements.create", {
      model_id: model.id,
      kind: element.kind,
      name: element.name,
      meta: { key: element.key },
    });
    elementIds[element.key] = created.id;
  }
  for (const relationship of relationships) {
    await invoke(request, "model_relationships.create", {
      model_id: model.id,
      kind: relationship.kind,
      source_id: elementIds[relationship.from],
      target_id: elementIds[relationship.to],
    });
  }
  const view = await invoke<{ id: string; version: number }>(request, "model_views.create", {
    model_id: model.id,
    kind: "archimate_view",
    name: `${title} view`,
    meta: { viewpoint: "Motivation" },
  });
  await invoke(request, "model_views.generate", { view_id: view.id }, view.version);
  const current = await invoke<{ version: number }>(request, "models.get", { id: model.id });
  const published = await invoke<{ content_hash: string; model: { version: number } }>(
    request,
    "models.publish",
    { id: model.id },
    current.version,
  );
  return {
    modelId: model.id,
    viewId: view.id,
    contentHash: published.content_hash,
    elementIds,
  };
}

type ArtifactType = {
  id: string;
  key?: string;
  artifact_kind: string;
  phase_code: string;
  plateau: string;
};

/** The tenant's ADM standard (tailoring a profile when none exists yet, like outputs.spec). */
async function ensureStandard(request: APIRequestContext): Promise<ArtifactType[]> {
  let standard = (
    await invoke<{ standard: ArtifactType[] }>(request, "architecture.profile_get", {})
  ).standard;
  if (standard.length === 0) {
    await invoke(request, "architecture.profile_tailor", {
      key: `e2e_motivation_${Date.now()}`,
      name: unique("e2e motivation ADM profile"),
      phase_set: ["a"],
      artifact_requirements: {
        a: [
          "stakeholder_map",
          "driver_goal_objective",
          "requirements_catalog",
          "solution_concept",
        ],
      },
      contract_kinds: { a: "delivery_contract" },
    });
    standard = (
      await invoke<{ standard: ArtifactType[] }>(request, "architecture.profile_get", {})
    ).standard;
  }
  return standard;
}

/**
 * Publish one campaign contract document through its governance gate. `campaign.create` fails
 * closed without one; the publish needs a distinct reviewer, so callers skip off dev auth.
 */
async function publishCampaignContract(request: APIRequestContext): Promise<void> {
  const draft = await invoke<{ id: string; version: number }>(request, "documents.compose", {
    title: unique("Campaign contract"),
    body: "# Campaign contract\n\nThe campaign contract the e2e fixture publishes.",
    publishable: false,
    meta: { kind: "campaign_contract", version: "1" },
  });
  const gate = await invoke<{ id: string }>(request, "approvals.request", {
    gate: "documents.publish",
    kind: "gate",
    target: `document/${draft.id}`,
    proposed_input: { id: draft.id, publish: true },
    description: "e2e: publish the campaign contract under its gate",
  });
  await decideAsReviewer(request, "approvals.decide", gate.id);
  await invoke(request, "documents.publish", { id: draft.id, publish: true }, draft.version);
}

test("[four-state][happy] @verify=CU8.1 the Motivation & Strategy tab shows a published model, its elements and trace chips", async ({
  page,
  request,
}) => {
  const tag = `${Date.now()}-${Math.floor(Math.random() * 1000)}`;
  const project = await invoke<{ id: string }>(request, "projects.create", {
    title: `Motivation project ${tag}`,
    project_type_code: "delivery",
  });
  const programme = await invoke<{ id: string }>(request, "programmes.create", {
    name: `Motivation programme ${tag}`,
  });
  const benefit = await createBenefit(request, programme.id, `MOT-${tag}`);

  const modelTitle = `e2e Motivation model ${tag}`;
  const outcomeName = `Outcome ${tag}`;
  const goalName = `Goal ${tag}`;
  const driverName = `Driver ${tag}`;
  const model = await createPublishedModel(
    request,
    modelTitle,
    [
      { key: "OUT-01", kind: "outcome", name: outcomeName },
      { key: "GO-01", kind: "goal", name: goalName },
      { key: "DR-01", kind: "driver", name: driverName },
    ],
    [{ kind: "realization", from: "OUT-01", to: "GO-01" }],
  );
  await invoke(request, "trace_links.create", {
    from_type: "model_element",
    from_id: model.elementIds["OUT-01"],
    to_type: "benefit_profile",
    to_id: benefit.id,
    kind: "realises",
  });

  const standard = await ensureStandard(request);
  const artifactType = standard.find((row) => row.key === "driver_goal_objective") ?? standard[0];
  expect(artifactType, "the ADM standard carries an artifact type").toBeTruthy();
  const artifactTitle = `Motivation artefact ${tag}`;
  await invoke(request, "architecture.artifacts_create", {
    project_id: project.id,
    artifact_type_id: artifactType!.id,
    phase_code: artifactType!.phase_code || "a",
    plateau: artifactType!.plateau || "psa",
    artifact_kind: artifactType!.artifact_kind || "catalog",
    title: artifactTitle,
    meta: {
      model_id: model.modelId,
      view_id: model.viewId,
      graph_hash: model.contentHash,
    },
    entries: [{ axis_a: "GO-01", axis_b: "value", value: "bound" }],
  });

  await page.goto("/design/adm");
  await expect(page.getByTestId("adm-screen")).toBeVisible();
  await page.getByRole("button", { name: "Motivation & Strategy" }).click();
  const tab = page.getByTestId("adm-motivation");
  await expect(tab).toBeVisible();

  // Other specs create models in the same tenant; select this scenario's published model.
  await expect(tab.getByTestId("ms-model").locator(`option[value="${model.modelId}"]`)).toHaveCount(
    1,
  );
  await tab.getByTestId("ms-model").selectOption(model.modelId);
  await expect(tab).toContainText(modelTitle);

  // The published view is drawn through GET /api/models/{id}/render as an object URL.
  const diagram = tab.locator('img[alt="Rendered model"]');
  await expect(diagram).toBeVisible({ timeout: 20_000 });
  await expect(diagram).toHaveAttribute("src", /^blob:/, { timeout: 20_000 });
  await expect
    .poll(
      async () =>
        diagram.evaluate((element) => {
          const image = element as HTMLImageElement;
          return image.complete ? image.naturalWidth : 0;
        }),
      { timeout: 20_000, intervals: [250, 500, 1000] },
    )
    .toBeGreaterThan(0);

  // The element list is grouped by kind from model_elements.list rows.
  const elements = tab.getByTestId("ms-elements");
  await expect(
    elements.locator('[data-testid="ms-element-group"][data-kind="outcome"]'),
  ).toContainText(outcomeName);
  await expect(
    elements.locator('[data-testid="ms-element-group"][data-kind="goal"]'),
  ).toContainText(goalName);
  await expect(
    elements.locator('[data-testid="ms-element-group"][data-kind="driver"]'),
  ).toContainText(driverName);

  // Trace chips come from the trace_link rows touching this model's elements.
  const chip = tab
    .getByTestId("ms-traces")
    .getByTestId("ms-trace-chip")
    .filter({ hasText: outcomeName });
  await expect(chip).toContainText("benefit_profile");
  await expect(chip).toContainText("realises");

  // The model-backed artefact and its published binding come from the architecture reads.
  const artifacts = tab.getByTestId("ms-artifacts");
  await expect(artifacts).toContainText(artifactTitle);
  await expect(artifacts).toContainText("published");

  // No client-authored percentage anywhere in the tab.
  for (const value of await tab.allInnerTexts()) {
    expect(value, "no client-authored percentage").not.toMatch(/\d\s*%/);
  }
});

test("[four-state][happy] @verify=CU8.2 an unlinked benefit states unlinked with no invented driver, goal or percentage", async ({
  page,
  request,
}) => {
  const tag = `${Date.now()}-${Math.floor(Math.random() * 1000)}`;
  const programme = await invoke<{ id: string }>(request, "programmes.create", {
    name: `Motivation unlinked programme ${tag}`,
  });
  const reference = `UNL-${tag}`;
  await createBenefit(request, programme.id, reference);

  // The programme workspace benefit rail: the trace cell states `unlinked`, never a guess.
  await page.goto(`/programme?programme=${programme.id}`);
  await page.getByTestId("programme-tab-benefits").click();
  const cell = page.locator(
    `[data-testid="programme-benefit-trace"][data-benefit-reference="${reference}"]`,
  );
  await expect(cell).toContainText("unlinked");
  await expect(cell).not.toContainText(/driver|goal/i);
  await expect(cell).not.toContainText("%");

  // The L2 programme benefit rail states the same explicit `unlinked` state.
  await page.goto(`/portfolio/${programme.id}?tab=delivery`);
  const l2 = page.getByTestId("l2-programme");
  await expect(l2).toBeVisible();
  const railRow = l2.locator(
    `[data-testid="l2-benefit-row"][data-benefit-reference="${reference}"]`,
  );
  await expect(railRow).toBeVisible({ timeout: 20_000 });
  const trace = railRow.getByTestId("l2-benefit-trace");
  await expect(trace).toContainText("unlinked");
  await expect(trace).not.toContainText(/driver|goal/i);
  await expect(trace).not.toContainText("%");
});

test("[four-state][happy] @verify=CU8.3 the benefit rail derives campaign lead counts from rows and authors no percentage", async ({
  page,
  request,
}) => {
  test.skip(!isDevAuth(), "the governed campaign contract publish needs a distinct reviewer");
  const tag = `${Date.now()}-${Math.floor(Math.random() * 1000)}`;
  const programme = await invoke<{ id: string }>(request, "programmes.create", {
    name: `Motivation counts programme ${tag}`,
  });
  const reference = `CNT-${tag}`;
  const benefit = await createBenefit(request, programme.id, reference);

  const model = await createPublishedModel(
    request,
    `e2e Motivation counts model ${tag}`,
    [
      { key: "OUT-01", kind: "outcome", name: `Outcome ${tag}` },
      { key: "GO-01", kind: "goal", name: `Goal ${tag}` },
      { key: "COA-01", kind: "course_of_action", name: `Course of action ${tag}` },
    ],
    [
      { kind: "realization", from: "OUT-01", to: "GO-01" },
      { kind: "realization", from: "COA-01", to: "GO-01" },
    ],
  );
  await invoke(request, "trace_links.create", {
    from_type: "model_element",
    from_id: model.elementIds["OUT-01"],
    to_type: "benefit_profile",
    to_id: benefit.id,
    kind: "realises",
  });
  const strategySet = await invoke<{ id: string }>(request, "strategy.set_create", {
    subject: "conveyor",
    title: `Motivation strategy set ${tag}`,
    programme_id: programme.id,
  });
  const crmProject = await invoke<{ id: string }>(request, "projects.create", {
    title: `Motivation campaign project ${tag}`,
    project_type_code: "crm",
    programme_id: programme.id,
  });
  const projectView = await getJson<{ boards: { id: string }[] }>(
    request,
    `/api/projects/${crmProject.id}`,
  );
  const boardId = projectView.boards[0].id;
  const board = await getJson<{
    board: { id: string };
    lists: { list: { id: string; kind: string } }[];
  }>(request, `/api/boards/${boardId}`);
  const lane = board.lists.find((row) => row.list.kind === "intake") ?? board.lists[0];
  const me = await getJson<{ principal: { id: string } }>(request, "/api/me");
  await publishCampaignContract(request);
  // A new campaign needs an open work package in its project, and a work package needs a card.
  const card = await invoke<{ id: string }>(request, "cards.create", {
    board_id: boardId,
    list_id: lane.list.id,
    name: `Motivation campaign work ${tag}`,
    card_type_code: "bug",
  });
  await invoke(request, "wbs.create", {
    project_id: crmProject.id,
    kind: "work_package",
    title: `Motivation campaign work ${tag}`,
    card_id: card.id,
  });

  const campaign = await invoke<{ campaign_id: string }>(request, "campaign.create", {
    name: `Motivation campaign ${tag}`,
    brief: { reviewed: true, objective: "prove derived lead counts" },
    accountable_seat: me.principal.id,
    strategy_set_id: strategySet.id,
    course_of_action_element_id: model.elementIds["COA-01"],
    programme_id: programme.id,
    project_id: crmProject.id,
    board_id: boardId,
    list_id: lane.list.id,
    lead_name: `First lead ${tag}`,
    lead_email: `first-${tag}@example.test`,
    lead_consent: true,
  });
  await invoke(request, "lead.intake", {
    name: `Second lead ${tag}`,
    email: `second-${tag}@example.test`,
    board_id: boardId,
    list_id: lane.list.id,
    campaign_id: campaign.campaign_id,
    accountable_seat: me.principal.id,
    consent_to_contact: true,
    source: "e2e-motivation",
    qualification: {},
  });

  // The read derives two captured leads from the lead rows.
  const traceRead = await invoke<{
    status: string;
    paths: { campaigns: { lead_counts: { captured: number } }[] }[];
  }>(request, "benefits.trace", { benefit_profile_id: benefit.id });
  expect(traceRead.status).toBe("linked");
  expect(traceRead.paths[0].campaigns[0].lead_counts.captured).toBe(2);

  // The L2 programme benefit rail renders the derived count and no percentage.
  await page.goto(`/portfolio/${programme.id}?tab=delivery`);
  const l2 = page.getByTestId("l2-programme");
  await expect(l2).toBeVisible();
  const railRow = l2.locator(
    `[data-testid="l2-benefit-row"][data-benefit-reference="${reference}"]`,
  );
  await expect(railRow).toBeVisible({ timeout: 20_000 });
  const railTrace = railRow.getByTestId("l2-benefit-trace");
  await expect(railTrace).toContainText("linked");
  await expect(railTrace).toContainText("captured 2");
  await expect(railTrace).not.toContainText("%");
  for (const value of await l2.allInnerTexts()) {
    expect(value, "no client-authored percentage").not.toMatch(/\d\s*%/);
  }

  // The programme workspace benefit rail shows the same derived count from the same read.
  await page.goto(`/programme?programme=${programme.id}`);
  await page.getByTestId("programme-tab-benefits").click();
  const cell = page.locator(
    `[data-testid="programme-benefit-trace"][data-benefit-reference="${reference}"]`,
  );
  await expect(cell).toContainText("linked");
  await expect(cell).toContainText("captured 2");
  await expect(cell).not.toContainText("%");
});

test("[four-state][error] @verify=CU8.4 a failed Motivation & Strategy read is the error panel, with a retry", async ({
  page,
}) => {
  await page.route(/\/api\/actions\/models\.list\/invocations/, (route) =>
    route.fulfill({
      status: 500,
      contentType: "application/problem+json",
      body: JSON.stringify({ detail: "forced by the spec" }),
    }),
  );
  await page.goto("/design/adm");
  await expect(page.locator('[data-testid="adm-screen"]')).toBeVisible();
  await page.getByRole("button", { name: "Motivation & Strategy" }).click();
  const panel = page.locator("div.panel.problem[role=alert]").first();
  await expect(panel.getByRole("heading", { name: "That did not load" })).toBeVisible();
  await expect(panel).toContainText("forced by the spec");
  await expect(panel.getByRole("button", { name: "Try again" })).toBeVisible();
});

test("[four-state][empty] @verify=ARCHPK.17 an empty tenant's Motivation & Strategy tab says no published model, never a fixture", async ({
  page,
  context,
  baseURL,
}) => {
  test.skip(!isDevAuth(), "the deployed suite has one principal; the empty tenant is a dev seed");
  const host = new URL(baseURL!).hostname;
  await context.addCookies([{ name: "conveyor_dev", value: "bob", domain: host, path: "/" }]);
  await page.goto("/design/adm");
  await expect(page.locator('[data-testid="adm-screen"]')).toBeVisible();
  await page.getByRole("button", { name: "Motivation & Strategy" }).click();
  const tab = page.getByTestId("adm-motivation");
  await expect(tab).toBeVisible();
  await expect(tab.getByTestId("ms-empty")).toContainText("No published model in this tenant");
  await expect(tab.locator(".problem")).toHaveCount(0);
});

// The 404 is answered in the browser: this proves what the screen shows, not that the server refuses.
test("[four-state][refusal] @verify=ARCHPK.18 a benefit trace answered with 404 shows the refusal verbatim, never a guessed path", async ({
  page,
  request,
}) => {
  const tag = `${Date.now()}-${Math.floor(Math.random() * 1000)}`;
  const programme = await invoke<{ id: string }>(request, "programmes.create", {
    name: `Motivation refusal programme ${tag}`,
  });
  const reference = `REF-${tag}`;
  await createBenefit(request, programme.id, reference);

  await page.route(/\/api\/actions\/benefits\.trace\/invocations/, (route) =>
    route.fulfill({
      status: 404,
      contentType: "application/problem+json",
      body: JSON.stringify({ status: 404, type: "not_found", detail: "no such benefit profile in this tenant" }),
    }),
  );

  await page.goto(`/programme?programme=${programme.id}`);
  await page.getByTestId("programme-tab-benefits").click();
  const cell = page.locator(
    `[data-testid="programme-benefit-trace"][data-benefit-reference="${reference}"]`,
  );
  await expect(cell).toContainText("Refused");
  await expect(cell).toContainText("no such benefit profile in this tenant");
  await expect(cell).not.toContainText("unlinked");
  await expect(cell).not.toContainText("linked");
});
