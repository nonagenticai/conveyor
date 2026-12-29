#!/usr/bin/env python3
"""build-docs.py — render every tracked Markdown document as a standalone HTML page.

The design pack is published verbatim by `nonagentic_homepage`, so the HTML has to exist
in the pack: there is no runtime Markdown renderer and no fetch (the pack must work from
`file://`). This script is the only generator.

Sources: every `docs/**/*.md` plus the root `README.md`, minus `docs/design/legacy/`
(the retired v1 studies) and `docs/design/docs/` (this output). `docs/design/scripts/`
holds no Markdown. Output mirrors the repo path under `docs/design/docs/`.

Links:
  * a relative `.md` link resolves to the generated `.html` page;
  * a relative link to any other tracked file resolves to the GitHub blob/tree URL;
  * an unresolvable relative link fails the build — a broken document is not published.

Usage:
    python3 docs/design/scripts/build-docs.py            # regenerate + index
    python3 docs/design/scripts/build-docs.py --check    # verify committed output (no pandoc)
    python3 docs/design/scripts/build-docs.py --verify-render  # byte-identical re-render

`--check` is the CI gate: pandoc is not needed there, the committed pages and the index
are compared against the sources.

Pandoc runs for independent documents in parallel (`BUILD_DOCS_JOBS` overrides the worker
count; default `min(8, cpu_count)`). Pages are still assembled, link-rewritten, asset-copied
and written serially in source order, so output bytes and the first raised error are
identical to a serial render.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import os
import posixpath
import re
import shutil
import subprocess
import sys
import tempfile
from collections import deque
from concurrent.futures import Future, ThreadPoolExecutor
from pathlib import Path
from urllib.parse import unquote

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "scripts"))
from private_refs import redact  # noqa: E402
PACK = ROOT / "docs" / "design"
OUT = PACK / "docs"
TEMPLATE = PACK / "scripts" / "doc-template.html"
SCHEMA = "design-docs/v1"
REPO_URL = "https://github.com/nonagenticai/conveyor"
RAW_URL = REPO_URL + "/blob/main/"
TREE_URL = REPO_URL + "/tree/main/"

SKIP_PREFIXES = (
    "docs/design/legacy/",
    "docs/design/docs/",
    "docs/design/scripts/",
    ".claude/",
    "crates/",
    "seed/",
    "scripts/",
    "parity/",
)
SKIP_FILES = {"CLAUDE.md"}

# #1451: the asset-authoring register is generated at pack-build time from the record pack and is
# never tracked. When the build has produced it, it is an in-scope source — its page and its index
# entry must exist — and a tree without it (a fixture, or a check before the build) skips it.
GENERATED_SOURCES = ("docs/plans/asset-authoring.md",)
# Its authored source is the template the build seeds it from; the generated path is untracked, so
# `RAW_URL + source` would 404. The page's "source" link names the file a person can open.
GENERATED_SOURCE_OF = {
    "docs/plans/asset-authoring.md": "scripts/templates/asset-authoring-register.md",
}


def source_url_for(source: str) -> str:
    return RAW_URL + GENERATED_SOURCE_OF.get(source, source)

HREF = re.compile(r'(?P<attr>href|src)="(?P<url>[^"]*)"')
HEADING = re.compile(r"^#\s+(.+?)\s*$", re.MULTILINE)
MATCH_SCHEME = re.compile(r"^(?:[a-z][a-z0-9+.\-]*:|//)", re.IGNORECASE)

# The generated page is a public artifact. The host, node and private-path rules live in
# `scripts/private_refs.py` (shared with the other writers) and mirror the guard's hard set
# (`scripts/ci/no-private-refs.sh`); `check-docs.cjs` asserts the same set, so a generator
# change cannot silently reintroduce one.
def git_files() -> list[str]:
    out = subprocess.check_output(
        ["git", "-C", str(ROOT), "ls-files"], text=True, errors="replace"
    )
    return sorted(line for line in out.splitlines() if line)


def in_scope(files: list[str]) -> list[str]:
    selected: list[str] = []
    for path in files:
        if path in SKIP_FILES or not path.endswith(".md"):
            continue
        if path != "README.md" and not path.startswith("docs/"):
            continue
        if any(path.startswith(prefix) for prefix in SKIP_PREFIXES):
            continue
        selected.append(path)
    return selected


def output_rel(source: str) -> str:
    """`docs/plans/00-INDEX.md` -> `plans/00-INDEX.html`; root README -> `README.html`."""
    if source == "README.md":
        return "README.html"
    return source[len("docs/") : -len(".md")] + ".html"


def section(source: str) -> str:
    if source == "README.md":
        return "Root"
    for prefix, name in (
        ("docs/design/", "Design"),
        ("docs/evidence/", "Evidence"),
        ("docs/decisions/", "Decisions"),
        ("docs/plans/", "Plans"),
    ):
        if source.startswith(prefix):
            return name
    return "Spec"


def title_of(source: str) -> str:
    text = (ROOT / source).read_text(encoding="utf-8")
    match = HEADING.search(text)
    if not match:
        return Path(source).stem
    title = re.sub(r"[`*_]", "", match.group(1)).strip()
    return re.sub(r"\s+#+$", "", title)


def sha256_file(path: Path) -> str:
    digest = hashlib.sha256()
    with path.open("rb") as handle:
        for chunk in iter(lambda: handle.read(65536), b""):
            digest.update(chunk)
    return digest.hexdigest()


def rewrite_links(
    html: str,
    source: str,
    out_rel: str,
    published: dict[str, str],
    unresolved: list[str],
    out: Path,
) -> str:
    source_dir = posixpath.dirname(source)
    out_dir = posixpath.dirname(out_rel)

    def replace(match: re.Match[str]) -> str:
        attr, url = match.group("attr"), match.group("url")
        if not url or url.startswith("#") or url.startswith("mailto:") or MATCH_SCHEME.match(url):
            return match.group(0)
        target, _, fragment = url.partition("#")
        target = unquote(target).lstrip("/")
        if not target:
            return match.group(0)
        resolved = posixpath.normpath(posixpath.join(source_dir, target))
        if resolved in published:
            link = posixpath.relpath(published[resolved], start=out_dir)
        else:
            disk = ROOT / resolved
            if not disk.exists():
                unresolved.append(f"{out_rel}: {url} -> {resolved}")
                return match.group(0)
            if attr == "src":
                asset = out / "_assets" / resolved
                asset.parent.mkdir(parents=True, exist_ok=True)
                if disk.is_file():
                    shutil.copy2(disk, asset)
                link = posixpath.relpath(f"_assets/{resolved}", start=out_dir)
            else:
                link = (TREE_URL if disk.is_dir() else RAW_URL) + resolved
        if fragment:
            link += "#" + fragment
        return f'{attr}="{link}"'

    return HREF.sub(replace, html)


def worker_count() -> int:
    """Parallel pandoc workers: `BUILD_DOCS_JOBS` if set, else min(8, cpu_count) (4 fallback)."""
    configured = os.environ.get("BUILD_DOCS_JOBS", "").strip()
    if not configured:
        return min(8, os.cpu_count() or 4)
    try:
        workers = int(configured)
    except ValueError:
        workers = 0
    if workers < 1:
        raise SystemExit(
            f"build-docs: BUILD_DOCS_JOBS must be a positive integer (got {configured!r})"
        )
    return workers


def render_fragment(pandoc: str, source: str) -> bytes:
    """Render one document's fragment with pandoc. Touches no shared state, so it is thread-safe."""
    # Pandoc renders the fragment only: the page chrome is the template, so link
    # rewriting can never touch the pack's own asset/studio links.
    return subprocess.run(
        [
            pandoc,
            "--from=gfm",
            "--to=html5",
            "--wrap=none",
            # `--syntax-highlighting` exists only after pandoc 3.7 (`--no-highlight` is the
            # legacy spelling, byte-identical on 3.14 and accepted by the 3.7.0.2 that
            # ubuntu-24.04 ships — measured in the #1215 CI run, exit 6).
            "--no-highlight",
            str(ROOT / source),
        ],
        check=True,
        cwd=ROOT,
        capture_output=True,
    ).stdout


def render(sources: list[str], published: dict[str, str], out: Path) -> list[str]:
    pandoc = shutil.which("pandoc")
    if not pandoc:
        raise SystemExit("build-docs: pandoc is not installed (needed to regenerate)")
    template = TEMPLATE.read_text(encoding="utf-8")
    errors: list[str] = []
    workers = worker_count()
    # Bound the in-flight window so a slow first document cannot make every remaining
    # fragment buffer in memory; results are consumed in source order below.
    window = workers * 2
    pending: deque[tuple[str, Future[bytes]]] = deque()
    remaining = iter(sources)
    pool = ThreadPoolExecutor(max_workers=workers)

    def fill() -> None:
        while len(pending) < window:
            source = next(remaining, None)
            if source is None:
                return
            pending.append((source, pool.submit(render_fragment, pandoc, source)))

    try:
        fill()
        while pending:
            source, future = pending.popleft()
            # `.result()` re-raises the worker's exception (e.g. CalledProcessError) here, in
            # source order, so the first failure is the same one a serial render would raise.
            fragment = future.result().decode("utf-8")
            out_rel = published[source]
            target = out / out_rel
            target.parent.mkdir(parents=True, exist_ok=True)
            depth = len(Path(out_rel).parts) - 1
            # OUT is PACK/docs, so reaching the pack root always costs one extra level.
            prefix = "../" * (depth + 1)
            # rewrite_links records unresolved links in `errors` and copies referenced assets;
            # both are shared state, so they run on this thread in source order, never in workers.
            fragment = rewrite_links(fragment, source, out_rel, published, errors, out)
            fragment = redact(fragment)
            page = (
                template.replace("$title$", redact(title_of(source)))
                .replace("$root$", prefix)
                .replace("$source_url$", source_url_for(source))
                .replace("$source$", source)
                .replace("$body$", fragment)
            )
            target.write_text(page, encoding="utf-8")
            print(f"  {source} -> docs/{out_rel}")
            fill()
    finally:
        pool.shutdown(wait=True, cancel_futures=True)
    return errors


def index(sources: list[str], published: dict[str, str]) -> dict:
    documents = []
    for source in sources:
        out_rel = published[source]
        source_bytes = (ROOT / source).read_bytes()
        documents.append(
            {
                "title": redact(title_of(source)),
                "path": "docs/" + out_rel,
                "source": source,
                "section": section(source),
                "sha256": hashlib.sha256(source_bytes).hexdigest(),
                "bytes": len(source_bytes),
                "source_url": source_url_for(source),
            }
        )
    return {"schema": SCHEMA, "documents": documents}


def write_index(payload: dict, out: Path) -> None:
    out.mkdir(parents=True, exist_ok=True)
    (out / "documents.json").write_text(
        json.dumps(payload, indent=2, ensure_ascii=False) + "\n", encoding="utf-8"
    )
    (out / "documents.js").write_text(
        "window.CONVEYOR_DOCUMENTS = "
        + json.dumps(payload, indent=2, ensure_ascii=False)
        + ";\n",
        encoding="utf-8",
    )
    write_outputs_placeholder(out)


# Platform outputs are generated at publish time, into this same directory. The clean checkout
# carries the null placeholder so `studio.html` can load it from `file://`; a publish overwrites
# it with `window.CONVEYOR_OUTPUTS = {schema:"design-outputs/v1", …}`.
OUTPUTS_PLACEHOLDER = """// Placeholder. `conveyor snapshot --outputs-dir docs/design/docs` overwrites this file with the
// published-output index (`window.CONVEYOR_OUTPUTS = {schema: "design-outputs/v1", …}`). A null
// payload means no platform output has been published.
window.CONVEYOR_OUTPUTS = null;
"""


def write_outputs_placeholder(out: Path) -> None:
    out.mkdir(parents=True, exist_ok=True)
    # The published index is the live publish's object. A regeneration must never replace it with
    # the placeholder: #723 left the null placeholder over the published index and redded main's
    # design-pack (run 45577495051). Write the placeholder only when the installed pack has none,
    # or still carries the placeholder itself.
    installed = OUT / "outputs.js"
    if installed.exists() and installed.read_text(encoding="utf-8") != OUTPUTS_PLACEHOLDER:
        return
    (out / "outputs.js").write_text(OUTPUTS_PLACEHOLDER, encoding="utf-8")


def read_index() -> dict | None:
    path = OUT / "documents.json"
    if not path.exists():
        return None
    return json.loads(path.read_text(encoding="utf-8"))


def check(sources: list[str], published: dict[str, str]) -> int:
    failures = 0
    payload = read_index()
    if not payload or payload.get("schema") != SCHEMA:
        print("check-docs: documents.json is absent or has the wrong schema")
        return 1
    listed = {doc["source"]: doc for doc in payload.get("documents", [])}
    if len(listed) != len(payload.get("documents", [])):
        print("check-docs: duplicate source entries in the index")
        failures += 1
    for source in sources:
        doc = listed.get(source)
        if not doc:
            print(f"check-docs: {source} is not indexed")
            failures += 1
            continue
        if doc.get("path") != "docs/" + published[source]:
            print(f"check-docs: {source} has a wrong output path")
            failures += 1
        target = PACK / doc["path"]
        if not target.exists():
            print(f"check-docs: {doc['path']} is missing")
            failures += 1
            continue
        if sha256_file(ROOT / source) != doc.get("sha256"):
            print(f"check-docs: {source} changed since the index was generated")
            failures += 1
    extra = set(listed) - set(sources)
    for source in sorted(extra):
        print(f"check-docs: index lists a source that is no longer in scope: {source}")
        failures += 1
    print(f"check-docs: {len(sources)} sources, {failures} failure(s)")
    return 1 if failures else 0


def build(sources: list[str], published: dict[str, str], out: Path) -> list[str]:
    """Render every managed file into `out` (a staging directory, never the shared OUT)."""
    out.mkdir(parents=True, exist_ok=True)
    errors = render(sources, published, out)
    if errors:
        return errors
    write_index(index(sources, published), out)
    return []


def install(staged: Path, out: Path) -> None:
    """Move the managed set into the shared output directory, touching nothing else.

    build-docs must never `rmtree(OUT)`: the directory also holds the platform outputs written
    at publish time (`standards/`, `output-*.html`), and a blanket delete during a rebuild swept
    506 committed pages that this script cannot regenerate.
    """
    out.mkdir(parents=True, exist_ok=True)
    for path in sorted(staged.rglob("*")):
        if not path.is_file():
            continue
        destination = out / path.relative_to(staged)
        destination.parent.mkdir(parents=True, exist_ok=True)
        path.replace(destination)


def tree(root: Path) -> dict[Path, bytes]:
    return {
        path.relative_to(root): path.read_bytes()
        for path in root.rglob("*")
        if path.is_file()
    }


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true", help="verify committed output; no pandoc")
    parser.add_argument("--verify-render", action="store_true", help="render twice and compare bytes")
    args = parser.parse_args()

    sources = sorted(
        set(in_scope(git_files()))
        | {path for path in GENERATED_SOURCES if (ROOT / path).exists()}
    )
    published = {source: output_rel(source) for source in sources}

    if args.check:
        return check(sources, published)

    # Stage under PACK so the install is a same-filesystem rename, and never write into OUT
    # until the whole build (and --verify-render) has succeeded: a failed run leaves the
    # previously published pack, managed pages included, exactly as it was.
    staged = Path(tempfile.mkdtemp(prefix=".build-docs-", dir=PACK))
    try:
        errors = build(sources, published, staged)
        if errors:
            print("build-docs: unresolved links:", file=sys.stderr)
            for error in errors:
                print("  " + error, file=sys.stderr)
            return 1
        if args.verify_render:
            restaged = Path(tempfile.mkdtemp(prefix=".build-docs-verify-", dir=PACK))
            try:
                errors = build(sources, published, restaged)
                if errors:
                    print(
                        "build-docs: unresolved links on re-render: " + "; ".join(errors),
                        file=sys.stderr,
                    )
                    return 1
                first, second = tree(staged), tree(restaged)
                drift = [
                    str(rel)
                    for rel in sorted(first.keys() | second.keys())
                    if first.get(rel) != second.get(rel)
                ]
                if drift:
                    print("build-docs: non-deterministic render: " + ", ".join(drift))
                    return 1
            finally:
                shutil.rmtree(restaged, ignore_errors=True)
        install(staged, OUT)
    finally:
        shutil.rmtree(staged, ignore_errors=True)
    print(f"build-docs: {len(sources)} documents -> {OUT.relative_to(ROOT)}")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
