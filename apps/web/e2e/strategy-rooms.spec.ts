import { expect, test, type Page } from "./fixture";

import { invoke } from "./helpers";

// Merqi Wave E C3 — the three strategy rooms enabled from the S2 floor of the building directory:
// Business Model Canvas at `/strategy/business-model-canvas`, Operating Model at
// `/strategy/operating-model` and Go-To-Market at `/strategy/go-to-market`. Each room reads the
// real `strategy.set_get` (by id), `models.list` (model artefacts), the room's strategic category
// from `strategy.artefact_list` / `strategy.artefact_get` (with structure, document id, version
// and body), the tenant's ICP profiles from `strategy.icp_list` / `strategy.icp_get` and the
// profiling read `strategy.icp_match` (showing the server's measured:false / unmeasured state
// verbatim, never inventing a score), the tenant's strategy sets from `strategy.set_list` for the
// picker, and on Go-To-Market `campaign.list`. The honest panel names the boundary that remains
// outside the screen (claim and brand approval stay human acts).

async function stubAction(page: Page, name: string, status: number, body: unknown) {
  await page.route(`**/api/actions/${name}/invocations`, (route) =>
    route.fulfill({
      status,
      contentType: status === 200 ? "application/json" : "application/problem+json",
      body: JSON.stringify(body),
    }),
  );
}

const PROFILE_ID = "00000000-0000-0000-0000-0000000000a1";

const ICP_PROFILE = {
  id: PROFILE_ID,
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
      icp_profile_id: PROFILE_ID,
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
      icp_profile_id: PROFILE_ID,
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

const ICP_MATCH_UNMEASURED = {
  icp_profile_id: PROFILE_ID,
  strategy_set_id: ICP_PROFILE.strategy_set_id,
  measured: false,
  evidence_state: "unmeasured",
  evidence_document_id: null,
  evidence_title: null,
  evidence_segments: [],
  evidence_fit_signals: [],
  matched_segment_names: [],
  matched_fit_signals: [],
  unmeasured_reason: "no analyse.icp evidence document exists in this tenant",
  claim_ids: [],
  approved_claim_ids: [],
  persona_count: 1,
  segment_count: 1,
};

test("[four-state][empty] an empty strategy room says so, never a fixture", async ({ page }) => {
  const artefactInputs: Record<string, unknown>[] = [];
  await page.route("**/api/actions/strategy.artefact_list/invocations", async (route) => {
    const body = route.request().postDataJSON() as { input?: Record<string, unknown> };
    artefactInputs.push(body.input ?? {});
    await route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({ output: { items: [] } }),
    });
  });
  await stubAction(page, "models.list", 200, { output: { items: [] } });
  await stubAction(page, "campaign.list", 200, { output: { items: [] } });
  await stubAction(page, "strategy.icp_list", 200, { output: { items: [] } });
  await stubAction(page, "strategy.set_list", 200, { output: { items: [] } });

  await page.goto("/strategy/business-model-canvas");
  await expect(page.getByTestId("strategy-screen")).toBeVisible();
  await expect(page.getByRole("heading", { name: "Business Model Canvas" })).toBeVisible();
  await expect(page.getByTestId("strategy-set-idle")).toContainText(
    "Enter a strategy set id to read its positioning, ICP, personas, messaging, claims and brand identity.",
  );
  await expect(page.getByTestId("strategy-models-empty")).toContainText(
    "No architecture model exists in this tenant.",
  );
  await expect(page.getByTestId("strategy-artefacts-empty")).toContainText(
    "No business-model-canvas artefact exists in this tenant.",
  );
  await expect(page.getByTestId("strategy-icp-profiles-empty")).toContainText(
    "No ICP profile exists in this tenant.",
  );
  await expect(page.getByTestId("strategy-sets-empty")).toContainText(
    "No strategy set exists in this tenant.",
  );
  await expect(page.getByTestId("strategy-honest")).toContainText(
    "remains a human act outside this screen",
  );
  await expect(page.getByTestId("strategy-honest")).not.toContainText(
    "No dedicated business-model-canvas action",
  );
  // The room asks the closed list schema for its own category.
  expect(artefactInputs.some((input) => input.category === "business-model-canvas")).toBe(true);
  expect(artefactInputs.every((input) => input.category === "business-model-canvas")).toBe(true);
  await expect(page.locator(".problem")).toHaveCount(0);

  await page.goto("/strategy/go-to-market");
  await expect(page.getByRole("heading", { name: "Go-To-Market" })).toBeVisible();
  await expect(page.getByTestId("strategy-gtm-campaigns-empty")).toContainText(
    "No campaign anchors a GTM plan in this tenant.",
  );
  await expect(page.getByTestId("strategy-artefacts-empty")).toContainText(
    "No go-to-market artefact exists in this tenant.",
  );
});

test("[four-state][error] a failed strategy read is the error panel, with a retry", async ({
  page,
}) => {
  await stubAction(page, "models.list", 200, { output: { items: [] } });
  await stubAction(page, "campaign.list", 200, { output: { items: [] } });
  await stubAction(page, "strategy.artefact_list", 500, {
    detail: "forced artefacts by the spec",
  });
  await stubAction(page, "strategy.icp_list", 500, { detail: "forced icp by the spec" });
  await stubAction(page, "strategy.set_get", 500, { detail: "forced by the spec" });
  await stubAction(page, "strategy.set_list", 200, { output: { items: [] } });

  await page.goto("/strategy/business-model-canvas");
  const artefacts = page.getByTestId("strategy-artefacts");
  await expect(artefacts.locator("div.panel.problem[role=alert]")).toBeVisible();
  await expect(artefacts.getByRole("heading", { name: "That did not load" })).toBeVisible();
  await expect(artefacts).toContainText("forced artefacts by the spec");
  await expect(artefacts.getByRole("button", { name: "Try again" })).toBeVisible();

  const profiles = page.getByTestId("strategy-icp-profiles");
  await expect(profiles.locator("div.panel.problem[role=alert]")).toBeVisible();
  await expect(profiles).toContainText("forced icp by the spec");

  await page
    .getByTestId("strategy-set-lookup")
    .getByLabel("Strategy set id", { exact: true })
    .fill("00000000-0000-0000-0000-000000000001");
  await page.getByTestId("strategy-set-read").click();
  const lookup = page.getByTestId("strategy-set-lookup");
  await expect(lookup.locator("div.panel.problem[role=alert]")).toBeVisible();
  await expect(lookup.getByRole("heading", { name: "That did not load" })).toBeVisible();
  await expect(lookup).toContainText("forced by the spec");
  await expect(lookup.getByRole("button", { name: "Try again" })).toBeVisible();
});

test("@verify=C3UI.3 [four-state][happy] the three strategy rooms read the real strategy set, its claims and models, the strategy artefacts and the ICP profiling read", async ({
  page,
  request,
}) => {
  const stamp = `${Date.now()}-${Math.floor(Math.random() * 1000)}`;
  const title = `Strategy room set ${stamp}`;
  const marker = `positioning marker ${stamp}`;
  const set = await invoke<{ id: string; title: string; subject: string }>(
    request,
    "strategy.set_create",
    {
      subject: "conveyor",
      title,
      positioning: { text: marker },
      icp: { segment: "operator teams" },
      personas: [{ name: "Buyer" }],
      messaging: { headline: "the work, not the workflow" },
    },
  );
  const modelTitle = `Strategy room model ${stamp}`;
  await invoke(request, "models.create", {
    title: modelTitle,
    language: "archimate",
    language_version: "3.2",
  });
  const artefactTitle = `Canvas artefact ${stamp}`;
  const artefact = await invoke<{
    id: string;
    document_id: string;
    document_version: number;
    structure: { blocks?: string[] };
  }>(request, "strategy.artefact_set", {
    strategy_set_id: set.id,
    category: "business-model-canvas",
    title: artefactTitle,
    body: `# ${artefactTitle}\n\ncanvas body marker ${stamp}`,
    structure: { blocks: ["customer_segments", "value_propositions"] },
  });

  await stubAction(page, "campaign.list", 200, { output: { items: [] } });
  await stubAction(page, "strategy.set_list", 200, {
    output: {
      items: [
        {
          id: set.id,
          subject: set.subject,
          title: set.title,
          document_id: "00000000-0000-0000-0000-0000000000f9",
          document_version: 1,
          programme_id: null,
          portfolio_id: null,
          version: 1,
          created_at: "2026-12-22T00:00:00Z",
          updated_at: "2026-12-22T00:00:00Z",
        },
      ],
    },
  });
  await stubAction(page, "strategy.icp_list", 200, {
    output: { items: [ICP_PROFILE] },
  });
  await stubAction(page, "strategy.icp_get", 200, { output: ICP_DETAIL });
  let matchInput: Record<string, unknown> = {};
  await page.route("**/api/actions/strategy.icp_match/invocations", async (route) => {
    const body = route.request().postDataJSON() as { input?: Record<string, unknown> };
    matchInput = body.input ?? {};
    await route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({ output: ICP_MATCH_UNMEASURED }),
    });
  });

  await page.goto("/strategy/business-model-canvas");
  await expect(page.getByRole("heading", { name: "Business Model Canvas" })).toBeVisible();
  await expect(page.getByTestId("strategy-models-table")).toContainText(modelTitle);
  await expect(page.getByTestId("strategy-sets-table")).toContainText(title);
  await page
    .getByTestId("strategy-set-lookup")
    .getByLabel("Strategy set id", { exact: true })
    .fill(set.id);
  await page.getByTestId("strategy-set-read").click();
  const detail = page.getByTestId("strategy-set-detail");
  await expect(detail).toContainText(title);
  await expect(detail).toContainText("conveyor");
  await expect(page.getByTestId("strategy-positioning")).toContainText(marker);
  await expect(page.getByTestId("strategy-claims-empty")).toContainText(
    "No claim recorded on this strategy set.",
  );
  await expect(page.getByTestId("strategy-brand-identity-empty")).toContainText(
    "No brand identity recorded on this strategy set.",
  );

  // The business-model-canvas artefact is listed by category with structure/title/document/version.
  const artefactRow = page
    .getByTestId("strategy-artefacts-table")
    .getByRole("row")
    .filter({ hasText: artefactTitle });
  await expect(artefactRow).toContainText("business-model-canvas");
  await expect(artefactRow).toContainText(artefact.document_id);
  await expect(artefactRow).toContainText("customer_segments");
  await artefactRow.getByTestId("strategy-artefact-read").click();
  const artefactDetail = page.getByTestId("strategy-artefact-detail");
  await expect(artefactDetail).toContainText(artefactTitle);
  await expect(page.getByTestId("strategy-artefact-document-id")).toContainText(
    artefact.document_id,
  );
  await expect(page.getByTestId("strategy-artefact-document-version")).toContainText(
    String(artefact.document_version),
  );
  await expect(page.getByTestId("strategy-artefact-structure")).toContainText(
    "customer_segments",
  );
  await expect(page.getByTestId("strategy-artefact-body")).toContainText("canvas body marker");

  // ICP profiles list, read personas/segments, and the match read states measured:false.
  const profileRow = page
    .getByTestId("strategy-icp-profiles-table")
    .getByRole("row")
    .filter({ hasText: "Operator teams" });
  await expect(profileRow).toContainText("Operations leaders running governed delivery");
  await profileRow.getByTestId("strategy-icp-open").click();
  await expect(page.getByTestId("strategy-icp-detail")).toContainText("Operator teams");
  await expect(page.getByTestId("strategy-icp-personas")).toContainText("Buyer");
  await expect(page.getByTestId("strategy-icp-segments")).toContainText("Mid-market");
  await page.getByTestId("strategy-icp-match-read").click();
  const unmeasured = page.getByTestId("strategy-icp-match-unmeasured");
  await expect(unmeasured).toBeVisible();
  await expect(page.getByTestId("strategy-icp-match-measured-flag")).toHaveText(
    "measured: false",
  );
  await expect(page.getByTestId("strategy-icp-match-evidence-state")).toContainText("unmeasured");
  await expect(page.getByTestId("strategy-icp-match-reason")).toContainText(
    "no analyse.icp evidence document exists in this tenant",
  );
  // The closed match input sends only the profile id — never a caller-supplied score or metric.
  expect(Object.keys(matchInput)).toEqual(["icp_profile_id"]);
  expect(matchInput.icp_profile_id).toBe(PROFILE_ID);

  await page.goto("/strategy/operating-model");
  await expect(page.getByRole("heading", { name: "Operating Model" })).toBeVisible();
  await expect(page.getByTestId("strategy-honest")).toContainText(
    "remains a human act outside this screen",
  );
  await expect(page.getByTestId("strategy-artefacts")).toBeVisible();
  await expect(page.getByTestId("strategy-icp-profiles-table")).toContainText("Operator teams");

  await page.goto("/strategy/go-to-market");
  await expect(page.getByRole("heading", { name: "Go-To-Market" })).toBeVisible();
  await expect(page.getByTestId("strategy-gtm-campaigns")).toBeVisible();
  await expect(page.getByTestId("strategy-artefacts")).toBeVisible();
});

test("[four-state][refusal] a refused strategy read shows the server's sentence verbatim", async ({
  page,
}) => {
  await stubAction(page, "models.list", 200, { output: { items: [] } });
  await stubAction(page, "campaign.list", 403, {
    status: 403,
    type: "action-forbidden",
    detail: 'the caller\'s role does not hold the scopes "campaign.list" declares',
  });
  await stubAction(page, "strategy.artefact_list", 403, {
    status: 403,
    type: "action-forbidden",
    detail: 'the caller\'s role does not hold the scopes "strategy.artefact_list" declares',
  });
  await stubAction(page, "strategy.icp_list", 403, {
    status: 403,
    type: "action-forbidden",
    detail: 'the caller\'s role does not hold the scopes "strategy.icp_list" declares',
  });
  await stubAction(page, "strategy.set_get", 404, {
    status: 404,
    type: "not_found",
    detail: "no such strategy set in this tenant",
  });
  await stubAction(page, "strategy.set_list", 200, { output: { items: [] } });

  await page.goto("/strategy/business-model-canvas");
  await expect(page.getByTestId("strategy-artefacts-error")).toContainText(
    'Refused · 403: ' + 'the caller\'s role does not hold the scopes "strategy.artefact_list" declares' + ' [action-forbidden]',
  );
  await expect(page.getByTestId("strategy-icp-profiles-error")).toContainText(
    'Refused · 403: ' + 'the caller\'s role does not hold the scopes "strategy.icp_list" declares' + ' [action-forbidden]',
  );
  await page
    .getByTestId("strategy-set-lookup")
    .getByLabel("Strategy set id", { exact: true })
    .fill("00000000-0000-0000-0000-000000000002");
  await page.getByTestId("strategy-set-read").click();
  await expect(page.getByTestId("strategy-set-refusal")).toContainText(
    "strategy.set_get refused: 404: no such strategy set in this tenant",
  );

  await page.goto("/strategy/go-to-market");
  await expect(page.getByTestId("strategy-gtm-campaigns-error")).toContainText(
    'Refused · 403: ' + 'the caller\'s role does not hold the scopes "campaign.list" declares' + ' [action-forbidden]',
  );
});

test("[four-state][refusal] a refused artefact detail and ICP match show the server's sentence verbatim", async ({
  page,
}) => {
  await stubAction(page, "models.list", 200, { output: { items: [] } });
  await stubAction(page, "campaign.list", 200, { output: { items: [] } });
  await stubAction(page, "strategy.artefact_list", 200, {
    output: {
      items: [
        {
          id: "00000000-0000-0000-0000-0000000000f1",
          strategy_set_id: "00000000-0000-0000-0000-0000000000b1",
          category: "business-model-canvas",
          title: "Canvas row",
          document_id: "00000000-0000-0000-0000-0000000000f2",
          document_version: 1,
          structure: {},
          claim_ids: [],
          body: null,
          version: 1,
          created_at: "2026-12-22T00:00:00Z",
          updated_at: "2026-12-22T00:00:00Z",
        },
      ],
    },
  });
  await stubAction(page, "strategy.artefact_get", 404, {
    status: 404,
    type: "not_found",
    detail: "no such strategy artefact in this tenant",
  });
  await stubAction(page, "strategy.icp_list", 200, { output: { items: [ICP_PROFILE] } });
  await stubAction(page, "strategy.icp_get", 200, { output: ICP_DETAIL });
  await stubAction(page, "strategy.set_list", 200, { output: { items: [] } });
  // The match read answers the handler's own 404 sentence (strategy_icp_match returns
  // resource_not_found("such ICP profile") for a profile that no longer exists).
  await stubAction(page, "strategy.icp_match", 404, {
    status: 404,
    type: "not_found",
    detail: "no such ICP profile in this tenant",
  });

  await page.goto("/strategy/business-model-canvas");
  await page.getByTestId("strategy-artefact-read").click();
  await expect(page.getByTestId("strategy-artefact-refusal")).toContainText(
    "strategy.artefact_get refused: 404: no such strategy artefact in this tenant",
  );

  await page.getByTestId("strategy-icp-open").click();
  await expect(page.getByTestId("strategy-icp-detail")).toContainText("Operator teams");
  await page.getByTestId("strategy-icp-match-read").click();
  await expect(page.getByTestId("strategy-icp-match-refusal")).toContainText(
    "strategy.icp_match refused: 404: no such ICP profile in this tenant",
  );
});
