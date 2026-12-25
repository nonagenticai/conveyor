// The three strategy rooms (M8, session-21 C3): Business Model Canvas, Operating Model and
// Go-To-Market on the Executive strategy floor (S2). Each room reads the tenant's architecture
// models (models.list), offers the strategy set lookup (strategy.set_get takes a
// strategy_set_id; no list read exists at HEAD), and Go-To-Market also reads the campaign
// anchors (campaign.list). The room's strategic artefacts are served by strategy.artefact_list
// and strategy.artefact_get under the closed categories business-model-canvas,
// target-operating-model, go-to-market, three-horizon-planning, enterprise-continuum,
// swot-balanced-scorecard and strategic-workshop-sequence; this screen renders the strategy set,
// its models and campaign anchors without inventing a canvas block or a GTM row. Every read is
// gated by the role's manifest; never a write.

import { el, field, rows, table as tableBlock, text } from "../dom.js";
import { ProblemError } from "../api/problem.js";

/** @param {any} row @param {string} key @returns {string} */
function cell(row, key) {
  let current = row;
  for (const segment of key.split(".")) {
    if (current === null || current === undefined || typeof current !== "object") {
      return "—";
    }
    current = current[segment];
  }
  if (typeof current === "string" && current !== "") return current;
  if (typeof current === "number" || typeof current === "boolean") return String(current);
  if (current === null || current === undefined) return "—";
  return JSON.stringify(current);
}

/** @param {any} output @returns {boolean} */
function isEmptyRecord(output) {
  return (
    !output ||
    typeof output !== "object" ||
    Array.isArray(output) ||
    Object.keys(output).length === 0
  );
}

/**
 * `strategy.set_get` answers 404 `no such strategy set in this tenant` for an id that is not in
 * this tenant; that is the lookup's empty state, not a failed read.
 * @param {unknown} error
 * @returns {boolean}
 */
function isMissingStrategySet(error) {
  return (
    error instanceof ProblemError &&
    error.problem.status === 404 &&
    error.problem.detail === "no such strategy set in this tenant"
  );
}

const ROOMS = {
  "/strategy/business-model-canvas": {
    title: "Business Model Canvas",
    lede: "The strategy room for the tenant's business model: the strategy set (positioning, ICP, personas, messaging and claims) read from strategy.set_get, and the architecture models from models.list that ground it.",
    honestTitle: "Business Model Canvas — served reads",
    honestDetail:
      "The business-model-canvas artefact is served by strategy.artefact_list and strategy.artefact_get. This room renders the tenant's strategy set (strategy.set_get) and its architecture models (models.list); no canvas block is invented.",
  },
  "/strategy/operating-model": {
    title: "Operating Model",
    lede: "The strategy room for the tenant's operating model: the strategy set and its claims read from strategy.set_get, and the architecture models from models.list that ground it.",
    honestTitle: "Operating Model — served reads",
    honestDetail:
      "The target-operating-model artefact is served by strategy.artefact_list and strategy.artefact_get. This room renders the tenant's strategy set (strategy.set_get) and its architecture models (models.list); no operating-model capability or value stream is invented.",
  },
  "/strategy/go-to-market": {
    title: "Go-To-Market",
    lede: "The strategy room for go-to-market: the strategy set and its brand identity read from strategy.set_get, the architecture models from models.list, and the tenant's campaign anchors from campaign.list.",
    honestTitle: "Go-To-Market — served reads",
    honestDetail:
      "The go-to-market artefact is served by strategy.artefact_list and strategy.artefact_get. This room renders the tenant's strategy set (strategy.set_get), its architecture models (models.list) and the campaigns campaign.list returns; the GTM plan, cadence and run surfaces live on /marketing.",
  },
};

/** @param {string} path */
function roomFor(path) {
  if (path === "/strategy/operating-model") return ROOMS[path];
  if (path === "/strategy/go-to-market") return ROOMS[path];
  return ROOMS["/strategy/business-model-canvas"];
}

/**
 * @param {any} ctx
 * @returns {Promise<{element: HTMLElement, title: string}>}
 */
export async function render(ctx) {
  const path = ctx.row?.walk ?? "";
  const room = roomFor(path);
  const gtm = path === "/strategy/go-to-market";
  const title = room.title;
  const section = el(
    "section",
    { class: "destination" },
    el("p", { class: "eyebrow", text: "Govern & design" }),
    el("h1", { text: title }),
    el("p", { class: "lede", text: room.lede }),
  );

  const canSet = ctx.hasAction("strategy.set_get");
  const canModels = ctx.hasAction("models.list");
  const canCampaign = gtm && ctx.hasAction("campaign.list");
  if (!canSet && !canModels && !canCampaign) {
    section.append(
      el(
        "div",
        { class: "empty" },
        el("p", {
          text: "strategy.set_get is not in this role's manifest; the strategy rooms read strategy.set_get and models.list when the strategy family is granted.",
        }),
      ),
    );
    return { element: section, title };
  }

  try {
    if (canSet) {
      const input = /** @type {HTMLInputElement} */ (
        el("input", {
          class: "inp mono",
          "aria-label": "Strategy set id",
          placeholder: "uuid",
        })
      );
      const result = el("div", {});
      const idle = el("p", {
        class: "field-hint",
        text: "Enter a strategy set id to read its positioning, ICP, personas, messaging, claims and brand identity.",
      });
      result.append(idle);
      const button = el(
        "button",
        {
          class: "btn primary",
          type: "button",
          "data-testid": "strategy-set-read",
          onClick: async () => {
            const id = String(input.value ?? "").trim();
            if (id === "") {
              result.replaceChildren(
                el("p", { class: "field-hint", text: "Enter the strategy set id to read." }),
              );
              return;
            }
            try {
              let output = null;
              try {
                output = (
                  await ctx.api.invoke("strategy.set_get", { strategy_set_id: id })
                ).output;
              } catch (error) {
                if (!isMissingStrategySet(error)) throw error;
              }
              if (isEmptyRecord(output)) {
                result.replaceChildren(
                  el(
                    "div",
                    { class: "empty", "data-testid": "strategy-set-detail" },
                    el("p", { text: "No strategy set content was returned." }),
                  ),
                );
                return;
              }
              result.replaceChildren(
                tableBlock(
                  "Strategy set",
                  ["Field", "Value"],
                  [
                    ["Title", cell(output, "title")],
                    ["Subject", cell(output, "subject")],
                    ["Document version", cell(output, "document_version")],
                    ["Version", cell(output, "version")],
                    ["Programme", cell(output, "programme_id")],
                    ["Portfolio", cell(output, "portfolio_id")],
                  ],
                  "strategy-set-detail",
                ),
              );
            } catch (error) {
              result.replaceChildren(ctx.shell.problemPanel(error));
            }
          },
        },
        "Read strategy set",
      );
      section.append(
        el(
          "section",
          { class: "panel", "data-testid": "strategy-set-lookup" },
          el("div", { class: "filterbar" }, field("Strategy set id", input), button),
          result,
        ),
      );
    } else {
      section.append(
        el("p", {
          class: "field-hint",
          text: "strategy.set_get is not in this role's manifest; the strategy set lookup appears when the strategy family is granted.",
        }),
      );
    }

    if (canModels) {
      const models = rows((await ctx.api.invoke("models.list", { limit: 100 })).output);
      if (models.length === 0) {
        section.append(
          el(
            "div",
            { class: "empty", "data-testid": "strategy-models" },
            el("p", { text: "No architecture model exists in this tenant." }),
          ),
        );
      } else {
        section.append(
          tableBlock(
            "Tenant architecture models",
            ["Title", "Language", "Version", "Head revision"],
            models.map((row) => [
              text(row, "title"),
              text(row, "language"),
              cell(row, "language_version"),
              cell(row, "head_revision"),
            ]),
            "strategy-models",
          ),
        );
      }
    } else {
      section.append(
        el("p", {
          class: "field-hint",
          text: "models.list is not in this role's manifest; the architecture models appear when the model family is granted.",
        }),
      );
    }

    if (gtm) {
      if (canCampaign) {
        const campaigns = rows((await ctx.api.invoke("campaign.list", { limit: 50 })).output);
        if (campaigns.length === 0) {
          section.append(
            el(
              "div",
              { class: "empty", "data-testid": "strategy-gtm-campaigns" },
              el("p", { text: "No campaign anchors a GTM plan in this tenant." }),
            ),
          );
        } else {
          section.append(
            tableBlock(
              "Campaign anchors",
              ["Name", "Status", "Captured", "Qualified", "Handed over"],
              campaigns.map((row) => [
                text(row, "name"),
                text(row, "status"),
                cell(row, "lead_counts.captured"),
                cell(row, "lead_counts.qualified"),
                cell(row, "lead_counts.handed_over"),
              ]),
              "strategy-gtm-campaigns",
            ),
          );
        }
      } else {
        section.append(
          el("p", {
            class: "field-hint",
            text: "campaign.list is not in this role's manifest; the campaign anchors appear when the marketing family is granted.",
          }),
        );
      }
    }
  } catch (error) {
    section.append(ctx.shell.problemPanel(error));
  }

  section.append(
    el(
      "div",
      { class: "panel", "data-testid": "strategy-honest", style: "margin-top:12px" },
      el("h2", { text: room.honestTitle }),
      el("p", { class: "field-hint", text: room.honestDetail }),
    ),
  );
  return { element: section, title };
}
