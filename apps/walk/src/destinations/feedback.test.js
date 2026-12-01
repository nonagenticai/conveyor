import test from "node:test";
import assert from "node:assert/strict";

import { makeCtx, allText, findButton, click } from "./test-dom.js";
import { render } from "./feedback.js";

test("a create-only principal sees the write and the named missing read", async () => {
  const ctx = makeCtx(["feedback.create"]);
  const { element, title } = await render(ctx);
  assert.equal(title, "Feedback");
  const button = findButton(element, "Send feedback");
  assert.ok(button, "the create control renders under its own grant");
  await click(button);
  assert.ok(ctx.calls.some(([kind, name]) => kind === "open" && name === "feedback.create"));
  assert.match(allText(element), /feedback\.list is not in this role's manifest/);
  assert.equal(
    ctx.calls.some(([kind, name]) => kind === "invoke" && name === "feedback.list"),
    false,
    "a missing read is named, never invoked",
  );
});

test("a read-only principal sees the empty list and no write", async () => {
  const ctx = makeCtx(["feedback.list"]);
  const { element, title } = await render(ctx);
  assert.equal(title, "Feedback");
  assert.match(allText(element), /No feedback yet/);
  assert.equal(findButton(element, "Send feedback"), null);
});

test("no action is the honest planned gate", async () => {
  const ctx = makeCtx([]);
  const { element, title } = await render(ctx);
  assert.equal(title, "Feedback is planned");
  assert.match(allText(element), /feedback\.list is not in this role's manifest/);
});
