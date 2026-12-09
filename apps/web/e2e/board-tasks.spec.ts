import { expect, test } from "./fixture";

import { createBoardCard, invoke } from "./helpers";

// @verify=board-card-tasks — #1927 P2.1: the board card shows the checklist its card read
// projects, with the done state.
// The suite forbids route mocks: the checklist is real `task_lists.create`/`tasks.create` rows,
// read back through `GET /api/boards/{id}/cards` by the app itself.
test("the board card shows its checklist and done state", async ({ page, request }) => {
  const title = `e2e card tasks ${Date.now()}`;
  const fixture = await createBoardCard(request, title);

  const checklist = await invoke<{ id: string }>(request, "task_lists.create", {
    card_id: fixture.card.id,
    name: "Delivery checklist",
  });
  const first = await invoke<{ id: string; version: number }>(request, "tasks.create", {
    task_list_id: checklist.id,
    name: "Gather the inputs",
  });
  await invoke(request, "tasks.create", {
    task_list_id: checklist.id,
    name: "Publish the result",
  });
  await invoke(request, "tasks.update", { id: first.id, done: true }, first.version);

  await page.goto(`/board/${fixture.boardId}`);
  const card = page.locator(".card", { hasText: title });
  await expect(card).toBeVisible();
  await expect(card.getByTestId("card-task")).toHaveCount(2);
  await expect(
    card.getByTestId("card-task").filter({ hasText: "Gather the inputs" }),
  ).toHaveAttribute("data-done", "true");
  await expect(
    card.getByTestId("card-task").filter({ hasText: "Publish the result" }),
  ).toHaveAttribute("data-done", "false");

  // The checklist survives a reload: the tasks are the projection, not a local echo.
  await page.reload();
  await expect(page.locator(".card", { hasText: title }).getByTestId("card-task")).toHaveCount(2);
});
