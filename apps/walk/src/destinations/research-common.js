// Shared helpers for the six research destinations (R10, conveyor#3423): the output rows, the
// action buttons (only the actions this role's manifest carries) and the server-text tables.

import { el } from "../dom.js";

/**
 * The rows of a named array field in an action output.
 * @param {any} output @param {string} key @returns {any[]}
 */
export function rowsOf(output, key) {
  return Array.isArray(output?.[key]) ? output[key] : [];
}

/**
 * @param {any} row @param {string} key @returns {string}
 */
export function text(row, key) {
  const value = row?.[key];
  if (typeof value === "string" && value !== "") return value;
  if (typeof value === "number" || typeof value === "boolean") return String(value);
  return "—";
}

/**
 * @param {any} row @param {string[]} keys @returns {string}
 */
export function firstText(row, keys) {
  for (const key of keys) {
    const value = text(row, key);
    if (value !== "—") return value;
  }
  return "—";
}

/**
 * The action buttons a screen offers: only the actions this role's manifest carries.
 * @param {any} ctx
 * @param {Array<[string, string]>} actions
 * @param {() => Promise<void>|void} onDone
 * @returns {HTMLElement[]}
 */
export function buttons(ctx, actions, onDone) {
  const out = [];
  for (const [name, label] of actions) {
    if (!ctx.hasAction(name)) continue;
    out.push(
      el("button", {
        class: "button",
        type: "button",
        text: label,
        "data-testid": `walk-action-${name}`,
        onClick: () => ctx.shell.openAction(name, { title: label, initial: {}, onDone }),
      }),
    );
  }
  return out;
}

/**
 * A panel table; every cell is server text, never HTML.
 * @param {string} title
 * @param {string[]} labels
 * @param {Array<Array<string>>} bodyRows
 * @param {string} testId
 * @returns {HTMLElement}
 */
export function table(title, labels, bodyRows, testId) {
  const block = el("section", { class: "panel" });
  block.append(el("h2", { text: title }));
  if (bodyRows.length === 0) {
    block.append(el("div", { class: "empty" }, el("p", { text: "No rows." })));
    return block;
  }
  const node = el("table", { class: "table", "data-testid": testId });
  node.append(
    el("thead", {}, el("tr", {}, ...labels.map((label) => el("th", { text: label })))),
  );
  const tbody = el("tbody");
  for (const cells of bodyRows) {
    tbody.append(el("tr", {}, ...cells.map((cell) => el("td", { text: cell }))));
  }
  node.append(tbody);
  block.append(node);
  return block;
}

/**
 * The server's problem verbatim in the problem region.
 * @param {any} error
 * @returns {HTMLElement}
 */
export function problem(error) {
  return el(
    "div",
    { class: "problem", role: "alert" },
    el("p", { text: error?.message || String(error) }),
  );
}

/**
 * Invoke a read and return its output; an action the manifest does not carry is skipped.
 * @param {any} ctx @param {string} name @param {Record<string, unknown>} input
 * @returns {Promise<any>}
 */
export async function call(ctx, name, input) {
  if (!ctx.hasAction(name)) return {};
  const response = await ctx.api.invoke(name, input);
  return response?.output ?? {};
}
