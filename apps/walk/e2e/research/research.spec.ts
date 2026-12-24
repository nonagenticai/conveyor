import { expect, test } from "@playwright/test";

// R10 (conveyor#3423) — the walk parity for the research room: the six research destinations
// mount, read through the registered research.* actions and render their tables, with no
// problem panel. Reads are served by the action endpoints.

function output(body: unknown) {
  return {
    status: 200,
    contentType: "application/json",
    body: JSON.stringify({ output: body }),
  };
}

const CLAIM = {
  id: "00000000-0000-4000-8000-000000000a01",
  kind: "finding",
  statement: "Adults presenting with chronic cough benefit from a structured review.",
  state: "accepted",
  interpretation_state: null,
  created_at: "2026-12-20T09:00:00Z",
};

const EVIDENCE = {
  id: "00000000-0000-4000-8000-000000000b01",
  research_source_id: "00000000-0000-4000-8000-000000000c01",
  document_id: "00000000-0000-4000-8000-000000000d01",
  locator: "p. 4, para 2",
  quote: "A structured review reduced time to diagnosis.",
  content_hash: "eeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeeee",
};

test("the research protocols destination lists the protocol register", async ({ page }) => {
  await page.route("**/api/actions/research.protocol_list/invocations", (route) =>
    route.fulfill(
      output({
        protocols: [
          {
            id: "00000000-0000-4000-8000-000000000f01",
            key: "ahtapol-hta",
            title: "AHTAPol HTA protocol",
            status: "draft",
            updated_at: "2026-12-20T09:00:00Z",
          },
        ],
      }),
    ),
  );
  await page.route("**/api/actions/research.pack_list/invocations", (route) =>
    route.fulfill(output({ packs: [] })),
  );
  await page.goto("/research/protocols");
  await expect(page.getByRole("heading", { name: "Research protocols", level: 1 })).toBeVisible();
  await expect(page.getByTestId("walk-research-protocols-table")).toContainText("ahtapol-hta");
  await expect(page.locator(".problem")).toHaveCount(0);
});

test("the research evidence destination renders the claim trace with the document hash", async ({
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
    route.fulfill(
      output({
        claim: CLAIM,
        resolvable: true,
        evidence: [
          {
            link_id: "00000000-0000-4000-8000-000000000e01",
            relation: "supports",
            note: "",
            evidence: EVIDENCE,
            resolution: {
              document_hash: "dddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddd",
              research_source_hash: null,
              resolved_hash: "dddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddd",
              resolves: true,
            },
          },
        ],
        cited_by: [],
      }),
    ),
  );
  await page.route("**/api/actions/research.evidence_get/invocations", (route) =>
    route.fulfill(output(EVIDENCE)),
  );
  await page.goto("/research/evidence");
  await expect(page.getByRole("heading", { name: "Research evidence", level: 1 })).toBeVisible();
  const trace = page.getByTestId("walk-research-evidence-trace-evidence");
  await expect(trace).toContainText("supports");
  await expect(trace).toContainText("dddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddddd");
  await expect(page.locator(".problem")).toHaveCount(0);
});

test("the screening destination renders the PRISMA identification counts from research.flow", async ({
  page,
}) => {
  await page.route("**/api/actions/research.screen_policy_get/invocations", (route) =>
    route.fulfill(output({ policy: null })),
  );
  await page.route("**/api/actions/research.protocol_list/invocations", (route) =>
    route.fulfill(
      output({
        protocols: [
          {
            id: "00000000-0000-4000-8000-000000000f05",
            key: "ahtapol-hta",
            title: "AHTAPol HTA protocol",
            status: "locked",
          },
        ],
      }),
    ),
  );
  await page.route("**/api/actions/research.protocol_get/invocations", (route) =>
    route.fulfill(
      output({
        protocol: {
          id: "00000000-0000-4000-8000-000000000f05",
          key: "ahtapol-hta",
          title: "AHTAPol HTA protocol",
          status: "locked",
        },
        locked_version: { id: "00000000-0000-4000-8000-000000000f06" },
        version: null,
        versions: [],
      }),
    ),
  );
  await page.route("**/api/actions/research.screen_queue/invocations", (route) =>
    route.fulfill(output({ assignments: [], stages: [], completed: false })),
  );
  await page.route("**/api/actions/research.screen_stages/invocations", (route) =>
    route.fulfill(output({ stages: [], completed: false, blinded: true })),
  );
  await page.route("**/api/actions/research.reliability_compute/invocations", (route) =>
    route.fulfill(
      output({
        kind: "screening",
        protocol_version_id: "00000000-0000-4000-8000-000000000f06",
        items: 4,
        raters: 2,
        pair_count: 1,
        agreement_rate: 0.75,
        cohen_kappa: 0.5,
        fleiss_kappa: 0.5,
        icc_1_1: 0.5,
      }),
    ),
  );
  await page.route("**/api/actions/research.screen_decisions/invocations", (route) =>
    route.fulfill(output({ decisions: [], completed: false })),
  );
  await page.route("**/api/actions/research.screen_conflicts/invocations", (route) =>
    route.fulfill(output({ conflicts: [], completed: false })),
  );
  await page.route("**/api/actions/research.flow/invocations", (route) =>
    route.fulfill(
      output({
        completed: true,
        content_hash: "ffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffffff",
        counts: {
          records_identified_search: 7,
          records_identified_other: 2,
          search_runs: 3,
          search_hits: 42,
        },
      }),
    ),
  );
  await page.goto("/research/screening");
  await expect(page.getByRole("heading", { name: "Research screening", level: 1 })).toBeVisible();
  const identification = page.getByTestId("walk-research-screening-identification");
  await expect(identification).toContainText("7");
  await expect(identification).toContainText("2");
  await expect(identification).toContainText("3");
  await expect(identification).toContainText("42");
  await expect(page.locator(".problem")).toHaveCount(0);
});

test("the business research destination exposes the strategy research citation links", async ({
  page,
}) => {
  const strategyClaimId = "00000000-0000-4000-8000-000000000a21";
  const brandFactId = "00000000-0000-4000-8000-000000000a22";
  const researchClaimId = "00000000-0000-4000-8000-000000000a23";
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
            evidence_id: null,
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
            strategy_set_id: "00000000-0000-4000-8000-000000000a24",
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
            citation_id: "00000000-0000-4000-8000-000000000a25",
            id: brandFactId,
            strategy_set_id: "00000000-0000-4000-8000-000000000a24",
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
  await expect(page.getByTestId("walk-research-business")).toBeVisible();
  await page.getByTestId("walk-research-business-claim-id").fill(strategyClaimId);
  await page.getByTestId("walk-research-business-brand-fact-id").fill(brandFactId);
  await page
    .getByTestId("walk-research-business-research-claim-id")
    .fill(researchClaimId);
  await page.getByTestId("walk-research-business-load").click();
  await expect(page.getByTestId("walk-research-business-claim-citations")).toContainText(
    "Annual billing improves retention.",
  );
  await expect(page.getByTestId("walk-research-business-brand-citations")).toContainText(
    "Annual billing improves retention.",
  );
  await expect(page.getByTestId("walk-research-business-claim-by-research")).toContainText(
    "Enterprise buyers prefer annual billing.",
  );
  const brandByResearch = page.getByTestId("walk-research-business-brand-by-research");
  await expect(brandByResearch).toContainText(brandFactId);
  await expect(brandByResearch).toContainText("Pricing strategy");
  await expect(brandByResearch).toContainText("palette: #0b3d2e, #f4f1e8");
  await expect(brandByResearch).toContainText("typography: Inter");
  await expect(brandByResearch).toContainText("required terms: traceable");
  await expect(brandByResearch).toContainText("forbidden terms: hype");
  await expect(brandByResearch).not.toContainText("Annual billing is the default term.");
  await expect(page.locator(".problem")).toHaveCount(0);
});

test("the remaining research destinations mount with honest empty tables", async ({ page }) => {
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
    ["/research/protocols", "Research protocols", "walk-research-protocols"],
    ["/research/corpus", "Research corpus", "walk-research-corpus"],
    ["/research/screening", "Research screening", "walk-research-screening"],
    ["/research/evidence", "Research evidence", "walk-research-evidence"],
    ["/research/analysis", "Research analysis", "walk-research-analysis"],
    ["/research/outputs", "Research outputs", "walk-research-outputs"],
    ["/research/business", "Business research", "walk-research-business"],
  ];
  for (const [route, heading, testId] of routes) {
    await page.goto(route);
    await expect(page.getByRole("heading", { name: heading, level: 1 })).toBeVisible();
    await expect(page.getByTestId(testId)).toBeVisible();
    await expect(page.locator(".problem")).toHaveCount(0);
  }
});
