import { expect, test } from "./fixture";

import {
  createBoardCard,
  decideAsReviewer,
  FIXTURE_EVIDENCE_WAIVER,
  invoke,
  isDevAuth,
} from "./helpers";
import { claimPendingRunLease } from "./presence-fixture";

const SELF_GATE_REASON = "You requested this gate; another person must decide it.";

test("the cockpit claims, starts a run and approves a gate", async ({ page, request }) => {
  const title = `e2e cockpit ${Date.now()}`;
  const fixture = await createBoardCard(request, title);
  const gate = await invoke<{ id: string }>(request, "approvals.request", {
    gate: "e2e gate",
    kind: "human_approval",
    card_id: fixture.card.id,
    description: "created by the cockpit spec",
    required_decisions: 1,
  });

  await page.goto(`/card/${fixture.card.id}`);
  await expect(page.getByRole("heading", { name: title })).toBeVisible();
  await expect(page.getByText("The card")).toBeVisible();
  await expect(page.getByText("e2e gate")).toBeVisible();

  // claim carries If-Match; the action bar flips to Release only after the write succeeded
  await page.getByRole("button", { name: "Claim" }).click();
  await expect(page.getByRole("button", { name: "Release" })).toBeVisible({ timeout: 10_000 });

  // Edit the card under If-Match: the heading is the refetched name, the body the new text.
  const edited = `${title} (edited)`;
  await page.getByRole("button", { name: "Edit" }).click();
  await page.getByLabel("Title").fill(edited);
  await page.getByLabel("Description").fill("edited by the cockpit spec");
  await page.getByRole("button", { name: "Save" }).click();
  await expect(page.getByRole("heading", { name: edited })).toBeVisible({ timeout: 10_000 });
  await expect(page.getByText("edited by the cockpit spec")).toBeVisible();

  // create + start a run; the Runs panel gains a row
  await page.getByRole("button", { name: "New run" }).click();
  await expect(
    page.locator(".cockpit section.panel", { hasText: "Runs" }).locator(".row-card"),
  ).not.toHaveCount(0, { timeout: 10_000 });

  // Alice requested this gate, so the console shows it but refuses her the decision and says why.
  await expect(page.getByRole("button", { name: "Approve" })).toBeDisabled();
  await expect(page.getByText(SELF_GATE_REASON)).toBeVisible();

  // Only the dev seed has a second dev-a admin to decide it.
  test.skip(!isDevAuth(), "the deployed suite has one OIDC principal, so nobody else can decide");

  await decideAsReviewer(request, "approvals.decide", gate.id);
  const approved = page.locator(".pill", { hasText: /approved/i });
  // The decision is heard on the cockpit's SSE subscription; a reload is the same read if the
  // frame is missed.
  await expect(approved)
    .toBeVisible({ timeout: 10_000 })
    .catch(() => page.reload());
  await expect(approved).toBeVisible();

  // The decision history names the principal, the actor kind and the channel (the S12 read).
  await expect(page.locator(".pill", { hasText: "Reviewer · human · web" })).toBeVisible();

  await expect(page.locator(".problem")).toHaveCount(0);
});

test("a_self_gate_is_shown_but_not_decidable_in_the_cockpit", async ({ page, request }) => {
  const title = `e2e self gate ${Date.now()}`;
  const fixture = await createBoardCard(request, title);
  await invoke(request, "approvals.request", {
    gate: "e2e self gate",
    kind: "human_approval",
    card_id: fixture.card.id,
    description: "created by the self-gate spec",
    required_decisions: 1,
  });

  await page.goto(`/card/${fixture.card.id}`);
  await expect(page.getByText("e2e self gate", { exact: true })).toBeVisible();

  // The requester's own gate is shown, never hidden — the control is disabled and explains itself.
  await expect(page.getByRole("button", { name: "Approve" })).toBeDisabled();
  await expect(page.getByText(SELF_GATE_REASON)).toBeVisible();
  await expect(page.locator(".problem")).toHaveCount(0);
});

test("a_registered_action_gate_is_decided_by_a_distinct_approver", async ({
  page,
  request,
}) => {
  const title = `e2e action gate ${Date.now()}`;
  const fixture = await createBoardCard(request, title);
  // §5.4 is an invariant, not a policy: a registered destructive action's gate names evidence,
  // and no policy can let its requester decide it. The request records the fixture waiver
  // because this spec is about who may decide, not about the gate's subject.
  const gate = await invoke<{ id: string }>(request, "approvals.request", {
    gate: "cards.archive",
    kind: "action",
    action: "cards.archive",
    card_id: fixture.card.id,
    input: { id: fixture.card.id },
    proposed_input: { id: fixture.card.id },
    required_decisions: 1,
    evidence_waiver_reason: FIXTURE_EVIDENCE_WAIVER,
  });

  await page.goto(`/card/${fixture.card.id}`);
  const approve = page.getByRole("button", { name: "Approve" });
  // The requester's own control is disabled with the reason, for a registered action too.
  await expect(approve).toBeDisabled();
  await expect(page.getByText(SELF_GATE_REASON)).toBeVisible();

  // Only the dev seed has a second dev-a admin to decide it.
  test.skip(!isDevAuth(), "the deployed suite has one principal, so nobody else can decide");
  await decideAsReviewer(request, "approvals.decide", gate.id);

  const approved = page.locator(".pill", { hasText: /approved/i });
  await expect(approved)
    .toBeVisible({ timeout: 10_000 })
    .catch(() => page.reload());
  await expect(approved).toBeVisible();
  await expect(page.locator(".pill", { hasText: "Reviewer · human · web" })).toBeVisible();
  await expect(page.locator(".problem")).toHaveCount(0);
});

test("a card with nothing on it says so in every panel", async ({ page, request }) => {
  // A freshly created card IS the screen's zero-row state: no description, no gate, no run and
  // no comment. Nothing is mocked; `createBoardCard` writes the card through the real actions.
  const fixture = await createBoardCard(request, `e2e empty cockpit ${Date.now()}`);
  await page.goto(`/card/${fixture.card.id}`);
  await expect(page.getByRole("heading", { name: fixture.card.name })).toBeVisible();

  await expect(page.getByText("No description yet.")).toBeVisible();
  await expect(page.getByText("No approval gates on this card.")).toBeVisible();
  await expect(page.getByText("No runs yet. New run creates and starts one.")).toBeVisible();
  await expect(page.getByText("No comments.")).toBeVisible();
  await expect(page.locator(".row-card")).toHaveCount(0);
  await expect(page.locator(".problem")).toHaveCount(0);
});

test("a refused run start is reported while the queued run still appears", async ({
  page,
  request,
}) => {
  const title = `e2e cockpit start refusal ${Date.now()}`;
  const fixture = await createBoardCard(request, title);
  // The live worker claims a fresh run.execute job on its 1 s tick and starts the run. Hold the
  // job's lease in the same seam presence-fixture uses, before the browser sees the created run,
  // so this scenario deterministically observes the queued state the UI recovers from.
  let createdRunId: string | undefined;
  let claim: "won" | "lost" | "unavailable" = "unavailable";
  await page.route("**/api/actions/runs.create/invocations", async (route) => {
    const response = await route.fetch();
    try {
      const body = (await response.json()) as { output?: { id?: unknown } };
      const id = body.output?.id;
      if (typeof id === "string") {
        createdRunId = id;
        try {
          claim = claimPendingRunLease(id) ? "won" : "lost";
        } catch {
          claim = "unavailable";
        }
      }
    } catch {
      // A body that is not the expected envelope is still fulfilled unchanged below.
    }
    await route.fulfill({ response });
  });
  // Fail only the start half: `runs.create` hits the real API, so the run exists as `queued`.
  await page.route("**/api/actions/runs.start/invocations", (route) =>
    route.fulfill({
      status: 500,
      contentType: "application/problem+json",
      body: JSON.stringify({
        status: 500,
        title: "forced",
        detail: "forced runs.start refusal",
      }),
    }),
  );

  await page.goto(`/card/${fixture.card.id}`);
  await expect(page.getByRole("heading", { name: title })).toBeVisible();
  await page.getByRole("button", { name: "New run" }).click();

  // The refusal is surfaced in the toast and names the created run rather than swallowing it.
  const toast = page.locator(".toast");
  await expect(toast).toContainText("forced runs.start refusal", { timeout: 10_000 });
  await expect(toast).toContainText("created");

  // The refetch still ran: the created row and its recovery affordance are visible.
  const runs = page.locator(".cockpit section.panel", { hasText: "Runs" });
  await expect(runs.locator(".row-card")).toHaveCount(1, { timeout: 10_000 });
  if (claim === "lost") {
    // The worker won the create→claim gap and already started the run: the row still appears,
    // truthfully as running, with no queued state left to recover.
    await expect(runs.locator(".pill", { hasText: /running/i })).toBeVisible();
  } else {
    await expect(runs.locator(".pill", { hasText: /queued/i })).toBeVisible();
    await expect(runs.getByRole("button", { name: "Start" })).toBeVisible();
  }
  if (createdRunId) {
    try {
      await invoke(request, "runs.cancel", {
        id: createdRunId,
        reason: "e2e cockpit start-refusal cleanup",
      });
    } catch {
      // A run the worker already moved to a terminal state needs no cleanup.
    }
  }});
test("a_start_refused_with_409_conflict_is_not_reported_as_a_failure", async ({
  page,
  request,
}) => {
  const title = `e2e cockpit start conflict ${Date.now()}`;
  const fixture = await createBoardCard(request, title);
  // The worker can claim the pending `run.execute` and move the run out of `queued` between
  // `runs.create` and `runs.start`; `runs.start` then answers 409 Conflict. Reproduce that
  // response deterministically while `runs.create` hits the real API.
  await page.route("**/api/actions/runs.start/invocations", (route) =>
    route.fulfill({
      status: 409,
      contentType: "application/problem+json",
      body: JSON.stringify({
        status: 409,
        title: "Conflict",
        detail: "run is running; only a queued run can start",
        type: "conflict",
      }),
    }),
  );

  await page.goto(`/card/${fixture.card.id}`);
  await expect(page.getByRole("heading", { name: title })).toBeVisible();
  await page.getByRole("button", { name: "New run" }).click();

  // The conflict is benign: the created run row appears (the real worker may claim it, so the
  // status may be queued, running or finished) and no start-failure toast is shown.
  const runs = page.locator(".cockpit section.panel", { hasText: "Runs" });
  await expect(runs.locator(".row-card")).toHaveCount(1, { timeout: 10_000 });
  await expect(page.locator(".toast", { hasText: "starting it failed" })).toHaveCount(0);
  await expect(page.locator(".problem")).toHaveCount(0);
});

// #4725: a person who decides on the card reads the gate's own question there.
test("the cockpit shows a gate's question and withholds a change gate without one", async ({
  page,
  request,
}) => {
  const fixture = await createBoardCard(request, `e2e cockpit question ${Date.now()}`);
  const question = [
    "Approve the scope move. The approval covers these ids:",
    '- 00000000-0000-4000-8000-000000000001: deliverable "First"',
    '- 00000000-0000-4000-8000-000000000002: deliverable "Second"',
  ].join("\n");
  const gate = {
    id: "00000000-0000-4000-8000-000000004726",
    card_id: fixture.card.id,
    gate: "change",
    kind: "pm",
    status: "pending",
    description: question as string | null,
    requires_answer: false,
    required_decisions: 1,
    approvals: 0,
    version: 1,
    decisions: [],
  };
  await page.route("**/api/actions/approvals.list/invocations", (route) =>
    route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({ output: { items: [gate], next_cursor: null } }),
    }),
  );

  await page.goto(`/card/${fixture.card.id}`);
  const shown = page.locator(".approval-question");
  await expect(shown).toBeVisible();
  await expect
    .poll(async () => (await shown.innerText()).split("\n"))
    .toEqual(question.split("\n"));
  await expect(page.getByRole("button", { name: "Approve" })).toBeEnabled();

  gate.description = null;
  await page.goto(`/card/${fixture.card.id}`);
  await expect(page.getByText("The question of this gate is missing")).toBeVisible();
  await expect(page.getByRole("button", { name: "Approve" })).toBeDisabled();
  await expect(page.getByRole("button", { name: "Reject" })).toBeDisabled();
});
