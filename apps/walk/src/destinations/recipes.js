// The Prompt recipes destination (#1466): the catalogue the app's /recipes screen manages.
// A version is immutable and its lifecycle is the gate (create -> draft, activate, retire); the
// walk shows the catalogue and its statuses, and the writes stay in the console, so parity is
// the read the operator can see in both clients.

import { el } from "../dom.js";

/** @param {any} value @returns {any[]} */
function rows(value) {
  if (Array.isArray(value?.items)) return value.items;
  return Array.isArray(value) ? value : [];
}

/** @param {any} row @param {string} key */
function text(row, key) {
  const value = row?.[key];
  return typeof value === "string" && value !== "" ? value : "—";
}

/** @param {any} row @param {string} key */
function num(row, key) {
  const value = row?.[key];
  return typeof value === "number" ? String(value) : "—";
}

/** @param {string} title @param {string[]} labels @param {Array<Array<Node|string>>} bodyRows @param {string} testId */
function table(title, labels, bodyRows, testId) {
  const block = el("section", {}, el("h2", { text: title }));
  const node = el("table", { class: "table", "data-testid": testId });
  node.append(el("thead", {}, el("tr", {}, ...labels.map((label) => el("th", { text: label })))));
  const tbody = el("tbody");
  for (const cells of bodyRows) {
    tbody.append(
      el(
        "tr",
        {},
        ...cells.map((cell) =>
          cell instanceof Node ? el("td", {}, cell) : el("td", { text: String(cell) }),
        ),
      ),
    );
  }
  node.append(tbody);
  block.append(node);
  return block;
}

/** @returns {{element: HTMLElement, title: string}} */
function planned() {
  return {
    element: el(
      "section",
      { class: "destination" },
      el("h1", { text: "Prompt recipes are planned" }),
      el("p", {
        class: "field-hint",
        text: "prompt_recipes.list is not in this role's manifest; the screen appears when the recipe family is granted.",
      }),
    ),
    title: "Prompt recipes are planned",
  };
}

/**
 * @param {any} ctx
 * @returns {Promise<{element: HTMLElement, title: string}>}
 */
export async function render(ctx) {
  if (!ctx.hasAction("prompt_recipes.list")) return planned();

  const section = el("section", { class: "destination" });
  const status = el("p", { class: "loading", role: "status", text: "Loading prompt recipes…" });
  const body = el("div", { class: "destination-body" });
  section.append(
    el("p", { class: "eyebrow", text: "Measure & improve" }),
    el("h1", { text: "Prompt recipes" }),
    el("p", {
      class: "lede",
      text: "A recipe holds the sections one prompt compiles. A version is immutable: create lands a draft, activate pins it for new runs, and retire keeps its history.",
    }),
    status,
    body,
  );

  try {
    const result = await ctx.api.invoke("prompt_recipes.list", { limit: 100 });
    const recipes = rows(result.output);
    status.textContent =
      recipes.length === 0 ? "" : `${recipes.length} recipe version${recipes.length === 1 ? "" : "s"}`;
    if (recipes.length === 0) {
      body.append(
        el(
          "div",
          { class: "empty" },
          el("p", { text: "No recipe has been created in this tenant yet." }),
        ),
      );
    } else {
      body.append(
        table(
          "Versions",
          ["Recipe", "Ver", "Title", "Status", "Updated"],
          recipes.map((recipe) => [
            text(recipe, "key"),
            num(recipe, "version"),
            text(recipe, "title"),
            text(recipe, "status"),
            text(recipe, "updated_at"),
          ]),
          "prompt-recipes",
        ),
      );
    }
  } catch (error) {
    status.textContent = "";
    body.append(ctx.shell.problemPanel(error));
  }

  return { element: section, title: "Prompt recipes" };
}
