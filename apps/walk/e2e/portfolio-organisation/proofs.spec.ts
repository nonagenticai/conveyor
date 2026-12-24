import { expect, test } from "@playwright/test";

// Proofs: the catalogue renders certificates and named gaps in separate tables (#3027).

function output(body: unknown) {
  return {
    status: 200,
    contentType: "application/json",
    body: JSON.stringify({ output: body }),
  };
}

const CERTIFICATE = {
  id: "00000000-0000-4000-8000-0000000e2f01",
  subject_type: "unit",
  subject_id: "11111111-2222-3333-4444-555555555555",
  theorem: "approval_decide_separation",
  verdict: "proven",
  link_grade: "extracted",
  trust: "kernel",
  created_at: "2026-12-16T09:00:00Z",
};

const GAP = {
  classification: "policy_gap",
  subject: "unit-1234",
  reason: "required proof policy has no certificate",
};

test("the proofs catalogue renders certificates and named gaps", async ({ page }) => {
  await page.route("**/api/actions/proofs.catalogue/invocations", (route) =>
    route.fulfill(output({ certificates: [CERTIFICATE], extractions: [], gaps: [GAP] })),
  );
  await page.goto("/proofs");
  await expect(page.getByRole("heading", { name: "Proofs", level: 1 })).toBeVisible();
  const certificates = page.getByTestId("proofs-certificates");
  await expect(certificates).toContainText("approval_decide_separation");
  await expect(certificates).toContainText("proven");
  await expect(certificates).toContainText("extracted");
  await expect(certificates).toContainText("kernel");
  await expect(certificates).not.toContainText("policy_gap");
  const gaps = page.getByTestId("proofs-gaps");
  await expect(gaps).toContainText("policy_gap");
  await expect(gaps).toContainText("unit-1234");
  await expect(gaps).toContainText("required proof policy has no certificate");
  await expect(gaps).toContainText("never rendered as a proof");
});

test("the proofs catalogue renders an honest empty state", async ({ page }) => {
  await page.route("**/api/actions/proofs.catalogue/invocations", (route) =>
    route.fulfill(output({ certificates: [], extractions: [], gaps: [] })),
  );
  await page.goto("/proofs");
  await expect(page.getByTestId("proofs-certificates")).toContainText(
    "No proof certificates are recorded in this tenant.",
  );
  await expect(page.getByTestId("proofs-gaps")).toContainText("No named gaps are published.");
});
