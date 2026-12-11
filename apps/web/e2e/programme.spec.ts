import { expect, test, type Page } from "./fixture";

import { authFor, invoke, isDevAuth } from "./helpers";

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
test("an empty tenant says so, never a fixture", async ({ page }) => {
  test.skip(!isDevAuth(), "the deployed suite has one principal; fr-test is a dev seed");
  await as(page, "fr-test");
  await page.goto("/programme");
  await expect(page.getByRole("heading", { name: "Programme", exact: true })).toBeVisible();
  await expect(page.getByText("No programmes in this tenant yet.")).toBeVisible();
  await expect(page.locator("table.table")).toHaveCount(0);
});

test("a failed programme read is the error panel, with a retry", async ({ page }) => {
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
    baseline: { value: 14, measured_at: "2026-11-01" },
    target: { value: 8 },
    measurement_method: "card and run timestamps, weekly",
    benefit_owner_job_id: owner,
    capabilities: ["delivery"],
    operational_area: "delivery",
  });
}

test("a programme's benefits name their accountable seats", async ({ page, request }) => {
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

  await page.goto("/programme");
  await page.getByRole("combobox", { name: "Programme" }).selectOption({ label: name });
  await expect(page.getByTestId("programme-benefits")).toContainText(`BEN-${tag}`);
  await expect(page.getByTestId("programme-benefits")).toContainText(`Benefits seat ${tag}`);
});

test("a benefit with no seat in its chain shows the server's refusal", async ({ page, request }) => {
  const tag = Date.now();
  const name = `No seat programme ${tag}`;
  const programme = await invoke<{ id: string }>(request, "programmes.create", { name });
  await createBenefit(request, programme.id, `BEN-${tag}`);
  await page.goto("/programme");
  await page.getByRole("combobox", { name: "Programme" }).selectOption({ label: name });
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

  await page.goto("/programme");
  await page.getByRole("combobox", { name: "Programme" }).selectOption({ label: name });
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

  await page.goto("/programme");
  await page.getByRole("combobox", { name: "Programme" }).selectOption({ label: name });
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

  await page.goto("/programme");
  await page.getByRole("combobox", { name: "Programme" }).selectOption({ label: name });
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

  await page.goto("/programme");
  await page.getByRole("combobox", { name: "Programme" }).selectOption({ label: name });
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
