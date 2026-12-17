// Fixture for the presence browser proof (conveyor#1259 P5.1).
//
// Everything the operator sees is produced by the real server: the organisation spine, the
// binding, the board card and the run are created through the real actions, and the presence
// read the screen renders is the server's own projection. The one test-only seam is the
// `run.execute` claim: `working` is "a `running` run behind an unexpired lease"
// (docs/design/GEMBA-WALK-PRESENCE.md §1), and a worker's claim is the only way a lease exists.
// `crates/actions/tests/presence.rs` claims the same row through `store::jobs::claim_with`; this
// fixture asserts the single `run.execute` job the run created and stamps the same lease fields
// a claim writes. It is NOT a route double: the presence read, the statuses and the controls all
// come from the server this run is started on.
//
// The claim needs the e2e database's superuser (the same connection the CI stack publishes), so
// the spec runs only where `E2E_PRESENCE_CLAIM=1` and the dev transport are both set. Without
// them the spec is skipped rather than passing on a mock.

import { execFileSync } from "node:child_process";

import type { APIRequestContext } from "@playwright/test";

import { activateJob, createActiveBinding, createBoardCard, invoke } from "./helpers";

/** The e2e database the CI and the local runbook publish; override for a differently-ported stack. */
const PG_URL =
  process.env.E2E_PG_URL ?? "postgres://postgres:postgres@127.0.0.1:55432/conveyor_e2e";

export type LiveRunFixture = {
  runId: string;
  cardId: string;
  bindingId: string;
  releaseHash: string;
};

let sequence = 0;
function unique(prefix: string): string {
  sequence += 1;
  return `${prefix} ${Date.now()}-${sequence}`;
}

type Binding = { id: string; release_hash: string };

/**
 * A stack with no seeded capability (the walk CI seed is one) gets one and its agent through the
 * database — the same superuser seam as the lease claim. Idempotent; everything the HUD renders
 * still comes from the real actions.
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

/** A real ACTIVE `internal_agent` binding, activated through its own gate as `dev:reviewer`. */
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
  // A job is born a draft; only an active job may publish a release or be bound.
  await activateJob(request, position.id);
  const release = await invoke<{ id: string; release_hash: string }>(
    request,
    "job_releases.publish",
    { job_id: position.id },
  );
  seedCapabilityAgent();
  const agents = await invoke<{ items: { id: string }[] }>(request, "capability_agents.list", {
    page: { limit: 1 },
  });
  const agent = agents.items[0];
  if (!agent) throw new Error("no capability agent after the fixture seed");
  const created = await createActiveBinding<{ id: string }>(request, {
    job_id: position.id,
    release_id: release.id,
    executor_kind: "internal_agent",
    capability_agent_id: agent.id,
    // The run never executes here (no worker claims it), but the binding still declares the
    // spend ceiling the create path reads.
    meta: { limits: { cost_budget_usd: 1 } },
  });
  return { id: created.id, release_hash: release.release_hash };
}

/**
 * Take the run's `run.execute` job lease exactly as a worker's claim writes it: `running`, a
 * fresh `lease_token`, and `lease_until` in the future. The presence projection reads this row
 * and its lease.
 *
 * Only a still-`pending` job is claimed, and the boolean says whether this call won it. The CI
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
  const fixture = await createBoardCard(request, title);
  const binding = await activeBinding(request);
  for (let attempt = 0; attempt < 4; attempt += 1) {
    const run = await invoke<{ id: string }>(request, "runs.create", {
      card_id: fixture.card.id,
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
    return {
      runId: run.id,
      cardId: fixture.card.id,
      bindingId: binding.id,
      releaseHash: binding.release_hash,
    };
  }
  throw new Error("could not lease a live run: the worker claimed every run.execute job first");
}

/** Best-effort cleanup: a leaked live run would show in every later presence read. */
export async function cancelLiveRun(
  request: APIRequestContext,
  runId: string,
): Promise<void> {
  try {
    await invoke(request, "runs.cancel", {
      id: runId,
      reason: "e2e presence fixture cleanup",
    });
  } catch {
    // Already terminal is the normal path: the spec's own Stop cancelled it.
  }
}
