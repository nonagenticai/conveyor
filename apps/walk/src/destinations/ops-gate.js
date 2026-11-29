// One honest gate for the ops family (issue 981). Every ops read refuses with the same
// `action-service-unconfigured` when the origin has no cluster credential — the serve container
// deliberately carries none — so N per-read problem panels report one missing capability N times.
// ADR 0021 decision 3: a capability the server does not expose is an honest gate.

import { el } from "../dom.js";

/**
 * The problem when a read refused because the ops family is unconfigured; null otherwise.
 * @param {any} error
 * @returns {{code?: string, detail?: string}|null}
 */
export function unconfiguredProblem(error) {
  const problem = error?.problem;
  if (!problem || problem.code !== "action-service-unconfigured") return null;
  return problem;
}

/**
 * The one gate a destination shows instead of its per-read problem panels.
 * @param {string} screen
 * @param {{detail?: string}} problem
 * @returns {HTMLElement}
 */
export function opsGate(screen, problem) {
  const detail = typeof problem?.detail === "string" && problem.detail !== "" ? problem.detail : "";
  return el(
    "section",
    { class: "empty", "data-testid": "ops-gate" },
    el("h2", { text: `${screen} needs the cluster read credential` }),
    el("p", {
      class: "field-hint",
      text: `The ops reads run with the conveyor-worker deployment's identity, and this origin serves them without one.${detail === "" ? "" : ` ${detail}`}`,
    }),
  );
}
