import { expect, test, type APIRequestContext } from "./fixture";
import { getJson, invoke } from "./helpers";

// #3179 (T18) — the repository connect and manage screen. The reads and writes are the real
// `repositories.*` actions over the tenant's rows; the empty and error states stub the server's
// own shapes, never a screen fixture.

let sequence = 0;
function unique(prefix: string): string {
  sequence += 1;
  return `${prefix} ${Date.now()}-${sequence}`;
}

type Project = { id: string; key: string; name: string };

async function project(request: APIRequestContext, title: string): Promise<Project> {
  return invoke<Project>(request, "projects.create", {
    title,
    project_type_code: "delivery",
  });
}

test("[four-state][empty] an empty repository registry shows the empty state", async ({ page }) => {
  await page.route("**/api/actions/repositories.list/invocations", (route) =>
    route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({ output: { items: [] } }),
    }),
  );
  await page.goto("/repositories");
  await expect(page.getByRole("heading", { name: "Repositories", level: 1 })).toBeVisible();
  await expect(page.getByText("No repository is connected in this tenant yet.")).toBeVisible({ timeout: 30_000 });
  await expect(page.locator(".problem")).toHaveCount(0);
});

test("[four-state][error] a failed repository read is the error panel, with a retry", async ({
  page,
}) => {
  await page.route("**/api/actions/repositories.list/invocations", (route) =>
    route.fulfill({
      status: 500,
      contentType: "application/problem+json",
      body: JSON.stringify({ detail: "forced by the spec" }),
    }),
  );
  await page.goto("/repositories");
  const panel = page.locator("div.panel.problem[role=alert]");
  await expect(panel.getByRole("heading", { name: "That did not load" })).toBeVisible({ timeout: 30_000 });
  await expect(panel).toContainText("forced by the spec");
  await expect(panel.getByRole("button", { name: "Try again" })).toBeVisible();
});

test("@verify=DEVUIP1.1 [four-state][happy] connecting and linking a repository from the app", async ({
  page,
  request,
}) => {
  const projectRow = await project(request, unique("e2e repository project"));
  const alias = `e2e-github-${Date.now()}`;
  await invoke(request, "secrets.create", { name: alias, value: "e2e-sealed-value" });
  const slug = `nonagenticai/conveyor-${Date.now()}`;
  const expectedUrl = `https://github.com/${slug}.git`;

  await page.goto("/repositories");
  await expect(page.getByRole("heading", { name: "Repositories", level: 1 })).toBeVisible();
  await page.getByTestId("repository-url").fill(slug);
  await page.getByTestId("repository-installation").fill("inst-e2e-3179");
  await page.getByTestId("repository-credential-alias").fill(alias);
  await page.getByTestId("repository-project").selectOption(projectRow.id);
  await page.getByTestId("repository-connect").click();

  await expect(page.getByTestId("repositories-notice")).toContainText("Connected", {
    timeout: 30_000,
  });
  const row = page.getByTestId("repository-row").filter({ hasText: expectedUrl });
  await expect(row).toBeVisible();
  await expect(row.getByTestId("repository-probe-state")).toContainText("credential configured");
  await expect(row.getByTestId("repository-link-state")).toContainText("linked");

  // The project page shows the linked repository from its own server read.
  await page.goto(`/projects/${projectRow.id}`);
  await expect(page.getByTestId("project-repositories")).toContainText(expectedUrl, {
    timeout: 30_000,
  });
});

test("@verify=DEVUIP1.2 [four-state][refusal] a connect without a credential alias is refused", async ({
  page,
  request,
}) => {
  const projectRow = await project(request, unique("e2e repository refusal project"));
  const slug = `nonagenticai/refused-${Date.now()}`;

  await page.goto("/repositories");
  await expect(page.getByRole("heading", { name: "Repositories", level: 1 })).toBeVisible();
  await page.getByTestId("repository-url").fill(slug);
  await page.getByTestId("repository-installation").fill("inst-refused");
  await page.getByTestId("repository-project").selectOption(projectRow.id);
  // Leave the credential alias empty and submit.
  await page.getByTestId("repository-connect").click();

  const notice = page.getByTestId("repositories-notice");
  await expect(notice).toContainText("repositories.create refused", { timeout: 30_000 });

  // No repository and no link was created.
  const stored = await invoke<{ items: { url: string }[] }>(request, "repositories.list", {});
  expect(stored.items.some((item) => item.url.includes(slug))).toBeFalsy();
  const view = await getJson<{ repositories: { url: string }[] }>(
    request,
    `/api/projects/${projectRow.id}`,
  );
  expect(view.repositories.some((item) => item.url.includes(slug))).toBeFalsy();
});
