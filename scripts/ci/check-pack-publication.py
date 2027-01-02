#!/usr/bin/env python3
"""Compare a new public data bundle with the published packs before it becomes public (#4737).

The branch that receives the bundle is public, so a pushed bundle is a published bundle. This check
therefore runs in `docs/design/scripts/push-pack-data.sh`, before the push. The publish workflows
run it again before they write.

LOST  values that an earlier pack has and the bundle has not, counted per kind. A kind is a file
      and the place of a field in it. A value that is gone, empty or replaced by a mark is lost, and
      so is a page without visible text; a page that is much shorter is only reported. The
      bundle is compared with the last published pack and with the accepted reference, so that small
      losses cannot add up unseen. The limits are for a new bundle; the published one stays valid.
NEW   text that the last published pack does not have is scanned for private data. When that pack
      was made without the publication rule, or was checked with another list of names or other
      search patterns, every text is scanned.
REPLACED  a row that was replaced keeps its id, its status, its version and its links. That its
      text goes is no loss (#4720). There is no limit for the rest: one replaced row that vanished,
      or one link or other field that it lost, stops a new bundle, unless a line in the list of
      expected withdrawals has exactly that. The report always has the number of newly replaced
      rows per kind.
RULE  the manifest of a new bundle names the publication rule and its version.

The output has kinds and numbers only: it can be a public log. A field name that the source on main
does not have is not shown, because it can be a name. Row ids, pages, full kinds and matches go
to the file of `--private-report`, which must be outside the work tree. The lists, the reference and
the verdicts are read from main and never from the work tree, so they change only through a pull
request. The private names are not in this repository; without them the names are "not checked" and
a bundle with new text does not pass. The form of their list, and the search, are in public_text.py;
the manifest of a pushed bundle shows which list and patterns were used.

  check-pack-publication.py --new <commit | ref | dir:path>   compare and scan
  check-pack-publication.py --stamp <manifest.json>           write `publication_check` into it
  check-pack-publication.py --trial <pack>                    count what each line of the list finds

Exit: 0 passed, 1 stopped, 2 wrong use.
"""

from __future__ import annotations

import argparse
import collections
import dataclasses
import hashlib
import html
import importlib.util
import inspect
import itertools
import json
import os
import re
import subprocess
import sys
import tempfile
import uuid
from collections import Counter
from collections.abc import Callable, Iterable, Iterator
from pathlib import Path
from typing import Any

sys.dont_write_bytecode = True  # a check leaves nothing in the work tree
sys.path.insert(0, str(Path(__file__).resolve().parent))
import public_replaced  # noqa: E402
import public_text  # noqa: E402

DATA = "docs/design/data/"
DOCS = "docs/design/docs/"
EXPECTED = "scripts/ci/pack-publication-expected.txt"
HARMLESS = "scripts/ci/pack-publication-harmless.txt"
VERDICTS = "docs/evidence/pack-publication-verdicts.json"
REFERENCE = "docs/evidence/pack-publication-reference.json"
PUBLISHED_TAGS = "refs/tags/design-pack-data-at/"
RULE = "card-origin"
MAX_PER_KIND = 5
MAX_TOTAL = 20
HIDDEN = "<not shown>"
MARKS = {"withheld", "placeholder"}
WITHDRAWN = {"test data", "duplicate", "retired"}
NO_PRIVATE_DATA = {
    "internal address",
    "sample value",
    "number or date",
    "public contact",
    "other word",
}
SHA256 = re.compile(r"[0-9a-f]{64}")

# Files of a bundle that never reach the published pack: the build writes its own, or the installer
# does not copy them.
NOT_PUBLISHED = {
    "actions.json",
    "assessment.json",
    "coverage.js",
    "coverage.json",
    "extraction.json",
    "issues.json",
    "output-standard.js",
    "rework.js",
    "standards.js",
    "standards.json",
}
# The values of these are not counted: the build adds the conformance files, and the manifest lists
# the other files. Their text is scanned like every other text.
DERIVED = NOT_PUBLISHED | {"conformance.json", "conformance.md", "manifest.json"}

# Their values are not counted, but a pack that has them does not go on without them.
SCRIPTS = (DATA + "snapshot.js", DATA + "register.js", DOCS + "outputs.js")

# What the build renews in an ADR row from its source (docs/design/scripts/publish-standards.sh).
RENEWED = {"meta", "status", "title", "updated_at"}
DECISIONS = "docs/decisions/"
DECISION_PARSER = Path(__file__).resolve().parents[1] / "seed-adr-register.py"
# What the register adds to the meta of a decision: numbers of other decisions, never a text.
EDGES = {
    "amended_by",
    "amends",
    "spec_decision",
    "superseded_by",
    "superseded_by_adr",
    "supersedes",
}
EDGE = re.compile(r"(?:SPEC )?D?\d{1,4}")
TIME = re.compile(r"\d{4}-\d\d-\d\d[T ]\d\d:\d\d:\d\d(?:\.\d{1,9})?(?:Z|[+-]\d\d(?::?\d\d)?)")

PATTERNS = public_text.read_patterns()
# Named, so that a Python before 3.14 can read this file too.
NOT_JSON = (UnicodeDecodeError, json.JSONDecodeError, RecursionError)
NOT_READ = (OSError, UnicodeDecodeError)


class Stop(Exception):
    """The comparison cannot be made. The text never has a value from a pack."""


# ── reading ──────────────────────────────────────────────────────────────────────────────────────


def git(root: Path, *args: str, data: bytes | None = None) -> bytes:
    done = subprocess.run(
        ["git", "-C", str(root), *args], input=data, capture_output=True, check=False
    )
    if done.returncode:
        raise Stop(f"git {args[0]} failed")
    return done.stdout


def read_pack(root: Path, source: str) -> dict[str, bytes]:
    """The data files and pages of a commit, or of `dir:<path>` with `data/` and `docs/`."""
    files: dict[str, bytes] = {}
    if source.startswith("dir:"):
        base = Path(source[4:])
        for half, prefix in (("data", DATA), ("docs", DOCS)):
            for path in sorted((base / half).rglob("*")):
                if path.is_symlink():
                    raise Stop("the pack has a link in place of a file")
                if path.is_file():
                    files[prefix + path.relative_to(base / half).as_posix()] = path.read_bytes()
        return files
    listing = git(root, "ls-tree", "-r", "-z", source, "--", DATA, DOCS).split(b"\0")
    entries = [line.split(b"\t", 1) for line in listing if line]
    if any(meta.split()[0] not in (b"100644", b"100755") for meta, _ in entries):
        raise Stop("the pack has a link in place of a file")
    ids = b"".join(meta.split()[2] + b"\n" for meta, _ in entries)
    raw = git(root, "cat-file", "--batch", data=ids) if ids else b""
    at = 0
    for _, name in entries:
        end = raw.index(b"\n", at)
        size = int(raw[at:end].split()[2])
        files[name.decode("utf-8")] = raw[end + 1 : end + 1 + size]
        at = end + size + 2
    return files


def no_repeated_key(pairs: list[tuple[str, Any]]) -> dict[str, Any]:
    """A repeated key hides its first value from every reader of the content."""
    found = dict(pairs)
    if len(found) != len(pairs):
        raise json.JSONDecodeError("a repeated key", "", 0)
    return found


def script_start(text: str) -> int:
    """Where the JSON of a script file starts."""
    return min((at for at in (text.find("{"), text.find("[")) if at >= 0), default=0)


def parse(path: str, raw: bytes) -> Any:
    """The content of a JSON file, or of a script file that assigns JSON; None for another text."""
    if not path.endswith((".json", ".js")):
        return None
    try:
        text = raw.decode("utf-8")
        if path.endswith(".js"):
            text = text[script_start(text) :].rstrip().rstrip(";")
        return json.loads(text, object_pairs_hook=no_repeated_key)
    except NOT_JSON:
        return None


def leaves(value: Any, place: str = "", row: str = "") -> Iterator[tuple[str, str, Any]]:
    """Every (place, row, value). A key that is no field name is a value and not in the place."""
    if isinstance(value, dict):
        own = value.get("id")
        row = own if isinstance(own, str) and own else row
        for key, item in value.items():
            field = re.fullmatch(r"[a-z_][a-z0-9_]{0,39}", key) is not None
            if not field:
                yield f"{place}.<key>", row, key
            yield from leaves(item, f"{place}.{key if field else '<key>'}", row)
    elif isinstance(value, list):
        for item in value:
            yield from leaves(item, place + "[]", row)
    else:
        yield place, row, value


def owned(files: dict[str, bytes]) -> dict[str, bytes]:
    """The data files that a bundle owns, by their name under `data/`."""
    return {
        path[len(DATA) :]: raw
        for path, raw in files.items()
        if path.startswith(DATA) and path[len(DATA) :] not in DERIVED
    }


def only_text(files: dict[str, bytes]) -> None:
    """A compressed file, or another encoding, would hide its text from the scan."""
    for raw in files.values():
        try:
            text = raw.decode("utf-8")
        except UnicodeDecodeError as error:
            raise Stop("a file is not plain text, so it cannot be scanned") from error
        if re.search(r"[\x00-\x08\x0b\x0c\x0e-\x1f\x7f]", text):
            raise Stop("a file is not plain text, so it cannot be scanned")


def is_page(path: str) -> bool:
    return re.fullmatch(re.escape(DOCS) + r"output-[^/]*\.html", path) is not None


def manifest_sha256(files: dict[str, bytes]) -> str:
    return hashlib.sha256(files.get(DATA + "manifest.json", b"")).hexdigest()


def names_rule(files: dict[str, bytes]) -> bool:
    manifest = parse("manifest.json", files.get(DATA + "manifest.json", b""))
    rule = manifest.get("publication_rule") if isinstance(manifest, dict) else None
    version = rule.get("version") if isinstance(rule, dict) else None
    return (
        isinstance(rule, dict) and rule.get("id") == RULE and type(version) is int and version > 0
    )


def checked_with(files: dict[str, bytes]) -> dict[str, str] | None:
    """The list and patterns that the manifest names as the ones of its check."""
    manifest = parse("manifest.json", files.get(DATA + "manifest.json", b""))
    used = manifest.get("publication_check") if isinstance(manifest, dict) else None
    if not isinstance(used, dict) or set(used) != {"names", "patterns"}:
        return None
    valid = all(isinstance(value, str) and SHA256.fullmatch(value) for value in used.values())
    return used if valid else None


def resolve(root: Path, name: str, local: bool = False) -> str:
    """The commit of a ref or commit as origin has it.

    Only the new bundle may be `local`: a published pack, the reference or a list that exists in
    this clone alone was not published and not reviewed. For those `name` is a ref, because git
    does not ask origin about a commit id that this clone already has.
    """
    if not local and not name.startswith("refs/"):
        raise Stop("the published pack, the reference and the lists are named by a ref of origin")
    fetched = subprocess.run(
        ["git", "-C", str(root), "fetch", "-q", "--no-tags", "origin", name],
        capture_output=True,
        check=False,
    )
    if fetched.returncode and not local:
        raise Stop("origin does not have the published pack, the reference or the lists")
    source = name if fetched.returncode else "FETCH_HEAD"
    return git(root, "rev-parse", "--verify", "--quiet", source + "^{commit}").decode().strip()


def on_main(root: Path, ref: str, path: str) -> str:
    """A reviewed file as it is on main; empty when main does not have it."""
    listed = git(root, "ls-tree", "--name-only", ref, "--", path)
    return git(root, "show", f"{ref}:{path}").decode("utf-8") if listed.strip() else ""


@dataclasses.dataclass(frozen=True)
class Line:
    """One line of a reviewed list: a checksum, a kind and a number, with a neutral reason."""

    checksum: str
    kind: str
    number: int


def read_list(text: str, path: str, reasons: set[str]) -> set[Line]:
    found = set()
    for line in text.splitlines():
        if not line.strip() or line.startswith("#"):
            continue
        row = [part.strip() for part in line.split(" | ")]
        if (
            len(row) != 4
            or not SHA256.fullmatch(row[0])
            or not row[2].isdecimal()
            or row[3] not in reasons
        ):
            raise Stop(f"a line of {path} is not `checksum | kind | number | reason`")
        found.add(Line(row[0], row[1], int(row[2])))
    return found


# ── LOST ─────────────────────────────────────────────────────────────────────────────────────────


def replaced_tables() -> list[public_replaced.Table]:
    try:
        return public_replaced.read_tables(public_replaced.LIST.read_text(encoding="utf-8"))
    except (*NOT_READ, KeyError, ValueError) as error:
        raise Stop("the list of replaced rows cannot be used") from error


def added_by_build(row: Any) -> bool:
    """Whether the build added this ADR row; a bundle without it has lost nothing."""
    if not isinstance(row, dict) or row.get("kind") != "adr":
        return False
    made = uuid.uuid5(uuid.NAMESPACE_URL, f"conveyor:carry:{row.get('key')}")
    return bool(row.get("id") == str(made))


# Elements whose content a reader never sees are left out of a page's text, and so is an element
# marked `hidden`, `aria-hidden="true"` or with an inline style that hides it. A closed `details`
# or `dialog` and an `iframe`'s or `noscript`'s fallback content are not shown either.
INVISIBLE = {"script", "style", "head", "template", "noscript", "iframe"}
# What the check cannot judge without a CSS cascade or layout.
VISIBLE_LIMIT = (
    "Visible text is judged from the page's HTML and inline styles only; text hidden by "
    "stylesheet rules, opacity, off-screen position or zero size is counted as present."
)
VOID = {
    "area", "base", "br", "col", "embed", "hr", "img", "input",
    "link", "meta", "param", "source", "track", "wbr",
}
MARKUP = re.compile(
    r"""(?s)<!--.*?-->|<!\[CDATA\[.*?\]\]>|<![^>]*>|<\?[^>]*>"""
    r"""|<(?P<close>/?)(?P<tag>[a-zA-Z][a-zA-Z0-9:-]*)(?P<attrs>(?:"[^"]*"|'[^']*'|[^'">])*)>"""
)
ATTR = re.compile(r"""([^\s=/>]+)(?:\s*=\s*(?:"([^"]*)"|'([^']*)'|([^\s>]*)))?""")
CSS_COMMENT = re.compile(r"/\*.*?\*/", re.S)
RAW_END = {
    "script": re.compile(r"(?is)</script\s*>"),
    "style": re.compile(r"(?is)</style\s*>"),
    "iframe": re.compile(r"(?is)</iframe\s*>"),
    "noscript": re.compile(r"(?is)</noscript\s*>"),
}
# The snapshot sections that the build copies into the script from their own file.
BUILD_EMBEDDED = {"register", "rework"}
META = ("generated_at", "schema")


def attributes(attrs: str) -> Iterator[tuple[str, str | None]]:
    attrs = attrs.rstrip()
    if attrs.endswith("/"):
        attrs = attrs[:-1]
    for match in ATTR.finditer(attrs):
        value = next((group for group in match.groups()[1:] if group is not None), None)
        yield match.group(1).lower(), value


def hiding_style(style: str) -> bool:
    style = CSS_COMMENT.sub(" ", style).lower()
    for declaration in style.split(";"):
        name, colon, value = declaration.partition(":")
        if not colon:
            continue
        name, value = name.strip(), value.split("!", 1)[0].strip()
        if (name == "display" and value == "none") or (
            name == "visibility" and value in ("hidden", "collapse")
        ):
            return True
    return False


def hides(tag: str, attrs: str) -> bool:
    """Whether an element is not shown to a reader of the page."""
    if tag in INVISIBLE:
        return True
    pairs = list(attributes(attrs))
    if tag == "dialog" and not any(name == "open" for name, _ in pairs):
        return True
    for name, value in pairs:
        if name == "hidden":
            return True
        if value is not None:
            value = html.unescape(value)
        if name == "aria-hidden" and (value or "").strip().lower() == "true":
            return True
        if name == "style" and value and hiding_style(value):
            return True
    return False


def closed_details(tag: str, attrs: str) -> bool:
    """Whether this is a details element whose body is closed."""
    return tag == "details" and not any(name == "open" for name, _ in attributes(attrs))


@dataclasses.dataclass
class Frame:
    tag: str
    blocks: bool = False
    closed: bool = False
    summary_seen: bool = False
    summary_live: bool = False
    owner: Frame | None = None


def visible_page(raw: bytes) -> str:
    """The text a reader sees in the main part of a page, or in a page without that part."""
    page = raw.decode("utf-8", "replace")
    stack: list[Frame] = []
    main_seen = False
    main_at: int | None = None
    everything: list[str] = []
    body: list[str] = []

    def showing() -> bool:
        return not any(
            frame.blocks or (frame.closed and not frame.summary_live) for frame in stack
        )

    def say(text: str) -> None:
        everything.append(text)
        if main_at is not None and main_at < len(stack):
            body.append(text)

    def pop(name: str) -> None:
        nonlocal main_at
        for index in range(len(stack) - 1, -1, -1):
            if stack[index].tag == name:
                while len(stack) > index:
                    frame = stack.pop()
                    if frame.owner is not None:
                        frame.owner.summary_live = False
                if main_at is not None and len(stack) <= main_at:
                    main_at = None
                return

    at = 0
    for match in MARKUP.finditer(page):
        if match.start() < at:
            continue  # inside raw text that was skipped whole
        if match.start() > at and showing():
            say(page[at : match.start()])
        at = match.end()
        tag = match.group("tag")
        everything.append(" ")
        body.append(" ")
        if tag is None:  # a comment or a declaration
            continue
        tag = tag.lower()
        if match.group("close") == "/":
            if tag not in VOID:
                pop(tag)
            continue
        attrs = match.group("attrs")
        if tag in RAW_END and not attrs.rstrip().endswith("/"):
            end = RAW_END[tag].search(page, at)
            at = end.end() if end else len(page)
            continue
        blocks = hides(tag, attrs)
        if tag in VOID or attrs.rstrip().endswith("/"):
            continue
        if tag == "body":
            pop("head")  # an HTML page may leave its head open
        new_main = tag == "main" and not main_seen and showing()
        if new_main:
            main_seen = True
        frame = Frame(tag, blocks=blocks, closed=closed_details(tag, attrs) and not blocks)
        if tag == "summary" and stack and stack[-1].closed and not stack[-1].summary_seen:
            stack[-1].summary_seen = True
            stack[-1].summary_live = True
            frame.owner = stack[-1]
        stack.append(frame)
        if new_main:
            main_at = len(stack) - 1
    if at < len(page) and showing():
        say(page[at:])
    return "".join(body if main_seen else everything)


def page_text(raw: bytes) -> str:
    """The text that a reader sees in the main part of a page, or in a page without that part."""
    text = public_text.decoded(public_text.TAG.sub(" ", visible_page(raw)))
    return " ".join(text.split())


def shorter_pages(before: dict[str, bytes], after: dict[str, bytes]) -> list[str]:
    """The pages that have some text left, but less than half of it."""
    return [
        path
        for path in sorted(before.keys() & after.keys())
        if is_page(path)
        and before[path] != after[path]
        and 0 < 2 * len(page_text(after[path])) < len(page_text(before[path]))
    ]


def has_content(value: Any) -> bool:
    return any(item is not None and item != "" for _, _, item in leaves(value))


def without_meta(value: Any) -> Any:
    if isinstance(value, dict):
        return {key: item for key, item in value.items() if key not in META}
    return value


def places(value: Any) -> set[str]:
    """The places of the values a script carries; a stub in place of content loses them."""
    return {place for place, _, _ in leaves(value)}


def snapshot_keeps(before: Any, after: Any, files: dict[str, bytes]) -> bool:
    """Whether the new snapshot carries the data sections of the bundle's JSON files."""
    if not isinstance(before, dict) or not isinstance(after, dict):
        return False
    compared = False
    for key in before:
        if not isinstance(key, str):
            continue
        name = f"{key}.json"
        raw = files.get(DATA + name)
        if raw is None:
            continue
        source = parse(name, raw)
        if source is None:
            continue
        compared = True
        if key not in after:
            if key in BUILD_EMBEDDED:
                continue  # the build copies the section from its own file
            return False
        if without_meta(after[key]) != without_meta(source):
            return False
    if compared:
        return True
    return places(before) <= places(after)


def register_keeps(before: Any, after: Any, files: dict[str, bytes]) -> bool:
    """Whether the new register script is the bundle's register; without one, its places stay."""
    raw = files.get(DATA + "register.json")
    if raw is not None:
        source = parse("register.json", raw)
        if source is not None and has_content(source):
            return after == source
    return places(before) <= places(after)


def outputs_keeps(before: Any, after: Any, files: dict[str, bytes]) -> bool:
    """Whether the new output index lists the bundle's pages, or keeps its places."""
    if (
        isinstance(before, dict)
        and isinstance(before.get("outputs"), list)
        and isinstance(after, dict)
    ):
        entries = before["outputs"]
        if entries and all(
            isinstance(row, dict) and isinstance(row.get("path"), str) for row in entries
        ):
            listed = after.get("outputs")
            if not isinstance(listed, list) or not all(
                isinstance(row, dict) and isinstance(row.get("path"), str) for row in listed
            ):
                return False
            pages = {path.rsplit("/", 1)[-1] for path in files if is_page(path)}
            return {row["path"].rsplit("/", 1)[-1] for row in listed} == pages
    return places(before) <= places(after)


def script_keeps(path: str, before: Any, after: Any, files: dict[str, bytes]) -> bool:
    if path == DATA + "snapshot.js":
        return snapshot_keeps(before, after, files)
    if path == DATA + "register.js":
        return register_keeps(before, after, files)
    if path == DOCS + "outputs.js":
        return outputs_keeps(before, after, files)
    return places(before) <= places(after)


def scripts_gone(before: dict[str, bytes], after: dict[str, bytes]) -> list[tuple[str, str]]:
    """The script files with content that are missing, empty or lost in the other pack."""
    gone: list[tuple[str, str]] = []
    for path in SCRIPTS:
        old = parse(path, before.get(path, b""))
        if not has_content(old):
            continue
        new = parse(path, after.get(path, b""))
        if not has_content(new):
            gone.append((path, "is missing or empty"))
        elif not script_keeps(path, old, new, after):
            gone.append((path, "lost its content"))
    return gone


def package_key(package: Any) -> str:
    return str(package.get("key", "")) if isinstance(package, dict) else ""


Values = Counter[tuple[str, str]]


def values(files: dict[str, bytes]) -> Values:
    found: Values = Counter()
    for name, raw in owned(files).items():
        if not name.endswith(".json"):
            continue  # A script file repeats the JSON files.
        content = parse(name, raw)
        if content is None:
            raise Stop("a data file cannot be read")
        if name == "artefacts.json" and isinstance(content, dict):
            assets = content.get("governed_assets")
            if isinstance(assets, list):
                content["governed_assets"] = [row for row in assets if not added_by_build(row)]
        found_in = [leaves(content)]
        if name == "rework.json" and isinstance(content, dict):
            packages = content.get("packages")
            if isinstance(packages, list):  # a package has a `key` and no `id`
                del content["packages"]
                found_in += [leaves(row, ".packages[]", package_key(row)) for row in packages]
        for place, row, value in itertools.chain.from_iterable(found_in):
            if is_value(value):
                found[name + place, row] += 1
    for path, raw in files.items():
        if is_page(path) and page_text(raw):
            found["page", path[len(DOCS) :]] += 1
    return found


def is_value(value: Any) -> bool:
    return value is not None and not (isinstance(value, str) and (value in MARKS or not value))


#: The copies of a title in an incident: the link, the copies, the table of the row they come from.
INCIDENT = (
    ("runbook_procedure_id", ("runbook_key", "runbook_title"), "procedure"),
    ("postmortem_asset_id", ("postmortem_title",), "governed_asset"),
)


class Replaced:
    """The rows of one pack that the rule of #4720 calls replaced."""

    def __init__(self, files: dict[str, bytes], tables: list[public_replaced.Table]) -> None:
        names = {table.section for table in tables} | {"msp", "ops"}
        self.sections = {name: parse(f"{name}.json", files.get(f"{DATA}{name}.json", b"{}"))
                         for name in names}  # fmt: skip
        if not all(isinstance(section, dict) for section in self.sections.values()):
            raise Stop("a data file has no sections")
        self.pages = {path for path in files if is_page(path)}
        try:
            self.ids = public_replaced.replaced_ids(tables, self.sections)
            self.rows = {
                table.name: {
                    str(row.get("id")): row
                    for row in self.sections[table.section].get(table.rows) or []
                }
                for table in tables
            }
        except (AttributeError, KeyError, TypeError, ValueError) as error:
            raise Stop("the rows of a pack cannot be read") from error


def text_of(table: public_replaced.Table, row: dict[str, Any], fields: Iterable[str]) -> Values:
    """The values of these fields, under the keys that `values` gives them."""
    found: Values = Counter()
    for field in fields:
        start = f"{table.section}.json.{table.rows}[].{field}"
        for place, owner, value in leaves(row.get(field), start, str(row.get("id"))):
            if is_value(value):
                found[place, owner] += 1
    return found


def lost_field(field: str, before: Any, after: Any) -> bool:
    """Whether a replaced row lost this link or other field. Its status, its version and a date can
    change, and the current version, to which an old one leads, can be another row."""
    if before in (None, "", [], {}):
        return False
    if field.endswith("_id") and field != "superseded_by_id":
        return bool(before != after)
    return after in (None, "", [], {})


def settle(
    old: Replaced, new: Replaced, tables: list[public_replaced.Table]
) -> tuple[Values, Values]:
    """What the replaced rows lost: the values that are no loss, and what has no tolerance.

    A row counts only when the new pack has it as a replaced row. The text that the rule names is no
    loss then. A replaced row of the old pack that is gone, and a link or another field that is
    gone, have no tolerance, so they are counted here one by one and not with the other values.
    """
    settled: Values = Counter()
    strict: Values = Counter()
    for table in tables:
        after = new.rows[table.name]
        for row_id, row in old.rows[table.name].items():
            if row_id not in after:
                if row_id in old.ids[table.name]:
                    strict[f"replaced {table.name}", row_id] += 1
                    settled += text_of(table, row, row)
                continue
            if row_id not in new.ids[table.name]:
                continue
            settled += text_of(table, row, table.text)
            for field in set(row) - table.text:
                if lost_field(field, row[field], after[row_id].get(field)):
                    strict[f"replaced {table.name}.{field}", row_id] += 1
                    settled += text_of(table, row, [field])
    for row_id in old.ids["document"]:
        page = f"{DOCS}output-{row_id}.html"
        if page in old.pages - new.pages:
            strict["replaced page", row_id] += 1
            settled["page", page[len(DOCS) :]] += 1
    now = {str(row.get("id")): row for row in new.sections["ops"].get("incidents") or []}
    for row in old.sections["ops"].get("incidents") or []:
        row_id = str(row.get("id"))
        for link, copies, table_name in INCIDENT:
            if row.get(link) in new.ids[table_name] and now.get(row_id, {}).get(link) == row[link]:
                for field in copies:
                    settled[f"ops.json.incidents[].{field}", row_id] += is_value(row.get(field))
    return settled, strict


def newly_replaced(
    old: Replaced, new: Replaced, tables: list[public_replaced.Table], manifest: str
) -> str:
    """The numbers that a person reads before a push, for this bundle only: a row that was set to
    replaced by mistake shows nowhere else. Steps, sections and pages follow these rows."""
    counts = (f"{table.name}={len(new.ids[table.name] - old.ids[table.name])}"
              for table in tables if table.status)  # fmt: skip
    return f"Newly-Replaced: {' '.join(counts)} bundle={manifest[:12]}"


def ids_checksum(ids: Iterable[str]) -> str:
    return hashlib.sha256("".join(f"{row}\n" for row in sorted(set(ids))).encode()).hexdigest()


def compare(
    before: Values, after: Values, expected: set[Line]
) -> tuple[Counter[str], int, dict[str, list[str]]]:
    """Lost values per kind, the number that was expected, and the rows (private)."""
    lost: Counter[str] = Counter()
    rows: dict[str, list[str]] = collections.defaultdict(list)
    for key, number in before.items():
        if number > after[key]:
            lost[key[0]] += number - after[key]
            rows[key[0]].append(key[1])
    explained = 0
    for kind in list(lost):
        if Line(ids_checksum(rows[kind]), kind, lost[kind]) in expected:
            explained += lost.pop(kind)
    return lost, explained, rows


def shown(root: Path, lists: str, kinds: Iterable[str], scanner: Scanner) -> dict[str, str]:
    """Each kind as the public output may have it: with the words that the source on main has."""
    asked = list(kinds)
    if not asked:
        return {}
    source = git(root, "grep", "-h", "-I", "-e", "", lists, "--", "crates", "apps", "scripts")
    public = {word.decode("utf-8", "replace") for word in re.findall(rb"\w+", source)}

    def word(match: re.Match[str]) -> str:
        return match[0] if match[0] in public and not scanner.hits(match[0]) else HIDDEN

    return {kind: HIDDEN if scanner.hits(kind) else re.sub(r"\w+", word, kind) for kind in asked}


def too_much(lost: Counter[str]) -> bool:
    return lost.total() >= MAX_TOTAL or any(number >= MAX_PER_KIND for number in lost.values())


def accepted(text: str, manifest: str, lost: dict[str, Counter[str]]) -> bool:
    """Whether a verdict on main accepts exactly this loss of exactly this bundle."""
    if not text.strip():
        return False
    try:
        rows = json.loads(text)["verdicts"]
        complete = all(
            SHA256.fullmatch(row["manifest_sha256"])
            and re.fullmatch(r"\d{4}-\d\d-\d\d", row["date"])
            and row["reader_role"].strip()
            and row["independence"].strip()
            and set(row["lost"]) == {"published", "reference"}
            for row in rows
        )
    except (AttributeError, json.JSONDecodeError, KeyError, TypeError) as error:
        raise Stop(f"a verdict in {VERDICTS} is not complete") from error
    if not complete:
        raise Stop(f"a verdict in {VERDICTS} is not complete")
    wanted = {name: dict(counts) for name, counts in lost.items()}
    return any(row["manifest_sha256"] == manifest and row["lost"] == wanted for row in rows)


def read_reference(root: Path, lists: str) -> dict[str, bytes]:
    try:
        entry = json.loads(on_main(root, lists, REFERENCE))
        commit, manifest, tag = entry["commit"], entry["manifest_sha256"], entry["ref"]
    except (json.JSONDecodeError, KeyError, TypeError) as error:
        raise Stop("there is no accepted reference on main") from error
    if not isinstance(tag, str) or not tag.startswith(PUBLISHED_TAGS):
        raise Stop("the accepted reference does not name the tag of a published pack")
    if resolve(root, tag) != commit:
        raise Stop("the accepted reference is another commit than its tag on origin")
    files = read_pack(root, commit)
    if manifest_sha256(files) != manifest:
        raise Stop("the accepted reference has another manifest")
    return files


# ── NEW ──────────────────────────────────────────────────────────────────────────────────────────


class Scanner:
    """The search of public_text.py with one list of names."""

    def __init__(self, names: public_text.NameList) -> None:
        self.names = public_text.Names(names)

    def hits(self, text: str) -> set[tuple[str, str]]:
        """Each (kind, exact match) in a text."""
        return public_text.find_all(text, PATTERNS, self.names)


def read_names(args: argparse.Namespace) -> public_text.NameList:
    try:
        if args.names:
            raw = Path(args.names).read_text(encoding="utf-8")
        else:
            raw = os.environ.get(args.names_env or "", "")
    except NOT_READ:
        return public_text.NameList(problem="it is missing or unreadable")
    return public_text.read_names(raw, trial=args.trial is not None)


def used_for(names: public_text.NameList) -> dict[str, str] | None:
    """What the manifest shows: a keyed checksum of the names, and one of the search itself."""
    if names.problem:
        return None
    search = public_text.PATTERNS.read_bytes() + Path(public_text.__file__).read_bytes()
    for part in (Scanner, parse, script_start, strings, texts, scan):
        search += inspect.getsource(part).encode()
    return {"names": names.checksum(), "patterns": hashlib.sha256(search).hexdigest()}


def strings(value: Any, row: str = "") -> Iterator[tuple[str, str]]:
    """Every (row, text), the keys included."""
    if isinstance(value, dict):
        own = value.get("id")
        row = own if isinstance(own, str) and own else row
        for key, item in value.items():
            yield row, key
            yield from strings(item, row)
    elif isinstance(value, list):
        for item in value:
            yield from strings(item, row)
    elif isinstance(value, str):
        yield row, value
    elif isinstance(value, int | float) and not isinstance(value, bool):
        yield row, str(value)


def texts(files: dict[str, bytes]) -> Iterator[tuple[str, str, str]]:
    """Every (path, row, text) that a reader of the pack can see; a path and a key are texts too.

    A script file repeats the values of the JSON files in the bundle; a value already yielded from
    a JSON file is not yielded a second time from the script, so one value counts once.
    """
    scripts: list[tuple[str, bytes]] = []
    seen: set[str] = set()
    for path, raw in files.items():
        if path.endswith(".js"):
            scripts.append((path, raw))
            continue
        yield path, "", path
        content = parse(path, raw)
        if content is None:
            text = raw.decode("utf-8", "replace")  # a name can go over a line end
            yield path, "", text
            seen.add(text)
            continue
        for row, text in strings(content):
            yield path, row, text
            seen.add(text)
    for path, raw in scripts:
        yield path, "", path
        content = parse(path, raw)
        if content is None:
            yield path, "", raw.decode("utf-8", "replace")
            continue
        text = raw.decode("utf-8")
        yield path, "", text[: script_start(text)]
        for row, item in strings(content):
            if item in seen:
                continue
            yield path, row, item


def scan(
    new: dict[str, bytes], old: dict[str, bytes], scanner: Scanner
) -> tuple[int, Counter[str], list[str]]:
    """Scan every text of `new` that `old` does not have: how many, the hits per kind, the places.

    A page is one text. A match that the same page has in `old` is not new.
    """
    seen = {text for _, _, text in texts(old)}
    fresh: dict[str, set[tuple[str, str]]] = collections.defaultdict(set)
    for path, row, text in texts(new):
        if text not in seen:
            fresh[text].add((path, row))
    hits: Counter[str] = Counter()
    private: list[str] = []
    for text, places in fresh.items():
        found = scanner.hits(text)
        for path, row in places if found else ():
            known = set()
            if path in old and text == new[path].decode("utf-8", "replace"):
                known = scanner.hits(old[path].decode("utf-8", "replace"))
            for kind, match in sorted(found - known):
                hits[kind] += 1
                private.append(f"hit | {kind} | {path} | {row or '-'} | {match}")
    return len(fresh), hits, private


class Decisions:
    """The decision records on main in every version, as the build makes rows of them."""

    def __init__(self, root: Path, lists: str) -> None:
        self.root, self.lists = root, lists

    def versions(self, number: str) -> Iterator[tuple[str, bytes]]:
        """Each version of a record; a clone without the history of main has the last one only."""
        name = f":(glob){DECISIONS}{number}-*.md"
        log = git(self.root, "log", "-m", "--format=", "--raw", "--no-abbrev", "--no-renames",
                  self.lists, "--", name).decode("utf-8")  # fmt: skip
        for line in dict.fromkeys(log.splitlines()):
            facts, _, path = line.partition("\t")
            blob = facts.split()[3]
            if blob.strip("0"):
                yield path, git(self.root, "cat-file", "blob", blob)

    def made(self, row: dict[str, Any]) -> bool:
        """Whether the title, status and meta of this row are those of a version on main."""
        key = re.fullmatch(r"adr-(\d{4})", str(row.get("key")))
        meta, updated = row.get("meta"), row.get("updated_at")
        if not key or not isinstance(meta, dict) or not TIME.fullmatch(str(updated)):
            return False
        edges = [value for name in EDGES & set(meta) for _, _, value in leaves(meta[name])]
        if not all(EDGE.fullmatch(str(value)) for value in edges):
            return False
        for path, raw in self.versions(key[1]):
            if hashlib.sha256(raw).hexdigest() != meta.get("content_sha256"):
                continue
            source = self.parse(path, raw)
            rest = {name: value for name, value in meta.items() if name not in EDGES}
            return [row.get("title"), row.get("status"), rest] == [
                source.title,
                source.status,
                {name: value for name, value in source.meta.items() if name not in EDGES},
            ]
        return False

    @staticmethod
    def parse(path: str, raw: bytes) -> Any:
        """The row that the build makes, by the parser of the build."""
        name = "seed_adr_register"
        if name not in sys.modules:
            spec = importlib.util.spec_from_file_location(name, DECISION_PARSER)
            if spec is None or spec.loader is None:
                raise Stop("the parser of the decision records is missing")
            sys.modules[name] = importlib.util.module_from_spec(spec)
            spec.loader.exec_module(sys.modules[name])
        with tempfile.TemporaryDirectory() as home:
            file = Path(home) / path
            file.parent.mkdir(parents=True)
            file.write_bytes(raw)
            return sys.modules[name].parse_adr(file, Path(home))


def same_assets(old: Any, new: Any, stamp: Any, made: Callable[[dict[str, Any]], bool]) -> bool:
    """Whether the published assets are those of the bundle after the build.

    The build adds an ADR row that the bundle lacks, and it renews an ADR row whose source changed.
    It gives both the time of the bundle. It takes the text from a row whose source was replaced.
    The row that it renewed has no text that the published pack shows, so its text must be `made`
    from the source. Every other difference is another bundle.
    """
    if not isinstance(old, list) or not isinstance(new, list) or len(old) < len(new):
        return bool(old == new)

    asset = next(table for table in replaced_tables() if table.name == "governed_asset")

    def built(row: Any) -> bool:
        return isinstance(row, dict) and row.get("kind") == "adr" and row.get("updated_at") == stamp

    def kept(row: dict[str, Any]) -> dict[str, Any]:
        return {key: value for key, value in row.items() if key not in RENEWED}

    for before, row in zip(old, new, strict=False):
        if before == row:
            continue
        if not isinstance(row, dict):
            return False
        replaced = {**public_replaced.strip(asset, row), "status": asset.status}
        if before != replaced and (not built(before) or kept(before) != kept(row)):
            return False
        if not made(row):
            return False
    return all(built(row) and added_by_build(row) for row in old[len(new) :])


def same_listing(old: Any, new: Any, files: dict[str, bytes]) -> bool:
    """Whether the manifest lists files of this bundle, with facts about them and nothing else."""
    if not isinstance(old, list) or not isinstance(new, list):
        return False
    known = {row["path"]: row for row in old if isinstance(row, dict) and "path" in row}
    for row in new:
        if not isinstance(row, dict) or set(row) != {"bytes", "path", "records", "sha256"}:
            return False
        path, records = row["path"], row["records"]
        raw = files.get(DOCS + path[8:] if str(path).startswith("../docs/") else f"{DATA}{path}")
        if raw is None or (row["bytes"], row["sha256"]) != (
            len(raw),
            hashlib.sha256(raw).hexdigest(),
        ):
            return False
        published = known.get(path, {}).get("records")
        if type(records) is not int or (records != published and not 0 <= records < 100_000):
            return False
    return len({row["path"] for row in new}) == len(new)


def same_bundle(
    old: dict[str, bytes], new: dict[str, bytes], made: Callable[[dict[str, Any]], bool]
) -> bool:
    """Whether `old` is the published form of `new`.

    The build renews the ADR rows in `artefacts.json` and in its copy in `snapshot.js`, it copies
    the rework register into `snapshot.js`, and it lists its own files in the manifest. Nothing else
    of a bundle changes when it is published. The rest of the manifest names the export.
    `not_compared` has the files of which this says nothing.
    """

    def content(name: str, files: dict[str, bytes]) -> Any:
        return parse(name, files.get(DATA + name, b""))

    def without(value: dict[str, Any], *names: str) -> dict[str, Any]:
        return {key: item for key, item in value.items() if key not in names}

    exports = content("manifest.json", old), content("manifest.json", new)
    if not all(isinstance(export, dict) for export in exports):
        return False
    if without(exports[0], "files") != without(exports[1], "files"):
        return False
    if not same_listing(exports[0].get("files"), exports[1].get("files"), new):
        return False
    half = content("artefacts.json", new)
    stamp = half.get("generated_at") if isinstance(half, dict) else None
    changing = {"artefacts.json", "snapshot.js", "manifest.json"} | NOT_PUBLISHED
    if scripts_gone(old, new) or not owned(old).keys() <= owned(new).keys():
        return False
    for path, raw in new.items():
        if old.get(path) != raw and path.removeprefix(DATA) not in changing:
            return False
    for name in ("artefacts.json", "snapshot.js"):
        if old.get(DATA + name) == new.get(DATA + name):
            continue
        before, after = content(name, old), content(name, new)
        if not isinstance(before, dict) or not isinstance(after, dict):
            return False
        if name == "snapshot.js":
            starts = [files[DATA + name].decode("utf-8") for files in (old, new)]
            if len({text[: script_start(text)] for text in starts}) != 1:
                return False
            register = content("rework.json", new)
            if any(half.get("rework", register) != register for half in (before, after)):
                return False
            halves = before.get("artefacts"), after.get("artefacts")
            if without(before, "artefacts", "rework") != without(after, "artefacts", "rework"):
                return False
            before, after = halves
            if not isinstance(before, dict) or not isinstance(after, dict):
                return False
        assets = before.get("governed_assets"), after.get("governed_assets")
        if without(before, "governed_assets") != without(after, "governed_assets"):
            return False
        if not same_assets(*assets, stamp, made):
            return False
    return set(filter(is_page, old)) == set(filter(is_page, new))


def not_compared(old: dict[str, bytes], new: dict[str, bytes]) -> set[str]:
    """Files of the published bundle that the pack has in another form; they never reach a pack."""
    other = {path.removeprefix(DATA) for path, raw in new.items() if old.get(path) != raw}
    return other & NOT_PUBLISHED


def outside(root: Path, path: str) -> Path:
    report = Path(path).resolve()
    if report.is_relative_to(root):
        raise Stop("the private report must be outside the work tree")
    return report


def write_private(path: Path, lines: Iterable[str]) -> None:
    path.unlink(missing_ok=True)
    with open(os.open(path, os.O_WRONLY | os.O_CREAT | os.O_EXCL, 0o600), "w") as out:
        out.write("".join(f"{line}\n" for line in lines))


# ── the check ────────────────────────────────────────────────────────────────────────────────────


def run(args: argparse.Namespace, root: Path) -> int:
    stops: list[str] = []
    private: list[str] = []
    report = outside(root, args.private_report) if args.private_report else None

    commit = args.new if args.new.startswith("dir:") else resolve(root, args.new, local=True)
    lists = resolve(root, args.lists)
    new = read_pack(root, commit)
    only_text(new)
    if not owned(new) or not any(map(is_page, new)):
        raise Stop("the bundle is empty")
    old = read_pack(root, resolve(root, args.published))
    if not owned(old):
        raise Stop("there is no published pack to compare with")
    reference = read_reference(root, lists)
    expected = read_list(on_main(root, lists, EXPECTED), EXPECTED, WITHDRAWN)
    harmless = read_list(on_main(root, lists, HARMLESS), HARMLESS, NO_PRIVATE_DATA)
    manifest = manifest_sha256(new)
    names = read_names(args)
    used = used_for(names)
    scanner = Scanner(names)
    unchanged = checked_with(old) == checked_with(new) and same_bundle(
        old, new, Decisions(root, lists).made
    )
    unpublished = not_compared(old, new) if unchanged else set()
    if args.record and unpublished:
        unchanged = False  # a push makes every file public, also one that no pack gets
    print(f"pack-publication: manifest_sha256 {manifest}")
    print(f"pack-publication: published manifest_sha256 {manifest_sha256(old)}")

    if unchanged:
        print("pack-publication: this is the bundle that is already published")
        if unpublished:
            print(f"pack-publication: {len(unpublished)} file(s) of it never reach a pack")
    elif not names_rule(new):
        stops.append("the manifest does not name the publication rule and its version")
    for path, why in scripts_gone(old, new):
        name = path.rsplit("/", 1)[1]
        stops.append(f"a script file of the published pack {why}: {name}")

    after = values(new)
    tables = replaced_tables()
    now = Replaced(new, tables)
    lost: dict[str, Counter[str]] = {}
    without_limit = 0
    newly = ""
    for name, files in (("published", old), ("reference", reference)):
        earlier = Replaced(files, tables)
        newly = newly or newly_replaced(earlier, now, tables, manifest)
        settled, strict = settle(earlier, now, tables)
        lost[name], known, rows = compare(values(files) - settled, after, expected)
        gone, known_gone, gone_rows = compare(strict, Counter(), expected)
        without_limit += gone.total()
        print(
            f"pack-publication: against {name}: lost {lost[name].total()} value(s) in "
            f"{len(lost[name])} kind(s); {known + known_gone} more expected"
        )
        print(f"pack-publication: against {name}: {gone.total()} loss(es) of replaced rows")
        found = lost[name] + gone
        public = shown(root, lists, found, scanner)
        for kind, number in sorted(found.items(), key=lambda item: (-item[1], item[0])):
            print(f"  {number} {public[kind]}")
        shorter = shorter_pages(files, new)
        number = len(shorter)
        print(f"pack-publication: against {name}: {number} page(s) with less than half of the text")
        private += [f"shorter | {name} | {path}" for path in shorter]
        for kind, ids in (rows | gone_rows).items():
            private.append(f"checksum of the rows | {name} | {kind} | {ids_checksum(ids)}")
            private += [f"lost | {name} | {kind} | {row}" for row in sorted(ids)]
    print("pack-publication: rows that were replaced since the published pack:")
    print(newly)
    if unchanged:
        print("pack-publication: the limits of a loss are for a new bundle")
    elif any(map(too_much, lost.values())):
        if accepted(on_main(root, lists, VERDICTS), manifest, lost):
            print("pack-publication: a verdict on main accepts this loss of this bundle")
        else:
            stops.append(f"the loss reaches {MAX_PER_KIND} in one kind or {MAX_TOTAL} in total")
    if without_limit and not unchanged:
        stops.append("a replaced row vanished, or it lost a link or another field that stays")

    state = "not-checked" if names.problem else "checked"
    scanned = 0
    if unchanged:
        print("pack-publication: there is nothing new to scan")
    else:
        known_text = names_rule(old) and used is not None and checked_with(old) == used
        print(f"pack-publication: scan of {'the new text' if known_text else 'the whole pack'}")
        scanned, hits, places = scan(new, old if known_text else {}, scanner)
        private += places
        print(f"pack-publication: {scanned} text(s) scanned; names {state}")
        for kind, number in sorted(hits.items()):
            if Line(manifest, kind, number) in harmless:
                print(f"pack-publication: {number} hit(s) reviewed as no private data: {kind}")
            else:
                stops.append(f"{number} hit(s): {kind}")
        if names.problem:
            stops.append(f"names not checked, the list cannot be used: {names.problem}")

    print(f"pack-publication: {VISIBLE_LIMIT}")
    print(
        "pack-publication: this covers one stored pack and no other part of the public projection"
    )
    if report:
        write_private(report, private)
        print(f"pack-publication: {len(private)} line(s) in the private report")
    for stop in stops:
        print(f"STOP {stop}")
    if stops:
        return 1
    if args.record:
        if checked_with(new) != used_for(names):
            raise Stop("the manifest does not name the list and patterns of this check")
        tree = git(root, "rev-parse", commit + "^{tree}").decode().strip()
        Path(args.record).write_text(
            f"Pack-Check: v1 tree={tree} manifest={manifest} lost={lost['published'].total()} "
            f"scanned={scanned} names={state}\n{newly}\n",
            encoding="utf-8",
        )
    if args.output:
        with open(args.output, "a", encoding="utf-8") as out:
            out.write(f"commit={commit}\n")
    print("pack-publication: passed")
    return 0


def trial(args: argparse.Namespace, root: Path) -> int:
    """Count what each line of the list finds in a pack. It writes to no remote.

    The numbers per line, and the place of each match, are only in the private report.
    """
    names = read_names(args)
    if names.problem:
        raise Stop(f"the list of names cannot be used: {names.problem}")
    search = public_text.Names(names)
    counts: Counter[tuple[int, str]] = Counter()
    places: list[str] = []
    files = read_pack(root, resolve(root, args.trial, local=True))
    print(f"pack-publication: manifest_sha256 {manifest_sha256(files)}")
    for path, row, text in texts(files):
        here: Counter[tuple[int, str]] = Counter()
        for reading in set().union(*public_text.readings(text)):
            found = search.find(reading)
            here |= Counter((number, public_text.form(match)) for number, match in found)
        counts += here
        for number, form in here.elements():
            places.append(f"line {number} | {form} | {path} | {row or '-'}")
    kinds = ("plain", "possessive", "hyphenated", "joined")
    lines = [
        f"line {number}: " + ", ".join(f"{kind} {counts[number, kind]}" for kind in kinds)
        for number, _ in names.entries
    ]
    if args.private_report:
        write_private(outside(root, args.private_report), lines + places)
    totals = {kind: sum(counts[number, kind] for number, _ in names.entries) for kind in kinds}
    print("pack-publication: trial: " + ", ".join(f"{kind} {n}" for kind, n in totals.items()))
    return 0


def stamp(args: argparse.Namespace) -> int:
    names = read_names(args)
    if names.problem:
        raise Stop(f"the list of names cannot be used: {names.problem}")
    path = Path(args.stamp)
    manifest = json.loads(path.read_text(encoding="utf-8"))
    manifest["publication_check"] = used_for(names)
    path.write_text(json.dumps(manifest, indent=2, ensure_ascii=False) + "\n", encoding="utf-8")
    return 0


def main() -> int:
    parser = argparse.ArgumentParser(description=(__doc__ or "").split("\n\n")[0])
    mode = parser.add_mutually_exclusive_group(required=True)
    mode.add_argument("--new", help="a commit or ref, or dir:<path> with data/ and docs/")
    mode.add_argument("--stamp", help="a manifest that gets the list and patterns of this check")
    mode.add_argument("--trial", help="a pack in which each line of the list is counted")
    parser.add_argument("--published", default="refs/heads/design-pack-live")
    parser.add_argument(
        "--lists", default="refs/heads/main", help="the ref of origin with the lists"
    )
    parser.add_argument("--names", help="the file with the private names")
    parser.add_argument("--names-env", help="the variable with the private names")
    parser.add_argument(
        "--private-report", help="a file outside the work tree for rows and matches"
    )
    parser.add_argument("--record", help="write the line for the commit message to this file")
    parser.add_argument("--output", help="append `commit=<checked commit>` to this file")
    args = parser.parse_args()
    root = Path(__file__).resolve().parents[2]
    try:
        if args.trial:
            return trial(args, root)
        return stamp(args) if args.stamp else run(args, root)
    except Stop as stop:
        print(f"STOP not compared: {stop}")
    except Exception as error:  # Any failure stops; its text may hold a value.
        print(f"STOP not compared: {type(error).__name__}")
    return 1


if __name__ == "__main__":
    sys.exit(main())
