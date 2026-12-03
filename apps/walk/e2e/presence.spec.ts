import { expect, test } from "@playwright/test";

import {
  cancelLiveRun,
  createLiveRun,
  openExecutionRoom,
  shortId,
} from "./presence-fixture";

// conveyor#1259 P5.1 — the walk's Execution room shows a live run as working and offers Stop
// and Nudge (docs/design/GEMBA-WALK-PRESENCE.md §6). Everything is the real server's: the
// presence panel reads `presence.list`, the stream note is the live `presence:<tenant>`
// subscription, and the controls invoke `runs.cancel` / `runs.nudge`. Nothing is route-mocked.
//
// `working` is a running run behind an unexpired `run.execute` lease; the claim is the one
// fixture seam (see presence-fixture.ts) and needs the e2e database. The spec therefore runs
// only with `E2E_PRESENCE_CLAIM=1` on the dev transport and skips otherwise.

const claimEnabled = process.env.E2E_PRESENCE_CLAIM === "1";
const devAuth = Boolean(process.env.DEV_AUTH_TOKEN);

test.skip(
  !claimEnabled || !devAuth,
  "the presence proof needs the dev transport plus E2E_PRESENCE_CLAIM=1 (the worker-claim fixture seam)",
);

test("the HUD shows a live run as working and offers Stop and Nudge", async ({
  page,
  request,
}) => {
  const live = await createLiveRun(request, `walk presence hud ${Date.now()}`);

  try {
    await openExecutionRoom(page);
    await expect(page.getByRole("heading", { name: "Execution room" })).toBeVisible();

    // The presence panel names this run and its working state, and the HUD names the stream
    // it is following (P1 §2's `presence:<tenant>` subscription).
    const panel = page.getByTestId("execution-presence");
    await expect(panel).toContainText(shortId(live.runId));
    await expect(panel).toContainText("working");
    await expect(page.getByTestId("execution-presence-stream")).toContainText("connected", {
      timeout: 15_000,
    });

    // Select the run by its full id link: two uuidv7s created in the same millisecond share
    // the eight-character prefix the button prints, so the prefix alone is ambiguous.
    const row = page
      .getByTestId("execution-runs")
      .locator("tr", { has: page.locator(`a[href="/runs/${live.runId}"]`) });
    await row.getByRole("button", { name: shortId(live.runId) }).click();
    const runPresence = page.getByTestId("execution-run-presence");
    await expect(runPresence).toContainText("Presence: working");

    // P5.1: a live run offers Stop and Nudge, each naming the action it invokes.
    const controls = page.getByTestId("execution-controls");
    await expect(controls).toBeVisible();
    const stop = controls.getByRole("button", { name: "Stop run" });
    const nudge = controls.getByRole("button", { name: "Nudge run" });
    await expect(stop).toBeVisible();
    await expect(stop).toHaveAttribute("data-action", "runs.cancel");
    await expect(nudge).toBeVisible();
    await expect(nudge).toHaveAttribute("data-action", "runs.nudge");

    // The nudge sheet is the action's own schema. A refused nudge shows the server's refusal
    // verbatim: the action bounds a message to 2,000 characters.
    await nudge.click();
    const nudgeSheet = page.getByRole("dialog", { name: "Nudge run" });
    await expect(nudgeSheet).toBeVisible();
    await nudgeSheet.locator('input[name="message"]').fill(`too long ${"x".repeat(2001)}`);
    await nudgeSheet.getByRole("button", { name: "Submit" }).click();
    await expect(nudgeSheet.locator("p.form-error")).toContainText(
      /action-invalid-input — the input does not match the action schema — request [0-9a-f-]+ · message: a nudge is at most 2000 characters; one message per call/,
    );

    // An accepted nudge leaves the run live; the sheet closes and the HUD reports the action.
    await nudgeSheet
      .locator('input[name="message"]')
      .fill("e2e steering message: keep the run on the delivery lane");
    await nudgeSheet.getByRole("button", { name: "Submit" }).click();
    await expect(nudgeSheet).toBeHidden();
    await expect(
      page.locator("#toasts .toast", { hasText: "runs.nudge succeeded" }),
    ).toBeVisible();

    // Stop is `runs.cancel`; the run's state moves only when the server's stream says so.
    await stop.click();
    const stopSheet = page.getByRole("dialog", { name: "Stop run" });
    await expect(stopSheet).toBeVisible();
    await stopSheet.getByRole("button", { name: "Submit" }).click();
    await expect(stopSheet).toBeHidden();
    await expect(
      page.locator("#toasts .toast", { hasText: "runs.cancel succeeded" }),
    ).toBeVisible();
    await expect(runPresence).toContainText("Presence: not live", { timeout: 15_000 });
    await expect(page.getByTestId("execution-controls")).toHaveCount(0);
  } finally {
    await cancelLiveRun(request, live.runId);
  }
});
