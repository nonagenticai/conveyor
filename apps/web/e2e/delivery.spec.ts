import { execFileSync } from "node:child_process";

import { expect, test, type APIRequestContext } from "./fixture";

import { createBoardCard, decideAsReviewer, getJson, invoke, isDevAuth } from "./helpers";
import { DECISION_MODEL_FIXTURE, seedServiceEndpoint } from "./service-fixtures";

/** The e2e database CI publishes; override for a differently-ported dev stack. */
const PG_URL =
  process.env.E2E_PG_URL ?? "postgres://postgres:postgres@127.0.0.1:55432/conveyor_e2e";

/**
 * The work-package close chain (#2679) requires a card_done policy with a laya config and
 * dev-a's canonical `decision_model` registration with its sealed `decision_model.token`.
 * The row points at e2e/laya-stub.mjs (which accepts every score); the policy/config/row are
 * the tenant setup a real tenant performs.
 */
async function configureCardDoneLaya(request: APIRequestContext): Promise<void> {
  await seedServiceEndpoint(request, "alice", ["dev-a"], DECISION_MODEL_FIXTURE);
  await invoke(request, "decision_policies.create", {
    kind: "card_done",
    threshold: 0.8,
    fail_policy: "closed",
    action: "block",
  });
  await invoke(request, "laya_configs.create", {
    model_ref: "jev-latest",
    timeout_ms: 2500,
  });
}

/**
 * The reviewer agent's approve decision is normally recorded by the agent runtime; the dev
 * stack has no agent credential, so this superuser seam seeds the catalogue reviewer and its
 * pending-gate recommendation. The human decision and the card move still run through the real
 * actions and the store's full chain checks.
 */
function recordReviewerAgentApproval(gateId: string): void {
  if (!/^[0-9a-f-]{36}$/.test(gateId)) {
    throw new Error(`recordReviewerAgentApproval: bad approval id ${gateId}`);
  }
  const sql = `
    WITH t AS (SELECT id FROM tenant WHERE slug = 'dev-a'),
    cap AS (
      INSERT INTO capability (tenant_id, code, label, status)
      VALUES ((SELECT id FROM t), 'e2e_card_done', 'E2E card_done reviewer', 'active')
      ON CONFLICT (tenant_id, code) DO UPDATE SET label = EXCLUDED.label
      RETURNING id
    ),
    agent AS (
      INSERT INTO capability_agent
        (tenant_id, capability_id, key, status, model_ref, prompt_ref, params,
         allowed_actions, max_iterations, timeout_secs, role)
      SELECT (SELECT id FROM t), cap.id, 'reviewer', 'active', 'tier-medium', 'agent@1',
             '{}'::jsonb, ARRAY['approvals.decide']::text[], 12, 300, 'tool_agent'
      FROM cap
      ON CONFLICT (tenant_id, key) DO UPDATE
        SET capability_id = EXCLUDED.capability_id, status = 'active'
      RETURNING id
    ),
    reviewer AS (
      INSERT INTO app_user (oidc_subject, display_name, kind, status)
      VALUES ('agent:' || (SELECT id FROM t)::text || ':reviewer', 'reviewer', 'agent', 'active')
      ON CONFLICT (oidc_subject) WHERE oidc_subject IS NOT NULL
      DO UPDATE SET kind = 'agent', status = 'active'
      RETURNING id
    )
    INSERT INTO approval_decision
      (tenant_id, approval_id, approver_id, decision, note, decided_by_kind, via)
    SELECT (SELECT id FROM t), '${gateId}', reviewer.id, 'approve',
           'e2e independent reviewer agent recommendation', 'agent',
           '{"channel":"mcp"}'::jsonb
    FROM reviewer
    ON CONFLICT (approval_id, approver_id) DO NOTHING`;
  execFileSync("psql", [PG_URL, "-q", "-v", "ON_ERROR_STOP=1", "-tAc", sql], {
    encoding: "utf8",
    stdio: "pipe",
  });
}

/**
 * The executed step for the FEATURE's first scenario: a `media.run_gherkin` step and the runner
 * attempt behind it. The dev stack dispatches no runner pod, so this superuser seam writes the
 * rows the dispatcher would; the instruction names the card and its selected scenario.
 */
function recordFirstScenarioExecution(cardId: string, runId: string): void {
  for (const id of [cardId, runId]) {
    if (!/^[0-9a-f-]{36}$/.test(id)) throw new Error(`recordFirstScenarioExecution: bad id ${id}`);
  }
  const params = JSON.stringify({
    feature: [
      "Feature: the card's selected scenario",
      "",
      "  @verify=P1",
      "  Scenario: the first delivery",
      "    Given the first state",
      "    When the first action runs",
      "    Then the first outcome appears",
      "",
    ].join("\n"),
    scenario: "the first delivery",
    card_id: cardId,
  });
  const sql = `
    WITH r AS (SELECT id, tenant_id FROM run WHERE id = '${runId}'),
    j AS (
      INSERT INTO job (tenant_id, kind, dedupe_key, status)
      SELECT tenant_id, 'media.run_gherkin', 'e2e-' || id::text, 'succeeded' FROM r
      RETURNING id, tenant_id
    ),
    a AS (
      INSERT INTO runner_run
        (tenant_id, job_id, attempt, image, namespace, job_name, instruction, status, result)
      SELECT tenant_id, id, 1, 'e2e', 'e2e', 'e2e',
             jsonb_build_object('kind', 'media.run_gherkin', 'params', $p$${params}$p$::jsonb),
             'succeeded', '{"artefacts": [{"name": "report.json"}]}'::jsonb
      FROM j
    )
    INSERT INTO run_step
      (tenant_id, run_id, position, action, status, output, scenario_keys, started_at, finished_at)
    SELECT r.tenant_id, r.id, 1, 'media.run_gherkin', 'succeeded',
           jsonb_build_object('job_id', j.id::text), ARRAY['the-first-delivery'], now(), now()
    FROM r, j`;
  execFileSync("psql", [PG_URL, "-q", "-v", "ON_ERROR_STOP=1", "-tAc", sql], {
    encoding: "utf8",
    stdio: "pipe",
  });
}

// #936 — the work-package spec (SPEC_V2 §5.8, D69) on the app's screens.
//
// The plan's `work_package` node and the card cockpit show the story, the Gherkin scenarios, the
// six INVEST rows and the derived DoD; the edit path is `cards.spec_put`; a card with no spec
// shows the empty state, never a fixture. The refusal is the server's per-scenario DoD gate: a
// `card_done` gate that evidences one scenario cannot move the card into a done lane.

const FEATURE = `Feature: the work package is judged per scenario

  @verify=P1
  Scenario: the first delivery
    Given the first state
    When the first action runs
    Then the first outcome appears

  @verify=P2
  Scenario: the second delivery
    Given the second state
    When the second action runs
    Then the second outcome appears
`;

const CRITERIA = [
  "Independent",
  "Negotiable",
  "Valuable",
  "Estimable",
  "Small",
  "Testable",
];

type BoardView = {
  lists: { list: { id: string; name: string; kind: string; version: number } }[];
};

type CardRead = { card: { id: string; list_id: string; version: number } };

type SpecRead = {
  dod: { scenario: string; verified: boolean }[];
  spec: { story_benefit: string; version: number };
};

// @verify=SPECDRAFT.1
test("the work-package spec renders, edits and refuses an unevidenced done", async ({
  page,
  request,
}) => {
  test.skip(!isDevAuth(), "the fixture needs a distinct approver; the deployed suite has one");

  const title = `e2e delivery ${Date.now()}`;
  const fixture = await createBoardCard(request, title);
  const wbsTitle = `e2e work package ${Date.now()}`;
  await invoke(request, "wbs.create", {
    project_id: fixture.projectId,
    kind: "work_package",
    title: wbsTitle,
    card_id: fixture.card.id,
  });

  // P1 — a work package with no spec shows the honest empty state on the plan node.
  await page.goto("/plan");
  const project = page
    .locator('[data-testid="plan-projects"] tr')
    .filter({ hasText: title })
    .first();
  await expect(project).toBeVisible();
  await project.getByRole("button", { name: "Open" }).click();
  const wbsRow = page
    .locator('[data-testid="plan-wbs"] tr')
    .filter({ hasText: wbsTitle })
    .first();
  await expect(wbsRow).toBeVisible();
  await wbsRow.getByRole("button", { name: "Spec" }).click();
  await expect(page.getByTestId("work-package-spec")).toContainText(
    "No work-package spec is authored for this card yet.",
  );

  // P1 — author through the panel: the story, a two-scenario Gherkin feature and six evidenced
  // INVEST criteria.
  await page.getByRole("button", { name: "Author spec" }).click();
  await page.getByLabel("Role").fill("delivery lead");
  await page.getByLabel("Capability").fill("the work package to carry its acceptance");
  await page.getByLabel("Benefit").fill("done is judged per scenario");
  await page.getByLabel("Feature (Gherkin)").fill(FEATURE);
  for (const criterion of CRITERIA) {
    await page.getByLabel(`${criterion} met`).check();
    await page
      .getByLabel(`${criterion} evidence`)
      .fill(
        criterion === "Independent"
          ? "unblocked: no open blocked-by; named in the issue's Definition of Ready"
          : criterion === "Valuable"
            ? "the story's so-that names the benefit"
            : criterion === "Estimable"
              ? "baseline and every file named in the issue's Definition of Ready"
              : `${criterion}: named in the issue's Definition of Ready`,
      );
  }
  await page.getByRole("button", { name: "Save" }).click();

  await expect(page.getByTestId("work-package-scenarios")).toContainText("the first delivery");
  await expect(page.getByTestId("work-package-scenarios")).toContainText("the second delivery");
  await expect(page.getByTestId("work-package-invest")).toContainText("Independent");
  await expect(page.getByTestId("work-package-invest")).toContainText("Testable");
  await expect(page.getByTestId("work-package-dod")).toContainText("the-second-delivery");
  await expect(page.getByTestId("work-package-dod")).toContainText("unverified");

  // P1 — the card read the cockpit uses carries the same spec the action wrote.
  const stored = await invoke<SpecRead>(request, "cards.spec_get", {
    card_id: fixture.card.id,
  });
  expect(stored.spec.version).toBe(1);
  expect(stored.dod.map((row) => row.scenario).sort()).toEqual([
    "the-first-delivery",
    "the-second-delivery",
  ]);

  // P1 — the cockpit (the board's card road) shows it, reached by clicking the board's tile.
  await page.goto(`/card/${fixture.card.id}`);
  await expect(page.getByTestId("work-package-spec")).toContainText(
    "As a delivery lead, I want the work package to carry its acceptance, so that done is judged per scenario.",
  );
  await page.goto(`/board/${fixture.boardId}`);
  await page.locator(".card", { hasText: title }).first().click();
  await expect(page).toHaveURL(new RegExp(`/card/${fixture.card.id}$`));
  await expect(page.getByTestId("work-package-spec")).toBeVisible();

  // P2 — a valid edit goes through `cards.spec_put` against the spec's version.
  await page.getByRole("button", { name: "Edit spec" }).click();
  // The panel re-renders when its read resolves; a fill that races that re-render is lost and
  // Save then re-submits the stored draft (measured in CI 2026-12-10: the PUT body carried the
  // author's benefit). Wait until the input keeps the value before saving — the same re-drive
  // the board's drag test uses for its refetch race.
  const benefitInput = page.getByLabel("Benefit");
  await expect(async () => {
    await benefitInput.fill("every scenario is judged on its own evidence");
    await expect(benefitInput).toHaveValue("every scenario is judged on its own evidence");
  }).toPass({ timeout: 15_000 });
  await page.getByRole("button", { name: "Save" }).click();
  await expect(page.getByTestId("work-package-spec")).toContainText(
    "every scenario is judged on its own evidence",
  );
  const edited = await invoke<SpecRead>(request, "cards.spec_get", {
    card_id: fixture.card.id,
  });
  expect(edited.spec.version).toBe(2);

  // P2 — a run and an approved `card_done` gate that evidences only the FIRST scenario.
  // #1459: an unnamed plan records an empty plan, so this explicit start names both scenarios.
  const run = await invoke<{ id: string }>(request, "runs.create", {
    card_id: fixture.card.id,
    scenario_keys: ["the-first-delivery", "the-second-delivery"],
  });
  // #1459: only a succeeded attempt can evidence a DoD scenario. The executor moves an unbound
  // run queued → running and leaves the outcome to its caller, so finish it as succeeded.
  await expect
    .poll(
      async () =>
        (await invoke<{ run: { status: string } }>(request, "runs.get", { id: run.id })).run
          .status,
      { timeout: 30_000, intervals: [250, 500, 1000] },
    )
    .toBe("running");
  await invoke(request, "runs.finish", { id: run.id, outcome: "succeeded" });

  // P3 — §5.8's execution binding (#1099): the run pinned the spec's scenarios and version, and
  // the run screen renders the plan it executes.
  await page.goto(`/runs/${run.id}`);
  const plan = page.getByTestId("run-scenario-plan");
  await expect(plan).toContainText("the-first-delivery");
  await expect(plan).toContainText("the-second-delivery");
  await expect(plan).toContainText("work-package spec v2");
  await configureCardDoneLaya(request);
  // #4591: a cited run must have executed the scenario, so the gate is refused until it has.
  const gateInput = {
    card_id: fixture.card.id,
    gate: "card_done",
    kind: "card_dod",
    require_evidence: true,
    scenario_evidence: [{ scenario: "the-first-delivery", run_id: run.id }],
  };
  await expect(invoke(request, "approvals.request", gateInput)).rejects.toThrow(
    /gate_evidence_run_not_executed/,
  );
  recordFirstScenarioExecution(fixture.card.id, run.id);
  const gate = await invoke<{ id: string }>(request, "approvals.request", gateInput);
  // #4596: the approver reads how the evidence was obtained, and whether a maker is recorded.
  await page.goto("/approvals");
  const pending = page.locator(`[data-approval="${gate.id}"]`);
  await expect(pending.getByTestId("approval-evidence")).toContainText(
    "the-first-delivery: run by a runner job",
  );
  await expect(pending.getByTestId("approval-maker")).toContainText("Maker recorded");
  recordReviewerAgentApproval(gate.id);
  await decideAsReviewer(request, "approvals.decide", gate.id);

  const board = await getJson<BoardView>(request, `/api/boards/${fixture.boardId}`);
  const done = board.lists.find((lane) => lane.list.kind === "done");
  expect(done, "the standard board carries a done lane").toBeTruthy();

  // The screen path to `done` is the keyboard move, the gesture `board.spec.ts` proves. It moves
  // to the NEXT lane in board order, so the Done lane is placed immediately after Active; a
  // pointer drag is not used (it never fired its move under the full suite — #1003).
  await invoke(
    request,
    "lists.move",
    { id: done!.list.id, after_id: fixture.active.id },
    done!.list.version,
  );

  // The card enters the active lane as setup, then the SCREEN tries the done move.
  const before = await getJson<CardRead>(request, `/api/cards/${fixture.card.id}`);
  await invoke(
    request,
    "cards.move",
    { id: fixture.card.id, list_id: fixture.active.id },
    before.card.version,
  );
  await page.goto(`/board/${fixture.boardId}`);
  const card = page.locator(".card", { hasText: title }).first();
  await expect(
    page.locator(".lane", { hasText: "Active" }).locator(".card", { hasText: title }),
  ).toBeVisible();
  await card.focus();
  await card.press("ArrowRight");

  // The screen shows the server's refusal, naming the uncovered scenario.
  await expect(page.locator(".toast")).toContainText("the-second-delivery");
  await expect(page.locator(".toast")).toContainText("no evidence");

  // The same move at the API is the typed 422, and the card did not enter done.
  const current = await getJson<CardRead>(request, `/api/cards/${fixture.card.id}`);
  expect(current.card.list_id).toBe(fixture.active.id);
  await expect(
    invoke(
      request,
      "cards.move",
      { id: fixture.card.id, list_id: done!.list.id },
      current.card.version,
    ),
  ).rejects.toThrow(/work_package_evidence_unmet/);

  // The DoD is the server's: the evidenced scenario is verified, the other stays unverified.
  const after = await invoke<SpecRead>(request, "cards.spec_get", {
    card_id: fixture.card.id,
  });
  const byScenario = new Map(after.dod.map((row) => [row.scenario, row.verified]));
  expect(byScenario.get("the-first-delivery")).toBe(true);
  expect(byScenario.get("the-second-delivery")).toBe(false);
});
