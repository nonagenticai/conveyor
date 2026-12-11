#!/usr/bin/env python3
"""B06.7 differential oracle — `scripts/blog_check.py:check_article`, verbatim.

The functions below are copied from the homepage repo at the pinned commit, read-only:

    commit e181075b3bc3b1cce6c9fdb9193610d8a51f4afd
    scripts/blog_check.py — parse_manifest, csv, pairs, visible_text, sentence_count,
                            load_taxonomy, load_sources, load_roles, load_rqs,
                            load_i18n_basenames, check_article

Only the file wiring changes: the taxonomy/sources/roles/RQs/build.py and the OG directory are
arguments rather than a fixed ROOT, and the article is the positional argument rather than a
`blog/*.html` glob. The rule bodies — and therefore every message — are the pinned ones. A Rust
`blog.check` that disagrees on a fixture is a Rust defect, not a spec change.

    python3 -I blog_check_article_oracle.py <article.html> --home <docs/blog/... dir> \
        --og-dir <assets/og dir>

Prints one JSON object: {"slug": str, "findings": [[level, slug, msg], ...]}.
"""
from __future__ import annotations

import argparse
import json
import re
import sys
import tomllib
from datetime import date
from pathlib import Path

RESEARCH_SINCE = date(2026, 12, 7)
MANIFEST_RE = re.compile(r"(?s)\A<!--build\n(.*?)\n-->\n")
SECTION_RE = re.compile(r'<section[^>]*\bid="([a-z-]+)"')
TAG_RE = re.compile(r"<[^>]+>")
WS_RE = re.compile(r"\s+")

SITE_KEYS = {
    "title", "desc", "robots", "theme", "fonts", "stylesheets", "nav", "footer",
    "brand-title", "brand-sub", "scripts", "mode",
}
BLOG_KEYS = {
    "claim", "series", "audience", "roles", "topics", "rqs", "evidence",
    "sources", "published", "updated", "og-slug", "share-text", "research",
}
GENERATED_KEY = "generated"
CONDITIONAL_KEYS = {"research"}
REQUIRED = SITE_KEYS | (BLOG_KEYS - CONDITIONAL_KEYS)
KNOWN = SITE_KEYS | BLOG_KEYS


class Finding:
    __slots__ = ("level", "slug", "msg")

    def __init__(self, level, slug, msg):
        self.level, self.slug, self.msg = level, slug, msg


def parse_manifest(text):
    m = MANIFEST_RE.match(text)
    if not m:
        return None, text
    fields = {}
    for line in m.group(1).split("\n"):
        if not line.strip():
            continue
        key, _, val = line.partition(":")
        fields[key.strip()] = val.strip()
    return fields, text[m.end():]


def csv(value):
    return [p.strip() for p in value.split(",") if p.strip()]


def pairs(value):
    out = []
    for item in csv(value):
        key, _, val = item.partition(":")
        out.append((key.strip(), val.strip()))
    return out


def visible_text(fragment):
    text = re.sub(r"(?s)<(script|style)\b.*?</\1>", " ", fragment)
    return WS_RE.sub(" ", TAG_RE.sub(" ", text)).strip()


def sentence_count(text):
    return len(re.findall(r"[.!?](?:\s|$)", text.strip()))


def load_taxonomy(home):
    return json.loads((home / "taxonomy-pinned.json").read_text(encoding="utf-8"))


def load_sources(home):
    with (home / "sources.toml").open("rb") as fh:
        return set(tomllib.load(fh))


def load_roles(home):
    ids = set()
    for line in (home / "role-map.md").read_text(encoding="utf-8").split("\n"):
        if not line.startswith("|"):
            continue
        cells = [c.strip() for c in line.strip().strip("|").split("|")]
        if len(cells) < 2:
            continue
        m = re.fullmatch(r"`([a-z0-9][a-z0-9-]+)`", cells[0])
        if m:
            ids.add(m.group(1))
    return ids


def load_rqs(home):
    found = {}
    current = None
    for line in (home / "research-questions.md").read_text(encoding="utf-8").split("\n"):
        m = re.match(r"^(?:#{1,6}\s+)?(RQ-\d+)\s+[—–-]", line)
        if m:
            current = m.group(1)
            found.setdefault(current, "unknown")
            continue
        if current:
            s = re.match(r"^status:\s*(\w+)", line.strip())
            if s:
                found[current] = s.group(1)
                current = None
    return found


def load_i18n_basenames(home):
    src = (home / "build.py").read_text(encoding="utf-8")
    m = re.search(r"I18N_PAGES:\s*set\[str\]\s*=\s*\{(.*?)\n\}", src, re.S)
    return set(re.findall(r'"([^"]+)"', m.group(1))) if m else set()


def check_article(path, ctx, findings, og_dir, research_root):
    slug = path.stem
    text = path.read_text(encoding="utf-8")

    def bad(msg):
        findings.append(Finding("error", slug, msg))

    def warn(msg):
        findings.append(Finding("warn", slug, msg))

    fields, body = parse_manifest(text)
    if fields is None:
        bad("no <!--build ... --> manifest at the top of the file")
        return None
    if GENERATED_KEY in fields:
        return None
    if slug.startswith("fixture-"):
        warn("fixture-* is in blog/, the published directory — keep fixtures in docs/blog/fixtures/")
        return None

    missing = REQUIRED - fields.keys()
    if missing:
        bad(f"manifest is missing: {', '.join(sorted(missing))}")
    unknown = fields.keys() - KNOWN
    if unknown:
        bad(f"manifest has keys the pipeline does not know: {', '.join(sorted(unknown))}")

    if not re.fullmatch(r"[a-z0-9]+(?:-[a-z0-9]+)*", slug):
        bad("slug is not kebab-case")
    if len(slug.split("-")) > 6:
        bad(f"slug is {len(slug.split('-'))} words; the cap is 6")
    if f"{slug}.html" in ctx["i18n"]:
        bad(f"'{slug}.html' is in I18N_PAGES — an EN-only blog basename must not collide with it")

    title = fields.get("title", "")
    if not 10 <= len(title) <= 60:
        bad(f"title is {len(title)} chars; expected 10–60")
    if ": " in title:
        bad("title has a colon-suffix ('Name: explainer'); the title is a claim, not a label")

    desc_tag = fields.get("desc", "")
    m = re.search(r'name="description"\s+content="([^"]*)"', desc_tag)
    if not m:
        bad('desc must be a full <meta name="description" content="…"> tag')
    else:
        d = m.group(1)
        if not 110 <= len(d) <= 160:
            bad(f"description is {len(d)} chars; expected 110–160")

    claim = fields.get("claim", "")
    if not claim:
        bad("claim is empty")
    else:
        if len(claim) > 200:
            bad(f"claim is {len(claim)} chars; the cap is 200")
        if sentence_count(claim) != 1:
            bad("claim must be exactly one sentence")
        if WS_RE.sub(" ", claim) not in WS_RE.sub(" ", visible_text(body)):
            bad("claim does not appear verbatim in the body — the lede must repeat it word for word")

    tax = ctx["tax"]
    series = fields.get("series", "")
    if series not in tax["series"]:
        bad(f"series '{series}' is not in taxonomy.json")
        band = (0, 10**6)
    else:
        band = tax["series"][series]["words"]

    audiences = csv(fields.get("audience", ""))
    if not 1 <= len(audiences) <= 2:
        bad(f"{len(audiences)} audiences; expected 1 or 2")
    for a in audiences:
        if a not in tax["audience"]:
            bad(f"audience '{a}' is not in taxonomy.json")

    topics = csv(fields.get("topics", ""))
    if not 2 <= len(topics) <= 5:
        bad(f"{len(topics)} topics; expected 2–5")
    for t in topics:
        if t not in tax["topics"]:
            bad(f"topic '{t}' is not in taxonomy.json")

    evidence = fields.get("evidence", "")
    if evidence not in tax["evidence"]:
        bad(f"evidence '{evidence}' is not one of {sorted(tax['evidence'])}")

    role_pairs = pairs(fields.get("roles", ""))
    primaries = 0
    for rid, rel in role_pairs:
        if rid not in ctx["roles"]:
            bad(f"role '{rid}' is not in role-map.md")
        if rel not in tax["relevance"]:
            bad(f"role '{rid}' has relevance '{rel}', not one of {sorted(tax['relevance'])}")
        if rel == "primary":
            primaries += 1
    if primaries > 3:
        bad(f"{primaries} primary roles; the cap is 3 (a piece that helps everyone helps no one)")

    rq_pairs = pairs(fields.get("rqs", ""))
    for rid, stance in rq_pairs:
        if rid not in ctx["rqs"]:
            bad(f"research question '{rid}' is not in research-questions.md")
        if stance not in tax["stance"]:
            bad(f"{rid} has stance '{stance}', not one of {sorted(tax['stance'])}")

    declared = set(csv(fields.get("sources", ""))) - {"none", ""}
    for sid in declared:
        if sid not in ctx["sources"]:
            bad(f"source '{sid}' is not in sources.toml")
    if ctx["sources"]:
        cite_re = re.compile(r"\((%s),\s*(?:ch\.|§|pt\.|pp\.)" % "|".join(sorted(map(re.escape, ctx["sources"]))))
        span_re = re.compile(r'<span class="cite">\((.*?)\)</span>', re.DOTALL)
        cited = set()
        for inner in span_re.findall(body):
            m = cite_re.match(f"({inner})")
            if m:
                cited.add(m.group(1))
        loose = cite_re.search(span_re.sub("", body))
        if loose:
            bad(f"a citation for '{loose.group(1)}' is not inside <span class=\"cite\">…</span>")
    else:
        cited = set()
    for sid in sorted(cited - declared):
        bad(f"cites '{sid}' but does not list it in sources:")
    for sid in sorted(declared - cited):
        bad(f"lists '{sid}' in sources: but never cites it (a book list is not a citation)")
    if series == "origins" and not declared:
        bad("an origins article must cite at least one source")

    try:
        pub = date.fromisoformat(fields.get("published", ""))
        upd = date.fromisoformat(fields.get("updated", ""))
        if upd < pub:
            bad("updated is earlier than published")
    except ValueError as exc:
        bad(f"published/updated must be YYYY-MM-DD ({exc})")

    dossier_rel = fields.get("research", "").strip()
    if dossier_rel:
        rel = Path(dossier_rel)
        if rel.is_absolute() or ".." in rel.parts or rel.suffix != ".toml" \
                or rel.parts[0] != "research":
            bad(f"research: '{dossier_rel}' must be a relative path under docs/blog/research/*.toml")
        else:
            # A real filesystem existence answer, never a hardcoded one. If a fixture actually
            # carried a resolvable dossier, the oracle's validation half would need the pinned
            # `research.check_dossier`, which this oracle does not vendor; refuse loudly instead
            # of lying, and the parity test asserts the corpus carries no `research:` fixture.
            candidate = research_root / dossier_rel
            if not candidate.exists():
                bad(f"research: '{dossier_rel}' does not exist")
            else:
                raise SystemExit(
                    "blog_check_article_oracle: the dossier-validation branch is unavailable; "
                    "the parity corpus must not carry a resolvable research: fixture"
                )
    elif "published" in fields:
        try:
            if date.fromisoformat(fields.get("published", "")) >= RESEARCH_SINCE:
                bad(f"an article published from {RESEARCH_SINCE} must name its dossier in research:")
        except ValueError:
            pass

    for entry in csv(fields.get("scripts", "")):
        if not entry.endswith(".js") or "/" in entry:
            bad(f"scripts: '{entry}' must be a bare file name ending in .js (e.g. blog-filter.js)")

    share = fields.get("share-text", "")
    if len(share) > 200:
        bad(f"share-text is {len(share)} chars; the cap is 200")
    if len(re.findall(r"#\w+", share)) > 2:
        bad("share-text carries more than 2 hashtags")
    if len(share.split()) < 8:
        warn("share-text is very short — check it still says something on its own")

    og = fields.get("og-slug", "")
    if og != f"blog-{slug}":
        bad(f"og-slug is '{og}'; it must be 'blog-{slug}'")
    elif not (og_dir / f"{og}.png").exists():
        bad(f"no card at assets/og/{og}.png (python3 scripts/og_cards.py --slug {og}, then commit)")

    ids = SECTION_RE.findall(body)
    order = tax["beats"]["order"]
    present = [b for b in order if b in ids]
    if present != order:
        missing_beats = [b for b in order if b not in present]
        bad(f"missing argument beats: {', '.join(missing_beats)}")
    else:
        positions = [ids.index(b) for b in order]
        if positions != sorted(positions):
            bad("the seven beats are out of order")
    if "questions" not in ids:
        bad("no closing 'questions' section (the retrieval Q&A block)")

    words = len(visible_text(body).split())
    lo, hi = band
    if not lo <= words <= hi:
        bad(f"{words} words; {series or 'this series'} expects {lo}–{hi}")

    return slug


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("article")
    parser.add_argument("--home", required=True)
    parser.add_argument("--og-dir", required=True)
    parser.add_argument(
        "--research-root",
        default="/nonexistent-b06-research",
        help="where the pinned checker's docs/blog/ root would be (dossier existence only)",
    )
    args = parser.parse_args(argv)

    home = Path(args.home)
    ctx = {
        "tax": load_taxonomy(home),
        "sources": load_sources(home),
        "roles": load_roles(home),
        "rqs": load_rqs(home),
        "i18n": load_i18n_basenames(home),
    }
    findings: list[Finding] = []
    slug = check_article(
        Path(args.article), ctx, findings, Path(args.og_dir), Path(args.research_root)
    )
    print(json.dumps({
        "slug": slug if slug is not None else Path(args.article).stem,
        "findings": [[f.level, f.slug, f.msg] for f in findings],
    }, ensure_ascii=False))
    return 0


if __name__ == "__main__":
    sys.exit(main())
