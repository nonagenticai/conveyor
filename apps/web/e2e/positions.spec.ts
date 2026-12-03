import { expect, test } from "./fixture";

import { invoke } from "./helpers";

// T20 U5 (#1182) — `/organisation/positions/:id`: one seat's chain, its delegations with their
// expiry, and the escalation each decision class resolves to; a vacant seat and an unknown id
// are states of their own, never a blank page.

async function members(request: Parameters<typeof invoke>[0]): Promise<any[]> {
  const page = await invoke<{ items: any[] }>(request, "members.list", { limit: 50 });
  return page.items ?? [];
}

async function programme(request: Parameters<typeof invoke>[0], name: string): Promise<string> {
  const row = await invoke<{ id: string }>(request, "programmes.create", { name });
  return row.id;
}

async function seat(
  request: Parameters<typeof invoke>[0],
  input: Record<string, unknown>,
): Promise<string> {
  const row = await invoke<{ id: string }>(request, "positions.create", input);
  return row.id;
}

test("a seat shows its chain, its delegations and the resolution per class", async ({
  page,
  request,
}) => {
  const tag = `${Date.now()}`;
  const programmeId = await programme(request, `Seat programme ${tag}`);
  const people = await members(request);
  const holder = people.find((member) => member.display_name === "Alice") ?? people[0];
  const other = people.find((member) => member.user_id !== holder.user_id);
  const root = await seat(request, {
    chain: "change",
    scope_kind: "programme",
    scope_id: programmeId,
    title: `Seat root ${tag}`,
  });
  const child = await seat(request, {
    chain: "change",
    scope_kind: "programme",
    scope_id: programmeId,
    parent_position_id: root,
    holder_user_id: holder.user_id,
    title: `Seat child ${tag}`,
  });
  // Only an active seat delegates; a seat is born `open`.
  const created = await invoke<{ version: number }>(request, "positions.get", { id: child });
  await invoke(request, "positions.update", {
    id: child,
    version: created.version,
    status: "active",
  });
  const now = new Date();
  const ends = new Date(now.getTime() + 60 * 60 * 1000);
  await invoke(request, "positions.delegate", {
    position_id: child,
    to_user_id: other.user_id,
    authority_class: "approve",
    starts_at: now.toISOString(),
    ends_at: ends.toISOString(),
  });

  await page.goto(`/organisation/positions/${child}`);
  await expect(page.getByRole("heading", { name: `Seat child ${tag}`, level: 2 })).toBeVisible();
  await expect(page.getByRole("link", { name: root })).toBeVisible();
  await expect(page.getByTestId("seat-delegations")).toContainText("approve");
  await expect(page.getByTestId("seat-delegations")).toContainText(other.user_id);
  await expect(page.getByTestId("seat-escalations")).toContainText("approve");
  await expect(page.getByTestId("seat-escalations")).toContainText("no_authority_in_chain");
});

test("a vacant seat says vacant", async ({ page, request }) => {
  const tag = `${Date.now()}`;
  const programmeId = await programme(request, `Vacant programme ${tag}`);
  const vacant = await seat(request, {
    chain: "change",
    scope_kind: "programme",
    scope_id: programmeId,
    title: `Vacant seat ${tag}`,
  });
  await page.goto(`/organisation/positions/${vacant}`);
  await expect(page.getByText("This seat is vacant", { exact: false })).toBeVisible();
});

test("an unknown seat id is a not-found state", async ({ page }) => {
  await page.goto("/organisation/positions/00000000-0000-4000-8000-000000000000");
  await expect(page.getByText("No such seat.")).toBeVisible();
});
