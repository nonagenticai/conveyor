// The Repositories destination (T18, #3179): the tenant's connected repositories read through
// `repositories.list`; the row names its probe state and the console links the full manage
// screen at /repositories (apps/web/src/screens/repositories.rs).

import { el } from "../dom.js";

/** @param {any} value @returns {any[]} */
function rows(value) {
  return Array.isArray(value) ? value : [];
}

/** @param {any} row @param {string} key */
function text(row, key) {
  const value = row?.[key];
  return typeof value === "string" && value !== "" ? value : "—";
}

/**
 * @param {any} ctx
 * @returns {Promise<{element: HTMLElement, title: string}>}
 */
export async function render(ctx) {
  const section = el(
    "section",
    { class: "destination", "data-testid": "walk-repositories" },
    el("p", { class: "eyebrow", text: "Portfolio & plan" }),
    el("h1", { text: "Repositories" }),
    el("p", {
      class: "lede",
      text: "The tenant's connected repositories, their probe state and their project links.",
    }),
  );
  if (!ctx.hasAction("repositories.list")) {
    section.append(
      el(
        "div",
        { class: "empty" },
        el("p", { text: "repositories.list is not in this role's manifest." }),
      ),
    );
    return { element: section, title: "Repositories" };
  }
  let output = {};
  try {
    const response = await ctx.api.invoke("repositories.list", {});
    output = response?.output || {};
  } catch (error) {
    section.append(
      el(
        "div",
        { class: "problem", role: "alert" },
        el("p", { text: error?.message || String(error) }),
      ),
    );
    return { element: section, title: "Repositories" };
  }
  const items = rows(output.items);
  const panel = el("section", { class: "panel", "data-testid": "walk-repositories-panel" });
  if (items.length === 0) {
    panel.append(
      el(
        "div",
        { class: "empty" },
        el("p", { text: "No repository is connected in this tenant yet." }),
      ),
    );
  } else {
    const table = el("table", { class: "table", "data-testid": "walk-repositories-table" });
    table.append(
      el(
        "thead",
        {},
        el(
          "tr",
          {},
          el("th", { text: "Repository" }),
          el("th", { text: "Provider" }),
          el("th", { text: "Branch" }),
          el("th", { text: "Installation" }),
        ),
      ),
    );
    const tbody = el("tbody");
    for (const row of items) {
      tbody.append(
        el(
          "tr",
          {},
          el("td", { text: text(row, "url") }),
          el("td", { text: text(row, "provider") }),
          el("td", { text: text(row, "default_branch") }),
          el("td", { text: text(row, "installation_ref") }),
        ),
      );
    }
    table.append(tbody);
    panel.append(table);
  }
  section.append(panel);
  return { element: section, title: "Repositories" };
}
