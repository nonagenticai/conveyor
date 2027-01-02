import test from "node:test";
import assert from "node:assert/strict";

import { findButton, makeCtx, allText, click } from "./test-dom.js";
import {
  DEFAULT_LONG_RUNNING_SECONDS,
  coalesceRefresh,
  isLongRunning,
  longRunningSeconds,
  nudgeInitial,
  presenceForRun,
  presenceLabel,
  presenceRunId,
  presenceTopic,
  runControls,
  render,
} from "./execution.js";

const all = (name) => name === "runs.cancel" || name === "runs.nudge";

test("the presence topic is the tenant-wide `presence:<tenant>` shape", () => {
  assert.equal(presenceTopic("tenant-1"), "presence:tenant-1");
  assert.equal(presenceTopic(""), "");
  assert.equal(presenceTopic(null), "");
  assert.equal(presenceTopic(undefined), "");
});

test("the long-running threshold is the tenant config's, with the documented default", () => {
  assert.equal(
    longRunningSeconds({ presence: { long_running_seconds: 900 } }),
    900,
  );
  assert.equal(longRunningSeconds({ presence: {} }), DEFAULT_LONG_RUNNING_SECONDS);
  assert.equal(longRunningSeconds({}), DEFAULT_LONG_RUNNING_SECONDS);
  // A settings document that could not be read is not a threshold; no badge is invented.
  assert.equal(longRunningSeconds(null), null);
  assert.equal(longRunningSeconds({ presence: { long_running_seconds: "900" } }), DEFAULT_LONG_RUNNING_SECONDS);
  assert.equal(longRunningSeconds({ presence: { long_running_seconds: -1 } }), DEFAULT_LONG_RUNNING_SECONDS);
});

test("a run is long-running only after the configured threshold", () => {
  const started = "2026-12-02T10:00:00Z";
  const at = (seconds) => Date.parse(started) + seconds * 1000;
  assert.equal(isLongRunning({ started_at: started }, 600, at(601)), true);
  assert.equal(isLongRunning({ started_at: started }, 600, at(600)), false);
  assert.equal(isLongRunning({ started_at: started }, 600, at(599)), false);
  // No readable threshold, no start, or no timestamp is not a badge.
  assert.equal(isLongRunning({ started_at: started }, null, at(601)), false);
  assert.equal(isLongRunning({}, 600, at(601)), false);
  assert.equal(isLongRunning({ started_at: "not-a-time" }, 600, at(601)), false);
});

test("a non-working run is labelled with the server's status, never 'idle'", () => {
  assert.equal(presenceLabel({ working: true, status: "queued" }), "working");
  assert.equal(presenceLabel({ working: false, status: "queued" }), "queued");
  assert.equal(presenceLabel({ working: false, status: "waiting_approval" }), "waiting_approval");
  assert.equal(presenceLabel({}), "—");
});

test("the presence item for a run is found by run_id", () => {
  const items = [{ run_id: "a" }, { run_id: "b" }];
  assert.deepEqual(presenceForRun(items, "b"), { run_id: "b" });
  assert.equal(presenceForRun(items, "c"), null);
  assert.equal(presenceForRun(null, "a"), null);
  assert.equal(presenceForRun(items, ""), null);
});

test("a live run offers stop and nudge only when their actions are granted", () => {
  assert.deepEqual(runControls({ status: "running" }, all), { live: true, stop: true, nudge: true });
  assert.deepEqual(runControls({ status: "queued" }, all), { live: true, stop: true, nudge: true });
  assert.deepEqual(runControls({ status: "waiting_approval" }, all), { live: true, stop: true, nudge: true });
  assert.deepEqual(runControls({ status: "succeeded" }, all), { live: false, stop: false, nudge: false });
  assert.deepEqual(runControls({ status: "cancelled" }, (name) => name === "runs.cancel"), {
    live: false,
    stop: false,
    nudge: false,
  });
  assert.deepEqual(runControls({ status: "running" }, (name) => name === "runs.cancel"), {
    live: true,
    stop: true,
    nudge: false,
  });
  assert.deepEqual(runControls(null, all), { live: false, stop: false, nudge: false });
});

test("the nudge sheet carries runs.nudge's own input shape", () => {
  // The run is named `run_id` (not the cancel input's `id`); the sheet supplies the message.
  assert.deepEqual(nudgeInitial("run-1"), { run_id: "run-1" });
});

test("a presence frame's run_id is read from the pointer", () => {
  assert.equal(presenceRunId('{"run_id":"r1","status":"running","working":true}'), "r1");
  assert.equal(presenceRunId('{"status":"running"}'), "");
  assert.equal(presenceRunId("not json"), "");
  assert.equal(presenceRunId(""), "");
  assert.equal(presenceRunId(null), "");
});

test("the execution room names presence.list when it is not granted", async () => {
  const ctx = makeCtx(["runs.list"]);
  const { element } = await render(ctx);
  assert.match(allText(element), /presence\.list is not in this principal's manifest/);
});

test("a live run renders stop and nudge and opens their actions", async () => {
  const run = { id: "run-1", status: "running", attempt: 1, executor_kind: "internal_agent" };
  const ctx = makeCtx(["runs.list", "runs.get", "runs.cancel", "runs.nudge", "presence.list"], {
    invoke: (name) => {
      if (name === "runs.list") return { output: { items: [run] } };
      if (name === "runs.get") return { output: { run, steps: [] } };
      if (name === "presence.list") {
        return {
          output: {
            items: [{ run_id: "run-1", agent: "worker-a", status: "running", working: true }],
          },
        };
      }
      return { output: { items: [] } };
    },
  });
  const { element } = await render(ctx);
  const open = findButton(element, "run-1");
  assert.ok(open, "the run row is a button");
  await click(open);
  await new Promise((resolve) => setTimeout(resolve, 0));
  assert.match(allText(element), /Presence: working/);
  const stop = findButton(element, "Stop run");
  const nudge = findButton(element, "Nudge run");
  assert.ok(stop, "a live run offers stop");
  assert.ok(nudge, "a live run offers nudge");
  await click(stop);
  await click(nudge);
  assert.ok(
    ctx.calls.some(
      ([kind, name, options]) =>
        kind === "open" && name === "runs.cancel" && options.initial.id === "run-1",
    ),
  );
  assert.ok(
    ctx.calls.some(
      ([kind, name, options]) =>
        kind === "open" && name === "runs.nudge" && options.initial.run_id === "run-1",
    ),
  );
});

test("a replayed burst of presence frames is coalesced into one read plus one follow-up", async () => {
  /** @type {any} */
  let release;
  const gate = new Promise((resolve) => {
    release = resolve;
  });
  const calls = [];
  let wait = gate;
  const refresh = coalesceRefresh(async (value) => {
    calls.push(value);
    await wait;
    wait = Promise.resolve();
  });
  for (let i = 0; i < 1415; i += 1) refresh(`run-${i}`);
  assert.equal(calls.length, 1, "only one read starts while the replayed burst arrives");
  assert.equal(calls[0], "run-0");
  release();
  await new Promise((resolve) => setTimeout(resolve, 0));
  assert.equal(calls.length, 2, "the burst becomes one follow-up read, never one per frame");
  assert.equal(calls[1], "run-1414", "the follow-up reads the latest pointer");
  await new Promise((resolve) => setTimeout(resolve, 0));
  assert.equal(calls.length, 2);
});

test("a failed presence refresh does not wedge the coalescer", async () => {
  const original = console.error;
  console.error = () => {};
  try {
    let calls = 0;
    const refresh = coalesceRefresh(async () => {
      calls += 1;
      if (calls === 1) throw new Error("presence refused");
    });
    refresh("a");
    await new Promise((resolve) => setTimeout(resolve, 0));
    refresh("b");
    await new Promise((resolve) => setTimeout(resolve, 0));
    assert.equal(calls, 2, "a later refresh still runs after a failed one");
  } finally {
    console.error = original;
  }
});
