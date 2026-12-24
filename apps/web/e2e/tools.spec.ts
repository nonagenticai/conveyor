import { expect, test, type APIRequestContext, type Page } from "./fixture";

import { activateJob, createActiveBinding, invoke, isDevAuth } from "./helpers";

const baseURL = process.env.BASE_URL ?? "http://127.0.0.1:8931";

/** Swap the dev cookie. The file's storageState is alice (admin of dev-a). */
async function as(page: Page, login: string) {
  const host = new URL(baseURL).hostname;
  await page.context().addCookies([
    { name: "conveyor_dev", value: login, domain: host, path: "/" },
  ]);
}

// T18-4 (#565) P1 — Tools. The grant can only narrow (a widened ceiling is the server's
// `403 tool_effect_forbidden`), and a failed probe disables the bindings that would serve new
// runs. The fixtures create a real active job binding and publish the embedded manifests
// through the actions; nothing is route-mocked.

let sequence = 0;
function unique(prefix: string): string {
  sequence += 1;
  return `${prefix} ${Date.now()}-${sequence}`;
}

type ToolkitRow = { id: string; key: string; toolkit_version: number; status: string };

async function binding(request: APIRequestContext): Promise<string> {
  const industry = await invoke<{ id: string }>(request, "industries.create", {
    key: `e2e_tools_industry_${Date.now()}`.slice(0, 40),
    name: unique("e2e tools industry"),
  });
  const department = await invoke<{ id: string }>(request, "departments.create", {
    name: unique("e2e tools department"),
    industry_id: industry.id,
    ordinal: 1,
    is_primary: true,
  });
  const position = await invoke<{ id: string }>(request, "job_catalogue.create", {
    job_key: `e2e_tools_position_${Date.now()}`.slice(0, 60),
    industry_id: industry.id,
    family: "engineering",
    title: unique("e2e tools position"),
    definition: {
      charter: "The e2e tools fixture position; publish and bind its release.",
      limits: { max_iterations: 4 },
    },
    departments: [{ department_id: department.id, ordinal: 1, is_primary: true }],
  });
  // A job is born a draft; only an active job may publish a release or be bound.
  await activateJob(request, position.id);
  const release = await invoke<{ id: string; release_hash: string }>(
    request,
    "job_releases.publish",
    { job_id: position.id },
  );
  const agents = await invoke<{ items: { id: string }[] }>(request, "capability_agents.list", {
    page: { limit: 1 },
  });
  const agent = agents.items[0];
  expect(agent, "the dev seed carries one fixture capability agent").toBeTruthy();
  const created = await createActiveBinding<{ id: string }>(request, {
    job_id: position.id,
    release_id: release.id,
    executor_kind: "internal_agent",
    capability_agent_id: agent!.id,
  });
  return created.id;
}

/**
 * Publish the embedded manifests, then name one published toolkit version.
 *
 * Named, not `items[0]`: the list's order follows the newest publish, and #958's internal
 * `ops` toolkit (no probe destination, a destructive ceiling) is published last. This file's
 * two premises need an external toolkit whose strongest effect is below `destructive` and
 * whose probe is a real destination — `coding`, the row the first-of-list pick resolved to
 * before that toolkit existed.
 */
async function toolkit(request: APIRequestContext): Promise<ToolkitRow> {
  await invoke(request, "toolkits.publish", {});
  const page = await invoke<{ items: ToolkitRow[] }>(request, "toolkits.list", {
    page: { limit: 200 },
    status: "published",
  });
  const row = page.items.find((item) => item.key === "coding");
  expect(row, "toolkits.publish makes the embedded manifests readable").toBeTruthy();
  return row!;
}

function notice(page: Page) {
  return page.getByTestId("tools-notice");
}

test("[four-state][refusal] a widened grant is refused", async ({ page, request }) => {
  const jobBindingId = await binding(request);
  const published = await toolkit(request);

  await page.goto("/tools");
  await expect(page.getByRole("heading", { name: "Tools" })).toBeVisible();
  await page.getByRole("tab", { name: "Bindings & grants", exact: true }).click();

  await page.getByLabel("Toolkit id").fill(published.id);
  await page.getByLabel("Job binding id").fill(jobBindingId);
  // Above the toolkit's strongest published effect: the grant narrows only.
  await page.getByLabel("Effect ceiling").selectOption("destructive");
  await page.getByRole("button", { name: "Save the binding" }).click();

  // The server's own code is shown; nothing is written for this grant.
  await expect(notice(page)).toContainText("tool_effect_forbidden");
  const grants = await invoke<{ items: { toolkit_id?: string }[] }>(request, "tool_bindings.list", {
    page: { limit: 200 },
    job_binding_id: jobBindingId,
  });
  expect(grants.items.some((row) => row.toolkit_id === published.id)).toBeFalsy();
});

test("a failed probe unbinds new runs", async ({ page, request }) => {
  const jobBindingId = await binding(request);
  const published = await toolkit(request);
  const created = await invoke<{ id: string }>(request, "tool_bindings.create", {
    job_binding_id: jobBindingId,
    toolkit_id: published.id,
    effect_ceiling: "read",
  });

  await page.goto("/tools");
  await expect(page.getByRole("heading", { name: "Tools" })).toBeVisible();
  await page.getByRole("tab", { name: "Probes", exact: true }).click();

  // The coding toolkit is deployment-only non-model config (its destination env var is unset
  // in dev, and it is outside the tenant service catalogue): the probe is `unconfigured`,
  // which disables the bindings that would serve new runs. The per-row control probes that
  // toolkit's own key — the same `tools.probe` the typed field sends, no web-side tool list.
  await page.locator(`[data-probe="${published.key}"]`).click();
  const probeTable = page.getByTestId("tools-probe");
  await expect(probeTable).toContainText("unconfigured");
  await expect(probeTable.locator("tbody tr").first()).toContainText(published.key);
  await expect(probeTable.locator("tbody tr").first()).toContainText("1");

  // The grant is now disabled in the ledger of grants; in-flight runs are untouched by the
  // broker (the screen says so rather than implying the run is killed).
  await page.getByRole("tab", { name: "Bindings & grants", exact: true }).click();
  // The full id, not its visible prefix: a UUIDv7's first eight characters change only about
  // every 65 s, and another grant created in the same window would share them.
  const grant = page
    .getByTestId("tools-bindings")
    .locator(`tr[data-grant-id="${created.id}"]`);
  await expect(grant).toContainText("disabled");
  await expect(page.getByTestId("tools-bindings")).toContainText("in-flight");
});

test("the tools screen has no horizontal page scroll at 1280 and 390", async ({ page }) => {
  await page.goto("/tools");
  await expect(page.getByRole("heading", { name: "Tools" })).toBeVisible();
  for (const width of [1280, 390]) {
    await page.setViewportSize({ width, height: 900 });
    const overflow = await page.evaluate(
      () => document.documentElement.scrollWidth - document.documentElement.clientWidth,
    );
    expect(overflow, `width ${width}`).toBeLessThanOrEqual(0);
  }
});

// #848 — `fr-test`'s kata/execution tenant publishes no toolkit and stays that way for the
// whole suite, so the catalogue's own Empty is asserted without depending on spec order.
// @verify=t14-tools-page-states — an empty read and a failed read are honest states, never a
// fixture rendered as if it were data.
test("[four-state][empty] an empty tenant gets the empty catalogue", async ({ page }) => {
  test.skip(!isDevAuth(), "the deployed suite has one principal; fr-test is a dev seed");
  await as(page, "fr-test");
  await page.goto("/tools");
  await expect(page.getByRole("heading", { name: "Tools", exact: true })).toBeVisible();
  await expect(page.getByText("No published tool in this tenant")).toBeVisible();
});

test("[four-state][error] a failed tools read is the error panel, with a retry", async ({ page }) => {
  await page.route(/\/api\/actions\/tools\.list\/invocations/, (route) =>
    route.fulfill({
      status: 500,
      contentType: "application/problem+json",
      body: JSON.stringify({ detail: "forced by the spec" }),
    }),
  );
  await page.goto("/tools");
  const panel = page.locator("div.panel.problem[role=alert]");
  await expect(panel.getByRole("heading", { name: "That did not load" })).toBeVisible();
  await expect(panel).toContainText("forced by the spec");
  await expect(panel.getByRole("button", { name: "Try again" })).toBeVisible();
});

// #1730 — the catalogue from the live publish.
// @verify=t14-tools-page-lists-registry — the rows come from the live `tools.list`, not a fixture.
test("[four-state][happy] the catalogue renders a live published tool", async ({ page, request }) => {
  const published = await toolkit(request);
  // The embedded manifests publish more than one 200-row page, and `coding` is published first
  // (oldest rows, so outside the newest-first first page). Read every page the way the screen's
  // `read_all_nested_rows` does, not just page one.
  const items: { toolkit: string; tool: string }[] = [];
  let cursor: string | undefined;
  for (let pages = 0; pages < 50; pages += 1) {
    const input = cursor
      ? { page: { limit: 200, cursor } }
      : { page: { limit: 200 } };
    const cataloguePage = await invoke<{
      items: { toolkit: string; tool: string }[];
      next_cursor?: string | null;
    }>(request, "tools.list", input);
    items.push(...cataloguePage.items);
    if (!cataloguePage.next_cursor) break;
    cursor = cataloguePage.next_cursor;
  }
  const row = items.find((item) => item.toolkit === published.key);
  expect(row, "the published coding toolkit has at least one tool").toBeTruthy();

  await page.goto("/tools");
  await expect(page.getByRole("heading", { name: "Tools" })).toBeVisible();
  const catalogue = page.getByTestId("tools-catalogue");
  await expect(catalogue).toContainText(published.key);
  await expect(catalogue).toContainText(row!.tool);
});

// #1730 — the call form. The success and refusal halves are route-stubbed so the spec reads the
// rendering contract, not a service's state: no external destination is configured in dev.
// @verify=t14-tools-page-call — the engine's answer and its typed refusal (with request id) render
// unchanged.
test("a call dispatches tools.call and renders the answer and refusals verbatim", async ({
  page,
}) => {
  const sent: { path: string; tool: string }[] = [];
  await page.route("**/api/actions/tools.call/invocations", (route) => {
    const body = route.request().postDataJSON() as { input: { tool: string } };
    sent.push({ path: new URL(route.request().url()).pathname, tool: body.input.tool });
    if (body.input.tool.endsWith(".answer")) {
      return route.fulfill({
        status: 200,
        contentType: "application/json",
        body: JSON.stringify({
          output: { status: "ok", data: { stub: true } },
          request_id: "req-answer",
          duration_ms: 1,
        }),
      });
    }
    if (body.input.tool.endsWith(".error")) {
      return route.fulfill({
        status: 500,
        contentType: "application/problem+json",
        body: JSON.stringify({ detail: "the broker failed", request_id: "req-500" }),
      });
    }
    return route.fulfill({
      status: 422,
      contentType: "application/problem+json",
      body: JSON.stringify({
        type: "action-invalid-input",
        status: 422,
        detail: "the input does not match the action schema",
        request_id: "req-refused",
        errors: [{ field: "run_id", code: "invalid_value", detail: "must be a uuid" }],
      }),
    });
  });

  await page.goto("/tools");
  await expect(page.getByRole("heading", { name: "Tools" })).toBeVisible();
  const callTool = page.getByLabel("Call tool");
  const callRun = page.getByLabel("Call run");
  const callInput = page.getByLabel("Call input");
  const callButton = page.getByRole("button", { name: "Call", exact: true });

  await callTool.fill("stubs.answer");
  await callRun.fill("0190a4c2-0000-7000-8000-000000000000");
  await callInput.fill('{"question":"answer"}');
  await callButton.click();
  await expect(page.getByTestId("tools-call-output")).toContainText('"stub": true');

  await callTool.fill("stubs.refuse");
  await callButton.click();
  const refusal = page.getByTestId("tools-call-refusal");
  await expect(refusal).toContainText("422");
  await expect(refusal).toContainText("the input does not match the action schema");
  await expect(refusal).toContainText("run_id");
  await expect(refusal).toContainText("invalid_value");
  // The engine's own problem document, not the client's paraphrase: the machine code and the
  // request id survive a 4xx (the shared classifier drops both, `invoke_refusal` keeps them).
  await expect(refusal).toContainText("[action-invalid-input]");
  await expect(refusal).toContainText("request req-refused");

  await callTool.fill("stubs.error");
  await callButton.click();
  await expect(refusal).toContainText("500: the broker failed · request req-500");

  expect(sent[0].path).toBe("/api/actions/tools.call/invocations");
  expect(sent[0].tool).toBe("stubs.answer");
});

// @verify=t14-tools-page-probe — the measured row renders probe state, HTTP status and latency.
test("a live probe row renders its probe state, HTTP status and latency", async ({ page }) => {
  await page.route("**/api/actions/tools.probe/invocations", async (route) => {
    const body = route.request().postDataJSON() as { input?: { toolkit?: string } };
    const key = body.input?.toolkit ?? "stubs";
    await route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({
        output: {
          toolkits: [
            {
              key,
              toolkit_version: 1,
              service: "tts",
              probe: "live",
              http_status: 200,
              latency_ms: 42,
              bindings_disabled: 0,
              bindings_restored: 0,
              detail: "healthy",
            },
          ],
        },
        request_id: "req-probe",
        duration_ms: 1,
      }),
    });
  });

  await page.goto("/tools");
  await expect(page.getByRole("heading", { name: "Tools" })).toBeVisible();
  await page.getByRole("tab", { name: "Probes", exact: true }).click();
  await page.getByLabel("Probe toolkit").fill("stubs");
  await page.getByRole("button", { name: "Probe", exact: true }).click();

  const table = page.getByTestId("tools-probe");
  await expect(table).toContainText("live");
  await expect(table).toContainText("200");
  await expect(table).toContainText("42 ms");
});

// #1730 — extensibility: a tool the client has never seen is rendered from the row and its
// canonical name is what the call dispatches. No tool name is hardcoded in the screen.
// @verify=t14-tools-page-extensible — a tool the client never hardcoded is listed and callable.
test("an unseen catalogue row renders and its call dispatches that name", async ({ page }) => {
  const dispatched: { path: string; tool: string }[] = [];
  await page.route("**/api/actions/tools.list/invocations", (route) =>
    route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({
        output: {
          items: [
            {
              toolkit: "unseen_toolkit",
              toolkit_version: 1,
              tool: "unseen_op",
              effect: "read",
              idempotency: "required",
              status: "published",
              summary: "a toolkit the client never hardcoded",
            },
          ],
        },
        request_id: "req-list",
      }),
    }),
  );
  await page.route("**/api/actions/tools.call/invocations", (route) => {
    const body = route.request().postDataJSON() as { input: { tool: string } };
    dispatched.push({
      path: new URL(route.request().url()).pathname,
      tool: body.input.tool,
    });
    return route.fulfill({
      status: 200,
      contentType: "application/json",
      body: JSON.stringify({ output: { status: "ok" }, request_id: "req-call" }),
    });
  });

  await page.goto("/tools");
  const catalogue = page.getByTestId("tools-catalogue");
  await expect(catalogue).toContainText("unseen_toolkit");
  await expect(catalogue).toContainText("unseen_op");

  await page.locator('[data-tool="unseen_toolkit.unseen_op"]').click();
  await expect(page.getByLabel("Call tool")).toHaveValue("unseen_toolkit.unseen_op");

  await page.getByLabel("Call run").fill("0190a4c2-0000-7000-8000-000000000000");
  await page.getByLabel("Call input").fill("{}");
  await page.getByRole("button", { name: "Call", exact: true }).click();

  await expect.poll(() => dispatched.length).toBeGreaterThan(0);
  expect(dispatched[0].path).toBe("/api/actions/tools.call/invocations");
  expect(dispatched[0].tool).toBe("unseen_toolkit.unseen_op");
});

// @verify=t14-tools-page-nav — a role holding `tools.list` sees the destination in the shell; the
// structural gate for a role without the scope is the `status.rs` unit test.
test("the shell carries the Tools destination", async ({ page }) => {
  await page.goto("/");
  await expect(page.locator(".sidebar").getByRole("link", { name: "Tools" })).toBeVisible();
});

// @verify=TOOLS1.1 conveyor#2733 — /tools reaches the studio's eight tabs; the BYO import,
// Storage and Credential profiles views render; tools.retire and tool_authoring.draft are
// offered only when the manifest grants them.
test("@verify=TOOLS1.1 the tools tabs render BYO storage and credential views", async ({
  page,
  request,
}) => {
  // Given a tenant with a toolkit and binding.
  const jobBindingId = await binding(request);
  const published = await toolkit(request);
  await invoke(request, "tool_bindings.create", {
    job_binding_id: jobBindingId,
    toolkit_id: published.id,
    effect_ceiling: "read",
  });
  const secretName = `e2e_tools_credential_${Date.now()}`;
  await invoke(request, "secrets.create", { name: secretName, value: "e2e-sealed-value" });

  // When the operator opens /tools?tab=byo ...
  await page.goto("/tools?tab=byo");
  await expect(page.getByRole("heading", { name: "Tools", exact: true })).toBeVisible();
  for (const label of [
    "Toolkits",
    "Bindings & grants",
    "Calls ledger",
    "Probes",
    "BYO import",
    "Tool authoring",
    "Storage",
    "Credential profiles",
  ]) {
    await expect(page.getByRole("tab", { name: label, exact: true })).toBeVisible();
  }
  await expect(page.getByRole("tab", { name: "BYO import", exact: true })).toHaveAttribute(
    "aria-selected",
    "true",
  );

  // Then the BYO import view renders, and the draft control is offered when granted.
  const byo = page.getByTestId("tools-byo-import");
  await expect(byo).toBeVisible();
  await expect(byo).toContainText("OpenAPI toolkit");
  await expect(byo).toContainText("Remote MCP server");
  await expect(page.getByTestId("tools-draft")).toBeVisible();
  await expect(page.getByRole("button", { name: "Import as a draft toolkit" })).toBeVisible();

  // The retirement control is offered when granted, on the Toolkits tab.
  await page.getByRole("tab", { name: "Toolkits", exact: true }).click();
  await expect(page).toHaveURL(/[?&]tab=toolkits\b/);
  await expect(page.getByTestId("tools-retire")).toBeVisible();
  await expect(page.getByRole("button", { name: "Retire the toolkit" })).toBeVisible();

  // The Storage view renders the MinIO adapter policy.
  await page.getByRole("tab", { name: "Storage", exact: true }).click();
  const storage = page.getByTestId("tools-storage");
  await expect(storage).toBeVisible();
  await expect(storage).toContainText("MinIO storage adapter");
  await expect(storage).toContainText("D57");
  await expect(storage).toContainText("tenant/<tenant_id>/project/run");

  // The Credential profiles view reads the tenant's sealed-secret metadata.
  await page.getByRole("tab", { name: "Credential profiles", exact: true }).click();
  const credentials = page.getByTestId("tools-credentials");
  await expect(credentials).toBeVisible();
  await expect(credentials).toContainText("metadata only");
  await expect(page.getByTestId("tools-credentials-table")).toContainText(secretName);

  // Offered only when granted: remove both write actions from the manifest.
  await page.route(/\/api\/actions$/, async (route) => {
    const response = await route.fetch();
    const body = (await response.json()) as { actions?: { name: string }[] };
    const hidden = new Set(["tools.retire", "tool_authoring.draft"]);
    body.actions = (body.actions ?? []).filter((entry) => !hidden.has(entry.name));
    await route.fulfill({ response, body: JSON.stringify(body) });
  });
  await page.goto("/tools?tab=byo");
  await expect(page.getByTestId("tools-byo-import")).toBeVisible();
  await expect(page.getByTestId("tools-draft-gate")).toContainText("tool_authoring.draft");
  await expect(page.getByRole("button", { name: "Import as a draft toolkit" })).toHaveCount(0);
  await page.getByRole("tab", { name: "Toolkits", exact: true }).click();
  await expect(page.getByTestId("tools-retire-gate")).toContainText("tools.retire");
  await expect(page.getByRole("button", { name: "Retire the toolkit" })).toHaveCount(0);
});
