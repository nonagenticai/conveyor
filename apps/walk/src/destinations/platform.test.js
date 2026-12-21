import test from "node:test";
import assert from "node:assert/strict";

import { makeCtx, allText, findButton } from "./test-dom.js";
import { render } from "./platform.js";

test("a host-only principal sees the host form and the named missing read", async () => {
  const ctx = makeCtx(["ops.host_status"]);
  const { element, title } = await render(ctx);
  assert.equal(title, "Platform");
  assert.ok(findButton(element, "Read host"), "the host form renders under its own read");
  assert.match(allText(element), /ops\.k8s_flux_status is not in this role's manifest/);
  assert.equal(
    ctx.calls.some(([kind, name]) => kind === "invoke" && name === "ops.k8s_flux_status"),
    false,
    "a missing read is named, never invoked",
  );
});

test("a flux-only principal sees the flux section and the host hint", async () => {
  const ctx = makeCtx(["ops.k8s_flux_status"]);
  const { element, title } = await render(ctx);
  assert.equal(title, "Platform");
  assert.match(allText(element), /Flux reconciliation/);
  assert.match(allText(element), /ops\.host_status is not in this role's manifest/);
  assert.equal(findButton(element, "Read host"), null);
});

test("no action is the honest planned gate", async () => {
  const ctx = makeCtx([]);
  const { element, title } = await render(ctx);
  assert.equal(title, "Platform is planned");
  assert.match(allText(element), /ops\.k8s_flux_status is not in this role's manifest/);
});
