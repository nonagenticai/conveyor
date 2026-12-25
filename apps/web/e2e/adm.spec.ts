import { readFileSync } from "node:fs";
import { join } from "node:path";

import { expect, test, type APIRequestContext } from "./fixture";

import { decideAsReviewer, isDevAuth, invoke, repoRoot } from "./helpers";

/** The embedded PF-1 v5 principles snapshot (`crates/store/src/architecture.rs` includes it):
 * the preliminary phase gate validates an approved `principles_catalog` against its 33 entries. */
type PrinciplesSnapshot = {
  snapshot_sha256: string;
  entries: { id: string; short_name: string; [key: string]: unknown }[];
};

function principlesSnapshot(): PrinciplesSnapshot {
  return JSON.parse(
    readFileSync(
      join(repoRoot(), "docs", "architecture", "principles", "catalogue.v5.json"),
      "utf8",
    ),
  ) as PrinciplesSnapshot;
}

// #566 T18-5 (W5) — the ADM capability is the real T9 screen at its measured destination
// (`/design/adm` in SPEC_V2 §10.5), not a "not yet live" gate. The fixtures go through the real
// actions; the phase refusal is the server's own `architecture_artifact_missing` /
// `architecture_contract_not_live`, shown verbatim, never a client guess.

let sequence = 0;
function unique(prefix: string): string {
  sequence += 1;
  return `${prefix} ${Date.now()}-${sequence}`;
}

type ProjectRow = { id: string; key: string; name: string };

async function project(request: APIRequestContext, title: string): Promise<ProjectRow> {
  return invoke<ProjectRow>(request, "projects.create", {
    title,
    project_type_code: "delivery",
  });
}

/** A valid active Architecture Board for the scenario's subject-bound decisions. */
async function completeBoard(request: APIRequestContext): Promise<string> {
  const board = await invoke<{ id: string }>(request, "architecture.board_open", {
    kind: "architecture_board",
    key: `e2e_adm_board_${Date.now()}_${sequence}`,
    name: unique("E2E Architecture Board"),
    charter: "Approve the ADM principles and phase advances in the e2e scenario.",
    commissioning_authority: "E2E programme board",
    decision_limits: { approval: "artifacts" },
    members: [{ role: "chief architect" }],
  });
  await invoke(request, "architecture.board_decide", {
    body_id: board.id,
    decision: "approved",
    evidence: { charter: "convene the e2e board" },
    subject_kind: "board",
  });
  return board.id;
}

/** Request and have the distinct reviewer approve one phase-advance gate. */
async function phaseAdvanceApproval(
  request: APIRequestContext,
  projectId: string,
  phase: string,
): Promise<string> {
  const gate = await invoke<{ id: string }>(request, "approvals.request", {
    project_id: projectId,
    gate: "architecture.phases_advance",
    kind: "architecture",
    description: `e2e: advance ${phase}`,
    proposed_input: { project_id: projectId, phase_code: phase },
  });
  await decideAsReviewer(request, "approvals.decide", gate.id);
  return gate.id;
}

test("the ADM destination renders the capability, its standard and the Board", async ({
  page,
  request,
}) => {
  // A tailored profile is what makes the phase gate real; tailoring also seeds the artefact
  // standard the Capability tab renders.
  const profileName = unique("e2e adm profile");
  await invoke(request, "architecture.profile_tailor", {
    key: `e2e_adm_${Date.now()}`,
    name: profileName,
    // A tailored profile declares the phases it covers and may never subtract the standard's
    // mandatory artefacts: phase A's four are the seeded standard's (`seed_standard_tx`).
    phase_set: ["a"],
    artifact_requirements: {
      a: ["stakeholder_map", "driver_goal_objective", "requirements_catalog", "solution_concept"],
    },
    contract_kinds: { a: "delivery_contract" },
  });

  await page.goto("/design/adm");
  await expect(page.locator('[data-testid="adm-screen"]')).toBeVisible();
  await expect(page.locator('[data-testid="adm-profile"]')).toContainText(profileName);
  // The standard the profile was tailored against is rendered beside it.
  await expect(page.locator('[data-testid="adm-profile"]')).toContainText("catalog");

  // Opening the Board is a real action; the panel re-reads and renders the row. The tenant's
  // Board is a singleton, so a rerun against the same database finds it already open.
  const open = page.getByRole("button", { name: "Open the Board" });
  if (await open.count()) {
    await open.click();
  }
  await expect(page.locator('[data-testid="adm-board"]')).toContainText("Architecture Board");
});

test("[four-state][error] a failed ADM profile read is the error panel, with a retry", async ({
  page,
}) => {
  await page.route(/\/api\/actions\/architecture\.profile_get\/invocations/, (route) =>
    route.fulfill({
      status: 500,
      contentType: "application/problem+json",
      body: JSON.stringify({ detail: "forced by the spec" }),
    }),
  );
  await page.goto("/design/adm");
  const panel = page.locator("div.panel.problem[role=alert]").first();
  await expect(panel.getByRole("heading", { name: "That did not load" })).toBeVisible();
  await expect(panel).toContainText("forced by the spec");
  await expect(panel.getByRole("button", { name: "Try again" })).toBeVisible();
});

test("[four-state][refusal] a phase cannot close without its mandatory artefact and a live contract", async ({
  page,
  request,
}) => {
  test.skip(!isDevAuth(), "a phase-advance approval needs a distinct reviewer");
  const title = unique("e2e adm phase project");
  const row = await project(request, title);
  await invoke(request, "architecture.profile_tailor", {
    key: `e2e_adm_gate_${Date.now()}`,
    name: unique("e2e adm gate profile"),
    phase_set: ["a"],
    artifact_requirements: {
      a: ["stakeholder_map", "driver_goal_objective", "requirements_catalog", "solution_concept"],
    },
    contract_kinds: { a: "delivery_contract" },
  });
  await invoke(request, "wbs.create", {
    project_id: row.id,
    kind: "phase",
    title: "Phase A — Architecture vision",
    position: 2,
    meta: { phase_code: "a" },
  });
  const approvalId = await phaseAdvanceApproval(request, row.id, "a");

  await page.goto("/design/adm");
  await page.getByRole("button", { name: "ADM phases" }).click();
  await page
    .locator('label.filter:has-text("Architecture project") select')
    .selectOption({ label: `${row.key} · ${row.name}` });

  await expect(page.locator('[data-testid="adm-phases"]')).toContainText(
    "Phase A — Architecture vision",
  );
  await page.locator('[data-testid="adm-approval-id"]').fill(approvalId);
  // Scope to the phase panel and match the button exactly: the shell's "Advanced" toggle also
  // contains the substring "Advance".
  await page
    .locator('[data-testid="adm-phases"]')
    .getByRole("button", { name: "Advance", exact: true })
    .click();
  await expect(page.locator('[data-testid="adm-notice"]')).toContainText("Refused");
});

test("[four-state][happy] a phase advances when its mandatory artefacts are approved", async ({
  page,
  request,
}) => {
  test.skip(!isDevAuth(), "a phase-advance approval needs a distinct reviewer");
  const title = unique("e2e adm advance project");
  const row = await project(request, title);
  await invoke(request, "architecture.profile_tailor", {
    key: `e2e_adm_advance_${Date.now()}`,
    name: unique("e2e adm advance profile"),
    phase_set: ["preliminary"],
    artifact_requirements: {
      preliminary: ["principles_catalog", "principle_derivation", "principle_realization"],
    },
    contract_kinds: { preliminary: "none" },
  });
  await invoke(request, "wbs.create", {
    project_id: row.id,
    kind: "phase",
    title: "Phase 0 — Preliminary",
    position: 0,
    meta: { phase_code: "preliminary" },
  });
  const profile = await invoke<{ standard: { id: string; key: string }[] }>(
    request,
    "architecture.profile_get",
    {},
  );
  const typeId = (key: string) => {
    const entry = profile.standard.find((standard) => standard.key === key);
    expect(entry, `the seeded standard carries ${key}`).toBeTruthy();
    return entry!.id;
  };
  const document = await invoke<{ id: string }>(request, "documents.compose", {
    title: unique("e2e adm diagram"),
    body: "# Principle derivation\n\nThe relationship between principles and goals.",
    publishable: false,
  });
  const boardId = await completeBoard(request);
  // The preliminary gate validates the approved catalogue against the embedded PF-1 v5
  // snapshot: all 33 AP-01…AP-33 entries with the snapshot's statement, rationale,
  // implications and short_name.
  const principles = principlesSnapshot();
  // Approval refuses an artefact missing the mandatory metadata of the taxonomy (§4) and, for
  // a principles catalogue, its published document plus entries; every piece carries all four.
  const metadata = {
    change_initiative: "the architecture programme",
    purpose: "evidence the preliminary-phase architecture artefacts",
    stakeholders: ["the architecture board"],
    scope: "the delivery programme's architecture repository",
  };
  const pieces: Record<string, unknown>[] = [
    {
      artifact_type_id: typeId("principles_catalog"),
      artifact_kind: "principles_catalog",
      title: unique("e2e principles catalog"),
      ...metadata,
      document_id: document.id,
      meta: { snapshot_sha256: principles.snapshot_sha256 },
      entries: principles.entries.map((entry, position) => ({
        axis_a: entry.id,
        axis_b: entry.short_name,
        value: entry,
        position,
      })),
    },
    {
      artifact_type_id: typeId("principle_derivation"),
      artifact_kind: "diagram",
      title: unique("e2e principle derivation"),
      ...metadata,
      document_id: document.id,
      meta: { viewpoint: "principles to realization" },
    },
    {
      artifact_type_id: typeId("principle_realization"),
      artifact_kind: "diagram",
      title: unique("e2e principle realization"),
      ...metadata,
      document_id: document.id,
      meta: { viewpoint: "principles to realization" },
    },
  ];
  for (const piece of pieces) {
    const created = await invoke<{ id: string; version: number }>(
      request,
      "architecture.artifacts_create",
      {
        project_id: row.id,
        phase_code: "preliminary",
        plateau: "psa",
        ...piece,
      },
    );
    if (piece.artifact_kind === "principles_catalog") {
      // ADMP2.1: a principles catalogue is approved only under an approved, subject-bound
      // architecture-board decision naming that artefact.
      await invoke(request, "architecture.board_decide", {
        body_id: boardId,
        decision: "approved",
        evidence: { subject: "e2e principles catalogue" },
        subject_kind: "artifact",
        subject_id: created.id,
      });
    }
    // AP-03 dual control: the artefact is approved by a distinct approver, never its author.
    await invoke(
      request,
      "architecture.artifacts_approve",
      { id: created.id },
      created.version,
      "reviewer",
    );
  }
  const approvalId = await phaseAdvanceApproval(request, row.id, "preliminary");

  await page.goto("/design/adm");
  await page.getByRole("button", { name: "ADM phases" }).click();
  await page
    .locator('label.filter:has-text("Architecture project") select')
    .selectOption({ label: `${row.key} · ${row.name}` });
  const panel = page.locator('[data-testid="adm-phases"]');
  await expect(panel).toContainText("Phase 0 — Preliminary");
  await page.locator('[data-testid="adm-approval-id"]').fill(approvalId);
  await panel.getByRole("button", { name: "Advance", exact: true }).click();
  await expect(page.locator('[data-testid="adm-notice"]')).toContainText("Phase closed");
  await expect(page.locator('[data-testid="adm-notice"]')).not.toContainText("Refused");

  const phases = await invoke<{
    items: { kind: string; status: string; meta: { phase_code?: string } }[];
  }>(request, "wbs.list", { project_id: row.id });
  const node = phases.items.find((item) => item.kind === "phase");
  expect(node?.meta.phase_code).toBe("preliminary");
  expect(node?.status).toBe("accepted");
});

test("[four-state][empty] an empty tenant gets the honest empty or permission state, never a fixture", async ({
  page,
  context,
  baseURL,
}) => {
  test.skip(!isDevAuth(), "the deployed suite has one principal; the empty tenant is a dev seed");
  const host = new URL(baseURL!).hostname;
  await context.addCookies([{ name: "conveyor_dev", value: "bob", domain: host, path: "/" }]);

  await page.goto("/design/adm");
  await expect(page.locator('[data-testid="adm-screen"]')).toBeVisible();
  // The empty tenant either lacks the read (the server's forbidden panel) or holds no profile
  // (the screen's own empty state); both are honest, neither is a fixture.
  await expect(page.locator('[data-testid="adm-profile"]')).toContainText(
    /no profile|forbidden|permission|allowed/i,
  );
});

// conveyor#1702 D3 — the artefact repository's detail and lifecycle. dev-a holds no tailored
// standard from which to create a real artefact, so the detail is proven against a stubbed
// read while the create refusal is the real server's.
test("@verify=D3.4 the artefact repository opens its lifecycle and the create refusal is verbatim", async ({
  page,
}) => {
  await page.goto("/design/adm");
  await page.getByRole("button", { name: "Artefact repository" }).click();
  await expect(page.getByTestId("adm-artefacts")).toBeVisible();

  await page.getByTestId("create-artifact").click();
  const sheet = page.getByTestId("action-sheet");
  await sheet
    .locator("label.form-row")
    .filter({ hasText: /^phase_code\b/ })
    .locator("input")
    .fill("Preliminary");
  await sheet
    .locator("label.form-row")
    .filter({ hasText: /^plateau\b/ })
    .locator("input")
    .fill("psa");
  await sheet
    .locator("label.form-row")
    .filter({ hasText: /^artifact_kind\b/ })
    .locator("input")
    .fill("catalog");
  await sheet
    .locator("label.form-row")
    .filter({ hasText: /^title\b/ })
    .locator("input")
    .fill("E2E artefact");
  await sheet.getByRole("button", { name: "Invoke" }).click();
  await expect(sheet.locator("p.problem").first()).toContainText("an artefact must name the project");

  const artefact = {
    id: "00000000-0000-4000-8000-0000000e2e01",
    title: "E2E artefact",
    artifact_kind: "catalog",
    phase_code: "Preliminary",
    plateau: "psa",
    status: "draft",
    version: 1,
    artifact_version: 1,
  };
  const output = (body: unknown) => ({
    status: 200,
    contentType: "application/json",
    body: JSON.stringify({ output: body }),
  });
  await page.route("**/api/actions/architecture.repository_search/invocations", (route) =>
    route.fulfill(output({ items: [artefact], next_cursor: null })),
  );
  await page.route("**/api/actions/architecture.artifacts_get/invocations", (route) =>
    route.fulfill(output(artefact)),
  );
  await page.route("**/api/actions/architecture.artifacts_entries/invocations", (route) =>
    route.fulfill(output({ items: [], next_cursor: null })),
  );
  await page.route("**/api/actions/architecture.artifacts_links/invocations", (route) =>
    route.fulfill(output({ items: [], next_cursor: null })),
  );

  await page.goto("/design/adm");
  await page.getByRole("button", { name: "Artefact repository" }).click();
  await page.getByText("E2E artefact").first().click();
  const detail = page.getByTestId("adm-artifact-detail");
  await expect(detail).toContainText("E2E artefact");
  await expect(
    detail
      .getByTestId("record-actions")
      .locator("option", { hasText: "architecture.artifacts_approve" }),
  ).toHaveCount(1);
});
