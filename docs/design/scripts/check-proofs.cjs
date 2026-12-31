#!/usr/bin/env node
/*
 * check-proofs.cjs — the kept proofs data path.
 *
 * The studio's Proofs page was removed with the mock UI; the published proofs record stays
 * (`docs/design/data/proofs.json`). A clean checkout has no data directory and this check is a
 * no-op. When the record is present it must be listed by the manifest, parse, carry its
 * certificates array with the required fields, and keep named gaps as a separate key.
 *
 * Run: node docs/design/scripts/check-proofs.cjs
 */
"use strict";

const fs = require("node:fs");
const path = require("node:path");

const root = path.resolve(__dirname, "..");
const dataDir = path.join(root, "data");
const failures = [];
const ok = (label) => console.log(`ok   ${label}`);
const bad = (label) => {
  failures.push(label);
  console.log(`FAIL ${label}`);
};
const finish = () => {
  if (failures.length) {
    console.log(`\ncheck-proofs: FAILED (${failures.length})`);
    process.exit(1);
  }
  console.log("\ncheck-proofs: OK");
  process.exit(0);
};

if (!fs.existsSync(dataDir)) {
  ok("DESIGN mode: no data/ directory (nothing else to verify)");
  finish();
}

const proofsPath = path.join(dataDir, "proofs.json");
const manifestPath = path.join(dataDir, "manifest.json");
if (!fs.existsSync(proofsPath)) {
  ok("DESIGN mode: no proofs.json snapshot yet");
  finish();
}

if (fs.existsSync(manifestPath)) {
  try {
    const manifest = JSON.parse(fs.readFileSync(manifestPath, "utf8"));
    if ((manifest.files || []).some((file) => file.path === "proofs.json")) {
      ok("proofs.json is listed in manifest.json");
    } else {
      bad("proofs.json is published but not listed in manifest.json");
    }
  } catch (error) {
    bad(`manifest.json does not parse: ${error.message}`);
  }
}

let proofs;
try {
  proofs = JSON.parse(fs.readFileSync(proofsPath, "utf8"));
  ok("proofs.json parses");
} catch (error) {
  bad(`proofs.json does not parse: ${error.message}`);
  finish();
}

const certificates = Array.isArray(proofs.certificates) ? proofs.certificates : null;
if (!certificates) {
  bad("proofs.json carries no certificates array");
  finish();
}
ok(`proofs.json carries ${certificates.length} certificate(s)`);

for (const [index, cert] of certificates.entries()) {
  if (typeof cert !== "object" || cert === null) {
    bad(`certificate ${index} is not an object`);
    continue;
  }
  for (const key of ["theorem", "verdict", "certificate_sha256"]) {
    if (cert[key] === undefined || cert[key] === null || cert[key] === "") {
      bad(`certificate ${index} is missing ${key}`);
    }
  }
  if (typeof cert.certificate_sha256 === "string" && !/^[0-9a-f]{64}$/.test(cert.certificate_sha256)) {
    bad(`certificate ${index} digest is not a sha256`);
  }
}
if (proofs.gaps !== undefined && !Array.isArray(proofs.gaps)) {
  bad("proofs.json gaps is not an array");
}

finish();
