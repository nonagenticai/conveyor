// The Portfolio destination (G0's exemplar): `programmes.list` as the app reads it, a create
// sheet with Idempotency-Key, an update sheet with If-Match, and every state the server can
// return. No optimistic mutation: every write refetches (SPEC §5).

import { el, clear } from "../dom.js";
import { ProblemError, problemLine } from "../api/problem.js";
import { retitle, settle, startReads } from "./reads.js";
import { detailUnavailable, notGranted } from "./unavailable.js";

/** The way back from a detail. */
const BACK = { href: "/portfolio", text: "← All programmes" };

/**
 * @typedef {{id: string, name: string, status: string, owner_user_id: string|null,
 *            version: number, created_at: string, updated_at: string}} Programme
 */

/** @param {import("../shell/shell.js").Shell} shell @param {unknown} error */
function problem(shell, error) {
  return shell.problemPanel(error);
}

/**
 * @param {any} ctx
 * @returns {{element: HTMLElement, title: string}}
 */
export function render(ctx) {
  const detailId = ctx.params?.programme_id;
  const entrance = ctx.row?.app === "/";
  return detailId ? detail(ctx, detailId) : list(ctx, entrance);
}

/** @param {any} ctx @param {string} id */
function detail(ctx, id) {
  const section = el("section", { class: "destination" });

  // #1049: the detail read is gated like its list.
  if (!ctx.hasAction("programmes.get")) {
    settle(section);
    return detailUnavailable(section, { back: BACK, title: "Programme", reason: notGranted("programmes.get") });
  }
  // #4582: mount the page and its heading synchronously; the read fills the body when it lands.
  const heading = el("h1", { text: "Programme" });
  const body = el("div", { class: "destination-body" });
  section.append(
    el("p", { class: "eyebrow" }, el("a", { href: "/portfolio", text: "← All programmes" })),
    heading,
    body,
  );
  body.append(el("p", { class: "loading", role: "status", text: "Loading…" }));
  const view = { element: section, title: "Programme" };

  async function load() {
    const result = await ctx.api.invoke("programmes.get", { id });
    const programme = /** @type {Programme} */ (result.output);
    heading.textContent = programme.name;
    retitle(view, programme.name);
    clear(body);
    body.append(
      el("dl", { class: "facts" },
        el("dt", { text: "Status" }), el("dd", { text: programme.status }),
        el("dt", { text: "Owner" }), el("dd", { text: programme.owner_user_id ?? "—" }),
        el("dt", { text: "Version" }), el("dd", { text: String(programme.version) }),
        el("dt", { text: "Updated" }), el("dd", { text: programme.updated_at }),
      ),
    );
    if (ctx.hasAction("programmes.update")) {
      body.append(
        el("button", {
          class: "button",
          type: "button",
          text: "Edit",
          onClick: () =>
            ctx.shell.openAction("programmes.update", {
              title: `Edit ${programme.name}`,
              initial: {
                id: programme.id,
                name: programme.name,
                status: programme.status,
                owner_user_id: programme.owner_user_id ?? undefined,
              },
              ifMatch: programme.version,
              onDone: () => ctx.navigate(`/portfolio/${programme.id}`),
            }),
        }),
      );
    }
  }
  startReads(section, load, (error) => {
    detailUnavailable(section, { back: BACK, title: "Programme", reason: ctx.shell.problemPanel(error) });
  });
  return view;
}

/** @param {any} ctx @param {boolean} entrance */
function list(ctx, entrance) {
  const section = el("section", { class: "destination" });
  const heading = entrance ? "Today" : "Portfolio";
  const status = el("p", { class: "loading", role: "status", text: "Loading programmes…" });
  const body = el("div", { class: "destination-body" });
  const actions = el("div", { class: "destination-actions" });
  if (ctx.hasAction("programmes.create")) {
    actions.append(
      el("button", {
        class: "button primary",
        type: "button",
        text: "New programme",
        onClick: () =>
          ctx.shell.openAction("programmes.create", {
            title: "New programme",
            onDone: load,
          }),
      }),
    );
  }
  if (ctx.hasAction("portfolios.create")) {
    actions.append(
      el("button", {
        class: "button",
        type: "button",
        text: "New portfolio",
        onClick: () =>
          ctx.shell.openAction("portfolios.create", {
            title: "New portfolio",
            onDone: load,
          }),
      }),
    );
  }
  section.append(
    el("p", { class: "eyebrow", text: "Portfolio & plan" }),
    el("h1", { text: heading }),
    el("p", { class: "lede", text: "Programmes the tenant holds. Reads and writes go through the action registry." }),
    actions,
    status,
    body,
  );

  /** @param {Programme} programme */
  function row(programme) {
    const cells = [
      el("td", {}, el("a", { href: `/portfolio/${programme.id}`, text: programme.name })),
      el("td", { text: programme.status }),
      el("td", { text: programme.owner_user_id ?? "—" }),
      el("td", { text: programme.updated_at }),
      el("td", {}),
    ];
    if (ctx.hasAction("programmes.update")) {
      cells[4].append(
        el("button", {
          class: "button ghost",
          type: "button",
          text: "Edit",
          onClick: () =>
            ctx.shell.openAction("programmes.update", {
              title: `Edit ${programme.name}`,
              initial: {
                id: programme.id,
                name: programme.name,
                status: programme.status,
                owner_user_id: programme.owner_user_id ?? undefined,
              },
              ifMatch: programme.version,
              onDone: load,
            }),
        }),
      );
    }
    return el("tr", {}, ...cells);
  }

  async function load() {
    status.textContent = "Loading portfolios…";
    clear(body);
    try {
      // D78: the room lists the tenant's first-class portfolios, and the selected
      // portfolio's programmes and solo projects. The old programme list remains the
      // fallback for a principal whose manifest predates the portfolios family.
      if (ctx.hasAction("portfolios.list")) {
        const portfoliosResult = await ctx.api.invoke("portfolios.list", { limit: 200 });
        const portfolios = Array.isArray(portfoliosResult.output?.items)
          ? portfoliosResult.output.items
          : [];
        status.textContent =
          portfolios.length === 0
            ? ""
            : `${portfolios.length} portfolio${portfolios.length === 1 ? "" : "s"}`;
        if (portfolios.length === 0) {
          body.append(
            el("div", { class: "empty" },
              el("p", { text: "No portfolios yet. This is the empty state, not an error." }),
              ctx.hasAction("portfolios.create")
                ? el("button", {
                    class: "button",
                    type: "button",
                    text: "Create the first portfolio",
                    onClick: () =>
                      ctx.shell.openAction("portfolios.create", {
                        title: "New portfolio",
                        onDone: load,
                      }),
                  })
                : el("p", { class: "field-hint", text: "Your role cannot create portfolios." }),
            ),
          );
          return;
        }

        const members = el("div", { class: "portfolio-members" });
        const select = el(
          "select",
          { class: "select", "aria-label": "Portfolio" },
          ...portfolios.map((portfolio) =>
            el("option", {
              value: portfolio.id,
              text: `${portfolio.name} (${portfolio.key})`,
            }),
          ),
        );

        /** @param {string} id */
        async function loadMembers(id) {
          clear(members);
          members.append(el("p", { class: "loading", text: "Loading members…" }));
          if (!ctx.hasAction("portfolio.in_flight")) {
            clear(members);
            members.append(
              el("p", {
                class: "field-hint",
                text: "portfolio.in_flight is not in this principal's manifest",
              }),
            );
            return;
          }
          try {
            const result = await ctx.api.invoke("portfolio.in_flight", { portfolio_id: id });
            const programmes = Array.isArray(result.output?.programmes)
              ? result.output.programmes
              : [];
            const solo = Array.isArray(result.output?.items) ? result.output.items : [];
            clear(members);
            members.append(
              el("h3", { text: "Programmes" }),
              programmes.length === 0
                ? el("p", { class: "empty", text: "No programmes in this portfolio." })
                : el("table", { class: "table" },
                    el("thead", {},
                      el("tr", {},
                        el("th", { text: "Name" }), el("th", { text: "Status" }),
                        el("th", { text: "Version" }), el("th", { text: "Actions" }),
                      ),
                    ),
                    el("tbody", {},
                      ...programmes.map((programme) => {
                        const cells = [
                          el("td", {}, el("a", { href: `/portfolio/${programme.id}`, text: programme.name })),
                          el("td", { text: programme.status }),
                          el("td", { text: String(programme.version) }),
                          el("td", {}),
                        ];
                        if (ctx.hasAction("programmes.update")) {
                          cells[3].append(
                            el("button", {
                              class: "button ghost",
                              type: "button",
                              text: "Edit",
                              onClick: () =>
                                ctx.shell.openAction("programmes.update", {
                                  title: `Edit ${programme.name}`,
                                  initial: {
                                    id: programme.id,
                                    name: programme.name,
                                    status: programme.status,
                                  },
                                  ifMatch: programme.version,
                                  onDone: load,
                                }),
                            }),
                          );
                        }
                        return el("tr", {}, ...cells);
                      }),
                    ),
                  ),
              el("h3", { text: "Solo projects" }),
              solo.length === 0
                ? el("p", { class: "empty", text: "No solo projects in this portfolio." })
                : el("table", { class: "table" },
                    el("thead", {},
                      el("tr", {}, el("th", { text: "Key" }), el("th", { text: "Project" }), el("th", { text: "Status" }), el("th", { text: "Version" })),
                    ),
                    el("tbody", {},
                      ...solo.map((project) =>
                        el("tr", {},
                          el("td", { class: "mono", text: project.key }),
                          el("td", { text: project.name }),
                          el("td", { text: project.status }),
                          el("td", { text: String(project.version) }),
                        ),
                      ),
                    ),
                  ),
            );
          } catch (error) {
            clear(members);
            members.append(problem(ctx.shell, error));
          }
        }

        select.addEventListener("change", () => {
          void loadMembers(/** @type {HTMLSelectElement} */ (select).value);
        });
        body.append(
          el("h2", { text: "Portfolios" }),
          el("p", {
            class: "field-hint",
            text: "Choose a portfolio to see its programmes and solo projects.",
          }),
          select,
          members,
        );
        await loadMembers(portfolios[0].id);
        return;
      }

      status.textContent = "Loading programmes…";
      const result = await ctx.api.invoke("programmes.list", { limit: 200 });
      const items = Array.isArray(result.output?.items) ? result.output.items : [];
      status.textContent = items.length === 0 ? "" : `${items.length} programme${items.length === 1 ? "" : "s"}`;
      if (items.length === 0) {
        body.append(
          el("div", { class: "empty" },
            el("p", { text: "No programmes yet. This is the empty state, not an error." }),
            ctx.hasAction("programmes.create")
              ? el("button", {
                  class: "button",
                  type: "button",
                  text: "Create the first programme",
                  onClick: () =>
                    ctx.shell.openAction("programmes.create", {
                      title: "New programme",
                      onDone: load,
                    }),
                })
              : el("p", { class: "field-hint", text: "Your role cannot create programmes." }),
          ),
        );
        return;
      }
      body.append(
        el("table", { class: "table" },
          el("thead", {},
            el("tr", {},
              el("th", { text: "Name" }),
              el("th", { text: "Status" }),
              el("th", { text: "Owner" }),
              el("th", { text: "Updated" }),
              el("th", { text: "Actions" }),
            ),
          ),
          el("tbody", {}, ...items.map((item) => row(/** @type {Programme} */ (item)))),
        ),
      );
    } catch (error) {
      status.textContent = "";
      body.append(problem(ctx.shell, error));
      if (error instanceof ProblemError && error.problem.status === 401) {
        // The shell's problem panel carries the sign-in action.
      }
    }
  }

  // #4582: the section and its h1 are already built; the reads fill the body after mount.
  startReads(section, load, (error) => body.append(problem(ctx.shell, error)));
  return { element: section, title: heading };
}
