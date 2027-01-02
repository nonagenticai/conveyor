// The Issue backlog destination (T18, #3179): the live issue registry read through
// GET /api/issues. A list that is not loaded yet is a neutral notice, never an error panel;
// the stored copy is named as older data rather than live.

import { el } from "../dom.js";

/** @param {any} value @returns {any[]} */
function rows(value) {
  return Array.isArray(value) ? value : [];
}

/** @param {any} row @param {string} key */
function text(row, key) {
  const value = row?.[key];
  if (typeof value === "string" && value !== "") return value;
  if (typeof value === "number" && Number.isFinite(value)) return String(value);
  return "—";
}

/** @param {any} error @returns {string} */
function problemCode(error) {
  return String(error?.problem?.code ?? error?.code ?? "");
}

/**
 * @param {any} ctx
 * @returns {Promise<{element: HTMLElement, title: string}>}
 */
export async function render(ctx) {
  const section = el(
    "section",
    { class: "destination", "data-testid": "walk-issues" },
    el("p", { class: "eyebrow", text: "Portfolio & plan" }),
    el("h1", { text: "Issue backlog" }),
    el("p", {
      class: "lede",
      text: "The live issue registry, joined to the tenant's projects and development units.",
    }),
  );
  let registry = {};
  try {
    registry = (await ctx.api.request("/api/issues")) || {};
  } catch (error) {
    if (problemCode(error) === "issue-registry-not-loaded") {
      // Not loaded yet is a neutral state, not a failure: the heading and a notice, no
      // `.problem` panel and no claim that there are no issues.
      section.append(
        el("p", {
          class: "field-hint stale-note",
          role: "status",
          "data-testid": "walk-issues-not-loaded",
          text: "The issue list is not loaded yet. It will appear here once the first load has finished.",
        }),
      );
      return { element: section, title: "Issue backlog" };
    }
    section.append(
      el(
        "div",
        { class: "problem", role: "alert" },
        el("p", { text: error?.message || String(error) }),
      ),
    );
    return { element: section, title: "Issue backlog" };
  }
  const source = typeof registry.source === "string" ? registry.source : "unknown";
  const stale = Boolean(registry.stale);
  const age =
    typeof registry.age_seconds === "number" && Number.isFinite(registry.age_seconds)
      ? registry.age_seconds
      : null;
  const ageSuffix = age === null ? "" : ` (age ${age}s)`;
  // Older data served on purpose is a neutral notice, never a `.problem` error panel: the
  // walk scenario forbids `.problem` on a healthy destination.
  const banner = stale
    ? el("p", {
        class: "field-hint stale-note",
        role: "status",
        "data-testid": "walk-issues-stale",
        text: `Stale: the last good registry copy is being served while a fresh list is loaded${ageSuffix}.`,
      })
    : el("p", { class: "field-hint", text: `Live registry (source: ${source}).` });
  section.append(banner);
  if (registry.partial === true) {
    const missing = rows(registry.missing).filter((item) => typeof item === "string");
    const detail =
      missing.length > 0 ? `pages: ${missing.join(", ")}` : "some GitHub pages could not be fetched";
    section.append(
      el("p", {
        class: "field-hint stale-note",
        role: "status",
        "data-testid": "walk-issues-partial",
        text: `Partial registry: ${detail}.`,
      }),
    );
  }
  const issues = rows(registry.issues);
  const panel = el("section", { class: "panel", "data-testid": "walk-issues-panel" });
  if (issues.length === 0) {
    // A payload carrying an error/unconfigured shape still renders the heading above and a
    // clear human message here instead of a blank page.
    const shapeError =
      typeof registry.error === "string"
        ? registry.error
        : typeof registry.detail === "string"
          ? registry.detail
          : typeof registry.type === "string"
            ? registry.type
            : "";
    const message = shapeError
      ? `The issue registry has no data to show: ${shapeError}. Check the tenant's registered repository and sealed credential, then retry.`
      : "No issue is reported by the live registry.";
    panel.append(el("div", { class: "empty" }, el("p", { text: message })));
  } else {
    const table = el("table", { class: "table", "data-testid": "walk-issues-table" });
    table.append(
      el(
        "thead",
        {},
        el("tr", {}, el("th", { text: "#" }), el("th", { text: "Title" }), el("th", { text: "State" })),
      ),
    );
    const tbody = el("tbody");
    for (const issue of issues) {
      tbody.append(
        el(
          "tr",
          {},
          el("td", { text: `#${text(issue, "number")}` }),
          el("td", { text: text(issue, "title") }),
          el("td", { text: text(issue, "state") }),
        ),
      );
    }
    table.append(tbody);
    panel.append(table);
  }
  section.append(panel);
  return { element: section, title: "Issue backlog" };
}
