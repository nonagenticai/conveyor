import { expect, test } from "../fixture";

import { createBoardCard, invoke } from "../helpers";

// conveyor#1966 P1 — the memory domain: the write action and the workbench recall are the same
// row. `memory.remember` is the only writer; `memory.recall` returns the hot rows (the record)
// before any derived digest.

type MemoryOut = { id: string; card_id: string; body: string; kind: string; source: string };
type RecallOut = { hot: MemoryOut[]; cold: unknown[]; degraded: boolean };

test("@verify=D1.memory.1 a remembered fact is recalled for its card", async ({ page, request }) => {
  const stamp = Date.now();
  const fact = `domain proof memory ${stamp}`;
  const fixture = await createBoardCard(request, `memory domain ${stamp}`);

  const written = await invoke<MemoryOut>(request, "memory.remember", {
    card_id: fixture.card.id,
    body: fact,
    kind: "fact",
  });
  expect(written.body).toBe(fact);
  expect(written.card_id).toBe(fixture.card.id);

  // The workbench is the real recall action, not a fixture read.
  await page.goto("/knowledge/memory");
  await expect(page.locator('[data-testid="memory-workbench"]')).toBeVisible();
  await page.locator('label.field:has-text("Card id") input').fill(fixture.card.id);
  await page.getByRole("button", { name: "Recall" }).click();
  await expect(page.locator('[data-testid="memory-counts"]')).toContainText("1 hot row");
  await expect(
    page.locator('[data-testid="memory-recall"]').getByRole("cell", { name: fact }),
  ).toBeVisible();

  // The action's own answer, not the screen's: the row is the record.
  const recalled = await invoke<RecallOut>(request, "memory.recall", {
    card_id: fixture.card.id,
  });
  expect(recalled.hot.map((row) => row.id)).toContain(written.id);
  expect(recalled.hot.map((row) => row.body)).toContain(fact);
});
