// One honest gate for the ops family (issue 981; #958). Two refusals are the same missing
// capability in different clothes: the origin has no cluster credential
// (`action-service-unconfigured`), or the cluster verbs are broker-dispatched toolkit operations
// and this client holds no run binding (`internal_action`). N per-read problem panels would report
// one missing capability N times; a destination shows this one gate instead.
// ADR 0021 decision 3: a capability the server does not expose is an honest gate.

import { el } from "../dom.js";

/** The problem codes the one ops gate speaks for. */
const UNAVAILABLE = new Set(["action-service-unconfigured", "internal_action"]);

/**
 * The problem when a read refused because the ops family is unavailable to this caller; null
 * otherwise. `internal_action` is the #958 refusal: the cluster verbs are dispatched by the
 * broker under a run's binding, so a direct read is not a call this client can make.
 * @param {any} error
 * @returns {{code?: string, type?: string, detail?: string}|null}
 */
export function unavailableProblem(error) {
  const problem = error?.problem;
  if (!problem) return null;
  const code = problem.code ?? problem.type;
  return UNAVAILABLE.has(code) ? problem : null;
}

/**
 * The one gate a destination shows instead of its per-read problem panels.
 * @param {string} screen
 * @param {{code?: string, type?: string, detail?: string}} problem
 * @returns {HTMLElement}
 */
export function opsGate(screen, problem) {
  const detail = typeof problem?.detail === "string" && problem.detail !== "" ? problem.detail : "";
  const brokerOnly = (problem?.code ?? problem?.type) === "internal_action";
  const heading = brokerOnly
    ? `${screen} is read through the broker`
    : `${screen} needs the cluster read credential`;
  const hint = brokerOnly
    ? `The cluster verbs are the ops toolkit's operations, dispatched by the broker under a run's binding; this client holds no binding, so the read is not a call it can make.${detail === "" ? "" : ` ${detail}`}`
    : `The ops reads run with the conveyor-worker deployment's identity, and this origin serves them without one.${detail === "" ? "" : ` ${detail}`}`;
  return el(
    "section",
    { class: "empty", "data-testid": "ops-gate" },
    el("h2", { text: heading }),
    el("p", { class: "field-hint", text: hint }),
  );
}
