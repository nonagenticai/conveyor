#!/usr/bin/env node
/*
 * check-outputs.cjs — the published-output index and the pages it names agree.
 *
 * `docs/design/docs/outputs.js` is written by a console publish (`conveyor snapshot
 * --outputs-dir docs/design/docs`); on a checkout that has never published it is a placeholder
 * with no assignment, and no `output-*.html` pages exist. This check holds the pair:
 *
 *   - a placeholder index with committed pages is a regression (measured 2026-11-20: the T16
 *     merge deleted all 165 pages and restored the placeholder, and the design-pack job's
 *     conformance audit found it only indirectly);
 *   - every entry's `path` must resolve to a file under `docs/design/docs/`;
 *   - every committed `output-*.html` must be named by an entry.
 *
 * It holds the P2 provenance contract: every index entry carries a recorded `provenance.gate`
 * and `provenance.commit` (never empty, `unrecorded`, or an `unknown` commit). With
 * `--require-provenance` it also holds every page's `data-provenance-*` attributes to the same
 * two values and requires them to agree with the index. `--allow-unrecorded-commit` tolerates a
 * missing commit for the legacy data-only snapshot (`design-pack --precheck`), which is
 * backfilled from the snapshot manifest by `scripts/normalize-outputs-provenance.py` during the
 * full pack build.
 *
 * It also holds the Build Control page's pure classification (#1568): `control.js` is loaded
 * with no DOM, and the fixtures prove a cancelled check run is not a failure, the latest run per
 * check name wins, and a snapshot older than its threshold is stale. The browser-level render
 * of the same fixtures is `check-v2.cjs`.
 *
 * Run: node docs/design/scripts/check-outputs.cjs [--require-provenance]
 *          [--allow-unrecorded-commit] [--pack <dir>]
 *      node docs/design/scripts/check-outputs.cjs --self-test
 */
"use strict";

const fs = require("node:fs");
const path = require("node:path");
const vm = require("node:vm");

const root = path.resolve(__dirname, "..");

function docsDirOf(base = root) {
  return path.join(base, "docs");
}

/**
 * Parse `window.CONVEYOR_OUTPUTS = {…};`, or null when the file is the placeholder.
 *
 * `//` comments are stripped first: the placeholder's comment names the assignment it describes,
 * and matching that text first made the placeholder itself unparsable — main's design-pack was red
 * from 8d39d7a3 until the committed index was restored. The last assignment wins, and its body runs
 * to the LAST `;` because the JSON may contain `;` inside a string (the published index does).
 */
function parseIndex(text) {
  const code = text.replace(/^\s*\/\/.*$/gm, "");
  const marker = "window.CONVEYOR_OUTPUTS";
  const at = code.lastIndexOf(marker);
  if (at === -1) return null;
  const equals = code.indexOf("=", at);
  if (equals === -1) return null;
  let body = code.slice(equals + 1);
  const end = body.lastIndexOf(";");
  if (end !== -1) body = body.slice(0, end);
  return JSON.parse(body.trim());
}

const PROVENANCE_FIELDS = ["gate", "commit"];

/** One `data-provenance-<field>` attribute value from a rendered output page, or null. */
function pageProvenance(html, field) {
  const match = html.match(new RegExp(`data-provenance-${field}="([^"]*)"`));
  return match ? match[1].trim() : null;
}

/** Whether a non-empty provenance value still names nothing recorded. */
function unrecordedValue(value, field) {
  return value === "unrecorded" || (field === "commit" && value === "unknown");
}

/** The strict provenance failures for one output entry and its rendered page. */
function provenanceFailures(entry, pageText, options = {}) {
  const failures = [];
  const label = entry.id || entry.path || "an outputs entry";
  const hasProvenance = entry.provenance && typeof entry.provenance === "object";
  if (!hasProvenance) failures.push(`output ${label} carries no provenance`);
  const provenance = hasProvenance ? entry.provenance : {};
  const fields = options.allowUnrecordedCommit
    ? PROVENANCE_FIELDS.filter((field) => field !== "commit")
    : PROVENANCE_FIELDS;
  for (const field of fields) {
    const value = typeof provenance[field] === "string" ? provenance[field].trim() : "";
    if (!value || unrecordedValue(value, field)) {
      failures.push(
        `output ${label} has no recorded provenance.${field}: no recorded ${field}`,
      );
    }
  }
  if (pageText !== null && pageText !== undefined) {
    for (const field of fields) {
      const attr = pageProvenance(pageText, field);
      if (!attr || unrecordedValue(attr, field)) {
        failures.push(`output ${label} page has no recorded provenance ${field}`);
      } else if (
        typeof provenance[field] === "string" &&
        provenance[field].trim() &&
        attr !== provenance[field].trim()
      ) {
        failures.push(`output ${label} page provenance ${field} disagrees with the index`);
      }
    }
  }
  return failures;
}

/** The failures for one index/pages pair. Pure, so the self-test can drive it. */
function evaluate(indexText, pageNames, options = {}) {
  const failures = [];
  const base = options.root || root;
  const exists = options.exists || ((file) => fs.existsSync(file));
  const readPage =
    options.readPage ||
    ((file) => (fs.existsSync(file) ? fs.readFileSync(file, "utf8") : null));
  let index;
  try {
    index = parseIndex(indexText);
  } catch (error) {
    return [`outputs.js does not parse: ${error.message}`];
  }
  if (index === null) {
    if (pageNames.length > 0) {
      failures.push(
        `outputs.js has no CONVEYOR_OUTPUTS assignment while ${pageNames.length} published page(s) are committed`,
      );
    }
    return failures;
  }
  const outputs = Array.isArray(index.outputs) ? index.outputs : [];
  if (!Array.isArray(index.outputs)) failures.push("outputs.js has no outputs array");
  const named = new Set();
  for (const entry of outputs) {
    if (typeof entry.path !== "string" || !entry.path) {
      failures.push("an outputs entry has no path");
      continue;
    }
    // `<id>.path` is relative to the pack root (e.g. `docs/output-<id>.html` under
    // docs/design), not to the docs dir.
    const resolved = path.join(base, entry.path);
    named.add(path.basename(resolved));
    if (!exists(resolved)) {
      failures.push(`an outputs entry names a missing page: ${entry.path}`);
      continue;
    }
    const pageText = options.requireProvenance ? readPage(resolved) : null;
    failures.push(...provenanceFailures(entry, pageText, options));
  }
  for (const name of pageNames) {
    if (!named.has(name)) failures.push(`a committed page has no outputs entry: ${name}`);
  }
  return failures;
}

function committedPages(base = root) {
  const docsDir = docsDirOf(base);
  if (!fs.existsSync(docsDir)) return [];
  return fs
    .readdirSync(docsDir)
    .filter((name) => /^output-.*\.html$/.test(name))
    .sort();
}

/**
 * Load `window.ControlPack` with no DOM. The module's classification, summary and freshness
 * functions are pure; `page()` (the only DOM consumer) is never called here.
 */
function loadControl() {
  const file = path.join(root, "control.js");
  const sandbox = { window: {} };
  vm.runInNewContext(fs.readFileSync(file, "utf8"), sandbox, { filename: file });
  return sandbox.window.ControlPack || null;
}

/** The #1568 fixtures: a cancelled run beside a green run, and a snapshot past its threshold. */
function controlCases() {
  const cases = [];
  let control = null;
  try {
    control = loadControl();
  } catch (error) {
    cases.push([`the control page module loads (${error.message}): refused`, false]);
  }
  if (!control) {
    cases.push(["the control page module loads", false]);
    return cases;
  }
  cases.push([
    "control: a cancelled run is classified cancelled, not failure: accepted",
    control.classify({ status: "completed", conclusion: "cancelled" }) === "cancelled",
  ]);
  const cancelledOnly = control.summarise([
    {
      name: "label-contract",
      kind: "check",
      status: "completed",
      conclusion: "cancelled",
      completed_at: "2026-12-04T18:07:00Z",
      id: 1,
    },
    {
      name: "checks",
      kind: "check",
      status: "completed",
      conclusion: "success",
      completed_at: "2026-12-04T18:20:00Z",
      id: 2,
    },
  ]);
  cases.push([
    "control: a cancelled-only pull request is not counted as a failure: accepted",
    cancelledOnly.counts.failure === 0 && cancelledOnly.state === "cancelled",
    JSON.stringify({ state: cancelledOnly.state, counts: cancelledOnly.counts }),
  ]);
  const superseded = control.summarise([
    {
      name: "label-contract",
      kind: "check",
      status: "completed",
      conclusion: "cancelled",
      completed_at: "2026-12-04T18:07:00Z",
      id: 1,
    },
    {
      name: "label-contract",
      kind: "check",
      status: "completed",
      conclusion: "success",
      completed_at: "2026-12-04T18:20:00Z",
      id: 2,
    },
  ]);
  cases.push([
    "control: the latest run per check name wins: accepted",
    superseded.state === "success" && superseded.counts.failure === 0,
    JSON.stringify(superseded.counts),
  ]);
  const now = Date.parse("2026-12-04T00:00:00Z");
  const stale = control.freshness(
    { measured_at: "2020-01-01T00:00:00Z", stale_after_seconds: 21600 },
    now,
  );
  cases.push([
    "control: a snapshot older than its threshold is stale: accepted",
    stale.stale === true && /d$/.test(stale.text),
    JSON.stringify(stale),
  ]);
  const fresh = control.freshness(
    { measured_at: "2026-12-03T23:00:00Z", stale_after_seconds: 21600 },
    now,
  );
  cases.push([
    "control: a fresh snapshot is not stale: accepted",
    fresh.stale === false && /h$/.test(fresh.text),
    JSON.stringify(fresh),
  ]);
  const unread = control.freshness({ measured_at: null }, now);
  cases.push([
    "control: an absent measurement is unknown, not fresh: accepted",
    unread.stale === null && unread.text === "unknown age",
    JSON.stringify(unread),
  ]);
  return cases;
}

function selfTest() {
  const cases = [];
  const expectFail = (label, text, pages, options) => {
    const failures = evaluate(text, pages, options);
    cases.push([`${label}: refused`, failures.length > 0, failures.join("; ")]);
  };
  const expectPass = (label, text, pages, options) => {
    const failures = evaluate(text, pages, options);
    cases.push([`${label}: accepted`, failures.length === 0, failures.join("; ")]);
  };
  expectFail(
    "placeholder with committed pages",
    "// Placeholder. overwritten by a publish.\n",
    ["output-x.html"],
  );
  expectPass("placeholder and no pages", "// Placeholder. overwritten by a publish.\n", []);
  expectPass(
    "the placeholder whose comment names the assignment",
    "// Placeholder. `conveyor snapshot --outputs-dir docs/design/docs` overwrites this file with the\n" +
      '// published-output index (`window.CONVEYOR_OUTPUTS = {schema: "design-outputs/v1", …}`).\n' +
      "// A null payload means no platform output has been published.\n" +
      "window.CONVEYOR_OUTPUTS = null;\n",
    [],
  );
  expectFail(
    "an entry with no page",
    'window.CONVEYOR_OUTPUTS = {"outputs":[{"path":"docs/output-gone.html"}]};\n',
    [],
  );
  expectFail(
    "a page with no entry",
    'window.CONVEYOR_OUTPUTS = {"outputs":[]};\n',
    ["output-orphan.html"],
  );
  expectFail("an unparsable index", "window.CONVEYOR_OUTPUTS = nope;\n", []);
  // PROV.3: the strict provenance contract on a fixture pack (index + page).
  const provenanceIndex = (provenance) =>
    "window.CONVEYOR_OUTPUTS = " +
    JSON.stringify({
      outputs: [{ id: "out-1", path: "docs/output-out-1.html", provenance }],
    }) +
    ";\n";
  const provenancePage = (gate, commit) =>
    `<dl data-provenance-gate="${gate}" data-provenance-commit="${commit}"></dl>`;
  const strict = (pageText) => ({
    requireProvenance: true,
    exists: () => true,
    readPage: () => pageText,
  });
  expectPass(
    "strict provenance complete",
    provenanceIndex({ gate: "gate-1", commit: "abc1234" }),
    ["output-out-1.html"],
    strict(provenancePage("gate-1", "abc1234")),
  );
  expectFail(
    "strict provenance missing gate",
    provenanceIndex({ commit: "abc1234" }),
    ["output-out-1.html"],
    strict(provenancePage("gate-1", "abc1234")),
  );
  expectFail(
    "strict provenance missing commit",
    provenanceIndex({ gate: "gate-1" }),
    ["output-out-1.html"],
    strict(provenancePage("gate-1", "abc1234")),
  );
  expectFail(
    "strict provenance page unrecorded",
    provenanceIndex({ gate: "gate-1", commit: "abc1234" }),
    ["output-out-1.html"],
    strict(provenancePage("gate-1", "unrecorded")),
  );
  expectFail(
    "strict provenance page disagrees with the index",
    provenanceIndex({ gate: "gate-1", commit: "abc1234" }),
    ["output-out-1.html"],
    strict(provenancePage("gate-other", "abc1234")),
  );
  expectFail(
    "strict provenance index gate unrecorded",
    provenanceIndex({ gate: "unrecorded", commit: "abc1234" }),
    ["output-out-1.html"],
    strict(provenancePage("gate-1", "abc1234")),
  );
  expectFail(
    "strict provenance index commit unrecorded",
    provenanceIndex({ gate: "gate-1", commit: "unrecorded" }),
    ["output-out-1.html"],
    strict(provenancePage("gate-1", "abc1234")),
  );
  expectFail(
    "strict provenance index commit unknown",
    provenanceIndex({ gate: "gate-1", commit: "unknown" }),
    ["output-out-1.html"],
    strict(provenancePage("gate-1", "abc1234")),
  );
  expectFail(
    "strict provenance page gate unrecorded",
    provenanceIndex({ gate: "gate-1", commit: "abc1234" }),
    ["output-out-1.html"],
    strict(provenancePage("unrecorded", "abc1234")),
  );
  expectFail(
    "strict provenance page commit unknown",
    provenanceIndex({ gate: "gate-1", commit: "abc1234" }),
    ["output-out-1.html"],
    strict(provenancePage("gate-1", "unknown")),
  );
  expectFail(
    "legacy provenance with no gate is refused by default",
    provenanceIndex({}),
    ["output-out-1.html"],
    { exists: () => true, readPage: () => provenancePage("unrecorded", "unrecorded") },
  );
  expectPass(
    "legacy provenance with a gate and null commit is accepted under --allow-unrecorded-commit",
    provenanceIndex({ gate: "gate-1", commit: null }),
    ["output-out-1.html"],
    {
      allowUnrecordedCommit: true,
      exists: () => true,
      readPage: () => provenancePage("gate-1", "unrecorded"),
    },
  );
  // #2857: the default run refuses an output with no provenance, no gate or no commit. The
  // fixture path resolves to this script inside the pack root.
  const entry = (provenance) =>
    'window.CONVEYOR_OUTPUTS = {"outputs":[{"path":"scripts/check-outputs.cjs"' +
    (provenance === undefined ? "" : `,"provenance":${JSON.stringify(provenance)}`) +
    "}]};\n";
  expectPass("an output with a recorded gate and commit", entry({ gate: "g-1", commit: "abc123" }), []);
  expectFail("an output with no provenance", entry(undefined), []);
  expectFail("an output with no gate", entry({ commit: "abc123" }), []);
  expectFail("an output with an empty gate", entry({ gate: "  ", commit: "abc123" }), []);
  expectFail("an output with no commit", entry({ gate: "g-1" }), []);
  expectFail("an output with an empty commit", entry({ gate: "g-1", commit: "" }), []);
  expectPass(
    "a legacy pack with a gate and an unrecorded commit under --allow-unrecorded-commit",
    entry({ gate: "g-1", commit: null }),
    [],
    { allowUnrecordedCommit: true },
  );
  expectFail(
    "a legacy pack with an unrecorded commit is refused by default",
    entry({ gate: "g-1", commit: null }),
    [],
  );
  // #1568: the Build Control page's own fixtures — a cancelled check and a stale snapshot.
  cases.push(...controlCases());
  let passed = 0;
  for (const [label, ok, detail] of cases) {
    if (ok) passed += 1;
    else console.log(`FAIL ${label}${detail ? ` (${detail})` : ""}`);
  }
  console.log(`check-outputs: self-test ${passed}/${cases.length} refusals and acceptances`);
  return passed === cases.length;
}

if (process.argv.includes("--self-test")) {
  process.exit(selfTest() ? 0 : 1);
}

const cliArgs = process.argv.slice(2);
const requireProvenance = cliArgs.includes("--require-provenance");
const allowUnrecordedCommit = cliArgs.includes("--allow-unrecorded-commit");
const packAt = cliArgs.indexOf("--pack");
const packRoot =
  packAt !== -1 && cliArgs[packAt + 1] ? path.resolve(cliArgs[packAt + 1]) : root;
const indexFile = path.join(docsDirOf(packRoot), "outputs.js");
const indexText = fs.existsSync(indexFile) ? fs.readFileSync(indexFile, "utf8") : "";
const pages = committedPages(packRoot);
const failures = evaluate(indexText, pages, {
  root: packRoot,
  requireProvenance,
  allowUnrecordedCommit,
});
for (const failure of failures) console.log(`FAIL ${failure}`);
console.log(
  failures.length === 0
    ? `check-outputs: ${pages.length} page(s) and the index agree`
    : `check-outputs: ${failures.length} failure(s)`,
);
process.exit(failures.length === 0 ? 0 : 1);
