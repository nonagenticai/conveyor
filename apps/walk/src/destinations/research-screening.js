// The Research screening destination (R10, conveyor#3423): the screening policy, the first
// locked protocol version's blinded queue, decisions, conflicts and flow, and the screening
// actions.

import { el } from "../dom.js";
import { buttons, call, firstText, problem, rowsOf, table, text } from "./research-common.js";

/** @type {Array<[string, string]>} */
const ACTIONS = [
  ["research.screen_assign", "Assign screeners"],
  ["research.screen_decide", "Record decision"],
  ["research.screen_score", "Score priority"],
  ["research.screen_unblind", "Unblind conflict"],
  ["research.screen_adjudicate", "Adjudicate conflict"],
  ["research.screen_complete", "Complete screening"],
  ["research.screen_policy_set", "Set policy"],
  ["research.dedupe_resolve", "Resolve dedupe"],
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
    { class: "destination", "data-testid": "walk-research-screening" },
    el("p", { class: "eyebrow", text: "Research" }),
    el("h1", { text: "Research screening" }),
    el("p", {
      class: "lede",
      text: "The PRISMA screening queue, stage counts, conflicts and the screening policy — the blinded decision view, never another reviewer's content.",
    }),
    actions,
    status,
    body,
  );
  async function load() {
    status.textContent = "Loading the screening…";
    actions.replaceChildren(...buttons(ctx, ACTIONS, load));
    body.replaceChildren();
    try {
      const policy = await call(ctx, "research.screen_policy_get", {});
      const policyRow = policy?.policy ?? null;
      const protocols = await call(ctx, "research.protocol_list", { limit: 200 });
      const list = rowsOf(protocols, "protocols");
      status.textContent = "";
      body.append(
        table(
          "Screening policy",
          ["Policy", "Status", "Reversible audit"],
          [
            [
              policyRow ? text(policyRow, "id") : "—",
              policyRow ? text(policyRow, "status") : "—",
              policyRow ? text(policyRow, "reversible_audit") : "—",
            ],
          ],
          "walk-research-screening-policy",
        ),
      );
      body.append(
        table(
          "Protocols",
          ["Title", "Key", "Status"],
          list.map((row) => [text(row, "title"), text(row, "key"), text(row, "status")]),
          "walk-research-screening-protocols",
        ),
      );
      const first = list[0];
      if (first && first.id) {
        const detail = await call(ctx, "research.protocol_get", { protocol_id: first.id });
        const locked = detail?.locked_version;
        if (locked && locked.id) {
          const input = { protocol_version_id: locked.id };
          const queue = await call(ctx, "research.screen_queue", input);
          body.append(
            table(
              "Queue",
              ["Assignment", "Source", "Stage", "Round", "Reviewer", "Status", "Decision"],
              rowsOf(queue, "assignments").map((row) => [
                text(row, "assignment_id"),
                text(row, "source_id"),
                text(row, "stage"),
                text(row, "round_number"),
                text(row, "reviewer_position_id"),
                text(row, "assignment_status"),
                text(row, "decision"),
              ]),
              "walk-research-screening-queue",
            ),
          );
          const stages = await call(ctx, "research.screen_stages", input);
          body.append(
            table(
              "Screening stages",
              ["Stage", "Reviewers required", "Total", "Decided", "Pending"],
              rowsOf(stages, "stages").map((row) => [
                text(row, "stage"),
                text(row, "reviewers_required"),
                text(row, "total"),
                text(row, "decided"),
                text(row, "pending"),
              ]),
              "walk-research-screening-stages",
            ),
          );
          const reliability = await call(ctx, "research.reliability_compute", input);
          body.append(
            table(
              "Inter-rater reliability",
              [
                "Kind",
                "Items",
                "Raters",
                "Agreement",
                "Cohen kappa",
                "Fleiss kappa",
                "ICC(1,1)",
              ],
              [
                [
                  text(reliability, "kind"),
                  text(reliability, "items"),
                  text(reliability, "raters"),
                  text(reliability, "agreement_rate"),
                  text(reliability, "cohen_kappa"),
                  text(reliability, "fleiss_kappa"),
                  text(reliability, "icc_1_1"),
                ],
              ],
              "walk-research-screening-reliability",
            ),
          );
          const decisions = await call(ctx, "research.screen_decisions", input);
          body.append(
            table(
              "Decisions (blinded)",
              ["Source", "Stage", "Round", "Blinded", "Decision", "Reason"],
              rowsOf(decisions, "decisions").map((row) => [
                text(row, "source_id"),
                text(row, "stage"),
                text(row, "round_number"),
                text(row, "blinded"),
                firstText(row, ["decision"]),
                firstText(row, ["reason_code"]),
              ]),
              "walk-research-screening-decisions",
            ),
          );
          const conflicts = await call(ctx, "research.screen_conflicts", input);
          body.append(
            table(
              "Conflicts",
              ["Conflict", "Source", "Stage", "Status", "Blinded"],
              rowsOf(conflicts, "conflicts").map((row) => [
                text(row, "id"),
                text(row, "source_id"),
                text(row, "stage"),
                text(row, "status"),
                text(row, "blinded"),
              ]),
              "walk-research-screening-conflicts",
            ),
          );
          const flow = await call(ctx, "research.flow", input);
          body.append(
            table(
              "Flow",
              ["Completed", "Content hash"],
              [[text(flow, "completed"), text(flow, "content_hash")]],
              "walk-research-screening-flow",
            ),
          );
          const counts = flow?.counts ?? {};
          body.append(
            table(
              "PRISMA identification",
              [
                "Records identified (search)",
                "Records identified (other)",
                "Search runs",
                "Search hits",
              ],
              [
                [
                  text(counts, "records_identified_search"),
                  text(counts, "records_identified_other"),
                  text(counts, "search_runs"),
                  text(counts, "search_hits"),
                ],
              ],
              "walk-research-screening-identification",
            ),
          );
        }
      }
    } catch (error) {
      status.textContent = "";
      body.append(problem(error));
    }
  }
  if (!ctx.hasAction("research.screen_policy_get")) {
    section.append(
      el(
        "div",
        { class: "empty" },
        el("p", { text: "research.screen_policy_get is not in this role's manifest." }),
      ),
    );
    return { element: section, title: "Research screening" };
  }
  await load();
  return { element: section, title: "Research screening" };
}
