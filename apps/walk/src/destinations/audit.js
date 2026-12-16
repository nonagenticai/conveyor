// The Audit destination (#2377 U2): the action-invocation ledger as `audit.list` carries it.
// One row per call with actor, action, decision and when; the console adds the resolved
// capability mode and effect.

import { el, rows, text } from "../dom.js";

/**
 * @param {any} ctx
 * @returns {Promise<{element: HTMLElement, title: string}>}
 */
export async function render(ctx) {
  const section = el(
    "section",
    { class: "destination" },
    el("p", { class: "eyebrow", text: "Govern & design" }),
    el("h1", { text: "Audit" }),
    el("p", {
      class: "lede",
      text: "The tenant's action-invocation ledger: who acted, which action, the decision and when.",
    }),
  );

  if (!ctx.hasAction("audit.list")) {
    section.append(
      el(
        "div",
        { class: "empty" },
        el("p", {
          text: "audit.list is not in this role's manifest; the ledger appears when the audit read is granted.",
        }),
      ),
    );
    return { element: section, title: "Audit" };
  }

  try {
    const items = rows((await ctx.api.invoke("audit.list", { limit: 100 })).output);
    if (items.length === 0) {
      section.append(el("p", { class: "empty", text: "No action invocation is recorded for this tenant yet." }));
      return { element: section, title: "Audit" };
    }
    const table = el("table", { class: "table", "data-testid": "audit-rows" });
    table.append(
      el(
        "thead",
        {},
        el(
          "tr",
          {},
          el("th", { text: "When" }),
          el("th", { text: "Actor" }),
          el("th", { text: "Action" }),
          el("th", { text: "Decision" }),
        ),
      ),
    );
    const tbody = el("tbody");
    for (const row of items) {
      tbody.append(
        el(
          "tr",
          {},
          el("td", { text: text(row, "created_at") }),
          el("td", { text: text(row, "actor_id") }),
          el("td", { text: text(row, "action") }),
          el("td", { text: text(row, "status") }),
        ),
      );
    }
    table.append(tbody);
    section.append(table);
  } catch (error) {
    section.append(ctx.shell.problemPanel(error));
  }
  return { element: section, title: "Audit" };
}
