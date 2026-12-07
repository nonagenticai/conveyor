#!/usr/bin/env python3
"""Static-site build for nonagentic.ai — single source of truth.

Assembles the deployable site into ``dist/`` (what the Docker image copies). This
is the one pipeline: it subsumes the SEO/accessibility transforms that
``seo_a11y_fix.py`` used to apply in place, and will grow to externalize inline
scripts/styles, self-host vendored assets, compute the CSP hash list, and emit a
client-side search index.

Phased rollout (see plan): this file starts at Phase 0 — copy the current pages
through the (idempotent) SEO/a11y transform into ``dist/``, copy static assets,
and write the sitemap. Output must be byte-identical to the currently-served
site, which is the golden baseline every later phase diffs against.

Run: ``python3 scripts/build.py``  (or ``make build``).
"""
from __future__ import annotations

import functools
import hashlib
import json
import re
import shutil
import sys
from pathlib import Path
from urllib.parse import quote

import assemble as asm
import blog_index
import feed
import i18n
import repos
import seo_a11y_fix as seo

ROOT = Path(__file__).resolve().parent.parent
DIST = ROOT / "dist"

# A2UI surface injection is stdlib-only; the compiled artifacts are committed, so the
# site build never needs the A2UI SDK (scripts/a2ui_build.py runs offline).
sys.path.insert(0, str(ROOT))
from site_a2ui import inject as a2ui_inject  # noqa: E402

A2UI_DIR = ROOT / "assets" / "a2ui"

# Pages built into every language under a /<lang>/ path prefix (slices 1+2 of the
# site-wide i18n rollout). Every other page is EN-only: its shared chrome still
# carries data-tr markers, which i18n.apply strips for EN — leaving it byte-identical.
I18N_PAGES: set[str] = {
    "index.html", "commonpractice.html", "specra.html", "six-questions.html",
    "control-plane.html", "enterprise-mcp.html", "n8n-nodes.html",
    "portoser.html", "raisemytickets.html", "writing.html",
    "non-agentic.html", "how-it-works.html", "agent.html", "care-bus.html",
    # slice 4 — the book showcase
    # (previously EN-only oversights: no data-tr markers, absent from this set).
    "book.html",
    # slice 5 — the governed-execution use-cases landing page (re-keyed from a raw
    # EN-only rewrite into the i18n pipeline; uc.* keys + meta.use-cases.*).
    "use-cases.html",
    # Public-repo redesign — the two new top-level pages.
    "applications.html", "open-source.html",
    # slice 6 — legal & company: privacy, terms, lineage. The translated privacy /
    # terms intros carry an "English version prevails" sentence (see i18n catalogs).
    "privacy.html", "terms.html", "lineage.html",
    # Poppy engineering note. Its SVG figure labels are marked too — the diagrams are
    # read as text (they carry the protocol steps), not as decoration. poppy-slides is
    # deliberately NOT translated (George, 2026-11-19).
    "poppy.html",
    # slice 3 — the 23 specra/* service subpages (basename match; no collisions
    # with root/book pages). Shared chrome + service-directory keys are reused
    # across all of them; per-page keys are specra-<stem>.*.
    # (networking + electrical + rack folded into connectivity; auth + admin
    # folded into core — see specralabs org restructure.)
    "audio.html", "automation.html", "blueprint.html",
    "catalog.html", "commerce.html", "concierge.html", "connectivity.html",
    "core.html", "data-intelligence.html", "design.html", "export.html",
    "files.html", "geometry.html", "gitops.html", "hvac.html", "lighting.html",
    "placement.html", "port-detection.html", "portal.html",
    "security.html", "segmentation.html", "shades.html", "video.html",
}


def assembled_doc(src: Path) -> str:
    """The full pre-transform HTML for a page.

    Migrated pages (front-matter manifest + body) are assembled from the shared
    partials by assemble.py; legacy/bespoke pages with no manifest (book/interview.html) are used as-is. Either way the result is what the
    seo_a11y_fix transform + externalisation pipeline runs on.

    A manifest with ``generated:`` is a *stub*: its <main> is filled from the article
    manifests on every build (``blog_index.render``), so the listing and the RQ
    dashboard can never be stale. Generation lives here rather than in ``build_pages``
    so the sitemap and the search index — which also call this — see the real content.
    """
    text = src.read_text(encoding="utf-8")
    out = asm.assemble_source(text, src)
    doc = out if out is not None else text
    fields, _ = asm.parse_manifest(text)
    if fields and fields.get("generated"):
        doc = blog_index.render(doc, fields)
    # <!--repos:<app-id>--> is replaced from data/repositories.json (build-time, no network).
    return repos.render(doc)


_HREF_ROOT = re.compile(r'href="(/[^"]*)"')
# Root-absolute hrefs that spell out this site's own origin. The brand logo and the
# `<lang>#projects` nav links are authored this way, so without a rewrite a reader on
# /zh/ clicks through to the English front door.
_HREF_SELF = re.compile(r'href="(https?://(?:www\.)?nonagentic\.ai)((?:[/?#][^"]*)?)"')


@functools.lru_cache(maxsize=None)
def localized_paths(lang: str) -> frozenset[str]:
    """Every URL path this build emits a localized variant for.

    Derived from the same predicate that decides where ``build_pages`` writes
    (``is_i18n_page``), so adding a page to ``I18N_PAGES`` makes every link to it
    follow the reader with no second list to keep in sync. Nested pages are
    included (``specra/audio.html`` -> ``/specra/audio``); the EN-only trees
    (``book/``, ``n8n-nodes/``, ``knowledge/``) fall out because their basenames
    are absent from ``I18N_PAGES`` or the knowledge path guard rejects them.
    """
    out = {"/"}
    for src in discover_pages():
        if not is_i18n_page(src):
            continue
        rel = src.relative_to(ROOT).as_posix()
        if rel == "index.html":
            continue
        out.add("/" + rel[: -len(".html")])
    return frozenset(out)


def localize_path(path: str, lang: str) -> str | None:
    """The localized URL for a root-relative path, or None when none exists.

    ``path`` must already be free of query and fragment. The ``.html`` form and a
    trailing slash both normalize onto the clean URL that the canonical link, the
    language switcher and nginx's ``try_files`` already use.
    """
    if lang == "en" or not path.startswith("/") or path.startswith("//"):
        return None
    p = path.rstrip("/") or "/"
    if p.endswith(".html"):
        p = p[: -len(".html")]
    if p in ("", "/", "/index"):
        return f"/{lang}/"
    return f"/{lang}{p}" if p in localized_paths(lang) else None


def _retarget_lang_param(query: str, lang: str) -> str:
    """Point an authored ``?lang=<code>`` at the language the page is rendered in.

    The book CTA is authored once as ``/book/request?lang=en``; copied verbatim
    into /zh/ it hands a Chinese reader an English form. The JS guards the value
    (``COPY[lang]`` absent => EN, and the deliverable list is validated separately),
    so passing the page locale is always safe.
    """
    if not query:
        return query
    parts = []
    for part in query.split("&"):
        key, sep, value = part.partition("=")
        parts.append(f"{key}={lang}" if sep and key == "lang" and value else part)
    return "&".join(parts)


def localize_links(doc: str, lang: str) -> str:
    """Keep a reader inside the language they chose.

    The nav and footer partials are authored once with root-absolute hrefs
    (`/applications`), so a page under /de/ linked to the ENGLISH page and the
    locale appeared to reset on the first click (measured 2026-11-19). A link is
    rewritten exactly when its target has a localized variant — decided against
    the set of pages the build actually emits, so nested pages (/specra/<module>)
    are covered too; the first fix matched single-segment stems only and left 623
    body links pointing at English. Everything else keeps the exactly-authored
    URL: the EN-only pages (/book/<x>, /n8n-nodes/<module>, /knowledge, /terms,
    /privacy, /lineage) have no localized variant to point at, and `/assets/…`,
    `/<lang>/…` and the switcher's own links never match the rule.

    Runs before ``seo.transform`` injects canonical/hreflang/OG, so head metadata
    is never touched by this rewrite.
    """
    if lang == "en":
        return doc

    def repl_root(match: re.Match[str]) -> str:
        raw = match.group(1)
        path, hash_sep, frag = raw.partition("#")
        path, query_sep, query = path.partition("?")
        local = localize_path(path, lang) or path
        new_query = _retarget_lang_param(query, lang)
        if local == path and new_query == query:
            return match.group(0)
        return f'href="{local}{query_sep}{new_query}{hash_sep}{frag}"'

    def repl_self(match: re.Match[str]) -> str:
        origin, rest = match.group(1), match.group(2) or ""
        path, hash_sep, frag = rest.partition("#")
        path, query_sep, query = path.partition("?")
        # The origin is kept deliberately: on the commonpractice vhost /<lang>/
        # addresses a different document, so a root-relative rewrite would change
        # the destination, not just the language.
        local = localize_path(path or "/", lang)
        if local is None:
            return match.group(0)
        new_query = _retarget_lang_param(query, lang)
        return f'href="{origin}{local}{query_sep}{new_query}{hash_sep}{frag}"'

    return _HREF_SELF.sub(repl_self, _HREF_ROOT.sub(repl_root, doc))


# Generated stylesheet of all former inline style="" declarations, deduplicated
# site-wide and loaded LAST on each page so a gen-class wins over equal/lower
# specificity rules exactly as the inline attribute did. Genuine !important rules
# (e.g. .hide) still win, which is also the pre-extraction behaviour.
INLINE_CSS_HREF = "/inline-extracted.css"
# decl-string -> class-name, accumulated across all pages during the build.
_STYLE_REGISTRY: dict[str, str] = {}

# Root .html files that are NOT part of the deployed site. The Docker image copies
# `*.html`, so without this guard a stray file (the untracked AI redesign concept,
# scratch pages) would ship. Keep this list explicit.
EXCLUDE_HTML = {"redesign-reference.html"}

# Pages served BYTE-IDENTICAL: hand-authored single-file apps whose CSS and JS are
# inline. They bypass the whole page pipeline (assemble, i18n, SEO, style extraction)
# because that transform would corrupt them — the Gemba Walk demo contains a literal
# "<script" inside its JS, which the extractor regexes would match. Served path ->
# source file; `demo/` is deliberately not globbed by discover_pages().
VERBATIM_PAGES = {"game.html": ROOT / "demo" / "Conveyor-Gemba-Walk.html"}

# Static trees/files copied verbatim into dist/. Mirrors the current Dockerfile so
# the served tree is unchanged: favicons land at the docroot root, assets/ stays
# under /assets, the two shared stylesheets and robots.txt sit at the root.
FAVICON_DIR = ROOT / "favicon_io"        # contents -> dist/ root
ASSET_DIRS = [("assets", ROOT / "assets")]  # -> dist/assets
ROOT_FILES = ["site.css", "chrome.css", "editorial.css", "specra.css", "n8n.css", "knowledge.css", "robots.txt"]
# RFC 9116 contact, served at /.well-known/security.txt (source name -> destination name).
WELL_KNOWN_FILES = [("security.txt", ROOT / "security.txt")]


def discover_pages() -> list[Path]:
    """The HTML pages that make up the site, in stable order.

    Matches the Dockerfile copy set (root + specra/ + book/ + n8n-nodes/), minus
    EXCLUDE_HTML. admin/ is intentionally absent — it is not served by
    default.conf/Dockerfile.

    n8n-nodes/ is the 13 per-module detail pages behind the /n8n-nodes landing page
    (same shape as specra/): EN-only, so their basenames are deliberately NOT in
    I18N_PAGES — only the landing page n8n-nodes.html is translated.
    """
    pages = [p for p in sorted(ROOT.glob("*.html")) if p.name not in EXCLUDE_HTML]
    pages += sorted((ROOT / "specra").glob("*.html"))
    pages += sorted((ROOT / "book").glob("*.html"))
    pages += sorted((ROOT / "n8n-nodes").glob("*.html"))
    # knowledge/<layer>/<slug>.html + knowledge/index.html: generated by scripts/knowledge.py
    # from the platform knowledge packs (D120); EN-only, committed as source.
    pages += sorted((ROOT / "knowledge").rglob("*.html"))
    # blog/<slug>.html articles + the two generated index pages in blog/. EN-only.
    pages += sorted((ROOT / "blog").glob("*.html"))
    return pages


def is_i18n_page(p: Path) -> bool:
    """Basename match against I18N_PAGES, except under EN-only trees: ``knowledge/``
    (its index.html must not be mistaken for the homepage's) and ``blog/`` (the section
    is EN-first, and its articles carry no data-tr markers yet — rendering them into the
    other locales would fail the English-leak gate).

    Translating the section is therefore a code change, not an authoring one: mark the
    page's prose with data-tr, add its basename to I18N_PAGES, and drop ``blog`` from the
    guard below. ``scripts/blog_index.py --check`` refuses a blog basename in I18N_PAGES
    while the guard is still on, so the two cannot drift silently.
    """
    return p.name in I18N_PAGES and not ({"knowledge", "blog"} & set(p.relative_to(ROOT).parts))


def clean_dist() -> None:
    if DIST.exists():
        shutil.rmtree(DIST)
    DIST.mkdir(parents=True)


def _gen_class(decl: str) -> str:
    """Deterministic util-class name for an inline-style declaration string."""
    return "x" + hashlib.sha1(decl.encode("utf-8")).hexdigest()[:8]


def _extract_style_blocks(doc: str, rel: Path) -> str:
    """Move <style> blocks into /styles/<rel>.css and link them in place.

    A <style> element is inline CSS and is gated by style-src, so it must leave
    the HTML for a strict CSP. The link is inserted where the first block was, so
    it keeps loading after site.css/specra.css and before the inline-extracted
    sheet — preserving cascade order.
    """
    blocks = re.findall(r"<style[^>]*>(.*?)</style>", doc, re.S)
    if not blocks:
        return doc
    css = "\n".join(b.strip("\n") for b in blocks).strip() + "\n"
    out_css = DIST / "styles" / rel.with_suffix(".css")
    out_css.parent.mkdir(parents=True, exist_ok=True)
    out_css.write_text(css, encoding="utf-8")
    # Content-hash query so a changed stylesheet gets a fresh URL — without it, the
    # CDN (Cloudflare) keeps serving the old /styles/<page>.css for up to its max-age
    # (the page HTML is uncached, so it immediately points at the new ?v=). The query
    # only busts cache; the file path is unchanged, so the static server still serves it.
    css_hash = hashlib.sha1(css.encode("utf-8")).hexdigest()[:8]
    href = "/styles/" + rel.with_suffix(".css").as_posix() + f"?v={css_hash}"
    link = f'<link rel="stylesheet" href="{href}">'
    # Replace the first <style> block with the link; drop any others.
    doc = re.sub(r"<style[^>]*>.*?</style>", link, doc, count=1, flags=re.S)
    doc = re.sub(r"<style[^>]*>.*?</style>", "", doc, flags=re.S)
    return doc


def _extract_inline_styles(doc: str) -> tuple[str, bool]:
    """Replace every style="" attribute with a generated util class.

    Returns (doc, had_any). Declarations are registered globally so identical
    strings collapse to one class shared across the whole site.
    """
    had = False

    def repl(m: re.Match) -> str:
        nonlocal had
        tag = m.group(0)
        sm = re.search(r'\sstyle="([^"]*)"', tag)
        if not sm:
            return tag
        decl = sm.group(1).strip()
        tag = tag[: sm.start()] + tag[sm.end():]  # drop the style attr
        if not decl:
            return tag  # empty style="" — just removed
        had = True
        cls = _STYLE_REGISTRY.setdefault(decl, _gen_class(decl))
        cm = re.search(r'\sclass="([^"]*)"', tag)
        if cm:
            merged = cm.group(1) + " " + cls
            return tag[: cm.start()] + f' class="{merged}"' + tag[cm.end():]
        return re.sub(r"^(<[a-zA-Z][a-zA-Z0-9]*)", r'\1 class="' + cls + '"', tag, count=1)

    # Any start tag that carries a style attribute. style values here contain no
    # > or " so the character classes are safe; [^>] also spans newlines.
    doc = re.sub(r'<[a-zA-Z][^>]*\sstyle="[^"]*"[^>]*>', repl, doc)
    return doc, had


def _externalize_styles(doc: str, rel: Path) -> str:
    """Strip all inline CSS (<style> blocks + style="" attrs) from a page so the
    CSP can drop style-src 'unsafe-inline'. Inserts the needed <link>s."""
    doc = _extract_style_blocks(doc, rel)
    doc, had_inline = _extract_inline_styles(doc)
    if had_inline:
        link = f'<link rel="stylesheet" href="{INLINE_CSS_HREF}">'
        # Last stylesheet before </head>, so gen-classes win the cascade.
        doc = re.sub(r"</head>", link + "\n</head>", doc, count=1, flags=re.I)
    return doc


def write_inline_css() -> None:
    """Emit the site-wide generated stylesheet from the accumulated registry."""
    if not _STYLE_REGISTRY:
        return
    lines = [
        "/* Generated by scripts/build.py — former inline style=\"\" declarations,",
        "   one class per unique declaration. The selector repeats the class 4x so",
        "   its specificity (0,4,0) beats any site/page rule (max 0,3,0 here) — i.e.",
        "   it wins the cascade exactly as the inline attribute did — while still",
        "   yielding to genuine !important rules (e.g. .hide). Do not edit by hand. */",
    ]
    for decl, cls in sorted(_STYLE_REGISTRY.items(), key=lambda kv: kv[1]):
        sel = f".{cls}" * 4  # .x.x.x.x  => specificity 0,4,0
        lines.append(f"{sel}{{{decl.rstrip(';')}}}")
    (DIST / "inline-extracted.css").write_text("\n".join(lines) + "\n", encoding="utf-8")


def _version_inline_css() -> None:
    """Cache-bust /inline-extracted.css on every built page.

    Every other stylesheet carries a content-hash ?v=, but this one is written only
    after all pages are built (its registry fills up page by page), so the hash is
    not known when a page is written. It is served with max-age=14400 and Cloudflare
    caches it, so without a ?v= a deploy that adds a new style="" kept the OLD file
    at the edge for up to four hours: the new page carried classes the cached file
    did not define (seen 2026-10-21 on /poppy-slides — headings rendered navy on
    navy). Page HTML is uncached, so stamping the hash here propagates immediately.
    """
    css = DIST / "inline-extracted.css"
    if not css.exists():
        return
    digest = hashlib.sha1(css.read_bytes()).hexdigest()[:8]
    old = f'href="{INLINE_CSS_HREF}"'
    new = f'href="{INLINE_CSS_HREF}?v={digest}"'
    for page in DIST.rglob("*.html"):
        text = page.read_text(encoding="utf-8")
        if old in text:
            page.write_text(text.replace(old, new), encoding="utf-8")


# Site-wide scripts injected before </body> on every page — the single place to add
# shared behaviour without touching (duplicated) per-page markup. All are first-party
# (CSP 'self') and deferred so they never block render.
# chat-widget.js drives the site-wide "Chat with George" widget (markup injected by
# assemble._widget on every assembled page). It self-disables on the two legacy
# pages that have no widget markup, so loading it everywhere is a safe no-op there.
# lang-auto.js offers a dismissible "view this page in <your language>" banner when the
# visitor's preferred language (navigator.language first, Cloudflare /cdn-cgi/trace country
# code as fallback) differs from the page they landed on. It reads the page's own hreflang
# alternates, so it self-disables on EN-only pages that have none — safe to load everywhere.
# lang-link.js is the runtime half of link localization: it acts only on a page carrying
# ?lang=<code> (the book funnel), where the chrome was authored once in English, and
# prefixes the links whose targets have a localized twin (/assets/i18n/paths.json,
# written by write_link_map from the same set build-time rewriting uses). On every
# pre-rendered page it returns before fetching anything.
SITE_SCRIPTS = ["/assets/js/nav-mobile.js", "/assets/js/search.js", "/assets/js/a2ui-render.js", "/assets/js/agui-client.js", "/assets/js/chat-widget.js", "/assets/js/lang-auto.js", "/assets/js/lang-link.js"]


def _version_page_scripts(doc: str) -> str:
    """Cache-bust the page's OWN <script src="/assets/js/…"> tags.

    _inject_site_scripts already does this for the site-wide scripts, but a script
    a page authors itself (book-interview.js, book.js …) kept a stable URL
    and is served with `max-age=14400`. So for up to four hours after a deploy a
    returning visitor could still be running the previous build — which matters the
    moment client and server have to agree on a contract (e.g. the interview page
    must send its session token, or the backend rejects the turn). Page HTML is
    uncached, so a versioned URL propagates immediately.
    """

    def repl(m: re.Match[str]) -> str:
        src = m.group(1)
        p = ROOT / src.lstrip("/")
        if not p.exists():
            return m.group(0)
        digest = hashlib.sha1(p.read_bytes()).hexdigest()[:8]
        return m.group(0).replace(src, f"{src}?v={digest}")

    return re.sub(r'<script[^>]+src="(/assets/js/[^"?]+\.js)"', repl, doc)


def _inject_site_scripts(doc: str) -> str:
    # Append a content-hash ?v= to each script, mirroring the CSS cache-bust
    # (_version_root_css): the path is unchanged so the static server still serves the
    # file, but the URL changes when the file changes, so a deploy reaches visitors
    # immediately instead of waiting out the CDN max-age (these are otherwise long-cached).
    def _versioned(src: str) -> str:
        p = ROOT / src.lstrip("/")
        if p.exists():
            return f"{src}?v={hashlib.sha1(p.read_bytes()).hexdigest()[:8]}"
        return src

    tags = "".join(f'<script src="{_versioned(src)}" defer></script>\n' for src in SITE_SCRIPTS)
    return re.sub(r"</body>", tags + "</body>", doc, count=1, flags=re.I)


SHARE_TOKENS = ("{{SHARE_URL}}", "{{SHARE_TEXT}}")


def _inject_share(doc: str, src: Path, fields: dict[str, str] | None) -> str:
    """Insert ``partials/share.html`` before </main> and load ``share.js``.

    Only pages whose manifest carries ``share-text`` (the blog articles' contract) get
    the block, so no other page pays for it. LinkedIn and X are plain anchor hrefs
    substituted here — canonical URL and share text are known at build time — so sharing
    works with JavaScript disabled; ``share.js`` only adds the copy-link button. A
    token left unsubstituted is a hard error: a half-built share URL is worse than no
    button at all.
    """
    if not fields or not fields.get("share-text"):
        return doc
    block = (asm.PARTIALS / "share.html").read_text(encoding="utf-8")
    block = (
        block.replace("{{SHARE_URL}}", quote(seo.canonical_for(src), safe=""))
        .replace("{{SHARE_TEXT}}", quote(fields["share-text"].strip(), safe=""))
    )
    leftover = [tok for tok in SHARE_TOKENS if tok in block]
    if leftover:
        raise SystemExit(f"{src.name}: unsubstituted share token(s) {leftover}")
    if "</main>" not in doc.lower():
        raise SystemExit(f"{src.name}: share block needs a </main>")
    doc = re.sub(r"</main>", lambda _m: block + "\n</main>", doc, count=1, flags=re.I)
    return re.sub(
        r"</body>",
        '<script src="/assets/js/share.js"></script>\n</body>',
        doc,
        count=1,
        flags=re.I,
    )


def page_fields(src: Path) -> dict[str, str] | None:
    """The page's front-matter manifest, or None for a legacy page with none."""
    return asm.parse_manifest(src.read_text(encoding="utf-8"))[0]


# Agent hints: two nginx SSI includes, resolved at REQUEST time by default.conf
# (location /_agent/ -> chat-bridge /agent/hints). chat-bridge returns an empty
# body while its `md` switch is off and the include is `ssi_silent_errors`, so a
# switched-off layer or a chat-bridge outage leaves the page exactly as built.
# Outside nginx (a file:// preview) these are inert HTML comments.
AGENT_HINT_HEAD = '<!--# include virtual="/_agent/hints?slot=head" -->'
AGENT_HINT_BODY = '<!--# include virtual="/_agent/hints?slot=body" -->'


def _inject_agent_hints(doc: str) -> str:
    """Add the head and body agent-hint includes to every page, once each."""
    if AGENT_HINT_HEAD not in doc:
        doc = re.sub(r"</head>", AGENT_HINT_HEAD + "\n</head>", doc, count=1, flags=re.I)
    if AGENT_HINT_BODY not in doc:
        doc = re.sub(r"</body>", AGENT_HINT_BODY + "\n</body>", doc, count=1, flags=re.I)
    return doc


def _inject_chrome_css(doc: str) -> str:
    """Link the shared chrome stylesheet before </head> on every page.

    chrome.css holds the site-wide widget CSS (chat, language switcher/suggest/picker,
    search, mobile-nav toggle) every page needs — including the two mode:head-raw pages
    (commonpractice/six-questions) that don't load site.css and used to mirror it inline.
    Placed last in <head> so it loads after site.css (normal pages) and after the page's
    extracted /styles/<page>.css (head-raw pages), preserving the cascade those rules had
    when they sat at the end of site.css. Content-hash ?v= mirrors _version_root_css so a
    deploy reaches visitors immediately past the CDN max-age (path unchanged, still served)."""
    href = "/chrome.css"
    p = ROOT / "chrome.css"
    if p.exists():
        href += f"?v={hashlib.sha1(p.read_bytes()).hexdigest()[:8]}"
    link = f'<link rel="stylesheet" href="{href}">'
    return re.sub(r"</head>", link + "\n</head>", doc, count=1, flags=re.I)


def _inject_lang_picker(doc: str, src: Path, lang: str) -> str:
    """Add the footer language switcher just before </footer> (i18n pages only)."""
    return doc.replace("</footer>", i18n.lang_picker(src, lang) + "</footer>", 1)


def _inject_lang_switch(doc: str, src: Path, lang: str) -> str:
    """Add the header language dropdown as the last child of header .nav (i18n pages
    only). The flex nav-spacer right-aligns it past the nav links. Anchored on the .nav
    close </div> that immediately precedes </header> — the one such adjacency per page."""
    sw = i18n.lang_switch(src, lang)
    return re.sub(r"</div>\s*</header>", lambda m: sw + m.group(0), doc, count=1)


def _root_css_versions() -> dict[str, str]:
    """Content-hash of each shared root stylesheet (site.css/specra.css), so its
    <link> can carry a ?v= that changes only when the file changes."""
    vers: dict[str, str] = {}
    for name in ROOT_FILES:
        if name.endswith(".css"):
            p = ROOT / name
            if p.exists():
                vers[name] = hashlib.sha1(p.read_bytes()).hexdigest()[:8]
    return vers


def _version_root_css(doc: str, vers: dict[str, str]) -> str:
    """Append a content-hash ?v= to the shared root stylesheet links.

    The per-page /styles/<page>.css already gets this (see _extract_style_blocks);
    the global site.css/specra.css were linked plain, so the CDN kept serving an old
    copy for up to its max-age after a deploy (the HTML is uncached and points at the
    new ?v= immediately). Same cache-bust, file path unchanged so the static server
    still serves it."""
    for name, h in vers.items():
        doc = doc.replace(f'href="/{name}"', f'href="/{name}?v={h}"')
    return doc


def _inject_article_furniture(
    doc: str, src: Path, fields: dict[str, str] | None, records: list[dict]
) -> str:
    """Add the manifest-derived byline and related-reading block to an article.

    Furniture, not authored content: the source keeps exactly the seven beats plus
    ``questions`` (docs/BLOG-SPEC.md §7). Both pieces are written before the share
    block so reading order is body → related → share.
    """
    if not fields or not fields.get("series"):
        return doc
    words = seo.visible_words(doc)
    byline = blog_index.byline(fields, words)
    if byline:
        m = re.search(r'(?is)<p class="lede[^"]*"[^>]*>.*?</p>', doc)
        if not m:
            raise SystemExit(
                f"{src.name}: no hero .lede to anchor the byline — keep the article "
                "template (docs/blog/templates/article.html) or update the build"
            )
        doc = doc[: m.end()] + byline + doc[m.end():]
    rec = next((r for r in records if r["slug"] == src.stem), None)
    if rec is not None:
        section = blog_index.related_section(rec, records)
        if section:
            if "</main>" not in doc.lower():
                raise SystemExit(f"{src.name}: related block needs a </main>")
            doc = re.sub(
                r"</main>", lambda _m: section + "\n</main>", doc, count=1, flags=re.I
            )
    return doc


def _has_description(doc: str) -> bool:
    m = re.search(
        r'<meta\s+name=["\']description["\']\s+content=(["\'])(.*?)\1',
        doc,
        re.IGNORECASE | re.DOTALL,
    )
    return bool(m and m.group(2).strip())


def build_pages(pages: list[Path]) -> None:
    """Render each page into dist/, once per language it is translated into.

    EN renders to its current path (byte-identical to pre-i18n); a translated page
    also renders to dist/<lang>/<relpath>. Pages outside I18N_PAGES are EN-only.
    """
    root_css_vers = _root_css_versions()
    records = blog_index.articles()
    for src in pages:
        rel = src.relative_to(ROOT)
        is_i18n = is_i18n_page(src)
        langs = i18n.LANGS if is_i18n else ["en"]
        alts = i18n.alternates(src) if is_i18n else None
        fields = page_fields(src)
        # Assemble the page from partials (or pass through if it has no manifest).
        doc = assembled_doc(src)
        if not _has_description(doc):
            raise SystemExit(
                f"{rel}: no meta description — every served page needs one (SEO)"
            )
        # Cache-bust the shared root stylesheet links (site.css/specra.css).
        doc = _version_root_css(doc, root_css_vers)
        for lang in langs:
            dest_rel = rel if lang == "en" else Path(lang) / rel
            # Substitute data-tr markers for this language and strip them all.
            cat = i18n.catalog(lang)
            localized = i18n.apply(doc, lang, cat)
            # Replace <!--a2ui:<surface>--> blocks with the committed locale fragment.
            # Before localize_links so a fragment's internal links follow the reader too.
            localized = a2ui_inject.inject(localized, lang, A2UI_DIR)
            if lang != "en":  # translate <title> + meta description (feeds OG/JSON-LD)
                localized = i18n.localize_meta(localized, src.stem, cat)
                # Internal links follow the reader's language (before the switcher's own
                # /<lang>/ links are injected, so those are never touched).
                localized = localize_links(localized, lang)
            # Idempotent SEO/a11y transform (canonical/OG/Twitter/JSON-LD/breadcrumbs,
            # hreflang alternates, skip-link, <main id>, decorative-SVG aria-hidden,
            # aria-live, nav role).
            out = seo.transform(localized, src, lang, alts, fields)
            # Manifest-derived furniture for an article: visible dates + reading time,
            # and the related-reading block. EN-only, like the blog itself.
            out = _inject_article_furniture(out, src, fields, records)
            # Share buttons on any page whose manifest carries share-text (blog
            # articles): build-time hrefs, so LinkedIn/X work with JS off.
            out = _inject_share(out, src, fields)
            if is_i18n:
                out = _inject_lang_switch(out, src, lang)
                out = _inject_lang_picker(out, src, lang)
            # Externalize inline CSS so the CSP can drop style-src 'unsafe-inline'.
            out = _externalize_styles(out, dest_rel)
            # Link the shared chrome stylesheet last in <head> (after site.css / the
            # page's extracted styles), so chrome widget rules keep their cascade.
            out = _inject_chrome_css(out)
            out = _version_page_scripts(out)
            out = _inject_site_scripts(out)
            out = _inject_agent_hints(out)
            if out.lower().count("<main") != out.lower().count("</main>"):
                raise SystemExit(f"unbalanced <main> after transform: {dest_rel}")
            if "data-tr" in out:
                raise SystemExit(f"residual build-time i18n marker in {dest_rel}")
            dest = DIST / dest_rel
            dest.parent.mkdir(parents=True, exist_ok=True)
            dest.write_text(out, encoding="utf-8")


# OS/editor junk that must never end up in the served image (also keeps local
# builds in parity with CI, which builds from the committed tree where these are
# gitignored and therefore absent).
# `audiobook` holds the large source MP3(s); like `epubs/`, those are delivered
# from MinIO via books.nonagentic.ai, never served from the nginx image — keep
# them out of dist/ so the image stays small.
JUNK = shutil.ignore_patterns(".DS_Store", "._*", "Thumbs.db", "audiobook")


def copy_static() -> None:
    """Copy favicons (to root), asset trees, and root files into dist/."""
    for item in sorted(FAVICON_DIR.iterdir()):
        if item.is_file() and item.name not in (".DS_Store",):
            shutil.copy2(item, DIST / item.name)
    for name, srcdir in ASSET_DIRS:
        shutil.copytree(srcdir, DIST / name, ignore=JUNK)
    for name in ROOT_FILES:
        src = ROOT / name
        if src.exists():
            shutil.copy2(src, DIST / name)
    for name, src in WELL_KNOWN_FILES:
        if src.exists():
            dest = DIST / ".well-known"
            dest.mkdir(parents=True, exist_ok=True)
            shutil.copy2(src, dest / name)
    # Verbatim single-file apps: no transform, no rename — exact bytes.
    for name, src in VERBATIM_PAGES.items():
        shutil.copy2(src, DIST / name)


def normalize_perms() -> None:
    """Force world-readable perms across dist/ (dirs 0755, files 0644).

    The Dockerfile copies dist/ with a plain COPY (no per-file --chmod), and nginx
    runs as a non-root uid — so a stray restrictive source mode (e.g. a 0600 asset)
    would otherwise serve as 403. Normalizing here makes the image self-consistent
    and local Docker tests match production regardless of working-copy modes.
    """
    for path in DIST.rglob("*"):
        path.chmod(0o755 if path.is_dir() else 0o644)


def write_search_index(pages: list[Path]) -> None:
    """Emit a per-language search index for the client-side site search
    (assets/js/search.js). EN → dist/search-index.json; each other language →
    dist/<lang>/search-index.json.

    One record per indexable page: title, description, canonical URL, and a lowercase
    haystack of the title + description + section headings for substring matching. For
    i18n pages the record is built from the language-localised doc (translated
    title/description/headings) and points at the /<lang>/ URL; EN-only pages fall back
    to their English record and root URL in every index, so search still finds them
    (linking to the EN page) from any language. No backend — a small static JSON per
    language the browser filters.
    """
    import json

    def _record(doc: str, p: Path, lang: str, is_i18n: bool, fields: dict[str, str] | None) -> dict:
        title = seo.html.unescape(seo.extract(r"<title>(.*?)</title>", doc, ""))
        m = re.search(r'<meta\s+name=["\']description["\']\s+content=(["\'])(.*?)\1', doc, re.I | re.S)
        desc = seo.html.unescape(m.group(2).strip()) if m else ""
        # Section headings / card titles, tags stripped, for keyword matching.
        heads = re.findall(r'<h[1-3][^>]*>(.*?)</h[1-3]>', doc, re.I | re.S)
        heads_txt = " ".join(re.sub(r"<[^>]+>", " ", h) for h in heads)
        heads_txt = seo.html.unescape(re.sub(r"\s+", " ", heads_txt)).strip()
        hay = " ".join([title, desc, heads_txt]).lower()
        record = {
            # An article's own headline is the search title; short_title() (the leaf
            # label used for breadcrumbs) would cut it at an em dash.
            "title": (
                blog_index.display_title(fields.get("title", ""))
                if fields and fields.get("series")
                else seo.short_title(title) or title
            ),
            "desc": desc,
            "url": seo.canonical_for(p, lang) if is_i18n else seo.canonical_for(p),
            "hay": hay,
        }
        # Additive blog labels (series/topics/roles/rqs/evidence/published). The current
        # search.js reads only title/desc/url/hay and ignores unknown keys, so these are
        # safe to carry for the listing filters and the RQ dashboard.
        record.update(blog_index.search_fields(fields))
        return record

    meta = {p: page_fields(p) for p in pages}
    for lang in i18n.LANGS:
        cat = i18n.catalog(lang)
        records = []
        for p in pages:
            doc = assembled_doc(p)
            if seo.is_noindex(doc):
                continue
            is_i18n = is_i18n_page(p)
            # Localise the doc for this language (identity for EN); localize_meta
            # translates <title>/<meta description> for the non-EN i18n pages. apply()
            # also strips data-tr markers so headings extract as clean text.
            localized = i18n.apply(doc, lang if is_i18n else "en", cat if is_i18n else {})
            # Surfaces are part of the reader-visible page, so their headings must be
            # indexed too (the index is built from assembled_doc, not the final page).
            localized = a2ui_inject.inject(localized, lang if is_i18n else "en", A2UI_DIR)
            if is_i18n and lang != "en":
                localized = i18n.localize_meta(localized, p.stem, cat)
            records.append(_record(localized, p, lang, is_i18n, meta.get(p)))
        records.sort(key=lambda r: r["title"].lower())
        dest = DIST / "search-index.json" if lang == "en" else DIST / lang / "search-index.json"
        dest.parent.mkdir(parents=True, exist_ok=True)
        dest.write_text(json.dumps(records, ensure_ascii=False), encoding="utf-8")


def write_sitemap(pages: list[Path]) -> None:
    """Sitemap of indexable canonical URLs, written into dist/.

    Reuses seo_a11y_fix's vhost-aware URL mapping and noindex detection so the
    sitemap never drifts from the canonical tags the pages carry. For i18n pages,
    every language variant's <url> entry carries the FULL set of xhtml:link
    hreflang alternates (all languages + x-default → EN) — the same `alts` map
    (i18n.alternates) that seo_a11y_fix emits as in-<head> hreflang, so the two
    signals agree. EN-only pages get no alternates (minimal bytes), mirroring the
    head, which only emits hreflang when a page has language variants.
    """
    # loc URL -> (alternates or None, lastmod or ""). Dedup by loc; the alternates dict
    # preserves i18n.LANGS order (deterministic output). lastmod comes only from a
    # manifest date — never the build clock — so the committed dist/ stays stable.
    records = blog_index.articles()
    stamps = {
        f"blog/{r['slug']}.html": (r.get("updated") or r.get("published") or "").strip()
        for r in records
    }
    latest = max((s for s in stamps.values() if s), default="")
    stamps["blog.html"] = latest
    stamps["blog/research-questions.html"] = latest
    entries: dict[str, tuple[dict[str, str] | None, str]] = {}
    for p in pages:
        if seo.is_noindex(assembled_doc(p)):
            continue
        lastmod = stamps.get(str(p.relative_to(ROOT)), "")
        if is_i18n_page(p):
            alts = i18n.alternates(p)  # {lang: abs-url} in LANGS order
            for lang in i18n.LANGS:
                entries[alts[lang]] = (alts, "")  # i18n pages carry no manifest date
        else:
            entries[seo.canonical_for(p)] = (None, lastmod)

    def _url_block(loc: str, alts: dict[str, str] | None, lastmod: str) -> str:
        if not alts:
            lm = f"<lastmod>{lastmod}</lastmod>" if lastmod else ""
            return f"  <url><loc>{loc}</loc>{lm}</url>"
        links = [
            f'    <xhtml:link rel="alternate" hreflang="{lang}" href="{alts[lang]}"/>'
            for lang in i18n.LANGS
        ]
        links.append(
            f'    <xhtml:link rel="alternate" hreflang="x-default" href="{alts["en"]}"/>'
        )
        inner = "\n".join([f"    <loc>{loc}</loc>", *links])
        return f"  <url>\n{inner}\n  </url>"

    body = "\n".join(
        _url_block(loc, *entries[loc]) for loc in sorted(entries)
    )
    xml = (
        '<?xml version="1.0" encoding="UTF-8"?>\n'
        '<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9"'
        ' xmlns:xhtml="http://www.w3.org/1999/xhtml">\n'
        f"{body}\n"
        "</urlset>\n"
    )
    (DIST / "sitemap.xml").write_text(xml, encoding="utf-8")


def write_link_map() -> None:
    """Emit the localized-path set for pages that localize at RUNTIME.

    The book funnel (``book/{request,thanks,download,interview}``) is one build that
    speaks the reader's language from ``?lang=``; its chrome links are authored once,
    in English. ``/assets/js/lang-link.js`` rewrites those links in the browser, and
    this file is its only source of truth — generated from the same predicate that
    rewrites links at build time (``localized_paths``), so the two cannot disagree.
    """
    out = DIST / "assets" / "i18n"
    out.mkdir(parents=True, exist_ok=True)
    (out / "paths.json").write_text(
        json.dumps(sorted(localized_paths("en")), ensure_ascii=False) + "\n",
        encoding="utf-8",
    )


def main() -> None:
    pages = discover_pages()
    clean_dist()
    build_pages(pages)
    write_inline_css()
    copy_static()
    _version_inline_css()
    write_search_index(pages)
    feed.write(DIST)
    write_sitemap(pages)
    write_link_map()
    normalize_perms()
    html_count = sum(1 for _ in DIST.rglob("*.html"))
    print(f"built dist/ — {html_count} html page(s), sitemap with {len(pages)} discovered.")


if __name__ == "__main__":
    main()
