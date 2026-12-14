#!/usr/bin/env node
/*
 * check-delivery.cjs — the delivery unit page (#782 P2).
 *
 * The renderer is pure (`window.CONVEYOR_DELIVERY.unitDetail`), so this check loads it with a
 * stubbed window and renders a fixture: a complete unit with every link, a unit with no closure,
 * and an id that names no row. When the committed snapshot carries a `delivery` section it is
 * checked too; a snapshot that predates #782 is skipped, because the publish pipeline regenerates
 * it (the issue's deployment prerequisite) rather than this check inventing the rows.
 *
 * Run: node docs/design/scripts/check-delivery.cjs
 */
"use strict";

const fs = require("node:fs");
const path = require("node:path");

global.window = {};
require(path.join(__dirname, "..", "delivery.js"));
const D = global.window.CONVEYOR_DELIVERY;

const failures = [];
const ok = (label) => console.log(`ok   ${label}`);
const bad = (label) => {
  failures.push(label);
  console.log(`FAIL ${label}`);
};

if (!D || typeof D.unitDetail !== "function") {
  console.log("FAIL window.CONVEYOR_DELIVERY.unitDetail is not exported");
  process.exit(1);
}

const fixture = {
  programme: {
    projects: [{ key: "unit-a" }, { key: "unit-b" }],
  },
  delivery: {
    units: [
      {
        id: "unit-a",
        project_key: "unit-a",
        repo: "nonagenticai/conveyor",
        lane: "issue/782-unit-record-site",
        issue_ref: "nonagenticai/conveyor#782",
        status: "closed",
        steps: [
          {
            step: "branch",
            evidence: {},
            recorded_at: "2026-11-27T06:00:00Z",
          },
          {
            step: "pull_request",
            evidence: { pr_url: "https://github.com/nonagenticai/conveyor/pull/900" },
            recorded_at: "2026-11-27T06:10:00Z",
          },
        ],
        gates: [
          { gate: "review", status: "approved", decided_at: "2026-11-27T06:20:00Z" },
          { gate: "merge", status: "approved", decided_at: "2026-11-27T06:30:00Z" },
          { gate: "deploy", status: "approved", decided_at: "2026-11-27T06:40:00Z" },
        ],
        closure: {
          pr_url: "https://github.com/nonagenticai/conveyor/pull/900",
          ci_run_id: "45900000000",
          ci_verdict: "green",
          merge_sha: "abc1234",
          deployed_digest: "sha256:feed",
          live_check: { ok: true },
          reviewer: "A Reviewer",
        },
      },
      {
        id: "unit-b",
        project_key: "unit-b",
        repo: "nonagenticai/conveyor",
        lane: "issue/901-bare",
        issue_ref: "not recorded",
        status: "chartered",
        steps: [],
        gates: [],
        closure: "not recorded",
      },
    ],
  },
  programme_health: {
    units: { total: 2, by_status: { closed: 1, chartered: 1 } },
  },
};

const projectKeys = new Set(fixture.programme.projects.map((row) => row.key));
const units = fixture.delivery.units;
const unresolved = units.filter((unit) => !projectKeys.has(unit.project_key));
if (unresolved.length === 0) {
  ok("every unit's project_key resolves to a programme project row");
} else {
  bad(`units with no programme row: ${unresolved.map((unit) => unit.project_key).join(", ")}`);
}

// 1. The complete unit renders the charter, every step, every gate and every closure link.
const full = D.unitDetail(fixture, "782");
const wanted = [
  "https://github.com/nonagenticai/conveyor/issues/782",
  "https://github.com/nonagenticai/conveyor/pull/900",
  "https://github.com/nonagenticai/conveyor/actions/runs/45900000000",
  "abc1234",
  "sha256:feed",
  "A Reviewer",
  "branch",
  "pull_request",
  "review",
  "merge",
  "deploy",
];
const missing = wanted.filter((needle) => !full.includes(needle));
if (missing.length === 0) {
  ok("the complete unit renders its issue, PR, CI run, merge, digest, reviewer, steps and gates");
} else {
  bad(`the complete unit is missing: ${missing.join(", ")}`);
}

// 2. An evidenced closure never renders as an absent value.
const closureTable = full.slice(full.indexOf("<h3>Closure</h3>"));
if (closureTable.includes("—")) {
  bad("the complete unit's closure renders — for an evidenced field");
} else {
  ok("the complete unit's closure has no — for an evidenced field");
}

// 3. An id that names no row says `not recorded` and renders no fixture.
const absent = D.unitDetail(fixture, "9999");
if (absent.includes("not recorded") && !absent.includes("pull/900")) {
  ok("an id that names no row says not recorded and renders no unit");
} else {
  bad("an id that names no row must say not recorded and render no unit");
}

// 4. Every unit renders non-empty HTML.
for (const unit of units) {
  if (unit.issue_ref === "not recorded") continue;
  const issue = unit.issue_ref.slice(unit.issue_ref.lastIndexOf("#") + 1);
  if (D.unitDetail(fixture, issue).trim().length > 0) {
    ok(`unit ${unit.project_key} renders`);
  } else {
    bad(`unit ${unit.project_key} renders empty HTML`);
  }
}

// 5. programme_health totals agree with the unit rows.
const health = fixture.programme_health.units;
const statusSum = Object.values(health.by_status).reduce((sum, count) => sum + count, 0);
if (health.total === units.length && health.total === statusSum) {
  ok("programme_health.unit totals agree with the unit rows");
} else {
  bad(`programme_health totals ${health.total}/${statusSum} disagree with ${units.length} units`);
}

// The committed snapshot is the real data when it carries the section; a snapshot that predates
// #782 is skipped rather than reding the pack before the publish regenerates it.
const snapshotPath = path.join(__dirname, "..", "data", "snapshot.js");
if (fs.existsSync(snapshotPath)) {
  global.window = {};
  require(snapshotPath);
  const real = global.window.CONVEYOR_SNAPSHOT;
  if (real && real.delivery && Array.isArray(real.delivery.units)) {
    const realKeys = new Set(
      ((real.programme && real.programme.projects) || []).map((row) => row.key),
    );
    const dangling = real.delivery.units.filter((unit) => !realKeys.has(unit.project_key));
    if (dangling.length === 0) {
      ok("the committed snapshot's delivery units all resolve to project rows");
    } else {
      bad(
        `the committed snapshot has units with no project row: ${dangling
          .map((unit) => unit.project_key)
          .join(", ")}`,
      );
    }
    const realHealth = (real.programme_health && real.programme_health.units) || null;
    const realSum = realHealth
      ? Object.values(realHealth.by_status || {}).reduce((sum, count) => sum + count, 0)
      : -1;
    if (realHealth && realHealth.total === real.delivery.units.length && realHealth.total === realSum) {
      ok("the committed snapshot's programme_health totals agree");
    } else {
      bad("the committed snapshot's programme_health totals disagree with its units");
    }
  } else {
    console.log("skip: the committed snapshot predates the delivery section (publish regenerates it)");
  }
}

// 6. #1322: the tranche level stays visible with the record's measure after the tranche ends,
// and a tranche the record carries with no member project still renders its level.
const trancheArtefacts = {
  stateByNumber: new Map([
    [1, { id: "t-1", number: 1, state: "closed" }],
    [2, { id: "t-2", number: 2, state: "stopped" }],
    [3, { id: "t-3", number: 3, state: "planned" }],
  ]),
};
const trancheProjects = [
  { id: "p-1", key: "unit-a", tranche: 1, state: "completed", done: 2, total: 2 },
  { id: "p-2", key: "unit-b", tranche: 2, state: "completed", done: 1, total: 1 },
];
const trancheProgress = {
  tranche: {
    "t-2": {
      done: 1,
      total: 1,
      state: "in_progress",
      scenarios: { evidenced: 7, total: 9 },
      specs: { authored: 3, total: 4 },
      unproven: 0,
      inconsistent: 0,
    },
    "t-3": {
      done: 0,
      total: 0,
      state: "empty",
      scenarios: { evidenced: 2, total: 5 },
      specs: { authored: 1, total: 2 },
      unproven: 0,
      inconsistent: 0,
    },
  },
};
const trancheRows = D.trancheRows(trancheProjects, trancheArtefacts, trancheProgress);
const stopped = trancheRows.find((row) => row.group && row.id === "tranche-2");
if (
  stopped &&
  stopped.label.includes("Tranche 2 · stopped") &&
  stopped.sub.includes("7/9 scenarios") &&
  stopped.sub.includes("3/4 specs")
) {
  ok("TR.1 a stopped tranche's row carries the record's scenarios and specs");
} else {
  bad(`TR.1 the stopped tranche row is missing its measure: ${JSON.stringify(stopped && stopped.sub)}`);
}
const recordedOnly = trancheRows.find((row) => row.group && row.id === "tranche-3");
if (
  recordedOnly &&
  recordedOnly.sub.includes("0 projects") &&
  recordedOnly.sub.includes("2/5 scenarios") &&
  recordedOnly.sub.includes("1/2 specs")
) {
  ok("a tranche the record carries with no member project still renders its level");
} else {
  bad(
    `a recorded tranche with no member project did not render: ${JSON.stringify(
      recordedOnly && recordedOnly.sub,
    )}`,
  );
}
const table = D.ganttTable(trancheRows);
const wantedTable = ["Tranche 2 · stopped", "7/9 scenarios", "3/4 specs", "Tranche 3 · planned"];
const missingTable = wantedTable.filter((needle) => !table.includes(needle));
if (missingTable.length === 0) {
  ok("TR.2 the table view lists the tranche level and its record measure");
} else {
  bad(`TR.2 the table view is missing: ${missingTable.join(", ")}`);
}

// #2043: the assessment panel is a pure reader. It names NOT MEASURED rather than zero,
// carries the flags and the baseline gap, and renders the sampled unit evidence.
// @verify=DELIVTRUTH.4 no planned bar is drawn without plan dates; the baseline gap is stated.
// @verify=DELIVTRUTH.5 an open row is observed activity to the snapshot clock, distinct from
//                        a completed span, at all three levels.
const assessmentFixture = {
  schema: "design-pack-assessment/v1",
  generated_at: "2026-12-10T07:18:55Z",
  sources: { github: "measured" },
  clocks: {
    snapshot: { generated_at: "2026-12-09T19:29:22Z", git_sha: "87e1531e" },
    control: { measured_at: "2026-12-10T07:18:55Z", stale_after_seconds: 21600 },
  },
  tiers: {
    verified: { count: 0, state: "not_measured", reason: "delivery.units is empty" },
    merged: { count: 113, unproven: 7, sampled: 120, total: 892, state: "measured" },
    active: { count: 17, state: "measured" },
    claimed_only: { count: 10, state: "measured" },
    documented_only: { count: 0, state: "measured" },
    blocked: { count: 2, state: "measured" },
  },
  flags: [
    {
      id: "over_cap",
      label: "WIP over cap",
      value: "24 lanes vs cap 8",
      tone: "bad",
      source: "control.wip",
    },
    {
      id: "no_baseline",
      label: "Plan model (kanban)",
      value: "111 of 111 WBS nodes sized (430 pts) · longest chain 12 · widest layer 4",
      tone: "info",
      source: "snapshot.programme + snapshot.msp",
    },
  ],
  plan: {
    baseline: false,
    planned_rows: 0,
    schedule_baseline_rows: 44,
    dated_baselines: 0,
    note: "No project or tranche planned start/end exists in the pack",
    kanban: {
      state: "measured",
      effort: {
        state: "measured",
        nodes: 111,
        sized: 111,
        unsized: 0,
        points: 430,
        open_points: 120,
      },
      sequence: {
        state: "measured",
        edges: 176,
        cycle: false,
        chain_length: 2,
        chain: ["S02", "S01", "S00"],
        projects: 14,
      },
      parallel: { state: "measured", cycle: false, width: 4, depth: 8, projects: 14 },
      note: "kanban: work is done when it is done — effort, sequencing and parallel width are the plan; dates are not required",
    },
  },
  units: [
    {
      number: 2028,
      title: "ci: the design-pack publish triggers on every input it reads",
      state: "closed",
      closed_at: "2026-12-10T07:14:01Z",
      tier: "merged",
      prs: [
        {
          number: 2035,
          merged_at: "2026-12-10T07:13:59Z",
          url: "https://github.com/nonagenticai/conveyor/pull/2035",
        },
      ],
      evidence: ["https://github.com/nonagenticai/conveyor/issues/2028"],
    },
  ],
};
const assessmentNow = Date.parse("2026-12-10T08:00:00Z");
const assessmentHtml = D.assessmentPanel(assessmentFixture, assessmentNow);
const assessmentWanted = [
  "Merged (linked PR)",
  "113",
  "7 closed units have no linked PR",
  "892 closed units total",
  "120 sampled",
  "NOT MEASURED",
  "delivery.units is empty",
  "Plan model (kanban)",
  "111 of 111 WBS nodes sized (430 pts)",
  "longest dependency chain 2",
  "widest parallel layer 4",
  "0 planned row(s)",
  "44 schedule baseline(s)",
  "WIP over cap",
  "pull/2035",
  "https://github.com/nonagenticai/conveyor/issues/2028",
];
const assessmentMissing = assessmentWanted.filter((needle) => !assessmentHtml.includes(needle));
if (!assessmentMissing.length) {
  ok("the assessment panel names the tiers, the flags, the kanban plan and the sampled evidence");
} else {
  bad(`the assessment panel is missing: ${assessmentMissing.join(", ")}`);
}
// @verify=KANBAN.3 the plan is the kanban model rendered as information: the flag's tone is
// info (never bad) and no copy says dates are required or that no bar is a plan.
const planFlagInfo = /class="assess-flag info"><strong>Plan model \(kanban\)<\/strong>/.test(
  assessmentHtml,
);
if (
  planFlagInfo &&
  !/no bar below is a plan|No schedule baseline|dates are required/.test(assessmentHtml)
) {
  ok("KANBAN.3 the plan flag is info, names the kanban measures and no copy requires dates");
} else {
  bad("KANBAN.3 the plan flag is not info, does not name the measures, or a copy requires dates");
}
if (!assessmentHtml.includes("STALE")) {
  ok("a fresh control snapshot is not labelled stale");
} else {
  bad("a fresh control snapshot is labelled stale");
}
const staleHtml = D.assessmentPanel(
  assessmentFixture,
  Date.parse("2026-12-10T14:00:00Z"),
);
if (staleHtml.includes("STALE")) {
  ok("an assessment older than stale_after is labelled stale");
} else {
  bad("a stale assessment is not labelled");
}
if (D.assessmentPanel(null).includes("NOT MEASURED")) {
  ok("an absent assessment is NOT MEASURED, never zero");
} else {
  bad("an absent assessment must be NOT MEASURED");
}

// A Gantt with no plan dates draws no planned bar; an open row is visibly observed activity.
const ganttRows = [
  {
    id: "open",
    name: "open work package",
    sub: "",
    status: "active",
    state: "in_progress",
    start: Date.parse("2026-12-01T00:00:00Z"),
    end: Date.parse("2026-12-10T06:00:00Z"),
    done: 0,
    total: 1,
  },
  {
    id: "done",
    name: "done work package",
    sub: "",
    status: "closed",
    state: "completed",
    start: Date.parse("2026-11-01T00:00:00Z"),
    end: Date.parse("2026-11-10T00:00:00Z"),
    done: 1,
    total: 1,
  },
];
const ganttHtml = D.gantt(ganttRows, {});
if (!ganttHtml.includes("gantt-plan")) {
  ok("no plan bar is drawn when no plan dates exist");
} else {
  bad("a plan bar was drawn without plan dates");
}
if ((ganttHtml.match(/gantt-open/g) || []).length === 1) {
  ok("the open row carries the observed-activity class and the completed row does not");
} else {
  bad(
    `gantt-open appears ${(ganttHtml.match(/gantt-open/g) || []).length} times, expected 1`,
  );
}
if (ganttHtml.includes("activity observed to the snapshot clock")) {
  ok("the open row's title says it is observed activity, not a plan");
} else {
  bad("the open row's title does not say observed activity");
}
if (D.ganttTable(ganttRows).includes("activity observed")) {
  ok("the table view also says activity observed");
} else {
  bad("the table view still calls an open row in progress");
}

// #2065 @verify=DELIVVIEW.1 the portfolio level is the tranche chain: one row per tranche, its
// authorisation/review markers, and the contradiction of a "closed" tranche with active projects.
const pinnedClock = Date.parse("2026-12-10T08:00:00Z");
const trancheIndex = new Map([
  [
    "p-0",
    {
      id: "p-0",
      tranche: 0,
      state: "completed",
      start: Date.parse("2026-11-13T00:00:00Z"),
      end: Date.parse("2026-11-18T00:00:00Z"),
    },
  ],
  [
    "p-3a",
    {
      id: "p-3a",
      tranche: 3,
      state: "in_progress",
      start: Date.parse("2026-11-20T00:00:00Z"),
      end: pinnedClock,
    },
  ],
  [
    "p-3b",
    {
      id: "p-3b",
      tranche: 3,
      state: "completed",
      start: Date.parse("2026-11-21T00:00:00Z"),
      end: Date.parse("2026-11-28T00:00:00Z"),
    },
  ],
]);
const trancheMspFixture = {
  tranches: [
    {
      number: 0,
      state: "closed",
      created_at: "2026-11-17T00:00:00Z",
      authorised_at: null,
      review_at: "2026-11-17T00:00:00Z",
    },
    {
      number: 3,
      state: "closed",
      created_at: "2026-11-17T00:00:00Z",
      authorised_at: "2026-11-22T00:00:00Z",
      review_at: "2026-11-28T00:00:00Z",
    },
    {
      number: 14,
      state: "planned",
      created_at: "2026-12-06T00:00:00Z",
      authorised_at: null,
      review_at: null,
    },
  ],
  tranche_reconciliation: [
    {
      number: 0,
      declared_state: "closed",
      flags: [],
      projects: { total: 1, closed: 1, active: 0, archived: 0 },
      review: { decided_at: "2026-11-18T00:00:00Z", decision: "continue" },
    },
    {
      number: 3,
      declared_state: "closed",
      flags: [],
      projects: { total: 2, closed: 1, active: 1, archived: 0 },
      review: { decided_at: "2026-11-28T00:00:00Z", decision: "continue" },
    },
    {
      number: 14,
      declared_state: "planned",
      flags: ["review_missing"],
      projects: { total: 1, closed: 0, active: 1, archived: 0 },
      review: null,
    },
  ],
};
const trancheTimeline = D.trancheTimelineRows(
  {},
  trancheMspFixture,
  trancheIndex,
  pinnedClock,
);
if (trancheTimeline.length === 3) {
  ok("DELIVVIEW.1 one row is drawn per tranche");
} else {
  bad(`DELIVVIEW.1 drew ${trancheTimeline.length} tranche rows, expected 3`);
}
const tranche3 = trancheTimeline.find((row) => row.id === "tranche-3");
const trancheWarnings = ((tranche3 && tranche3.warnings) || []).join(" | ");
if (
  tranche3 &&
  tranche3.warnings.includes("1 active project in a tranche declared closed") &&
  tranche3.markers.some((marker) => marker.kind === "auth") &&
  tranche3.markers.some((marker) => marker.kind === "review")
) {
  ok("DELIVVIEW.1 a closed tranche with active projects carries the warning and its markers");
} else {
  bad(`DELIVVIEW.1 the contradiction/markers are missing: ${trancheWarnings}`);
}
const plannedTranche = trancheTimeline.find((row) => row.id === "tranche-14");
if (
  plannedTranche &&
  plannedTranche.planned === true &&
  plannedTranche.state === "planned" &&
  plannedTranche.end === pinnedClock
) {
  ok("DELIVVIEW.1 a planned tranche with no activity ends at the snapshot clock");
} else {
  bad("DELIVVIEW.1 a planned tranche is not drawn as planned to the snapshot clock");
}
const trancheHtml = D.gantt(trancheTimeline, { clock: pinnedClock });
if (
  trancheHtml.includes("gantt-marker m-auth") &&
  trancheHtml.includes("gantt-marker m-review") &&
  trancheHtml.includes("gantt-planned") &&
  trancheHtml.includes("gantt-warn") &&
  !/class="gantt-plan"/.test(trancheHtml)
) {
  ok("DELIVVIEW.1 the tranche gantt carries markers and a planned bar, and no baseline plan bar");
} else {
  bad("DELIVVIEW.1 the tranche gantt is missing a marker, the planned class or invented a plan bar");
}

// @verify=DELIVVIEW.2 the programme level keeps one row per project, adds the schedule baseline
// marker and drills into the Delivery project level.
const programmeRow = {
  id: "proj-1",
  key: "P1",
  name: "Project one",
  tranche: 3,
  state: "completed",
  status: "closed",
  start: Date.parse("2026-11-20T00:00:00Z"),
  end: Date.parse("2026-11-28T00:00:00Z"),
  markers: [{ at: Date.parse("2026-11-22T00:00:00Z"), kind: "baseline", label: "schedule baseline taken" }],
  wording: "record",
  href: "#delivery/project/proj-1",
};
const programmeHtml = D.gantt([programmeRow], { clock: pinnedClock });
if (
  programmeHtml.includes("gantt-marker m-baseline") &&
  programmeHtml.includes("#delivery/project/proj-1") &&
  programmeHtml.includes("closed in record")
) {
  ok("DELIVVIEW.2 a project row carries its baseline marker, drill-down and record wording");
} else {
  bad("DELIVVIEW.2 a project row is missing its baseline marker, drill-down or record wording");
}

// @verify=DELIVVIEW.3 the project level draws WBS deliverables and root-card activity, never an
// invented date and never the empty work-package read model.
const projectWorkFixture = {
  boards: [{ id: "b-1", project_id: "proj-1" }],
  lists: [
    { id: "l-done", name: "Done", kind: "done" },
    { id: "l-active", name: "Active", kind: "active" },
  ],
  cards: [
    {
      id: "c-done",
      board_id: "b-1",
      name: "root done",
      list_id: "l-done",
      created_at: "2026-11-20T00:00:00Z",
      list_changed_at: "2026-11-25T00:00:00Z",
      updated_at: "2026-11-25T00:00:00Z",
      archived_at: "2026-11-25T00:00:00Z",
    },
    {
      id: "c-open",
      board_id: "b-1",
      name: "root open",
      list_id: "l-active",
      created_at: "2026-12-01T00:00:00Z",
      list_changed_at: "2026-12-02T00:00:00Z",
      updated_at: "2026-12-02T00:00:00Z",
      archived_at: null,
    },
    {
      id: "c-child",
      board_id: "b-1",
      parent_card_id: "c-open",
      name: "child",
      list_id: "l-active",
      created_at: "2026-12-01T00:00:00Z",
      updated_at: "2026-12-02T00:00:00Z",
    },
  ],
};
const projectMspFixture = {
  wbs_nodes: [
    {
      id: "w-accepted",
      project_id: "proj-1",
      title: "Accepted deliverable",
      kind: "deliverable",
      status: "accepted",
      created_at: "2026-11-21T00:00:00Z",
      updated_at: "2026-11-21T01:00:00Z",
      evidence: ["docs/evidence/a.md", "docs/evidence/b.md"],
    },
    {
      id: "w-open",
      project_id: "proj-1",
      title: "Open deliverable",
      kind: "work_package",
      status: "open",
      created_at: "2026-11-22T00:00:00Z",
      updated_at: "2026-11-22T00:00:00Z",
      evidence: [],
    },
    {
      id: "w-undated",
      project_id: "proj-1",
      title: "Undated deliverable",
      kind: "phase",
      status: "open",
      created_at: null,
      updated_at: null,
      evidence: [],
    },
  ],
};
const projectRowsFixture = D.projectDeliveryRows(
  projectMspFixture,
  projectWorkFixture,
  { id: "proj-1", key: "P1" },
  pinnedClock,
);
const wbsRows = projectRowsFixture.filter((row) => row.kind === "wbs");
const cardRows = projectRowsFixture.filter((row) => row.kind === "card");
const acceptedRow = wbsRows.find((row) => row.id === "wbs-w-accepted");
const openRow = wbsRows.find((row) => row.id === "wbs-w-open");
const undatedRow = wbsRows.find((row) => row.id === "wbs-w-undated");
if (
  wbsRows.length === 3 &&
  cardRows.length === 2 &&
  acceptedRow &&
  acceptedRow.state === "completed" &&
  openRow &&
  openRow.end === pinnedClock &&
  undatedRow &&
  undatedRow.start == null &&
  !cardRows.some((row) => row.id === "card-c-child")
) {
  ok("DELIVVIEW.3 WBS and root-card rows render; an undated node invents no date");
} else {
  bad("DELIVVIEW.3 the project rows are missing, or a child card/undated node is wrong");
}
const projectHtml = D.gantt(projectRowsFixture, { clock: pinnedClock });
if (
  projectHtml.includes("Deliverables · WBS") &&
  projectHtml.includes("Work · card activity") &&
  projectHtml.includes("no dated activity") &&
  projectHtml.includes("closed in record") &&
  !/class="gantt-plan"/.test(projectHtml)
) {
  ok("DELIVVIEW.3 the project gantt labels scope and work, states an undated node and no plan bar");
} else {
  bad("DELIVVIEW.3 the project gantt is missing its scope/work labels or invented a plan bar");
}

// @verify=DELIVVIEW.4 the verdict is the measured sentence above the tiles.
const verdictWanted = [
  "892 closed unit issues",
  "113 of 120 sampled link a merged PR",
  "7 unproven",
  "0 verified (NOT MEASURED",
  "Plan model (kanban): 111 of 111 WBS nodes sized (430 pts)",
  "longest dependency chain 2",
  "widest parallel layer 4; dates not used",
  "Open work: 17 active",
];
const verdictMissing = verdictWanted.filter((needle) => !assessmentHtml.includes(needle));
if (!verdictMissing.length) {
  ok("DELIVVIEW.4 the verdict states the closed, merged, unproven, verified and plan facts");
} else {
  bad(`DELIVVIEW.4 the verdict is missing: ${verdictMissing.join(", ")}`);
}

// @verify=DELIVVIEW.5 one clock: the line, the legend and the open row all use the snapshot clock.
if (
  trancheHtml.includes("snapshot clock · 10 Dec 2026") &&
  trancheHtml.includes("title=\"snapshot clock · 10 Dec 2026\"") &&
  programmeHtml.includes("closed in the record — not a verified delivery")
) {
  ok("DELIVVIEW.5 the gantt line and legend use the snapshot clock and name record closure");
} else {
  bad("DELIVVIEW.5 the gantt line or legend does not use the snapshot clock");
}

// #2144 @verify=DELIVGATE.1 the programme producer adds the schedule-baseline marker and the
// Delivery drill-down; the fixture carries neither, so deleting the producer fails this check.
const producerRows = [
  { id: "p-1", kind: "project", name: "Project one", href: null, markers: [] },
  { group: true, id: "g-1", label: "Group" },
  {
    id: "p-2",
    kind: "project",
    name: "Project two",
    href: null,
    markers: [{ at: 1, kind: "review", label: "existing" }],
  },
];
const producerMsp = {
  project_baselines: [
    { project_id: "p-1", kind: "schedule", taken_at: "2026-11-21T00:00:00Z" },
    { project_id: "p-1", kind: "cost", taken_at: "2026-11-22T00:00:00Z" },
    { project_id: "p-2", kind: "schedule", taken_at: "not-a-date" },
  ],
};
const deliveryProducerRows = D.programmeTimelineRows(producerRows, producerMsp, {
  delivery: true,
});
const produced = deliveryProducerRows.find((row) => row.id === "p-1");
const producedTwo = deliveryProducerRows.find((row) => row.id === "p-2");
const publicProducerRows = D.programmeTimelineRows(producerRows, producerMsp, {});
const producedPublic = publicProducerRows.find((row) => row.id === "p-1");
const scheduleMarker =
  produced &&
  produced.markers.find(
    (marker) =>
      marker.kind === "baseline" &&
      marker.at === Date.parse("2026-11-21T00:00:00Z"),
  );
if (
  produced &&
  produced.href === "#delivery/project/p-1" &&
  produced.wording === "record" &&
  scheduleMarker &&
  produced.markers.length === 1 &&
  producedTwo &&
  producedTwo.markers.length === 1 &&
  producedTwo.markers[0].kind === "review" &&
  deliveryProducerRows[1].group === true &&
  producedPublic &&
  producedPublic.href === "#projects/p-1" &&
  producedPublic.markers.length === 0
) {
  ok("DELIVGATE.1 the producer adds the schedule marker and drill-down; a cost/undated baseline adds nothing");
} else {
  bad("DELIVGATE.1 the programme producer does not add the expected marker, link or public behaviour");
}

// @verify=DELIVGATE.2 the tranche rows carry the live projects, an Unassigned row and the
// reconciliation disagreement as a warning.
const reconcileIndex = new Map([
  [
    "a",
    {
      id: "a",
      tranche: 0,
      state: "completed",
      status: "closed",
      start: Date.parse("2026-11-13T00:00:00Z"),
      end: Date.parse("2026-11-18T00:00:00Z"),
    },
  ],
  [
    "b",
    {
      id: "b",
      tranche: 14,
      state: "in_progress",
      status: "active",
      start: Date.parse("2026-12-06T00:00:00Z"),
      end: pinnedClock,
    },
  ],
  [
    "c",
    {
      id: "c",
      tranche: 14,
      state: "in_progress",
      status: "active",
      start: Date.parse("2026-12-07T00:00:00Z"),
      end: pinnedClock,
    },
  ],
  [
    "d",
    {
      id: "d",
      key: "DRAFT-PROJ",
      tranche: null,
      state: "in_progress",
      status: "draft",
      start: Date.parse("2026-12-06T00:00:00Z"),
      end: pinnedClock,
    },
  ],
  [
    "e",
    {
      id: "e",
      key: "ACTIVE-PROJ",
      tranche: null,
      state: "in_progress",
      status: "active",
      start: Date.parse("2026-12-08T00:00:00Z"),
      end: pinnedClock,
    },
  ],
]);
const reconcileMsp = {
  tranches: [
    { number: 0, state: "closed", created_at: "2026-11-17T00:00:00Z" },
    { number: 14, state: "planned", created_at: "2026-12-06T00:00:00Z" },
  ],
  tranche_reconciliation: [
    {
      number: 0,
      declared_state: "closed",
      flags: [],
      projects: { total: 1, closed: 1, active: 0, archived: 0 },
      review: { decided_at: "2026-11-18T00:00:00Z", decision: "continue" },
    },
    {
      number: 14,
      declared_state: "planned",
      flags: ["review_missing"],
      projects: { total: 1, closed: 0, active: 1, archived: 0 },
      review: null,
    },
  ],
};
const reconciledRows = D.trancheTimelineRows(
  {},
  reconcileMsp,
  reconcileIndex,
  pinnedClock,
);
const tranche14 = reconciledRows.find((row) => row.id === "tranche-14");
const unassigned = reconciledRows.find((row) => row.id === "tranche-unassigned");
const totalProjects = reconciledRows.reduce((sum, row) => sum + Number(row.total || 0), 0);
if (
  reconciledRows.length === 3 &&
  tranche14 &&
  tranche14.total === 2 &&
  tranche14.warnings.some((warning) =>
    /reconciliation says 1 project \(1 active\); 2 live \(2 active\)/.test(warning),
  ) &&
  unassigned &&
  unassigned.total === 2 &&
  /no tranche/.test(unassigned.sub) &&
  unassigned.sub.includes("DRAFT-PROJ") &&
  unassigned.sub.includes("ACTIVE-PROJ") &&
  totalProjects === 5
) {
  ok("DELIVGATE.2 the tranche row carries the live count, the Unassigned row names its projects and the disagreement is named");
} else {
  bad("DELIVGATE.2 the tranche rows do not reconcile with the live project set (or the warning is missing)");
}

// @verify=DELIVGATE.3 the vertical line's left offset is the snapshot clock's offset in the
// domain, not the reader's wall clock. The check runs hours after the pinned 08:00Z, so a
// Date.now() mutant lands on a different offset and fails.
const clockRow = {
  id: "open",
  name: "open",
  sub: "",
  status: "active",
  state: "in_progress",
  start: Date.parse("2026-12-01T00:00:00Z"),
  end: pinnedClock,
  done: 0,
  total: 1,
};
const clockHtml = D.gantt([clockRow], { clock: pinnedClock });
const fromMatch = clockHtml.match(/data-from="(-?\d+)"/);
const toMatch = clockHtml.match(/data-to="(-?\d+)"/);
const leftMatch = clockHtml.match(/class="gantt-now" style="left:([0-9.]+)%"/);
const from = fromMatch ? Number(fromMatch[1]) : NaN;
const to = toMatch ? Number(toMatch[1]) : NaN;
const left = leftMatch ? Number(leftMatch[1]) : NaN;
const expectedLeft = ((pinnedClock - from) / (to - from)) * 100;
if (
  Number.isFinite(from) &&
  Number.isFinite(to) &&
  Number.isFinite(left) &&
  Math.abs(left - expectedLeft) <= 0.01 &&
  clockRow.end === pinnedClock &&
  clockHtml.includes("snapshot clock · 10 Dec 2026")
) {
  ok("DELIVGATE.3 the line's left offset is the snapshot clock's offset, not the wall clock");
} else {
  bad(
    `DELIVGATE.3 the clock line is at ${left}%, expected ${expectedLeft}% of the domain`,
  );
}

// @verify=DELIVGATE.4 the live portfolio is deployment-gated: this offline suite cannot reach the
// network. After the merge and serving deploy, the probe is
//   curl -s -o /dev/null -w '%{http_code}' https://conveyor.nonagentic.ai/design/studio.html
// and the browser check confirms the 17 tranche rows, the Unassigned row and the live project
// total.

// @verify=RECONPAUSE.3 live: after a snapshot publish carrying #2253, tranche 14 reports
// `active: 2` of `total: 2` and the Delivery portfolio shows no reconciliation-mismatch warning
// for it. The offline suite cannot fetch the served snapshot; the live Verify is the msp.json
// read and the browser check.

// @verify=RECONPAUSE.2 the reconciliation warning is about a real mismatch: the engine now counts
// a paused or draft project as in flight, so equal buckets clear it; a genuine difference warns.
const reconPauseIndex = new Map([
  [
    "ra",
    {
      id: "ra",
      tranche: 14,
      state: "in_progress",
      start: Date.parse("2026-12-06T00:00:00Z"),
      end: pinnedClock,
    },
  ],
  [
    "rb",
    {
      id: "rb",
      tranche: 14,
      state: "in_progress",
      start: Date.parse("2026-12-06T00:00:00Z"),
      end: pinnedClock,
    },
  ],
  [
    "rc",
    {
      id: "rc",
      tranche: 15,
      state: "in_progress",
      start: Date.parse("2026-12-06T00:00:00Z"),
      end: pinnedClock,
    },
  ],
  [
    "rd",
    {
      id: "rd",
      tranche: 15,
      state: "in_progress",
      start: Date.parse("2026-12-07T00:00:00Z"),
      end: pinnedClock,
    },
  ],
]);
const reconPauseMsp = {
  tranches: [
    { number: 14, state: "planned", created_at: "2026-12-06T00:00:00Z" },
    { number: 15, state: "planned", created_at: "2026-12-06T00:00:00Z" },
  ],
  tranche_reconciliation: [
    {
      number: 14,
      declared_state: "planned",
      flags: [],
      projects: { total: 2, active: 2, paused: 1, draft: 0, closed: 0, archived: 0 },
      review: null,
    },
    {
      number: 15,
      declared_state: "planned",
      flags: [],
      projects: { total: 1, active: 1, paused: 0, draft: 0, closed: 0, archived: 0 },
      review: null,
    },
  ],
};
const reconPauseRows = D.trancheTimelineRows(
  {},
  reconPauseMsp,
  reconPauseIndex,
  pinnedClock,
);
const agreeing = reconPauseRows.find((row) => row.id === "tranche-14");
const differing = reconPauseRows.find((row) => row.id === "tranche-15");
if (
  agreeing &&
  !agreeing.warnings.some((warning) => warning.startsWith("reconciliation says")) &&
  differing &&
  differing.warnings.some((warning) =>
    /reconciliation says 1 project \(1 active\); 2 live \(2 active\)/.test(warning),
  )
) {
  ok("RECONPAUSE.2 equal in-flight buckets clear the warning; a real difference still warns");
} else {
  bad("RECONPAUSE.2 the reconciliation warning does not track the real mismatch");
}

// @verify=DELIVVIEW.6 the served page is deployment-gated: this offline suite cannot reach the
// network. The post-merge probe is
//   curl -s -o /dev/null -w '%{http_code}' https://conveyor.nonagentic.ai/design/studio.html
// and the three levels are re-checked in the browser once the serving deploy carries the merge.


// #2372: the record's coverage is a pure reader over the producer's measured section; the served
// drift compares the served output index with the published package manifest.
// @verify=RECSTATE.3 the matrix renders every measured family, its dead count and the totals.
// @verify=RECSTATE.4 an absent record is NOT MEASURED, never zero.
// @verify=RECSTATE.5 artefacts join by project key and tranche; unmapped rows are not attributed.
// @verify=RECSTATE.6 the served dead count comes from the index and the manifest; no manifest is NOT MEASURED.
const recordFixture = {
  schema: "design-record/v1",
  generated_at: "2026-12-12T10:34:53Z",
  families: [
    {
      id: "standards",
      label: "Standards artefacts",
      source: "data/standards.json ↔ docs/standards/*.html",
      record: 2281,
      indexed: 2281,
      pages: 2282,
      dead: 0,
      orphans: 1,
      state: "measured",
      reason: null,
    },
    {
      id: "outputs",
      label: "Platform outputs",
      source: "docs/outputs.js ↔ docs/output-*.html",
      record: 2180,
      indexed: 2180,
      pages: 2132,
      dead: 48,
      orphans: 0,
      state: "measured",
      reason: null,
    },
    {
      id: "documents",
      label: "Tracked documents",
      source: "docs/documents.js ↔ docs/**",
      record: null,
      indexed: null,
      pages: null,
      dead: null,
      orphans: null,
      state: "not_measured",
      reason: "docs/documents.js is absent",
    },
  ],
  totals: [
    {
      id: "architecture",
      label: "Architecture artefacts",
      source: "data/architecture.json",
      count: 921,
      state: "measured",
      reason: null,
      route: "#architecture",
    },
    {
      id: "wbs",
      label: "WBS nodes",
      source: "data/msp.json",
      count: null,
      state: "not_measured",
      reason: "msp.json is absent",
      route: "#plan",
    },
  ],
  dead_links: { count: 48, sample: ["docs/output-1.html", "docs/output-2.html"] },
  duplicates: { shared_titles: 287, rows: 1886, content_groups: 0, sample: [] },
};
const recordHtml = D.recordCoverage(recordFixture, {
  state: "measured",
  indexed: 2180,
  listed: 2131,
  unlisted: 49,
  sample: [],
  generated_at: "2026-12-12T08:00:00Z",
});
const recordWanted = [
  "Standards artefacts",
  "2281",
  "2282",
  "Platform outputs",
  "2132",
  "48",
  "record-dead-row",
  "48</strong> indexed row(s) name no published page",
  "Tracked documents",
  "NOT MEASURED",
  "docs/documents.js is absent",
  "Architecture artefacts",
  "921",
  "#architecture",
  "#plan",
  "287</strong> shared title(s)",
  "lists 2131 of 2180 indexed output row(s)",
  "49 row(s) are served outside the bundle index",
];
const recordMissing = recordWanted.filter((needle) => !recordHtml.includes(needle));
if (!recordMissing.length) {
  ok("RECSTATE.3 the record matrix carries every measured family, the dead count and the totals");
} else {
  bad(`RECSTATE.3 the record matrix is missing: ${recordMissing.join(", ")}`);
}
const absentRecordHtml = [D.recordCoverage(null), D.recordCoverage({})];
if (absentRecordHtml.every((html) => html.includes("NOT MEASURED"))) {
  ok("RECSTATE.4 an absent record (or an assessment without one) is NOT MEASURED, never zero");
} else {
  bad("RECSTATE.4 an absent record must be NOT MEASURED");
}

const driftMeasured = D.manifestCoverage(
  ["docs/output-1.html", "docs/output-2.html", "docs/output-3.html"],
  { files: [{ path: "../docs/output-1.html" }], generated_at: "2026-12-11T21:03:38Z" },
);
if (
  driftMeasured.state === "measured" &&
  driftMeasured.unlisted === 2 &&
  driftMeasured.listed === 1 &&
  driftMeasured.indexed === 3
) {
  ok("RECSTATE.6 the manifest coverage counts the indexed rows the bundle does not list");
} else {
  bad(`RECSTATE.6 manifestCoverage is wrong: ${JSON.stringify(driftMeasured)}`);
}
const driftAbsent = D.manifestCoverage(["docs/output-1.html"], null);
if (driftAbsent.state === "not_measured" && /manifest/.test(driftAbsent.reason || "")) {
  ok("RECSTATE.6 a missing manifest is NOT MEASURED with its reason");
} else {
  bad("RECSTATE.6 a missing manifest must be NOT MEASURED");
}
const driftLineHtml = D.recordCoverage(
  {
    schema: "design-record/v1",
    families: [
      {
        id: "outputs",
        label: "Platform outputs",
        source: "docs/outputs.js ↔ docs/output-*.html",
        record: 2180,
        indexed: 2180,
        pages: 2180,
        dead: 0,
        orphans: 0,
        state: "measured",
        reason: null,
      },
    ],
    totals: [],
    dead_links: { count: 0, sample: [] },
    duplicates: {},
  },
  { state: "measured", indexed: 2180, listed: 2131, unlisted: 49, generated_at: "2026-12-11T21:03:38Z" },
);
const driftLine = (driftLineHtml.match(/<div class="record-drift[^"]*">[\s\S]*?<\/div>/) || [""])[0];
if (
  /lists 2131 of 2180/.test(driftLine) &&
  /served outside the bundle index/.test(driftLine) &&
  !/dead|name no page/i.test(driftLine)
) {
  ok("RECSTATE.6 the drift line reports manifest coverage, never a dead-link count");
} else {
  bad("RECSTATE.6 the drift line must report coverage, not dead links");
}

// @verify=BUILDSTATE.1 the band states every measured number with its clocks and source routes.
// @verify=BUILDSTATE.2 an absent assessment is NOT MEASURED with its reason, never zero.
// @verify=BUILDSTATE.4 the manifest is coverage provenance, never a dead-link claim.
// #2388: the studio landing's state band. One measured fixture binds BUILDSTATE.1 (every
// number states its source), BUILDSTATE.2 (an absent assessment is NOT MEASURED) and
// BUILDSTATE.4 (manifest coverage is provenance, never a dead-link claim).
const buildAssessment = {
  schema: "design-pack-assessment/v1",
  generated_at: "2026-12-12T10:34:53Z",
  clocks: {
    snapshot: { generated_at: "2026-12-11T21:03:38Z" },
    control: { measured_at: "2026-12-12T10:30:00Z" },
  },
  tiers: {
    merged: { state: "measured", count: 118, total: 1054, sampled: 120, unproven: 2 },
    verified: {
      state: "not_measured",
      count: 0,
      reason: "delivery.units is empty: the record carries no unit closure rows",
    },
    active: { state: "measured", count: 12 },
    claimed_only: { state: "measured", count: 14 },
    blocked: { state: "measured", count: 6 },
    documented_only: { state: "measured", count: 0 },
  },
  plan: {
    baseline: false,
    planned_rows: 0,
    schedule_baseline_rows: 44,
    dated_baselines: 0,
    kanban: {
      state: "measured",
      effort: {
        state: "measured",
        nodes: 111,
        sized: 111,
        unsized: 0,
        points: 430,
        open_points: 120,
      },
      sequence: {
        state: "measured",
        edges: 176,
        cycle: false,
        chain_length: 2,
        chain: ["S02", "S01", "S00"],
        projects: 14,
      },
      parallel: { state: "measured", cycle: false, width: 4, depth: 8, projects: 14 },
      note: "kanban: work is done when it is done — effort, sequencing and parallel width are the plan; dates are not required",
    },
  },
  flags: [
    {
      id: "over_cap",
      label: "WIP over cap",
      value: "33 lanes vs cap 24",
      tone: "bad",
      source: "control.wip",
    },
    {
      id: "merge_latency",
      label: "Merge latency (median)",
      value: "6734 s (n=30)",
      tone: "info",
      source: "control.merge_latency",
    },
  ],
  record: {
    families: [
      {
        id: "standards",
        label: "Standards artefacts",
        source: "data/standards.json ↔ docs/standards/*.html",
        record: 2281,
        indexed: 2281,
        pages: 2282,
        dead: 0,
        orphans: 1,
        state: "measured",
        reason: null,
      },
      {
        id: "outputs",
        label: "Platform outputs",
        source: "docs/outputs.js ↔ docs/output-*.html",
        record: 2180,
        indexed: 2180,
        pages: 2180,
        dead: 0,
        orphans: 0,
        state: "measured",
        reason: null,
      },
      {
        id: "documents",
        label: "Tracked documents",
        source: "docs/documents.js ↔ docs/**",
        record: 1367,
        indexed: 1367,
        pages: 1367,
        dead: 0,
        orphans: 0,
        state: "measured",
        reason: null,
      },
    ],
    totals: [
      {
        id: "architecture",
        label: "Architecture artefacts",
        count: 922,
        state: "measured",
        route: "#architecture",
      },
      {
        id: "wbs",
        label: "WBS nodes",
        count: null,
        state: "not_measured",
        reason: "msp.json is absent",
        route: "#plan",
      },
    ],
    dead_links: { count: 0, sample: [] },
    duplicates: { shared_titles: 287, rows: 2180, content_groups: 0 },
  },
};
const buildBand = D.stateOfBuild(buildAssessment, {
  state: "measured",
  indexed: 2180,
  listed: 2131,
  unlisted: 49,
  generated_at: "2026-12-11T21:03:38Z",
});
const buildWanted = [
  "The state of the build",
  "1,054 closed unit issues",
  "118 of 120 sampled link a merged PR",
  "2 unproven",
  "NOT MEASURED",
  "delivery.units is empty",
  "33 lanes vs cap 24",
  "Plan model (kanban): 111 of 111 WBS nodes sized (430 pts)",
  "longest dependency chain 2 · widest parallel layer 4; dates not used",
  "111 sized",
  "430 points · longest chain 2 · widest layer 4 · dates not used",
  "2,281 in record",
  "2,282 page(s)",
  "1 orphan page(s)",
  "922",
  "#architecture",
  "lists 2,131 of 2,180",
  "All 2,281 artefacts",
  "assessment 2026-12-12T10:34:53Z",
  "pack 2026-12-11T21:03:38Z",
  "control 2026-12-12T10:30:00Z",
];
const buildMissing = buildWanted.filter((needle) => !buildBand.includes(needle));
if (!buildMissing.length) {
  ok("BUILDSTATE.1 the band states every measured number with its clocks and source routes");
} else {
  bad(`BUILDSTATE.1 the band is missing: ${buildMissing.join(", ")}`);
}
if (
  buildBand.includes('class="build-tile" data-build="plan"') &&
  !/no bar below is a plan|No schedule baseline|dates are required/.test(buildBand)
) {
  ok("KANBAN.3 the plan tile is never bad and no copy in the band requires dates");
} else {
  bad("KANBAN.3 the plan tile is bad or a copy in the band requires dates");
}
const buildAbsent = D.stateOfBuild(null, null);
if (
  /NOT MEASURED/.test(buildAbsent) &&
  /published assessment is not loaded/.test(buildAbsent) &&
  !/1,054|2,281|2180/.test(buildAbsent)
) {
  ok("BUILDSTATE.2 an absent assessment is NOT MEASURED with its reason and no number");
} else {
  bad("BUILDSTATE.2 an absent assessment must be NOT MEASURED with its reason");
}
if (
  /lists 2,131 of 2,180/.test(buildBand) &&
  !/name no page/.test(buildBand) &&
  !/dead link/i.test(buildBand)
) {
  ok("BUILDSTATE.4 the manifest is coverage provenance, never a dead-link claim");
} else {
  bad("BUILDSTATE.4 the band must report coverage, not dead links");
}

const standardsFixture = {
  artefacts: [
    { status: "evidenced", subject: { project_key: "p-4a" } },
    { status: "evidenced", subject: { project_key: "p-4a" } },
    { status: "evidenced", subject: { project_key: "p-4b" } },
    { status: "partial", subject: { project_key: "p-4b" } },
    { status: "absent", subject: { project_key: "p-4a" } },
    { status: "evidenced", subject: {} },
  ],
};
const joinProjects = [
  { key: "p-4a", meta: { tranche: 4 } },
  { key: "p-4b", meta: { tranche: 4 } },
  { key: "p-5", meta: { tranche: 5 } },
];
const join = D.artefactJoin(standardsFixture, joinProjects);
const joined = (join.byTranche || {})[4] || {};
if (
  join.state === "measured" &&
  joined.evidenced === 3 &&
  joined.partial === 1 &&
  joined.absent === 1 &&
  join.unattributed === 1 &&
  join.total === 6
) {
  ok("RECSTATE.5 artefacts join by project key and tranche, and the unmapped row is not attributed");
} else {
  bad(`RECSTATE.5 artefactJoin is wrong: ${JSON.stringify(join)}`);
}
const joinIndex = new Map([
  ["p-4a", { key: "p-4a", tranche: 4, state: "completed", start: pinnedClock - 86400000, end: pinnedClock - 3600000 }],
  ["p-4b", { key: "p-4b", tranche: 4, state: "completed", start: pinnedClock - 86400000, end: pinnedClock - 3600000 }],
  ["p-5", { key: "p-5", tranche: 5, state: "completed", start: pinnedClock - 86400000, end: pinnedClock - 3600000 }],
]);
const joinMsp = {
  tranches: [
    { number: 4, state: "closed", authorised_at: "2026-12-01T00:00:00Z" },
    { number: 5, state: "closed", authorised_at: "2026-12-01T00:00:00Z" },
  ],
  tranche_reconciliation: [],
};
const joinRows = D.trancheTimelineRows(
  { projects: joinProjects },
  joinMsp,
  joinIndex,
  pinnedClock,
  standardsFixture,
);
const tranche4Row = joinRows.find((row) => row.id === "tranche-4");
const tranche5Row = joinRows.find((row) => row.id === "tranche-5");
if (
  tranche4Row &&
  tranche4Row.sub.includes("3 evidenced") &&
  tranche4Row.sub.includes("1 partial") &&
  tranche4Row.sub.includes("1 absent") &&
  tranche5Row &&
  tranche5Row.sub.includes("0 evidenced")
) {
  ok("RECSTATE.5 a tranche row states its artefact counts and a clean tranche shows measured zeros");
} else {
  bad("RECSTATE.5 a tranche row does not state its artefact counts");
}
const noRecordRows = D.trancheTimelineRows(
  { projects: joinProjects },
  joinMsp,
  joinIndex,
  pinnedClock,
  null,
);
if (noRecordRows.every((row) => row.sub.includes("artefacts NOT MEASURED"))) {
  ok("RECSTATE.5 an unreadable standards record renders NOT MEASURED for the column");
} else {
  bad("RECSTATE.5 an unreadable standards record must render NOT MEASURED");
}
if (failures.length) {
  console.log(`\ncheck-delivery: FAILED (${failures.length})`);
  process.exit(1);
}
console.log("\ncheck-delivery: OK");
