import { expect, test } from "./fixture";

// @verify=PROOFSWEB.1 conveyor#3027 — the /proofs screen reads proofs.catalogue and renders
// every certificate's theorem, verdict, link grade, subject and trust, with the named gaps in
// their own panel and never presented as a proof.

const output = (body: unknown) => ({
  status: 200,
  contentType: "application/json",
  body: JSON.stringify({ output: body }),
});

const CERTIFICATE = {
  id: "00000000-0000-4000-8000-0000000e2f01",
  subject_type: "unit",
  subject_id: "11111111-2222-3333-4444-555555555555",
  spec_name: "docs/plans/architecture/AS-08-project-lifecycle-and-pm.md",
  spec_sha256: "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
  facts_canonical: "{}",
  facts_sha256: "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
  lean_source: "theorem approval_decide_separation : True := trivial",
  theorem: "approval_decide_separation",
  trust: "kernel",
  verdict: "proven",
  computation_time_ms: 12.5,
  prover_identity: {},
  invocation_id: null,
  idempotency_key: "e2e-proofs",
  link_grade: "extracted",
  link: { route: "svc-08.2" },
  certificate_sha256: "cccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccccc",
  created_at: "2026-12-16T09:00:00Z",
};

const GAP = {
  classification: "policy_gap",
  subject: "unit-1234",
  reason: "required proof policy has no certificate",
};

test("@verify=PROOFSWEB.1 the /proofs screen lists certificates and named gaps from proofs.catalogue", async ({
  page,
}) => {
  await page.route("**/api/actions/proofs.catalogue/invocations", (route) =>
    route.fulfill(
      output({
        certificates: [CERTIFICATE],
        extractions: [],
        gaps: [GAP],
      }),
    ),
  );

  await page.goto("/proofs");
  await expect(page.getByRole("heading", { name: "Proofs" })).toBeVisible();
  await expect(page.getByTestId("proofs-screen")).toBeVisible();

  const certificates = page.getByTestId("proofs-certificates");
  await expect(certificates).toBeVisible();
  await expect(certificates).toContainText("approval_decide_separation");
  await expect(certificates).toContainText("proven");
  await expect(certificates).toContainText("extracted");
  await expect(certificates).toContainText("kernel");
  await expect(certificates).toContainText("unit");
  await expect(certificates).toContainText("11111111-2222-3333-4444-555555555555");
  await expect(certificates).toContainText(
    "docs/plans/architecture/AS-08-project-lifecycle-and-pm.md",
  );
  await expect(certificates).not.toContainText("policy_gap");
  await expect(certificates).not.toContainText("unit-1234");

  const gaps = page.getByTestId("proofs-gaps");
  await expect(gaps).toBeVisible();
  await expect(gaps).toContainText("policy_gap");
  await expect(gaps).toContainText("unit-1234");
  await expect(gaps).toContainText("required proof policy has no certificate");
  await expect(gaps).toContainText("never rendered as a proof");
  await expect(gaps).not.toContainText("approval_decide_separation");
});

test("the Proofs navigation link opens /proofs and the screen shows the honest empty state", async ({
  page,
}) => {
  await page.route("**/api/actions/proofs.catalogue/invocations", (route) =>
    route.fulfill(output({ certificates: [], extractions: [], gaps: [] })),
  );

  await page.goto("/");
  const link = page.locator('.sidebar a[href="/proofs"]');
  await expect(link).toBeVisible();
  await link.click();
  await expect(page).toHaveURL(/\/proofs$/);
  await expect(link).toHaveClass(/active/);
  await expect(page.getByTestId("proofs-screen")).toBeVisible();
  await expect(page.getByTestId("proofs-certificates")).toContainText(
    "No proof certificates are recorded in this tenant.",
  );
  await expect(page.getByTestId("proofs-gaps")).toContainText("No named gaps are published.");
});

test("a refused proofs.catalogue read renders the problem panel", async ({ page }) => {
  await page.route("**/api/actions/proofs.catalogue/invocations", (route) =>
    route.fulfill({
      status: 403,
      contentType: "application/problem+json",
      body: JSON.stringify({
        title: "Forbidden",
        status: 403,
        detail: "proofs.catalogue is not available for this role",
      }),
    }),
  );

  await page.goto("/proofs");
  await expect(page.getByTestId("proofs-screen")).toBeVisible();
  await expect(page.locator(".problem")).toContainText(
    "proofs.catalogue is not available for this role",
  );
});
