// The Data governance destination (#2796, C2-D5): the served `data.catalog_list` and
// `data.glossary_list` reads as the metadata catalogue and glossary. The four-view console
// (catalogue, governance coverage, lineage, master data) is apps/web at `/data`; the walk
// reads the two catalogue reads through the same registry actions and names the views that
// arrive with the C2 units (#2782 governance, #2783 lineage, #2784 master data) rather than
// inventing a second governance UI.

import { el, table as tableBlock, text } from "../dom.js";

/** @param {any} value @param {string} key @returns {any[]} */
function namedRows(value, key) {
  if (Array.isArray(value?.[key])) return value[key];
  if (Array.isArray(value?.items)) return value.items;
  return Array.isArray(value) ? value : [];
}

/**
 * @param {any} ctx
 * @returns {Promise<{element: HTMLElement, title: string}>}
 */
export async function render(ctx) {
  const section = el(
    "section",
    { class: "destination" },
    el("p", { class: "eyebrow", text: "Govern & design" }),
    el("h1", { text: "Data governance" }),
    el("p", {
      class: "lede",
      text: "The metadata catalogue and glossary from the served data.* reads, the same actions the operator console's Data governance destination at /data reads. Governance coverage, lineage and master data arrive with the C2 units.",
    }),
  );

  const canCatalog = ctx.hasAction("data.catalog_list");
  const canGlossary = ctx.hasAction("data.glossary_list");
  if (!canCatalog && !canGlossary) {
    section.append(
      el(
        "div",
        { class: "empty" },
        el("p", {
          text: "data.catalog_list is not in this role's manifest; the catalogue and glossary appear when the data family is granted.",
        }),
      ),
    );
    return { element: section, title: "Data governance" };
  }

  try {
    if (canCatalog) {
      const tables = namedRows((await ctx.api.invoke("data.catalog_list", {})).output, "tables");
      if (tables.length === 0) {
        section.append(
          el(
            "div",
            { class: "empty", "data-testid": "data-governance-catalogue" },
            el("p", { text: "No table is in the metadata catalogue yet." }),
          ),
        );
      } else {
        section.append(
          tableBlock(
            "Metadata catalogue",
            ["Table", "Context", "Owner", "Classification", "Retention"],
            tables.map((row) => [
              text(row, "table"),
              text(row, "context"),
              text(row, "owner"),
              text(row, "classification"),
              text(row, "retention_class"),
            ]),
            "data-governance-catalogue",
          ),
        );
      }
    } else {
      section.append(
        el("p", {
          class: "field-hint",
          text: "data.catalog_list is not in this role's manifest; the catalogue table appears when the data family is granted.",
        }),
      );
    }

    if (canGlossary) {
      const terms = namedRows((await ctx.api.invoke("data.glossary_list", {})).output, "terms");
      if (terms.length === 0) {
        section.append(
          el(
            "div",
            { class: "empty", "data-testid": "data-governance-glossary" },
            el("p", { text: "No glossary term is defined yet." }),
          ),
        );
      } else {
        section.append(
          tableBlock(
            "Glossary",
            ["Term", "Definition"],
            terms.map((row) => [text(row, "term"), text(row, "definition")]),
            "data-governance-glossary",
          ),
        );
      }
    } else {
      section.append(
        el("p", {
          class: "field-hint",
          text: "data.glossary_list is not in this role's manifest; the glossary appears when the data family is granted.",
        }),
      );
    }

    section.append(
      el(
        "div",
        { class: "panel", "data-testid": "data-governance-planned", style: "margin-top:12px" },
        el("h2", { text: "Governance coverage, lineage and master data" }),
        el("p", {
          class: "field-hint",
          text: "The ownership, classification, retention, quality-rule and incident reads (#2782), the lineage query (#2783) and the master-data and crosswalk reads (#2784) are served through the same registry; the console at /data renders their four views.",
        }),
      ),
    );
  } catch (error) {
    section.append(ctx.shell.problemPanel(error));
  }
  return { element: section, title: "Data governance" };
}
