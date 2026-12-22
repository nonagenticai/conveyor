import { expect, test, type Page } from "./fixture";

import { getJson, invoke } from "./helpers";

// Merqi Wave E C3 — the Sales pipeline & SDR destination at `/sales`. Every panel reads a served
// registry action (`sdr.policy_get`, `lead.handover_list` and the record lookups `pipeline.get`,
// `company.get`, `contact.get`, `contact.links`, `opportunity.get`, `deal.get`); the screen
// renders no fixture row. The four-state cases stub the action reads (never the DOM) and the
// happy path drives the real actions.

async function stubAction(page: Page, name: string, status: number, body: unknown) {
  await page.route(`**/api/actions/${name}/invocations`, (route) =>
    route.fulfill({
      status,
      contentType: status === 200 ? "application/json" : "application/problem+json",
      body: JSON.stringify(body),
    }),
  );
}

const POLICY_OUTPUT = {
  policy_id: "00000000-0000-0000-0000-000000000010",
  policy_key: "default",
  qualification_threshold: 60,
  allowed_channels: ["web_chat"],
  required_criteria: [],
  no_outbound_send: true,
  version: 1,
  created_at: "2026-12-22T00:00:00Z",
  updated_at: "2026-12-22T00:00:00Z",
};

test("[four-state][empty] an empty sales surface says so, never a fixture", async ({ page }) => {
  await stubAction(page, "sdr.policy_get", 200, { output: null });
  await stubAction(page, "lead.handover_list", 200, { output: { items: [] } });

  await page.goto("/sales");
  await expect(page.getByTestId("sales-screen")).toBeVisible();
  await expect(page.getByRole("heading", { name: "Sales pipeline & SDR" })).toBeVisible();

  await expect(page.getByTestId("sales-sdr-policy-empty")).toContainText(
    "No SDR policy row was returned for this tenant.",
  );
  await expect(page.getByTestId("sales-handovers-empty")).toContainText(
    "No lead handover row in this tenant.",
  );
  await expect(page.getByTestId("sales-lookup-idle")).toContainText(
    "Choose a sales record action, enter its id and read it.",
  );
  await expect(page.locator(".problem")).toHaveCount(0);
});

test("[four-state][error] a failed sales read is the error panel, with a retry", async ({
  page,
}) => {
  await stubAction(page, "sdr.policy_get", 500, { detail: "forced by the spec" });
  await stubAction(page, "lead.handover_list", 200, { output: { items: [] } });
  await stubAction(page, "pipeline.get", 500, { detail: "forced lookup by the spec" });

  await page.goto("/sales");
  const policy = page.getByTestId("sales-sdr-policy");
  await expect(policy.locator("div.panel.problem[role=alert]")).toBeVisible();
  await expect(policy.getByRole("heading", { name: "That did not load" })).toBeVisible();
  await expect(policy).toContainText("forced by the spec");
  await expect(policy.getByRole("button", { name: "Try again" })).toBeVisible();

  await page.getByLabel("Sales record action").selectOption("pipeline.get");
  await page.getByLabel("Sales record id").fill("00000000-0000-0000-0000-000000000001");
  await page.getByTestId("sales-lookup-read").click();
  const lookup = page.getByTestId("sales-lookup");
  await expect(lookup.getByRole("heading", { name: "That did not load" })).toBeVisible();
  await expect(lookup).toContainText("forced lookup by the spec");
});

test("@verify=C3UI.1 [four-state][happy] the sales screen reads the real SDR policy, handovers and pipeline lookup", async ({
  page,
  request,
}) => {
  const stamp = `${Date.now()}-${Math.floor(Math.random() * 1000)}`;
  const project = await invoke<{ id: string }>(request, "projects.create", {
    title: `Sales screen project ${stamp}`,
    project_type_code: "delivery",
  });
  const view = await getJson<{ boards: { id: string }[] }>(
    request,
    `/api/projects/${project.id}`,
  );
  const pipelineName = `Sales screen pipeline ${stamp}`;
  const pipeline = await invoke<{ id: string; name: string }>(request, "pipeline.create", {
    name: pipelineName,
    board_id: view.boards[0].id,
  });
  await invoke(request, "sdr.policy_set", {
    policy_key: "default",
    qualification_threshold: 77,
    allowed_channels: ["web_chat"],
    required_criteria: ["budget"],
  });

  await page.goto("/sales");
  await expect(page.getByTestId("sales-screen")).toBeVisible();
  await expect(page.getByTestId("sales-sdr-policy-result")).toBeVisible();
  await expect(page.getByTestId("sales-sdr-policy-threshold")).toHaveText("77");
  await expect(page.getByTestId("sales-sdr-policy-channels")).toContainText("web_chat");
  await expect(page.getByTestId("sales-sdr-policy-required")).toContainText("budget");
  await expect(page.getByTestId("sales-sdr-policy-no-outbound")).toHaveText("yes");

  // The handovers panel renders the tenant's real read (rows or the honest empty state).
  await expect(page.getByTestId("sales-handovers")).toBeVisible();
  await expect(
    page.getByTestId("sales-handovers-table").or(page.getByTestId("sales-handovers-empty")),
  ).toBeVisible();

  // The pipeline lookup invokes pipeline.get by id and renders its real row.
  await page.getByLabel("Sales record action").selectOption("pipeline.get");
  await page.getByLabel("Sales record id").fill(pipeline.id);
  await page.getByTestId("sales-lookup-read").click();
  await expect(page.getByTestId("sales-lookup-detail")).toContainText(pipelineName);
  await expect(page.getByTestId("sales-lookup-detail")).toContainText("sales.m3");
});

test("[four-state][refusal] a refused sales read shows the server's sentence verbatim", async ({
  page,
}) => {
  await stubAction(page, "sdr.policy_get", 200, { output: POLICY_OUTPUT });
  await stubAction(page, "lead.handover_list", 404, {
    status: 404,
    detail: "such handover list",
  });
  await stubAction(page, "pipeline.get", 403, {
    status: 403,
    detail: "not permitted: pipeline read denied",
  });

  await page.goto("/sales");
  await expect(page.getByTestId("sales-handovers-error")).toContainText(
    "Refused · 404: such handover list",
  );

  await page.getByLabel("Sales record action").selectOption("pipeline.get");
  await page.getByLabel("Sales record id").fill("00000000-0000-0000-0000-000000000002");
  await page.getByTestId("sales-lookup-read").click();
  await expect(page.getByTestId("sales-lookup-refusal")).toContainText(
    "pipeline.get refused: 403: not permitted: pipeline read denied",
  );
});
