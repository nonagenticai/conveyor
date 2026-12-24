// The Project types destination (S1): `project_requests.list` and the draft → approved
// promotion path, as `apps/web` reads it. The approve sheet is the action's own schema; the
// server's refusal stays verbatim.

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

/**
 * The complete intake sent before `project_requests.approve`.
 *
 * Mirrors `apps/web/src/screens/project_types.rs`: approve takes only the id, so the
 * destination first puts the request at `stage = "proposed"` through
 * `project_requests.update`. Existing intake values are kept; a bare bridge draft takes the
 * vocabulary's conservative defaults (`m` / `unknown` / `off`) with its payload title (else
 * its external ref) as the objective and output.
 * @param {any} row
 * @returns {any}
 */
function approvalIntake(row) {
  const textOf = (value) => (typeof value === "string" && value.trim() !== "" ? value.trim() : undefined);
  const field = (key) => textOf(row?.[key]);
  const payload = row?.payload;
  const payloadField = (key) => textOf(payload?.[key]);
  const objective =
    field("objective") ?? payloadField("title") ?? payloadField("name") ?? field("external_ref") ?? "Project request";
  const outputs = Array.isArray(row?.outputs) && row.outputs.length > 0 ? row.outputs : [objective];
  return {
    id: row?.id,
    objective,
    size_estimate: field("size_estimate") ?? "m",
    complexity: field("complexity") ?? "unknown",
    autonomy: field("autonomy") ?? "off",
    outputs,
    stage: "proposed",
  };
}

/**
 * @param {any} ctx
 * @returns {Promise<{element: HTMLElement, title: string}>}
 */
export async function render(ctx) {
  const body = el("div", { class: "destination" });
  const section = el(
    "section",
    { class: "destination" },
    el("p", { class: "eyebrow", text: "Organisation" }),
    el("h1", { text: "Project types" }),
    el("p", {
      class: "lede",
      text: "The tenant's project requests, from draft to approved and promoted.",
    }),
    body,
  );

  // #1031: an ungranted action is named, not rendered as an empty tenant.
  if (!ctx.hasAction("project_requests.list")) {
    body.append(
      el(
        "div",
        { class: "panel" },
        el("h2", { text: "Not yet live" }),
        el("p", {
          class: "field-hint",
          text: "project_requests.list is not in this principal's manifest",
        }),
      ),
    );
    return { element: section, title: "Project types" };
  }

  async function load() {
    const result = await ctx.api.invoke("project_requests.list", { page: { limit: 50 } });
    const items = rows(result.output);
    body.replaceChildren();
    if (items.length === 0) {
      body.append(
        el("div", { class: "empty" }, el("p", { text: "No project request in this tenant yet." })),
      );
      return;
    }
    const table = el("table", { class: "table", "data-testid": "project-types-table" });
    table.append(
      el(
        "thead",
        {},
        el(
          "tr",
          {},
          el("th", { text: "External ref" }),
          el("th", { text: "Origin" }),
          el("th", { text: "Status" }),
          el("th", { text: "Repository" }),
          el("th", { text: "Project" }),
          el("th", {}),
        ),
      ),
    );
    const tbody = el("tbody");
    for (const row of items) {
      const cells = [
        el("td", { text: text(row, "external_ref") }),
        el("td", { text: text(row, "external_origin") }),
        el("td", { text: text(row, "status") }),
        el("td", { text: text(row, "repository_url") }),
        el("td", { text: text(row, "project_id") }),
        el("td", {}),
      ];
      // #1031: a missing id is not an id; the action must not open with the em dash.
      const id = typeof row?.id === "string" ? row.id : "";
      if (id && text(row, "status") === "draft" && ctx.hasAction("project_requests.approve")) {
        cells[5].append(
          el("button", {
            class: "button ghost",
            type: "button",
            text: "Approve",
            onClick: async () => {
              try {
                await ctx.api.invoke("project_requests.update", approvalIntake(row), {
                  ifMatch: row?.version,
                });
                await load();
              } catch (error) {
                body.append(ctx.shell.problemPanel(error));
                return;
              }
              ctx.shell.openAction("project_requests.approve", {
                title: "Approve project request",
                initial: { id },
                onDone: load,
              });
            },
          }),
        );
      }
      tbody.append(el("tr", {}, ...cells));
    }
    table.append(tbody);
    body.append(table);
  }

  await load();
  return { element: section, title: "Project types" };
}
