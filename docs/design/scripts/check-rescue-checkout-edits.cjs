#!/usr/bin/env node
// conveyor#2650 — the shared checkout rescue stays verbatim.
// @verify=RESCUE-1.1
// @verify=RESCUE-1.2
// @verify=RESCUE-2.1
// @verify=RESCUE-3.1
//
// The owner scope statement and four GEMBA-WALK planning documents existed only as
// uncommitted/untracked files in a stale shared checkout; this check pins their exact bytes and
// the re-pinned SPEC_V2 digest, and proves the already-identical evidence page is untouched.
"use strict";

const crypto = require("node:crypto");
const fs = require("node:fs");
const path = require("node:path");
const { execFileSync } = require("node:child_process");

const root = path.resolve(__dirname, "../../..");
let failures = 0;

const ok = (label) => console.log(`ok: ${label}`);
const bad = (label) => {
  failures += 1;
  console.log(`FAIL: ${label}`);
};
const sha256 = (value) => crypto.createHash("sha256").update(value).digest("hex");
const sha256File = (rel) => sha256(fs.readFileSync(path.join(root, rel)));

const SPEC = "docs/SPEC_V2.md";
const TITLE = "# SPEC V2 — conveyor: the organisational operating model";
const BLOCK_SHA = "f2a9b245cc2e18df62e5b83e79e820056fb2d751923b7bbe842a1a62ccc61048";

// RESCUE-1.1 — the owner scope statement is present verbatim after the title.
const specLines = fs.readFileSync(path.join(root, SPEC), "utf8").split("\n");
if (specLines[0] === TITLE) ok("RESCUE-1.1 title line stays first");
else bad("RESCUE-1.1 title line changed");
if (specLines[1] === "") ok("RESCUE-1.1 blank line follows the title");
else bad("RESCUE-1.1 title is not followed by the expected blank line");
const blockText = specLines.slice(2, 17).join("\n") + "\n";
const blockSha = sha256(blockText);
if (blockSha === BLOCK_SHA) {
  ok(`RESCUE-1.1 owner scope statement is verbatim (15 lines, sha256 ${blockSha})`);
} else {
  bad(`RESCUE-1.1 owner scope statement differs: got ${blockSha}, want ${BLOCK_SHA}`);
}
if ((specLines[17] || "").startsWith("**Repo:**")) {
  ok("RESCUE-1.1 metadata still follows the statement");
} else {
  bad("RESCUE-1.1 metadata is not on line 18 after the statement");
}
const specText = specLines.join("\n");
if (
  specText.includes("Movies/nogenticai/agent/") &&
  specText.includes("level 5 (continuously improve based on measurements) by design from day 1.")
) {
  ok("RESCUE-1.1 owner statement markers are present");
} else {
  bad("RESCUE-1.1 owner statement markers are missing");
}

// RESCUE-1.2 — the spec digest pin equals sha256(docs/SPEC_V2.md).
const digest = sha256File(SPEC);
const pinSource = fs.readFileSync(
  path.join(root, "crates/actions/src/proof/programme.rs"),
  "utf8"
);
const pinMatch = pinSource.match(/pub const SPEC_V2_SHA256: &str = "([0-9a-f]+)"/);
const pin = pinMatch ? pinMatch[1] : "";
if (pin && digest === pin) {
  ok(`RESCUE-1.2 SPEC_V2_SHA256 matches sha256(docs/SPEC_V2.md) (${digest})`);
} else {
  bad(`RESCUE-1.2 spec digest pin ${pin} does not match ${digest}`);
}
try {
  execFileSync("bash", ["scripts/ci/tests/bpmn_model_language.sh"], {
    cwd: root,
    stdio: "pipe",
  });
  ok("RESCUE-1.2 the spec digest-pin check passes");
} catch (_error) {
  bad("RESCUE-1.2 scripts/ci/tests/bpmn_model_language.sh failed");
}

// RESCUE-2.1 — the four GEMBA-WALK planning documents exist verbatim.
const rescued = {
  "docs/plans/inception/GEMBA-WALK/bevy-demo-pr-plan.md":
    "e637e90a8a831f9e025e5d23c0315da7ed768ebb90bb3e570f39d38e384d4b93",
  "docs/plans/inception/GEMBA-WALK/bevy-next-session-plan.md":
    "3d51abb104b6725cc5bc981e9681656bd4c7d0e4ef673ed90d8b23bb9f23391e",
  "docs/plans/inception/GEMBA-WALK/bevy-visual-and-interaction-plan.md":
    "acecb32abdbe05781612948fa8ca4ce0658e3dbae08a3eef9105d00618acc912",
  "docs/plans/inception/GEMBA-WALK/bevy-native-sync-decisions-plan.md":
    "07ba5f1e5d45388834cf13e9741e8b041cc7c27e38abd1cbf5e8916f6c1722e8",
};
for (const [rel, want] of Object.entries(rescued)) {
  const abs = path.join(root, rel);
  if (!fs.existsSync(abs)) {
    bad(`RESCUE-2.1 ${rel} is missing`);
    continue;
  }
  const got = sha256File(rel);
  if (got === want) ok(`RESCUE-2.1 ${rel} preserved verbatim (${got})`);
  else bad(`RESCUE-2.1 ${rel} differs: got ${got}, want ${want}`);
}

// RESCUE-3.1 — the evidence page needs no rescue and is untouched.
const EVIDENCE = "docs/design/docs/evidence/2026-11-28-p31-yield.html";
const EXPECTED_EVIDENCE = "f48ff0f8bb94eb61a588f386a2c8acb59bd99892c8f3df79dba144e501bbeeab";
const EXPECTED_BLOB = "5a081eb29f6a74aa2d4d18e452c3d809d9823a39";
let headBlob = "";
try {
  headBlob = execFileSync("git", ["rev-parse", `HEAD:${EVIDENCE}`], {
    cwd: root,
    encoding: "utf8",
    stdio: "pipe",
  }).trim();
} catch (_error) {
  headBlob = "";
}
if (headBlob === EXPECTED_BLOB) {
  ok(`RESCUE-3.1 ${EVIDENCE} blob stays at the baseline origin/main blob (${headBlob})`);
} else {
  bad(`RESCUE-3.1 ${EVIDENCE} blob differs from baseline ${EXPECTED_BLOB} (got ${headBlob})`);
}
const evidenceAbs = path.join(root, EVIDENCE);
if (fs.existsSync(evidenceAbs)) {
  const workSha = sha256File(EVIDENCE);
  if (workSha === EXPECTED_EVIDENCE) {
    ok(`RESCUE-3.1 ${EVIDENCE} working copy is unchanged (${workSha})`);
  } else {
    bad(`RESCUE-3.1 ${EVIDENCE} working copy differs: ${workSha}`);
  }
} else {
  bad(`RESCUE-3.1 ${EVIDENCE} working copy is missing`);
}

if (failures) {
  console.log("rescue_checkout_edits: FAILED");
  process.exit(1);
}
console.log("rescue_checkout_edits: ok (RESCUE-1.1, RESCUE-1.2, RESCUE-2.1, RESCUE-3.1)");
