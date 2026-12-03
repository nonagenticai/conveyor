import { expect, test, type APIRequestContext } from "@playwright/test";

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
