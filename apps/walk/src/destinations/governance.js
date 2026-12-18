// The Governance & compliance destination (conveyor#2983): the governance and compliance screen
// is the console's surface (`apps/web/src/screens/governance.rs`, `governance.dashboard` and
// `compliance.dashboard`). The walk hosts no second screen and names the console instead.

import { el } from "../dom.js";

/**
 * @returns {Promise<{element: HTMLElement, title: string}>}
 */
export async function render() {
  return {
    element: el(
      "section",
      { class: "destination" },
      el("p", { class: "eyebrow" }, el("a", { href: "/", text: "← Govern & design" })),
      el("h1", { text: "Governance & compliance" }),
      el(
        "div",
        { class: "panel", "data-testid": "governance-planned" },
        el("h2", { text: "Governance and compliance is a web-only surface" }),
        el("p", {
          class: "field-hint",
          text: "The governance and compliance screen lives in the console at /governance (apps/web/src/screens/governance.rs) over the served governance.dashboard and compliance.dashboard read models: boards, policy review dates, obligations and controls, assessments, findings and CAPA, exceptions and waivers, and the compliance calendar. The walk renders this disposition instead of a second screen.",
        }),
      ),
    ),
    title: "Governance & compliance",
  };
}
