import test from "node:test";
import assert from "node:assert/strict";

import { makeCtx, allText, findButton, click } from "./test-dom.js";
import { render } from "./operations.js";

test("an incident-only principal sees the write and the named missing read", async () => {
  const ctx = makeCtx(["ops.incident"]);
  const { element, title } = await render(ctx);
  assert.equal(title, "Operations");
  const button = findButton(element, "Open an incident");
  assert.ok(button, "the incident write renders under its own grant");
  await click(button);
  assert.ok(ctx.calls.some(([kind, name]) => kind === "open" && name === "ops.incident"));
  assert.match(allText(element), /ops\.k8s_pods is not in this role's manifest/);
  assert.equal(
    ctx.calls.some(([kind, name]) => kind === "invoke" && name === "ops.k8s_pods"),
    false,
    "a missing read is named, never invoked",
  );
});

test("a pods-only principal sees the empty read and no write", async () => {
  const ctx = makeCtx(["ops.k8s_pods"]);
  const { element, title } = await render(ctx);
  assert.equal(title, "Operations");
  assert.match(allText(element), /No pod in the conveyor namespace/);
  assert.equal(findButton(element, "Open an incident"), null);
});

test("no action is the honest planned gate", async () => {
  const ctx = makeCtx([]);
  const { element, title } = await render(ctx);
  assert.equal(title, "Operations is planned");
  assert.match(allText(element), /ops\.k8s_pods is not in this role's manifest/);
});
