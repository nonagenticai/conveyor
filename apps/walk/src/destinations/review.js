// The Review destination (conveyor#2122): the cross-project review queue. Reads
// `review.artifacts`; a missing action is the plan gate naming it, never an empty tenant. The
// full decision surface (dismiss, publish, annotate) is the console's; the walk proves the
// destination and its read.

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

/** @param {any} item */
function waiting(item) {
  const seconds = Number(item?.age_seconds);
  if (!Number.isFinite(seconds) || seconds < 0) return "—";
  if (seconds < 3600) return `${Math.floor(seconds / 60)}m`;
  if (seconds < 86400) return `${Math.floor(seconds / 3600)}h`;
  return `${Math.floor(seconds / 86400)}d`;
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
    el("h1", { text: "Review" }),
    el("p", {
      class: "lede",
      text: "Every artefact waiting for a review decision across the tenant's projects: pending-publish documents, delivery manifests, open run reviews and open annotations.",
    }),
    body,
  );

  if (!ctx.hasAction("review.artifacts")) {
    body.append(
      el(
        "div",
        { class: "empty" },
        el("p", {
          text: "review.artifacts is not in this role's manifest, so the review queue is unavailable to your role.",
        }),
      ),
    );
    return { element: section, title: "Review" };
  }

  let items = [];
  try {
    const result = await ctx.api.invoke("review.artifacts", {});
    items = rows(result.output);
  } catch (error) {
    body.append(ctx.shell.problemPanel(error));
    return { element: section, title: "Review" };
  }

  if (items.length === 0) {
    body.append(
      el(
        "div",
        { class: "empty" },
        el("p", {
          text: "No artefact is waiting for review. A pending-publish document, a delivery manifest, an open run review or an open annotation puts an item here.",
        }),
      ),
    );
    return { element: section, title: "Review" };
  }

  const table = el("table", { class: "table", "data-testid": "review-queue" });
  table.append(
    el(
      "thead",
      {},
      el(
        "tr",
        {},
        el("th", { text: "Project" }),
        el("th", { text: "Kind" }),
        el("th", { text: "Title" }),
        el("th", { text: "Waiting" }),
      ),
    ),
  );
  const tbody = el("tbody");
  for (const item of items) {
    tbody.append(
      el(
        "tr",
        {},
        el("td", { text: text(item, "project_name") }),
        el("td", { text: text(item, "kind") }),
        el("td", { text: text(item, "title") }),
        el("td", { text: waiting(item) }),
      ),
    );
  }
  table.append(tbody);
  body.append(table);
  return { element: section, title: "Review" };
}
