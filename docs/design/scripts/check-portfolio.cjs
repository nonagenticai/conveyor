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

/* ----------------------------------------------------- programme hierarchy */
if (typeof P.programmeHierarchy !== "function") {
  bad("window.CONVEYOR_PORTFOLIO.programmeHierarchy is not exported");
} else {
  const hUuid = (n) => `11111111-1111-4111-8111-${String(n).padStart(12, "0")}`;
  const hWp1 = hUuid(1);
  const hWp2 = hUuid(2);
  const hWp3 = hUuid(3);
  const hProjects = [
    {
      id: "pr1",
      key: "P1",
      name: "Project one",
      status: "active",
      meta: { tranche: 1, issues: [], wbs_issues: { [hWp2]: 102 } },
    },
    {
      id: "pr2",
      key: "P2",
      name: "Project two",
      status: "paused",
      meta: { tranche: 2, issues: [] },
    },
    {
      id: "pr3",
      key: "P3",
      name: "Project three",
      status: "active",
      meta: { tranche: "not-a-number", issues: [] },
    },
  ];
  const hWbs = [
    { id: hWp1, project_id: "pr1", kind: "work_package", title: "WP one", status: "open", card_id: "card1" },
    { id: hWp2, project_id: "pr1", kind: "work_package", title: "WP two", status: "accepted", card_id: null },
    { id: hWp3, project_id: "pr2", kind: "work_package", title: "WP three", status: "open", card_id: null },
    { id: hUuid(4), project_id: "pr1", kind: "deliverable", title: "deliverable X", status: "accepted", card_id: null },
  ];
  const hIssues = [
    { number: 101, state: "OPEN", labels: [{ name: `wp:${hWp1}` }, { name: "P1" }], prs: [] },
    { number: 102, state: "CLOSED", state_reason: "completed", labels: [], prs: [] },
    { number: 104, state: "OPEN", labels: [{ name: "P1" }], prs: [] },
    { number: 105, state: "OPEN", labels: [], prs: [] },
    { number: 106, state: "OPEN", labels: [{ name: "wp:not-a-uuid" }], prs: [] },
  ];
  const hRecord = {
    programme: { projects: hProjects },
    msp: {
      tranches: [
        { id: "tr2", number: 2, name: "Tranche 2", state: "active", review_at: "2026-12-01T00:00:00Z" },
        { id: "tr1", number: 1, name: "Tranche 1", state: "closed", review_at: "2026-11-01T00:00:00Z" },
      ],
      wbs_nodes: hWbs,
    },
    work: {
      progress: {
        project: {
          pr1: {
            done: 1,
            total: 2,
            state: "in_progress",
            scenarios: { evidenced: 3, total: 4 },
            specs: { authored: 1, total: 2 },
            unproven: 0,
            inconsistent: 0,
          },
          pr2: {
            done: 0,
            total: 0,
            state: "empty",
            scenarios: { evidenced: 0, total: 0 },
            specs: { authored: 0, total: 0 },
            unproven: 0,
            inconsistent: 0,
          },
        },
        card: {
          card1: {
            done: 0,
            total: 1,
            state: "in_progress",
            scenarios: { evidenced: 1, total: 2 },
            specs: { authored: 1, total: 1 },
            unproven: 0,
            inconsistent: 0,
          },
        },
      },
    },
  };

  const h = P.programmeHierarchy(hRecord, hIssues);
  eq(h.source, "derived", "H1.1 without a hierarchy section the structure is derived from rows");
  eq(
    h.tranches.map((bucket) => bucket.number),
    [1, 2, null],
    "H1.1 tranches are ordered by number and an unassigned bucket is last",
  );
  eq(h.tranches[0].name, "Tranche 1", "H1.1 a tranche keeps its declared name");
  eq(h.tranches[0].review_at, "2026-11-01T00:00:00Z", "H1.1 a tranche keeps its review date");
  eq(
    h.tranches.map((bucket) => bucket.projects.map((p) => p.key)),
    [["P1"], ["P2"], ["P3"]],
    "H1.1 projects are grouped by meta.tranche; an invalid tranche is unassigned",
  );
  const hP1 = h.projects.find((p) => p.key === "P1");
  const hP2 = h.projects.find((p) => p.key === "P2");
  const hP3 = h.projects.find((p) => p.key === "P3");
  eq(hP1.workPackagesTotal, 2, "H1.2 only work_package nodes count as work packages");
  eq(hP1.workPackagesAccepted, 1, "H1.2 accepted work packages are counted separately");
  eq(hP1.workPackagesOpen, 1, "H1.2 open work packages are counted separately");
  eq(
    hP1.workPackages.map((wp) => [wp.title, wp.status, wp.card_id]),
    [["WP one", "open", "card1"], ["WP two", "accepted", null]],
    "H1.2 a work package carries title, accepted/open status and card id",
  );
  eq(
    hP1.workPackages[0].issues.map((issue) => [issue.number, issue.phase]),
    [[101, "Open"]],
    "H1.2 a wp: label joins the work package (tree reused)",
  );
  eq(
    hP1.workPackages[1].issues.map((issue) => [issue.number, issue.phase]),
    [[102, "Completed"]],
    "H1.2 a legacy wbs_issues link joins and reads Completed",
  );
  eq(
    hP1.workPackages[0].cardProgress && hP1.workPackages[0].cardProgress.total,
    1,
    "H1.2 card progress is attached when the card has a progress row",
  );
  eq(hP1.measured, true, "H1.2 a project with evidence progress is measured");
  eq(
    [
      hP1.progress.done,
      hP1.progress.total,
      hP1.progress.state,
      hP1.progress.scenarios.total,
      hP1.progress.specs.total,
    ],
    [1, 2, "in_progress", 4, 2],
    "H1.2 evidence progress keeps done/total/state and scenario/spec denominators",
  );
  eq(
    hP1.issueCounts,
    { Open: 2, Claimed: 0, "In review": 0, Completed: 1, "Not planned": 0 },
    "H1.2 linked issue phases count work-package and project-level issues",
  );
  eq(hP2.workPackagesTotal, 1, "H1.2 P2 carries its work package");
  eq(hP2.workPackages[0].issues.length, 0, "H3.1 a work package with no issue is empty, never invented");
  eq(hP2.measured, false, "H3.1 an empty progress row is unmeasured, not 0%");
  eq(hP2.gaps.workPackagesWithoutIssue, 1, "H3.1 the work package without an issue is counted");
  eq(hP3.unassigned, true, "H1.1 a project with an invalid tranche is unassigned");
  eq(hP3.tranche, null, "H1.1 an unassigned project has no tranche number");
  eq(hP3.progress, null, "H3.1 absent progress is null");
  eq(hP3.measured, false, "H3.1 absent progress is unmeasured");
  eq(hP3.workPackages.length, 0, "H3.1 a project with no WBS work packages has none");
  eq(hP3.gaps.noWorkPackages, true, "H3.1 a project with no work packages is named");
  eq(
    h.gapCounts,
    {
      noWorkPackages: 1,
      workPackagesWithoutIssue: 1,
      projectsWithoutTranche: 1,
      issuesWithoutProject: 1,
      malformedWpLabels: 1,
    },
    "H3.1 the five gap classes are counted",
  );
  eq(h.totalGaps, 5, "H3.2 the gap count sums the classes");
  eq(
    h.gaps.issuesWithoutProject.numbers,
    [105],
    "H3.1 an issue with no wp: label and no project label is programme-level",
  );
  eq(h.gaps.malformedWpLabels.items[0].reason, "not a node UUID", "H3.1 malformed wp labels reuse wpLabelProblems");
  eq(
    h.gapClasses.map((cls) => cls.key),
    [
      "noWorkPackages",
      "workPackagesWithoutIssue",
      "projectsWithoutTranche",
      "issuesWithoutProject",
      "malformedWpLabels",
    ],
    "H3.2 the concrete gap classes are exported for rendering",
  );
  eq(
    {
      tranches: h.totals.tranches,
      projects: h.totals.projects,
      workPackages: h.totals.workPackages,
      accepted: h.totals.workPackagesAccepted,
      open: h.totals.workPackagesOpen,
      measured: h.totals.measuredProjects,
      unmeasured: h.totals.unmeasuredProjects,
      evidenceDone: h.totals.evidenceDone,
      evidenceTotal: h.totals.evidenceTotal,
      gaps: h.totals.gaps,
    },
    {
      tranches: 2,
      projects: 3,
      workPackages: 3,
      accepted: 1,
      open: 2,
      measured: 1,
      unmeasured: 2,
      evidenceDone: 1,
      evidenceTotal: 2,
      gaps: 5,
    },
    "H1.3 totals carry exact denominators and gap count",
  );

  // Empty/honest fixture: no work packages, no progress, no unassigned projects.
  const emptyRecord = {
    programme: {
      projects: [
        { id: "ep1", key: "E1", name: "Empty project", status: "active", meta: { tranche: 0, issues: [] } },
      ],
    },
    msp: {
      tranches: [{ id: "etr0", number: 0, name: "Tranche 0", state: "planned" }],
      wbs_nodes: [],
    },
    work: { progress: { project: {} } },
  };
  const e = P.programmeHierarchy(emptyRecord, []);
  eq(e.tranches.length, 1, "H2.1 a declared tranche renders even with no work packages");
  eq(e.projects[0].workPackages.length, 0, "H2.1 an empty project carries no work packages");
  eq(e.projects[0].gaps.noWorkPackages, true, "H2.1 no work packages is named, never 0% or 100%");
  eq(e.projects[0].progress, null, "H2.1 no evidence progress is null (unmeasured)");
  eq(e.projects[0].measured, false, "H2.1 no evidence progress is unmeasured");
  eq(
    e.gapCounts,
    {
      noWorkPackages: 1,
      workPackagesWithoutIssue: 0,
      projectsWithoutTranche: 0,
      issuesWithoutProject: 0,
      malformedWpLabels: 0,
    },
    "H2.1 the empty fixture counts only its real gap",
  );
  eq(
    {
      tranches: e.totals.tranches,
      projects: e.totals.projects,
      workPackages: e.totals.workPackages,
      workPackagesAccepted: e.totals.workPackagesAccepted,
      workPackagesOpen: e.totals.workPackagesOpen,
      measuredProjects: e.totals.measuredProjects,
      unmeasuredProjects: e.totals.unmeasuredProjects,
      evidenceDone: e.totals.evidenceDone,
      evidenceTotal: e.totals.evidenceTotal,
      gaps: e.totals.gaps,
    },
    {
      tranches: 1,
      projects: 1,
      workPackages: 0,
      workPackagesAccepted: 0,
      workPackagesOpen: 0,
      measuredProjects: 0,
      unmeasuredProjects: 1,
      evidenceDone: 0,
      evidenceTotal: 0,
      gaps: 1,
    },
    "H2.2 empty totals never invent a percentage or a measured project",
  );
  const emptyAll = P.programmeHierarchy({}, []);
  eq(
    { tranches: emptyAll.tranches.length, projects: emptyAll.projects.length, gaps: emptyAll.totalGaps },
    { tranches: 0, projects: 0, gaps: 0 },
    "H2.2 an empty record yields no structure and no invented gap",
  );

  // Normalising a derived hierarchy section, and reusing the pure function on a second record.
  const hrRecord = {
    programme: {
      projects: [
        { id: "r1", key: "R1", name: "Row one", status: "active", meta: { tranche: 5, issues: [] } },
        { id: "r2", key: "R2", name: "Row two", status: "active", meta: { issues: [] } },
      ],
      hierarchy: {
        tranches: [
          {
            number: 5,
            name: "Hierarchy T5",
            state: "active",
            projects: [
              {
                id: "r1",
                workPackages: [
                  { id: hUuid(9), title: "from hierarchy", status: "open", issues: [901] },
                ],
                progress: {
                  done: 1,
                  total: 1,
                  state: "done",
                  scenarios: { evidenced: 1, total: 1 },
                  specs: { authored: 1, total: 1 },
                },
              },
            ],
          },
        ],
      },
    },
    msp: {
      tranches: [{ number: 5, name: "Snapshot T5", state: "active" }],
      wbs_nodes: [],
    },
    work: { progress: { project: {} } },
  };
  const hrIssues = [{ number: 901, state: "OPEN", labels: [], prs: [] }];
  const hr = P.programmeHierarchy(hrRecord, hrIssues);
  eq(hr.source, "hierarchy", "H4.1 a derived hierarchy section is preferred when present");
  eq(hr.tranches[0].name, "Hierarchy T5", "H4.1 the hierarchy tranche row is normalised");
  eq(hr.projects[0].workPackages[0].title, "from hierarchy", "H4.1 hierarchy work packages are normalised");
  eq(hr.projects[0].measured, true, "H4.1 hierarchy progress is normalised");
  eq(
    hr.projects.find((p) => p.key === "R2").unassigned,
    true,
    "H4.1 a row the hierarchy omits is unassigned, never invented into a tranche",
  );

  const secondRecord = {
    tranches: [{ number: 3, name: "Tranche 3", state: "planned" }],
    programme: {
      projects: [{ id: "s1", key: "S1", name: "Second programme project", status: "active", meta: { tranche: 3, issues: [] } }],
    },
    msp: {
      wbs_nodes: [
        { id: hUuid(21), project_id: "s1", kind: "work_package", title: "second WP", status: "accepted" },
      ],
    },
    work: { progress: { project: { s1: { done: 1, total: 1, state: "done" } } } },
  };
  const secondIssues = [
    { number: 201, state: "OPEN", labels: [{ name: `wp:${hUuid(21)}` }, { name: "S1" }], prs: [] },
  ];
  const s = P.programmeHierarchy(secondRecord, secondIssues);
  eq(s.tranches.length, 1, "H4.2 a second programme uses its own tranches");
  eq(s.tranches[0].number, 3, "H4.2 record.tranches fallback is read");
  eq(s.projects[0].workPackagesAccepted, 1, "H4.2 the second project counts its accepted work package");
  eq(s.projects[0].measured, true, "H4.2 the second project reads its evidence progress");
  eq(h.totals.projects, 3, "H4.2 the first result is unchanged (pure, no shared state)");
}

/* ------------------------------------------------- the committed data itself */
// #4148 re-baselined the programme seed and definition to the A3 plan
// (docs/plans/architecture/a3-remediation-plan.json) and the issue registry's wp: labels now
// name A3 work packages. The live snapshot (msp.json) carries the record before the A4
// re-baseline, so a label's node may be in the snapshot OR in the tracked A3 plan. An id in
// neither is still invented and fails closed.
// The standalone issue registry was retired in conveyor#4369; when the published snapshot is
// present its embedded issue_registry is the retained check, otherwise only the negative
// unknown-node assertion below runs.
const dataNodes = JSON.parse(fs.readFileSync(path.join(DESIGN, "data", "msp.json"), "utf8")).wbs_nodes;
const programmeDoc = JSON.parse(fs.readFileSync(path.join(DESIGN, "data", "programme.json"), "utf8"));
const dataProjects = programmeDoc.projects;
const committedRegistry = programmeDoc.issue_registry;
const committed = committedRegistry && Array.isArray(committedRegistry.issues)
  ? committedRegistry.issues
  : null;
const a3Plan = JSON.parse(
  fs.readFileSync(path.join(ROOT, "docs", "plans", "architecture", "a3-remediation-plan.json"), "utf8"),
);
const knownNodes = [...dataNodes, ...(a3Plan.wbs_nodes || [])];
const knownProjects = [...dataProjects, ...(a3Plan.projects || [])];
if (committed !== null) {
  eq(
    P.wpLabelProblems(knownNodes, committed, knownProjects),
    [],
    "P1.4 the committed registry carries no invented wp label",
  );
}
// The union is not a blanket acceptance: an id in neither source is still an unknown node.
eq(
  P.wpLabelProblems(knownNodes, [{ number: 0, state: "OPEN", labels: [{ name: `wp:${uuid(9)}` }] }], knownProjects).map(
    (problem) => problem.reason,
  ),
  ["unknown node"],
  "P1.4 an id in neither the snapshot nor the A3 plan is still an unknown node",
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
  ["programmeHierarchy", "the public L1 dashboard reads the pure programme hierarchy"],
  ['data-pf="hierarchy"', "the public L1 dashboard carries the hierarchy panel"],
  [
    "Programme progress — tranche → project → work package",
    "the hierarchy panel is named",
  ],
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
