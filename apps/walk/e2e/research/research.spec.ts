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
  ];
  for (const [route, heading, testId] of routes) {
    await page.goto(route);
    await expect(page.getByRole("heading", { name: heading, level: 1 })).toBeVisible();
    await expect(page.getByTestId(testId)).toBeVisible();
    await expect(page.locator(".problem")).toHaveCount(0);
  }
});
