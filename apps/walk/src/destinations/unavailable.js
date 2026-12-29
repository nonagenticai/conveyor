// The one "detail not available" state (#4371). A detail page that cannot show its record still
// is a page: it keeps its way back, its h1 and the server's own words. Each destination used to
// assemble this by hand, and most of them left the h1 out.

import { el } from "../dom.js";

/**
 * The panel for a detail read the principal's manifest does not carry (#1049).
 * @param {string} action
 * @returns {HTMLElement}
 */
export function notGranted(action) {
  return el("div", { class: "panel" },
    el("h2", { text: "Not yet live" }),
    el("p", { class: "field-hint", text: `${action} is not in this principal's manifest` }),
  );
}

/**
 * Replace everything in `section` with the back link, the page's h1 and the reason. `reason` is
 * `ctx.shell.problemPanel(error)` for a refused read, `notGranted(action)` for a missing grant,
 * or the destination's own empty state.
 * @param {HTMLElement} section
 * @param {{back: {href: string, text: string}, title: string, reason: HTMLElement}} options
 * @returns {{element: HTMLElement, title: string}}
 */
export function detailUnavailable(section, { back, title, reason }) {
  section.replaceChildren(
    el("p", { class: "eyebrow" }, el("a", { href: back.href, text: back.text })),
    el("h1", { text: title }),
    reason,
  );
  return { element: section, title };
}
