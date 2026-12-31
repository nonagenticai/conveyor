// The Programme destination (S1): the programme definition read, with the T10 gates exactly as
// `apps/web` renders them — the benefit profiles, benefits map and tranche reviews are not live.

import { problemText as problemLine } from "../api/problem.js";
import { mapLimit } from "../api/limit.js";
import { el } from "../dom.js";

/** The most seat reads in flight at once: one benefit is one read, and a programme has dozens. */
const SEAT_READS = 6;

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
function int(row, key) {
  const value = row?.[key];
  return typeof value === "number" ? String(value) : "—";
}

/** @param {any} error */
function problemText(error) {
  return error?.problem ? problemLine(error.problem) : String(error?.message ?? error);
}

/** @param {string} detail */
function notYetLive(detail) {
  return el(
    "section",
    { class: "panel" },
    el("h2", { text: "Not yet live — T10" }),
    el("p", { class: "field-hint", text: detail }),
  );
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
    el("p", { class: "eyebrow", text: "Portfolio & plan" }),
    el("h1", { text: "Programme" }),
    el("p", { class: "lede", text: "The programme definition read, from the tenant's rows." }),
    body,
  );

  if (!ctx.hasAction("programmes.list")) {
    body.append(
      notYetLive("The programme definition read is not in this principal's manifest"),
    );
    return { element: section, title: "Programme" };
  }

  // #1031: a failed projects read is not "0 projects". Keep the failure and say so; a zero count
  // is a claim about the record that the client cannot make.
  let projectFailure = null;
  const [programmes, projects] = await Promise.all([
    ctx.api.invoke("programmes.list", { limit: 200 }).then((r) => rows(r.output)),
    ctx.api
      .request("/api/projects?limit=200")
      .then((value) => rows(value))
      .catch((error) => {
        projectFailure = error;
        return [];
      }),
  ]);
  programmes.sort((left, right) => String(left?.name ?? "").localeCompare(String(right?.name ?? "")));
  if (projectFailure) {
    body.append(
      el("p", {
        class: "problem",
        text: "The project read failed; the project counts are not shown.",
      }),
    );
  }

  if (programmes.length === 0) {
    body.append(el("div", { class: "empty" }, el("p", { text: "No programmes in this tenant yet." })));
  } else {
    const table = el("table", { class: "table", "data-testid": "programme-table" });
    table.append(
      el(
        "thead",
        {},
        el(
          "tr",
          {},
          el("th", { text: "Programme" }),
          el("th", { text: "Status" }),
          el("th", { text: "Projects" }),
          el("th", { text: "Owner" }),
          el("th", { text: "Version" }),
        ),
      ),
    );
    const tbody = el("tbody");
    for (const programme of programmes) {
      const id = text(programme, "id");
      const count = projects.filter((project) => text(project, "programme_id") === id).length;
      tbody.append(
        el(
          "tr",
          {},
          el("td", { text: text(programme, "name") }),
          el("td", { text: text(programme, "status") }),
          el("td", { text: projectFailure ? "—" : String(count) }),
          el("td", { text: text(programme, "owner_user_id") }),
          el("td", { text: int(programme, "version") }),
        ),
      );
    }
    table.append(tbody);
    body.append(table);
  }
  if (programmes.length > 0 && ctx.hasAction("benefits.list")) {
    const benefitsBody = el("div", { class: "destination" });
    const select = /** @type {HTMLSelectElement} */ (
      el("select", { "aria-label": "Programme benefits" })
    );
    for (const programme of programmes) {
      select.append(el("option", { value: text(programme, "id"), text: text(programme, "name") }));
    }
    select.value = text(programmes[0], "id");
    body.append(
      el(
        "section",
        {},
        el("h2", { text: "Benefits and their accountable seats" }),
        select,
        benefitsBody,
      ),
    );
    const loadBenefits = async () => {
      benefitsBody.replaceChildren();
      let benefits;
      try {
        benefits = rows((await ctx.api.invoke("benefits.list", { programme_id: select.value })).output);
      } catch (error) {
        benefitsBody.append(
          el("section", { class: "problem", role: "alert" }, el("h2", { text: problemText(error) })),
        );
        return;
      }
      if (benefits.length === 0) {
        benefitsBody.append(
          el("div", { class: "empty" }, el("p", { text: "No benefits on this programme yet." })),
        );
        return;
      }
      const table = el("table", { class: "table", "data-testid": "programme-benefits" });
      table.append(
        el(
          "thead",
          {},
          el(
            "tr",
            {},
            el("th", { text: "Reference" }),
            el("th", { text: "Outcome" }),
            el("th", { text: "Accountable seat" }),
          ),
        ),
      );
      const tbody = el("tbody");
      const canResolve = ctx.hasAction("benefits.accountable_seat");
      const seats = await mapLimit(benefits, SEAT_READS, async (benefit) => {
        if (!canResolve) return "—";
        try {
          const resolved = (
            await ctx.api.invoke("benefits.accountable_seat", { id: text(benefit, "id") })
          ).output;
          return `${text(resolved, "title")} · ${text(resolved, "holder_user_id")} · ${text(resolved, "scope_kind")}`;
        } catch (error) {
          return problemText(error);
        }
      });
      benefits.forEach((benefit, index) => {
        tbody.append(
          el(
            "tr",
            {},
            el("td", { text: text(benefit, "reference") }),
            el("td", { text: text(benefit, "observable_outcome") }),
            el("td", { text: seats[index] }),
          ),
        );
      });
      table.append(tbody);
      benefitsBody.append(table);
    };
    select.addEventListener("change", loadBenefits);
    await loadBenefits();
  }
  body.append(
    notYetLive("The benefits map and the tranche reviews are not rendered here yet"),
  );
  return { element: section, title: "Programme" };
}
