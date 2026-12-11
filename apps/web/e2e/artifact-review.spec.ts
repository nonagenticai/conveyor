import { execFileSync } from "node:child_process";

import { expect, test, type Page } from "./fixture";

import { createBoardCard, invoke, isDevAuth } from "./helpers";

// conveyor#2122 P3 — the cross-project /review destination: the queue and its kind filter, the
// empty state, a row opening its document/run artefact and annotations, and the honest
// permission panel for a role whose manifest lacks the read. The queue is populated by
// `review.artifacts`; every row is seeded through the real actions (or, for a run stage, the
// suite's psql seam — no action creates a `run_step`), never a rendered fixture.

/** The e2e database the local harness and CI publish; the same seam studio.spec.ts uses. */
const PG_URL =
  process.env.E2E_PG_URL ?? "postgres://postgres:postgres@127.0.0.1:55432/conveyor_e2e";

const baseURL = process.env.BASE_URL ?? "http://127.0.0.1:8931";

/** Serve the manifest without one action, so the screen must render its permission state. */
async function hideActions(page: Page, names: string[]): Promise<void> {
  const hidden = new Set(names);
  await page.route(/\/api\/actions$/, async (route) => {
    const response = await route.fetch();
    const body = (await response.json()) as { actions?: { name: string }[] };
    body.actions = (body.actions ?? []).filter((entry) => !hidden.has(entry.name));
    await route.fulfill({ response, body: JSON.stringify(body) });
  });
}

/** Swap the dev cookie. The file's storageState is alice; fr-test is the platform admin. */
async function as(page: Page, login: string) {
  const host = new URL(baseURL).hostname;
  await page.context().addCookies([
    { name: "conveyor_dev", value: login, domain: host, path: "/" },
  ]);
}

test("@verify=P17.3.1 the queue lists, filters and names an empty state", async ({
  page,
  request,
}) => {
  const tag = Date.now();
  const projectA = await invoke<{ id: string; name: string }>(request, "projects.create", {
    title: `Review project A ${tag}`,
    project_type_code: "delivery",
    test_row: true,
  });
  const projectB = await invoke<{ id: string; name: string }>(request, "projects.create", {
    title: `Review project B ${tag}`,
    project_type_code: "delivery",
    test_row: true,
  });
  // A pending publish request is what puts a document in the review queue. The version is the
  // If-Match the writer requires; a bare id is a 428.
  const titleA = `Review document A ${tag}`;
  const titleB = `Review document B ${tag}`;
  const documentA = await invoke<{ id: string; version: number }>(
    request,
    "documents.compose",
    { title: titleA, body: `# ${titleA}\n\nreview me`, project_id: projectA.id },
  );
  await invoke(
    request,
    "documents.request_publish",
    { id: documentA.id },
    documentA.version,
  );
  const documentB = await invoke<{ id: string; version: number }>(
    request,
    "documents.compose",
    { title: titleB, body: `# ${titleB}\n\nreview me`, project_id: projectB.id },
  );
  await invoke(
    request,
    "documents.request_publish",
    { id: documentB.id },
    documentB.version,
  );

  await page.goto("/review");
  await expect(page.getByRole("heading", { name: "Review" })).toBeVisible();
  const queue = page.getByTestId("review-queue");
  await expect(queue).toBeVisible();
  // The queue groups by project: each seeded row carries the project it belongs to.
  await expect(queue).toContainText(titleA);
  await expect(queue).toContainText(projectA.name);
  await expect(queue).toContainText(titleB);
  await expect(queue).toContainText(projectB.name);

  // The kind filter narrows the queue: both seeded rows are `document`, so a different class
  // removes them from the table (whatever other rows the tenant already holds).
  const kind = page.getByTestId("review-filter-kind");
  await kind.selectOption("annotation");
  await expect(kind).toHaveValue("annotation");
  await expect(queue.locator("tr", { hasText: titleA })).toHaveCount(0);
  await expect(queue.locator("tr", { hasText: titleB })).toHaveCount(0);

  // An empty queue names what would put an item there. fr-test's platform tenants hold no
  // project work and stay that way for the whole suite, so the state is a real assertion.
  if (isDevAuth()) {
    await as(page, "fr-test");
    await page.goto("/review");
    await expect(page.getByRole("heading", { name: "Review" })).toBeVisible();
    await expect(page.getByTestId("review-empty")).toBeVisible();
  }
});

test("@verify=P17.3.2 a row opens the artefact and its annotations", async ({ page, request }) => {
  const tag = Date.now();
  // A delivery manifest: `produce.deliver` stores the export it builds, and the review queue
  // lists every manifest as its own class. The notes marker is rendered only when the row is
  // opened (it is not in the queue's title).
  const source = await invoke<{ id: string }>(request, "documents.compose", {
    title: `Manifest source ${tag}`,
    body: `# Manifest source ${tag}\n\ncarried by the delivery`,
  });
  const manifestTitle = `Delivery manifest ${tag}`;
  const manifestMarker = `manifest-note-${tag}`;
  await invoke(request, "produce.deliver", {
    documents: [source.id],
    title: manifestTitle,
    notes: manifestMarker,
  });

  // An open annotation needs a run stage, and no action creates a `run_step`: the suite's psql
  // seam inserts the stage on a real run (studio.spec.ts's annotation fixture).
  const fixture = await createBoardCard(request, `Review run ${tag}`);
  const run = await invoke<{ id: string }>(request, "runs.create", {
    card_id: fixture.card.id,
  });
  const stage = execFileSync(
    "psql",
    [
      PG_URL,
      "-v",
      "ON_ERROR_STOP=1",
      "-tAc",
      `INSERT INTO run_step (tenant_id, run_id, position, action, status, output)
       SELECT tenant_id, id, 1, 'media.produce_video', 'succeeded', '{}'::jsonb
         FROM run WHERE id = '${run.id}'
       RETURNING id;`,
    ],
    { encoding: "utf8" },
  ).trim();
  const annotationBody = `annotation-${tag}`;
  await invoke(request, "annotations.create", { run_step_id: stage, body: annotationBody });

  await page.goto("/review");
  const queue = page.getByTestId("review-queue");
  await expect(queue).toBeVisible();

  // The manifest row opens the export through the document preview; the body (and its notes)
  // renders, which the queue row never carries.
  await queue.locator("tr", { hasText: manifestTitle }).click();
  await expect(page.getByText(manifestMarker)).toBeVisible();

  // The annotated stage row opens the run and lists the stage's annotation beside it.
  await queue.locator("tr", { hasText: fixture.card.name }).click();
  await expect(page.getByText(annotationBody)).toBeVisible();
  await expect(page.getByText(fixture.card.name).first()).toBeVisible();
});

test("@verify=P17.3.3 a role without the read gets the permission panel", async ({ page }) => {
  // The served manifest is what the console gates on: serving it without `review.artifacts`
  // is the deterministic role that lacks the read (permission-absent.spec.ts's seam).
  await hideActions(page, ["review.artifacts"]);
  await page.goto("/review");
  await expect(page.getByRole("heading", { name: "Review" })).toBeVisible();
  const permission = page.getByTestId("review-permission");
  await expect(permission).toBeVisible();
  await expect(permission).toContainText("review.artifacts");
  await expect(page.getByTestId("review-queue")).toHaveCount(0);
});
