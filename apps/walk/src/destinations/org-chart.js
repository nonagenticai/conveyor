// The org chart (T20 U5, #1182): one read of one graph behind a four-scope switcher. A node is
// a button and a URL; the selected seat's ancestors and their authority sit beside the tree.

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
  const body = el("div", { class: "destination" });
  const section = el(
    "section",
    { class: "destination", "data-view-preset": "org-chart" },
    el("p", { class: "eyebrow", text: "Organisation" }),
    el("h1", { text: "Org chart" }),
    el("p", {
      class: "lede",
      text: "One graph, four projections. Every seat is a link to its own page.",
    }),
    body,
  );

  if (!ctx.hasAction("positions.chart")) {
    body.append(
      el(
        "section",
        { class: "panel" },
        el("h2", { text: "Not yet live" }),
        el("p", {
          class: "field-hint",
          text: "The org chart is not in this principal's manifest.",
        }),
      ),
    );
    return { element: section, title: "Org chart" };
  }

  const query = new URLSearchParams(window.location.search);
  let kind = query.get("scope") ?? "tenant";
  let scopeId = query.get("id") ?? "";

  const programmes = ctx.hasAction("programmes.list")
    ? rows((await ctx.api.invoke("programmes.list", { limit: 200 })).output)
    : [];
  let projects = [];
  let projectFailure = null;
  try {
    projects = rows(await ctx.api.request("/api/projects?limit=200"));
  } catch (error) {
    projectFailure = error;
  }

  const kindSelect = /** @type {HTMLSelectElement} */ (el("select", { "aria-label": "Scope" }));
  for (const [value, label] of [
    ["tenant", "Whole organisation"],
    ["programme", "Programme"],
    ["project", "Project"],
    ["work_package", "Work package"],
  ]) {
    kindSelect.append(el("option", { value, text: label }));
  }
  kindSelect.value = kind;

  const rowSelect = /** @type {HTMLSelectElement} */ (
    el("select", { "aria-label": "Scope row" })
  );
  const wpProjectSelect = /** @type {HTMLSelectElement} */ (
    el("select", { "aria-label": "Work package project" })
  );
  const wpSelect = /** @type {HTMLSelectElement} */ (
    el("select", { "aria-label": "Work package" })
  );
  let wpProject = "";
  let workPackages = [];

  const controls = el(
    "div",
    { class: "destination-actions" },
    el("div", { class: "field" }, el("label", { class: "field-label", text: "Scope" }), kindSelect),
    el("div", { class: "field" }, el("label", { class: "field-label", text: "Scope row" }), rowSelect),
    el(
      "div",
      { class: "field" },
      el("label", { class: "field-label", text: "Work package project" }),
      wpProjectSelect,
    ),
    el("div", { class: "field" }, el("label", { class: "field-label", text: "Work package" }), wpSelect),
  );
  const tree = el("div", { class: "split" });
  const chartPane = el("div", { class: "tree-pane" });
  const panel = el("aside", { class: "detail-pane", "aria-label": "Seat ancestors and authority" });
  tree.append(chartPane, panel);
  body.append(controls, tree);

  if (projectFailure) {
    body.prepend(
      el("p", {
        class: "problem",
        text: `The project read failed: ${problemText(projectFailure)}`,
      }),
    );
  }

  function fillRows(autoSelect) {
    rowSelect.replaceChildren();
    const items =
      kind === "programme" ? programmes : kind === "project" ? projects : [];
    for (const row of items) {
      const id = text(row, "id");
      rowSelect.append(el("option", { value: id, text: text(row, "name") }));
    }
    if (autoSelect && items.length > 0) {
      scopeId = text(items[0], "id");
    }
    if (scopeId) rowSelect.value = scopeId;
    const wpMode = kind === "work_package";
    wpProjectSelect.parentElement.style.display = wpMode ? "" : "none";
    wpSelect.parentElement.style.display = wpMode ? "" : "none";
    rowSelect.parentElement.style.display = wpMode ? "none" : "";
  }

  function fillWorkPackages(autoSelect) {
    wpSelect.replaceChildren();
    for (const row of workPackages.filter((item) => text(item, "kind") === "work_package")) {
      wpSelect.append(el("option", { value: text(row, "id"), text: text(row, "title") }));
    }
    if (autoSelect && wpSelect.options.length > 0) {
      scopeId = wpSelect.options[0].value;
    }
    if (scopeId) wpSelect.value = scopeId;
  }

  async function loadWorkPackages(autoSelect) {
    workPackages = [];
    wpSelect.replaceChildren();
    if (!wpProject || !ctx.hasAction("wbs.list")) return;
    try {
      workPackages = rows(
        (await ctx.api.invoke("wbs.list", { project_id: wpProject })).output,
      );
    } catch (error) {
      chartPane.replaceChildren(
        el("section", { class: "problem", role: "alert" }, el("h2", { text: problemText(error) })),
      );
      return;
    }
    fillWorkPackages(autoSelect);
  }

  function nodeRow(node) {
    const id = text(node, "id");
    const letters = (overlayLetters.get(id) ?? []).map((letter) =>
      el("span", { class: "pill", text: letter }),
    );
    const children = (byParent.get(id) ?? []).map(nodeRow);
    return el(
      "li",
      { class: "chart-node-row" },
      el("button", {
        class: "button chart-node",
        type: "button",
        text: text(node, "title"),
        onClick: () => selectNode(id),
      }),
      el("span", { class: "field-hint", text: text(node, "scope_kind") }),
      ...letters,
      el("a", {
        href: `/organisation/positions/${id}`,
        "aria-label": `open ${text(node, "title")}`,
        text: "open",
      }),
      children.length > 0 ? el("ul", { class: "chart-children" }, ...children) : null,
    );
  }

  let byParent = new Map();
  let overlayLetters = new Map();

  async function selectNode(id) {
    panel.replaceChildren(el("p", { class: "field-hint", text: "Loading…" }));
    let detail;
    try {
      detail = (await ctx.api.invoke("positions.get", { id })).output;
    } catch (error) {
      panel.replaceChildren(
        el("section", { class: "problem", role: "alert" }, el("h2", { text: problemText(error) })),
      );
      return;
    }
    const seats = [{ position_id: id, depth: 0 }, ...(detail?.ancestors ?? [])];
    panel.replaceChildren(el("h2", { text: "Ancestors and authority" }));
    const list = el("ol");
    for (const seat of seats) {
      const authorities = ctx.hasAction("authority.list")
        ? rows(
            (await ctx.api.invoke("authority.list", { position_id: seat.position_id })).output,
          )
        : [];
      const table =
        authorities.length === 0
          ? el("p", { class: "field-hint", text: "No authority rows." })
          : el(
              "table",
              { class: "table" },
              el(
                "thead",
                {},
                el("tr", {}, el("th", { text: "Action" }), el("th", { text: "Class" }), el("th", { text: "Allowed" })),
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
                    el("td", { text: row.allowed === true ? "yes" : "no" }),
                  ),
                ),
              ),
            );
      list.append(
        el(
          "li",
          {},
          el("a", {
            href: `/organisation/positions/${seat.position_id}`,
            text: text(seat, "position_id"),
          }),
          el("span", {
            class: "field-hint",
            text: seat.depth === 0 ? "this seat" : `ancestor ${seat.depth}`,
          }),
          table,
        ),
      );
    }
    panel.append(list);
  }

  function renderChart(chart) {
    const nodes = chart?.nodes ?? [];
    chartPane.replaceChildren();
    if (nodes.length === 0) {
      chartPane.append(
        el("div", {
          class: "empty",
          text:
            "No seat serves this scope yet. Create a seat at this scope with positions.create (change chain) to give it a command path.",
        }),
      );
      return;
    }
    byParent = new Map();
    overlayLetters = new Map();
    const byId = new Map(nodes.map((node) => [text(node, "id"), node]));
    const childIds = new Set();
    for (const edge of chart.edges ?? []) {
      const parent = text(edge, "parent_id");
      const child = text(edge, "child_id");
      childIds.add(child);
      const node = byId.get(child);
      if (node) {
        const children = byParent.get(parent) ?? [];
        children.push(node);
        byParent.set(parent, children);
      }
    }
    for (const entry of chart.overlay ?? []) {
      const id = text(entry, "position_id");
      const letters = overlayLetters.get(id) ?? [];
      letters.push(text(entry, "letter"));
      overlayLetters.set(id, letters);
    }
    const roots = nodes.filter((node) => !childIds.has(text(node, "id")));
    const shown = roots.length > 0 ? roots : nodes;
    chartPane.append(el("ul", { class: "chart-tree" }, ...shown.map(nodeRow)));
  }

  async function load() {
    fillRows(false);
    const input = { scope_kind: kind };
    if (kind !== "tenant" && scopeId) input.scope_id = scopeId;
    let chart;
    try {
      chart = (await ctx.api.invoke("positions.chart", input)).output;
    } catch (error) {
      chartPane.replaceChildren(
        el("section", { class: "problem", role: "alert" }, el("h2", { text: problemText(error) })),
      );
      return;
    }
    renderChart(chart);
  }

  kindSelect.addEventListener("change", () => {
    kind = kindSelect.value;
    scopeId = "";
    fillRows(true);
    if (kind === "work_package") {
      if (!wpProject && projects.length > 0) {
        wpProject = text(projects[0], "id");
        wpProjectSelect.value = wpProject;
        loadWorkPackages(true).then(load);
        return;
      }
      loadWorkPackages(true).then(load);
      return;
    }
    load();
  });
  rowSelect.addEventListener("change", () => {
    scopeId = rowSelect.value;
    load();
  });
  wpProjectSelect.addEventListener("change", () => {
    wpProject = wpProjectSelect.value;
    loadWorkPackages(true).then(load);
  });
  wpSelect.addEventListener("change", () => {
    scopeId = wpSelect.value;
    load();
  });

  for (const project of projects) {
    wpProjectSelect.append(el("option", { value: text(project, "id"), text: text(project, "name") }));
  }
  if (projects.length > 0) {
    wpProject = text(projects[0], "id");
    wpProjectSelect.value = wpProject;
  }
  fillRows(false);
  await load();
  return { element: section, title: "Org chart" };
}
