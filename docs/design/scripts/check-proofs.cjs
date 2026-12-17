#!/usr/bin/env node
/*
 * check-proofs.cjs — the studio Proofs destination (#3026, PROOFSTUDIO.1–3).
 *
 * The renderer is pure (`window.ProofsPack` in `docs/design/proofs.js`), so this check loads it
 * with a stubbed window and drives fixtures: certificate fields and newest-first order, named
 * gaps kept in a separate section and never rendered as proofs, the honest empty state, and the
 * studio wiring (`studio.html` loads proofs.js before v2.js; v2.js routes, titles and lists
 * Proofs in both sidebars and PUBLIC_PAGES; studio.js's CONSOLE_PAGES map carries "proofs").
 *
 * Run: node docs/design/scripts/check-proofs.cjs
 */
"use strict";

const fs = require("node:fs");
const path = require("node:path");

const ROOT = path.resolve(__dirname, "..", "..", "..");
const DESIGN = path.join(ROOT, "docs", "design");

global.window = {};
require(path.join(DESIGN, "proofs.js"));
const P = global.window.ProofsPack;

const failures = [];
const ok = (label) => console.log(`ok   ${label}`);
const bad = (label) => {
  failures.push(label);
  console.log(`FAIL ${label}`);
};
const has = (haystack, needle, label) => {
  if (String(haystack).includes(needle)) ok(label);
  else bad(`${label}: missing ${JSON.stringify(needle)}`);
};
const lacks = (haystack, needle, label) => {
  if (!String(haystack).includes(needle)) ok(label);
  else bad(`${label}: unexpected ${JSON.stringify(needle)}`);
};
const exists = (value, label) => {
  if (value) ok(label);
  else bad(label);
};

if (!P) {
  bad("docs/design/proofs.js did not export window.ProofsPack");
  process.exit(1);
}

/* ------------------------------------------------- PROOFSTUDIO.1 fixtures */
const older = {
  theorem: "unit_programme_ok",
  verdict: "proven",
  link_grade: "assumed",
  trust: "kernel",
  subject_type: "programme",
  subject_id: "69d2f92d-b9a3-522b-89c7-8f2c742ccc20",
  spec_name: "docs/plans/03-DELIVERY.md",
  spec_sha256: "9e09ca552c2a5af96ba713f72fe1b44333510dba3fb22d685fb5473eeb8daefc",
  created_at: "2026-12-08T10:50:37.772970+00:00",
  link: {},
  certificate_sha256: "d6dcf18b0c86363d642447b4388d49651bdbfc7b01c90d78221698565f8e06dd",
};
const newer = {
  theorem: "approval_decide_separation",
  verdict: "proven",
  link_grade: "extracted",
  trust: "kernel",
  subject_type: "unit",
  subject_id: "11111111-2222-3333-4444-555555555555",
  spec_name: "docs/plans/architecture/AS-08-project-lifecycle-and-pm.md",
  spec_sha256: "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
  created_at: "2026-12-16T09:00:00+00:00",
  link: { grade: "extracted", route: "svc-08.2" },
  certificate_sha256: "bbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbbb",
};
const gap = {
  classification: "policy_gap",
  subject: "unit-1234",
  reason: "required proof policy has no certificate",
};

const withData = P.renderProofs([older, newer], [gap], "2026-12-16T22:26:36.728977+00:00");
const certStart = withData.indexOf('data-proofs-panel="certificates"');
const gapStart = withData.indexOf('data-proofs-panel="gaps"');
const certSection = withData.slice(certStart, gapStart);
const gapSection = withData.slice(gapStart);

exists(certStart >= 0 && gapStart > certStart, "the certificate panel precedes the named-gaps panel");
has(certSection, "data-proofs-certificates", "the certificate panel carries the certificates table");
has(certSection, "data-proof-theorem=\"approval_decide_separation\"", "a certificate row names its theorem");
has(certSection, "data-proof-theorem=\"unit_programme_ok\"", "the second certificate row is rendered");
if (
  certSection.indexOf("approval_decide_separation") >= 0 &&
  certSection.indexOf("approval_decide_separation") < certSection.indexOf("unit_programme_ok")
) {
  ok("certificates are listed newest first");
} else {
  bad("certificates are not listed newest first");
}
for (const value of [
  "proven",
  "extracted",
  "kernel",
  "unit",
  "11111111-2222-3333-4444-555555555555",
  "docs/plans/architecture/AS-08-project-lifecycle-and-pm.md",
  "aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa",
  "2026-12-16T09:00:00+00:00",
  "2026-12-08T10:50:37.772970+00:00",
  "programme",
  "69d2f92d-b9a3-522b-89c7-8f2c742ccc20",
  "docs/plans/03-DELIVERY.md",
  "9e09ca552c2a5af96ba713f72fe1b44333510dba3fb22d685fb5473eeb8daefc",
]) {
  has(certSection, value, `the certificate table renders ${value}`);
}
has(certSection, "&quot;route&quot;:&quot;svc-08.2&quot;", "the certificate table renders the link evidence");
has(certSection, "—", "an empty link renders as an em dash, not an invented link");
has(gapSection, "data-proofs-gaps", "a named gap is rendered in the separate gaps table");
has(gapSection, "data-named-gap=\"unit-1234\"", "the named gap row names its subject");
has(gapSection, "policy_gap", "the named gap row renders its classification");
has(gapSection, "required proof policy has no certificate", "the named gap row renders its reason");
has(gapSection, "Named gaps are not proofs", "the gaps panel states a gap is never a proof");
lacks(gapSection, "data-proof-theorem", "the gaps panel never renders a proof certificate row");
lacks(certSection, "policy_gap", "the certificate table never renders a named gap");
lacks(certSection, "unit-1234", "the certificate table never renders a gap subject");
has(withData, "generated 2026-12-16T22:26:36.728977+00:00", "the page shows the snapshot generation time");

const noGaps = P.renderProofs([older], [], "");
has(noGaps, "data-proofs-gaps-empty", "an empty gaps list renders the honest empty gaps note");
lacks(noGaps, "data-named-gap=", "an empty gaps list renders no gap rows");

const empty = P.renderProofs([], [], "");
has(empty, "data-proofs-empty", "an empty certificate list renders the honest empty state");
lacks(empty, "data-proofs-certificates", "the empty state renders no certificate table");
lacks(empty, "data-proof-theorem", "the empty state invents no certificate");

const onlyGaps = P.renderProofs([], [gap], "");
has(onlyGaps, "data-proofs-empty", "a gaps-only page still shows the empty certificates state");
has(onlyGaps, "data-named-gap=\"unit-1234\"", "a gaps-only page still renders its named gap");
has(onlyGaps, "Named gaps are not proofs", "a gaps-only page keeps the not-a-proof note");

// The published extraction index's gap shape is `kind`/`verify`/`reason`/`source`; the subject
// cell falls back to the verify id and the classification uses the kind, never a blank row.
const extractionGap = {
  kind: "extraction-wall",
  verify: "svc-01.1",
  reason: "Implemented: the named test asserts the write only partially",
  source: "docs/plans/architecture/services/AS-01-portfolio-and-in-flight.md",
};
const extractionHtml = P.renderProofs([], [extractionGap], "");
has(extractionHtml, 'data-named-gap="svc-01.1"', "an extraction-index gap names its verify id as subject");
has(extractionHtml, "extraction-wall", "an extraction-index gap renders its kind");
has(extractionHtml, "the named test asserts the write only partially", "an extraction-index gap renders its reason");
has(extractionHtml, "Named gaps are not proofs", "an extraction-index gap keeps the not-a-proof note");

/* ------------------------------------------------- PROOFSTUDIO.2 wiring */
const html = fs.readFileSync(path.join(DESIGN, "studio.html"), "utf8");
const iProofs = html.indexOf('src="proofs.js"');
const iV2 = html.indexOf('src="v2.js"');
if (iProofs >= 0 && iV2 >= 0 && iProofs < iV2) {
  ok("studio.html loads proofs.js before v2.js");
} else {
  bad("studio.html does not load proofs.js before v2.js");
}

const v2 = fs.readFileSync(path.join(DESIGN, "v2.js"), "utf8");
has(v2, "function proofsPage()", "v2.js defines the Proofs page");
has(v2, "window.ProofsPack", "v2.js calls the pure ProofsPack renderer");
has(v2, "proofs: proofsPage,", "v2.js registers the proofs destination");
has(v2, 'proofs: "Proofs",', "v2.js sets the Proofs title");
const publicPages = v2.slice(v2.indexOf("const PUBLIC_PAGES = new Set(["), v2.indexOf("]);", v2.indexOf("const PUBLIC_PAGES = new Set([")));
has(publicPages, '"proofs",', "PUBLIC_PAGES includes proofs");
const navMatches = (v2.match(/N\("proofs", "Proofs", "shield"\)/g) || []).length;
if (navMatches >= 2) ok(`both sidebars link Proofs (${navMatches} links)`);
else bad(`expected Proofs in both sidebars, found ${navMatches} link(s)`);

const studio = fs.readFileSync(path.join(DESIGN, "studio.js"), "utf8");
const consolePages = studio.slice(studio.indexOf("const CONSOLE_PAGES = new Map("), studio.indexOf("].map((page)", studio.indexOf("const CONSOLE_PAGES = new Map(")));
has(consolePages, '"proofs",', "CONSOLE_PAGES carries the proofs hash route");

/* ------------------------------------------------- PROOFSTUDIO.3 harness self */
const harnessPath = path.join(ROOT, "scripts", "ci", "tests", "proof_studio.sh");
exists(fs.existsSync(harnessPath), "scripts/ci/tests/proof_studio.sh exists");
const harness = fs.existsSync(harnessPath) ? fs.readFileSync(harnessPath, "utf8") : "";
has(harness, "node docs/design/scripts/check-proofs.cjs", "the harness runs check-proofs.cjs");
has(harness, "if [ \"$rc\" -ne 0 ]", "the harness fails when check-proofs.cjs exits non-zero");
has(harness, "ok: PROOFSTUDIO.1", "the harness prints ok: PROOFSTUDIO.1 on pass");
has(harness, "ok: PROOFSTUDIO.2", "the harness prints ok: PROOFSTUDIO.2 on pass");
has(harness, "ok: PROOFSTUDIO.3", "the harness prints ok: PROOFSTUDIO.3 on pass");

if (failures.length) {
  console.log(`check-proofs: FAILED (${failures.length})`);
  process.exit(1);
}
console.log(`check-proofs: OK — ${failures.length} failures; certificates newest first, named gaps separate, empty state honest, Proofs routed`);
