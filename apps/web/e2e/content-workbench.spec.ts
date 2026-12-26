import { expect, test, type Page } from "./fixture";

// CONTENT WP5 (conveyor#2945) — the content workbench route `/content`. Every value on the
// screen comes from the served `content.page_list` and `content.page_get` actions through the
// one action client; both controls are gated by the manifest from `GET /api/actions`. No
// hand-written API route is called and no fixture data is rendered in the screen.

const SPEC_ID = "00000000-0000-4000-8000-0000000000a1";
const PLAN_ID = "00000000-0000-4000-8000-0000000000b1";
const QA_ID = "00000000-0000-4000-8000-0000000000c1";
const PLAN_SHA = "a".repeat(64);
const PR_URL = "https://github.com/acme/site/pull/42";

const SUMMARY = {
  document_id: SPEC_ID,
  title: "Home page",
  document_status: "active",
  schema: "site.page_spec/2",
  channel: "website",
  locale: "en-GB",
  route: "/",
  review_status: "draft",
  page_plan_sha: PLAN_SHA,
  plan_document_id: PLAN_ID,
  checks_ok: true,
  qa_status: "pass",
  qa_report_document_id: QA_ID,
  delivery_status: "pr_open",
  pr_number: 42,
  pr_url: PR_URL,
  updated_at: "2026-12-25T00:00:00Z",
};

const DETAIL = {
  spec_status: {
    document_id: SPEC_ID,
    title: "Home page",
    document_status: "active",
    version: 1,
    schema: "site.page_spec/2",
    tenant: "dev-a",
    domain: "merqi.nl",
    channel: "website",
    locale: "en-GB",
    i18n: "en_only",
    route: "/",
    review_status: "draft",
    target: {
      repository_id: "repo-1",
      adapter: "homepage_manifest_v1",
      base: "main",
      page_path: "content/pages/home.md",
      route: "/",
    },
    block_count: 1,
    updated_at: "2026-12-25T00:00:00Z",
  },
  plan: {
    document_id: PLAN_ID,
    page_plan_sha: PLAN_SHA,
    branch: "content/pages-home",
    page_path: "content/pages/home.md",
    version: 1,
    created_at: "2026-12-25T00:00:00Z",
  },
  check_findings: [
    { check: "copy", ok: true, checklist_version: "content.checklist/1", findings: [] },
    { check: "evidence", ok: true, checklist_version: "content.checklist/1", findings: [] },
    { check: "figure", ok: true, checklist_version: "content.checklist/1", findings: [] },
    { check: "seo", ok: true, checklist_version: "content.checklist/1", findings: [] },
    { check: "caveats", ok: true, checklist_version: "content.checklist/1", findings: [] },
  ],
  qa_artifacts: [
    {
      document_id: QA_ID,
      title: "QA report",
      document_status: "active",
      version: 1,
      schema: "content.qa_report/1",
      page_plan_sha: PLAN_SHA,
      status: "pass",
      artifacts: [{ kind: "screenshots", document_id: "qa-artifact-1" }],
      updated_at: "2026-12-25T00:00:00Z",
    },
  ],
  delivery: {
    document_id: "00000000-0000-4000-8000-0000000000d1",
    status: "pr_open",
    branch: "content/pages-home",
    commit_sha: "commit-sha-1",
    pr_number: 42,
    pr_url: PR_URL,
    plan_sha: PLAN_SHA,
    merge_state: null,
    retention_policy: null,
    updated_at: "2026-12-25T00:00:00Z",
  },
  pr_link: PR_URL,
};

async function stubAction(page: Page, name: string, status: number, body: unknown) {
  await page.route(`**/api/actions/${name}/invocations`, (route) =>
    route.fulfill({
      status,
      contentType: status === 200 ? "application/json" : "application/problem+json",
      body: JSON.stringify(body),
    }),
  );
}

test("renders_status_from_actions @verify=contentwp5.5 [four-state][happy]", async ({ page }) => {
  const manifestRequests: string[] = [];
  page.on("request", (request) => {
    const url = new URL(request.url());
    if (url.pathname === "/api/actions") manifestRequests.push(request.method());
  });
  await stubAction(page, "content.page_list", 200, {
    output: { items: [SUMMARY], total: 1, limit: 50 },
  });
  await stubAction(page, "content.page_get", 200, { output: DETAIL });

  await page.goto("/content");
  await expect(page.getByTestId("content-workbench")).toBeVisible();
  await expect(page.getByRole("heading", { name: "Content workbench" })).toBeVisible();

  const row = page.getByTestId("content-page-row").first();
  await expect(row).toBeVisible();
  await expect(row).toContainText("Home page");
  await expect(row).toContainText("website");
  await expect(row).toContainText("/");
  await expect(row).toContainText("draft · active");
  await expect(row).toContainText(PLAN_SHA);
  await expect(row).toContainText("pass");
  await expect(row).toContainText("pr_open");

  // The detail reads through content.page_get and renders every status section from the action.
  await row.getByTestId("content-page-read").click();
  const detail = page.getByTestId("content-detail-body");
  await expect(detail).toBeVisible();
  await expect(page.getByTestId("content-detail-spec-status")).toContainText(SPEC_ID);
  await expect(page.getByTestId("content-detail-spec-status")).toContainText(
    "active · review draft · schema site.page_spec/2",
  );
  await expect(page.getByTestId("content-detail-spec-status")).toContainText(
    "website · en-GB",
  );
  await expect(page.getByTestId("content-detail-check-findings")).toContainText("copy");
  await expect(page.getByTestId("content-detail-check-findings")).toContainText("ok");
  await expect(page.getByTestId("content-detail-check-findings")).toContainText(
    "content.checklist/1",
  );
  await expect(page.getByTestId("content-detail-qa-artifacts")).toContainText(QA_ID);
  await expect(page.getByTestId("content-detail-qa-artifacts")).toContainText(
    "screenshots: qa-artifact-1",
  );
  await expect(page.getByTestId("content-detail-delivery")).toContainText("pr_open");
  await expect(page.getByTestId("content-detail-delivery")).toContainText("content/pages-home");
  const prLink = page.getByTestId("content-detail-pr-link");
  await expect(prLink).toHaveAttribute("href", PR_URL);
  await expect(prLink).toContainText("PR #42");
  await expect(page.locator(".problem")).toHaveCount(0);

  // The controls and their gates came from the manifest answer of GET /api/actions.
  expect(manifestRequests).toContain("GET");
});

test("[four-state][empty] an empty workbench says so, never a fixture", async ({ page }) => {
  await stubAction(page, "content.page_list", 200, {
    output: { items: [], total: 0, limit: 50 },
  });
  await page.goto("/content");
  await expect(page.getByTestId("content-pages-empty")).toContainText(
    "No content page spec exists in this tenant.",
  );
  await expect(page.getByTestId("content-detail-idle")).toContainText(
    "Select a page to read its spec status, check findings, QA artifacts and delivery state.",
  );
  await expect(page.getByTestId("content-pages-table")).toHaveCount(0);
  await expect(page.getByTestId("content-detail-body")).toHaveCount(0);
  await expect(page.locator(".problem")).toHaveCount(0);
});

test("[four-state][error] a failed page list is the error panel with a retry", async ({ page }) => {
  await stubAction(page, "content.page_list", 500, { detail: "forced by the spec" });
  await page.goto("/content");
  const list = page.getByTestId("content-pages");
  await expect(list.locator("div.panel.problem[role=alert]")).toBeVisible();
  await expect(list.getByRole("heading", { name: "That did not load" })).toBeVisible();
  await expect(list).toContainText("forced by the spec");
  await expect(list.getByRole("button", { name: "Try again" })).toBeVisible();
});

test("[four-state][refusal] a refused page detail shows the server sentence", async ({ page }) => {
  await stubAction(page, "content.page_list", 200, {
    output: { items: [SUMMARY], total: 1, limit: 50 },
  });
  await stubAction(page, "content.page_get", 404, {
    type: "about:blank",
    title: "Not Found",
    status: 404,
    detail: "such content page",
  });
  await page.goto("/content");
  const row = page.getByTestId("content-page-row").first();
  await expect(row).toBeVisible();
  await row.getByTestId("content-page-read").click();
  const detail = page.getByTestId("content-detail");
  await expect(detail.locator("p.notice[role=alert]")).toBeVisible();
  await expect(detail).toContainText("Refused · 404: such content page");
  await expect(page.getByTestId("content-detail-body")).toHaveCount(0);
});

test("the controls are gated by the manifest from GET /api/actions", async ({ page }) => {
  let invoked = 0;
  await page.route("**/api/actions", async (route) => {
    const response = await route.fetch();
    const document = await response.json();
    document.actions = (document.actions ?? []).filter((action: unknown) => {
      const name = typeof action === "string" ? action : (action as { name?: string }).name;
      return name !== "content.page_list";
    });
    await route.fulfill({ response, json: document });
  });
  await page.route("**/api/actions/content.page_list/invocations", async (route) => {
    invoked += 1;
    await route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({ output: { items: [], total: 0, limit: 50 } }),
    });
  });
  await page.goto("/content");
  await expect(page.getByTestId("content-pages")).toContainText(
    "Content pages are not in this role's manifest",
  );
  await expect(page.getByTestId("content-pages-table")).toHaveCount(0);
  expect(invoked).toBe(0);
});

test("the workbench fits a phone without horizontal page scroll", async ({ page }) => {
  await stubAction(page, "content.page_list", 200, {
    output: { items: [SUMMARY], total: 1, limit: 50 },
  });
  await page.setViewportSize({ width: 390, height: 844 });
  await page.goto("/content");
  await expect(page.getByRole("heading", { name: "Content workbench" })).toBeVisible();
  const overflow = await page.evaluate(
    () => document.documentElement.scrollWidth - document.documentElement.clientWidth,
  );
  expect(overflow).toBeLessThanOrEqual(1);
});
