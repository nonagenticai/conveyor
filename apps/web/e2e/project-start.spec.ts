import type { APIRequestContext, Locator } from "@playwright/test";

import { expect, test } from "./fixture";
import { createBoardCard, getJson, invoke } from "./helpers";

// #4711 — a person starts and edits a project by choosing names. These walks never fill an id:
// a form that needs one fails here, because the walk has nothing to type.

interface ProjectRow {
  id: string;
  name: string;
  programme_id?: string | null;
  project_type_code?: string | null;
}

interface ProjectType {
  code: string;
  label: string;
}

function unique(prefix: string): string {
  return `${prefix} ${Date.now()}-${Math.floor(Math.random() * 1e6)}`;
}

/** The stored project with this name, read page by page from the server. */
async function projectNamed(request: APIRequestContext, name: string): Promise<ProjectRow> {
  let cursor = "";
  for (let page = 0; page < 50; page += 1) {
    const body = await getJson<{ items: ProjectRow[]; next_cursor?: string | null }>(
      request,
      `/api/projects?limit=200${cursor}`,
    );
    const found = body.items.find((project) => project.name === name);
    if (found) return found;
    if (!body.next_cursor) break;
    cursor = `&cursor=${body.next_cursor}`;
  }
  throw new Error(`the server stores no project named ${name}`);
}

/** The active project types whose name points at one type only. */
async function projectTypes(request: APIRequestContext): Promise<ProjectType[]> {
  const { items } = await invoke<{ items: ProjectType[] }>(request, "catalogues.list", {
    kind: "project_type",
    include_inactive: false,
    limit: 200,
  });
  return items.filter((type) => items.filter((other) => other.label === type.label).length === 1);
}

/** The label of every control a person sees in the sheet. */
async function visibleFieldNames(sheet: Locator): Promise<string[]> {
  return sheet.locator("input, select, textarea").evaluateAll((controls) =>
    controls
      // Not `offsetParent`: a control in a closed <details> keeps one although nobody sees it.
      .filter((control) => control.checkVisibility())
      .map((control) => {
        const field = control as HTMLInputElement;
        const label = field.labels?.[0]?.querySelector(".label") ?? field.labels?.[0];
        return [label?.textContent, field.getAttribute("aria-label"), field.placeholder]
          .filter(Boolean)
          .join(" ")
          .trim();
      }),
  );
}

/** No visible control asks for a machine value: `programme_id`, "approval id", "uuid", "JSON". */
async function expectNoMachineField(sheet: Locator): Promise<void> {
  const names = await visibleFieldNames(sheet);
  expect(names.length).toBeGreaterThan(0);
  expect(names.filter((name) => name === "" || /_|\bids?\b|uuid|json/i.test(name))).toEqual([]);
}

test("@verify=NAMEPICK.3 project_created_by_name", async ({ page, request }) => {
  const programmeName = unique("Harbour programme");
  const trancheName = unique("First release");
  const title = unique("Berth planner");
  const programme = await invoke<{ id: string }>(request, "programmes.create", {
    name: programmeName,
  });
  const tranche = await invoke<{ id: string }>(request, "tranches.create", {
    programme_id: programme.id,
    number: 1,
    name: trancheName,
  });
  const types = await projectTypes(request);

  await page.goto("/projects");
  await page.getByTestId("project-new").click({ timeout: 40_000 });
  const sheet = page.getByTestId("action-sheet");
  await expect(sheet.getByRole("heading", { name: "New project" })).toBeVisible();

  const trancheChoice = sheet.getByRole("combobox", { name: "Tranche" });
  await expect(trancheChoice).toBeDisabled({ timeout: 20_000 });
  await expect(trancheChoice).toContainText("Choose a programme first");
  await expectNoMachineField(sheet);

  await sheet.getByLabel("Title").fill(title);
  await sheet.getByRole("combobox", { name: "Programme", exact: true }).selectOption({ label: programmeName });
  await expect(trancheChoice).toBeEnabled({ timeout: 20_000 });
  await trancheChoice.selectOption({ label: `${trancheName} (1)` });
  await sheet.getByRole("combobox", { name: "Project type", exact: true }).selectOption({ label: types[0].label });
  await expectNoMachineField(sheet);

  const sent = page.waitForRequest((call) => call.url().includes("/projects.create/invocations"));
  await sheet.getByRole("button", { name: "Create project" }).click();
  const body = (await sent).postDataJSON() as { input: Record<string, unknown> };
  await expect(sheet.getByRole("status")).toContainText("Project created", { timeout: 30_000 });
  expect(body.input.tranche_id).toBe(tranche.id);

  // The stored row, not the form, is the proof.
  await sheet.getByRole("button", { name: "Close" }).click();
  const row = page.getByTestId("projects-row").filter({ hasText: title });
  await expect(row).toBeVisible({ timeout: 40_000 });
  const stored = await projectNamed(request, title);
  expect(stored.programme_id).toBe(programme.id);
  expect(stored.project_type_code).toBe(types[0].code);
});

test("@verify=NAMEPICK.4 project_type_changed_by_name", async ({ page, request }) => {
  const title = unique("Crane roster");
  await createBoardCard(request, title);
  const before = await projectNamed(request, title);
  const types = await projectTypes(request);
  const other = types.find((type) => type.code !== before.project_type_code);
  if (!other) throw new Error("the seed has only one project type");

  await page.goto("/projects");
  const row = page.getByTestId("projects-row").filter({ hasText: title });
  await row.getByTestId("project-edit").click({ timeout: 40_000 });
  const sheet = page.getByTestId("action-sheet");
  const choice = sheet.getByRole("combobox", { name: "Project type", exact: true });
  await expect(choice).toBeEnabled({ timeout: 20_000 });
  await expectNoMachineField(sheet);
  await choice.selectOption({ label: other.label });
  await sheet.getByRole("button", { name: "Save changes" }).click();
  await expect(sheet.getByRole("status")).toContainText("Changes saved", { timeout: 30_000 });

  expect((await projectNamed(request, title)).project_type_code).toBe(other.code);
});

test("@verify=NAMEPICK.5 failed_list_says_so_and_retries", async ({ page, request }) => {
  const programmeName = unique("Retry programme");
  await invoke(request, "programmes.create", { name: programmeName });

  await page.goto("/projects");
  await expect(page.getByTestId("project-new")).toBeVisible({ timeout: 40_000 });
  // Fail the list only after the page itself has read it.
  await expect(page.getByTestId("projects-row").first()).toBeVisible({ timeout: 40_000 });
  const list = "**/api/actions/programmes.list/invocations";
  await page.route(list, (route) =>
    route.fulfill({
      status: 503,
      contentType: "application/problem+json",
      json: { status: 503, code: "unavailable", detail: "the list is resting" },
    }),
  );
  await page.getByTestId("project-new").click();
  const sheet = page.getByTestId("action-sheet");
  await expect(sheet.getByRole("alert")).toContainText("The programmes did not load", {
    timeout: 30_000,
  });

  await page.unroute(list);
  await sheet.getByRole("button", { name: "Try again" }).click();
  await sheet.getByRole("combobox", { name: "Programme", exact: true }).selectOption({ label: programmeName });
});
