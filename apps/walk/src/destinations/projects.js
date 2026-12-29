// The Projects destination (#2342): the tenant's delivery projects and one project's home. The
// list reads the console's literal `GET /api/projects`; the detail reads
// `GET /api/projects/{id}` (the project and its boards). The console owns the workspace tabs and
// the deliverables register; the walk proves the destination and its reads.

import { el } from "../dom.js";
import { detailUnavailable } from "./unavailable.js";

/** The way back from a detail. */
const BACK = { href: "/projects", text: "← All projects" };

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
  const detailId = ctx.params?.project_id;
  return detailId ? detail(ctx, detailId) : list(ctx);
}

/** @param {any} ctx */
async function list(ctx) {
  const body = el("div", { class: "destination" });
  const section = el(
    "section",
    { class: "destination" },
    el("p", { class: "eyebrow", text: "Portfolio & plan" }),
    el("h1", { text: "Projects" }),
    el("p", {
      class: "lede",
      text: "The tenant's delivery projects: their programme, status, type and phase. Open one for its boards and work packages.",
    }),
    body,
  );

  let projects = [];
  try {
    const value = await ctx.api.request("/api/projects?limit=200");
    projects = Array.isArray(value?.items) ? value.items : [];
  } catch (error) {
    body.append(ctx.shell.problemPanel(error));
    return { element: section, title: "Projects" };
  }

  if (projects.length === 0) {
    body.append(
      el(
        "div",
        { class: "empty" },
        el("p", { text: "No project in this tenant yet. One is created from the Boards index." }),
      ),
    );
    return { element: section, title: "Projects" };
  }

  const table = el("table", { class: "table", "data-testid": "projects-register" });
  table.append(
    el(
      "thead",
      {},
      el(
        "tr",
        {},
        el("th", { text: "Key" }),
        el("th", { text: "Project" }),
        el("th", { text: "Status" }),
        el("th", { text: "Type" }),
        el("th", { text: "Phase" }),
      ),
    ),
  );
  const tbody = el("tbody", {});
  for (const project of projects) {
    const id = text(project, "id");
    tbody.append(
      el(
        "tr",
        {},
        el("td", { text: text(project, "key") }),
        el(
          "td",
          {},
          el("a", { href: `/projects/${id}`, text: text(project, "name") }),
        ),
        el("td", {}, el("span", { class: "pill", text: text(project, "status") })),
        el("td", { text: text(project, "project_type_code") }),
        el("td", { text: text(project, "phase_code") }),
      ),
    );
  }
  table.append(tbody);
  body.append(el("p", { class: "field-hint", text: `${projects.length} project(s).` }), table);
  return { element: section, title: "Projects" };
}

/** @param {any} ctx @param {string} id */
async function detail(ctx, id) {
  const section = el(
    "section",
    { class: "destination" },
    el("p", { class: "eyebrow" }, el("a", { href: "/projects", text: "← All projects" })),
    el("p", { class: "loading", text: "Loading…" }),
  );

  let view = null;
  try {
    view = await ctx.api.request(`/api/projects/${encodeURIComponent(id)}`);
  } catch (error) {
    return detailUnavailable(section, { back: BACK, title: "Project", reason: ctx.shell.problemPanel(error) });
  }

  const project = view?.project;
  if (!project) {
    return detailUnavailable(section, {
      back: BACK,
      title: "Project",
      reason: el("div", { class: "empty" }, el("p", { text: "This project has no readable row." })),
    });
  }

  section.append(
    el("h1", { text: text(project, "name") }),
    el(
      "dl",
      { class: "facts" },
      el("dt", { text: "Key" }), el("dd", { text: text(project, "key") }),
      el("dt", { text: "Status" }), el("dd", { text: text(project, "status") }),
      el("dt", { text: "Type" }), el("dd", { text: text(project, "project_type_code") }),
      el("dt", { text: "Phase" }), el("dd", { text: text(project, "phase_code") }),
    ),
  );

  const cardId = ctx.params?.card_id;
  if (cardId) {
    section.append(
      el("p", {
        class: "lede",
        text: `L4 work package ${cardId} — the console at /projects/${id}/wp/${cardId} renders its §5.8 spec, derived progress, execution and architecture artefacts.`,
      }),
    );
  }

  const boards = Array.isArray(view?.boards) ? view.boards : [];
  if (boards.length === 0) {
    section.append(
      el("div", { class: "empty" }, el("p", { text: "This project has no board." })),
    );
  } else {
    const table = el("table", { class: "table", "data-testid": "project-boards" });
    table.append(el("thead", {}, el("tr", {}, el("th", { text: "Board" }), el("th", { text: "" }))));
    const tbody = el("tbody", {});
    for (const board of boards) {
      tbody.append(
        el(
          "tr",
          {},
          el("td", { text: text(board, "name") }),
          el("td", {}, el("a", { href: `/board/${text(board, "id")}`, text: "Open" })),
        ),
      );
    }
    table.append(tbody);
    section.append(table);
  }
  return { element: section, title: "Project" };
}
