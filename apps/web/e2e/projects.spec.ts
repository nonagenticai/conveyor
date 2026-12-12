import { expect, test, type APIRequestContext } from "./fixture";
import { createBoardCard, invoke } from "./helpers";

// The Projects destination: the index and the project workspace, over real rows. The fixture is
// a real project with one document, one WBS work package and its §5.8 spec; nothing is mocked.

const DOR = {
  independent: { met: true, evidence: "one project, one unit; no blocked-by link" },
  negotiable: { met: true, evidence: "the outcome is fixed; the layout settles at delivery" },
  valuable: { met: true, evidence: "the project page names the deliverable in one place" },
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
