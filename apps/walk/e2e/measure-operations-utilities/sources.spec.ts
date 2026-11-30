import { expect, test } from "@playwright/test";

// Sources & retrieval: the plan gate, a capability-bound query's results, the intake catalogue,
// an empty answer and a read failure.

test.describe.configure({ mode: "serial" });

const CAPABILITY = { id: "00000000-0000-4000-8000-000000001001", key: "hiring", name: "Hiring", status: "active" };
const RESULT = { id: "00000000-0000-4000-8000-000000001002", source: "the hiring SOP", text: "check the requisition first" };
// AssetOut (crates/actions/src/authoring/mod.rs) carries `key`, never `title`/`name`; the old
// fixture invented `title`, which is why the always-empty first column could not be seen (#910).
const ASSET = { id: "00000000-0000-4000-8000-000000001003", key: "the hiring SOP", kind: "sop", status: "draft" };

/** Ensure these actions are in the role's manifest, so the screen's gate lets the read through. */
async function grant(page: any, ...names: string[]) {
  await page.route(/\/api\/actions$/, async (route: any) => {
    const response = await route.fetch();
    const body = await response.json();
    const present = new Set((body.actions ?? []).map((entry: any) => entry.name));
    for (const name of names) {
      if (!present.has(name)) body.actions = [...(body.actions ?? []), { name, kind: "internal" }];
    }
    await route.fulfill({ response, body: JSON.stringify(body) });
  });
}

function json(route: any, body: unknown) {
  return route.fulfill({ status: 200, contentType: "application/json", body: JSON.stringify({ output: body }) });
}

test("without knowledge.query the screen is the plan gate naming it", async ({ page }) => {
  await page.route(/\/api\/actions$/, async (route) => {
    const response = await route.fetch();
    const body = await response.json();
    body.actions = (body.actions ?? []).filter((entry: any) => entry.name !== "knowledge.query");
    await route.fulfill({ response, body: JSON.stringify(body) });
  });
  await page.goto("/knowledge/sources");
  await expect(page.getByRole("heading", { name: "Sources & retrieval is planned" })).toBeVisible();
  await expect(page.getByText(/knowledge\.query is not in this role's manifest/)).toBeVisible();
});

test("a query renders its results and the intake catalogue", async ({ page }) => {
  await page.route("**/api/actions/capabilities.list/invocations", (route: any) => json(route, { items: [CAPABILITY] }));
  await page.route("**/api/actions/knowledge.query/invocations", (route: any) => json(route, { items: [RESULT] }));
  await page.route("**/api/actions/authoring.assets/invocations", (route: any) => json(route, { items: [ASSET] }));
  await page.goto("/knowledge/sources");
  await expect(page.getByRole("heading", { name: "Sources & retrieval", level: 1 })).toBeVisible();
  await page.getByLabel("Knowledge query").fill("requisition");
  await page.getByRole("button", { name: "Query" }).click();
  await expect(page.getByTestId("sources-results")).toContainText("the hiring SOP");
  await expect(page.getByTestId("sources-assets")).toContainText("the hiring SOP");
});

test("an empty answer is the app's own message", async ({ page }) => {
  await page.route("**/api/actions/capabilities.list/invocations", (route: any) => json(route, { items: [CAPABILITY] }));
  await page.route("**/api/actions/knowledge.query/invocations", (route: any) => json(route, { items: [] }));
  await page.route("**/api/actions/authoring.assets/invocations", (route: any) => json(route, { items: [] }));
  await page.goto("/knowledge/sources");
  await page.getByLabel("Knowledge query").fill("nothing");
  await page.getByRole("button", { name: "Query" }).click();
  await expect(page.getByText("No knowledge result for this query.")).toBeVisible();
});

test("a read failure is the problem panel", async ({ page }) => {
  await page.route("**/api/actions/capabilities.list/invocations", (route: any) => json(route, { items: [CAPABILITY] }));
  await page.route("**/api/actions/knowledge.query/invocations", (route: any) =>
    route.fulfill({
      status: 500,
      contentType: "application/problem+json",
      body: JSON.stringify({ title: "Internal Server Error", status: 500, detail: "the knowledge read failed" }),
    }),
  );
  await page.route("**/api/actions/authoring.assets/invocations", (route: any) => json(route, { items: [] }));
  await page.goto("/knowledge/sources");
  await page.getByLabel("Knowledge query").fill("requisition");
  await page.getByRole("button", { name: "Query" }).click();
  await expect(page.locator(".problem")).toContainText("the knowledge read failed");
});

// #910. `CapabilityListIn` flattens `PageIn`, so the limit must ride at the top level; a nested
// `{ page: { limit } }` is silently ignored and the server's default applies.
test("the capability read sends the flattened paging shape the action accepts", async ({ page }) => {
  await grant(page, "capabilities.list");
  let sent: any = null;
  await page.route("**/api/actions/capabilities.list/invocations", async (route: any) => {
    sent = route.request().postDataJSON();
    await json(route, { items: [CAPABILITY] });
  });
  await page.route("**/api/actions/knowledge.query/invocations", (route: any) => json(route, { items: [] }));
  await page.route("**/api/actions/authoring.assets/invocations", (route: any) => json(route, { items: [] }));
  await page.goto("/knowledge/sources");
  await expect(page.getByRole("heading", { name: "Sources & retrieval", level: 1 })).toBeVisible();
  // The read fires as the screen mounts, so poll rather than assume it has already landed.
  // The client posts `{ input }` (src/api/client.js); the action's input is the flattened PageIn.
  await expect.poll(() => sent?.input?.limit).toBe(100);
  expect(sent?.input?.page).toBeUndefined();
});

// #1051. `knowledge.query` without `capabilities.list`: the filter is unavailable, so the query
// runs without a capability instead of being refused.
test("a query without capabilities.list sends no capability_id", async ({ page }) => {
  await page.route(/\/api\/actions$/, async (route: any) => {
    const response = await route.fetch();
    const body = await response.json();
    body.actions = (body.actions ?? []).filter((entry: any) => entry.name !== "capabilities.list");
    await route.fulfill({ response, body: JSON.stringify(body) });
  });
  let sent: any;
  await page.route("**/api/actions/knowledge.query/invocations", (route: any) => {
    sent = route.request().postDataJSON();
    return json(route, { items: [] });
  });
  await page.goto("/knowledge/sources");
  await page.getByLabel("Knowledge query").fill("requisition");
  await page.getByRole("button", { name: "Query" }).click();
  await expect.poll(() => sent?.input?.query).toBe("requisition");
  expect(sent?.input?.capability_id).toBeUndefined();
  await expect(page.getByText(/the capability filter is unavailable/)).toBeVisible();
});


// #910. The sources screen's intake read takes the app's own shape — `{}`
// (apps/web/src/screens/sources.rs:53) — and must never wrap it in a nested `page`:
// `AuthoringAssetsIn` flattens `PageIn` (authoring/mod.rs:242-243), so a nested page is silently
// ignored and the server default applies.
test("the intake catalogue read carries no nested page envelope", async ({ page }) => {
  await grant(page, "authoring.assets");
  await page.route("**/api/actions/capabilities.list/invocations", (route: any) =>
    json(route, { items: [CAPABILITY] }),
  );
  let sent: any = null;
  await page.route("**/api/actions/authoring.assets/invocations", async (route: any) => {
    sent = route.request().postDataJSON();
    await json(route, { items: [ASSET] });
  });
  await page.goto("/knowledge/sources");
  await expect(page.getByTestId("sources-assets")).toContainText("the hiring SOP");
  expect(sent?.input).toEqual({});
  expect(sent?.input?.page).toBeUndefined();
});
