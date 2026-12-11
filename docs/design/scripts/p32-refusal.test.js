/**
 * p32-refusal.test.js — the P3.2 refusal wait, pinned without a browser (#1915).
 *
 * The browser half cannot fail for the right reason on a loaded shard: it read the toast before
 * `mutate()` had written it. This test pins the wait itself — the pattern it accepts, the order
 * of wait-then-read, the bounded timeout, and the property that a timeout never throws so the
 * caller's assertion is the gate.
 *
 * Run: node --test docs/design/scripts/p32-refusal.test.js
 */

"use strict";

const assert = require("node:assert/strict");
const test = require("node:test");

const { REFUSAL, waitForRefusal } = require("./p32-refusal.cjs");

/** A page double that records the calls made and answers with a chosen toast. */
function fakePage({ toast = "", fails = false } = {}) {
  const calls = [];
  return {
    calls,
    waited: null,
    async waitForFunction(fn, source, options) {
      calls.push("waitForFunction");
      this.waited = { fn, source, options };
      if (fails) throw new Error("Timeout 5000ms exceeded");
    },
    async evaluate(fn) {
      calls.push("evaluate");
      return toast;
    },
  };
}

/// @verify=p32-refusal.1
test("the wait covers the rule before the toast is read", async () => {
  const page = fakePage({ toast: "Definition of Ready is unmet: no evidence" });

  const toast = await waitForRefusal(page);

  assert.deepEqual(
    page.calls,
    ["waitForFunction", "evaluate"],
    "the toast must not be read before the wait",
  );
  assert.equal(toast, "Definition of Ready is unmet: no evidence");
  assert.match(toast, REFUSAL);
});

/// @verify=p32-refusal.1
test("the pattern accepts either refusal spelling and nothing else", () => {
  assert.match("Definition of Ready is unmet", REFUSAL);
  assert.match("422 work_package_dor_unmet", REFUSAL);
  assert.doesNotMatch("", REFUSAL, "an empty toast is not a refusal");
  assert.doesNotMatch("done", REFUSAL);
});

/// @verify=p32-refusal.1
test("the wait is bounded and passes the pattern into the page", async () => {
  const page = fakePage();

  await waitForRefusal(page);

  assert.equal(page.waited.options.timeout, 5000, "the default budget is the shipped one");
  assert.equal(page.waited.source, REFUSAL.source);
  const inPage = page.waited.fn.toString();
  assert.match(inPage, /#toast/, "the page function reads the toast element");
});

/// @verify=p32-refusal.1
test("a timed-out wait never throws and leaves the assertion to fail", async () => {
  const page = fakePage({ toast: "", fails: true });

  const toast = await waitForRefusal(page);

  assert.equal(toast, "", "a timeout returns the toast as it stands");
  assert.throws(
    () => assert.match(toast, REFUSAL, "the refusal did not name the rule"),
    /the refusal did not name the rule/,
    "the caller's assertion is what fails, with its own message",
  );
  assert.deepEqual(page.calls, ["waitForFunction", "evaluate"]);
});

/// @verify=p32-refusal.1
test("a caller may tighten the timeout and the pattern", async () => {
  const page = fakePage({ toast: "422 work_package_dor_unmet" });
  const custom = /work_package_dor_unmet/;

  const toast = await waitForRefusal(page, { timeoutMs: 250, pattern: custom });

  assert.equal(page.waited.options.timeout, 250);
  assert.equal(page.waited.source, custom.source);
  assert.match(toast, custom);
});
