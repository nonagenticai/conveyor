// #4582. Every destination mounts its section and h1 synchronously; backend reads start after
// the element exists and fill a body region. A slow or failing read can therefore never hide
// the page heading (the live corpus waits 20 s for an h1 while live reads can take 10–25 s).

import test from "node:test";
import assert from "node:assert/strict";

import { allText, findButton, makeCtx } from "./test-dom.js";
import { render as renderPortfolio } from "./portfolio.js";
import { render as renderMeetings } from "./meetings.js";
import { render as renderExecution } from "./execution.js";
import { render as renderPlan } from "./plan.js";

/** @returns {{promise: Promise<any>, resolve: (value?: any) => void, reject: (error?: any) => void}} */
function deferred() {
  /** @type {any} */
  let resolve;
  /** @type {any} */
  let reject;
  const promise = new Promise((res, rej) => {
    resolve = res;
    reject = rej;
  });
  return { promise, resolve, reject };
}

/** A fake ctx whose action reads answer a promise the test controls. */
function ctxFor(actions, invoke) {
  const ctx = makeCtx(actions, { invoke });
  ctx.navigate = () => {};
  return ctx;
}

/** @param {any} node @param {(node: any) => boolean} predicate @param {any[]} [out] */
function nodes(node, predicate, out = []) {
  if (!node || typeof node !== "object") return out;
  if (predicate(node)) out.push(node);
  for (const child of node.children ?? []) nodes(child, predicate, out);
  return out;
}

/** @param {any} element */
function headings(element) {
  return nodes(element, (node) => node.tag === "h1");
}

/** @param {any} element */
function problems(element) {
  return nodes(element, (node) => typeof node.className === "string" && node.className.split(/\s+/).includes("problem"));
}

/** @param {any} element */
function loading(element) {
  return nodes(element, (node) => typeof node.className === "string" && node.className.split(/\s+/).includes("loading"));
}

const flush = () => new Promise((resolve) => setTimeout(resolve, 0));

/** Assert the mount-first shape while the read is still pending. */
function assertPending(element, headingText) {
  const h1s = headings(element);
  assert.equal(h1s.length, 1, "exactly one h1 is present before the read settles");
  if (headingText !== undefined) {
    assert.equal(h1s[0].textContent, headingText);
  } else {
    assert.notEqual(allText(h1s[0]).trim(), "");
  }
  assert.ok(loading(element).length > 0, "a loading state is shown while the read is pending");
}

const PROGRAMME = {
  id: "programme-1",
  name: "S1 programme",
  status: "active",
  owner_user_id: null,
  version: 1,
  updated_at: "2026-12-30T10:00:00Z",
};

for (const [label, row, expectedHeading] of /** @type {const} */ ([
  ["/ (entrance)", { app: "/" }, "Today"],
  ["/portfolio", { app: "/portfolio" }, "Portfolio"],
])) {
  test(`portfolio list ${label} mounts its h1 before programmes.list settles`, async () => {
    const pending = deferred();
    const ctx = ctxFor(["programmes.list"], () => pending.promise);
    ctx.row = row;
    const { element } = renderPortfolio(ctx);
    assertPending(element, expectedHeading);

    pending.resolve({ output: { items: [PROGRAMME] } });
    await flush();
    assert.equal(headings(element).length, 1);
    assert.ok(allText(element).includes("S1 programme"), "the body shows the loaded programme");
  });

  test(`portfolio list ${label} keeps its h1 and shows a problem when the read rejects`, async () => {
    const pending = deferred();
    const ctx = ctxFor(["programmes.list"], () => pending.promise);
    ctx.row = row;
    const { element } = renderPortfolio(ctx);
    assertPending(element, expectedHeading);

    pending.reject(new Error("programmes read failed"));
    await flush();
    assert.equal(headings(element).length, 1, "the h1 stays after a rejected read");
    assert.ok(problems(element).length > 0, "the error renders in a .problem region");
    assert.ok(allText(element).includes("programmes read failed"));
  });
}

test("portfolio detail mounts its h1 before programmes.get settles", async () => {
  const pending = deferred();
  const ctx = ctxFor(["programmes.get", "programmes.update"], () => pending.promise);
  ctx.params = { programme_id: "programme-1" };
  const { element } = renderPortfolio(ctx);
  assertPending(element, "Programme");

  pending.resolve({ output: PROGRAMME });
  await flush();
  assert.equal(headings(element).length, 1);
  assert.equal(headings(element)[0].textContent, "S1 programme");
  assert.ok(allText(element).includes("active"), "the body shows the loaded facts");
  assert.ok(findButton(element, "Edit"), "the update action is preserved");
});

test("portfolio detail keeps its h1 and shows a problem when programmes.get rejects", async () => {
  const pending = deferred();
  const ctx = ctxFor(["programmes.get"], () => pending.promise);
  ctx.params = { programme_id: "programme-1" };
  const { element } = renderPortfolio(ctx);
  assertPending(element, "Programme");

  pending.reject(new Error("programme refused"));
  await flush();
  assert.equal(headings(element).length, 1, "the h1 stays after a rejected read");
  assert.equal(headings(element)[0].textContent, "Programme");
  assert.ok(problems(element).length > 0, "the error renders in a .problem region");
  assert.ok(allText(element).includes("programme refused"));
});

test("meetings list mounts its h1 before meetings.list and meetings.type_list settle", async () => {
  const list = deferred();
  const types = deferred();
  const ctx = ctxFor(["meetings.list", "meetings.type_list"], (name) =>
    name === "meetings.list" ? list.promise : types.promise,
  );
  const { element } = renderMeetings(ctx);
  assertPending(element, "Meetings");

  list.resolve({ output: { items: [{ id: "m-1", card_name: "S1 steering", status: "scheduled" }] } });
  types.resolve({
    output: {
      items: [{ meeting_type_name: "Steering committee", meeting_type_version: 1, decision_rule: "chair decides" }],
    },
  });
  await flush();
  assert.equal(headings(element).length, 1);
  assert.ok(allText(element).includes("S1 steering"), "the body shows the loaded meeting");
  assert.ok(allText(element).includes("Steering committee"), "the body shows the loaded forum policy");
});

test("meetings list keeps its h1 and shows a problem when a read rejects", async () => {
  const list = deferred();
  const types = deferred();
  const ctx = ctxFor(["meetings.list", "meetings.type_list"], (name) =>
    name === "meetings.list" ? list.promise : types.promise,
  );
  const { element } = renderMeetings(ctx);
  assertPending(element, "Meetings");

  list.reject(new Error("meetings read failed"));
  types.reject(new Error("types read failed"));
  await flush();
  assert.equal(headings(element).length, 1, "the h1 stays after a rejected read");
  assert.ok(problems(element).length > 0, "the error renders in a .problem region");
  assert.ok(allText(element).includes("meetings read failed"));
});

const MEETING = {
  meeting: {
    id: "m-1",
    card_name: "S1 steering meeting",
    status: "scheduled",
    meeting_type_name: "Steering committee",
    meeting_type: "steering",
    meeting_type_version: 1,
    decision_rule: "chair decides",
  },
  agenda: [],
  attendance: [],
  positions: [],
};

test("meetings room mounts its h1 before meetings.get settles", async () => {
  const pending = deferred();
  const ctx = ctxFor(["meetings.get", "meetings.open"], () => pending.promise);
  ctx.params = { id: "m-1" };
  const { element } = renderMeetings(ctx);
  assertPending(element, "Meeting");

  pending.resolve({ output: MEETING });
  await flush();
  assert.equal(headings(element).length, 1);
  assert.equal(headings(element)[0].textContent, "S1 steering meeting");
  assert.ok(allText(element).includes("chair decides"), "the body shows the meeting detail");
  assert.ok(findButton(element, "Open meeting"), "the gated action is preserved");
});

test("meetings room keeps its h1 and shows a problem when meetings.get rejects", async () => {
  const pending = deferred();
  const ctx = ctxFor(["meetings.get"], () => pending.promise);
  ctx.params = { id: "m-1" };
  const { element } = renderMeetings(ctx);
  assertPending(element, "Meeting");

  pending.reject(new Error("meeting refused"));
  await flush();
  assert.equal(headings(element).length, 1, "the h1 stays after a rejected read");
  assert.equal(headings(element)[0].textContent, "Meeting");
  assert.ok(problems(element).length > 0, "the error renders in a .problem region");
  assert.ok(allText(element).includes("meeting refused"));
});

const RUN = {
  id: "run-1",
  card_id: "card-1",
  status: "running",
  attempt: 1,
  executor_kind: "internal_agent",
  started_at: "2026-12-30T10:00:00Z",
  finished_at: null,
};

test("execution mounts its h1 before runs.list settles", async () => {
  const pending = deferred();
  const ctx = ctxFor(["runs.list"], () => pending.promise);
  const { element } = renderExecution(ctx);
  assertPending(element, "Execution room");

  pending.resolve({ output: { items: [RUN] } });
  await flush();
  assert.equal(headings(element).length, 1);
  assert.ok(allText(element).includes("internal_agent"), "the body shows the loaded run");
  assert.ok(findButton(element, "run-1"), "the run row is a control");
});

test("execution keeps its h1 and shows a problem when runs.list rejects", async () => {
  const pending = deferred();
  const ctx = ctxFor(["runs.list"], () => pending.promise);
  const { element } = renderExecution(ctx);
  assertPending(element, "Execution room");

  pending.reject(new Error("runs read failed"));
  await flush();
  assert.equal(headings(element).length, 1, "the h1 stays after a rejected read");
  assert.ok(problems(element).length > 0, "the error renders in a .problem region");
  assert.ok(allText(element).includes("runs read failed"));
});

const PROJECT = { id: "project-1", key: "S1-PLAN", name: "S1 plan project", status: "active" };

test("plan mounts its h1 before the project list read settles", async () => {
  const pending = deferred();
  const ctx = ctxFor([], () => promiseNever());
  ctx.api.request = () => pending.promise;
  const { element } = renderPlan(ctx);
  assertPending(element, "Plan");

  pending.resolve({ items: [PROJECT] });
  await flush();
  assert.equal(headings(element).length, 1);
  assert.ok(allText(element).includes("S1 plan project"), "the body shows the loaded project");
  assert.ok(findButton(element, "Open"), "the project row is actionable");
});

test("plan keeps its h1 and shows a problem when the project list read rejects", async () => {
  const pending = deferred();
  const ctx = ctxFor([], () => promiseNever());
  ctx.api.request = () => pending.promise;
  const { element } = renderPlan(ctx);
  assertPending(element, "Plan");

  pending.reject(new Error("plan read failed"));
  await flush();
  assert.equal(headings(element).length, 1, "the h1 stays after a rejected read");
  assert.ok(problems(element).length > 0, "the error renders in a .problem region");
  assert.ok(allText(element).includes("plan read failed"));
});

/** A promise that never resolves; tests that reach it have already failed. */
function promiseNever() {
  return new Promise(() => {});
}

const BOARD_ID = "board-1";
const CARD = {
  id: "card-1",
  name: "S1 board card",
  list_id: "lane-1",
  card_type_code: "feature",
  status: "ready",
  version: 5,
};

function boardCtx(board, cards) {
  const ctx = ctxFor([], () => promiseNever());
  ctx.api.auth = { headers: () => ({}) };
  ctx.params = { board_id: BOARD_ID };
  ctx.api.request = (url) =>
    url.endsWith("/cards?limit=200") ? cards.promise : board.promise;
  return ctx;
}

test("board detail mounts its h1 before the board reads settle", async () => {
  const board = deferred();
  const cards = deferred();
  const ctx = boardCtx(board, cards);
  const { element } = renderPlan(ctx);
  assertPending(element, "Board");

  board.resolve({
    board: { id: BOARD_ID, name: "S1 board" },
    lists: [{ list: { id: "lane-1", name: "Queue", kind: "queue", version: 1 } }],
    labels: [],
    fields: [],
  });
  cards.resolve({ items: [CARD] });
  await flush();
  assert.equal(headings(element).length, 1);
  assert.equal(headings(element)[0].textContent, "S1 board");
  assert.ok(allText(element).includes("Queue"), "the body shows the lane");
  assert.ok(allText(element).includes("S1 board card"), "the body shows the card");
});

test("board detail keeps its h1 and shows a problem when a board read rejects", async () => {
  const board = deferred();
  const cards = deferred();
  const ctx = boardCtx(board, cards);
  const { element } = renderPlan(ctx);
  assertPending(element, "Board");

  board.reject(new Error("board read failed"));
  cards.reject(new Error("cards read failed"));
  await flush();
  assert.equal(headings(element).length, 1, "the h1 stays after a rejected read");
  assert.equal(headings(element)[0].textContent, "Board");
  assert.ok(problems(element).length > 0, "the error renders in a .problem region");
  assert.ok(allText(element).includes("board read failed"));
});
