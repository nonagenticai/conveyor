import { expect, test, type APIRequestContext, type Page } from "./fixture";

import { createBoardCard, invoke } from "./helpers";

// #2965 P2 — the /risks dashboard. `risks.dashboard` is served by the P1 slice; this spec
// injects it into the role manifest when the running server predates it and answers the read
// from the real register -> WBS rows, so every write (registers.create/update, cards.create,
// wbs.create) still lands on the live server and is asserted through the API.

type RegisterOut = {
  id: string;
  kind?: string;
  code: string;
  title: string;
  status: string;
  probability?: string | null;
  impact?: number | null;
  review_at?: string | null;
  response?: string | null;
  probability_after?: string | null;
  impact_after?: number | null;
  response_category?: string | null;
  residual_note?: string | null;
  action_owner_job_id?: string | null;
  owner_job_id?: string | null;
  meta?: Record<string, unknown> | null;
  links?: { cards?: unknown[]; requirements?: unknown[]; decisions?: unknown[] } | null;
  version: number;
};

type WbsRow = {
  id: string;
  kind: string;
  title: string;
  status: string;
  card_id?: string | null;
};

type WbsPage = { items?: WbsRow[] };

let sequence = 0;
function unique(prefix: string): string {
  sequence += 1;
  return `${prefix} ${Date.now()}-${sequence}`;
}

function dateAfterDays(days: number): string {
  const date = new Date();
  date.setUTCDate(date.getUTCDate() + days);
  return date.toISOString().slice(0, 10);
}

/** A real job_catalogue row for the mitigation plan's action owner. */
async function ownerJob(request: APIRequestContext): Promise<string> {
  const stamp = `${Date.now()}_${Math.floor(Math.random() * 1000)}`;
  const industry = await invoke<{ id: string }>(request, "industries.create", {
    key: `risk_${stamp}`,
    name: `Risk industry ${stamp}`,
  });
  const department = await invoke<{ id: string }>(request, "departments.create", {
    name: `Risk department ${stamp}`,
    industry_id: industry.id,
    ordinal: 1,
    is_primary: true,
  });
  const job = await invoke<{ id: string }>(request, "job_catalogue.create", {
    job_key: `risk_${stamp}`,
    industry_id: industry.id,
    family: "engineering",
    title: `Risk action owner ${stamp}`,
    departments: [{ department_id: department.id, ordinal: 1, is_primary: true }],
  });
  return job.id;
}

/** Make sure the manifest carries `risks.dashboard` on a server that may predate the P1 slice. */
async function injectRiskDashboardManifest(page: Page) {
  await page.route(/\/api\/actions$/, async (route) => {
    const response = await route.fetch();
    const body = (await response.json()) as {
      actions: { name: string; [key: string]: unknown }[];
    };
    if (!body.actions.some((action) => action.name === "risks.dashboard")) {
      body.actions.push({
        name: "risks.dashboard",
        version: 1,
        kind: "internal",
        spec_hash: "",
        scopes: ["portfolio:read"],
        idempotent: true,
        timeout_ms: 30_000,
        effect: "read",
        confirm: "none",
      });
    }
    await route.fulfill({ response, body: JSON.stringify(body) });
  });
}

/**
 * Answer `risks.dashboard` for one project from the live rows: the risk from `registers.get`
 * (including its post-mitigation fields and links.cards) and the WBS work packages whose
 * card_id is linked. That keeps the mitigation/save/work-package flow fully real while the
 * dashboard read itself is the one action this slice does not implement.
 */
async function stubProjectDashboard(
  page: Page,
  request: APIRequestContext,
  projectId: string,
  riskId: string,
) {
  await page.route("**/api/actions/risks.dashboard/invocations", async (route) => {
    const body = route.request().postDataJSON() as {
      input?: Record<string, unknown>;
    };
    const input = body.input ?? {};
    const scopeKeys = ["programme_id", "project_id"].filter(
      (key) => typeof input[key] === "string" && String(input[key]).trim() !== "",
    );
    expect(scopeKeys).toEqual(["project_id"]);
    expect(input.project_id).toBe(projectId);

    const risk = await invoke<RegisterOut>(request, "registers.get", { id: riskId });
    const wbs = await invoke<WbsPage>(request, "wbs.list", { project_id: projectId });
    const linkedCards = Array.isArray(risk.links?.cards)
      ? (risk.links!.cards as unknown[]).filter(
          (value): value is string => typeof value === "string",
        )
      : [];
    const packages = (wbs.items ?? []).filter(
      (row) =>
        row.kind === "work_package" &&
        typeof row.card_id === "string" &&
        linkedCards.includes(row.card_id),
    );
    const done = packages.filter((row) => row.status === "done").length;
    const residualScore = risk.impact_after ? 6 : null;
    const row = {
      id: risk.id,
      code: risk.code,
      title: risk.title,
      status: risk.status,
      probability: risk.probability,
      impact: risk.impact,
      score: 16,
      band: "high",
      residual_probability: risk.probability_after,
      residual_impact: risk.impact_after,
      residual_score: residualScore,
      residual_band: residualScore === null ? null : "medium",
      owner: typeof risk.meta?.owner === "string" ? risk.meta.owner : null,
      owner_job_id: risk.owner_job_id,
      review_at: risk.review_at,
      overdue: true,
      response: risk.response,
      response_category: risk.response_category,
      action_owner_job_id: risk.action_owner_job_id,
      residual_note: risk.residual_note,
      links: risk.links,
      mitigation_work_packages: {
        total: packages.length,
        done,
        active: packages.length - done,
        card_ids: linkedCards,
      },
      version: risk.version,
    };
    const dashboard = {
      generated_on: "2026-12-17",
      totals: {
        total: 1,
        open: risk.status === "open" ? 1 : 0,
        overdue_reviews: 1,
        accepted: risk.status === "accepted" ? 1 : 0,
        mitigated: risk.status === "mitigated" ? 1 : 0,
      },
      by_band: { low: 0, medium: 0, high: 1, critical: 0, unscored: 0 },
      inherent_heatmap: [{ probability: 4, impact: 4, count: 1 }],
      residual_heatmap: [{ probability: 2, impact: 3, count: 1 }],
      top_risks: [row],
      risks: [row],
      owner_load: [{ owner: "delivery lead", count: 1 }],
    };
    await route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({ output: dashboard }),
    });
  });
}

// @verify=RISK.3 — the dashboard renders the served scope and the operator saves a mitigation
// plan, creates a mitigation work package and links an existing card through the existing
// governed actions.
test("@verify=RISK.3 a mitigation plan and work package can be recorded from the risk screen", async ({
  page,
  request,
}) => {
  const name = unique("e2e risks project");
  const project = await createBoardCard(request, name);
  const code = `R-${Date.now().toString().slice(-6)}`;
  const riskTitle = unique("e2e risk");
  const owner = await ownerJob(request);
  const created = await invoke<RegisterOut>(request, "registers.create", {
    project_id: project.projectId,
    kind: "risk",
    code,
    title: riskTitle,
    probability: "medium",
    impact: 4,
    review_at: dateAfterDays(30),
    meta: { owner: "delivery lead" },
    links: {
      cards: [],
      requirements: [{ kind: "objective", ref: "delivery assurance" }],
      decisions: [],
    },
  });

  await injectRiskDashboardManifest(page);
  await stubProjectDashboard(page, request, project.projectId, created.id);

  await page.goto(`/risks?project=${project.projectId}`);
  await expect(page.getByRole("heading", { name: "Risks", exact: true })).toBeVisible();

  // Dashboard render: KPI tiles, inherent 5x5 heatmap, overdue queue and row.
  await expect(page.getByTestId("risk-tiles")).toContainText("Total");
  await expect(page.getByTestId("risk-tiles")).toContainText("Overdue reviews");
  const heatmap = page.getByTestId("risk-heatmap-inherent");
  await expect(heatmap).toBeVisible();
  await expect(heatmap.getByTestId("heatmap-cell")).toHaveCount(25);
  const hotCell = heatmap.locator(
    '[data-testid="heatmap-cell"][data-probability="4"][data-impact="4"]',
  );
  await expect(hotCell).toHaveText("1");
  await expect(hotCell).toHaveAttribute(
    "aria-label",
    "Probability 4, impact 4: 1 risk(s)",
  );
  await expect(page.getByTestId("risk-overdue-queue")).toContainText(riskTitle);
  const row = page.getByTestId("risk-row").filter({ hasText: riskTitle });
  await expect(row).toBeVisible();
  await expect(row.getByTestId("risk-score-band")).toContainText("16 · high");
  await expect(row.getByTestId("risk-mitigation-progress")).toContainText("0/0");

  // Save the mitigation plan (response, category, action owner, residual fields, review date).
  await row.getByTestId("risk-edit").click();
  const editPanel = page.getByTestId("risk-edit-panel");
  await expect(editPanel).toBeVisible();
  const newReviewAt = dateAfterDays(60);
  await editPanel
    .getByTestId("risk-edit-response")
    .fill("Weekly vendor checkpoint and a fallback supplier");
  await editPanel.getByTestId("risk-edit-response-category").selectOption("reduce");
  await editPanel.getByTestId("risk-edit-action-owner").fill(owner);
  await editPanel.getByTestId("risk-edit-probability-after").fill("low");
  await editPanel.getByTestId("risk-edit-impact-after").selectOption("2");
  await editPanel.getByTestId("risk-edit-residual-note").fill("The fallback supplier is contracted");
  await editPanel.getByTestId("risk-edit-review-at").fill(newReviewAt);
  const saveRefresh = page.waitForResponse(
    (response) =>
      response.url().includes("/api/actions/risks.dashboard/invocations") &&
      response.request().method() === "POST",
  );
  await editPanel.getByTestId("risk-edit-save").click();
  await saveRefresh;
  await expect(page.getByTestId("risk-notice")).toContainText("Mitigation plan saved.");

  const saved = await invoke<RegisterOut>(request, "registers.get", { id: created.id });
  expect(saved.response).toBe("Weekly vendor checkpoint and a fallback supplier");
  expect(saved.response_category).toBe("reduce");
  expect(saved.action_owner_job_id).toBe(owner);
  expect(saved.probability_after).toBe("low");
  expect(saved.impact_after).toBe(2);
  expect(saved.residual_note).toBe("The fallback supplier is contracted");
  expect(saved.review_at).toBe(newReviewAt);

  // The refetched row shows the residual score from the served dashboard.
  const refreshed = page.getByTestId("risk-row").filter({ hasText: riskTitle });
  await expect(refreshed.getByTestId("risk-residual-score")).toHaveText("6");

  // Create a mitigation work package: card -> WBS work_package -> risk links.cards.
  await refreshed.getByTestId("risk-mitigate").click();
  const mitigatePanel = page.getByTestId("risk-mitigate-panel");
  await expect(mitigatePanel).toBeVisible();
  await expect(mitigatePanel.getByTestId("risk-mitigate-title")).toHaveValue(
    new RegExp(`Mitigation: ${code}`),
  );
  await mitigatePanel.getByTestId("risk-mitigate-risk-reduction").fill("20");
  const mitigateRefresh = page.waitForResponse(
    (response) =>
      response.url().includes("/api/actions/risks.dashboard/invocations") &&
      response.request().method() === "POST",
  );
  await mitigatePanel.getByTestId("risk-mitigate-submit").click();
  await mitigateRefresh;
  await expect(page.getByTestId("risk-notice")).toContainText(
    "Mitigation work package created",
  );

  const linked = await invoke<RegisterOut>(request, "registers.get", { id: created.id });
  const linkedCards = Array.isArray(linked.links?.cards)
    ? (linked.links!.cards as unknown[]).filter(
        (value): value is string => typeof value === "string",
      )
    : [];
  expect(linkedCards).toHaveLength(1);
  const mitigationCardId = linkedCards[0];
  const wbs = await invoke<WbsPage>(request, "wbs.list", {
    project_id: project.projectId,
  });
  const workPackage = (wbs.items ?? []).find(
    (item) => item.kind === "work_package" && item.card_id === mitigationCardId,
  );
  expect(workPackage?.title).toContain(`Mitigation: ${code}`);
  await expect(
    page.getByTestId("risk-row").filter({ hasText: riskTitle }).getByTestId("risk-mitigation-progress"),
  ).toContainText("0/1");

  // Link an existing card: appends it to links.cards without dropping the first card.
  const existingCard = await invoke<{ id: string }>(request, "cards.create", {
    board_id: project.boardId,
    list_id: project.active.id,
    name: unique("e2e linked card"),
    card_type_code: "bug",
  });
  const currentRow = page.getByTestId("risk-row").filter({ hasText: riskTitle });
  await currentRow.getByTestId("risk-link").click();
  const linkPanel = page.getByTestId("risk-link-panel");
  await expect(linkPanel).toBeVisible();
  await linkPanel.getByTestId("risk-link-card-id").fill(existingCard.id);
  const linkRefresh = page.waitForResponse(
    (response) =>
      response.url().includes("/api/actions/risks.dashboard/invocations") &&
      response.request().method() === "POST",
  );
  await linkPanel.getByTestId("risk-link-submit").click();
  await linkRefresh;
  await expect(page.getByTestId("risk-notice")).toContainText(
    `Linked card ${existingCard.id}`,
  );

  const relinked = await invoke<RegisterOut>(request, "registers.get", { id: created.id });
  const relinkedCards = Array.isArray(relinked.links?.cards)
    ? (relinked.links!.cards as unknown[]).filter(
        (value): value is string => typeof value === "string",
      )
    : [];
  expect(relinkedCards).toEqual([mitigationCardId, existingCard.id]);
  expect(Array.isArray(relinked.links?.requirements)).toBe(true);
  expect((relinked.links?.requirements as unknown[]).length).toBe(1);
});

// The create form sends the complete risk shape: probability, impact, owner, future review
// and a minimal link, all through the real registers.create action.
test("a risk is created from the dashboard with its required fields and link", async ({
  page,
  request,
}) => {
  const name = unique("e2e risk create project");
  const project = await createBoardCard(request, name);
  await injectRiskDashboardManifest(page);
  await page.route("**/api/actions/risks.dashboard/invocations", (route) =>
    route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({
        output: {
          generated_on: "2026-12-17",
          totals: { total: 0, open: 0, overdue_reviews: 0, accepted: 0, mitigated: 0 },
          by_band: { low: 0, medium: 0, high: 0, critical: 0, unscored: 0 },
          inherent_heatmap: [],
          residual_heatmap: [],
          top_risks: [],
          risks: [],
          owner_load: [],
        },
      }),
    }),
  );

  await page.goto(`/risks?project=${project.projectId}`);
  await expect(page.getByRole("heading", { name: "Risks", exact: true })).toBeVisible();
  await expect(page.getByText("No risks in this scope")).toBeVisible();

  const code = `R-${Date.now().toString().slice(-6)}`;
  const riskTitle = unique("e2e created risk");
  const reviewAt = dateAfterDays(45);
  await page.getByTestId("risk-create-open").click();
  const form = page.getByTestId("risk-create-form");
  await expect(form).toBeVisible();
  await form.getByTestId("risk-create-code").fill(code);
  await form.getByTestId("risk-create-title").fill(riskTitle);
  await form.getByTestId("risk-create-probability").fill("high");
  await form.getByTestId("risk-create-impact").selectOption("4");
  await form.getByTestId("risk-create-owner-role").fill("delivery lead");
  await form.getByTestId("risk-create-review-at").fill(reviewAt);
  await form.getByTestId("risk-create-link-ref").fill(project.card.id);
  await form.getByTestId("risk-create-submit").click();
  await expect(page.getByTestId("risk-notice")).toContainText("Risk created.");

  const listed = await invoke<{ items?: RegisterOut[] }>(request, "registers.list", {
    project_id: project.projectId,
  });
  const found = (listed.items ?? []).find((risk) => risk.title === riskTitle);
  expect(found).toBeTruthy();
  expect(found?.kind).toBe("risk");
  expect(found?.code).toBe(code);
  expect(found?.probability).toBe("high");
  expect(found?.impact).toBe(4);
  expect(found?.review_at).toBe(reviewAt);
  expect((found?.meta as { owner?: string } | undefined)?.owner).toBe("delivery lead");
  expect(found?.links?.cards).toEqual([project.card.id]);
});

// The error state names the refusing action and keeps the server's sentence verbatim.
test("the dashboard error state names the action refusal", async ({ page }) => {
  await injectRiskDashboardManifest(page);
  await page.route("**/api/actions/risks.dashboard/invocations", (route) =>
    route.fulfill({
      status: 422,
      contentType: "application/problem+json",
      body: JSON.stringify({
        type: "scope_invalid",
        title: "Unprocessable Entity",
        status: 422,
        detail: "exactly one of programme_id or project_id is required",
        errors: [],
      }),
    }),
  );

  await page.goto("/risks?project=11111111-1111-4111-8111-111111111111");
  await expect(page.getByRole("heading", { name: "Risks", exact: true })).toBeVisible();
  const error = page.getByTestId("risk-dashboard-error");
  await expect(error).toBeVisible();
  await expect(error).toContainText("risks.dashboard refused");
  await expect(error).toContainText(
    "exactly one of programme_id or project_id is required",
  );
});
