// The Improve destination (S3): the coach queue, the kata's Gets, the lessons and the lookup
// that names an improvement. Every write opens the schema-rendered action sheet and refetches
// its read; a read failure is the server's own problem panel. No row is fabricated: without a
// looked-up kata, the Gets act on the id the operator names.

import { streamSse } from "../api/events.js";
import { el, clear } from "../dom.js";

/** @param {any} value @returns {any[]} */
function rows(value) {
  if (Array.isArray(value?.items)) return value.items;
  return Array.isArray(value) ? value : [];
}

/** @param {any} row @param {...string} keys */
function text(row, ...keys) {
  for (const key of keys) {
    const value = row?.[key];
    if (typeof value === "string" && value !== "") return value;
    if (typeof value === "number") return String(value);
  }
  return "—";
}

/** @param {any} row @param {string} key */
function num(row, key) {
  const value = row?.[key];
  return typeof value === "number" ? String(value) : "—";
}

/** @param {unknown} value */
function shortId(value) {
  return typeof value === "string" && value !== "" ? value.slice(0, 8) : "—";
}

/** The Gets' `content` is the recorded evidence, a JSON value: shown, never interpreted.
 * @param {any} value */
function json(value) {
  if (value === undefined || value === null) return "—";
  if (typeof value === "string") return value === "" ? "—" : value;
  try {
    const encoded = JSON.stringify(value);
    return encoded === undefined ? "—" : encoded;
  } catch {
    return "—";
  }
}

/** @param {string} title @param {string[]} labels @param {Array<Array<Node|string>>} bodyRows @param {string} testId */
function table(title, labels, bodyRows, testId) {
  const block = el("section", {}, el("h2", { text: title }));
  const node = el("table", { class: "table", "data-testid": testId });
  node.append(el("thead", {}, el("tr", {}, ...labels.map((label) => el("th", { text: label })))));
  const tbody = el("tbody");
  for (const cells of bodyRows) {
    tbody.append(
      el("tr", {}, ...cells.map((cell) => (cell instanceof Node ? el("td", {}, cell) : el("td", { text: String(cell) })))),
    );
  }
  node.append(tbody);
  block.append(node);
  return block;
}

/**
 * Reconnect the kata topic with backoff; abort when the root leaves the DOM. The caller owns
 * reconnection and resync (SPEC §5).
 * @param {any} ctx @param {HTMLElement} root @param {string} topics
 * @param {(frame: {event: string, data: string, id: string}) => void} onFrame
 */
function subscribe(ctx, root, topics, onFrame) {
  const controller = new AbortController();
  const timer = setInterval(() => {
    if (!root.isConnected) {
      controller.abort();
      clearInterval(timer);
    }
  }, 1000);
  let lastId = "";
  let note = null;
  void (async () => {
    let backoff = 1000;
    while (!controller.signal.aborted) {
      try {
        await streamSse(`/api/events?topics=${encodeURIComponent(topics)}`, {
          headers: {
            ...ctx.api.auth.headers(),
            ...(lastId ? { "last-event-id": lastId } : {}),
          },
          signal: controller.signal,
          onFrame: (frame) => {
            if (note) {
              note.remove();
              note = null;
            }
            if (frame.id) lastId = frame.id;
            onFrame(frame);
          },
        });
        backoff = 1000;
      } catch {
        if (controller.signal.aborted) break;
        if (!note) {
          note = el("p", { class: "field-hint", text: "Live updates are reconnecting…" });
          root.append(note);
        }
      }
      await new Promise((resolve) => setTimeout(resolve, backoff));
      backoff = Math.min(backoff * 2, 15000);
    }
    clearInterval(timer);
  })();
  return () => controller.abort();
}

/** The kata's Gets, in the procedure's order. Each one is evidence written by its own action.
 * @type {Array<[string, string]>} */
const ACTS = [
  ["Observe", "kata.observe"],
  ["Analyse", "kata.analyse"],
  ["Hypothesise", "kata.hypothesise"],
  ["Propose", "kata.propose"],
  ["Measure", "kata.measure"],
  ["Standardise", "kata.standardise"],
  ["Sustain", "kata.sustain"],
  ["Stretch", "kata.stretch"],
  ["Adopt", "kata.adopt"],
];

/**
 * @param {any} ctx
 * @returns {Promise<{element: HTMLElement, title: string}>}
 */
export async function render(ctx) {
  const canOpen = ctx.hasAction("kata.open");
  const canGet = ctx.hasAction("kata.get");
  const canListKatas = ctx.hasAction("kata.list");
  const canPropose = ctx.hasAction("lessons.propose");
  const canQueue = ctx.hasAction("coach.list");
  const canList = ctx.hasAction("lessons.list");
  const hasActs = ACTS.some(([, name]) => ctx.hasAction(name));
  if (!canOpen && !canGet && !canListKatas && !canPropose && !canQueue && !canList && !hasActs) {
    return {
      element: el(
        "section",
        { class: "destination" },
        el("h1", { text: "Improve is planned" }),
        el("p", {
          class: "field-hint",
          text: "kata.open is not in this role's manifest; the screen appears when the kata family is granted.",
        }),
      ),
      title: "Improve is planned",
    };
  }

  /** The improvement `kata.get` last returned, and the id currently named. */
  let improvement = null;
  /** The kata topic's unsubscribe, and the id it was opened for. */
  let unsubscribeKata = null;
  let subscribedId = "";
  const idInput = /** @type {HTMLInputElement} */ (
    el("input", { type: "text", placeholder: "the improvement (kata) id", "aria-label": "Improvement id" })
  );
  idInput.id = "improve-id";
  const status = el("p", { class: "loading", role: "status" });
  const resultHost = el("div", { class: "destination-body" });
  const actions = el("div", { class: "destination-actions" });
  const acts = el("div", { class: "destination-actions" });

  /** The id an act should pre-fill: the fetched improvement, else what the operator named. */
  function actInitial() {
    const id =
      improvement && typeof improvement.id === "string" && improvement.id !== ""
        ? improvement.id
        : idInput.value.trim();
    return id === "" ? {} : { id };
  }

  /** @param {string} name @param {string} label @param {Record<string, unknown>} [initial] */
  function button(name, label, initial = {}) {
    return el("button", {
      class: "button",
      type: "button",
      text: label,
      onClick: () => ctx.shell.openAction(name, { title: label, initial, onDone: load }),
    });
  }

  /** An act takes the looked-up improvement as its id, resolved when the sheet opens. */
  function act(name, label) {
    return el("button", {
      class: "button",
      type: "button",
      text: label,
      onClick: () =>
        ctx.shell.openAction(name, { title: label, initial: actInitial(), onDone: load }),
    });
  }

  function renderImprovement() {
    clear(resultHost);
    if (!improvement || typeof improvement !== "object") {
      resultHost.append(
        el("p", {
          class: "empty",
          text: "No improvement read in this session. Choose one from the improvements list or name the id the open response, the board or the queue carries.",
        }),
      );
      return;
    }
    resultHost.append(
      el(
        "dl",
        { class: "facts" },
        el("dt", { text: "Improvement" }), el("dd", { text: text(improvement, "id") }),
        el("dt", { text: "Title" }), el("dd", { text: text(improvement, "title") }),
        el("dt", { text: "Status" }), el("dd", { text: text(improvement, "status") }),
        el("dt", { text: "Signature" }), el("dd", { text: text(improvement, "signature") }),
      ),
    );
    const gets = Array.isArray(improvement.gets) ? improvement.gets : [improvement];
    resultHost.append(
      table(
        "Gets",
        ["Get", "Content", "Recorded by", "Recorded at"],
        gets.map((get) => [text(get, "get"), json(get.content), text(get, "recorded_by"), text(get, "recorded_at")]),
        "improve-kata",
      ),
    );
  }

  async function load() {
    improvement = null;
    if (!canGet) {
      status.textContent = "";
      clear(resultHost);
      resultHost.append(
        el("p", {
          class: "field-hint",
          text: "kata.get is not in this role's manifest; the lookup appears when the read is granted.",
        }),
      );
      return;
    }
    const id = idInput.value.trim();
    if (id === "") {
      status.textContent = "";
      renderImprovement();
      return;
    }
    status.textContent = "Loading the improvement…";
    try {
      const result = await ctx.api.invoke("kata.get", { id });
      status.textContent = "";
      improvement = result.output ?? null;
      renderImprovement();
      // #1308: the kata's own topic keeps the room live; a frame refetches the row it names.
      const current =
        improvement && typeof improvement.id === "string" ? improvement.id : "";
      if (current !== "" && current !== subscribedId) {
        subscribedId = current;
        if (unsubscribeKata) unsubscribeKata();
        unsubscribeKata = subscribe(ctx, resultHost, `kata:${current}`, () => {
          void load();
        });
      }
    } catch (error) {
      status.textContent = "";
      clear(resultHost);
      resultHost.append(ctx.shell.problemPanel(error));
    }
  }

  /** The tenant's improvements (katas), newest first, through `kata.list`. */
  const kataListHost = el("div", { class: "destination-body" });
  async function loadKataList() {
    if (!canListKatas) {
      kataListHost.append(
        el("p", {
          class: "field-hint",
          text: "kata.list is not in this role's manifest; the improvements list appears when the read is granted.",
        }),
      );
      return;
    }
    kataListHost.append(el("p", { class: "loading", role: "status", text: "Loading the improvements…" }));
    try {
      const result = await ctx.api.invoke("kata.list", {});
      const items = rows(result.output);
      clear(kataListHost);
      if (items.length === 0) {
        kataListHost.append(
          el("p", {
            class: "empty",
            text: "No improvement (kata) is recorded in this tenant yet.",
          }),
        );
        return;
      }
      kataListHost.append(
        table(
          "Improvements",
          ["Signature", "Title", "Status", "Id", ""],
          items.map((item) => [
            text(item, "signature"),
            text(item, "title"),
            text(item, "status"),
            shortId(item?.id),
            el("button", {
              class: "button ghost",
              type: "button",
              text: "Load",
              onClick: () => {
                idInput.value = typeof item?.id === "string" ? item.id : "";
                return load();
              },
            }),
          ]),
          "improve-kata-list",
        ),
      );
    } catch (error) {
      clear(kataListHost);
      kataListHost.append(el("h2", { text: "Improvements" }));
      kataListHost.append(ctx.shell.problemPanel(error));
    }
  }

  /** The coach queue: the tenant's flow interruptions, each with its one remedy. */
  const queueHost = el("div", { class: "destination-body" });
  async function loadQueue() {
    if (!canQueue) {
      queueHost.append(
        el("p", {
          class: "field-hint",
          text: "coach.list is not in this role's manifest; the queue appears when the read is granted.",
        }),
      );
      return;
    }
    queueHost.append(el("p", { class: "loading", role: "status", text: "Loading the coach queue…" }));
    try {
      const result = await ctx.api.invoke("coach.list", { limit: 50 });
      const items = rows(result.output);
      clear(queueHost);
      if (items.length === 0) {
        queueHost.append(
          el("p", {
            class: "empty",
            text: "The coach queue is empty: no flow interruption is recorded.",
          }),
        );
        return;
      }
      queueHost.append(
        table(
          "Coach queue",
          ["State", "Signature", "Triaged", "Remedy", ""],
          items.map((item) => [
            text(item, "state"),
            text(item, "signature"),
            text(item, "triage_class"),
            item.remedy ? text(item.remedy, "remedy_class") : "—",
            // #1457 P1: the coach writes are named controls, pre-bound to the interruption.
            el("span", {},
              ctx.hasAction("coach.triage")
                ? el("button", {
                    class: "button ghost",
                    type: "button",
                    text: "Triage",
                    onClick: () =>
                      ctx.shell.openAction("coach.triage", {
                        title: `Triage ${shortId(item?.id)}`,
                        initial: { interruption_id: item.id },
                        onDone: loadQueue,
                      }),
                  })
                : "",
              ctx.hasAction("coach.remedy")
                ? el("button", {
                    class: "button ghost",
                    type: "button",
                    text: "Remedy",
                    onClick: () =>
                      ctx.shell.openAction("coach.remedy", {
                        title: `Remedy ${shortId(item?.id)}`,
                        initial: { interruption_id: item.id },
                        onDone: loadQueue,
                      }),
                  })
                : "",
              ctx.hasAction("coach.escalate")
                ? el("button", {
                    class: "button ghost",
                    type: "button",
                    text: "Escalate",
                    onClick: () =>
                      ctx.shell.openAction("coach.escalate", {
                        title: `Escalate ${shortId(item?.id)}`,
                        initial: { interruption_id: item.id },
                        onDone: loadQueue,
                      }),
                  })
                : "",
            ),
          ]),
          "improve-queue",
        ),
      );
    } catch (error) {
      clear(queueHost);
      queueHost.append(el("h2", { text: "Coach queue" }));
      queueHost.append(ctx.shell.problemPanel(error));
    }
  }

  /** The lessons the organisation carries, newest first. */
  const lessonsHost = el("div", { class: "destination-body" });
  async function loadLessons() {
    if (!canList) {
      lessonsHost.append(
        el("p", {
          class: "field-hint",
          text: "lessons.list is not in this role's manifest; the lessons appear when the read is granted.",
        }),
      );
      return;
    }
    lessonsHost.append(el("p", { class: "loading", role: "status", text: "Loading the lessons…" }));
    try {
      const result = await ctx.api.invoke("lessons.list", { limit: 50 });
      const items = rows(result.output);
      clear(lessonsHost);
      if (items.length === 0) {
        lessonsHost.append(
          el("p", {
            class: "empty",
            text: "No lesson is proposed or promoted yet.",
          }),
        );
        return;
      }
      lessonsHost.append(
        table(
          "Lessons",
          ["Statement", "State", "Independent", "Version", ""],
          items.map((item) => [
            text(item, "statement"),
            text(item, "state"),
            num(item, "independent_count"),
            num(item, "version"),
            // #1457 P1: the lesson writes are named controls, pre-bound to the lesson.
            el("span", {},
              ctx.hasAction("lessons.review")
                ? el("button", {
                    class: "button ghost",
                    type: "button",
                    text: "Review",
                    onClick: () =>
                      ctx.shell.openAction("lessons.review", {
                        title: `Review lesson ${shortId(item?.id)}`,
                        initial: { lesson_id: item.id },
                        onDone: loadLessons,
                      }),
                  })
                : "",
              ctx.hasAction("lessons.promote")
                ? el("button", {
                    class: "button ghost",
                    type: "button",
                    text: "Promote",
                    onClick: () =>
                      ctx.shell.openAction("lessons.promote", {
                        title: `Promote lesson ${shortId(item?.id)}`,
                        initial: { lesson_id: item.id },
                        onDone: loadLessons,
                      }),
                  })
                : "",
            ),
          ]),
          "improve-lessons",
        ),
      );
    } catch (error) {
      clear(lessonsHost);
      lessonsHost.append(el("h2", { text: "Lessons" }));
      lessonsHost.append(ctx.shell.problemPanel(error));
    }
  }

  if (canOpen) actions.append(button("kata.open", "Open an improvement"));
  else {
    actions.append(
      el("p", {
        class: "field-hint",
        text: "kata.open is not in this role's manifest; the open sheet appears when the action is granted.",
      }),
    );
  }
  if (canPropose) actions.append(button("lessons.propose", "Propose a lesson"));
  // #1457 P1: an interruption can be recorded by hand; the sheet names the run or the card.
  if (ctx.hasAction("coach.interrupt")) actions.append(button("coach.interrupt", "Record an interruption"));
  for (const [label, name] of ACTS) {
    if (ctx.hasAction(name)) acts.append(act(name, label));
  }

  const lookupChildren = [
    el("label", { class: "field-label", for: "improve-id", text: "Improvement id" }),
    idInput,
  ];
  if (canGet) {
    lookupChildren.push(
      el("button", { class: "button", type: "button", text: "Look up", onClick: () => void load() }),
    );
  } else {
    lookupChildren.push(
      el("p", {
        class: "field-hint",
        text: "kata.get is not in this role's manifest; name the id for the acts below.",
      }),
    );
  }
  const lookup = el("div", { class: "field" }, ...lookupChildren);

  const section = el(
    "section",
    { class: "destination" },
    el("p", { class: "eyebrow", text: "Measure & improve" }),
    el("h1", { text: "Improve" }),
    el("p", {
      class: "lede",
      text: "The coach queue, the kata that measures a systemic finding (its Gets and the held-out measurement), and the lessons the organisation carries forward.",
    }),
    actions,
    lookup,
    kataListHost,
    acts,
    status,
    resultHost,
    queueHost,
    lessonsHost,
  );

  await Promise.all([load(), loadKataList(), loadQueue(), loadLessons()]);
  return { element: section, title: "Improve" };
}
