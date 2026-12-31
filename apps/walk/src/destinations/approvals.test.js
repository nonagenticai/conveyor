import test from "node:test";
import assert from "node:assert/strict";

import { makeCtx, allText, findButton, click, texts } from "./test-dom.js";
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

// #4725: a person decides on the gate's own question, so the row shows it, one line per id.
const QUESTION = [
  "Approve the scope move. The approval covers these ids:",
  '- 00000000-0000-4000-8000-000000000001: deliverable "First"',
  '- 00000000-0000-4000-8000-000000000002: deliverable "Second"',
];

/** @param {any} approval */
function listing(approval) {
  return makeCtx(["approvals.list", "approvals.decide"], {
    invoke: () => ({ output: { items: [{ id: "gate-1", kind: "pm", status: "pending", ...approval }] } }),
  });
}

test("a gate's question is shown line by line beside its decision", async () => {
  const { element } = await render(listing({ gate: "change", description: QUESTION.join("\n") }));
  const shown = texts(element);
  for (const line of QUESTION) assert.ok(shown.includes(line), line);
  assert.ok(findButton(element, "Approve"));
  assert.ok(findButton(element, "Reject"));
});

test("a change gate without its question is not offered for a decision", async () => {
  for (const description of [undefined, null, " \n"]) {
    const { element } = await render(listing({ gate: "change", description }));
    assert.equal(findButton(element, "Approve"), null);
    assert.equal(findButton(element, "Reject"), null);
    assert.match(allText(element), /The question of this gate is missing/);
  }
});

test("the missing question names a new gate only where one helps", async () => {
  const missing = "The question of this gate is missing, so it cannot be decided here.";
  const next = `${missing} Request a new gate for the same change with a description.`;
  // A new gate does not resume a waiting run, and a decided gate needs none.
  for (const [approval, shown] of [
    [{ run_id: null }, next],
    [{ run_id: "run-1" }, missing],
    [{ run_id: null, status: "approved" }, missing],
  ]) {
    const { element } = await render(listing({ gate: "change", description: null, ...approval }));
    assert.ok(texts(element).includes(shown), JSON.stringify(approval));
  }
});

test("another gate without a question keeps its decision", async () => {
  const { element } = await render(listing({ gate: "procedures.publish" }));
  assert.ok(findButton(element, "Approve"));
});
