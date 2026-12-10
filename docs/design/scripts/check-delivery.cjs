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
      label: "Schedule baseline",
      value: "0 planned rows; 44 schedule baselines carry 0 dated",
      tone: "bad",
      source: "snapshot.programme",
    },
  ],
  plan: {
    baseline: false,
    planned_rows: 0,
    schedule_baseline_rows: 44,
    dated_baselines: 0,
    note: "No project or tranche planned start/end exists in the pack",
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
  "No schedule baseline",
  "0 planned row(s)",
  "44 schedule baseline(s)",
  "WIP over cap",
  "pull/2035",
  "https://github.com/nonagenticai/conveyor/issues/2028",
];
const assessmentMissing = assessmentWanted.filter((needle) => !assessmentHtml.includes(needle));
if (!assessmentMissing.length) {
  ok("the assessment panel names the tiers, the flags, the plan gap and the sampled evidence");
} else {
  bad(`the assessment panel is missing: ${assessmentMissing.join(", ")}`);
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

if (failures.length) {
  console.log(`\ncheck-delivery: FAILED (${failures.length})`);
  process.exit(1);
}
console.log("\ncheck-delivery: OK");
