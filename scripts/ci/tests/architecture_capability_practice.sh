#!/usr/bin/env bash
# Architecture capability practice — the 2026-12-26 source-deck and article gap check.
#
# Offline static verifier over the committed provenance pack:
#   docs/evidence/architecture-buildout/source-decks-2026-12-26/
# and the grounded draft practice artefact:
#   docs/plans/architecture/preliminary/architecture-capability-practice.md
#
# @verify=ARCHPRAC.1 the source-deck provenance pack binds the owner decks by sha256 to the
#                    committed originals/transcripts, records both slide indexes and the eight
#                    unique article URLs with the unreadable Horizzon page named honestly
# @verify=ARCHPRAC.2 the architecture capability practice draft carries all ten A1-A10
#                    artefacts with deck/article grounding, owned gaps and no invented
#                    adoption/approval/live row
# @verify=ARCHPRAC.3 the gap register names 12 themes, A1-A10 drafted to the practice document,
#                    live-pending items and reused repository evidence that all exists
#
# Usage: bash scripts/ci/tests/architecture_capability_practice.sh [ARCHPRAC.1|ARCHPRAC.2|ARCHPRAC.3]
set -uo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
cd "$ROOT" || exit 1
only="${1:-}"
case "$only" in
  ""|ARCHPRAC.1|ARCHPRAC.2|ARCHPRAC.3) ;;
  *) echo "usage: $0 [ARCHPRAC.1|ARCHPRAC.2|ARCHPRAC.3]" >&2; exit 2 ;;
esac
python3 -I - "$ROOT" "$only" <<'PY'
from __future__ import annotations
import hashlib, json, pathlib, sys

ROOT = pathlib.Path(sys.argv[1])
ONLY = sys.argv[2]
PACK = ROOT / "docs/evidence/architecture-buildout/source-decks-2026-12-26"
PRACTICE = ROOT / "docs/plans/architecture/preliminary/architecture-capability-practice.md"
fail = 0

def ok(sid: str, msg: str) -> None:
    print(f"ok: {sid} {msg}")

def bad(sid: str, msg: str) -> None:
    global fail
    print(f"FAIL: {sid} {msg}", file=sys.stderr)
    fail = 1

def sha(path: pathlib.Path) -> str:
    return hashlib.sha256(path.read_bytes()).hexdigest()

def load(path: pathlib.Path, sid: str):
    if not path.is_file():
        bad(sid, f"{path.relative_to(ROOT)} is missing")
        return None
    try:
        return json.loads(path.read_text(encoding="utf-8"))
    except (json.JSONDecodeError, OSError) as error:
        bad(sid, f"{path.relative_to(ROOT)} does not parse: {error}")
        return None

def wants(sid: str) -> bool:
    return not ONLY or ONLY == sid

# ---------------------------------------------------------------- ARCHPRAC.1
if wants("ARCHPRAC.1"):
    problems: list[str] = []
    manifest = load(PACK / "source-manifest.json", "ARCHPRAC.1")
    index = load(PACK / "slide-index.json", "ARCHPRAC.1")
    if isinstance(manifest, dict) and isinstance(index, dict):
        if manifest.get("schema") != "architecture-source-manifest/v1":
            problems.append("source-manifest schema is not architecture-source-manifest/v1")
        decks = manifest.get("decks")
        if not isinstance(decks, list) or len(decks) != 2:
            problems.append("source-manifest must name exactly two decks")
            decks = []
        for deck in decks:
            if not isinstance(deck, dict):
                problems.append("a deck entry is not an object"); continue
            original = ROOT / str(deck.get("committed_original") or "")
            transcript = ROOT / str(deck.get("committed_transcript") or "")
            if not original.is_file():
                problems.append(f"committed original is missing: {deck.get('committed_original')}")
            elif sha(original) != deck.get("sha256"):
                problems.append(f"committed original sha256 differs from the deck record: {original.name}")
            if not transcript.is_file():
                problems.append(f"committed transcript is missing: {deck.get('committed_transcript')}")
            if deck.get("slides") != 59:
                problems.append(f"deck {deck.get('name')!r} slide count is not 59")
        # slide index binds both decks and has 59 titles each
        idx_decks = index.get("decks") if isinstance(index, dict) else None
        if not isinstance(idx_decks, list) or len(idx_decks) != 2:
            problems.append("slide-index.json must carry two decks")
        else:
            for d in idx_decks:
                titles = d.get("slide_titles") if isinstance(d, dict) else None
                if not isinstance(titles, list) or len(titles) != 59:
                    problems.append("slide-index deck does not carry 59 slide titles")
                numbers = [t.get("number") for t in titles or [] if isinstance(t, dict)]
                if numbers != list(range(1, 60)):
                    problems.append("slide-index numbers are not 1..59")
        # articles: 8 unique URLs, Horizzon honestly UNREADABLE
        articles = manifest.get("articles")
        if not isinstance(articles, list) or len(articles) != 8:
            problems.append("source-manifest must carry eight unique article records")
        else:
            urls = [a.get("url") for a in articles if isinstance(a, dict)]
            if len(set(urls)) != 8:
                problems.append("article URLs are not eight unique values")
            horizzon = [a for a in articles if "help.bizzdesign.com" in str(a.get("url"))]
            if len(horizzon) != 1 or horizzon[0].get("status") != "UNREADABLE":
                problems.append("the unreadable Horizzon article is not recorded honestly as UNREADABLE")
            for a in articles:
                h = str(a.get("content_sha256") or "")
                if len(h) != 64 or any(c not in "0123456789abcdef" for c in h):
                    problems.append(f"article record has no sha256: {a.get('url')}")
    else:
        problems.append("provenance files could not be loaded")
    if problems:
        bad("ARCHPRAC.1", "; ".join(problems[:6]))
    else:
        ok("ARCHPRAC.1", "two decks bound by sha256 to committed originals/transcripts, 59-slide indexes, 8 unique article URLs with UNREADABLE Horizzon recorded")

# ---------------------------------------------------------------- ARCHPRAC.2
if wants("ARCHPRAC.2"):
    problems: list[str] = []
    if not PRACTICE.is_file():
        problems.append("architecture-capability-practice.md is missing")
        text = ""
    else:
        text = PRACTICE.read_text(encoding="utf-8")
    front = text.split("---", 2)[1] if text.startswith("---") else ""
    for field in ("document:", "version:", "status: draft", "owner:", "reviewer:", "rationale:"):
        if field not in front:
            problems.append(f"frontmatter lacks {field}")
    for n in range(1, 11):
        needle = f"## A{n} — "
        if needle not in text:
            problems.append(f"missing section {needle.strip()}")
    # every A section carries grounding and at least one reused source path
    import re
    sections = re.split(r"(?m)^## A(\d+) — ", text)
    found = {}
    for i in range(1, len(sections) - 1, 2):
        found[int(sections[i])] = sections[i + 1]
    for n in range(1, 11):
        body = found.get(n, "")
        if "**Grounding:**" not in body:
            problems.append(f"A{n} has no Grounding line")
        if "docs/" not in body and "crates/" not in body and "seed/" not in body:
            problems.append(f"A{n} cites no repository path")
    # explicit honesty markers
    flat = " ".join(text.split())
    for phrase in ("Status: draft", "no live row, approval, adoption or owner signature", "**GAP**", "live-pending"):
        if phrase not in flat:
            problems.append(f"practice document lacks honesty marker: {phrase!r}")
    # forbidden invented adoption / approval claims
    for bad_phrase in ("status: adopted", "approved by the Board on", "owner signed", "live row created"):
        if bad_phrase in text:
            problems.append(f"practice document claims an unperformed act: {bad_phrase!r}")
    if problems:
        bad("ARCHPRAC.2", "; ".join(problems[:8]))
    else:
        ok("ARCHPRAC.2", "practice draft carries A1-A10 with grounding, repository citations, explicit GAPs and no invented adoption/approval/live row")

# ---------------------------------------------------------------- ARCHPRAC.3
if wants("ARCHPRAC.3"):
    problems: list[str] = []
    reg = load(PACK / "gap-register.json", "ARCHPRAC.3")
    if isinstance(reg, dict):
        themes = reg.get("themes")
        if not isinstance(themes, list) or len(themes) != 12:
            problems.append(f"gap register themes expected 12, got {len(themes) if isinstance(themes, list) else 'none'}")
        else:
            for theme in themes:
                if not isinstance(theme, dict):
                    problems.append("theme entry is not an object"); continue
                for key in ("theme", "state", "evidence", "recommendation"):
                    if not theme.get(key):
                        problems.append(f"theme lacks {key}: {theme.get('theme')}")
                for rel in theme.get("evidence") or []:
                    if rel == "docs/evidence/architecture-buildout/source-decks-2026-12-26/source-manifest.json":
                        continue
                    if not (ROOT / str(rel)).exists():
                        problems.append(f"theme evidence path is absent: {rel}")
        items = reg.get("absent_buildable")
        if not isinstance(items, list) or [i.get("id") for i in items] != [f"A{n}" for n in range(1, 11)]:
            problems.append("absent_buildable is not A1..A10 in order")
        else:
            for item in items:
                if item.get("status") != "drafted":
                    problems.append(f"{item.get('id')} status is {item.get('status')!r}, not drafted")
                if item.get("location") != "docs/plans/architecture/preliminary/architecture-capability-practice.md":
                    problems.append(f"{item.get('id')} does not point to the practice document")
        pending = reg.get("live_pending")
        if not isinstance(pending, list) or len(pending) < 3:
            problems.append("live_pending items are not recorded")
    else:
        problems.append("gap-register.json could not be loaded")
    if not PRACTICE.is_file():
        problems.append("practice document is missing")
    if problems:
        bad("ARCHPRAC.3", "; ".join(problems[:8]))
    else:
        ok("ARCHPRAC.3", "gap register names 12 themes, A1-A10 drafted to the practice document, existing evidence paths and live-pending items")

raise SystemExit(1 if fail else 0)
PY
