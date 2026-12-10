#!/usr/bin/env node
/*
 * check-portfolio.cjs — the delivery tree, the queue action and a unit's live path (#1045).
 *
 * The logic is pure (`window.CONVEYOR_PORTFOLIO`), so this check loads it with a stubbed window
 * and drives fixtures: a work package joined to an issue and its merged PR, the three named gaps,
 * a deliverable that is never relabelled, GitHub's five lifecycle words, the queue's next action,
 * and a unit's six-step path (including the steps GitHub does not carry).
 *
 * It also asserts the wiring the pure functions cannot see: the pack loads portfolio.js before
 * v2.js, both project views render the tree, the console renders the queue, the delivery page
 * renders the unit path, and the procedure catalogue is labelled as product content.
 *
 * Run: node docs/design/scripts/check-portfolio.cjs
 */
"use strict";

const fs = require("node:fs");
const path = require("node:path");

const ROOT = path.resolve(__dirname, "..", "..", "..");
const DESIGN = path.join(ROOT, "docs", "design");

global.window = {};
require(path.join(DESIGN, "portfolio.js"));
const P = global.window.CONVEYOR_PORTFOLIO;

const failures = [];
const ok = (label) => console.log(`ok   ${label}`);
const bad = (label) => {
  failures.push(label);
  console.log(`FAIL ${label}`);
};
const eq = (actual, expected, label) => {
  const a = JSON.stringify(actual);
  const e = JSON.stringify(expected);
  if (a === e) ok(label);
  else bad(`${label}: expected ${e}, got ${a}`);
};

if (!P || typeof P.tree !== "function") {
  console.log("FAIL window.CONVEYOR_PORTFOLIO.tree is not exported");
  process.exit(1);
}

/* ------------------------------------------------------------------ fixtures */
const at = (iso) => iso;
const projects = [
  {
    id: "p1",
    key: "S05",
    status: "active",
    meta: { issues: [10, 11, 12, 15], wbs_issues: { n1: 10, n2: [11] } },
  },
  { id: "p2", key: "S06", status: "closed", meta: { issues: [] } },
];
const wbs = [
  { id: "n1", project_id: "p1", kind: "work_package", title: "the tree", status: "open" },
  { id: "n2", project_id: "p1", kind: "work_package", title: "the queue", status: "open" },
  { id: "n3", project_id: "p1", kind: "work_package", title: "no issue yet", status: "open" },
  { id: "n4", project_id: "p1", kind: "deliverable", title: "the deliverable", status: "open" },
  { id: "n5", project_id: "p2", kind: "work_package", title: "other project", status: "open" },
  { id: "n6", project_id: "p1", kind: "work_package", title: "the labelled package", status: "open" },
];
const issues = [
  {
    number: 10,
    state: "OPEN",
    labels: [{ name: "status:claimed" }, { name: "wp:n1" }],
    prs: [{ number: 100, state: "open", url: "https://example.test/pull/100" }],
    createdAt: at("2026-11-29T09:00:00Z"),
  },
  {
    number: 11,
    state: "CLOSED",
    state_reason: "completed",
    merged: true,
    mergedAt: at("2026-11-29T10:00:00Z"),
    prs: [
      {
        number: 101,
        state: "closed",
        merged: true,
        mergedAt: at("2026-11-29T10:00:00Z"),
        url: "https://example.test/pull/101",
        createdAt: at("2026-11-29T09:30:00Z"),
      },
    ],
    createdAt: at("2026-11-29T08:00:00Z"),
  },
  {
    number: 12,
    state: "CLOSED",
    state_reason: "not_planned",
    prs: [],
    createdAt: at("2026-11-28T08:00:00Z"),
  },
  { number: 15, state: "OPEN", labels: [{ name: "wp:n6" }], prs: [], createdAt: at("2026-11-29T11:00:00Z") },
  { number: 14, state: "OPEN", labels: [], prs: [], createdAt: at("2026-11-29T12:00:00Z") },
];

/* --------------------------------------------------------------------- tree */
const result = P.tree(projects[0], issues, wbs, projects);

eq(result.rows.length, 5, "P1.1 the project's five WBS nodes render");
const row = (id) => result.rows.find((entry) => entry.node.id === id);
eq(row("n1").issues[0].number, 10, "P1.1 the work package carries its issue");
eq(row("n1").declared, ["10"], "P1.1 the label and the legacy link dedupe to one issue");
eq(P.phase(row("n1").issues[0]), "In review", "P1.1 an open PR reads In review");
eq(row("n2").issues[0].number, 11, "P1.2 the legacy map still joins");
eq(P.phase(row("n2").issues[0]), "Completed", "P1.2 a merged PR reads Completed");
eq(row("n6").issues[0].number, 15, "P1.1 a wp: label joins the work package");
eq(row("n3").gap, "no issue", "P1.3 a work package with no issue is named, not hidden");
eq(row("n4").kind, "deliverable", "P1.5 a deliverable keeps its kind");
eq(row("n4").isWorkPackage, false, "P1.5 a deliverable is never relabelled a work package");
eq(row("n4").gap, null, "P1.5 a deliverable owes no issue");

eq(
  result.projectLevel.map((issue) => issue.number),
  [12],
  "P1.3 an issue with no work package is Project-level",
);
eq(
  result.programmeLevel.map((issue) => issue.number),
  [14],
  "P1.3 an issue no project names is Programme-level",
);
eq(
  result.gaps,
  { workPackagesWithoutIssue: 1, projectLevel: 1, programmeLevel: 1, orphanWpLabels: 0 },
  "P1.3/P1.4 the four gaps are counted",
);
eq(result.delivery.state, "In progress", "P2.1 the project's state comes from its issues");
eq(result.delivery.attached, 3, "P2.2 attached counts the three joined work packages");
eq(result.delivery.total, 4, "P2.2 total counts every work package, joined or not");
eq(
  result.counts,
  { Open: 1, Claimed: 0, "In review": 1, Completed: 1, "Not planned": 1 },
  "P2.4 the counts use the five lifecycle words",
);
eq(P.phase(issues[3]), "Open", "P2.4 an open issue with no pull reads Open");
eq(P.phase(issues[1]), "Completed", "P2.4 a closed-completed issue reads Completed");
eq(P.phase(issues[2]), "Not planned", "P2.4 a not-planned issue reads Not planned");
if (!JSON.stringify(result).includes("Closed")) {
  ok("P2.4 no unit renders the literal Closed");
} else {
  bad("P2.4 a unit renders the literal Closed");
}

/* --------------------------------------------------------- labels + states */
const uuid = (n) => `00000000-0000-4000-8000-00000000000${n}`;
const vNodes = [
  { id: uuid(1), project_id: "p1", kind: "work_package" },
  { id: uuid(2), project_id: "p1", kind: "deliverable" },
];
const vProjects = [
  { id: "p1", key: "S05" },
  { id: "p2", key: "T18" },
];
const vIssues = [
  { number: 1, state: "OPEN", labels: [{ name: "wp:" }] },
  { number: 2, state: "OPEN", labels: [{ name: "wp:not-a-uuid" }] },
  { number: 3, state: "OPEN", labels: [{ name: `wp:${uuid(9)}` }] },
  { number: 4, state: "OPEN", labels: [{ name: `wp:${uuid(2)}` }] },
  { number: 5, state: "OPEN", labels: [{ name: `wp:${uuid(1)}` }, { name: "T18" }] },
  { number: 6, state: "OPEN", labels: [{ name: `wp:${uuid(1)}` }, { name: "S05" }] },
];
const problems = P.wpLabelProblems(vNodes, vIssues, vProjects);
eq(problems.length, 5, "P1.4 five invented or invalid labels are reported");
eq(problems.filter((problem) => problem.number === 6).length, 0, "P1.4 a valid label is not reported");
eq(
  P.wpNodeIds({ labels: [{ name: `wp:${uuid(1)}` }, { name: "unit" }] }),
  [uuid(1)],
  "P1.1 wpNodeIds reads the label suffix",
);
eq(
  P.projectKeysOf({ labels: [{ name: "unit" }, { name: "S05" }, { name: "status:claimed" }] }, vProjects),
  ["S05"],
  "P1.3 projectKeysOf reads only project keys",
);

const wp = (issue) => ({ isWorkPackage: true, issues: issue ? [issue] : [], unresolved: [] });
eq(
  P.deliveryState([wp({ state: "CLOSED", state_reason: "completed", prs: [], labels: [] })]).state,
  "Complete",
  "P2.1 all issues completed is Complete",
);
eq(
  P.deliveryState([wp({ state: "OPEN", prs: [], labels: [{ name: "status:claimed" }] })]).state,
  "In progress",
  "P2.1 a claimed issue is In progress",
);
eq(P.deliveryState([wp(null)]).state, "Not started", "P2.1 a work package with no issue is Not started");
eq(
  P.deliveryState([{ isWorkPackage: false, issues: [], unresolved: [] }]).state,
  "No work packages",
  "P2.1 a deliverable-only project has No work packages",
);
eq(
  P.deliveryState([wp(null)], [{ state: "OPEN", prs: [], labels: [] }]).state,
  "In progress",
  "P2.1 an active project-level issue reads In progress over unattached work packages",
);
eq(
  P.deliveryState([wp({ state: "CLOSED", state_reason: "completed", prs: [], labels: [] })], [
    { state: "CLOSED", state_reason: "completed", prs: [], labels: [] },
  ]).state,
  "Complete",
  "P2.1 a closed project-level issue does not block Complete",
);

/* ------------------------------------------------- the committed data itself */
const committed = JSON.parse(fs.readFileSync(path.join(DESIGN, "data", "issues.json"), "utf8")).issues;
const dataNodes = JSON.parse(fs.readFileSync(path.join(DESIGN, "data", "msp.json"), "utf8")).wbs_nodes;
const dataProjects = JSON.parse(fs.readFileSync(path.join(DESIGN, "data", "programme.json"), "utf8")).projects;
eq(
  P.wpLabelProblems(dataNodes, committed, dataProjects),
  [],
  "P1.4 the committed registry carries no invented wp label",
);

/* -------------------------------------------------------------------- queue */
eq(P.queueAction({ mergeStateStatus: "CLEAN", armed: false }), "merge now", "P3.2 a mergeable, unarmed PR says merge now");
eq(P.queueAction({ mergeStateStatus: "CLEAN", armed: true }), "wait for the queue", "P3.2 an armed PR waits for the queue");
eq(P.queueAction({ mergeStateStatus: "BLOCKED", checks: "FAILURE" }), "fix checks (FAILURE)", "P3.2 a blocked PR names the check");
eq(P.queueAction({ mergeStateStatus: "DIRTY" }), "rebase", "P3.2 a conflicted PR says rebase");
eq(P.queueAction({ isDraft: true }), "ready it", "P3.2 a draft says ready it");
eq(P.queueAction({ mergeStateStatus: "BEHIND" }), "update the branch", "P3.2 a behind PR says update the branch");

/* ---------------------------------------------------------------- unit path */
const closed = P.unitPath(issues[1], null);
eq(closed.length, 6, "P4.1 a unit renders six steps");
eq(
  closed.map((step) => step.step),
  ["Issue", "Claimed", "PR", "Checks", "Merged", "Deployed / live"],
  "P4.1 the steps are the delivery path",
);
eq(
  closed.map((step) => step.skill),
  ["issue-create", "issue-pickup", "issue-deliver", "issue-deliver", "issue-deliver", "release-manager"],
  "P4.1 each step names the skill that records it",
);
eq(closed[0].at, "2026-11-29T08:00:00Z", "P4.1 the issue step carries its createdAt");
eq(closed[2].state, "done", "P4.1 the PR step is done");
eq(closed[2].at, "2026-11-29T09:30:00Z", "P4.1 the PR step carries its createdAt");
eq(closed[3].state, "unknown", "P4.1 checks are unknown for a closed pull, never invented");
eq(closed[4].at, "2026-11-29T10:00:00Z", "P4.1 the merge step carries mergedAt");
eq(closed[5].state, "unknown", "P4.1 deploy is unknown without a receipt, never assumed");
const open = P.unitPath(issues[3], {
  createdAt: "2026-11-29T11:30:00Z",
  checks: "SUCCESS",
  url: "https://example.test/pull/150",
});
eq(open[2].state, "done", "P4.1 an open PR is the PR step");
eq(open[3].state, "done", "P4.1 a green rollup is the checks step");
eq(open[4].state, "missing", "P4.1 an open issue has no merge step");

/* ------------------------------------------------------------------- wiring */
const v2 = fs.readFileSync(path.join(DESIGN, "v2.js"), "utf8");
const studio = fs.readFileSync(path.join(DESIGN, "studio.html"), "utf8");
const portfolioAt = studio.indexOf("portfolio.js");
const deliveryAt = studio.indexOf("delivery.js");
const v2At = studio.indexOf("v2.js");
if (portfolioAt >= 0 && v2At >= 0 && portfolioAt < v2At) {
  ok("the pack loads portfolio.js before v2.js");
} else {
  bad("studio.html must load portfolio.js before v2.js");
}
if (deliveryAt >= 0 && v2At >= 0 && deliveryAt < v2At) {
  ok("the pack loads delivery.js before v2.js");
} else {
  bad("studio.html must load delivery.js before v2.js");
}
// @verify=DELIVTRUTH.3 the public sidebar and page map expose Delivery at three levels.
for (const [needle, label] of [
  ["CONVEYOR_PORTFOLIO", "v2.js reads the pure portfolio module"],
  ["portfolioTree(project)", "the signed-in project view renders the tree"],
  ["portfolioTree(current)", "the signed-out project view renders the tree"],
  ["queuePanel(", "the console renders the queue"],
  ["queuePanel()", "the signed-out portfolio renders the queue"],
  ["unitPathPanel(", "the delivery page renders the unit path"],
  ['N("delivery", "Delivery", "chart")', "the public sidebar links Delivery"],
  ["publicDeliveryPage(", "the Delivery destination composes the three levels"],
  ["assessmentPanel(", "the Delivery page renders the published assessment"],
  ["data/assessment.json", "the page reads the published assessment"],
  ["projectTimeline(selected, snapshotClock(), { delivery: true })", "the project level uses the snapshot clock"],
  ["deliveryTrancheTimeline(", "the portfolio level draws the tranche chain"],
  ["trancheTimelineRows(", "the tranche rows come from the tranche chain"],
  ["projectDeliveryRows(", "the project level draws WBS and card activity"],
  ["programmeTimelineRows(", "the programme producer is wired into the page"],
  ["model.delivery.state", "the project tree renders the delivery state"],
  ["Delivery", "the Portfolio table has a Delivery column"],
  ["Product procedures (T16)", "the procedure catalogue is labelled as product content"],
]) {
  if (v2.includes(needle)) ok(label);
  else bad(`v2.js is missing: ${needle}`);
}

if (failures.length) {
  console.log(`\ncheck-portfolio: FAILED (${failures.length})`);
  process.exit(1);
}
console.log("\ncheck-portfolio: OK");
