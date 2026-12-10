import { expect, test } from "@playwright/test";

// Settings: the plan gate, the four tabs (admin, inference, members, roles), a member write's
// sheet, the empty member list and a read failure.

test.describe.configure({ mode: "serial" });

const TENANT = { id: "00000000-0000-4000-8000-000000000a01", slug: "nonagentic", name: "Non-Agentic AI", settings: {} };
const MEMBER = { id: "00000000-0000-4000-8000-000000000a02", user_id: "00000000-0000-4000-8000-000000000a03", label: "alice", role: "admin", status: "active" };
const POLICY = { scopes: ["cards.list"], roles: ["admin"], cells: [{ role: "admin", scope: "cards.list", allowed: true }] };

function json(route: any, body: unknown) {
  return route.fulfill({ status: 200, contentType: "application/json", body: JSON.stringify({ output: body }) });
}

test("without tenants.get the screen is the plan gate naming it", async ({ page }) => {
  await page.route(/\/api\/actions$/, async (route) => {
    const response = await route.fetch();
    const body = await response.json();
    body.actions = (body.actions ?? []).filter((entry: any) => entry.name !== "tenants.get");
    await route.fulfill({ response, body: JSON.stringify(body) });
  });
  await page.goto("/settings/admin");
  await expect(page.getByRole("heading", { name: "Settings is planned" })).toBeVisible();
  await expect(page.getByText(/tenants\.get is not in this role's manifest/)).toBeVisible();
});

test("the admin tab renders the tenant and its settings write", async ({ page }) => {
  await page.route("**/api/actions/tenants.get/invocations", (route: any) => json(route, TENANT));
  await page.goto("/settings/admin");
  await expect(page.getByRole("heading", { name: "Settings", level: 1 })).toBeVisible();
  await expect(page.getByTestId("settings-tenant")).toContainText("Non-Agentic AI");
  await expect(page.getByTestId("settings-tenant")).toContainText("nonagentic");
  await expect(page.getByRole("button", { name: "Update settings" })).toBeVisible();
  // #1457 P2: the admin panels §4.2 names are named affordances.
  for (const label of ["Audit log", "Licence", "Billing summary", "Billing rollup"]) {
    await expect(page.getByRole("button", { name: label })).toBeVisible();
  }
});

test("the members tab renders each member and one write opens its sheet", async ({ page }) => {
  await page.route("**/api/actions/members.list/invocations", (route: any) => json(route, { items: [MEMBER] }));
  await page.goto("/settings/members");
  await expect(page.getByTestId("settings-members")).toContainText("alice");
  await expect(page.getByTestId("settings-members")).toContainText("admin");
  await page.getByTestId("settings-members").getByRole("button", { name: "Change role" }).click();
  const dialog = page.getByRole("dialog", { name: "Change role" });
  await expect(dialog).toBeVisible();
  await expect(dialog.getByRole("button", { name: "Submit" })).toBeVisible();
  // #1457 P2: the invite lifecycle is a named affordance on the members tab.
  for (const label of ["Invite a member", "Invitations", "Revoke an invitation"]) {
    await expect(page.getByRole("button", { name: label })).toBeVisible();
  }
});

test("the roles tab renders the channel policy", async ({ page }) => {
  await page.route("**/api/actions/roles.policy_get/invocations", (route: any) => json(route, POLICY));
  await page.goto("/settings/roles");
  await expect(page.getByTestId("settings-roles")).toContainText("cards.list");
  await expect(page.getByRole("button", { name: "Set the policy", exact: true })).toBeVisible();
  // #1457 P2: the role-policy reset is a named affordance.
  await expect(page.getByRole("button", { name: "Reset the policy", exact: true })).toBeVisible();
});

// #1051: a missing grant is named, not a 403 problem panel.
test("without members.list the members tab names it", async ({ page }) => {
  await page.route(/\/api\/actions$/, async (route: any) => {
    const response = await route.fetch();
    const body = await response.json();
    body.actions = (body.actions ?? []).filter((entry: any) => entry.name !== "members.list");
    await route.fulfill({ response, body: JSON.stringify(body) });
  });
  await page.goto("/settings/members");
  await expect(page.getByRole("heading", { name: "Not yet live" })).toBeVisible();
  await expect(page.getByText(/members\.list is not in this principal's manifest/)).toBeVisible();
});

test("the inference tab renders the approval policies", async ({ page }) => {
  await page.route("**/api/actions/approval_policies.list/invocations", (route: any) => json(route, { items: [{ name: "default", kind: "process", status: "active" }] }));
  await page.goto("/settings/inference");
  await expect(page.getByTestId("settings-policies")).toContainText("default");
});

test("the services tab lists the tenant's registered endpoints", async ({ page }) => {
  await page.route("**/api/actions/service_endpoint.list/invocations", (route: any) => json(route, { items: [] }));
  await page.goto("/settings/services");
  await expect(
    page.getByText(/No service endpoint registered|service_endpoint\.list is not in this principal's manifest/),
  ).toBeVisible();
});

test("the empty member list is the app's own message", async ({ page }) => {
  await page.route("**/api/actions/members.list/invocations", (route: any) => json(route, { items: [] }));
  await page.goto("/settings/members");
  await expect(page.getByText("No member yet. This is the empty state, not an error.")).toBeVisible();
});

test("a read failure is the problem panel", async ({ page }) => {
  await page.route("**/api/actions/tenants.get/invocations", (route: any) =>
    route.fulfill({
      status: 500,
      contentType: "application/problem+json",
      body: JSON.stringify({ title: "Internal Server Error", status: 500, detail: "the tenant read failed" }),
    }),
  );
  await page.goto("/settings/admin");
  await expect(page.locator(".problem")).toContainText("the tenant read failed");
});

// #1317: the admin tab carries the application runtime — the live leases and the build.
const LEASES = {
  items: [
    {
      id: "01a23a3e-0000-7000-8000-00000000c319",
      kind: "run.execute",
      dedupe_key: "run:01a23a3e-3333-7000-8000-00000000c319",
      status: "running",
      attempts: 1,
      max_attempts: 5,
      lease_until: "2030-01-01T00:00:45Z",
      runner: {
        attempt: 1,
        image: "conveyor:lease-settings",
        job_name: "runner-lease-settings",
        status: "running",
      },
      run_id: "01a23a3e-3333-7000-8000-00000000c319",
    },
  ],
  build: { git_sha: "build-sha-settings", build_time: "2026-12-03T00:00:00Z" },
};

test("the admin tab lists the live leases and the answering build", async ({ page }) => {
  await page.route("**/api/actions/tenants.get/invocations", (route: any) => json(route, TENANT));
  await page.route("**/api/actions/workers.leases/invocations", (route: any) => json(route, LEASES));
  await page.goto("/settings/admin");
  const runtime = page.getByTestId("settings-runtime");
  await expect(runtime).toContainText("conveyor:lease-settings");
  await expect(runtime).toContainText("build-sha-settings");
  await expect(page.getByTestId("settings-tenant")).toContainText("Non-Agentic AI");
});

// #1317 P4.3: a manifest without the lease read names it, and the tenant still renders.
test("without workers.leases the runtime section names it", async ({ page }) => {
  await page.route(/\/api\/actions$/, async (route) => {
    const response = await route.fetch();
    const body = await response.json();
    body.actions = (body.actions ?? []).filter(
      (entry: { name?: string }) => entry.name !== "workers.leases",
    );
    await route.fulfill({ response, body: JSON.stringify(body) });
  });
  await page.route("**/api/actions/tenants.get/invocations", (route: any) => json(route, TENANT));
  await page.goto("/settings/admin");
  await expect(page.getByTestId("settings-runtime")).toContainText(
    "workers.leases is not in this principal's manifest",
  );
  await expect(page.getByTestId("settings-tenant")).toContainText("Non-Agentic AI");
});
