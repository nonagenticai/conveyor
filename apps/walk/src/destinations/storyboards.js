// The Storyboards destination (conveyor#1804): the ordered storyboard panel board, its
// versions and the per-line voice-over. The list reads `storyboards.list`, the detail reads
// `storyboards.get`; a missing action is the plan gate naming it, never an empty tenant. The
// panel-level edits, approvals and the audition are the console's (`screens/storyboard_review.rs`);
// the walk proves the destination and its two reads.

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

/** @param {any} brief */
function brief(brief) {
  return brief ? `v${brief.version} · ${brief.status}` : "—";
}

/**
 * @param {any} ctx
 * @returns {Promise<{element: HTMLElement, title: string}>}
 */
export async function render(ctx) {
  if (!ctx.hasAction("storyboards.list")) {
    return {
      element: el(
        "section",
        { class: "destination" },
        el("h1", { text: "Storyboards is planned" }),
        el("p", {
          class: "field-hint",
          text: "storyboards.list is not in this role's manifest; the screen appears when the content family is granted.",
        }),
      ),
      title: "Storyboards is planned",
    };
  }
  return ctx.params?.id ? detail(ctx, ctx.params.id) : list(ctx);
}

/** @param {any} ctx */
async function list(ctx) {
  const body = el("div", { class: "destination" });
  const section = el(
    "section",
    { class: "destination" },
    el("p", { class: "eyebrow", text: "Knowledge & memory" }),
    el("h1", { text: "Storyboards" }),
    el("p", {
      class: "lede",
      text: "The tenant's storyboard boards: the ordered scene/panel set, its versions and the reviewer's panel approvals.",
    }),
    body,
  );

  let items = [];
  try {
    const result = await ctx.api.invoke("storyboards.list", { page: { limit: 50 } });
    items = rows(result.output);
  } catch (error) {
    body.append(ctx.shell.problemPanel(error));
    return { element: section, title: "Storyboards" };
  }

  if (items.length === 0) {
    body.append(
      el(
        "div",
        { class: "empty" },
        el("p", {
          text: "No storyboard in this tenant yet. One is created through storyboards.create.",
        }),
      ),
    );
    return { element: section, title: "Storyboards" };
  }

  const table = el("table", { class: "table", "data-testid": "storyboards-library" });
  table.append(
    el(
      "thead",
      {},
      el(
        "tr",
        {},
        el("th", { text: "Key" }),
        el("th", { text: "Title" }),
        el("th", { text: "Draft" }),
        el("th", { text: "Approved" }),
      ),
    ),
  );
  const tbody = el("tbody");
  for (const row of items) {
    const target = row.draft?.id ?? row.approved?.id;
    const key = target
      ? el("a", { href: `/storyboards/${target}`, text: text(row, "key") })
      : el("span", { text: text(row, "key") });
    tbody.append(
      el(
        "tr",
        {},
        el("td", { class: "mono" }, key),
        el("td", { text: text(row, "title") }),
        el("td", { text: brief(row.draft) }),
        el("td", { text: brief(row.approved) }),
      ),
    );
  }
  table.append(tbody);
  body.append(table);
  return { element: section, title: "Storyboards" };
}

/** @param {any} ctx @param {string} id */
async function detail(ctx, id) {
  const section = el("section", { class: "destination" });
  if (!ctx.hasAction("storyboards.get")) {
    section.append(
      el("p", { class: "eyebrow" }, el("a", { href: "/storyboards", text: "← All storyboards" })),
      el(
        "div",
        { class: "panel" },
        el("h2", { text: "Not yet live" }),
        el("p", { class: "field-hint", text: "storyboards.get is not in this principal's manifest" }),
      ),
    );
    return { element: section, title: "Storyboard review" };
  }

  let board;
  try {
    const result = await ctx.api.invoke("storyboards.get", { id });
    board = result.output;
  } catch (error) {
    section.append(
      el("p", { class: "eyebrow" }, el("a", { href: "/storyboards", text: "← All storyboards" })),
      ctx.shell.problemPanel(error),
    );
    return { element: section, title: "Storyboard review" };
  }

  section.append(
    el("p", { class: "eyebrow" }, el("a", { href: "/storyboards", text: "← All storyboards" })),
    el("h1", { text: `${text(board, "title")} · ${text(board, "key")}` }),
    el("p", {
      class: "lede",
      text: `v${num(board, "version")} · ${text(board, "status")} · lock ${num(board, "lock_version")}`,
    }),
  );

  const panels = [];
  for (const scene of board.scenes ?? []) {
    for (const panel of scene.panels ?? []) {
      panels.push({ scene: scene.title, panel });
    }
  }
  const panelTable = el("table", { class: "table", "data-testid": "storyboard-panels" });
  panelTable.append(
    el(
      "thead",
      {},
      el(
        "tr",
        {},
        el("th", { text: "Scene" }),
        el("th", { text: "Panel" }),
        el("th", { text: "Shot" }),
        el("th", { text: "Duration" }),
        el("th", { text: "Approved" }),
      ),
    ),
  );
  const panelBody = el("tbody");
  for (const { scene, panel } of panels) {
    panelBody.append(
      el(
        "tr",
        { "data-panel-id": text(panel, "id") },
        el("td", { text: scene }),
        el("td", { text: text(panel, "action_description") }),
        el("td", { text: `${text(panel, "shot_size")} · ${text(panel, "shot_number")}` }),
        el("td", { text: `${num(panel, "duration_seconds")} s` }),
        el("td", { text: panel.approved_by ? "approved" : "—" }),
      ),
    );
  }
  panelTable.append(panelBody);
  section.append(panelTable);

  const lines = panels.flatMap(({ panel }) => panel.vo_lines ?? []);
  if (lines.length > 0) {
    const lineTable = el("table", { class: "table", "data-testid": "storyboard-vo" });
    lineTable.append(
      el(
        "thead",
        {},
        el(
          "tr",
          {},
          el("th", { text: "Voice-over" }),
          el("th", { text: "Seconds" }),
          el("th", { text: "Voice pack" }),
          el("th", { text: "Speed" }),
        ),
      ),
    );
    const lineBody = el("tbody");
    for (const line of lines) {
      lineBody.append(
        el(
          "tr",
          {},
          el("td", { text: text(line, "text") }),
          el("td", { text: num(line, "seconds") }),
          el("td", { text: text(line, "voice_pack") }),
          el("td", { text: num(line, "speed") }),
        ),
      );
    }
    lineTable.append(lineBody);
    section.append(lineTable);
  }

  // conveyor#2064 P7: the branch list the API carries (#1953); fork/diff/merge stay the console's.
  if (ctx.hasAction("storyboards.branches")) {
    section.append(el("h2", { text: "Branches" }));
    try {
      const result = await ctx.api.invoke("storyboards.branches", { storyboard_id: id });
      const branches = rows(result.output);
      if (branches.length === 0) {
        section.append(
          el("p", {
            class: "field-hint",
            text: "No branch has been forked from this version. Fork, diff and merge are the console's (screens/storyboard_review.rs).",
          }),
        );
      } else {
        const table = el("table", { class: "table", "data-testid": "storyboard-branches" });
        table.append(
          el(
            "thead",
            {},
            el(
              "tr",
              {},
              el("th", { text: "Name" }),
              el("th", { text: "Id" }),
              el("th", { text: "Head" }),
              el("th", { text: "Merged into" }),
            ),
          ),
        );
        const tbody = el("tbody");
        for (const branch of branches) {
          tbody.append(
            el(
              "tr",
              { "data-testid": "storyboard-branch-row" },
              el("td", { text: text(branch, "name") }),
              el("td", { class: "mono", text: text(branch, "id") }),
              el("td", { class: "mono", text: text(branch, "head_storyboard_id") }),
              el("td", { text: text(branch, "merged_into_storyboard_id") }),
            ),
          );
        }
        table.append(tbody);
        section.append(table);
      }
    } catch (error) {
      section.append(ctx.shell.problemPanel(error));
    }
  }

  return { element: section, title: "Storyboard review" };
}
