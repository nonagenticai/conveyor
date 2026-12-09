#!/usr/bin/env python3
"""B04 differential oracle — the pinned dossier checker, verbatim, run on one fixture.

The functions below are copied from the homepage repo at a pinned commit, read-only:

    commit e181075b3bc3b1cce6c9fdb9193610d8a51f4afd
    scripts/research.py   — PAGES_RE, BARE_PAGES_RE, CHAPTER_RE, CITE_SPAN_RE,
                            MAX_QUOTE_WORDS, _pages, _chapter, check_dossier
    scripts/blog_check.py — the declared == cited rule inside check_dossier's article half

Only two things change: `SOURCES_TOML` becomes the `--sources` argument, and the article is the
`--article` argument's text rather than a path beside a fixed ROOT. The rule bodies are otherwise
the pinned ones; a Rust verdict that differs on a fixture is a Rust defect, not a spec change.

    python3 -I dossier_oracle.py <dossier.toml> --sources <sources.toml> \
        [--article <article.html>] [--declared "sid1,sid2"]

Prints one JSON object: {"ok": bool, "errors": [str, ...]}.
"""
from __future__ import annotations

import argparse
import json
import re
import sys
import tomllib
from pathlib import Path

MAX_QUOTE_WORDS = 15

#: Prefer an explicit page marker; a bare range is the fallback.
PAGES_RE = re.compile(r"\bpp?\.?\s*(\d+)\s*(?:[–—−-]\s*(\d+))?")
BARE_PAGES_RE = re.compile(r"\b(\d+)\s*(?:[–—−-]\s*(\d+))?\b")
CHAPTER_RE = re.compile(r"(?:ch(?:apter)?\.?\s*)([\w.]+)", re.IGNORECASE)
CITE_SPAN_RE = re.compile(r'<span class="cite">\((.*?)\)</span>', re.DOTALL)


def _pages(text: str) -> tuple[int, int] | None:
    m = PAGES_RE.search(text or "") or BARE_PAGES_RE.search(text or "")
    if not m:
        return None
    first = int(m.group(1))
    last = int(m.group(2)) if m.group(2) else first
    return (min(first, last), max(first, last))


def _chapter(text: str) -> str | None:
    m = CHAPTER_RE.search(text or "")
    return m.group(1).strip().rstrip(",;") if m else None


def check_dossier(path: Path, registry: dict, article_text: str | None,
                  declared_sources: set[str] | None) -> list[str]:
    """Every way a dossier (or its article) breaks the citation contract. Empty = green."""
    bad: list[str] = []
    try:
        data = tomllib.loads(path.read_text(encoding="utf-8"))
    except (OSError, tomllib.TOMLDecodeError) as exc:
        return [f"{path}: cannot read: {exc}"]

    meta = data.get("meta") or {}
    if not meta.get("slug"):
        bad.append(f"{path}: [meta] has no slug")

    claims_by_source: dict[str, list[dict]] = {}
    for source in data.get("source") or []:
        sid = source.get("id", "")
        if sid not in registry:
            bad.append(f"{path}: source '{sid}' is not in docs/blog/sources.toml")
        claims = source.get("claim") or []
        if not claims:
            bad.append(f"{path}: source '{sid}' has no claim")
        for i, claim in enumerate(claims, 1):
            where = f"{path}: {sid} claim {i}"
            if not claim.get("text"):
                bad.append(f"{where}: no text")
            if _pages(claim.get("pages", "")) is None:
                bad.append(f"{where}: pages must be a page or range, e.g. 'pp. 31–33'")
            if not _chapter(claim.get("chapters", "")):
                bad.append(f"{where}: chapters must name the chapter, e.g. 'ch. 4'")
            quote = claim.get("quote")
            if quote:
                if len(quote.split()) > MAX_QUOTE_WORDS:
                    bad.append(f"{where}: quote is {len(quote.split())} words; the cap is {MAX_QUOTE_WORDS}")
                if "page" not in claim:
                    bad.append(f"{where}: a quote needs its own page")
        claims_by_source.setdefault(sid, []).extend(claims)

    artefacts = data.get("artefact") or []
    for i, artefact in enumerate(artefacts, 1):
        where = f"{path}: artefact {i}"
        if not artefact.get("claim"):
            bad.append(f"{where}: no claim")
        if not artefact.get("ref"):
            bad.append(f"{where}: no ref (repo path@commit, PR, run id, or metric+date)")
        if not artefact.get("date"):
            bad.append(f"{where}: no date")

    claims = [claim for source_claims in claims_by_source.values() for claim in source_claims]
    if not claims and not artefacts:
        bad.append(f"{path}: the dossier has no source claim and no artefact — it proves nothing")
    for sid in sorted(set(declared_sources or ()) - set(claims_by_source)):
        bad.append(f"{path}: the article lists '{sid}' in sources: but the dossier has no claim for it")

    if article_text is not None:
        # -- blog_check.py source half (pinned, verbatim) ----------------------
        # A citation is `<span class="cite">(registered-source, <marker> …)</span>` where the
        # marker is one of `ch.|§|pt.|pp.`; the same shape outside a span is the loose
        # citation error at scripts/blog_check.py:301. `cited` is therefore the registered,
        # marked ids only — an unmarked or unregistered span is not a citation.
        declared = set(declared_sources or ())
        registry_ids = set(registry)
        for sid in sorted(declared):
            if sid not in registry_ids:
                bad.append(f"article: source '{sid}' is not in sources.toml")
        if registry_ids:
            cite_re = re.compile(
                r"\((%s),\s*(?:ch\.|§|pt\.|pp\.)"
                % "|".join(sorted(map(re.escape, registry_ids)))
            )
            span_re = re.compile(r'<span class="cite">\((.*?)\)</span>', re.DOTALL)
            cited: set[str] = set()
            for inner in span_re.findall(article_text):
                m = cite_re.match(f"({inner})")
                if m:
                    cited.add(m.group(1))
            loose = cite_re.search(span_re.sub("", article_text))
            if loose:
                bad.append(
                    f"article: a citation for '{loose.group(1)}' is not inside "
                    f'<span class="cite">…</span>'
                )
        else:
            cited = set()
        for sid in sorted(cited - declared):
            bad.append(f"article: cites '{sid}' but does not list it in sources:")
        for sid in sorted(declared - cited):
            bad.append(
                f"article: lists '{sid}' in sources: but never cites it (a book list is not a citation)"
            )

        # -- research.py:check_dossier article half (the dossier coverage rule) --
        for inner in CITE_SPAN_RE.findall(article_text):
            sid, _, rest = inner.partition(",")
            sid = sid.strip()
            span = _pages(rest)
            if span is None:
                bad.append(f"article: citation ({inner}) has no page range")
                continue
            chapter = _chapter(rest)
            candidates = claims_by_source.get(sid, [])
            if not candidates:
                bad.append(f"article: cites '{sid}' but the dossier has no claim for it")
                continue
            ok = False
            for claim in candidates:
                have = _pages(claim.get("pages", ""))
                if have and have[0] <= span[0] and span[1] <= have[1]:
                    if chapter is None or chapter == _chapter(claim.get("chapters", "")):
                        ok = True
                        break
            if not ok:
                bad.append(f"article: citation ({inner}) is not covered by a dossier claim for '{sid}'")
    return bad


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("dossier")
    parser.add_argument("--sources", required=True)
    parser.add_argument("--article")
    parser.add_argument("--declared", default="")
    args = parser.parse_args(argv)

    registry = tomllib.loads(Path(args.sources).read_text(encoding="utf-8"))
    declared = {sid.strip() for sid in args.declared.split(",") if sid.strip()}
    article_text = Path(args.article).read_text(encoding="utf-8") if args.article else None
    errors = check_dossier(Path(args.dossier), registry, article_text, declared)
    print(json.dumps({"ok": not errors, "errors": errors}, ensure_ascii=False))
    return 0


if __name__ == "__main__":
    sys.exit(main())
