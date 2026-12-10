#!/usr/bin/env python3
"""Derive apps/web/public/studio.css from docs/design/studio.css.

Why this exists
---------------
The Leptos app (apps/web, package conveyor-web) renders the design pack's
component vocabulary, but the pack's stylesheet is written as a standalone
document: it styles :root, html, body, .page and every component without any
knowledge of where a migrated screen mounts. Hand-copying the sheet into the
app would silently drift the moment the design source changes.

So the app's copy is *derived*, never hand-copied. Every style rule's selector
is rewritten to be scoped under [data-ds="studio"], the attribute a migrated
screen puts on its root element, and the derivation is reproducible byte for
byte. --check re-derives the sheet in memory and compares it with the committed
output; any drift (a hand edit, a stale copy, a source change not regenerated)
exits 1 and prints a unified diff summary. Run it in CI/gates so the CSS can
never silently diverge from the design source.

Transform summary
-----------------
* :root            -> [data-ds="studio"]           (tokens land on the screen root)
* :root[data-theme="X"] -> [data-theme="X"] [data-ds="studio"]
                    (the app sets data-theme on <html>, so the dark override
                    must reach the nested studio root)
* html / body      -> [data-ds="studio"]
* *                -> [data-ds="studio"] *
* .page            -> [data-ds="studio"].page      (the root carries the attribute)
* any other X      -> [data-ds="studio"] X
* @font-face, @keyframes and other raw at-rules are copied untouched;
  @media / @supports / @layer / @container bodies are transformed recursively.
* Declarations, whitespace, comments and ordering are preserved verbatim.

Usage:
    scripts/build-studio-css.py           # regenerate the committed file
    scripts/build-studio-css.py --check   # exit 1 if the committed file drifts
"""

import difflib
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
SOURCE = ROOT / "docs" / "design" / "studio.css"
OUTPUT = ROOT / "apps" / "web" / "public" / "studio.css"

SCOPE = '[data-ds="studio"]'
HEADER = (
    "/* Generated file: do not edit by hand.\n"
    " * Derived from docs/design/studio.css by scripts/build-studio-css.py, which scopes\n"
    " * every style rule under [data-ds=\"studio\"].\n"
    " * Regenerate: python3 scripts/build-studio-css.py   Drift check: "
    "python3 scripts/build-studio-css.py --check\n"
    " */\n"
)

# At-rules whose bodies are not style rules: copy the block byte for byte.
RAW_AT_RULES = {
    "font-face",
    "keyframes",
    "-webkit-keyframes",
    "page",
    "counter-style",
    "property",
    "font-feature-values",
    "charset",
    "import",
    "namespace",
}

THEME_ATTR = re.compile(r'^\[data-theme\s*=\s*"([^"]*)"\]', re.S)


def _skip_string(text, i):
    """Return the index just past the string literal opening at i."""
    quote = text[i]
    n = len(text)
    j = i + 1
    while j < n:
        c = text[j]
        if c == "\\":
            j += 2
            continue
        if c == quote:
            return j + 1
        j += 1
    return n


def _skip_comment(text, i):
    """Return the index just past the comment opening at i (or EOF)."""
    end = text.find("*/", i + 2)
    return len(text) if end == -1 else end + 2


def find_top_level(text, i, stops):
    """Index of the first char in stops at nesting depth 0, strings/comments skipped."""
    n = len(text)
    depth = 0
    while i < n:
        c = text[i]
        if c in "\"'":
            i = _skip_string(text, i)
            continue
        if text.startswith("/*", i):
            i = _skip_comment(text, i)
            continue
        if c == "\\":
            i += 2
            continue
        if c in "([":
            depth += 1
        elif c in ")]":
            depth -= 1
        elif depth == 0 and c in stops:
            return i
        i += 1
    return n


def match_brace(text, open_idx):
    """Index of the '}' matching the '{' at open_idx."""
    n = len(text)
    depth = 0
    i = open_idx
    while i < n:
        c = text[i]
        if c in "\"'":
            i = _skip_string(text, i)
            continue
        if text.startswith("/*", i):
            i = _skip_comment(text, i)
            continue
        if c == "\\":
            i += 2
            continue
        if c == "{":
            depth += 1
        elif c == "}":
            depth -= 1
            if depth == 0:
                return i
        i += 1
    raise ValueError("unbalanced braces in stylesheet")


def split_selector_list(selector_text):
    """Split a selector list on top-level commas, keeping surrounding whitespace."""
    parts = []
    start = 0
    i = 0
    n = len(selector_text)
    while i < n:
        c = selector_text[i]
        if c in "\"'":
            i = _skip_string(selector_text, i)
            continue
        if selector_text.startswith("/*", i):
            i = _skip_comment(selector_text, i)
            continue
        if c == "\\":
            i += 2
            continue
        if c == "(" or c == "[":
            i = find_top_level(selector_text, i + 1, ")]") + 1
            continue
        if c == ",":
            parts.append(selector_text[start:i])
            start = i + 1
        i += 1
    parts.append(selector_text[start:])
    return parts


def scope_one(selector):
    """Scope one (whitespace-trimmed) selector under the studio root."""
    sel = selector.strip()
    if sel.startswith(":root"):
        rest = sel[len(":root"):]
        theme = THEME_ATTR.match(rest)
        if theme:
            rest = rest[theme.end():]
            return '[data-theme="%s"] %s%s' % (theme.group(1), SCOPE, rest)
        return SCOPE + rest
    if sel in ("html", "body"):
        return SCOPE
    if sel.startswith("html ") or sel.startswith("html>"):
        return SCOPE + sel[len("html"):]
    if sel.startswith("body ") or sel.startswith("body>"):
        return SCOPE + sel[len("body"):]
    if sel == "*":
        return SCOPE + " *"
    if sel == ".page":
        return SCOPE + ".page"
    return SCOPE + " " + sel


def scope_selector_list(selector_text):
    """Rewrite every selector in a selector list, preserving its whitespace."""
    out = []
    for part in split_selector_list(selector_text):
        lead = len(part) - len(part.lstrip())
        trail = len(part) - len(part.rstrip())
        core = part[lead:len(part) - trail if trail else len(part)]
        out.append(part[:lead] + scope_one(core) + part[len(part) - trail:])
    return ",".join(out)


class Transform:
    def __init__(self):
        self.rules = 0
        self.selectors = 0

    def run(self, text):
        out = []
        i = 0
        n = len(text)
        while i < n:
            c = text[i]
            if c in " \t\r\n":
                out.append(c)
                i += 1
                continue
            if text.startswith("/*", i):
                j = _skip_comment(text, i)
                out.append(text[i:j])
                i = j
                continue
            if c == "@":
                j = i + 1
                while j < n and (text[j].isalnum() or text[j] in "-_"):
                    j += 1
                name = text[i + 1:j].lower()
                k = find_top_level(text, j, ";{")
                if k >= n:
                    out.append(text[i:])
                    break
                if text[k] == ";":
                    out.append(text[i:k + 1])
                    i = k + 1
                    continue
                body_end = match_brace(text, k)
                if name in RAW_AT_RULES:
                    out.append(text[i:body_end + 1])
                else:
                    out.append(text[i:k + 1])
                    out.append(self.run(text[k + 1:body_end]))
                    out.append("}")
                i = body_end + 1
                continue
            k = find_top_level(text, i, "{")
            if k >= n:
                out.append(text[i:])
                break
            body_end = match_brace(text, k)
            selector_text = text[i:k]
            self.rules += 1
            self.selectors += len(split_selector_list(selector_text))
            out.append(scope_selector_list(selector_text))
            out.append("{")
            out.append(text[k + 1:body_end])
            out.append("}")
            i = body_end + 1
        return "".join(out)


def derive():
    transform = Transform()
    body = transform.run(SOURCE.read_text(encoding="utf-8"))
    return HEADER + body, transform


def check():
    expected, transform = derive()
    if not OUTPUT.exists():
        print("DRIFT: %s does not exist; run scripts/build-studio-css.py" % OUTPUT.relative_to(ROOT))
        return 1
    actual = OUTPUT.read_text(encoding="utf-8")
    if actual == expected:
        print(
            "studio.css is up to date: %d rules, %d selectors, %d lines"
            % (transform.rules, transform.selectors, len(actual.splitlines()))
        )
        return 0
    diff = list(
        difflib.unified_diff(
            actual.splitlines(),
            expected.splitlines(),
            fromfile=str(OUTPUT.relative_to(ROOT)) + " (committed)",
            tofile=str(SOURCE.relative_to(ROOT)) + " (derived)",
            lineterm="",
            n=1,
        )
    )
    changed = [line for line in diff if line[:1] in "+-" and not line.startswith(("+++", "---"))]
    print("DRIFT: %s is stale; run scripts/build-studio-css.py" % OUTPUT.relative_to(ROOT))
    print("%d differing lines (first 20):" % len(changed))
    for line in diff:
        if line[:1] in "+-" and not line.startswith(("+++", "---")):
            print(line)
            changed.pop(0)
            if not changed:
                break
    return 1


def main(argv):
    if argv == []:
        expected, transform = derive()
        OUTPUT.parent.mkdir(parents=True, exist_ok=True)
        OUTPUT.write_text(expected, encoding="utf-8")
        print(
            "wrote %s: %d rules, %d selectors, %d lines"
            % (OUTPUT.relative_to(ROOT), transform.rules, transform.selectors, len(expected.splitlines()))
        )
        return 0
    if argv == ["--check"]:
        return check()
    sys.stderr.write("usage: %s [--check]\n" % Path(sys.argv[0]).name)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
