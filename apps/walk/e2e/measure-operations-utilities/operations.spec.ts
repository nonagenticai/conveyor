import { expect, test } from "@playwright/test";

// Operations: the plan gate, the pods/events/CI/deployments/flux sections, a write's sheet, the
// empty pods and one failing section that does not blank the page.

test.describe.configure({ mode: "serial" });

function json(route: any, body: unknown) {
  return route.fulfill({ status: 200, contentType: "application/json", body: JSON.stringify({ output: body }) });
}

test("without ops.k8s_pods the writes still render and the read is named", async ({ page }) => {
  await page.route(/\/api\/actions$/, async (route) => {
    const response = await route.fetch();
    const body = await response.json();
    body.actions = (body.actions ?? []).filter((entry: any) => entry.name !== "ops.k8s_pods");
    await route.fulfill({ response, body: JSON.stringify(body) });
  });
  await page.route("**/api/actions/ops.k8s_events/invocations", (route: any) => json(route, { items: [] }));
  await page.route("**/api/actions/ops.git_ci_status/invocations", (route: any) => json(route, { items: [] }));
  await page.route("**/api/actions/ops.k8s_deployments/invocations", (route: any) => json(route, { items: [] }));
  await page.route("**/api/actions/ops.k8s_flux_status/invocations", (route: any) => json(route, { items: [] }));
  await page.goto("/operations");
  await expect(page.getByRole("heading", { name: "Operations", level: 1 })).toBeVisible();
  await expect(page.getByRole("button", { name: "Open an incident" })).toBeVisible();
  await expect(page.getByText(/ops\.k8s_pods is not in this role's manifest/)).toBeVisible();
});

test("the operations sections render", async ({ page }) => {
  await page.route("**/api/actions/ops.k8s_pods/invocations", (route: any) => json(route, { items: [{ metadata: { name: "conveyor-abc" }, status: { phase: "Running" } }] }));
  await page.route("**/api/actions/ops.k8s_events/invocations", (route: any) => json(route, { items: [{ reason: "Pulled", message: "the image was pulled" }] }));
  await page.route("**/api/actions/ops.git_ci_status/invocations", (route: any) => json(route, { runs: [] }));
  await page.route("**/api/actions/ops.k8s_deployments/invocations", (route: any) => json(route, { items: [{ metadata: { name: "conveyor" }, status: { readyReplicas: 2, replicas: 2 } }] }));
  await page.route("**/api/actions/ops.k8s_flux_status/invocations", (route: any) => json(route, { items: [{ metadata: { name: "conveyor" }, status: { conditions: [{ type: "Ready", status: "True", message: "ok" }] } }] }));
  await page.goto("/operations");
  await expect(page.getByRole("heading", { name: "Operations", level: 1 })).toBeVisible();
  await expect(page.getByTestId("operations-pods")).toContainText("conveyor-abc");
  await expect(page.getByTestId("operations-events")).toContainText("Pulled");
  await expect(page.getByTestId("operations-flux")).toContainText("conveyor");
  await expect(page.getByRole("button", { name: "Open an incident" })).toBeVisible();
});

test("a write opens its sheet", async ({ page }) => {
  await page.route("**/api/actions/ops.k8s_pods/invocations", (route: any) => json(route, { items: [] }));
  await page.route("**/api/actions/ops.k8s_events/invocations", (route: any) => json(route, { items: [] }));
  await page.route("**/api/actions/ops.git_ci_status/invocations", (route: any) => json(route, { items: [] }));
  await page.route("**/api/actions/ops.k8s_deployments/invocations", (route: any) => json(route, { items: [] }));
  await page.route("**/api/actions/ops.k8s_flux_status/invocations", (route: any) => json(route, { items: [] }));
  await page.goto("/operations");
  await page.getByRole("button", { name: "Open an incident" }).click();
  const dialog = page.getByRole("dialog", { name: "Open an incident" });
  await expect(dialog).toBeVisible();
  await expect(dialog.getByRole("button", { name: "Submit" })).toBeVisible();
});

test("the empty pods is the app's own message", async ({ page }) => {
  await page.route("**/api/actions/ops.k8s_pods/invocations", (route: any) => json(route, { items: [] }));
  await page.route("**/api/actions/ops.k8s_events/invocations", (route: any) => json(route, { items: [] }));
  await page.route("**/api/actions/ops.git_ci_status/invocations", (route: any) => json(route, { items: [] }));
  await page.route("**/api/actions/ops.k8s_deployments/invocations", (route: any) => json(route, { items: [] }));
  await page.route("**/api/actions/ops.k8s_flux_status/invocations", (route: any) => json(route, { items: [] }));
  await page.goto("/operations");
  await expect(page.getByText("No pod in the conveyor namespace.")).toBeVisible();
});

test("one failing section does not blank the page", async ({ page }) => {
  await page.route("**/api/actions/ops.k8s_pods/invocations", (route: any) =>
    route.fulfill({
      status: 500,
      contentType: "application/problem+json",
      body: JSON.stringify({ title: "Internal Server Error", status: 500, detail: "the pods read failed" }),
    }),
  );
  await page.route("**/api/actions/ops.k8s_events/invocations", (route: any) => json(route, { items: [] }));
  await page.route("**/api/actions/ops.git_ci_status/invocations", (route: any) => json(route, { items: [] }));
  await page.route("**/api/actions/ops.k8s_deployments/invocations", (route: any) => json(route, { items: [] }));
  await page.route("**/api/actions/ops.k8s_flux_status/invocations", (route: any) => json(route, { items: [] }));
  await page.goto("/operations");
  await expect(page.locator(".problem")).toContainText("the pods read failed");
});

// Issue 981: the serve container carries no cluster credential, so every ops read refuses with
// the same 503. One honest gate, not one problem panel per read.
test("an unconfigured ops family is one honest gate", async ({ page }) => {
  const unconfigured = (route: any) =>
    route.fulfill({
      status: 503,
      contentType: "application/problem+json",
      body: JSON.stringify({
        type: "action-service-unconfigured",
        title: "Service Unavailable",
        status: 503,
        detail: 'no base URL is configured for service "ops"',
      }),
    });
  for (const action of ["ops.k8s_pods", "ops.k8s_events", "ops.git_ci_status", "ops.k8s_deployments", "ops.k8s_flux_status"]) {
    await page.route(`**/api/actions/${action}/invocations`, unconfigured);
  }
  await page.goto("/operations");
  await expect(page.getByTestId("ops-gate")).toHaveCount(1);
  await expect(page.getByTestId("ops-gate")).toContainText("conveyor-worker");
  await expect(page.locator(".problem")).toHaveCount(0);
});

// #1388 (U9) P3.2/P3.3 — the incident desk: the tenant queue and the published runbook set,
// with the empty, error and withheld states each rendering their own panel.

/** The five cluster reads, mocked empty, so the new sections are the only variable. */
async function emptyClusterReads(page: any) {
  for (const action of ["ops.k8s_pods", "ops.k8s_events", "ops.git_ci_status", "ops.k8s_deployments", "ops.k8s_flux_status"]) {
    await page.route(`**/api/actions/${action}/invocations`, (route: any) => json(route, { items: [] }));
  }
}

test("the incident queue and the runbook set render", async ({ page }) => {
  await emptyClusterReads(page);
  await page.route("**/api/actions/incidents.list/invocations", (route: any) =>
    json(route, {
      items: [
        { id: "inc-1", service: "conveyor", severity: "sev1", state: "open", detected_at: "2026-12-04T00:00:00Z" },
      ],
    }),
  );
  await page.route("**/api/actions/runbooks.list/invocations", (route: any) =>
    json(route, {
      items: [{ id: "rb-1", key: "rb.restart", title: "Restart the worker", version: 1, runbook: true }],
    }),
  );
  await page.goto("/operations");
  await expect(page.getByTestId("operations-incidents")).toContainText("conveyor");
  await expect(page.getByTestId("operations-incidents")).toContainText("sev1");
  await expect(page.getByTestId("operations-runbooks")).toContainText("Restart the worker");
});

test("the empty incident queue and runbook set are the app's own messages", async ({ page }) => {
  await emptyClusterReads(page);
  await page.route("**/api/actions/incidents.list/invocations", (route: any) => json(route, { items: [] }));
  await page.route("**/api/actions/runbooks.list/invocations", (route: any) => json(route, { items: [] }));
  await page.goto("/operations");
  await expect(page.getByText("No incident in this tenant.")).toBeVisible();
  await expect(page.getByText("No published runbook in this tenant.")).toBeVisible();
});

test("a failing queue read shows the server's problem beside the healthy sections", async ({ page }) => {
  await emptyClusterReads(page);
  await page.route("**/api/actions/incidents.list/invocations", (route: any) =>
    route.fulfill({
      status: 500,
      contentType: "application/problem+json",
      body: JSON.stringify({ title: "Internal Server Error", status: 500, detail: "the incident queue failed" }),
    }),
  );
  await page.route("**/api/actions/runbooks.list/invocations", (route: any) => json(route, { items: [] }));
  await page.goto("/operations");
  await expect(page.locator(".problem")).toContainText("the incident queue failed");
  // One refused read never blanks its siblings.
  await expect(page.getByText("No pod in the conveyor namespace.")).toBeVisible();
});

test("without the incident reads the desk names the missing actions", async ({ page }) => {
  await page.route(/\/api\/actions$/, async (route) => {
    const response = await route.fetch();
    const body = await response.json();
    body.actions = (body.actions ?? []).filter(
      (entry: any) => !["incidents.list", "runbooks.list"].includes(entry.name),
    );
    await route.fulfill({ response, body: JSON.stringify(body) });
  });
  await emptyClusterReads(page);
  await page.goto("/operations");
  await expect(page.getByText(/incidents\.list is not in this role's manifest/)).toBeVisible();
  await expect(page.getByText(/runbooks\.list is not in this role's manifest/)).toBeVisible();
});

// @verify=OPSM.P3.2
// #1444 (P3.2) — the host, dependency and stack reads: the host named in the field above the
// sections reaches ops.host_metrics, and each new section renders what its read answered.
test("the host metrics, dependency health and stack sections render", async ({ page }) => {
  await emptyClusterReads(page);
  await page.route("**/api/actions/incidents.list/invocations", (route: any) => json(route, { items: [] }));
  await page.route("**/api/actions/runbooks.list/invocations", (route: any) => json(route, { items: [] }));
  await page.route("**/api/actions/ops.host_metrics/invocations", (route: any) =>
    json(route, {
      host: "example",
      mechanism: "procfs",
      cpu: { load_1: 0.75, load_5: 1, load_15: 1, cores: 4 },
      memory: { total_bytes: 17179869184, used_bytes: 8 },
      disk: { mount: "/", total_bytes: 100, used_bytes: 40, available_bytes: 60 },
      captured_at_unix_ms: 1765065600000,
    }),
  );
  await page.route("**/api/actions/ops.dependency_health/invocations", (route: any) =>
    json(route, {
      tier: "platform",
      checked_at: "2026-12-07T00:00:00Z",
      dependencies: [
        { key: "estate-up", kind: "http", status: "up", checked_at: "2026-12-07T00:00:00Z" },
        {
          key: "estate-down",
          kind: "http",
          status: "down",
          checked_at: "2026-12-07T00:00:00Z",
          reason: "answered HTTP 503",
        },
      ],
    }),
  );
  await page.route("**/api/actions/ops.stack/invocations", (route: any) =>
    json(route, {
      tier: "platform",
      checked_at: "2026-12-07T00:00:00Z",
      app: { name: "conveyor", version: "0.1.0", status: "up" },
      pods: {
        state: "withheld",
        reason:
          "no cluster credential in this process; ops.k8s_pods is dispatched through tools.call under a run's binding (#958)",
      },
      dependencies: {
        tier: "platform",
        checked_at: "2026-12-07T00:00:00Z",
        dependencies: [{ key: "estate-up", kind: "http", status: "up", checked_at: "2026-12-07T00:00:00Z" }],
      },
    }),
  );
  await page.goto("/operations");
  await expect(page.getByRole("heading", { name: "Operations", level: 1 })).toBeVisible();
  // The read is gated on a non-empty name: the row proves the field's value reached the action.
  await page.getByLabel("Host metrics host").fill("example");
  await page.getByRole("button", { name: "Read the metrics" }).click();
  await expect(page.getByTestId("operations-host-metrics")).toContainText("example");
  await expect(page.getByTestId("operations-host-metrics")).toContainText("0.75");
  await expect(page.getByTestId("operations-host-metrics")).toContainText("8");
  await expect(page.getByTestId("operations-dependencies")).toContainText("estate-down");
  await expect(page.getByTestId("operations-dependencies")).toContainText("answered HTTP 503");
  await expect(page.getByTestId("operations-stack")).toContainText("0.1.0");
  await expect(page.getByTestId("operations-stack")).toContainText("withheld");
  await expect(page.getByTestId("operations-stack")).toContainText("no cluster credential in this process");
});

// #1444 (P3.3) — without the three reads each section names its missing action, as the pods
// section does, instead of rendering an empty table or blanking the desk.
test("without the host, dependency and stack reads the sections name the missing actions", async ({ page }) => {
  await page.route(/\/api\/actions$/, async (route) => {
    const response = await route.fetch();
    const body = await response.json();
    body.actions = (body.actions ?? []).filter(
      (entry: any) => !["ops.host_metrics", "ops.dependency_health", "ops.stack"].includes(entry.name),
    );
    await route.fulfill({ response, body: JSON.stringify(body) });
  });
  await emptyClusterReads(page);
  await page.route("**/api/actions/incidents.list/invocations", (route: any) => json(route, { items: [] }));
  await page.route("**/api/actions/runbooks.list/invocations", (route: any) => json(route, { items: [] }));
  await page.goto("/operations");
  await expect(page.getByText(/ops\.host_metrics is not in this role's manifest/)).toBeVisible();
  await expect(page.getByText(/ops\.dependency_health is not in this role's manifest/)).toBeVisible();
  await expect(page.getByText(/ops\.stack is not in this role's manifest/)).toBeVisible();
});
