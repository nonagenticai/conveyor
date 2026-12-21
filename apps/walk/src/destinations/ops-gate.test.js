// The one ops gate: two refusals, one honest panel (#981, #958). The DOM is stubbed because the
// walk runs in the browser and this unit test runs under `node --test`.
import { test } from "node:test";
import assert from "node:assert/strict";

globalThis.document = {
  createElement(tag) {
    return {
      tag,
      className: "",
      textContent: "",
      dataset: {},
      attrs: {},
      children: [],
      setAttribute(name, value) {
        this.attrs[name] = value;
      },
      append(child) {
        this.children.push(child);
      },
      addEventListener() {},
    };
  },
  createTextNode(text) {
    return { text };
  },
};

const { opsGate, unavailableProblem } = await import("./ops-gate.js");

test("a missing cluster credential is a gate", () => {
  const problem = { code: "action-service-unconfigured", detail: "no credential" };
  assert.deepEqual(unavailableProblem({ problem }), problem);
});

test("the broker-only refusal is a gate by code or by type", () => {
  assert.ok(unavailableProblem({ problem: { code: "internal_action" } }));
  assert.ok(unavailableProblem({ problem: { type: "internal_action" } }));
});

test("any other refusal is not a gate", () => {
  assert.equal(unavailableProblem({ problem: { code: "card-not-found" } }), null);
  assert.equal(unavailableProblem(undefined), null);
  assert.equal(unavailableProblem({}), null);
});

test("the gate names the broker for the internal_action refusal", () => {
  const gate = opsGate("Platform", { code: "internal_action", detail: "ops.k8s_pods is broker-only" });
  assert.equal(gate.attrs["data-testid"], "ops-gate");
  assert.equal(gate.className, "empty");
  assert.match(gate.children[0].textContent, /through the broker/);
  assert.match(gate.children[1].textContent, /broker-only/);
});

test("the gate names the credential for the unconfigured refusal", () => {
  const gate = opsGate("Operations", { code: "action-service-unconfigured" });
  assert.match(gate.children[0].textContent, /cluster read credential/);
});
