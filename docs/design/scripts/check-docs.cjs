#!/usr/bin/env node
/*
 * check-docs.cjs — the kept generated pages under `docs/design/docs/`.
 *
 * The studio's rendered Markdown document site was removed with the mock UI. The generated
 * directory now holds only the data-path pages the app serves: the published standards pages
 * (`docs/standards/`) and the published output pages (`output-<id>.html`). A clean checkout has
 * no `docs/` directory and this check is a no-op; when pages are present the generated standards
 * pages must carry only resolving local href/src links and no `.md` links, and no email, token,
 * private IP or home path may leak from any page. Published output pages carry rendered Markdown
 * bodies and `attachment-<id>` links to routes the API serves from the object store rather than
 * local files, so the local-link rule applies to the standards pages only.
 *
 * Run: node docs/design/scripts/check-docs.cjs
 */
"use strict";

const fs = require("node:fs");
const path = require("node:path");

const root = path.resolve(__dirname, "..", "..", "..");
const pack = path.join(root, "docs", "design");
const out = path.join(pack, "docs");
const failures = [];
const checks = [];
const ok = (label) => checks.push(`ok   ${label}`);
const bad = (label) => {
  failures.push(label);
  checks.push(`FAIL ${label}`);
};

const HTTP = /^[a-z][a-z0-9+.-]*:/i;
const EMAIL = /[A-Za-z0-9._%+-]+@([A-Za-z0-9.-]+\.[A-Za-z]{2,})/g;
const TOKEN =
  /(?:gh[pousr]_[A-Za-z0-9]{20,}|github_pat_[A-Za-z0-9_]{20,}|sk-[A-Za-z0-9]{20,}|AKIA[0-9A-Z]{16}|xox[baprs]-[A-Za-z0-9\-]{10,}|npm_[A-Za-z0-9]{20,}|-----BEGIN [A-Z ]*PRIVATE KEY-----)/;
const IPV4 = /(?:(?<![\d.])(?:\d{1,3}\.){3}\d{1,3}(?![\d.]))/g;
const HOME = /(?:\/Users\/[A-Za-z0-9._-]+|\/home\/[A-Za-z0-9._-]+)/g;
const SYNTHETIC_DOMAIN =
  /(?:^|\.)(?:example|invalid|test|localhost)$|^(?:acme\.dev|acme\.example|b\.co|request\.com|some\.host|other\.host|complex\.url\.com|pytest\.fixture|pytest\.mark\.sphinx|admin\.register|dev\.invalid|broken\.example|y\.example)$/i;
const SYNTHETIC_HOME = /^\/(?:home|Users)\/(?:tom|mulawa|workflows|user|alice|bob|wsykala|macbookpro)(?:\/|$)/;
const ALLOWED_IP = /^(?:0\.0\.0\.0|127\.0\.0\.1|255\.255\.255\.255|192\.0\.2\.\d{1,3}|198\.51\.100\.\d{1,3}|203\.0\.113\.\d{1,3})$/;
const HARD_PRIVATE = [
  [/(?:^|[^A-Za-z0-9-])[A-Za-z0-9][A-Za-z0-9_-]*\.internal\b/, ".internal hostname"],
  [/(?:^|[^0-9.])100\.(?:6[4-9]|[7-9][0-9]|1[01][0-9]|12[0-7])\.[0-9]{1,3}\.[0-9]{1,3}/, "tailnet address"],
  [/\bts\.net\b/, "Tailscale name"],
  [/strato-(?:server|vps)/, "host login"],
  [/nonagenticai\/gitops-production/, "private CI repository path"],
];

function collect(dir, found = []) {
  if (!fs.existsSync(dir)) return found;
  for (const entry of fs.readdirSync(dir, { withFileTypes: true })) {
    const full = path.join(dir, entry.name);
    if (entry.isDirectory()) collect(full, found);
    else if (entry.name.endsWith(".html")) found.push(full);
  }
  return found;
}

const pages = collect(out);
if (pages.length === 0) {
  ok("DESIGN mode: no generated docs/ pages (nothing else to verify)");
  for (const line of checks) console.log(line);
  console.log("\ncheck-docs: no generated pages present");
  process.exit(0);
}

let broken = 0;
let leaked = 0;
for (const page of pages) {
  const rel = path.relative(out, page).split(path.sep).join("/");
  const html = fs.readFileSync(page, "utf8");
  // Published output pages carry rendered Markdown bodies and attachment-<id> links to a
  // route the API serves from the object store; only the generated standards pages are held to
  // the local-link/markdown-link rules. Leak checks still cover every page.
  const outputPage = /^output-[^/]+\.html$/.test(rel);
  if (!outputPage) {
    for (const match of html.matchAll(/\b(?:href|src)\s*=\s*["']([^"'#]+)(?:#[^"']*)?["']/gi)) {
      const target = match[1].trim();
      if (!target || HTTP.test(target) || target.startsWith("//") || target.startsWith("data:")) continue;
      const resolved = path.resolve(path.dirname(page), target.split("?")[0]);
      if (!fs.existsSync(resolved)) {
        bad(`${rel}: broken local link ${target}`);
        broken += 1;
      }
    }
    for (const match of html.matchAll(/href\s*=\s*["']([^"']+\.md)(?:#[^"']*)?["']/gi)) {
      bad(`${rel}: unfollowed Markdown link ${match[1]}`);
      broken += 1;
    }
  }
  for (const match of html.matchAll(EMAIL)) {
    if (!SYNTHETIC_DOMAIN.test(match[1])) {
      bad(`${rel} carries an email address`);
      leaked += 1;
    }
  }
  if (TOKEN.test(html)) {
    bad(`${rel} carries a credential-shaped token`);
    leaked += 1;
  }
  for (const match of html.matchAll(IPV4)) {
    if (!ALLOWED_IP.test(match[0])) {
      bad(`${rel} carries a private IP ${match[0]}`);
      leaked += 1;
    }
  }
  for (const match of html.matchAll(HOME)) {
    if (!SYNTHETIC_HOME.test(match[0])) {
      bad(`${rel} carries a home-directory path`);
      leaked += 1;
    }
  }
  for (const [pattern, label] of HARD_PRIVATE) {
    if (pattern.test(html)) {
      bad(`${rel} carries a private ${label}`);
      leaked += 1;
    }
  }
}
if (!broken) ok(`every local link in ${pages.length} generated page(s) resolves`);
if (!leaked) ok("no email, token, private IP, home path or infrastructure identifier in any generated page");

for (const line of checks) console.log(line);
if (failures.length) {
  console.error(`\ncheck-docs: ${failures.length} failure(s)`);
  process.exit(1);
}
console.log(`\ncheck-docs: ${checks.length} checks passed`);
