import { expect, test } from "../fixture";

import { invoke } from "../helpers";

// conveyor#1981 D2 — the project domain: `projects.create` is the only writer of a project AND
// of its board (there is no `boards.create`), the board index (`GET /api/projects?include=boards`)
// is the read that lists both, and a lifetime verb (`projects.activate`) refuses the state its
// own creation wrote.

type ProjectOut = {
  id: string;
  key: string;
  name: string;
  status: string;
  project_type_code: string | null;
};

test("@verify=D2.project.1 a created project and its board are listed", async ({ page, request }) => {
  const stamp = Date.now();
  const title = `domain proof project ${stamp}`;

  // 1. The write. One action writes the project, its board, the template's lanes and a start
  // card in one transaction. `project_type_code` must name a live `project_type` catalogue row
  // — the seeded `delivery` type — or the project exists but no lane move is ever legal.
  const created = await invoke<ProjectOut>(request, "projects.create", {
    title,
    project_type_code: "delivery",
    // v1-e2e-1: a proof fixture is not programme work; the public pack excludes and lists it.
    test_row: true,
  });
  expect(created.name).toBe(title);
  // A standalone project (no `programme_id`) keeps the store's `active` default. That is
  // exactly why the lifetime verb below refuses: there is no draft or paused state to activate.
  expect(created.status).toBe("active");

  // 2. The read-back through the real route. `/boards` renders one keyset page of projects with
  // their boards (`include=boards`), ordered by key, so a busy tenant can place the new row on a
  // later page; page forward exactly as a person would until it appears.
  await page.goto("/boards");
  await expect(page.getByRole("heading", { name: "Board", exact: true })).toBeVisible();
  const row = page.locator(".project", { hasText: title });
  for (let index = 0; index < 10; index += 1) {
    if (await row.isVisible()) break;
    const more = page.getByRole("button", { name: "Load more projects" });
    if (!(await more.isVisible())) break;
    await more.click();
  }
  await expect(row).toBeVisible();
  await expect(row.locator("h2")).toHaveText(title);
  // The board created WITH the project is listed in the same row: the index read proves the
  // write's whole effect, not a separately-fixtured board.
  const boardLink = row.locator(".board-link");
  await expect(boardLink).toHaveCount(1);
  await expect(boardLink).toHaveText("Board");
  await expect(page.locator(".problem")).toHaveCount(0);

  // 3. A lifetime verb's real refusal. `projects.activate` accepts only draft or paused, and
  // this project is already active. The helper throws with the server's problem body, so the
  // status AND the sentence asserted here are the server's own, not the client's paraphrase.
  await expect(
    invoke(request, "projects.activate", { id: created.id }),
  ).rejects.toThrow(/409[^\n]*only a draft or paused project can be activated/);
});
