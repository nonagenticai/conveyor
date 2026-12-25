import { expect, test, type Locator, type Page } from "./fixture";

import { authFor, createBoardCard, getJson, invoke, isDevAuth } from "./helpers";

const baseURL = process.env.BASE_URL ?? "http://127.0.0.1:8931";

/** Swap the dev cookie. The file's storageState is alice (admin of dev-a). */
async function as(page: Page, login: string) {
  const host = new URL(baseURL).hostname;
  await page.context().addCookies([
    { name: "conveyor_dev", value: login, domain: host, path: "/" },
  ]);
}

// T18-1 P2/P3: Portfolio reads the tenant's rows; the delivery view renders L1–L4; a spend row
// with no priced call is `—*`, never `$0`.

test("[four-state][happy] the portfolio renders the tenant's in-flight set, never a fixture", async ({
  page,
  request,
}) => {
  const title = `e2e portfolio ${Date.now()}`;
  await createBoardCard(request, title);

  // The screen paginates every project row; read the same full set, not just the first page,
  // so the no-fixture check stays true once a tenant carries more than 200 projects.
  const names: string[] = [];
  let cursor: string | null = null;
  for (;;) {
    const path = cursor
      ? `/api/projects?limit=200&cursor=${encodeURIComponent(cursor)}`
      : "/api/projects?limit=200";
    const response = await request.get(path, { headers: authFor() });
    expect(response.ok()).toBe(true);
    const document = (await response.json()) as {
      items: { name: string }[];
      next_cursor?: string | null;
    };
    names.push(...document.items.map((project) => project.name));
    if (!document.next_cursor) break;
    cursor = document.next_cursor;
  }
  expect(names).toContain(title);

  await page.goto("/portfolio");
  await expect(page.getByRole("heading", { name: "Portfolio", exact: true })).toBeVisible();
  await page.getByTestId("portfolio-tab-programme").click();
  await expect(page.getByRole("heading", { name: "Portfolios" })).toBeVisible();
  await expect(page.getByTestId("in-flight-panel")).toBeVisible();
  await expect(page.getByRole("heading", { name: "L2 · Programme" })).toBeVisible();
  await page.getByTestId("portfolio-tab-delivery").click();
  await expect(page.getByRole("heading", { name: "L1 · Portfolio" })).toBeVisible();

  const table = page.locator("#l1-projects");
  const row = table.locator("tr", { hasText: title });
  await expect(row).toBeVisible();
  await expect(row.getByText("no dated activity")).toBeVisible();
  await expect(row.getByText("—*")).toBeVisible();

  // Every rendered project row names a project the API returned: no fixture row survives.
  const rendered = await table
    .locator("tbody tr")
    .evaluateAll((rows) => rows.map((row) => (row.children[1] as HTMLElement).innerText.trim()));
  for (const name of rendered) {
    expect(names).toContain(name);
  }
});

test("the delivery view renders L1-L4 and the work package's execution", async ({
  page,
  request,
}) => {
  const title = `e2e delivery ${Date.now()}`;
  const fixture = await createBoardCard(request, title);

  await page.goto("/portfolio");
  await page.getByTestId("portfolio-tab-delivery").click();
  const row = page.locator("#l1-projects").locator("tr", { hasText: title });
  await row.getByRole("button", { name: "Open" }).click();

  await expect(page.getByRole("heading", { name: "L3 · Project" })).toBeVisible();
  await expect(page.getByRole("heading", { name: "L4 · Work package" })).toBeVisible();
  // The work package's own execution link is the cockpit route for THAT card; the board may
  // carry other cards, so target the fixture's href rather than the first link.
  await expect(page.locator(`a[href="/card/${fixture.card.id}"]`)).toBeVisible();
});

test("an unpriced row is marked", async ({ page, request }) => {
  const title = `e2e unpriced ${Date.now()}`;
  const fixture = await createBoardCard(request, title);

  // The page composes spend from its own report load; prove the project has no priced or
  // unpriced call on the server first, so the assertion is not a race with that snapshot.
  const until = new Date().toISOString();
  const since = new Date(Date.now() - 30 * 24 * 60 * 60 * 1000).toISOString();
  await expect
    .poll(
      async () => {
        const report = await invoke<{
          rows: { bucket: string; priced_calls?: number; unpriced_calls?: number }[];
        }>(request, "inference_usage.report", {
          since,
          until,
          group_by: "project",
        });
        const entry = report.rows.find((row) => row.bucket === fixture.projectId);
        return entry ? (entry.priced_calls ?? 0) + (entry.unpriced_calls ?? 0) : 0;
      },
      { timeout: 30_000 },
    )
    .toBe(0);

  await page.goto("/portfolio");
  await page.getByTestId("portfolio-tab-delivery").click();
  // The row carries its project id, so the assertion cannot drift to another project with a
  // similar title.
  // The project appears in more than one table (L1 and the capacity tab); each row carries the
  // marker, so the first is the assertion and strict mode is not our invariant.
  const row = page.locator(`tr[data-project-id="${fixture.projectId}"]`).first();
  await expect(row.getByText("—*").first()).toBeVisible();
  // The project can already have unpriced calls from the board's start-process jobs; the honest
  // note is either "no priced call" (zero calls) or "N unpriced". The invariant is the marker
  // and the absence of a dollar figure.
  await expect(row.getByText(/no priced call|\d+ unpriced/).first()).toBeVisible();
  await expect(row.getByText("$0")).toHaveCount(0);
});

// #848 — the T18 §10 remainder: empty, error and one server refusal beside the happy path.
//
// The empty state is `fr-test`'s kata/execution tenant, which holds no project and stays empty
// for the whole suite — not dev-b, which processes.spec.ts:138 fills with a board card. The
// refusal is the tenant boundary: Portfolio has no write surface to refuse, and the server's
// scoping is the refusal this destination makes — another tenant's project id is a 404.
test("[four-state][empty] an empty tenant says so, never a fixture", async ({ page }) => {
  test.skip(!isDevAuth(), "the deployed suite has one principal; fr-test is a dev seed");
  await as(page, "fr-test");
  await page.goto("/portfolio");
  await expect(page.getByRole("heading", { name: "Portfolio", exact: true })).toBeVisible();
  await expect(page.getByText("No projects in this tenant yet.")).toBeVisible();
  await expect(page.locator("#l1-projects")).toHaveCount(0);
});

test("[four-state][error] a failed portfolio read is the error panel, with a retry", async ({ page }) => {
  await page.route(/\/api\/projects\?limit=200/, (route) =>
    route.fulfill({
      status: 500,
      contentType: "application/problem+json",
      body: JSON.stringify({ detail: "forced by the spec" }),
    }),
  );
  await page.goto("/portfolio");
  const panel = page.locator("div.panel.problem[role=alert]");
  await expect(panel.getByRole("heading", { name: "That did not load" })).toBeVisible();
  await expect(panel).toContainText("forced by the spec");
  await expect(panel.getByRole("button", { name: "Try again" })).toBeVisible();
});

test("another tenant's project is refused by the server", async ({ request }) => {
  // `authFor(login)` only switches principal under the dev transport: with OIDC it returns the
  // suite's single bearer, so a cross-tenant read cannot be expressed there.
  test.skip(!isDevAuth(), "the deployed suite has one principal; this needs the dev transport");
  const fixture = await createBoardCard(request, `e2e tenant refusal ${Date.now()}`);
  const response = await request.get(`/api/projects/${fixture.projectId}`, {
    headers: authFor("bob"),
  });
  expect(response.status()).toBe(404);
  expect(await response.text()).toContain("no such project in this tenant");
});

// @verify=ROUTES.2 conveyor#1641 P4: the programme-scoped route was in the table with no spec opening it. The
// route consumes its `:programme_id`: the portfolio read is scoped to that programme, and a fresh
// programme has no projects — the unscoped view of this tenant is asserted non-empty in the first
// test above, so an ignored parameter cannot pass this one.
test("the programme-scoped portfolio route reads that programme's set", async ({
  page,
  request,
}) => {
  const programme = await invoke<{ id: string }>(request, "programmes.create", {
    name: `e2e programme-scoped portfolio ${Date.now()}`,
  });
  await page.goto(`/portfolio/${programme.id}`);
  await expect(page.getByRole("heading", { name: "Portfolio", exact: true })).toBeVisible();
  await expect(page.getByText("No projects in this programme yet.")).toBeVisible();
  await expect(page.locator("#l1-projects")).toHaveCount(0);
  await expect(page.locator(".problem")).toHaveCount(0);
});

// conveyor#1702 D2 — the cadence panel and the capacity-commitment gate. Rows are created
// through the action API; the gate opens and refuses on the server's terms, never a fixture.

test("@verify=D2.1 a programme's cadences render", async ({ page, request }) => {
  const tag = Date.now();
  const name = `Cadence programme ${tag}`;
  const programme = await invoke<{ id: string }>(request, "programmes.create", { name });
  // A PI is an ART increment: it names its programme tranche and carries its timebox.
  const tranche = await invoke<{ id: string }>(request, "tranches.create", {
    programme_id: programme.id,
    number: 1,
  });
  await invoke(request, "cadences.create", {
    programme_id: programme.id,
    kind: "pi",
    period: `PI-${tag}`,
    tranche_id: tranche.id,
    starts_on: "2027-01-04",
    ends_on: "2027-02-12",
  });
  await invoke(request, "cadences.create", {
    programme_id: programme.id,
    kind: "sprint",
    period: `S1-${tag}`,
  });

  await page.goto("/portfolio");
  await page.getByTestId("portfolio-tab-backlog").click();
  await page
    .getByRole("combobox", { name: "Cadence programme" })
    .selectOption({ label: name });
  const table = page.getByTestId("portfolio-cadences");
  await expect(table).toContainText(`PI-${tag}`);
  await expect(table).toContainText(`S1-${tag}`);
  await expect(table).toContainText("pi");
  await expect(table).toContainText("sprint");
});

test("@verify=D2.2 [four-state][refusal] the PI plan gate opens and a non-PI cadence is refused verbatim", async ({
  page,
  request,
}) => {
  const tag = Date.now();
  const name = `Gate programme ${tag}`;
  const programme = await invoke<{ id: string }>(request, "programmes.create", { name });
  // A PI is an ART increment: it names its programme tranche and carries its timebox.
  const tranche = await invoke<{ id: string }>(request, "tranches.create", {
    programme_id: programme.id,
    number: 1,
  });
  await invoke(request, "cadences.create", {
    programme_id: programme.id,
    kind: "pi",
    period: `PI-${tag}`,
    tranche_id: tranche.id,
    starts_on: "2027-01-04",
    ends_on: "2027-02-12",
  });
  await invoke(request, "cadences.create", {
    programme_id: programme.id,
    kind: "sprint",
    period: `S1-${tag}`,
  });

  await page.goto("/portfolio");
  await page.getByTestId("portfolio-tab-backlog").click();
  await page
    .getByRole("combobox", { name: "Cadence programme" })
    .selectOption({ label: name });
  const table = page.getByTestId("portfolio-cadences");

  // The sprint cadence refuses the PI plan action with the server's own code.
  await table
    .locator("tr", { hasText: `S1-${tag}` })
    .getByTestId("open-cadence")
    .click();
  const sprintRecord = page.getByTestId("cadence-record");
  await sprintRecord.getByTestId("record-actions").selectOption("cadences.approve_plan");
  await page.getByTestId("action-sheet").getByRole("button", { name: "Invoke" }).click();
  await expect(sprintRecord.getByTestId("record-problem")).toContainText("a plan approval needs a pi cadence");
  await page.getByTestId("action-sheet").getByRole("button", { name: "Close" }).click();

  // The pi cadence opens the gate; with no decision the state is awaiting_approval.
  await table
    .locator("tr", { hasText: `PI-${tag}` })
    .getByTestId("open-cadence")
    .click();
  const piRecord = page.getByTestId("cadence-record");
  await piRecord.getByTestId("record-actions").selectOption("cadences.approve_plan");
  await page.getByTestId("action-sheet").getByRole("button", { name: "Invoke" }).click();
  await expect(table.locator("tr", { hasText: `PI-${tag}` })).toContainText("awaiting approval");
});

test("@verify=D2.3 the capacity commitment is named honestly", async ({ page }) => {
  await page.goto("/portfolio");
  await page.getByTestId("portfolio-tab-backlog").click();
  const note = page.getByTestId("capacity-note");
  await expect(note).toContainText("PI plan approval");
  await expect(note).toContainText("capacity-commitment gate");
  await expect(note).toContainText("inference report");
});

// #2095 UI.7–UI.9 — the three portfolio tabs read live rows and assert them against the same
// response the screen consumed. No tab renders a fixture, and each test names the live source.

/** A project with one open, un-carded WSJF deliverable — the backlog the PI plan ranks. */
async function projectWithBacklog(
  request: Parameters<typeof invoke>[0],
  title: string,
  nodeTitle: string,
): Promise<{ projectId: string; node: { id: string; wsjf: number } }> {
  const fixture = await createBoardCard(request, title);
  const node = await invoke<{ id: string; wsjf: number }>(request, "wbs.create", {
    project_id: fixture.projectId,
    kind: "deliverable",
    title: nodeTitle,
    business_value: 8,
    time_criticality: 5,
    risk_reduction: 3,
    job_size: 2,
  });
  return { projectId: fixture.projectId, node };
}

test("@verify=UI.7 [tab] the WSJF-backlog tab renders the live ranked cards, never a fixture", async ({
  page,
  request,
}) => {
  const tag = Date.now();
  const nodeTitle = `WSJF deliverable ${tag}`;
  const { projectId, node } = await projectWithBacklog(request, `WSJF project ${tag}`, nodeTitle);

  await page.goto("/portfolio");
  await page.getByTestId("portfolio-tab-backlog").click();
  const table = page.getByTestId("portfolio-wsjf-backlog");
  await expect(table).toContainText(nodeTitle);
  // The rendered score is the node's own `wsjf`, read back from the same action the screen reads.
  const listed = await invoke<{ items: { id: string; wsjf: number }[] }>(request, "wbs.list", {
    project_id: projectId,
  });
  const live = listed.items.find((row) => row.id === node.id);
  expect(live, "the deliverable is in the live wbs.list page").toBeTruthy();
  await expect(table.locator(`tr[data-wsjf-node="${node.id}"]`)).toContainText(
    live!.wsjf.toFixed(2),
  );
  await expect(page.locator("[data-fixture]")).toHaveCount(0);
});

test("@verify=UI.8 [tab] the cadence tab renders the live rows and no fixture marker", async ({
  page,
  request,
}) => {
  const tag = Date.now();
  const name = `Cadence tab programme ${tag}`;
  const programme = await invoke<{ id: string }>(request, "programmes.create", { name });
  const tranche = await invoke<{ id: string }>(request, "tranches.create", {
    programme_id: programme.id,
    number: 1,
  });
  await invoke(request, "cadences.create", {
    programme_id: programme.id,
    kind: "pi",
    period: `PI-${tag}`,
    tranche_id: tranche.id,
    starts_on: "2027-01-04",
    ends_on: "2027-02-12",
  });

  await page.goto("/portfolio");
  await page.getByTestId("portfolio-tab-backlog").click();
  await page.getByRole("combobox", { name: "Cadence programme" }).selectOption({ label: name });
  const panel = page.getByTestId("portfolio-cadence");
  await expect(panel).toContainText(`PI-${tag}`);
  await expect(page.locator("[data-fixture]")).toHaveCount(0);
});

test("@verify=UI.9 [tab] the capacity tab renders live values and no fixture marker", async ({
  page,
  request,
}) => {
  const tag = Date.now();
  const nodeTitle = `Capacity deliverable ${tag}`;
  const { projectId } = await projectWithBacklog(
    request,
    `Capacity project ${tag}`,
    nodeTitle,
  );

  // The in-flight column carries the server's own project status (`portfolio.in_flight`), not a
  // phrase the screen invents: compare the cell with the live read. A project outside the
  // in-flight set is "not in flight".
  const projects = await request.get("/api/projects?limit=200", { headers: authFor() });
  expect(projects.ok()).toBe(true);
  const document = (await projects.json()) as { items: { id: string; key: string }[] };
  const live = document.items.find((project) => project.id === projectId);
  expect(live, "the fixture project is in the live projects read").toBeTruthy();
  const inFlight = await invoke<{ items: { key: string; status: string }[] }>(
    request,
    "portfolio.in_flight",
    {},
  );
  const entry = inFlight.items.find((item) => item.key === live!.key);
  const expectedStatus = entry ? entry.status : "not in flight";

  await page.goto("/portfolio");
  await page.getByTestId("portfolio-tab-backlog").click();
  const table = page.getByTestId("portfolio-capacity");
  const row = table.locator(`tr[data-project-id="${projectId}"]`);
  await expect(row).toBeVisible();
  // One open, un-carded deliverable: the same live read the WSJF tab ranks.
  await expect(row).toContainText("1");
  // Column 3 is In flight; its text is exactly the live status.
  await expect(row.locator("td").nth(2)).toHaveText(expectedStatus);
  await expect(page.locator("[data-fixture]")).toHaveCount(0);
});

// #2598 — the Portfolio workspace: URL-state tabs, typed dependency edges and the delivery level
// selector. Every panel reads the tenant's own rows; no tab renders a fixture row.

/** A programme project with its template board and one card on the Intake lane. */
async function projectWithCard(
  request: Parameters<typeof invoke>[0],
  programmeId: string,
  title: string,
): Promise<{ projectId: string; cardId: string }> {
  const project = await invoke<{ id: string; key: string }>(request, "projects.create", {
    title,
    project_type_code: "delivery",
    programme_id: programmeId,
    test_row: true,
  });
  const view = await getJson<{ boards: { id: string }[] }>(
    request,
    `/api/projects/${project.id}`,
  );
  const boardId = view.boards[0].id;
  const board = await getJson<{
    board: { id: string };
    lists: { list: { id: string; kind: string } }[];
  }>(request, `/api/boards/${boardId}`);
  const intake = board.lists.find((lane) => lane.list.kind === "intake") ?? board.lists[0];
  const card = await invoke<{ id: string }>(request, "cards.create", {
    board_id: boardId,
    list_id: intake.list.id,
    name: title,
    card_type_code: "bug",
  });
  return { projectId: project.id, cardId: card.id };
}

test("@verify=portfolio-tabs-1 the selected tab follows the URL and defaults to Overview", async ({
  page,
}) => {
  await page.goto("/portfolio");
  // The screen reads every project's WBS rows on load; at the suite's tenant size under load
  // that can outlast the 10 s expect default (measured in the full suite).
  await expect(page.getByTestId("portfolio-overview")).toBeVisible({ timeout: 30_000 });
  await expect(page.getByTestId("portfolio-tab-overview")).toHaveClass(/selected/);

  await page.getByTestId("portfolio-tab-backlog").click();
  await expect(page).toHaveURL(/[?&]tab=backlog(&|$)/);
  await expect(page.getByTestId("portfolio-tab-backlog")).toHaveClass(/selected/);

  // A reload keeps the Backlog tab selected.
  await page.reload();
  await expect(page.getByTestId("portfolio-tab-backlog")).toHaveClass(/selected/, {
    timeout: 30_000,
  });
  await expect(page.getByTestId("capacity-note")).toBeVisible();

  // An absent or unknown tab facet opens Overview.
  await page.goto("/portfolio?tab=not-a-tab");
  await expect(page.getByTestId("portfolio-overview")).toBeVisible();
  await expect(page.getByTestId("portfolio-tab-overview")).toHaveClass(/selected/);
  await page.goto("/portfolio");
  await expect(page.getByTestId("portfolio-overview")).toBeVisible();
});

test("@verify=portfolio-tabs-2 all six tabs render their rows or their named empty state", async ({
  page,
  request,
}) => {
  const programme = await invoke<{ id: string }>(request, "programmes.create", {
    name: `Tabs programme ${Date.now()}`,
  });
  await page.goto(`/portfolio/${programme.id}`);
  await expect(page.getByTestId("portfolio-overview")).toBeVisible();
  await expect(page.getByText("No projects in this programme yet.")).toBeVisible();

  await page.getByTestId("portfolio-tab-in-flight").click();
  await expect(page.getByTestId("in-flight-panel")).toBeVisible();

  await page.getByTestId("portfolio-tab-dependencies").click();
  const dependencies = page.getByTestId("portfolio-dependencies");
  await expect(dependencies).toBeVisible();
  await expect(
    dependencies.getByTestId("dependencies-empty").or(dependencies.getByTestId("dependencies-absent")),
  ).toBeVisible();

  await page.getByTestId("portfolio-tab-programme").click();
  await expect(page.getByTestId("portfolio-programme")).toBeVisible();
  await expect(page.getByRole("heading", { name: "Portfolios" })).toBeVisible();
  await expect(page.getByRole("heading", { name: "L2 · Programme" })).toBeVisible();

  await page.getByTestId("portfolio-tab-backlog").click();
  await expect(page.getByTestId("capacity-note")).toBeVisible();
  await expect(page.getByTestId("portfolio-capacity")).toBeVisible();

  await page.getByTestId("portfolio-tab-delivery").click();
  await expect(page.getByTestId("portfolio-delivery")).toBeVisible();
  await expect(page.getByRole("heading", { name: "L1 · Portfolio" })).toBeVisible();
  await expect(page.getByText("No projects in this programme yet.")).toBeVisible();

  await expect(page.locator("[data-fixture]")).toHaveCount(0);
});

test("@verify=portfolio-tabs-3 typed dependency edges render from to and kind scoped to the programme", async ({
  page,
  request,
}) => {
  const tag = Date.now();
  const programmeB = await invoke<{ id: string }>(request, "programmes.create", {
    name: `Dependency programme B ${tag}`,
  });
  const b1 = await invoke<{ id: string }>(request, "projects.create", {
    title: `Dependency B first ${tag}`,
    project_type_code: "delivery",
    programme_id: programmeB.id,
    test_row: true,
  });
  const b2 = await invoke<{ id: string }>(request, "projects.create", {
    title: `Dependency B second ${tag}`,
    project_type_code: "delivery",
    programme_id: programmeB.id,
    test_row: true,
  });
  await invoke(request, "project_dependencies.create", {
    programme_id: programmeB.id,
    from_project: b1.id,
    to_project: b2.id,
    kind: "blocks",
  });
  const programmeA = await invoke<{ id: string }>(request, "programmes.create", {
    name: `Dependency programme A ${tag}`,
  });
  const a1 = await invoke<{ id: string }>(request, "projects.create", {
    title: `Dependency A first ${tag}`,
    project_type_code: "delivery",
    programme_id: programmeA.id,
    test_row: true,
  });
  const a2 = await invoke<{ id: string }>(request, "projects.create", {
    title: `Dependency A second ${tag}`,
    project_type_code: "delivery",
    programme_id: programmeA.id,
    test_row: true,
  });
  await invoke(request, "project_dependencies.create", {
    programme_id: programmeA.id,
    from_project: a1.id,
    to_project: a2.id,
    kind: "needs",
  });

  await page.goto(`/portfolio/${programmeB.id}?tab=dependencies`);
  const panel = page.getByTestId("portfolio-dependencies");
  await expect(panel.getByTestId("dependencies-table")).toBeVisible();
  const edge = panel.locator(`[data-from="${b1.id}"][data-to="${b2.id}"]`);
  await expect(edge).toBeVisible();
  await expect(edge).toContainText(`Dependency B first ${tag}`);
  await expect(edge).toContainText(`Dependency B second ${tag}`);
  await expect(edge).toContainText("blocks");
  // The other programme's edge is not listed.
  await expect(panel).not.toContainText(`Dependency A first ${tag}`);
  await expect(panel).not.toContainText(`Dependency A second ${tag}`);
});

test("@verify=portfolio-tabs-4 a project with no dependency edge names the empty set", async ({
  page,
  request,
}) => {
  const tag = Date.now();
  const programme = await invoke<{ id: string }>(request, "programmes.create", {
    name: `Empty dependency programme ${tag}`,
  });
  await invoke<{ id: string }>(request, "projects.create", {
    title: `Empty dependency project ${tag}`,
    project_type_code: "delivery",
    programme_id: programme.id,
    test_row: true,
  });

  await page.goto(`/portfolio/${programme.id}?tab=dependencies`);
  const panel = page.getByTestId("portfolio-dependencies");
  await expect(panel.getByTestId("dependencies-empty")).toContainText(
    "No dependency edge is recorded",
  );
  await expect(page.getByTestId("dependency-edge")).toHaveCount(0);
});

test("@verify=portfolio-tabs-5 the level selector narrows the delivery view to a programme and a project", async ({
  page,
  request,
}) => {
  const tag = Date.now();
  const programmeA = await invoke<{ id: string; name: string }>(request, "programmes.create", {
    name: `Delivery programme A ${tag}`,
  });
  const programmeB = await invoke<{ id: string; name: string }>(request, "programmes.create", {
    name: `Delivery programme B ${tag}`,
  });
  const titleA = `Delivery A project ${tag}`;
  const titleB = `Delivery B project ${tag}`;
  await projectWithCard(request, programmeA.id, titleA);
  const projectB = await projectWithCard(request, programmeB.id, titleB);

  await page.goto("/portfolio?tab=delivery");
  const delivery = page.getByTestId("portfolio-delivery");
  await expect(page.getByTestId("delivery-level")).toHaveValue("portfolio");

  await page.getByTestId("delivery-level").selectOption("programme");
  await page.getByTestId("delivery-programme").selectOption({ label: programmeB.name });
  const l1 = page.locator("#l1-projects");
  await expect(l1).toContainText(titleB);
  await expect(l1).not.toContainText(titleA);
  await expect(delivery).not.toContainText(titleA);

  // Selecting the project from the narrowed programme reveals its L3 board and L4 work packages.
  await l1.locator("tr", { hasText: titleB }).getByRole("button", { name: "Open" }).click();
  await expect(page.getByRole("heading", { name: "L3 · Project" })).toBeVisible();
  await expect(page.getByRole("heading", { name: "L4 · Work package" })).toBeVisible();
  await expect(page.locator(`a[href="/card/${projectB.cardId}"]`)).toBeVisible();

  // The project level selector narrows the same view to that one project.
  await page.getByTestId("delivery-level").selectOption("project");
  await page.getByTestId("delivery-project").selectOption(projectB.projectId);
  await expect(l1).toContainText(titleB);
  await expect(l1).not.toContainText(titleA);
  await expect(page.getByRole("heading", { name: "L3 · Project" })).toBeVisible();
});

test("@verify=portfolio-tabs-6 the portfolio level draws the Gantt region and names undated rows", async ({
  page,
  request,
}) => {
  const title = `Undated delivery project ${Date.now()}`;
  // A chartered development project carries a project row and no board, card or run: the
  // server's project_activity has no window for it, so the Gantt row says so.
  const me = await getJson<{ principal: { id: string } }>(request, "/api/me");
  await invoke(request, "development_projects.charter", {
    title,
    repo: "nonagenticai/conveyor",
    lane: `lane/undated-${Date.now()}-${crypto.randomUUID().slice(0, 8)}`,
    implementer_id: me.principal.id,
    acceptance_command: "true",
  });

  await page.goto("/portfolio?tab=delivery");
  await expect(page.getByTestId("delivery-level")).toHaveValue("portfolio");
  const row = page.locator("#l1-projects").locator("tr", { hasText: title });
  await expect(row).toBeVisible();
  await expect(row).toContainText("no dated activity");
  // The rendered Gantt region draws the observed rows and names the undated row honestly.
  const gantt = page.getByTestId("l1-gantt");
  await expect(gantt).toBeVisible();
  const undatedRow = gantt.locator('[data-testid="gantt-row"]', { hasText: title });
  await expect(undatedRow).toBeVisible();
  await expect(undatedRow).toContainText("no dated activity");
});

test("@verify=portfolio-tabs-7 the existing panels render in the Programme and Backlog tabs", async ({
  page,
  request,
}) => {
  const tag = Date.now();
  const name = `Existing panels programme ${tag}`;
  const programme = await invoke<{ id: string }>(request, "programmes.create", { name });
  const tranche = await invoke<{ id: string }>(request, "tranches.create", {
    programme_id: programme.id,
    number: 1,
  });
  await invoke(request, "cadences.create", {
    programme_id: programme.id,
    kind: "pi",
    period: `PI-${tag}`,
    tranche_id: tranche.id,
    starts_on: "2027-01-04",
    ends_on: "2027-02-12",
  });
  const project = await invoke<{ id: string }>(request, "projects.create", {
    title: `Existing panels project ${tag}`,
    project_type_code: "delivery",
    programme_id: programme.id,
    test_row: true,
  });
  const deliverable = `Existing WSJF deliverable ${tag}`;
  await invoke(request, "wbs.create", {
    project_id: project.id,
    kind: "deliverable",
    title: deliverable,
    business_value: 8,
    time_criticality: 5,
    risk_reduction: 3,
    job_size: 2,
  });

  await page.goto("/portfolio");
  await page.getByTestId("portfolio-tab-programme").click();
  const programmeTab = page.getByTestId("portfolio-programme");
  await expect(programmeTab).toBeVisible();
  await expect(page.getByRole("heading", { name: "Portfolios" })).toBeVisible();
  await expect(programmeTab).toContainText(name);
  await expect(page.getByTestId("in-flight-panel")).toBeVisible();

  await page.getByTestId("portfolio-tab-backlog").click();
  await expect(page.getByTestId("portfolio-wsjf-backlog")).toContainText(deliverable);
  await expect(page.getByTestId("portfolio-capacity")).toBeVisible();
  await expect(page.getByTestId("portfolio-capacity")).toContainText("Spend (30d)");
  const capacityRow = page
    .getByTestId("portfolio-capacity")
    .locator(`tr[data-project-id="${project.id}"]`);
  await expect(capacityRow).toBeVisible();
  await expect(capacityRow).toContainText("—*");
  await page.getByRole("combobox", { name: "Cadence programme" }).selectOption({ label: name });
  await expect(page.getByTestId("portfolio-cadences")).toContainText(`PI-${tag}`);
});

test("@verify=portfolio-tabs-8 the existing empty error and refusal states remain honest", async ({
  page,
  request,
}) => {
  test.skip(!isDevAuth(), "the deployed suite has one principal; fr-test is a dev seed");
  // The empty tenant names that no projects exist.
  await as(page, "fr-test");
  await page.goto("/portfolio");
  await expect(page.getByText("No projects in this tenant yet.")).toBeVisible();

  // A failed portfolio read keeps the error panel and its retry.
  await as(page, "alice");
  await page.route(/\/api\/projects\?limit=200/, (route) =>
    route.fulfill({
      status: 500,
      contentType: "application/problem+json",
      body: JSON.stringify({ detail: "forced by the spec" }),
    }),
  );
  await page.goto("/portfolio");
  const panel = page.locator("div.panel.problem[role=alert]");
  await expect(panel.getByRole("heading", { name: "That did not load" })).toBeVisible();
  await expect(panel.getByRole("button", { name: "Try again" })).toBeVisible();
  await page.unroute(/\/api\/projects\?limit=200/);

  // Another tenant's project id is refused by the server.
  const fixture = await createBoardCard(request, `e2e tabs refusal ${Date.now()}`);
  const response = await request.get(`/api/projects/${fixture.projectId}`, {
    headers: authFor("bob"),
  });
  expect(response.status()).toBe(404);
});

// ── T18 (#3141) — the L1–L4 delivery view: Gantt, work-package route, architecture artefacts
// and the server-derived work.progress. Every fixture goes through the real actions; no screen
// renders a fixture and no client authors a percentage.

type T18ProjectRow = {
  id: string;
  key: string;
  name: string;
  status: string;
  version: number;
  programme_id?: string | null;
  meta?: Record<string, unknown>;
};

type T18Lane = { id: string; kind: string; name: string; version: number };

type T18Board = {
  project: T18ProjectRow;
  boardId: string;
  lists: T18Lane[];
  intake: T18Lane;
  active: T18Lane;
  done: T18Lane;
  archive: T18Lane;
};

type T18ProgressEntry = {
  done: number;
  total: number;
  state: string;
  execution: { queued: number; running: number; succeeded: number; failed: number; cancelled: number };
  scenarios: { evidenced: number; total: number };
  specs?: { authored: number; total: number };
  unproven: number;
  inconsistent: number;
};

type T18Progress = {
  portfolio: T18ProgressEntry;
  programme: Record<string, T18ProgressEntry>;
  tranche: Record<string, T18ProgressEntry>;
  project: Record<string, T18ProgressEntry>;
  card: Record<string, T18ProgressEntry>;
};

type T18ArtifactType = {
  id: string;
  key: string;
  name: string;
  artifact_kind: string;
  phase_code: string;
  plateau: string;
};

let t18Sequence = 0;
function t18Unique(prefix: string): string {
  t18Sequence += 1;
  return `${prefix} ${Date.now()}-${t18Sequence}`;
}

/** A project, its template board and its five lanes, through the real actions. */
async function t18Project(
  request: Parameters<typeof invoke>[0],
  title: string,
  opts: { programmeId?: string; trancheId?: string; plan?: { start: string; end: string } } = {},
): Promise<T18Board> {
  const project = await invoke<T18ProjectRow>(request, "projects.create", {
    title,
    project_type_code: "delivery",
    programme_id: opts.programmeId,
    tranche_id: opts.trancheId,
    test_row: true,
  });
  if (opts.plan) {
    await invoke(
      request,
      "projects.update",
      { id: project.id, meta: { plan_start: opts.plan.start, plan_end: opts.plan.end } },
      project.version,
    );
  }
  const view = await getJson<{ boards: { id: string }[] }>(
    request,
    `/api/projects/${project.id}`,
  );
  const boardId = view.boards[0].id;
  const board = await getJson<{ board: { id: string }; lists: { list: T18Lane }[] }>(
    request,
    `/api/boards/${boardId}`,
  );
  const lists = board.lists.map((row) => row.list);
  return {
    project,
    boardId,
    lists,
    intake: lists.find((lane) => lane.kind === "intake")!,
    active: lists.find((lane) => lane.kind === "active")!,
    done: lists.find((lane) => lane.kind === "done")!,
    archive: lists.find((lane) => lane.kind === "archive")!,
  };
}

async function t18Card(
  request: Parameters<typeof invoke>[0],
  fixture: T18Board,
  name: string,
  opts: {
    cardType?: string;
    listId?: string;
    parentCardId?: string;
    meta?: Record<string, unknown>;
  } = {},
): Promise<{ id: string; version: number; name: string }> {
  return invoke(request, "cards.create", {
    board_id: fixture.boardId,
    list_id: opts.listId ?? fixture.intake.id,
    name,
    card_type_code: opts.cardType ?? "bug",
    parent_card_id: opts.parentCardId,
    meta: opts.meta,
  });
}

const T18_FEATURE = `Feature: the work package is judged per scenario

  @verify=SC1
  Scenario: the only scenario
    Given a work package
    When the work runs
    Then the outcome appears
`;

const T18_DOR = {
  independent: { met: true, evidence: "no blocked-by link" },
  negotiable: { met: true, evidence: "outcome fixed; approach settled at delivery" },
  valuable: { met: true, evidence: "the story's so-that names the benefit" },
  estimable: { met: true, evidence: "the baseline and every file are named" },
  small: { met: true, evidence: "one work package, one run" },
  testable: { met: true, evidence: "every scenario carries @verify" },
};

/** A WBS work package linked to a new card, optionally with its §5.8 spec authored. */
async function t18WorkPackage(
  request: Parameters<typeof invoke>[0],
  fixture: T18Board,
  title: string,
  opts: {
    cardType?: string;
    listId?: string;
    meta?: Record<string, unknown>;
    withSpec?: boolean;
  } = {},
): Promise<{ cardId: string; wbsId: string }> {
  const card = await t18Card(request, fixture, title, opts);
  const wbs = await invoke<{ id: string }>(request, "wbs.create", {
    project_id: fixture.project.id,
    kind: "work_package",
    title: `${title} WP`,
    card_id: card.id,
  });
  if (opts.withSpec !== false) {
    await invoke(request, "cards.spec_put", {
      card_id: card.id,
      story_persona: "delivery lead",
      story_action: "the work package to carry its acceptance",
      story_benefit: "done is judged per scenario",
      feature: T18_FEATURE,
      dor: T18_DOR,
    });
  }
  return { cardId: card.id, wbsId: wbs.id };
}

/** The server's derived work.progress through the owning read (`portfolio.in_flight`). */
async function t18Progress(request: Parameters<typeof invoke>[0]): Promise<T18Progress> {
  const output = await invoke<{ progress: T18Progress; project_activity: unknown[] }>(
    request,
    "portfolio.in_flight",
    {},
  );
  expect(output.progress, "portfolio.in_flight carries the derived work.progress").toBeTruthy();
  return output.progress;
}

/** The one text the progress line renders — the server's exact integers, no percentage. */
function t18ProgressText(entry: T18ProgressEntry): string {
  if (entry.state === "empty" || entry.total === 0) return "no work packages";
  return (
    `${entry.done}/${entry.total} work packages · state ${entry.state} · ` +
    `scenarios ${entry.scenarios.evidenced}/${entry.scenarios.total} · ` +
    `execution queued ${entry.execution.queued} running ${entry.execution.running} ` +
    `succeeded ${entry.execution.succeeded} failed ${entry.execution.failed} ` +
    `cancelled ${entry.execution.cancelled} · ` +
    `${entry.unproven} done_unproven · ${entry.inconsistent} inconsistent · ` +
    `specs ${entry.specs?.authored ?? 0}/${entry.specs?.total ?? 0}`
  );
}

async function assertProgress(locator: Locator, expected: T18ProgressEntry): Promise<void> {
  expect(expected, "the server published this progress entry").toBeTruthy();
  await expect(locator).toBeVisible();
  await expect(locator).toHaveAttribute("data-done", String(expected.done));
  await expect(locator).toHaveAttribute("data-total", String(expected.total));
  await expect(locator).toHaveAttribute("data-state", expected.state);
  await expect(locator).toHaveAttribute(
    "data-scenarios-evidenced",
    String(expected.scenarios.evidenced),
  );
  await expect(locator).toHaveAttribute("data-scenarios-total", String(expected.scenarios.total));
  await expect(locator).toHaveAttribute("data-unproven", String(expected.unproven));
  await expect(locator).toHaveAttribute("data-inconsistent", String(expected.inconsistent));
  await expect(locator).toHaveAttribute("data-exec-queued", String(expected.execution.queued));
  await expect(locator).toHaveAttribute("data-exec-running", String(expected.execution.running));
  await expect(locator).toHaveAttribute("data-exec-succeeded", String(expected.execution.succeeded));
  await expect(locator).toHaveAttribute("data-exec-failed", String(expected.execution.failed));
  await expect(locator).toHaveAttribute("data-exec-cancelled", String(expected.execution.cancelled));
  const text = t18ProgressText(expected);
  await expect(locator).toHaveText(text);
  expect(text, "no client-authored percentage").not.toMatch(/\d\s*%/);
}

/** The tenant's artefact standard; a fresh tenant gets a tailored profile so the standard exists. */
async function t18Standard(
  request: Parameters<typeof invoke>[0],
): Promise<T18ArtifactType[]> {
  let standard = (
    await invoke<{ standard: T18ArtifactType[] }>(request, "architecture.profile_get", {})
  ).standard;
  if (standard.length === 0) {
    const tag = Date.now();
    await invoke(request, "architecture.profile_tailor", {
      key: `e2e_t18_profile_${tag}`,
      name: `e2e T18 profile ${tag}`,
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
      await invoke<{ standard: T18ArtifactType[] }>(request, "architecture.profile_get", {})
    ).standard;
  }
  return standard;
}

/** A project row with no recorded activity: a chartered development project has no board/card/run. */
async function t18UndatedProject(
  request: Parameters<typeof invoke>[0],
  title: string,
): Promise<void> {
  const me = await getJson<{ principal: { id: string } }>(request, "/api/me");
  await invoke(request, "development_projects.charter", {
    title,
    repo: "nonagenticai/conveyor",
    lane: `lane/t18-${Date.now()}-${++t18Sequence}`,
    implementer_id: me.principal.id,
    acceptance_command: "true",
  });
}

// @verify=VIEWP1.1 — the L1 portfolio Gantt draws one actuals bar per programme/standalone
// initiative from observed activity, and an undated row says so instead of inventing a bar.
test("@verify=VIEWP1.1 the L1 portfolio Gantt draws actuals bars and names undated rows", async ({
  page,
  request,
}) => {
  const tag = Date.now();
  const programme = await invoke<{ id: string; name: string }>(request, "programmes.create", {
    name: t18Unique("T18 gantt programme"),
  });
  const member = await t18Project(request, t18Unique("T18 gantt project"), {
    programmeId: programme.id,
  });
  await t18Card(request, member, t18Unique("T18 gantt card"));
  const standaloneTitle = t18Unique("T18 standalone gantt");
  const standalone = await t18Project(request, standaloneTitle);
  await t18Card(request, standalone, t18Unique("T18 standalone card"));
  const undatedTitle = t18Unique("T18 undated deliverable");
  await t18UndatedProject(request, undatedTitle);
  const progress = await t18Progress(request);
  expect(progress.programme[programme.id], `the programme entry (${tag})`).toBeTruthy();

  await page.goto("/portfolio?tab=delivery");
  const gantt = page.getByTestId("l1-gantt");
  await expect(gantt).toBeVisible();
  const programmeRow = gantt.locator('[data-testid="gantt-row"]', { hasText: programme.name });
  await expect(programmeRow).toBeVisible();
  await expect(programmeRow.locator('[data-testid="gantt-actual"]')).toBeVisible();
  const standaloneRow = gantt.locator('[data-testid="gantt-row"]', { hasText: standaloneTitle });
  await expect(standaloneRow).toBeVisible();
  await expect(standaloneRow.locator('[data-testid="gantt-actual"]')).toBeVisible();
  const undatedRow = gantt.locator('[data-testid="gantt-row"]', { hasText: undatedTitle });
  await expect(undatedRow).toBeVisible();
  await expect(undatedRow.locator('[data-testid="gantt-nodate"]')).toHaveText("no dated activity");
  await expect(undatedRow.locator('[data-testid="gantt-actual"]')).toHaveCount(0);
  await assertProgress(
    page.getByTestId(`progress-programme-${programme.id}`),
    progress.programme[programme.id],
  );
});

// @verify=VIEWP1.2 — the L3 project Gantt draws one actuals bar per root work package; a dashed
// planned track appears only when the project records both plan dates; an undated project says so.
test("@verify=VIEWP1.2 the L3 project Gantt draws root work packages and planned tracks only with both dates", async ({
  page,
  request,
}) => {
  const tag = Date.now();
  const plannedTitle = t18Unique("T18 planned gantt");
  const plannedWp = t18Unique("T18 planned wp");
  const planned = await t18Project(request, plannedTitle, {
    plan: { start: "2027-01-04", end: "2027-02-12" },
  });
  await t18WorkPackage(request, planned, plannedWp);
  const unplannedTitle = t18Unique("T18 unplanned gantt");
  const unplannedWp = t18Unique("T18 unplanned wp");
  const unplanned = await t18Project(request, unplannedTitle);
  await t18WorkPackage(request, unplanned, unplannedWp);
  const undatedTitle = t18Unique("T18 undated project gantt");
  await t18Project(request, undatedTitle);

  await page.goto("/portfolio?tab=delivery");
  await page
    .locator("#l1-projects tr", { hasText: plannedTitle })
    .getByRole("button", { name: "Open" })
    .click();
  await expect(page.getByRole("heading", { name: "L3 · Project" })).toBeVisible();
  const gantt = page.getByTestId("l3-gantt");
  await expect(gantt).toBeVisible();
  const plannedRow = gantt.locator('[data-testid="l3-gantt-row"]', { hasText: plannedWp });
  await expect(plannedRow).toBeVisible();
  await expect(plannedRow.locator('[data-testid="gantt-actual"]')).toBeVisible();
  await expect(plannedRow.locator('[data-testid="gantt-plan"]')).toBeVisible();

  // The project with no recorded plan dates draws the actuals bar and no dashed planned track.
  await page
    .locator("#l1-projects tr", { hasText: unplannedTitle })
    .getByRole("button", { name: "Open" })
    .click();
  const unplannedRow = gantt.locator('[data-testid="l3-gantt-row"]', { hasText: unplannedWp });
  await expect(unplannedRow).toBeVisible();
  await expect(unplannedRow.locator('[data-testid="gantt-actual"]')).toBeVisible();
  await expect(gantt.locator('[data-testid="gantt-plan"]')).toHaveCount(0);

  // A project with no dated work says so instead of drawing an invented bar.
  await page
    .locator("#l1-projects tr", { hasText: undatedTitle })
    .getByRole("button", { name: "Open" })
    .click();
  await expect(gantt.getByTestId("l3-gantt-empty")).toContainText("no dated activity");
  await expect(gantt.locator('[data-testid="gantt-actual"]')).toHaveCount(0);
  await expect(gantt.locator('[data-testid="gantt-plan"]')).toHaveCount(0);
});

// @verify=VIEWP1.3 — the updated portfolio spec asserts the rendered Gantt region and the
// "no dated activity" row copy instead of expecting a Gantt count of 0.
test("@verify=VIEWP1.3 the portfolio spec asserts the drawn Gantt region and the no dated activity row copy", async ({
  page,
  request,
}) => {
  const undatedTitle = t18Unique("T18 spec undated");
  await t18UndatedProject(request, undatedTitle);
  await page.goto("/portfolio?tab=delivery");
  const gantt = page.getByTestId("l1-gantt");
  await expect(gantt).toBeVisible();
  const row = gantt.locator('[data-testid="gantt-row"]', { hasText: undatedTitle });
  await expect(row).toBeVisible();
  await expect(row).toContainText("no dated activity");
  await expect(row.locator('[data-testid="gantt-nodate"]')).toHaveText("no dated activity");
});

// @verify=VIEWP2.1 — the L4 work-package route renders the board from the tenant's own reads and
// refuses a card id not on the named project's boards.
test("@verify=VIEWP2.1 the work-package route renders the L4 board from tenant reads and refuses an off-project card", async ({
  page,
  request,
}) => {
  const fixture = await t18Project(request, t18Unique("T18 wp board"));
  const cardTitle = t18Unique("T18 wp board card");
  const { cardId } = await t18WorkPackage(request, fixture, cardTitle);
  const childTitle = t18Unique("T18 wp child");
  const child = await t18Card(request, fixture, childTitle, {
    parentCardId: cardId,
    listId: fixture.active.id,
  });
  const other = await t18Project(request, t18Unique("T18 other project"));
  const otherCard = await t18Card(request, other, t18Unique("T18 other card"));
  const progress = await t18Progress(request);

  await page.goto(`/projects/${fixture.project.id}/wp/${cardId}`);
  await expect(page.getByRole("heading", { name: cardTitle, level: 1 })).toBeVisible();
  const spec = page.getByTestId("work-package-spec");
  await expect(spec).toContainText(
    "As a delivery lead, I want the work package to carry its acceptance, so that done is judged per scenario.",
  );
  await expect(page.getByTestId("work-package-scenarios")).toContainText("the only scenario");
  await expect(page.getByTestId("work-package-invest")).toContainText("Independent");
  await expect(page.getByTestId("work-package-dod")).toContainText("the-only-scenario");
  const execution = page.getByTestId("wp-execution");
  await expect(execution).toBeVisible();
  await expect(execution).toContainText("No run is recorded for this card yet.");
  await expect(page.getByTestId("wp-children")).toContainText(childTitle);
  await expect(page.locator(`[data-child-id="${child.id}"]`)).toBeVisible();
  await assertProgress(page.getByTestId(`progress-card-${cardId}`), progress.card[cardId]);
  await expect(page.locator("[data-fixture]")).toHaveCount(0);

  // A card id not on the named project's boards is refused rather than rendered.
  await page.goto(`/projects/${fixture.project.id}/wp/${otherCard.id}`);
  await expect(page.getByTestId("wp-refused")).toBeVisible();
  await expect(page.getByTestId("wp-refused")).toContainText("not on project");
  await expect(page.getByTestId("work-package-spec")).toHaveCount(0);
});

// @verify=VIEWP2.2 — the delivery view's L4 row links to the work-package route, and a missing
// or non-work-package card shows an honest state, never a fixture.
test("@verify=VIEWP2.2 the delivery view links the work package to its own route and states missing or non-work-package cards honestly", async ({
  page,
  request,
}) => {
  const fixture = await t18Project(request, t18Unique("T18 wp link"));
  const cardTitle = t18Unique("T18 wp link card");
  const { cardId } = await t18WorkPackage(request, fixture, cardTitle);
  const plainTitle = t18Unique("T18 plain card");
  const plain = await t18Card(request, fixture, plainTitle);
  const projectTitle = fixture.project.name;

  await page.goto("/portfolio?tab=delivery");
  const row = page.locator("#l1-projects tr", { hasText: projectTitle });
  await expect(row).toBeVisible();
  await row.getByRole("button", { name: "Open" }).click();
  await expect(page.getByRole("heading", { name: "L4 · Work package" })).toBeVisible();
  const wpRow = page
    .locator('section[aria-labelledby="l4-cards"] tr', { hasText: cardTitle });
  await expect(wpRow).toBeVisible();
  const link = wpRow.getByRole("link", { name: "Open work package" });
  await expect(link).toHaveAttribute("href", `/projects/${fixture.project.id}/wp/${cardId}`);
  await link.click();
  await expect(page).toHaveURL(
    new RegExp(`/projects/${fixture.project.id}/wp/${cardId}$`),
  );
  await expect(page.getByRole("heading", { name: cardTitle, level: 1 })).toBeVisible();
  await expect(page.getByTestId("work-package-spec")).toBeVisible();

  // Missing card: an honest refusal, never a fixture.
  await page.goto(`/projects/${fixture.project.id}/wp/${crypto.randomUUID()}`);
  await expect(page.getByTestId("wp-refused")).toBeVisible();
  await expect(page.locator("[data-fixture]")).toHaveCount(0);

  // A card that is not a work package shows the honest non-work-package state.
  await page.goto(`/projects/${fixture.project.id}/wp/${plain.id}`);
  await expect(page.getByTestId("wp-not-work-package")).toContainText("not a work package");
  await expect(page.getByTestId("work-package-spec")).toHaveCount(0);
});

// @verify=VIEWP3.1 — the work-package panel reads architecture.artifacts_* and renders the type
// card, the entry-drawn diagram with its caption, unrecorded notation/document and the
// non-diagram-key honest line.
test("@verify=VIEWP3.1 the work-package panel renders its architecture artefacts by type", async ({
  page,
  request,
}) => {
  const standard = await t18Standard(request);
  const diagramType = standard.find((row) => row.key === "benefits_diagram");
  expect(diagramType, "the seeded standard carries the benefits diagram type").toBeTruthy();
  const fixture = await t18Project(request, t18Unique("T18 artefacts"));
  const { cardId } = await t18WorkPackage(request, fixture, t18Unique("T18 artefacts card"), {
    meta: { artefact: "benefits-diagram" },
  });
  const nonDiagram = await t18WorkPackage(
    request,
    fixture,
    t18Unique("T18 artefacts matrix card"),
    { meta: { artefact: "stakeholder_map" } },
  );
  const diagramTitle = t18Unique("T18 benefits diagram");
  await invoke(request, "architecture.artifacts_create", {
    project_id: fixture.project.id,
    artifact_type_id: diagramType!.id,
    phase_code: diagramType!.phase_code,
    plateau: diagramType!.plateau,
    artifact_kind: "diagram",
    title: diagramTitle,
    meta: { viewpoint: "Benefits overview (management review)" },
    entries: [
      {
        axis_a: "Benefit: faster triage",
        axis_b: "Outcome: 30% quicker resolution",
        position: 0,
      },
      { axis_a: "Capability: intake", axis_b: "Owner: operations", position: 1 },
    ],
  });

  await page.goto(`/projects/${fixture.project.id}/wp/${cardId}`);
  const artefacts = page.getByTestId("work-package-artefacts");
  await expect(artefacts).toBeVisible();
  const packageCard = page.getByTestId("diagram-package-card");
  await expect(packageCard).toBeVisible();
  await expect(packageCard).toHaveAttribute("data-type", "benefits_diagram");
  await expect(packageCard).toContainText("Benefits Diagram");
  const diagram = page.getByTestId("diagram-artefact").filter({ hasText: diagramTitle });
  await expect(diagram).toBeVisible();
  const drawing = diagram.getByTestId("diagram-drawing");
  await expect(drawing).toContainText("Benefit: faster triage");
  await expect(drawing).toContainText("Outcome: 30% quicker resolution");
  const caption = diagram.getByTestId("diagram-caption");
  await expect(caption).toContainText("Type Benefits Diagram");
  await expect(caption).toContainText(`phase ${diagramType!.phase_code}`);
  await expect(caption).toContainText(`plateau ${diagramType!.plateau}`);
  await expect(caption).toContainText("viewpoint Benefits overview (management review)");
  await expect(caption).toContainText("notation not recorded");
  await expect(caption).toContainText("no document linked");

  // A key that is not a diagram type produces no diagram artefact.
  await page.goto(`/projects/${fixture.project.id}/wp/${nonDiagram.cardId}`);
  const none = page.getByTestId("diagram-package-none");
  await expect(none).toBeVisible();
  await expect(none).toContainText("not a standard diagram type");
  await expect(none).toContainText("produces no diagram artefact");
  await expect(page.getByTestId("diagram-package-card")).toHaveCount(0);
});

// @verify=VIEWP3.2 — the Artefact repository view counts the standard's diagram types including
// the untyped count, names the three notations and shows the honest empty state.
test("@verify=VIEWP3.2 the artefact repository counts diagram types and names the three notations", async ({
  page,
  request,
}) => {
  const standard = await t18Standard(request);
  const diagramType = standard.find((row) => row.key === "benefits_diagram")!;
  expect(diagramType, "the seeded standard carries the benefits diagram type").toBeTruthy();
  const fixture = await t18Project(request, t18Unique("T18 repo"));
  const { cardId } = await t18WorkPackage(request, fixture, t18Unique("T18 repo card"), {
    meta: { artefact: "benefits_diagram" },
  });
  await invoke(request, "architecture.artifacts_create", {
    project_id: fixture.project.id,
    artifact_type_id: diagramType.id,
    phase_code: diagramType.phase_code,
    plateau: diagramType.plateau,
    artifact_kind: "diagram",
    title: t18Unique("T18 repo diagram"),
  });
  const all = await invoke<{
    items: { id: string; artifact_kind: string; artifact_type_id?: string | null }[];
  }>(request, "architecture.artifacts_list", {});
  const diagrams = all.items.filter((row) => row.artifact_kind === "diagram");
  const standardIds = new Set(standard.map((row) => row.id));
  const expectedCount = diagrams.filter((row) => row.artifact_type_id === diagramType.id).length;
  const expectedUntyped = diagrams.filter(
    (row) => !row.artifact_type_id || !standardIds.has(row.artifact_type_id),
  ).length;

  await page.goto(`/projects/${fixture.project.id}/wp/${cardId}`);
  // Wait for the work-package spec read to settle: its completion rebuilds the panel and would
  // reset the repository toggle if the click landed before it.
  await expect(page.getByTestId("work-package-spec")).toContainText("User story");
  await page.getByTestId("wp-artefact-repository-toggle").click();
  const repo = page.getByTestId("wp-artefact-repository");
  await expect(repo).toBeVisible();
  const typeCard = repo.locator(
    '[data-testid="diagram-type-card"][data-type="benefits_diagram"]',
  );
  await expect(typeCard).toContainText("Benefits Diagram");
  await expect(typeCard).toContainText(`${expectedCount} artefact`);
  const untyped = repo.getByTestId("diagram-type-untyped");
  await expect(untyped).toContainText("Untyped");
  await expect(untyped).toContainText(`${expectedUntyped} artefact`);
  const legend = repo.getByTestId("diagram-legend");
  await expect(legend).toContainText("ArchiMate 3.2");
  await expect(legend).toContainText("UML 2.5.1");
  await expect(legend).toContainText("BPMN 2.0");

  // Honest empty state when no diagram artefact exists (the server answers empty).
  await page.route(/\/api\/actions\/architecture\.artifacts_list\/invocations/, (route) =>
    route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({ output: { items: [], next_cursor: null } }),
    }),
  );
  await page.goto(`/projects/${fixture.project.id}/wp/${cardId}`);
  await expect(page.getByTestId("work-package-spec")).toContainText("User story");
  await page.getByTestId("wp-artefact-repository-toggle").click();
  await expect(page.getByTestId("artefact-repository-empty")).toContainText(
    "No diagram artefact exists in this tenant yet.",
  );
  await expect(page.getByTestId("diagram-type-untyped")).toContainText("0 artefacts");
  await page.unroute(/\/api\/actions\/architecture\.artifacts_list\/invocations/);
});

// @verify=VIEWP4.1 — the app displays the server-derived work.progress counts at portfolio,
// programme, tranche, project and card levels, with no client-authored percentage.
test("@verify=VIEWP4.1 the app displays the server-derived work.progress counts at every level", async ({
  page,
  request,
}) => {
  const programme = await invoke<{ id: string; name: string }>(request, "programmes.create", {
    name: t18Unique("T18 progress programme"),
  });
  const tranche = await invoke<{ id: string }>(request, "tranches.create", {
    programme_id: programme.id,
    number: 1,
  });
  const fixture = await t18Project(request, t18Unique("T18 progress project"), {
    programmeId: programme.id,
    trancheId: tranche.id,
  });
  await invoke(
    request,
    "projects.programme_meta",
    { id: fixture.project.id, meta: { tranche: 1 } },
    fixture.project.version,
  );
  const { cardId } = await t18WorkPackage(request, fixture, t18Unique("T18 progress card"));
  const progress = await t18Progress(request);
  const levels = {
    portfolio: progress.portfolio,
    programme: progress.programme[programme.id],
    tranche: progress.tranche[tranche.id],
    project: progress.project[fixture.project.id],
    card: progress.card[cardId],
  };
  for (const [level, entry] of Object.entries(levels)) {
    expect(entry, `the server publishes work.progress.${level}`).toBeTruthy();
  }

  await page.goto("/portfolio?tab=delivery");
  await assertProgress(page.getByTestId("progress-portfolio"), levels.portfolio);
  await page.getByTestId("delivery-level").selectOption("programme");
  await page.getByTestId("delivery-programme").selectOption({ label: programme.name });
  await assertProgress(
    page.getByTestId(`progress-programme-${programme.id}`),
    levels.programme,
  );
  await assertProgress(
    page.getByTestId(`progress-project-${fixture.project.id}`),
    levels.project,
  );
  await assertProgress(
    page.getByTestId(`progress-tranche-${tranche.id}`),
    levels.tranche,
  );
  await page
    .locator("#l1-projects tr", { hasText: fixture.project.name })
    .getByRole("button", { name: "Open" })
    .click();
  await expect(page.getByRole("heading", { name: "L4 · Work package" })).toBeVisible();
  await assertProgress(page.getByTestId(`progress-card-${cardId}`), levels.card);
  for (const value of await page.locator(".work-progress").allInnerTexts()) {
    expect(value, "no client-authored percentage").not.toMatch(/\d\s*%/);
  }
});

// @verify=VIEWP4.2 — empty, done_unproven, inconsistent and execution-only levels are named
// honestly and never counted as completion.
test("@verify=VIEWP4.2 empty, done_unproven, inconsistent and execution-only counts are named honestly", async ({
  page,
  request,
}) => {
  // empty: a project with no root work package.
  const emptyTitle = t18Unique("T18 empty wp");
  const emptyFixture = await t18Project(request, emptyTitle);
  // done_unproven: a work package in a done/archive lane with no evidenced §5.8 DoD. A work
  // package is linked from a live lane (the gate refuses a card already in done), then moved to
  // the archive lane: archive counts as a done lane and its DoD is not evidenced.
  const unprovenFixture = await t18Project(request, t18Unique("T18 unproven wp"));
  const unprovenCard = await t18Card(request, unprovenFixture, t18Unique("T18 unproven card"), {
    cardType: "feature",
  });
  await invoke(request, "wbs.create", {
    project_id: unprovenFixture.project.id,
    kind: "work_package",
    title: t18Unique("T18 unproven wp node"),
    card_id: unprovenCard.id,
  });
  await invoke(
    request,
    "cards.move",
    { id: unprovenCard.id, list_id: unprovenFixture.archive.id },
    unprovenCard.version,
  );
  // inconsistent: a done/archive parent work package with an unfinished child.
  const inconsistentFixture = await t18Project(request, t18Unique("T18 inconsistent wp"));
  const parent = await t18Card(
    request,
    inconsistentFixture,
    t18Unique("T18 inconsistent parent"),
    { cardType: "feature" },
  );
  await t18Card(request, inconsistentFixture, t18Unique("T18 inconsistent child"), {
    listId: inconsistentFixture.active.id,
    parentCardId: parent.id,
  });
  await invoke(request, "wbs.create", {
    project_id: inconsistentFixture.project.id,
    kind: "work_package",
    title: t18Unique("T18 inconsistent wp node"),
    card_id: parent.id,
  });
  await invoke(
    request,
    "cards.move",
    { id: parent.id, list_id: inconsistentFixture.archive.id },
    parent.version,
  );
  // execution-only: a succeeded run on an open work package card.
  const execFixture = await t18Project(request, t18Unique("T18 execution wp"));
  const exec = await t18WorkPackage(request, execFixture, t18Unique("T18 execution card"));
  const run = await invoke<{ id: string }>(request, "runs.create", {
    card_id: exec.cardId,
    scenario_keys: ["the-only-scenario"],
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

  const progress = await t18Progress(request);
  const emptyEntry = progress.project[emptyFixture.project.id];
  const unprovenEntry = progress.project[unprovenFixture.project.id];
  const inconsistentEntry = progress.project[inconsistentFixture.project.id];
  const execEntry = progress.project[execFixture.project.id];
  expect(emptyEntry.state).toBe("empty");
  expect(emptyEntry.total).toBe(0);
  expect(unprovenEntry.unproven).toBe(1);
  expect(unprovenEntry.done).toBe(0);
  expect(inconsistentEntry.inconsistent).toBe(1);
  expect(inconsistentEntry.done).toBe(0);
  expect(execEntry.done).toBe(0);
  expect(execEntry.execution.succeeded).toBe(1);
  expect(execEntry.state).not.toBe("completed");

  await page.goto("/portfolio?tab=delivery");
  const table = page.locator("#l1-projects");
  // empty level: "no work packages", never 0% or 100%.
  const emptyRow = table.locator("tr", { hasText: emptyTitle });
  await expect(emptyRow).toBeVisible();
  const emptyProgress = emptyRow.locator(
    `[data-testid="progress-project-${emptyFixture.project.id}"]`,
  );
  await assertProgress(emptyProgress, emptyEntry);
  await expect(emptyProgress).toHaveText("no work packages");
  const emptyRowText = (await emptyRow.innerText()).replace(/\s+/g, " ");
  expect(emptyRowText).not.toMatch(/0\s*%/);
  expect(emptyRowText).not.toMatch(/100\s*%/);
  expect(emptyRowText).not.toContain("0/0");
  // done_unproven: named, not counted done.
  const unprovenProgress = table.locator(
    `tr[data-project-id="${unprovenFixture.project.id}"] [data-testid="progress-project-${unprovenFixture.project.id}"]`,
  );
  await assertProgress(unprovenProgress, unprovenEntry);
  await expect(unprovenProgress).toContainText("1 done_unproven");
  await expect(unprovenProgress).toHaveAttribute("data-done", "0");
  // inconsistent: named, not counted done.
  const inconsistentProgress = table.locator(
    `tr[data-project-id="${inconsistentFixture.project.id}"] [data-testid="progress-project-${inconsistentFixture.project.id}"]`,
  );
  await assertProgress(inconsistentProgress, inconsistentEntry);
  await expect(inconsistentProgress).toContainText("1 inconsistent");
  await expect(inconsistentProgress).toHaveAttribute("data-done", "0");
  // execution-only: the succeeded run counts as execution evidence, never completion.
  const execProgress = table.locator(
    `tr[data-project-id="${execFixture.project.id}"] [data-testid="progress-project-${execFixture.project.id}"]`,
  );
  await assertProgress(execProgress, execEntry);
  await expect(execProgress).toHaveAttribute("data-exec-succeeded", "1");
  await expect(execProgress).toHaveAttribute("data-done", "0");
  await expect(execProgress).toHaveAttribute("data-state", "in_progress");
  await expect(execProgress).not.toContainText("completed");
});

// @verify=VIEWP4.3 — the updated portfolio spec asserts the displayed work.progress counts and
// the "no work packages" empty copy, with no assertion that a Gantt count is 0.
test("@verify=VIEWP4.3 the portfolio spec asserts the displayed progress and the no work packages empty copy", async ({
  page,
  request,
}) => {
  const fixture = await t18Project(request, t18Unique("T18 spec progress"));
  const progress = await t18Progress(request);
  await page.goto("/portfolio?tab=delivery");
  await assertProgress(page.getByTestId("progress-portfolio"), progress.portfolio);
  const row = page.locator(`#l1-projects tr[data-project-id="${fixture.project.id}"]`);
  const line = row.locator(`[data-testid="progress-project-${fixture.project.id}"]`);
  await assertProgress(line, progress.project[fixture.project.id]);
  await expect(line).toHaveText("no work packages");
  await expect(page.getByTestId("l1-gantt")).toBeVisible();
});

// ── T18 #3189 — the L2 programme delivery view: tranche grouping, timeline, benefit and
// capability rails. Every fixture is created through the real actions; no assertion is
// weakened and no fixture row is rendered.

/** Serve the action manifest without one action so ctx.has_action sees it absent. */
async function withoutAction(page: Page, name: string) {
  await page.route(/\/api\/actions$/, async (route) => {
    const response = await route.fetch();
    const body = (await response.json()) as { actions: { name: string }[] };
    body.actions = body.actions.filter((action) => action.name !== name);
    await route.fulfill({ response, json: body });
  });
}

/** A programme member carrying meta.tranche and optionally both plan dates. */
async function l2Project(
  request: Parameters<typeof invoke>[0],
  programmeId: string,
  title: string,
  opts: { tranche?: number; plan?: { start: string; end: string } } = {},
): Promise<{ id: string; key: string; name: string; version: number }> {
  const project = await invoke<{ id: string; key: string; name: string; version: number }>(
    request,
    "projects.create",
    { title, project_type_code: "delivery", programme_id: programmeId, test_row: true },
  );
  if (opts.plan) {
    await invoke(
      request,
      "projects.update",
      { id: project.id, meta: { plan_start: opts.plan.start, plan_end: opts.plan.end } },
      project.version,
    );
  }
  if (opts.tranche !== undefined) {
    const view = await getJson<{ project: { version: number } }>(
      request,
      `/api/projects/${project.id}`,
    );
    await invoke(
      request,
      "projects.programme_meta",
      { id: project.id, meta: { tranche: opts.tranche } },
      view.project.version,
    );
  }
  return project;
}

/** A programme member with no observed activity: a chartered development project has no board. */
async function l2UndatedProject(
  request: Parameters<typeof invoke>[0],
  programmeId: string,
  title: string,
  tranche: number,
): Promise<string> {
  const me = await getJson<{ principal: { id: string } }>(request, "/api/me");
  const chartered = await invoke<{ project_id: string }>(
    request,
    "development_projects.charter",
    {
      title,
      repo: "nonagenticai/conveyor",
      lane: `lane/l2-${Date.now()}-${Math.floor(Math.random() * 10000)}`,
      implementer_id: me.principal.id,
      acceptance_command: "true",
    },
  );
  const view = await getJson<{ project: { version: number } }>(
    request,
    `/api/projects/${chartered.project_id}`,
  );
  await invoke(
    request,
    "projects.programme_meta",
    { id: chartered.project_id, programme_id: programmeId, meta: { tranche } },
    view.project.version,
  );
  return chartered.project_id;
}

/** Add one card to a project's intake lane so its observed activity window is dated. */
async function l2AddCard(
  request: Parameters<typeof invoke>[0],
  projectId: string,
  title: string,
) {
  const view = await getJson<{ boards: { id: string }[] }>(request, `/api/projects/${projectId}`);
  const boardId = view.boards[0].id;
  const board = await getJson<{
    board: { id: string };
    lists: { list: { id: string; kind: string } }[];
  }>(request, `/api/boards/${boardId}`);
  const lane = board.lists.find((row) => row.list.kind === "intake") ?? board.lists[0];
  await invoke(request, "cards.create", {
    board_id: board.board.id,
    list_id: lane.list.id,
    name: title,
    card_type_code: "bug",
  });
}

/**
 * A benefit profile needs its owner job; create the catalogue chain the action validates.
 * Mirrors programme.spec.ts's ownerJob for the same store validation.
 */
async function l2OwnerJob(request: Parameters<typeof invoke>[0]): Promise<string> {
  const stamp = `${Date.now()}_${Math.floor(Math.random() * 1000)}`;
  const industry = await invoke<{ id: string }>(request, "industries.create", {
    key: `l2_benefit_${stamp}`,
    name: `L2 benefit industry ${stamp}`,
  });
  const department = await invoke<{ id: string }>(request, "departments.create", {
    name: `L2 benefit department ${stamp}`,
    industry_id: industry.id,
    ordinal: 1,
    is_primary: true,
  });
  const job = await invoke<{ id: string }>(request, "job_catalogue.create", {
    job_key: `l2_benefit_${stamp}`,
    industry_id: industry.id,
    family: "engineering",
    title: `L2 benefit owner ${stamp}`,
    departments: [{ department_id: department.id, ordinal: 1, is_primary: true }],
  });
  return job.id;
}

// @verify=L2P1.1 — the selected programme's projects group by meta.tranche in ascending order
// with an explicit "Tranche not recorded" group, and an empty programme says so honestly.
test("@verify=L2P1.1 the L2 programme groups its projects by tranche with an unrecorded group", async ({
  page,
  request,
}) => {
  const tag = Date.now();
  const programme = await invoke<{ id: string; name: string }>(request, "programmes.create", {
    name: `L2 grouping programme ${tag}`,
  });
  const emptyProgramme = await invoke<{ id: string; name: string }>(request, "programmes.create", {
    name: `L2 empty programme ${tag}`,
  });
  const t2 = await l2Project(request, programme.id, `L2 tranche two ${tag}`, { tranche: 2 });
  const t1 = await l2Project(request, programme.id, `L2 tranche one ${tag}`, { tranche: 1 });
  const untranched = await l2Project(request, programme.id, `L2 untranched ${tag}`);

  await page.goto("/portfolio?tab=delivery");
  await page.getByTestId("delivery-level").selectOption("programme");
  await page.getByTestId("delivery-programme").selectOption({ label: programme.name });

  const l2 = page.getByTestId("l2-programme");
  await expect(l2).toBeVisible();
  const groups = l2.locator('[data-testid="l2-tranche-group"]');
  await expect(groups).toHaveCount(3);
  await expect(groups.nth(0)).toHaveAttribute("data-tranche", "1");
  await expect(groups.nth(0).getByTestId("l2-tranche-group-label")).toHaveText("Tranche 1");
  await expect(groups.nth(0)).toContainText(t1.name);
  await expect(groups.nth(0).getByTestId("l2-tranche-group-count")).toHaveText("1 project");
  await expect(groups.nth(1)).toHaveAttribute("data-tranche", "2");
  await expect(groups.nth(1).getByTestId("l2-tranche-group-label")).toHaveText("Tranche 2");
  await expect(groups.nth(1)).toContainText(t2.name);
  await expect(groups.nth(1)).not.toContainText(t1.name);
  await expect(groups.nth(1).getByTestId("l2-tranche-group-count")).toHaveText("1 project");
  await expect(groups.nth(2)).toHaveAttribute("data-tranche", "unrecorded");
  await expect(groups.nth(2).getByTestId("l2-tranche-group-label")).toHaveText(
    "Tranche not recorded",
  );
  await expect(groups.nth(2)).toContainText(untranched.name);

  // The empty programme says it has no projects, with no invented bar or percentage.
  await page.getByTestId("delivery-programme").selectOption({ label: emptyProgramme.name });
  await expect(l2.getByTestId("l2-no-projects")).toContainText("No projects in this programme");
  await expect(l2.locator('[data-testid="l2-actual"]')).toHaveCount(0);
  await expect(l2.locator('[data-testid="l2-plan"]')).toHaveCount(0);
  await expect(l2).not.toContainText(/\d\s*%/);
});

// @verify=L2P1.2 — bars run from first observed activity to close or the read clock, a dashed
// planned track appears only with both plan dates, and an undated row says "no dated activity".
test("@verify=L2P1.2 the L2 programme timeline draws actuals, planned tracks only with both dates, and undated rows honestly", async ({
  page,
  request,
}) => {
  const tag = Date.now();
  const programme = await invoke<{ id: string; name: string }>(request, "programmes.create", {
    name: `L2 timeline programme ${tag}`,
  });
  const observed = await l2Project(request, programme.id, `L2 observed ${tag}`, { tranche: 1 });
  await l2AddCard(request, observed.id, `L2 observed card ${tag}`);
  const planned = await l2Project(request, programme.id, `L2 planned ${tag}`, {
    tranche: 1,
    plan: { start: "2027-01-04", end: "2027-02-12" },
  });
  const undatedTitle = `L2 undated ${tag}`;
  const undatedId = await l2UndatedProject(request, programme.id, undatedTitle, 1);

  await page.goto(`/portfolio/${programme.id}?tab=delivery`);
  const l2 = page.getByTestId("l2-programme");
  await expect(l2).toBeVisible();

  const observedRow = l2.locator(`[data-testid="l2-project-row"][data-project-id="${observed.id}"]`);
  await expect(observedRow.locator('[data-testid="l2-actual"]')).toBeVisible();
  await expect(observedRow.locator('[data-testid="l2-plan"]')).toHaveCount(0);

  const plannedRow = l2.locator(`[data-testid="l2-project-row"][data-project-id="${planned.id}"]`);
  await expect(plannedRow.locator('[data-testid="l2-actual"]')).toBeVisible();
  await expect(plannedRow.locator('[data-testid="l2-plan"]')).toBeVisible();
  await expect(plannedRow.locator('[data-testid="l2-plan"]')).toHaveAttribute(
    "title",
    /planned 2027-01-04 → 2027-02-12/,
  );

  const undatedRow = l2.locator(`[data-testid="l2-project-row"][data-project-id="${undatedId}"]`);
  await expect(undatedRow.getByTestId("l2-nodate")).toHaveText("no dated activity");
  await expect(undatedRow.locator('[data-testid="l2-actual"]')).toHaveCount(0);
  await expect(undatedRow.locator('[data-testid="l2-plan"]')).toHaveCount(0);
  await expect(l2.locator('[data-testid="l2-plan"]')).toHaveCount(1);
});

// @verify=L2P2.1 — the benefit and capability rails render each row from the existing reads
// (tranches, benefits, links, transitions, measurements, architecture profile/board/contracts)
// and author no percentage.
test("@verify=L2P2.1 the L2 benefit and capability rails render rows from existing reads", async ({
  page,
  request,
}) => {
  const tag = Date.now();
  const programme = await invoke<{ id: string; name: string }>(request, "programmes.create", {
    name: `L2 rails programme ${tag}`,
  });
  await invoke<{ id: string }>(request, "tranches.create", {
    programme_id: programme.id,
    number: 3,
  });
  const programmeTranches = await invoke<{ items: { number: number; state: string }[] }>(
    request,
    "tranches.list",
    { programme_id: programme.id },
  );
  const trancheState =
    programmeTranches.items.find((row) => row.number === 3)?.state ?? "planned";
  const project = await l2Project(request, programme.id, `L2 rails project ${tag}`, {
    tranche: 3,
  });
  const owner = await l2OwnerJob(request);
  const reference = `L2B-${tag}`;
  const benefit = await invoke<{ id: string }>(request, "benefits.create", {
    programme_id: programme.id,
    reference,
    description: `fewer L2 handoffs ${tag}`,
    category: "delivery",
    objectives: ["deliver the measured improvement"],
    observable_outcome: "the measured outcome improves",
    kpis: ["cycle time"],
    baseline: { value: 14, measured_at: "2026-11-01" },
    target: { value: 8 },
    measurement_method: "card and run timestamps, weekly",
    cost: { realization: "the existing delivery loop" },
    preconditions: ["the delivery loop keeps running"],
    risks: ["the measurement stops"],
    owner_job_id: owner,
    benefit_owner_job_id: owner,
    capabilities: ["delivery"],
    operational_area: "delivery",
  });
  // The transition claims a post reading only after the post measurement exists after the
  // enactment (store rule: post_measurement_after_tx), so record the reading between the two.
  const transition = await invoke<{ version: number }>(request, "benefits.transition_upsert", {
    benefit_id: benefit.id,
    baseline_measured_at: "2026-11-01T00:00:00Z",
    enacted_at: "2026-11-02T00:00:00Z",
    evidence: { source: "e2e" },
  });
  await invoke(request, "benefits.measure", {
    benefit_id: benefit.id,
    kind: "post",
    measured_at: "2026-12-01T00:00:00Z",
    actual_value: 18,
    target_value: 8,
    unit: "handoffs",
    method: "weekly log",
    evidence: { source: "e2e" },
  });
  await invoke(
    request,
    "benefits.transition_upsert",
    {
      benefit_id: benefit.id,
      post_measured_at: "2026-12-02T00:00:00Z",
      evidence: { baseline_value: 14, post_value: 18 },
    },
    transition.version,
  );

  await invoke(request, "architecture.profile_tailor", {
    key: `l2_profile_${tag}`,
    name: `L2 profile ${tag}`,
    phase_set: ["a"],
    artifact_requirements: {
      a: ["stakeholder_map", "driver_goal_objective", "requirements_catalog", "solution_concept"],
    },
    contract_kinds: { a: "delivery_contract" },
  });
  await invoke(request, "architecture.board_open", {
    kind: "architecture_board",
    key: "architecture_board",
    name: "Architecture Board",
    charter: "Approve the principles and the contracts.",
    commissioning_authority: "the programme board",
  });
  await invoke(request, "architecture.contracts_request", {
    project_id: project.id,
    kind: "delivery_contract",
    phase_code: "a",
    title: `L2 contract ${tag}`,
    purpose: "prove the capability rail counts contracts",
    scope: "the L2 programme delivery view",
    review_date: "2027-01-01",
    body: {},
  });

  const profileOutput = await invoke<{ profile: { key: string; status: string } | null }>(
    request,
    "architecture.profile_get",
    {},
  );
  expect(profileOutput.profile).toBeTruthy();
  const boards = await invoke<{ items: { status: string }[] }>(
    request,
    "architecture.board_list",
    { kind: "architecture_board" },
  );
  const contracts = await invoke<{ items: { project_id: string }[] }>(
    request,
    "architecture.contracts_list",
    {},
  );
  const projectContracts = contracts.items.filter((row) => row.project_id === project.id);
  expect(projectContracts.length).toBeGreaterThanOrEqual(1);

  await page.goto(`/portfolio/${programme.id}?tab=delivery`);
  const l2 = page.getByTestId("l2-programme");
  await expect(l2).toBeVisible();

  // Tranche rail: the programme's tranche row with its state.
  await expect(l2.getByTestId("l2-tranche-chip")).toContainText("T3");
  await expect(l2.getByTestId("l2-tranche-chip")).toContainText(trancheState);
  await expect(l2.getByTestId("l2-tranche-rail")).not.toContainText("no tranche row published");

  // Benefit rail: reference, description, state, baseline/delta and target from the reads.
  const benefitRow = l2.locator(
    `[data-testid="l2-benefit-row"][data-benefit-reference="${reference}"]`,
  );
  await expect(benefitRow).toBeVisible();
  await expect(benefitRow).toContainText(reference);
  await expect(benefitRow).toContainText(`fewer L2 handoffs ${tag}`);
  await expect(benefitRow).toContainText("realised");
  await expect(benefitRow).toContainText("baseline 14");
  await expect(benefitRow).toContainText("Δ +4");
  await expect(benefitRow).toContainText("target 8");

  // Capability rail: profile status, board status, contract count and related counts from reads.
  await expect(l2.getByTestId("l2-capability-rail")).toBeVisible();
  await expect(l2.getByTestId("l2-benefit-rail")).toBeVisible();
  await expect(l2.getByTestId("l2-tranche-rail")).toBeVisible();
  const summary = l2.getByTestId("l2-capability-summary");
  await expect(summary).toContainText("ADM profile ");
  await expect(summary).toContainText(profileOutput.profile!.status);
  if (boards.items.length > 0) {
    await expect(summary).toContainText(`board ${boards.items[0].status}`);
  }
  await expect(summary).toContainText(`${projectContracts.length} contract`);
  const counts = l2.getByTestId("l2-capability-counts");
  await expect(counts).toContainText("benefit-map edge");
  await expect(counts).toContainText("stakeholder profile");
  await expect(counts).toContainText("standard artefact type");

  for (const value of await l2.allInnerTexts()) {
    expect(value, "no client-authored percentage").not.toMatch(/\d\s*%/);
  }
});

// @verify=L2P2.2 — absent reads and empty rail sets are named honestly, never zero or a fixture.
test("@verify=L2P2.2 the L2 rails name absent reads and empty sets honestly", async ({
  page,
  request,
}) => {
  const tag = Date.now();
  const programme = await invoke<{ id: string; name: string }>(request, "programmes.create", {
    name: `L2 empty rails programme ${tag}`,
  });
  await l2Project(request, programme.id, `L2 empty rails project ${tag}`, { tranche: 1 });

  await page.goto(`/portfolio/${programme.id}?tab=delivery`);
  const l2 = page.getByTestId("l2-programme");
  await expect(l2).toBeVisible();
  await expect(l2.getByTestId("l2-tranche-rail-empty")).toHaveText("no tranche row published");
  await expect(l2.getByTestId("l2-benefit-rail-empty")).toHaveText("no benefit profile published");

  // A role without the architecture profile read is named as not yet live with its owning slice,
  // never rendered as a zero or a fixture.
  await withoutAction(page, "architecture.profile_get");
  await page.reload();
  await expect(l2).toBeVisible();
  const absent = l2.getByTestId("l2-capability-absent");
  await expect(absent).toBeVisible();
  await expect(absent).toContainText("not yet live");
  await expect(absent).toContainText("T9");
  await expect(l2.getByTestId("l2-capability-summary")).toHaveCount(0);
  await expect(l2.getByTestId("l2-capability-counts")).toHaveCount(0);
});
