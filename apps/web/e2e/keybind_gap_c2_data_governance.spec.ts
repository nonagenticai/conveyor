import { expect, test, type Page } from "./fixture";

// #2796 P5 — the Data governance destination's view states and its relation to the C2
// architecture record (scenario RUP-C2.7).
//
// The four views (Catalogue, Governance, Lineage, Master data) are exercised in populated,
// empty and error states with the `data.*` action reads stubbed at the network layer, so the
// scenario is deterministic and needs no live record. The artefact relation is the screen's
// own `data-artefacts` panel linking the C2 ArchiMate data entity catalogue, the derived UML
// data model, the delivery BPMN process and the four C2 unit BDD scenarios.

type Mode = "populated" | "empty";

type StubState = {
  mode: Mode;
  errorAction: string | null;
};

function outputFor(name: string, mode: Mode): unknown {
  const empty = mode === "empty";
  switch (name) {
    case "data.catalog_list":
      return {
        schema_version: "data-entities/v2",
        lifecycle_classes: empty ? [] : ["operational"],
        classifications: empty ? [] : ["internal"],
        retention_classes: empty ? [] : ["7y"],
        tables: empty
          ? []
          : [
              {
                table: "public.accounts",
                context: "billing",
                lifecycle_class: "operational",
                owner: "finance",
                classification: "internal",
                retention_class: "7y",
                column_count: 1,
              },
            ],
      };
    case "data.catalog_get":
      return {
        table: "public.accounts",
        context: "billing",
        lifecycle_class: "operational",
        definition: "Accounts master",
        glossary_term: "Account",
        owner: "finance",
        classification: "internal",
        retention_class: "7y",
        tenancy: "tenant",
        created_in: "0187",
        notes: null,
        columns: empty
          ? []
          : [
              {
                name: "id",
                type: "uuid",
                nullable: false,
                default: null,
                constraints: ["pk"],
                definition: "account id",
                glossary_term: "Account",
                owner: "finance",
                classification: "internal",
                retention_class: "7y",
              },
            ],
        relationships: [],
        lifecycle_exceptions: [],
      };
    case "data.glossary_list":
      return {
        schema_version: "data-entities/v2",
        terms: empty
          ? []
          : [
              {
                term: "Account",
                definition: "A billing account",
                owner: "finance",
                steward: "data-team",
              },
            ],
      };
    case "data.ownership_list":
    case "data.classification_list":
    case "data.retention_list":
    case "data.incident_list":
      return {
        items: empty
          ? []
          : [
              {
                subject: "public.accounts",
                owner: "finance",
                classification: "internal",
                retention_class: "7y",
                detail: `${name} fixture row`,
              },
            ],
      };
    case "data.quality_rule_list":
      return {
        rules: empty
          ? []
          : [
              {
                id: "rule-1",
                key: "orders_not_null",
                kind: "not_null",
                target_table: "public.accounts",
                target_column: "id",
                owner: "data-team",
              },
            ],
      };
    case "data.quality_rule_measure":
      return {
        measures: empty
          ? []
          : [
              {
                rule_id: "rule-1",
                key: "orders_not_null",
                kind: "not_null",
                target_table: "public.accounts",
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
      };
    case "data.lineage_query":
      return {
        subject: {
          node_type: "document",
          id: "doc-1",
          label: "C2 inception brief",
        },
        ancestors: empty
          ? []
          : [
              {
                from: { node_type: "output_page", id: "out-1" },
                to: { node_type: "document", id: "doc-1" },
                relation: "derived_from",
                evidence: {
                  table: "document_evidence",
                  column: "sha256",
                  value: "abc",
                  sha256: "abc",
                },
              },
            ],
        descendants: [],
        gaps: empty
          ? []
          : [
              {
                code: "loose-ref",
                subject_type: "document",
                subject_id: "doc-1",
                relation: "derived_from",
                detail: "no receipt yet",
                owner: "data-team",
                status: "open",
                evidence: "pending",
              },
            ],
        proven: true,
      };
    case "data.master_list":
      return {
        entities: empty
          ? []
          : [
              {
                entity: "Account",
                family: "billing",
                record_table: "public.accounts",
                canonical_key: "id",
                natural_key: "email",
                system_of_record: "strata",
                owner: "finance",
                description: "Billing account",
              },
            ],
        source_of_truth: empty
          ? []
          : [
              {
                concern: "billing",
                entity: "Account",
                system_of_record: "strata",
                consumer: "conveyor",
              },
            ],
      };
    case "data.crosswalk_get":
      return {
        entries: empty
          ? []
          : [
              {
                entity: "Account",
                record_id: "acc-1",
                system: "github",
                external_id: "gh-1",
                source: "import",
                match_rule: "email",
                approval_state: "approved",
                approved_by: "alice",
                approved_at: "2026-12-16T00:00:00Z",
                merged_into: null,
              },
            ],
      };
    default:
      return {};
  }
}

async function stubDataActions(page: Page, state: StubState) {
  await page.route(/\/api\/actions\/[^/]+\/invocations$/, async (route) => {
    const url = new URL(route.request().url());
    const match = url.pathname.match(/\/api\/actions\/([^/]+)\/invocations$/);
    const name = match ? decodeURIComponent(match[1]) : "";
    if (!name.startsWith("data.")) {
      return route.continue();
    }
    if (state.errorAction === name) {
      return route.fulfill({
        status: 500,
        contentType: "application/problem+json",
        body: JSON.stringify({
          type: "internal",
          title: "Internal Server Error",
          status: 500,
          detail: "forced error by the RUP-C2.7 spec",
        }),
      });
    }
    return route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({ output: outputFor(name, state.mode) }),
    });
  });
}

test("@verify=RUP-C2.7 c2_destination_views_render_and_relate the four Data governance views render populated, empty and error states and record the C2 artefact relation", async ({
  page,
}) => {
  const state: StubState = { mode: "populated", errorAction: null };
  await stubDataActions(page, state);

  // Populated: each of the four views renders the rows its data.* read returned.
  await page.goto("/data");
  await expect(page.getByTestId("data-governance")).toBeVisible();
  await expect(page.getByTestId("data-catalogue-tables")).toContainText("public.accounts");
  await expect(page.getByTestId("data-glossary")).toContainText("Account");

  await page.getByRole("tab", { name: "Governance" }).click();
  await expect(page.getByTestId("data-governance-view")).toBeVisible();
  await expect(page.getByTestId("data-governance-coverage")).toContainText("1/1");
  await expect(page.getByTestId("data-governance-ownership-table")).toContainText(
    "public.accounts",
  );
  await expect(page.getByTestId("data-governance-quality-rules-table")).toContainText(
    "orders_not_null",
  );
  await expect(page.getByTestId("data-governance-quality-measures-table")).toContainText(
    "orders_not_null",
  );

  await page.getByRole("tab", { name: "Lineage" }).click();
  await expect(page.getByTestId("data-lineage")).toBeVisible();
  await page.getByLabel("Lineage subject type").selectOption("document");
  await page.getByLabel("Lineage subject id").fill("doc-1");
  await page.getByRole("button", { name: "Run lineage query" }).click();
  await expect(page.getByTestId("data-lineage-result")).toBeVisible();
  await expect(page.getByTestId("data-lineage-subject")).toContainText("doc-1");
  await expect(page.getByTestId("data-lineage-gaps")).toContainText("loose-ref");
  await expect(page.getByTestId("data-lineage-ancestors")).toContainText("derived_from");

  await page.getByRole("tab", { name: "Master data" }).click();
  await expect(page.getByTestId("data-master-data")).toBeVisible();
  await expect(page.getByTestId("data-master-entities")).toContainText("Account");
  await expect(page.getByTestId("data-master-sot")).toContainText("billing");
  await expect(page.getByTestId("data-master-crosswalk")).toContainText("gh-1");

  // The C2 artefact relation is recorded on the destination.
  const artefacts = page.getByTestId("data-artefacts");
  await expect(artefacts).toBeVisible();
  await expect(
    artefacts.getByRole("link", { name: /ArchiMate data entity catalogue/ }),
  ).toHaveAttribute(
    "href",
    "https://github.com/nonagenticai/conveyor/blob/main/docs/design/architecture/data-entities.json",
  );
  await expect(
    artefacts.getByRole("link", { name: /UML derived logical data model/ }),
  ).toHaveAttribute(
    "href",
    "https://github.com/nonagenticai/conveyor/blob/main/docs/design/architecture/data-architecture.md",
  );
  await expect(
    artefacts.getByRole("link", { name: /BPMN delivery process/ }),
  ).toHaveAttribute(
    "href",
    "https://github.com/nonagenticai/conveyor/blob/main/docs/design/architecture/diagrams/bpmn-delivery.mmd",
  );
  for (const issue of ["#2781", "#2782", "#2783", "#2784"]) {
    await expect(artefacts).toContainText(issue);
  }

  // Empty: every view says so without rendering a fixture row.
  state.mode = "empty";
  await page.goto("/data");
  await expect(page.getByTestId("data-catalogue")).toContainText(
    "No catalogued table matches these filters.",
  );
  await expect(page.getByTestId("data-catalogue-tables")).toHaveCount(0);

  await page.getByRole("tab", { name: "Governance" }).click();
  await expect(page.getByTestId("data-governance-coverage")).toContainText(
    "No catalogued table to measure governance coverage over.",
  );
  await expect(page.getByTestId("data-governance-view").locator("table")).toHaveCount(0);

  await page.getByRole("tab", { name: "Lineage" }).click();
  await page.getByLabel("Lineage subject type").selectOption("document");
  await page.getByRole("button", { name: "Run lineage query" }).click();
  await expect(page.getByTestId("data-lineage-result")).toContainText(
    "No ancestry edge returned for this subject.",
  );
  await expect(page.getByTestId("data-lineage-result")).toContainText(
    "No named gap returned for this subject.",
  );

  await page.getByRole("tab", { name: "Master data" }).click();
  await expect(page.getByTestId("data-master-data")).toContainText(
    "No master entity is registered.",
  );
  await expect(page.getByTestId("data-master-data")).toContainText(
    "No crosswalk entry matches these filters.",
  );

  // Error: each view surfaces the server's problem, never stale rows.
  state.mode = "populated";

  state.errorAction = "data.catalog_list";
  await page.goto("/data");
  await expect(page.locator("div.panel.problem[role=alert]")).toContainText(
    "forced error by the RUP-C2.7 spec",
  );
  await expect(page.getByTestId("data-catalogue-tables")).toHaveCount(0);

  state.errorAction = "data.ownership_list";
  await page.goto("/data");
  await page.getByRole("tab", { name: "Governance" }).click();
  await expect(page.locator("div.panel.problem[role=alert]")).toContainText(
    "forced error by the RUP-C2.7 spec",
  );
  await expect(page.getByTestId("data-governance-view").locator("table")).toHaveCount(0);

  state.errorAction = "data.master_list";
  await page.goto("/data");
  await page.getByRole("tab", { name: "Master data" }).click();
  await expect(page.locator("div.panel.problem[role=alert]")).toContainText(
    "forced error by the RUP-C2.7 spec",
  );
  await expect(page.getByTestId("data-master-entities")).toHaveCount(0);

  state.errorAction = "data.lineage_query";
  await page.goto("/data");
  await page.getByRole("tab", { name: "Lineage" }).click();
  await page.getByLabel("Lineage subject type").selectOption("document");
  await page.getByRole("button", { name: "Run lineage query" }).click();
  await expect(page.locator("p.notice[role=alert]")).toContainText(
    "data.lineage_query refused",
  );
  await expect(page.locator("p.notice[role=alert]")).toContainText(
    "forced error by the RUP-C2.7 spec",
  );
  await expect(page.getByTestId("data-lineage-result")).toHaveCount(0);
});
