// The Outputs destination (#2342): the programme's outputs in one register. The walk reads the
// sources its manifest carries — documents, models (ArchiMate/UML/BPMN) and ADM artefacts — and
// shows each source's honest absent/empty state. The console owns the type matrix, the
// expected-vs-present coverage view and the review tab; the walk proves the destination and its
// reads, the same division documents.js states (GEMBA-WALK-SPEC §4).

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

/** @param {any} row */
function modelLanguage(row) {
  const language = row?.language;
  if (language === "archimate") return "ArchiMate";
  if (language === "uml") return "UML";
  if (language === "bpmn") return "BPMN";
  return "Model";
}

/** @param {any} row */
function documentState(row) {
  if (row?.publishable === true) return "published";
  if (typeof row?.publish_requested_at === "string") return "review requested";
  if (row?.status === "rejected" || row?.status === "failed") return String(row.status);
  return "draft";
}

/** @param {any} row */
function modelState(row) {
  return typeof row?.published_revision_id === "string" ? "published" : "draft";
}

/** @param {any} row */
function artifactState(row) {
  return text(row, "status");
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
    el("p", { class: "eyebrow", text: "Portfolio & plan" }),
    el("h1", { text: "Outputs" }),
    el("p", {
      class: "lede",
      text: "Every programme output in one register: documents, ArchiMate, UML, BPMN and ADM artefacts, by the scope they belong to.",
    }),
    body,
  );

  /** @type {{kind: string, title: string, state: string}[]} */
  const entries = [];
  /** @type {string[]} */
  const absent = [];

  if (ctx.hasAction("documents.list")) {
    try {
      const result = await ctx.api.invoke("documents.list", { limit: 100 });
      for (const row of rows(result.output)) {
        if (row?.kind === "attachment") continue;
        entries.push({ kind: "Document", title: text(row, "title"), state: documentState(row) });
      }
    } catch (error) {
      body.append(ctx.shell.problemPanel(error));
    }
  } else {
    absent.push("documents.list");
  }

  if (ctx.hasAction("models.list")) {
    try {
      const result = await ctx.api.invoke("models.list", { limit: 100 });
      for (const row of rows(result.output)) {
        entries.push({ kind: modelLanguage(row), title: text(row, "title"), state: modelState(row) });
      }
    } catch (error) {
      body.append(ctx.shell.problemPanel(error));
    }
  } else {
    absent.push("models.list");
  }

  if (ctx.hasAction("architecture.artifacts_list")) {
    try {
      const result = await ctx.api.invoke("architecture.artifacts_list", {});
      for (const row of rows(result.output)) {
        entries.push({
          kind: "ADM",
          title: text(row, "title"),
          state: artifactState(row),
        });
      }
    } catch (error) {
      body.append(ctx.shell.problemPanel(error));
    }
  } else {
    absent.push("architecture.artifacts_list");
  }

  if (absent.length > 0) {
    body.append(
      el("p", {
        class: "field-hint",
        text: `Not in this role's manifest: ${absent.join(", ")}.`,
      }),
    );
  }

  if (entries.length === 0) {
    body.append(
      el(
        "div",
        { class: "empty" },
        el("p", {
          text: "No output in this tenant yet. One is composed through documents.compose or authored in Architecture.",
        }),
      ),
    );
    return { element: section, title: "Outputs" };
  }

  entries.sort((left, right) => left.title.localeCompare(right.title));
  const table = el("table", { class: "table", "data-testid": "outputs-register" });
  table.append(
    el(
      "thead",
      {},
      el("tr", {}, el("th", { text: "Type" }), el("th", { text: "Output" }), el("th", { text: "State" })),
    ),
  );
  const tbody = el("tbody", {});
  for (const entry of entries) {
    tbody.append(
      el(
        "tr",
        {},
        el("td", { text: entry.kind }),
        el("td", { text: entry.title }),
        el("td", {}, el("span", { class: "pill", text: entry.state })),
      ),
    );
  }
  table.append(tbody);
  body.append(el("p", { class: "field-hint", text: `${entries.length} output(s) loaded.` }), table);
  return { element: section, title: "Outputs" };
}
