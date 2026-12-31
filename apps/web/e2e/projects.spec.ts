import { expect, test, type APIRequestContext } from "./fixture";
import { createBoardCard, getJson, invoke } from "./helpers";

// The Projects destination: the index and the project workspace, over real rows. The fixture is
// a real project with one document, one WBS work package and its §5.8 spec; nothing is mocked.

const DOR = {
  independent: { met: true, evidence: "one project, one unit; no blocked-by link" },
  negotiable: { met: true, evidence: "the outcome is fixed; the layout settles at delivery" },
  valuable: { met: true, evidence: "so-that: the story names the benefit, the project page carries the deliverable in one place" },
  estimable: { met: true, evidence: "the baseline and every file are named" },
  small: { met: true, evidence: "one work package, one lane" },
  testable: { met: true, evidence: "every scenario carries a @verify id" },
};

const FEATURE = `Feature: the project workspace

  @verify=projects-spec-1
  Scenario: the work package is listed
    Given a project with one work package
    When the operator opens the Work packages tab
    Then the work package is listed with its spec
`;

let sequence = 0;
function unique(prefix: string): string {
  sequence += 1;
  return `${prefix} ${Date.now()}-${sequence}`;
}

type Fixture = {
  projectId: string;
  name: string;
  cardId: string;
  documentTitle: string;
};

// Built once for the file: the portfolio screen reads every project's WBS sequentially, so a
// project per test would slow the tenant's Portfolio read for every later spec.
let sharedPromise: Promise<Fixture> | null = null;
function shared(request: APIRequestContext): Promise<Fixture> {
  sharedPromise ??= fixture(request);
  return sharedPromise;
}

async function fixture(request: APIRequestContext): Promise<Fixture> {
  const name = unique("e2e project page");
  const board = await createBoardCard(request, name);
  const documentTitle = `${name} brief`;
  await invoke(request, "documents.compose", {
    title: documentTitle,
    project_id: board.projectId,
    body: `# ${name}\n\nThe project brief.`,
    category: "project-brief",
  });
  await invoke(request, "wbs.create", {
    project_id: board.projectId,
    kind: "work_package",
    title: `${name} work package`,
    card_id: board.card.id,
  });
  await invoke(request, "cards.spec_put", {
    card_id: board.card.id,
    story_persona: "project lead",
    story_action: "the project page to carry the work package",
    story_benefit: "the spec is one click from the project",
    feature: FEATURE,
    dor: DOR,
  });
  return { projectId: board.projectId, name, cardId: board.card.id, documentTitle };
}

// @verify=delivery-console-18 — the index lists a project and its workspace is a URL.
test("the index lists a project and opens its workspace", async ({ page, request }) => {
  const data = await shared(request);
  await page.goto("/projects");
  const row = page.getByTestId("projects-row").filter({ hasText: data.name });
  await expect(row).toBeVisible({ timeout: 40_000 });
  await expect(row).toContainText("delivery");
  await row.getByRole("link", { name: data.name }).click();
  await expect(page).toHaveURL(new RegExp(`/projects/${data.projectId}`));
  await expect(page.getByTestId("project-workspace")).toBeVisible();
  await expect(page.getByTestId("project-overview")).toBeVisible({ timeout: 40_000 });
});

// @verify=delivery-console-19 — the Deliverables tab is the register scoped to the project.
test("the Deliverables tab lists only this project's outputs", async ({ page, request }) => {
  const data = await shared(request);
  await page.goto(`/projects/${data.projectId}?tab=deliverables`);
  const table = page.getByTestId("project-deliverables-table");
  await expect(table).toBeVisible({ timeout: 40_000 });
  await expect(table).toContainText(data.documentTitle);
  await expect(
    page
      .getByTestId("project-deliverables")
      .getByRole("link", { name: "Open in Outputs ↗" }),
  ).toHaveAttribute("href", `/outputs?project=${data.projectId}`);
});

// @verify=delivery-console-20 — the Work packages tab opens the stored spec.
test("the Work packages tab opens a stored spec", async ({ page, request }) => {
  const data = await shared(request);
  await page.goto(`/projects/${data.projectId}?tab=work-packages`);
  const row = page.getByTestId("project-wp-row").filter({ hasText: "work package" });
  await expect(row.first()).toBeVisible({ timeout: 40_000 });
  await row.first().getByRole("button", { name: "Open spec" }).click();
  await expect(page.getByTestId("work-package-spec")).toContainText(
    "As a project lead, I want the project page to carry the work package, so that the spec is one click from the project.",
    { timeout: 30_000 },
  );
});

// ── #2513: the Governance and Registers tabs and the expected outputs ────────────────────────

type GovernanceFixture = {
  projectId: string;
  charterAssetId: string;
  riskTitle: string;
  presentCategory: string;
  missingCategory: string;
  documentTitle: string;
};

// A project with a charter (and its pending charter gate), a scope baseline, one risk, a
// document and a recorded expected-output set — all through the real actions. Built once.
let governancePromise: Promise<GovernanceFixture> | null = null;
function governance(request: APIRequestContext): Promise<GovernanceFixture> {
  governancePromise ??= governanceFixture(request);
  return governancePromise;
}

async function governanceFixture(request: APIRequestContext): Promise<GovernanceFixture> {
  const name = unique("e2e governance project");
  const project = await createBoardCard(request, name);
  const view = await getJson<{ project: { version: number } }>(
    request,
    `/api/projects/${project.projectId}`,
  );
  const presentCategory = "project-brief";
  const missingCategory = "closure-report";
  await invoke(
    request,
    "projects.programme_meta",
    { id: project.projectId, meta: { expected_outputs: [presentCategory, missingCategory] } },
    view.project.version,
  );
  const charter = await invoke<{ charter_asset_id: string }>(request, "projects.charter", {
    project_id: project.projectId,
    charter: `# Charter\n\nThe governance fixture charter.`,
  });
  await invoke(request, "baselines.take", { project_id: project.projectId });
  const riskTitle = unique("e2e risk");
  await invoke(request, "registers.create", {
    project_id: project.projectId,
    kind: "risk",
    title: riskTitle,
    probability: "medium",
    impact: 2,
    review_at: "2027-01-15",
    meta: { owner: "delivery lead" },
    links: { cards: [project.card.id], requirements: [], decisions: [] },
  });
  const documentTitle = `${name} brief`;
  await invoke(request, "documents.compose", {
    title: documentTitle,
    project_id: project.projectId,
    body: `# ${name}\n\nThe project brief.`,
    category: presentCategory,
  });
  return {
    projectId: project.projectId,
    charterAssetId: charter.charter_asset_id,
    riskTitle,
    presentCategory,
    missingCategory,
    documentTitle,
  };
}

// @verify=project-workspace-1 — the charter, the gate rail and the baselines from pm.get.
test("the governance tab renders the charter gates and baselines", async ({ page, request }) => {
  const data = await governance(request);
  await page.goto(`/projects/${data.projectId}?tab=governance`);
  const charter = page.getByTestId("project-charter");
  await expect(charter).toBeVisible({ timeout: 40_000 });
  await expect(charter).toContainText(data.charterAssetId.slice(0, 8));
  const gate = page.getByTestId("project-gate-row").filter({ hasText: "charter" });
  await expect(gate.first()).toBeVisible();
  await expect(gate.first()).toContainText("pending");
  const baseline = page.getByTestId("project-baseline-row").filter({ hasText: "scope" });
  await expect(baseline.first()).toBeVisible();
  await expect(baseline.first()).toContainText("not approved");
});

// @verify=project-workspace-2 — a project whose pm.get records no charter, gate or baseline.
test("a project with no charter or gate says so", async ({ page, request }) => {
  const data = await shared(request);
  await page.goto(`/projects/${data.projectId}?tab=governance`);
  await expect(page.getByTestId("project-charter")).toContainText("No charter is recorded", {
    timeout: 40_000,
  });
  await expect(page.getByTestId("project-gates-empty")).toContainText("No gate is recorded");
  await expect(page.getByTestId("project-baselines-empty")).toContainText(
    "No baseline is recorded",
  );
});

// @verify=project-workspace-3 — the rows group by kind and a risk is created through the sheet.
test("register rows group by kind and a new risk is created", async ({ page, request }) => {
  const data = await governance(request);
  await page.goto(`/projects/${data.projectId}?tab=registers`);
  const riskGroup = page.getByTestId("project-register-risk");
  await expect(riskGroup).toBeVisible({ timeout: 40_000 });
  await expect(riskGroup).toContainText(data.riskTitle);

  const newTitle = unique("e2e sheet risk");
  await page.getByTestId("project-register-create").click();
  const sheet = page.getByTestId("action-sheet");
  await expect(sheet).toBeVisible();
  // §8.4: a managed risk is probability, impact, an owner (meta.owner), a review date and a link.
  await sheet.getByLabel("kind").fill("risk");
  await sheet.getByLabel("title").fill(newTitle);
  await sheet.getByLabel("probability", { exact: true }).fill("high");
  await sheet.getByLabel("impact", { exact: true }).fill("3");
  await sheet.getByLabel("review_at").fill("2027-02-01");
  await sheet
    .getByLabel("links")
    .fill(JSON.stringify({ cards: [data.projectId], requirements: [], decisions: [] }));
  await sheet.getByLabel("meta").fill(JSON.stringify({ owner: "delivery lead" }));
  await sheet.getByRole("button", { name: "Invoke" }).click();
  await expect(sheet.getByRole("status")).toContainText("ok · request", { timeout: 30_000 });
  await sheet.getByRole("button", { name: "Close" }).click();
  await expect(page.getByTestId("project-register-risk")).toContainText(newTitle, {
    timeout: 30_000,
  });
});

// @verify=project-workspace-4 — the manifest that strips the register reads/writes names them.
test("an absent register read or write names itself", async ({ page, request }) => {
  const data = await governance(request);
  await page.route(/\/api\/actions$/, async (route) => {
    const response = await route.fetch();
    const body = (await response.json()) as { actions: { name: string }[] };
    body.actions = body.actions.filter(
      (action) => action.name !== "registers.list" && action.name !== "registers.create",
    );
    await route.fulfill({ response, json: body });
  });
  await page.goto(`/projects/${data.projectId}?tab=registers`);
  await expect(page.getByTestId("registers-unavailable")).toContainText(
    "registers.list is not in this role's manifest",
    { timeout: 40_000 },
  );
  await expect(page.getByTestId("registers-write-unavailable")).toContainText(
    "registers.create is not in this role's manifest",
  );
});

// @verify=project-workspace-5 — an expected category is present in the register or named missing.
test("an expected category is present or named missing", async ({ page, request }) => {
  const data = await governance(request);
  await page.goto(`/projects/${data.projectId}?tab=deliverables`);
  const block = page.getByTestId("project-expected-outputs");
  await expect(block).toBeVisible({ timeout: 40_000 });
  const present = block.getByTestId("project-expected-row").filter({ hasText: data.presentCategory });
  await expect(present.first()).toContainText("present");
  const missing = block.getByTestId("project-expected-row").filter({ hasText: data.missingCategory });
  await expect(missing.first()).toContainText("missing");
});

// @verify=project-workspace-6 — the overview strip names the pending gate and the baseline state.
test("the overview names the pending gates and baseline state", async ({ page, request }) => {
  const data = await governance(request);
  await page.goto(`/projects/${data.projectId}?tab=overview`);
  const readiness = page.getByTestId("project-gate-readiness");
  await expect(readiness).toBeVisible({ timeout: 40_000 });
  await expect(readiness.getByTestId("gate-readiness-gates")).toContainText("charter");
  await expect(readiness.getByTestId("gate-readiness-baselines")).toContainText("scope");
  await expect(readiness.getByTestId("gate-readiness-baselines")).toContainText("not approved");
});

// ── #2726: the index creates, edits and moves a project through its lifecycle ────────────────

// @verify=PL1.1 — a new project is created from the index through the schema action sheet.
test("@verify=PL1.1 a new project is created from the index and appears from the server read", async ({ page }) => {
  const title = unique("e2e index project");
  await page.goto("/projects");
  const create = page.getByTestId("project-new");
  await expect(create).toBeVisible({ timeout: 40_000 });
  await create.click();

  const sheet = page.getByTestId("action-sheet");
  await expect(sheet).toBeVisible();
  await sheet.getByLabel("title").fill(title);
  await sheet.getByRole("button", { name: "Invoke" }).click();
  await expect(sheet.getByRole("status")).toContainText("ok · request", { timeout: 30_000 });
  await sheet.getByRole("button", { name: "Close" }).click();

  // The row is not inserted optimistically: it comes from the index's refetched server read.
  const row = page.getByTestId("projects-row").filter({ hasText: title });
  await expect(row).toBeVisible({ timeout: 40_000 });
});

// @verify=PL1.2 — pause records through the sheet and an illegal transition shows the server's
// refusal verbatim.
test("@verify=PL1.2 a lifecycle transition is recorded and an illegal transition shows the server refusal", async ({ page, request }) => {
  const title = unique("e2e lifecycle project");
  const created = await invoke<{ id: string; status: string }>(request, "projects.create", {
    title,
    project_type_code: "delivery",
    test_row: true,
  });
  expect(created.status).toBe("active");

  await page.goto("/projects");
  const row = page.getByTestId("projects-row").filter({ hasText: title });
  await expect(row).toBeVisible({ timeout: 40_000 });
  await expect(row).toContainText("active");

  // Pause from the row: the sheet invokes projects.pause bound to this id.
  await row.getByTestId("project-pause").click();
  const sheet = page.getByTestId("action-sheet");
  await expect(sheet).toBeVisible();
  await expect(sheet.getByTestId("sheet-binding")).toContainText(created.id);
  await sheet.getByRole("button", { name: "Invoke" }).click();
  await expect(sheet.getByRole("status")).toContainText("ok · request", { timeout: 30_000 });
  await sheet.getByRole("button", { name: "Close" }).click();
  await expect(row).toContainText("paused", { timeout: 30_000 });
  await expect(row.getByTestId("project-activate")).toBeVisible({ timeout: 30_000 });

  // An illegal transition: open Activate on the paused row, move the project to active behind the
  // open sheet, then invoke. The server's 409 sentence is rendered verbatim in the sheet.
  await row.getByTestId("project-activate").click();
  const stale = page.getByTestId("action-sheet");
  await expect(stale).toBeVisible();
  await invoke(request, "projects.activate", { id: created.id });
  await stale.getByRole("button", { name: "Invoke" }).click();
  await expect(stale.getByRole("alert")).toContainText(
    `project ${created.id} is active; only a draft or paused project can be activated`,
    { timeout: 30_000 },
  );
});

// The Edit control opens projects.update bound to the row's id and version, and the refetch
// shows the server's new name.
test("the Edit control updates a project through the schema sheet", async ({ page, request }) => {
  const title = unique("e2e index edit");
  const project = await createBoardCard(request, title);
  const renamed = unique("e2e index renamed");

  await page.goto("/projects");
  const row = page.getByTestId("projects-row").filter({ hasText: title });
  await expect(row).toBeVisible({ timeout: 40_000 });
  await row.getByTestId("project-edit").click();

  const sheet = page.getByTestId("action-sheet");
  await expect(sheet).toBeVisible();
  await expect(sheet.getByTestId("sheet-binding")).toContainText(project.projectId);
  await sheet.getByLabel("name").fill(renamed);
  await sheet.getByRole("button", { name: "Invoke" }).click();
  await expect(sheet.getByRole("status")).toContainText("ok · request", { timeout: 30_000 });
  await sheet.getByRole("button", { name: "Close" }).click();

  await expect(page.getByTestId("projects-row").filter({ hasText: renamed })).toBeVisible({
    timeout: 30_000,
  });
});

// @verify=ASKTYPE.17 — a draft without a type says what it needs; the type is chosen by its name in
// the New project form's list, and then the page offers the activation.
test.only("@verify=ASKTYPE.17 a project without a type gets one on its own page", async ({ page, request }) => {
  const title = unique("e2e needs a type");
  const created = await invoke<{ id: string }>(request, "projects.draft", { title, test_row: true });

  await page.goto("/projects");
  const row = page.getByTestId("projects-row").filter({ hasText: title });
  await expect(row).toContainText("needs a type", { timeout: 40_000 });
  await page.goto(`/projects/${created.id}`);
  const save = page.getByTestId("project-type-save");
  await expect(save).toBeDisabled({ timeout: 40_000 });
  await page.getByLabel("Project type").selectOption("delivery");
  console.log(`SHOT 10-type-chosen ${(await page.screenshot()).toString("base64")} END`);
  await save.click();
  await expect(save).toHaveCount(0, { timeout: 30_000 });

  const draft = page.getByTestId("project-draft");
  await expect(draft).toContainText("It starts when somebody activates it");
  await expect(page.getByText("draft · Build something new")).toBeVisible();
  console.log(`SHOT 11-draft ${(await page.screenshot()).toString("base64")} END`);
  await draft.getByTestId("project-activate").click();
  await expect(draft).toHaveCount(0, { timeout: 30_000 });
});

// The manifest decides which index controls exist: an action absent from /api/actions is not
// rendered.
test("the index hides project controls absent from the manifest", async ({ page, request }) => {
  const title = unique("e2e index manifest");
  await createBoardCard(request, title);
  const hidden = [
    "projects.create",
    "projects.update",
    "projects.activate",
    "projects.pause",
    "projects.archive",
    "projects.close",
  ];
  await page.route(/\/api\/actions$/, async (route) => {
    const response = await route.fetch();
    const body = (await response.json()) as { actions: { name: string }[] };
    body.actions = body.actions.filter((action) => !hidden.includes(action.name));
    await route.fulfill({ response, json: body });
  });

  await page.goto("/projects");
  const row = page.getByTestId("projects-row").filter({ hasText: title });
  await expect(row).toBeVisible({ timeout: 40_000 });
  await expect(page.getByTestId("project-new")).toHaveCount(0);
  await expect(row.getByTestId("project-edit")).toHaveCount(0);
  await expect(row.getByTestId("project-activate")).toHaveCount(0);
  await expect(row.getByTestId("project-pause")).toHaveCount(0);
  await expect(row.getByTestId("project-archive")).toHaveCount(0);
  await expect(row.getByTestId("project-close")).toHaveCount(0);
});
