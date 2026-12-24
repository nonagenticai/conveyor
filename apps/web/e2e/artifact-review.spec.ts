import { execFileSync } from "node:child_process";

import { expect, test, type Page } from "./fixture";

import { createBoardCard, decideAsReviewer, invoke, isDevAuth } from "./helpers";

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

/**
 * One queue item row, never the project's group header.
 *
 * The group header row repeats the project's name, and a `createBoardCard` fixture names the
 * project and its card identically — so a bare `tr` filter matches the header first, clicks it,
 * and opens nothing. `review-row` is only on the item rows.
 */
function queueRow(page: Page, text: string) {
  return page.getByTestId("review-queue").getByTestId("review-row").filter({ hasText: text });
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
  await expect(
    page.getByRole("heading", { level: 1, name: "Review", exact: true }),
  ).toBeVisible();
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
  await expect(queueRow(page, titleA)).toHaveCount(0);
  await expect(queueRow(page, titleB)).toHaveCount(0);

  // An empty queue names what would put an item there. fr-test's platform tenants hold no
  // project work and stay that way for the whole suite, so the state is a real assertion.
  if (isDevAuth()) {
    await as(page, "fr-test");
    await page.goto("/review");
    await expect(
      page.getByRole("heading", { level: 1, name: "Review", exact: true }),
    ).toBeVisible();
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
      // A data-modifying CTE under a final SELECT: psql prints only the SELECT's row, never
      // the `INSERT 0 1` command tag that made the direct RETURNING id 47 characters (the
      // studio.spec.ts seam). `annotations.create.run_step_id` is a real UUID.
      `WITH inserted AS (
         INSERT INTO run_step (tenant_id, run_id, position, action, status, output)
         SELECT tenant_id, id, 1, 'media.produce_video', 'succeeded', '{}'::jsonb
           FROM run WHERE id = '${run.id}'
         RETURNING id
       )
       SELECT id FROM inserted;`,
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
  await queueRow(page, manifestTitle).click();
  await expect(page.getByText(manifestMarker)).toBeVisible();

  // The annotated stage row opens the run and lists the stage's annotation beside it.
  await queueRow(page, fixture.card.name).click();
  await expect(page.getByText(annotationBody)).toBeVisible();
  await expect(page.getByText(fixture.card.name).first()).toBeVisible();
});

test("@verify=P17.3.3 a role without the read gets the permission panel", async ({ page }) => {
  // The served manifest is what the console gates on: serving it without `review.artifacts`
  // is the deterministic role that lacks the read (permission-absent.spec.ts's seam).
  await hideActions(page, ["review.artifacts"]);
  await page.goto("/review");
  await expect(
    page.getByRole("heading", { level: 1, name: "Review", exact: true }),
  ).toBeVisible();
  const permission = page.getByTestId("review-permission");
  await expect(permission).toBeVisible();
  await expect(permission).toContainText("review.artifacts");
  await expect(page.getByTestId("review-queue")).toHaveCount(0);
});

// P17.4.1 — a run review is a decision, not a read. Dismissing records the actor and the reason
// in `review_item`; an empty reason is refused by the screen before any call reaches the server.
test("@verify=P17.4.1 dismissing a run review records the actor and the reason; an empty reason never reaches the server", async ({
  page,
  request,
}) => {
  const tag = Date.now();
  const fixture = await createBoardCard(request, `Review dismiss ${tag}`);
  const run = await invoke<{ id: string }>(request, "runs.create", {
    card_id: fixture.card.id,
  });
  await invoke(request, "review.request", { run_id: run.id });
  const inbox = await invoke<{ items: { id: string; run_id: string }[] }>(
    request,
    "review.inbox",
    {},
  );
  const item = inbox.items.find((row) => row.run_id === run.id);
  expect(item).toBeTruthy();

  await page.goto("/review");
  const queue = page.getByTestId("review-queue");
  await expect(queue).toBeVisible();
  await queueRow(page, fixture.card.name).click();
  const reason = page.getByTestId("review-dismiss-reason");
  await expect(reason).toBeVisible();

  // An empty reason is refused client-side: the click records the notice and posts nothing.
  const calls: string[] = [];
  page.on("request", (sent) => {
    if (sent.url().includes("/review.dismiss/")) calls.push(sent.url());
  });
  await page.getByTestId("review-dismiss").click();
  await expect(page.getByTestId("review-decision-notice")).toContainText(
    "A reason is required",
  );
  expect(calls).toHaveLength(0);

  // A real reason dismisses it and the queue refetches.
  await reason.fill(`duplicate run ${tag}`);
  await page.getByTestId("review-dismiss").click();
  await expect(queueRow(page, fixture.card.name)).toHaveCount(0);

  // The record keeps the actor and the reason, not only the queue's disappearance.
  const recorded = execFileSync(
    "psql",
    [
      PG_URL,
      "-v",
      "ON_ERROR_STOP=1",
      "-tAc",
      `SELECT dismissed_by IS NOT NULL, dismiss_reason FROM review_item WHERE id = '${item!.id}';`,
    ],
    { encoding: "utf8" },
  ).trim();
  expect(recorded).toContain(`duplicate run ${tag}`);
  expect(recorded.startsWith("t|")).toBe(true);
});

// P17.4.2 — the document decision is the server's. The screen offers the publish control the
// role's manifest carries, and the server's refusal is what the notice shows verbatim: an
// unapproved publish is `409 approval_required` (the gate's own text), and a non-admin is
// refused by role first — every dev principal is a tenant admin, so the dev suite proves the
// gate refusal. The document stays requested either way. An admin publishes once the row
// carries its approving decision, and the published transition clears the request.
test("@verify=P17.4.2 a non-admin publish is refused verbatim and stays requested; an admin publishing clears it", async ({
  page,
  request,
}) => {
  const tag = Date.now();
  const project = await invoke<{ id: string }>(request, "projects.create", {
    title: `Review publish project ${tag}`,
    project_type_code: "delivery",
    test_row: true,
  });
  const title = `Review publish ${tag}`;
  const document = await invoke<{ id: string; version: number }>(
    request,
    "documents.compose",
    {
      title,
      body: `# ${title}\n\nawaiting the publish decision`,
      project_id: project.id,
    },
  );
  await invoke(
    request,
    "documents.request_publish",
    { id: document.id },
    document.version,
  );

  await page.goto("/review");
  const queue = page.getByTestId("review-queue");
  await expect(queue).toBeVisible();
  await queueRow(page, title).click();
  await expect(page.getByTestId("review-publish")).toBeVisible();
  await page.getByTestId("review-publish").click();

  // The server's refusal is shown verbatim and the row stays requested. The decision's first
  // rule is the approving gate — `409 approval_required`, "has no completed approving
  // decision" — and the role rule (403 "only an admin may publish or unpublish an output")
  // fires ahead of it only for a non-admin, which every dev principal is not. Either text is
  // the server's, never the screen's.
  await expect(page.getByTestId("review-decision-notice")).toContainText(
    /only an admin may publish or unpublish an output|has no completed approving decision/,
  );
  const stillRequested = await invoke<{ items: { id: string }[] }>(
    request,
    "documents.list",
    { publish_requested: true, limit: 200 },
  );
  expect(stillRequested.items.some((row) => row.id === document.id)).toBe(true);

  // The admin half needs a distinct principal, which only the dev seed has.
  if (!isDevAuth()) return;
  const gate = await invoke<{ id: string }>(request, "approvals.request", {
    gate: "documents.publish",
    kind: "action",
    target: `document/${document.id}`,
    description: `publish ${title}`,
  });
  await decideAsReviewer(request, "approvals.decide", gate.id);

  await as(page, "reviewer");
  await page.goto("/review");
  await expect(queue).toBeVisible();
  await queueRow(page, title).click();
  await page.getByTestId("review-publish").click();
  await expect(page.getByTestId("review-decision-notice")).toContainText("Published");
  await expect(queueRow(page, title)).toHaveCount(0);
});

// P17.4.3 — an annotation's lifecycle is `open -> applied | dismissed`, and a terminal
// annotation never changes again. The screen drives the real actions; the second transition is
// the server's refusal and it is shown verbatim.
test("@verify=P17.4.3 applying an annotation then deciding it again is refused as terminal", async ({
  page,
  request,
}) => {
  const tag = Date.now();
  const fixture = await createBoardCard(request, `Review annotation ${tag}`);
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
      // A data-modifying CTE under a final SELECT: psql prints only the SELECT's row, never
      // the `INSERT 0 1` command tag that made the direct RETURNING id 47 characters (the
      // studio.spec.ts seam). `annotations.create.run_step_id` is a real UUID.
      `WITH inserted AS (
         INSERT INTO run_step (tenant_id, run_id, position, action, status, output)
         SELECT tenant_id, id, 1, 'media.produce_video', 'succeeded', '{}'::jsonb
           FROM run WHERE id = '${run.id}'
         RETURNING id
       )
       SELECT id FROM inserted;`,
    ],
    { encoding: "utf8" },
  ).trim();
  const annotationBody = `annotation-${tag}`;
  await invoke(request, "annotations.create", {
    run_step_id: stage,
    body: annotationBody,
  });

  await page.goto("/review");
  const queue = page.getByTestId("review-queue");
  await expect(queue).toBeVisible();
  await queueRow(page, fixture.card.name).click();
  const row = page.getByTestId("review-annotation").filter({ hasText: annotationBody });
  await expect(row).toBeVisible();

  await row.getByTestId("review-annotation-apply-ref").fill(`edit-${tag}`);
  await row.getByTestId("review-annotation-apply").click();
  await expect(row).toContainText("applied");

  // The annotation is terminal now; a second transition is the server's 409, shown verbatim.
  await row.getByTestId("review-annotation-dismiss-reason").fill("no longer needed");
  await row.getByTestId("review-annotation-dismiss").click();
  await expect(page.getByTestId("review-decision-notice")).toContainText(
    "the annotation is applied; only an open annotation can be dismissed",
  );
});

// P17.4.4 — a detached annotation (its run was pruned, so `run_id` and `run_step_id` are null)
// still appears in the queue and renders from the queue row's own body/author fields, so it can
// be applied. No action creates a detached annotation; the suite's psql seam inserts the row.
test("a detached annotation is listed, shown from its queue row, and applied", async ({
  page,
  request,
}) => {
  const tag = Date.now();
  const fixture = await createBoardCard(request, `Review detached ${tag}`);
  const annotationBody = `detached-annotation-${tag}`;
  const annotationId = execFileSync(
    "psql",
    [
      PG_URL,
      "-v",
      "ON_ERROR_STOP=1",
      "-tAc",
      // A data-modifying CTE under a final SELECT: psql prints only the SELECT's row, never
      // the `INSERT 0 1` command tag. The detached row has no run or step to point at.
      `WITH inserted AS (
         INSERT INTO run_annotation (tenant_id, run_id, run_step_id, author_id, body, state)
         SELECT tenant_id, NULL, NULL, '00000000-0000-4000-8000-000000000001'::uuid,
                '${annotationBody}', 'open'
           FROM card WHERE id = '${fixture.card.id}'
         RETURNING id
       )
       SELECT id FROM inserted;`,
    ],
    { encoding: "utf8" },
  ).trim();
  expect(annotationId).toMatch(/^[0-9a-f-]{36}$/);

  await page.goto("/review");
  const queue = page.getByTestId("review-queue");
  await expect(queue).toBeVisible();
  // The row carries the fallback title; the detail pane renders the annotation itself.
  await queueRow(page, "Detached annotation").last().click();
  const row = page.getByTestId("review-detail").getByTestId("review-annotation");
  await expect(row).toBeVisible();
  await expect(row).toContainText(annotationBody);
  await expect(row).toContainText("open");

  await row.getByTestId("review-annotation-apply-ref").fill(`edit-${tag}`);
  await row.getByTestId("review-annotation-apply").click();
  await expect(row).toContainText("applied");
  await expect(row).toContainText("terminal annotation never changes again");

  // The server recorded the transition on the detached row itself.
  const stored = execFileSync(
    "psql",
    [
      PG_URL,
      "-v",
      "ON_ERROR_STOP=1",
      "-tAc",
      `SELECT state, resolution_ref FROM run_annotation WHERE id = '${annotationId}';`,
    ],
    { encoding: "utf8" },
  ).trim();
  expect(stored).toContain(`applied|edit-${tag}`);
});
