// Fixture for the walk's presence browser proof (conveyor#1259 P5.1).
//
// Mirrors `apps/web/e2e/presence-fixture.ts`: the organisation spine, the binding, the board
// card and the run are created through the real actions on the real server; the HUD reads the
// server's `presence.list`; Stop and Nudge invoke `runs.cancel` / `runs.nudge`. The one test-only
// seam is the `run.execute` claim — `working` means "a running run behind an unexpired lease"
// (docs/design/GEMBA-WALK-PRESENCE.md §1), and a claim is the only way a lease exists. The
// claim writes the same lease fields as `store::jobs::claim_with` (see
// `crates/actions/tests/presence.rs`).
//
// The claim needs the e2e database's superuser, so the spec runs only with
// `E2E_PRESENCE_CLAIM=1` on the dev transport, and skips otherwise rather than faking a pass.

import { execFileSync } from "node:child_process";

import type { APIRequestContext, Page } from "@playwright/test";

const PG_URL =
  process.env.E2E_PG_URL ?? "postgres://postgres:postgres@127.0.0.1:55432/conveyor_e2e";

type PageOf<T> = { items: T[] };
type Gate = { id: string; gate: string; kind?: string; status: string };

/** The dev bearer the walk's dev server accepts (`DEV_AUTH_TOKEN` is the cookie; this is the CLI shape). */
export function auth(login = "alice"): Record<string, string> {
  return { authorization: `Bearer dev:${login}` };
}

/** Invoke one real action; a refusal throws with the server's problem text. */
export async function invoke<T = unknown>(
  request: APIRequestContext,
  name: string,
  input: unknown,
  login = "alice",
): Promise<T> {
  const response = await request.post(`/api/actions/${name}/invocations`, {
    headers: auth(login),
    data: { input },
  });
  if (!response.ok()) {
    throw new Error(`${name}: ${response.status()} ${await response.text()}`);
  }
  const document = await response.json();
  return document.output as T;
}

async function getJson<T>(request: APIRequestContext, path: string, login = "alice"): Promise<T> {
  const response = await request.get(path, { headers: auth(login) });
  if (!response.ok()) {
    throw new Error(`${path}: ${response.status()} ${await response.text()}`);
  }
  return (await response.json()) as T;
}

async function pendingGates(request: APIRequestContext): Promise<Gate[]> {
  const page = await invoke<PageOf<Gate>>(request, "approvals.list", {
    status: "pending",
    limit: 50,
  });
  return page.items;
}

async function pendingGateIds(request: APIRequestContext): Promise<Set<string>> {
  return new Set((await pendingGates(request)).map((gate) => gate.id));
}

/** The one gate that appeared since `before`. */
async function newGate(
  request: APIRequestContext,
  before: Set<string>,
  gate: string,
  kind: string,
): Promise<Gate> {
  const opened = (await pendingGates(request)).find(
    (row) => !before.has(row.id) && row.gate === gate && row.kind === kind,
  );
  if (!opened) throw new Error(`no new ${kind} gate on ${gate} is pending`);
  return opened;
}

/** Decide one gate as `dev:reviewer`, the seed's second dev-a admin (§5.4 requester exclusion). */
async function decideAsReviewer(request: APIRequestContext, approvalId: string): Promise<void> {
  await invoke(
    request,
    "approvals.decide",
    { approval_id: approvalId, decision: "approve" },
    "reviewer",
  );
}

/** A job is born a draft; its activation is its own gate. */
async function activateJob(request: APIRequestContext, jobId: string): Promise<void> {
  const before = await pendingGateIds(request);
  await invoke(request, "job_catalogue.update", { id: jobId, version: 1, status: "active" });
  const activation = await newGate(request, before, "job_catalogue.update", "job_activation");
  await decideAsReviewer(request, activation.id);
}

/** A binding is never born live; `job_bindings.create` opens its activation gate. */
async function createActiveBinding<T>(
  request: APIRequestContext,
  input: Record<string, unknown>,
): Promise<T> {
  const before = await pendingGateIds(request);
  const created = await invoke<T>(request, "job_bindings.create", input);
  const gate = await newGate(request, before, "job_bindings.create", "job_binding");
  await decideAsReviewer(request, gate.id);
  return created;
}

let sequence = 0;
function unique(prefix: string): string {
  sequence += 1;
  return `${prefix} ${Date.now()}-${sequence}`;
}

type Binding = { id: string; release_hash: string };

/**
 * The walk CI stack carries no seeded capability, so seed one and its agent through the
 * database (the same superuser seam as the lease claim). Idempotent; the real actions still
 * create the binding, the run and every read the HUD renders.
 */
function seedCapabilityAgent(): void {
  const sql = `
    WITH cap AS (
      INSERT INTO capability (tenant_id, code, label, status)
      VALUES ((SELECT id FROM tenant WHERE slug = 'dev-a'), 'e2e_presence', 'E2E presence fixture', 'active')
      ON CONFLICT (tenant_id, code) DO UPDATE SET label = EXCLUDED.label
      RETURNING id
    )
    INSERT INTO capability_agent (tenant_id, capability_id, key, status, model_ref, role)
    SELECT (SELECT id FROM tenant WHERE slug = 'dev-a'), cap.id, 'e2e_presence_agent', 'active', 'local-llm', 'tool_agent'
    FROM cap
    ON CONFLICT (tenant_id, key) DO NOTHING`;
  execFileSync("psql", [PG_URL, "-v", "ON_ERROR_STOP=1", "-tAc", sql], { encoding: "utf8" });
}

/** A real ACTIVE `internal_agent` binding, activated through its own gate. */
async function activeBinding(request: APIRequestContext): Promise<Binding> {
  const industry = await invoke<{ id: string }>(request, "industries.create", {
    key: `e2e_presence_industry_${Date.now()}`.slice(0, 40),
    name: unique("e2e presence industry"),
  });
  const department = await invoke<{ id: string }>(request, "departments.create", {
    name: unique("e2e presence department"),
    industry_id: industry.id,
    ordinal: 1,
    is_primary: true,
  });
  const position = await invoke<{ id: string }>(request, "job_catalogue.create", {
    job_key: `e2e_presence_position_${Date.now()}`.slice(0, 60),
    industry_id: industry.id,
    family: "engineering",
    title: unique("e2e presence position"),
    definition: { charter: "The e2e presence fixture position." },
    departments: [{ department_id: department.id, ordinal: 1, is_primary: true }],
  });
  await activateJob(request, position.id);
  const release = await invoke<{ id: string; release_hash: string }>(
    request,
    "job_releases.publish",
    { job_id: position.id },
  );
  seedCapabilityAgent();
  const agents = await invoke<PageOf<{ id: string }>>(request, "capability_agents.list", {
    page: { limit: 1 },
  });
  const agent = agents.items[0];
  if (!agent) throw new Error("no capability agent after the fixture seed");
  const created = await createActiveBinding<{ id: string }>(request, {
    job_id: position.id,
    release_id: release.id,
    executor_kind: "internal_agent",
    capability_agent_id: agent.id,
    meta: { limits: { cost_budget_usd: 1 } },
  });
  return { id: created.id, release_hash: release.release_hash };
}

type BoardCard = { boardId: string; cardId: string };

/** A real project, its template board and one card — the run needs a card. */
async function createBoardCard(request: APIRequestContext, title: string): Promise<BoardCard> {
  const project = await invoke<{ id: string }>(request, "projects.create", {
    title,
    project_type_code: "delivery",
    test_row: true,
  });
  const projectView = await getJson<{ boards: { id: string }[] }>(
    request,
    `/api/projects/${project.id}`,
  );
  const boardId = projectView.boards[0].id;
  const board = await getJson<{
    board: { id: string };
    lists: { list: { id: string; kind: string } }[];
  }>(request, `/api/boards/${boardId}`);
  const intake = board.lists.find((lane) => lane.list.kind === "intake")!.list;
  const card = await invoke<{ id: string }>(request, "cards.create", {
    board_id: board.board.id,
    list_id: intake.id,
    name: title,
    card_type_code: "bug",
  });
  return { boardId, cardId: card.id };
}

/**
 * Take the run's `run.execute` job lease exactly as a worker's claim writes it: `running`, a
 * fresh `lease_token`, and `lease_until` in the future. The presence projection reads this row
 * and its lease.
 *
 * Only a still-`pending` job is claimed, and the boolean says whether this call won it. The walk
 * stack runs a real worker (`TICK` = 1 s), so a queued job is claimable at any instant; a job
 * the worker claimed first is a run the worker starts and executes, which the fixture must not
 * pretend to drive.
 */
export function claimPendingRunLease(runId: string, minutes = 10): boolean {
  if (!/^[0-9a-f-]{36}$/.test(runId)) {
    throw new Error(`claimPendingRunLease: ${runId} is not a run id`);
  }
  const sql = `
    UPDATE job
       SET status = 'running',
           attempts = attempts + 1,
           lease_until = now() + interval '${minutes} minutes',
           lease_token = gen_random_uuid(),
           updated_at = now()
     WHERE tenant_id = (SELECT id FROM tenant WHERE slug = 'dev-a')
       AND kind = 'run.execute'
       AND dedupe_key = 'run:${runId}'
       AND status = 'pending'
    RETURNING id`;
  // `-q` suppresses the `UPDATE 0`/`UPDATE 1` command tag psql otherwise prints on stdout:
  // without it a zero-row update is non-empty and the caller always believes it won the lease.
  const claimed = execFileSync(
    "psql",
    [PG_URL, "-q", "-v", "ON_ERROR_STOP=1", "-tAc", sql],
    { encoding: "utf8" },
  ).trim();
  return claimed !== "";
}

export type LiveRunFixture = { runId: string; cardId: string };

/**
 * Create a real card, run and ACTIVE binding, and lease the run's executor job.
 *
 * The lease is taken **before** `runs.start`: the worker consumes a pending `run.execute` on its
 * next tick, and a run it starts and finishes in the gap between create and start would leave
 * `runs.start` refusing a terminal run. Holding the lease first keeps the job off the worker, so
 * the run this fixture hands the browser is the one it drives. If the worker wins the
 * create→claim gap anyway, that run is cancelled and another is created on the same card.
 */
export async function createLiveRun(
  request: APIRequestContext,
  title: string,
): Promise<LiveRunFixture> {
  const card = await createBoardCard(request, title);
  const binding = await activeBinding(request);
  for (let attempt = 0; attempt < 4; attempt += 1) {
    const run = await invoke<{ id: string }>(request, "runs.create", {
      card_id: card.cardId,
      job_binding_id: binding.id,
      release_hash: binding.release_hash,
      inputs: { limits: { cost_budget_usd: 5 } },
    });
    if (!claimPendingRunLease(run.id)) {
      // The worker claimed the job first and is (or already has) executed the run; clear it and
      // try again with a fresh run on the same card.
      await cancelLiveRun(request, run.id);
      continue;
    }
    // The lease we hold keeps the worker off this job, so the run is still queued.
    const current = await invoke<{ run: { status: string } }>(request, "runs.get", {
      id: run.id,
    });
    if (current.run.status === "queued") {
      const started = await invoke<{ id: string; status: string }>(request, "runs.start", {
        id: run.id,
      });
      if (started.status !== "running") {
        throw new Error(`runs.start answered ${started.status}, not running`);
      }
    } else if (current.run.status !== "running") {
      // The worker can win the create→claim gap, execute this run and fail it before the run
      // leaves the live set; the job is requeued pending, so the claim above still wins it.
      // Clear the terminal run and retry on the same card, as for an already-claimed job.
      await cancelLiveRun(request, run.id);
      continue;
    }
    return { runId: run.id, cardId: card.cardId };
  }
  throw new Error("could not lease a live run: the worker claimed every run.execute job first");
}

/** Best-effort cleanup: a leaked live run would show in every later presence read. */
export async function cancelLiveRun(request: APIRequestContext, runId: string): Promise<void> {
  try {
    await invoke(request, "runs.cancel", {
      id: runId,
      reason: "e2e presence fixture cleanup",
    });
  } catch {
    // Already terminal is the normal path: the spec's own Stop cancelled it.
  }
}

/** The eight-character run id the walk's tables print. */
export function shortId(runId: string): string {
  return runId.slice(0, 8);
}

/** The walk's own route: the Execution room carries the presence panel and the controls. */
export async function openExecutionRoom(page: Page): Promise<void> {
  await page.goto("/execution");
}
