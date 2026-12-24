import { expect, test } from "@playwright/test";

// Platform: the plan gate, the five status sections, a failing section that does not blank the
// page, and the empty pods list.

test.describe.configure({ mode: "serial" });

function json(route: any, body: unknown) {
  return route.fulfill({ status: 200, contentType: "application/json", body: JSON.stringify({ output: body }) });
}

// #1317: one live lease and the answering build, deterministic at the network seam.
const LEASES = {
  items: [
    {
      id: "01a23a3e-0000-7000-8000-00000000c318",
      kind: "run.execute",
      dedupe_key: "run:01a23a3e-2222-7000-8000-00000000c318",
      status: "running",
      attempts: 1,
      max_attempts: 5,
      lease_until: "2030-01-01T00:00:45Z",
      runner: {
        attempt: 1,
        image: "conveyor:lease-walk",
        job_name: "runner-lease-walk",
        status: "running",
      },
      run_id: "01a23a3e-2222-7000-8000-00000000c318",
    },
  ],
  build: { git_sha: "build-sha-walk", build_time: "2026-12-03T00:00:00Z" },
};
const NO_LEASES = { items: [], build: { git_sha: null, build_time: null } };

test("without ops.k8s_flux_status the host read still renders and the flux is named", async ({ page }) => {
  await page.route(/\/api\/actions$/, async (route) => {
    const response = await route.fetch();
    const body = await response.json();
    body.actions = (body.actions ?? []).filter((entry: any) => entry.name !== "ops.k8s_flux_status");
    await route.fulfill({ response, body: JSON.stringify(body) });
  });
  await page.route("**/api/actions/ops.git_ci_status/invocations", (route: any) => json(route, { items: [] }));
  await page.route("**/api/actions/ops.k8s_deployments/invocations", (route: any) => json(route, { items: [] }));
  await page.route("**/api/actions/ops.k8s_pods/invocations", (route: any) => json(route, { items: [] }));
  await page.goto("/platform");
  await expect(page.getByRole("heading", { name: "Platform", level: 1 })).toBeVisible();
  await expect(page.getByRole("button", { name: "Read host" })).toBeVisible();
  await expect(page.getByText(/ops\.k8s_flux_status is not in this role's manifest/)).toBeVisible();
});

test("the five status sections render", async ({ page }) => {
  await page.route("**/api/actions/ops.k8s_flux_status/invocations", (route: any) => json(route, { status: "Ready", items: [{ name: "conveyor", ready: true }] }));
  await page.route("**/api/actions/ops.git_ci_status/invocations", (route: any) => json(route, { status: "ok", items: [{ repo: "conveyor", green: true }] }));
  await page.route("**/api/actions/ops.k8s_deployments/invocations", (route: any) => json(route, { items: [{ name: "conveyor", ready: "2/2" }] }));
  await page.route("**/api/actions/ops.k8s_pods/invocations", (route: any) => json(route, { items: [{ name: "conveyor-abc", phase: "Running" }] }));
  await page.route("**/api/actions/ops.host_status/invocations", (route: any) => json(route, { items: [{ host: "edge-node-1", state: "active" }] }));
  await page.route("**/api/actions/workers.leases/invocations", (route: any) => json(route, LEASES));
  await page.goto("/platform");
  await expect(page.getByRole("heading", { name: "Platform", level: 1 })).toBeVisible();
  await expect(page.getByTestId("platform-flux")).toBeVisible();
  await expect(page.getByTestId("platform-ci")).toBeVisible();
  await expect(page.getByTestId("platform-deployments")).toBeVisible();
  await expect(page.getByTestId("platform-pods")).toContainText("conveyor-abc");
  // #1317: the application runtime sits beside the ops reads, with its lease and build.
  await expect(page.getByTestId("platform-leases")).toContainText("conveyor:lease-walk");
  await expect(page.getByTestId("platform-leases")).toContainText("01a23a3e-2222-7000-8000-00000000c318");
  await expect(page.getByText("build-sha-walk")).toBeVisible();
});

test("one failing section does not blank the page", async ({ page }) => {
  await page.route("**/api/actions/ops.k8s_flux_status/invocations", (route: any) => json(route, { status: "Ready", items: [] }));
  await page.route("**/api/actions/ops.git_ci_status/invocations", (route: any) => json(route, { status: "ok", items: [] }));
  await page.route("**/api/actions/ops.k8s_deployments/invocations", (route: any) => json(route, { items: [] }));
  await page.route("**/api/actions/ops.k8s_pods/invocations", (route: any) =>
    route.fulfill({
      status: 500,
      contentType: "application/problem+json",
      body: JSON.stringify({ title: "Internal Server Error", status: 500, detail: "the pods read failed" }),
    }),
  );
  await page.route("**/api/actions/ops.host_status/invocations", (route: any) => json(route, { items: [] }));
  await page.route("**/api/actions/workers.leases/invocations", (route: any) => json(route, NO_LEASES));
  await page.goto("/platform");
  await expect(page.locator(".problem")).toContainText("the pods read failed");
  await expect(page.getByTestId("platform-flux")).toBeVisible();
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
  for (const action of ["ops.k8s_flux_status", "ops.git_ci_status", "ops.k8s_deployments", "ops.k8s_pods"]) {
    await page.route(`**/api/actions/${action}/invocations`, unconfigured);
  }
  await page.goto("/platform");
  await expect(page.getByTestId("ops-gate")).toHaveCount(1);
  await expect(page.getByTestId("ops-gate")).toContainText("conveyor-worker");
  await expect(page.locator(".problem")).toHaveCount(0);
});

// #1317: the application runtime is NOT the ops family. A missing cluster credential must not
// hide the queue, so the runtime section renders beside the one honest gate.
test("the application runtime survives the unconfigured ops gate", async ({ page }) => {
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
  for (const action of ["ops.k8s_flux_status", "ops.git_ci_status", "ops.k8s_deployments", "ops.k8s_pods"]) {
    await page.route(`**/api/actions/${action}/invocations`, unconfigured);
  }
  await page.route("**/api/actions/workers.leases/invocations", (route: any) => json(route, LEASES));
  await page.goto("/platform");
  await expect(page.getByTestId("ops-gate")).toHaveCount(1);
  await expect(page.getByTestId("platform-leases")).toContainText(
    "conveyor:lease-walk",
  );
  await expect(page.getByText("build-sha-walk")).toBeVisible();
  await expect(page.locator(".problem")).toHaveCount(0);
});

// #1317 P4.3: a manifest without the lease read names it; the ops sections are unaffected.
test("without workers.leases the runtime section names the read", async ({ page }) => {
  await page.route(/\/api\/actions$/, async (route) => {
    const response = await route.fetch();
    const body = await response.json();
    body.actions = (body.actions ?? []).filter(
      (entry: { name?: string }) => entry.name !== "workers.leases",
    );
    await route.fulfill({ response, body: JSON.stringify(body) });
  });
  for (const action of ["ops.k8s_flux_status", "ops.git_ci_status", "ops.k8s_deployments", "ops.k8s_pods"]) {
    await page.route(`**/api/actions/${action}/invocations`, (route: any) => json(route, { items: [] }));
  }
  await page.route("**/api/actions/ops.host_status/invocations", (route: any) => json(route, { items: [] }));
  await page.goto("/platform");
  await expect(
    page.getByText(/workers\.leases is not in this role's manifest/),
  ).toBeVisible();
  await expect(page.getByTestId("platform-leases")).toHaveCount(0);
  await expect(page.getByTestId("platform-flux")).toBeVisible();
});

// #1317 P4.2: a refused lease read is the problem panel for its own section, and the ops
// sections keep standing.
test("a refused lease read is the problem panel while flux stands", async ({ page }) => {
  await page.route("**/api/actions/ops.k8s_flux_status/invocations", (route: any) =>
    json(route, { status: "Ready", items: [{ name: "conveyor", ready: true }] }),
  );
  await page.route("**/api/actions/ops.git_ci_status/invocations", (route: any) => json(route, { status: "ok", items: [] }));
  await page.route("**/api/actions/ops.k8s_deployments/invocations", (route: any) => json(route, { items: [] }));
  await page.route("**/api/actions/ops.k8s_pods/invocations", (route: any) => json(route, { items: [] }));
  await page.route("**/api/actions/ops.host_status/invocations", (route: any) => json(route, { items: [] }));
  await page.route("**/api/actions/workers.leases/invocations", (route: any) =>
    route.fulfill({
      status: 500,
      contentType: "application/problem+json",
      body: JSON.stringify({
        title: "Internal Server Error",
        status: 500,
        detail: "the lease read failed",
      }),
    }),
  );
  await page.goto("/platform");
  await expect(page.locator(".problem")).toContainText("the lease read failed");
  await expect(page.getByTestId("platform-flux")).toBeVisible();
});
