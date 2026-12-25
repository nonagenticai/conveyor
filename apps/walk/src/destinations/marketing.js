// The Marketing & GTM destination (M4, session-21 C3): the tenant's campaigns, GTM plans,
// cadences, loop runs and lead handovers from the served campaign.list, gtm.plan_list,
// gtm.cadence_list, gtm.run_list and lead.handover_list reads — the same actions the operator
// console's Marketing & GTM screen at /marketing reads. Every read is gated by the role's
// manifest; an absent action names itself, an empty page is the empty state, never a fixture
// row, never a write.

import { el, rows, table as tableBlock } from "../dom.js";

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

/**
 * @param {any} ctx
 * @param {HTMLElement} section
 * @param {{ action: string, title: string, labels: string[], keys: string[], testId: string, empty: string }} panel
 */
async function listPanel(ctx, section, panel) {
  if (!ctx.hasAction(panel.action)) {
    section.append(
      el("p", {
        class: "field-hint",
        text: `${panel.action} is not in this role's manifest; the ${panel.title} panel appears when the marketing family is granted.`,
      }),
    );
    return;
  }
  const items = rows((await ctx.api.invoke(panel.action, { limit: 50 })).output);
  if (items.length === 0) {
    section.append(
      el(
        "div",
        { class: "empty", "data-testid": panel.testId },
        el("p", { text: panel.empty }),
      ),
    );
    return;
  }
  section.append(
    tableBlock(
      panel.title,
      panel.labels,
      items.map((row) => panel.keys.map((key) => cell(row, key))),
      panel.testId,
    ),
  );
}

const PANELS = [
  {
    action: "campaign.list",
    title: "Campaigns",
    labels: ["Name", "Status", "Strategy set", "Programme", "Captured", "Qualified", "Handed over"],
    keys: [
      "name",
      "status",
      "strategy_set.title",
      "programme.name",
      "lead_counts.captured",
      "lead_counts.qualified",
      "lead_counts.handed_over",
    ],
    testId: "marketing-campaigns",
    empty: "No campaign row in this tenant.",
  },
  {
    action: "gtm.plan_list",
    title: "GTM plans",
    labels: ["Title", "Subject", "Status", "Strategy set", "Programme", "Project", "Version"],
    keys: ["title", "subject", "status", "strategy_set_id", "programme_id", "project_id", "version"],
    testId: "marketing-gtm-plans",
    empty: "No GTM plan in this tenant.",
  },
  {
    action: "gtm.cadence_list",
    title: "GTM cadences",
    labels: ["Name", "Plan", "Cron", "Enabled", "Next run", "Last run"],
    keys: ["name", "plan_id", "cron", "enabled", "next_run_at", "last_run_at"],
    testId: "marketing-gtm-cadences",
    empty: "No GTM cadence in this tenant.",
  },
  {
    action: "gtm.run_list",
    title: "GTM runs",
    labels: ["Status", "Stage", "Procedure", "Plan", "Campaign", "Started", "Completed"],
    keys: [
      "status",
      "current_stage",
      "procedure_key",
      "plan_id",
      "campaign_id",
      "started_at",
      "completed_at",
    ],
    testId: "marketing-gtm-runs",
    empty: "No GTM run in this tenant.",
  },
  {
    action: "lead.handover_list",
    title: "Lead handovers",
    labels: ["Handover", "Card", "Score", "Band", "Address", "Source"],
    keys: ["handover_id", "card_id", "score", "band", "address", "source"],
    testId: "marketing-handovers",
    empty: "No lead handover row in this tenant.",
  },
];

/**
 * @param {any} ctx
 * @returns {Promise<{element: HTMLElement, title: string}>}
 */
export async function render(ctx) {
  const title = "Marketing & GTM";
  const section = el(
    "section",
    { class: "destination" },
    el("p", { class: "eyebrow", text: "Govern & design" }),
    el("h1", { text: title }),
    el("p", {
      class: "lede",
      text: "Campaigns, lead handovers and the governed GTM engine (plans, cadences and loop runs) from the served campaign.*, gtm.* and lead.* reads — the same actions the operator console's Marketing & GTM screen at /marketing reads.",
    }),
  );

  if (!PANELS.some((panel) => ctx.hasAction(panel.action))) {
    section.append(
      el(
        "div",
        { class: "empty" },
        el("p", {
          text: "campaign.list is not in this role's manifest; the marketing reads (campaign.list, gtm.plan_list, gtm.cadence_list, gtm.run_list, lead.handover_list) appear when the marketing family is granted.",
        }),
      ),
    );
    return { element: section, title };
  }

  try {
    for (const panel of PANELS) {
      await listPanel(ctx, section, panel);
    }
  } catch (error) {
    section.append(ctx.shell.problemPanel(error));
  }
  return { element: section, title };
}
