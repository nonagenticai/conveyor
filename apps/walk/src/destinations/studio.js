// The Studio destination (conveyor#1814): the content tool bench. `/studio` lists the nine
// panes and their grant state; `/studio/:tool` opens one pane. The screen's only reads are the
// transcript/design panes' `documents.list`; the pane submit forms and the edits are the
// console's (`apps/web/src/screens/studio/*.rs`). A manifest with none of the pane actions is
// the plan gate naming them, never an empty bench.

import { el } from "../dom.js";

// Mirrors apps/web/src/screens/studio/shell.rs `PANES`: slug, label, the actions that open it.
/** @type {Array<[string, string, string[]]>} */
const PANES = [
  ["voice", "Voice", ["produce.speech"]],
  ["transcribe", "Transcript", ["media.transcribe"]],
  ["captions", "Captions", ["media.captions"]],
  ["music", "Music", ["music.register", "music.list", "music.attach"]],
  ["record", "Recording", ["media.record_browser", "media.run_gherkin"]],
  ["design", "Web design", ["produce.redesign"]],
  ["decks", "Decks", ["decks.render"]],
  [
    "video",
    "Video",
    [
      "media.produce_video",
      "media.compile_video",
      "media.thumbnail",
      "media.probe_video",
    ],
  ],
  ["reviews", "Reviews", ["review.inbox"]],
  ["blueprints", "Blueprints", ["produce.blueprints", "produce.run"]],
];

/** @param {any} ctx @param {string[]} actions */
function granted(ctx, actions) {
  return actions.some((name) => ctx.hasAction(name));
}

/** @param {any} ctx */
function anyGranted(ctx) {
  return PANES.some(([, , actions]) => granted(ctx, actions));
}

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

/**
 * @param {any} ctx
 * @returns {Promise<{element: HTMLElement, title: string}>}
 */
export async function render(ctx) {
  // M5V W4: the video editor is the console's surface; the walk mirrors the route as an
  // honest planned state instead of pretending to host a timeline.
  if (ctx.params?.card_id) {
    return editor();
  }
  if (!anyGranted(ctx)) {
    return {
      element: el(
        "section",
        { class: "destination" },
        el("h1", { text: "The content studio is not in this role's manifest" }),
        el("p", {
          class: "field-hint",
          text: "None of produce.speech, media.transcribe, media.captions, music.register, media.record_browser, produce.redesign, decks.render, media.produce_video or review.inbox is granted to this role. The panes appear when one of them is.",
        }),
      ),
      title: "Content studio",
    };
  }
  const tool = ctx.params?.tool ?? "";
  return tool ? detail(ctx, tool) : list(ctx);
}

/** @param {any} ctx */
function list(ctx) {
  const nav = el(
    "nav",
    { class: "filterbar", "aria-label": "Content studio panes", "data-testid": "studio-tabs" },
    el("a", { class: "btn small", href: "/studio", text: "Overview" }),
  );
  const tbody = el("tbody");
  for (const [slug, label, actions] of PANES) {
    const available = granted(ctx, actions);
    nav.append(
      el(
        "a",
        {
          class: "btn small",
          href: `/studio/${slug}`,
          "data-testid": `studio-tab-${slug}`,
          "aria-disabled": (!available).toString(),
        },
        available ? label : `${label} (unavailable)`,
      ),
    );
    tbody.append(
      el(
        "tr",
        {},
        el("td", {}, el("a", { class: "link", href: `/studio/${slug}`, text: label })),
        el("td", { class: "mono", text: actions.join(", ") }),
        el("td", {}, el("span", {
          class: available ? "pill ok" : "pill",
          text: available ? "granted" : "not in this role's manifest",
        })),
      ),
    );
  }
  return {
    element: el(
      "section",
      { class: "destination" },
      el("p", { class: "eyebrow", text: "Procedures & authoring" }),
      el("h1", { text: "Content studio" }),
      el("p", {
        class: "lede",
        text: "One bench over the content actions: speech, transcription, captions, music, browser recording, site redesign, decks, video and review. The panes open from the action console; an absent action or an unconfigured service is named, never simulated.",
      }),
      nav,
      el(
        "table",
        { class: "table", "data-testid": "studio-overview" },
        el("thead", {}, el(
          "tr",
          {},
          el("th", { text: "Pane" }),
          el("th", { text: "Action" }),
          el("th", { text: "State" }),
        )),
        tbody,
      ),
    ),
    title: "Content studio",
  };
}

/**
 * The video editor route (conveyor#1749 W4) is a web-only surface: the timeline, media bin,
 * inspector, captions and mixer are `apps/web/src/screens/studio/editor/**`. The walk hosts no
 * editing surface and never invents one; the census maps the route and this panel names the
 * console.
 * @returns {{element: HTMLElement, title: string}}
 */
function editor() {
  return {
    element: el(
      "section",
      { class: "destination" },
      el("p", { class: "eyebrow" }, el("a", { href: "/studio", text: "← Content studio" })),
      el("h1", { text: "Video editor" }),
      el(
        "div",
        { class: "panel", "data-testid": "studio-editor-planned" },
        el("h2", { text: "The video editor is a web-only surface" }),
        el("p", {
          class: "field-hint",
          text: "The M5V editor (project, multi-track timeline, media bin, clip inspector, captions and audio mixer) is the console's apps/web surface at /studio/edit/<card_id>. The walk hosts no editing surface, so this route renders the disposition instead of a second editor.",
        }),
      ),
    ),
    title: "Video editor",
  };
}

/** @param {any} ctx @param {string} tool */
async function detail(ctx, tool) {
  const pane = PANES.find(([slug]) => slug === tool);
  const section = el(
    "section",
    { class: "destination" },
    el("p", { class: "eyebrow" }, el("a", { href: "/studio", text: "← Content studio" })),
    el("h1", { text: pane ? pane[1] : "Content studio" }),
  );

  if (!pane) {
    section.append(
      el(
        "div",
        { class: "panel" },
        el("h2", { text: `No pane "${tool}"` }),
        el("p", {
          class: "field-hint",
          text: "The Studio has voice, transcribe, captions, music, record, design, decks, video, reviews and blueprints panes.",
        }),
      ),
    );
    return { element: section, title: "Content studio" };
  }

  if (!granted(ctx, pane[2])) {
    section.append(
      el(
        "div",
        { class: "panel" },
        el("h2", { text: `${pane[1]} is planned` }),
        el("p", {
          class: "field-hint",
          text: `${pane[2].join(", ")} is not in this role's manifest; the pane appears when one of them is granted.`,
        }),
      ),
    );
    return { element: section, title: pane[1] };
  }

  if (tool === "transcribe") {
    await transcribe(ctx, section);
  } else if (tool === "blueprints") {
    await blueprints(ctx, section);
  } else {
    section.append(
      el(
        "div",
        { class: "panel" },
        el("h2", { text: pane[1] }),
        el("p", {
          class: "field-hint",
          text: `This pane runs ${pane[2].join(", ")}; the submit form is the console's (apps/web/src/screens/studio/${tool}.rs).`,
        }),
      ),
    );
  }
  return { element: section, title: pane[1] };
}

/** The blueprints pane's read: the sixteen committed production blueprints (conveyor#2064). */
async function blueprints(ctx, section) {
  let catalogue;
  try {
    catalogue = (await ctx.api.invoke("produce.blueprints", {})).output;
  } catch (error) {
    section.append(ctx.shell.problemPanel(error));
    return;
  }
  const list = Array.isArray(catalogue?.blueprints) ? catalogue.blueprints : [];
  if (list.length === 0) {
    section.append(
      el("div", { class: "empty" }, el("p", { text: "No blueprint is committed in this build." })),
    );
    return;
  }
  const tbody = el("tbody");
  for (const blueprint of list) {
    const phases = Array.isArray(blueprint.phases) ? blueprint.phases : [];
    tbody.append(
      el(
        "tr",
        { "data-testid": `studio-blueprints-row-${text(blueprint, "key")}` },
        el("td", { class: "mono", text: text(blueprint, "key") }),
        el("td", { text: text(blueprint, "title") }),
        el("td", { text: text(blueprint, "family") }),
        el("td", {
          class: "mono",
          text: phases.map((phase) => `${text(phase, "id")} → ${text(phase, "action")}`).join(", "),
        }),
      ),
    );
  }
  section.append(
    el("p", {
      class: "field-hint",
      text: "Starting a run supplies one input per phase; the start form is the console's (apps/web/src/screens/studio/blueprints.rs).",
    }),
    el(
      "table",
      { class: "table", "data-testid": "studio-blueprints" },
      el(
        "thead",
        {},
        el(
          "tr",
          {},
          el("th", { text: "Blueprint" }),
          el("th", { text: "Title" }),
          el("th", { text: "Family" }),
          el("th", { text: "Phases" }),
        ),
      ),
      tbody,
    ),
  );
}

/** The transcript pane's only read: `documents.list`, the stored-document selector. */
async function transcribe(ctx, section) {
  if (!ctx.hasAction("documents.list")) {
    section.append(
      el("p", {
        class: "muted",
        role: "note",
        "data-testid": "studio-transcribe-no-list",
        text: "documents.list is not in this role's manifest, so there is no document to choose.",
      }),
    );
    return;
  }
  let items = [];
  try {
    const result = await ctx.api.invoke("documents.list", { page: { limit: 100 } });
    items = rows(result.output);
  } catch (error) {
    section.append(ctx.shell.problemPanel(error));
    return;
  }
  if (items.length === 0) {
    section.append(
      el(
        "div",
        { class: "empty" },
        el("p", {
          text: "No document in this tenant yet. documents.create (or a media action) stores one; a transcript needs a stored audio document to read.",
        }),
      ),
    );
    return;
  }
  const select = el(
    "select",
    { "data-testid": "studio-transcribe-document" },
    el("option", { value: "", text: "Choose a stored document…" }),
  );
  for (const row of items) {
    select.append(
      el("option", {
        value: text(row, "id"),
        text: `${text(row, "title")} (${text(row, "content_type")})`,
      }),
    );
  }
  section.append(
    el("div", { class: "toolbar" }, el("label", { class: "field" }, el("span", { text: "Audio document" }), select)),
  );
}
