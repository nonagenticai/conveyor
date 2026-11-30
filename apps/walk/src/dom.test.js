import test from "node:test";
import assert from "node:assert/strict";

import { rows, text, int, table } from "./dom.js";

test("rows reads the items envelope, a bare array, or nothing", () => {
  assert.deepEqual(rows({ items: [1, 2] }), [1, 2]);
  assert.deepEqual(rows([1, 2]), [1, 2]);
  assert.deepEqual(rows(undefined), []);
  assert.deepEqual(rows({ output: { items: [1] } }), []);
});

test("text keeps a non-empty string and uses the em dash otherwise", () => {
  assert.equal(text({ key: "S4" }, "key"), "S4");
  assert.equal(text({ key: "" }, "key"), "—");
  assert.equal(text({}, "key"), "—");
  assert.equal(text(null, "key"), "—");
});

test("int truncates a number and uses the em dash for anything else", () => {
  assert.equal(int({ version: 6 }, "version"), "6");
  assert.equal(int({ version: 6.9 }, "version"), "6");
  assert.equal(int({ version: "7" }, "version"), "7");
  assert.equal(int({ version: "—" }, "version"), "—");
  assert.equal(int({}, "version"), "—");
});

test("table is exported for the wings", () => {
  assert.equal(typeof table, "function");
});
