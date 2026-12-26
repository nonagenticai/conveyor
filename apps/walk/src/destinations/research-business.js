// The Business research destination (R16-C, conveyor#3423): the strategy consumer's research
// citation links — the research claims a strategy claim or brand fact cites, and the reverse
// reads naming the strategy claims and brand facts citing a research claim.

import { el } from "../dom.js";
import { buttons, call, firstText, problem, rowsOf, table, text } from "./research-common.js";

/** @type {Array<[string, string]>} */
const ACTIONS = [
  ["strategy.claim_cite_research", "Cite research on claim"],
  ["strategy.brand_fact_cite_research", "Cite research on brand fact"],
];

/**
 * The first named array in an output; `strategy.brand_fact_by_research` carries the rows under
 * its own catch-all array key.
 * @param {any} output @param {string[]} keys @returns {any[]}
 */
function firstRows(output, keys) {
  for (const key of keys) {
    const rows = rowsOf(output, key);
    if (rows.length > 0) return rows;
    if (Array.isArray(output?.[key])) return rows;
  }
  return [];
}

/**
 * The non-empty string entries of a JSON array, or an empty list.
 * @param {any} value @returns {string[]}
 */
function stringList(value) {
  if (!Array.isArray(value)) return [];
  return value
    .filter((item) => typeof item === "string")
    .map((item) => item.trim())
    .filter((item) => item !== "");
}

/**
 * A readable summary of a brand-fact document (`BrandFacts`: palette, typography, voice), or
 * `—` when it declares none of them. `StrategyBrandFactByResearchOut` carries `brand_facts`,
 * not a `text`/`statement` field.
 * @param {any} value @returns {string}
 */
function brandFactsSummary(value) {
  if (!value || typeof value !== "object") return "—";
  const parts = [];
  const palette = stringList(value.palette);
  if (palette.length > 0) parts.push(`palette: ${palette.join(", ")}`);
  const typography = stringList(value.typography);
  if (typography.length > 0) parts.push(`typography: ${typography.join(", ")}`);
  const voice = value.voice && typeof value.voice === "object" ? value.voice : null;
  if (voice) {
    const required = stringList(voice.required_terms);
    if (required.length > 0) parts.push(`required terms: ${required.join(", ")}`);
    const forbidden = stringList(voice.forbidden_terms);
    if (forbidden.length > 0) parts.push(`forbidden terms: ${forbidden.join(", ")}`);
  }
  return parts.length > 0 ? parts.join(" · ") : "—";
}

/**
 * @param {any} ctx
 * @returns {Promise<{element: HTMLElement, title: string}>}
 */
export async function render(ctx) {
  const actions = el("div", { class: "destination-actions" });
  const status = el("p", { class: "loading", role: "status" });
  const body = el("div", { class: "destination-body" });
  const claimInput = el("input", {
    type: "text",
    placeholder: "strategy claim id",
    "aria-label": "Strategy claim id",
    "data-testid": "walk-research-business-claim-id",
  });
  const brandInput = el("input", {
    type: "text",
    placeholder: "brand fact id",
    "aria-label": "Brand fact id",
    "data-testid": "walk-research-business-brand-fact-id",
  });
  const researchInput = el("input", {
    type: "text",
    placeholder: "research claim id",
    "aria-label": "Research claim id",
    "data-testid": "walk-research-business-research-claim-id",
  });
  const loadButton = el("button", {
    class: "button",
    type: "button",
    text: "Load citations",
    "data-testid": "walk-research-business-load",
    onClick: () => load(),
  });
  const controls = el(
    "div",
    { class: "destination-filters" },
    el("label", {}, el("span", { text: "Strategy claim id" }), claimInput),
    el("label", {}, el("span", { text: "Brand fact id" }), brandInput),
    el("label", {}, el("span", { text: "Research claim id" }), researchInput),
    loadButton,
  );
  const section = el(
    "section",
    { class: "destination", "data-testid": "walk-research-business" },
    el("p", { class: "eyebrow", text: "Research" }),
    el("h1", { text: "Business research" }),
    el("p", {
      class: "lede",
      text: "The strategy consumer's research citation links: the research claims cited by a strategy claim or brand fact, and the strategy claims and brand facts citing a research claim.",
    }),
    actions,
    controls,
    status,
    body,
  );
  async function load() {
    status.textContent = "Loading the business research citations…";
    actions.replaceChildren(...buttons(ctx, ACTIONS, load));
    body.replaceChildren();
    try {
      const claimId = String((/** @type {HTMLInputElement} */ (claimInput)).value || "").trim();
      const brandId = String((/** @type {HTMLInputElement} */ (brandInput)).value || "").trim();
      const researchId = String((/** @type {HTMLInputElement} */ (researchInput)).value || "").trim();
      const claimCitations =
        claimId === "" ? null : await call(ctx, "strategy.claim_research", { claim_id: claimId });
      const brandCitations =
        brandId === ""
          ? null
          : await call(ctx, "strategy.brand_fact_research", { brand_fact_id: brandId });
      const claimByResearch =
        researchId === ""
          ? null
          : await call(ctx, "strategy.claim_by_research", { claim_id: researchId });
      const brandByResearch =
        researchId === ""
          ? null
          : await call(ctx, "strategy.brand_fact_by_research", { claim_id: researchId });
      status.textContent = "";
      if (claimCitations !== null) {
        body.append(
          table(
            "Strategy claim research citations",
            ["Research claim", "Kind", "Statement", "State", "Relation", "Evidence"],
            rowsOf(claimCitations, "research").map((row) => [
              text(row, "research_claim_id"),
              text(row, "kind"),
              text(row, "statement"),
              text(row, "state"),
              text(row, "relation"),
              firstText(row, ["evidence_id"]),
            ]),
            "walk-research-business-claim-citations",
          ),
        );
      }
      if (brandCitations !== null) {
        body.append(
          table(
            "Brand fact research citations",
            ["Brand fact", "Research claim", "Kind", "Statement", "State", "Relation"],
            rowsOf(brandCitations, "cites").map((row) => [
              text(row, "strategy_brand_fact_id"),
              text(row, "research_claim_id"),
              text(row, "kind"),
              text(row, "statement"),
              text(row, "state"),
              text(row, "relation"),
            ]),
            "walk-research-business-brand-citations",
          ),
        );
      }
      if (claimByResearch !== null) {
        body.append(
          table(
            "Strategy claims citing a research claim",
            ["Strategy claim", "Set", "Text", "Status", "Research state", "Relation"],
            rowsOf(claimByResearch, "claims").map((row) => [
              text(row, "id"),
              text(row, "set_title"),
              text(row, "text"),
              text(row, "status"),
              text(row, "research_claim_state"),
              text(row, "relation"),
            ]),
            "walk-research-business-claim-by-research",
          ),
        );
      }
      if (brandByResearch !== null) {
        body.append(
          table(
            "Brand facts citing a research claim",
            ["Brand fact", "Research claim", "Set", "Brand facts", "Status", "Relation"],
            firstRows(brandByResearch, ["brand_facts", "facts", "claims", "cites", "items"]).map(
              (row) => [
                firstText(row, ["id", "strategy_brand_fact_id", "brand_fact_id"]),
                firstText(row, ["research_claim_id", "claim_id"]),
                firstText(row, ["set_title", "subject"]),
                brandFactsSummary(row.brand_facts),
                text(row, "status"),
                text(row, "relation"),
              ],
            ),
            "walk-research-business-brand-by-research",
          ),
        );
      }
    } catch (error) {
      status.textContent = "";
      body.append(problem(error));
    }
  }
  const hasRead = [
    "strategy.claim_research",
    "strategy.brand_fact_research",
    "strategy.claim_by_research",
    "strategy.brand_fact_by_research",
  ].some((name) => ctx.hasAction(name));
  if (!hasRead) {
    section.append(
      el(
        "div",
        { class: "empty" },
        el("p", {
          text: "strategy.claim_research is not in this role's manifest.",
        }),
      ),
    );
    return { element: section, title: "Business research" };
  }
  actions.replaceChildren(...buttons(ctx, ACTIONS, load));
  status.textContent = "";
  body.append(
    el("p", {
      class: "empty",
      text: "Enter a strategy claim id, brand fact id or research claim id, then load the citations.",
    }),
  );
  return { element: section, title: "Business research" };
}
