import { expect, test } from "./fixture";

// @verify=R10.1 conveyor#3423 — the six research console destinations mount, read through the
// registered research.* actions and render their tables, with an honest empty state and the
// server's problem verbatim on a refusal.
// @verify=R10.2 conveyor#3423 — the evidence screen renders the claim trace: claim → evidence
// → source → document hash, from research.claim_trace.

const output = (body: unknown) => ({
  status: 200,
  contentType: "application/json",
  body: JSON.stringify({ output: body }),
});

const CLAIM_ID = "00000000-0000-4000-8000-000000000a01";
const EVIDENCE_ID = "00000000-0000-4000-8000-000000000b01";
const SOURCE_ID = "00000000-0000-4000-8000-000000000c01";
const DOCUMENT_ID = "00000000-0000-4000-8000-000000000d01";
const DOCUMENT_HASH = "dddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddd";
const EVIDENCE_HASH = "eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee";

const CLAIM = {
  id: CLAIM_ID,
  protocol_version_id: null,
  kind: "finding",
  statement: "Adults presenting with chronic cough benefit from a structured review.",
  assertion_basis: "explicit",
  basis_text: "Review of the included trials.",
  interpretation_state: null,
  content_hash: "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
  state: "accepted",
  proposed_by: null,
  proposed_by_kind: "user",
  version: 1,
  created_at: "2026-12-20T09:00:00Z",
  updated_at: "2026-12-20T10:00:00Z",
};

const EVIDENCE = {
  id: EVIDENCE_ID,
  research_source_id: SOURCE_ID,
  document_id: DOCUMENT_ID,
  source_id: null,
  passage_id: null,
  locator: "p. 4, para 2",
  selector: {},
  quote: "A structured review reduced time to diagnosis.",
  content_hash: EVIDENCE_HASH,
  rights: {},
  meta: {},
  captured_by: null,
  created_at: "2026-12-20T09:30:00Z",
};

const TRACE = {
  claim: CLAIM,
  resolvable: true,
  evidence: [
    {
      link_id: "00000000-0000-4000-8000-000000000e01",
      relation: "supports",
      note: "the primary citation",
      evidence: EVIDENCE,
      resolution: {
        document_hash: DOCUMENT_HASH,
        research_source_hash: null,
        resolved_hash: DOCUMENT_HASH,
        resolves: true,
      },
    },
  ],
  cited_by: [],
};

test("@verify=R10.2 the evidence screen renders the claim trace: claim, evidence, source, document hash", async ({
  page,
}) => {
  await page.route("**/api/actions/research.claim_list/invocations", (route) =>
    route.fulfill(output({ claims: [CLAIM] })),
  );
  await page.route("**/api/actions/research.evidence_list/invocations", (route) =>
    route.fulfill(output({ evidence: [EVIDENCE] })),
  );
  await page.route("**/api/actions/research.observation_list/invocations", (route) =>
    route.fulfill(output({ observations: [] })),
  );
  await page.route("**/api/actions/research.claim_trace/invocations", (route) =>
    route.fulfill(output(TRACE)),
  );

  await page.goto(`/research/evidence?claim=${CLAIM_ID}`);
  await expect(page.getByRole("heading", { name: "Research evidence" })).toBeVisible();
  await expect(page.getByTestId("research-evidence-screen")).toBeVisible();

  const trace = page.getByTestId("research-claim-trace");
  await expect(trace).toBeVisible();
  await expect(page.getByTestId("research-trace-claim")).toContainText(
    "Adults presenting with chronic cough benefit from a structured review.",
  );
  const link = page.getByTestId("research-trace-evidence").first();
  await expect(link).toContainText("supports");
  await expect(link).toContainText("A structured review reduced time to diagnosis.");
  await expect(link).toContainText("p. 4, para 2");
  await expect(link).toContainText(EVIDENCE_HASH);
  await expect(page.getByTestId("research-trace-source")).toContainText(SOURCE_ID);
  await expect(page.getByTestId("research-trace-document-hash")).toContainText(DOCUMENT_ID);
  await expect(page.getByTestId("research-trace-document-hash")).toContainText(DOCUMENT_HASH);
});

test("@verify=R10.1 the protocols screen lists protocols from research.protocol_list", async ({
  page,
}) => {
  await page.route("**/api/actions/research.protocol_list/invocations", (route) =>
    route.fulfill(
      output({
        protocols: [
          {
            id: "00000000-0000-4000-8000-000000000f01",
            key: "ahtapol-hta",
            title: "AHTAPol HTA protocol",
            description: "HTA review protocol",
            project_id: null,
            status: "draft",
            meta: {},
            version: 1,
            created_at: "2026-12-20T09:00:00Z",
            updated_at: "2026-12-20T09:00:00Z",
          },
        ],
      }),
    ),
  );

  await page.route("**/api/actions/research.protocol_get/invocations", (route) =>
    route.fulfill(
      output({
        protocol: {
          id: "00000000-0000-4000-8000-000000000f01",
          key: "ahtapol-hta",
          title: "AHTAPol HTA protocol",
          description: "HTA review protocol",
          project_id: null,
          status: "draft",
          meta: {},
          version: 1,
          created_at: "2026-12-20T09:00:00Z",
          updated_at: "2026-12-20T09:00:00Z",
        },
        locked_version: null,
        version: null,
        versions: [],
      }),
    ),
  );
  await page.route("**/api/actions/research.pack_list/invocations", (route) =>
    route.fulfill(output({ packs: [] })),
  );

  await page.goto("/research/protocols");
  await expect(page.getByRole("heading", { name: "Research protocols" })).toBeVisible();
  const table = page.getByTestId("research-protocols-table");
  await expect(table).toContainText("AHTAPol HTA protocol");
  await expect(table).toContainText("ahtapol-hta");
  await expect(table).toContainText("draft");
  await expect(page.getByTestId("research-profile-panel")).toContainText(
    "Enter a profile key to load the profile version.",
  );
});

test("@verify=R10.1 the six research routes mount with their headings and honest empty states", async ({
  page,
}) => {
  await page.route("**/api/actions/research.protocol_list/invocations", (route) =>
    route.fulfill(output({ protocols: [] })),
  );
  await page.route("**/api/actions/research.pack_list/invocations", (route) =>
    route.fulfill(output({ packs: [] })),
  );
  await page.route("**/api/actions/research.screen_policy_get/invocations", (route) =>
    route.fulfill(output({ policy: null })),
  );
  await page.route("**/api/actions/research.analysis_get/invocations", (route) =>
    route.fulfill(output({ spec: null, run: null, runs: [] })),
  );
  await page.route("**/api/actions/research.output_get/invocations", (route) =>
    route.fulfill(output({ output: null, outputs: [] })),
  );
  await page.route("**/api/actions/research.import_get/invocations", (route) =>
    route.fulfill(output({ batch: null, records: [], batches: [] })),
  );
  await page.route("**/api/actions/research.claim_list/invocations", (route) =>
    route.fulfill(output({ claims: [] })),
  );
  await page.route("**/api/actions/research.evidence_list/invocations", (route) =>
    route.fulfill(output({ evidence: [] })),
  );
  await page.route("**/api/actions/research.observation_list/invocations", (route) =>
    route.fulfill(output({ observations: [] })),
  );

  const routes: [string, string, string][] = [
    ["/research/protocols", "Research protocols", "research-protocols-screen"],
    ["/research/corpus", "Research corpus", "research-corpus-screen"],
    ["/research/screening", "Research screening", "research-screening-screen"],
    ["/research/evidence", "Research evidence", "research-evidence-screen"],
    ["/research/analysis", "Research analysis", "research-analysis-screen"],
    ["/research/outputs", "Research outputs", "research-outputs-screen"],
  ];
  for (const [route, heading, testId] of routes) {
    await page.goto(route);
    await expect(page.getByRole("heading", { name: heading, level: 1 })).toBeVisible();
    await expect(page.getByTestId(testId)).toBeVisible();
  }
  // R18-E: literal visits so the web-coverage gate sees the corpus and screening routes.
  await page.goto("/research/corpus");
  await expect(page.getByRole("heading", { name: "Research corpus", level: 1 })).toBeVisible();
  await expect(page.getByTestId("research-corpus-screen")).toBeVisible();
  await page.goto("/research/screening");
  await expect(page.getByRole("heading", { name: "Research screening", level: 1 })).toBeVisible();
  await expect(page.getByTestId("research-screening-screen")).toBeVisible();

  await page.goto("/research/protocols");
  await expect(page.getByTestId("research-protocols-table")).toContainText(
    "No research protocols are registered in this tenant.",
  );
  await page.goto("/research/analysis");
  await expect(page.getByTestId("research-analysis-runs")).toContainText(
    "No research analysis runs are recorded.",
  );
  await page.goto("/research/outputs");
  await expect(page.getByTestId("research-outputs-table")).toContainText(
    "No research outputs are recorded.",
  );
});

test("@verify=R16.3 the business research screen exposes the strategy research citation links", async ({
  page,
}) => {
  const strategyClaimId = "00000000-0000-4000-8000-000000000a11";
  const brandFactId = "00000000-0000-4000-8000-000000000a12";
  const researchClaimId = "00000000-0000-4000-8000-000000000a13";

  await page.route("**/api/actions/strategy.claim_research/invocations", (route) =>
    route.fulfill(
      output({
        id: strategyClaimId,
        text: "Enterprise buyers prefer annual billing.",
        status: "draft",
        research: [
          {
            strategy_claim_id: strategyClaimId,
            research_claim_id: researchClaimId,
            kind: "finding",
            statement: "Annual billing improves retention.",
            state: "accepted",
            evidence_id: "00000000-0000-4000-8000-000000000b12",
            relation: "supports",
            created_at: "2026-12-20T09:00:00Z",
          },
        ],
      }),
    ),
  );
  await page.route("**/api/actions/strategy.brand_fact_research/invocations", (route) =>
    route.fulfill(
      output({
        cites: [
          {
            strategy_brand_fact_id: brandFactId,
            research_claim_id: researchClaimId,
            kind: "finding",
            statement: "Annual billing improves retention.",
            state: "accepted",
            evidence_id: null,
            relation: "supports",
            created_at: "2026-12-20T09:00:00Z",
          },
        ],
      }),
    ),
  );
  await page.route("**/api/actions/strategy.claim_by_research/invocations", (route) =>
    route.fulfill(
      output({
        claims: [
          {
            id: strategyClaimId,
            strategy_set_id: "00000000-0000-4000-8000-000000000a14",
            subject: "pricing",
            set_title: "Pricing strategy",
            text: "Enterprise buyers prefer annual billing.",
            status: "draft",
            approval_id: null,
            approved_by: null,
            approved_version: null,
            approved_at: null,
            research_claim_id: researchClaimId,
            research_claim_state: "accepted",
            evidence_id: null,
            relation: "supports",
            created_at: "2026-12-20T09:00:00Z",
          },
        ],
      }),
    ),
  );
  await page.route("**/api/actions/strategy.brand_fact_by_research/invocations", (route) =>
    route.fulfill(
      output({
        brand_facts: [
          {
            citation_id: "00000000-0000-4000-8000-000000000a15",
            id: brandFactId,
            strategy_set_id: "00000000-0000-4000-8000-000000000a14",
            subject: "pricing",
            set_title: "Pricing strategy",
            brand_facts: {
              palette: ["#0b3d2e", "#f4f1e8"],
              typography: ["Inter"],
              voice: { required_terms: ["traceable"], forbidden_terms: ["hype"] },
            },
            provenance: { source: "caller" },
            recorded_by: null,
            recorded_at: "2026-12-20T09:00:00Z",
            identity_id: null,
            status: "draft",
            approval_id: null,
            approved_by: null,
            approved_version: null,
            approved_at: null,
            research_claim_id: researchClaimId,
            research_claim_state: "accepted",
            evidence_id: null,
            relation: "supports",
            created_at: "2026-12-20T09:00:00Z",
          },
        ],
      }),
    ),
  );

  await page.goto("/research/business");
  await expect(page.getByRole("heading", { name: "Business research", level: 1 })).toBeVisible();
  await expect(page.getByTestId("research-business-screen")).toBeVisible();

  await page.getByTestId("research-business-claim-id").fill(strategyClaimId);
  await page.getByTestId("research-business-claim-load").click();
  await expect(page.getByTestId("research-business-claim-citations-table")).toContainText(
    "Annual billing improves retention.",
  );
  await expect(page.getByTestId("research-business-claim-citations-table")).toContainText("accepted");

  await page.getByTestId("research-business-brand-fact-id").fill(brandFactId);
  await page.getByTestId("research-business-brand-load").click();
  await expect(page.getByTestId("research-business-brand-citations-table")).toContainText(
    "Annual billing improves retention.",
  );

  await page.getByTestId("research-business-research-claim-id").fill(researchClaimId);
  await page.getByTestId("research-business-research-claim-load").click();
  await expect(page.getByTestId("research-business-claim-by-research-table")).toContainText(
    "Enterprise buyers prefer annual billing.",
  );
  const brandByResearch = page.getByTestId("research-business-brand-by-research-table");
  await expect(brandByResearch).toContainText(brandFactId);
  await expect(brandByResearch).toContainText("Pricing strategy");
  await expect(brandByResearch).toContainText("palette: #0b3d2e, #f4f1e8");
  await expect(brandByResearch).toContainText("typography: Inter");
  await expect(brandByResearch).toContainText("required terms: traceable");
  await expect(brandByResearch).toContainText("forbidden terms: hype");
  await expect(brandByResearch).not.toContainText("Annual billing is the default term.");
  await expect(page.locator(".problem")).toHaveCount(0);
});

test("an auto-selected claim with an unresolved trace leaves the evidence lists rendered", async ({
  page,
}) => {
  await page.route("**/api/actions/research.claim_list/invocations", (route) =>
    route.fulfill(output({ claims: [CLAIM] })),
  );
  await page.route("**/api/actions/research.evidence_list/invocations", (route) =>
    route.fulfill(output({ evidence: [EVIDENCE] })),
  );
  await page.route("**/api/actions/research.observation_list/invocations", (route) =>
    route.fulfill(output({ observations: [] })),
  );
  await page.route("**/api/actions/research.claim_trace/invocations", (route) =>
    route.fulfill({
      status: 422,
      contentType: "application/problem+json",
      body: JSON.stringify({
        type: "claim_unresolved_evidence",
        title: "Unprocessable Entity",
        status: 422,
        detail: "the claim links no evidence and is not an expert assertion",
      }),
    }),
  );

  await page.goto("/research/evidence");
  await expect(page.getByRole("heading", { name: "Research evidence" })).toBeVisible();
  await expect(page.getByTestId("research-claims-table")).toContainText(
    "Adults presenting with chronic cough benefit from a structured review.",
  );
  await expect(page.getByTestId("research-evidence-table")).toContainText(EVIDENCE_HASH);
  const trace = page.getByTestId("research-claim-trace");
  await expect(trace).toContainText(
    "The selected claim's trace is unavailable: the claim links no evidence and is not an expert assertion",
  );
  await expect(page.locator(".problem")).toHaveCount(0);
});

test("an explicitly requested claim whose trace fails shows an inline error and keeps the lists", async ({
  page,
}) => {
  await page.route("**/api/actions/research.claim_list/invocations", (route) =>
    route.fulfill(output({ claims: [CLAIM] })),
  );
  await page.route("**/api/actions/research.evidence_list/invocations", (route) =>
    route.fulfill(output({ evidence: [EVIDENCE] })),
  );
  await page.route("**/api/actions/research.observation_list/invocations", (route) =>
    route.fulfill(output({ observations: [] })),
  );
  await page.route("**/api/actions/research.claim_trace/invocations", (route) =>
    route.fulfill({
      status: 422,
      contentType: "application/problem+json",
      body: JSON.stringify({
        type: "claim_unresolved_evidence",
        title: "Unprocessable Entity",
        status: 422,
        detail: "the claim links no evidence and is not an expert assertion",
      }),
    }),
  );

  await page.goto(`/research/evidence?claim=${CLAIM_ID}`);
  await expect(page.getByRole("heading", { name: "Research evidence" })).toBeVisible();
  await expect(page.getByTestId("research-trace-error")).toContainText(
    "the claim links no evidence and is not an expert assertion",
  );
  await expect(page.getByTestId("research-claims-table")).toContainText(
    "Adults presenting with chronic cough benefit from a structured review.",
  );
  await expect(page.getByTestId("research-evidence-table")).toContainText(EVIDENCE_HASH);
  await expect(page.getByTestId("research-claim-trace")).toBeVisible();
  await expect(page.getByTestId("research-evidence-table")).toBeVisible();
  await expect(page.locator(".problem")).toHaveCount(1);
});

test("a refused research.protocol_list read renders the problem panel verbatim", async ({
  page,
}) => {
  await page.route("**/api/actions/research.protocol_list/invocations", (route) =>
    route.fulfill({
      status: 403,
      contentType: "application/problem+json",
      body: JSON.stringify({
        title: "Forbidden",
        status: 403,
        detail: "research.protocol_list is not available for this role",
      }),
    }),
  );

  await page.goto("/research/protocols");
  await expect(page.getByTestId("research-protocols-screen")).toBeVisible();
  await expect(page.locator(".problem")).toContainText(
    "research.protocol_list is not available for this role",
  );
});
