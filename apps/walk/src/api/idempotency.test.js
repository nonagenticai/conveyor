import test from "node:test";
import assert from "node:assert/strict";

import { needsIdempotencyKey } from "./idempotency.js";

test("a non-idempotent action that is not named create needs a key", () => {
  assert.equal(needsIdempotencyKey([{ name: "runs.start", idempotent: false }], "runs.start"), true);
  assert.equal(
    needsIdempotencyKey([{ name: "authoring.publish", idempotent: false }], "authoring.publish"),
    true,
  );
});

test("an idempotent action needs none", () => {
  assert.equal(
    needsIdempotencyKey([{ name: "authoring.review", idempotent: true }], "authoring.review"),
    false,
  );
});

test("an entry without the flag is treated as non-idempotent", () => {
  assert.equal(needsIdempotencyKey([{ name: "meetings.schedule" }], "meetings.schedule"), true);
});

test("an action absent from the manifest needs none", () => {
  assert.equal(needsIdempotencyKey([{ name: "a", idempotent: false }], "b"), false);
  assert.equal(needsIdempotencyKey(undefined, "b"), false);
  assert.equal(needsIdempotencyKey(null, "b"), false);
});
