// The Risk destination (conveyor#2965): the risk dashboard, mitigation plan execution and
// mitigation work packages are the console's surface (`apps/web/src/screens/risks.rs`,
// `risks.dashboard`). The walk hosts no second dashboard and names the console instead.

import { el } from "../dom.js";

/**
 * @param {any} ctx
 * @returns {Promise<{element: HTMLElement, title: string}>}
 */
export async function render(_ctx) {
  return {
    element: el(
      "section",
      { class: "destination" },
      el("p", { class: "eyebrow" }, el("a", { href: "/", text: "← Portfolio" })),
      el("h1", { text: "Risk management" }),
      el(
        "div",
        { class: "panel", "data-testid": "risks-planned" },
        el("h2", { text: "The risk dashboard is a web-only surface" }),
        el("p", {
          class: "field-hint",
          text: "The risk dashboard, mitigation plan execution and mitigation work-package flow live in the console at /risks (apps/web/src/screens/risks.rs) over the served risks.dashboard read model: 5x5 inherent/residual exposure, overdue reviews, mitigation progress and linked WBS work packages. The walk renders this disposition instead of a second dashboard.",
        }),
      ),
    ),
    title: "Risk management",
  };
}
