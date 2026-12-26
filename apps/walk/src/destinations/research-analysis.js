// The Research analysis destination (R10, conveyor#3423): the analysis runs, the first run's
// reproducibility manifest and snapshot verification, and the analysis actions.

import { el } from "../dom.js";
import { buttons, call, problem, rowsOf, table, text } from "./research-common.js";

/** @type {Array<[string, string]>} */
const ACTIONS = [
  ["research.analysis_spec", "New analysis spec"],
  ["research.analysis_run", "Run analysis"],
];

/**
 * @param {any} ctx
 * @returns {Promise<{element: HTMLElement, title: string}>}
 */
export async function render(ctx) {
  const actions = el("div", { class: "destination-actions" });
  const status = el("p", { class: "loading", role: "status" });
  const body = el("div", { class: "destination-body" });
  const section = el(
    "section",
    { class: "destination", "data-testid": "walk-research-analysis" },
    el("p", { class: "eyebrow", text: "Research" }),
    el("h1", { text: "Research analysis" }),
    el("p", {
      class: "lede",
      text: "Content-addressed analysis specs and their runs, the reproducibility manifest and the snapshot verification.",
    }),
    actions,
    status,
    body,
  );
  async function load() {
    status.textContent = "Loading the analysis runs…";
    actions.replaceChildren(...buttons(ctx, ACTIONS, load));
    body.replaceChildren();
    try {
      const output = await call(ctx, "research.analysis_get", { limit: 20 });
      status.textContent = "";
      const runs = rowsOf(output, "runs");
      body.append(
        table(
          "Analysis runs",
          ["Run", "Spec", "Engine", "Version", "Result hash"],
          runs.map((row) => [
            text(row, "run_id"),
            text(row, "spec_id"),
            text(row, "engine"),
            text(row, "engine_version"),
            text(row, "result_hash"),
          ]),
          "walk-research-analysis-runs",
        ),
      );
      const first = runs[0];
      if (first && first.run_id) {
        const manifest = await call(ctx, "research.manifest_build", { run_id: first.run_id });
        body.append(
          table(
            "Reproducibility manifest",
            ["Run", "Manifest hash"],
            [[text(first, "run_id"), text(manifest, "manifest_hash")]],
            "walk-research-analysis-manifest",
          ),
        );
        const verify = await call(ctx, "research.snapshot_verify", { run_id: first.run_id });
        body.append(
          table(
            "Snapshot verification",
            ["Run", "Intact"],
            [[text(first, "run_id"), text(verify, "intact")]],
            "walk-research-analysis-verify",
          ),
        );
      }
    } catch (error) {
      status.textContent = "";
      body.append(problem(error));
    }
  }
  if (!ctx.hasAction("research.analysis_get")) {
    section.append(
      el(
        "div",
        { class: "empty" },
        el("p", { text: "research.analysis_get is not in this role's manifest." }),
      ),
    );
    return { element: section, title: "Research analysis" };
  }
  await load();
  return { element: section, title: "Research analysis" };
}
