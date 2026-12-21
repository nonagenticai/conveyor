// One seat (T20 U5, #1182): its chain, its delegations with their expiry, and the escalation
// each decision class resolves to. A chart node is a URL to this page.

import { problemText as problemLine } from "../api/problem.js";
import { el } from "../dom.js";

/** @param {any} value @returns {any[]} */
function rows(value) {
  if (Array.isArray(value?.items)) return value.items;
  return Array.isArray(value) ? value : [];
}

/** @param {any} row @param {string} key */
function text(row, key) {
  const value = row?.[key];
  return typeof value === "string" && value !== "" ? value : "—";
}

/** @param {any} error */
function problemText(error) {
  return error?.problem ? problemLine(error.problem) : String(error?.message ?? error);
}

/**
 * @param {any} ctx
 * @returns {Promise<{element: HTMLElement, title: string}>}
 */
export async function render(ctx) {
  const id = ctx.params?.id;
  const body = el("div", { class: "destination" });
  const section = el(
    "section",
    { class: "destination", "data-view-preset": `seat:${id ?? "unknown"}` },
    el("p", { class: "eyebrow", text: "Organisation" }),
    el("h1", { text: "Seat" }),
    el("p", { class: "field-hint", text: id ?? "—" }),
    body,
  );

  if (!ctx.hasAction("positions.get")) {
    body.append(
      el(
        "section",
        { class: "panel" },
        el("h2", { text: "Not yet live" }),
        el("p", {
          class: "field-hint",
          text: "The seat read is not in this principal's manifest.",
        }),
      ),
    );
    return { element: section, title: "Seat" };
  }
  if (!id) {
    body.append(el("div", { class: "empty" }, el("p", { text: "No such seat." })));
    return { element: section, title: "Seat" };
  }

  let detail;
  try {
    detail = (await ctx.api.invoke("positions.get", { id })).output;
  } catch (error) {
    if (error?.problem?.status === 404) {
      body.append(el("div", { class: "empty" }, el("p", { text: "No such seat." })));
      return { element: section, title: "Seat" };
    }
    throw error;
  }

  const authorities = ctx.hasAction("authority.list")
    ? rows((await ctx.api.invoke("authority.list", { position_id: id })).output)
    : [];
  const classes = [
    ...new Set(
      authorities
        .map((row) => text(row, "decision_class"))
        .filter((letter) => letter !== "—"),
    ),
  ];
  if (classes.length === 0) classes.push("approve");
  const escalations = [];
  if (ctx.hasAction("positions.escalate_for")) {
    for (const decisionClass of classes) {
      try {
        const resolved = (
          await ctx.api.invoke("positions.escalate_for", {
            position_id: id,
            decision_class: decisionClass,
          })
        ).output;
        escalations.push({ decisionClass, resolved });
      } catch (error) {
        escalations.push({ decisionClass, refused: problemText(error) });
      }
    }
  }

  const vacant = detail?.holder_user_id == null && detail?.binding_id == null;
  body.replaceChildren();
  body.append(
    el(
      "section",
      { class: "panel" },
      el("h2", { text: text(detail, "title") }),
      el("p", {
        class: "field-hint",
        text: `${text(detail, "status")} · ${text(detail, "chain")} · ${text(detail, "scope_kind")}`,
      }),
    ),
  );
  if (vacant) {
    body.append(
      el("p", {
        class: "problem",
        text: "This seat is vacant: it keeps its authority and loses its vote.",
      }),
    );
  }

  const ancestors = detail?.ancestors ?? [];
  body.append(el("h2", { text: "Chain" }));
  if (ancestors.length === 0) {
    body.append(el("p", { class: "field-hint", text: "This seat is a chain root." }));
  } else {
    body.append(
      el(
        "ol",
        {},
        ...ancestors.map((ancestor) =>
          el(
            "li",
            {},
            el("a", {
              href: `/organisation/positions/${text(ancestor, "position_id")}`,
              text: text(ancestor, "position_id"),
            }),
            el("span", { class: "field-hint", text: `ancestor ${text(ancestor, "depth")}` }),
          ),
        ),
      ),
    );
  }

  const delegations = detail?.delegations ?? [];
  body.append(el("h2", { text: "Delegations" }));
  if (delegations.length === 0) {
    body.append(el("p", { class: "field-hint", text: "No delegation on this seat." }));
  } else {
    body.append(
      el(
        "table",
        { class: "table", "data-testid": "seat-delegations" },
        el(
          "thead",
          {},
          el(
            "tr",
            {},
            el("th", { text: "Class" }),
            el("th", { text: "To" }),
            el("th", { text: "Starts" }),
            el("th", { text: "Ends" }),
            el("th", { text: "Revoked" }),
          ),
        ),
        el(
          "tbody",
          {},
          ...delegations.map((row) =>
            el(
              "tr",
              {},
              el("td", { text: text(row, "authority_class") }),
              el("td", { text: text(row, "to_user_id") }),
              el("td", { text: text(row, "starts_at") }),
              el("td", { text: text(row, "ends_at") }),
              el("td", { text: row?.revoked_at == null ? "—" : "yes" }),
            ),
          ),
        ),
      ),
    );
  }

  body.append(el("h2", { text: "Escalation per class" }));
  if (escalations.length === 0) {
    body.append(el("p", { class: "field-hint", text: "No decision class to resolve." }));
  } else {
    body.append(
      el(
        "table",
        { class: "table", "data-testid": "seat-escalations" },
        el(
          "thead",
          {},
          el("tr", {}, el("th", { text: "Class" }), el("th", { text: "Resolves to" })),
        ),
        el(
          "tbody",
          {},
          ...escalations.map((entry) =>
            el(
              "tr",
              {},
              el("td", { text: entry.decisionClass }),
              el(
                "td",
                entry.refused
                  ? { class: "problem", text: entry.refused }
                  : {},
                ...(entry.refused
                  ? []
                  : [
                      el("a", {
                        href: `/organisation/positions/${text(entry.resolved, "ancestor_id")}`,
                        text: text(entry.resolved, "ancestor_id"),
                      }),
                      el("span", {
                        class: "field-hint",
                        text: `depth ${text(entry.resolved, "depth")}`,
                      }),
                    ]),
              ),
            ),
          ),
        ),
      ),
    );
  }

  body.append(el("h2", { text: "Authority rows" }));
  if (authorities.length === 0) {
    body.append(el("p", { class: "field-hint", text: "No authority rows on this seat." }));
  } else {
    body.append(
      el(
        "table",
        { class: "table", "data-testid": "seat-authority" },
        el(
          "thead",
          {},
          el(
            "tr",
            {},
            el("th", { text: "Action" }),
            el("th", { text: "Class" }),
            el("th", { text: "Allowed" }),
            el("th", { text: "Ceiling" }),
          ),
        ),
        el(
          "tbody",
          {},
          ...authorities.map((row) =>
            el(
              "tr",
              {},
              el("td", { text: text(row, "action") }),
              el("td", { text: text(row, "decision_class") }),
              el("td", { text: row?.allowed === true ? "yes" : "no" }),
              el("td", { text: text(row, "max_effect") }),
            ),
          ),
        ),
      ),
    );
  }

  return { element: section, title: "Seat" };
}
