import test from "node:test";
import assert from "node:assert/strict";

import { runWrite } from "./write-outcome.js";

function recorder() {
  const messages = [];
  return { messages, notify: (message, kind) => messages.push({ message, kind }) };
}

test("a write and its refresh report plain success", async () => {
  const seen = recorder();
  const result = await runWrite({
    name: "authoring.publish",
    invoke: async () => ({ ok: true }),
    onDone: async () => {},
    notify: seen.notify,
  });
  assert.deepEqual(result, { ok: true });
  assert.deepEqual(seen.messages, [{ message: "authoring.publish succeeded", kind: "success" }]);
});

test("a failed refresh is reported as an error, never as success", async () => {
  const seen = recorder();
  await runWrite({
    name: "authoring.publish",
    invoke: async () => ({ ok: true }),
    onDone: async () => {
      throw new Error("the assets read failed");
    },
    notify: seen.notify,
  });
  assert.equal(seen.messages.length, 1);
  assert.equal(seen.messages[0].kind, "error");
  assert.match(seen.messages[0].message, /succeeded, but the view did not refresh/);
  assert.match(seen.messages[0].message, /the assets read failed/);
});

test("a failed invoke is not reported by this helper", async () => {
  const seen = recorder();
  await assert.rejects(
    runWrite({
      name: "authoring.publish",
      invoke: async () => {
        throw new Error("refused");
      },
      onDone: async () => {},
      notify: seen.notify,
    }),
    /refused/,
  );
  assert.deepEqual(seen.messages, []);
});

test("a write with no refresh still reports success", async () => {
  const seen = recorder();
  await runWrite({
    name: "cards.release",
    invoke: async () => null,
    notify: seen.notify,
  });
  assert.deepEqual(seen.messages, [{ message: "cards.release succeeded", kind: "success" }]);
});
