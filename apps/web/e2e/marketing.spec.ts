import { expect, test, type Page } from "./fixture";

// Merqi Wave E C3 — the Marketing & GTM destination at `/marketing`. Every panel reads a served
// registry action (`campaign.list`, `gtm.plan_list`, `gtm.cadence_list`, `gtm.run_list`,
// `lead.handover_list` and the record lookups `campaign.get`, `gtm.plan_get`, `gtm.cadence_get`,
// `gtm.run_get`, `lead.qualification_get`, `lead.handover_get`); the campaign management panel
// reads `campaign.lifecycle_get`, `campaign.target_list`, `campaign.member_list`,
// `campaign.budget_get`, `campaign.usage_get`, `campaign.performance_report_list` and
// `campaign.qc_findings_get` for the selected campaign and offers the lifecycle writes
// (`campaign.pause`, `campaign.resume`, `campaign.close`, `campaign.archive`,
// `campaign.schedule_set`, `campaign.budget_set`) with the server's refusal sentence verbatim on
// failure. The measurements panel reads `gtm.measurement_list` / `gtm.measurement_get`, the
// sequences panel `sequence.list` / `sequence.get` (with the `sequence.status` write control)
// and the discovery panel `discovery.list` / `discovery.get`. No fixture row is rendered by the
// screen. The four-state cases stub the action reads (never the DOM).

async function stubAction(page: Page, name: string, status: number, body: unknown) {
  await page.route(`**/api/actions/${name}/invocations`, (route) =>
    route.fulfill({
      status,
      contentType: status === 200 ? "application/json" : "application/problem+json",
      body: JSON.stringify(body),
    }),
  );
}

async function stubEmptyPages(page: Page, skip: string[] = []) {
  for (const name of [
    "campaign.list",
    "gtm.plan_list",
    "gtm.cadence_list",
    "gtm.run_list",
    "gtm.measurement_list",
    "sequence.list",
    "lead.handover_list",
  ]) {
    if (skip.includes(name)) continue;
    await stubAction(page, name, 200, { output: { items: [] } });
  }
}

const LIFECYCLE = {
  id: "campaign-1",
  name: "Campaign One",
  brief: { reviewed: true },
  accountable_seat: "00000000-0000-0000-0000-000000000001",
  status: "active",
  lifecycle_status: "active",
  schedule_start_at: "2026-12-22T00:00:00Z",
  schedule_end_at: "2026-12-31T00:00:00Z",
  budget_id: null,
  icp_profile_id: null,
  lifecycle_updated_at: "2026-12-22T00:00:00Z",
  version: 1,
  created_at: "2026-12-22T00:00:00Z",
  updated_at: "2026-12-22T00:00:00Z",
};

const BUDGET = {
  id: "budget-1",
  campaign_id: "campaign-1",
  programme_id: null,
  project_id: null,
  ceiling_usd: 100,
  effective_ceiling_usd: 100,
  approval_threshold_usd: 80,
  spent_usd: 12.5,
  remaining_usd: 87.5,
  state: "within_budget",
  pending_approval_id: null,
  approved_approval_id: null,
  version: 1,
  created_at: "2026-12-22T00:00:00Z",
  updated_at: "2026-12-22T00:00:00Z",
};

const USAGE = {
  campaign_id: "campaign-1",
  programme_id: null,
  project_id: null,
  spent_usd: 12.5,
  inference_cost_usd: 10,
  tool_cost_usd: 2.5,
  inference_calls: 4,
  priced_inference_calls: 4,
  tool_calls: 3,
  priced_tool_calls: 3,
  usage_events: 7,
  runs: 2,
  budget_id: "budget-1",
  ceiling_usd: 100,
  effective_ceiling_usd: 100,
  approval_threshold_usd: 80,
  remaining_usd: 87.5,
  state: "within_budget",
  pending_approval_id: null,
  approved_approval_id: null,
};

const QC_MEASURED = {
  campaign_id: "campaign-1",
  project_id: "proj-1",
  linkage_basis: "campaign.project_id = run.project_id; run_step.action = 'produce.qc'; output on run_step",
  status: "measured",
  reason: null,
  steps: [
    {
      run_id: "run-1",
      run_step_id: "step-1",
      run_status: "succeeded",
      card_id: null,
      position: 1,
      attempt: 1,
      step_status: "succeeded",
      verdict: "pass",
      findings: [],
      evidence: {},
      error: null,
      run_created_at: "2026-12-22T00:00:00Z",
      step_finished_at: "2026-12-22T00:01:00Z",
      source: {},
    },
  ],
  step_count: 1,
  truncated: false,
  unmeasured: [
    {
      source: "action_invocation:produce.qc",
      reason: "a direct produce.qc invocation outside a procedure run records only action_invocation metadata",
    },
  ],
};

async function stubCampaignManagement(page: Page) {
  await stubAction(page, "campaign.lifecycle_get", 200, { output: LIFECYCLE });
  await stubAction(page, "campaign.target_list", 200, {
    output: {
      items: [
        {
          id: "target-1",
          campaign_id: "campaign-1",
          target_kind: "icp_profile",
          target_id: "icp-1",
          target_ref: null,
          label: "Operator teams",
          source: "manual",
          created_by: null,
          created_at: "2026-12-22T00:00:00Z",
        },
      ],
    },
  });
  await stubAction(page, "campaign.member_list", 200, {
    output: {
      items: [
        {
          id: "member-1",
          campaign_id: "campaign-1",
          user_id: "00000000-0000-0000-0000-000000000001",
          role: "member",
          created_by: null,
          created_at: "2026-12-22T00:00:00Z",
        },
      ],
    },
  });
  await stubAction(page, "campaign.budget_get", 200, { output: BUDGET });
  await stubAction(page, "campaign.usage_get", 200, { output: USAGE });
  await stubAction(page, "campaign.performance_report_list", 200, {
    output: {
      items: [
        {
          id: "report-1",
          campaign_id: "campaign-1",
          document_id: "doc-1",
          period_start: "2026-12-01T00:00:00Z",
          period_end: "2026-12-31T00:00:00Z",
          status: "measured",
          diagnostic_count: 1,
          measured_count: 2,
          unmeasured_count: 0,
          figures: [],
          sources: [],
          unmeasured: [],
          summary: "deterministic summary",
          payload: {},
          created_by: null,
          created_at: "2026-12-22T00:00:00Z",
        },
      ],
    },
  });
  await stubAction(page, "campaign.qc_findings_get", 200, { output: QC_MEASURED });
}

test("[four-state][empty] an empty marketing surface says so, never a fixture", async ({
  page,
}) => {
  await stubEmptyPages(page);

  await page.goto("/marketing");
  await expect(page.getByTestId("marketing-screen")).toBeVisible();
  await expect(page.getByRole("heading", { name: "Marketing & GTM" })).toBeVisible();

  await expect(page.getByTestId("marketing-campaigns-empty")).toContainText(
    "No campaign row in this tenant.",
  );
  await expect(page.getByTestId("marketing-management-idle")).toContainText(
    "Choose a campaign and read its lifecycle, targets, members, budget, usage, performance reports and QC findings.",
  );
  await expect(page.getByTestId("marketing-gtm-plans-empty")).toContainText(
    "No GTM plan in this tenant.",
  );
  await expect(page.getByTestId("marketing-gtm-cadences-empty")).toContainText(
    "No GTM cadence in this tenant.",
  );
  await expect(page.getByTestId("marketing-gtm-runs-empty")).toContainText(
    "No GTM run in this tenant.",
  );
  await expect(page.getByTestId("marketing-handovers-empty")).toContainText(
    "No lead handover row in this tenant.",
  );
  await expect(page.getByTestId("marketing-lookup-idle")).toContainText(
    "Choose a marketing record action, enter its id and read it.",
  );
  await expect(page.getByTestId("marketing-gtm-measurements-empty")).toContainText(
    "No GTM measurement exists in this tenant.",
  );
  await expect(page.getByTestId("marketing-sequences-empty")).toContainText(
    "No demand sequence exists in this tenant.",
  );
  await expect(page.getByTestId("marketing-discovery-idle")).toContainText(
    "Enter a campaign id to list its discovery records.",
  );
  await expect(page.locator(".problem")).toHaveCount(0);
});

test("[four-state][empty] a campaign with no budget, targets, reports or QC steps says so, never a fixture", async ({
  page,
}) => {
  await stubEmptyPages(page, ["campaign.list"]);
  await stubAction(page, "campaign.list", 200, {
    output: {
      items: [
        {
          id: "campaign-2",
          name: "Campaign Two",
          status: "draft",
          lead_counts: { captured: 0, qualified: 0, handed_over: 0 },
        },
      ],
    },
  });
  await stubAction(page, "campaign.lifecycle_get", 200, {
    output: {
      ...LIFECYCLE,
      id: "campaign-2",
      name: "Campaign Two",
      status: "draft",
      lifecycle_status: "draft",
      schedule_start_at: null,
      schedule_end_at: null,
    },
  });
  await stubAction(page, "campaign.target_list", 200, { output: { items: [] } });
  await stubAction(page, "campaign.member_list", 200, { output: { items: [] } });
  await stubAction(page, "campaign.budget_get", 404, {
    status: 404,
    detail: "no such campaign budget in this tenant",
  });
  await stubAction(page, "campaign.usage_get", 200, {
    output: {
      ...USAGE,
      campaign_id: "campaign-2",
      spent_usd: 0,
      inference_cost_usd: 0,
      tool_cost_usd: 0,
      inference_calls: 0,
      priced_inference_calls: 0,
      tool_calls: 0,
      priced_tool_calls: 0,
      usage_events: 0,
      runs: 0,
      budget_id: null,
      ceiling_usd: null,
      effective_ceiling_usd: null,
      approval_threshold_usd: null,
      remaining_usd: null,
      state: "no_budget",
    },
  });
  await stubAction(page, "campaign.performance_report_list", 200, {
    output: { items: [] },
  });
  await stubAction(page, "campaign.qc_findings_get", 200, {
    output: {
      campaign_id: "campaign-2",
      project_id: null,
      linkage_basis: "campaign.project_id = run.project_id; run_step.action = 'produce.qc'; output on run_step",
      status: "unmeasured",
      reason: "campaign has no project anchor; no project runs can be linked to produce.qc steps",
      steps: [],
      step_count: 0,
      truncated: false,
      unmeasured: [
        {
          source: "run_step.output",
          reason: "campaign has no project anchor; no project runs can be linked to produce.qc steps",
        },
      ],
    },
  });

  await page.goto("/marketing");
  await page.getByLabel("Campaign management id").fill("campaign-2");
  await page.getByTestId("marketing-management-read").click();
  await expect(page.getByTestId("marketing-lifecycle-status")).toHaveText("draft");
  await expect(page.getByTestId("marketing-targets-empty")).toContainText(
    "No target is assigned to this campaign.",
  );
  await expect(page.getByTestId("marketing-members-empty")).toContainText(
    "No member is assigned to this campaign.",
  );
  await expect(page.getByTestId("marketing-budget-empty")).toContainText(
    "No budget is set for this campaign.",
  );
  await expect(page.getByTestId("marketing-reports-empty")).toContainText(
    "No performance report exists for this campaign.",
  );
  await expect(page.getByTestId("marketing-qc-unmeasured")).toContainText(
    "campaign has no project anchor",
  );
  await expect(page.getByTestId("marketing-qc-unmeasured-sources")).toContainText(
    "run_step.output",
  );
  await expect(page.getByTestId("marketing-usage-detail")).toContainText("no_budget");
  await expect(page.locator(".problem")).toHaveCount(0);
});

test("[four-state][error] a failed marketing read is the error panel, with a retry", async ({
  page,
}) => {
  await stubEmptyPages(page, ["campaign.list"]);
  await stubAction(page, "campaign.list", 500, { detail: "forced by the spec" });
  await stubAction(page, "campaign.lifecycle_get", 500, {
    detail: "forced lifecycle by the spec",
  });

  await page.goto("/marketing");
  const campaigns = page.getByTestId("marketing-campaigns");
  await expect(campaigns.locator("div.panel.problem[role=alert]")).toBeVisible();
  await expect(campaigns.getByRole("heading", { name: "That did not load" })).toBeVisible();
  await expect(campaigns).toContainText("forced by the spec");
  await expect(campaigns.getByRole("button", { name: "Try again" })).toBeVisible();

  await page.getByLabel("Campaign management id").fill("campaign-1");
  await page.getByTestId("marketing-management-read").click();
  const management = page.getByTestId("marketing-campaign-management");
  await expect(management.locator("div.panel.problem[role=alert]")).toBeVisible();
  await expect(management).toContainText("forced lifecycle by the spec");
  await expect(management.getByRole("button", { name: "Try again" })).toBeVisible();
});

test("@verify=C3UI.2 [four-state][happy] the marketing screen renders campaigns, GTM plans, cadences, runs, campaign management reads and the honest measurements panel", async ({
  page,
}) => {
  await stubAction(page, "campaign.list", 200, {
    output: {
      items: [
        {
          id: "campaign-1",
          name: "Campaign One",
          status: "active",
          strategy_set: { id: "set-1", subject: "conveyor", title: "Strategy One" },
          programme: { id: "prog-1", name: "Programme One" },
          project: { id: "proj-1", key: "PRJ", name: "Project One" },
          course_of_action: null,
          lead_counts: { captured: 3, qualified: 2, handed_over: 1 },
          version: 1,
          created_at: "2026-12-22T00:00:00Z",
          updated_at: "2026-12-22T00:00:00Z",
        },
      ],
    },
  });
  await stubCampaignManagement(page);
  await stubAction(page, "gtm.plan_list", 200, {
    output: {
      items: [
        {
          id: "plan-1",
          subject: "conveyor",
          title: "GTM Plan One",
          strategy_set_id: "set-1",
          programme_id: "prog-1",
          project_id: "proj-1",
          accountable_seat: "seat-1",
          status: "active",
          version: 1,
          created_at: "2026-12-22T00:00:00Z",
          updated_at: "2026-12-22T00:00:00Z",
        },
      ],
    },
  });
  await stubAction(page, "gtm.cadence_list", 200, {
    output: {
      items: [
        {
          id: "cadence-1",
          plan_id: "plan-1",
          name: "daily",
          cron: "0 6 * * *",
          enabled: true,
          next_run_at: "2026-12-23T06:00:00Z",
          last_run_at: null,
          version: 1,
          created_at: "2026-12-22T00:00:00Z",
          updated_at: "2026-12-22T00:00:00Z",
        },
      ],
    },
  });
  await stubAction(page, "gtm.run_list", 200, {
    output: {
      items: [
        {
          id: "run-1",
          plan_id: "plan-1",
          cadence_id: null,
          strategy_set_id: "set-1",
          programme_id: "prog-1",
          project_id: "proj-1",
          procedure_id: "procedure-1",
          procedure_key: "gtm.loop",
          governed_run_id: null,
          status: "running",
          current_stage: "demand",
          campaign_id: "campaign-1",
          error_class: null,
          error_message: null,
          started_at: "2026-12-22T00:00:00Z",
          completed_at: null,
          version: 1,
          created_at: "2026-12-22T00:00:00Z",
          updated_at: "2026-12-22T00:00:00Z",
        },
      ],
    },
  });
  await stubAction(page, "lead.handover_list", 200, { output: { items: [] } });
  await stubAction(page, "gtm.measurement_list", 200, {
    output: {
      items: [
        {
          id: "measurement-1",
          run_id: "run-1",
          campaign_id: "campaign-1",
          action_invocation_id: null,
          action: "analyse.site",
          input_hash: "abc",
          outcome: "ok",
          document_id: null,
          metric: { overall_score: 80 },
          note: null,
          created_by: null,
          created_at: "2026-12-22T00:00:00Z",
        },
      ],
    },
  });
  await stubAction(page, "gtm.measurement_get", 200, {
    output: {
      id: "measurement-1",
      run_id: "run-1",
      campaign_id: "campaign-1",
      action_invocation_id: null,
      action: "analyse.site",
      input_hash: "abc",
      outcome: "ok",
      document_id: null,
      metric: { overall_score: 80 },
      note: null,
      created_by: null,
      created_at: "2026-12-22T00:00:00Z",
    },
  });
  await stubAction(page, "sequence.list", 200, {
    output: {
      items: [
        {
          id: "sequence-1",
          name: "Welcome sequence",
          status: "active",
          max_steps: 5,
          max_sends_per_enrollment: 5,
          max_sends_per_day: 50,
          min_hours_between_steps: 24,
          version: 1,
          created_at: "2026-12-22T00:00:00Z",
          updated_at: "2026-12-22T00:00:00Z",
        },
      ],
    },
  });
  await stubAction(page, "sequence.get", 200, {
    output: {
      sequence: {
        id: "sequence-1",
        name: "Welcome sequence",
        status: "active",
        max_steps: 5,
        max_sends_per_enrollment: 5,
        max_sends_per_day: 50,
        min_hours_between_steps: 24,
        version: 1,
        created_at: "2026-12-22T00:00:00Z",
        updated_at: "2026-12-22T00:00:00Z",
      },
      steps: [
        {
          id: "sequence-step-1",
          sequence_id: "sequence-1",
          position: 1,
          delay_hours: 0,
          step_kind: "email",
          email_template_ref: "welcome",
          action_name: null,
          step_input: {},
          created_at: "2026-12-22T00:00:00Z",
        },
      ],
    },
  });
  await stubAction(page, "discovery.list", 200, {
    output: {
      items: [
        {
          id: "discovery-1",
          campaign_id: "campaign-1",
          icp_profile_id: "icp-1",
          board_id: "board-1",
          list_id: "list-1",
          owner_id: "owner-1",
          company_count: 1,
          contact_count: 1,
          payload: {},
          created_by: null,
          created_at: "2026-12-22T00:00:00Z",
        },
      ],
    },
  });
  await stubAction(page, "discovery.get", 200, {
    output: {
      id: "discovery-1",
      campaign_id: "campaign-1",
      icp_profile_id: "icp-1",
      board_id: "board-1",
      list_id: "list-1",
      owner_id: "owner-1",
      company_count: 1,
      contact_count: 1,
      payload: {},
      created_by: null,
      created_at: "2026-12-22T00:00:00Z",
    },
  });
  await stubAction(page, "gtm.plan_get", 200, {
    output: {
      id: "plan-1",
      subject: "conveyor",
      title: "GTM Plan One",
      strategy_set_id: "set-1",
      programme_id: "prog-1",
      project_id: "proj-1",
      accountable_seat: "seat-1",
      status: "active",
      version: 1,
      created_at: "2026-12-22T00:00:00Z",
      updated_at: "2026-12-22T00:00:00Z",
    },
  });

  await page.goto("/marketing");
  await expect(page.getByTestId("marketing-campaigns-table")).toContainText("Campaign One");
  await expect(page.getByTestId("marketing-campaigns-table")).toContainText("Strategy One");
  await expect(page.getByTestId("marketing-gtm-plans-table")).toContainText("GTM Plan One");
  await expect(page.getByTestId("marketing-gtm-cadences-table")).toContainText("0 6 * * *");
  await expect(page.getByTestId("marketing-gtm-runs-table")).toContainText("gtm.loop");
  await expect(page.getByTestId("marketing-gtm-measurements-table")).toContainText(
    "analyse.site",
  );
  await page.getByTestId("marketing-measurement-open").click();
  await expect(page.getByTestId("marketing-measurement-detail")).toContainText("overall_score");
  await expect(page.getByTestId("marketing-sequences-table")).toContainText("Welcome sequence");
  await page.getByTestId("marketing-sequence-open").click();
  await expect(page.getByTestId("marketing-sequence-detail")).toContainText("Welcome sequence");
  await expect(page.getByTestId("marketing-sequence-steps")).toContainText("email");
  await page.getByLabel("Discovery campaign id").fill("campaign-1");
  await page.getByTestId("marketing-discovery-read").click();
  await expect(page.getByTestId("marketing-discovery-table")).toContainText("discovery-1");
  await page.getByTestId("marketing-discovery-open").click();
  await expect(page.getByTestId("marketing-discovery-detail")).toContainText("discovery-1");
  await expect(page.getByTestId("marketing-handovers-empty")).toContainText(
    "No lead handover row in this tenant.",
  );

  // Campaign management: lifecycle, schedule, targets, members, budget/usage, reports and QC.
  await page.getByLabel("Campaign management id").fill("campaign-1");
  await page.getByTestId("marketing-management-read").click();
  await expect(page.getByTestId("marketing-lifecycle-status")).toHaveText("active");
  await expect(page.getByTestId("marketing-lifecycle-detail")).toContainText(
    "2026-12-22T00:00:00Z",
  );
  await expect(page.getByTestId("marketing-lifecycle-detail")).toContainText(
    "2026-12-31T00:00:00Z",
  );
  await expect(page.getByTestId("marketing-targets-table")).toContainText("Operator teams");
  await expect(page.getByTestId("marketing-members-table")).toContainText("member");
  await expect(page.getByTestId("marketing-budget-detail")).toContainText("100");
  await expect(page.getByTestId("marketing-budget-state")).toHaveText("within_budget");
  await expect(page.getByTestId("marketing-usage-detail")).toContainText("12.5");
  await expect(page.getByTestId("marketing-usage-state")).toHaveText("within_budget");
  await expect(page.getByTestId("marketing-reports-table")).toContainText(
    "deterministic summary",
  );
  await expect(page.getByTestId("marketing-reports-table")).toContainText("measured");
  await expect(page.getByTestId("marketing-qc-steps")).toContainText("run-1");
  await expect(page.getByTestId("marketing-qc-steps")).toContainText("pass");
  await expect(page.getByTestId("marketing-qc-detail")).toContainText("measured");
  await expect(page.getByTestId("marketing-control-pause")).toBeVisible();

  await page.getByLabel("Marketing record action").selectOption("gtm.plan_get");
  await page.getByLabel("Marketing record id").fill("plan-1");
  await page.getByTestId("marketing-lookup-read").click();
  await expect(page.getByTestId("marketing-lookup-detail")).toContainText("GTM Plan One");
});

test("[four-state][happy] the schedule form prefills the current window and preserves the untouched bound on edit", async ({
  page,
}) => {
  await stubEmptyPages(page);
  await stubCampaignManagement(page);
  let current: any = { ...LIFECYCLE };
  await page.route("**/api/actions/campaign.lifecycle_get/invocations", (route) =>
    route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({ output: current }),
    }),
  );
  let posted: any = null;
  await page.route("**/api/actions/campaign.schedule_set/invocations", async (route) => {
    posted = route.request().postDataJSON();
    const input = posted?.input ?? {};
    current = {
      ...current,
      schedule_start_at: input.starts_at ?? null,
      schedule_end_at: input.ends_at ?? null,
    };
    await route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({ output: current }),
    });
  });

  await page.goto("/marketing");
  await page.getByLabel("Campaign management id").fill("campaign-1");
  await page.getByTestId("marketing-management-read").click();
  await expect(page.getByTestId("marketing-lifecycle-status")).toHaveText("active");
  await expect(page.getByTestId("marketing-schedule-hint")).toBeVisible();
  const start = page.getByTestId("marketing-schedule-start");
  const end = page.getByTestId("marketing-schedule-end");
  await expect(start).toHaveValue("2026-12-22T00:00:00Z");
  await expect(end).toHaveValue("2026-12-31T00:00:00Z");

  // Editing only the end must carry the prefilled start, because the server replaces both
  // bounds on every call and an absent bound clears it.
  await end.fill("2027-01-15T00:00:00Z");
  await page.getByTestId("marketing-schedule-set").click();
  await expect.poll(() => posted?.input).toEqual({
    campaign_id: "campaign-1",
    starts_at: "2026-12-22T00:00:00Z",
    ends_at: "2027-01-15T00:00:00Z",
  });
});

test("[four-state][happy] clearing both schedule fields sends neither bound", async ({ page }) => {
  await stubEmptyPages(page);
  await stubCampaignManagement(page);
  let posted: any = null;
  await page.route("**/api/actions/campaign.schedule_set/invocations", async (route) => {
    posted = route.request().postDataJSON();
    await route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({ output: { ...LIFECYCLE, schedule_start_at: null, schedule_end_at: null } }),
    });
  });

  await page.goto("/marketing");
  await page.getByLabel("Campaign management id").fill("campaign-1");
  await page.getByTestId("marketing-management-read").click();
  await expect(page.getByTestId("marketing-lifecycle-status")).toHaveText("active");
  const start = page.getByTestId("marketing-schedule-start");
  const end = page.getByTestId("marketing-schedule-end");
  await expect(start).toHaveValue("2026-12-22T00:00:00Z");
  await expect(end).toHaveValue("2026-12-31T00:00:00Z");

  await start.fill("");
  await end.fill("");
  await page.getByTestId("marketing-schedule-set").click();
  await expect.poll(() => posted?.input).toEqual({ campaign_id: "campaign-1" });
});

test("[four-state][refusal] a refused marketing read and write shows the server's sentence verbatim", async ({
  page,
}) => {
  await stubEmptyPages(page, ["campaign.list"]);
  await stubAction(page, "campaign.list", 403, {
    status: 403,
    type: "action-forbidden",
    detail: 'the caller\'s role does not hold the scopes "campaign.list" declares',
  });
  await stubAction(page, "gtm.plan_get", 404, {
    status: 404,
    type: "not_found",
    detail: "no such GTM plan in this tenant",
  });
  await stubAction(page, "campaign.lifecycle_get", 403, {
    status: 403,
    type: "action-forbidden",
    detail: 'the caller\'s role does not hold the scopes "campaign.lifecycle_get" declares',
  });
  await stubAction(page, "campaign.budget_get", 403, {
    status: 403,
    type: "action-forbidden",
    detail: 'the caller\'s role does not hold the scopes "campaign.budget_get" declares',
  });
  await stubAction(page, "campaign.pause", 409, {
    status: 409,
    type: "campaign_status_transition_refused",
    detail: "campaign campaign-1 is closed; pause is not an allowed transition",
  });
  await stubAction(page, "campaign.budget_set", 403, {
    status: 403,
    type: "budget_approval_required",
    detail: "raising campaign campaign-1 budget from 100 to 200 USD requires a person's approved approval; open one with campaign.budget_approval_request and name it in approval_id",
  });

  await page.goto("/marketing");
  await expect(page.getByTestId("marketing-campaigns-error")).toContainText(
    'Refused · 403: ' + 'the caller\'s role does not hold the scopes "campaign.list" declares' + ' [action-forbidden]',
  );

  await page.getByLabel("Campaign management id").fill("campaign-1");
  await page.getByTestId("marketing-management-read").click();
  await expect(page.getByTestId("marketing-lifecycle-error")).toContainText(
    'Refused · 403: ' + 'the caller\'s role does not hold the scopes "campaign.lifecycle_get" declares' + ' [action-forbidden]',
  );
  await expect(page.getByTestId("marketing-budget-error")).toContainText(
    'Refused · 403: ' + 'the caller\'s role does not hold the scopes "campaign.budget_get" declares' + ' [action-forbidden]',
  );

  await page.getByTestId("marketing-control-pause").click();
  await expect(page.getByTestId("marketing-management-refusal")).toContainText(
    "campaign.pause refused: 409: campaign campaign-1 is closed; pause is not an allowed transition [campaign_status_transition_refused]",
  );

  await page.getByLabel("Budget ceiling USD").fill("200");
  await page.getByTestId("marketing-budget-set").click();
  await expect(page.getByTestId("marketing-management-refusal")).toContainText(
    "campaign.budget_set refused: 403:",
  );
  await expect(page.getByTestId("marketing-management-refusal")).toContainText(
    "requires a person's approved approval",
  );

  await page.getByLabel("Marketing record action").selectOption("gtm.plan_get");
  await page.getByLabel("Marketing record id").fill("missing-plan");
  await page.getByTestId("marketing-lookup-read").click();
  await expect(page.getByTestId("marketing-lookup-refusal")).toContainText(
    "gtm.plan_get refused: 404: no such GTM plan in this tenant",
  );
});
