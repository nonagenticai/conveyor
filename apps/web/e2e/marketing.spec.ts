import { expect, test, type Page } from "./fixture";

// Merqi Wave E C3 — the Marketing & GTM destination at `/marketing`. Every panel reads a served
// registry action (`campaign.list`, `gtm.plan_list`, `gtm.cadence_list`, `gtm.run_list`,
// `lead.handover_list` and the record lookups `campaign.get`, `gtm.plan_get`, `gtm.cadence_get`,
// `gtm.run_get`, `lead.qualification_get`, `lead.handover_get`); the GTM measurements panel states
// the honest absence of a read action at HEAD. No fixture row is rendered by the screen. The
// four-state cases stub the action reads (never the DOM).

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
    "lead.handover_list",
  ]) {
    if (skip.includes(name)) continue;
    await stubAction(page, name, 200, { output: { items: [] } });
  }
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
  await expect(page.getByTestId("marketing-gtm-measurements")).toContainText(
    "no read action at HEAD",
  );
  await expect(page.locator(".problem")).toHaveCount(0);
});

test("[four-state][error] a failed marketing read is the error panel, with a retry", async ({
  page,
}) => {
  await stubEmptyPages(page, ["campaign.list"]);
  await stubAction(page, "campaign.list", 500, { detail: "forced by the spec" });

  await page.goto("/marketing");
  const campaigns = page.getByTestId("marketing-campaigns");
  await expect(campaigns.locator("div.panel.problem[role=alert]")).toBeVisible();
  await expect(campaigns.getByRole("heading", { name: "That did not load" })).toBeVisible();
  await expect(campaigns).toContainText("forced by the spec");
  await expect(campaigns.getByRole("button", { name: "Try again" })).toBeVisible();
});

test("@verify=C3UI.2 [four-state][happy] the marketing screen renders campaigns, GTM plans, cadences, runs and the honest measurements panel", async ({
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
  await expect(page.getByTestId("marketing-gtm-measurements")).toContainText(
    "GTM measurements have no read action at HEAD",
  );
  await expect(page.getByTestId("marketing-handovers-empty")).toContainText(
    "No lead handover row in this tenant.",
  );

  await page.getByLabel("Marketing record action").selectOption("gtm.plan_get");
  await page.getByLabel("Marketing record id").fill("plan-1");
  await page.getByTestId("marketing-lookup-read").click();
  await expect(page.getByTestId("marketing-lookup-detail")).toContainText("GTM Plan One");
});

test("[four-state][refusal] a refused marketing read shows the server's sentence verbatim", async ({
  page,
}) => {
  await stubEmptyPages(page, ["campaign.list"]);
  await stubAction(page, "campaign.list", 403, {
    status: 403,
    detail: "not permitted: campaign read denied",
  });
  await stubAction(page, "gtm.plan_get", 404, {
    status: 404,
    detail: "such GTM plan",
  });

  await page.goto("/marketing");
  await expect(page.getByTestId("marketing-campaigns-error")).toContainText(
    "Refused · 403: not permitted: campaign read denied",
  );

  await page.getByLabel("Marketing record action").selectOption("gtm.plan_get");
  await page.getByLabel("Marketing record id").fill("missing-plan");
  await page.getByTestId("marketing-lookup-read").click();
  await expect(page.getByTestId("marketing-lookup-refusal")).toContainText(
    "gtm.plan_get refused: 404: such GTM plan",
  );
});
