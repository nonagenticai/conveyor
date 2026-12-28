#!/usr/bin/env node
/**
 * check-seo.cjs — the kept public design assets and generated standards index head (#1763).
 *
 * The studio's public HTML pages were removed with the mock UI. The kept public surface is the
 * standards pages and the shared asset set: this check holds the committed OG cover to a
 * 1200x630 PNG, the shared favicon to a valid SVG, and (when the pack has been built) the
 * standards index page to a non-empty title and no external script.
 *
 * Run: node docs/design/scripts/check-seo.cjs [canonical|social|jsonld|all] [--root <docs/design>]
 */
"use strict";

const fs = require("fs");
const path = require("path");

const args = process.argv.slice(2);
const mode = args.find((a) => !a.startsWith("--")) || "all";
const rootFlag = args.indexOf("--root");
const root = path.resolve(rootFlag === -1 ? path.join(__dirname, "..") : args[rootFlag + 1]);

if (!["canonical", "social", "jsonld", "all"].includes(mode)) {
  console.error(`check-seo: unknown mode ${mode}`);
  process.exit(2);
}

let checks = 0;
let failed = 0;
const ok = (message) => {
  checks += 1;
  console.log(`ok   ${message}`);
};
const bad = (message) => {
  checks += 1;
  failed += 1;
  console.error(`FAIL ${message}`);
};

function pngSize(file) {
  const buffer = fs.readFileSync(file);
  const signature = buffer.subarray(0, 8).toString("hex");
  if (signature !== "89504e470d0a1a0a") return null;
  return { width: buffer.readUInt32BE(16), height: buffer.readUInt32BE(20) };
}

const og = path.join(root, "assets", "og-cover.png");
if (!fs.existsSync(og)) {
  bad("assets/og-cover.png is absent");
} else {
  const size = pngSize(og);
  if (size && size.width === 1200 && size.height === 630) {
    ok("assets/og-cover.png is a committed 1200x630 PNG");
  } else {
    bad(`assets/og-cover.png is ${size ? `${size.width}x${size.height}` : "not a PNG"}`);
  }
}

const icon = path.join(root, "assets", "conveyor.svg");
if (!fs.existsSync(icon)) bad("assets/conveyor.svg is absent");
else if (/<svg\b/i.test(fs.readFileSync(icon, "utf8"))) ok("assets/conveyor.svg is an SVG");
else bad("assets/conveyor.svg is not SVG markup");

const indexPath = path.join(root, "docs", "standards", "index.html");
if (fs.existsSync(indexPath)) {
  const html = fs.readFileSync(indexPath, "utf8");
  if (/<title>[^<]+<\/title>/i.test(html)) ok("the standards index carries a title");
  else bad("the standards index has no title");
  if (!/<script\b[^>]*\bsrc\s*=\s*["'](?:https?:)?\/\//i.test(html)) {
    ok("the standards index loads no external script");
  } else {
    bad("the standards index loads an external script");
  }
} else {
  ok("DESIGN mode: standards index not built yet");
}

console.log(`check-seo: ${checks - failed}/${checks} checks passed (${mode})`);
process.exit(failed === 0 ? 0 : 1);
