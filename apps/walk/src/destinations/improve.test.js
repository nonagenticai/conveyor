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

const KATA_ROW = {
  id: "00000000-0000-4000-8000-000000000f01",
  title: "Cut the review wait",
  signature: "card|conveyor_defect|run|step",
  status: "open",
  target_surface: "prompt",
  target_ref: "review",
};

const KATA_DETAIL = {
  id: KATA_ROW.id,
  title: KATA_ROW.title,
  signature: KATA_ROW.signature,
  status: KATA_ROW.status,
  gets: [
    { get: "observe", content: { observation: "waiting" }, recorded_by: "alice", recorded_at: "2026-12-17T10:00:00Z" },
  ],
};

test("kata.list renders selectable improvement rows and selecting loads kata.get", async () => {
  const ctx = makeCtx(["kata.list", "kata.get"], {
    invoke: async (name) => {
      if (name === "kata.list") return { output: [KATA_ROW] };
      if (name === "kata.get") return { output: KATA_DETAIL };
      return { output: { items: [] } };
    },
  });
  const { element, title } = await render(ctx);
  assert.equal(title, "Improve");
  const listCall = ctx.calls.find(([kind, name]) => kind === "invoke" && name === "kata.list");
  assert.ok(listCall, "kata.list is invoked at load");
  assert.deepEqual(listCall[2], {});
  const text = allText(element);
  assert.match(text, /Cut the review wait/);
  assert.match(text, /card\|conveyor_defect\|run\|step/);
  assert.match(text, /open/);
  assert.match(text, /00000000/);
  assert.equal(allText(element).includes("is not wired"), false);

  const load = findButton(element, "Load");
  assert.ok(load, "each improvement row carries a Load control");
  await click(load);
  const getCall = ctx.calls.find(([kind, name]) => kind === "invoke" && name === "kata.get");
  assert.ok(getCall, "selecting a row loads that improvement");
  assert.deepEqual(getCall[2], { id: KATA_ROW.id });
  assert.match(allText(element), /Cut the review wait/);
});

test("kata.list empty state names the absence", async () => {
  const ctx = makeCtx(["kata.list"], {
    invoke: async (name) => {
      if (name === "kata.list") return { output: [] };
      return { output: { items: [] } };
    },
  });
  const { element } = await render(ctx);
  assert.match(allText(element), /No improvement \(kata\) is recorded in this tenant yet\./);
});

test("kata.list error renders the problem panel", async () => {
  const ctx = makeCtx(["kata.list"], {
    invoke: async (name) => {
      if (name === "kata.list") throw new Error("the kata list failed");
      return { output: { items: [] } };
    },
  });
  const { element, title } = await render(ctx);
  assert.equal(title, "Improve");
  assert.match(allText(element), /the kata list failed/);
});

test("without kata.list the improvements hint names the missing read", async () => {
  const ctx = makeCtx(["kata.get"]);
  const { element } = await render(ctx);
  assert.match(allText(element), /kata\.list is not in this role's manifest/);
  assert.equal(
    ctx.calls.some(([kind, name]) => kind === "invoke" && name === "kata.list"),
    false,
    "the missing read is named, never invoked",
  );
});

test("a kata.list-only grant still renders the screen instead of the planned gate", async () => {
  const ctx = makeCtx(["kata.list"], {
    invoke: async (name) => {
      if (name === "kata.list") return { output: [KATA_ROW] };
      return { output: { items: [] } };
    },
  });
  const { element, title } = await render(ctx);
  assert.equal(title, "Improve");
  assert.match(allText(element), /Cut the review wait/);
  assert.ok(findButton(element, "Load"));
  await click(findButton(element, "Load"));
  assert.equal(
    ctx.calls.some(([kind, name]) => kind === "invoke" && name === "kata.get"),
    false,
    "without kata.get selecting a row never invokes it",
  );
  assert.match(allText(element), /kata\.get is not in this role's manifest/);
});
