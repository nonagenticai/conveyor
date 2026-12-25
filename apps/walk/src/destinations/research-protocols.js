// The Research protocols destination (R10, conveyor#3423): the protocol register and the
// profile/protocol actions the role's manifest carries.

import { el } from "../dom.js";
import { buttons, call, problem, rowsOf, table, text } from "./research-common.js";

/** @type {Array<[string, string]>} */
const ACTIONS = [
  ["research.profile_create", "New profile"],
  ["research.profile_version", "Profile version"],
  ["research.profile_activate", "Activate profile"],
  ["research.profile_get", "Profile detail"],
  ["research.profile_pin", "Pin profile to project"],
  ["research.pack_install", "Install capability pack"],
  ["research.pack_get", "Capability pack detail"],
  ["research.protocol_create", "New protocol"],
  ["research.protocol_version", "Protocol version"],
  ["research.protocol_lock", "Lock protocol version"],
];

/**
 * @param {any} ctx
 * @returns {Promise<{element: HTMLElement, title: string}>}
 */
export async function render(ctx) {
  const actions = el("div", { class: "destination-actions" });
  const status = el("p", { class: "loading", role: "status" });
  const body = el("div", { class: "destination-body" });
  const section = el(
    "section",
    { class: "destination", "data-testid": "walk-research-protocols" },
    el("p", { class: "eyebrow", text: "Research" }),
    el("h1", { text: "Research protocols" }),
    el("p", {
      class: "lede",
      text: "The field-neutral protocol and profile register: profile versions pinned to projects and protocols locked before screening.",
    }),
    actions,
    status,
    body,
  );
  async function load() {
    status.textContent = "Loading the protocols…";
    actions.replaceChildren(...buttons(ctx, ACTIONS, load));
    body.replaceChildren();
    try {
      const output = await call(ctx, "research.protocol_list", { limit: 200 });
      status.textContent = "";
      const rows = rowsOf(output, "protocols").map((row) => [
        text(row, "title"),
        text(row, "key"),
        text(row, "status"),
        text(row, "updated_at"),
      ]);
      body.append(
        table("Protocols", ["Title", "Key", "Status", "Updated"], rows, "walk-research-protocols-table"),
      );
      if (ctx.hasAction("research.pack_list")) {
        const packs = await call(ctx, "research.pack_list", {});
        const packRows = rowsOf(packs, "packs").map((row) => [
          text(row, "key"),
          text(row, "name"),
          text(row, "installed_at"),
        ]);
        body.append(
          table(
            "Capability packs",
            ["Key", "Pack", "Installed"],
            packRows,
            "walk-research-protocols-packs-table",
          ),
        );
      }
    } catch (error) {
      status.textContent = "";
      body.append(problem(error));
    }
  }
  if (!ctx.hasAction("research.protocol_list")) {
    section.append(
      el(
        "div",
        { class: "empty" },
        el("p", { text: "research.protocol_list is not in this role's manifest." }),
      ),
    );
    return { element: section, title: "Research protocols" };
  }
  await load();
  return { element: section, title: "Research protocols" };
}
