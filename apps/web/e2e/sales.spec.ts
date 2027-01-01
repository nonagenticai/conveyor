import { execFileSync } from "node:child_process";

import { expect, test, type APIRequestContext, type Page } from "./fixture";

import { authFor, getJson, invoke } from "./helpers";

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

//
// Dismissing erases for good, and the suite can also be pointed at a deployed app (BASE_URL). So
// every step that writes here comes from `localHeld`, which refuses any target that is not proven
// to be the local test server, and which cleans up only what its own run sent.

type HeldRow = { id: string; source: string; message: string };
type HeldPage = { items: HeldRow[]; next_cursor?: string };
type Target = { baseURL?: string; pgUrl?: string; devToken?: string };
type Settings = { version: number; settings: Record<string, unknown> };

const LOOPBACK = ["127.0.0.1", "localhost", "[::1]"];

function localTarget(baseURL: string | undefined): Target {
  return {
    baseURL,
    pgUrl: process.env.E2E_PG_URL ?? "postgres://postgres:postgres@127.0.0.1:55432/conveyor_e2e",
    devToken: process.env.DEV_AUTH_TOKEN,
  };
}

/** Why `target` is not the local test server, or nothing when it is. What is unknown is refused. */
function notLocal(target: Target): string | undefined {
  const parse = (value?: string) => (value && URL.canParse(value) ? new URL(value) : undefined);
  const app = parse(target.baseURL);
  if (app?.protocol !== "http:" || !LOOPBACK.includes(app.hostname)) {
    return "the app is not on this machine";
  }
  const db = parse(target.pgUrl);
  // A query can name another host, so none is allowed.
  if (!db || !LOOPBACK.includes(db.hostname) || db.search || db.pathname !== "/conveyor_e2e") {
    return "the database is not the local test database";
  }
  if (!target.devToken?.startsWith("dev:")) return "the run does not use the dev login";
  return undefined;
}

/** What one run may do with held enquiries, on the local test server only. */
async function localHeld(request: APIRequestContext, target: Target, run: string) {
  const problem = notLocal(target);
  if (problem) throw new Error(`refused, this test erases enquiries: ${problem}`);
  // A local address can still lead elsewhere. Only a development server knows this login.
  const me = await request.get("/api/me", { headers: authFor() });
  const slug = me.ok() ? (await me.json()).active_tenant?.slug : undefined;
  if (slug !== "dev-a") {
    throw new Error("refused, this test erases enquiries: the server is not the seeded test server");
  }

  const all = async (): Promise<HeldRow[]> => {
    const rows: HeldRow[] = [];
    let cursor: string | undefined;
    do {
      const held: HeldPage = await invoke(request, "lead.held_list", { limit: 200, cursor });
      rows.push(...held.items);
      cursor = held.next_cursor;
    } while (cursor);
    return rows;
  };
  const own = async () => (await all()).filter((row) => row.source === run);
  const send = (address: string, message: string, meta: Record<string, string> = {}) =>
    invoke(request, "lead.capture", { address, source: run, name: "Reader", message, meta });

  return {
    own,
    send,
    /** Send from one address until `messages` are held: its first five become leads. */
    async hold(messages: string[], meta: Record<string, string> = {}): Promise<void> {
      const leads = Array.from({ length: 5 }, (_, n) => `${run} lead ${n + 1}`);
      for (const message of [...leads, ...messages]) await send(`${run}@example.com`, message, meta);
    },
    /** The screen decides whole pages, so nobody else's enquiry may be on them. */
    async expectOnlyOwn(): Promise<void> {
      expect((await all()).filter((row) => row.source !== run)).toEqual([]);
    },
    /** Dismiss what this run sent and nothing else. */
    async dismissOwn(): Promise<void> {
      const ids = (await own()).map((row) => row.id);
      while (ids.length > 0) {
        await invoke(request, "lead.held_decide", { ids: ids.splice(0, 50), decision: "dismiss" });
      }
    },
    /** Make one of this run's enquiries 61 days old; returns the day it is due to be deleted. */
    ageTo61Days(id: string): string {
      // The connection comes from the checked address alone, never from the shell's PG settings.
      const env = Object.fromEntries(Object.entries(process.env).filter(([key]) => !key.startsWith("PG")));
      return execFileSync(
        "psql",
        [
          target.pgUrl as string,
          "-q",
          "-v",
          "ON_ERROR_STOP=1",
          "-tAc",
          `UPDATE lead_held_enquiry SET created_at = now() - interval '61 days'
            WHERE status = 'held' AND id = '${id}' AND content->'meta'->>'source' = '${run}'
            RETURNING to_char((created_at + interval '2160 hours') AT TIME ZONE 'UTC', 'YYYY-MM-DD')`,
        ],
        { encoding: "utf8", env },
      ).trim();
    },
    /** Set the tenant's limit per source; returns the step that puts the old settings back. */
    async limitPerSource(limit: number): Promise<() => Promise<void>> {
      const old = await invoke<Settings>(request, "tenants.get", {});
      const save = async (settings: Record<string, unknown>) => {
        const { version } = await invoke<Settings>(request, "tenants.get", {});
        await invoke(request, "tenants.update_settings", { settings }, version);
      };
      await save({ ...old.settings, lead_intake: { per_source_daily: limit } });
      return () => save(old.settings);
    },
  };
}

/** What to undo after a test, also when it fails; the last one first. */
const undo: (() => Promise<void>)[] = [];

test.afterEach(async () => {
  while (undo.length > 0) await undo.pop()?.();
});

test("the held enquiry tests refuse every target but the local test server", async () => {
  const local: Target = {
    baseURL: "http://127.0.0.1:8930",
    pgUrl: "postgres://postgres:postgres@127.0.0.1:55432/conveyor_e2e",
    devToken: "dev:alice",
  };
  expect(notLocal(local)).toBeUndefined();
  const sent: string[] = [];
  const server = (status: number, slug: string) =>
    ({
      get: async (path: string) => {
        sent.push(path);
        return { ok: () => status === 200, json: async () => ({ active_tenant: { slug } }) };
      },
      post: async (path: string) => {
        sent.push(path);
        throw new Error("a write was sent");
      },
    }) as unknown as APIRequestContext;

  const wrong: Target[] = [
    {},
    { ...local, baseURL: undefined },
    { ...local, baseURL: "not an address" },
    { ...local, baseURL: "https://app.example" },
    { ...local, baseURL: "http://10.0.0.5:8930" },
    { ...local, baseURL: "http://127.0.0.1@app.example" },
    { ...local, baseURL: "http://127.0.0.1.app.example" },
    { ...local, pgUrl: undefined },
    { ...local, pgUrl: "postgres://u:p@db.example:5432/conveyor_e2e" },
    { ...local, pgUrl: "postgres://u:p@127.0.0.1,db.example/conveyor_e2e" },
    { ...local, pgUrl: "postgres://u:p@127.0.0.1:5432/conveyor_e2e?host=db.example" },
    { ...local, pgUrl: "postgres://u:p@127.0.0.1:5432/conveyor" },
    { ...local, devToken: undefined },
  ];
  for (const target of wrong) {
    await expect(localHeld(server(200, "dev-a"), target, "run"), JSON.stringify(target)).rejects.toThrow("refused");
  }
  expect(sent, "a refused target gets no request at all").toEqual([]);

  // A local address that leads to another server: one read, and no write.
  await expect(localHeld(server(401, "dev-a"), local, "run")).rejects.toThrow("refused");
  await expect(localHeld(server(200, "customer"), local, "run")).rejects.toThrow("refused");
  expect(sent).toEqual(["/api/me", "/api/me"]);
});

test("an enquiry over the limit of its source says so", async ({ page, request, baseURL }) => {
  const run = `source-${Date.now()}`;
  const held = await localHeld(request, localTarget(baseURL), run);
  undo.push(held.dismissOwn, await held.limitPerSource(1));
  await held.send(`${run}-1@example.com`, `${run} first`);
  await held.send(`${run}-2@example.com`, `${run} second`);

  await page.goto("/sales");
  const row = page.getByTestId("sales-held-table").locator("tbody tr").filter({ hasText: `${run} second` });
  await expect(row).toContainText("Many from this source");
  await expect(page.getByTestId("sales-held-limits")).toContainText("5 per address, 1 per source, 200 in total");
});

test("@verify=LEADLIM.11 held enquiries are paged, ordered and decided in bulk", async ({ page, request, baseURL }) => {
  const run = `held-${Date.now()}`;
  // One page holds 50.
  const messages = Array.from({ length: 53 }, (_, n) => `${run} message ${String(n + 1).padStart(2, "0")}`);
  const held = await localHeld(request, localTarget(baseURL), run);
  undo.push(held.dismissOwn);
  await held.hold(messages);
  await held.expectOnlyOwn();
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
  const [secondLast, last] = (await held.own()).slice(-2);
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

test("@verify=LEADRET.7 @verify=LEADRET.11 the Sales screen warns before held enquiries are deleted and shows their extra fields as text", async ({ page, request, baseURL }) => {
  const run = `aged-${Date.now()}`;
  const held = await localHeld(request, localTarget(baseURL), run);
  undo.push(held.dismissOwn);
  await held.hold([`${run} old`, `${run} new`], {
    company: "Reader Ltd",
    phone: "<b>+31 20 000 0000</b>",
  });
  await held.expectOnlyOwn();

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
  const [oldest] = await held.own();
  expect(oldest.message).toBe(`${run} old`);
  const firstDay = held.ageTo61Days(oldest.id);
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

  await held.dismissOwn();
  await page.reload();
  await expect(page.getByTestId("sales-held-empty")).toBeVisible();
  await expect(notice).toHaveCount(0);
});
