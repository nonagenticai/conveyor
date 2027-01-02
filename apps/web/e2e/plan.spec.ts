import { expect, test, type Page } from "./fixture";

import { createBoardCard, decideAsReviewer, invoke, isDevAuth } from "./helpers";

const baseURL = process.env.BASE_URL ?? "http://127.0.0.1:8931";

/** Swap the dev cookie. The file's storageState is alice (admin of dev-a). */
async function as(page: Page, login: string) {
  const host = new URL(baseURL).hostname;
  await page.context().addCookies([
    { name: "conveyor_dev", value: login, domain: host, path: "/" },
  ]);
}

// #563 T18-2 — Plan: the WBS, the baseline, the registers, and the change gate's rationale
// refusal. The refusal is the server's `422 change_rationale_required`, not a client guess.

let sequence = 0;
function unique(prefix: string): string {
  sequence += 1;
  return `${prefix} ${Date.now()}-${sequence}`;
}

test("[four-state][refusal] a change needs a rationale", async ({ page, request }) => {
  // The project name must be the FILTER, not just the fixture's name: this spec creates one
  // project per run, the table sorts by key, and a prefix filter's `.first()` would open an
  // older run's project and assert its empty WBS. (Measured on a database with two runs.)
  const projectTitle = unique("e2e plan project");
  const project = await createBoardCard(request, projectTitle);
  const wbsTitle = unique("e2e wbs");
  await invoke(request, "wbs.create", {
    project_id: project.projectId,
    kind: "deliverable",
    title: wbsTitle,
  });
  const registerTitle = unique("e2e register");
  await invoke(request, "registers.create", {
    project_id: project.projectId,
    kind: "risk",
    title: registerTitle,
    // §8.4: a managed risk is probability, impact, owner, review date and at least one link.
    probability: "medium",
    impact: 2,
    review_at: "2027-01-15",
    meta: { owner: "delivery lead" },
    links: { cards: [project.card.id], requirements: [], decisions: [] },
  });
  await invoke(request, "baselines.take", { project_id: project.projectId });

  await page.goto("/plan");
  const row = page
    .locator('[data-testid="plan-projects"] tr')
    .filter({ hasText: projectTitle })
    .first();
  await expect(row).toBeVisible();
  await row.getByRole("button", { name: "Open" }).click();

  await expect(page.locator('[data-testid="plan-wbs"]')).toContainText(wbsTitle);
  await expect(page.locator('[data-testid="plan-registers"]')).toContainText(registerTitle);
  await page.getByTestId("plan-tab-baselines").click();
  await expect(page.locator('[data-testid="plan-baselines"]')).toContainText("scope");
  await page.getByTestId("plan-tab-changes").click();

  // A change with a baseline and a binding but no rationale is refused by the server. The WBS
  // and register forms carry their own Title/Baseline fields, so scope every fill to the change
  // panel that owns the Request change button.
  const changeForm = page.locator(".panel").filter({
    has: page.getByRole("button", { name: "Request change" }),
  });
  await changeForm.locator('label.field:has-text("Baseline") select').selectOption({ index: 1 });
  await changeForm
    .locator('label.field:has-text("PM job binding") input')
    .fill("00000000-0000-4000-8000-000000000001");
  await changeForm.locator('label.field:has-text("Title") input').fill(unique("e2e change"));
  await changeForm.locator('label.field:has-text("Impact") input').fill("1");
  await changeForm.getByRole("button", { name: "Request change" }).click();

  const notice = page.locator("p.notice[role=alert]");
  await expect(notice).toContainText("rationale");
});

// PLAN1.1 — /plan is a URL-tabbed workspace: each tab renders its rows or its named empty state
// and the URL facet survives reload and Back.
test("[four-state][happy] a project's WBS, registers and baselines render from the live read", async ({
  page,
  request,
}) => {
  const projectTitle = unique("e2e plan happy");
  const project = await createBoardCard(request, projectTitle);
  const wbsTitle = unique("e2e plan happy wbs");
  await invoke(request, "wbs.create", {
    project_id: project.projectId,
    kind: "deliverable",
    title: wbsTitle,
  });
  const registerTitle = unique("e2e plan happy register");
  await invoke(request, "registers.create", {
    project_id: project.projectId,
    kind: "risk",
    title: registerTitle,
    probability: "medium",
    impact: 2,
    review_at: "2027-01-15",
    meta: { owner: "delivery lead" },
    links: { cards: [project.card.id], requirements: [], decisions: [] },
  });
  await invoke(request, "baselines.take", { project_id: project.projectId });

  await page.goto("/plan");
  const row = page
    .locator('[data-testid="plan-projects"] tr')
    .filter({ hasText: projectTitle })
    .first();
  await expect(row).toBeVisible();
  await row.getByRole("button", { name: "Open" }).click();
  await expect(page.locator('[data-testid="plan-wbs"]')).toContainText(wbsTitle);
  await expect(page.locator('[data-testid="plan-registers"]')).toContainText(registerTitle);
  await page.getByTestId("plan-tab-baselines").click();
  await expect(page.locator('[data-testid="plan-baselines"]')).toContainText("scope");
  await expect(page.locator(".problem")).toHaveCount(0);
});

test("@verify=PLAN1.1 each plan tab renders its rows or named empty state", async ({
  page,
  request,
}) => {
  const projectTitle = unique("e2e plan workspace");
  const project = await createBoardCard(request, projectTitle);
  const wbsTitle = unique("e2e workspace wbs");
  await invoke(request, "wbs.create", {
    project_id: project.projectId,
    kind: "deliverable",
    title: wbsTitle,
  });
  await invoke(request, "baselines.take", { project_id: project.projectId });

  await page.goto("/plan?tab=boards");
  await expect(page).toHaveURL(/tab=boards/);
  await expect(page.getByTestId("plan-tab-boards")).toHaveClass(/selected/);
  const row = page
    .locator('[data-testid="plan-projects"] tr')
    .filter({ hasText: projectTitle })
    .first();
  await expect(row).toBeVisible();
  await row.getByRole("button", { name: "Open" }).click();
  await expect(page.getByTestId("plan-board")).toContainText(projectTitle);

  await page.getByTestId("plan-tab-wbs").click();
  await expect(page).toHaveURL(/tab=wbs/);
  await expect(page.getByTestId("plan-tab-wbs")).toHaveClass(/selected/);
  await expect(page.locator('[data-testid="plan-wbs"]')).toContainText(wbsTitle);

  await page.getByTestId("plan-tab-baselines").click();
  await expect(page).toHaveURL(/tab=baselines/);
  await expect(page.getByTestId("plan-tab-baselines")).toHaveClass(/selected/);
  await expect(page.locator('[data-testid="plan-baselines"]')).toContainText("scope");

  await page.getByTestId("plan-tab-forecast").click();
  await expect(page).toHaveURL(/tab=forecast/);
  await expect(page.getByTestId("plan-tab-forecast")).toHaveClass(/selected/);
  await expect(page.getByTestId("plan-forecast")).toContainText("Scope");
  await expect(page.getByTestId("plan-forecast")).toContainText("WBS nodes");

  await page.getByTestId("plan-tab-cadence").click();
  await expect(page).toHaveURL(/tab=cadence/);
  await expect(page.getByTestId("plan-tab-cadence")).toHaveClass(/selected/);
  const cadencePanel = page.getByTestId("plan-cadence-panel");
  await expect(cadencePanel).toBeVisible();
  await expect(cadencePanel.locator("div.panel.problem")).toHaveCount(0);
  await expect(
    page.getByTestId("plan-cadences").or(cadencePanel.locator(".empty")),
  ).toBeVisible();

  await page.getByTestId("plan-tab-changes").click();
  await expect(page).toHaveURL(/tab=changes/);
  await expect(page.getByTestId("plan-tab-changes")).toHaveClass(/selected/);
  await expect(page.getByTestId("plan-changes-panel")).toContainText(
    "No change request is recorded against this project.",
  );
  await expect(page.getByRole("button", { name: "Request change" })).toBeVisible();

  // Reload keeps the tab from the URL; Back returns to the previous tab's URL.
  await page.reload();
  await expect(page).toHaveURL(/tab=changes/);
  await expect(page.getByTestId("plan-tab-changes")).toHaveClass(/selected/);
  await page.goBack();
  await expect(page).toHaveURL(/tab=cadence/);
  await expect(page.getByTestId("plan-tab-cadence")).toHaveClass(/selected/);
});

// PLAN1.2 — a pending change request is approved or returned with a rationale through the
// served actions; a missing rationale is the server's 422 change_rationale_required shown
// verbatim, and with a rationale the decision is recorded.
test("@verify=PLAN1.2 a change request is decided with a rationale", async ({
  page,
  request,
}) => {
  test.skip(!isDevAuth(), "the fixture needs a distinct approver; the deployed suite has one");
  const projectTitle = unique("e2e plan decision");
  const fixture = await createBoardCard(request, projectTitle);
  const wbsTitle = unique("e2e decision wbs");
  const charter = await invoke<{ approval_id: string }>(request, "projects.charter", {
    project_id: fixture.projectId,
    charter: "# Charter\n\nA governed plan for the change decision.",
  });
  await decideAsReviewer(request, "approvals.decide", charter.approval_id);
  const planned = await invoke<{ baseline_id: string; approval_id: string }>(
    request,
    "projects.baseline",
    {
      project_id: fixture.projectId,
      wbs: [{ kind: "deliverable", title: wbsTitle }],
    },
  );
  await decideAsReviewer(request, "approvals.decide", planned.approval_id);

  const changeTitle = unique("e2e decision change");
  // The reviewer raises the request, so the page's alice is a distinct approver.
  const change = await invoke<{ change_id: string; approval_id: string }>(
    request,
    "changes.request",
    {
      project_id: fixture.projectId,
      baseline_id: planned.baseline_id,
      title: changeTitle,
      body: "the scope moves to the approved deliverable",
      impact: { scope: "one deliverable moves" },
    },
    undefined,
    "reviewer",
  );

  await page.goto("/plan?tab=changes");
  const row = page
    .locator('[data-testid="plan-projects"] tr')
    .filter({ hasText: projectTitle })
    .first();
  await expect(row).toBeVisible();
  await row.getByRole("button", { name: "Open" }).click();
  await expect(page.getByTestId("plan-changes")).toContainText(changeTitle);
  await expect(page.getByTestId("plan-change-decision")).toBeVisible();

  await page.getByTestId("plan-change-approve").click();
  const notice = page.getByTestId("plan-change-notice");
  await expect(notice).toContainText("change_rationale_required");

  await page.getByTestId("plan-change-rationale").fill("approved after scope review");
  await page.getByTestId("plan-change-approve").click();
  await expect
    .poll(async () => {
      const read = await invoke<{ status: string }>(request, "registers.get", {
        id: change.change_id,
      });
      return read.status;
    })
    .toBe("approved");
});

// #4725: the approval covers the ids its gate froze, so the panel shows the gate's own question,
// one line per id, before the decision. The change row's current text is not that question.
test("a change is decided on its gate's own question", async ({ page, request }) => {
  const projectTitle = unique("e2e plan question");
  const fixture = await createBoardCard(request, projectTitle);
  const changeId = "00000000-0000-4000-8000-000000004725";
  const change = {
    id: changeId,
    project_id: fixture.projectId,
    kind: "change",
    title: "the row as edited later",
    body: "the body as edited later",
    baseline_ref: "",
    status: "open",
    meta: {},
    version: 2,
  };
  const question = [
    `Approve change ${changeId}: the scope moves. The approval covers these ids:`,
    '- 00000000-0000-4000-8000-000000000001: deliverable "First"',
    '- 00000000-0000-4000-8000-000000000002: deliverable "Second"',
  ].join("\n");
  let description: string | null = question;
  const list = (items: unknown[]) => ({
    status: 200,
    contentType: "application/json",
    body: JSON.stringify({ output: { items, next_cursor: null } }),
  });
  await page.route("**/api/actions/registers.list/invocations", (route) =>
    route.fulfill(list([change])),
  );
  await page.route("**/api/actions/approvals.list/invocations", (route) =>
    route.fulfill(
      list([
        {
          id: "00000000-0000-4000-8000-000000004726",
          gate: "change",
          kind: "pm",
          status: "pending",
          description,
        },
      ]),
    ),
  );
  const open = async () => {
    await page.goto("/plan?tab=changes");
    const row = page
      .locator('[data-testid="plan-projects"] tr')
      .filter({ hasText: projectTitle })
      .first();
    await row.getByRole("button", { name: "Open" }).click();
    await expect(page.getByTestId("plan-changes")).toContainText("the row as edited later");
  };

  await open();
  const panel = page.getByTestId("plan-change-decision");
  await expect(panel).toBeVisible();
  const shown = panel.getByTestId("plan-change-question");
  await expect(shown).toBeVisible();
  await expect
    .poll(async () => (await shown.innerText()).split("\n"))
    .toEqual(question.split("\n"));
  await expect(page.getByTestId("plan-change-withheld")).toHaveCount(0);
  const text = await panel.innerText();
  expect(text.indexOf("covers these ids")).toBeLessThan(text.indexOf("Approve request"));

  // A gate whose question did not arrive is not offered for a decision.
  description = null;
  await open();
  await expect(page.getByTestId("plan-change-approve")).toHaveCount(0);
  await expect(page.getByTestId("plan-change-return")).toHaveCount(0);
  // Its question is what ties it to a change, so the panel names the gate and says why.
  const withheld = page.getByTestId("plan-change-withheld");
  await expect(withheld).toHaveCount(1);
  await expect(withheld).toContainText("00000000-0000-4000-8000-000000004726");
  await expect(withheld).toContainText(
    "The question of this gate is missing, so it cannot be decided here. " +
      "Request a new gate for the same change with a description.",
  );
});

// #848 — the empty project list before the populated path, and the read's error panel.
// `fr-test`'s kata/execution tenants hold no project and stay that way for the whole suite —
// not dev-b, which processes.spec.ts:138 fills with a board card.
test("[four-state][empty] an empty tenant gets the empty project list", async ({ page }) => {
  test.skip(!isDevAuth(), "the deployed suite has one principal; fr-test is a dev seed");
  await as(page, "fr-test");
  await page.goto("/plan");
  await expect(page.getByRole("heading", { name: "Plan", exact: true })).toBeVisible();
  await expect(page.getByText("No project in this tenant yet.")).toBeVisible();
  await expect(page.locator('[data-testid="plan-projects"]')).toHaveCount(0);
});

test("[four-state][error] a failed project read is the error panel, with a retry", async ({ page }) => {
  await page.route(/\/api\/projects\?limit=200/, (route) =>
    route.fulfill({
      status: 500,
      contentType: "application/problem+json",
      body: JSON.stringify({ detail: "forced by the spec" }),
    }),
  );
  await page.goto("/plan");
  const panel = page.locator("div.panel.problem[role=alert]");
  await expect(panel.getByRole("heading", { name: "That did not load" })).toBeVisible();
  await expect(panel).toContainText("forced by the spec");
  await expect(panel.getByRole("button", { name: "Try again" })).toBeVisible();
});

// #2668 — the Contribute tab reads the issue registry and groups open issues by readiness and
// owning project.

test("@verify=U1.3 open issues are grouped by readiness and owning project", async ({ page }) => {
  await page.route(/\/design\/data\/issues\.json/, (route) =>
    route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({
        schema: "issue-registry/v1",
        source: "github",
        stale: false,
        age_seconds: 2,
        provenance: {
          tenant: "nonagentic",
          source: "github:nonagenticai/conveyor",
          generated_at: "2026-12-15T00:00:00Z",
        },
        issues: [
          { number: 11, title: "ready one", state: "open", url: "https://github.com/nonagenticai/conveyor/issues/11", labels: [{ name: "status:ready" }] },
          { number: 12, title: "claimed one", state: "open", url: "https://github.com/nonagenticai/conveyor/issues/12", labels: [{ name: "status:claimed" }] },
          { number: 13, title: "blocked one", state: "open", url: "https://github.com/nonagenticai/conveyor/issues/13", labels: [{ name: "status:blocked" }] },
          { number: 14, title: "closed one", state: "closed", url: "https://github.com/nonagenticai/conveyor/issues/14", labels: [{ name: "status:ready" }] },
          { number: 15, title: "no label", state: "open", url: "https://github.com/nonagenticai/conveyor/issues/15", labels: [] },
        ],
      }),
    }),
  );
  await page.route(/\/api\/projects\?limit=200/, (route) =>
    route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({
        items: [
          {
            id: "p0-id",
            key: "P0",
            name: "Project P0",
            // The server's `ProjectOut` always emits `description` and `version`; the web
            // model keeps them required so a rename is a Schema error.
            description: "",
            status: "active",
            meta: { issues: [11, 12] },
            version: 1,
          },
        ],
        next_cursor: null,
      }),
    }),
  );
  await page.goto("/plan?tab=contribute");
  await expect(page.getByTestId("contribute-status:ready")).toContainText("#11");
  await expect(page.getByTestId("contribute-status:ready")).toContainText("P0");
  await expect(page.getByTestId("contribute-status:claimed")).toContainText("#12");
  await expect(page.getByTestId("contribute-status:blocked")).toContainText("#13");
  await expect(page.getByTestId("contribute-status:blocked")).toContainText("Unassigned");
  await expect(page.getByTestId("contribute-source")).toContainText("github");
  await expect(page.getByTestId("contribute-tab")).not.toContainText("#14");
  await expect(page.getByTestId("contribute-tab")).not.toContainText("#15");
});

async function stubProjectsEmpty(page: Page) {
  await page.route(/\/api\/projects\?limit=200/, (route) =>
    route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({ items: [], next_cursor: null }),
    }),
  );
}

test("ISSCOLD.10 the Contribute tab says the list is not loaded yet and shows no zero-count group", async ({
  page,
}) => {
  await page.route(/\/design\/data\/issues\.json/, (route) =>
    route.fulfill({
      status: 503,
      contentType: "application/problem+json",
      body: JSON.stringify({
        type: "issue-registry-not-loaded",
        title: "Service Unavailable",
        status: 503,
        detail: "the issue list is not loaded yet; retry shortly",
      }),
    }),
  );
  await stubProjectsEmpty(page);
  await page.goto("/plan?tab=contribute");
  const notice = page.getByTestId("contribute-not-loaded");
  await expect(notice).toContainText("The issue list is not loaded yet", { timeout: 30_000 });
  await expect(notice).toHaveAttribute("role", "status");
  await expect(page.getByTestId("contribute-status:ready")).toHaveCount(0);
  await expect(page.getByTestId("contribute-status:claimed")).toHaveCount(0);
  await expect(page.getByTestId("contribute-status:blocked")).toHaveCount(0);
  await expect(page.getByText(/Ready to claim \(0\)/)).toHaveCount(0);
  await expect(page.getByText(/Claimed \(0\)/)).toHaveCount(0);
  await expect(page.getByText(/Blocked \(0\)/)).toHaveCount(0);
});

test("ISSCOLD.10 the Contribute tab names a missing repository instead of a list", async ({ page }) => {
  await page.route(/\/design\/data\/issues\.json/, (route) =>
    route.fulfill({
      status: 503,
      contentType: "application/problem+json",
      body: JSON.stringify({
        type: "issue-registry-unconfigured",
        title: "Service Unavailable",
        status: 503,
        detail: "no usable repository is set up",
      }),
    }),
  );
  await stubProjectsEmpty(page);
  await page.goto("/plan?tab=contribute");
  const notice = page.getByTestId("contribute-unconfigured");
  await expect(notice).toContainText("No usable repository is set up", { timeout: 30_000 });
  await expect(page.getByTestId("contribute-status:ready")).toHaveCount(0);
  await expect(page.getByText(/Ready to claim \(0\)/)).toHaveCount(0);
});

test("@verify=ISSCOLD.13 the Contribute tab lists the open issues from the API's open and closed states", async ({
  page,
}) => {
  await page.route(/\/design\/data\/issues\.json/, (route) =>
    route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({
        schema: "issue-registry/v1",
        source: "github",
        stale: false,
        age_seconds: 1,
        provenance: {
          tenant: "nonagentic",
          source: "github:nonagenticai/conveyor",
          generated_at: "2026-12-15T00:00:00Z",
        },
        issues: [
          { number: 71, title: "open ready issue", state: "open", url: "https://github.com/nonagenticai/conveyor/issues/71", labels: [{ name: "status:ready" }] },
          { number: 72, title: "open claimed issue", state: "open", url: "https://github.com/nonagenticai/conveyor/issues/72", labels: [{ name: "status:claimed" }] },
          { number: 73, title: "closed ready issue", state: "closed", url: "https://github.com/nonagenticai/conveyor/issues/73", labels: [{ name: "status:ready" }] },
          { number: 74, title: "open without readiness", state: "open", url: "https://github.com/nonagenticai/conveyor/issues/74", labels: [] },
        ],
      }),
    }),
  );
  await stubProjectsEmpty(page);
  await page.goto("/plan?tab=contribute");
  await expect(page.getByTestId("contribute-status:ready")).toContainText("#71", { timeout: 30_000 });
  await expect(page.getByTestId("contribute-status:claimed")).toContainText("#72");
  await expect(page.getByTestId("contribute-tab")).not.toContainText("#73");
  await expect(page.getByTestId("contribute-tab")).not.toContainText("#74");
});
