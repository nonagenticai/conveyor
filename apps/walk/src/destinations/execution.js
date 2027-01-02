// The Execution destination (S1): the tenant's live presence, its runs, the selected run's
// steps, gates and tools, and the stop/nudge controls a live run offers — as `apps/web` reads
// them. Presence is the P1 projection (conveyor#1259): a computed read over the run and its
// lease, streamed as a pointer; the controls are never optimistic and the server's refusal is
// shown verbatim.

import { el } from "../dom.js";
import { streamSse } from "../api/events.js";
import { startReads } from "./reads.js";

/** The statuses in which `runs.cancel` accepts a stop; the same live set the run screen uses. */
export const LIVE_RUN_STATUSES = new Set(["queued", "running", "waiting_approval"]);

/** The tenant config's documented default when `presence.long_running_seconds` is not set. */
export const DEFAULT_LONG_RUNNING_SECONDS = 600;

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

/** @param {string} value */
function short(value) {
  return value === "—" || value.length <= 8 ? value : value.slice(0, 8);
}

/** @param {string} title @param {string[]} labels @param {Array<Array<string|Node>>} body @param {string} testId */
function table(title, labels, body, testId) {
  const block = el("section", {}, el("h2", { text: title }));
  const node = el("table", { class: "table", "data-testid": testId });
  node.append(el("thead", {}, el("tr", {}, ...labels.map((label) => el("th", { text: label })))));
  const tbody = el("tbody");
  for (const cells of body) {
    tbody.append(
      el(
        "tr",
        {},
        ...cells.map((cell) =>
          cell instanceof Node ? el("td", {}, cell) : el("td", { text: cell }),
        ),
      ),
    );
  }
  node.append(tbody);
  block.append(node);
  return block;
}

// ── the presence projection (P1 §1–§2) ───────────────────────────────────────────────────────

/**
 * The tenant-wide presence topic: `presence:<tenant>`.
 * @param {unknown} tenantId
 * @returns {string}
 */
export function presenceTopic(tenantId) {
  return typeof tenantId === "string" && tenantId !== "" ? `presence:${tenantId}` : "";
}

/**
 * The long-running threshold from the tenant settings document. The document is the source; the
 * default applies only when the document exists and names no threshold. A settings document that
 * could not be read answers null, and the panel shows no badge rather than inventing one.
 * @param {any} settings
 * @returns {number|null}
 */
export function longRunningSeconds(settings) {
  if (settings === null || typeof settings !== "object") return null;
  const value = settings.presence?.long_running_seconds;
  if (typeof value === "number" && Number.isFinite(value) && value > 0) return Math.trunc(value);
  return DEFAULT_LONG_RUNNING_SECONDS;
}

/**
 * Whether a presence item's run has outlived the tenant's threshold.
 * @param {any} item @param {number|null} thresholdSeconds @param {number} [now]
 * @returns {boolean}
 */
export function isLongRunning(item, thresholdSeconds, now = Date.now()) {
  if (typeof thresholdSeconds !== "number" || !Number.isFinite(thresholdSeconds)) return false;
  const started = Date.parse(item?.started_at);
  return Number.isFinite(started) && now - started > thresholdSeconds * 1000;
}

/**
 * A presence item's label: `working` when the run is running with an unexpired lease, otherwise
 * the server's own status (a queued or waiting run says so; it is never reported as idle).
 * @param {any} item
 * @returns {string}
 */
export function presenceLabel(item) {
  if (item?.working === true) return "working";
  return text(item, "status");
}

/**
 * The presence item for a run, or null when the read lists none.
 * @param {any[]} items @param {string} runId
 * @returns {any|null}
 */
export function presenceForRun(items, runId) {
  if (!Array.isArray(items) || typeof runId !== "string" || runId === "") return null;
  return items.find((item) => item?.run_id === runId) ?? null;
}

/**
 * The control set a run offers: a live run offers stop and nudge only when the manifest grants
 * the action. A finished run offers neither.
 * @param {any} run @param {(name: string) => boolean} hasAction
 * @returns {{live: boolean, stop: boolean, nudge: boolean}}
 */
export function runControls(run, hasAction) {
  const status = typeof run?.status === "string" ? run.status : "";
  const live = LIVE_RUN_STATUSES.has(status);
  return {
    live,
    stop: live && hasAction("runs.cancel"),
    nudge: live && hasAction("runs.nudge"),
  };
}

/**
 * `runs.nudge` takes `{run_id, message}`; the sheet opens with only the run it was opened from.
 * @param {string} runId
 * @returns {{run_id: string}}
 */
export function nudgeInitial(runId) {
  return { run_id: runId };
}

/**
 * The `run_id` a presence pointer names. A frame that is not JSON or names no run answers "".
 * @param {unknown} data
 * @returns {string}
 */
export function presenceRunId(data) {
  if (typeof data !== "string" || data === "") return "";
  try {
    const value = JSON.parse(data);
    return typeof value?.run_id === "string" ? value.run_id : "";
  } catch {
    return "";
  }
}

/**
 * Collapse a burst of refresh requests into at most one run in flight plus one follow-up with
 * the latest value. A stream connect replays the topic's history frame by frame (up to 500
 * events a page), and every replayed frame is a pointer to the same current state; reading once
 * per frame flooded the browser's per-host connection pool and delayed the next navigation past
 * its ceiling (#4790). The follow-up read after the burst is the projection the page shows.
 * @param {(value: any) => unknown | Promise<unknown>} task
 * @returns {(value: any) => void}
 */
export function coalesceRefresh(task) {
  let running = false;
  let queued = false;
  /** @type {any} */
  let latest;
  const drain = async () => {
    running = true;
    try {
      do {
        queued = false;
        const value = latest;
        try {
          await task(value);
        } catch (error) {
          console.error("the presence refresh could not complete", error);
        }
      } while (queued);
    } finally {
      running = false;
    }
  };
  return (value) => {
    latest = value;
    if (running) {
      queued = true;
      return;
    }
    void drain();
  };
}

/**
 * Subscribe to the presence topic and re-read the projection on a transition. The frame is
 * a pointer, never the projection: a client that misses transitions re-reads `presence.list`
 * (P1 §2). The connection state is shown, not silent.
 * @param {any} ctx @param {HTMLElement} root @param {string} topic
 * @param {{onState: (state: "connected"|"reconnecting") => void,
 *          onRefresh: (runId: string) => void}} handlers
 */
function subscribePresence(ctx, root, topic, handlers) {
  const controller = new AbortController();
  const timer = setInterval(() => {
    if (!root.isConnected) {
      controller.abort();
      clearInterval(timer);
    }
  }, 1000);
  let lastId = "";
  void (async () => {
    let backoff = 1000;
    while (!controller.signal.aborted) {
      try {
        await streamSse(`/api/events?topics=${encodeURIComponent(topic)}`, {
          headers: {
            ...(ctx.api.auth?.headers?.() ?? {}),
            ...(lastId ? { "last-event-id": lastId } : {}),
          },
          signal: controller.signal,
          onFrame: (frame) => {
            if (frame.id) lastId = frame.id;
            handlers.onState("connected");
            if (
              frame.event === "resync" ||
              frame.event.startsWith("presence") ||
              frame.event.startsWith("run.")
            ) {
              handlers.onRefresh(presenceRunId(frame.data));
            }
          },
        });
        backoff = 1000;
      } catch {
        if (controller.signal.aborted) break;
        handlers.onState("reconnecting");
      }
      await new Promise((resolve) => setTimeout(resolve, backoff));
      backoff = Math.min(backoff * 2, 15000);
    }
    clearInterval(timer);
  })();
}

/**
 * @param {any} ctx
 * @returns {{element: HTMLElement, title: string}}
 */
export function render(ctx) {
  const list = el("div", { class: "destination" });
  const detail = el("div", { class: "destination" });
  const presence = el("div", { class: "destination" });
  const section = el(
    "section",
    { class: "destination" },
    el("p", { class: "eyebrow", text: "Portfolio & plan" }),
    el("h1", { text: "Execution room" }),
    el("p", {
      class: "lede",
      text: "The tenant's live presence and runs, with the selected run's steps, gates and tool ledger.",
    }),
    presence,
    list,
    detail,
  );

  const topic = presenceTopic(
    ctx?.auth?.me?.active_tenant?.tenant_id ?? ctx?.auth?.tenant ?? "",
  );
  const streamNote = el("p", {
    class: "field-hint",
    role: "status",
    "data-testid": "execution-presence-stream",
    text: topic === "" ? "Live updates: no tenant in the session." : `Live updates: ${topic} · connecting…`,
  });
  const streamState = {
    /** @param {"connected"|"reconnecting"} state */
    note(state) {
      streamNote.textContent =
        state === "connected"
          ? `Live updates: ${topic} · connected.`
          : `Live updates: ${topic} · reconnecting…`;
    },
  };

  /** @type {any[]} */
  let presenceItems = [];
  /** @type {any} */
  let presenceError = null;
  /** @type {number|null} */
  let presenceThreshold = null;
  /** @type {string|null} */
  let selectedRunId = null;

  function renderPresencePanel() {
    presence.replaceChildren();
    const block = el(
      "section",
      { class: "panel", "data-testid": "execution-presence-panel" },
      el("h2", { text: "Who is working" }),
      streamNote,
    );
    if (presenceError) {
      block.append(ctx.shell.problemPanel(presenceError));
    } else if (presenceItems.length === 0) {
      block.append(el("div", { class: "empty" }, el("p", { text: "No live run in this tenant." })));
    } else {
      block.append(
        table(
          "Live runs",
          ["Agent", "Run", "Card", "Executor", "Status", "Working", "Started", "Lease until"],
          presenceItems.map((item) => [
            el(
              "span",
              {},
              el("span", { text: text(item, "agent") }),
              isLongRunning(item, presenceThreshold)
                ? el("span", { class: "pill run", text: "long-running" })
                : null,
            ),
            short(text(item, "run_id")),
            short(text(item, "card_id")),
            text(item, "executor_kind"),
            text(item, "status"),
            el("span", {
              class: item?.working === true ? "pill run" : "pill wait",
              text: presenceLabel(item),
            }),
            text(item, "started_at"),
            text(item, "lease_until"),
          ]),
          "execution-presence",
        ),
      );
    }
    if (presenceThreshold === null) {
      block.append(
        el("p", {
          class: "field-hint",
          text: "Long-running threshold not readable: tenants.get is not in the manifest or was refused.",
        }),
      );
    }
    presence.append(block);
  }

  async function loadPresence() {
    try {
      const result = await ctx.api.invoke("presence.list", {});
      presenceItems = rows(result.output);
      presenceError = null;
    } catch (error) {
      presenceItems = [];
      presenceError = error;
    }
    // The stream calls this without awaiting it, so a render error is shown here, never rejected.
    try {
      renderPresencePanel();
    } catch (error) {
      presence.replaceChildren(ctx.shell.problemPanel(error));
    }
  }

  /**
   * Refresh the projection and, when a run is selected, its line — in that order. The action
   * sheet's `onDone` and the stream pointer both call this: a presence read must land before the
   * line renders, or a cancelled run keeps its stale `working · lease until` text and no later
   * pointer arrives to correct it.
   * @param {string|null} id
   */
  async function refreshPresenceAndRun(id) {
    await loadPresence();
    if (!id) return;
    await loadRun(id).catch((error) =>
      detail.replaceChildren(ctx.shell.problemPanel(error)),
    );
  }

  /** @returns {Promise<number|null>} */
  async function loadThreshold() {
    if (!ctx.hasAction("tenants.get")) return null;
    try {
      const result = await ctx.api.invoke("tenants.get", {});
      return longRunningSeconds(result?.output?.settings ?? null);
    } catch {
      return null;
    }
  }

  // #4582: the reads start after the section exists; the h1 is never held behind them.
  async function startPresence() {
    if (ctx.hasAction("presence.list")) {
      presence.append(el("p", { class: "loading", role: "status", text: "Loading presence…" }));
      presenceThreshold = await loadThreshold();
      await loadPresence();
      // The user left while presence loaded: a page that has gone opens no event stream.
      if (topic !== "" && section.isConnected) {
        // One read per transition, coalesced across a replayed burst (#4790).
        const refresh = coalesceRefresh((runId) =>
          selectedRunId && (runId === "" || runId === selectedRunId)
            ? refreshPresenceAndRun(selectedRunId)
            : loadPresence(),
        );
        subscribePresence(ctx, section, topic, {
          onState: (state) => streamState.note(state),
          onRefresh: (runId) => refresh(runId),
        });
      }
    } else {
      presence.append(
        el(
          "div",
          { class: "panel", "data-testid": "execution-presence-panel" },
          el("h2", { text: "Who is working" }),
          el("p", {
            class: "field-hint",
            text: "presence.list is not in this principal's manifest",
          }),
        ),
      );
    }
  }

  /** @param {string} id */
  async function loadRun(id) {
    selectedRunId = id;
    const [view, calls] = await Promise.all([
      ctx.api.invoke("runs.get", { id }).then((r) => r.output),
      ctx.hasAction("tool_calls.list")
        ? ctx.api
            .invoke("tool_calls.list", { run_id: id, limit: 50 })
            .then((r) => rows(r.output))
        : Promise.resolve([]),
    ]);
    detail.replaceChildren();
    detail.append(
      el("p", { class: "eyebrow" }, el("a", { href: `/runs/${id}`, text: "Open the run detail" })),
    );
    // #1031: runs.get answers RunGetOut; the steps are on the view, not on its `run`.
    const run = view?.run ?? null;
    const controls = runControls(run, ctx.hasAction);
    const item = presenceForRun(presenceItems, id);
    detail.append(
      el("p", {
        class: "field-hint",
        "data-testid": "execution-run-presence",
        text: item
          ? `Presence: ${presenceLabel(item)}${item.agent ? ` · ${item.agent}` : ""}${
              item.lease_until ? ` · lease until ${item.lease_until}` : ""
            }`
          : controls.live
            ? "Presence: not listed"
            : "Presence: not live",
      }),
    );
    if (controls.stop || controls.nudge) {
      detail.append(
        el(
          "div",
          { class: "destination-actions", "data-testid": "execution-controls" },
          controls.stop
            ? el("button", {
                class: "button",
                type: "button",
                text: "Stop run",
                title: "runs.cancel",
                "data-action": "runs.cancel",
                onClick: () =>
                  ctx.shell.openAction("runs.cancel", {
                    title: "Stop run",
                    initial: { id },
                    onDone: () => void refreshPresenceAndRun(id),
                  }),
              })
            : null,
          controls.nudge
            ? el("button", {
                class: "button",
                type: "button",
                text: "Nudge run",
                title: "runs.nudge",
                "data-action": "runs.nudge",
                onClick: () =>
                  ctx.shell.openAction("runs.nudge", {
                    title: "Nudge run",
                    initial: nudgeInitial(id),
                    onDone: () => void refreshPresenceAndRun(id),
                  }),
              })
            : null,
          el("p", {
            class: "field-hint",
            text: "runs.cancel · runs.nudge — the server's refusal is shown verbatim.",
          }),
        ),
      );
    }
    const steps = rows(view?.steps);
    detail.append(
      steps.length === 0
        ? el("div", { class: "empty" }, el("p", { text: "No step has run yet." }))
        : table(
            "Steps",
            ["#", "Action", "Attempt", "Status"],
            steps.map((step) => [
              // #1031: RunStepOut sends position, not ordinal.
              int(step, "position"),
              text(step, "action"),
              int(step, "attempt"),
              text(step, "status"),
            ]),
            "execution-steps",
          ),
    );
    detail.append(
      calls.length === 0
        ? el("div", { class: "empty" }, el("p", { text: "No tool call recorded for this run." }))
        : table(
            "Tools",
            ["Tool", "Version", "Status", "Credential alias", "Evidence"],
            calls.map((call) => [
              text(call, "tool"),
              int(call, "toolkit_version"),
              text(call, "status"),
              text(call, "credential_alias"),
              text(call, "evidence"),
            ]),
            "execution-tool-calls",
          ),
    );
  }

  function renderRuns(runs) {
    list.replaceChildren();
    if (runs.length === 0) {
      list.append(
        el("div", { class: "empty" }, el("p", { text: "No run in this tenant yet; a board card starts one." })),
      );
      return;
    }
    const node = el("table", { class: "table", "data-testid": "execution-runs" });
    node.append(
      el("thead", {}, el("tr", {},
        el("th", { text: "Run" }),
        el("th", { text: "Card" }),
        el("th", { text: "Status" }),
        el("th", { text: "Attempt" }),
        el("th", { text: "Executor" }),
        el("th", { text: "Binding" }),
        el("th", { text: "Release pin" }),
        el("th", { text: "Started" }),
        el("th", { text: "Finished" }),
        el("th", {}),
      )),
    );
    const tbody = el("tbody");
    for (const run of runs) {
      const id = text(run, "id");
      tbody.append(
        el("tr", {},
          el("td", {}, el("button", {
            class: "button ghost",
            type: "button",
            text: short(id),
            onClick: () => {
              // #1031: a failed run load is shown, not an unhandled rejection.
              void loadRun(id).catch((error) =>
                detail.replaceChildren(ctx.shell.problemPanel(error)),
              );
            },
          })),
          el("td", { text: short(text(run, "card_id")) }),
          el("td", { text: text(run, "status") }),
          el("td", { text: int(run, "attempt") }),
          el("td", { text: text(run, "executor_kind") }),
          el("td", { text: short(text(run, "job_binding_id")) }),
          el("td", { text: short(text(run, "release_hash")) }),
          el("td", { text: text(run, "started_at") }),
          el("td", { text: text(run, "finished_at") }),
          el("td", {}, el("a", { href: `/runs/${id}`, text: "Open" })),
        ),
      );
    }
    node.append(tbody);
    list.append(node);
    detail.append(
      el("p", { class: "field-hint", text: "Select a run to read its steps, gates and tools." }),
    );
  }

  async function loadRuns() {
    try {
      const result = await ctx.api.invoke("runs.list", { limit: 50 });
      renderRuns(rows(result.output));
    } catch (error) {
      list.replaceChildren(ctx.shell.problemPanel(error));
    }
  }

  /** @param {unknown} error */
  const presenceFailed = (error) => presence.replaceChildren(ctx.shell.problemPanel(error));

  // #1031: an ungranted action is named, not rendered as an empty tenant.
  if (!ctx.hasAction("runs.list")) {
    list.append(
      el(
        "div",
        { class: "panel" },
        el("h2", { text: "Not yet live" }),
        el("p", { class: "field-hint", text: "runs.list is not in this principal's manifest" }),
      ),
    );
    startReads(section, startPresence, presenceFailed);
    return { element: section, title: "Execution" };
  }
  // #4582: the section and its h1 mount before the read; the list region shows the loading state.
  list.append(el("p", { class: "loading", role: "status", text: "Loading…" }));
  // Neither read rejects here, so the page settles when both have finished.
  startReads(
    section,
    () => Promise.all([startPresence().catch(presenceFailed), loadRuns()]),
    presenceFailed,
  );
  return { element: section, title: "Execution room" };
}
