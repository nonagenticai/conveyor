// The Issue backlog destination keeps its heading/title and a clear human message for every
// registry shape: empty, partial, error/unconfigured payload, and a rejected read.

import test from "node:test";
import assert from "node:assert/strict";

import { makeCtx, allText } from "./test-dom.js";
import { render } from "./issues.js";

/** @param {any} payload @param {{reject?: any}} [options] */
function ctxWith(payload, options = {}) {
  const ctx = makeCtx([]);
  ctx.api = {
    // @ts-ignore — the test context only needs request()
    request: async (/** @type {string} */ path) => {
      assert.equal(path, "/api/issues");
      if (options.reject) throw options.reject;
      return payload;
    },
  };
  return ctx;
}

test("an empty registry still renders the heading and the honest empty message", async () => {
  const { element, title } = await render(
    ctxWith({ source: "github", stale: false, issues: [] }),
  );
  assert.equal(title, "Issue backlog");
  const text = allText(element);
  assert.match(text, /Issue backlog/);
  assert.match(text, /No issue is reported by the live registry/);
});

test("an unconfigured/error payload still renders the heading with a clear message", async () => {
  const { element, title } = await render(
    ctxWith({
      type: "issue-registry-unconfigured",
      detail: "tenant public has no registered repository",
    }),
  );
  assert.equal(title, "Issue backlog");
  const text = allText(element);
  assert.match(text, /Issue backlog/);
  assert.match(
    text,
    /The issue registry has no data to show: tenant public has no registered repository/,
  );
});

test("a rejected read keeps the heading and renders the problem panel", async () => {
  const { element, title } = await render(
    ctxWith(null, { reject: new Error("502 bad gateway") }),
  );
  assert.equal(title, "Issue backlog");
  const text = allText(element);
  assert.match(text, /Issue backlog/);
  assert.match(text, /502 bad gateway/);
});

/** @param {any} node @param {string} testid @returns {any} */
function findByTestId(node, testid) {
  if (!node || typeof node !== "object") return null;
  if (node.attrs?.["data-testid"] === testid) return node;
  for (const child of node.children ?? []) {
    const found = findByTestId(child, testid);
    if (found) return found;
  }
  return null;
}

test("a stale registry shows a neutral stale notice with its age, never a problem panel", async () => {
  const { element, title } = await render(
    ctxWith({
      source: "file",
      stale: true,
      age_seconds: 120,
      issues: [{ number: 7, title: "from the committed file", state: "OPEN" }],
    }),
  );
  assert.equal(title, "Issue backlog");
  const text = allText(element);
  assert.match(text, /Issue backlog/);
  assert.match(text, /Stale:/);
  assert.match(text, /age 120s/);
  const notice = findByTestId(element, "walk-issues-stale");
  assert.ok(notice, "the stale notice is rendered");
  assert.match(notice.className, /\bstale-note\b/);
  assert.doesNotMatch(notice.className, /\bproblem\b/);
  assert.equal(notice.attrs.role ?? notice.role, "status");
});

test("a partial sweep renders the heading and names the missing pages", async () => {
  const { element, title } = await render(
    ctxWith({
      source: "github",
      stale: false,
      partial: true,
      missing: ["issues page 15"],
      issues: [{ number: 1, title: "kept row", state: "OPEN" }],
    }),
  );
  assert.equal(title, "Issue backlog");
  const text = allText(element);
  assert.match(text, /Issue backlog/);
  assert.match(text, /Partial registry: pages: issues page 15/);
  assert.match(text, /kept row/);
  const partial = findByTestId(element, "walk-issues-partial");
  assert.ok(partial, "the partial notice is rendered");
  assert.match(partial.className, /\bstale-note\b/);
  assert.doesNotMatch(partial.className, /\bproblem\b/);
});
