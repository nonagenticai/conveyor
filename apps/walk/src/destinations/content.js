// CONTENT WP5 (conveyor#2945): the content workbench is the console's /content screen
// (`apps/web/src/screens/content.rs`), reading `content.page_list` and `content.page_get`.
// The walk hosts no second workbench and names the console instead.

import { el } from "../dom.js";

/**
 * @returns {Promise<{element: HTMLElement, title: string}>}
 */
export async function render() {
  return {
    element: el(
      "section",
      { class: "destination" },
      el("p", { class: "eyebrow" }, el("a", { href: "/", text: "← Portfolio" })),
      el("h1", { text: "Content workbench" }),
      el(
        "div",
        { class: "panel", "data-testid": "content-planned" },
        el("h2", { text: "The content workbench is a web console surface" }),
        el("p", {
          class: "field-hint",
          text: "The content workbench lives in the console at /content (apps/web/src/screens/content.rs) over the served content.page_list and content.page_get reads: spec status, deterministic check findings, QA report references and the delivery state or PR link. The walk renders this disposition instead of a second workbench.",
        }),
      ),
    ),
    title: "Content workbench",
  };
}
