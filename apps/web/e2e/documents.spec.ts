import { expect, test } from "./fixture";

import { authFor, decideAsReviewer, invoke, isDevAuth } from "./helpers";

// conveyor#1702 D3 — the first-class /documents destination: the list and its filters, the
// Markdown body, the revisions and the publish window. Every document is created through the
// action API; the screen renders the server's rows, never a fixture.

test("@verify=D3.1 [four-state][happy] /documents is a real destination and compose creates a document", async ({
  page,
}) => {
  const tag = Date.now();
  const title = `Note ${tag}`;
  await page.goto("/documents");
  await expect(page.getByRole("heading", { name: "Documents", exact: true })).toBeVisible();
  // The destination is in the shell's NAV, so the sidebar link resolves to this route.
  await expect(page.getByRole("link", { name: "Documents" })).toBeVisible();

  const compose = page.getByTestId("documents-compose");
  await compose
    .locator("label.field")
    .filter({ hasText: /^Title\b/ })
    .locator("input")
    .fill(title);
  await compose
    .locator("label.field")
    .filter({ hasText: /^Body\b/ })
    .locator("textarea")
    .fill(`# ${title}\n\nbody ${tag}`);
  await compose.getByTestId("compose-document").click();

  await expect(page.getByTestId("documents-list")).toContainText(title);
  const detail = page.getByTestId("documents-detail");
  await expect(detail).toBeVisible();
  await expect(page.getByTestId("documents-body")).toContainText(`body ${tag}`);
  await expect(page.locator(".problem")).toHaveCount(0);
});

test("@verify=D3.2 the detail, revisions and publish window operate", async ({
  page,
  request,
}) => {
  const tag = Date.now();
  const title = `Revision note ${tag}`;
  const composed = await invoke<{ id: string }>(request, "documents.compose", {
    title,
    body: `# ${title}\n\nfirst body`,
    publishable: false,
  });

  await page.goto("/documents");
  const row = page.getByTestId("documents-list").locator("tr", { hasText: title });
  await row.getByRole("button", { name: "Open" }).click();
  await expect(page.getByTestId("documents-body")).toContainText("first body");
  await expect(page.getByTestId("documents-revisions")).toContainText("created");

  // Update through the typed sheet: the record sheet binds the id and the If-Match version.
  await page.getByTestId("document-update").click();
  const update = page.getByTestId("action-sheet");
  await update
    .locator("label.form-row")
    .filter({ hasText: /^title\b/ })
    .locator("input")
    .fill(`${title} revised`);
  await update.getByRole("button", { name: "Invoke" }).click();
  await update.getByRole("button", { name: "Close" }).click();
  await expect(page.getByTestId("documents-revisions")).toContainText("updated");
  // Wait for the detail to re-render at the new version, so the publish/request sheet below
  // binds the If-Match the server now holds (the sheet carries the version at click time).
  await expect(page.getByTestId("documents-detail")).toContainText(`${title} revised`);

  // #2083/#2174: publication is a decision, not a click. With no approving gate the sheet shows
  // the server's refusal verbatim and the row stays out of the public window.
  await page.getByTestId("document-publish").click();
  const publish = page.getByTestId("action-sheet");
  // `publish` is a required boolean: the operator ticks the box to publish, clear to unpublish.
  await publish
    .locator("label.form-row")
    .filter({ hasText: /^publish\b/ })
    .locator("input[type=checkbox]")
    .check();
  await publish.getByRole("button", { name: "Invoke" }).click();
  await expect(publish.getByRole("alert")).toContainText("no completed approving decision");
  await expect(page.getByTestId("documents-detail")).toContainText("published —");
  await publish.getByRole("button", { name: "Close" }).click();

  // The author's signal is recorded on the row; the detail shows the requested timestamp.
  await page.getByTestId("document-request-publish").click();
  const requested = page.getByTestId("action-sheet");
  await requested.getByRole("button", { name: "Invoke" }).click();
  await requested.getByRole("button", { name: "Close" }).click();
  await expect(page.getByTestId("documents-detail")).toContainText(/requested \d{4}-/);

  // The requester opens the gate for this document; a second principal decides it. The handler
  // accepts only a decision created at or after the row's last change, so the gate follows the
  // request above. The deployed suite has one seat and cannot decide its own gate.
  test.skip(
    !isDevAuth(),
    "the governed publish needs a second principal; the deployed suite has one seat",
  );
  const gate = await invoke<{ id: string }>(request, "approvals.request", {
    gate: "documents.publish",
    kind: "gate",
    target: `document/${composed.id}`,
    proposed_input: { id: composed.id, publish: true },
    description: `e2e: publish ${title} under its gate`,
  });
  await decideAsReviewer(request, "approvals.decide", gate.id);

  // The approved publish stamps the row's public window and clears the request flag, so the
  // label leaves the requested state ("published <timestamp> · requested —").
  await page.getByTestId("document-publish").click();
  const approved = page.getByTestId("action-sheet");
  await approved
    .locator("label.form-row")
    .filter({ hasText: /^publish\b/ })
    .locator("input[type=checkbox]")
    .check();
  await approved.getByRole("button", { name: "Invoke" }).click();
  await approved.getByRole("button", { name: "Close" }).click();
  const detail = page.getByTestId("documents-detail");
  await expect(detail).toContainText(/published \d{4}-/);
  await expect(detail).toContainText("requested —");

  // Download returns the bytes the row hashes; the screen hands them over as a data link.
  await page.getByTestId("document-download").click();
  await expect(page.getByTestId("documents-download-link")).toBeVisible();
});

test("[four-state][empty] an empty documents read names how a document is created, never a fixture", async ({
  page,
}) => {
  await page.route(/\/api\/actions\/documents\.list\/invocations/, (route) =>
    route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({ output: { items: [], next_cursor: null } }),
    }),
  );
  await page.goto("/documents");
  await expect(
    page.getByText("No document matches. Compose one below, or clear the filters."),
  ).toBeVisible();
  await expect(page.getByTestId("documents-list")).toHaveCount(0);
  await expect(page.locator(".problem")).toHaveCount(0);
});

test("[four-state][error] a failed documents read is the error panel, with a retry", async ({ page }) => {
  await page.route(/\/api\/actions\/documents\.list\/invocations/, (route) =>
    route.fulfill({
      status: 500,
      contentType: "application/problem+json",
      body: JSON.stringify({ detail: "forced by the spec" }),
    }),
  );
  await page.goto("/documents");
  const panel = page.locator("div.panel.problem[role=alert]");
  await expect(panel.getByRole("heading", { name: "That did not load" })).toBeVisible();
  await expect(panel).toContainText("forced by the spec");
  await expect(panel.getByRole("button", { name: "Try again" })).toBeVisible();
});

test("@verify=D3.3 [four-state][refusal] refusals and empty states are honest", async ({ page, request }) => {
  const tag = Date.now();
  const title = `Published note ${tag}`;

  // #2083/#2174: creation is never publication. A compose that asks for public at creation is
  // refused by name and names the governed path, so no row can be born public.
  const refused = await request.post("/api/actions/documents.compose/invocations", {
    headers: authFor(),
    data: { input: { title, body: "published body", publishable: true } },
  });
  expect(refused.status()).toBe(409);
  const problem = (await refused.json()) as { type?: string; detail?: string };
  expect(problem.type).toBe("publish_requires_gate");
  expect(problem.detail).toContain("documents.publish");

  // Publish a draft through its approved gate, so the already-public refusal below is exercised
  // on a genuinely public row instead of one composed public (which the gate now refuses).
  const draft = await invoke<{ id: string; version: number }>(request, "documents.compose", {
    title,
    body: "published body",
  });
  test.skip(
    !isDevAuth(),
    "the governed publish needs a second principal; the deployed suite has one seat",
  );
  const gate = await invoke<{ id: string }>(request, "approvals.request", {
    gate: "documents.publish",
    kind: "gate",
    target: `document/${draft.id}`,
    proposed_input: { id: draft.id, publish: true },
    description: `e2e: publish ${title} under its gate`,
  });
  await decideAsReviewer(request, "approvals.decide", gate.id);
  await invoke(request, "documents.publish", { id: draft.id, publish: true }, draft.version);

  await page.goto("/documents");
  // An unmatched filter says what would create a document, never a fake row.
  const category = page
    .locator("label.filter")
    .filter({ hasText: /^Category\b/ })
    .locator("input");
  await category.fill(`none-${tag}`);
  await expect(
    page.getByText("No document matches. Compose one below, or clear the filters."),
  ).toBeVisible();
  await category.fill("");

  const row = page.getByTestId("documents-list").locator("tr", { hasText: title });
  await row.getByRole("button", { name: "Open" }).click();
  // Requesting a publish of an already-published output is the server's own 409, verbatim.
  await page.getByTestId("document-request-publish").click();
  const sheet = page.getByTestId("action-sheet");
  await sheet.getByRole("button", { name: "Invoke" }).click();
  await expect(sheet.getByRole("alert")).toContainText("already public");
});

// #2668 — the Standards tab reads the served standards record (same-origin pack GET), filters
// from the URL, and names an unpublished record instead of an empty table.

test("@verify=U1.1 the standards tab renders the served record and filters from the URL", async ({
  page,
}) => {
  await page.route(/\/design\/data\/standards\.json/, (route) =>
    route.fulfill({
      status: 200,
      contentType: "application/json",
      headers: {
        "x-record-version": "42",
        "x-record-lag": "0",
        "x-record-age-seconds": "5",
      },
      body: JSON.stringify({
        schema: "standards-record/v1",
        artefacts: [
          {
            id: "std-a",
            category: "project-dossier",
            standard: "MSP",
            status: "evidenced",
            due_state: "due",
            mandatory: true,
            package_key: "pkg-a",
            subject: { title: "P0 dossier", project_key: "P0" },
          },
          {
            id: "std-b",
            category: "raci",
            standard: "TOGAF",
            status: "absent",
            due_state: "due",
            mandatory: true,
            package_key: "pkg-b",
            subject: { title: "Architecture", project_key: "T9" },
          },
        ],
      }),
    }),
  );
  await page.goto("/documents?tab=standards");
  const list = page.getByTestId("standards-list");
  await expect(list).toBeVisible();
  await expect(list).toContainText("project-dossier");
  await expect(page.getByTestId("standards-freshness")).toContainText("record v42");
  await expect(list.locator('a[href="/design/docs/standards/std-a.html"]')).toBeVisible();
  await page.goto("/documents?tab=standards&status=absent");
  await expect(list).toContainText("raci");
  await expect(list).not.toContainText("project-dossier");
});

test("@verify=U1.2 an unpublished standards record is named, never an empty table", async ({
  page,
}) => {
  await page.route(/\/design\/data\/standards\.json/, (route) =>
    route.fulfill({ status: 404, body: "not found" }),
  );
  await page.goto("/documents?tab=standards");
  await expect(page.getByTestId("pack-unpublished")).toContainText("not published");
  await expect(page.getByTestId("standards-list")).toHaveCount(0);
});
