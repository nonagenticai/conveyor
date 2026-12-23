import { expect, test, type Page } from "./fixture";

import { authFor, getJson, invoke, isDevAuth } from "./helpers";

const baseURL = process.env.BASE_URL ?? "http://127.0.0.1:8931";

/** Swap the dev cookie. The file's storageState is alice (admin of dev-a). */
async function as(page: Page, login: string) {
  const host = new URL(baseURL).hostname;
  await page.context().addCookies([
    { name: "conveyor_dev", value: login, domain: host, path: "/" },
  ]);
}

// T18-1 P2: the Programme destination reads the tenant's programmes, never a fixture.

test("a created programme renders from the live read", async ({ page, request }) => {
  const name = `E2E programme ${Date.now()}`;
  await invoke(request, "programmes.create", { name });

  await page.goto("/programme");
  // `exact` matters: the page also renders the "Programme definition" section heading.
  await expect(page.getByRole("heading", { name: "Programme", exact: true })).toBeVisible();
  await expect(page.getByRole("cell", { name })).toBeVisible();
  await expect(page.getByText("No programmes in this tenant yet.")).toHaveCount(0);
});

// #848 — the T18 §10 remainder: empty, error and one server refusal beside the happy path.
// The empty state is `fr-test`'s kata/execution tenant, which holds no programme and stays
// empty for the whole suite — dev-b is written to by processes.spec.ts:138.
test("[four-state][empty] an empty tenant says so, never a fixture", async ({ page }) => {
  test.skip(!isDevAuth(), "the deployed suite has one principal; fr-test is a dev seed");
  await as(page, "fr-test");
  await page.goto("/programme");
  await expect(page.getByRole("heading", { name: "Programme", exact: true })).toBeVisible();
  await expect(page.getByText("No programmes in this tenant yet.")).toBeVisible();
  await expect(page.locator("table.table")).toHaveCount(0);
});

test("[four-state][error] a failed programme read is the error panel, with a retry", async ({ page }) => {
  await page.route(/\/api\/actions\/programmes\.list\/invocations/, (route) =>
    route.fulfill({
      status: 500,
      contentType: "application/problem+json",
      body: JSON.stringify({ detail: "forced by the spec" }),
    }),
  );
  await page.goto("/programme");
  const panel = page.locator("div.panel.problem[role=alert]");
  await expect(panel.getByRole("heading", { name: "That did not load" })).toBeVisible();
  await expect(panel).toContainText("forced by the spec");
  await expect(panel.getByRole("button", { name: "Try again" })).toBeVisible();
});

// The engine refuses a second programme with the same name: a 409 from the store, not a
// client-side dedupe. The spec drives the same action the screen's create path uses.
test("a duplicate programme is refused by the server", async ({ request }) => {
  const name = `E2E duplicate ${Date.now()}`;
  await invoke(request, "programmes.create", { name });
  const response = await request.post("/api/actions/programmes.create/invocations", {
    headers: { ...authFor(), "content-type": "application/json" },
    data: { input: { name } },
  });
  expect(response.status()).toBe(409);
  expect(await response.text()).toContain("duplicate");
});

// T20 U5 (#1182): the benefits section names the accountable seat the server resolves, and a
// benefit with no seat in its chain shows the server's own refusal.

/** A benefit profile needs its owner job; create the catalogue chain the action validates. */
async function ownerJob(
  request: Parameters<typeof invoke>[0],
): Promise<string> {
  // `job_catalogue_key_format` is `^[a-z][a-z0-9_]{1,63}$`: a hyphen is a DB CHECK, not a 422.
  const stamp = `${Date.now()}_${Math.floor(Math.random() * 1000)}`;
  const industry = await invoke<{ id: string }>(request, "industries.create", {
    key: `benefit_${stamp}`,
    name: `Benefit industry ${stamp}`,
  });
  const department = await invoke<{ id: string }>(request, "departments.create", {
    name: `Benefit department ${stamp}`,
    industry_id: industry.id,
    ordinal: 1,
    is_primary: true,
  });
  const job = await invoke<{ id: string }>(request, "job_catalogue.create", {
    job_key: `benefit_${stamp}`,
    industry_id: industry.id,
    family: "engineering",
    title: `Benefit owner ${stamp}`,
    departments: [{ department_id: department.id, ordinal: 1, is_primary: true }],
  });
  return job.id;
}

async function createBenefit(
  request: Parameters<typeof invoke>[0],
  programmeId: string,
  reference: string,
): Promise<{ id: string }> {
  const owner = await ownerJob(request);
  return invoke<{ id: string }>(request, "benefits.create", {
    programme_id: programmeId,
    reference,
    description: "fewer handoffs",
    category: "delivery",
    objectives: ["deliver the measured improvement"],
    observable_outcome: "the measured outcome improves",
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
  });
}

test("[four-state][happy] a programme's benefits name their accountable seats", async ({ page, request }) => {
  const tag = Date.now();
  const name = `Benefits programme ${tag}`;
  const programme = await invoke<{ id: string }>(request, "programmes.create", { name });
  // An accountable seat must have a holder: a vacant seat is 409 position_vacant.
  const members = await invoke<{ items: any[] }>(request, "members.list", { limit: 50 });
  const seat = await invoke<{ id: string }>(request, "positions.create", {
    chain: "change",
    scope_kind: "programme",
    scope_id: programme.id,
    holder_user_id: members.items[0].user_id,
    title: `Benefits seat ${tag}`,
  });
  await invoke(request, "raci.assign", {
    subject_kind: "programme",
    subject_id: programme.id,
    letter: "A",
    position_id: seat.id,
  });
  await createBenefit(request, programme.id, `BEN-${tag}`);

  await page.goto(`/programme?programme=${programme.id}`);
  await page.getByTestId("programme-tab-benefits").click();
  await expect(page.getByTestId("programme-benefits")).toContainText(`BEN-${tag}`);
  await expect(page.getByTestId("programme-benefits")).toContainText(`Benefits seat ${tag}`);
});

test("[four-state][refusal] a benefit with no seat in its chain shows the server's refusal", async ({ page, request }) => {
  const tag = Date.now();
  const name = `No seat programme ${tag}`;
  const programme = await invoke<{ id: string }>(request, "programmes.create", { name });
  await createBenefit(request, programme.id, `BEN-${tag}`);
  await page.goto(`/programme?programme=${programme.id}`);
  await page.getByTestId("programme-tab-benefits").click();
  await expect(page.getByTestId("programme-benefits")).toContainText("no_authority_in_chain");
});

// conveyor#1702 D1 — the Wave 2 programme surface. Every fixture is created through the action
// API; the screen renders the server's rows, never a seed count.

test("@verify=D1.1 a tranche renders, and its record sheet binds the review", async ({
  page,
  request,
}) => {
  const tag = Date.now();
  const name = `Tranche programme ${tag}`;
  const programme = await invoke<{ id: string }>(request, "programmes.create", { name });
  await invoke(request, "tranches.create", { programme_id: programme.id, number: 1 });

  await page.goto(`/programme?programme=${programme.id}`);
  await page.getByTestId("programme-tab-tranches").click();
  const table = page.getByTestId("programme-tranches");
  await expect(table).toContainText("1");
  await table.getByRole("button", { name: "Open" }).first().click();
  const record = page.getByTestId("tranche-record");
  await expect(record).toBeVisible();
  await expect(
    record.getByTestId("record-actions").locator("option", { hasText: "tranches.review" }),
  ).toHaveCount(1);
});

test("@verify=D1.2 the benefits map, transitions and measurements render", async ({
  page,
  request,
}) => {
  const tag = Date.now();
  const name = `Map programme ${tag}`;
  const programme = await invoke<{ id: string }>(request, "programmes.create", { name });
  const benefit = await createBenefit(request, programme.id, `BEN-${tag}`);
  // The map's output level resolves to a WBS node of a project in this programme.
  const project = await invoke<{ id: string }>(request, "projects.create", {
    title: `Map project ${tag}`,
    project_type_code: "delivery",
    programme_id: programme.id,
    test_row: true,
  });
  const node = await invoke<{ id: string }>(request, "wbs.create", {
    project_id: project.id,
    kind: "deliverable",
    title: `Map deliverable ${tag}`,
  });
  await invoke(request, "benefits.link", {
    programme_id: programme.id,
    benefit_id: benefit.id,
    output_ref: node.id,
    capability_ref: "delivery capability",
    operational_outcome: `fewer handoffs ${tag}`,
    strategic_objective: "delivery excellence",
    kind: "benefit",
  });
  await invoke(request, "benefits.transition_upsert", {
    benefit_id: benefit.id,
    baseline_measured_at: "2026-11-01T00:00:00Z",
    evidence: { source: "e2e" },
  });
  await invoke(request, "benefits.measure", {
    benefit_id: benefit.id,
    kind: "baseline",
    measured_at: "2026-11-01T00:00:00Z",
    actual_value: 14,
    target_value: 8,
    unit: `handoffs-${tag}`,
    method: "weekly log",
    evidence: { source: "e2e" },
  });

  await page.goto(`/programme?programme=${programme.id}`);
  await page.getByTestId("programme-tab-benefits").click();
  await expect(page.getByTestId("programme-benefits-map")).toContainText(
    `fewer handoffs ${tag}`,
  );
  await expect(page.getByTestId("programme-transitions")).toContainText(benefit.id);
  await expect(page.getByTestId("programme-measurements")).toContainText(`handoffs-${tag}`);
});

test("@verify=D1.3 a tranche review shows the server's gate verbatim", async ({
  page,
  request,
}) => {
  const tag = Date.now();
  const name = `Review programme ${tag}`;
  const programme = await invoke<{ id: string }>(request, "programmes.create", { name });
  await invoke(request, "tranches.create", { programme_id: programme.id, number: 2 });

  await page.goto(`/programme?programme=${programme.id}`);
  await page.getByTestId("programme-tab-tranches").click();
  await page
    .getByTestId("programme-tranches")
    .getByRole("button", { name: "Open" })
    .first()
    .click();
  const record = page.getByTestId("tranche-record");
  await record.getByTestId("record-actions").selectOption("tranches.review");
  const sheet = page.getByTestId("action-sheet");
  await expect(sheet).toBeVisible();
  await sheet.locator("label", { hasText: "decision" }).locator("input").fill("continue");
  await sheet.locator("label", { hasText: "evidence" }).locator("textarea").fill("{}");
  await sheet
    .locator("label", { hasText: "delegation_ref" })
    .locator("input")
    .fill("00000000-0000-4000-8000-000000000001");
  await sheet.getByRole("button", { name: "Invoke" }).click();
  await expect(record.getByTestId("record-problem")).toContainText(/approval/i);
});

test("@verify=D1.4 stakeholder profiles render with their sheet", async ({ page, request }) => {
  const tag = Date.now();
  const name = `Stakeholder programme ${tag}`;
  const programme = await invoke<{ id: string }>(request, "programmes.create", { name });
  await invoke<{ id: string }>(request, "stakeholders.profile_create", {
    programme_id: programme.id,
    name: `Marina ${tag}`,
    importance: "high",
    influence: "high",
    interest: "high",
    exposure: "medium",
    support_level: "supportive",
    support_trend: "improving",
    engagement_target: "keep informed",
  });

  await page.goto(`/programme?programme=${programme.id}`);
  await page.getByTestId("programme-tab-stakeholders").click();
  const table = page.getByTestId("programme-stakeholders");
  await expect(table).toContainText(`Marina ${tag}`);
  await expect(table).toContainText("keep informed");
  await table.getByRole("button", { name: "Open" }).first().click();
  const record = page.getByTestId("stakeholder-record");
  await expect(record).toBeVisible();
  await expect(
    record.getByTestId("record-actions").locator("option", {
      hasText: "stakeholders.profile_update",
    }),
  ).toHaveCount(1);
});

// #2095 UI.10 — the manifest result is read from the live response. The shell loads
// `GET /api/actions`; the Programme destination offers exactly the actions that manifest carries,
// so the test reads the same live response the screen consumed and asserts it.
test("@verify=UI.10 the programme manifest result is read from the live response and asserted", async ({
  page,
  request,
}) => {
  const response = await request.get("/api/actions", { headers: authFor() });
  expect(response.ok()).toBe(true);
  const manifest = (await response.json()) as { actions?: { name: string }[] };
  const names = (manifest.actions ?? []).map((action) => action.name);
  expect(names).toContain("programmes.list");
  expect(names).toContain("programmes.create");

  await page.goto("/programme");
  await expect(page.getByRole("heading", { name: "Programme", exact: true })).toBeVisible();
  // Rendered from that live manifest: the rows or the honest empty state, never a problem panel.
  await expect(page.locator(".problem")).toHaveCount(0);
});

// ── the programme workspace (#2444) ───────────────────────────────────────────────────────
// The index opens one programme at `/programme?programme=<id>`; its tabs read the store's own
// rows. Every fixture is created through the action API; no route is mocked except the one
// manifest that proves an absent read.

async function makeProgramme(
  request: Parameters<typeof invoke>[0],
  name: string,
): Promise<{ id: string }> {
  return invoke<{ id: string }>(request, "programmes.create", { name });
}

async function makeProject(
  request: Parameters<typeof invoke>[0],
  programmeId: string,
  title: string,
): Promise<{ id: string; key: string }> {
  return invoke<{ id: string; key: string }>(request, "projects.create", {
    title,
    project_type_code: "delivery",
    programme_id: programmeId,
    test_row: true,
  });
}

async function openWorkspace(page: Page, id: string): Promise<void> {
  await page.goto(`/programme?programme=${id}`);
  await expect(page.getByTestId("programme-workspace")).toBeVisible({ timeout: 40_000 });
}

test("@verify=programme-workspace-1 the workspace header names its path and its Outputs link carries the programme", async ({
  page,
  request,
}) => {
  const name = `Workspace header ${Date.now()}`;
  const programme = await makeProgramme(request, name);
  await openWorkspace(page, programme.id);
  const header = page.getByTestId("scope-header");
  await expect(header).toContainText(name);
  await expect(header.getByRole("link", { name: "Portfolio" })).toBeVisible();
  await expect(header.getByRole("link", { name: /Open in Outputs/ })).toHaveAttribute(
    "href",
    new RegExp(`/outputs\\?programme=${programme.id}`),
  );
});

test("@verify=programme-workspace-2 a programme row opens that programme's workspace", async ({
  page,
  request,
}) => {
  const tag = Date.now();
  const first = await makeProgramme(request, `Index first ${tag}`);
  const second = await makeProgramme(request, `Index second ${tag}`);
  const project = await makeProject(request, first.id, `Index first project ${tag}`);
  await page.goto("/programme");
  await page.getByRole("button", { name: `Index second ${tag}` }).click();
  await expect(page).toHaveURL(new RegExp(`programme=${second.id}`));
  const workspace = page.getByTestId("programme-workspace");
  await expect(workspace).toBeVisible({ timeout: 40_000 });
  await expect(page.getByTestId("scope-header")).toContainText(`Index second ${tag}`);
  await expect(workspace).not.toContainText(`Index first project ${tag}`);
  expect(project.id).not.toBe(second.id);
});

test("@verify=programme-workspace-3 each tab renders its rows or its named empty state", async ({
  page,
  request,
}) => {
  const programme = await makeProgramme(request, `Empty tabs ${Date.now()}`);
  await openWorkspace(page, programme.id);
  await page.getByTestId("programme-tab-benefits").click();
  await expect(page.getByText("No benefits on this programme yet.")).toBeVisible();
  await page.getByTestId("programme-tab-tranches").click();
  await expect(page.getByText("No tranches on this programme yet.")).toBeVisible();
  await page.getByTestId("programme-tab-stakeholders").click();
  await expect(page.getByText("No stakeholder profile on this programme yet.")).toBeVisible();
  await page.getByTestId("programme-tab-registers").click();
  await expect(page.getByText("No risk is recorded for this programme.")).toBeVisible();
  await page.getByTestId("programme-tab-overview").click();
  await expect(page.getByTestId("programme-health")).toBeVisible();
});

test("@verify=programme-workspace-4 the overview renders the measured metrics projects and pending approvals", async ({
  page,
  request,
}) => {
  const tag = Date.now();
  const programme = await makeProgramme(request, `Overview ${tag}`);
  const project = await makeProject(request, programme.id, `Overview project ${tag}`);
  await createBenefit(request, programme.id, `BEN-OV-${tag}`);
  await invoke(request, "approvals.request", {
    project_id: project.id,
    gate: `overview gate ${tag}`,
    kind: "human_approval",
    description: "the overview spec",
    required_decisions: 1,
  });
  await openWorkspace(page, programme.id);
  // The tile is the server's realised/planned pair, never an authored percentage.
  await expect(page.getByTestId("programme-metrics")).toContainText("0/1", {
    timeout: 40_000,
  });
  await expect(page.getByTestId("programme-project-table")).toContainText(
    `Overview project ${tag}`,
  );
  await expect(page.getByTestId("programme-approvals")).toContainText(
    `overview gate ${tag}`,
  );
});

test("@verify=programme-workspace-5 a programme without a definition-set project says so", async ({
  page,
  request,
}) => {
  const tag = Date.now();
  const programme = await makeProgramme(request, `No P0 ${tag}`);
  await makeProject(request, programme.id, `No P0 project ${tag}`);
  await openWorkspace(page, programme.id);
  await expect(page.getByTestId("programme-definition-set")).toContainText(
    "No definition-set project (key P0) is recorded",
    { timeout: 40_000 },
  );
});

test("@verify=programme-workspace-6 a tranche and its reviews panel render in one tab", async ({
  page,
  request,
}) => {
  const tag = Date.now();
  const programme = await makeProgramme(request, `Tranche tab ${tag}`);
  await invoke(request, "tranches.create", { programme_id: programme.id, number: 1 });
  await openWorkspace(page, programme.id);
  await page.getByTestId("programme-tab-tranches").click();
  await expect(page.getByTestId("programme-tranches")).toContainText("1");
  // A programme with no review yet says so; the panel never invents a decision.
  await expect(page.getByText("No tranche review recorded on this programme yet.")).toBeVisible();
});

test("@verify=programme-workspace-7 a benefit shows its target and latest measurement and a stakeholder its fields", async ({
  page,
  request,
}) => {
  const tag = Date.now();
  const programme = await makeProgramme(request, `Benefit tab ${tag}`);
  await createBenefit(request, programme.id, `BEN-TAB-${tag}`);
  await invoke(request, "stakeholders.profile_create", {
    programme_id: programme.id,
    name: `Workspace stakeholder ${tag}`,
    importance: "high",
    influence: "high",
    interest: "high",
    exposure: "medium",
    support_level: "supportive",
    support_trend: "improving",
    engagement_target: "keep informed",
  });
  await openWorkspace(page, programme.id);
  await page.getByTestId("programme-tab-benefits").click();
  await expect(page.getByTestId("programme-benefits")).toContainText(`BEN-TAB-${tag}`);
  await page.getByTestId("programme-tab-stakeholders").click();
  await expect(page.getByTestId("programme-stakeholders")).toContainText(
    `Workspace stakeholder ${tag}`,
  );
  await expect(page.getByTestId("programme-stakeholders")).toContainText("keep informed");
});

test("@verify=programme-workspace-8 the outputs tab lists the programmes deliverables and its link carries the facet", async ({
  page,
  request,
}) => {
  const tag = Date.now();
  const programme = await makeProgramme(request, `Outputs tab ${tag}`);
  const project = await makeProject(request, programme.id, `Outputs project ${tag}`);
  await invoke(request, "documents.compose", {
    title: `Outputs doc ${tag}`,
    project_id: project.id,
    body: "# outputs tab",
    category: "evidence",
  });
  await invoke(request, "models.create", {
    title: `Outputs model ${tag}`,
    language: "archimate",
    language_version: "3.2",
    project_id: project.id,
  });
  const other = await makeProgramme(request, `Outputs other ${tag}`);
  const otherProject = await makeProject(request, other.id, `Outputs other project ${tag}`);
  await invoke(request, "documents.compose", {
    title: `Outputs other doc ${tag}`,
    project_id: otherProject.id,
    body: "# other",
    category: "evidence",
  });
  await openWorkspace(page, programme.id);
  await page.getByTestId("programme-tab-outputs").click();
  const table = page.getByTestId("programme-deliverables-table");
  await expect(table).toContainText(`Outputs doc ${tag}`, { timeout: 60_000 });
  await expect(table).toContainText(`Outputs model ${tag}`);
  await expect(table).not.toContainText(`Outputs other doc ${tag}`);
  await expect(
    page.getByTestId("scope-header").getByRole("link", { name: /Open in Outputs/ }),
  ).toHaveAttribute("href", new RegExp(`/outputs\\?programme=${programme.id}`));
});

test("@verify=programme-workspace-9 programme-level and project register rows group by kind", async ({
  page,
  request,
}) => {
  const tag = Date.now();
  const programme = await makeProgramme(request, `Registers ${tag}`);
  const project = await makeProject(request, programme.id, `Registers project ${tag}`);
  // A risk is probability, impact, owner, review date and a link (§8.4); the link is a card on
  // the project's own board, which `projects.create` already made.
  const view = await getJson<{ boards: { id: string }[] }>(
    request,
    `/api/projects/${project.id}`,
  );
  const board = await getJson<{
    board: { id: string };
    lists: { list: { id: string; kind: string } }[];
  }>(request, `/api/boards/${view.boards[0].id}`);
  const intake = board.lists.find((lane) => lane.list.kind === "intake")!.list;
  const card = await invoke<{ id: string }>(request, "cards.create", {
    board_id: board.board.id,
    list_id: intake.id,
    name: `Registers card ${tag}`,
    card_type_code: "bug",
  });
  const risk = {
    probability: "low",
    impact: 2,
    meta: { owner: "programme manager" },
    links: { cards: [card.id], requirements: [], decisions: [] },
    review_at: "2027-01-01",
  };
  await invoke(request, "registers.create", {
    programme_id: programme.id,
    kind: "risk",
    code: `R-PRG-${tag}`,
    title: `Programme risk ${tag}`,
    ...risk,
  });
  await invoke(request, "registers.create", {
    project_id: project.id,
    kind: "risk",
    code: `R-PRJ-${tag}`,
    title: `Project risk ${tag}`,
    ...risk,
  });
  await openWorkspace(page, programme.id);
  await page.getByTestId("programme-tab-registers").click();
  const group = page.getByTestId("programme-register-risk");
  await expect(group).toContainText(`Programme risk ${tag}`, { timeout: 60_000 });
  await expect(group).toContainText(`Project risk ${tag}`);
  await expect(group).toContainText(project.key);
});

test("@verify=programme-workspace-10 an absent register read names itself", async ({
  page,
  request,
  context,
}) => {
  const programme = await makeProgramme(request, `Absent registers ${Date.now()}`);
  await context.route("**/api/actions", async (route) => {
    const response = await route.fetch();
    const body = (await response.json()) as { actions: { name: string }[] };
    body.actions = body.actions.filter((action) => action.name !== "registers.list");
    await route.fulfill({ response, json: body });
  });
  await openWorkspace(page, programme.id);
  await page.getByTestId("programme-tab-registers").click();
  await expect(
    page.getByText(
      "registers.list is not in this role's manifest, so the registers are unavailable to your role.",
    ),
  ).toBeVisible();
  await expect(page.getByTestId("programme-register-table")).toHaveCount(0);
});

// #2672 U6.1 — the capability-scope tab: two same-origin public records, no action. The scope
// record is mocked so the shape is fixed; the coverage record is mocked present and absent in
// turn so the measured status, and the honest "not measured" state, are both asserted.

const SCOPE_FIXTURE = {
  schema: "design-scope/v1",
  measured_at: "2026-12-13",
  decisions: ["D80", "D81", "D82", "D83", "D84", "D85", "D86"],
  layers: [
    {
      name: "Strategy",
      purpose: "Mandate, portfolio, programme, benefits and tranches.",
      rows: "programme, portfolio",
      projects: ["T10", "P0"],
    },
  ],
  surfaces: [
    { name: "Leptos web UI", where: "apps/web", stack: "Leptos CSR", contract: "the action registry" },
  ],
  products: [
    { name: "conveyor", role: "the framework's own estate", scope: "the public programme site", note: "the first tenant" },
  ],
  domains: [
    { name: "Organisational management", projects: ["T10", "P0"] },
  ],
  loop: [
    { step: "Baseline", records: "run, approval", note: "the measured baseline" },
  ],
  non_goals: ["Customer care remains the agent platform's product."],
  assessments: [["Programme architecture", "The target architecture", "docs/plans/architecture/programme-architecture.html"]],
};

test("@verify=U6.1 the capability scope renders the envelope with measured status, or not measured when the record is absent", async ({
  page,
  request,
}) => {
  const programme = await makeProgramme(request, `Scope ${Date.now()}`);
  await page.route("**/scope.json", (route) =>
    route.fulfill({ status: 200, contentType: "application/json", body: JSON.stringify(SCOPE_FIXTURE) }),
  );
  await page.route("**/design/data/coverage.json", (route) =>
    route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({
        version: 1,
        projects: [
          { key: "T10", name: "Plan & WBS", status: "built" },
          { key: "P0", name: "Programme definition", status: "live" },
        ],
      }),
    }),
  );

  await page.goto(`/programme?programme=${programme.id}&tab=scope`);
  await expect(page.getByTestId("programme-workspace")).toBeVisible({ timeout: 40_000 });
  const scope = page.getByTestId("programme-scope");
  await expect(scope.getByRole("heading", { name: "Capability scope" })).toBeVisible();
  await expect(scope.getByTestId("scope-layers")).toContainText("Strategy");
  await expect(scope.getByTestId("scope-layers")).toContainText("Plan & WBS");
  await expect(scope.getByTestId("scope-layers")).toContainText("built");
  await expect(scope.getByTestId("scope-surfaces")).toContainText("Leptos web UI");
  await expect(scope.getByTestId("scope-products")).toContainText("conveyor");
  await expect(scope.getByTestId("scope-domains")).toContainText("Organisational management");
  await expect(scope.getByTestId("scope-domains")).toContainText("live");
  await expect(scope.getByTestId("scope-coverage-ribbon")).toContainText("coverage record loaded");

  // The coverage record absent: every status reads "not measured", never green.
  await page.unroute("**/design/data/coverage.json");
  await page.route("**/design/data/coverage.json", (route) =>
    route.fulfill({ status: 404, contentType: "application/problem+json", body: "{}" }),
  );
  await page.goto(`/programme?programme=${programme.id}&tab=scope`);
  await expect(page.getByTestId("programme-workspace")).toBeVisible({ timeout: 40_000 });
  const scopeAbsent = page.getByTestId("programme-scope");
  await expect(scopeAbsent.getByTestId("scope-coverage-ribbon")).toContainText("not measured");
  await expect(scopeAbsent.getByTestId("scope-domains")).toContainText("not measured");
  await expect(scopeAbsent.locator(".pill.ok")).toHaveCount(0);
});
