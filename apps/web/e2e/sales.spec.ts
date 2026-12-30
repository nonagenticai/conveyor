import { expect, test, type Page } from "./fixture";

import { getJson, invoke } from "./helpers";

// Merqi Wave E C3 — the Sales pipeline & SDR destination at `/sales`. Every panel reads a served
// registry action (`sdr.policy_get`, `lead.handover_list`, the ICP profile reads
// `strategy.icp_list` / `strategy.icp_get` with a cross-link to the strategy room, the record
// lookups `pipeline.get`, `company.get`, `contact.get`, `contact.links`, `opportunity.get`,
// `deal.get`, and the list pickers `pipeline.list`, `company.list`, `contact.list`,
// `opportunity.list`, `deal.list`); the screen renders no fixture row. The four-state cases stub
// the action reads (never the DOM) and the happy path drives the real actions.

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

const ICP_PROFILE_ID = "00000000-0000-0000-0000-0000000000a1";

const ICP_PROFILE = {
  id: ICP_PROFILE_ID,
  strategy_set_id: "00000000-0000-0000-0000-0000000000b1",
  name: "Operator teams",
  summary: "Operations leaders running governed delivery",
  firmographics: { size: "mid-market" },
  criteria: { budget: "stored" },
  source: {
    document_id: "00000000-0000-0000-0000-0000000000c1",
    title: "ICP source document",
    content_hash: "abc",
    published_at: "2026-12-22T00:00:00Z",
  },
  source_ref: "section 2",
  claim_ids: [],
  version: 1,
  created_at: "2026-12-22T00:00:00Z",
  updated_at: "2026-12-22T00:00:00Z",
};

const ICP_DETAIL = {
  ...ICP_PROFILE,
  claims: [],
  personas: [
    {
      id: "00000000-0000-0000-0000-0000000000d1",
      icp_profile_id: ICP_PROFILE_ID,
      name: "Buyer",
      role_title: "Head of Operations",
      needs: ["governed delivery"],
      pains: ["spreadsheet tracking"],
      triggers: ["audit"],
      source: ICP_PROFILE.source,
      source_ref: null,
      version: 1,
      created_at: "2026-12-22T00:00:00Z",
      updated_at: "2026-12-22T00:00:00Z",
    },
  ],
  segments: [
    {
      id: "00000000-0000-0000-0000-0000000000e1",
      icp_profile_id: ICP_PROFILE_ID,
      name: "Mid-market",
      description: "Established operators",
      criteria: { employees: 500 },
      source: ICP_PROFILE.source,
      source_ref: null,
      version: 1,
      created_at: "2026-12-22T00:00:00Z",
      updated_at: "2026-12-22T00:00:00Z",
    },
  ],
};

test("[four-state][empty] an empty sales surface says so, never a fixture", async ({ page }) => {
  await stubAction(page, "sdr.policy_get", 404, {
    status: 404,
    title: "Not Found",
    code: "not_found",
    detail: "no such policy in this tenant",
  });
  await stubAction(page, "lead.handover_list", 200, { output: { items: [] } });
  await stubAction(page, "strategy.icp_list", 200, { output: { items: [] } });

  await page.goto("/sales");
  await expect(page.getByTestId("sales-screen")).toBeVisible();
  await expect(page.getByRole("heading", { name: "Sales pipeline & SDR" })).toBeVisible();

  await expect(page.getByTestId("sales-sdr-policy-empty")).toContainText(
    "No SDR policy row was returned for this tenant.",
  );
  await expect(page.getByTestId("sales-icp-profiles-empty")).toContainText(
    "No ICP profile exists in this tenant.",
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
  await stubAction(page, "strategy.icp_list", 500, { detail: "forced icp by the spec" });
  await stubAction(page, "pipeline.get", 500, { detail: "forced lookup by the spec" });

  await page.goto("/sales");
  const policy = page.getByTestId("sales-sdr-policy");
  await expect(policy.locator("div.panel.problem[role=alert]")).toBeVisible();
  await expect(policy.getByRole("heading", { name: "That did not load" })).toBeVisible();
  await expect(policy).toContainText("forced by the spec");
  await expect(policy.getByRole("button", { name: "Try again" })).toBeVisible();

  const profiles = page.getByTestId("sales-icp-profiles");
  await expect(profiles.locator("div.panel.problem[role=alert]")).toBeVisible();
  await expect(profiles).toContainText("forced icp by the spec");
  await expect(profiles.getByRole("button", { name: "Try again" })).toBeVisible();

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

  // The ICP profiles panel renders the tenant's real read (rows or the honest empty state).
  await expect(page.getByTestId("sales-icp-profiles")).toBeVisible();
  await expect(
    page.getByTestId("sales-icp-profiles-table").or(page.getByTestId("sales-icp-profiles-empty")),
  ).toBeVisible();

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

test("[four-state][happy] the sales screen lists ICP profiles, reads personas and segments and cross-links the strategy room", async ({
  page,
}) => {
  await stubAction(page, "sdr.policy_get", 200, { output: POLICY_OUTPUT });
  await stubAction(page, "lead.handover_list", 200, { output: { items: [] } });
  await stubAction(page, "strategy.icp_list", 200, { output: { items: [ICP_PROFILE] } });
  await stubAction(page, "strategy.icp_get", 200, { output: ICP_DETAIL });

  await page.goto("/sales");
  await expect(page.getByTestId("sales-icp-profiles-table")).toContainText("Operator teams");
  await expect(
    page.getByRole("link", { name: /Open the strategy room/ }).first(),
  ).toHaveAttribute("href", "/strategy/business-model-canvas");
  await page.getByTestId("sales-icp-open").click();
  await expect(page.getByTestId("sales-icp-detail")).toContainText("Operator teams");
  await expect(page.getByTestId("sales-icp-personas")).toContainText("Buyer");
  await expect(page.getByTestId("sales-icp-segments")).toContainText("Mid-market");
});

test("[four-state][refusal] a refused sales read shows the server's sentence verbatim", async ({
  page,
}) => {
  await stubAction(page, "sdr.policy_get", 200, { output: POLICY_OUTPUT });
  await stubAction(page, "lead.handover_list", 403, {
    status: 403,
    type: "action-forbidden",
    detail: 'the caller\'s role does not hold the scopes "lead.handover_list" declares',
  });
  await stubAction(page, "strategy.icp_list", 403, {
    status: 403,
    type: "action-forbidden",
    detail: 'the caller\'s role does not hold the scopes "strategy.icp_list" declares',
  });
  await stubAction(page, "strategy.icp_get", 404, {
    status: 404,
    type: "not_found",
    detail: "no such ICP profile in this tenant",
  });
  await stubAction(page, "pipeline.get", 403, {
    status: 403,
    type: "action-forbidden",
    detail: 'the caller\'s role does not hold the scopes "pipeline.get" declares',
  });

  await page.goto("/sales");
  await expect(page.getByTestId("sales-handovers-error")).toContainText(
    'Refused · 403: ' + 'the caller\'s role does not hold the scopes "lead.handover_list" declares' + ' [action-forbidden]',
  );
  await expect(page.getByTestId("sales-icp-profiles-error")).toContainText(
    'Refused · 403: ' + 'the caller\'s role does not hold the scopes "strategy.icp_list" declares' + ' [action-forbidden]',
  );

  await page.getByLabel("Sales record action").selectOption("pipeline.get");
  await page.getByLabel("Sales record id").fill("00000000-0000-0000-0000-000000000002");
  await page.getByTestId("sales-lookup-read").click();
  await expect(page.getByTestId("sales-lookup-refusal")).toContainText(
    'pipeline.get refused: 403: ' + 'the caller\'s role does not hold the scopes "pipeline.get" declares' + ' [action-forbidden]',
  );
});

test("[four-state][refusal] a refused ICP profile read shows the server's sentence verbatim", async ({
  page,
}) => {
  await stubAction(page, "sdr.policy_get", 200, { output: POLICY_OUTPUT });
  await stubAction(page, "lead.handover_list", 200, { output: { items: [] } });
  await stubAction(page, "strategy.icp_list", 200, { output: { items: [ICP_PROFILE] } });
  await stubAction(page, "strategy.icp_get", 404, {
    status: 404,
    type: "not_found",
    detail: "no such ICP profile in this tenant",
  });

  await page.goto("/sales");
  await page.getByTestId("sales-icp-open").click();
  await expect(page.getByTestId("sales-icp-detail-refusal")).toContainText(
    "strategy.icp_get refused: 404: no such ICP profile in this tenant",
  );
});

test("[four-state][happy] the sales record picker lists through the list reads and opens a row with its get read", async ({
  page,
}) => {
  await stubAction(page, "sdr.policy_get", 200, { output: POLICY_OUTPUT });
  await stubAction(page, "lead.handover_list", 200, { output: { items: [] } });
  await stubAction(page, "strategy.icp_list", 200, { output: { items: [] } });
  await stubAction(page, "pipeline.list", 200, {
    output: {
      items: [
        {
          id: "00000000-0000-0000-0000-0000000000a2",
          name: "Listed Pipeline",
          board_id: "00000000-0000-0000-0000-0000000000b2",
          procedure_key: "sales.m3",
          stages: ["demo", "pricing", "proposal", "contract", "onboarding"],
          procedure: [],
          status: "active",
          version: 1,
          created_at: "2026-12-22T00:00:00Z",
          updated_at: "2026-12-22T00:00:00Z",
        },
      ],
    },
  });
  await stubAction(page, "pipeline.get", 200, {
    output: {
      id: "00000000-0000-0000-0000-0000000000a2",
      name: "Listed Pipeline",
      board_id: "00000000-0000-0000-0000-0000000000b2",
      procedure_key: "sales.m3",
      stages: ["demo", "pricing", "proposal", "contract", "onboarding"],
      procedure: [],
      status: "active",
      version: 1,
      created_at: "2026-12-22T00:00:00Z",
      updated_at: "2026-12-22T00:00:00Z",
    },
  });

  await page.goto("/sales");
  await page.getByLabel("Sales record action").selectOption("pipeline.list");
  await page.getByTestId("sales-lookup-read").click();
  await expect(page.getByTestId("sales-list-table")).toContainText("Listed Pipeline");
  await page.getByTestId("sales-list-open").click();
  await expect(page.getByTestId("sales-lookup-detail")).toContainText("Listed Pipeline");
});

test("@verify=LEADLIM.11 held enquiries are paged, ordered and decided in bulk", async ({ page }) => {
  const enquiry = (n: number) => ({
    id: `00000000-0000-0000-0000-${String(n).padStart(12, "0")}`,
    address: `reader-${n}@example.com`,
    source: "merqi-site",
    name: `Reader ${n}`,
    message: `Message ${n}`,
    reason: "source_limit",
    created_at: "2026-12-30T09:00:00Z",
  });
  const limits = { per_address_daily: 5, per_source_daily: 100, per_tenant_daily: 200 };
  let waiting = [1, 2, 3].map(enquiry);
  const decisions: { ids: string[]; decision: string }[] = [];
  await stubAction(page, "sdr.policy_get", 200, { output: POLICY_OUTPUT });
  await stubAction(page, "lead.handover_list", 200, { output: { items: [] } });
  await stubAction(page, "strategy.icp_list", 200, { output: { items: [] } });
  // The stub serves two rows a page and honours the cursor and the order the screen sends.
  await page.route("**/api/actions/lead.held_list/invocations", (route) => {
    const input = route.request().postDataJSON().input;
    const all = input.order === "newest" ? [...waiting].reverse() : waiting;
    const from = input.cursor ? all.findIndex((row) => row.id === input.cursor) + 1 : 0;
    const items = all.slice(from, from + 2);
    const more = from + 2 < all.length;
    return route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({
        output: {
          items,
          ...(more ? { next_cursor: items[1].id } : {}),
          held_total: waiting.length,
          held_ceiling: 2500,
          limits,
        },
      }),
    });
  });
  await page.route("**/api/actions/lead.held_decide/invocations", (route) => {
    const input = route.request().postDataJSON().input;
    decisions.push(input);
    waiting = waiting.filter((row) => !input.ids.includes(row.id));
    const items = input.ids.map((id: string) => ({
      id,
      status: input.decision === "release" ? "released" : "dismissed",
      already_decided: false,
    }));
    return route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({ output: { items } }),
    });
  });

  await page.goto("/sales");
  const table = page.getByTestId("sales-held-table");
  await expect(table).toContainText("Message 1");
  await expect(table).toContainText("Many from this source");
  await expect(page.getByTestId("sales-held-total")).toContainText("3 waiting");
  const limitsNote = page.getByTestId("sales-held-limits");
  await expect(limitsNote).toContainText("5 per address, 100 per source, 200 in total");
  await expect(limitsNote).toContainText("The default numbers are estimates");
  await expect(page.getByTestId("sales-held-release")).toBeDisabled();

  // The third enquiry is reachable on the next page, and first when the order is reversed.
  await page.getByTestId("sales-held-next").click();
  await expect(table).toContainText("Message 3");
  await expect(page.getByTestId("sales-held-next")).toBeDisabled();
  await page.getByTestId("sales-held-order").selectOption("newest");
  await expect(table.locator("tbody tr").first()).toContainText("Message 3");
  await expect(page.getByTestId("sales-held-order")).toHaveValue("newest");

  await page.getByTestId("sales-held-select").first().check();
  await page.getByTestId("sales-held-release").click();
  await expect(page.getByTestId("sales-held-total")).toContainText("2 waiting");
  expect(decisions).toEqual([{ ids: [enquiry(3).id], decision: "release" }]);

  // Dismissing erases, so declining the question sends nothing.
  await page.getByTestId("sales-held-select-all").check();
  await expect(page.getByTestId("sales-held-dismiss")).toHaveText("Dismiss 2 selected");
  page.once("dialog", (dialog) => dialog.dismiss());
  await page.getByTestId("sales-held-dismiss").click();
  expect(decisions).toHaveLength(1);
  page.once("dialog", (dialog) => dialog.accept());
  await page.getByTestId("sales-held-dismiss").click();
  await expect(page.getByTestId("sales-held-empty")).toContainText(
    "No enquiry is waiting for review.",
  );
  expect(decisions[1]).toEqual({
    ids: [enquiry(1).id, enquiry(2).id],
    decision: "dismiss",
  });
});

test("@verify=LEADRET.7 @verify=LEADRET.11 the Sales screen warns before held enquiries are deleted and shows their extra fields as text", async ({ page }) => {
  let expiring = 2;
  await stubAction(page, "sdr.policy_get", 200, { output: POLICY_OUTPUT });
  await stubAction(page, "lead.handover_list", 200, { output: { items: [] } });
  await stubAction(page, "strategy.icp_list", 200, { output: { items: [] } });
  await page.route("**/api/actions/lead.held_list/invocations", (route) =>
    route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({
        output: {
          items: [
            {
              id: "00000000-0000-0000-0000-000000000001",
              address: "reader@example.com",
              source: "merqi-site",
              name: "Reader",
              message: "Still waiting",
              reference: "00000000-0000-5000-8000-0000000000aa",
              details: { company: "Reader Ltd", phone: "<b>+31 20 000 0000</b>" },
              reason: "source_limit",
              created_at: "2026-10-01T09:00:00Z",
            },
          ],
          held_total: 3,
          held_ceiling: 2500,
          limits: { per_address_daily: 5, per_source_daily: 100, per_tenant_daily: 200 },
          expiring_total: expiring,
          ...(expiring > 0 ? { expires_from: "2026-12-30T09:00:00Z" } : {}),
        },
      }),
    }),
  );

  await page.goto("/sales");
  const notice = page.getByTestId("sales-held-expiry");
  await expect(notice).toContainText("2 of these have waited 60 days or longer");
  await expect(notice).toContainText("the first on 2026-12-30");

  // LEADRET.11: the website's extra fields are readable, as text and never as markup.
  const details = page.getByTestId("sales-held-detail");
  await expect(details).toHaveText(["company: Reader Ltd", "phone: <b>+31 20 000 0000</b>"]);
  // The reference a sender may quote.
  await expect(page.getByTestId("sales-held-reference")).toHaveText("Reference: 00000000-0000-5000-8000-0000000000aa");

  expiring = 0;
  await page.reload();
  await expect(page.getByTestId("sales-held-table")).toContainText("Still waiting");
  await expect(notice).toHaveCount(0);
});
