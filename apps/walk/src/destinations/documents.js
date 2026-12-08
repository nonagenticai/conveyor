// The Documents destination (conveyor#1702): the tenant's documents and outputs — the list
// with its honest states. Reads `documents.list`; a missing action is the plan gate naming it,
// never an empty tenant. The full surface (compose, body, revisions, publish window) is the
// console's; the walk proves the destination and its read.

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

/** @param {any} row @param {string} key */
function yesno(row, key) {
  return row?.[key] === true ? "yes" : "no";
}

/**
 * @param {any} ctx
 * @returns {Promise<{element: HTMLElement, title: string}>}
 */
export async function render(ctx) {
  const body = el("div", { class: "destination" });
  const section = el(
    "section",
    { class: "destination" },
    el("p", { class: "eyebrow", text: "Govern & design" }),
    el("h1", { text: "Documents" }),
    el("p", {
      class: "lede",
      text: "The tenant's documents and outputs: the list, the body, the revision history and the publish window.",
    }),
    body,
  );

  if (!ctx.hasAction("documents.list")) {
    body.append(
      el(
        "div",
        { class: "empty" },
        el("p", {
          text: "documents.list is not in this role's manifest, so the documents are unavailable to your role.",
        }),
      ),
    );
    return { element: section, title: "Documents" };
  }

  let items = [];
  try {
    const result = await ctx.api.invoke("documents.list", { limit: 50 });
    items = rows(result.output);
  } catch (error) {
    body.append(ctx.shell.problemPanel(error));
    return { element: section, title: "Documents" };
  }

  if (items.length === 0) {
    body.append(
      el(
        "div",
        { class: "empty" },
        el("p", {
          text: "No document in this tenant yet. One is composed through documents.compose.",
        }),
      ),
    );
    return { element: section, title: "Documents" };
  }

  const table = el("table", { class: "table", "data-testid": "documents-library" });
  table.append(
    el(
      "thead",
      {},
      el(
        "tr",
        {},
        el("th", { text: "Title" }),
        el("th", { text: "Kind" }),
        el("th", { text: "Status" }),
        el("th", { text: "Category" }),
        el("th", { text: "Unit" }),
        el("th", { text: "Publishable" }),
        el("th", { text: "Updated" }),
      ),
    ),
  );
  const tbody = el("tbody");
  for (const row of items) {
    tbody.append(
      el(
        "tr",
        {},
        el("td", { text: text(row, "title") }),
        el("td", { text: text(row, "kind") }),
        el("td", { text: text(row, "status") }),
        el("td", { text: text(row, "category") }),
        el("td", { text: text(row, "unit") }),
        el("td", { text: yesno(row, "publishable") }),
        el("td", { text: text(row, "updated_at") }),
      ),
    );
  }
  table.append(tbody);
  body.append(table);
  return { element: section, title: "Documents" };
}
