import { execFileSync } from "node:child_process";

import { expect, test, type APIRequestContext, type Page } from "./fixture";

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

// ── enquiries held for review ─────────────────────────────────────────────────────────────
//
// The server, its database and its worker are real here: an enquiry is held because the address
// wrote more often than the default limit of 5 in 24 hours, and the screen's own requests page,
// order and decide. Only the age of an enquiry is set in the database, because nobody can wait 60
// days. The suite's server runs with CONVEYOR_LEAD_RETENTION_APPLY=1 (`.github/workflows/web.yml`).

const PG_URL =
  process.env.E2E_PG_URL ?? "postgres://postgres:postgres@127.0.0.1:55432/conveyor_e2e";

type Held = { items: { id: string; message: string }[]; held_total: number; next_cursor?: string };

/** Dismiss what an earlier test or run left in the list, so the counts are this test's own. */
async function clearHeld(request: APIRequestContext): Promise<void> {
  for (;;) {
    const held = await invoke<Held>(request, "lead.held_list", { limit: 50 });
    if (held.items.length === 0) return;
    await invoke(request, "lead.held_decide", {
      ids: held.items.map((row) => row.id),
      decision: "dismiss",
    });
  }
}

/** Send enquiries from one address until `messages` are held: its first five become leads. */
async function holdEnquiries(
  request: APIRequestContext,
  run: string,
  messages: string[],
  meta: Record<string, string> = {},
): Promise<void> {
  const leads = Array.from({ length: 5 }, (_, n) => `${run} lead ${n + 1}`);
  for (const message of [...leads, ...messages]) {
    await invoke(request, "lead.capture", {
      address: `${run}@example.com`,
      source: run,
      name: "Reader",
      message,
      meta,
    });
  }
}

test("@verify=LEADLIM.11 held enquiries are paged, ordered and decided in bulk", async ({ page, request }) => {
  const run = `held-${Date.now()}`;
  // One page holds 50.
  const messages = Array.from({ length: 53 }, (_, n) => `${run} message ${String(n + 1).padStart(2, "0")}`);
  await clearHeld(request);
  await holdEnquiries(request, run, messages);
  const decisions: { ids: string[]; decision: string }[] = [];
  page.on("request", (sent) => {
    if (sent.url().endsWith("/api/actions/lead.held_decide/invocations")) {
      decisions.push(sent.postDataJSON().input);
    }
  });

  await page.goto("/sales");
  const rows = page.getByTestId("sales-held-table").locator("tbody tr");
  const total = page.getByTestId("sales-held-total");
  const shown = async () => (await rows.allInnerTexts()).map((text) => text.match(/held-\d+ message \d+/)?.[0]);
  await expect(total).toHaveText(/^53 waiting\./);
  await expect(rows).toHaveCount(50);
  await expect(rows.first()).toContainText("Many from this address");
  const limitsNote = page.getByTestId("sales-held-limits");
  await expect(limitsNote).toContainText("5 per address, 100 per source, 200 in total");
  await expect(limitsNote).toContainText("The default numbers are estimates");
  await expect(page.getByTestId("sales-held-release")).toBeDisabled();

  // The longest waiting first, and the rest on the next page: every enquiry is reachable.
  const firstPage = await shown();
  await page.getByTestId("sales-held-next").click();
  await expect(rows).toHaveCount(3);
  await expect(page.getByTestId("sales-held-next")).toBeDisabled();
  expect([...firstPage, ...(await shown())]).toEqual(messages);

  // The latest first when the order is reversed, from the first page again.
  await page.getByTestId("sales-held-order").selectOption("newest");
  await expect(rows).toHaveCount(50);
  await expect(page.getByTestId("sales-held-order")).toHaveValue("newest");
  expect(await shown()).toEqual([...messages].reverse().slice(0, 50));

  // One decision releases the two that are selected, and only those.
  const before = await invoke<Held>(request, "lead.held_list", { limit: 200 });
  const [secondLast, last] = before.items.slice(-2);
  await page.getByTestId("sales-held-select").nth(0).check();
  await page.getByTestId("sales-held-select").nth(1).check();
  await expect(page.getByTestId("sales-held-release")).toHaveText("Release 2 selected");
  await page.getByTestId("sales-held-release").click();
  await expect(total).toHaveText(/^51 waiting\./);
  expect(decisions).toHaveLength(1);
  expect(decisions[0].decision).toBe("release");
  expect([...decisions[0].ids].sort()).toEqual([secondLast.id, last.id].sort());
  const released = await invoke<{ items: { status: string; already_decided: boolean }[] }>(
    request,
    "lead.held_decide",
    { ids: decisions[0].ids, decision: "dismiss" },
  );
  expect(released.items.map((row) => [row.status, row.already_decided])).toEqual([
    ["released", true],
    ["released", true],
  ]);

  // Dismissing erases, so declining the question sends nothing.
  await page.getByTestId("sales-held-select-all").check();
  await expect(page.getByTestId("sales-held-dismiss")).toHaveText("Dismiss 50 selected");
  page.once("dialog", (dialog) => dialog.dismiss());
  await page.getByTestId("sales-held-dismiss").click();
  expect(decisions).toHaveLength(1);
  await expect(total).toHaveText(/^51 waiting\./);

  // One decision dismisses the whole page; the one enquiry outside the selection still waits.
  page.once("dialog", (dialog) => dialog.accept());
  await page.getByTestId("sales-held-dismiss").click();
  await expect(total).toHaveText(/^1 waiting\./);
  await expect(rows).toHaveCount(1);
  await expect(rows.first()).toContainText(messages[0]);
  expect(decisions).toHaveLength(2);
  expect(decisions[1].decision).toBe("dismiss");
  expect(new Set(decisions[1].ids).size).toBe(50);

  await page.getByTestId("sales-held-select").first().check();
  page.once("dialog", (dialog) => dialog.accept());
  await page.getByTestId("sales-held-dismiss").click();
  await expect(page.getByTestId("sales-held-empty")).toContainText("No enquiry is waiting for review.");
});

test("@verify=LEADRET.7 @verify=LEADRET.11 the Sales screen warns before held enquiries are deleted and shows their extra fields as text", async ({ page, request }) => {
  const run = `aged-${Date.now()}`;
  await clearHeld(request);
  await holdEnquiries(request, run, [`${run} old`, `${run} new`], {
    company: "Reader Ltd",
    phone: "<b>+31 20 000 0000</b>",
  });

  // Nobody has waited 60 days yet, so there is no notice.
  await page.goto("/sales");
  const table = page.getByTestId("sales-held-table");
  const notice = page.getByTestId("sales-held-expiry");
  await expect(table).toContainText(`${run} old`);
  await expect(notice).toHaveCount(0);

  // LEADRET.11: the website's extra fields are readable, as text and never as markup.
  const fields = ["company: Reader Ltd", "phone: <b>+31 20 000 0000</b>"];
  await expect(page.getByTestId("sales-held-detail")).toHaveText([...fields, ...fields]);
  await expect(page.getByTestId("sales-held-detail").locator("b")).toHaveCount(0);
  // The reference a sender may quote.
  await expect(page.getByTestId("sales-held-reference").first()).toHaveText(/^Reference: [0-9a-f-]{36}$/);

  // LEADRET.7: one of the two has waited 61 days. The server counts it and dates its deletion.
  const firstDay = execFileSync(
    "psql",
    [
      PG_URL,
      "-q",
      "-v",
      "ON_ERROR_STOP=1",
      "-tAc",
      `UPDATE lead_held_enquiry SET created_at = now() - interval '61 days'
        WHERE status = 'held' AND content->>'message' = '${run} old'
        RETURNING to_char((created_at + interval '2160 hours') AT TIME ZONE 'UTC', 'YYYY-MM-DD')`,
    ],
    { encoding: "utf8" },
  ).trim();
  expect(firstDay).toMatch(/^\d{4}-\d{2}-\d{2}$/);
  await page.reload();
  await expect(notice).toContainText("1 of these have waited 60 days or longer and will be deleted automatically");
  await expect(notice).toContainText(`the first on ${firstDay} (UTC)`);

  // With automatic deletion switched off, the default, the server leaves the date out (LEADRET.6)
  // and nothing is deleted. The screen must then not announce a deletion.
  await page.route("**/api/actions/lead.held_list/invocations", async (route) => {
    const response = await route.fetch();
    const body = await response.json();
    delete body.output.expires_from;
    await route.fulfill({ response, json: body });
  });
  await page.reload();
  await expect(notice).toHaveText("1 of these have waited 60 days or longer. Nothing is deleted automatically.");
  await page.unroute("**/api/actions/lead.held_list/invocations");

  await clearHeld(request);
  await page.reload();
  await expect(page.getByTestId("sales-held-empty")).toBeVisible();
  await expect(notice).toHaveCount(0);
});
