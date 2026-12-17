import { expect, test } from "@playwright/test";

// Improve: the plan gate, the kata lookup, the acts as sheet opens, a read failure and the
// lesson write.

test.describe.configure({ mode: "serial" });

const KATA = { get: "the six gets", content: { target: "delivery", measurement: "cycle time" }, recorded_by: "alice", recorded_at: "2026-11-27T10:00:00Z" };
const KATA_VIEW = {
  id: "00000000-0000-4000-8000-000000000f01",
  title: "Cut the review wait",
  signature: "card|conveyor_defect|run|step",
  status: "open",
  target_surface: "prompt",
  target_ref: "review",
  job_binding_id: "00000000-0000-4000-8000-000000000f02",
  gets: [],
};

function json(route: any, body: unknown) {
  return route.fulfill({ status: 200, contentType: "application/json", body: JSON.stringify({ output: body }) });
}

/** Route `kata.list` deterministically for one spec (the dev seed may carry katas). */
async function mockKataList(page: any, output: unknown[]) {
  await page.route("**/api/actions/kata.list/invocations", (route: any) => json(route, output));
}

test.beforeEach(async ({ page }) => {
  await mockKataList(page, []);
});

test("without kata.open the acts still render and the open is named", async ({ page }) => {
  await page.route(/\/api\/actions$/, async (route) => {
    const response = await route.fetch();
    const body = await response.json();
    body.actions = (body.actions ?? []).filter((entry: any) => entry.name !== "kata.open");
    await route.fulfill({ response, body: JSON.stringify(body) });
  });
  await page.goto("/improve");
  await expect(page.getByRole("heading", { name: "Improve", level: 1 })).toBeVisible();
  await expect(page.getByRole("button", { name: "Propose a lesson" })).toBeVisible();
  await expect(page.getByText(/kata\.open is not in this role's manifest/)).toBeVisible();
});

test("an improvement lookup renders the kata", async ({ page }) => {
  await page.route("**/api/actions/kata.get/invocations", (route: any) => json(route, KATA));
  await page.goto("/improve");
  await expect(page.getByRole("heading", { name: "Improve", level: 1 })).toBeVisible();
  await page.getByLabel("Improvement id").fill("00000000-0000-4000-8000-000000000f01");
  await page.getByRole("button", { name: "Look up" }).click();
  await expect(page.getByTestId("improve-kata")).toContainText("the six gets");
});

test("the kata acts open their sheets", async ({ page }) => {
  await page.route("**/api/actions/kata.get/invocations", (route: any) => json(route, KATA));
  await page.goto("/improve");
  await page.getByLabel("Improvement id").fill("00000000-0000-4000-8000-000000000f01");
  await page.getByRole("button", { name: "Look up" }).click();
  await page.getByRole("button", { name: "Measure", exact: true }).click();
  const dialog = page.getByRole("dialog", { name: "Measure" });
  await expect(dialog).toBeVisible();
  await expect(dialog.getByRole("button", { name: "Submit" })).toBeVisible();
});

test("the open write opens its sheet", async ({ page }) => {
  await page.goto("/improve");
  await page.getByRole("button", { name: "Open an improvement" }).click();
  const dialog = page.getByRole("dialog", { name: "Open an improvement" });
  await expect(dialog).toBeVisible();
  await expect(dialog.getByRole("button", { name: "Submit" })).toBeVisible();
});

test("the /evals/improvement route opens the same screen", async ({ page }) => {
  // The census maps /evals/improvement to this file; without this case the route was "verified"
  // by a spec that never opened it (measured 2026-11-29, #1024).
  await page.route("**/api/actions/kata.get/invocations", (route: any) => json(route, KATA));
  await page.goto("/evals/improvement");
  await expect(page.getByRole("heading", { name: "Improve", level: 1 })).toBeVisible();
  await expect(page.getByLabel("Improvement id")).toBeVisible();
  await expect(page.locator(".problem")).toHaveCount(0);
});

test("a read failure is the problem panel", async ({ page }) => {
  await page.route("**/api/actions/kata.get/invocations", (route: any) =>
    route.fulfill({
      status: 500,
      contentType: "application/problem+json",
      body: JSON.stringify({ title: "Internal Server Error", status: 500, detail: "the kata read failed" }),
    }),
  );
  await page.goto("/improve");
  await page.getByLabel("Improvement id").fill("00000000-0000-4000-8000-000000000f01");
  await page.getByRole("button", { name: "Look up" }).click();
  await expect(page.locator(".problem")).toContainText("the kata read failed");
});

test("kata.list renders selectable improvements and selecting a row loads it", async ({ page }) => {
  await mockKataList(page, [KATA_VIEW]);
  await page.route("**/api/actions/kata.get/invocations", (route: any) => json(route, KATA));
  await page.goto("/improve");
  const list = page.getByTestId("improve-kata-list");
  await expect(list).toBeVisible();
  await expect(list).toContainText("card|conveyor_defect|run|step");
  await expect(list).toContainText("Cut the review wait");
  await expect(list).toContainText("open");
  await expect(list).toContainText("00000000");
  await list.getByRole("button", { name: "Load" }).click();
  await expect(page.getByTestId("improve-kata")).toContainText("the six gets");
  await expect(page.getByLabel("Improvement id")).toHaveValue(KATA_VIEW.id);
});

test("an empty kata.list renders the empty message", async ({ page }) => {
  await mockKataList(page, []);
  await page.goto("/improve");
  await expect(page.getByText(/No improvement \(kata\) is recorded in this tenant yet\./)).toBeVisible();
});

test("a kata.list failure renders the problem panel", async ({ page }) => {
  await page.route("**/api/actions/kata.list/invocations", (route: any) =>
    route.fulfill({
      status: 500,
      contentType: "application/problem+json",
      body: JSON.stringify({ title: "Internal Server Error", status: 500, detail: "the kata list failed" }),
    }),
  );
  await page.goto("/improve");
  await expect(page.locator(".problem")).toContainText("the kata list failed");
});

test("without kata.list the improvements hint names the read", async ({ page }) => {
  await page.route(/\/api\/actions$/, async (route) => {
    const response = await route.fetch();
    const body = await response.json();
    body.actions = (body.actions ?? []).filter((entry: any) => entry.name !== "kata.list");
    await route.fulfill({ response, body: JSON.stringify(body) });
  });
  await page.goto("/improve");
  await expect(page.getByText(/kata\.list is not in this role's manifest/)).toBeVisible();
});

test("the coach queue and the lessons render their rows", async ({ page }) => {
  await page.route("**/api/actions/coach.list/invocations", (route: any) =>
    json(route, {
      items: [
        {
          id: "00000000-0000-4000-8000-0000000000c1",
          coach_card_id: "00000000-0000-4000-8000-0000000000c2",
          interrupted_card_id: "00000000-0000-4000-8000-0000000000c3",
          signature: "card|conveyor_defect|run|step",
          triage_class: "conveyor_defect",
          confidence: 0.94,
          narrative: "the step fails",
          state: "open",
          kata_candidate_id: null,
          window_ends_at: "2026-12-03T10:00:00Z",
          escalated_at: null,
          created_at: "2026-12-02T10:00:00Z",
          remedy: { id: "00000000-0000-4000-8000-0000000000c4", remedy_class: "retry", detail: {}, created_at: "2026-12-02T10:01:00Z" },
        },
      ],
      next_cursor: null,
    }),
  );
  await page.route("**/api/actions/lessons.list/invocations", (route: any) =>
    json(route, {
      items: [
        {
          id: "00000000-0000-4000-8000-0000000000d1",
          statement: "pull before assigning",
          evidence: [{ kind: "card", id: "00000000-0000-4000-8000-0000000000c3" }],
          independent_count: 2,
          state: "promoted",
          version: 1,
        },
      ],
      next_cursor: null,
    }),
  );
  await page.goto("/improve");
  await expect(page.getByTestId("improve-queue")).toContainText("conveyor_defect");
  await expect(page.getByTestId("improve-queue")).toContainText("retry");
  await expect(page.getByTestId("improve-lessons")).toContainText("pull before assigning");
  // #1457 P1: the coach and lesson writes are per-row named controls, pre-bound to the record.
  for (const label of ["Triage", "Remedy", "Escalate"]) {
    await expect(page.getByTestId("improve-queue").getByRole("button", { name: label })).toBeVisible();
  }
  for (const label of ["Review", "Promote"]) {
    await expect(page.getByTestId("improve-lessons").getByRole("button", { name: label })).toBeVisible();
  }
  await expect(page.getByRole("button", { name: "Record an interruption" })).toBeVisible();
});

test("without coach.list, lessons.list and kata.list the hints name the reads", async ({ page }) => {
  await page.route(/\/api\/actions$/, async (route) => {
    const response = await route.fetch();
    const body = await response.json();
    body.actions = (body.actions ?? []).filter(
      (entry: any) =>
        entry.name !== "coach.list" && entry.name !== "lessons.list" && entry.name !== "kata.list",
    );
    await route.fulfill({ response, body: JSON.stringify(body) });
  });
  await page.goto("/improve");
  await expect(page.getByText(/coach\.list is not in this role's manifest/)).toBeVisible();
  await expect(page.getByText(/lessons\.list is not in this role's manifest/)).toBeVisible();
  await expect(page.getByText(/kata\.list is not in this role's manifest/)).toBeVisible();
});
