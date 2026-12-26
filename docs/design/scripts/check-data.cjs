#!/usr/bin/env node
/*
 * check-data.cjs — the generated snapshot beside the studio pack.
 *
 * A clean checkout has no `data/` directory: that is DESIGN mode and this check is a no-op.
 * When a snapshot IS present, the check is the gate on it:
 *   - manifest.json parses and names every file with a sha256;
 *   - every listed file exists and its bytes hash to the manifest value;
 *   - every file under data/ is named by the manifest (an unlisted file cannot pass);
 *   - snapshot.js is a valid `window.CONVEYOR_SNAPSHOT = {…};` assignment;
 *   - secrets.json contains metadata only (no value/ciphertext/key id);
 *   - no file carries an email or a credential-shaped string;
 *   - studio.html loads data/snapshot.js before v2.js.
 *
 * Run: node docs/design/scripts/check-data.cjs
 */
"use strict";

const crypto = require("node:crypto");
const fs = require("node:fs");
const path = require("node:path");

const root = path.resolve(__dirname, "..");
const dataDir = path.join(root, "data");
const failures = [];
const checks = [];
const ok = (label) => checks.push(`ok   ${label}`);
const bad = (label) => {
  failures.push(label);
  checks.push(`FAIL ${label}`);
};

const EMAIL = /[A-Za-z0-9._%+\-]+@[A-Za-z0-9.\-]+\.[A-Za-z]{2,}/;
const TOKEN =
  /(?:gh[pousr]_[A-Za-z0-9]{20,}|github_pat_[A-Za-z0-9_]{20,}|sk-[A-Za-z0-9]{20,}|AKIA[0-9A-Z]{16}|xox[baprs]-[A-Za-z0-9\-]{10,}|-----BEGIN [A-Z ]*PRIVATE KEY-----)/;
const IP = /\b(?:\d{1,3}\.){3}\d{1,3}\b/;
const HOME_PATH = /(?:~\/|\/Users\/[A-Za-z0-9._-]+|\/home\/[A-Za-z0-9._-]+)/;

// #433: the programme's download contract. `programme.json` is served live from the tenant's rows
// and is never a committed file, so this asserts the page's links, not a payload — and it runs
// BEFORE the snapshot gate, because the committed pack is DESIGN mode and would exit early.
const v2Path = path.join(root, "v2.js");
if (fs.existsSync(v2Path)) {
  const v2 = fs.readFileSync(v2Path, "utf8");
  const downloads = ['href="data/programme.json"', 'href="data/programme.csv"'].filter((href) =>
    v2.includes(href),
  );
  if (downloads.length === 2) {
    ok("v2.js links the programme downloads");
  } else {
    bad(`v2.js must link data/programme.json and data/programme.csv (found ${downloads.length}/2)`);
  }
  if (failures.length) report();
}

if (!fs.existsSync(dataDir)) {
  ok("DESIGN mode: no data/ directory (nothing else to verify)");
  report();
  process.exit(0);
}

const manifestPath = path.join(dataDir, "manifest.json");
const snapshotJsPath = path.join(dataDir, "snapshot.js");
if (!fs.existsSync(manifestPath)) {
  // `data/issues.json` and a null-payload `snapshot.js` are the committed pre-publish state.
  // A snapshot.js with a payload but no manifest is a broken publish.
  const stub =
    fs.existsSync(snapshotJsPath) &&
    /window\.CONVEYOR_SNAPSHOT = null;\s*$/.test(fs.readFileSync(snapshotJsPath, "utf8"));
  if (!fs.existsSync(snapshotJsPath) || stub) {
    ok("DESIGN mode: no snapshot yet (nothing else to verify)");
    report();
    process.exit(0);
  }
  bad("data/snapshot.js carries a payload but manifest.json is absent");
  report();
}

let manifest;
try {
  manifest = JSON.parse(fs.readFileSync(manifestPath, "utf8"));
} catch (error) {
  bad(`manifest.json does not parse: ${error.message}`);
  report();
}

if (manifest.schema !== "design-snapshot/v1") {
  bad(`manifest.schema is ${JSON.stringify(manifest.schema)}, expected "design-snapshot/v1"`);
} else {
  ok("manifest schema is design-snapshot/v1");
}
if (!Array.isArray(manifest.files) || manifest.files.length === 0) {
  bad("manifest.files is empty");
} else {
  ok(`manifest lists ${manifest.files.length} files`);
}

for (const file of manifest.files || []) {
  const target = path.join(dataDir, file.path);
  if (!fs.existsSync(target)) {
    bad(`${file.path} is listed but absent`);
    continue;
  }
  const bytes = fs.readFileSync(target);
  const digest = crypto.createHash("sha256").update(bytes).digest("hex");
  if (digest !== file.sha256) {
    bad(`${file.path} hash ${digest} != manifest ${file.sha256}`);
  } else if (bytes.length !== file.bytes) {
    bad(`${file.path} size ${bytes.length} != manifest ${file.bytes}`);
  } else {
    ok(`${file.path} matches its manifest hash (${file.bytes} bytes)`);
  }
}

// v1-pack-4: a file the manifest does not name is covered by no hash check, so a generator that
// writes after the snapshot would publish it unverified. The data directory must be exactly the
// manifest plus the files it lists; `manifest.json` is the listing itself.
const listedPaths = new Set((manifest.files || []).map((file) => file.path));
const unlisted = [];
const walkData = (dir, prefix) => {
  for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
    const relative = prefix ? `${prefix}/${entry.name}` : entry.name;
    if (entry.isDirectory()) {
      walkData(path.join(dir, entry.name), relative);
    } else if (relative !== "manifest.json" && !listedPaths.has(relative)) {
      unlisted.push(relative);
    }
  }
};
walkData(dataDir, "");
for (const file of unlisted) {
  bad(`${file} is published under data/ but not listed in manifest.json`);
}
if (unlisted.length === 0) {
  ok("every file under data/ is listed in manifest.json");
}

// The standards record is generated after the snapshot (pass 2). It carries its own content
// hash, one published page per artefact, and a package key for every mandatory artefact that is
// not evidenced.
const standardsPath = path.join(dataDir, "standards.json");
if (fs.existsSync(standardsPath)) {
  const stable = (value) => {
    if (Array.isArray(value)) return `[${value.map(stable).join(",")}]`;
    if (value && typeof value === "object") {
      return `{${Object.keys(value)
        .sort()
        .map((key) => `${JSON.stringify(key)}:${stable(value[key])}`)
        .join(",")}}`;
    }
    return JSON.stringify(value);
  };
  let standards;
  try {
    standards = JSON.parse(fs.readFileSync(standardsPath, "utf8"));
    ok("standards.json parses");
  } catch (error) {
    bad(`standards.json does not parse: ${error.message}`);
  }
  if (standards) {
    if (standards.schema !== "design-standards/v1") {
      bad(`standards.schema is ${JSON.stringify(standards.schema)}, expected "design-standards/v1"`);
    }
    const artefacts = Array.isArray(standards.artefacts) ? standards.artefacts : [];
    const body = { ...standards };
    delete body.payload_sha256;
    const digest = crypto.createHash("sha256").update(stable(body)).digest("hex");
    if (digest !== standards.payload_sha256) {
      bad(`standards.json payload hash ${digest} != ${standards.payload_sha256}`);
    } else {
      ok(`standards.json carries ${artefacts.length} artefacts and a matching payload hash`);
    }
    const counts = { evidenced: 0, partial: 0, absent: 0 };
    const ids = new Set();
    for (const artefact of artefacts) {
      if (ids.has(artefact.id)) bad(`standards artefact id is repeated: ${artefact.id}`);
      ids.add(artefact.id);
      if (!(artefact.status in counts)) {
        bad(`${artefact.id} has status ${JSON.stringify(artefact.status)}`);
        continue;
      }
      counts[artefact.status] += 1;
      if (artefact.mandatory && artefact.status !== "evidenced" && !artefact.package_key) {
        bad(`${artefact.id} is ${artefact.status} but names no package`);
      }
      const page = artefact.document && artefact.document.path;
      if (!page) {
        bad(`${artefact.id} has no document path`);
        continue;
      }
      const target = path.join(root, page);
      if (!fs.existsSync(target)) {
        bad(`${artefact.id} page ${page} is absent`);
        continue;
      }
      const sha = crypto.createHash("sha256").update(fs.readFileSync(target)).digest("hex");
      if (sha !== artefact.document.sha256) bad(`${artefact.id} page hash does not match`);
    }
    for (const status of Object.keys(counts)) {
      if ((standards.summary || {})[status] !== counts[status]) {
        bad(`standards summary ${status} ${(standards.summary || {})[status]} != ${counts[status]}`);
      }
    }
    if (!fs.existsSync(path.join(root, "docs", "standards", "index.html"))) {
      bad("the standards index page is absent");
    }
    const standardsJs = path.join(dataDir, "standards.js");
    if (!fs.existsSync(standardsJs)) {
      bad("standards.js is absent while standards.json is published");
    } else {
      const text = fs.readFileSync(standardsJs, "utf8");
      const match = /^window\.CONVEYOR_STANDARDS = ([\s\S]*);\s*$/.exec(text);
      let payload = null;
      try {
        payload = match ? JSON.parse(match[1]) : null;
      } catch (error) {
        payload = null;
      }
      if (!payload || stable(payload) !== stable(standards)) {
        bad("standards.js is not the standards.json assignment");
      } else {
        ok("standards.js carries the standards record");
      }
    }
  }
}

const snapshotJs = path.join(dataDir, "snapshot.js");
if (!fs.existsSync(snapshotJs)) {
  bad("snapshot.js is absent");
} else {
  const text = fs.readFileSync(snapshotJs, "utf8");
  if (!text.startsWith("window.CONVEYOR_SNAPSHOT = ") || !text.trimEnd().endsWith(";")) {
    bad("snapshot.js is not a window.CONVEYOR_SNAPSHOT assignment");
  } else {
    try {
      const json = text
        .replace(/^window\.CONVEYOR_SNAPSHOT = /, "")
        .replace(/;\s*$/, "");
      const value = JSON.parse(json);
      if (value.schema !== "design-snapshot/v1") {
        bad("snapshot.js payload has the wrong schema");
      } else {
        ok("snapshot.js is a valid snapshot assignment");
      }
    } catch (error) {
      bad(`snapshot.js payload does not parse: ${error.message}`);
    }
  }
}

// The rework register is generated by the publish audit and embedded in snapshot.js by the
// snapshot. When it is present it must be manifest-hashed, the right schema, and the SAME object
// the page reads — a register the pack lists but the payload omits is a broken publish.
const reworkPath = path.join(dataDir, "rework.json");
if (!fs.existsSync(reworkPath)) {
  ok("rework.json is absent (the audit register is not published yet)");
} else {
  const listed = (manifest.files || []).some((file) => file.path === "rework.json");
  if (!listed) bad("rework.json is published but not listed in manifest.json");
  let register = null;
  try {
    register = JSON.parse(fs.readFileSync(reworkPath, "utf8"));
  } catch (error) {
    bad(`rework.json does not parse: ${error.message}`);
  }
  if (register && register.schema !== "conveyor-rework/v1") {
    bad(`rework.json schema is ${JSON.stringify(register.schema)}, expected "conveyor-rework/v1"`);
  }
  if (register && !Array.isArray(register.packages)) {
    bad("rework.json carries no packages array");
  }
  const text = fs.readFileSync(snapshotJs, "utf8");
  try {
    const payload = JSON.parse(
      text.replace(/^window\.CONVEYOR_SNAPSHOT = /, "").replace(/;\s*$/, "")
    );
    if (!payload.rework) {
      bad("snapshot.js carries no rework section while rework.json is published");
    } else if (JSON.stringify(payload.rework) !== JSON.stringify(register)) {
      bad("snapshot.js.rework differs from data/rework.json");
    } else {
      ok(`rework register matches the payload (${(register.packages || []).length} packages)`);
    }
  } catch (error) {
    bad(`snapshot.js rework comparison failed: ${error.message}`);
  }
}

// A pack published from the committed snapshot carries the register as its own generated global
// (`data/rework.js`), because `snapshot.js` and the manifest are written only by the live
// `--conformance` snapshot. The record and the register are published together: a record without
// its register would render every absent artefact as a dead end.
const reworkJsPath = path.join(dataDir, "rework.js");
if (fs.existsSync(standardsPath) && !fs.existsSync(reworkJsPath)) {
  bad("standards.json is published but data/rework.js is absent; the register must travel with it");
}
if (fs.existsSync(reworkJsPath)) {
  let register = null;
  try {
    register = JSON.parse(
      fs
        .readFileSync(reworkJsPath, "utf8")
        .replace(/^window\.CONVEYOR_REWORK = /, "")
        .replace(/;\s*$/, ""),
    );
    ok(`data/rework.js parses (${(register.packages || []).length} packages)`);
  } catch (error) {
    bad(`data/rework.js does not parse: ${error.message}`);
  }
  if (register) {
    if (register.schema !== "conveyor-rework/v1") {
      bad(`data/rework.js schema is ${JSON.stringify(register.schema)}, expected "conveyor-rework/v1"`);
    }
    if (!Array.isArray(register.packages)) bad("data/rework.js carries no packages array");
    // Compare content, not key order: the live publish writes rework.json through the Rust
    // snapshot and the generator writes rework.js and the evidence ledger with sorted keys.
    const canonical = (value) => {
      if (Array.isArray(value)) return `[${value.map(canonical).join(",")}]`;
      if (value && typeof value === "object") {
        return `{${Object.keys(value)
          .sort()
          .map((key) => `${JSON.stringify(key)}:${canonical(value[key])}`)
          .join(",")}}`;
      }
      return JSON.stringify(value);
    };
    // The canonical register for this snapshot is the evidence ledger. A global that only has to
    // carry a schema and an array would let an emptied register pass while every unresolved
    // artefact still names a package that no longer exists.
    const evidenceRegister = path.resolve(__dirname, "..", "..", "evidence", "rework-register.json");
    if (fs.existsSync(evidenceRegister)) {
      try {
        const canonicalRegister = JSON.parse(fs.readFileSync(evidenceRegister, "utf8"));
        if (canonical(register) !== canonical(canonicalRegister)) {
          bad("data/rework.js differs from docs/evidence/rework-register.json");
        } else {
          ok("data/rework.js matches the canonical register ledger");
        }
      } catch (error) {
        bad(`docs/evidence/rework-register.json does not parse: ${error.message}`);
      }
    } else if (!fs.existsSync(reworkPath)) {
      bad("data/rework.js is published with no canonical register at docs/evidence/rework-register.json");
    }
    if (fs.existsSync(reworkPath)) {
      try {
        const published = JSON.parse(fs.readFileSync(reworkPath, "utf8"));
        if (canonical(published) !== canonical(register)) {
          bad("data/rework.js differs from data/rework.json");
        } else {
          ok("data/rework.js matches the published register");
        }
      } catch (error) {
        bad(`data/rework.json does not parse: ${error.message}`);
      }
    }
  }
}

// The declared-vs-evidenced output register (#756 P2). The snapshot writes the file, lists it in
// the manifest, and embeds the same object in snapshot.js; a pack that carries one and not the
// other is a broken publish. The standalone `.js` wrapper, when present, must carry the same
// content as the `.json`.
const registerPath = path.join(dataDir, "register.json");
const registerJsPath = path.join(dataDir, "register.js");
if (!fs.existsSync(registerPath)) {
  ok("register.json is absent (no publish has written the output register yet)");
} else {
  if (!(manifest.files || []).some((file) => file.path === "register.json")) {
    bad("register.json is published but not listed in manifest.json");
  }
  let register = null;
  try {
    register = JSON.parse(fs.readFileSync(registerPath, "utf8"));
  } catch (error) {
    bad(`register.json does not parse: ${error.message}`);
  }
  if (register) {
    if (register.schema !== "design-snapshot/v1") {
      bad(`register.json schema is ${JSON.stringify(register.schema)}`);
    }
    if (!Array.isArray(register.projects)) bad("register.json carries no projects array");
    if (typeof register.standard_version !== "number") {
      bad("register.json has no standard_version");
    }
    if (!register.totals || typeof register.totals !== "object") {
      bad("register.json has no totals");
    }
    try {
      const payload = JSON.parse(
        fs
          .readFileSync(snapshotJs, "utf8")
          .replace(/^window\.CONVEYOR_SNAPSHOT = /, "")
          .replace(/;\s*$/, ""),
      );
      if (!payload.register) {
        bad("snapshot.js carries no register section while register.json is published");
      } else if (JSON.stringify(payload.register) !== JSON.stringify(register)) {
        bad("snapshot.js.register differs from data/register.json");
      } else {
        ok(`output register matches the payload (${(register.projects || []).length} projects)`);
      }
    } catch (error) {
      bad(`snapshot.js register comparison failed: ${error.message}`);
    }
  }
  if (fs.existsSync(registerJsPath)) {
    try {
      const wrapper = JSON.parse(
        fs
          .readFileSync(registerJsPath, "utf8")
          .replace(/^window\.CONVEYOR_REGISTER = /, "")
          .replace(/;\s*$/, ""),
      );
      if (JSON.stringify(wrapper) !== JSON.stringify(register)) {
        bad("data/register.js differs from data/register.json");
      } else {
        ok("data/register.js matches data/register.json");
      }
    } catch (error) {
      bad(`data/register.js does not parse: ${error.message}`);
    }
  }
}

// #2423 P1: the recorded proof certificates. A row carries its subject, specification digest,
// theorem, verdict, trust, link grade, link evidence and certificate digest — never the Lean
// source or canonical facts body, which stay out of the public pack.
const proofsPath = path.join(dataDir, "proofs.json");
if (fs.existsSync(proofsPath)) {
  if (!(manifest.files || []).some((file) => file.path === "proofs.json")) {
    bad("proofs.json is published but not listed in manifest.json");
  }
  let proofs = null;
  try {
    proofs = JSON.parse(fs.readFileSync(proofsPath, "utf8"));
    ok("proofs.json parses");
  } catch (error) {
    bad(`proofs.json does not parse: ${error.message}`);
  }
  if (proofs) {
    if (proofs.schema !== "design-snapshot/v1") {
      bad(`proofs.json schema is ${JSON.stringify(proofs.schema)}`);
    }
    const certificates = Array.isArray(proofs.certificates) ? proofs.certificates : null;
    if (!certificates) {
      bad("proofs.json carries no certificates array");
    } else {
      const REQUIRED = [
        "subject_type",
        "subject_id",
        "spec_name",
        "spec_sha256",
        "theorem",
        "verdict",
        "trust",
        "link_grade",
        "link",
        "certificate_sha256",
        "created_at",
      ];
      let problems = 0;
      for (const row of certificates) {
        for (const key of REQUIRED) {
          if (!(key in row)) {
            problems += 1;
            bad(`proofs.json certificate is missing ${key}`);
          }
        }
        for (const forbidden of ["lean_source", "facts_canonical"]) {
          if (forbidden in row) {
            problems += 1;
            bad(`proofs.json certificate carries the ${forbidden} body`);
          }
        }
        if (!/^[0-9a-f]{64}$/.test(String(row.certificate_sha256 || ""))) {
          problems += 1;
          bad("proofs.json certificate digest is not a sha256");
        }
      }
      if (problems === 0) {
        ok(`proofs.json carries ${certificates.length} certificate(s) with grade, link and digest`);
      }
    }
  }
}

// #2423 P2: the extraction index derived from the committed proof manifests. An extraction is a
// proved scenario with its source manifest; a gap is an unproved one with its reason, and a gap
// may never also appear as an extraction (that would render "not proved" as "proved").
const extractionPath = path.join(dataDir, "extraction.json");
if (fs.existsSync(extractionPath)) {
  if (!(manifest.files || []).some((file) => file.path === "extraction.json")) {
    bad("extraction.json is published but not listed in manifest.json");
  }
  let index = null;
  try {
    index = JSON.parse(fs.readFileSync(extractionPath, "utf8"));
    ok("extraction.json parses");
  } catch (error) {
    bad(`extraction.json does not parse: ${error.message}`);
  }
  if (index) {
    if (index.schema !== "conveyor-extraction/v1") {
      bad(`extraction.json schema is ${JSON.stringify(index.schema)}`);
    }
    const extractions = Array.isArray(index.extractions) ? index.extractions : null;
    const gaps = Array.isArray(index.gaps) ? index.gaps : null;
    if (!extractions) bad("extraction.json carries no extractions array");
    if (!gaps) bad("extraction.json carries no gaps array");
    if (extractions && gaps) {
      const KEYS = [
        "verify",
        "theorem",
        "statement",
        "link",
        "grade",
        "evidence_command",
        "lean_sha256",
        "extracted_sha256",
        "source",
      ];
      let problems = 0;
      for (const row of extractions) {
        for (const key of KEYS) {
          if (!(key in row)) {
            problems += 1;
            bad(`extraction.json extraction is missing ${key}`);
          }
        }
      }
      const proven = new Set(extractions.map((row) => row.verify));
      for (const gap of gaps) {
        if (!("verify" in gap) || !("reason" in gap) || !("source" in gap)) {
          problems += 1;
          bad("extraction.json gap names no verify, reason and source");
        }
        if (proven.has(gap.verify)) {
          problems += 1;
          bad(`extraction.json gap ${gap.verify} is also published as an extraction`);
        }
      }
      if (problems === 0) {
        ok(`extraction.json carries ${extractions.length} extraction(s) and ${gaps.length} named gap(s)`);
      }
    }
  }
}

// #2983: the compliance domain's snapshot section and the board decisions exported beside the
// architecture rows. Each is a named section with explicit arrays; a section that is present
// must be manifest-hashed and carry every array its consumer reads.
const compliancePath = path.join(dataDir, "compliance.json");
if (fs.existsSync(compliancePath)) {
  if (!(manifest.files || []).some((file) => file.path === "compliance.json")) {
    bad("compliance.json is published but not listed in manifest.json");
  }
  let compliance = null;
  try {
    compliance = JSON.parse(fs.readFileSync(compliancePath, "utf8"));
    ok("compliance.json parses");
  } catch (error) {
    bad(`compliance.json does not parse: ${error.message}`);
  }
  if (compliance) {
    if (compliance.schema !== "design-snapshot/v1") {
      bad(`compliance.json schema is ${JSON.stringify(compliance.schema)}`);
    }
    const arrays = [
      "obligations",
      "controls",
      "control_obligations",
      "assessments",
      "control_tests",
      "findings",
      "capa_actions",
      "exceptions",
    ];
    const missing = arrays.filter((key) => !Array.isArray(compliance[key]));
    if (missing.length) {
      bad(`compliance.json is missing array(s): ${missing.join(", ")}`);
    } else {
      ok(
        `compliance.json carries ${compliance.obligations.length} obligation(s), ` +
          `${compliance.controls.length} control(s), ${compliance.findings.length} finding(s), ` +
          `${compliance.exceptions.length} exception(s)`,
      );
    }
  }
}

const architecturePath = path.join(dataDir, "architecture.json");
if (fs.existsSync(architecturePath)) {
  if (!(manifest.files || []).some((file) => file.path === "architecture.json")) {
    bad("architecture.json is published but not listed in manifest.json");
  }
  try {
    const architecture = JSON.parse(fs.readFileSync(architecturePath, "utf8"));
    if (architecture.board_decisions === undefined) {
      // The published pack may predate the #2983 snapshot export; the new exporter always
      // writes the array (crates/store/src/snapshot.rs), and the api/post-deploy check asserts it.
      ok("architecture.json is a pre-#2983 snapshot without board_decisions (accepted)");
    } else if (!Array.isArray(architecture.board_decisions)) {
      bad("architecture.json board_decisions is not an array");
    } else {
      ok(`architecture.json carries ${architecture.board_decisions.length} board decision(s)`);
    }
  } catch (error) {
    bad(`architecture.json does not parse: ${error.message}`);
  }
}

const secretsPath = path.join(dataDir, "secrets.json");if (fs.existsSync(secretsPath)) {
  const secrets = JSON.parse(fs.readFileSync(secretsPath, "utf8"));
  const allowed = new Set(["count", "scopes", "last_rotated_at"]);
  let stray = 0;
  for (const key of Object.keys(secrets.secrets || {})) {
    if (!allowed.has(key)) {
      stray += 1;
      bad(`secrets.json carries a forbidden field ${key}`);
    }
  }
  if (stray === 0) ok("secrets.json carries count/scope metadata only");
} else {
  bad("secrets.json is absent while data/ exists");
}

// Every published string is scanned, not just the card bodies.
for (const file of manifest.files || []) {
  const target = path.join(dataDir, file.path);
  if (!fs.existsSync(target)) continue;
  const text = fs.readFileSync(target, "utf8");
  if (EMAIL.test(text)) bad(`${file.path} carries an email address`);
  if (TOKEN.test(text)) bad(`${file.path} carries a credential-shaped string`);
  if (IP.test(text)) bad(`${file.path} carries an IP address`);
  if (HOME_PATH.test(text)) bad(`${file.path} carries a home-directory path`);
}
if (failures.length === 0) ok("no email, credential, IP or home path in any file");

const issuesPath = path.join(dataDir, "issues.json");
if (fs.existsSync(issuesPath)) {
  // SPEC_V2 §5.8 (D69): a unit row publishes its four typed artefacts — the story, the Gherkin
  // scenarios, the six INVEST rows and the DoD rows. The shape is exact so the public view never
  // has to guess at a key or a type; the body/author ban above is unchanged.
  const READINESS_KEYS = ["schema", "story", "scenarios", "invest", "dod"];
  // conveyor#2512 adds the per-scenario proof route (`routes`); rows refreshed before it omit the
  // key, so the detail shape accepts exactly the five-key or the six-key set and validates both.
  const READINESS_ROUTE_KEYS = ["schema", "story", "scenarios", "invest", "dod", "routes"];
  const ROUTE_KEYS = ["id", "route"];
  const ROUTE_REFUSED_KEYS = ["id", "route", "reason"];
  const SCENARIO_KEYS = ["key", "name", "part", "given", "when", "then"];
  const INVEST_KEYS = ["criterion", "evidence", "met"];
  const DOD_KEYS = ["scenario", "evidence", "evidenced"];
  // conveyor#2512 carries the row's `Verify` command on the row too; older rows omit it.
  // conveyor#3575's Verify-column template also records `verify_column` on the row
  // (`scripts/ci/issue_contract.py`), so the row may carry it as a boolean; rows without it
  // stay valid.
  const DOD_VERIFY_KEYS = ["scenario", "evidence", "evidenced", "verify"];
  const DOD_VERIFY_COLUMN_KEYS = ["scenario", "evidence", "evidenced", "verify", "verify_column"];
  const INVEST_CRITERIA = [
    "Independent",
    "Negotiable",
    "Valuable",
    "Estimable",
    "Small",
    "Testable",
  ];
  const isObject = (value) =>
    !!value && typeof value === "object" && !Array.isArray(value);
  const exactKeys = (value, expected) =>
    isObject(value) &&
    Object.keys(value).sort().join(",") === [...expected].sort().join(",");
  const stringList = (value) =>
    Array.isArray(value) && value.every((item) => typeof item === "string");
  const detailText = (value, out) => {
    if (typeof value === "string") out.push(value);
    else if (Array.isArray(value)) value.forEach((item) => detailText(item, out));
    else if (isObject(value)) Object.values(value).forEach((item) => detailText(item, out));
    return out;
  };
  // The previous fixed-vocabulary summary, still valid for a row the automated refresh has not
  // rewritten yet. Both shapes are checked exactly; the view accepts either and never guesses.
  const SUMMARY_KEYS = ["schema", "story", "parts", "scenarios", "verified", "dor", "dod"];
  const DOR_KEYS = ["independent", "negotiable", "valuable", "estimable", "small", "testable"];
  const DOD_COUNT_KEYS = ["rows", "evidenced"];
  const countOk = (value) => Number.isInteger(value) && value >= 0;
  const summaryProblems = (readiness) => {
    if (!exactKeys(readiness, SUMMARY_KEYS)) {
      return [
        `readiness key set is ${isObject(readiness) ? Object.keys(readiness).sort().join(",") || "(none)" : typeof readiness}, expected ${SUMMARY_KEYS.join(",")}`,
      ];
    }
    const problems = [];
    if (typeof readiness.story !== "boolean") {
      problems.push("readiness.story is not a boolean");
    }
    for (const key of ["parts", "scenarios", "verified"]) {
      if (!countOk(readiness[key])) {
        problems.push(`readiness.${key} is not a non-negative integer`);
      }
    }
    if (!exactKeys(readiness.dor, DOR_KEYS)) {
      problems.push("readiness.dor key set is not the six criteria");
    } else {
      for (const key of DOR_KEYS) {
        if (typeof readiness.dor[key] !== "boolean") {
          problems.push(`readiness.dor.${key} is not a boolean`);
        }
      }
    }
    if (!exactKeys(readiness.dod, DOD_COUNT_KEYS)) {
      problems.push("readiness.dod key set is not rows,evidenced");
    } else {
      for (const key of DOD_COUNT_KEYS) {
        if (!countOk(readiness.dod[key])) {
          problems.push(`readiness.dod.${key} is not a non-negative integer`);
        }
      }
    }
    return problems;
  };
  const detailProblems = (readiness) => {
    if (!exactKeys(readiness, READINESS_KEYS) && !exactKeys(readiness, READINESS_ROUTE_KEYS)) {
      return [
        `readiness key set is ${isObject(readiness) ? Object.keys(readiness).sort().join(",") || "(none)" : typeof readiness}, expected ${READINESS_KEYS.join(",")} (routes optional)`,
      ];
    }
    const problems = [];
    if (typeof readiness.story !== "string") {
      problems.push("readiness.story is not a string");
    }
    if (!Array.isArray(readiness.scenarios)) {
      problems.push("readiness.scenarios is not an array");
    } else {
      readiness.scenarios.forEach((scenario, index) => {
        const at = `readiness.scenarios[${index}]`;
        if (!exactKeys(scenario, SCENARIO_KEYS)) {
          problems.push(`${at} key set is not ${SCENARIO_KEYS.join(",")}`);
          return;
        }
        for (const key of ["key", "name", "part"]) {
          if (typeof scenario[key] !== "string") problems.push(`${at}.${key} is not a string`);
        }
        for (const key of ["given", "when", "then"]) {
          if (!stringList(scenario[key])) problems.push(`${at}.${key} is not a string list`);
        }
      });
    }
    if (!Array.isArray(readiness.invest) || readiness.invest.length !== 6) {
      problems.push("readiness.invest is not the six INVEST rows");
    } else {
      readiness.invest.forEach((row, index) => {
        const at = `readiness.invest[${index}]`;
        if (!exactKeys(row, INVEST_KEYS)) {
          problems.push(`${at} key set is not ${INVEST_KEYS.join(",")}`);
          return;
        }
        if (row.criterion !== INVEST_CRITERIA[index]) {
          problems.push(`${at}.criterion is not ${INVEST_CRITERIA[index]}`);
        }
        if (typeof row.evidence !== "string") problems.push(`${at}.evidence is not a string`);
        if (typeof row.met !== "boolean") problems.push(`${at}.met is not a boolean`);
      });
    }
    if (!Array.isArray(readiness.dod)) {
      problems.push("readiness.dod is not an array");
    } else {
      readiness.dod.forEach((row, index) => {
        const at = `readiness.dod[${index}]`;
        if (
          !exactKeys(row, DOD_KEYS) &&
          !exactKeys(row, DOD_VERIFY_KEYS) &&
          !exactKeys(row, DOD_VERIFY_COLUMN_KEYS)
        ) {
          problems.push(`${at} key set is not ${DOD_KEYS.join(",")}`);
          return;
        }
        for (const key of ["scenario", "evidence"]) {
          if (typeof row[key] !== "string") problems.push(`${at}.${key} is not a string`);
        }
        if (typeof row.evidenced !== "boolean") problems.push(`${at}.evidenced is not a boolean`);
        if ("verify" in row && typeof row.verify !== "string") {
          problems.push(`${at}.verify is not a string`);
        }
        if ("verify_column" in row && typeof row.verify_column !== "boolean") {
          problems.push(`${at}.verify_column is not a boolean`);
        }
      });
    }
    if ("routes" in readiness) {
      if (!Array.isArray(readiness.routes)) {
        problems.push("readiness.routes is not an array");
      } else {
        readiness.routes.forEach((row, index) => {
          const at = `readiness.routes[${index}]`;
          if (!exactKeys(row, ROUTE_KEYS) && !exactKeys(row, ROUTE_REFUSED_KEYS)) {
            problems.push(`${at} key set is not ${ROUTE_KEYS.join(",")}`);
            return;
          }
          for (const key of ["id", "route"]) {
            if (typeof row[key] !== "string") problems.push(`${at}.${key} is not a string`);
          }
          if ("reason" in row && typeof row.reason !== "string") {
            problems.push(`${at}.reason is not a string`);
          }
        });
      }
    }
    // The same redaction the title carries: a home path, an email, a credential or an IP shape
    // must not ride in the artefacts either.
    for (const text of detailText(readiness, [])) {
      if (EMAIL.test(text) || TOKEN.test(text) || IP.test(text) || HOME_PATH.test(text)) {
        problems.push("a readiness string is not redacted");
        break;
      }
    }
    return problems;
  };
  const readinessProblems = (readiness) => {
    if (!isObject(readiness)) return ["readiness is not an object"];
    if (readiness.schema === "unit-readiness-detail/v1") return detailProblems(readiness);
    if (readiness.schema === "unit-readiness/v1") return summaryProblems(readiness);
    return [
      `readiness.schema is ${readiness.schema === undefined ? "absent" : String(readiness.schema)}`,
    ];
  };
  let issues;
  try {
    issues = JSON.parse(fs.readFileSync(issuesPath, "utf8"));
  } catch (error) {
    bad(`issues.json does not parse: ${error.message}`);
  }
  let leaked = 0;
  let readinessBad = 0;
  let unitRows = 0;
  for (const issue of (issues && issues.issues) || []) {
    for (const forbidden of ["body", "author"]) {
      if (Object.prototype.hasOwnProperty.call(issue, forbidden)) {
        leaked += 1;
        bad(`issues.json carries a ${forbidden} for #${issue.number}`);
      }
    }
    const title = String(issue.title || "");
    if (EMAIL.test(title) || TOKEN.test(title) || IP.test(title) || HOME_PATH.test(title)) {
      bad(`issues.json title #${issue.number} is not redacted`);
    }
    const isUnit = (issue.labels || []).some(
      (label) => label && label.name === "unit",
    );
    if (!isUnit) {
      if (Object.prototype.hasOwnProperty.call(issue, "readiness")) {
        readinessBad += 1;
        bad(`issues.json #${issue.number} carries readiness but is not a unit row`);
      }
      continue;
    }
    unitRows += 1;
    if (!Object.prototype.hasOwnProperty.call(issue, "readiness")) {
      readinessBad += 1;
      bad(`issues.json #${issue.number} is a unit row without readiness`);
      continue;
    }
    for (const problem of readinessProblems(issue.readiness)) {
      readinessBad += 1;
      bad(`issues.json #${issue.number} ${problem}`);
    }
  }
  if (leaked === 0) ok("issues.json carries no bodies or authors");
  if (readinessBad === 0) {
    ok(`issues.json readiness is exact on ${unitRows} unit row(s) and absent elsewhere`);
  }
}

const organisationPath = path.join(dataDir, "organisation.json");
if (fs.existsSync(organisationPath)) {
  let organisation;
  try {
    organisation = JSON.parse(fs.readFileSync(organisationPath, "utf8"));
  } catch (error) {
    bad(`organisation.json does not parse: ${error.message}`);
  }
  if (organisation) {
    const arrays = ["industries", "departments", "jobs", "releases", "bindings"];
    const missing = arrays.filter((key) => !Array.isArray(organisation[key]));
    if (missing.length) {
      bad(`organisation.json is missing array(s): ${missing.join(", ")}`);
    } else {
      const { industries, departments, jobs, releases, bindings } = organisation;
      const jobIds = new Set(jobs.map((job) => job.id));
      const releaseHashes = new Set(releases.map((release) => release.release_hash));
      const badStatus = (row, allowed) => !allowed.includes(row.status);
      const jobProblems = jobs.filter(
        (job) => !job.key || !job.name || badStatus(job, ["draft", "active", "retired"]),
      );
      const releaseProblems = releases.filter(
        (release) =>
          !/^[0-9a-f]{64}$/.test(String(release.release_hash || "")) ||
          !jobIds.has(release.job_id) ||
          badStatus(release, ["published", "retired"]),
      );
      const bindingProblems = bindings.filter(
        (binding) =>
          !binding.executor_kind ||
          !jobIds.has(binding.job_id) ||
          !releaseHashes.has(binding.release_hash) ||
          badStatus(binding, ["draft", "active", "retired"]),
      );
      if (jobProblems.length) bad(`${jobProblems.length} job row(s) are missing a key/title/status`);
      if (releaseProblems.length) bad(`${releaseProblems.length} release row(s) are malformed or orphaned`);
      if (bindingProblems.length) bad(`${bindingProblems.length} binding row(s) are malformed or orphaned`);
      if (!jobProblems.length && !releaseProblems.length && !bindingProblems.length) {
        ok(
          `organisation: ${industries.length} industries / ${departments.length} departments / ` +
            `${jobs.length} jobs / ${releases.length} releases / ${bindings.length} bindings`,
        );
      }
    }
  }
} else {
  bad("organisation.json is absent while data/ exists");
}

const studioPath = path.join(root, "studio.html");
if (fs.existsSync(studioPath)) {
  const html = fs.readFileSync(studioPath, "utf8");
  const dataAt = html.indexOf('src="data/snapshot.js"');
  const v2At = html.indexOf('src="v2.js"');
  if (dataAt === -1) {
    bad("studio.html does not load data/snapshot.js");
  } else if (v2At === -1 || dataAt > v2At) {
    bad("studio.html must load data/snapshot.js before v2.js");
  } else {
    ok("studio.html loads data/snapshot.js before v2.js");
  }
  // The standards record is a public data file too; the view's rail reads it without a fetch.
  const standardsAt = html.indexOf('src="data/standards.js"');
  const standardAt = html.indexOf('src="data/output-standard.js"');
  const deliveryAt = html.indexOf('src="delivery.js"');
  if (standardsAt === -1) {
    bad("studio.html does not load data/standards.js");
  } else if (standardAt === -1 || standardsAt < standardAt) {
    bad("studio.html must load data/standards.js after data/output-standard.js");
  } else if (deliveryAt !== -1 && standardsAt > deliveryAt) {
    bad("studio.html must load data/standards.js before delivery.js");
  } else {
    ok("studio.html loads data/standards.js before delivery.js");
  }
  // The register is a generated global of the pack, read before the view that renders its rails.
  const reworkAt = html.indexOf('src="data/rework.js"');
  if (reworkAt === -1) {
    bad("studio.html does not load data/rework.js");
  } else if (deliveryAt === -1 || reworkAt > deliveryAt) {
    bad("studio.html must load data/rework.js before delivery.js");
  } else {
    ok("studio.html loads data/rework.js before delivery.js");
  }
}

report();

function report() {
  for (const line of checks) console.log(line);
  if (failures.length) {
    console.error(`\ncheck-data: ${failures.length} failure(s)`);
    process.exit(1);
  }
  console.log(`\ncheck-data: ${checks.length} checks passed`);
}
