// #4371. A detail page that cannot show its record is still a page: exactly one h1, a way back
// and the server's own words. Every `:param` route in the registry is rendered through the real
// shell, so a destination that throws is covered by `renderRoute`'s own error page, and a detail
// route added later is covered without editing this file.

import assert from "node:assert/strict";
import test from "node:test";
import { allText, makeCtx } from "./test-dom.js";
import { ProblemError } from "../api/problem.js";
import { routes } from "../router/registry.js";

// The shared stub covers what a destination touches; the shell and the board also query and focus.
const proto = /** @type {any} */ (globalThis.Node).prototype;
/** @param {any} node @param {string} tag @returns {any[]} */
const byTag = (node, tag) =>
  (node.children ?? []).flatMap((child) => [...(child.tag === tag ? [child] : []), ...byTag(child, tag)]);
proto.querySelector = function (selector) {
  return byTag(this, selector)[0] ?? null;
};
proto.querySelectorAll = () => [];
proto.focus = () => {};
globalThis.HTMLElement = /** @type {any} */ (class {});
const roots = new Map();
Object.assign(document, {
  /** @param {string} id */
  getElementById(id) {
    if (!roots.has(id)) roots.set(id, document.createElement("div"));
    return roots.get(id);
  },
  activeElement: null,
  body: document.createElement("body"),
  title: "",
});

const { Shell } = await import("../shell/shell.js");

const PARAMS = { tool: "voice", tab: "cases" };
const DETAIL = "the server's own words";

/** @param {number} status */
function refusal(status) {
  return new ProblemError({ status, title: "Refused", code: "", detail: DETAIL, requestId: "", fields: [] });
}

/**
 * Render one registry row through the shell and return its screen and the refused calls.
 * @param {any} row
 * @param {(name: string) => boolean} granted
 * @param {() => any} answer
 */
async function screen(row, granted, answer) {
  let calls = 0;
  const read = async () => {
    calls += 1;
    return answer();
  };
  const api = { ...makeCtx([]).api, invoke: read, request: read, requestRaw: read, describe: read };
  const auth = { me: null, headers: () => ({}) };
  const shell = new Shell({
    auth,
    api: { ...api, auth },
    routes,
    worldData: { rooms: [] },
    world: {},
  });
  const context = shell.context.bind(shell);
  shell.context = (found) => ({ ...context(found), hasAction: granted });
  const params = Object.fromEntries(
    [...row.walk.matchAll(/:(\w+)/g)].map(([, name]) => [name, PARAMS[name] ?? `${name}-demo`]),
  );
  document.title = "stale";
  await shell.renderRoute({ row, params }, row.walk);
  // #4582: a page may mount before its reads; judge it once they have settled.
  await new Promise((resolve) => setTimeout(resolve, 0));
  return { root: shell.screen, calls };
}

/** @param {any} root */
function assertHeading(root) {
  const headings = byTag(root, "h1");
  assert.equal(headings.length, 1, `one h1, got ${headings.length}`);
  assert.notEqual(allText(headings[0]).trim(), "", "the h1 names the page");
  assert.notEqual(document.title, "stale", "the document title follows the page");
}

const details = routes.filter((row) => row.walk.includes("/:"));

test("the registry still has detail routes to check", () => {
  assert.ok(details.length >= 17, `only ${details.length} detail routes`);
});

for (const row of details) {
  for (const [state, status] of /** @type {const} */ ([["refused", 403], ["missing", 404]])) {
    test(`${row.walk} ${state}: one h1 and the server's error`, async () => {
      const { root, calls } = await screen(row, () => true, () => {
        throw refusal(status);
      });
      assertHeading(root);
      if (calls === 0) return; // a pane that reads nothing has no error to show
      // The seat names its own 404; every other page shows the server's words.
      const expected = state === "missing" && row.walk === "/organisation/positions/:id" ? "No such seat." : DETAIL;
      assert.ok(allText(root).includes(expected), `the error is visible: ${allText(root)}`);
      if (expected === DETAIL && !row.walk.startsWith("/studio/")) {
        assert.ok(byTag(root, "a").some((link) => link.href || link.attrs.href), "there is a way back");
      }
    });
  }

  test(`${row.walk} without any grant: one h1`, async () => {
    const { root } = await screen(row, () => false, () => {
      throw refusal(403);
    });
    assertHeading(root);
  });

  // The list grant without the detail grant: the state the "Not yet live" panel exists for.
  test(`${row.walk} without the detail grant: one h1`, async () => {
    const { root } = await screen(row, (name) => !name.endsWith(".get"), () => {
      throw refusal(403);
    });
    assertHeading(root);
  });
}

test("a project answer without a project row: one h1 and the empty state", async () => {
  for (const row of details.filter((item) => item.walk.startsWith("/projects/"))) {
    const { root } = await screen(row, () => true, () => ({}));
    assertHeading(root);
    assert.ok(allText(root).includes("This project has no readable row."));
  }
});

test("a list destination that throws still gets the shell's h1 and its error", async () => {
  const row = {
    walk: "/project-types",
    load: async () => ({
      render: async () => {
        throw refusal(403);
      },
    }),
  };
  const { root } = await screen(row, () => true, () => ({}));
  assertHeading(root);
  assert.equal(allText(byTag(root, "h1")[0]), "Project types");
  assert.equal(document.title, "Project types · Gemba Walk");
  assert.ok(allText(root).includes(DETAIL));
});
