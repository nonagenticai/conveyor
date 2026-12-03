// The RACI matrix (T20 U5, #1182): a row is a subject, a cell is a seat. A second `A` is refused
// by the server, and the form shows the server's own code. Only an approval decides.

import { problemText as problemLine } from "../api/problem.js";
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

/** @param {any} error */
function problemText(error) {
  return error?.problem ? problemLine(error.problem) : String(error?.message ?? error);
}

/**
 * @param {any} ctx
 * @returns {Promise<{element: HTMLElement, title: string}>}
 */
export async function render(ctx) {
  const body = el("div", { class: "destination" });
  const actions = el("div", { class: "destination-actions" });
  const section = el(
    "section",
    { class: "destination" },
    el("p", { class: "eyebrow", text: "Organisation" }),
    el("h1", { text: "RACI" }),
    el("p", {
      class: "lede",
      text: "A row is a subject, a cell is a seat. The letters assign; only an approval decides.",
    }),
    actions,
    body,
  );

  if (!ctx.hasAction("raci.matrix")) {
    body.append(
      el(
        "section",
        { class: "panel" },
        el("h2", { text: "Not yet live" }),
        el("p", {
          class: "field-hint",
          text: "The RACI matrix is not in this principal's manifest.",
        }),
      ),
    );
    return { element: section, title: "RACI" };
  }

  async function load() {
    let matrix;
    let assignments;
    let seats;
    try {
      const [matrixResult, assignmentsResult, seatsResult] = await Promise.all([
        ctx.api.invoke("raci.matrix", {}),
        ctx.hasAction("raci.list")
          ? ctx.api.invoke("raci.list", {})
          : Promise.resolve({ output: [] }),
        ctx.hasAction("positions.list")
          ? ctx.api.invoke("positions.list", {})
          : Promise.resolve({ output: [] }),
      ]);
      matrix = matrixResult.output;
      assignments = rows(assignmentsResult.output);
      seats = rows(seatsResult.output);
    } catch (error) {
      body.replaceChildren(
        el("section", { class: "problem", role: "alert" }, el("h2", { text: problemText(error) })),
      );
      return;
    }

    actions.replaceChildren();
    if (ctx.hasAction("raci.assign")) {
      actions.append(
        el("button", {
          class: "button",
          type: "button",
          text: "Assign a RACI letter",
          onClick: () =>
            ctx.shell.openAction("raci.assign", {
              title: "Assign a RACI letter",
              onDone: load,
            }),
        }),
      );
    }

    const positions = matrix?.positions ?? [];
    const matrixRows = matrix?.rows ?? [];
    body.replaceChildren();
    if (matrix?.sole_holder === true) {
      body.append(
        el("p", {
          class: "field-hint",
          text: "Sole-holder mode: this tenant has one human member, so two seats may share that holder as R and A.",
        }),
      );
    }
    if (matrixRows.length === 0) {
      body.append(
        el("div", { class: "empty" }, el("p", { text: "No RACI assignments in this tenant yet." })),
      );
    } else {
      const table = el("table", { class: "table", "data-testid": "raci-matrix" });
      table.append(
        el(
          "thead",
          {},
          el(
            "tr",
            {},
            el("th", { text: "Subject" }),
            ...positions.map((seat) => el("th", { text: text(seat, "title") })),
          ),
        ),
      );
      const tbody = el("tbody");
      for (const row of matrixRows) {
        const tr = el("tr", {}, el("td", { text: `${text(row, "subject_kind")} ${text(row, "subject_id")}` }));
        for (const seat of positions) {
          const letters = (row.cells ?? [])
            .filter((cell) => text(cell, "position_id") === text(seat, "position_id"))
            .map((cell) => text(cell, "letter"))
            .join(" ");
          tr.append(el("td", { text: letters }));
        }
        tbody.append(tr);
      }
      table.append(tbody);
      body.append(table);
    }

    if (assignments.length > 0) {
      const table = el("table", { class: "table", "data-testid": "raci-assignments" });
      table.append(
        el(
          "thead",
          {},
          el(
            "tr",
            {},
            el("th", { text: "Subject" }),
            el("th", { text: "Letter" }),
            el("th", { text: "Seat" }),
            el("th", { text: "Version" }),
            el("th", {}),
          ),
        ),
      );
      const tbody = el("tbody");
      for (const row of assignments) {
        const id = text(row, "id");
        const version = typeof row?.version === "number" ? row.version : 0;
        tbody.append(
          el(
            "tr",
            {},
            el("td", { text: `${text(row, "subject_kind")} ${text(row, "subject_id")}` }),
            el("td", { text: text(row, "letter") }),
            el("td", { text: text(row, "position_id") }),
            el("td", { text: String(version) }),
            el(
              "td",
              {},
              el("button", {
                class: "button",
                type: "button",
                text: "Revoke",
                onClick: async () => {
                  try {
                    await ctx.api.invoke("raci.revoke", { id, version });
                    await load();
                  } catch (error) {
                    body.prepend(
                      el("p", {
                        class: "problem",
                        role: "alert",
                        text: problemText(error),
                      }),
                    );
                  }
                },
              }),
            ),
          ),
        );
      }
      table.append(tbody);
      body.append(table);
    }
  }

  await load();
  return { element: section, title: "RACI" };
}
