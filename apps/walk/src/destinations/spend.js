// The Spend destination (#2377 U2): each programme's budget guardrail from `programmes.list`
// and `value_stream_budgets.list`. The console's Spend screen joins the billing roll-up; this
// destination proves the budget reads and never invents a zero when a read is absent.

import { el, rows, text } from "../dom.js";

/** @param {any} programme @returns {string} */
function budget(programme) {
  const config = programme?.shared_config?.values ?? programme?.shared_config ?? {};
  for (const key of ["budget_usd", "budget", "cost_budget_usd", "spend_budget_usd", "monthly_budget_usd"]) {
    const value = config?.[key];
    if (typeof value === "number") return `$${value.toFixed(2)}`;
    if (typeof value === "string" && value.trim() !== "") return `$${value.trim()}`;
  }
  return "—";
}

/**
 * @param {any} ctx
 * @returns {Promise<{element: HTMLElement, title: string}>}
 */
export async function render(ctx) {
  const section = el(
    "section",
    { class: "destination" },
    el("p", { class: "eyebrow", text: "Measure & improve" }),
    el("h1", { text: "Spend" }),
    el("p", {
      class: "lede",
      text: "Each programme's budget guardrail beside the value-stream budgets. The console's Spend screen joins the billing roll-up over the same rows.",
    }),
  );

  const canReadProgrammes = ctx.hasAction("programmes.list");
  const canReadBudgets = ctx.hasAction("value_stream_budgets.list");
  if (!canReadProgrammes && !canReadBudgets) {
    section.append(
      el(
        "div",
        { class: "empty" },
        el("p", {
          text: "programmes.list is not in this role's manifest; the budgets appear when the programme read is granted.",
        }),
      ),
    );
    return { element: section, title: "Spend" };
  }

  try {
    let programmes = [];
    if (canReadProgrammes) {
      programmes = rows((await ctx.api.invoke("programmes.list", { limit: 200 })).output);
    }
    let budgets = [];
    if (canReadBudgets) {
      budgets = rows((await ctx.api.invoke("value_stream_budgets.list", {})).output);
    }

    if (programmes.length > 0) {
      const table = el("table", { class: "table", "data-testid": "spend-programmes" });
      table.append(
        el(
          "thead",
          {},
          el("tr", {}, el("th", { text: "Programme" }), el("th", { text: "Status" }), el("th", { text: "Budget" })),
        ),
      );
      const tbody = el("tbody");
      for (const programme of programmes) {
        tbody.append(
          el(
            "tr",
            {},
            el("td", { text: text(programme, "name") }),
            el("td", { text: text(programme, "status") }),
            el("td", { text: budget(programme) }),
          ),
        );
      }
      table.append(tbody);
      section.append(table);
    }

    if (budgets.length > 0) {
      const table = el("table", { class: "table", "data-testid": "spend-budgets" });
      table.append(
        el(
          "thead",
          {},
          el(
            "tr",
            {},
            el("th", { text: "Value stream" }),
            el("th", { text: "Amount" }),
            el("th", { text: "Period" }),
          ),
        ),
      );
      const tbody = el("tbody");
      for (const row of budgets) {
        const cents = typeof row?.amount_cents === "number" ? row.amount_cents : null;
        tbody.append(
          el(
            "tr",
            {},
            el("td", { text: text(row, "value_stream_id") }),
            el("td", { text: cents === null ? "—" : `$${(cents / 100).toFixed(2)}` }),
            el("td", { text: text(row, "period") }),
          ),
        );
      }
      table.append(tbody);
      section.append(table);
    }

    if (programmes.length === 0 && budgets.length === 0) {
      section.append(el("p", { class: "empty", text: "No programme or value-stream budget is recorded yet." }));
    }
  } catch (error) {
    section.append(ctx.shell.problemPanel(error));
  }
  return { element: section, title: "Spend" };
}
