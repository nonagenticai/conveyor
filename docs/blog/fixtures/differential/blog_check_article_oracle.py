#!/usr/bin/env python3
"""B06.7 differential oracle — `scripts/blog_check.py:check_article`, verbatim.

The functions below are copied from the homepage repo at the pinned commit, read-only:

    commit 22b1cc1a467e523c0cf4881401e63a20c94357a7
    scripts/blog_check.py — blob fe454bde268f557f30c2a918c873a3d0e10fe294
        keys/EXEMPT_DOSSIERS/RESEARCH/PR_REF_RE/GH_REPO_RE, rq_stance_mismatch,
        check_artefacts_cover_body, Finding, parse_manifest, csv, pairs, _flat,
        claim_problem, citation_re, repeated_section_ids, visible_text, sentence_count,
        heading_label_problems, questions_problems, load_taxonomy, load_sources,
        load_roles, load_rqs, load_i18n_basenames, check_article
    scripts/research.py — blob 7cad71f332ae85100bfdb38ec9dc4439ff719427
        MAX_QUOTE_WORDS, PAGES_RE, BARE_PAGES_RE, CHAPTER_RE, CITE_SPAN_RE, URL_RE,
        _normalise_section, _section, _pages, _chapter, _url, _same_url, load_dossier,
        _capture_index, check_dossier

Only the file wiring changes: the taxonomy/sources/roles/RQs/build.py and the OG directory are
arguments rather than a fixed ROOT, the article is the positional argument rather than a
`blog/*.html` glob, the dossier/capture paths are resolved under the fixture docs/blog root
(`--research-root`, which holds `sources.toml`, `taxonomy-pinned.json`, `role-map.md`,
`research-questions.md`, `build.py` and `research/`), and `_format_path` displays a dossier at
the homepage production path `docs/blog/research/<file>.toml` (articles stay `blog/<slug>.html`).
The research.py section-locator regex is renamed `RESEARCH_SECTION_RE` only because
`blog_check.py` has its own `SECTION_RE` (section ids) in the same single-file oracle. The rule
bodies — and therefore every message — are the pinned ones. A Rust `blog.check` that disagrees on
a fixture is a Rust defect, not a spec change.

    python3 -I blog_check_article_oracle.py <article.html> --home <docs/blog/... dir> \
        --og-dir <assets/og dir> [--research-root <fixture home dir>]

Prints one JSON object: {"slug": str, "findings": [[level, slug, msg], ...]}.
"""
from __future__ import annotations

import argparse
import hashlib
import json
import re
import sys
import tomllib
from datetime import date
from pathlib import Path

# Set by main() from --research-root (which defaults to --home). The fixture docs/blog root plays
# the role of the homepage repo's `docs/blog` directory: `research/` holds the dossiers, and
# `docs/blog/research/<slug>/web/index.json` capture-index `text_path` values keep the homepage's
# ROOT-relative spelling and are resolved under this root.
ROOT = Path(".")
RESEARCH_ROOT = Path(".")
RESEARCH_DIR = Path(".")
SOURCES_TOML = Path(".")

MANIFEST_RE = re.compile(r"(?s)\A<!--build\n(.*?)\n-->\n")
# Digits are allowed so a duplicate id outside the seven beats (e.g. an `rq-1` block) is still
# seen by the duplicate scan; the beat order check ignores ids it does not know.
SECTION_RE = re.compile(r'<section[^>]*\bid="([a-z0-9-]+)"')
TAG_RE = re.compile(r"<[^>]+>")
WS_RE = re.compile(r"\s+")
# A PR/issue reference must be TYPED: `PR #215`, `pull request #215`, `issue #900`. A bare `#909`
# is usually prose ("post-#909"), and treating it as a reference both failed articles that cited
# no PR and let a real citation pass as covered (audit 2026-12-11).
PR_REF_RE = re.compile(
    r"(?:\b(?:PR|pull request|issue)\s*|\b[a-z][a-z0-9_-]*[a-z0-9])#(\d{2,4})\b",
    re.IGNORECASE,
)
GH_REPO_RE = re.compile(r"github\.com/nonagenticai/([A-Za-z0-9_.-]+)")

# Keys the site pipeline reads; anything outside this set + BLOG_KEYS is an error,
# so a typo in a blog key cannot pass as "the build ignores it".
SITE_KEYS = {
    "title", "desc", "robots", "theme", "fonts", "stylesheets", "nav", "footer",
    "brand-title", "brand-sub", "scripts", "mode",
}
BLOG_KEYS = {
    "claim", "series", "audience", "roles", "topics", "rqs", "evidence",
    "sources", "published", "updated", "og-slug", "share-text", "research",
    "research-exempt",
}
# Pages under blog/ that scripts/blog_index.py generates at build time from the article
# manifests. They are pages, not articles: they carry `generated:` and no blog fields.
GENERATED_KEY = "generated"
#: `research:` is required for every article — there is no date from which it starts, so nobody
#: can backdate a page into the loophole (the old rule did exactly that). The one exemplar written
#: before the dossier mechanism existed carries `research-exempt:` with its reason; the exemption
#: is this reviewed constant, not a field an author can create for themselves.
EXEMPT_DOSSIERS = {"conveyor-as-a-game-of-life"}
#: Exactly one of these two is required (the check below decides, with no date involved).
CONDITIONAL_KEYS = {"research", "research-exempt"}
REQUIRED = SITE_KEYS | (BLOG_KEYS - CONDITIONAL_KEYS)
KNOWN = SITE_KEYS | BLOG_KEYS


class Finding:
    __slots__ = ("level", "slug", "msg")

    def __init__(self, level: str, slug: str, msg: str) -> None:
        self.level, self.slug, self.msg = level, slug, msg


def parse_manifest(text: str) -> tuple[dict[str, str] | None, str]:
    """Same contract as scripts/assemble.py: loose `key: value`, body after the block."""
    m = MANIFEST_RE.match(text)
    if not m:
        return None, text
    fields: dict[str, str] = {}
    for line in m.group(1).split("\n"):
        if not line.strip():
            continue
        key, _, val = line.partition(":")
        fields[key.strip()] = val.strip()
    return fields, text[m.end():]


def csv(value: str) -> list[str]:
    return [p.strip() for p in value.split(",") if p.strip()]


def pairs(value: str) -> list[tuple[str, str]]:
    """`a:primary, b:context` -> [(a, primary), (b, context)]."""
    out = []
    for item in csv(value):
        key, _, val = item.partition(":")
        out.append((key.strip(), val.strip()))
    return out


def _flat(text: str) -> str:
    """Whitespace-normalised text: tags stripped elsewhere, and no space before punctuation."""
    return re.sub(r" ([.,;:!?])", r"\1", WS_RE.sub(" ", text)).strip()


def claim_problem(claim: str, body: str) -> str | None:
    """The claim must open the article — in the hero lede, not anywhere in the body."""
    lede = re.search(r'(?s)<p class="lede[^"]*"[^>]*>(.*?)</p>', body)
    if not lede:
        return 'no hero lede (<p class="lede">) — the claim must open the article'
    if _flat(claim) not in _flat(visible_text(lede.group(1))):
        return "claim does not appear verbatim in the lede — it must repeat it word for word"
    return None


def citation_re(sources) -> re.Pattern:
    """A citation whose locator carries a value a reader can resolve.

    ``(source-id, ch. )`` matched the old prefix-only pattern and cited nothing. One of
    ch./§/pt./p./pp. followed by a number (arabic or roman) is the minimum, and a named
    section heading (``§ But Is It Information?``) resolves too: SOURCE-MAP's grain for a
    source read second-hand is "section heading or paragraph in the capture", and that form
    is used for book ids cited second-hand as well (e.g. ``goldratt-goal`` outside B-001).
    A captured page's url is likewise a locator — SOURCE-MAP allows "a section heading or a
    URL" — so ``https?://…`` is accepted after a registered source id, and nowhere else.
    The heading must start with a letter, so ``§ .`` is still not a locator.
    """
    return re.compile(
        r"\((%s),\s*(ch\.\s*[0-9IVXLC]+|§\s*[0-9IVXLC][0-9IVXLC.]*|pt\.\s*[0-9IVXLC]+|p{1,2}\.\s*\d+|§\s*[^\W\d_][^)]{2,}|https?://[^\s)]+)"
        % "|".join(sorted(map(re.escape, sources)))
    )


def repeated_section_ids(body: str) -> list[str]:
    """Section ids used more than once: two sections claiming one beat."""
    ids = SECTION_RE.findall(body)
    return sorted({i for i in ids if ids.count(i) > 1})


def visible_text(fragment: str) -> str:
    text = re.sub(r"(?s)<(script|style)\b.*?</\1>", " ", fragment)
    return WS_RE.sub(" ", TAG_RE.sub(" ", text)).strip()


def sentence_count(text: str) -> int:
    return len(re.findall(r"[.!?](?:\s|$)", text.strip()))


def heading_label_problems(body: str, labels: dict[str, str]) -> list[str]:
    """§8.1: a heading phrased as the beat label is scaffolding, not the reader's question.

    Only the seven fixed labels are machine-detectable ("The claim", "The evidence"); whether a
    chosen question is a good one stays review-only (§13 row 12).
    """

    def normalise(text: str) -> str:
        return re.sub(r"[\s.?!]+", " ", text).strip().casefold()

    label_set = {normalise(v) for v in labels.values()}
    problems = []
    for raw in re.findall(r"(?s)<h2\b[^>]*>(.*?)</h2>", body):
        shown = visible_text(raw)
        if shown.rstrip().endswith("?"):
            # Already a question. "What is still unproven?" is label text but it is also a
            # question, and four of the corpus' best articles use exactly that form; the
            # checker can see the shape, not the quality (§13 row 12 keeps quality review-only).
            continue
        if normalise(shown) in label_set:
            problems.append(
                f"<h2> '{shown}' is the beat label, not the question a reader would ask — "
                "§8.1 requires the heading phrased as the question"
            )
    return problems


def questions_problems(section: str) -> list[str]:
    """The retrieval Q&A block's shape: 3–5 `<dt>`/`<dd>` pairs, each answer ≤ 60 words.

    §8 makes this block the way the chat answers from the article, so a pair that cannot be
    returned alone — too few, unpaired, or too long — is a retrieval defect, not a style nit.
    """
    asks = re.findall(r"(?s)<dt\b[^>]*>(.*?)</dt>", section)
    answers = re.findall(r"(?s)<dd\b[^>]*>(.*?)</dd>", section)
    out: list[str] = []
    if len(asks) != len(answers):
        out.append(
            f"the questions block has {len(asks)} <dt> and {len(answers)} <dd>; every question needs one answer"
        )
    n = len(answers)
    if not 3 <= n <= 5:
        out.append(f"the questions block has {n} pairs; §8 requires 3–5")
    for i, answer in enumerate(answers, 1):
        words = len(visible_text(answer).split())
        if words > 60:
            out.append(f"questions answer {i} is {words} words; the cap is 60")
    return out


def rq_stance_mismatch(manifest_rqs: str, meta: dict) -> str | None:
    """The article and its dossier must concern the SAME research questions; the stance is the
    writer's, not the researcher's.

    The dossier proposes ids; the writer decides whether the piece supports, complicates or
    refutes each one (docs/blog/research/README.md). Comparing `id:stance` made a legitimate
    writer's stance a failure, so only the ids are compared here (2026-12-11).
    """
    have = sorted(r for r, _ in pairs(manifest_rqs))
    want = sorted(str(x).split(":", 1)[0] for x in (meta.get("rqs") or []))
    if have != want:
        return f"rqs: {have} but the dossier records {want}"
    return None


def check_artefacts_cover_body(dossier: Path, text: str) -> list[str]:
    """§13 row 5, the machine half: the article's own references must be in its dossier.

    An article cites its evidence inline — a PR number, a repository link. If the dossier
    behind the article does not carry that reference in an `[[artefact]]` ref, the claim has
    no recorded artefact and the reader cannot check it. Whether the artefact actually
    supports the claim stays a review judgement (§13 says so).
    """
    try:
        data = tomllib.loads(dossier.read_text(encoding="utf-8"))
    except (OSError, tomllib.TOMLDecodeError):
        return []  # the ledger gate names an unreadable dossier; do not double-report it
    refs = " ".join(str(a.get("ref", "")) for a in data.get("artefact") or [])
    problems = []
    # A numeric HTML entity (`&#8212;` is an em dash) reads as a PR number to the pattern and
    # fails an article that cites no PR at all (audit 2026-12-09). Drop entities before scanning.
    body = re.sub(r"&#\d+;", "", text)
    for n in sorted(set(PR_REF_RE.findall(body))):
        # Not a bare substring: `#19` is inside `#194`, and a short reference must not be
        # considered covered by a longer one.
        if not re.search(rf"#{re.escape(n)}(?!\d)", refs):
            problems.append(f"cites PR #{n} but no dossier artefact names it (§13 row 5)")
    for repo in sorted(set(GH_REPO_RE.findall(body))):
        if repo not in refs:
            problems.append(
                f"links github.com/nonagenticai/{repo}, which no dossier artefact names "
                "(§13 row 5)"
            )
    return problems


# --------------------------------------------------------------------- vendored research.py ledger
#
# Copied from `scripts/research.py` at homepage commit 22b1cc1a (blob
# 7cad71f332ae85100bfdb38ec9dc4439ff719427), lines 281–628. Only the path wiring changed:
# `ROOT`/`RESEARCH_DIR`/`SOURCES_TOML` are set from --research-root in main(), and capture
# `text_path` values (homepage ROOT-relative, `docs/blog/research/<slug>/…`) are resolved through
# `_resolve_capture` under this fixture root.

MAX_QUOTE_WORDS = 15

#: Prefer an explicit page marker; a bare range is the fallback. Without this, "ch. 4,
#: pp. 31–32" parses its *chapter* as the page.
PAGES_RE = re.compile(r"\bpp?\.?\s*(\d+)\s*(?:[–—−-]\s*(\d+))?")
BARE_PAGES_RE = re.compile(r"\b(\d+)\s*(?:[–—−-]\s*(\d+))?\b")
CHAPTER_RE = re.compile(r"(?:ch(?:apter)?\.?\s*)([\w.]+)", re.IGNORECASE)
RESEARCH_SECTION_RE = re.compile(r"§\s*(.+)$", re.MULTILINE)
CITE_SPAN_RE = re.compile(r'<span class="cite">\((.*?)\)</span>', re.DOTALL)
URL_RE = re.compile(r"https?://\S+")


def _format_path(path: Path) -> str:
    """The ledger's message prefix for a fixture path: strip the fixture root, like the
    homepage's `.replace(str(ROOT) + "/", "")` (blog_check.py:521) strips the repo root.

    Wiring only: the fixture root plays the role of the homepage repo's `docs/blog`, so a
    dossier under `<root>/research/…` is shown at its production path
    `docs/blog/research/….toml` (homepage production strips only the repo ROOT), and an article
    path outside the research root is shown at the production path `blog/<name>.html` so the
    messages do not depend on how the fixture was passed on argv."""
    text = str(path)
    root_prefix = str(ROOT) + "/"
    if text.startswith(root_prefix):
        rel = text[len(root_prefix):]
        if rel.startswith("research/"):
            return f"docs/blog/{rel}"
        return rel
    if path.suffix == ".html":
        return f"blog/{path.name}"
    return text


def _normalise_section(text: str) -> str:
    """A section locator as a comparable string: case, quotes and terminal punctuation dropped."""
    text = text.strip().strip("`\"'“”‘’ ").lower()
    text = re.sub(r"[.;:]+$", "", text)
    return re.sub(r"\s+", " ", text)


def _section(text: str) -> str | None:
    m = RESEARCH_SECTION_RE.search(text or "")
    return _normalise_section(m.group(1)) if m else None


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


def _url(text: str) -> str | None:
    """The url a citation locator carries, if it is one; trailing punctuation is not part of it.

    SOURCE-MAP allows a source read second-hand to be cited by "a section heading or a URL",
    so a captured page's url is a locator in its own right.
    """
    m = URL_RE.search(text or "")
    return m.group(0) if m else None


def _same_url(a: str, b: str) -> bool:
    """Whether two urls name the same capture, ignoring a trailing slash or trailing `.,;:`."""
    def normalise(url: str) -> str:
        return re.sub(r"[/.,;:]+$", "", (url or "").strip())

    left = normalise(a)
    return bool(left) and left == normalise(b)


def load_dossier(path: Path) -> dict:
    return tomllib.loads(path.read_text(encoding="utf-8"))


def _capture_index(slug: str) -> dict[str, dict]:
    """This dossier's committed capture index, url -> row (empty when there is none)."""
    index = RESEARCH_DIR / slug / "web" / "index.json"
    try:
        rows = json.loads(index.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError):
        return {}
    if not isinstance(rows, list):
        return {}
    return {
        str(row.get("url", "")).strip(): row
        for row in rows
        if isinstance(row, dict) and str(row.get("url", "")).strip()
    }


def _resolve_capture(rel: str) -> Path:
    """Resolve a capture `text_path` under the fixture root.

    The homepage stores `docs/blog/research/<slug>/web/<file>` relative to the repo root. Here
    the same spelling is mapped onto the fixture docs/blog root's `research/` directory; any
    other relative path resolves against the fixture root itself.
    """
    prefix = "docs/blog/research/"
    if rel.startswith(prefix):
        return (RESEARCH_DIR / rel[len(prefix):]).resolve()
    return (ROOT / rel).resolve()


def check_dossier(path: Path, article: Path | None = None,
                  declared_sources: set[str] | None = None) -> list[str]:
    """Every way a dossier (or its article) breaks the citation contract. Empty = green.

    ``declared_sources`` is the article's manifest ``sources:`` set: a source the article
    lists must have a claim here, so a dossier cannot be a placeholder that names nothing.
    """
    bad: list[str] = []
    shown_path = _format_path(path)
    try:
        data = load_dossier(path)
    except (OSError, tomllib.TOMLDecodeError) as exc:
        return [f"{shown_path}: cannot read: {exc}"]

    meta = data.get("meta") or {}
    slug = str(meta.get("slug") or "").strip()
    if not slug:
        bad.append(f"{shown_path}: [meta] has no slug")
    captured = _capture_index(slug) if slug else {}

    # EVERY row in the capture index is evidence, not only the rows a claim happens to name. A
    # row whose text_path is missing (a wrong slug directory, a deleted file) proves nothing and
    # passed silently when unchecked — found 2026-12-11: three rows of one index pointed at
    # `what-we-do-not-know-about-scale/`, a directory that never existed. A recorded hash that no
    # longer matches means the captured text was edited after the fact.
    for url, row in sorted(captured.items()):
        rel = str(row.get("text_path") or "").strip()
        capture_file = _resolve_capture(rel) if rel else None
        if capture_file is not None:
            try:
                capture_file.relative_to(ROOT.resolve())
            except ValueError:
                bad.append(f"{shown_path}: capture {url!r} points outside the repo: {rel}")
                continue
        if not rel or capture_file is None or not capture_file.is_file():
            bad.append(f"{shown_path}: capture {url!r} names a missing file: {rel or '(none)'}")
        elif capture_file.stat().st_size == 0:
            bad.append(f"{shown_path}: capture {url!r} is empty: {rel}")
        else:
            want = str(row.get("text_sha256") or "")
            if not want:
                # Existence alone lets a hand-authored row stand for a capture nobody recorded.
                bad.append(
                    f"{shown_path}: capture {url!r} records no text_sha256 — re-run "
                    f"`python3 scripts/research.py web {url} --slug {slug or '<slug>'}` so the "
                    f"captured text is pinned"
                )
            else:
                got = hashlib.sha256(capture_file.read_bytes()).hexdigest()
                if got != want:
                    bad.append(
                        f"{shown_path}: capture {url!r} changed after it was recorded "
                        f"(sha256 {got[:12]} != {want[:12]}) — re-capture it and update the claim"
                    )

    registry = tomllib.loads(SOURCES_TOML.read_text(encoding="utf-8")) if SOURCES_TOML.exists() else {}
    claims_by_source: dict[str, list[dict]] = {}
    forms_by_source: dict[str, str | None] = {}
    kinds_by_source: dict[str, set[str]] = {}
    for source in data.get("source") or []:
        sid = source.get("id", "")
        if sid not in registry:
            bad.append(f"{shown_path}: source '{sid}' is not in docs/blog/sources.toml")
        registry_kind = (registry.get(sid) or {}).get("kind")
        # `form` (sources.toml) names the work's shape: a paper has pages but no chapters. Fail
        # closed on an unknown value — a typo must not silently fall back to the book rule.
        registry_form = (registry.get(sid) or {}).get("form")
        if registry_form not in (None, "paper", "book"):
            bad.append(f"{shown_path}: source '{sid}' has form {registry_form!r}; form must be paper or book")
        forms_by_source[sid] = registry_form
        claims = source.get("claim") or []
        if not claims:
            bad.append(f"{shown_path}: source '{sid}' has no claim")
        for i, claim in enumerate(claims, 1):
            where = f"{shown_path}: {sid} claim {i}"
            if not claim.get("text"):
                bad.append(f"{where}: no text")
            # A book is cited second-hand (BLOG-SPEC §4): a secondary claim carries the captured
            # source's url and a locator the capture supports — a section heading, or the capture's
            # own chapter and page range when it is paginated. The url must be in the committed
            # capture index, so the claim cannot point at something nobody fetched.
            kind = claim.get("kind") or registry_kind
            sections = _normalise_section(str(claim.get("sections") or ""))
            has_pages = _pages(claim.get("pages", "")) is not None
            if kind == "secondary":
                url = str(claim.get("url") or "").strip()
                capture_dir = f"docs/blog/research/{slug or '<slug>'}/web"
                if not url:
                    bad.append(
                        f"{where}: a secondary claim needs the captured url — run "
                        f"`python3 scripts/research.py web <url> --slug {slug or '<slug>'}` "
                        f"and record `url = \"<url>\"`"
                    )
                if not sections and not (has_pages and _chapter(claim.get("chapters", ""))):
                    bad.append(
                        f"{where}: a secondary claim needs a locator the capture supports — a "
                        f"`sections` heading, or the capture's chapter and page range "
                        f"(see {capture_dir}/)"
                    )
                if url and url not in captured:
                    bad.append(
                        f"{where}: url {url!r} has no capture in {capture_dir}/index.json — run "
                        f"`python3 scripts/research.py web {url} --slug {slug or '<slug>'}` "
                        f"and commit the capture"
                    )
                elif url:
                    # A row in the index is not a capture: its `text_path` must resolve to a
                    # committed, non-empty file under the repo, or the claim cites a file
                    # nobody has. Substring-checking the page text would be review, not a gate.
                    rel = str(captured[url].get("text_path") or "").strip()
                    if not rel:
                        bad.append(
                            f"{where}: the capture for {url!r} in {capture_dir}/index.json has "
                            f"no text_path — the capture file is unrecorded"
                        )
                    else:
                        capture_file = _resolve_capture(rel)
                        try:
                            capture_file.relative_to(ROOT.resolve())
                        except ValueError:
                            bad.append(
                                f"{where}: the capture for {url!r} points outside the repo: {rel}"
                            )
                        else:
                            if not capture_file.is_file():
                                bad.append(
                                    f"{where}: the capture for {url!r} is missing: {rel}"
                                )
                            elif capture_file.stat().st_size == 0:
                                bad.append(
                                    f"{where}: the capture for {url!r} is empty: {rel}"
                                )
            else:
                if not has_pages:
                    bad.append(f"{where}: pages must be a page or range, e.g. 'pp. 31–33'")
                # A journal article has no chapters: a `form = "paper"` primary carries pages only
                # (a chapter recorded anyway is accepted); everything else needs both.
                if registry_form != "paper" and not _chapter(claim.get("chapters", "")):
                    bad.append(f"{where}: chapters must name the chapter, e.g. 'ch. 4'")
            quote = claim.get("quote")
            if quote:
                if len(quote.split()) > MAX_QUOTE_WORDS:
                    bad.append(f"{where}: quote is {len(quote.split())} words; the cap is {MAX_QUOTE_WORDS}")
                if not sections and "page" not in claim:
                    bad.append(f"{where}: a quote needs its own page (or a section locator)")
        claims_by_source.setdefault(sid, []).extend(claims)
        # Fail closed: the validation branch above treats every claim that is not explicitly
        # `secondary` as primary, so the corroboration check must see the same thing. A registry
        # entry with no `kind` therefore still counts as a primary reading, not as neither.
        kinds_by_source.setdefault(sid, set()).update(
            "secondary" if (claim.get("kind") or registry_kind) == "secondary" else "primary"
            for claim in claims
        )

    # A directly-read paper is a primary source with no chapters, so the page rule alone can pass
    # on a single reading. Require one captured secondary corroboration in the same dossier; the
    # secondary branch above validates that claim's url and locator.
    for sid in sorted(claims_by_source):
        if forms_by_source.get(sid) != "paper":
            continue
        kinds = kinds_by_source.get(sid, set())
        if "primary" in kinds and "secondary" not in kinds:
            bad.append(
                f"{shown_path}: source '{sid}' is a directly-read paper (form = \"paper\"); it also needs "
                f"a captured review/summary as a secondary corroboration (its url plus a § heading, "
                f"or its own pages) — capture "
                f"it with `python3 scripts/research.py web <url> --slug {slug or '<slug>'}`"
            )

    artefacts = data.get("artefact") or []
    for i, artefact in enumerate(artefacts, 1):
        where = f"{shown_path}: artefact {i}"
        if not artefact.get("claim"):
            bad.append(f"{where}: no claim")
        if not artefact.get("ref"):
            bad.append(f"{where}: no ref (repo path@commit, PR, run id, or metric+date)")
        if not artefact.get("date"):
            bad.append(f"{where}: no date")
        # An artefact that rests on a fetched page may name that page with `capture = "<url>"`.
        # It must resolve to the committed capture, and the capture's recorded hash must still
        # match the file — an edited capture silently rewrites the evidence behind the claim.
        url = str(artefact.get("capture") or "").strip()
        if url:
            capture_dir = f"docs/blog/research/{slug or '<slug>'}/web"
            row = captured.get(url) if isinstance(captured, dict) else None
            if not row:
                bad.append(
                    f"{where}: capture {url!r} has no capture in {capture_dir}/index.json — run "
                    f"`python3 scripts/research.py web {url} --slug {slug or '<slug>'}`"
                )
            else:
                rel = str(row.get("text_path") or "").strip()
                capture_file = _resolve_capture(rel) if rel else None
                if not rel or capture_file is None or not capture_file.is_file():
                    bad.append(f"{where}: the capture for {url!r} has no readable text file")
                elif capture_file.stat().st_size == 0:
                    bad.append(f"{where}: the capture for {url!r} is empty: {rel}")
                else:
                    want = str(row.get("text_sha256") or "")
                    if not want:
                        bad.append(
                            f"{where}: the capture for {url!r} records no text_sha256 — re-run "
                            f"`python3 scripts/research.py web {url} --slug {slug or '<slug>'}`"
                        )
                    else:
                        got = hashlib.sha256(capture_file.read_bytes()).hexdigest()
                        if got != want:
                            bad.append(
                                f"{where}: the capture for {url!r} changed after it was recorded "
                                f"(sha256 {got[:12]} != {want[:12]}) — re-capture it and update the claim"
                            )

    claims = [claim for source_claims in claims_by_source.values() for claim in source_claims]
    if not claims and not artefacts:
        bad.append(f"{shown_path}: the dossier has no source claim and no artefact — it proves nothing")
    for sid in sorted(set(declared_sources or ()) - set(claims_by_source)):
        bad.append(f"{shown_path}: the article lists '{sid}' in sources: but the dossier has no claim for it")

    if article is not None and article.exists():
        shown_article = _format_path(article)
        text = article.read_text(encoding="utf-8")
        for inner in CITE_SPAN_RE.findall(text):
            sid, _, rest = inner.partition(",")
            sid = sid.strip()
            candidates = claims_by_source.get(sid, [])
            if not candidates:
                bad.append(f"{shown_article}: cites '{sid}' but the dossier has no claim for it")
                continue
            # A section citation (`§ <heading>`) matches a secondary claim's `sections` locator; a
            # page citation matches the primary claim's page range exactly as before.
            section = _section(rest) if "§" in rest else None
            if section is not None:
                ok = any(
                    _normalise_section(str(claim.get("sections") or ""))
                    and section in _normalise_section(str(claim.get("sections") or ""))
                    for claim in candidates
                )
                if not ok:
                    bad.append(
                        f"{shown_article}: citation ({inner}) is not covered by a dossier section for '{sid}'"
                    )
                continue
            # A capture url is a locator too (SOURCE-MAP: "a section heading or a URL"). It
            # must be one the dossier's claims for this source record, so a bare url nobody
            # captured cannot be used to cite the source. Checked before `_pages`, which would
            # otherwise read a url's digits as a page range.
            url = _url(rest)
            if url is not None:
                if not any(_same_url(url, str(claim.get("url") or "")) for claim in candidates):
                    bad.append(
                        f"{shown_article}: citation ({inner}) names a url no dossier claim for "
                        f"'{sid}' records"
                    )
                continue
            span = _pages(rest)
            if span is None:
                bad.append(f"{shown_article}: citation ({inner}) has no page range or section")
                continue
            chapter = _chapter(rest)
            ok = False
            for claim in candidates:
                have = _pages(claim.get("pages", ""))
                if have and have[0] <= span[0] and span[1] <= have[1]:
                    if chapter is None or chapter == _chapter(claim.get("chapters", "")):
                        ok = True
                        break
            if not ok:
                bad.append(
                    f"{shown_article}: citation ({inner}) is not covered by a dossier claim for '{sid}'"
                )
    elif article is not None:
        bad.append(f"{_format_path(article)}: article not found")
    return bad


# --------------------------------------------------------------------- context

def load_taxonomy(home):
    return json.loads((home / "taxonomy-pinned.json").read_text(encoding="utf-8"))


def load_sources(home):
    with (home / "sources.toml").open("rb") as fh:
        return set(tomllib.load(fh))


def load_roles(home):
    """Role ids are the first cell of every table row whose id is backticked-kebab."""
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
    """`RQ-1 — title` (or `### RQ-1 — title`) followed by a `status:` line.

    The heading form is deliberately accepted both ways: scripts/blog_index.py parses
    the same file and requires the block to start at the line (no `###`), so the register
    drops the markdown heading prefix. Accepting both keeps a later edit from silently
    reading every status as `unknown`.
    """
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
    """The page set build.py renders per locale.

    Homepage imports `build`; the standalone oracle reads the same `I18N_PAGES` literal from
    the pinned `build.py` fixture copy, so it runs under `python3 -I` with no repo checkout.
    """
    src = (home / "build.py").read_text(encoding="utf-8")
    m = re.search(r"I18N_PAGES:\s*set\[str\]\s*=\s*\{(.*?)\n\}", src, re.S)
    return set(re.findall(r'"([^"]+)"', m.group(1))) if m else set()


# --------------------------------------------------------------------- checks

def check_article(path: Path, ctx: dict, findings: list[Finding], og_dir: Path) -> dict | None:
    slug = path.stem
    text = path.read_text(encoding="utf-8")

    def bad(msg: str) -> None:
        findings.append(Finding("error", slug, msg))

    def warn(msg: str) -> None:
        findings.append(Finding("warn", slug, msg))

    fields, body = parse_manifest(text)
    if fields is None:
        bad("no <!--build ... --> manifest at the top of the file")
        return None
    if GENERATED_KEY in fields:
        return None  # a build-time generated page, not an article
    if slug.startswith("fixture-"):
        # blog/ is the PUBLISHED directory: anything here is served and sitemapped.
        # blog_index has no fixture carve-out, so a fixture publishes a real page.
        bad(f"{path.name} is in blog/, the published directory — fixtures belong under docs/blog/fixtures/")
        return None

    missing = REQUIRED - fields.keys()
    if missing:
        bad(f"manifest is missing: {', '.join(sorted(missing))}")
    unknown = fields.keys() - KNOWN
    if unknown:
        bad(f"manifest has keys the pipeline does not know: {', '.join(sorted(unknown))}")

    # -- slug ---------------------------------------------------------------
    if not re.fullmatch(r"[a-z0-9]+(?:-[a-z0-9]+)*", slug):
        bad("slug is not kebab-case")
    if len(slug.split("-")) > 6:
        bad(f"slug is {len(slug.split('-'))} words; the cap is 6")
    if f"{slug}.html" in ctx["i18n"]:
        bad(f"'{slug}.html' is in I18N_PAGES — an EN-only blog basename must not collide with it")

    # -- title / desc -------------------------------------------------------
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

    # -- claim --------------------------------------------------------------
    claim = fields.get("claim", "")
    if not claim:
        bad("claim is empty")
    else:
        if len(claim) > 200:
            bad(f"claim is {len(claim)} chars; the cap is 200")
        if sentence_count(claim) != 1:
            bad("claim must be exactly one sentence")
        problem = claim_problem(claim, body)
        if problem:
            bad(problem)

    # -- labels -------------------------------------------------------------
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

    # -- roles --------------------------------------------------------------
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

    # -- research questions -------------------------------------------------
    rq_pairs = pairs(fields.get("rqs", ""))
    for rid, stance in rq_pairs:
        if rid not in ctx["rqs"]:
            bad(f"research question '{rid}' is not in research-questions.md")
        if stance not in tax["stance"]:
            bad(f"{rid} has stance '{stance}', not one of {sorted(tax['stance'])}")

    # -- sources: declared == cited ----------------------------------------
    declared = set(csv(fields.get("sources", ""))) - {"none", ""}
    for sid in declared:
        if sid not in ctx["sources"]:
            bad(f"source '{sid}' is not in sources.toml")
    if ctx["sources"]:
        cite_re = citation_re(ctx["sources"])
        # A citation is the one inside a `<span class="cite">`; the dossier ledger reads the
        # same spans, so a plain-text citation would satisfy this file and escape that one.
        # Extracting from spans only, and rejecting loose matches, keeps the two gates aligned.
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

    # -- dates --------------------------------------------------------------
    try:
        pub = date.fromisoformat(fields.get("published", ""))
        upd = date.fromisoformat(fields.get("updated", ""))
        if upd < pub:
            bad("updated is earlier than published")
    except ValueError as exc:
        bad(f"published/updated must be YYYY-MM-DD ({exc})")

    # -- research dossier ---------------------------------------------------
    # An article's claims are only as good as the evidence file behind them. EVERY article names
    # one, and every citation must be covered by a claim in it — a book list is not a citation
    # and a plausible page number is not a source. The ledger lives in scripts/research.py so the
    # researcher's own command and this gate run the same rule. The exception is the one exemplar
    # that predates the mechanism, named in EXEMPT_DOSSIERS and carrying a stated reason; a date
    # is never the reason, because a date can be chosen by the author.
    dossier_rel = fields.get("research", "").strip()
    exempt = fields.get("research-exempt", "").strip()
    if exempt and slug not in EXEMPT_DOSSIERS:
        bad(f"research-exempt is not available for '{slug}' — the exemption list is a reviewed "
            f"constant in scripts/blog_check.py, not a manifest field")
    if not dossier_rel and not exempt:
        bad("no research: dossier — every article names its evidence file "
            f"(docs/blog/research/{slug}.toml; see scripts/research.py)")
    if dossier_rel:
        rel = Path(dossier_rel)
        if rel.is_absolute() or ".." in rel.parts or rel.suffix != ".toml" \
                or rel.parts[0] != "research":
            bad(f"research: '{dossier_rel}' must be a relative path under docs/blog/research/*.toml")
        else:
            dossier = RESEARCH_ROOT / rel
            if not dossier.exists():
                bad(f"research: '{dossier_rel}' does not exist")
            else:
                for problem in check_dossier(dossier, path, declared_sources=declared):
                    bad(problem.replace(str(ROOT) + "/", ""))
                for problem in check_artefacts_cover_body(dossier, text):
                    bad(problem)
                meta = tomllib.loads(dossier.read_text(encoding="utf-8")).get("meta") or {}
                mismatch = rq_stance_mismatch(fields.get("rqs", ""), meta)
                if mismatch:
                    bad(mismatch)

    # -- scripts ------------------------------------------------------------
    # assemble.py pastes the value verbatim after `/assets/js/`, and the cache-buster
    # only rewrites paths it recognises — so a name without `.js` silently 404s and
    # ships uncachebusted. Catch it here rather than in a browser console.
    for entry in csv(fields.get("scripts", "")):
        if not entry.endswith(".js") or "/" in entry:
            bad(f"scripts: '{entry}' must be a bare file name ending in .js (e.g. blog-filter.js)")

    # -- sharing ------------------------------------------------------------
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
        # Cards are rendered offline by headless Chrome (`og_cards.py --slug`) and
        # committed — the build itself hard-fails on a declared og-slug with no card,
        # so this is an error here too: fail at the author's terminal, not in CI.
        bad(f"no card at assets/og/{og}.png (python3 scripts/og_cards.py --slug {og}, then commit)")

    # -- the seven beats ----------------------------------------------------
    ids = SECTION_RE.findall(body)
    repeated = repeated_section_ids(body)
    if repeated:
        bad(f"section id(s) appear more than once: {', '.join(repeated)}")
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
    else:
        block = re.search(r'(?s)<section\b[^>]*\bid="questions"[^>]*>.*?</section>', body)
        for problem in questions_problems(block.group(0) if block else ""):
            bad(problem)

    # -- headings are questions (§8.1) --------------------------------------
    for problem in heading_label_problems(body, tax.get("beats", {}).get("labels") or {}):
        bad(problem)

    # -- length -------------------------------------------------------------
    words = len(visible_text(body).split())
    lo, hi = band
    if not lo <= words <= hi:
        bad(f"{words} words; {series or 'this series'} expects {lo}–{hi}")

    return {
        "id": slug,
        "slug": slug,
        "url": f"/blog/{slug}",
        "title": title,
        "desc": m.group(1) if m else "",
        "claim": claim,
        "series": series,
        "audience": audiences,
        "topics": topics,
        "roles": [{"id": r, "relevance": rel} for r, rel in role_pairs],
        "rqs": [{"id": r, "stance": s} for r, s in rq_pairs],
        "evidence": evidence,
        "sources": sorted(declared),
        "published": fields.get("published", ""),
        "updated": fields.get("updated", ""),
        "words": words,
        "share_text": share,
        "og": f"/assets/og/{og}.png" if og else "",
    }


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("article")
    parser.add_argument("--home", required=True)
    parser.add_argument("--og-dir", required=True)
    parser.add_argument(
        "--research-root",
        default=None,
        help="the fixture docs/blog root holding research/ dossiers and sources.toml "
             "(defaults to --home)",
    )
    args = parser.parse_args(argv)

    home = Path(args.home)
    research_root = Path(args.research_root) if args.research_root else home
    global ROOT, RESEARCH_ROOT, RESEARCH_DIR, SOURCES_TOML
    RESEARCH_ROOT = research_root
    ROOT = research_root
    RESEARCH_DIR = research_root / "research"
    SOURCES_TOML = research_root / "sources.toml"

    ctx = {
        "tax": load_taxonomy(home),
        "sources": load_sources(home),
        "roles": load_roles(home),
        "rqs": load_rqs(home),
        "i18n": load_i18n_basenames(home),
    }
    findings: list[Finding] = []
    article = Path(args.article)
    result = check_article(article, ctx, findings, Path(args.og_dir))
    slug = result["slug"] if isinstance(result, dict) else article.stem
    print(json.dumps({
        "slug": slug,
        "findings": [[f.level, f.slug, f.msg] for f in findings],
    }, ensure_ascii=False))
    return 0


if __name__ == "__main__":
    sys.exit(main())
