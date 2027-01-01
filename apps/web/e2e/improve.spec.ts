import { execFileSync } from "node:child_process";
import { createHash } from "node:crypto";

import { expect, test, type APIRequestContext, type Page } from "./fixture";

import { authFor, isDevAuth } from "./helpers";

/** The e2e database the local harness and CI publish; the instrument fixture's psql seam. */
const PG_URL =
  process.env.E2E_PG_URL ?? "postgres://postgres:postgres@127.0.0.1:55432/conveyor_e2e";

// T18-4 (#565) P3.2 — Improve. A kata opens only with a named instrument and a success
// threshold; without them the server refuses `422 kata_not_measurable` and the queue says why.
//
// conveyor#975: a kata opens only in tenant `kata` (the row and every Get live there), and the
// open form names the tenant it coaches. The dev seed's `fr-test` is the admin of `kata` (and
// `execution`), so it acts there; `execution` is the target tenant the form names. The
// unmeasurable refusal fires before any binding or instrument read, so the binding id below
// need not exist — the assertion is still the kata's own sentence, not a missing parent.

let sequence = 0;
function unique(prefix: string): string {
  sequence += 1;
  return `${prefix} ${Date.now()}-${sequence}`;
}

/** The caller's memberships as the dev API states them: the tenants the test may name. */
async function memberships(
  request: APIRequestContext,
): Promise<{ slug: string; tenant_id: string }[]> {
  const me = await request.get("/api/me", { headers: authFor("fr-test") });
  expect(me.ok(), `GET /api/me as dev:fr-test: ${me.status()}`).toBeTruthy();
  const document = (await me.json()) as {
    memberships: { slug: string; tenant_id: string }[];
  };
  return document.memberships;
}

/** Swap the dev cookie: the file's storageState is alice, who holds no kata membership. */
async function asFrTest(page: Page): Promise<void> {
  const host = new URL(process.env.BASE_URL ?? "http://127.0.0.1:8931").hostname;
  await page.context().addCookies([
    { name: "conveyor_dev", value: "fr-test", domain: host, path: "/" },
  ]);
}

/** Invoke an action in a named tenant as a named dev principal (the console's own header). */
async function invokeTenant<T>(
  request: APIRequestContext,
  tenantId: string,
  login: string,
  name: string,
  input: unknown,
): Promise<T> {
  const response = await request.post(`/api/actions/${name}/invocations`, {
    headers: { ...authFor(login), "x-active-tenant": tenantId },
    data: { input },
  });
  if (!response.ok()) {
    throw new Error(
      `${name} (tenant ${tenantId}, ${login}): ${response.status()} ${await response.text()}`,
    );
  }
  const document = (await response.json()) as { output: T };
  return document.output;
}

type PendingGate = { id: string; gate: string; kind?: string; status: string };

async function pendingGatesTenant(
  request: APIRequestContext,
  tenantId: string,
  login: string,
): Promise<PendingGate[]> {
  const page = await invokeTenant<{ items: PendingGate[] }>(
    request,
    tenantId,
    login,
    "approvals.list",
    { status: "pending", limit: 50 },
  );
  return page.items;
}

async function newGateTenant(
  request: APIRequestContext,
  tenantId: string,
  login: string,
  before: Set<string>,
  gate: string,
  kind: string,
): Promise<PendingGate> {
  const opened = (await pendingGatesTenant(request, tenantId, login)).find(
    (row) => !before.has(row.id) && row.gate === gate && row.kind === kind,
  );
  if (!opened) {
    throw new Error(`no new ${kind} gate on ${gate} is pending in tenant ${tenantId}`);
  }
  return opened;
}

async function decideAsReviewerTenant(
  request: APIRequestContext,
  tenantId: string,
  approvalId: string,
): Promise<void> {
  await invokeTenant(request, tenantId, "kata-reviewer", "approvals.decide", {
    approval_id: approvalId,
    decision: "approve",
  });
}

/** A real ACTIVE internal_agent binding in the kata tenant (execution.spec's chain). */
async function activeBinding(request: APIRequestContext, tenantId: string): Promise<string> {
  const login = "fr-test";
  const industry = await invokeTenant<{ id: string }>(
    request,
    tenantId,
    login,
    "industries.create",
    {
      key: `e2e_improve_industry_${Date.now()}`.slice(0, 40),
      name: unique("e2e improve industry"),
    },
  );
  const department = await invokeTenant<{ id: string }>(
    request,
    tenantId,
    login,
    "departments.create",
    {
      name: unique("e2e improve department"),
      industry_id: industry.id,
      ordinal: 1,
      is_primary: true,
    },
  );
  const job = await invokeTenant<{ id: string; version?: number }>(
    request,
    tenantId,
    login,
    "job_catalogue.create",
    {
      job_key: `e2e_improve_job_${Date.now()}`.slice(0, 60),
      industry_id: industry.id,
      family: "engineering",
      title: unique("e2e improve position"),
      definition: {
        charter: "The e2e improve fixture position.",
        grants: [{ op: "coding.jobs_get", max_side_effect: "read" }],
      },
      departments: [{ department_id: department.id, ordinal: 1, is_primary: true }],
    },
  );
  const beforeActivation = new Set(
    (await pendingGatesTenant(request, tenantId, login)).map((gate) => gate.id),
  );
  await invokeTenant(request, tenantId, login, "job_catalogue.update", {
    id: job.id,
    version: job.version ?? 1,
    status: "active",
  });
  const activation = await newGateTenant(
    request,
    tenantId,
    login,
    beforeActivation,
    "job_catalogue.update",
    "job_activation",
  );
  await decideAsReviewerTenant(request, tenantId, activation.id);
  const release = await invokeTenant<{ id: string; release_hash: string }>(
    request,
    tenantId,
    login,
    "job_releases.publish",
    { job_id: job.id },
  );
  const capabilities = await invokeTenant<{ items: { id: string; status: string }[] }>(
    request,
    tenantId,
    login,
    "capabilities.list",
    { limit: 50 },
  );
  const capability =
    capabilities.items.find((row) => row.status === "active") ?? capabilities.items[0];
  expect(capability, "the seeded catalogue gives the kata tenant a capability").toBeTruthy();
  const agent = await invokeTenant<{ id: string }>(
    request,
    tenantId,
    login,
    "capability_agents.create",
    {
      capability_id: capability!.id,
      key: `e2e-improve-agent-${Date.now()}`.slice(0, 60),
      status: "active",
      model_ref: "stub-model",
      prompt_ref: "agent@1",
    },
  );
  const beforeBinding = new Set(
    (await pendingGatesTenant(request, tenantId, login)).map((gate) => gate.id),
  );
  const binding = await invokeTenant<{ id: string }>(
    request,
    tenantId,
    login,
    "job_bindings.create",
    {
      job_id: job.id,
      release_id: release.id,
      executor_kind: "internal_agent",
      capability_agent_id: agent.id,
      meta: { limits: { cost_budget_usd: 1 } },
    },
  );
  const gate = await newGateTenant(
    request,
    tenantId,
    login,
    beforeBinding,
    "job_bindings.create",
    "job_binding",
  );
  await decideAsReviewerTenant(request, tenantId, gate.id);
  return binding.id;
}

/** One statement against the e2e database, as `psql` prints its single row. */
function psql(sql: string): string {
  return execFileSync("psql", [PG_URL, "-v", "ON_ERROR_STOP=1", "-qtAc", sql], {
    encoding: "utf8",
  }).trim();
}

/** JSON with sorted keys and no spaces: the form the domain's `canonical_json` hashes. */
function canonicalJson(value: unknown): string {
  if (Array.isArray(value)) return `[${value.map(canonicalJson).join(",")}]`;
  if (value !== null && typeof value === "object") {
    const fields = Object.entries(value).sort(([a], [b]) => (a < b ? -1 : 1));
    return `{${fields.map(([key, item]) => `${JSON.stringify(key)}:${canonicalJson(item)}`).join(",")}}`;
  }
  return JSON.stringify(value);
}

/** The digest of a version's content (`instrument_digest` in the domain), which a worker records
 * on every result. */
function versionDigest(versionId: string): string {
  const material = psql(`
SELECT json_build_object(
  'prices', v.prices,
  'harness_paths', to_json(v.harness_paths),
  'cases', (SELECT json_agg(json_build_object(
      'ordinal', ordinal, 'input', input, 'tags', tags, 'expected', expected,
      'attachments', attachments, 'source', source, 'gold_provenance', gold_provenance,
      'gold_model', gold_model, 'meta', meta) ORDER BY ordinal)
    FROM eval_case WHERE version_id = v.id),
  'metrics', (SELECT json_agg(json_build_object(
      'key', key, 'role', role, 'kind', kind, 'better', better, 'label', label, 'unit', unit,
      'grader_kind', grader_kind, 'grader', grader, 'rubric', rubric, 'ordinal', ordinal)
      ORDER BY ordinal)
    FROM eval_metric WHERE version_id = v.id))
FROM eval_version v WHERE v.id = '${versionId}'`);
  return createHash("sha256").update(canonicalJson(JSON.parse(material))).digest("hex");
}

/** A locked eval instrument in the kata tenant with its baseline run. */
function seedEvalInstrument(): {
  versionId: string;
  baselineRunId: string;
} {
  const stamp = Date.now();
  const sql = `
WITH tenant AS (SELECT id FROM tenant WHERE slug = 'kata'),
ev AS (
  INSERT INTO eval (tenant_id, name, subject_kind, entry_action)
  SELECT id, 'e2e kata instrument ${stamp}', 'process', 'eval_runs.start' FROM tenant
  RETURNING id, tenant_id
),
ver AS (
  INSERT INTO eval_version (tenant_id, eval_id, version, digest, split_sha256, split_locked_at)
  SELECT tenant_id, id, 1, 'e2e-kata-fixture-${stamp}', repeat('a', 64), now() FROM ev
  RETURNING id, tenant_id, eval_id
),
met AS (
  INSERT INTO eval_metric (tenant_id, version_id, key, role, kind, better, label, grader_kind, ordinal)
  SELECT tenant_id, id, 'pass', 'quality', 'binary', 'higher', 'pass', 'programmatic', 0 FROM ver
  RETURNING id
),
cases AS (
  INSERT INTO eval_case (tenant_id, version_id, ordinal, input, split)
  SELECT ver.tenant_id, ver.id, v.ord, v.inp, v.split
  FROM ver,
       (VALUES (0, 'e2e test case 0', 'test'), (1, 'e2e test case 1', 'test'),
               (2, 'e2e train case 0', 'train'), (3, 'e2e train case 1', 'train'))
         AS v(ord, inp, split)
  RETURNING id, split
),
base AS (
  INSERT INTO eval_run (tenant_id, eval_id, version_id, variant, reps, case_count, status)
  SELECT tenant_id, eval_id, id, 'baseline', 1, 4, 'complete' FROM ver
  RETURNING id, tenant_id
),
res_base AS (
  INSERT INTO eval_case_result (tenant_id, eval_run_id, case_id, rep, status, grade, model)
  SELECT base.tenant_id, base.id, cases.id, 0, 'ok',
         jsonb_build_object('pass', CASE WHEN cases.split = 'train' THEN 0.5 ELSE 0.0 END),
         'fixture'
  FROM base, cases
  RETURNING id
)
SELECT (SELECT id FROM ver), (SELECT id FROM base),
       (SELECT json_agg(json_build_array(id, split) ORDER BY id) FROM cases);
`;
  const [versionId, baselineRunId, sides] = psql(sql).split("|");
  // A measurement recomputes the hash the split was locked with (`split_sha256` in the domain).
  const locked = createHash("sha256")
    .update(JSON.stringify(JSON.parse(sides)))
    .digest("hex");
  psql(`UPDATE eval_version SET split_sha256 = '${locked}' WHERE id = '${versionId}'`);
  psql(
    `UPDATE eval_case_result SET instrument_digest = '${versionDigest(versionId)}' WHERE eval_run_id = '${baselineRunId}'`,
  );
  expect(versionId, "the instrument version row").toBeTruthy();
  expect(baselineRunId, "the baseline run row").toBeTruthy();
  return { versionId, baselineRunId };
}

/** The candidate's complete run, which improves on the baseline. A hypothesis pins a label no run
 * has used, so this comes after it. */
function seedCandidateRun(versionId: string, variant: string): string {
  const sql = `
WITH cand AS (
  INSERT INTO eval_run (tenant_id, eval_id, version_id, variant, reps, case_count, status)
  SELECT tenant_id, eval_id, id, '${variant}', 1, 4, 'complete'
  FROM eval_version WHERE id = '${versionId}'
  RETURNING id, tenant_id, version_id
),
res AS (
  INSERT INTO eval_case_result (tenant_id, eval_run_id, case_id, rep, status, grade, model,
                                instrument_digest)
  SELECT cand.tenant_id, cand.id, c.id, 0, 'ok',
         jsonb_build_object('pass', CASE WHEN c.split = 'test' THEN 1.0 ELSE 0.0 END),
         'fixture', '${versionDigest(versionId)}'
  FROM cand JOIN eval_case c ON c.version_id = cand.version_id
  RETURNING id
)
SELECT id FROM cand;
`;
  const runId = psql(sql);
  expect(runId, "the candidate run row").toBeTruthy();
  return runId;
}

test("[four-state][refusal] an unmeasurable kata is not opened", async ({ page, request }) => {
  const members = await memberships(request);
  const kata = members.find((membership) => membership.slug === "kata");
  const coached = members.find((membership) => membership.slug === "execution");
  expect(kata, "the dev seed gives fr-test the kata tenant").toBeTruthy();
  expect(coached, "the dev seed gives fr-test a second tenant to coach").toBeTruthy();

  await asFrTest(page);
  await page.goto("/improve");
  await expect(page.getByRole("heading", { name: "Improve" })).toBeVisible();
  // The client sends x-active-tenant from the remembered selection: the kata tenant must be
  // the active one before any invoke.
  await page.getByLabel("Active tenant").selectOption(kata!.tenant_id);

  // The refusal precedes any binding read, so this id need not exist.
  await page.getByLabel("Job binding id").fill("0190a5f0-0000-7000-8000-000000000000");
  await page.getByLabel("Signature").fill(unique("e2e-unmeasurable"));
  await page.getByLabel("Kata title").fill("An unmeasurable kata");
  await page.getByLabel("Target reference").fill("process:e2e-unmeasurable");
  await page.getByLabel("Target tenant id").fill(coached!.tenant_id);
  // Deliberately no instrument, no threshold and no noise band.
  await page.getByRole("button", { name: "Open the kata" }).click();

  // The server's own sentence, naming every missing piece; no kata view is rendered.
  const notice = page.getByTestId("improve-notice");
  await expect(notice).toContainText(
    "a kata opens only with a named instrument, a success threshold and a noise band",
  );
  await expect(notice).toContainText("instrument_version_id");
  await expect(notice).toContainText("threshold");
  await expect(notice).toContainText("noise_band");
  await expect(page.getByTestId("kata-view")).toHaveCount(0);
});

test("the improve screen has no horizontal page scroll at 1280 and 390", async ({ page }) => {
  await page.goto("/improve");
  await expect(page.getByRole("heading", { name: "Improve" })).toBeVisible();
  for (const width of [1280, 390]) {
    await page.setViewportSize({ width, height: 900 });
    const overflow = await page.evaluate(
      () => document.documentElement.scrollWidth - document.documentElement.clientWidth,
    );
    expect(overflow, `width ${width}`).toBeLessThanOrEqual(0);
  }
});

/** The base fields every open needs; the kind's own fields are each test's subject. */
async function fillBase(page: Page, coachedTenant: string): Promise<void> {
  await page.getByLabel("Job binding id").fill("0190a5f0-0000-7000-8000-000000000118");
  await page.getByLabel("Signature").fill(unique("e2e-instrument-kind"));
  await page.getByLabel("Kata title").fill("A kata with a selected instrument kind");
  await page.getByLabel("Target reference").fill("process:e2e-instrument-kind");
  await page.getByLabel("Target tenant id").fill(coachedTenant);
}

/** Swap to fr-test and select the kata tenant, which the screen's own copy requires. */
async function kataScreen(
  page: Page,
  request: APIRequestContext,
): Promise<{ coached: string }> {
  const members = await memberships(request);
  const kata = members.find((membership) => membership.slug === "kata");
  const coached = members.find((membership) => membership.slug === "execution");
  expect(kata, "the dev seed gives fr-test the kata tenant").toBeTruthy();
  expect(coached, "the dev seed gives fr-test a second tenant to coach").toBeTruthy();
  await asFrTest(page);
  await page.goto("/improve");
  await expect(page.getByRole("heading", { name: "Improve" })).toBeVisible();
  await page.getByLabel("Active tenant").selectOption(kata!.tenant_id);
  return { coached: coached!.tenant_id };
}

// #2095 UI.4 — the empty and error states beside the happy path and the server's refusal.
test("[four-state][empty] an empty coach queue says so, never a fixture", async ({ page }) => {
  await asFrTest(page);
  await page.route("**/api/actions/coach.list/invocations", (route) =>
    route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({ output: { items: [], next_cursor: null } }),
    }),
  );
  await page.goto("/improve");
  await page.getByRole("tab", { name: "Coach" }).click();
  await expect(
    page.getByText("The coach queue is empty: no flow interruption is recorded."),
  ).toBeVisible();
  await expect(page.locator("p.notice[role=alert]")).toHaveCount(0);
});

test("[four-state][error] a failed coach read is the panel's error, with the read named", async ({
  page,
}) => {
  await asFrTest(page);
  await page.route("**/api/actions/coach.list/invocations", (route) =>
    route.fulfill({
      status: 500,
      contentType: "application/problem+json",
      body: JSON.stringify({ detail: "forced by the spec" }),
    }),
  );
  await page.goto("/improve");
  await page.getByRole("tab", { name: "Coach" }).click();
  await expect(page.locator("p.notice[role=alert]")).toContainText("coach.list refused");
  await expect(page.locator("p.notice[role=alert]")).toContainText("forced by the spec");
});

test("@verify=UI.4 [four-state][happy] the kind selects its own fields", async ({ page, request }) => {
  await kataScreen(page, request);

  // eval is the default and keeps its two fields.
  await expect(page.getByLabel("Instrument version id")).toBeVisible();
  await expect(page.getByLabel("Benchmark suite id")).toHaveCount(0);
  await expect(page.getByLabel("Contract tool id")).toHaveCount(0);

  await page.getByLabel("Instrument kind").selectOption("benchmark");
  await expect(page.getByLabel("Benchmark suite id")).toBeVisible();
  await expect(page.getByLabel("Dataset revision")).toBeVisible();
  await expect(page.getByLabel("Split sha256")).toBeVisible();
  await expect(page.getByLabel("Prediction")).toBeVisible();
  await expect(page.getByLabel("Instrument version id")).toHaveCount(0);
  await expect(page.getByLabel("Contract tool id")).toHaveCount(0);

  for (const width of [1280, 390]) {
    await page.setViewportSize({ width, height: 900 });
    const overflow = await page.evaluate(
      () => document.documentElement.scrollWidth - document.documentElement.clientWidth,
    );
    expect(overflow, `width ${width}`).toBeLessThanOrEqual(0);
  }

  await page.getByLabel("Instrument kind").selectOption("contract");
  await expect(page.getByLabel("Contract tool id")).toBeVisible();
  await expect(page.getByLabel("Threshold text")).toBeVisible();
  await expect(page.getByLabel("Benchmark suite id")).toHaveCount(0);
  await expect(page.getByLabel("Instrument version id")).toHaveCount(0);
});

test("the benchmark kind sends the suite pin", async ({ page, request }) => {
  const { coached } = await kataScreen(page, request);
  await fillBase(page, coached);
  await page.getByLabel("Instrument kind").selectOption("benchmark");
  const suite = "0190a5f0-0000-7000-8000-000000000b01";
  const revision = "revision-7";
  const sha = "ABCDEF0123456789ABCDEF0123456789ABCDEF0123456789ABCDEF0123456789";
  await page.getByLabel("Benchmark suite id").fill(suite);
  await page.getByLabel("Dataset revision").fill(revision);
  await page.getByLabel("Split sha256").fill(sha);
  await page
    .getByLabel("Prediction")
    .fill('{"statement":"the suite pin is sent","threshold":0.5}');
  await page.getByLabel("Threshold").fill("0.5");

  const requestPromise = page.waitForRequest("**/api/actions/kata.open/invocations");
  await page.getByRole("button", { name: "Open the kata" }).click();
  const sent = (await requestPromise).postDataJSON() as {
    input: Record<string, unknown>;
  };
  expect(sent.input.instrument_kind).toBe("benchmark");
  expect(sent.input.instrument_id).toBe(suite);
  expect(sent.input.instrument_version).toBe(revision);
  expect(sent.input.split).toBe("test");
  expect(sent.input.split_sha256).toBe(sha.toLowerCase());
  expect(sent.input.prediction).toEqual({
    statement: "the suite pin is sent",
    threshold: 0.5,
  });
  expect(sent.input.threshold).toBe(0.5);
  expect(sent.input.instrument_version_id).toBeUndefined();
  expect(sent.input.threshold_text).toBeUndefined();
});

test("the contract kind sends the tool and its threshold text", async ({ page, request }) => {
  const { coached } = await kataScreen(page, request);
  await fillBase(page, coached);
  await page.getByLabel("Instrument kind").selectOption("contract");
  const tool = "0190a5f0-0000-7000-8000-000000000c01";
  await page.getByLabel("Contract tool id").fill(tool);
  await page.getByLabel("Threshold text").fill("the invoice total is within 0.01");

  const requestPromise = page.waitForRequest("**/api/actions/kata.open/invocations");
  await page.getByRole("button", { name: "Open the kata" }).click();
  const sent = (await requestPromise).postDataJSON() as {
    input: Record<string, unknown>;
  };
  expect(sent.input.instrument_kind).toBe("contract");
  expect(sent.input.instrument_id).toBe(tool);
  expect(sent.input.threshold_text).toBe("the invoice total is within 0.01");
  for (const key of [
    "split",
    "split_sha256",
    "prediction",
    "threshold",
    "instrument_version",
    "instrument_version_id",
  ]) {
    expect(sent.input[key], `${key} is not a contract field`).toBeUndefined();
  }
});

// #1308 (U10): the queue and the lessons are reads now, not gaps the panel names.
test("the coach queue and the lessons are readable", async ({ page }) => {
  await asFrTest(page);
  await page.route("**/api/actions/coach.list/invocations", (route) =>
    route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({
        output: {
          items: [
            {
              id: "00000000-0000-4000-8000-0000000000c1",
              coach_card_id: "00000000-0000-4000-8000-0000000000c2",
              interrupted_card_id: "00000000-0000-4000-8000-0000000000c3",
              signature: "card|conveyor_defect|run|step",
              triage_class: "conveyor_defect",
              state: "open",
              remedy: {
                id: "00000000-0000-4000-8000-0000000000c4",
                remedy_class: "retry",
                detail: {},
                created_at: "2026-12-02T10:01:00Z",
              },
              window_ends_at: "2026-12-03T10:00:00Z",
              created_at: "2026-12-02T10:00:00Z",
            },
          ],
          next_cursor: null,
        },
      }),
    }),
  );
  await page.route("**/api/actions/lessons.list/invocations", (route) =>
    route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({
        output: {
          items: [
            {
              id: "00000000-0000-4000-8000-0000000000d1",
              statement: "pull before assigning",
              state: "promoted",
              independent_count: 2,
              version: 1,
            },
          ],
          next_cursor: null,
        },
      }),
    }),
  );
  await page.goto("/improve");
  await page.getByRole("tab", { name: "Coach" }).click();
  await expect(page.getByTestId("coach-queue-table")).toContainText("conveyor_defect");
  await expect(page.getByTestId("coach-queue-table")).toContainText("retry");
  await page.getByRole("tab", { name: "Lessons" }).click();
  await expect(page.getByTestId("lessons-table")).toContainText("pull before assigning");
});

test("without coach.list the queue panel names the read", async ({ page }) => {
  await asFrTest(page);
  await page.route(/\/api\/actions$/, async (route) => {
    const response = await route.fetch();
    const body = (await response.json()) as { actions?: { name: string }[] };
    body.actions = (body.actions ?? []).filter((entry) => entry.name !== "coach.list");
    await route.fulfill({ response, body: JSON.stringify(body) });
  });
  await page.goto("/improve");
  await page.getByRole("tab", { name: "Coach" }).click();
  await expect(page.getByText(/coach\.list is not in this role's manifest/)).toBeVisible();
});

// conveyor#2728 — the five Improve tabs: Six Gets render from the kata, the adoption controls
// are gated by the manifest, and an adopt decision is recorded through kata.adopt.
const KATA_ID = "0190a5f0-0000-7000-8000-000000002728";

function kataView(overrides: Record<string, unknown> = {}): Record<string, unknown> {
  return {
    id: KATA_ID,
    job_binding_id: "0190a5f0-0000-7000-8000-000000000118",
    release_hash: "a".repeat(64),
    signature: "e2e-improve-depth",
    title: "Reduce rework on identity contract changes",
    target_surface: "procedure",
    target_ref: "process:e2e-improve",
    target_tenant_id: "0190a5f0-0000-7000-8000-000000000002",
    status: "measured",
    prediction: "first-pass yield +10 pp",
    instrument_version_id: "0190a5f0-0000-7000-8000-000000000101",
    instrument_kind: "eval",
    instrument_id: null,
    threshold: 0.8,
    threshold_text: null,
    baseline_version_id: null,
    gets: [
      {
        get: "observe",
        content: { observation: "Observed the contract edits that caused rework." },
        recorded_by: null,
        recorded_at: "2026-12-15T10:00:00Z",
      },
      {
        get: "analyse",
        content: { problem_statement: "Contract edits are not re-validated." },
        recorded_by: null,
        recorded_at: "2026-12-15T10:01:00Z",
      },
      {
        get: "hypothesis",
        content: {
          prediction: "first-pass yield +10 pp",
          instrument_version_id: "0190a5f0-0000-7000-8000-000000000101",
        },
        recorded_by: null,
        recorded_at: "2026-12-15T10:02:00Z",
      },
      {
        get: "solution",
        content: { candidate_ref: "procedure:v8", description: "Add validation." },
        recorded_by: null,
        recorded_at: "2026-12-15T10:03:00Z",
      },
    ],
    measurement: {
      id: "0190a5f0-0000-7000-8000-0000000027a1",
      split: "test",
      metric_key: "first_pass_yield",
      candidate_score: 0.92,
      baseline_score: 0.8,
      delta: 0.12,
      verdict: "improved",
    },
    revert: null,
    adoption: null,
    version: 3,
    created_at: "2026-12-15T09:00:00Z",
    updated_at: "2026-12-15T10:03:00Z",
    ...overrides,
  };
}

async function improveAsKataAdmin(
  page: Page,
  request: APIRequestContext,
): Promise<void> {
  const members = await memberships(request);
  const kata = members.find((membership) => membership.slug === "kata");
  expect(kata, "the dev seed gives fr-test the kata tenant").toBeTruthy();
  await asFrTest(page);
  await page.goto("/improve");
  await expect(page.getByRole("heading", { name: "Improve" })).toBeVisible();
  await page.getByLabel("Active tenant").selectOption(kata!.tenant_id);
}

test("@verify=IMP1.1 [four-state][happy] the Six Gets render and an adopt decision is recorded through kata.adopt", async ({
  page,
  request,
}) => {
  test.skip(
    !isDevAuth(),
    "the kata adoption gate needs a distinct human approver; the deployed suite has one principal",
  );
  const members = await memberships(request);
  const kata = members.find((membership) => membership.slug === "kata");
  const coached = members.find((membership) => membership.slug === "execution");
  expect(kata, "the dev seed gives fr-test the kata tenant").toBeTruthy();
  expect(coached, "the dev seed gives fr-test a second tenant to coach").toBeTruthy();
  const kataTenant = kata!.tenant_id;
  const coachedTenant = coached!.tenant_id;

  // A real active binding, a locked eval instrument and a measured kata: every action below
  // runs through the served action API in the kata tenant.
  const bindingId = await activeBinding(request, kataTenant);
  const instrument = seedEvalInstrument();
  const kataTitle = unique("e2e improve kata");
  const opened = await invokeTenant<{ id: string; signature: string }>(
    request,
    kataTenant,
    "fr-test",
    "kata.open",
    {
      job_binding_id: bindingId,
      signature: unique("e2e-improve-kata"),
      title: kataTitle,
      target_surface: "procedure",
      target_ref: "process:e2e-improve:v8",
      target_tenant_id: coachedTenant,
      instrument_version_id: instrument.versionId,
      threshold: 0.05,
      noise_band: 0,
    },
  );
  const kataId = opened.id;
  for (const [action, input] of [
    [
      "kata.observe",
      { kata_id: kataId, observation: "Observed the contract edits that caused rework." },
    ],
    [
      "kata.analyse",
      { kata_id: kataId, problem_statement: "Contract edits are not re-validated." },
    ],
    [
      "kata.hypothesise",
      {
        kata_id: kataId,
        prediction: "first-pass yield +10 pp",
        instrument_version_id: instrument.versionId,
        baseline_run_id: instrument.baselineRunId,
        candidate_variant: "v1",
      },
    ],
    [
      "kata.propose",
      { kata_id: kataId, candidate_ref: "process:e2e-improve:v8" },
    ],
  ] as [string, Record<string, unknown>][]) {
    await invokeTenant(request, kataTenant, "fr-test", action, input);
  }
  const candidateRunId = seedCandidateRun(instrument.versionId, "v1");
  const measured = await invokeTenant<{
    status: string;
    measurement: { verdict: string };
  }>(request, kataTenant, "fr-test", "kata.measure", {
    kata_id: kataId,
    candidate_run_id: candidateRunId,
    baseline_run_id: instrument.baselineRunId,
  });
  expect(measured.status).toBe("measured");
  expect(measured.measurement.verdict).toBe("improved");

  // A person's gate: requested by fr-test and approved by the distinct kata reviewer.
  const gate = await invokeTenant<{ id: string }>(
    request,
    kataTenant,
    "fr-test",
    "approvals.request",
    {
      gate: "kata.adopt",
      kind: "action",
      action: "kata.adopt",
      input: { kata_id: kataId },
      description: "e2e: adopt the measured kata",
    },
  );
  await decideAsReviewerTenant(request, kataTenant, gate.id);

  await asFrTest(page);
  await page.goto("/improve");
  await expect(page.getByRole("heading", { name: "Improve" })).toBeVisible();
  await page.getByLabel("Active tenant").selectOption(kataTenant);

  await page.getByRole("tab", { name: "Six Gets" }).click();
  await page.getByLabel("Kata id").fill(kataId);
  await page.getByRole("button", { name: "Read the kata" }).click();
  const six = page.getByTestId("six-gets-view");
  for (const label of [
    "Go to See",
    "Grasp the Situation",
    "Get to Solution",
    "Get to Standardization",
    "Get to Sustainability",
    "Get to Stretch",
  ]) {
    await expect(six).toContainText(label);
  }
  await expect(page.getByTestId("six-get-observe")).toContainText(
    "Observed the contract edits that caused rework",
  );
  await expect(page.getByTestId("six-get-solution")).toContainText("process:e2e-improve:v8");
  await expect(page.getByRole("button", { name: "Record the observation" })).toBeVisible();

  await page.getByRole("tab", { name: "Adoption" }).click();
  await expect(page.getByTestId("adoption-table")).toContainText(kataTitle);
  await expect(page.getByTestId("adoption-table")).toContainText("improved");
  await page.getByLabel("Adoption kata id").fill(kataId);
  await page.getByLabel("Adoption note").fill("evidence-backed gain");
  await expect(page.getByRole("button", { name: "Adopt the kata" })).toBeVisible();
  const adoptRequest = page.waitForRequest("**/api/actions/kata.adopt/invocations");
  await page.getByRole("button", { name: "Adopt the kata" }).click();
  const adopted = (await adoptRequest).postDataJSON() as {
    input?: Record<string, unknown>;
    approval_id?: string;
  };

  await expect(page.getByTestId("improve-notice")).toContainText(
    "Adoption decision recorded through kata.adopt.",
  );
  expect(adopted?.input?.kata_id).toBe(kataId);
  expect(adopted?.input?.note).toBe("evidence-backed gain");
  expect(adopted?.approval_id).toBe(gate.id);
  await expect(page.getByTestId("adoption-table")).toContainText("Adopted by");
  await expect(page.getByTestId("adoption-table")).toContainText("evidence-backed gain");
  const read = await invokeTenant<{ status: string; adoption: { note?: string } }>(
    request,
    kataTenant,
    "fr-test",
    "kata.get",
    { id: kataId },
  );
  expect(read.status).toBe("adopted");
  expect(read.adoption.note).toBe("evidence-backed gain");
});

test("the adoption controls are gated by the manifest: without kata.adopt no adopt button", async ({
  page,
  request,
}) => {
  // Read the kata tenant's real manifest once and serve the filtered copy synchronously: a
  // `route.fetch()` here can still be in flight when the test ends (the page closes first) and
  // its rejected promise surfaces as a failure on the next test in the worker.
  const members = await memberships(request);
  const kata = members.find((membership) => membership.slug === "kata");
  expect(kata, "the dev seed gives fr-test the kata tenant").toBeTruthy();
  const manifestResponse = await request.get("/api/actions", {
    headers: { ...authFor("fr-test"), "x-active-tenant": kata!.tenant_id },
  });
  expect(manifestResponse.ok(), await manifestResponse.text()).toBeTruthy();
  const body = (await manifestResponse.json()) as { actions?: { name: string }[] };
  body.actions = (body.actions ?? []).filter((entry) => entry.name !== "kata.adopt");
  await page.route(/\/api\/actions$/, (route) =>
    route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify(body),
    }),
  );
  await page.route("**/api/actions/kata.list/invocations", (route) =>
    route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({ output: [kataView()] }),
    }),
  );

  await improveAsKataAdmin(page, request);
  await page.getByRole("tab", { name: "Adoption" }).click();
  await expect(
    page.getByText(/kata\.adopt is not in this role's manifest/),
  ).toBeVisible();
  await expect(page.getByRole("button", { name: "Adopt the kata" })).toHaveCount(0);
  await expect(page.getByTestId("adoption-table")).toContainText("improved");
});

/** Open a kata on the instrument and record its first two Gets. */
async function analysedKata(
  request: APIRequestContext,
  tenants: { kata: string; coached: string },
  bindingId: string,
  versionId: string,
): Promise<string> {
  const opened = await invokeTenant<{ id: string }>(
    request,
    tenants.kata,
    "fr-test",
    "kata.open",
    {
      job_binding_id: bindingId,
      signature: unique("e2e-improve-pin"),
      title: unique("e2e improve pin"),
      target_surface: "procedure",
      target_ref: "process:e2e-improve:pin",
      target_tenant_id: tenants.coached,
      instrument_version_id: versionId,
      threshold: 0.05,
      noise_band: 0,
    },
  );
  for (const [action, input] of [
    ["kata.observe", { observation: "the pass rate fell" }],
    ["kata.analyse", { problem_statement: "the rule is unclear" }],
  ] as [string, Record<string, unknown>][]) {
    await invokeTenant(request, tenants.kata, "fr-test", action, {
      kata_id: opened.id,
      ...input,
    });
  }
  return opened.id;
}

async function kataTenants(
  request: APIRequestContext,
): Promise<{ kata: string; coached: string }> {
  const members = await memberships(request);
  const tenant = (slug: string) => {
    const member = members.find((membership) => membership.slug === slug);
    expect(member, `the dev seed gives fr-test the tenant ${slug}`).toBeTruthy();
    return member!.tenant_id;
  };
  return { kata: tenant("kata"), coached: tenant("execution") };
}

test("@verify=T11-RQ09.39 the hypothesis form offers the version's runs, labels and metrics, and the measure form keeps the pin", async ({
  page,
  request,
}) => {
  test.skip(!isDevAuth(), "the binding fixture needs a distinct human approver");
  const tenants = await kataTenants(request);
  const bindingId = await activeBinding(request, tenants.kata);
  const { versionId, baselineRunId } = seedEvalInstrument();
  psql(`
INSERT INTO eval_metric (tenant_id, version_id, key, role, kind, better, label, grader_kind, ordinal)
SELECT tenant_id, id, 'tone', 'quality', 'binary', 'higher', 'tone', 'human', 1
  FROM eval_version WHERE id = '${versionId}'`);
  const trialRunId = seedCandidateRun(versionId, "v1");
  const holder = await analysedKata(request, tenants, bindingId, versionId);
  await invokeTenant(request, tenants.kata, "fr-test", "kata.hypothesise", {
    kata_id: holder,
    prediction: "it rises",
    baseline_run_id: baselineRunId,
    candidate_variant: "v2",
  });
  const kataId = await analysedKata(request, tenants, bindingId, versionId);

  await improveAsKataAdmin(page, request);
  await page.getByRole("tab", { name: "Six Gets" }).click();
  await page.getByLabel("Kata id").fill(kataId);
  await page.getByRole("button", { name: "Read the kata" }).click();

  // v1 has a run and v2 is pinned by the other kata; a person scores `tone`.
  const label = page.getByLabel("Candidate label");
  await expect(label).toHaveValue("v3");
  const baseline = page.getByLabel("Hypothesis baseline run");
  const offered = await baseline
    .locator("option")
    .evaluateAll((options) => options.map((option) => (option as HTMLOptionElement).value));
  expect(offered.filter(Boolean).sort()).toEqual([baselineRunId, trialRunId].sort());
  const metric = page.getByLabel("Hypothesis metric");
  await expect(metric).toHaveValue("pass");
  await expect(metric.locator("option")).toHaveText(["Choose one", "pass"]);

  await page.getByLabel("Hypothesis prediction").fill("the held-out mean rises");
  await baseline.selectOption(baselineRunId);
  await label.fill("v2");
  const notice = page.getByTestId("improve-notice");
  const record = page.getByRole("button", { name: "Pre-register the hypothesis" });
  await record.click();
  await expect(notice).toContainText(
    `kata.hypothesise: kata ${holder} has pinned the label \`v2\` and is not measured yet, and ` +
      "one run cannot be the candidate of two katas. Name another label, or close that kata first",
  );
  await label.fill("v3");
  await record.click();
  await expect(notice).toContainText("Hypothesis pre-registered.");

  await expect(page.getByLabel("Baseline run id")).toHaveValue(baselineRunId);
  await expect(page.getByLabel("Metric key")).toHaveValue("pass");
  await page.getByLabel("Candidate reference").fill("process:e2e-improve:pin-2");
  await page.getByRole("button", { name: "Propose the candidate" }).click();
  await expect(notice).toContainText("Candidate proposed.");
  await page.getByLabel("Candidate run id").fill(seedCandidateRun(versionId, "v3"));
  await page.getByRole("button", { name: "Measure the candidate" }).click();
  await expect(notice).toContainText("Measurement recorded on the held-out split.");

  await page.getByRole("tab", { name: "Adoption" }).click();
  await expect(
    page.getByTestId("earlier-attempts").filter({ hasText: "runs under other labels: v1" }).first(),
  ).toBeVisible();
});

test("@verify=T11-RQ09.40 the open form asks for the noise band and opens nothing without it", async ({
  page,
  request,
}) => {
  test.skip(!isDevAuth(), "the binding fixture needs a distinct human approver");
  const tenants = await kataTenants(request);
  const bindingId = await activeBinding(request, tenants.kata);
  const { versionId } = seedEvalInstrument();
  await improveAsKataAdmin(page, request);
  await fillBase(page, tenants.coached);
  await page.getByLabel("Job binding id").fill(bindingId);
  await page.getByLabel("Instrument version id").fill(versionId);
  await page.getByLabel("Threshold").fill("0.05");
  const open = page.getByRole("button", { name: "Open the kata" });
  const notice = page.getByTestId("improve-notice");
  for (const unusable of ["-0.1", "wide", "inf"]) {
    await page.getByLabel("Noise band").fill(unusable);
    await open.click();
    await expect(notice).toContainText("The noise band must be a finite number >= 0");
    await expect(page.getByTestId("kata-view")).toHaveCount(0);
    await page.getByLabel("Noise band").fill("");
  }

  await expect(page.getByTestId("noise-band-help")).toContainText("normal variation");
  await open.click();
  await expect(notice).toContainText("missing noise_band");
  await expect(page.getByTestId("kata-view")).toHaveCount(0);

  await page.getByLabel("Noise band").fill("0.02");
  const sent = page.waitForResponse("**/api/actions/kata.open/invocations");
  await open.click();
  const opened = (await (await sent).json()) as { output: { noise_band?: number } };
  expect(opened.output.noise_band).toBe(0.02);
});
