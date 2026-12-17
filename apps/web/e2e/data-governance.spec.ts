import { expect, test, type Page } from "./fixture";

import { isDevAuth, invoke } from "./helpers";

// #2796 C2-D5 — the Data governance destination at `/data`: the metadata catalogue, governance
// coverage, lineage explorer and master data. Every row comes from the served `data.*` actions;
// the four-state cases stub the action reads, never the DOM, and the happy path reads the real
// record through the same actions the screen reads.

const GOVERNANCE_READS = [
  "data.ownership_list",
  "data.classification_list",
  "data.retention_list",
  "data.quality_rule_list",
  "data.quality_rule_measure",
  "data.incident_list",
];

async function stubAction(page: Page, name: string, status: number, body: unknown) {
  await page.route(`**/api/actions/${name}/invocations`, (route) =>
    route.fulfill({
      status,
      contentType: status === 200 ? "application/json" : "application/problem+json",
      body: JSON.stringify(body),
    }),
  );
}

test("[four-state][empty] an empty data surface says so, never a fixture", async ({ page }) => {
  await stubAction(page, "data.catalog_list", 200, {
    output: {
      schema_version: "data-entities/v2",
      lifecycle_classes: [],
      classifications: [],
      retention_classes: [],
      external_stores: [],
      tables: [],
    },
  });
  await stubAction(page, "data.glossary_list", 200, {
    output: { schema_version: "data-entities/v2", terms: [] },
  });
  await stubAction(page, "data.master_list", 200, {
    output: { entities: [], source_of_truth: [] },
  });
  await stubAction(page, "data.crosswalk_get", 200, { output: { entries: [] } });
  await stubAction(page, "data.lineage_query", 200, {
    output: {
      subject: { node_type: "document", id: "empty" },
      ancestors: [],
      descendants: [],
      gaps: [],
      proven: true,
    },
  });
  for (const name of GOVERNANCE_READS) {
    await stubAction(page, name, 200, { output: { items: [] } });
  }

  await page.goto("/data");
  await expect(page.getByRole("heading", { name: "Data governance" })).toBeVisible();
  const catalogue = page.getByTestId("data-catalogue");
  await expect(catalogue).toBeVisible();
  await expect(catalogue.getByText("No catalogued table matches these filters.")).toBeVisible();
  await expect(catalogue.getByText("No glossary term matches this query.")).toBeVisible();
  await expect(page.locator(".problem")).toHaveCount(0);

  await page.getByRole("tab", { name: "Governance" }).click();
  const governance = page.getByTestId("data-governance-view");
  await expect(governance).toBeVisible();
  await expect(page.getByTestId("data-governance-coverage")).toContainText(
    "No catalogued table to measure governance coverage over.",
  );
  await expect(governance.locator("table")).toHaveCount(0);

  await page.getByRole("tab", { name: "Lineage" }).click();
  await expect(page.getByTestId("data-lineage")).toBeVisible();
  await page.getByLabel("Lineage subject type").selectOption("document");
  await page.getByLabel("Lineage subject id").fill("empty");
  await page.getByRole("button", { name: "Run lineage query" }).click();
  await expect(page.getByTestId("data-lineage-result")).toBeVisible();
  await expect(page.getByTestId("data-lineage-proven")).toHaveText("proven");
  await expect(page.getByTestId("data-lineage-result")).toContainText(
    "No ancestry edge returned for this subject.",
  );
  await expect(page.getByTestId("data-lineage-result")).toContainText(
    "No named gap returned for this subject.",
  );

  await page.getByRole("tab", { name: "Master data" }).click();
  const master = page.getByTestId("data-master-data");
  await expect(master).toBeVisible();
  await expect(master).toContainText("No master entity is registered.");
  await expect(master).toContainText("No source-of-truth row is registered.");
  await expect(master).toContainText("No crosswalk entry matches these filters.");
});

test("[four-state][error] a failed catalogue read is the error panel, with a retry", async ({
  page,
}) => {
  await stubAction(page, "data.catalog_list", 500, { detail: "forced by the spec" });
  await stubAction(page, "data.glossary_list", 200, {
    output: { schema_version: "data-entities/v2", terms: [] },
  });

  await page.goto("/data");
  const panel = page.locator("div.panel.problem[role=alert]");
  await expect(panel.getByRole("heading", { name: "That did not load" })).toBeVisible();
  await expect(panel).toContainText("forced by the spec");
  await expect(panel.getByRole("button", { name: "Try again" })).toBeVisible();
});

test("@verify=DATA-APP.2 [four-state][happy] the four data views render the real rows", async ({
  page,
  request,
}) => {
  const catalogue = await invoke<{
    tables: { table: string; context: string; owner: string }[];
  }>(request, "data.catalog_list", {});
  expect(catalogue.tables.length).toBeGreaterThan(0);
  const firstTable = catalogue.tables[0];
  const detail = await invoke<{ columns: { name: string }[] }>(request, "data.catalog_get", {
    table: firstTable.table,
  });
  const glossary = await invoke<{ terms: { term: string }[] }>(request, "data.glossary_list", {});
  expect(glossary.terms.length).toBeGreaterThan(0);
  const firstTerm = glossary.terms[0].term;
  const lineage = await invoke<{
    subject: { id: string };
    gaps: { code: string }[];
    proven: boolean;
  }>(request, "data.lineage_query", { subject_type: "gaps" });
  const master = await invoke<{
    entities: { entity: string }[];
    source_of_truth: { concern: string }[];
  }>(request, "data.master_list", {});
  expect(master.entities.length).toBeGreaterThan(0);
  expect(master.source_of_truth.length).toBeGreaterThan(0);
  const crosswalk = await invoke<{ entries: { external_id: string }[] }>(
    request,
    "data.crosswalk_get",
    {},
  );

  await page.goto("/data");
  await expect(page.getByTestId("data-governance")).toBeVisible();
  await expect(page.getByRole("heading", { name: "Data governance" })).toBeVisible();
  await expect(page.getByRole("link", { name: "Data governance", exact: true })).toBeVisible();

  // Catalogue: the real table list, the column read and the glossary query.
  const catalogueView = page.getByTestId("data-catalogue");
  await expect(catalogueView).toBeVisible();
  await expect(page.getByTestId("data-catalogue-tables")).toContainText(firstTable.table);
  await page.getByLabel("Catalogue context").fill(firstTable.context);
  await page.getByRole("button", { name: "Apply filters" }).first().click();
  await expect(page.getByTestId("data-catalogue-tables")).toContainText(firstTable.table);
  if (detail.columns.length > 0) {
    await page.getByRole("button", { name: `Columns for ${firstTable.table}` }).click();
    await expect(page.getByTestId("data-catalogue-columns")).toContainText(
      detail.columns[0].name,
    );
  }
  await page.getByLabel("Glossary query").fill(firstTerm);
  await page.getByRole("button", { name: "Search glossary" }).click();
  await expect(page.getByTestId("data-glossary")).toContainText(firstTerm);

  // Governance: coverage from the catalogue rows and the five guarded sections.
  await page.getByRole("tab", { name: "Governance" }).click();
  await expect(page.getByTestId("data-governance-view")).toBeVisible();
  await expect(page.getByTestId("data-governance-coverage")).toContainText(
    String(catalogue.tables.length),
  );
  for (const label of ["Ownership", "Classification", "Retention", "Quality rules", "Incidents"]) {
    await expect(page.getByTestId("data-governance-view")).toContainText(label);
  }
  await expect(page.getByTestId("data-governance-quality-measures")).toBeVisible();

  // Lineage: the gap register is the real query answer.
  await page.getByRole("tab", { name: "Lineage" }).click();
  await expect(page.getByTestId("data-lineage")).toBeVisible();
  await page.getByLabel("Lineage subject type").selectOption("gaps");
  await page.getByRole("button", { name: "Run lineage query" }).click();
  await expect(page.getByTestId("data-lineage-result")).toBeVisible();
  await expect(page.getByTestId("data-lineage-subject")).toContainText(lineage.subject.id);
  await expect(page.getByTestId("data-lineage-proven")).toHaveText(
    lineage.proven ? "proven" : "unproven",
  );
  if (lineage.gaps.length > 0) {
    await expect(page.getByTestId("data-lineage-gaps")).toContainText(lineage.gaps[0].code);
  }

  // Master data: the register, the source-of-truth matrix and the crosswalk.
  await page.getByRole("tab", { name: "Master data" }).click();
  await expect(page.getByTestId("data-master-data")).toBeVisible();
  await expect(page.getByTestId("data-master-entities")).toContainText(
    master.entities[0].entity,
  );
  await expect(page.getByTestId("data-master-sot")).toContainText(
    master.source_of_truth[0].concern,
  );
  if (crosswalk.entries.length > 0) {
    await expect(page.getByTestId("data-master-crosswalk")).toContainText(
      crosswalk.entries[0].external_id,
    );
  } else {
    await expect(page.getByTestId("data-master-data")).toContainText(
      "No crosswalk entry matches these filters.",
    );
  }
});

test("@verify=DATA-APP.3 [four-state][refusal] a refused lineage query shows the code and no fixture rows", async ({
  page,
}) => {
  await stubAction(page, "data.lineage_query", 404, {
    type: "not_found",
    title: "Not Found",
    status: 404,
    detail: "no such lineage subject in this tenant",
  });

  await page.goto("/data");
  await page.getByRole("tab", { name: "Lineage" }).click();
  await page.getByLabel("Lineage subject type").selectOption("document");
  await page.getByLabel("Lineage subject id").fill("00000000-0000-4000-8000-000000000000");
  await page.getByRole("button", { name: "Run lineage query" }).click();

  const refusal = page.locator("p.notice[role=alert]");
  await expect(refusal).toContainText("not_found");
  await expect(refusal).toContainText("no such lineage subject in this tenant");
  await expect(page.getByTestId("data-lineage-result")).toHaveCount(0);
  await expect(page.getByTestId("data-lineage-ancestors")).toHaveCount(0);
  await expect(page.locator(".problem")).toHaveCount(0);
});

test("@verify=DATA-APP.4 the data screen links its architecture artefacts and the UI map names /data", async ({
  page,
}) => {
  await page.goto("/data");
  await expect(page.getByTestId("data-governance")).toBeVisible();
  const artefacts = page.getByTestId("data-artefacts");
  await expect(artefacts).toBeVisible();
  await expect(artefacts.getByRole("link", { name: /ArchiMate data entity catalogue/ })).toHaveAttribute(
    "href",
    "https://github.com/nonagenticai/conveyor/blob/main/docs/design/architecture/data-entities.json",
  );
  await expect(artefacts.getByRole("link", { name: /UML derived logical data model/ })).toHaveAttribute(
    "href",
    "https://github.com/nonagenticai/conveyor/blob/main/docs/design/architecture/data-architecture.md",
  );
  await expect(artefacts.getByRole("link", { name: /BPMN delivery process/ })).toHaveAttribute(
    "href",
    "https://github.com/nonagenticai/conveyor/blob/main/docs/design/architecture/diagrams/bpmn-delivery.mmd",
  );
  for (const issue of ["#2781", "#2782", "#2783", "#2784"]) {
    await expect(artefacts).toContainText(issue);
  }

  for (const [tab, testid] of [
    ["Catalogue", "data-catalogue"],
    ["Governance", "data-governance-view"],
    ["Lineage", "data-lineage"],
    ["Master data", "data-master-data"],
  ] as const) {
    await page.getByRole("tab", { name: tab }).click();
    await expect(page.getByTestId(testid)).toBeVisible();
  }

  await page.goto("/architecture");
  await expect(page.locator('[data-testid="system-ui-map"]')).toContainText("/data");
  await expect(page.locator('[data-testid="system-ui-map"]')).toContainText("Data governance");
});

test("the governance view calls data.quality_rule_measure once per listed rule", async ({
  page,
}) => {
  test.skip(!isDevAuth(), "the manifest rewrite is a dev-seed check");
  await page.route(/\/api\/actions$/, async (route) => {
    const response = await route.fetch();
    const body = (await response.json()) as { actions?: { name: string; effect?: string }[] };
    body.actions = (body.actions ?? []).filter((entry) => !entry.name.startsWith("data."));
    body.actions.push(
      { name: "data.quality_rule_list", effect: "read" },
      { name: "data.quality_rule_measure", effect: "read" },
    );
    await route.fulfill({ response, body: JSON.stringify(body) });
  });
  const ruleId = "00000000-0000-4000-8000-000000000901";
  await page.route("**/api/actions/data.quality_rule_list/invocations", (route) =>
    route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({
        output: {
          rules: [
            {
              id: ruleId,
              key: "orders_not_null",
              kind: "not_null",
              target_table: "orders",
              target_column: "id",
              owner: "data-team",
            },
          ],
        },
      }),
    }),
  );
  const bodies: unknown[] = [];
  await page.route("**/api/actions/data.quality_rule_measure/invocations", async (route) => {
    bodies.push(route.request().postDataJSON());
    await route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({
        output: {
          measures: [
            {
              rule_id: ruleId,
              key: "orders_not_null",
              kind: "not_null",
              target_table: "orders",
              target_column: "id",
              systemic: false,
              value: 0,
              comparison: "eq",
              threshold_value: 0,
              threshold_version: 1,
              breached: false,
              measured_at: "2026-12-16T00:00:00Z",
              incident_id: null,
              incident: null,
            },
          ],
          breached: false,
        },
      }),
    });
  });

  await page.goto("/data");
  await page.getByRole("tab", { name: "Governance" }).click();
  await expect(page.getByTestId("data-governance-quality-rules-table")).toContainText(
    "orders_not_null",
  );
  await expect(page.getByTestId("data-governance-quality-measures-table")).toContainText(
    "orders_not_null",
  );
  expect(bodies).toEqual([{ input: { rule_id: ruleId } }]);
});

test("the destination names the planned reads when the manifest has no data action", async ({
  page,
}) => {
  test.skip(!isDevAuth(), "the manifest rewrite is a dev-seed check");
  await page.route(/\/api\/actions$/, async (route) => {
    const response = await route.fetch();
    const body = (await response.json()) as { actions?: { name: string }[] };
    body.actions = (body.actions ?? []).filter((entry) => !entry.name.startsWith("data."));
    await route.fulfill({ response, body: JSON.stringify(body) });
  });

  await page.goto("/data");
  await expect(page.getByTestId("data-governance")).toBeVisible();
  await expect(page.getByText("Data catalogue is planned")).toBeVisible();
  await expect(page.getByTestId("data-catalogue-tables")).toHaveCount(0);
  await page.getByRole("tab", { name: "Governance" }).click();
  await expect(page.getByText("Ownership is planned")).toBeVisible();
  await expect(page.getByTestId("data-governance-view").locator("table")).toHaveCount(0);
});
