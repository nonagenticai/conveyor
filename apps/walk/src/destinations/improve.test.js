import test from "node:test";
import assert from "node:assert/strict";

import { makeCtx, allText, findButton, click } from "./test-dom.js";
import { render } from "./improve.js";

test("a propose-only principal sees the write and the named missing read", async () => {
  const ctx = makeCtx(["lessons.propose"]);
  const { element, title } = await render(ctx);
  assert.equal(title, "Improve");
  const button = findButton(element, "Propose a lesson");
  assert.ok(button, "the lesson write renders under its own grant");
  await click(button);
  assert.ok(ctx.calls.some(([kind, name]) => kind === "open" && name === "lessons.propose"));
  assert.match(allText(element), /kata\.open is not in this role's manifest/);
  assert.match(allText(element), /kata\.get is not in this role's manifest/);
  assert.equal(
    ctx.calls.some(([kind, name]) => kind === "invoke" && name === "kata.get"),
    false,
    "a missing read is named, never invoked",
  );
});

test("a read-only principal sees the lookup and no act", async () => {
  const ctx = makeCtx(["kata.get"]);
  const { element, title } = await render(ctx);
  assert.equal(title, "Improve");
  assert.ok(findButton(element, "Look up"));
  assert.equal(findButton(element, "Open an improvement"), null);
  assert.equal(findButton(element, "Propose a lesson"), null);
  assert.equal(findButton(element, "Observe"), null);
});

test("no action is the honest planned gate", async () => {
  const ctx = makeCtx([]);
  const { element, title } = await render(ctx);
  assert.equal(title, "Improve is planned");
  assert.match(allText(element), /kata\.open is not in this role's manifest/);
});
