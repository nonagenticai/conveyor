// #4416. The shell attaches a page only when its render resolves, so one dial read after another
// kept the Modes heading off the screen for more than 20 s on a tenant with twenty capabilities.

import assert from "node:assert/strict";
import test from "node:test";
import { allText, makeCtx } from "./test-dom.js";
import { ProblemError } from "../api/problem.js";
import { render } from "./modes.js";

const CAPABILITIES = Array.from({ length: 20 }, (_, index) => ({
  id: `cap-${index}`,
  code: `code-${index}`,
  label: `Capability ${index}`,
}));

/** @param {any} node @param {string} tag @returns {any[]} */
const byTag = (node, tag) =>
  (node.children ?? []).flatMap((child) => [...(child.tag === tag ? [child] : []), ...byTag(child, tag)]);

/** Render with twenty capabilities; `refused` is the one whose dial read fails. */
async function modes(refused = "") {
  let inFlight = 0;
  let peak = 0;
  const ctx = makeCtx(["capability_domains.list", "capabilities.list", "authority.autonomy"], {
    invoke: async (name, input) => {
      if (name === "capability_domains.list") return { output: { items: [] } };
      if (name === "capabilities.list") return { output: { items: CAPABILITIES } };
      inFlight += 1;
      peak = Math.max(peak, inFlight);
      // Later capabilities answer first, so order comes from the list and not from the answers.
      const index = Number(input.capability_id.slice(4));
      await new Promise((resolve) => setTimeout(resolve, 20 - index));
      inFlight -= 1;
      if (input.capability_id === refused) {
        throw new ProblemError({ status: 403, title: "Refused", code: "", detail: "no", requestId: "", fields: [] });
      }
      return { output: { mode: `mode-${index}`, ceiling: "assist", decided_by: "grant" } };
    },
  });
  const { element } = await render(ctx);
  const rows = byTag(byTag(element, "tbody")[0], "tr").map((row) =>
    byTag(row, "td").map((cell) => allText(cell).trim()),
  );
  return { peak, rows };
}

test("WMODES.1 twenty dials are read with bounded concurrency and shown in list order", async () => {
  const { peak, rows } = await modes();
  assert.ok(peak > 1 && peak <= 6, `${peak} dial reads in flight`);
  assert.deepEqual(
    rows.map((row) => [row[0], row[2]]),
    CAPABILITIES.map((capability, index) => [capability.code, `mode-${index}`]),
  );
});

test("WMODES.2 one refused dial leaves the others visible", async () => {
  const { rows } = await modes("cap-7");
  assert.equal(rows.length, 20);
  rows.forEach((row, index) => assert.equal(row[2], index === 7 ? "—" : `mode-${index}`));
});
