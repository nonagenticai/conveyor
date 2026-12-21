import { expect, test, type APIRequestContext, type Page } from "@playwright/test";

// T20 U5 (#1182) — the walk's seat page: the chain and the escalation, and an unknown id as a
// not-found state rather than a blank page.

test.describe.configure({ mode: "serial" });

async function invoke(request: APIRequestContext, name: string, input: unknown): Promise<any> {
  const response = await request.post(`/api/actions/${name}/invocations`, { data: { input } });
  if (!response.ok()) {
    throw new Error(`${name} refused: ${response.status()} ${await response.text()}`);
  }
  const body = await response.json();
  return body && typeof body === "object" && "output" in body ? body.output : body;
}


// The session's own view of who it is and what it may do: principal, tenant, the role-filtered
// action manifest and the seat's authority rows, read through the page's live session.
async function snapshot(page: Page, positionId: string) {
  const preset = await page.locator("#screen [data-view-preset]").getAttribute("data-view-preset");
  const state = await page.evaluate(async (seatId: string) => {
    const tenant = sessionStorage.getItem("conveyor.walk.tenant");
    const headers: Record<string, string> = { accept: "application/json" };
    if (tenant) headers["x-active-tenant"] = tenant;
    const read = async (path: string): Promise<any> => {
      const response = await fetch(path, {
        headers,
        credentials: "same-origin",
        cache: "no-store",
      });
      if (!response.ok) throw new Error(`${path} answered ${response.status}`);
      return await response.json();
    };
    const invoke = async (name: string, input: unknown): Promise<any> => {
      const response = await fetch(`/api/actions/${name}/invocations`, {
        method: "POST",
        headers: { ...headers, "content-type": "application/json" },
        credentials: "same-origin",
        cache: "no-store",
        body: JSON.stringify({ input }),
      });
      if (!response.ok) throw new Error(`${name} answered ${response.status}`);
      const body = await response.json();
      return body && typeof body === "object" && "output" in body ? body.output : body;
    };
    const [me, manifest, authority] = await Promise.all([
      read("/api/me"),
      read("/api/actions"),
      invoke("authority.list", { position_id: seatId }),
    ]);
    const actions = (Array.isArray(manifest?.actions) ? manifest.actions : [])
      .map((entry: any) => String(entry.name))
      .sort();
    return { me, actions, authority };
  }, positionId);
  return { preset, ...state };
}

test("a seat page shows its chain and an unknown id is a not-found state", async ({ page }) => {
  const tag = Date.now();
  const programme = await invoke(page.request, "programmes.create", {
    name: `Walk seat ${tag}`,
  });
  const root = await invoke(page.request, "positions.create", {
    chain: "change",
    scope_kind: "programme",
    scope_id: programme.id,
    title: `Walk seat root ${tag}`,
  });
  const child = await invoke(page.request, "positions.create", {
    chain: "change",
    scope_kind: "programme",
    scope_id: programme.id,
    parent_position_id: root.id,
    title: `Walk seat child ${tag}`,
  });

  await page.goto(`/organisation/positions/${child.id}`);
  await expect(page.getByRole("heading", { name: "Seat", exact: true })).toBeVisible();
  await expect(page.getByRole("heading", { name: `Walk seat child ${tag}`, level: 2 })).toBeVisible();
  await expect(page.getByRole("link", { name: root.id })).toBeVisible();
  await expect(page.getByTestId("seat-escalations")).toContainText("no_authority_in_chain");

  await page.goto("/organisation/positions/00000000-0000-4000-8000-000000000000");
  await expect(page.getByText("No such seat.")).toBeVisible();
});

// T20-U5.14 (#3191): GEMBA-WALK-SPEC §3 — entering a seat is a view preset, never a privilege.
// The view changes to the seat and its authority rows, while the session's principal, active
// tenant, role-filtered action manifest and authority set are identical before and after.
test("entering a seat changes the view preset only, never a privilege", async ({ page }) => {
  const tag = Date.now();
  const programme = await invoke(page.request, "programmes.create", {
    name: `Walk preset ${tag}`,
  });
  const root = await invoke(page.request, "positions.create", {
    chain: "change",
    scope_kind: "programme",
    scope_id: programme.id,
    title: `Walk preset root ${tag}`,
  });
  const child = await invoke(page.request, "positions.create", {
    chain: "change",
    scope_kind: "programme",
    scope_id: programme.id,
    parent_position_id: root.id,
    title: `Walk preset seat ${tag}`,
  });
  await invoke(page.request, "authority.grant", {
    position_id: child.id,
    action: "positions.get",
    decision_class: "approve",
    allowed: false,
  });

  await page.goto(`/organisation/chart?scope=programme&id=${programme.id}`);
  await expect(page.getByRole("button", { name: `Walk preset seat ${tag}` })).toBeVisible();
  const before = await snapshot(page, child.id);
  expect(before.preset).toBe("org-chart");
  expect(before.authority).toHaveLength(1);
  expect(before.authority[0]).toMatchObject({
    position_id: child.id,
    action: "positions.get",
    decision_class: "approve",
    allowed: false,
  });

  const open = page.getByRole("link", { name: `open Walk preset seat ${tag}` });
  await expect(open).toHaveAttribute("href", `/organisation/positions/${child.id}`);
  await open.click();
  await expect(page).toHaveURL(new RegExp(`/organisation/positions/${child.id}$`));
  await expect(page.getByRole("heading", { name: "Seat", exact: true })).toBeVisible();
  await expect(
    page.getByRole("heading", { name: `Walk preset seat ${tag}`, level: 2 }),
  ).toBeVisible();
  await expect(page.getByTestId("seat-authority")).toContainText("positions.get");

  const after = await snapshot(page, child.id);
  expect(after.preset).toBe(`seat:${child.id}`);
  expect(after.preset).not.toBe(before.preset);

  expect(after.me.principal).toEqual(before.me.principal);
  expect(after.me.active_tenant).toEqual(before.me.active_tenant);
  expect(after.me.memberships).toEqual(before.me.memberships);
  expect(after.me.is_super_admin).toEqual(before.me.is_super_admin);
  expect(after.actions).toEqual(before.actions);
  expect(after.authority).toEqual(before.authority);
});
