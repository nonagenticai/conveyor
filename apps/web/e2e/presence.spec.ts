import { expect, test } from "./fixture";

import { invoke, isDevAuth } from "./helpers";
import { cancelLiveRun, createLiveRun } from "./presence-fixture";

// conveyor#1259 P5.1 — the HUD shows a live run as working and offers stop and nudge
// (docs/design/GEMBA-WALK-PRESENCE.md §6). This is the browser half: the run, the binding and
// the board card are real rows created through the actions, the presence projection is the
// server's own `presence.list`, and the controls invoke `runs.cancel` / `runs.nudge` against
// that server. Nothing is route-mocked.
//
// `working` is a `running` run behind an unexpired `run.execute` lease (design §1). The lease
// is the one fixture seam (`presence-fixture.ts`), exactly what the worker's claim writes and
// what `crates/actions/tests/presence.rs` asserts. It needs the e2e database, so this spec runs
// only with `E2E_PRESENCE_CLAIM=1` on the dev transport; otherwise it skips rather than passing
// against a mock.

const claimEnabled = process.env.E2E_PRESENCE_CLAIM === "1";

test.describe.configure({ mode: "serial" });

test.skip(
  !claimEnabled || !isDevAuth(),
  "the presence proof needs the dev stack plus E2E_PRESENCE_CLAIM=1 (the worker-claim fixture seam)",
);

test("a live run is working, offers stop and nudge, and shows a refusal verbatim", async ({
  page,
  request,
}) => {
  const live = await createLiveRun(request, `presence hud ${Date.now()}`);

  try {
    // The server's own read, before any browser: the run is live and behind its lease.
    const presence = await invoke<{
      long_running_after_s: number;
      items: { run_id: string; working: boolean; status: string; agent?: string }[];
    }>(request, "presence.list", {});
    const item = presence.items.find((row) => row.run_id === live.runId);
    expect(item, `presence.list omits the live run: ${JSON.stringify(presence)}`).toBeTruthy();
    expect(item!.status).toBe("running");
    expect(item!.working).toBe(true);

    await page.goto(`/runs/${live.runId}`);

    // Barrier: wait for the shell stream to be live and for the run's first read to settle
    // before driving the form. The presence stream replays history on connect; the screen now
    // ignores those pointers until `stream.live` and keeps an open form across any refresh.
    const stream = page.getByTestId("stream-state");
    await expect(stream).toHaveAttribute("data-stream", "live", { timeout: 20_000 });

    // P5.1: the HUD shows the run as working.
    const presenceLine = page.getByTestId("run-presence");
    await expect(presenceLine).toContainText("working");
    await expect(page.getByTestId("run-context")).toBeVisible();
    await expect(page.getByText("Reading the run…")).toHaveCount(0);

    // P5.1: stop and nudge are offered on the live run.
    const stop = page.getByRole("button", { name: "Cancel", exact: true });
    const nudge = page.getByRole("button", { name: "Nudge", exact: true });
    await expect(stop).toBeVisible();
    await expect(nudge).toBeVisible();

    // The nudge form is the run's own, and it posts runs.nudge for this run.
    await nudge.click();
    const form = page.getByTestId("run-nudge");
    await expect(form).toBeVisible();

    // A refused nudge shows the server's refusal verbatim. The action bounds a message to 2,000
    // characters; the refusal text is the action's, not one the client invents.
    await form
      .locator("textarea")
      .fill(`too long ${"x".repeat(2001)}`);
    const submit = form.getByRole("button", { name: "Nudge run" });
    await expect(submit).toBeEnabled();
    await submit.click();
    const notice = page.locator('div.callout.warn[role="status"]');
    await expect(notice).toContainText(
      "a nudge is at most 2000 characters; one message per call",
    );

    // An accepted nudge leaves the run live and closes the form.
    await form.locator("textarea").fill("e2e steering message: keep the run on the delivery lane");
    await submit.click();
    await expect(notice).toContainText(
      "Nudge accepted; it reaches the executor at its next step or tool boundary.",
    );
    await expect(form).toBeHidden();

    // Stop is `runs.cancel`: the run moves only when the server's state says so, and the
    // controls disappear with liveness.
    await stop.click();
    await expect(presenceLine).toContainText("Presence: not live", { timeout: 15_000 });
    await expect(page.getByRole("button", { name: "Cancel", exact: true })).toHaveCount(0);
    await expect(page.getByRole("button", { name: "Nudge", exact: true })).toHaveCount(0);
  } finally {
    await cancelLiveRun(request, live.runId);
  }
});
