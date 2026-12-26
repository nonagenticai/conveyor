// The Research outputs destination (R10, conveyor#3423): the outputs register, the import
// batches, the first batch's quarantine records, and the output/import/export and evidence-tool
// actions.

import { el } from "../dom.js";
import { buttons, call, firstText, problem, rowsOf, table, text } from "./research-common.js";

/** @type {Array<[string, string]>} */
const ACTIONS = [
  ["research.output_prepare", "Prepare output"],
  ["research.output_compile", "Compile output"],
  ["research.output_publish", "Publish output"],
  ["research.output_signoff", "Sign off output"],
  ["research.output_export", "Seal export"],
  ["research.import_create", "Import batch"],
  ["research.export_verify", "Verify export"],
  ["research.media_search", "Media search"],
  ["research.media_transcript", "Media transcript"],
  ["research.repo_read", "Repo read"],
  ["research.repo_snapshot", "Repo snapshot"],
  ["research.artifact_lookup", "Artifact lookup"],
  ["research.book_query", "Book query"],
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
    { class: "destination", "data-testid": "walk-research-outputs" },
    el("p", { class: "eyebrow", text: "Research" }),
    el("h1", { text: "Research outputs" }),
    el("p", {
      class: "lede",
      text: "Prepared, compiled and published research outputs, bulk import batches with quarantine, and sealed export bundles.",
    }),
    actions,
    status,
    body,
  );
  async function load() {
    status.textContent = "Loading the outputs…";
    actions.replaceChildren(...buttons(ctx, ACTIONS, load));
    body.replaceChildren();
    try {
      const outputs = await call(ctx, "research.output_get", { limit: 20 });
      const imports = await call(ctx, "research.import_get", { limit: 20 });
      status.textContent = "";
      body.append(
        table(
          "Outputs",
          ["Output", "Template", "Status", "Snapshot hash"],
          rowsOf(outputs, "outputs").map((row) => [
            text(row, "output_id"),
            text(row, "template_name"),
            text(row, "status"),
            text(row, "snapshot_hash"),
          ]),
          "walk-research-outputs-table",
        ),
      );
      const batches = rowsOf(imports, "batches");
      body.append(
        table(
          "Import batches",
          ["Batch", "Source system", "Records", "Imported", "Quarantined"],
          batches.map((row) => [
            text(row, "id"),
            text(row, "source_system"),
            text(row, "record_count"),
            text(row, "imported_count"),
            text(row, "quarantined_count"),
          ]),
          "walk-research-outputs-imports",
        ),
      );
      const first = batches[0];
      if (first && first.id) {
        const quarantine = await call(ctx, "research.quarantine_list", { batch_id: first.id });
        body.append(
          table(
            "Quarantine",
            ["Record", "Status", "Reason", "Hash"],
            rowsOf(quarantine, "records").map((row) => [
              text(row, "id"),
              text(row, "status"),
              firstText(row, ["quarantine_reason"]),
              text(row, "record_hash"),
            ]),
            "walk-research-outputs-quarantine",
          ),
        );
      }
    } catch (error) {
      status.textContent = "";
      body.append(problem(error));
    }
  }
  if (!ctx.hasAction("research.output_get")) {
    section.append(
      el(
        "div",
        { class: "empty" },
        el("p", { text: "research.output_get is not in this role's manifest." }),
      ),
    );
    return { element: section, title: "Research outputs" };
  }
  await load();
  return { element: section, title: "Research outputs" };
}
