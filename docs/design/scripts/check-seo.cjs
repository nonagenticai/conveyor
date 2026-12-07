#!/usr/bin/env node
/**
 * check-seo.cjs — the head contract of the two public design pages (#1763).
 *
 * The pages served at /design/ and /design/game.html are the public programme site. Each must
 * declare one canonical URL, the OG/Twitter card set and one parseable JSON-LD graph, and the
 * og:image must be a committed 1200x630 PNG that the image's `cp -a docs/design/assets/.` ships.
 *
 * Run: node docs/design/scripts/check-seo.cjs [canonical|social|jsonld|all] [--root <docs/design>]
 * The mode selects the property checked, so a DoD row binds one scenario to one command; `all`
 * is the default and what the design-pack gate runs.
 */
"use strict";

const fs = require("fs");
const path = require("path");

const PAGES = [
  {
    file: "studio.html",
    canonical: "https://conveyor.nonagentic.ai/design/",
    trail: ["Conveyor", "Studio"],
  },
  {
    file: "game.html",
    canonical: "https://conveyor.nonagentic.ai/design/game.html",
    trail: ["Conveyor", "Studio", "Gemba Walk"],
  },
];

const OG_FIELDS = [
  "og:type",
  "og:site_name",
  "og:locale",
  "og:title",
  "og:description",
  "og:url",
  "og:image",
  "og:image:width",
  "og:image:height",
  "og:image:alt",
];

const TWITTER_FIELDS = [
  "twitter:card",
  "twitter:title",
  "twitter:description",
  "twitter:image",
];

const args = process.argv.slice(2);
const mode = args.find((a) => !a.startsWith("--")) || "all";
const rootFlag = args.indexOf("--root");
const root = path.resolve(
  rootFlag === -1 ? path.join(__dirname, "..") : args[rootFlag + 1],
);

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

const read = (file) => fs.readFileSync(path.join(root, file), "utf8");

/** All `<meta property|name=… content=…>` pairs, attribute order irrelevant. */
function metas(html) {
  const found = new Map();
  for (const tag of html.match(/<meta\b[^>]*>/gi) || []) {
    const key = /\b(?:property|name)\s*=\s*["']([^"']+)["']/i.exec(tag);
    const content = /\bcontent\s*=\s*["']([^"']*)["']/i.exec(tag);
    if (key && content && !found.has(key[1])) found.set(key[1], content[1]);
  }
  return found;
}

/** Every `<link rel=… href=…>` with the given rel. */
function links(html, rel) {
  const hrefs = [];
  for (const tag of html.match(/<link\b[^>]*>/gi) || []) {
    const relMatch = /\brel\s*=\s*["']([^"']+)["']/i.exec(tag);
    const href = /\bhref\s*=\s*["']([^"']*)["']/i.exec(tag);
    if (relMatch && href && relMatch[1].toLowerCase() === rel) hrefs.push(href[1]);
  }
  return hrefs;
}

function pngSize(file) {
  const buffer = fs.readFileSync(file);
  const signature = buffer.subarray(0, 8).toString("hex");
  if (signature !== "89504e470d0a1a0a") return null;
  return { width: buffer.readUInt32BE(16), height: buffer.readUInt32BE(20) };
}

const pageCanonical = (html) => links(html, "canonical");

function checkCanonical(pages) {
  for (const { file, canonical } of PAGES) {
    const found = pageCanonical(pages.get(file));
    if (found.length === 1 && found[0] === canonical) {
      ok(`${file} carries one canonical: ${canonical}`);
    } else {
      bad(
        `${file} must carry exactly one canonical ${canonical}; found ${JSON.stringify(found)}`,
      );
    }
  }
}

function checkSocial(pages) {
  for (const { file, canonical } of PAGES) {
    const meta = metas(pages.get(file));
    const missing = [...OG_FIELDS, ...TWITTER_FIELDS].filter((key) => !meta.get(key));
    if (missing.length === 0) ok(`${file} carries the OG/Twitter card set`);
    else bad(`${file} is missing card fields: ${missing.join(", ")}`);
    if (meta.get("og:url") === canonical) ok(`${file} og:url equals its canonical`);
    else bad(`${file} og:url ${meta.get("og:url")} does not equal ${canonical}`);
    if (meta.get("og:image:width") === "1200" && meta.get("og:image:height") === "630") {
      ok(`${file} declares a 1200x630 card`);
    } else {
      bad(`${file} declares og:image:width/height ${meta.get("og:image:width")}x${meta.get("og:image:height")}`);
    }
    const image = meta.get("og:image") || "";
    if (meta.get("twitter:image") === image) ok(`${file} twitter:image equals og:image`);
    else bad(`${file} twitter:image ${meta.get("twitter:image")} does not equal og:image ${image}`);
    const local = image.replace(/^https:\/\/conveyor\.nonagentic\.ai\//, "");
    if (local === image || !local.startsWith("design/")) {
      bad(`${file} og:image ${image} is not an absolute URL under the design root`);
      continue;
    }
    const asset = path.join(root, local.slice("design/".length));
    if (!fs.existsSync(asset)) {
      bad(`${file} og:image ${image} has no committed asset at ${asset}`);
      continue;
    }
    const size = pngSize(asset);
    if (size && size.width === 1200 && size.height === 630) {
      ok(`${file} og:image is a committed 1200x630 PNG`);
    } else {
      bad(`${file} og:image is ${size ? `${size.width}x${size.height}` : "not a PNG"}`);
    }
  }
}

function checkJsonLd(pages) {
  for (const { file, canonical, trail } of PAGES) {
    const html = pages.get(file);
    const blocks = [
      ...html.matchAll(
        /<script[^>]*type\s*=\s*["']application\/ld\+json["'][^>]*>([\s\S]*?)<\/script>/gi,
      ),
    ];
    if (blocks.length !== 1) {
      bad(`${file} carries ${blocks.length} JSON-LD blocks, expected exactly one`);
      continue;
    }
    let data;
    try {
      data = JSON.parse(blocks[0][1]);
    } catch (error) {
      bad(`${file} JSON-LD does not parse: ${error.message}`);
      continue;
    }
    const graph = Array.isArray(data["@graph"]) ? data["@graph"] : [data];
    const page = graph.find(
      (node) => node["@type"] === "WebPage" && node.url === canonical,
    );
    if (page) ok(`${file} WebPage url equals its canonical`);
    else bad(`${file} JSON-LD has no WebPage whose url is ${canonical}`);

    const crumbs = graph.find((node) => node["@type"] === "BreadcrumbList");
    const items = (crumbs && crumbs.itemListElement) || [];
    const names = items.map((item) => item.name);
    const ends = items.length > 0 && items[items.length - 1].item === canonical;
    if (ends && names.join(">") === trail.join(">")) {
      ok(`${file} breadcrumb trail is ${trail.join(" > ")}`);
    } else {
      bad(
        `${file} breadcrumb trail is ${names.join(">") || "absent"} (expected ${trail.join(">")}), ending at ${canonical}`,
      );
    }
  }
}

const pages = new Map(PAGES.map(({ file }) => [file, read(file)]));

if (!["canonical", "social", "jsonld", "all"].includes(mode)) {
  console.error(`check-seo: unknown mode ${mode}`);
  process.exit(2);
}

// Each selected mode must actually run checks: a mode whose function was deleted, or whose
// guard was never reached, prints "0 checks" and would otherwise exit 0 (#1798).
const MODES = {
  canonical: checkCanonical,
  social: checkSocial,
  jsonld: checkJsonLd,
};
for (const name of mode === "all" ? ["canonical", "social", "jsonld"] : [mode]) {
  const run = MODES[name];
  if (!run) {
    bad(`${name} mode ran zero checks (the check function is absent)`);
    continue;
  }
  const before = checks;
  run(pages);
  if (checks === before) bad(`${name} mode ran zero checks`);
}

console.log(`check-seo: ${checks - failed}/${checks} checks passed (${mode})`);
process.exit(failed === 0 ? 0 : 1);
