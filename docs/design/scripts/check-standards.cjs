#!/usr/bin/env node
/*
 * check-standards.cjs — the generated MSP/TOGAF/SAFe/PMP artefact record.
 *
 * The record is a published artefact of the pack, not an optional side note: when
 * `data/standards.json` is absent the check fails, because a pack that ships the four-level view
 * without the artefact record is the exact defect this gate exists for. When the record is
 * published, the check is the gate on its honesty:
 *   - the schema is design-standards/v1 and the summary matches the artefacts;
 *   - every artefact's status is exactly the status of its sections;
 *   - every mandatory artefact that is not evidenced names a package that the published register
 *     actually carries (`package_published`), so an absent artefact is never a dead end. When the
 *     register is "not calculated", the check shows that and leaves this one rule out: the rules
 *     behind the register only report, and may not stop a publication;
 *   - every source in every section is a recognised kind and a resolving pointer;
 *   - an evidenced section's cited document pages ship in the pack (`docs/output-<id>.html`);
 *   - a document-backed artefact has a page whose hash matches.
 *
 * Run: node docs/design/scripts/check-standards.cjs --data docs/design/data --documents docs/design
 *      node docs/design/scripts/check-standards.cjs --self-test
 *
 * Exit 1 when the record is absent: the pack must publish it.
 */
"use strict";

const crypto = require("node:crypto");
const fs = require("node:fs");
const path = require("node:path");

// In the place of the register's keys, when its rules could not run.
const NOT_CALCULATED = Symbol("not calculated");

// The default is the published pack. The CI gate builds the record in a temp root instead, so
// `--data` names that record's directory and `--documents` the root its `docs/standards/` pages
// hang from; without them this validates exactly what the publish would serve.
const argv = process.argv.slice(2);
function option(name) {
  const index = argv.indexOf(name);
  return index >= 0 && index + 1 < argv.length ? argv[index + 1] : null;
}
const root = option("--documents") ? path.resolve(option("--documents")) : path.resolve(__dirname, "..");
const dataDir = option("--data") ? path.resolve(option("--data")) : path.join(root, "data");
const dataPath = path.join(dataDir, "standards.json");
const STATUSES = new Set(["evidenced", "partial", "absent"]);
const STANDARDS = new Set(["MSP", "TOGAF", "SAFe", "PMP", "SPEC", "Delivery"]);
const LEVELS = new Set(["portfolio", "programme", "project", "work_package"]);
const SUBJECTS = new Set(["programme", "project", "tranche", "benefit", "capability", "phase", "artifact", "card", "work_package"]);
const SOURCE_KINDS = new Set(["rows", "documents", "computed", "register", "absence"]);

function validate(record, documentsRoot, registerKeys) {
  const errors = [];
  if (!record || typeof record !== "object") return ["the record is not an object"];
  if (record.schema !== "design-standards/v1") {
    errors.push(`schema is ${JSON.stringify(record.schema)}, expected "design-standards/v1"`);
  }
  const artefacts = Array.isArray(record.artefacts) ? record.artefacts : [];
  if (!artefacts.length) errors.push("artefacts is empty");
  const ids = new Set();
  const counts = { evidenced: 0, partial: 0, absent: 0 };
  for (const artefact of artefacts) {
    const id = String(artefact.id || "?");
    if (ids.has(id)) errors.push(`${id}: repeated id`);
    ids.add(id);
    if (!STANDARDS.has(artefact.standard)) errors.push(`${id}: unknown standard ${artefact.standard}`);
    if (!LEVELS.has(artefact.level)) errors.push(`${id}: unknown level ${artefact.level}`);
    if (!SUBJECTS.has(artefact.subject_kind)) errors.push(`${id}: unknown subject kind ${artefact.subject_kind}`);
    if (!STATUSES.has(artefact.status)) {
      errors.push(`${id}: unknown status ${artefact.status}`);
      continue;
    }
    counts[artefact.status] += 1;
    const sections = Array.isArray(artefact.sections) ? artefact.sections : [];
    if (!sections.length) errors.push(`${id}: no sections`);
    const evidenced = sections.filter((section) => section.status === "evidenced").length;
    const partial = sections.filter((section) => section.status === "partial").length;
    // Row evidence alone is not the artefact: when the published-document section is absent, the
    // record is absent regardless of how many of its other sections have rows. This is the
    // generator's own doctrine (`document_missing` in generate-standards.py), and it must be the
    // verifier's too, or a record can never be honest about a missing document.
    const documentMissing = sections.some(
      (section) => section.heading === "Published document" && section.status === "absent"
    );
    // A document that exists but lacks a required heading is PARTIAL: zero evidenced sections
    // is not the same as no document. The generator's all-partial rule and this recomputation
    // must agree, or a legitimate partial artefact reads absent on the public page.
    const expected = documentMissing
      ? "absent"
      : evidenced === sections.length
        ? "evidenced"
        : evidenced || partial
          ? "partial"
          : "absent";
    if (artefact.status !== expected) {
      errors.push(`${id}: status ${artefact.status} but sections say ${expected}`);
    }
    for (const section of sections) {
      if (!section.heading) errors.push(`${id}: a section has no heading`);
      if (!STATUSES.has(section.status)) errors.push(`${id}: section ${section.heading} has no status`);
      if (
        section.status === "evidenced" &&
        !(section.sources || []).some((source) => Number(source.count) > 0)
      ) {
        errors.push(`${id}: section ${section.heading} is evidenced with no source`);
      }
      for (const source of section.sources || []) {
        if (!SOURCE_KINDS.has(source.kind)) {
          errors.push(`${id}: section ${section.heading} has source kind ${source.kind}`);
        }
        if ((source.kind === "rows" || source.kind === "documents") && !String(source.pointer || "").startsWith("/")) {
          errors.push(`${id}: section ${section.heading} has no JSON pointer`);
        }
        if (source.kind === "absence" && !String(source.record || "").trim()) {
          errors.push(`${id}: section ${section.heading} has an absence source with no record`);
        }
        // #1479: an evidenced section's document citations must be pages the pack ships. A named
        // id with no `docs/output-<id>.html` is a dead citation — the reader follows the record
        // to nothing — and a count with no named item cannot be checked at all.
        if (section.status === "evidenced" && source.kind === "documents" && Number(source.count) > 0) {
          const items = Array.isArray(source.items) ? source.items : [];
          if (!items.length) {
            errors.push(
              `${id}: section ${section.heading} cites ${source.count} documents but names none`,
            );
          }
          for (const item of items) {
            const documentId = String((item && item.id) || "");
            if (!documentId) {
              errors.push(`${id}: section ${section.heading} cites a document with no id`);
              continue;
            }
            if (!fs.existsSync(path.join(documentsRoot, "docs", `output-${documentId}.html`))) {
              errors.push(
                `${id}: section ${section.heading} cites document ${documentId} whose page ` +
                  `docs/output-${documentId}.html is absent from the pack`,
              );
            }
          }
        }
      }
    }
    // A package is owed exactly when a REQUIRED section is unresolved. `generate-standards.py`
    // creates no finding for an optional section with no rows (it is the page's honest absence),
    // so demanding a package for it would queue work no row can discharge. The page's status
    // still counts every section, so an optional absence keeps the page `partial` and visible.
    const artefactSections = artefact.sections || [];
    const missingRequired =
      artefactSections.length === 0
        ? artefact.status !== "evidenced"
        : artefactSections.some(
            (section) => section.required !== false && section.status !== "evidenced",
          );
    // A scheduled or excluded artefact is not work yet: it produces no finding, so it owes no
    // package. The page still shows it (and its status) so the future tranche is visible.
    const notDue = artefact.due_state === "scheduled" || artefact.due_state === "excluded";
    if (artefact.mandatory && missingRequired && !notDue) {
      if (!artefact.package_key) errors.push(`${id}: ${artefact.status} and no package key`);
      if (registerKeys === NOT_CALCULATED) {
        if (artefact.package_published !== null) {
          errors.push(`${id}: the register is not calculated, but the record names a package state`);
        }
      } else if (artefact.package_published !== true) {
        errors.push(`${id}: ${artefact.status} but its package is not in the published register`);
      } else if (registerKeys && !registerKeys.has(artefact.package_key)) {
        errors.push(`${id}: package ${artefact.package_key} is not in data/rework.json`);
      }
    }
    const document = artefact.document;
    if (!document || !document.path) {
      errors.push(`${id}: no document path`);
    } else {
      const page = path.join(documentsRoot, document.path);
      if (!fs.existsSync(page)) {
        errors.push(`${id}: page ${document.path} is absent`);
      } else {
        const sha = crypto.createHash("sha256").update(fs.readFileSync(page)).digest("hex");
        if (sha !== document.sha256) errors.push(`${id}: page hash does not match`);
      }
    }
  }
  for (const status of Object.keys(counts)) {
    const declared = (record.summary || {})[status];
    if (declared !== counts[status]) {
      errors.push(`summary ${status} ${declared} != ${counts[status]}`);
    }
  }
  const byStandard = record.by_standard || {};
  const seen = new Set();
  for (const artefact of artefacts) seen.add(artefact.standard);
  for (const standard of seen) {
    const row = byStandard[standard] || {};
    const actual = artefacts.filter((artefact) => artefact.standard === standard);
    if (row.artefacts !== actual.length) {
      errors.push(`by_standard ${standard} ${row.artefacts} != ${actual.length}`);
    }
    for (const status of Object.keys(counts)) {
      const measured = actual.filter((artefact) => artefact.status === status).length;
      if ((row[status] || 0) !== measured) {
        errors.push(`by_standard ${standard} ${status} ${row[status] || 0} != ${measured}`);
      }
    }
  }
  return errors;
}

function stampFindings(record, outputStandard, snapshot) {
  // The record is a committed artefact served beside a live snapshot. It must carry the standard
  // version it was generated under, a parseable generation time and the main sha — deterministic
  // defects, and hard errors. A record generated before the snapshot it is served in is the
  // honest-staleness class: the page shows it red, and this check reports it as a WARNING, never
  // a hard failure, because a legitimate hand-repaired pack can carry an older stamp (#997).
  const errors = [];
  const warnings = [];
  const summary = (record && record.summary) || {};
  if (summary.standard_version == null) {
    errors.push("the record carries no summary.standard_version");
  }
  if (
    outputStandard &&
    outputStandard.version != null &&
    String(summary.standard_version) !== String(outputStandard.version)
  ) {
    errors.push(
      `the record is v${summary.standard_version} but the code's standard is v${outputStandard.version}`,
    );
  }
  const recordAt = Date.parse((record && record.generated_at) || "");
  if (!Number.isFinite(recordAt)) errors.push("the record has no parseable generated_at");
  if (!String((record && record.git_sha) || "").trim()) errors.push("the record carries no git_sha");
  const snapshotAt = Date.parse((snapshot && snapshot.generated_at) || "");
  if (Number.isFinite(recordAt) && Number.isFinite(snapshotAt) && recordAt < snapshotAt) {
    warnings.push(
      `the record was generated ${record.generated_at} before its snapshot ${snapshot.generated_at}`,
    );
  }
  return { errors, warnings };
}

function loadAssignment(directory, file, name) {
  // Fail closed: a file that is present but is not the expected assignment, does not parse, or
  // lacks the field the rule reads must be an error — a silent skip is how a mismatched record
  // passes the gate (#997 review: a reformatted `window.X={...}` defeated the first version).
  const target = path.join(directory, file);
  if (!fs.existsSync(target)) return { present: false, value: null, error: null };
  const text = fs.readFileSync(target, "utf8").trim();
  const match = text.match(new RegExp(`^window\\.${name}\\s*=\\s*([\\s\\S]*?);?\\s*$`));
  if (!match) return { present: true, value: null, error: `${file} is not a window.${name} assignment` };
  try {
    return { present: true, value: JSON.parse(match[1]), error: null };
  } catch (error) {
    return { present: true, value: null, error: `${file} does not parse: ${error.message}` };
  }
}

function selfTest() {
  const tmp = fs.mkdtempSync(path.join(require("node:os").tmpdir(), "standards-check-"));
  fs.mkdirSync(path.join(tmp, "data"), { recursive: true });
  const pageRel = "data/page.html";
  const pageBody = "<!doctype html><h1>fixture</h1>";
  fs.writeFileSync(path.join(tmp, pageRel), pageBody);
  const pageSha = crypto.createHash("sha256").update(pageBody).digest("hex");
  const base = () => ({
    schema: "design-standards/v1",
    summary: { artefacts: 1, mandatory: 1, evidenced: 0, partial: 0, absent: 1, findings: 1 },
    by_standard: { MSP: { artefacts: 1, evidenced: 0, partial: 0, absent: 1 } },
    artefacts: [
      {
        id: "std-msp-vision-x",
        standard: "MSP",
        level: "programme",
        subject_kind: "programme",
        category: "vision",
        mandatory: true,
        status: "absent",
        package_key: "std-msp-vision-x:programme",
        package_published: true,
        sections: [{ heading: "Purpose", status: "absent", sources: [{ kind: "rows", pointer: "/x", count: 0 }] }],
        document: { path: pageRel, sha256: pageSha },
      },
    ],
  });
  const cases = [];
  cases.push(["a consistent absent artefact", base(), true]);
  const inconsistent = base();
  inconsistent.artefacts[0].status = "evidenced";
  cases.push(["a status that disagrees with its sections", inconsistent, false]);
  const unlinked = base();
  unlinked.artefacts[0].package_published = false;
  cases.push(["a mandatory absent artefact with no published package", unlinked, false]);
  const optionalOnly = base();
  optionalOnly.summary = { artefacts: 1, mandatory: 1, evidenced: 0, partial: 1, absent: 0, findings: 1 };
  optionalOnly.by_standard = { MSP: { artefacts: 1, evidenced: 0, partial: 1, absent: 0 } };
  optionalOnly.artefacts[0].status = "partial";
  optionalOnly.artefacts[0].sections = [
    {
      heading: "Purpose",
      status: "evidenced",
      required: true,
      sources: [{ kind: "rows", pointer: "/x", count: 2 }],
    },
    {
      heading: "Links",
      status: "absent",
      required: false,
      sources: [{ kind: "rows", pointer: "/y", count: 0 }],
    },
  ];
  optionalOnly.artefacts[0].package_published = false;
  cases.push(["a mandatory page whose only absence is optional", optionalOnly, true]);
  const badSource = base();
  badSource.artefacts[0].sections[0].sources = [{ kind: "not-a-kind", pointer: "/x", count: 0 }];
  cases.push(["an unknown source kind", badSource, false]);
  const absenceSource = base();
  absenceSource.artefacts[0].sections[0].sources = [
    { kind: "absence", record: "docs/evidence/example.md", count: 0 },
  ];
  cases.push(["a declared absence source", absenceSource, true]);
  const absenceNoRecord = base();
  absenceNoRecord.artefacts[0].sections[0].sources = [{ kind: "absence", count: 0 }];
  cases.push(["an absence source with no record", absenceNoRecord, false]);
  // #1479: an evidenced section's named document pages must ship in the pack.
  fs.mkdirSync(path.join(tmp, "docs"), { recursive: true });
  fs.writeFileSync(
    path.join(tmp, "docs", "output-live-doc.html"),
    "<!doctype html><h2>Outcome</h2><p>The outcome.</p>",
  );
  const cited = base();
  cited.summary = { artefacts: 1, mandatory: 1, evidenced: 1, partial: 0, absent: 0, findings: 0 };
  cited.by_standard = { MSP: { artefacts: 1, evidenced: 1, partial: 0, absent: 0 } };
  cited.artefacts[0].status = "evidenced";
  cited.artefacts[0].sections = [
    {
      heading: "Outcome",
      status: "evidenced",
      required: true,
      sources: [
        { kind: "documents", pointer: "/documents", count: 1, items: [{ id: "live-doc" }] },
      ],
    },
  ];
  cases.push(["an evidenced document citation whose page ships", cited, true]);
  const deadCitation = JSON.parse(JSON.stringify(cited));
  deadCitation.artefacts[0].sections[0].sources[0].items = [{ id: "absent-doc" }];
  cases.push(["an evidenced document citation whose page is absent", deadCitation, false]);
  const unnamedCitation = JSON.parse(JSON.stringify(cited));
  unnamedCitation.artefacts[0].sections[0].sources[0].items = [];
  cases.push(["an evidenced document source naming no ids", unnamedCitation, false]);
  let failures = 0;
  for (const [label, candidate, expectValid] of cases) {
    const errors = validate(candidate, tmp);
    const valid = errors.length === 0;
    if (valid !== expectValid) {
      failures += 1;
      console.log(`check-standards: self-test FAILED to refuse ${label}`);
    } else {
      console.log(`check-standards: self-test ${expectValid ? "accepted" : "refused"} ${label}`);
    }
  }
  const stampCases = [
    [
      "a record stamped at its snapshot",
      { summary: { standard_version: 4 }, generated_at: "2026-11-29T00:00:00Z", git_sha: "a".repeat(40) },
      { version: 4 },
      { generated_at: "2026-11-28T00:00:00Z" },
      true,
      false,
    ],
    [
      "a record under another standard version",
      { summary: { standard_version: 3 }, generated_at: "2026-11-29T00:00:00Z", git_sha: "a".repeat(40) },
      { version: 4 },
      { generated_at: "2026-11-28T00:00:00Z" },
      false,
      false,
    ],
    [
      "a record older than its snapshot",
      { summary: { standard_version: 4 }, generated_at: "2026-11-27T00:00:00Z", git_sha: "a".repeat(40) },
      { version: 4 },
      { generated_at: "2026-11-28T00:00:00Z" },
      true,
      true,
    ],
    [
      "a record with no git_sha",
      { summary: { standard_version: 4 }, generated_at: "2026-11-29T00:00:00Z", git_sha: "" },
      { version: 4 },
      { generated_at: "2026-11-28T00:00:00Z" },
      false,
      false,
    ],
    [
      "a record with no standard version",
      { summary: {}, generated_at: "2026-11-29T00:00:00Z", git_sha: "a".repeat(40) },
      { version: 4 },
      { generated_at: "2026-11-28T00:00:00Z" },
      false,
      false,
    ],
    [
      "a record with an unparseable generated_at",
      { summary: { standard_version: 4 }, generated_at: "not-a-date", git_sha: "a".repeat(40) },
      { version: 4 },
      { generated_at: "2026-11-28T00:00:00Z" },
      false,
      false,
    ],
  ];
  for (const [label, record, outputStandard, snapshot, expectValid, expectWarning] of stampCases) {
    const finding = stampFindings(record, outputStandard, snapshot);
    const valid = finding.errors.length === 0;
    const warned = finding.warnings.length > 0;
    if (valid !== expectValid || warned !== expectWarning) {
      failures += 1;
      console.log(`check-standards: self-test FAILED on ${label}`);
    } else {
      console.log(
        `check-standards: self-test ${expectValid ? "accepted" : "refused"}${expectWarning ? " with a warning" : ""} ${label}`,
      );
    }
  }
  // End-to-end: run THIS script over a real temp pack, so deleting main()'s wiring cannot leave
  // the self-test green while the gate is gone.
  const e2e = path.join(tmp, "e2e");
  const e2eData = path.join(e2e, "data");
  fs.mkdirSync(e2eData, { recursive: true });
  fs.mkdirSync(path.join(e2e, "docs"), { recursive: true });
  fs.writeFileSync(path.join(e2eData, "page.html"), pageBody);
  const e2eRecord = base();
  e2eRecord.summary.standard_version = 4;
  e2eRecord.generated_at = "2026-11-29T00:00:00Z";
  e2eRecord.git_sha = "a".repeat(40);
  fs.writeFileSync(path.join(e2eData, "standards.json"), JSON.stringify(e2eRecord));
  fs.writeFileSync(
    path.join(e2eData, "output-standard.js"),
    'window.CONVEYOR_OUTPUT_STANDARD = {"version":4};',
  );
  fs.writeFileSync(
    path.join(e2eData, "snapshot.js"),
    'window.CONVEYOR_SNAPSHOT = {"generated_at":"2026-11-28T00:00:00Z"};',
  );
  // #1167: the index is part of the pack the check accepts — its counts, date and live view.
  const e2eIndexDir = path.join(e2e, "docs", "standards");
  fs.mkdirSync(e2eIndexDir, { recursive: true });
  fs.writeFileSync(
    path.join(e2eIndexDir, "index.html"),
    '<!doctype html><h1>Standards artefact index</h1><p class="std-summary" ' +
      'data-artefacts="1" data-evidenced="0" data-partial="0" data-absent="1" ' +
      'data-scheduled="0" data-optional-due="0" data-optional-absent="0">This is a static ' +
      'snapshot generated at 2026-11-29; the live record is ' +
      '<a href="../../data/standards.json">data/standards.json</a>.</p>',
  );
  const runPack = () => {
    const { spawnSync } = require("node:child_process");
    return spawnSync(
      process.execPath,
      [__filename, "--data", e2eData, "--documents", e2e],
      { encoding: "utf8" },
    );
  };
  const accepted = runPack();
  if (accepted.status !== 0) {
    failures += 1;
    console.log(`check-standards: self-test FAILED to accept an end-to-end valid pack: ${accepted.stdout}`);
  } else {
    console.log("check-standards: self-test accepted an end-to-end valid pack");
  }
  e2eRecord.summary.standard_version = 3;
  fs.writeFileSync(path.join(e2eData, "standards.json"), JSON.stringify(e2eRecord));
  const refused = runPack();
  if (refused.status === 0) {
    failures += 1;
    console.log("check-standards: self-test FAILED to refuse an end-to-end version mismatch");
  } else {
    console.log("check-standards: self-test refused an end-to-end version mismatch");
  }
  // A reformatted assignment must not defeat the rule (the review's proven input).
  e2eRecord.summary.standard_version = 4;
  fs.writeFileSync(path.join(e2eData, "standards.json"), JSON.stringify(e2eRecord));
  fs.writeFileSync(
    path.join(e2eData, "output-standard.js"),
    'window.CONVEYOR_OUTPUT_STANDARD={"version":999};',
  );
  const reformatted = runPack();
  if (reformatted.status === 0) {
    failures += 1;
    console.log("check-standards: self-test FAILED to refuse a reformatted version mismatch");
  } else {
    console.log("check-standards: self-test refused a reformatted version mismatch");
  }
  // A malformed assignment is an error, never a silent skip.
  fs.writeFileSync(
    path.join(e2eData, "output-standard.js"),
    "window.CONVEYOR_OUTPUT_STANDARD = not-json;",
  );
  const malformed = runPack();
  if (malformed.status === 0) {
    failures += 1;
    console.log("check-standards: self-test FAILED to refuse a malformed output-standard.js");
  } else {
    console.log("check-standards: self-test refused a malformed output-standard.js");
  }
  fs.rmSync(tmp, { recursive: true, force: true });
  if (failures) return 1;
  console.log(
    `check-standards: self-test ${cases.length + stampCases.length + 4}/${cases.length + stampCases.length + 4}`,
  );
  return 0;
}

function main() {
  if (process.argv.includes("--self-test")) return selfTest();
  if (!fs.existsSync(dataPath)) {
    console.log(
      `check-standards: no standards record at ${dataPath}; ` +
        "run docs/design/scripts/publish-standards.sh and commit the pack",
    );
    return 1;
  }
  let record;
  try {
    record = JSON.parse(fs.readFileSync(dataPath, "utf8"));
  } catch (error) {
    console.log(`check-standards: standards.json does not parse: ${error.message}`);
    return 1;
  }
  let registerKeys = null;
  const reworkPath = path.join(dataDir, "rework.json");
  const reworkJsPath = path.join(dataDir, "rework.js");
  let register = null;
  if (fs.existsSync(reworkPath)) {
    try {
      register = JSON.parse(fs.readFileSync(reworkPath, "utf8"));
    } catch (error) {
      console.log(`check-standards: data/rework.json does not parse: ${error.message}`);
      return 1;
    }
  } else if (fs.existsSync(reworkJsPath)) {
    try {
      register = JSON.parse(
        fs
          .readFileSync(reworkJsPath, "utf8")
          .replace(/^window\.CONVEYOR_REWORK = /, "")
          .replace(/;\s*$/, ""),
      );
    } catch (error) {
      console.log(`check-standards: data/rework.js does not parse: ${error.message}`);
      return 1;
    }
  }
  if (register && register.state === "not_calculated" && !("packages" in register)) {
    registerKeys = NOT_CALCULATED;
    console.log(`check-standards: rework register NOT CALCULATED: ${register.reason}`);
  } else if (register) {
    registerKeys = new Set((register.packages || []).map((pkg) => String(pkg.key)));
  }
  const errors = validate(record, root, registerKeys);
  const outputStandard = loadAssignment(dataDir, "output-standard.js", "CONVEYOR_OUTPUT_STANDARD");
  const snapshot = loadAssignment(dataDir, "snapshot.js", "CONVEYOR_SNAPSHOT");
  for (const loaded of [outputStandard, snapshot]) if (loaded.error) errors.push(loaded.error);
  if (outputStandard.present && (outputStandard.value == null || outputStandard.value.version == null)) {
    errors.push("output-standard.js carries no version");
  }
  if (snapshot.present && (snapshot.value == null || !snapshot.value.generated_at)) {
    errors.push("snapshot.js carries no generated_at");
  }
  const stamp = stampFindings(record, outputStandard.value, snapshot.value);
  for (const warning of stamp.warnings) console.log(`check-standards: WARNING: ${warning}`);
  errors.push(...stamp.errors);
  // #1167: the static index is an archive, and it must say so — its generation date, the live
  // standards record link, and the counts that let a reader tell an evidenced record from a
  // partial one. The data attributes are the contract; the prose beside them is for the reader.
  const indexPath = path.join(root, "docs/standards/index.html");
  if (!fs.existsSync(indexPath)) {
    errors.push("the artefact index is absent at docs/standards/index.html");
  } else {
    const index = fs.readFileSync(indexPath, "utf8");
    const recorded = record.summary || {};
    const want = {
      artefacts: recorded.artefacts,
      evidenced: recorded.evidenced,
      partial: recorded.partial,
      absent: recorded.absent,
      scheduled: recorded.scheduled,
      optional_due: recorded.optional_due,
      optional_absent: recorded.optional_absent,
    };
    for (const [key, value] of Object.entries(want)) {
      const attr = key.replace(/_/g, "-");
      const match = index.match(new RegExp(`data-${attr}="(\\d+)"`));
      if (!match) errors.push(`the index carries no data-${attr}`);
      else if (value != null && Number(match[1]) !== Number(value))
        errors.push(`the index says data-${attr}=${match[1]}, the record says ${value}`);
    }
    if (!index.includes("../../data/standards.json"))
      errors.push("the index does not link the live standards record");
    const when = String(record.generated_at || "").slice(0, 10);
    if (when && !index.includes(when))
      errors.push(`the index does not state its generation date ${when}`);
  }
  if (errors.length) {
    for (const error of errors) console.log(`check-standards: ERROR: ${error}`);
    return 1;
  }
  console.log(
    `check-standards: ${record.summary.artefacts} artefacts, ${record.summary.evidenced} evidenced, ` +
      `${record.summary.partial} partial, ${record.summary.absent} absent`,
  );
  return 0;
}

process.exit(main());
