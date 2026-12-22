// The Development destination (T18, #3179): the tenant's chartered development units read
// through `development_projects.list`; the console carries the full charter, step and gate
// screen at /development (apps/web/src/screens/development.rs).

import { el } from "../dom.js";

/** @param {any} value @returns {any[]} */
function rows(value) {
  return Array.isArray(value) ? value : Array.isArray(value?.items) ? value.items : [];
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
    { class: "destination", "data-testid": "walk-development" },
    el("p", { class: "eyebrow", text: "Portfolio & plan" }),
    el("h1", { text: "Development" }),
    el("p", {
      class: "lede",
      text: "The chartered development units, their ordered steps and their review, merge and deploy gates.",
    }),
  );
  if (!ctx.hasAction("development_projects.list")) {
    section.append(
      el(
        "div",
        { class: "empty" },
        el("p", { text: "development_projects.list is not in this role's manifest." }),
      ),
    );
    return { element: section, title: "Development" };
  }
  let units = [];
  try {
    const response = await ctx.api.invoke("development_projects.list", { limit: 200 });
    units = rows(response?.output);
  } catch (error) {
    section.append(
      el(
        "div",
        { class: "problem", role: "alert" },
        el("p", { text: error?.message || String(error) }),
      ),
    );
    return { element: section, title: "Development" };
  }
  const panel = el("section", { class: "panel", "data-testid": "walk-development-panel" });
  if (units.length === 0) {
    panel.append(
      el(
        "div",
        { class: "empty" },
        el("p", { text: "No development unit is chartered in this tenant yet." }),
      ),
    );
  } else {
    const table = el("table", { class: "table", "data-testid": "walk-development-table" });
    table.append(
      el(
        "thead",
        {},
        el(
          "tr",
          {},
          el("th", { text: "Project" }),
          el("th", { text: "Repository" }),
          el("th", { text: "Lane" }),
          el("th", { text: "Status" }),
          el("th", { text: "Latest step" }),
        ),
      ),
    );
    const tbody = el("tbody");
    for (const unit of units) {
      tbody.append(
        el(
          "tr",
          {},
          el("td", { text: text(unit, "project_key") }),
          el("td", { text: text(unit, "repo") }),
          el("td", { text: text(unit, "lane") }),
          el("td", { text: text(unit, "status") }),
          el("td", { text: text(unit, "latest_step") }),
        ),
      );
    }
    table.append(tbody);
    panel.append(table);
  }
  section.append(panel);
  return { element: section, title: "Development" };
}
