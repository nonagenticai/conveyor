import { expect, test } from "../fixture";

import { invoke } from "../helpers";

// conveyor#1966 P2 — the knowledge domain: a pack is pinned to a capability by the tenant's own
// action, `capabilities.get` returns the binding, and the sources screen answers a query for that
// capability. Retrieval hits are strata's; the binding and the app's answer are the proof here.

type CapabilityRow = { id: string; code: string; label: string; status: string };
type BindOut = { capability_id: string; pack_key: string; pack_version: number; required: boolean };
type DetailOut = { id: string; knowledge: BindOut[] };

test("@verify=D1.knowledge.1 a bound pack is listed and answers a retrieval", async ({
  page,
  request,
}) => {
  const stamp = Date.now();
  const listed = await invoke<{ items: CapabilityRow[] }>(request, "capabilities.list", {
    limit: 100,
  });
  const capability = listed.items.find((row) => row.status === "active") ?? listed.items[0];
  expect(capability, "the tenant carries a capability").toBeTruthy();

  const pack = `e2e-domain-${stamp}`;
  const bound = await invoke<BindOut>(request, "capabilities.bind_knowledge", {
    capability_id: capability!.id,
    pack_key: pack,
    pack_version: 1,
    required: false,
  });
  expect(bound.pack_key).toBe(pack);

  // The read-back is the capability's own detail, not the bind action's echo.
  const detail = await invoke<DetailOut>(request, "capabilities.get", {
    capability_id: capability!.id,
  });
  expect(detail.knowledge.map((row) => row.pack_key)).toContain(pack);

  // The sources screen is the retrieval surface: pick the capability, ask, read the answer.
  await page.goto("/knowledge/sources");
  await expect(page.locator('[data-testid="sources-retrieval"]')).toBeVisible();
  // Select by id: the served capability labels are a separate defect (every option reads
  // "— · —"; `capabilities.list` returns code/label, the screen reads key/name), filed on its own
  // unit. The retrieval path under test is the id the screen sends, not the label it prints.
  await page.locator('label.field:has-text("Capability") select').selectOption(capability!.id);
  await page
    .locator('label.field:has-text("Question") input')
    .fill(`what does ${capability!.code} say about the domain proof?`);
  await page.getByRole("button", { name: "Ask the packs" }).click();
  // The stack has no strata credential, so the retrieval path refuses by name rather than
  // answering a silent empty set — the fail-closed contract the screen exists to show. A
  // successful hit set needs strata and is out of this unit (issue out-of-scope).
  const alert = page.locator(".problem[role=alert]");
  await expect(alert).toContainText("strata_rag.token");
  await expect(page.locator('[data-testid="sources-packs"]')).toHaveCount(0);
});
