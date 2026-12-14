import { execFileSync } from "node:child_process";

import { expect, test, type APIRequestContext, type Page } from "./fixture";

import { invoke, isDevAuth } from "./helpers";
import { cancelLiveRun, createLiveRun } from "./presence-fixture";

// #1456 — the shell's status rail (P1 live/stale stream, P2 the andon cord and its verbatim
// refusal, P3 presence, P4 queue badges). Every read the rail renders is the server's own
// (`andon.state`, `presence.list`, `approvals.list`, `meetings.list`); the one stubbed call is
// P2's machine refusal, whose server truth is `crates/actions/tests/andon.rs`
// (`a_machine_release_is_person_required`). See the issue's measured amendment.

const baseURL = process.env.BASE_URL ?? "http://127.0.0.1:8931";
const claimEnabled = process.env.E2E_PRESENCE_CLAIM === "1";
const PG_URL =
  process.env.E2E_PG_URL ?? "postgres://postgres:postgres@127.0.0.1:55432/conveyor_e2e";

/** Swap the dev cookie. The file's storage state is alice; reviewer is the second dev-a admin. */
async function as(page: Page, login: string) {
  const host = new URL(baseURL).hostname;
  await page.context().addCookies([
    { name: "conveyor_dev", value: login, domain: host, path: "/" },
  ]);
}

// @verify=shell-status.1 — a stream that cannot connect reads stale and recovers live without a
// reload. Measured amendment (2026-12-05): a browser cannot close an open SSE stream from the
// page — `context.setOffline(true)` leaves the established keep-alive stream connected (the rail
// stayed live for 30 s). The deterministic failure the suite can produce is a blocked
// `/api/events`: every attempt of the backoff loop fails, the rail reads stale, and removing the
// block restores the real server's stream without a reload. That is the leg the requirement
// names (`on every failed attempt of the backoff loop`); only the source of the failure differs.
test("a stream that cannot connect reads stale and recovers live without a reload", async ({
  page,
  context,
}) => {
  await context.route("**/api/events*", (route) => route.abort());
  await page.goto("/");

  const stream = page.getByTestId("stream-state");
  await expect(stream).toHaveAttribute("data-stream", "stale", { timeout: 20_000 });

  await context.unroute("**/api/events*");
  await expect(stream).toHaveAttribute("data-stream", "live", { timeout: 30_000 });
});

/** Release the tenant cord if a previous spec left it engaged (it is a per-tenant singleton). */
async function releaseIfEngaged(request: APIRequestContext) {
  const state = await invoke<{ engaged: boolean }>(request, "andon.state", {});
  if (state.engaged) {
    await invoke(request, "andon.release", {});
  }
}

// @verify=shell-status.2 — the rail shows the tenant cord from `andon.state`, engages it, and
// renders the server's `person_required` refusal verbatim while the cord stays engaged. The
// refusal is stubbed with the server's real problem body: the dev browser transport resolves
// only seeded human principals, so the machine half is proven by
// `crates/actions/tests/andon.rs::a_machine_release_is_person_required`, not by a browser
// principal this harness cannot create.
test("a machine release refusal is rendered verbatim and the cord stays engaged", async ({
  page,
  request,
  context,
}) => {
  test.skip(
    !isDevAuth(),
    "the dev transport carries the person who may engage the cord",
  );
  await releaseIfEngaged(request);
  await page.goto("/");

  const andon = page.getByTestId("andon-state");
  await expect(andon).toContainText("clear", { timeout: 20_000 });

  await page.getByTestId("andon-engage").click();
  await expect(andon).toContainText("engaged", { timeout: 20_000 });

  await context.route("**/api/actions/andon.release/invocations", (route) =>
    route.fulfill({
      status: 403,
      contentType: "application/problem+json",
      body: JSON.stringify({
        type: "person_required",
        title: "Forbidden",
        status: 403,
        detail:
          "andon.release is a person's act; a machine may engage but not release the cord",
      }),
    }),
  );

  await page.getByTestId("andon-release").click();
  const refusal = page.getByTestId("rail-refusal");
  await expect(refusal).toContainText("andon.release is a person's act");
  await expect(refusal).toContainText("person_required");
  await expect(andon).toContainText("engaged");

  // Release for real as the person the dev transport proves, so the tenant is left as found.
  await context.unroute("**/api/actions/andon.release/invocations");
  await invoke(request, "andon.release", {});
  await expect(andon).toContainText("clear", { timeout: 20_000 });
});

/**
 * Park a live run at an approval gate through the same database seam the presence fixture uses
 * for the worker's lease. The transition is the scheduler's (`crates/workflow`), proven by
 * `crates/actions/tests/presence_gate.rs`; this seam only reproduces the row and its
 * `presence.changed` pointer so the browser proves the rail's rendering.
 */
function parkAtApprovalGate(runId: string) {
  if (!/^[0-9a-f-]{36}$/i.test(runId)) {
    throw new Error(`refusing to interpolate a non-uuid run id: ${runId}`);
  }
  const sql = `
WITH updated AS (
  UPDATE run SET status = 'waiting_approval' WHERE id = '${runId}' RETURNING id, tenant_id
), event AS (
  INSERT INTO event (tenant_id, topic, type, aggregate_type, aggregate_id, payload)
  SELECT tenant_id, 'presence:' || tenant_id, 'presence.changed', 'run', id,
         jsonb_build_object('run_id', id, 'status', 'waiting_approval', 'working', false)
  FROM updated
  RETURNING seq
)
SELECT pg_notify('conveyor_event', seq::text) FROM event`;
  execFileSync("psql", [PG_URL, "-v", "ON_ERROR_STOP=1", "-tAc", sql], { encoding: "utf8" });
}

// @verify=shell-status.3 — one principal starts a run; another principal's rail shows it working
// without a reload, and shows it waiting_approval once it parks at a gate.
test("a colleague's live run appears in another principal's rail", async ({
  page,
  request,
}) => {
  test.skip(
    !claimEnabled || !isDevAuth(),
    "the presence proof needs the dev stack plus E2E_PRESENCE_CLAIM=1 (the worker-claim fixture seam)",
  );
  await as(page, "reviewer");

  const live = await createLiveRun(request, `rail presence ${Date.now()}`);
  try {
    await page.goto("/");
    const item = page.locator(
      `[data-testid="presence-item"][data-run-id="${live.runId}"]`,
    );
    await expect(item).toBeVisible({ timeout: 20_000 });
    await expect(item).toHaveAttribute("data-working", "true");

    parkAtApprovalGate(live.runId);
    await expect(item).toHaveAttribute("data-status", "waiting_approval", {
      timeout: 20_000,
    });
  } finally {
    await cancelLiveRun(request, live.runId).catch(() => {});
  }
});

// @verify=shell-status.4 — the approvals badge equals the queue and vanishes with its action.
test("the approvals badge agrees with the queue and disappears with its action", async ({
  page,
  request,
  context,
}) => {
  const page1 = await invoke<{ items: unknown[]; next_cursor: string | null }>(
    request,
    "approvals.list",
    { status: "pending", limit: 50 },
  );

  await page.goto("/");
  const badge = page.getByTestId("approvals-badge");
  // `next_cursor` is omitted (not null) on the last page, so truthiness is the test.
  const expected = page1.next_cursor ? undefined : String(page1.items.length);
  if (expected !== undefined) {
    await expect(badge).toContainText(expected);
  } else {
    await expect(badge).toContainText("50+");
  }

  // A manifest without approvals.list renders no badge at all.
  await context.route("**/api/actions", async (route) => {
    const response = await route.fetch();
    const body = (await response.json()) as { actions: { name: string }[] };
    body.actions = body.actions.filter((action) => action.name !== "approvals.list");
    await route.fulfill({ response, json: body });
  });
  await page.reload();
  await expect(page.getByTestId("approvals-badge")).toHaveCount(0);
  await context.unroute("**/api/actions");
});
