// The Research corpus destination (R10, conveyor#3423): the first protocol's locked version,
// its dedupe clusters and the source/corpus/extraction actions.

import { el } from "../dom.js";
import { buttons, call, problem, rowsOf, table, text } from "./research-common.js";

/** @type {Array<[string, string]>} */
const ACTIONS = [
  ["research.source_register", "Register source"],
  ["research.source_resolve", "Resolve identifier"],
  ["research.source_get", "Source detail"],
  ["research.source_capture", "Capture source"],
  ["research.repo_capture", "Capture repository"],
  ["research.guideline_register", "Register guideline"],
  ["research.guideline_get", "Guideline registry"],
  ["research.corpus_create", "New corpus"],
  ["research.corpus_get", "Corpus detail"],
  ["research.corpus_add", "Add to corpus"],
  ["research.corpus_seal", "Seal corpus"],
  ["research.search_strategy", "Search strategy"],
  ["research.search_run", "Run search strategy"],
  ["research.search_run_get", "Search run detail"],
  ["research.search_runs", "Search runs"],
  ["research.citation_verify", "Verify citation"],
  ["research.extract_propose", "Extract proposal"],
  ["research.appraise_draft", "Appraise draft"],
  ["research.dedupe_cluster", "Dedupe cluster"],
  ["research.dedupe_run", "Record dedupe run"],
  ["research.web_capture", "Web capture"],
  ["research.papers_search", "Papers search"],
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
    { class: "destination", "data-testid": "walk-research-corpus" },
    el("p", { class: "eyebrow", text: "Research" }),
    el("h1", { text: "Research corpus" }),
    el("p", {
      class: "lede",
      text: "Sources captured into the corpus, the sealed corpus versions and the dedupe clusters that propose survivorship.",
    }),
    actions,
    status,
    body,
  );
  async function load() {
    status.textContent = "Loading the corpus…";
    actions.replaceChildren(...buttons(ctx, ACTIONS, load));
    body.replaceChildren();
    try {
      const protocols = await call(ctx, "research.protocol_list", { limit: 200 });
      const list = rowsOf(protocols, "protocols");
      status.textContent = "";
      body.append(
        table(
          "Protocols",
          ["Title", "Key", "Status"],
          list.map((row) => [text(row, "title"), text(row, "key"), text(row, "status")]),
          "walk-research-corpus-protocols",
        ),
      );
      const first = list[0];
      if (first && first.id) {
        const detail = await call(ctx, "research.protocol_get", { protocol_id: first.id });
        const locked = detail?.locked_version;
        body.append(
          table(
            "Protocol",
            ["Protocol", "Locked version", "Status"],
            [
              [
                text(detail?.protocol ?? {}, "title"),
                text(locked ?? {}, "version_no"),
                text(locked ?? {}, "status"),
              ],
            ],
            "walk-research-corpus-protocol",
          ),
        );
        if (locked && locked.id) {
          const clusters = await call(ctx, "research.dedupe_list", { protocol_version_id: locked.id });
          body.append(
            table(
              "Dedupe clusters",
              ["Cluster", "Created"],
              rowsOf(clusters, "clusters").map((row) => [
                text(row, "cluster_key"),
                text(row, "created_at"),
              ]),
              "walk-research-corpus-clusters",
            ),
          );
          const runs = await call(ctx, "research.dedupe_runs", { protocol_version_id: locked.id });
          body.append(
            table(
              "Dedupe runs",
              ["Run", "Config hash", "Candidates", "Clusters", "Created"],
              rowsOf(runs, "items").map((row) => [
                text(row, "id"),
                text(row, "config_hash"),
                text(row, "candidate_count"),
                text(row, "cluster_count"),
                text(row, "created_at"),
              ]),
              "walk-research-corpus-dedupe-runs",
            ),
          );
        }
      }
    } catch (error) {
      status.textContent = "";
      body.append(problem(error));
    }
  }
  if (!ctx.hasAction("research.protocol_list")) {
    section.append(
      el(
        "div",
        { class: "empty" },
        el("p", { text: "research.protocol_list is not in this role's manifest." }),
      ),
    );
    return { element: section, title: "Research corpus" };
  }
  await load();
  return { element: section, title: "Research corpus" };
}
