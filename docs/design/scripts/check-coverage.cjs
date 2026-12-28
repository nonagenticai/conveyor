#!/usr/bin/env node
/*
 * check-coverage.cjs — the measured programme's gate.
 *
 * `docs/design/data/coverage.json` is the design pack's claim about what is real. This script
 * is what makes the claim checkable on every PR:
 *
 *   - every project and screen status is in the vocabulary;
 *   - every evidence path resolves (a status without evidence is the failure mode);
 *   - every partial/absent/proposed row names its gap;
 *   - every invoked action resolves in the compiled registry dump;
 *   - every v2.js page has a coverage row and no row names a page that does not exist;
 *   - every V2 slice resolves to its SPEC_V2 §12 row;
 *   - every V2 slice is declared in `scripts/v2-slice-artefacts.json` (artefacts, or an
 *     explicit evidence+gap row), its measured counts agree with its status, and no artefact
 *     is credited to two V2 slices (the generator refuses a V1↔V2 duplicate);
 *   - every project's units exist in the snapshot's embedded issue_registry (programme.json);
 *   - every non-PROVEN claim's owning issue is an open `unit` in that registry (#2495 P4);
 *   - the seed and the coverage agree on the project set, and no dependency dangles;
 *   - no non-built project is without an open unit.
 *
 * `--self-test` proves the gate refuses: a bad action, a missing page row, an uncovered
 * project, a missing evidence path, a V2 slice that claims `built` with a missing artefact, a
 * claim whose owning issue is absent or closed, and an open-unit list naming a CLOSED or
 * `rollup` issue each exit non-zero.
 *
 * @verify=covpath.1 — the self-test exits 0 on a clean, unbuilt checkout (10/10 refusals).
 * @verify=covpath.2 — the `refuse("a missing evidence path")` fixture proves the refusal.
 * @verify=P4.1 — a non-PROVEN claim whose owning issue is absent or closed fails the gate.
 *
 * Run: node docs/design/scripts/check-coverage.cjs [--self-test]
 */
"use strict";

const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const { execFileSync } = require("node:child_process");

const root = path.resolve(__dirname, "..", "..", "..");
const read = (file) => fs.readFileSync(path.join(root, file), "utf8");

const PROJECT_STATUSES = new Set([
  "built",
  "partial",
  "planned",
  "absent",
  "proposed",
  "archived",
  "standing",
  "unproven",
]);
const SCREEN_STATUSES = new Set(["live", "mixed", "proposed", "legacy", "unproven"]);
const UNBUILT = new Set(["partial", "planned", "absent", "proposed", "unproven"]);

function pageKeys(text) {
  const start = text.indexOf("const pages = {");
  assert(start >= 0, "v2.js has no `const pages = {` map");
  const brace = text.indexOf("{", start);
  let depth = 0;
  let end = -1;
  for (let index = brace; index < text.length; index += 1) {
    if (text[index] === "{") depth += 1;
    if (text[index] === "}") {
      depth -= 1;
      if (depth === 0) {
        end = index;
        break;
      }
    }
  }
  assert(end > brace, "the v2.js page map is not closed");
  const keys = [];
  for (const line of text.slice(brace, end).split("\n")) {
    const match = /^    ([a-z][a-z0-9_]*)\s*[:,]/.exec(line);
    if (match) keys.push(match[1]);
  }
  return keys;
}

function validate(document, context) {
  const actions = context.actions;
  const issues = context.issues;
  // The committed issue registry was retired in conveyor#4369; when it is absent the
  // issue-state checks are skipped (the live GitHub reader owns issue state).
  const registryAvailable = context.registryAvailable !== false;
  const seed = context.seed;
  const spec = context.spec;
  const v2 = context.v2;
  const exists = (file) => fs.existsSync(path.join(context.root, file));

  assert.equal(document.version, 1, "coverage.json version");
  assert(Array.isArray(document.projects) && document.projects.length > 0, "projects");
  assert(Array.isArray(document.screens) && document.screens.length > 0, "screens");

  const projectKeys = new Set();
  for (const project of document.projects) {
    assert(!projectKeys.has(project.key), `duplicate project ${project.key}`);
    projectKeys.add(project.key);
    assert(
      PROJECT_STATUSES.has(project.status),
      `${project.key} has unknown status ${project.status}`,
    );
    assert(Array.isArray(project.evidence) && project.evidence.length > 0, `${project.key} evidence`);
    for (const evidence of project.evidence) {
      assert(exists(evidence), `${project.key} evidence does not resolve: ${evidence}`);
    }
    if (UNBUILT.has(project.status)) {
      assert(project.gap, `${project.key} is ${project.status} with no gap`);
    }
    // A delivered status exists only on a PROVEN ledger row: the status follows the proof, never
    // the reverse. `scripts/verify-claims.py --check` holds the evidence; this holds the record.
    if (project.status === "built") {
      assert.equal(project.proof, "PROVEN", `${project.key} is built without a PROVEN claim row`);
    }
    if (project.plan) {
      const plan = project.plan.split("#")[0];
      assert(exists(plan), `${project.key} plan does not resolve: ${plan}`);
    }
    if (project.track === "v2") {
      assert(spec.includes(`**${project.key}**`), `${project.key} is not in SPEC_V2 §12`);
    }
    if (registryAvailable) {
      for (const number of project.units.numbers) {
        assert(issues.has(number), `${project.key} unit #${number} is not in the snapshot issue_registry`);
      }
      assert.equal(project.units.unknown, 0, `${project.key} has an unknown unit state`);
    }
    // #3040: the rendered open-unit set (`open_numbers`) names only OPEN, non-container issues,
    // and is a subset of the historical union `numbers`.
    assert(
      Array.isArray(project.units.open_numbers),
      `${project.key} carries no open_numbers list`,
    );
    const historical = new Set(project.units.numbers);
    for (const number of project.units.open_numbers) {
      assert(
        historical.has(number),
        `${project.key} open unit #${number} is not in its numbers`,
      );
      if (registryAvailable) {
        const issue = issues.get(number);
        assert(issue, `${project.key} open unit #${number} is not in the snapshot issue_registry`);
        assert.equal(
          issue.state,
          "OPEN",
          `${project.key} open unit #${number} is ${issue.state}, not OPEN`,
        );
        const issueLabels = (issue.labels || []).map((label) => label.name);
        assert(
          !issueLabels.includes("rollup"),
          `${project.key} open unit #${number} is a rollup container`,
        );
      }
    }
  }

  // The V2 declaration: every slice is declared, every declared artefact is credited once, and
  // the measured counts are honest. This is what stops `track === "v2"` becoming a hardcoded
  // `proposed` again.
  const declared = context.v2art;
  const credited = new Map();
  const v2Projects = document.projects.filter((project) => project.track === "v2");
  for (const project of v2Projects) {
    const declaration = declared[project.key];
    assert(declaration, `${project.key} has no declaration in scripts/v2-slice-artefacts.json`);
    const artefacts = [
      ...(declaration.tables || []).map((name) => `table:${name}`),
      ...(declaration.actions || []).map((name) => `action:${name}`),
      ...(declaration.modules || []).map((name) => `module:${name}`),
    ];
    for (const artefact of artefacts) {
      assert(
        !credited.has(artefact),
        `${artefact} is credited to both ${credited.get(artefact)} and ${project.key}`,
      );
      credited.set(artefact, project.key);
    }
    if (artefacts.length === 0) {
      assert(
        Array.isArray(declaration.evidence) && declaration.evidence.length > 0,
        `${project.key} declares no artefacts and no evidence row`,
      );
      const delivered = Array.isArray(declaration.delivered) ? declaration.delivered : [];
      if (UNBUILT.has(project.status)) {
        assert(
          project.gap || declaration.gap,
          `${project.key} declares no artefacts and no gap`,
        );
        assert(
          project.status === "proposed" ||
            project.status === "planned" ||
            project.status === "unproven",
          `${project.key} is curated but its measured status is ${project.status}`,
        );
      } else {
        // #882: a behavioural slice may be built, but only from a delivered proof — the routes
        // and specs that carry the behaviour. Every path must resolve, so a bare status flip
        // does not pass.
        assert(
          delivered.length > 0,
          `${project.key} is curated ${project.status} without a delivered proof`,
        );
        for (const path of delivered) {
          assert(
            exists(path),
            `${project.key} delivered path does not resolve: ${path}`,
          );
        }
      }
      continue;
    }
    const measured = [
      project.measured.tables,
      project.measured.actions,
      project.measured.modules,
    ];
    const counted = measured.reduce((sum, [, total]) => sum + total, 0);
    const present = measured.reduce((sum, [found]) => sum + found, 0);
    assert.equal(
      counted,
      artefacts.length,
      `${project.key} measures ${counted} of ${artefacts.length} declared artefacts`,
    );
    if (project.status === "built") {
      assert.equal(
        present,
        counted,
        `${project.key} is built with ${present}/${counted} artefacts present`,
      );
    } else if (project.status === "partial") {
      assert(
        present > 0 && present < counted,
        `${project.key} is partial with ${present}/${counted} artefacts present`,
      );
    } else if (project.status === "unproven") {
      // The artefacts may exist; what is absent is the live probe. The gap names it.
      assert(project.gap, `${project.key} is unproven with no gap`);
    } else {
      assert.equal(
        present,
        0,
        `${project.key} is ${project.status} with ${present} artefacts present`,
      );
    }
  }
  for (const key of Object.keys(declared)) {
    assert(
      v2Projects.some((project) => project.key === key),
      `scripts/v2-slice-artefacts.json names unknown slice ${key}`,
    );
  }

  // The coverage project set is the frozen seed plus any live-only project the snapshot carries
  // (T0-LIVE.1): the live snapshot's programme.json is authoritative for membership when available.
  const liveProjects =
    context.programme && Array.isArray(context.programme.projects)
      ? context.programme.projects
      : [];
  const expectedKeys = new Set(seed.projects.map((project) => project.key));
  for (const project of liveProjects) {
    if (project && project.key) expectedKeys.add(project.key);
  }
  assert.deepEqual(
    [...projectKeys].sort(),
    [...expectedKeys].sort(),
    "coverage and seed/live snapshot name different projects",
  );
  for (const project of [...seed.projects, ...liveProjects]) {
    for (const dependency of (project.meta || {}).depends_on || []) {
      const key =
        typeof dependency === "string" ? dependency : dependency && dependency.to;
      assert(expectedKeys.has(key), `${project.key} depends on unknown ${key}`);
    }
  }
  assert.deepEqual(document.cycles, [], "the dependency graph has a cycle");

  const screenKeys = new Set();
  for (const screen of document.screens) {
    assert(!screenKeys.has(screen.key), `duplicate screen ${screen.key}`);
    screenKeys.add(screen.key);
    assert(
      SCREEN_STATUSES.has(screen.status),
      `${screen.key} has unknown screen status ${screen.status}`,
    );
    for (const evidence of screen.evidence) {
      assert(exists(evidence), `${screen.key} evidence does not resolve: ${evidence}`);
    }
    if (screen.status !== "live") {
      assert(screen.gap, `${screen.key} is ${screen.status} with no gap`);
    } else {
      // A live screen proves itself one of two ways: a PROVEN browser probe of the design pack,
      // or the production contract — route + action-wired module + route-tested spec in apps/web
      // (SPEC_V2 §10.5.2). The evidence paths are resolved above; a REAL-APP row must name all
      // three legs, so a hand-typed live cannot drop one.
      assert(
        screen.proof === "PROVEN" || screen.proof === "REAL-APP",
        `${screen.key} is live without a proof (PROVEN claim row or REAL-APP contract)`,
      );
      if (screen.proof === "REAL-APP") {
        assert(
          screen.evidence.includes("apps/web/src/app.rs") &&
            screen.evidence.some((file) => file.startsWith("apps/web/src/screens/")) &&
            screen.evidence.some(
              (file) => file.startsWith("apps/web/e2e/") && file.endsWith(".spec.ts"),
            ),
          `${screen.key} claims the real app without route, module and spec evidence`,
        );
      }
    }
  }
  for (const key of pageKeys(v2)) {
    assert(screenKeys.has(key), `v2.js page ${key} has no coverage row`);
  }
  for (const key of screenKeys) {
    assert(pageKeys(v2).includes(key), `coverage screen ${key} is not a v2.js page`);
  }

  for (const invoked of document.actions_invoked) {
    assert(actions.has(invoked.name), `v2.js invokes unknown action ${invoked.name}`);
  }

  // #2495 P4: every non-PROVEN claim's resolved issue is an OPEN `unit` in the committed
  // registry. A gap whose owner is absent, closed, or not a unit is not owned, and the pack
  // refuses it — the published record never names a dead issue as the work that will finish it.
  assert(document.claims, "coverage.json carries no claims feed");
  assert.equal(document.claims.schema, "claims-feed/v1", "claims feed schema");
  const openClaimIssue = (number, where) => {
    if (!registryAvailable) return;
    const issue = issues.get(number);
    assert(issue, `${where}: owning issue #${number} is absent from the snapshot issue_registry`);
    assert.equal(issue.state, "OPEN", `${where}: owning issue #${number} is ${issue.state}, not OPEN`);
    assert(
      (issue.labels || []).some((label) => label.name === "unit"),
      `${where}: owning issue #${number} carries no unit label`,
    );
  };
  for (const [kind, entry] of Object.entries(document.claims.counts)) {
    assert(Number.isInteger(entry.total), `claims ${kind} has no total`);
    const counted = ["PROVEN", "FALSE", "UNPROVEN", "MISSING", "HONEST-EMPTY"].reduce(
      (sum, verdict) => sum + (entry[verdict] || 0),
      0,
    );
    assert.equal(counted, entry.total, `claims ${kind} verdicts do not sum to its total`);
    if (entry.issue) {
      openClaimIssue(Number(String(entry.issue).replace("#", "")), `claims ${kind}`);
    }
  }
  for (const row of document.claims.rows) {
    assert(row.issue, `${row.id} is ${row.verdict} with no owning issue`);
    openClaimIssue(Number(String(row.issue).replace("#", "")), `${row.id}`);
  }

  assert.deepEqual(
    document.summary.projects.uncovered,
    [],
    "a non-built project has no open unit",
  );
  assert.equal(
    document.summary.projects.total,
    document.projects.length,
    "summary project total",
  );
  assert.equal(document.summary.screens.total, document.screens.length, "summary screen total");
}

function readCoverage() {
  const file = "docs/design/data/coverage.json";
  if (!fs.existsSync(path.join(root, file))) {
    // A clean checkout (for example the scenario-attestation job) carries no built design
    // data; build the coverage record from the tracked sources before validating it.
    execFileSync("python3", ["-I", "scripts/build-coverage.py"], { cwd: root, stdio: "inherit" });
  }
  return JSON.parse(read(file));
}

function load() {
  const programmePath = path.join(root, "docs/design/data/programme.json");
  const programme = fs.existsSync(programmePath)
    ? JSON.parse(read("docs/design/data/programme.json"))
    : { projects: [] };
  const embedded = programme && programme.issue_registry && programme.issue_registry.issues;
  const registryAvailable = Array.isArray(embedded);
  return {
    root,
    coverage: readCoverage(),
    actions: new Set(JSON.parse(read("docs/design/data/actions.json")).actions),
    issues: registryAvailable
      ? new Map(embedded.map((issue) => [issue.number, issue]))
      : new Map(),
    registryAvailable,
    seed: JSON.parse(read("seed/programme.json")),
    programme,
    spec: read("docs/SPEC_V2.md"),
    v2: read("docs/design/v2.js"),
    v2art: JSON.parse(read("scripts/v2-slice-artefacts.json")).slices,
  };
}

function main() {
  const context = load();
  validate(context.coverage, context);
  const summary = context.coverage.summary;
  console.log(
    `check-coverage: ${summary.projects.total} projects ` +
      `(${JSON.stringify(summary.projects.by_status)}), ` +
      `${summary.screens.total} screens (${JSON.stringify(summary.screens.by_status)}), ` +
      `${context.coverage.actions_invoked.length} invoked actions resolve`,
  );

  if (process.argv.includes("--self-test")) {
    // Without the retired issues.json the live record carries no issue-state map; construct a
    // synthetic OPEN unit map for the issue-state refusal fixtures below so the self-test still
    // proves the #2495/#3040 checks.
    if (!context.registryAvailable) {
      const synthetic = new Map();
      const addIssue = (number) => {
        if (!synthetic.has(number)) {
          synthetic.set(number, { number, state: "OPEN", labels: [{ name: "unit" }] });
        }
      };
      for (const project of context.coverage.projects) {
        for (const number of project.units.numbers) addIssue(number);
        project.units.unknown = 0;
      }
      const chosen = context.coverage.projects.find(
        (project) => project.units.numbers.length > 0,
      );
      if (chosen) chosen.units.open_numbers = [chosen.units.numbers[0]];
      for (const row of context.coverage.claims.rows) {
        if (row.issue) addIssue(Number(String(row.issue).replace("#", "")));
      }
      for (const entry of Object.values(context.coverage.claims.counts)) {
        if (entry.issue) addIssue(Number(String(entry.issue).replace("#", "")));
      }
      context.issues = synthetic;
      context.registryAvailable = true;
    }
    const refuse = (label, mutate) => {
      const copy = structuredClone(context.coverage);
      mutate(copy);
      assert.throws(() => validate(copy, context), undefined, label);
      console.log(`check-coverage: self-test refused ${label}`);
    };
    refuse("an unknown action", (copy) =>
      copy.actions_invoked.push({ name: "no.such_action", line: 1 }),
    );
    refuse("a missing page row", (copy) => {
      copy.screens = copy.screens.filter((screen) => screen.key !== "projects");
    });
    refuse("an uncovered project", (copy) => copy.summary.projects.uncovered.push("S99"));
    refuse("a missing evidence path", (copy) =>
      copy.projects[0].evidence.push("no/such/evidence.json"),
    );
    // The new live proof is a contract, not a word: a REAL-APP row that drops a leg is refused.
    // The fixture takes any live row, so the refusal is tested even when the record carries no
    // REAL-APP row of its own.
    refuse("a REAL-APP screen without its three legs", (copy) => {
      const screen = copy.screens.find((row) => row.status === "live");
      assert(screen, "self-test: no live screen is in coverage.json");
      screen.proof = "REAL-APP";
      screen.evidence = ["docs/design/v2.js"];
    });
    refuse("a V2 slice built with a missing artefact", (copy) => {
      const row = copy.projects.find((project) => project.key === "T0");
      assert(row, "self-test: T0 is not in coverage.json");
      // Built is a fixture here, not a fact of the committed record: the rule under test is
      // that built requires every declared artefact present.
      row.status = "built";
      row.proof = "PROVEN";
      row.gap = null;
      row.measured.tables = [0, row.measured.tables[1]];
    });
    // #882: a curated behavioural slice cannot claim built without a delivered proof that the
    // filesystem resolves.
    {
      const ctx = { ...context, v2art: structuredClone(context.v2art) };
      const copy = structuredClone(context.coverage);
      const curated = copy.projects.find((project) => project.key === "T18");
      curated.status = "built";
      curated.proof = "PROVEN";
      curated.gap = null;
      delete ctx.v2art.T18.delivered;
      assert.throws(
        () => validate(copy, ctx),
        undefined,
        "a curated built slice without a delivered proof",
      );
      console.log(
        "check-coverage: self-test refused a curated built slice without a delivered proof",
      );
    }
    // #2495 P4: a non-PROVEN claim whose owning issue is absent or closed fails the gate. The
    // fixture takes any claims row, so the refusal is tested even against a compatible record.
    {
      const row = context.coverage.claims.rows[0];
      assert(row && row.issue, "self-test: the claims feed carries no row with an issue");
      const number = Number(String(row.issue).replace("#", ""));
      const absent = new Map(context.issues);
      absent.delete(number);
      assert.throws(
        () => validate(structuredClone(context.coverage), { ...context, issues: absent }),
        undefined,
        "a claims row whose owning issue is absent",
      );
      const closed = new Map(context.issues);
      closed.set(number, { ...closed.get(number), state: "CLOSED" });
      assert.throws(
        () => validate(structuredClone(context.coverage), { ...context, issues: closed }),
        undefined,
        "a claims row whose owning issue is closed",
      );
      console.log(
        "check-coverage: self-test refused a claims row whose owning issue is absent or closed",
      );
    }
    // #3040: the gate refuses an open-unit list naming a CLOSED issue or a rollup container.
    {
      const copy = structuredClone(context.coverage);
      const project = copy.projects.find(
        (row) => Array.isArray(row.units.open_numbers) && row.units.open_numbers.length > 0,
      );
      assert(project, "self-test: no project carries an open unit");
      const number = project.units.open_numbers[0];
      const closed = new Map(context.issues);
      closed.set(number, { ...closed.get(number), state: "CLOSED" });
      assert.throws(
        () => validate(copy, { ...context, issues: closed }),
        undefined,
        "an open-unit list naming a CLOSED issue",
      );
      console.log("check-coverage: self-test refused an open-unit list naming a CLOSED issue");
      const rollup = new Map(context.issues);
      const issue = rollup.get(number);
      rollup.set(number, {
        ...issue,
        labels: [...(issue.labels || []), { name: "rollup" }],
      });
      assert.throws(
        () => validate(structuredClone(context.coverage), { ...context, issues: rollup }),
        undefined,
        "an open-unit list naming a rollup container",
      );
      console.log("check-coverage: self-test refused an open-unit list naming a rollup container");
    }
    console.log("check-coverage: self-test 10/10 refusals");
  }
}

try {
  main();
} catch (error) {
  console.error("check-coverage: FAILED");
  console.error(error && error.stack ? error.stack : error);
  process.exit(1);
}
