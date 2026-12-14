// The Halt destination (#2377 U2): the tenant halt history from `events.list` and the
// `authority.halt_set` audit rows, with one control opening the action's schema sheet. A halt
// needs a reason and is destructive, so the sheet requires the approval id like every write.

import { el, rows, text } from "../dom.js";

/**
 * @param {any} ctx
 * @returns {Promise<{element: HTMLElement, title: string}>}
 */
export async function render(ctx) {
  const canReadEvents = ctx.hasAction("events.list");
  const canReadAudit = ctx.hasAction("audit.list");
  const canHalt = ctx.hasAction("authority.halt_set");

  const section = el(
    "section",
    { class: "destination" },
    el("p", { class: "eyebrow", text: "Operations" }),
    el("h1", { text: "Halt" }),
    el("p", {
      class: "lede",
      text: "One control over the tenant's halt. While halted every Automatic capability resolves to Approval, and the halt history records each reason.",
    }),
  );

  if (!canReadEvents && !canReadAudit && !canHalt) {
    section.append(
      el(
        "div",
        { class: "empty" },
        el("p", {
          text: "authority.halt_set is not in this role's manifest; the halt control appears when it is granted.",
        }),
      ),
    );
    return { element: section, title: "Halt" };
  }

  if (canHalt) {
    section.append(
      el(
        "div",
        { class: "destination-actions" },
        el("button", {
          class: "button primary",
          type: "button",
          text: "Set halt",
          onClick: () =>
            ctx.shell.openAction("authority.halt_set", {
              title: "Set tenant halt",
              initial: { halted: true, reason: "" },
            }),
        }),
      ),
    );
  }

  try {
    if (canReadEvents) {
      const tenantId = ctx.auth?.me?.active_tenant?.tenant_id ?? "";
      const eventInput = tenantId
        ? { topics: [`tenant_halt:${tenantId}`], limit: 100 }
        : { limit: 100 };
      const events = rows((await ctx.api.invoke("events.list", eventInput)).output);
      if (events.length > 0) {
        const table = el("table", { class: "table", "data-testid": "halt-history" });
        table.append(
          el(
            "thead",
            {},
            el(
              "tr",
              {},
              el("th", { text: "When" }),
              el("th", { text: "Event" }),
              el("th", { text: "Reason" }),
            ),
          ),
        );
        const tbody = el("tbody");
        for (const row of events) {
          const reason = row?.payload?.reason;
          tbody.append(
            el(
              "tr",
              {},
              el("td", { text: text(row, "created_at") }),
              el("td", { text: text(row, "type") }),
              el("td", { text: typeof reason === "string" && reason !== "" ? reason : "—" }),
            ),
          );
        }
        table.append(tbody);
        section.append(table);
      } else {
        section.append(el("p", { class: "empty", text: "The tenant has no halt history yet." }));
      }
    }

    if (canReadAudit) {
      const invocations = rows((await ctx.api.invoke("audit.list", { limit: 100 })).output).filter(
        (row) => row?.action === "authority.halt_set",
      );
      if (invocations.length > 0) {
        const table = el("table", { class: "table", "data-testid": "halt-audit" });
        table.append(
          el(
            "thead",
            {},
            el("tr", {}, el("th", { text: "When" }), el("th", { text: "Action" }), el("th", { text: "Decision" }), el("th", { text: "Actor" })),
          ),
        );
        const tbody = el("tbody");
        for (const row of invocations) {
          tbody.append(
            el(
              "tr",
              {},
              el("td", { text: text(row, "created_at") }),
              el("td", { text: text(row, "action") }),
              el("td", { text: text(row, "status") }),
              el("td", { text: text(row, "actor_id") }),
            ),
          );
        }
        table.append(tbody);
        section.append(table);
      }
    }
  } catch (error) {
    section.append(ctx.shell.problemPanel(error));
  }
  return { element: section, title: "Halt" };
}
