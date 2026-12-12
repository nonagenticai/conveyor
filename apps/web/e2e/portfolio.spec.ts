import { expect, test, type Page } from "./fixture";

import { authFor, createBoardCard, invoke, isDevAuth } from "./helpers";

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

test("the portfolio renders the tenant's in-flight set, never a fixture", async ({
  page,
  request,
}) => {
  const title = `e2e portfolio ${Date.now()}`;
  await createBoardCard(request, title);

  const response = await request.get("/api/projects?limit=200", { headers: authFor() });
  expect(response.ok()).toBe(true);
  const document = (await response.json()) as { items: { name: string }[] };
  const names = document.items.map((project) => project.name);
  expect(names).toContain(title);

  await page.goto("/portfolio");
  await expect(page.getByRole("heading", { name: "Portfolio", exact: true })).toBeVisible();
  await expect(page.getByRole("heading", { name: "Portfolios" })).toBeVisible();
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

  await expect(page.getByRole("heading", { name: "L2 · Programme" })).toBeVisible();
});

test("the delivery view renders L1-L4 and the work package's execution", async ({
  page,
  request,
}) => {
  const title = `e2e delivery ${Date.now()}`;
  const fixture = await createBoardCard(request, title);

  await page.goto("/portfolio");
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
test("an empty tenant says so, never a fixture", async ({ page }) => {
  test.skip(!isDevAuth(), "the deployed suite has one principal; fr-test is a dev seed");
  await as(page, "fr-test");
  await page.goto("/portfolio");
  await expect(page.getByRole("heading", { name: "Portfolio", exact: true })).toBeVisible();
  await expect(page.getByText("No projects in this tenant yet.")).toBeVisible();
  await expect(page.locator("#l1-projects")).toHaveCount(0);
});

test("a failed portfolio read is the error panel, with a retry", async ({ page }) => {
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
  await page
    .getByRole("combobox", { name: "Cadence programme" })
    .selectOption({ label: name });
  const table = page.getByTestId("portfolio-cadences");
  await expect(table).toContainText(`PI-${tag}`);
  await expect(table).toContainText(`S1-${tag}`);
  await expect(table).toContainText("pi");
  await expect(table).toContainText("sprint");
});

test("@verify=D2.2 the PI plan gate opens and a non-PI cadence is refused verbatim", async ({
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
  const table = page.getByTestId("portfolio-capacity");
  const row = table.locator(`tr[data-project-id="${projectId}"]`);
  await expect(row).toBeVisible();
  // One open, un-carded deliverable: the same live read the WSJF tab ranks.
  await expect(row).toContainText("1");
  // Column 3 is In flight; its text is exactly the live status.
  await expect(row.locator("td").nth(2)).toHaveText(expectedStatus);
  await expect(page.locator("[data-fixture]")).toHaveCount(0);
});
