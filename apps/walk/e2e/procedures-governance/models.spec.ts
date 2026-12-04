import { expect, test } from "@playwright/test";

// Models: the plan gate, the list, the detail with its views, an edit carrying If-Match, the
// empty repository and a read failure.
//
// @verify=walk-parity.3 — the model trace affordance on trace_links.list and the compare
// affordance; the whole procedures-governance directory is the scenario's Verify command.

test.describe.configure({ mode: "serial" });

const MODEL = {
  id: "00000000-0000-4000-8000-000000000801",
  project_id: null,
  language: "UML",
  language_version: "2.5",
  title: "The order fulfilment model",
  description: "The classes and flows behind order fulfilment.",
  head_revision: 5,
  published_revision_id: "r4",
  meta: {},
  version: 6,
  created_at: "2026-11-01T09:00:00Z",
  updated_at: "2026-11-20T09:00:00Z",
};
const VIEW = { id: "00000000-0000-4000-8000-000000000802", version: 2, name: "Class diagram", kind: "class", status: "generated" };

function json(route: any, body: unknown) {
  return route.fulfill({ status: 200, contentType: "application/json", body: JSON.stringify({ output: body }) });
}

test("without models.list the screen is the plan gate naming it", async ({ page }) => {
  await page.route(/\/api\/actions$/, async (route) => {
    const response = await route.fetch();
    const body = await response.json();
    body.actions = (body.actions ?? []).filter((entry: any) => entry.name !== "models.list");
    await route.fulfill({ response, body: JSON.stringify(body) });
  });
  await page.goto("/design/models");
  await expect(page.getByRole("heading", { name: "Models is planned" })).toBeVisible();
  await expect(page.getByText(/models\.list is not in this role's manifest/)).toBeVisible();
});

// #1049: the detail read is gated like the list, not issued without the action.
test("without models.get the detail names it", async ({ page }) => {
  await page.route(/\/api\/actions$/, async (route) => {
    const response = await route.fetch();
    const body = await response.json();
    body.actions = (body.actions ?? []).filter((entry: any) => entry.name !== "models.get");
    await route.fulfill({ response, body: JSON.stringify(body) });
  });
  await page.goto(`/design/models/${MODEL.id}`);
  await expect(page.getByRole("heading", { name: "Not yet live" })).toBeVisible();
  await expect(page.getByText(/models\.get is not in this principal's manifest/)).toBeVisible();
});

test("the list renders each model and its revisions", async ({ page }) => {
  await page.route("**/api/actions/models.list/invocations", (route: any) => json(route, { items: [MODEL] }));
  // #1049: the list asks for its limit flat; the action flattens PageIn, so {page:{limit}} was ignored.
  const listRequest = page.waitForRequest((request) => request.url().includes("models.list/invocations"));
  await page.goto("/design/models");
  await expect(page.getByRole("heading", { name: "Models", level: 1 })).toBeVisible();
  await expect(page.getByTestId("models-list")).toContainText("The order fulfilment model");
  await expect(page.getByTestId("models-list")).toContainText("UML 2.5");
  await expect(page.getByRole("button", { name: "New model" })).toBeVisible();
  await expect(page.getByRole("button", { name: "Import XMI" })).toBeVisible();
  const body = (await listRequest).postDataJSON();
  expect(body.input.limit).toBe(100);
  expect(body.input.page).toBeUndefined();
});

// #1049: publish carries the model's version; generate carries the view's id and version.
test("publish and generate carry the headers and ids the handlers require", async ({ page }) => {
  await page.route("**/api/actions/models.get/invocations", (route: any) => json(route, MODEL));
  await page.route("**/api/actions/model_views.list/invocations", (route: any) => json(route, { items: [VIEW] }));
  let publishIfMatch: string | undefined;
  await page.route("**/api/actions/models.publish/invocations", async (route: any) => {
    publishIfMatch = route.request().headers()["if-match"];
    await json(route, {});
  });
  let generateInput: any;
  let generateIfMatch: string | undefined;
  await page.route("**/api/actions/model_views.generate/invocations", async (route: any) => {
    generateInput = route.request().postDataJSON();
    generateIfMatch = route.request().headers()["if-match"];
    await json(route, {});
  });
  await page.goto(`/design/models/${MODEL.id}`);
  await page.getByRole("button", { name: "Publish" }).click();
  const publish = page.getByRole("dialog", { name: "Publish" });
  await publish.getByRole("button", { name: "Submit" }).click();
  await expect.poll(() => publishIfMatch).toBe("6");
  await page.getByTestId("models-views").getByRole("button", { name: "Generate" }).click();
  const generate = page.getByRole("dialog", { name: /Generate Class diagram/ });
  await generate.getByRole("button", { name: "Submit" }).click();
  await expect.poll(() => generateInput?.input?.view_id).toBe(VIEW.id);
  expect(generateIfMatch).toBe("2");
});

// #1049: a failed views read is shown, not "nothing to show".
test("a failed views read is the problem panel", async ({ page }) => {
  await page.route("**/api/actions/models.get/invocations", (route: any) => json(route, MODEL));
  await page.route("**/api/actions/model_views.list/invocations", (route: any) =>
    route.fulfill({
      status: 500,
      contentType: "application/problem+json",
      body: JSON.stringify({ title: "Internal Server Error", status: 500, detail: "the views read failed" }),
    }),
  );
  await page.goto(`/design/models/${MODEL.id}`);
  await expect(page.getByText("The views read failed; no view is shown.")).toBeVisible();
});

test("the detail renders the model and its views", async ({ page }) => {
  await page.route("**/api/actions/models.get/invocations", (route: any) => json(route, MODEL));
  await page.route("**/api/actions/model_views.list/invocations", (route: any) => json(route, { items: [VIEW] }));
  await page.goto(`/design/models/${MODEL.id}`);
  await expect(page.getByRole("heading", { name: "The order fulfilment model" })).toBeVisible();
  await expect(page.getByTestId("models-views")).toContainText("Class diagram");
  await expect(page.getByRole("button", { name: "Validate" })).toBeVisible();
  await expect(page.getByRole("button", { name: "Publish" })).toBeVisible();
});

// #1457 P3: the model's traceability is one control away, on the existing trace read.
test("the detail renders the model's trace links", async ({ page }) => {
  await page.route("**/api/actions/models.get/invocations", (route: any) => json(route, MODEL));
  await page.route("**/api/actions/model_views.list/invocations", (route: any) => json(route, { items: [] }));
  const linkBodies: any[] = [];
  await page.route("**/api/actions/trace_links.list/invocations", (route: any) => {
    linkBodies.push(route.request().postDataJSON());
    return json(route, {
      items: [
        {
          id: "00000000-0000-4000-8000-000000000803",
          from_type: "artefact",
          from_id: MODEL.id,
          to_type: "card",
          to_id: "00000000-0000-4000-8000-000000000804",
          kind: "traces",
          created_at: "2026-11-02T09:00:00Z",
        },
      ],
    });
  });
  await page.goto(`/design/models/${MODEL.id}`);
  await expect(page.getByTestId("models-trace")).toContainText("traces");
  // Both ends are asked for, so the model's own links are never off page one.
  expect(linkBodies.some((body) => body?.input?.from_id === MODEL.id)).toBe(true);
  expect(linkBodies.some((body) => body?.input?.to_id === MODEL.id)).toBe(true);
});

test("an edit carries the row's version as If-Match", async ({ page }) => {
  await page.route("**/api/actions/models.get/invocations", (route: any) => json(route, MODEL));
  await page.route("**/api/actions/model_views.list/invocations", (route: any) => json(route, { items: [] }));
  let sentIfMatch: string | undefined;
  await page.route("**/api/actions/models.update/invocations", async (route: any) => {
    sentIfMatch = route.request().headers()["if-match"];
    await json(route, {});
  });
  await page.goto(`/design/models/${MODEL.id}`);
  await page.getByRole("button", { name: "Edit" }).click();
  const dialog = page.getByRole("dialog", { name: "Edit The order fulfilment model" });
  await expect(dialog).toBeVisible();
  await dialog.getByRole("button", { name: "Submit" }).click();
  await expect.poll(() => sentIfMatch).toBe("6");
  await expect(dialog).toBeHidden({ timeout: 10_000 });
});

test("the empty list is the app's own message", async ({ page }) => {
  await page.route("**/api/actions/models.list/invocations", (route: any) => json(route, { items: [] }));
  await page.goto("/design/models");
  await expect(page.getByText("No model yet. This is the empty state, not an error.")).toBeVisible();
});

test("a read failure is the problem panel", async ({ page }) => {
  await page.route("**/api/actions/models.list/invocations", (route: any) =>
    route.fulfill({
      status: 500,
      contentType: "application/problem+json",
      body: JSON.stringify({ title: "Internal Server Error", status: 500, detail: "the models read failed" }),
    }),
  );
  await page.goto("/design/models");
  await expect(page.locator(".problem")).toContainText("the models read failed");
});
