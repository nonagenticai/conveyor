#!/usr/bin/env python3
"""check-secret-args — connection settings and secrets never go onto a child's command line.

The arguments of a process are readable outside that process. A child therefore gets a database
address, a password or a token through its environment, its standard input or a file. This static
check reads every tracked Rust, shell and Python source and every workflow `run:` block (it compiles
and runs nothing) and refuses four forms:

  option    a secret-bearing option given to a child: `--database-url <address>`, `--password x`
  value     a secret-named variable inside the arguments of a child: `curl -H "Bearer $TOKEN"`
  address   an address that carries a password, written out in the arguments of a child
  shell     either of these inside the text of `sh -c`

Allowed: the environment (`TOKEN=... cmd`, `.env(...)`, `env=`), standard input, a file path, and
the NAME of a variable without its value (`docker run -e TOKEN`).

The places that exist and are not repaired yet are in `secret-args.allow`: `path | count | reason`.
The list only shrinks: a missing list file is refused, a file with more places than its count is
refused, and a count that is too high is refused until it is lowered. `--base REF` also refuses a
file or a count that REF does not have, and a place whose line REF does not have: one place cannot
replace another, and whoever changes the line of a listed place repairs it.

NOT seen, by construction. Read this before you cite a green run:
  * a secret in a variable whose name does not say so (`.arg(url)`, `cmd "$x"`), without a secret
    option in front of it;
  * an argument list that is built first and started later (`cmd = [..., token]`), unless a secret
    option is written in it; the same for a helper function that puts its parameter on a command;
  * commands on another host or in a container (`ssh host '...'`), here-documents, `eval`, and
    scripts inside YAML other than workflow and action `run:` blocks;
  * other languages (JavaScript, TypeScript, Dockerfiles), and all test sources: test directories,
    `#[cfg(test)]` modules and the harnesses in `scripts/ci/tests`.
A pull request that changes documentation only does not run the job that holds this check.

    check-secret-args.py [--root DIR] [--allow FILE] [--base REF] [--list]

Exit 0 clean, 1 refused, 2 unreadable input. Standard library only; safe under `python3 -I`.
"""

from __future__ import annotations

import argparse
import re
import subprocess
import sys
from bisect import bisect_left
from collections import Counter
from pathlib import Path
from typing import NamedTuple

ALLOW = "scripts/ci/secret-args.allow"
SKIP_PARTS = frozenset({"tests", "test", "testdata", "fixtures", "benches", "archive"})

SECRET_NAME = re.compile(
    r"(?:^|_)(?:(?:database|db|postgres|pg|redis|migrate|listen)_url|dsn|password|passwd|passphrase"
    r"|secret|token|bearer|(?:api|private|secret|access|signing)_key|connection_string|credentials?)$|^(?:pgpassword|mysql_pwd)$",
    re.I,
)
OPTION = (
    r"--(?:(?:[a-z]+-)*(?:database|db|postgres|redis)-ur[il]|dsn|connection-string"
    r"|(?:[a-z]+-)*(?:password|passwd|passphrase|token|secret|api-key|private-key|secret-key|access-key))"
)
OPTION_WORD = re.compile(rf"^({OPTION})(?:=(.*))?$", re.S)
#: An address with a user and a password in it.
ADDRESS = re.compile(r"[a-z][a-z0-9+.-]*://[^\s:/@'\"]*:[^\s@/'\"]+@", re.I)
SHELL_VAR = re.compile(r"\$(?:\{([A-Za-z_][A-Za-z0-9_]*)(?!:?\+)[^}]*\}|([A-Za-z_][A-Za-z0-9_]*))")
#: What an expansion may name behind a secret option: where the secret is, not the secret.
POINTER_NAME = re.compile(r"_(?:file|path|name|env|var|dir)$", re.I)
#: A text without any of these words cannot hold a finding.
WORTH_READING = re.compile(
    r"url|uri|dsn|passw|mysql_pwd|passphrase|secret|token|bearer|key|connection|credential|://", re.I
)
VARIABLE_NAME = re.compile(r"^[A-Z][A-Z0-9_]*$")
#: The password variables of the database clients, given to a child with a value (`env PGPASSWORD=x psql`).
CLIENT_PASSWORD = re.compile(r"^(PGPASSWORD|MYSQL_PWD)=.")

BUILTINS = frozenset(
    "echo printf [ [[ test export local readonly declare typeset : return exit read set unset cd "
    "trap let shift case for select true false eval source . wait break continue in esac done fi "
    "pwd umask getopts mapfile hash type alias".split()
)
PREFIXES = frozenset("if then else elif do while until ! { } time exec command builtin nohup".split())
SHELLS = frozenset({"sh", "bash", "zsh", "dash", "ash"})
ASSIGNMENT = re.compile(r"^[A-Za-z_][A-Za-z0-9_]*(?:\[[^\]]*\])?\+?=")
FUNCTION = re.compile(r"^\s*(?:function\s+)?([A-Za-z_][\w-]*)\s*\(\)", re.M)


class Finding(NamedTuple):
    path: str
    line: int
    form: str
    what: str


class Word(NamedTuple):
    text: str  # quotes removed
    live: str  # the part the shell expands: everything outside single quotes


def secret_vars(text: str) -> list[str]:
    names = (a or b for a, b in SHELL_VAR.findall(text))
    return [name for name in names if SECRET_NAME.search(name)]


def closing(text: str, start: int, opening: str, close: str) -> int:
    """The index behind the bracket that closes the one at `start` (quotes respected)."""
    depth, i, quote = 0, start, ""
    while i < len(text):
        ch = text[i]
        if ch == "\\" and quote != "'":
            i += 2
            continue
        if quote:
            quote = "" if ch == quote else quote
        elif ch in "'\"":
            quote = ch
        elif ch == opening:
            depth += 1
        elif ch == close:
            depth -= 1
            if depth == 0:
                return i + 1
        i += 1
    return len(text)


def shell_commands(text: str, line: int = 1) -> list[tuple[int, list[Word]]]:
    """Every simple command in a shell text, those inside `$(...)` and backticks included."""
    out: list[tuple[int, list[Word]]] = []
    words: list[Word] = []
    raw: list[str] = []
    live: list[str] = []
    state = {"open": False, "line": line, "stdin": False}
    heredocs: list[tuple[str, bool]] = []
    i, size = 0, len(text)

    breaks = [found.start() for found in re.finditer("\n", text)]

    def at(pos: int) -> int:
        return line + bisect_left(breaks, pos)

    def add(value: str, expands: bool = True) -> None:
        if not state["open"] and not words:
            state["line"] = at(i)
        state["open"] = True
        raw.append(value)
        if expands:
            live.append(value)

    def end_word() -> None:
        if state["open"]:
            if state["stdin"]:
                state["stdin"] = False
            else:
                words.append(Word("".join(raw), "".join(live)))
        raw.clear()
        live.clear()
        state["open"] = False

    def end_command() -> None:
        end_word()
        if words:
            out.append((state["line"], list(words)))
        words.clear()

    def expansion(pos: int) -> int:
        """Handle `$...` or a backtick at `pos`; returns the index behind it."""
        if text.startswith("$((", pos):
            add("0")
            return closing(text, pos + 1, "(", ")")
        if text.startswith("$(", pos):
            end = closing(text, pos + 1, "(", ")")
            out.extend(shell_commands(text[pos + 2 : end - 1], at(pos)))
            add("$()")
            return end
        if text[pos] == "`":
            end = text.find("`", pos + 1)
            end = size if end < 0 else end
            out.extend(shell_commands(text[pos + 1 : end], at(pos)))
            add("$()")
            return end + 1
        if text.startswith("${", pos):
            end = closing(text, pos + 1, "{", "}")
            add(text[pos:end])
            return end
        add("$")
        return pos + 1

    while i < size:
        ch = text[i]
        if ch == "\\":
            if text.startswith("\\\n", i):
                i += 2
                continue
            add(text[i + 1 : i + 2], False)
            i += 2
        elif ch == "'":
            end = text.find("'", i + 1)
            end = size if end < 0 else end
            add(text[i + 1 : end], False)
            i = end + 1
        elif ch == '"':
            add("")
            i += 1
            while i < size and text[i] != '"':
                if text[i] == "\\":
                    add(text[i + 1 : i + 2], False)
                    i += 2
                elif text[i] in "$`":
                    i = expansion(i)
                else:
                    add(text[i])
                    i += 1
            i += 1
        elif ch in "$`":
            i = expansion(i)
        elif ch == "#" and not state["open"]:
            end = text.find("\n", i)
            i = size if end < 0 else end
        elif text.startswith("<<<", i):
            end_word()
            state["stdin"] = True
            i += 3
        elif text.startswith("<<", i):
            found = re.match(r"<<(-?)\s*(['\"\\]?)([\w-]+)['\"]?", text[i:])
            end_word()
            if found:
                heredocs.append((found.group(3), bool(found.group(1))))
            i += found.end() if found else 2
        elif ch in "<>" and text.startswith("(", i + 1):
            end = closing(text, i + 1, "(", ")")
            out.extend(shell_commands(text[i + 2 : end - 1], at(i)))
            add("$()")
            i = end
        elif ch == "&" and (text[i - 1 : i] in "<>" and i or text.startswith("&>", i)):
            add(ch)
            i += 1
        elif ch in ";|&()\n":
            end_command()
            i += 1
            if ch == "\n":
                for word, tabs in heredocs:
                    while i < size:
                        end = text.find("\n", i)
                        end = size if end < 0 else end
                        body = text[i:end]
                        i = end + 1
                        if (body.lstrip("\t") if tabs else body) == word:
                            break
                heredocs.clear()
        elif ch.isspace():
            end_word()
            i += 1
        else:
            add(ch)
            i += 1
    end_command()
    return out


def option_value_is_secret(value: Word | None) -> bool:
    if value is None or not value.text or value.text.startswith("-"):
        return False
    if VARIABLE_NAME.match(value.text) or value.text.startswith("id="):
        return False
    names = [a or b for a, b in SHELL_VAR.findall(value.live)]
    if names:
        return not all(POINTER_NAME.search(name) for name in names)
    return not re.match(r"^[./~]", value.text)


def scan_shell(path: str, text: str, line: int = 1, functions: frozenset[str] = frozenset()) -> list[Finding]:
    found: list[Finding] = []
    functions = functions | frozenset(FUNCTION.findall(text))
    for number, words in shell_commands(text, line):
        while words and (words[0].text in PREFIXES or ASSIGNMENT.match(words[0].text)):
            words = words[1:]
        if not words or words[0].text in BUILTINS:
            continue
        for index, word in enumerate(words):
            option = OPTION_WORD.match(word.text)
            if option:
                value = words[index + 1] if index + 1 < len(words) else None
                if option.group(2) is not None:
                    value = Word(option.group(2), word.live.partition("=")[2])
                if option_value_is_secret(value):
                    found.append(Finding(path, number, "option", option.group(1)))
                    continue
            behind_option = index > 0 and OPTION_WORD.match(words[index - 1].text) and "=" not in words[index - 1].text
            if behind_option:
                continue
            if index and words[index - 1].text in {"-c", "-lc", "-ec", "-euc"} and any(
                w.text.rsplit("/", 1)[-1] in SHELLS for w in words[:index]
            ):
                inner = scan_shell(path, word.text, number, functions)
                found.extend(Finding(path, number, "shell", item.what) for item in inner)
                if inner:
                    continue
            client = CLIENT_PASSWORD.match(word.text) if index else None
            names = [client.group(1)] if client else secret_vars(word.live)
            if names and words[0].text not in functions:
                found.append(Finding(path, number, "value", names[0]))
            elif ADDRESS.search(word.text):
                found.append(Finding(path, number, "address", "an address with a password"))
    return found


# ── Rust and Python: calls that start a process ─────────────────────────────────────────

RUST_TOKEN = re.compile(
    r"//[^\n]*|/\*.*?\*/|b?r(?P<h>#*)\"(?P<raw>.*?)\"(?P=h)|b?\"(?P<str>(?:[^\"\\]|\\.)*)\"|b?'(?:\\[^\n]{1,8}?|[^\\'\n])'",
    re.S,
)
PYTHON_TOKEN = re.compile(
    r"#[^\n]*|(?P<p>\b[rRbBfFuUtT]{1,2})?(?:\"\"\"(?P<a>(?:[^\\]|\\.)*?)\"\"\"|'''(?P<b>(?:[^\\]|\\.)*?)'''"
    r"|\"(?P<c>(?:[^\"\\\n]|\\.)*)\"|'(?P<d>(?:[^'\\\n]|\\.)*)')",
    re.S,
)
RUST_CALL = re.compile(r"\.args?\s*\(|\bCommand::new\s*\(")
PYTHON_CALL = re.compile(
    r"\b(?:subprocess\.(?:run|Popen|call|check_call|check_output)|os\.(?:system|popen|exec\w+|spawn\w+|posix_spawnp?)"
    r"|create_subprocess_(?:exec|shell))\s*\("
)
QUOTED_OPTION = re.compile(rf"['\"]{OPTION}['\"=]")
NAME = re.compile(r"[A-Za-z_][A-Za-z0-9_]*")
#: Keyword arguments of a process call that are not arguments of the child.
NOT_ARGUMENTS = re.compile(r"^\s*(?:env|input|stdin|cwd)\s*=")


class Literal(NamedTuple):
    start: int
    end: int
    text: str
    formatted: bool


def lex(text: str, rust: bool) -> tuple[str, list[Literal]]:
    """The code with comments and literals blanked (same length), and the literals."""
    literals: list[Literal] = []

    def blank(match: re.Match[str]) -> str:
        groups = match.groupdict()
        names = ("raw", "str") if rust else ("a", "b", "c", "d")
        body = next((groups[name] for name in names if groups[name] is not None), None)
        if body is not None:
            formatted = rust or "f" in (groups["p"] or "").lower()
            literals.append(Literal(match.start(), match.end(), body, formatted))
        return re.sub(r"[^\n]", " ", match.group(0))

    return (RUST_TOKEN if rust else PYTHON_TOKEN).sub(blank, text), literals


def without_test_modules(text: str, code: str) -> str:
    """Blank every item behind `#[cfg(test)]`."""
    for match in re.finditer(r"#\[cfg\((?:all\()?test\b[^\]]*\]", code):
        brace, semi = code.find("{", match.end()), code.find(";", match.end())
        if brace < 0 or 0 <= semi < brace:
            continue
        end = closing(code, brace, "{", "}")
        text = text[: match.start()] + re.sub(r"[^\n]", " ", text[match.start() : end]) + text[end:]
    return text


def arguments(code: str, start: int, end: int) -> list[tuple[int, int]]:
    """The top-level arguments between two offsets, without `env=` and the like."""
    parts, depth, begin = [], 0, start
    for i in range(start, end):
        if code[i] in "([{":
            depth += 1
        elif code[i] in ")]}":
            depth -= 1
        elif code[i] == "," and depth == 0:
            parts.append((begin, i))
            begin = i + 1
    parts.append((begin, end))
    return [(a, b) for a, b in parts if not NOT_ARGUMENTS.match(code[a:b])]


def scan_code(path: str, text: str, rust: bool) -> list[Finding]:
    if not (RUST_CALL if rust else PYTHON_CALL).search(text) and not QUOTED_OPTION.search(text):
        return []
    code, literals = lex(text, rust)
    if rust:
        text = without_test_modules(text, code)
        code, literals = lex(text, rust)
    found: dict[tuple[int, str], Finding] = {}

    def add(pos: int, form: str, what: str) -> None:
        line = text.count("\n", 0, pos) + 1
        found.setdefault((line, form), Finding(path, line, form, what))

    declared = [
        (m.end() - 1, closing(code, m.end() - 1, "(", ")"))
        for m in re.finditer(r"\badd_argument\s*\(", code)
    ]
    for item in literals:
        option = OPTION_WORD.match(item.text)
        if not option or any(a < item.start < b for a, b in declared):
            continue
        before, after = code[: item.start].rstrip()[-4:], code[item.end :].lstrip()[:3]
        # A comparison or a match arm reads an argument, it does not pass one.
        if before.endswith(("==", "!=", "case")) or after.startswith(("=>", "|", "in ", "==", "not")):
            continue
        add(item.start, "option", option.group(1))

    for match in (RUST_CALL if rust else PYTHON_CALL).finditer(code):
        open_at = match.end() - 1
        for start, end in arguments(code, open_at + 1, closing(code, open_at, "(", ")") - 1):
            for name in NAME.finditer(code, start, end):
                if SECRET_NAME.search(name.group(0)):
                    add(name.start(), "value", name.group(0))
            for item in literals:
                if not start <= item.start < end:
                    continue
                inline = re.findall(r"\{([A-Za-z_][\w.]*)", item.text) if item.formatted else []
                names = [n for n in inline if SECRET_NAME.search(n.rsplit(".", 1)[-1])]
                looked_up = re.search(r"(?:environ\s*\[|environ\.get\(|getenv\(|var\()\s*$", code[start : item.start])
                client = CLIENT_PASSWORD.match(item.text)
                if names or client:
                    add(item.start, "value", names[0] if names else client.group(1))
                elif looked_up and SECRET_NAME.search(item.text):
                    add(item.start, "value", item.text)
                elif secret_vars(item.text):
                    add(item.start, "shell", secret_vars(item.text)[0])
                elif ADDRESS.search(item.text):
                    add(item.start, "address", "an address with a password")
    return sorted(found.values())


# ── Workflows ───────────────────────────────────────────────────────────────────────────

RUN = re.compile(r"^(?P<indent>\s*)(?P<dash>- )?run:\s*(?P<rest>.*)$")
EXPRESSION = re.compile(r"\$\{\{(.*?)\}\}", re.S)


def expression(match: re.Match[str]) -> str:
    """A `${{ }}` becomes a shell variable: a secret-named one when it can carry a secret."""
    body = match.group(1)
    names = NAME.findall(body)
    secret = "secrets" in names or any(SECRET_NAME.search(name) for name in names)
    return "${EXPRESSION_SECRET}" if secret else "${EXPRESSION}"


def scan_workflow(path: str, text: str) -> list[Finding]:
    found: list[Finding] = []
    lines = text.split("\n")
    i = 0
    while i < len(lines):
        match = RUN.match(lines[i])
        i += 1
        if not match:
            continue
        rest = match.group("rest").strip()
        if not re.match(r"^[|>][-+0-9]*\s*(?:#.*)?$", rest):
            found += scan_shell(path, EXPRESSION.sub(expression, rest), i)
            continue
        indent = len(match.group("indent")) + (2 if match.group("dash") else 0)
        first = i
        while i < len(lines) and (not lines[i].strip() or len(lines[i]) - len(lines[i].lstrip()) > indent):
            i += 1
        block = "\n".join(line[indent + 2 :] for line in lines[first:i])
        found += scan_shell(path, EXPRESSION.sub(expression, block), first + 1)
    return found


# ── The tree, the list and the verdict ──────────────────────────────────────────────────


def scan_text(path: str, text: str) -> list[Finding]:
    if path.endswith(".rs"):
        return scan_code(path, text, True)
    if path.endswith(".py") or re.match(r"#!.*\bpython", text):
        return scan_code(path, text, False)
    if path.endswith((".yml", ".yaml")):
        return scan_workflow(path, text) if path.startswith(".github/") else []
    if path.endswith((".sh", ".bash")) or re.match(r"#!.*\b(?:ba|z|da)?sh\b", text):
        return scan_shell(path, text)
    return []


def git(root: Path, *args: str) -> subprocess.CompletedProcess[bytes]:
    return subprocess.run(["git", "-C", str(root), *args], capture_output=True, check=False)


def scan_tree(root: Path) -> list[Finding]:
    listing = git(root, "ls-files", "-z")
    if listing.returncode != 0:
        raise SystemExit(f"check-secret-args: git ls-files failed in {root}")
    found: list[Finding] = []
    for path in sorted(filter(None, listing.stdout.decode().split("\0"))):
        parts = Path(path).parts
        suffix = Path(path).suffix
        if SKIP_PARTS & set(parts[:-1]) or suffix not in {".rs", ".py", ".sh", ".bash", ".yml", ".yaml", ""}:
            continue
        file = root / path
        if file.is_symlink() or not file.is_file():
            continue
        text = file.read_text(encoding="utf-8", errors="replace")
        if WORTH_READING.search(text):
            found += scan_text(path, text)
    return found


def parse_allow(text: str) -> tuple[dict[str, int], list[str]]:
    counts: dict[str, int] = {}
    errors: list[str] = []
    for number, line in enumerate(text.splitlines(), 1):
        if not line.strip() or line.startswith("#"):
            continue
        parts = [part.strip() for part in line.split("|", 2)]
        if len(parts) != 3 or not parts[1].isdigit() or int(parts[1]) < 1 or not parts[2]:
            errors.append(f"line {number}: expected `path | count | reason`")
        elif parts[0] in counts:
            errors.append(f"line {number}: {parts[0]} is listed twice")
        else:
            counts[parts[0]] = int(parts[1])
    return counts, errors


def verdict(found: list[Finding], allowed: dict[str, int], base: dict[str, int] | None) -> list[str]:
    seen = Counter(item.path for item in found)
    failures: list[str] = []
    for path in sorted(seen):
        if seen[path] > allowed.get(path, 0):
            failures.append(f"{path}: {seen[path]} place(s), {allowed.get(path, 0)} listed")
            failures += [f"  {i.path}:{i.line}: {i.form}: {i.what}" for i in found if i.path == path]
    for path, count in sorted(allowed.items()):
        if seen[path] < count:
            failures.append(f"{path}: {count} listed, {seen[path]} left; lower the count or remove the line")
        if base is not None and count > base.get(path, 0):
            failures.append(f"{path}: {count} listed, {base.get(path, 0)} on the base; the list only shrinks")
    return failures


def replaced(root: Path, base: str, found: list[Finding], allowed: dict[str, int]) -> list[str]:
    """The places in listed files whose form, name and line text the base does not have."""

    def keys(items: list[Finding], text: str) -> list[tuple[Finding, tuple[str, str, str]]]:
        lines = text.split("\n")
        return [(item, (item.form, item.what, lines[item.line - 1].strip())) for item in items]

    failures: list[str] = []
    for path in sorted(allowed):
        here = [item for item in found if item.path == path]
        if not here:
            continue
        before = git(root, "show", f"{base}:{path}").stdout.decode(errors="replace")
        left = Counter(key for _, key in keys(scan_text(path, before), before))
        for item, key in keys(here, (root / path).read_text(encoding="utf-8", errors="replace")):
            if left[key] < 1:
                failures.append(f"  {path}:{item.line}: {item.form}: {item.what}: this place is not on the base")
            left[key] -= 1
    return failures


def main() -> int:
    parser = argparse.ArgumentParser(description="Refuse a secret on a child's command line.")
    parser.add_argument("--root", type=Path, default=Path(__file__).resolve().parents[2])
    parser.add_argument("--allow", type=Path)
    parser.add_argument("--base", help="refuse a list that is longer than the one at this git ref")
    parser.add_argument("--list", action="store_true", help="print every place and exit 0")
    args = parser.parse_args()
    found = scan_tree(args.root)
    if args.list:
        for item in found:
            print(f"{item.path}:{item.line}: {item.form}: {item.what}")
        return 0
    allow = args.allow or args.root / ALLOW
    if not allow.is_file():
        print(f"{allow}: the list is missing; keep the file, also when no place is left", file=sys.stderr)
        return 2
    allowed, errors = parse_allow(allow.read_text(encoding="utf-8"))
    if errors:
        print("\n".join(f"{allow}: {error}" for error in errors), file=sys.stderr)
        return 2
    base = None
    if args.base:
        if git(args.root, "rev-parse", "--verify", "--quiet", f"{args.base}^{{commit}}").returncode != 0:
            print(f"check-secret-args: the base {args.base} cannot be read", file=sys.stderr)
            return 2
        shown = git(args.root, "show", f"{args.base}:{ALLOW}")
        # A base without the list is the commit before this check existed.
        base = parse_allow(shown.stdout.decode())[0] if shown.returncode == 0 else None
    failures = verdict(found, allowed, base)
    if base is not None:
        failures += replaced(args.root, args.base, found, allowed)
    if failures:
        print("\n".join(failures))
        print("REFUSED: pass connection settings and secrets to a child process through its environment,")
        print("its standard input or a file; see the top of scripts/ci/check-secret-args.py.")
        return 1
    print(f"OK: no new secret on a child's command line ({sum(allowed.values())} listed place(s) left)")
    return 0


if __name__ == "__main__":
    sys.exit(main())
