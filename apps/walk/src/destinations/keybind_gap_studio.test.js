// Dedicated gap-unit test for closed issue #2064 (conveyor#3413): the walk Studio's overview
// lists every pane the console's PANES table offers and opens the captions pane.
//
// It executes the real destination module (`render`) under the stubbed DOM, against the
// console's PANES table read from `apps/web/src/screens/studio/shell.rs` — offline, no
// Playwright, no browser.
//
// @verify=PRB.3.1

import test from "node:test";
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { dirname, resolve } from "node:path";
import { fileURLToPath } from "node:url";

import { allText, makeCtx } from "./test-dom.js";
import { paneSlugsFrom } from "../panes.js";
import { render } from "./studio.js";

const HERE = dirname(fileURLToPath(import.meta.url));
const CONSOLE_SHELL = resolve(HERE, "../../../web/src/screens/studio/shell.rs");

function tabs(node, out = []) {
  if (!node || typeof node !== "object") return out;
  const testid =
    typeof node.getAttribute === "function"
      ? node.getAttribute("data-testid")
      : node.attrs?.["data-testid"];
  if (typeof testid === "string" && testid.startsWith("studio-tab-")) {
    out.push(testid.slice("studio-tab-".length));
  }
  for (const child of node.children ?? []) tabs(child, out);
  return out;
}

test("the overview lists every pane the console offers and the captions pane opens", async () => {
  const consolePanes = paneSlugsFrom(readFileSync(CONSOLE_SHELL, "utf8"));
  assert.ok(
    consolePanes.length >= 9,
    `the console offers at least nine panes: ${consolePanes.join(", ")}`,
  );

  // Given a manifest granting media.captions, music.list and review.inbox.
  const ctx = makeCtx(["media.captions", "music.list", "review.inbox"]);
  const { element, title } = await render(ctx);
  assert.equal(title, "Content studio");

  // Then the overview lists exactly the panes the console offers, and an ungranted pane is
  // marked unavailable in the same table.
  assert.deepEqual(
    tabs(element),
    consolePanes,
    "the walk Studio overview lists the console's panes in its own order",
  );
  const overview = allText(element);
  assert.match(overview, /produce\.speech/);
  assert.match(overview, /media\.captions/);
  assert.match(overview, /Decks \(unavailable\)/);

  // And /studio/captions opens the captions pane.
  const captionCtx = { ...ctx, params: { tool: "captions" } };
  const detail = await render(captionCtx);
  assert.equal(detail.title, "Captions");
  const detailText = allText(detail.element);
  assert.match(detailText, /Captions/);
  assert.match(detailText, /media\.captions/);
});
