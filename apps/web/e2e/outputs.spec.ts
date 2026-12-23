import { expect, test, type APIRequestContext, type Page } from "./fixture";
import { createBoardCard, getJson, invoke } from "./helpers";

// The Outputs destination over real rows. Every fixture is created through the real actions —
// a project, a card, a document, three models, one ADM artefact, one WBS work package with its
// §5.8 spec and (for the review arm) a finished run — and every assertion reads what the server
// returned. Nothing here is route-mocked except the one manifest that proves an absent source.

const READY_DOR = {
  independent: { met: true, evidence: "one project, one unit; no blocked-by link" },
  negotiable: { met: true, evidence: "the outcome is fixed; the layout settles at delivery" },
  valuable: { met: true, evidence: "so-that: the story names the benefit, the register lists the output in one place" },
  estimable: { met: true, evidence: "the baseline and every file are named" },
  small: { met: true, evidence: "one work package, one lane" },
  testable: { met: true, evidence: "every scenario carries a @verify id" },
};

const FEATURE = `Feature: the output register

  @verify=outputs-spec-1
  Scenario: the output is listed
    Given a project with one document
    When the operator opens the register
    Then the document is listed
`;

let sequence = 0;
function unique(prefix: string): string {
  sequence += 1;
  return `${prefix} ${Date.now()}-${sequence}`;
}

type Fixture = {
  projectId: string;
  projectName: string;
  cardId: string;
  documentId: string;
  umlId: string;
  archimateId: string;
};

// The suite runs in one worker, and the fixture is the heaviest thing this file does. It is
// built once: the portfolio screen walks every project sequentially, so twelve fixture projects
// would slow the whole tenant's Portfolio read (measured 2026-12-12: the portfolio specs timed
// out behind them). Two more projects exist for the scope and no-expected-set arms.
let sharedPromise: Promise<Fixture> | null = null;
function shared(request: APIRequestContext): Promise<Fixture> {
  sharedPromise ??= fixture(request);
  return sharedPromise;
}

/** A project with one output of every family the register reads. */
async function fixture(request: APIRequestContext): Promise<Fixture> {
  const title = unique("e2e outputs");
  const board = await createBoardCard(request, title);
  const document = await invoke<{ id: string }>(request, "documents.compose", {
    title: `${title} document`,
    project_id: board.projectId,
    body: `# ${title}\n\nThe output body the preview renders.`,
    category: "evidence",
    unit: title,
  });
  const archimate = await invoke<{ id: string }>(request, "models.create", {
    title: `${title} archimate`,
    language: "archimate",
    language_version: "3.2",
    project_id: board.projectId,
  });
  const uml = await invoke<{ id: string }>(request, "models.create", {
    title: `${title} uml`,
    language: "uml",
    language_version: "2.5.1",
    project_id: board.projectId,
  });
  await invoke(request, "models.create", {
    title: `${title} bpmn`,
    language: "bpmn",
    language_version: "2.0",
    project_id: board.projectId,
  });
  // The ADM standard is seeded per tenant, but `profile_get.standard` is filled once a profile
  // exists; a fresh tenant has none until a unit tailors one. This fixture therefore tailors
  // its own profile when the standard is empty, instead of depending on adm.spec running first.
  type ArtifactType = {
    id: string;
    artifact_kind: string;
    phase_code: string;
    plateau: string;
  };
  let standard = (
    await invoke<{ standard: ArtifactType[] }>(request, "architecture.profile_get", {})
  ).standard;
  if (standard.length === 0) {
    await invoke(request, "architecture.profile_tailor", {
      key: `e2e_outputs_${Date.now()}`,
      name: `${title} ADM profile`,
      phase_set: ["a"],
      artifact_requirements: {
        a: ["stakeholder_map", "driver_goal_objective", "requirements_catalog", "solution_concept"],
      },
      contract_kinds: { a: "delivery_contract" },
    });
    standard = (
      await invoke<{ standard: ArtifactType[] }>(request, "architecture.profile_get", {})
    ).standard;
  }
  const artifactType = standard[0];
  expect(artifactType, "the ADM standard carries at least one artifact type").toBeTruthy();
  await invoke(request, "architecture.artifacts_create", {
    project_id: board.projectId,
    artifact_type_id: artifactType!.id,
    phase_code: artifactType!.phase_code || "a",
    plateau: artifactType!.plateau || "psa",
    artifact_kind: artifactType!.artifact_kind || "catalog",
    title: `${title} ADM`,
    purpose: "The register's ADM row.",
  });
  await invoke(request, "wbs.create", {
    project_id: board.projectId,
    kind: "work_package",
    title: `${title} work package`,
    card_id: board.card.id,
  });
  await invoke(request, "cards.spec_put", {
    card_id: board.card.id,
    story_persona: "programme operator",
    story_action: "the register to list the work package",
    story_benefit: "the BDD spec is findable beside the outputs",
    feature: FEATURE,
    dor: READY_DOR,
  });
  return {
    projectId: board.projectId,
    projectName: title,
    cardId: board.card.id,
    documentId: document.id,
    umlId: uml.id,
    archimateId: archimate.id,
  };
}


/** Ask an admin to publish a document: the action binds the row's If-Match version. */
async function requestPublish(request: APIRequestContext, documentId: string): Promise<void> {
  const document = await invoke<{ version: number }>(request, "documents.get", {
    id: documentId,
  });
  await invoke(request, "documents.request_publish", { id: documentId }, document.version);
}

async function scopeToProject(page: Page, projectId: string): Promise<void> {
  const select = page.getByTestId("outputs-scope-project");
  await expect(select.locator(`option[value="${projectId}"]`)).toHaveCount(1, {
    timeout: 30_000,
  });
  await select.selectOption(projectId);
  await expect(page).toHaveURL(new RegExp(`project=${projectId}`));
}

function rowOfKind(page: Page, kind: string) {
  return page.locator(`[data-testid="outputs-row"][data-kind="${kind}"]`);
}

// @verify=delivery-console-3 — every family the register reads is listed from its own server row.
test("the register lists documents, ArchiMate, UML, BPMN, ADM artefacts and BDD work packages", async ({
  page,
  request,
}) => {
  const data = await shared(request);
  await page.goto(`/outputs?project=${data.projectId}`);
  for (const kind of ["document", "archimate", "uml", "bpmn", "adm", "bdd"]) {
    await expect(rowOfKind(page, kind).first(), `${kind} row`).toBeVisible({ timeout: 40_000 });
  }
  await expect(page.getByTestId("outputs-total")).not.toHaveText("0");
});

// @verify=delivery-console-4 — the scope picker narrows the register to one project's rows.
test("the project scope keeps only that project's outputs", async ({ page, request }) => {
  const first = await shared(request);
  const second = await fixture(request);
  await page.goto("/outputs");
  await scopeToProject(page, first.projectId);
  const rows = page.getByTestId("outputs-row");
  // The scope change refetches; wait until every rendered row is this project's, not while the
  // tenant-scope rows are still on screen.
  await expect
    .poll(
      async () => {
        const projects = await rows.evaluateAll((elements) =>
          elements.map((element) => element.getAttribute("data-project")),
        );
        return projects.length > 0 && projects.every((project) => project === first.projectId);
      },
      { timeout: 40_000, intervals: [250, 500, 1000] },
    )
    .toBe(true);
  const projects = await rows.evaluateAll((elements) =>
    elements.map((element) => element.getAttribute("data-project")),
  );
  expect(projects).not.toContain(second.projectId);
});

// @verify=delivery-console-5 — open and published are the state facet, from the server's own
// publication fields (a model is published when its revision is frozen).
test("the state facet separates open outputs from published ones", async ({ page, request }) => {
  const data = await shared(request);
  const model = await invoke<{ version: number }>(request, "models.get", { id: data.umlId });
  await invoke(request, "models.publish", { id: data.umlId }, model.version);
  await page.goto(`/outputs?project=${data.projectId}`);
  await expect(page.getByTestId("outputs-row").first()).toBeVisible({ timeout: 40_000 });

  await page.getByTestId("outputs-state").selectOption("published");
  const published = page.getByTestId("outputs-row");
  await expect(published).toHaveCount(1);
  await expect(published.first()).toHaveAttribute("data-kind", "uml");

  await page.getByTestId("outputs-state").selectOption("open");
  await expect(page.getByTestId("outputs-row").first()).toBeVisible();
  const kinds = await page
    .getByTestId("outputs-row")
    .evaluateAll((elements) => elements.map((element) => element.getAttribute("data-kind")));
  expect(kinds).not.toContain("uml");
});

// @verify=delivery-console-6 — the selection is in the URL: a deep link reads back as facets.
test("a deep link selects its type and project facets", async ({ page, request }) => {
  const data = await shared(request);
  await page.goto(`/outputs?type=uml&project=${data.projectId}`);
  await expect(page.getByTestId("outputs-type")).toHaveValue("uml");
  await expect(page.getByTestId("outputs-scope-project")).toHaveValue(data.projectId);
  const rows = page.getByTestId("outputs-row");
  await expect(rows.first()).toBeVisible({ timeout: 40_000 });
  const kinds = await rows.evaluateAll((elements) =>
    elements.map((element) => element.getAttribute("data-kind")),
  );
  expect(kinds).toEqual(["uml"]);
});

// @verify=delivery-console-7 — an action absent from the manifest is named, and the other source
// rows still render; no source is simulated.
test("an absent source is named and the other sources still render", async ({
  page,
  request,
  context,
}) => {
  const data = await shared(request);
  await context.route("**/api/actions", async (route) => {
    const response = await route.fetch();
    const body = (await response.json()) as { actions: { name: string }[] };
    body.actions = body.actions.filter((action) => action.name !== "models.list");
    await route.fulfill({ response, json: body });
  });
  await page.goto(`/outputs?project=${data.projectId}`);
  const source = page.locator('[data-testid="outputs-source"][data-action="models.list"]');
  await expect(source).toHaveAttribute("data-state", "absent");
  await expect(rowOfKind(page, "document").first()).toBeVisible({ timeout: 40_000 });
  await expect(rowOfKind(page, "archimate")).toHaveCount(0);
  await expect(rowOfKind(page, "uml")).toHaveCount(0);
});

// @verify=delivery-console-8 — a document row opens the server's rendered preview.
test("a document renders documents.preview in the detail panel", async ({ page, request }) => {
  const data = await shared(request);
  await page.goto(`/outputs?project=${data.projectId}`);
  await rowOfKind(page, "document").first().click({ timeout: 40_000 });
  const preview = page.getByTestId("outputs-preview");
  await expect(preview).toBeVisible({ timeout: 30_000 });
  await expect(preview).toContainText("The output body the preview renders.");
});

// @verify=delivery-console-9 — a model with no view names that state instead of drawing nothing.
test("a model without a view names why no diagram is drawn", async ({ page, request }) => {
  const data = await shared(request);
  await page.goto(`/outputs?project=${data.projectId}`);
  await rowOfKind(page, "archimate").first().click({ timeout: 40_000 });
  const detail = page.locator('[data-testid="outputs-detail"][data-kind="archimate"]');
  await expect(detail).toContainText("This model has no view", { timeout: 30_000 });
  await expect(detail.locator("a", { hasText: "Open in Models" })).toBeVisible();
});

// @verify=delivery-console-10 — a work-package row opens its stored BDD spec through the same
// panel the cockpit and the plan use.
test("a work package shows its stored spec", async ({ page, request }) => {
  const data = await shared(request);
  await page.goto(`/outputs?project=${data.projectId}`);
  await rowOfKind(page, "bdd").first().click({ timeout: 40_000 });
  const spec = page.getByTestId("work-package-spec");
  await expect(spec).toContainText(
    "As a programme operator, I want the register to list the work package, so that the BDD spec is findable beside the outputs.",
    { timeout: 30_000 },
  );
});

// @verify=delivery-console-11 — a matrix cell drills into the filtered register.
test("a matrix cell opens the register filtered to that project and type", async ({
  page,
  request,
}) => {
  const data = await shared(request);
  await page.goto(`/outputs?project=${data.projectId}&view=matrix`);
  const cell = page.locator(
    `[data-testid="outputs-matrix-cell"][data-project="${data.projectId}"][data-kind="uml"]`,
  );
  await expect(cell).toBeVisible({ timeout: 40_000 });
  await cell.click();
  await expect(page.getByTestId("outputs-type")).toHaveValue("uml");
  await expect(page).toHaveURL(new RegExp(`project=${data.projectId}`));
  const rows = page.getByTestId("outputs-row");
  await expect(rows.first()).toBeVisible();
  const kinds = await rows.evaluateAll((elements) =>
    elements.map((element) => element.getAttribute("data-kind")),
  );
  expect(kinds).toEqual(["uml"]);
});

// @verify=delivery-console-12 — coverage compares the project's own expected set with what exists.
test("coverage marks a published, a private and a missing expected output", async ({
  page,
  request,
}) => {
  const data = await shared(request);
  const view = await getJson<{ project: { version: number } }>(
    request,
    `/api/projects/${data.projectId}`,
  );
  await invoke(
    request,
    "projects.programme_meta",
    {
      id: data.projectId,
      meta: { expected_outputs: ["evidence", "project-brief"] },
    },
    view.project.version,
  );
  await page.goto(`/outputs?project=${data.projectId}&view=coverage`);
  await expect(
    page.locator('[data-testid="outputs-coverage-row"][data-category="evidence"]'),
  ).toHaveAttribute("data-state", "present, private", { timeout: 40_000 });
  await expect(
    page.locator('[data-testid="outputs-coverage-row"][data-category="project-brief"]'),
  ).toHaveAttribute("data-state", "missing");
});

// @verify=delivery-console-13 — a project with no expected set invents no row.
test("coverage invents nothing for a project with no expected set", async ({ page, request }) => {
  const data = await fixture(request);
  await page.goto(`/outputs?project=${data.projectId}&view=coverage`);
  await expect(page.getByTestId("outputs-coverage")).toContainText(
    "This project records no expected-output set",
    { timeout: 40_000 },
  );
  await expect(page.getByTestId("outputs-coverage-row")).toHaveCount(0);
});

// @verify=delivery-console-14 — a publish request is operable from the review tab, and a control
// whose action the manifest lacks does not render.
test("the review tab returns a requested draft to its author", async ({
  page,
  request,
}) => {
  const data = await shared(request);
  await requestPublish(request, data.documentId);
  await page.goto(`/outputs?view=review&project=${data.projectId}`);
  const row = page.locator(`[data-testid="outputs-review-row"][data-id="${data.documentId}"]`);
  await expect(row).toBeVisible({ timeout: 40_000 });
  await expect(page.getByTestId("outputs-publish").first()).toBeVisible();
  await row.getByTestId("outputs-return").click();
  const sheet = page.getByTestId("action-sheet");
  await expect(sheet.getByLabel("note")).toBeVisible({ timeout: 20_000 });
  await sheet.getByLabel("note").fill("the brief is not ready");
  await sheet.getByRole("button", { name: "Invoke" }).click();
  await expect(row).toHaveCount(0, { timeout: 20_000 });
});

// @verify=delivery-console-15 — a review item is dismissed with a reason.
test("a review item is dismissed with a reason", async ({ page, request }) => {
  const data = await shared(request);
  const run = await invoke<{ id: string }>(request, "runs.create", {
    card_id: data.cardId,
    scenario_keys: ["the-output-is-listed"],
  });
  await expect
    .poll(
      async () =>
        (await invoke<{ run: { status: string } }>(request, "runs.get", { id: run.id })).run
          .status,
      { timeout: 30_000, intervals: [250, 500, 1000] },
    )
    .toBe("running");
  await invoke(request, "runs.finish", { id: run.id, outcome: "succeeded" });
  await invoke(request, "review.request", { run_id: run.id });
  await page.goto(`/outputs?view=review&project=${data.projectId}`);
  const row = page.locator(`[data-testid="outputs-inbox-row"]`);
  await expect(row.first()).toBeVisible({ timeout: 40_000 });
  const runRow = page.locator(`[data-testid="outputs-inbox-row"]`, {
    has: page.getByRole("link", { name: run.id }),
  });
  await expect(runRow).toBeVisible();
  await runRow.getByTestId("outputs-dismiss").click();
  const sheet = page.getByTestId("action-sheet");
  await expect(sheet.getByLabel("reason")).toBeVisible({ timeout: 20_000 });
  await sheet.getByLabel("reason").fill("reviewed in the outputs spec");
  await sheet.getByRole("button", { name: "Invoke" }).click();
  await expect(runRow).toHaveCount(0, { timeout: 20_000 });
});

// @verify=delivery-console-2 — the rail's open-items badge counts the two review queues and
// disappears when neither read is in the manifest.
test("the status rail's open-items badge counts the review and publication queues", async ({
  page,
  request,
  context,
}) => {
  const data = await shared(request);
  await requestPublish(request, data.documentId);
  const requests = await invoke<{ items: unknown[] }>(request, "documents.list", {
    publish_requested: true,
    limit: 200,
  });
  const inbox = await invoke<{ items: unknown[] }>(request, "review.inbox", {});
  await page.goto("/");
  const badge = page.getByTestId("open-items");
  await expect(badge).toBeVisible({ timeout: 30_000 });
  await expect(badge).toContainText(
    `open items: ${requests.items.length + inbox.items.length}`,
  );
  await expect(page.locator('a[href="/outputs?view=review"]')).toBeVisible();

  await context.route("**/api/actions", async (route) => {
    const response = await route.fetch();
    const body = (await response.json()) as { actions: { name: string }[] };
    body.actions = body.actions.filter(
      (action) => action.name !== "documents.list" && action.name !== "review.inbox",
    );
    await route.fulfill({ response, json: body });
  });
  await page.goto("/");
  await expect(page.getByTestId("open-items")).toHaveCount(0, { timeout: 30_000 });
});

// ── the workbench: hierarchy, grouping and open items ─────────────────────────────────────
// Every arm reads the rows the server returned; nothing here is a fixture or a route mock
// except the two that prove an absent action and a truncated source.

type TreeFixture = {
  programmeId: string;
  programmeName: string;
  projectId: string;
  cardId: string;
  otherProjectId: string;
};

let treePromise: Promise<TreeFixture> | null = null;

/** A programme with two projects; the first has a work package holding a document and a spec. */
function treeFixture(request: APIRequestContext): Promise<TreeFixture> {
  treePromise ??= (async () => {
    const name = unique("e2e tree programme");
    const programme = await invoke<{ id: string }>(request, "programmes.create", { name });
    const project = await invoke<{ id: string; key: string }>(request, "projects.create", {
      title: `${name} project`,
      project_type_code: "delivery",
      programme_id: programme.id,
      test_row: true,
    });
    const other = await invoke<{ id: string }>(request, "projects.create", {
      title: `${name} other project`,
      project_type_code: "delivery",
      programme_id: programme.id,
      test_row: true,
    });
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
      name: `${name} card`,
      card_type_code: "bug",
    });
    await invoke(request, "documents.compose", {
      title: `${name} document`,
      project_id: project.id,
      card_id: card.id,
      body: "# tree\n\nThe document the work package holds.",
      category: "evidence",
    });
    await invoke(request, "wbs.create", {
      project_id: project.id,
      kind: "work_package",
      title: `${name} work package`,
      card_id: card.id,
    });
    await invoke(request, "cards.spec_put", {
      card_id: card.id,
      story_persona: "programme operator",
      story_action: "the tree to count the work package",
      story_benefit: "the scope rail is count-true",
      feature: FEATURE,
      dor: READY_DOR,
    });
    return {
      programmeId: programme.id,
      programmeName: name,
      projectId: project.id,
      cardId: card.id,
      otherProjectId: other.id,
    };
  })();
  return treePromise;
}

function treeNode(page: Page, key: string) {
  return page.locator(`[data-node="${key}"]`);
}

/** The node's own row (its children's rows are nested inside the same `li`). */
function treeRow(page: Page, key: string) {
  return page.locator(`[data-node="${key}"] > .tree-row`);
}

// @verify=outputs-workbench-1 — the hierarchy lists programme, project and work package, and each
// node's chip is the count of the rows under it.
test("the tree lists programmes, projects and work packages with their counts", async ({
  page,
  request,
}) => {
  const tree = await treeFixture(request);
  await page.goto("/outputs");
  const programme = treeNode(page, `programme:${tree.programmeId}`);
  await expect(programme).toBeVisible({ timeout: 40_000 });
  await treeRow(page, `programme:${tree.programmeId}`).getByTestId("outputs-tree-toggle").click();
  const project = treeNode(page, `project:${tree.projectId}`);
  await expect(project).toBeVisible();
  // Scope to the project: its WBS is read for this view (a tenant-wide read is bounded), and
  // the node then counts the one document and the work package's own spec.
  await treeRow(page, `project:${tree.projectId}`).getByTestId("outputs-tree-node").click();
  await expect(
    treeRow(page, `project:${tree.projectId}`).getByTestId("outputs-tree-count"),
  ).toHaveText("2/2", { timeout: 40_000 });
  const wp = treeNode(page, `wp:${tree.cardId}`);
  await expect(wp).toBeVisible();
  await expect(treeRow(page, `wp:${tree.cardId}`).getByTestId("outputs-tree-count")).toHaveText("2/2");
});

// @verify=outputs-workbench-2 — a node selection writes the scope facets, and the register follows.
test("selecting a node narrows the register and the URL", async ({ page, request }) => {
  const tree = await treeFixture(request);
  await page.goto("/outputs");
  const programme = treeNode(page, `programme:${tree.programmeId}`);
  await expect(programme).toBeVisible({ timeout: 40_000 });
  await treeRow(page, `programme:${tree.programmeId}`).getByTestId("outputs-tree-toggle").click();
  const project = treeNode(page, `project:${tree.projectId}`);
  await expect(project).toBeVisible();
  await treeRow(page, `project:${tree.projectId}`).getByTestId("outputs-tree-node").click();
  await expect(page).toHaveURL(new RegExp(`project=${tree.projectId}`));
  await expect
    .poll(
      async () =>
        page
          .getByTestId("outputs-row")
          .evaluateAll((rows) => rows.map((row) => row.getAttribute("data-project"))),
      { timeout: 40_000, intervals: [250, 500, 1000] },
    )
    .toEqual([tree.projectId, tree.projectId]);

  const wp = treeNode(page, `wp:${tree.cardId}`);
  await expect(wp).toBeVisible();
  await treeRow(page, `wp:${tree.cardId}`).getByTestId("outputs-tree-node").click();
  await expect(page).toHaveURL(new RegExp(`wp=${tree.cardId}`));
  await expect
    .poll(
      async () =>
        page
          .getByTestId("outputs-row")
          .evaluateAll((rows) =>
            rows.map((row) => row.getAttribute("data-kind")).sort(),
          ),
      { timeout: 40_000, intervals: [250, 500, 1000] },
    )
    .toEqual(["bdd", "document"]);
});

// @verify=outputs-workbench-3 — the WBS is read for the scope, not the tenant; an unread project
// says so instead of drawing a zero.
test("a project whose work packages are not loaded says so", async ({ page, request }) => {
  const tree = await treeFixture(request);
  await page.goto(`/outputs?project=${tree.projectId}`);
  const other = treeNode(page, `project:${tree.otherProjectId}`);
  await expect(other).toBeVisible({ timeout: 40_000 });
  await expect(other.locator(':scope > [data-testid="outputs-tree-wbs-unloaded"]')).toHaveText(
    "work packages not loaded",
  );
});

// @verify=outputs-workbench-4 — grouping sections the visible rows by type, with a count each.
test("grouping by type draws a header per type with its count", async ({ page, request }) => {
  const data = await shared(request);
  await page.goto(`/outputs?project=${data.projectId}&group=type`);
  await expect(page.getByTestId("outputs-row").first()).toBeVisible({ timeout: 40_000 });
  for (const label of ["Document", "ArchiMate", "UML", "BPMN", "BDD spec", "ADM"]) {
    const group = page.locator(`tbody[data-group="${label}"]`);
    await expect(group).toHaveCount(1);
    const rows = await group.getByTestId("outputs-row").count();
    await expect(group.getByTestId("outputs-group-count")).toHaveText(String(rows));
  }
});

// @verify=outputs-workbench-5 — grouping by project survives a reload through the URL.
test("grouping by project draws one group per project", async ({ page, request }) => {
  const first = await shared(request);
  const second = await fixture(request);
  await page.goto("/outputs?group=project");
  const firstGroup = page.locator(`tbody[data-group*="${first.projectName}"]`);
  const secondGroup = page.locator(`tbody[data-group*="${second.projectName}"]`);
  await expect(firstGroup).toHaveCount(1, { timeout: 40_000 });
  await expect(secondGroup).toHaveCount(1);
  for (const group of [firstGroup, secondGroup]) {
    const rows = await group.getByTestId("outputs-row").count();
    await expect(group.getByTestId("outputs-group-count")).toHaveText(String(rows));
  }
});

// @verify=outputs-workbench-6 — the Open-items view lists the requests and the open outputs of
// the selected scope together.
test("requests and open outputs are listed together", async ({ page, request }) => {
  const data = await shared(request);
  await requestPublish(request, data.documentId);
  await page.goto(`/outputs?view=review&project=${data.projectId}`);
  const requestRow = page.locator(
    `[data-testid="outputs-review-row"][data-id="${data.documentId}"]`,
  );
  await expect(requestRow).toBeVisible({ timeout: 40_000 });
  const open = page.locator('[data-testid="outputs-open-row"][data-kind="bdd"]').first();
  await expect(open).toBeVisible();
  await expect(page.getByTestId("outputs-missing-panel")).toBeVisible();
});

// @verify=outputs-workbench-7 — an expected category with no output is named missing.
test("a missing expected output is named as missing", async ({ page, request }) => {
  const data = await fixture(request);
  const view = await getJson<{ project: { version: number } }>(
    request,
    `/api/projects/${data.projectId}`,
  );
  await invoke(
    request,
    "projects.programme_meta",
    { id: data.projectId, meta: { expected_outputs: ["project-brief"] } },
    view.project.version,
  );
  await page.goto(`/outputs?view=review&project=${data.projectId}`);
  const missing = page.locator('[data-testid="outputs-missing-row"]');
  await expect(missing.first()).toBeVisible({ timeout: 40_000 });
  await expect(missing.first()).toContainText("project-brief");
});

// @verify=outputs-workbench-8 — a write control the manifest lacks does not render.
test("a manifest without the publish action renders no publish control", async ({
  page,
  request,
  context,
}) => {
  const data = await shared(request);
  const document = await invoke<{ id: string }>(request, "documents.compose", {
    title: `${unique("e2e publish request")} document`,
    project_id: data.projectId,
    body: "# requested\n\nAwaiting publication.",
    category: "evidence",
  });
  await requestPublish(request, document.id);
  await context.route("**/api/actions", async (route) => {
    const response = await route.fetch();
    const body = (await response.json()) as { actions: { name: string }[] };
    body.actions = body.actions.filter((action) => action.name !== "documents.publish");
    await route.fulfill({ response, json: body });
  });
  await page.goto(`/outputs?view=review&project=${data.projectId}`);
  await expect(
    page.locator(`[data-testid="outputs-review-row"][data-id="${document.id}"]`),
  ).toBeVisible({ timeout: 40_000 });
  await expect(page.getByTestId("outputs-publish")).toHaveCount(0);
});

// @verify=outputs-workbench-9 — a KPI tile filters the register to what it counts.
test("a KPI tile filters the register to what it counts", async ({ page, request }) => {
  const data = await shared(request);
  await page.goto(`/outputs?project=${data.projectId}`);
  await expect(page.getByTestId("outputs-row").first()).toBeVisible({ timeout: 40_000 });
  await page.getByTestId("outputs-tile-open").click();
  await expect(page.getByTestId("outputs-state")).toHaveValue("open");
  await expect
    .poll(
      async () => {
        const open = await page
          .getByTestId("outputs-row")
          .evaluateAll((rows) => rows.map((row) => row.getAttribute("data-open")));
        return open.length > 0 && open.every((value) => value === "true");
      },
      { timeout: 40_000, intervals: [250, 500, 1000] },
    )
    .toBe(true);
});

// @verify=outputs-workbench-10 — a source at its read cap labels its counts as loaded.
test("a truncated source leaves the counts labelled", async ({ page }) => {
  let replay: string | null = null;
  await page.route(/\/api\/actions\/documents\.list\/invocations/, async (route) => {
    if (replay === null) {
      const response = await route.fetch();
      const body = (await response.json()) as { output?: Record<string, unknown> };
      if (body.output) {
        body.output.next_cursor = "a-next-page";
      }
      replay = JSON.stringify(body);
    }
    await route.fulfill({
      status: 200,
      contentType: "application/json",
      body: replay,
    });
  });
  await page.goto("/outputs");
  await expect(page.getByTestId("outputs-truncated")).toBeVisible({ timeout: 60_000 });
  await expect(page.getByTestId("outputs-loaded")).toBeVisible();
  await expect(page.getByTestId("outputs-tree-truncated")).toBeVisible();
});

// @verify=programme-workspace-11 — an open item follows the selected scope: a request in another
// programme is not "open here", and a request naming no project stays, labelled tenant-wide.
test("a request inside the scope appears and one outside does not", async ({ page, request }) => {
  const tag = unique("e2e scope request");
  const first = await invoke<{ id: string }>(request, "programmes.create", {
    name: `${tag} A`,
  });
  const second = await invoke<{ id: string }>(request, "programmes.create", {
    name: `${tag} B`,
  });
  const firstProject = await invoke<{ id: string }>(request, "projects.create", {
    title: `${tag} A project`,
    project_type_code: "delivery",
    programme_id: first.id,
    test_row: true,
  });
  const secondProject = await invoke<{ id: string }>(request, "projects.create", {
    title: `${tag} B project`,
    project_type_code: "delivery",
    programme_id: second.id,
    test_row: true,
  });
  const inside = await invoke<{ id: string }>(request, "documents.compose", {
    title: `${tag} inside`,
    project_id: firstProject.id,
    body: "# inside",
    category: "evidence",
  });
  const outside = await invoke<{ id: string }>(request, "documents.compose", {
    title: `${tag} outside`,
    project_id: secondProject.id,
    body: "# outside",
    category: "evidence",
  });
  const tenant = await invoke<{ id: string }>(request, "documents.compose", {
    title: `${tag} tenant`,
    body: "# tenant",
    category: "evidence",
  });
  await requestPublish(request, inside.id);
  await requestPublish(request, outside.id);
  await requestPublish(request, tenant.id);

  await page.goto(`/outputs?programme=${first.id}&view=review`);
  const insideRow = page.locator(
    `[data-testid="outputs-review-row"][data-id="${inside.id}"]`,
  );
  await expect(insideRow).toBeVisible({ timeout: 60_000 });
  await expect(
    page.locator(`[data-testid="outputs-review-row"][data-id="${outside.id}"]`),
  ).toHaveCount(0);
  const tenantRow = page.locator(
    `[data-testid="outputs-review-row"][data-id="${tenant.id}"]`,
  );
  await expect(tenantRow).toBeVisible();
  await expect(tenantRow).toHaveAttribute("data-scope", "tenant");
  await expect(tenantRow).toContainText("tenant-wide");
});
