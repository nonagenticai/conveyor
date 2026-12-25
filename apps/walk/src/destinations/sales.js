// The Sales pipeline & SDR destination (M3, session-21 C3): the SDR conversation policy, the
// lead handovers and the typed contact-company links from the served sdr.policy_get,
// lead.handover_list and contact.links reads — the same actions the operator console's Sales
// screen at /sales reads. Every read is gated by the role's manifest; an absent action names
// itself, an empty result is the empty state, never a fixture row, never a write.

import { el, rows, table as tableBlock, text } from "../dom.js";
import { ProblemError } from "../api/problem.js";

/** @param {any} row @param {string} key @returns {string} */
function fieldText(row, key) {
  const value = row?.[key];
  if (typeof value === "string" && value !== "") return value;
  if (typeof value === "number" || typeof value === "boolean") return String(value);
  if (value === null || value === undefined) return "—";
  return JSON.stringify(value);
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
 * `sdr.policy_get` answers 404 `no such policy in this tenant` when the tenant has no policy;
 * that is the empty state, not a failed read.
 * @param {unknown} error
 * @returns {boolean}
 */
function isMissingPolicy(error) {
  return (
    error instanceof ProblemError &&
    error.problem.status === 404 &&
    error.problem.detail === "no such policy in this tenant"
  );
}

/**
 * @param {any} ctx
 * @returns {Promise<{element: HTMLElement, title: string}>}
 */
export async function render(ctx) {
  const title = "Sales pipeline & SDR";
  const section = el(
    "section",
    { class: "destination" },
    el("p", { class: "eyebrow", text: "Govern & design" }),
    el("h1", { text: title }),
    el("p", {
      class: "lede",
      text: "The conversational SDR policy, the lead handovers and the typed contact-company links from the served sdr.policy_get, lead.handover_list and contact.links reads — the same actions the operator console's Sales screen at /sales reads.",
    }),
  );

  const canPolicy = ctx.hasAction("sdr.policy_get");
  const canHandovers = ctx.hasAction("lead.handover_list");
  const canLinks = ctx.hasAction("contact.links");
  if (!canPolicy && !canHandovers && !canLinks) {
    section.append(
      el(
        "div",
        { class: "empty" },
        el("p", {
          text: "sdr.policy_get is not in this role's manifest; the sales reads (sdr.policy_get, lead.handover_list, contact.links) appear when the sales family is granted.",
        }),
      ),
    );
    return { element: section, title };
  }

  try {
    if (canPolicy) {
      let policy = null;
      try {
        policy = (await ctx.api.invoke("sdr.policy_get", {})).output;
      } catch (error) {
        if (!isMissingPolicy(error)) throw error;
      }
      if (isEmptyRecord(policy)) {
        section.append(
          el(
            "div",
            { class: "empty", "data-testid": "sales-sdr-policy" },
            el("p", { text: "No SDR policy row was returned for this tenant." }),
          ),
        );
      } else {
        section.append(
          tableBlock(
            "SDR policy",
            ["Policy key", "Threshold", "Channels", "Criteria", "No outbound send", "Version"],
            [
              [
                fieldText(policy, "policy_key"),
                fieldText(policy, "qualification_threshold"),
                fieldText(policy, "allowed_channels"),
                fieldText(policy, "required_criteria"),
                fieldText(policy, "no_outbound_send"),
                fieldText(policy, "version"),
              ],
            ],
            "sales-sdr-policy",
          ),
        );
      }
    } else {
      section.append(
        el("p", {
          class: "field-hint",
          text: "sdr.policy_get is not in this role's manifest; the SDR policy appears when the sales family is granted.",
        }),
      );
    }

    if (canHandovers) {
      const handovers = rows((await ctx.api.invoke("lead.handover_list", { limit: 50 })).output);
      if (handovers.length === 0) {
        section.append(
          el(
            "div",
            { class: "empty", "data-testid": "sales-handovers" },
            el("p", { text: "No lead handover row in this tenant." }),
          ),
        );
      } else {
        section.append(
          tableBlock(
            "Lead handovers",
            ["Handover", "Card", "Score", "Band", "Address", "Owner", "Created"],
            handovers.map((row) => [
              text(row, "handover_id"),
              text(row, "card_id"),
              fieldText(row, "score"),
              text(row, "band"),
              text(row, "address"),
              text(row, "owner_id"),
              text(row, "created_at"),
            ]),
            "sales-handovers",
          ),
        );
      }
    } else {
      section.append(
        el("p", {
          class: "field-hint",
          text: "lead.handover_list is not in this role's manifest; the lead handovers appear when the sales family is granted.",
        }),
      );
    }

    if (canLinks) {
      const links = rows((await ctx.api.invoke("contact.links", { limit: 50 })).output);
      if (links.length === 0) {
        section.append(
          el(
            "div",
            { class: "empty", "data-testid": "sales-contact-links" },
            el("p", { text: "No contact link returned for this tenant." }),
          ),
        );
      } else {
        section.append(
          tableBlock(
            "Contact links",
            ["Contact card", "Company card", "Relation", "Role", "Primary"],
            links.map((row) => [
              text(row, "contact_card_id"),
              text(row, "company_card_id"),
              text(row, "relation"),
              text(row, "role_title"),
              fieldText(row, "is_primary"),
            ]),
            "sales-contact-links",
          ),
        );
      }
    } else {
      section.append(
        el("p", {
          class: "field-hint",
          text: "contact.links is not in this role's manifest; the contact links appear when the sales family is granted.",
        }),
      );
    }
  } catch (error) {
    section.append(ctx.shell.problemPanel(error));
  }
  return { element: section, title };
}
