import { expect, test } from "./fixture";
import { createBoardCard, invoke } from "./helpers";

// conveyor#2112 P4.2/P4.3: a run can be reviewed from where it lives. The run-detail screen
// carries that run's own review state and drives `review.request`/`review.dismiss`; a Studio
// inbox row links to its run. Every fixture is the backend's own actions — a board card, a run
// and `review.request` — and no action response is mocked. The only route filter would be a
// manifest cut (studio.spec.ts's `hideActions`), which these cases do not need: dev:alice holds
// the review actions, so a planned/permission state here is a missing grant, not a pass.

// A run this spec can request a review for: `review.request` refuses an unknown run, so the run
// is a real row created from a real board card (the reviews-pane fixture's own path).
async function seedRun(
  request: Parameters<typeof createBoardCard>[0],
  prefix: string,
): Promise<string> {
  const fixture = await createBoardCard(request, `${prefix} ${Date.now()}`);
  const run = await invoke<{ id: string }>(request, "runs.create", {
    card_id: fixture.card.id,
  });
  return run.id;
}

// @verify=M5A-ST-4.2 — the run pane shows that run's review state, requests a review, refuses
// an empty dismissal reason client-side, and dismisses with a reason. The run detail route is
// `/runs/:run_id` (apps/web/src/app.rs:211).
test("@verify=M5A-ST-4.2 a run pane requests and dismisses its review", async ({ page, request }) => {
  const runId = await seedRun(request, "run review");

  await page.goto(`/runs/${runId}`);
  const panel = page.getByTestId("run-review");
  await expect(
    panel,
    "the run detail carries a review panel (dev:alice holds review.inbox/review.request/review.dismiss)",
  ).toBeVisible({ timeout: 15_000 });
  await expect(
    page.getByTestId("run-review-empty"),
    "a fresh run has no review requested yet — the empty state is real, not a fixture row",
  ).toContainText("No review requested for this run.");
  await expect(page.getByTestId("run-review-state")).toBeHidden();

  await page.getByTestId("run-review-request").click();
  const state = page.getByTestId("run-review-state");
  await expect(state, "the request put this run in the tenant review queue").toBeVisible({
    timeout: 15_000,
  });
  // The open item carries the server's own state word and requester, not a placeholder.
  await expect(state).not.toHaveText("—");
  await expect(page.getByTestId("run-review-requester")).not.toHaveText("—");

  // A dismissal with an empty reason is refused before the call; the item stays open.
  await page.getByTestId("run-review-dismiss").click();
  await expect(page.getByTestId("run-review-notice")).toContainText("A reason is required");
  await expect(state, "an empty reason must not dismiss the item").toBeVisible();

  await page.getByTestId("run-review-reason").fill("e2e: reviewed from the run detail");
  await page.getByTestId("run-review-dismiss").click();
  await expect(
    page.getByTestId("run-review-empty"),
    "the dismissal removed the item; the panel is back to its named empty state",
  ).toContainText("No review requested for this run.", { timeout: 15_000 });
  await expect(state).toBeHidden();
});

// @verify=M5A-ST-4.3 — a Studio inbox row's run label links to that run's detail, which shows
// the same open review item the inbox listed.
test("@verify=M5A-ST-4.3 an inbox row opens its run", async ({ page, request }) => {
  const runId = await seedRun(request, "inbox link");
  await invoke(request, "review.request", { run_id: runId });

  await page.goto("/studio/reviews");
  const row = page
    .getByTestId("studio-reviews")
    .getByTestId("studio-review-item")
    .filter({ hasText: runId });
  await expect(row, "the requested run is an inbox row").toHaveCount(1, { timeout: 15_000 });

  const link = row.getByRole("link");
  await expect(link, "the row's run label is a link to the run detail route").toHaveAttribute(
    "href",
    `/runs/${runId}`,
  );
  await link.click();

  await expect(page, "the row navigated to its run").toHaveURL(new RegExp(`/runs/${runId}$`));
  await expect(
    page.getByTestId("run-review-state"),
    "the run detail shows the review the inbox listed",
  ).toBeVisible({ timeout: 15_000 });
  await expect(page.getByTestId("run-review-requester")).not.toHaveText("—");
});
