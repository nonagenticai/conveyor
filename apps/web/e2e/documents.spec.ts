import { expect, test } from "./fixture";

import { invoke } from "./helpers";

// conveyor#1702 D3 — the first-class /documents destination: the list and its filters, the
// Markdown body, the revisions and the publish window. Every document is created through the
// action API; the screen renders the server's rows, never a fixture.

test("@verify=D3.1 /documents is a real destination and compose creates a document", async ({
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
  await invoke(request, "documents.compose", {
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

  // Publish (alice is an admin of dev-a): the server stamps the public window and the revision.
  await page.getByTestId("document-publish").click();
  const publish = page.getByTestId("action-sheet");
  // `publish` is a required boolean: the operator ticks the box to publish, clear to unpublish.
  await publish
    .locator("label.form-row")
    .filter({ hasText: /^publish\b/ })
    .locator("input[type=checkbox]")
    .check();
  await publish.getByRole("button", { name: "Invoke" }).click();
  await publish.getByRole("button", { name: "Close" }).click();
  // The publish writer stamps the row's public window; the detail shows the timestamp.
  await expect(page.getByTestId("documents-detail")).toContainText(/published \d{4}-/);

  // Download returns the bytes the row hashes; the screen hands them over as a data link.
  await page.getByTestId("document-download").click();
  await expect(page.getByTestId("documents-download-link")).toBeVisible();
});

test("@verify=D3.3 refusals and empty states are honest", async ({ page, request }) => {
  const tag = Date.now();
  const title = `Published note ${tag}`;
  await invoke(request, "documents.compose", {
    title,
    body: "published body",
    publishable: true,
  });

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
