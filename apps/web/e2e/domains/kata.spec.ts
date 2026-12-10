import { expect, test, type APIRequestContext, type Page } from "../fixture";

import { authFor, isDevAuth } from "../helpers";

// conveyor#1981 P3 — the kata domain, and the hardest card: a kata OPENS end to end, not only
// its refusal. A kata row lives in tenant `kata` (D45, conveyor#975); the tenant it coaches
// (`execution`) is a pinned reference it never writes in.
//
// The two fixtures below use the shared helpers' PROVEN chain (execution.spec.ts) — job →
// activation gate → release → binding gate — but every call must state its tenant: the shared
// `invoke` sends no `x-active-tenant`, so it would act in the caller's default tenant. These
// local helpers post with `{authorization: Bearer dev:<login>, x-active-tenant: <tenant id>}`
// and carry `{input}`, exactly as the console does. A gate is requested by `dev:fr-test` and
// decided by `dev:kata-approver` (the seed's second `kata` admin), never by its requester
// (§5.4).

const BASE_URL = process.env.BASE_URL ?? "http://127.0.0.1:8931";

let sequence = 0;
function unique(prefix: string): string {
  sequence += 1;
  return `${prefix} ${Date.now()}-${sequence}`;
}

type Membership = { slug: string; tenant_id: string };
type SuiteRow = { id: string; dataset_revision: string; seed_sha256: string };
type KataRow = { id: string; signature: string };
type PendingGate = { id: string; gate: string; kind?: string; status: string };

/** The caller's memberships as the dev API states them: the tenants the test may name. */
async function memberships(request: APIRequestContext): Promise<Membership[]> {
  const me = await request.get("/api/me", { headers: authFor("fr-test") });
  expect(me.ok(), `GET /api/me as dev:fr-test: ${me.status()}`).toBeTruthy();
  const document = (await me.json()) as { memberships: Membership[] };
  return document.memberships;
}

/**
 * Invoke an action in a named tenant as a named dev principal.
 *
 * The shared `invoke` sends no `x-active-tenant`; a kata fixture must, because the kata row and
 * its gates live in tenant `kata`, not in the caller's default tenant.
 */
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

/** Invoke and return the raw status and body — the server's own refusal, not a thrown message. */
async function invokeRaw(
  request: APIRequestContext,
  tenantId: string,
  login: string,
  name: string,
  input: unknown,
): Promise<{ status: number; body: string }> {
  const response = await request.post(`/api/actions/${name}/invocations`, {
    headers: { ...authFor(login), "x-active-tenant": tenantId },
    data: { input },
  });
  return { status: response.status(), body: await response.text() };
}

/** The tenant's pending gates, read in that tenant. */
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

/**
 * The one gate that appeared since `before` — matching the DIFFERENCE, not just the name, so a
 * concurrent fixture's gate for the same action is never decided by mistake.
 */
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

/**
 * Decide a tenant's gate as `dev:kata-approver` — the seed's second admin of `kata`.
 *
 * A distinct principal, not `dev:reviewer` with a second membership: a multi-tenant principal
 * must name its tenant with `X-Active-Tenant` on every call, and the suite's other specs decide
 * their gates as `dev:reviewer` through the shared helper, which sends no such header.
 */
async function decideAsKataApprover(
  request: APIRequestContext,
  tenantId: string,
  approvalId: string,
): Promise<void> {
  await invokeTenant(request, tenantId, "kata-approver", "approvals.decide", {
    approval_id: approvalId,
    decision: "approve",
  });
}

/** Activate a draft job in a tenant: `job_catalogue.update` opens a gate the reviewer decides. */
async function activateJobTenant(
  request: APIRequestContext,
  tenantId: string,
  jobId: string,
  version: number,
): Promise<void> {
  const before = new Set(
    (await pendingGatesTenant(request, tenantId, "fr-test")).map((gate) => gate.id),
  );
  await invokeTenant(request, tenantId, "fr-test", "job_catalogue.update", {
    id: jobId,
    version,
    status: "active",
  });
  const activation = await newGateTenant(
    request,
    tenantId,
    "fr-test",
    before,
    "job_catalogue.update",
    "job_activation",
  );
  await decideAsKataApprover(request, tenantId, activation.id);
}

/**
 * Build one real ACTIVE `internal_agent` binding in a tenant, through the proven execution.spec
 * chain: industry → department → job (born draft) → activation gate → release → binding gate.
 * Everything is created as `dev:fr-test`; every gate is decided by `dev:reviewer`.
 */
async function activeBinding(request: APIRequestContext, tenantId: string): Promise<string> {
  const login = "fr-test";
  const industry = await invokeTenant<{ id: string }>(
    request,
    tenantId,
    login,
    "industries.create",
    {
      key: `e2e_kata_industry_${Date.now()}`.slice(0, 40),
      name: unique("e2e kata industry"),
    },
  );
  const department = await invokeTenant<{ id: string }>(
    request,
    tenantId,
    login,
    "departments.create",
    {
      name: unique("e2e kata department"),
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
      job_key: `e2e_kata_job_${Date.now()}`.slice(0, 60),
      industry_id: industry.id,
      family: "engineering",
      title: unique("e2e kata position"),
      definition: {
        charter: "The e2e kata fixture position.",
        // §11.1: the release declares the tool operations it grants; the catalogue definition
        // is the authored job layer. A release that declares none allows no call at all.
        grants: [{ op: "coding.jobs_get", max_side_effect: "read" }],
      },
      departments: [{ department_id: department.id, ordinal: 1, is_primary: true }],
    },
  );
  // A job is born a draft; only an active job may publish a release or be bound.
  await activateJobTenant(request, tenantId, job.id, job.version ?? 1);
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
  expect(capability, "the seeded catalogue gives the tenant a capability").toBeTruthy();
  // An active internal_agent names a model and the seeded prompt recipe (`agent@1`), exactly as
  // the tier-1 agent spec creates one.
  const agent = await invokeTenant<{ id: string }>(
    request,
    tenantId,
    login,
    "capability_agents.create",
    {
      capability_id: capability!.id,
      key: `e2e-kata-agent-${Date.now()}`.slice(0, 60),
      status: "active",
      model_ref: "stub-model",
      prompt_ref: "agent@1",
    },
  );
  // A binding is never born live: `job_bindings.create` writes it `draft` and opens its own
  // `job_binding` activation gate, which the reviewer decides.
  const before = new Set(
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
      capability_agent_id: agent!.id,
      // #833's spend-budget gate refuses an internal-agent run whose binding declares no
      // ceiling; the fixture declares the smallest honest one.
      meta: { limits: { cost_budget_usd: 1 } },
    },
  );
  const gate = await newGateTenant(
    request,
    tenantId,
    login,
    before,
    "job_bindings.create",
    "job_binding",
  );
  await decideAsKataApprover(request, tenantId, gate.id);
  return binding.id;
}

/** Swap the dev cookie: the file's storageState is alice, who holds no kata membership. */
async function asFrTest(page: Page): Promise<void> {
  const host = new URL(BASE_URL).hostname;
  await page.context().addCookies([
    { name: "conveyor_dev", value: "fr-test", domain: host, path: "/" },
  ]);
}

test("@verify=D2.kata.1 an opened kata is the row the improve screen shows", async ({
  page,
  request,
}) => {
  test.skip(
    !isDevAuth(),
    "the kata fixture opens its gates as a second principal (dev:reviewer); run with DEV_AUTH_TOKEN",
  );

  const stamp = Date.now();
  const members = await memberships(request);
  const kata = members.find((membership) => membership.slug === "kata");
  const coached = members.find((membership) => membership.slug === "execution");
  expect(kata, "the dev seed gives dev:fr-test the kata tenant").toBeTruthy();
  expect(coached, "the dev seed gives dev:fr-test execution as the coached tenant").toBeTruthy();
  const kataTenant = kata!.tenant_id;
  const coachedTenant = coached!.tenant_id;

  // The measuring instrument is a real seeded benchmark suite in the kata tenant. Its dataset
  // revision is the kata's `instrument_version`; its locked seed hash is the `split_sha256`.
  const suites = await invokeTenant<{ items: SuiteRow[] }>(
    request,
    kataTenant,
    "fr-test",
    "benchmark_suites.list",
    { page: { limit: 50 } },
  );
  const suite = suites.items[0];
  expect(suite, "the seed carries a benchmark suite in the kata tenant").toBeTruthy();

  // A real ACTIVE binding in the kata tenant, created as fr-test, its gates decided by reviewer.
  const bindingId = await activeBinding(request, kataTenant);

  const signature = unique("e2e-kata-open");
  const opened = await invokeTenant<KataRow>(request, kataTenant, "fr-test", "kata.open", {
    job_binding_id: bindingId,
    signature,
    title: "An opened kata",
    target_surface: "procedure",
    target_ref: `procedure:e2e-kata-${stamp}`,
    target_tenant_id: coachedTenant,
    // The union's benchmark instrument (D-T5-2): a named suite, its dataset revision, the
    // pinned held-out `test` split and its locked seed hash, a pre-registered prediction and
    // the success threshold.
    instrument_kind: "benchmark",
    instrument_id: suite!.id,
    instrument_version: suite!.dataset_revision,
    split: "test",
    split_sha256: suite!.seed_sha256,
    prediction: {
      statement: "the measured change lifts the held-out score",
      threshold: 0.5,
    },
    threshold: 0.5,
  });
  expect(opened.signature).toBe(signature);

  // `kata.get` returns the same row, with its signature — the read the screen renders.
  const read = await invokeTenant<KataRow>(request, kataTenant, "fr-test", "kata.get", {
    id: opened.id,
  });
  expect(read.signature).toBe(signature);

  // The improve screen shows that row: fr-test, active tenant kata, read by its id.
  await asFrTest(page);
  await page.goto("/improve");
  await expect(page.getByRole("heading", { name: "Improve" })).toBeVisible();
  await page.getByLabel("Active tenant").selectOption(kataTenant);
  await page.getByLabel("Kata id").fill(opened.id);
  await page.getByRole("button", { name: "Read the kata" }).click();
  const view = page.getByTestId("kata-view");
  await expect(view).toBeVisible();
  await expect(view).toContainText(signature);
});

test("@verify=D2.kata.2 an unmeasurable open is refused by name", async ({ page, request }) => {
  test.skip(
    !isDevAuth(),
    "the kata fixture needs the dev transport; run with DEV_AUTH_TOKEN",
  );

  const members = await memberships(request);
  const kata = members.find((membership) => membership.slug === "kata");
  const coached = members.find((membership) => membership.slug === "execution");
  expect(kata, "the dev seed gives dev:fr-test the kata tenant").toBeTruthy();
  expect(coached, "the dev seed gives dev:fr-test execution as the coached tenant").toBeTruthy();
  const kataTenant = kata!.tenant_id;

  // The server's own refusal, asserted through the helper: `422 kata_not_measurable`, naming
  // every missing piece. The refusal precedes any binding read, so this id need not exist.
  const refusal = await invokeRaw(request, kataTenant, "fr-test", "kata.open", {
    job_binding_id: "0190a5f0-0000-7000-8000-000000000000",
    signature: unique("e2e-kata-unmeasurable"),
    title: "An unmeasurable kata",
    target_surface: "procedure",
    target_ref: "procedure:e2e-kata-unmeasurable",
    target_tenant_id: coached!.tenant_id,
    // Deliberately no instrument and no threshold.
  });
  expect(refusal.status).toBe(422);
  expect(refusal.body).toContain("kata_not_measurable");
  expect(refusal.body).toContain(
    "a kata opens only with a named instrument and a success threshold",
  );
  expect(refusal.body).toContain("instrument_version_id");
  expect(refusal.body).toContain("threshold");

  // The screen shows the same sentence and opens nothing.
  await asFrTest(page);
  await page.goto("/improve");
  await expect(page.getByRole("heading", { name: "Improve" })).toBeVisible();
  await page.getByLabel("Active tenant").selectOption(kataTenant);
  await page.getByLabel("Job binding id").fill("0190a5f0-0000-7000-8000-000000000000");
  await page.getByLabel("Signature").fill(unique("e2e-kata-unmeasurable-ui"));
  await page.getByLabel("Kata title").fill("An unmeasurable kata");
  await page.getByLabel("Target reference").fill("procedure:e2e-kata-unmeasurable");
  await page.getByLabel("Target tenant id").fill(coached!.tenant_id);
  await page.getByRole("button", { name: "Open the kata" }).click();

  const notice = page.getByTestId("improve-notice");
  await expect(notice).toContainText(
    "a kata opens only with a named instrument and a success threshold",
  );
  await expect(notice).toContainText("instrument_version_id");
  await expect(notice).toContainText("threshold");
  await expect(page.getByTestId("kata-view")).toHaveCount(0);
});
