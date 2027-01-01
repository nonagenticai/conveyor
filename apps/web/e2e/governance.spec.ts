import { expect, test, type APIRequestContext, type Page } from "./fixture";

import { createBoardCard, decideAsReviewer, getJson, invoke, isDevAuth } from "./helpers";

// #2983 P3/@verify=GOV.4 — the /governance screen. The compliance actions and the dashboards
// are served by the backend slices on this branch; the spec injects their manifest rows when a
// running server predates them (same seam as risks.spec.ts), so every write still lands on the
// live server and is asserted through the API. The waiver renew/close UI is driven against a
// stubbed list/action pair because the two-principal dev seed cannot supply the three distinct
// actors a real waiver needs (contract requester, reviewer, accepting owner); the real waiver
// lifecycle is proven by `cargo test -p conveyor-actions --test governance_waiver` (GOV.1).

type ObligationRow = {
  id: string;
  framework: string;
  clause: string;
  title: string;
  status: string;
  review_at: string;
  control_ids: string[];
  version: number;
};

type ControlRow = {
  id: string;
  title: string;
  status: string;
  test_frequency: string;
  obligation_ids: string[];
  version: number;
};

type ControlTestRow = {
  id: string;
  assessment_id: string;
  control_id: string;
  result: string;
  evidence_ref: string;
  version: number;
};

type AssessmentRow = {
  id: string;
  project_id?: string | null;
  criteria: string;
  status: string;
  period_start: string;
  period_end: string;
  tests: ControlTestRow[];
  version: number;
};

type FindingRow = {
  id: string;
  title: string;
  status: string;
  severity: string;
  owner_user_id: string;
  version: number;
  closed_by?: string | null;
  closure_evidence?: unknown;
};

type CapaRow = {
  id: string;
  finding_id: string;
  description: string;
  status: string;
  work_package_id?: string | null;
  card_id?: string | null;
  version: number;
};

type ExceptionRow = {
  id: string;
  status: string;
  reason: string;
  approval_id?: string | null;
  approval_status?: string | null;
  expires_on: string;
  version: number;
};

type PolicyRow = {
  id: string;
  kind: string;
  key: string;
  name: string;
  status: string;
  review_at?: string | null;
  owner?: string | null;
  review_due: boolean;
  version: number;
};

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

async function principalId(request: APIRequestContext): Promise<string> {
  const me = await getJson<{ principal: { id: string } }>(request, "/api/me");
  return me.principal.id;
}

function header(headers: Record<string, string>, name: string): string | undefined {
  const key = Object.keys(headers).find((key) => key.toLowerCase() === name);
  return key ? headers[key] : undefined;
}

// The #2983 actions the screen names. On the branch's own server they are already in the
// manifest; the injection keeps the spec runnable against a server that predates the slice.
const GOVERNANCE_ACTIONS: { name: string; effect: "read" | "write"; scopes: string[] }[] = [
  { name: "governance.dashboard", effect: "read", scopes: ["governance:read"] },
  { name: "governance.bodies_update", effect: "write", scopes: ["governance:write"] },
  { name: "governance.policies_list", effect: "read", scopes: ["governance:read"] },
  { name: "governance.policies_set_review", effect: "write", scopes: ["governance:write"] },
  { name: "compliance.dashboard", effect: "read", scopes: ["governance:read"] },
  { name: "compliance.obligations_list", effect: "read", scopes: ["governance:read"] },
  { name: "compliance.obligations_create", effect: "write", scopes: ["governance:write"] },
  { name: "compliance.controls_list", effect: "read", scopes: ["governance:read"] },
  { name: "compliance.controls_create", effect: "write", scopes: ["governance:write"] },
  { name: "compliance.controls_link", effect: "write", scopes: ["governance:write"] },
  { name: "compliance.assessments_list", effect: "read", scopes: ["governance:read"] },
  { name: "compliance.assessments_start", effect: "write", scopes: ["governance:write"] },
  { name: "compliance.assessments_record_test", effect: "write", scopes: ["governance:write"] },
  { name: "compliance.assessments_complete", effect: "write", scopes: ["governance:write"] },
  { name: "compliance.findings_list", effect: "read", scopes: ["governance:read"] },
  { name: "compliance.findings_create", effect: "write", scopes: ["governance:write"] },
  { name: "compliance.findings_update", effect: "write", scopes: ["governance:write"] },
  { name: "compliance.findings_verify_close", effect: "write", scopes: ["governance:write"] },
  { name: "compliance.capa_list", effect: "read", scopes: ["governance:read"] },
  { name: "compliance.capa_create", effect: "write", scopes: ["governance:write"] },
  { name: "compliance.capa_update", effect: "write", scopes: ["governance:write"] },
  { name: "compliance.exceptions_list", effect: "read", scopes: ["governance:read"] },
  { name: "compliance.exceptions_request", effect: "write", scopes: ["governance:write"] },
  { name: "compliance.exceptions_renew", effect: "write", scopes: ["governance:write"] },
  { name: "compliance.exceptions_close", effect: "write", scopes: ["governance:write"] },
  { name: "architecture.waivers_list", effect: "read", scopes: ["projects:read"] },
  { name: "architecture.waivers_renew", effect: "write", scopes: ["projects:write"] },
  { name: "architecture.waivers_close", effect: "write", scopes: ["projects:write"] },
];

async function injectGovernanceManifest(page: Page) {
  await page.route(/\/api\/actions$/, async (route) => {
    const response = await route.fetch();
    const body = (await response.json()) as {
      actions: { name: string; [key: string]: unknown }[];
    };
    for (const action of GOVERNANCE_ACTIONS) {
      if (!body.actions.some((row) => row.name === action.name)) {
        body.actions.push({
          name: action.name,
          version: 1,
          kind: "internal",
          spec_hash: "",
          scopes: action.scopes,
          idempotent: action.effect === "read",
          timeout_ms: 30_000,
          effect: action.effect,
          confirm: "none",
        });
      }
    }
    await route.fulfill({ response, body: JSON.stringify(body) });
  });
}

// @verify=GOV.4 — the operator opens /governance, sees both served dashboards, creates an
// obligation and a control, links them, records an assessment with a test, and sees the server's
// refusals verbatim.
test("@verify=GOV.4 governance register, mapping and assessment are operated from /governance", async ({
  page,
  request,
}) => {
  const project = await createBoardCard(request, unique("e2e governance register"));
  const alice = await principalId(request);
  await injectGovernanceManifest(page);

  await page.goto(`/governance?project=${project.projectId}`);
  await expect(
    page.getByRole("heading", { name: "Governance & compliance", exact: true }),
  ).toBeVisible();
  await expect(page.getByTestId("governance-scope-mode")).toHaveValue("project");

  // Dashboard render: governance tiles and compliance tiles from the served actions.
  const governanceTiles = page.getByTestId("governance-tiles");
  await expect(governanceTiles).toBeVisible();
  await expect(governanceTiles).toContainText("Bodies");
  await expect(governanceTiles).toContainText("Pending approvals");
  await expect(governanceTiles).toContainText("Policies due");
  await expect(page.getByTestId("governance-generated-on")).toContainText("Generated on");
  const complianceDashboard = page.getByTestId("compliance-dashboard");
  await expect(complianceDashboard).toBeVisible();
  await expect(page.getByTestId("compliance-tiles")).toContainText("Obligation coverage");
  await expect(page.getByTestId("compliance-tiles")).toContainText("Control coverage");

  // Compliance register tab.
  await page.getByTestId("governance-tab-register").click();
  await expect(page.getByTestId("governance-register")).toBeVisible();

  // An incomplete obligation is refused with the server's sentence shown verbatim.
  await page.getByTestId("obligation-create-framework").fill("ISO 27001");
  await page.getByTestId("obligation-create-clause").fill("A.5.1");
  await page.getByTestId("obligation-create-owner").fill(alice);
  await page.getByTestId("obligation-create-submit").click();
  const obligationError = page.getByTestId("obligation-create-error");
  await expect(obligationError).toBeVisible();
  await expect(obligationError).toContainText("compliance.obligations_create refused");
  await expect(obligationError).toContainText("the obligation needs title");

  const obligationTitle = unique("e2e obligation");
  await page.getByTestId("obligation-create-source-ref").fill("iso27001:2022:A.5.1");
  await page.getByTestId("obligation-create-title").fill(obligationTitle);
  await page
    .getByTestId("obligation-create-statement")
    .fill("Policies are defined, approved and reviewed.");
  await page.getByTestId("obligation-create-submit").click();
  await expect(page.getByTestId("governance-notice")).toContainText("Obligation created.");

  const obligations = await invoke<{ items: ObligationRow[] }>(
    request,
    "compliance.obligations_list",
    { project_id: project.projectId },
  );
  const obligation = obligations.items.find((row) => row.title === obligationTitle);
  expect(obligation).toBeTruthy();
  expect(obligation!.control_ids).toEqual([]);
  await expect(
    page.locator(`[data-testid="obligation-row"][data-id="${obligation!.id}"]`),
  ).toBeVisible();

  // Control creation.
  const controlTitle = unique("e2e control");
  await page.getByTestId("control-create-title").fill(controlTitle);
  await page.getByTestId("control-create-description").fill("Quarterly access review");
  await page.getByTestId("control-create-frequency").fill("quarterly");
  await page.getByTestId("control-create-notes").fill("Reviewed in the access tool");
  await page.getByTestId("control-create-owner").fill(alice);
  await page.getByTestId("control-create-submit").click();
  await expect(page.getByTestId("governance-notice")).toContainText("Control created.");

  const controls = await invoke<{ items: ControlRow[] }>(
    request,
    "compliance.controls_list",
    {},
  );
  const control = controls.items.find((row) => row.title === controlTitle);
  expect(control).toBeTruthy();
  await expect(
    page.locator(`[data-testid="control-row"][data-id="${control!.id}"]`),
  ).toBeVisible();

  // Map control to obligation through compliance.controls_link.
  const linkObligation = page.getByTestId("control-link-obligation");
  await expect(linkObligation.locator(`option[value="${obligation!.id}"]`)).toHaveCount(1);
  await linkObligation.selectOption(obligation!.id);
  const linkControl = page.getByTestId("control-link-control");
  await expect(linkControl.locator(`option[value="${control!.id}"]`)).toHaveCount(1);
  await linkControl.selectOption(control!.id);
  await page.getByTestId("control-link-submit").click();
  await expect(page.getByTestId("governance-notice")).toContainText(
    "Control linked to obligation.",
  );

  const linkedObligation = await invoke<ObligationRow>(
    request,
    "compliance.obligations_get",
    { id: obligation!.id },
  );
  expect(linkedObligation.control_ids).toContain(control!.id);
  const filtered = await invoke<{ items: ControlRow[] }>(
    request,
    "compliance.controls_list",
    { obligation_id: obligation!.id },
  );
  expect(filtered.items.some((row) => row.id === control!.id)).toBe(true);
  await expect(
    page.locator(`[data-testid="obligation-row"][data-id="${obligation!.id}"]`),
  ).toHaveAttribute("data-controls", "1");

  // Assessments tab: start, record a test (fail without evidence is refused), complete.
  await page.getByTestId("governance-tab-assessments").click();
  await expect(page.getByTestId("governance-assessments")).toBeVisible();
  const criteria = unique("e2e assessment");
  await page.getByTestId("assessment-start-criteria").fill(criteria);
  await page.getByTestId("assessment-start-submit").click();
  await expect(page.getByTestId("governance-notice")).toContainText("Assessment started.");

  let assessment: AssessmentRow | undefined;
  await expect
    .poll(async () => {
      const listed = await invoke<{ items: AssessmentRow[] }>(
        request,
        "compliance.assessments_list",
        { project_id: project.projectId },
      );
      assessment = listed.items.find((row) => row.criteria === criteria);
      return assessment?.status;
    })
    .toBe("in_progress");

  const assessmentSelect = page.getByTestId("assessment-test-assessment");
  await expect(assessmentSelect.locator(`option[value="${assessment!.id}"]`)).toHaveCount(1);
  await assessmentSelect.selectOption(assessment!.id);
  const controlSelect = page.getByTestId("assessment-test-control");
  await expect(controlSelect.locator(`option[value="${control!.id}"]`)).toHaveCount(1);
  await controlSelect.selectOption(control!.id);

  // A failed test without evidence is refused verbatim.
  await page.getByTestId("assessment-test-result").selectOption("fail");
  await page.getByTestId("assessment-test-submit").click();
  const testError = page.getByTestId("assessment-test-error");
  await expect(testError).toBeVisible();
  await expect(testError).toContainText("compliance.assessments_record_test refused");
  await expect(testError).toContainText("a failed control test needs evidence");

  // A pass with evidence records and reads back.
  await page.getByTestId("assessment-test-result").selectOption("pass");
  await page.getByTestId("assessment-test-evidence-ref").fill("evidence/access-review-q4");
  await page.getByTestId("assessment-test-submit").click();
  await expect(page.getByTestId("governance-notice")).toContainText("Control test recorded.");

  const assessed = await invoke<AssessmentRow>(request, "compliance.assessments_get", {
    id: assessment!.id,
  });
  expect(assessed.tests.length).toBe(1);
  expect(assessed.tests[0].control_id).toBe(control!.id);
  expect(assessed.tests[0].result).toBe("pass");
  expect(assessed.tests[0].evidence_ref).toBe("evidence/access-review-q4");

  await page
    .locator(`[data-testid="assessment-row"][data-id="${assessment!.id}"]`)
    .getByTestId("assessment-complete")
    .click();
  await expect(page.getByTestId("governance-notice")).toContainText("Assessment completed.");
  const completed = await invoke<AssessmentRow>(request, "compliance.assessments_get", {
    id: assessment!.id,
  });
  expect(completed.status).toBe("complete");
});

// Findings & CAPA: create a finding, link a CAPA remediation work package (cards.create +
// wbs.create), hit the owner-close refusal verbatim, then close as a distinct verifier.
test("findings close only with a distinct verifier and a linked CAPA work package", async ({
  page,
  request,
}) => {
  test.skip(
    !isDevAuth(),
    "the verified close needs a distinct verifier; the deployed suite has one principal",
  );
  const project = await createBoardCard(request, unique("e2e governance findings"));
  const alice = await principalId(request);
  await injectGovernanceManifest(page);

  await page.goto(`/governance?project=${project.projectId}&tab=findings`);
  await expect(
    page.getByRole("heading", { name: "Governance & compliance", exact: true }),
  ).toBeVisible();
  await expect(page.getByTestId("governance-findings")).toBeVisible();

  const findingTitle = unique("e2e finding");
  await page.getByTestId("finding-create-title").fill(findingTitle);
  await page
    .getByTestId("finding-create-description")
    .fill("The control was not operated for the period");
  await page.getByTestId("finding-create-severity").selectOption("high");
  await page
    .getByTestId("finding-create-root-cause")
    .fill("the quarterly review had no named operator");
  await page.getByTestId("finding-create-owner").fill(alice);
  await page.getByTestId("finding-create-submit").click();
  await expect(page.getByTestId("governance-notice")).toContainText("Finding created.");

  const findings = await invoke<{ items: FindingRow[] }>(
    request,
    "compliance.findings_list",
    {},
  );
  const finding = findings.items.find((row) => row.title === findingTitle);
  expect(finding).toBeTruthy();
  await expect(
    page.locator(`[data-testid="finding-row"][data-id="${finding!.id}"]`),
  ).toBeVisible();

  // CAPA action with a real remediation work package (card + WBS work package).
  const findingSelect = page.getByTestId("capa-create-finding");
  await expect(findingSelect.locator(`option[value="${finding!.id}"]`)).toHaveCount(1);
  await findingSelect.selectOption(finding!.id);
  const capaDescription = unique("e2e CAPA remediation");
  await page.getByTestId("capa-create-description").fill(capaDescription);
  await page.getByTestId("capa-create-owner").fill(alice);
  await page.getByTestId("capa-create-work-package").click();
  await expect(page.getByTestId("governance-notice")).toContainText(
    "Remediation work package created",
  );
  await expect(page.getByTestId("capa-create-work-package-id")).not.toHaveValue("");
  await expect(page.getByTestId("capa-create-card-id")).not.toHaveValue("");
  await page.getByTestId("capa-create-submit").click();
  await expect(page.getByTestId("governance-notice")).toContainText("CAPA action created.");

  const capas = await invoke<{ items: CapaRow[] }>(request, "compliance.capa_list", {
    finding_id: finding!.id,
  });
  const capa = capas.items.find((row) => row.description === capaDescription);
  expect(capa).toBeTruthy();
  expect(capa!.work_package_id).toBeTruthy();
  expect(capa!.card_id).toBeTruthy();

  // The owner (alice) attempts closure: refused with the typed code shown verbatim.
  const findingRow = page.locator(`[data-testid="finding-row"][data-id="${finding!.id}"]`);
  await findingRow.getByTestId("finding-verify-close").click();
  const closePanel = page.getByTestId("finding-close-panel");
  await expect(closePanel).toBeVisible();
  await closePanel
    .getByTestId("finding-close-evidence")
    .fill("evidence/verified-remediation");
  await closePanel.getByTestId("finding-close-submit").click();
  const closeError = page.getByTestId("finding-close-error");
  await expect(closeError).toBeVisible();
  await expect(closeError).toContainText("compliance.findings_verify_close refused");
  await expect(closeError).toContainText("finding_owner_cannot_close");
  const stillOpen = await invoke<FindingRow>(request, "compliance.findings_get", {
    id: finding!.id,
  });
  expect(stillOpen.status).toBe("open");

  // A distinct verifier closes it; a refresh shows closed.
  const evidence = { ref: "evidence/verified-remediation", verified_by: "dev:reviewer" };
  await invoke(
    request,
    "compliance.findings_verify_close",
    { id: finding!.id, closure_evidence: evidence },
    stillOpen.version,
    "reviewer",
  );
  await page.getByTestId("governance-refresh").click();
  await expect(findingRow.getByTestId("finding-status")).toContainText("closed");
  const closed = await invoke<FindingRow>(request, "compliance.findings_get", {
    id: finding!.id,
  });
  expect(closed.status).toBe("closed");
  expect(closed.closed_by).toBeTruthy();
  expect(closed.closure_evidence).toEqual(evidence);
});

// Exceptions: incomplete request refused verbatim; complete request opens an approval; the
// requester cannot decide it; the reviewer approves and the exception is active.
test("an exception request is validated, approved by a distinct actor and renewed", async ({
  page,
  request,
}) => {
  test.skip(
    !isDevAuth(),
    "the approval needs a distinct approver; the deployed suite has one principal",
  );
  const project = await createBoardCard(request, unique("e2e governance exception"));
  const alice = await principalId(request);
  await injectGovernanceManifest(page);

  await page.goto(`/governance?project=${project.projectId}&tab=exceptions`);
  await expect(page.getByTestId("governance-exceptions")).toBeVisible();

  const reason = unique("e2e vendor patch pending");
  await page.getByTestId("exception-request-reason").fill(reason);
  await page.getByTestId("exception-request-compensating").fill("Manual review each week");
  await page.getByTestId("exception-request-risk-level").selectOption("medium");
  await page.getByTestId("exception-request-expires-on").fill(dateAfterDays(60));

  // Missing accepting owner is refused verbatim.
  await page.getByTestId("exception-request-owner").fill("");
  await page.getByTestId("exception-request-submit").click();
  const requestError = page.getByTestId("exception-request-error");
  await expect(requestError).toBeVisible();
  await expect(requestError).toContainText("compliance.exceptions_request refused");
  await expect(requestError).toContainText("the exception needs accepting_owner_user_id");

  // Restore the accepting owner and submit.
  await page.getByTestId("exception-request-owner").fill(alice);
  await page.getByTestId("exception-request-submit").click();
  await expect(page.getByTestId("governance-notice")).toContainText("Exception requested.");

  const exceptions = await invoke<{ items: ExceptionRow[] }>(
    request,
    "compliance.exceptions_list",
    {},
  );
  const exception = exceptions.items.find((row) => row.reason === reason);
  expect(exception).toBeTruthy();
  expect(exception!.status).toBe("open");
  expect(exception!.approval_id).toBeTruthy();

  const exceptionRow = page.locator(
    `[data-testid="exception-row"][data-id="${exception!.id}"]`,
  );
  await expect(exceptionRow).toBeVisible();

  // The requester cannot approve their own exception: refused verbatim.
  await exceptionRow.getByTestId("exception-approve").click();
  const approvalError = page.getByTestId("exception-approval-error");
  await expect(approvalError).toBeVisible();
  await expect(approvalError).toContainText("approvals.decide refused");

  // The reviewer approves; the exception is active.
  await decideAsReviewer(request, "approvals.decide", exception!.approval_id!);
  await page.getByTestId("governance-refresh").click();
  await expect(exceptionRow.getByTestId("exception-status")).toContainText("active");
  await expect(exceptionRow.getByTestId("exception-approval-status")).toContainText("approved");
  const active = await invoke<ExceptionRow>(request, "compliance.exceptions_get", {
    id: exception!.id,
  });
  expect(active.status).toBe("active");
  expect(active.approval_status).toBe("approved");

  // Renew into a new future date.
  const newExpiry = dateAfterDays(120);
  await exceptionRow.getByTestId("exception-renew").click();
  const renewPanel = page.getByTestId("exception-renew-panel");
  await expect(renewPanel).toBeVisible();
  await renewPanel.getByTestId("exception-renew-date").fill(newExpiry);
  await renewPanel.getByTestId("exception-renew-submit").click();
  await expect(page.getByTestId("governance-notice")).toContainText("Exception renewed.");
  const renewed = await invoke<ExceptionRow>(request, "compliance.exceptions_get", {
    id: exception!.id,
  });
  expect(renewed.expires_on).toBe(newExpiry);
});

// Waiver renew/close UI against a stubbed list and action pair (see the header note).
test("an architecture waiver is renewed and closed from the exceptions screen", async ({
  page,
  request,
}) => {
  const project = await createBoardCard(request, unique("e2e governance waiver"));
  const alice = await principalId(request);
  await injectGovernanceManifest(page);

  const waiverId = "11111111-1111-4111-8111-111111111111";
  let waiver: Record<string, unknown> = {
    id: waiverId,
    review_id: "22222222-2222-4222-8222-222222222222",
    project_id: project.projectId,
    owner_user_id: alice,
    reason: "temporary deviation accepted",
    cost_impact: "one sprint",
    risk_impact: "low",
    reassessment_at: "2027-06-30T00:00:00Z",
    status: "active",
    version: 1,
  };
  const renewAt = "2028-01-15";
  let seenRenew: Record<string, unknown> | undefined;
  let seenClose: Record<string, unknown> | undefined;

  await page.route("**/api/actions/architecture.waivers_list/invocations", (route) =>
    route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({ output: { items: [waiver] } }),
    }),
  );
  await page.route("**/api/actions/architecture.waivers_renew/invocations", async (route) => {
    const body = route.request().postDataJSON() as { input?: Record<string, unknown> };
    seenRenew = body.input;
    expect(header(route.request().headers(), "if-match")).toBe(String(waiver.version));
    expect(body.input?.reassessment_at).toBe(`${renewAt}T00:00:00Z`);
    waiver = {
      ...waiver,
      reassessment_at: body.input?.reassessment_at,
      version: Number(waiver.version) + 1,
    };
    await route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({ output: waiver }),
    });
  });
  await page.route("**/api/actions/architecture.waivers_close/invocations", async (route) => {
    const body = route.request().postDataJSON() as { input?: Record<string, unknown> };
    seenClose = body.input;
    expect(header(route.request().headers(), "if-match")).toBe(String(waiver.version));
    expect(body.input?.closure_evidence).toBeTruthy();
    waiver = {
      ...waiver,
      status: "closed",
      closure_evidence: body.input?.closure_evidence,
      version: Number(waiver.version) + 1,
    };
    await route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({ output: waiver }),
    });
  });

  await page.goto(`/governance?project=${project.projectId}&tab=exceptions`);
  const waiverRow = page.locator(`[data-testid="waiver-row"][data-id="${waiverId}"]`);
  await expect(waiverRow).toBeVisible();
  await expect(waiverRow.getByTestId("waiver-status")).toContainText("active");

  // Renew with a new future reassessment date.
  await waiverRow.getByTestId("waiver-renew").click();
  const renewPanel = page.getByTestId("waiver-renew-panel");
  await expect(renewPanel).toBeVisible();
  await renewPanel.getByTestId("waiver-renew-date").fill(renewAt);
  await renewPanel.getByTestId("waiver-renew-submit").click();
  await expect(page.getByTestId("governance-notice")).toContainText("Waiver renewed.");
  await expect(waiverRow.getByTestId("waiver-reassessment")).toContainText(renewAt);
  expect(seenRenew?.reassessment_at).toBe(`${renewAt}T00:00:00Z`);

  // Close with evidence (the row now carries version 2).
  await waiverRow.getByTestId("waiver-close").click();
  const closePanel = page.getByTestId("waiver-close-panel");
  await expect(closePanel).toBeVisible();
  await closePanel.getByTestId("waiver-close-evidence").fill("evidence/waiver-closed");
  await closePanel.getByTestId("waiver-close-submit").click();
  await expect(page.getByTestId("governance-notice")).toContainText("Waiver closed.");
  await expect(waiverRow.getByTestId("waiver-status")).toContainText("closed");
  expect(seenClose?.closure_evidence).toBeTruthy();
});

// Policies: a review date in the past marks the policy row due and the governance dashboard
// reports the overdue policy.
test("a policy review date is set from the policies tab and reads back due", async ({
  page,
  request,
}) => {
  const project = await createBoardCard(request, unique("e2e governance policies"));
  await injectGovernanceManifest(page);

  let listed = await invoke<{ items: PolicyRow[] }>(
    request,
    "governance.policies_list",
    {},
  );
  if (listed.items.length === 0) {
    await invoke(request, "approval_policies.set", {
      action: "documents.delete",
      approval: "required",
      self_approval: "forbidden",
    });
    listed = await invoke<{ items: PolicyRow[] }>(request, "governance.policies_list", {});
  }
  expect(listed.items.length).toBeGreaterThan(0);
  const target = listed.items[0];

  await page.goto(`/governance?project=${project.projectId}&tab=policies`);
  await expect(page.getByTestId("governance-policies")).toBeVisible();
  const row = page.locator(`[data-testid="policy-row"][data-id="${target.id}"]`);
  await expect(row).toBeVisible();

  await row.getByTestId("policy-set-review").click();
  const panel = page.getByTestId("policy-review-panel");
  await expect(panel).toBeVisible();
  await panel.getByTestId("policy-review-at").fill("2020-01-01");
  await panel.getByTestId("policy-review-owner").fill("alice");
  await panel.getByTestId("policy-review-note").fill("annual policy review");
  await panel.getByTestId("policy-review-submit").click();
  await expect(page.getByTestId("governance-notice")).toContainText("Policy review date set.");

  const after = await invoke<{ items: PolicyRow[] }>(
    request,
    "governance.policies_list",
    {},
  );
  const updated = after.items.find((item) => item.id === target.id);
  expect(updated?.review_at).toBe("2020-01-01");
  expect(updated?.review_due).toBe(true);
  await expect(row).toHaveAttribute("data-review-due", "true");
  await expect(row.getByTestId("policy-review-due")).toContainText("review due");
  await expect(page.getByTestId("policy-review-summary")).toContainText("due for review");

  const dashboard = await invoke<{
    policies: { overdue: number; items: PolicyRow[] };
  }>(request, "governance.dashboard", {});
  expect(dashboard.policies.overdue).toBeGreaterThanOrEqual(1);
  expect(
    dashboard.policies.items.some((item) => item.id === target.id && item.review_due),
  ).toBe(true);
});

// The error state names the refusing action and keeps the server's sentence verbatim.
test("the governance dashboard error state names the action refusal", async ({ page }) => {
  await injectGovernanceManifest(page);
  await page.route("**/api/actions/governance.dashboard/invocations", (route) =>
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

  await page.goto("/governance?project=11111111-1111-4111-8111-111111111111");
  await expect(
    page.getByRole("heading", { name: "Governance & compliance", exact: true }),
  ).toBeVisible();
  const error = page.getByTestId("governance-dashboard-error");
  await expect(error).toBeVisible();
  await expect(error).toContainText("governance.dashboard refused");
  await expect(error).toContainText(
    "exactly one of programme_id or project_id is required",
  );
});

// #4725: the dashboard shows the same question as the approvals screen, one line per covered id.
test("a pending approval keeps the line breaks of its question", async ({ page }) => {
  const question = [
    "Approve change 1. The approval covers these ids:",
    '- 00000000-0000-4000-8000-000000000001: deliverable "First"',
  ].join("\n");
  await injectGovernanceManifest(page);
  await page.route("**/api/actions/governance.dashboard/invocations", (route) =>
    route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({
        output: {
          pending_approvals: [
            {
              id: "00000000-0000-4000-8000-000000009198",
              gate: "change",
              kind: "pm",
              meta: { description: question },
              requested_by: "00000000-0000-4000-8000-000000000009",
            },
          ],
        },
      }),
    }),
  );

  await page.goto("/governance?project=11111111-1111-4111-8111-111111111111");
  const cell = page.getByTestId("governance-pending-approval-row").getByRole("cell", {
    name: /Approve change 1/,
  });
  await expect(cell).toBeVisible();
  await expect.poll(async () => (await cell.innerText()).split("\n").length).toBe(2);
});
