// #4416. The shell attaches a page only when its render resolves, so one seat read per benefit,
// one after another, kept the Programme heading off the screen for about a minute with 39 benefits.

import assert from "node:assert/strict";
import test from "node:test";
import { allText, makeCtx } from "./test-dom.js";
import { ProblemError } from "../api/problem.js";
import { render } from "./programme.js";

const BENEFITS = Array.from({ length: 39 }, (_, index) => ({
  id: `ben-${index}`,
  reference: `BEN-${index}`,
  observable_outcome: `Outcome ${index}`,
}));

/** @param {any} node @param {string} tag @returns {any[]} */
const byTag = (node, tag) =>
  (node.children ?? []).flatMap((child) => [...(child.tag === tag ? [child] : []), ...byTag(child, tag)]);

/** Render with 39 benefits; `refused` is the one whose seat read fails. */
async function programme(refused = "") {
  let inFlight = 0;
  let peak = 0;
  const base = makeCtx(["programmes.list", "benefits.list", "benefits.accountable_seat"], {
    invoke: async (name, input) => {
      if (name === "programmes.list") return { output: { items: [{ id: "prog-1", name: "One" }] } };
      if (name === "benefits.list") return { output: { items: BENEFITS } };
      inFlight += 1;
      peak = Math.max(peak, inFlight);
      // Later benefits answer first, so order comes from the list and not from the answers.
      const index = Number(input.id.slice(4));
      await new Promise((resolve) => setTimeout(resolve, 39 - index));
      inFlight -= 1;
      if (input.id === refused) {
        throw new ProblemError({ status: 409, title: "Vacant", code: "", detail: "no holder", requestId: "", fields: [] });
      }
      return { output: { title: `Seat ${index}`, holder_user_id: "u1", scope_kind: "programme" } };
    },
  });
  const ctx = { ...base, api: { ...base.api, request: async () => ({ items: [] }) } };
  const { element } = await render(ctx);
  const table = byTag(element, "table").find((node) => node.attrs["data-testid"] === "programme-benefits");
  const rows = byTag(byTag(table, "tbody")[0], "tr").map((row) =>
    byTag(row, "td").map((cell) => allText(cell).trim()),
  );
  return { peak, rows };
}

test("WPROG.1 the seats are read with bounded concurrency and shown in list order", async () => {
  const { peak, rows } = await programme();
  assert.ok(peak > 1 && peak <= 6, `${peak} seat reads in flight`);
  assert.deepEqual(
    rows.map((row) => [row[0], row[2]]),
    BENEFITS.map((benefit, index) => [benefit.reference, `Seat ${index} · u1 · programme`]),
  );
});

test("WPROG.2 one refused seat shows the server's words and leaves the others visible", async () => {
  const { rows } = await programme("ben-7");
  assert.equal(rows.length, 39);
  assert.match(rows[7][2], /no holder/);
  rows.forEach((row, index) => {
    if (index !== 7) assert.equal(row[2], `Seat ${index} · u1 · programme`);
  });
});
