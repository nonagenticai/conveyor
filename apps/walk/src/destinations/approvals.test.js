import test from "node:test";
import assert from "node:assert/strict";

import { makeCtx, allText, findButton, click } from "./test-dom.js";
import { render } from "./approvals.js";

test("a request-only principal sees the write and the named missing read", async () => {
  const ctx = makeCtx(["approvals.request"]);
  const { element, title } = await render(ctx);
  assert.equal(title, "Approvals");
  const button = findButton(element, "Request an approval");
  assert.ok(button, "the request control renders under its own grant");
  await click(button);
  assert.ok(ctx.calls.some(([kind, name]) => kind === "open" && name === "approvals.request"));
  assert.match(allText(element), /approvals\.list is not in this role's manifest/);
  assert.equal(
    ctx.calls.some(([kind, name]) => kind === "invoke" && name === "approvals.list"),
    false,
    "a missing read is named, never invoked",
  );
});

test("a read-only principal sees the empty list and no request", async () => {
  const ctx = makeCtx(["approvals.list"]);
  const { element, title } = await render(ctx);
  assert.equal(title, "Approvals");
  assert.match(allText(element), /No approval yet/);
  assert.equal(findButton(element, "Request an approval"), null);
});

test("no action is the honest planned gate", async () => {
  const ctx = makeCtx([]);
  const { element, title } = await render(ctx);
  assert.equal(title, "Approvals is planned");
  assert.match(allText(element), /approvals\.list is not in this role's manifest/);
});
