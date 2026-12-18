import { expect, test, type Page } from "./fixture";

import { invoke } from "./helpers";

// #2095 UI.5 — the four-state case. The reads the Procedures screen makes are action pages; the
// empty and error states are the server's own shapes (an empty page and a problem document),
// never a rendered fixture.
const PROCEDURE_READS = [
  "procedures.list",
  "processes.list",
  "capabilities.list",
  "approvals.list",
];

async function stubProcedureReads(page: Page, status: number, body: unknown) {
  for (const name of PROCEDURE_READS) {
    await page.route(`**/api/actions/${name}/invocations`, (route) =>
      route.fulfill({
        status,
        contentType: status === 200 ? "application/json" : "application/problem+json",
        body: JSON.stringify(body),
      }),
    );
  }
}

test("[four-state][empty] an empty tenant says so, never a fixture", async ({ page }) => {
  await stubProcedureReads(page, 200, { output: { items: [], next_cursor: null } });
  await page.goto("/procedures");
  await expect(page.getByRole("heading", { name: "Procedures" })).toBeVisible();
  await expect(page.getByText(/No procedure in this tenant yet/)).toBeVisible();
  await expect(page.locator("p.empty").first()).toBeVisible();
  await expect(page.locator(".problem")).toHaveCount(0);
});

test("[four-state][error] a failed procedures read is the error panel, with a retry", async ({
  page,
}) => {
  await stubProcedureReads(page, 500, { detail: "forced by the spec" });
  await page.goto("/procedures");
  const panel = page.locator("div.panel.problem[role=alert]");
  await expect(panel.getByRole("heading", { name: "That did not load" })).toBeVisible();
  await expect(panel).toContainText("forced by the spec");
  await expect(panel.getByRole("button", { name: "Try again" })).toBeVisible();
});

// T18-3 P1: the T16 intake and both publication gates. The screen reads the tenant's rows and
// writes only through the owning actions; a converted draft is not publishable until its source
// has been reviewed by a person (the server says so, and the screen repeats it verbatim).
//
// The fixture is the T16 BPMN document (`crates/actions/tests/fixtures/t16/process.bpmn`): the
// conversion is deterministic (no model call), so this spec does not depend on model output.
const BPMN = `<?xml version="1.0" encoding="UTF-8"?>
<bpmn:definitions xmlns:bpmn="http://www.omg.org/spec/BPMN/20100524/MODEL"
                  xmlns:xsi="http://www.w3.org/2001/XMLSchema-instance"
                  id="definitions-t18-fixture"
                  targetNamespace="http://example.invalid/t18">
  <bpmn:process id="process_receiving" name="Synthetic receiving process" isExecutable="false">
    <bpmn:startEvent id="start_receiving" name="Delivery arrives">
      <bpmn:outgoing>flow_1</bpmn:outgoing>
    </bpmn:startEvent>
    <bpmn:task id="task_verify" name="Verify the delivery">
      <bpmn:incoming>flow_1</bpmn:incoming>
      <bpmn:outgoing>flow_2</bpmn:outgoing>
    </bpmn:task>
    <bpmn:endEvent id="end_receiving" name="Delivery stored">
      <bpmn:incoming>flow_2</bpmn:incoming>
    </bpmn:endEvent>
    <bpmn:sequenceFlow id="flow_1" sourceRef="start_receiving" targetRef="task_verify"/>
    <bpmn:sequenceFlow id="flow_2" sourceRef="task_verify" targetRef="end_receiving"/>
  </bpmn:process>
</bpmn:definitions>`;

test("[four-state][refusal] an unreviewed source cannot publish", async ({ page, request }) => {
  const stamp = Date.now();
  const key = `e2e-proc-${stamp}`;
  const ingest = await invoke<{ procedure_id: string; process_id?: string | null }>(
    request,
    "procedures.ingest_process",
    {
      title: `E2E unreviewed source ${stamp}`,
      process_key: key,
      source_key: `source-${stamp}`,
      source: { kind: "bpmn", media_type: "application/xml", text: BPMN },
    },
  );
  expect(ingest.procedure_id).toBeTruthy();
  // The diagram's activities are human tasks: the SOP is the human contract and no process is
  // derived (#1639). The publish refusal below is the SOP judge's.
  expect(ingest.process_id ?? null).toBeNull();

  await page.goto("/procedures");
  await expect(page.getByRole("heading", { name: "Procedures" })).toBeVisible();

  // The workspace is the tenant's own read: the ingested judge is a draft row.
  const judge = page.getByTestId("procedures-table").locator("tr", { hasText: key });
  await expect(judge).toBeVisible();
  await expect(judge.getByText("draft", { exact: true })).toBeVisible();

  await judge.getByRole("button", { name: "Select" }).click();
  await expect(page.getByRole("button", { name: "Publish the judge" })).toBeVisible();
  await page.getByRole("button", { name: "Publish the judge" }).click();

  // The server's refusal names the unreviewed source; the screen shows it, not a success.
  const refusal = page.locator("p.notice[role='alert']");
  await expect(refusal).toContainText("Publish refused");
  await expect(refusal).toContainText(/human must review/i);

  // The judge stayed draft, and the read never turned into an error panel. The tab bar is a
  // tablist, so the tab's role is `tab`, not `button`.
  await page.getByRole("tab", { name: "Workspace" }).click();
  await expect(
    page.getByTestId("procedures-table").locator("tr", { hasText: key }).getByText("draft", { exact: true }),
  ).toBeVisible();
  await expect(page.locator(".problem")).toHaveCount(0);
});

test("[four-state][happy] a hand-authored judge publishes from the Publish tab", async ({
  page,
  request,
}) => {
  const stamp = Date.now();
  const key = `e2e-publish-${stamp}`;
  const created = await invoke<{ id: string }>(request, "procedures.create", {
    key,
    title: `E2E publishable judge ${stamp}`,
    acceptance_criteria: ["the result is non-empty"],
    inspection: { kind: "checker", rule: "non_empty" },
    outputs: ["result"],
  });
  await page.goto("/procedures");
  const judge = page.getByTestId("procedures-table").locator("tr", { hasText: key });
  await expect(judge).toBeVisible();
  await expect(judge.getByText("draft", { exact: true })).toBeVisible();

  await judge.getByRole("button", { name: "Select" }).click();
  await expect(page.getByRole("button", { name: "Publish the judge" })).toBeVisible();
  await page.getByRole("button", { name: "Publish the judge" }).click();

  const notice = page.locator("p.notice[role='alert']");
  await expect(notice).toContainText(
    "Published; the released version records its source and any gate.",
  );
  await page.getByRole("tab", { name: "Workspace" }).click();
  await expect(
    page
      .getByTestId("procedures-table")
      .locator("tr", { hasText: key })
      .getByText("published", { exact: true }),
  ).toBeVisible();
  const read = await invoke<{ status: string }>(request, "procedures.get", {
    procedure_id: created.id,
  });
  expect(read.status).toBe("published");
});

test("a PDDL step the parser rejects refuses and names the step", async ({ page, request }) => {
  const stamp = Date.now();
  // This key sorts past the first 200 seeded processes; the screen follows `next_cursor` to
  // every page, so the created row is reachable (the regression this test guards).
  const key = `e2e-pddl-${stamp}`;
  const created = await invoke<{ id: string; lock_version: number }>(request, "processes.create", {
    key,
    title: `E2E bad PDDL ${stamp}`,
  });
  await invoke(
    request,
    "processes.update",
    {
      process_id: created.id,
      steps: [
        {
          kind: "computed",
          actor: "system",
          action: "cards.comment",
          input_template: {},
          action_text: "this is not a PDDL action",
        },
      ],
    },
    created.lock_version,
  );

  await page.goto("/procedures");
  const process = page.getByTestId("procedures-processes").locator("tr", { hasText: key });
  await expect(process).toBeVisible();
  await process.getByRole("button", { name: "Select" }).click();

  await expect(page.getByTestId("procedures-steps")).toBeVisible();
  await page.getByRole("button", { name: "Validate the draft" }).click();
  const refusal = page.locator("div.callout.bad[role='alert']");
  await expect(refusal).toContainText("Validation refused");
  await expect(refusal).toContainText(/step 1/i);
  await expect(page.locator(".problem")).toHaveCount(0);
});

test("@verify=D1.procedure.1 [four-state][happy] the workspace and the capability catalogue read the tenant's rows", async ({
  page,
  request,
}) => {
  const stamp = Date.now();
  const key = `e2e-workspace-${stamp}`;
  await invoke(request, "procedures.create", {
    key,
    title: `E2E workspace ${stamp}`,
  });

  await page.goto("/procedures");
  await expect(page.getByTestId("procedures-table").locator("tr", { hasText: key })).toBeVisible();
  await expect(page.getByText("Capabilities", { exact: true })).toBeVisible();
  await expect(page.locator(".problem")).toHaveCount(0);
});
