#!/usr/bin/env bash
# web_no_fixture.sh — no destination screen renders a static fixture. @verify=UI.6
#
# The rule is a rendered static body, not a comment about one:
#   * a `const`/`static`/`let` binding whose name carries a fixture/mock/demo/sample/stub token,
#     in any case (lowercase `fixture_rows` and uppercase `ROWS_FIXTURE` both count);
#   * a `const`/`static` dataset — a collection binding named for data/rows/cards/items/records,
#     or any `static` collection — a hard-coded row set;
#   * a `data-fixture=`/`data-mock=`/`data-demo=`/`data-sample=` attribute;
#   * an `include_str!`/`include_bytes!` of a `fixtures/`, `mock/`, `demo/` or `sample/` file;
#   * a `json!` literal that hard-codes row data: an array of literal rows, an object carrying a
#     `rows`/`cards`/`items`/`records`/`entries`/`data` literal, an object hard-coding identity
#     fields, or a `json!` literal in a `const`/`static`. Query inputs such as `json!({"limit": 50})`
#     and payloads built from live variables are not fixtures. (`fn example_*` editor example
#     payloads are named examples, not rendered row data.)
# Every screen under apps/web/src/screens is a destination route in app.rs. A hit is refused by
# file and line, naming the route screen.
#
# Run: bash scripts/ci/tests/web_no_fixture.sh                # every destination screen
#      bash scripts/ci/tests/web_no_fixture.sh <file> [...]   # named screens (the refusal proof)
set -euo pipefail
cd "$(git rev-parse --show-toplevel 2>/dev/null || echo .)"

python3 -I - "$@" <<'PY'
import pathlib
import re
import sys

FIXTURE_WORDS = {
    "fixture", "fixtures", "mock", "mocks", "dummy", "dummies", "sample", "samples",
    "demo", "demos", "fake", "fakes", "stub", "stubs", "hardcoded",
}
DATA_WORDS = {"rows", "cards", "items", "records", "entries", "dataset", "datasets", "data", "tables"}
IDENTITY_KEYS = {"id", "name", "title", "email", "slug"}
JSON_RE = re.compile(r"(?<![A-Za-z0-9_])json!\s*\(")
DECL_RE = re.compile(
    r"(?m)^\s*(?:pub(?:\([^)]*\))?\s+)?(const|static|let|fn)\s+(?:mut\s+)?([A-Za-z_][A-Za-z0-9_]*)"
)


def mask(text: str, keep_strings: bool) -> str:
    """Blank comments and (unless kept) string literals while keeping line numbers."""
    out: list[str] = []
    i = 0
    n = len(text)
    while i < n:
        c = text[i]
        if text.startswith("//", i):
            j = text.find("\n", i)
            if j == -1:
                j = n
            out.append(" " * (j - i))
            i = j
            continue
        if text.startswith("/*", i):
            depth = 1
            j = i + 2
            while j < n and depth:
                if text.startswith("/*", j):
                    depth += 1
                    j += 2
                elif text.startswith("*/", j):
                    depth -= 1
                    j += 2
                else:
                    j += 1
            segment = text[i:j]
            out.append("".join("\n" if ch == "\n" else " " for ch in segment))
            i = j
            continue
        if c == '"':
            j = i + 1
            while j < n:
                if text[j] == "\\":
                    j += 2
                    continue
                if text[j] == '"':
                    j += 1
                    break
                j += 1
            segment = text[i:j]
            if keep_strings:
                out.append(segment)
            else:
                out.append("".join("\n" if ch == "\n" else " " for ch in segment))
            i = j
            continue
        out.append(c)
        i += 1
    return "".join(out)


def line_of(text: str, pos: int) -> int:
    return text.count("\n", 0, pos) + 1


def extract_balanced(text: str, start: int) -> str | None:
    """The body of a parenthesised expression starting at `start`, quote-aware."""
    depth = 0
    i = start
    in_str = False
    escape = False
    while i < len(text):
        c = text[i]
        if in_str:
            if escape:
                escape = False
            elif c == "\\":
                escape = True
            elif c == '"':
                in_str = False
        else:
            if c == '"':
                in_str = True
            elif c == "(":
                depth += 1
            elif c == ")":
                depth -= 1
                if depth == 0:
                    return text[start + 1 : i]
        i += 1
    return None


def split_top(body: str) -> list[str]:
    parts: list[str] = []
    depth = 0
    in_str = False
    escape = False
    cur: list[str] = []
    for c in body:
        if in_str:
            cur.append(c)
            if escape:
                escape = False
            elif c == "\\":
                escape = True
            elif c == '"':
                in_str = False
            continue
        if c == '"':
            in_str = True
            cur.append(c)
            continue
        if c in "([{":
            depth += 1
        elif c in ")]}":
            depth -= 1
        if c == "," and depth == 0:
            parts.append("".join(cur))
            cur = []
            continue
        cur.append(c)
    if "".join(cur).strip():
        parts.append("".join(cur))
    return parts


def is_literal(value: str) -> bool:
    value = value.strip()
    return bool(
        re.fullmatch(
            r'"(?:[^"\\]|\\.)*"|-?\d+(?:\.\d+)?|true|false|null', value
        )
    )


def object_stats(obj: str) -> tuple[list[str], int, bool]:
    inner = obj.strip()
    if inner.startswith("{") and inner.endswith("}"):
        inner = inner[1:-1]
    identity: list[str] = []
    strings = 0
    all_literal = True
    for pair in split_top(inner):
        if ":" not in pair:
            continue
        key, value = pair.split(":", 1)
        key = key.strip().strip('"')
        value = value.strip()
        if not is_literal(value):
            all_literal = False
        if value.startswith('"') and re.fullmatch(r'"(?:[^"\\]|\\.)*"', value):
            strings += 1
            if key in IDENTITY_KEYS:
                identity.append(key)
    return identity, strings, all_literal


def row_like(obj: str) -> bool:
    """An object literal shaped like a data row: hard-coded identity fields."""
    identity, strings, all_literal = object_stats(obj)
    return (len(identity) >= 1 and strings >= 2 and all_literal) or len(identity) >= 2


def json_fixture(body: str) -> str | None:
    """Why a `json!(...)` body is static row data, or None for a live request payload."""
    b = body.strip()
    if b.startswith("["):
        inner = b[1 : b.rfind("]")] if "]" in b else b[1:]
        elements = [e.strip() for e in split_top(inner) if e.strip()]
        if elements and all(is_literal(e) for e in elements) and len(elements) >= 2:
            return "json! array of literal values"
        for element in elements:
            if element.startswith("{") and row_like(element):
                return "json! array of literal rows"
        return None
    if b.startswith("{"):
        inner = b[1 : b.rfind("}")] if "}" in b else b[1:]
        identity, strings, _ = object_stats(inner)
        for pair in split_top(inner):
            if ":" not in pair:
                continue
            key, value = pair.split(":", 1)
            key = key.strip().strip('"')
            value = value.strip()
            if key in DATA_WORDS and re.match(r"^[\[{]", value) and '"' in value:
                return f"json! object carries `{key}` as literal data"
            if value.startswith("["):
                sub = value[1 : value.rfind("]")] if "]" in value else value[1:]
                for element in split_top(sub):
                    element = element.strip()
                    if element.startswith("{") and row_like(element):
                        return "json! object carries an array of literal rows"
            if value.startswith("{") and row_like(value):
                return "json! object carries a nested literal row"
        if len(identity) >= 2 and strings >= 2:
            return "json! object hard-codes identity fields"
        return None
    return None


def check_file(path: pathlib.Path) -> list[tuple[int, str]]:
    text = path.read_text(encoding="utf-8", errors="replace")
    masked = mask(text, keep_strings=False)
    nocom = mask(text, keep_strings=True)
    hits: list[tuple[int, str]] = []

    for m in DECL_RE.finditer(masked):
        kind, name = m.group(1), m.group(2)
        # A function named `demo_panel` is not a fixture binding; only const/static/let bindings
        # and datasets are checked.
        if kind == "fn":
            continue
        tokens = {t for t in re.split(r"[^a-z0-9]+", name.lower()) if t}
        if "fixture" in name.lower() or (tokens & FIXTURE_WORDS):
            hits.append((line_of(masked, m.start()), f"fixture-like {kind} `{name}`"))
            continue
        semi = masked.find(";", m.end())
        end = semi if semi != -1 and semi - m.start() < 600 else m.end() + 400
        snippet = masked[m.start() : end]
        snippet_unmasked = nocom[m.start() : end]
        collection = bool(re.search(r"[\[{]|vec!|json!", snippet))
        if kind == "static" and collection:
            hits.append((line_of(masked, m.start()), f"static dataset `{name}`"))
        elif kind in ("const", "static") and collection and (tokens & DATA_WORDS):
            hits.append((line_of(masked, m.start()), f"static {kind} dataset `{name}`"))
        elif kind == "let" and collection and (tokens & DATA_WORDS):
            # Array/vec of literal rows, including struct literals (`vec![Row { id: "1", ... }]`)
            # as well as `[{...}]`, `[("...")]` and `["..."]`; a live response/value has none.
            if re.search(
                r'=\s*(?:vec!\s*)?\[\s*(?:\{|\(|"|[A-Za-z_][A-Za-z0-9_:<>]*\s*\{)',
                snippet_unmasked,
            ) and re.search(r'"(?:[^"\\]|\\.)+"', snippet_unmasked):
                hits.append((line_of(masked, m.start()), f"let dataset `{name}`"))

    for m in re.finditer(r"data-(?:fixture|mock|demo|sample)\s*=", nocom, re.IGNORECASE):
        hits.append((line_of(nocom, m.start()), "data-fixture attribute"))
    for m in re.finditer(
        r'include_(?:str|bytes)!\s*\(\s*"[^"]*(?:fixture|mock|demo|sample)[^"]*"',
        nocom,
        re.IGNORECASE,
    ):
        hits.append((line_of(nocom, m.start()), "include of a fixture payload"))

    for m in JSON_RE.finditer(nocom):
        open_pos = nocom.find("(", m.start())
        body = extract_balanced(nocom, open_pos)
        if body is None:
            continue
        why = json_fixture(body)
        if not why:
            stmt_start = max(
                nocom.rfind(";", 0, m.start()),
                nocom.rfind("{", 0, m.start()),
                nocom.rfind("\n", 0, m.start()),
            )
            prefix = nocom[stmt_start + 1 : m.start()]
            if re.search(r"\b(?:const|static)\b", prefix):
                why = "json! literal in a const/static"
        if not why:
            continue
        pre = nocom[max(0, m.start() - 700) : m.start()]
        functions = re.findall(r"\bfn\s+([A-Za-z0-9_]+)", pre)
        if functions and functions[-1].lower().startswith("example"):
            continue
        hits.append((line_of(nocom, m.start()), why))
    return hits


def main(argv: list[str]) -> int:
    if argv:
        files = [pathlib.Path(arg) for arg in argv]
    else:
        screen_root = pathlib.Path("apps/web/src/screens")
        files = sorted(screen_root.rglob("*.rs")) if screen_root.is_dir() else []
    problems = 0
    for path in files:
        if not path.is_file():
            print(f"web_no_fixture: REFUSED — no such route screen: {path}", file=sys.stderr)
            problems += 1
            continue
        hits = check_file(path)
        if hits:
            problems += 1
            print(f"web_no_fixture: REFUSED — {path} renders a static fixture:", file=sys.stderr)
            for line, why in hits:
                print(f"{path}:{line}: {why}", file=sys.stderr)
    if problems:
        print(
            f"web_no_fixture: {problems} route screen(s) render a static fixture; "
            "a destination must read its live row.",
            file=sys.stderr,
        )
        return 1
    print(f"web_no_fixture: OK — {len(files)} destination screen(s) render no static fixture.")
    return 0


sys.exit(main(sys.argv[1:]))
PY
