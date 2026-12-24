import { expect, test, type APIRequestContext, type Page } from "./fixture";

import {
  answerWaiverPrompt,
  archiveTarget,
  attachGovernedAsset,
  confirmWithWaiver,
  createApprovedGovernedAsset,
  createBoardCard,
  decideAsReviewer,
  invoke,
  isDevAuth,
  pendingGateFor,
  pendingGates,
  recordGateRequests,
  setApprovalPolicy,
  type PendingGate,
} from "./helpers";

// #285 — the console's destructive path. A destructive action answers `403 approval_required`
// unless the call names an approved approval whose target equals the target the action
// computes (#282). These specs drive the console through that gate: it asks, the person is told
// what is waiting, and the approvals screen is where the target and the input are read.
//
// A gate for a destructive action also requires typed evidence (§5.4). The console has one
// reusable picker supporting all three kinds (`governed_asset`, `baseline`, `lean_proof`) and
// an explicit audited waiver control; there is no browser prompt and no automatic retry.

/**
 * The approvals row for one target.
 *
 * Matched by its text, not by a `data-target` attribute: the row's identity on the screen is
 * what it renders, and a test that leans on an attribute proves the attribute, not the row.
 */
function approvalRow(page: Page, target: string) {
  return page.locator("article").filter({ hasText: target }).first();
}

/** Open the archive evidence dialog for a visible card and confirm the audited waiver. */
async function archiveWithWaiver(
  page: Page,
  cardTitle: string,
  reason?: string,
): Promise<void> {
  const card = page.locator(".card", { hasText: cardTitle });
  await expect(card).toBeVisible();
  await card.getByRole("button", { name: "Archive" }).click();
  await confirmWithWaiver(page, reason);
}

/** A board, a card, and the gate its archive asked for, created through the console. */
async function waitForArchiveGate(
  page: Page,
  request: APIRequestContext,
  title: string,
): Promise<{ cardId: string; target: string }> {
  const fixture = await createBoardCard(request, title);
  const target = archiveTarget(fixture.card.id);
  await page.goto(`/board/${fixture.boardId}`);
  await archiveWithWaiver(page, title);
  // The console says what is waiting; it does not answer a bare 403 in silence.
  await expect(page.locator(".toast")).toContainText("Waiting for approval");
  return { cardId: fixture.card.id, target };
}

test("a gated delete asks before it deletes", async ({ page, request }) => {
  await setApprovalPolicy(request, "cards.archive", "required");
  const title = `e2e gated archive ${Date.now()}`;

  const fixture = await createBoardCard(request, title);
  await page.goto(`/board/${fixture.boardId}`);
  const card = page.locator(".card", { hasText: title });
  await expect(card).toBeVisible();

  await card.getByRole("button", { name: "Archive" }).click();
  await confirmWithWaiver(page);
  await expect(page.locator(".toast")).toContainText("Waiting for approval");

  // Nothing was destroyed: the card is still on the board, and the archive strip (which only
  // renders when something has been archived in this session) does not carry it.
  await page.reload();
  await expect(page.locator(".card", { hasText: title })).toBeVisible();
  await expect(page.locator(".archived", { hasText: title })).toHaveCount(0);

  // The gate exists, it names the action, and it carries the computed target.
  const gate = (await pendingGates(request)).find(
    (row) => row.target === archiveTarget(fixture.card.id),
  );
  expect(gate, "the console's archive left a pending gate naming its target").toBeTruthy();
  expect(gate?.gate).toBe("cards.archive");
});

test("a waived action runs without a gate", async ({ page, request }) => {
  await setApprovalPolicy(request, "cards.archive", "waived");
  const title = `e2e waived archive ${Date.now()}`;

  const fixture = await createBoardCard(request, title);
  await page.goto(`/board/${fixture.boardId}`);
  const card = page.locator(".card", { hasText: title });
  await expect(card).toBeVisible();
  await card.getByRole("button", { name: "Archive" }).click();
  // The dialog still asks the operator to confirm the destructive action; the earned waiver
  // then invokes without opening a gate.
  await page.getByTestId("evidence-confirm").click();

  // The card moves to the archive strip; there is no "waiting" toast.
  await expect(page.locator(".archived")).toContainText(title, { timeout: 15_000 });
  await expect(page.locator(".toast")).toHaveCount(0);

  // No gate was opened for it.
  const gates = await pendingGates(request);
  expect(gates.some((row) => row.target === archiveTarget(fixture.card.id))).toBe(false);
});

test("a forbidden action is not offered", async ({ page, request }) => {
  const title = `e2e forbidden archive ${Date.now()}`;
  const fixture = await createBoardCard(request, title);

  // The registry is the UI's contract: a role's manifest omits what it cannot invoke, and the
  // control follows the manifest — the approval gate is not the authorisation model. Serving the
  // same manifest without `cards.archive` is the deterministic way to hold that role in place.
  await page.route("**/api/actions", async (route) => {
    const response = await route.fetch();
    const body = (await response.json()) as { actions?: { name: string }[] };
    const actions = (body.actions ?? []).filter((action) => action.name !== "cards.archive");
    await route.fulfill({ response, json: { ...body, actions } });
  });

  await page.goto(`/board/${fixture.boardId}`);
  const card = page.locator(".card", { hasText: title });
  await expect(card).toBeVisible();
  await expect(card.getByRole("button", { name: "Archive" })).toHaveCount(0);
});

test("the approvals screen shows the target and the input", async ({ page, request }) => {
  await setApprovalPolicy(request, "cards.archive", "required");
  const title = `e2e approvals screen ${Date.now()}`;
  const { cardId, target } = await waitForArchiveGate(page, request, title);

  await page.goto("/approvals");
  const row = approvalRow(page, target);
  await expect(row).toBeVisible();
  await expect(row).toContainText("cards.archive");
  await expect(row).toContainText(target);
  // The proposal is the input the approved call will run with, not a summary of it.
  await expect(row).toContainText(cardId);
  await expect(row).toContainText("Alice");
});

test("a retry after the gate is approved completes the call", async ({ page, request }) => {
  await setApprovalPolicy(request, "cards.archive", "required");
  const title = `e2e approved retry ${Date.now()}`;
  const { target } = await waitForArchiveGate(page, request, title);

  // §5.4: the requester can never decide its own gate, so a distinct principal approves it.
  test.skip(!isDevAuth(), "the deployed suite has one principal, so nobody else can decide");
  const gate = await pendingGateFor(request, target);
  await decideAsReviewer(request, "approvals.decide", gate.id);

  // The requester's retry spends that gate instead of asking for a second one.
  await page
    .locator(".card", { hasText: title })
    .getByRole("button", { name: "Archive" })
    .click();
  await confirmWithWaiver(page);
  await expect(page.locator(".archived")).toContainText(title, { timeout: 15_000 });

  // One gate in total for that object: the retry spent the approved one, it did not ask again.
  const all = await invoke<{ items: PendingGate[] }>(request, "approvals.list", { limit: 200 });
  expect(all.items.filter((row) => row.target === target)).toHaveLength(1);
});

test("a self gate is shown but not decidable", async ({ page, request }) => {
  await setApprovalPolicy(request, "cards.archive", "required");
  const title = `e2e self gate ${Date.now()}`;
  const { target } = await waitForArchiveGate(page, request, title);

  await page.goto("/approvals");
  const row = approvalRow(page, target);
  await expect(row).toBeVisible();

  // Shown, with the reason — not hidden, which would read as "nothing to do here".
  await expect(row.getByRole("button", { name: "Approve" })).toBeDisabled();
  await expect(row.getByRole("button", { name: "Reject" })).toBeDisabled();
  await expect(row).toContainText("another person must decide");
});

// RUP-SHORTCUT.10 — no destructive flow uses a browser prompt. The reusable typed-evidence
// picker attaches approved records (all three kinds), and an explicit audited waiver control
// records a non-empty reason. The request carries what the operator chose in one attempt.

test("attached governed-asset evidence reaches the gate with no browser prompt", async ({
  page,
  request,
}) => {
  await setApprovalPolicy(request, "cards.archive", "required");
  const stamp = Date.now();
  const title = `e2e archive evidence ${stamp}`;
  const fixture = await createBoardCard(request, title);
  const asset = await createApprovedGovernedAsset(request, `E2E archive asset ${stamp}`);
  const target = archiveTarget(fixture.card.id);
  const gates = recordGateRequests(page);
  const prompt = answerWaiverPrompt(page);

  await page.goto(`/board/${fixture.boardId}`);
  const card = page.locator(".card", { hasText: title });
  await expect(card).toBeVisible();
  await card.getByRole("button", { name: "Archive" }).click();
  const dialog = page.getByTestId("evidence-dialog");
  await expect(dialog).toBeVisible();
  await attachGovernedAsset(page, asset);
  await expect(dialog.getByTestId("evidence-attached")).toContainText(asset.id);
  await dialog.getByTestId("evidence-confirm").click();

  await expect(page.locator(".toast")).toContainText("Waiting for approval");
  expect(prompt.dialogs, "no browser prompt fires").toBe(0);
  expect(gates, "one gate request carries the attachment").toHaveLength(1);
  expect(gates[0].input.evidence).toEqual([{ kind: "governed_asset", id: asset.id }]);
  expect(gates[0].input.evidence_waiver_reason).toBeUndefined();

  // The server resolved the reference onto the gate; the approvals screen shows it.
  const pending = await invoke<{
    items: { id: string; target?: string; evidence?: { kind: string; id: string }[] }[];
  }>(request, "approvals.list", { status: "pending", limit: 50 });
  const opened = pending.items.find((row) => row.target === target);
  expect(opened, "the gate opened naming the archive target").toBeTruthy();
  expect(opened!.evidence).toEqual([{ kind: "governed_asset", id: asset.id }]);
  await page.goto("/approvals");
  await expect(approvalRow(page, target).getByTestId("approval-evidence")).toContainText(asset.id);
});

test("no evidence surfaces the server refusal verbatim with no retry and no gate", async ({
  page,
  request,
}) => {
  await setApprovalPolicy(request, "cards.archive", "required");
  const title = `e2e archive no evidence ${Date.now()}`;
  const fixture = await createBoardCard(request, title);
  const target = archiveTarget(fixture.card.id);
  const gates = recordGateRequests(page);
  const prompt = answerWaiverPrompt(page);

  await page.goto(`/board/${fixture.boardId}`);
  const card = page.locator(".card", { hasText: title });
  await expect(card).toBeVisible();
  await card.getByRole("button", { name: "Archive" }).click();
  await page.getByTestId("evidence-confirm").click();

  await expect(page.locator(".toast")).toContainText("typed evidence reference");
  expect(prompt.dialogs, "no browser prompt fires").toBe(0);
  expect(gates, "the refusal is never retried").toHaveLength(1);
  expect(gates[0].input.evidence).toEqual([]);
  expect(gates[0].input.evidence_waiver_reason).toBeUndefined();

  // Nothing was destroyed and no gate was opened.
  await page.reload();
  await expect(page.locator(".card", { hasText: title })).toBeVisible();
  expect((await pendingGates(request)).some((row) => row.target === target)).toBe(false);
});

test("the explicit waiver control sends one request with the audited non-empty reason", async ({
  page,
  request,
}) => {
  await setApprovalPolicy(request, "cards.archive", "required");
  const title = `e2e archive waiver ${Date.now()}`;
  const fixture = await createBoardCard(request, title);
  const target = archiveTarget(fixture.card.id);
  const reason = "e2e: this card row is the gate's subject";
  const gates = recordGateRequests(page);
  const prompt = answerWaiverPrompt(page);

  await page.goto(`/board/${fixture.boardId}`);
  const card = page.locator(".card", { hasText: title });
  await expect(card).toBeVisible();
  await card.getByRole("button", { name: "Archive" }).click();
  const dialog = page.getByTestId("evidence-dialog");
  await dialog.getByTestId("evidence-waiver").check();
  await dialog.getByTestId("evidence-waiver-reason").fill(reason);
  await dialog.getByTestId("evidence-confirm").click();

  await expect(page.locator(".toast")).toContainText("Waiting for approval");
  expect(prompt.dialogs, "no browser prompt fires").toBe(0);
  expect(gates, "one attempt, never an automatic retry").toHaveLength(1);
  expect(gates[0].input.evidence).toEqual([]);
  expect(gates[0].input.evidence_waiver_reason).toBe(reason);
  expect(gates[0].input).toMatchObject({
    gate: "cards.archive",
    action: "cards.archive",
    input: { id: fixture.card.id },
  });

  const gate = await pendingGateFor(request, target);
  expect(gate.gate).toBe("cards.archive");
});

test("a blank waiver reason is rejected client-side and never sent as a waiver", async ({
  page,
  request,
}) => {
  await setApprovalPolicy(request, "cards.archive", "required");
  const title = `e2e archive blank waiver ${Date.now()}`;
  const fixture = await createBoardCard(request, title);
  const target = archiveTarget(fixture.card.id);
  const gates = recordGateRequests(page);
  const prompt = answerWaiverPrompt(page);

  await page.goto(`/board/${fixture.boardId}`);
  const card = page.locator(".card", { hasText: title });
  await expect(card).toBeVisible();
  await card.getByRole("button", { name: "Archive" }).click();
  const dialog = page.getByTestId("evidence-dialog");
  await dialog.getByTestId("evidence-waiver").check();
  await dialog.getByTestId("evidence-waiver-reason").fill("   ");
  await expect(dialog.getByTestId("evidence-waiver-missing")).toBeVisible();
  await dialog.getByTestId("evidence-confirm").click();

  await expect(page.locator(".toast")).toContainText("typed evidence reference");
  expect(prompt.dialogs, "no browser prompt fires").toBe(0);
  expect(gates, "a blank reason never becomes a waiver retry").toHaveLength(1);
  expect(gates[0].input.evidence_waiver_reason).toBeUndefined();
  expect((await pendingGates(request)).some((row) => row.target === target)).toBe(false);
});

// The picker's other two kinds have no tenant-wide list action (baselines.list needs a project;
// proofs.catalogue lists certificates). These specs prove the discovery -> attach -> request
// payload for each using deterministic list responses, keeping the real action boundary.
test("the picker discovers and sends an approved baseline reference", async ({ page, request }) => {
  await setApprovalPolicy(request, "cards.archive", "required");
  const title = `e2e archive baseline ${Date.now()}`;
  const fixture = await createBoardCard(request, title);
  const baselineId = "00000000-0000-4000-8000-00000000ba01";
  const projectId = "00000000-0000-4000-8000-00000000ba02";
  // The mock list supplies a qualifying row; the gate request is answered locally so this
  // spec proves the picker's baseline kind reaches the wire, while the server's resolver
  // contract for baselines is covered by the Rust action tests.
  await page.route("**/api/actions/approvals.request/invocations", (route) =>
    route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({ output: { id: "00000000-0000-4000-8000-000000000099" } }),
    }),
  );
  await page.route("**/api/actions/baselines.list/invocations", (route) =>
    route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({
        output: {
          items: [
            {
              id: baselineId,
              project_id: projectId,
              kind: "scope",
              snapshot: {},
              taken_at: "2026-12-01T00:00:00Z",
              taken_by: "00000000-0000-4000-8000-00000000ba03",
              approved_by: "00000000-0000-4000-8000-00000000ba04",
              version: 1,
            },
          ],
          next_cursor: null,
        },
      }),
    }),
  );
  const gates = recordGateRequests(page);
  const prompt = answerWaiverPrompt(page);

  await page.goto(`/board/${fixture.boardId}`);
  const card = page.locator(".card", { hasText: title });
  await expect(card).toBeVisible();
  await card.getByRole("button", { name: "Archive" }).click();
  const dialog = page.getByTestId("evidence-dialog");
  await dialog.getByLabel("Evidence kind").selectOption("baseline");
  await dialog.getByLabel("Baseline project id").fill(projectId);
  await dialog.getByRole("button", { name: "Find approved baselines" }).click();
  const hit = dialog.getByTestId("evidence-hits").locator("li", { hasText: "scope baseline" });
  await expect(hit).toBeVisible();
  await hit.getByRole("button", { name: "Attach" }).click();
  await expect(dialog.getByTestId("evidence-attached")).toContainText("baseline");
  await dialog.getByTestId("evidence-confirm").click();

  await expect(page.locator(".toast")).toContainText("Waiting for approval");
  expect(prompt.dialogs).toBe(0);
  expect(gates).toHaveLength(1);
  expect(gates[0].input.evidence).toEqual([{ kind: "baseline", id: baselineId }]);
});

test("the picker discovers and sends a proven lean-proof reference", async ({ page, request }) => {
  await setApprovalPolicy(request, "cards.archive", "required");
  const title = `e2e archive proof ${Date.now()}`;
  const fixture = await createBoardCard(request, title);
  const proofId = "00000000-0000-4000-8000-000000001e01";
  await page.route("**/api/actions/approvals.request/invocations", (route) =>
    route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({ output: { id: "00000000-0000-4000-8000-000000000098" } }),
    }),
  );
  await page.route("**/api/actions/proofs.catalogue/invocations", (route) =>
    route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({
        output: {
          certificates: [
            {
              id: proofId,
              subject_type: "unit",
              subject_id: "00000000-0000-4000-8000-000000001e02",
              spec_name: "gate-evidence-spec",
              spec_sha256: "a".repeat(64),
              facts_canonical: "{}",
              facts_sha256: "b".repeat(64),
              lean_source: "theorem t : True := trivial",
              theorem: "t",
              trust: "kernel",
              verdict: "proven",
              computation_time_ms: 1,
              prover_identity: {},
              invocation_id: null,
              idempotency_key: "e2e-proof",
              link_grade: "assumed",
              link: {},
              certificate_sha256: "c".repeat(64),
              created_at: "2026-12-01T00:00:00Z",
            },
            {
              id: "00000000-0000-4000-8000-000000001e03",
              subject_type: "unit",
              subject_id: "00000000-0000-4000-8000-000000001e04",
              spec_name: "unproven-spec",
              spec_sha256: "d".repeat(64),
              facts_canonical: "{}",
              facts_sha256: "e".repeat(64),
              lean_source: "theorem u : True := sorry",
              theorem: "u",
              trust: "kernel",
              verdict: "unproven",
              computation_time_ms: 1,
              prover_identity: {},
              invocation_id: null,
              idempotency_key: "e2e-unproven",
              link_grade: "assumed",
              link: {},
              certificate_sha256: "f".repeat(64),
              created_at: "2026-12-01T00:00:00Z",
            },
          ],
          extractions: [],
          gaps: [],
        },
      }),
    }),
  );
  const gates = recordGateRequests(page);
  const prompt = answerWaiverPrompt(page);

  await page.goto(`/board/${fixture.boardId}`);
  const card = page.locator(".card", { hasText: title });
  await expect(card).toBeVisible();
  await card.getByRole("button", { name: "Archive" }).click();
  const dialog = page.getByTestId("evidence-dialog");
  await dialog.getByLabel("Evidence kind").selectOption("lean_proof");
  await dialog.getByRole("button", { name: "Find proven certificates" }).click();
  const hits = dialog.getByTestId("evidence-hits");
  await expect(hits.locator("li", { hasText: "gate-evidence-spec" })).toBeVisible();
  // An unproven certificate is not offered as evidence.
  await expect(hits.locator("li", { hasText: "unproven-spec" })).toHaveCount(0);
  await hits.locator("li", { hasText: "gate-evidence-spec" }).getByRole("button", { name: "Attach" }).click();
  await expect(dialog.getByTestId("evidence-attached")).toContainText(proofId);
  await dialog.getByTestId("evidence-confirm").click();

  await expect(page.locator(".toast")).toContainText("Waiting for approval");
  expect(prompt.dialogs).toBe(0);
  expect(gates).toHaveLength(1);
  expect(gates[0].input.evidence).toEqual([{ kind: "lean_proof", id: proofId }]);
});
