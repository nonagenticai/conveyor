#!/usr/bin/env python3
"""Static registry-invariant check and generator — no Rust compile needed.

The **registry source** is the Rust source under ``crates/actions/src``: every
``#[crate::action(name = "…", kind = "…")]`` attribute and every manual
``inventory::submit! { ActionRegistration::new(fn) }`` submission (its name and kind resolved
through the fn's ``ActionSpec`` literal or the helper it delegates to). From that one source this
script checks — and with ``--write`` regenerates — the four mirrors:

1. ``crates/actions/tests/registry.rs`` — ``const EXPECTED: [&str; N]`` (the ordered name list and
   its length literal) and ``assert_eq!((internal, external), (N_int, N_ext))`` summing to N;
2. ``crates/api/src/lib.rs`` — ``assert_eq!(registry.len(), N)`` in
   ``every_action_has_a_documented_operation``;
3. ``crates/actions/tests/parity_http_mcp.rs`` — a sample per action (``plain``, ``on_prepared``,
   ``prepared_field``, ``prepared_fields``, ``read_of`` or a ``name: "…"`` literal); the generated
   block between ``// BEGIN registry-gen`` and ``// END registry-gen`` is the only part the writer
   owns, and a curated sample naming an action the source no longer registers is a refused write,
   never a silent deletion;
4. ``docs/design/data/actions.json`` — the committed dump (``{"actions": [...], "version": 1}``).

The compiled registry sorts by name, so every order is alphabetical. The runtime binding remains in
Rust: ``the_registry_is_exactly_the_declared_set`` and
``committed_action_dump_matches_the_registry`` compare the compiled registry to these mirrors; this
script is the fast static pre-check and the generator, not a second authority.

Usage:
    check-registry-invariants.py [--repo DIR] [--rev REV] [--quiet]
    check-registry-invariants.py --root DIR [--check]
    check-registry-invariants.py --root DIR --write
    check-registry-invariants.py --self-test
Exit: 0 consistent/written, 1 mismatch or refused write, 2 unreadable or unresolvable input.
"""

from __future__ import annotations

import argparse
import io
import json
import re
import subprocess
import sys
import tarfile
from pathlib import Path
from typing import Callable

EXPECTED_PATH = "crates/actions/tests/registry.rs"
COUNT_PATH = "crates/api/src/lib.rs"
PARITY_PATH = "crates/actions/tests/parity_http_mcp.rs"
DUMP_PATH = "docs/design/data/actions.json"
SRC_PREFIX = "crates/actions/src/"

ACTION_ATTR = re.compile(r"#\[crate::action\((.*?)\)\]", re.S)
ATTR_NAME = re.compile(r'\bname\s*=\s*"([^"]+)"')
ATTR_KIND = re.compile(r'\bkind\s*=\s*"([^"]+)"')
SUBMIT_RE = re.compile(
    r"inventory::submit!\s*\{\s*(?:crate::registry::)?ActionRegistration::new\(\s*(\w+)\s*\)\s*\}"
)
FN_SIG = r"(?:\bpub(?:\([^)]*\))?\s+)?(?:\bconst\s+)?\bfn\s+%s\s*\("
SPEC_LITERAL = re.compile(r"\bActionSpec\s*\{")
CALL = re.compile(r"\b([a-z_][a-z0-9_]*)\s*\(")
KIND_IN_LITERAL = re.compile(r"\bkind\s*:\s*ActionKind::(\w+)")
EXPECTED_DECL = re.compile(r"const\s+EXPECTED\s*:\s*\[&str;\s*(\d+)\]\s*=\s*\[(.*?)\]\s*;", re.S)
INTERNAL_EXTERNAL = re.compile(
    r"assert_eq!\(\s*\(\s*internal\s*,\s*external\s*\)\s*,\s*\(\s*(\d+)\s*,\s*(\d+)\s*\)"
)
API_COUNT = re.compile(r"(assert_eq!\(\s*registry\.len\(\),\s*)(\d+)", re.S)
SAMPLE = re.compile(
    r'\b(?:plain|on_prepared|prepared_field|prepared_fields|read_of)\(\s*"([^"]+)"'
)
SAMPLE_NAME_FIELD = re.compile(r'\bname:\s*"([^"]+)"')
ACTION_SHAPE = re.compile(r"^[a-z][a-z0-9_]*\.[a-z][a-z0-9_]*$")
QUOTED = re.compile(r'"([^"]+)"')
CONST = re.compile(r'(?:\bpub\s+)?\bconst\s+%s\s*:\s*&str\s*=\s*"([^"]+)"')

BEGIN_MARK = "// BEGIN registry-gen"
END_MARK = "// END registry-gen"
KINDS = {
    "Internal": "internal",
    "InternalRead": "internal",
    "External": "external",
    "Workflow": "workflow",
}


def git(repo: str, *args: str) -> subprocess.CompletedProcess[bytes]:
    return subprocess.run(["git", "-C", repo, *args], capture_output=True)


def show(repo: str, rev: str, path: str) -> str | None:
    out = git(repo, "show", f"{rev}:{path}")
    return out.stdout.decode("utf-8", "replace") if out.returncode == 0 else None


def mask_comments(text: str) -> str:
    """Blank Rust line and block comments, preserving length and newlines.

    Length-preserving so a caller can still slice the original text; blanking (rather than
    deleting) is what stops a comment from satisfying a parse. String literals are respected, so a
    ``//`` inside a URL is not a comment.
    """
    out = list(text)
    i, length = 0, len(text)
    in_string = False
    while i < length:
        ch = text[i]
        if in_string:
            if ch == "\\" and i + 1 < length:
                i += 2
                continue
            if ch == '"':
                in_string = False
            i += 1
            continue
        if ch == '"':
            in_string = True
            i += 1
            continue
        if ch == "/" and i + 1 < length and text[i + 1] == "/":
            end = text.find("\n", i)
            end = length if end < 0 else end
            for k in range(i, end):
                if out[k] != "\n":
                    out[k] = " "
            i = end
            continue
        if ch == "/" and i + 1 < length and text[i + 1] == "*":
            end = text.find("*/", i + 2)
            end = length if end < 0 else end + 2
            for k in range(i, end):
                if out[k] != "\n":
                    out[k] = " "
            i = end
            continue
        i += 1
    return "".join(out)


def balanced(text: str, start: int, open_ch: str, close_ch: str) -> int | None:
    """The index of the delimiter matching ``text[start]``, skipping string literals."""
    depth = 0
    i, length = start, len(text)
    while i < length:
        ch = text[i]
        if ch == '"':
            i += 1
            while i < length:
                if text[i] == "\\" and i + 1 < length:
                    i += 2
                    continue
                if text[i] == '"':
                    i += 1
                    break
                i += 1
            continue
        if ch == open_ch:
            depth += 1
        elif ch == close_ch:
            depth -= 1
            if depth == 0:
                return i
        i += 1
    return None


def resolve_const(text: str, name: str) -> str | None:
    match = re.search(CONST.pattern % re.escape(name), text)
    return match.group(1) if match else None


def fn_body(text: str, name: str) -> str | None:
    """The body of ``fn name(…) -> ActionSpec { … }`` (``const fn``/``pub fn`` included)."""
    match = re.search(FN_SIG % re.escape(name), text)
    if not match:
        return None
    open_paren = match.end() - 1
    close_paren = balanced(text, open_paren, "(", ")")
    if close_paren is None:
        return None
    arrow = re.search(r"->\s*(?:crate::registry::)?ActionSpec\s*\{", text[close_paren + 1 :])
    if not arrow:
        return None
    open_brace = close_paren + 1 + arrow.end() - 1
    close_brace = balanced(text, open_brace, "{", "}")
    if close_brace is None:
        return None
    return text[open_brace + 1 : close_brace]


def find_literal(body: str) -> str | None:
    """The inner text of the first ``ActionSpec { … }`` literal in ``body``."""
    match = SPEC_LITERAL.search(body)
    if not match:
        return None
    open_brace = match.end() - 1
    close = balanced(body, open_brace, "{", "}")
    return body[open_brace + 1 : close] if close is not None else None


def literal_name(literal: str, text: str) -> str | None:
    for pattern, is_const in (
        (r'\bname\s*:\s*"([^"]+)"', False),
        (r'\bname\s*:\s*Cow::Borrowed\(\s*"([^"]+)"\s*\)', False),
        (r'\bname\s*:\s*Cow::Borrowed\(\s*([A-Z][A-Z0-9_]*)\s*\)', True),
        (r'\bname\s*:\s*([A-Z][A-Z0-9_]+)\s*,', True),
    ):
        match = re.search(pattern, literal)
        if match:
            return resolve_const(text, match.group(1)) if is_const else match.group(1)
    return None


def literal_kind(literal: str) -> str | None:
    match = KIND_IN_LITERAL.search(literal)
    if not match:
        return None
    return KINDS.get(match.group(1), match.group(1).lower())


def args_name(args: str, text: str) -> str | None:
    """A name passed to a helper: a ``name:`` field (a ``Target`` literal) or its first literal."""
    for pattern, is_const in (
        (r'\bname\s*:\s*"([^"]+)"', False),
        (r'\bname\s*:\s*Cow::Borrowed\(\s*"([^"]+)"\s*\)', False),
        (r'\bname\s*:\s*Cow::Borrowed\(\s*([A-Z][A-Z0-9_]*)\s*\)', True),
        (r'\bname\s*:\s*([A-Z][A-Z0-9_]+)\s*,', True),
    ):
        match = re.search(pattern, args)
        if match:
            return resolve_const(text, match.group(1)) if is_const else match.group(1)
    match = re.search(r'"([^"]+)"', args)
    return match.group(1) if match else None


def resolve_manual(body: str, text: str) -> tuple[str, str] | None:
    """One manual submission's ``(name, kind)``, from its own literal or the helper it calls."""
    literal = find_literal(body)
    if literal is not None:
        name, kind = literal_name(literal, text), literal_kind(literal)
        if name and kind:
            return name, kind
    for match in CALL.finditer(body):
        helper = match.group(1)
        if helper in {"ActionSpec", "let", "if", "match", "for", "while", "return", "Some", "None"}:
            continue
        open_paren = match.end() - 1
        close = balanced(body, open_paren, "(", ")")
        if close is None:
            continue
        helper_body = fn_body(text, helper)
        if helper_body is None:
            continue
        helper_literal = find_literal(helper_body)
        if helper_literal is None:
            continue
        name = args_name(body[open_paren + 1 : close], text) or literal_name(
            helper_literal, text
        )
        kind = literal_kind(helper_literal)
        if name and kind:
            return name, kind
    return None


def scan_sources(files: dict[str, str]) -> list[tuple[str, str]]:
    """Every registered action as ``(name, kind)``, fail-closed on anything unresolved."""
    entries: list[tuple[str, str]] = []
    seen: dict[str, str] = {}
    for path in sorted(files):
        text = mask_comments(files[path])
        for block in ACTION_ATTR.findall(text):
            name = ATTR_NAME.search(block)
            kind = ATTR_KIND.search(block)
            if not name or not kind:
                raise ValueError(f"{path}: a #[crate::action] declaration lacks name or kind")
            entries.append((name.group(1), KINDS.get(kind.group(1), kind.group(1).lower())))
        for name in SUBMIT_RE.findall(text):
            body = fn_body(text, name)
            if body is None:
                raise ValueError(f"{path}: submission {name} has no `fn {name}(…) -> ActionSpec`")
            resolved = resolve_manual(body, text)
            if resolved is None:
                raise ValueError(
                    f"{path}: submission {name} does not resolve to one name and kind"
                )
            entries.append(resolved)
    for name, _ in entries:
        if name in seen:
            raise ValueError(f"action {name!r} is registered more than once")
        seen[name] = name
    return entries


def source_files_fs(root: Path) -> dict[str, str]:
    base = root / SRC_PREFIX
    if not base.is_dir():
        raise ValueError(f"{root}: no {SRC_PREFIX} directory")
    return {
        path.relative_to(root).as_posix(): path.read_text(encoding="utf-8")
        for path in sorted(base.rglob("*.rs"))
    }


def source_files_git(repo: str, rev: str) -> dict[str, str]:
    """All ``crates/actions/src`` sources at ``rev`` in one `git archive` read."""
    out = git(repo, "archive", "--format=tar", rev, "--", SRC_PREFIX)
    if out.returncode != 0:
        raise ValueError(f"cannot archive {rev}: {out.stderr.decode(errors='replace').strip()}")
    files: dict[str, str] = {}
    with tarfile.open(fileobj=io.BytesIO(out.stdout)) as archive:
        for member in archive.getmembers():
            if member.isfile() and member.name.endswith(".rs"):
                handle = archive.extractfile(member)
                if handle is not None:
                    files[member.name] = handle.read().decode("utf-8", "replace")
    return files


def _sample_names(text: str) -> set[str]:
    clean = mask_comments(text)
    names = set(SAMPLE.findall(clean))
    names |= {name for name in SAMPLE_NAME_FIELD.findall(clean) if ACTION_SHAPE.match(name)}
    return names


def _first_difference(left: list[str], right: list[str]) -> str | None:
    for index, (one, two) in enumerate(zip(left, right)):
        if one != two:
            return f'index {index} ("{one}" where the source has "{two}")'
    return None


def check(read: Callable[[str], str | None], sources: list[tuple[str, str]]) -> list[str]:
    """Every mirror against the registry source; empty means consistent."""
    names = sorted(name for name, _ in sources)
    name_set = set(names)
    internal = sum(1 for _, kind in sources if kind == "internal")
    external = sum(1 for _, kind in sources if kind == "external")

    expected_text = read(EXPECTED_PATH)
    count_text = read(COUNT_PATH)
    parity_text = read(PARITY_PATH)
    dump_text = read(DUMP_PATH)
    missing = [
        path
        for path, text in (
            (EXPECTED_PATH, expected_text),
            (COUNT_PATH, count_text),
            (PARITY_PATH, parity_text),
            (DUMP_PATH, dump_text),
        )
        if text is None or not text.strip()
    ]
    if missing:
        raise ValueError(f"a mirror file is missing or empty: {', '.join(missing)}")

    match = EXPECTED_DECL.search(expected_text)
    if not match:
        raise ValueError(f"cannot parse EXPECTED in {EXPECTED_PATH}")
    length_literal, body = int(match.group(1)), match.group(2)
    expected = QUOTED.findall(body)

    api_counts = [int(match.group(2)) for match in API_COUNT.finditer(count_text)]
    if not api_counts:
        raise ValueError(f"cannot parse the registry.len() assertion in {COUNT_PATH}")

    errors: list[str] = []
    expected_set = set(expected)
    absent = sorted(name_set - expected_set)
    extra = sorted(expected_set - name_set)
    if absent:
        errors.append(
            f'{EXPECTED_PATH}: EXPECTED is missing action "{absent[0]}"'
            + (f" (+{len(absent) - 1} more)" if len(absent) > 1 else "")
        )
    if extra:
        errors.append(
            f'{EXPECTED_PATH}: EXPECTED names "{extra[0]}" which the registry source does not '
            "register" + (f" (+{len(extra) - 1} more)" if len(extra) > 1 else "")
        )
    if not absent and not extra:
        difference = _first_difference(expected, names)
        if difference:
            errors.append(f"{EXPECTED_PATH}: EXPECTED order differs at {difference}")
    if length_literal != len(names):
        errors.append(
            f"{EXPECTED_PATH}: EXPECTED length literal is {length_literal}, the registry source "
            f"registers {len(names)}"
        )
    if len(expected_set) != len(expected):
        errors.append(f"EXPECTED repeats a name: {len(expected) - len(expected_set)} duplicate(s)")

    ie = INTERNAL_EXTERNAL.search(expected_text)
    if ie:
        got_internal, got_external = int(ie.group(1)), int(ie.group(2))
        if (got_internal, got_external) != (internal, external):
            errors.append(
                f"{EXPECTED_PATH}: count assertion is ({got_internal}, {got_external}); the "
                f"registry source is ({internal}, {external})"
            )
    else:
        errors.append(f"{EXPECTED_PATH}: no `assert_eq!((internal, external), …)` count assertion")

    for value in api_counts:
        if value != len(names):
            errors.append(
                f"{COUNT_PATH}: registry.len() literal is {value}; the registry source registers "
                f"{len(names)}"
            )

    samples = _sample_names(parity_text)
    missing_samples = sorted(name_set - samples)
    unknown_samples = sorted(samples - name_set)
    if missing_samples:
        errors.append(
            f'{PARITY_PATH}: missing sample for action "{missing_samples[0]}"'
            + (f" (+{len(missing_samples) - 1} more)" if len(missing_samples) > 1 else "")
        )
    if unknown_samples:
        errors.append(
            f'{PARITY_PATH}: sample names "{unknown_samples[0]}" which the registry source does '
            "not register" + (f" (+{len(unknown_samples) - 1} more)" if len(unknown_samples) > 1 else "")
        )

    try:
        doc = json.loads(dump_text)
    except ValueError as exc:
        raise ValueError(f"{DUMP_PATH}: unreadable JSON: {exc}") from exc
    if not isinstance(doc, dict) or not isinstance(doc.get("actions"), list):
        raise ValueError(f"{DUMP_PATH}: expected an object with an actions array")
    rows = doc["actions"]
    names_in_dump = [row for row in rows if isinstance(row, str)]
    if len(names_in_dump) != len(rows):
        raise ValueError(f"{DUMP_PATH}: non-string rows in actions")
    dump_set = set(names_in_dump)
    dump_absent = sorted(name_set - dump_set)
    dump_extra = sorted(dump_set - name_set)
    if dump_absent:
        errors.append(
            f'{DUMP_PATH}: missing action "{dump_absent[0]}"'
            + (f" (+{len(dump_absent) - 1} more)" if len(dump_absent) > 1 else "")
        )
    if dump_extra:
        errors.append(
            f'{DUMP_PATH}: names "{dump_extra[0]}" which the registry source does not register'
            + (f" (+{len(dump_extra) - 1} more)" if len(dump_extra) > 1 else "")
        )
    if not dump_absent and not dump_extra:
        difference = _first_difference(names_in_dump, names)
        if difference:
            errors.append(f"{DUMP_PATH}: actions order differs at {difference}")
    return errors


def check_paths(root: Path) -> tuple[list[str], int]:
    """Check a plain directory (used by ``--self-test`` and by fixtures)."""
    files = source_files_fs(root)
    sources = scan_sources(files)

    def read(path: str) -> str | None:
        target = root / path
        return target.read_text(encoding="utf-8") if target.is_file() else None

    return check(read, sources), len(sources)


# ── the generator ───────────────────────────────────────────────────────────────────────────


def _remove_generated_block(text: str) -> str:
    out: list[str] = []
    inside = False
    for line in text.splitlines(keepends=True):
        if BEGIN_MARK in line:
            inside = True
            continue
        if inside:
            if END_MARK in line:
                inside = False
            continue
        out.append(line)
    return "".join(out)


def _insert_generated_block(text: str, names: list[str]) -> str:
    match = re.search(r"fn\s+samples\s*\([^)]*\)\s*->\s*Vec<Sample>\s*\{", text, re.S)
    if not match:
        raise ValueError(f"{PARITY_PATH}: cannot find `fn samples(…) -> Vec<Sample>`")
    vec = text.find("vec![", match.end())
    if vec < 0:
        raise ValueError(f"{PARITY_PATH}: cannot find the samples() `vec![`")
    line_end = text.find("\n", vec)
    line_end = len(text) if line_end < 0 else line_end + 1
    block = (
        "        // BEGIN registry-gen: generated samples — replace with a curated sample\n"
        + "".join(f'        plain("{name}", json!({{}}), None),\n' for name in names)
        + "        // END registry-gen\n"
    )
    return text[:line_end] + block + text[line_end:]


def render_mirrors(root: Path) -> tuple[dict[str, str], list[str]]:
    """The four rendered mirrors and any refusal; nothing is written here."""
    sources = scan_sources(source_files_fs(root))
    names = sorted(name for name, _ in sources)
    internal = sum(1 for _, kind in sources if kind == "internal")
    external = sum(1 for _, kind in sources if kind == "external")
    name_set = set(names)

    rendered: dict[str, str] = {}
    expected_text = (root / EXPECTED_PATH).read_text(encoding="utf-8")
    match = EXPECTED_DECL.search(expected_text)
    if not match:
        raise ValueError(f"cannot parse EXPECTED in {EXPECTED_PATH}")
    allow = "#[allow(clippy::large_const_arrays)]\n"
    block = (
        allow
        + f"const EXPECTED: [&str; {len(names)}] = [\n"
        + "".join(f'    "{name}",\n' for name in names)
        + "];"
    )
    prefix = expected_text[: match.start()]
    if prefix.endswith(allow):
        prefix = prefix[: -len(allow)]
    expected_text = prefix + block + expected_text[match.end() :]
    # The pattern stops at the count tuple's `)`, so the `assert_eq!` call's own `)` stays in the
    # surrounding text and must not be duplicated here.
    expected_text, count_assertions = INTERNAL_EXTERNAL.subn(
        lambda _: f"assert_eq!((internal, external), ({internal}, {external})",
        expected_text,
    )
    if count_assertions == 0:
        raise ValueError(
            f"{EXPECTED_PATH}: no `assert_eq!((internal, external), …)` count assertion"
        )
    rendered[EXPECTED_PATH] = expected_text

    count_text = (root / COUNT_PATH).read_text(encoding="utf-8")
    count_text, count = API_COUNT.subn(
        lambda m: m.group(1) + str(len(names)), count_text
    )
    if count == 0:
        raise ValueError(f"cannot parse the registry.len() assertion in {COUNT_PATH}")
    rendered[COUNT_PATH] = count_text

    parity_text = _remove_generated_block((root / PARITY_PATH).read_text(encoding="utf-8"))
    curated = _sample_names(parity_text)
    unregistered = sorted(curated - name_set)
    refusals: list[str] = []
    if unregistered:
        refusals.append(
            f'{PARITY_PATH}: curated sample names "{unregistered[0]}" which the registry source '
            "does not register; remove the hand-authored sample yourself"
        )
    missing_samples = sorted(name_set - curated)
    if missing_samples:
        parity_text = _insert_generated_block(parity_text, missing_samples)
    rendered[PARITY_PATH] = parity_text

    dump_text = (root / DUMP_PATH).read_text(encoding="utf-8")
    dump = json.loads(dump_text)
    version = dump.get("version", 1) if isinstance(dump, dict) else 1
    rendered[DUMP_PATH] = (
        json.dumps({"actions": names, "version": version}, indent=2) + "\n"
    )
    return rendered, refusals


def write_mirrors(root: Path) -> int:
    """Render and write the four mirrors; refuse without writing on any unresolvable sample."""
    try:
        rendered, refusals = render_mirrors(root)
    except (OSError, ValueError) as exc:
        print(f"check-registry-invariants: {exc}", file=sys.stderr)
        return 2
    if refusals:
        for refusal in refusals:
            print(f"REFUSED {refusal}")
        return 1
    changed = 0
    for path, text in rendered.items():
        target = root / path
        if target.read_text(encoding="utf-8") != text:
            target.write_text(text, encoding="utf-8")
            changed += 1
    print(f"registry-gen: wrote {len(rendered)} mirrors ({changed} changed)")
    return 0


# ── self-test ───────────────────────────────────────────────────────────────────────────────


def write_fixture(root: Path, *, api_count: int, samples: list[str]) -> None:
    """A minimal consistent tree with the given red injected."""
    names = ["a.one", "b.two"]
    (root / "crates/actions/tests").mkdir(parents=True, exist_ok=True)
    (root / "crates/actions/src").mkdir(parents=True, exist_ok=True)
    (root / "crates/api/src").mkdir(parents=True, exist_ok=True)
    (root / "docs/design/data").mkdir(parents=True, exist_ok=True)
    attrs = "\n".join(
        f'#[crate::action(name = "{name}", version = 1, kind = "internal")]\nasync fn f{i}() {{}}'
        for i, name in enumerate(names)
    )
    (root / "crates/actions/src/probe.rs").write_text(attrs + "\n", encoding="utf-8")
    (root / EXPECTED_PATH).write_text(
        "const EXPECTED: [&str; 2] = [\n"
        + "".join(f'    "{name}",\n' for name in names)
        + "];\n"
        + "fn t() { assert_eq!((internal, external), (2, 0)); }\n",
        encoding="utf-8",
    )
    (root / COUNT_PATH).write_text(
        f'fn t() {{ assert_eq!(registry.len(), {api_count}, "the live registry"); }}\n',
        encoding="utf-8",
    )
    (root / PARITY_PATH).write_text(
        "fn samples() -> Vec<Sample> { let mut out = vec![\n"
        + "".join(f'        plain("{name}", json!({{}}), None),\n' for name in samples)
        + "    ]; out }\n",
        encoding="utf-8",
    )
    (root / DUMP_PATH).write_text(
        json.dumps({"actions": names, "version": 1}, indent=2) + "\n", encoding="utf-8"
    )


def _manual_fixture() -> str:
    return (
        '\nconst MANUAL_NAME: &str = "c.manual";\n'
        "fn manual_spec() -> ActionSpec {\n"
        "    ActionSpec { name: Cow::Borrowed(MANUAL_NAME), version: 1, "
        "kind: ActionKind::External }\n"
        "}\n"
        "inventory::submit! { ActionRegistration::new(manual_spec) }\n"
    )


def self_test(quiet: bool = False) -> int:
    import tempfile

    cases = [
        ("clean", dict(api_count=2, samples=["a.one", "b.two"]), [], None),
        ("api-count", dict(api_count=1, samples=["a.one", "b.two"]), ["registry.len() literal is 1"], None),
        ("parity", dict(api_count=2, samples=["a.one"]), ["b.two"], None),
        ("commented-sample", dict(api_count=2, samples=["a.one", "b.two"]), ["b.two"], "comment"),
        ("dump-missing", dict(api_count=2, samples=["a.one", "b.two"]), ["missing or empty"], "drop"),
        ("dump-not-object", dict(api_count=2, samples=["a.one", "b.two"]), ["actions array"], "shape"),
        ("dump-bad-json", dict(api_count=2, samples=["a.one", "b.two"]), ["unreadable JSON"], "badjson"),
        ("api-two-literals", dict(api_count=2, samples=["a.one", "b.two"]), ["635"], "multi"),
        ("write-roundtrip", dict(api_count=2, samples=["a.one", "b.two"]), [], "write-roundtrip"),
        ("write-stale-api", dict(api_count=1, samples=["a.one", "b.two"]), [], "write-stale-api"),
        ("write-missing-sample", dict(api_count=2, samples=["a.one"]), [], "write-missing-sample"),
        ("write-new-action", dict(api_count=2, samples=["a.one", "b.two"]), [], "write-new-action"),
        ("write-manual", dict(api_count=2, samples=["a.one", "b.two"]), [], "write-manual"),
        (
            "write-refuses-curated-removal",
            dict(api_count=2, samples=["a.one", "b.two"]),
            ["b.two"],
            "write-refuse-removal",
        ),
        (
            "write-unresolved-submit",
            dict(api_count=2, samples=["a.one", "b.two"]),
            ["does not resolve"],
            "write-unresolved",
        ),
    ]
    failed = 0
    with tempfile.TemporaryDirectory() as tmp:
        for name, kwargs, needles, mutate in cases:
            root = Path(tmp) / name
            write_fixture(root, **kwargs)
            parity = root / PARITY_PATH
            if mutate == "comment":
                parity.write_text(
                    parity.read_text(encoding="utf-8").replace(
                        'plain("b.two"', '// plain("b.two"'
                    ),
                    encoding="utf-8",
                )
            elif mutate == "drop":
                (root / DUMP_PATH).unlink()
            elif mutate == "shape":
                (root / DUMP_PATH).write_text("[1, 2, 3]", encoding="utf-8")
            elif mutate == "badjson":
                (root / DUMP_PATH).write_text("{not json", encoding="utf-8")
            elif mutate == "multi":
                api = root / COUNT_PATH
                api.write_text(
                    api.read_text(encoding="utf-8")
                    + 'fn u() { assert_eq!(registry.len(), 635, "stale"); }\n',
                    encoding="utf-8",
                )
            elif mutate == "write-roundtrip":
                before = {
                    path: (root / path).read_bytes()
                    for path in (EXPECTED_PATH, COUNT_PATH, PARITY_PATH, DUMP_PATH)
                }
                rc = write_mirrors(root)
                after = {
                    path: (root / path).read_bytes()
                    for path in (EXPECTED_PATH, COUNT_PATH, PARITY_PATH, DUMP_PATH)
                }
                ok = rc == 0 and before == after
                if not quiet:
                    print(f"self-test {name}: {'PASS' if ok else 'FAIL'} rc={rc}")
                failed += 0 if ok else 1
                continue
            elif mutate == "write-stale-api":
                rc = write_mirrors(root)
                errors, _ = check_paths(root)
                ok = rc == 0 and not errors
                if not quiet:
                    print(f"self-test {name}: {'PASS' if ok else 'FAIL'} rc={rc} {errors}")
                failed += 0 if ok else 1
                continue
            elif mutate == "write-missing-sample":
                rc = write_mirrors(root)
                errors, _ = check_paths(root)
                ok = rc == 0 and not errors and "b.two" in parity.read_text(encoding="utf-8")
                if not quiet:
                    print(f"self-test {name}: {'PASS' if ok else 'FAIL'} rc={rc} {errors}")
                failed += 0 if ok else 1
                continue
            elif mutate == "write-new-action":
                probe = root / "crates/actions/src/probe.rs"
                probe.write_text(
                    probe.read_text(encoding="utf-8")
                    + '#[crate::action(name = "c.new", version = 1, kind = "internal")]\n'
                    "async fn f3() {}\n",
                    encoding="utf-8",
                )
                rc = write_mirrors(root)
                errors, count = check_paths(root)
                expected = (root / EXPECTED_PATH).read_text(encoding="utf-8")
                dump = json.loads((root / DUMP_PATH).read_text(encoding="utf-8"))
                ok = (
                    rc == 0
                    and not errors
                    and count == 3
                    and "[&str; 3]" in expected
                    and "(3, 0)" in expected
                    and "c.new" in parity.read_text(encoding="utf-8")
                    and "c.new" in dump["actions"]
                )
                if not quiet:
                    print(f"self-test {name}: {'PASS' if ok else 'FAIL'} rc={rc} count={count} {errors}")
                failed += 0 if ok else 1
                continue
            elif mutate == "write-manual":
                probe = root / "crates/actions/src/probe.rs"
                probe.write_text(
                    probe.read_text(encoding="utf-8") + _manual_fixture(), encoding="utf-8"
                )
                rc = write_mirrors(root)
                errors, count = check_paths(root)
                expected = (root / EXPECTED_PATH).read_text(encoding="utf-8")
                ok = (
                    rc == 0
                    and not errors
                    and count == 3
                    and "c.manual" in expected
                    and "(2, 1)" in expected
                )
                if not quiet:
                    print(f"self-test {name}: {'PASS' if ok else 'FAIL'} rc={rc} count={count} {errors}")
                failed += 0 if ok else 1
                continue
            elif mutate == "write-refuse-removal":
                (root / "crates/actions/src/probe.rs").write_text(
                    '#[crate::action(name = "a.one", version = 1, kind = "internal")]\n'
                    "async fn f0() {}\n",
                    encoding="utf-8",
                )
                rc = write_mirrors(root)
                ok = rc == 1
                if not quiet:
                    print(f"self-test {name}: {'PASS' if ok else 'FAIL'} rc={rc}")
                failed += 0 if ok else 1
                continue
            elif mutate == "write-unresolved":
                probe = root / "crates/actions/src/probe.rs"
                probe.write_text(
                    probe.read_text(encoding="utf-8")
                    + "\nfn broken() -> ActionSpec {\n"
                    "    ActionSpec { name: unresolved_name, version: 1, "
                    "kind: ActionKind::Internal }\n"
                    "}\n"
                    "inventory::submit! { ActionRegistration::new(broken) }\n",
                    encoding="utf-8",
                )
                rc = write_mirrors(root)
                ok = rc == 2
                if not quiet:
                    print(f"self-test {name}: {'PASS' if ok else 'FAIL'} rc={rc}")
                failed += 0 if ok else 1
                continue
            try:
                errors, _ = check_paths(root)
            except ValueError as exc:  # unreadable input is an expected failure in these cases
                errors = [str(exc)]
            if needles:
                ok = bool(errors) and all(any(needle in e for e in errors) for needle in needles)
            else:
                ok = not errors
            if not quiet:
                print(f"self-test {name}: {'PASS' if ok else 'FAIL'}" + ("" if ok else f" {errors}"))
            if not ok:
                failed += 1
                if quiet:
                    print(f"self-test {name}: FAIL {errors}")
    return 1 if failed else 0


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--repo", default=".", help="git repository to read")
    parser.add_argument("--rev", default=None, help="revision to check (default HEAD)")
    parser.add_argument("--root", default=None, help="filesystem tree to check or write")
    parser.add_argument("--write", action="store_true", help="regenerate the four mirrors")
    parser.add_argument("--check", action="store_true", help="check only (the default)")
    parser.add_argument("--quiet", action="store_true")
    parser.add_argument("--self-test", action="store_true", help="run the fixture replay and exit")
    args = parser.parse_args(argv)

    if args.self_test:
        return self_test(args.quiet)
    if args.write:
        if args.rev:
            print(
                "check-registry-invariants: --write is filesystem-only; it does not write a git "
                "revision",
                file=sys.stderr,
            )
            return 2
        return write_mirrors(Path(args.root or "."))

    try:
        if args.root:
            root = Path(args.root)
            sources = scan_sources(source_files_fs(root))

            def read(path: str) -> str | None:
                target = root / path
                return target.read_text(encoding="utf-8") if target.is_file() else None

        else:
            rev = args.rev or "HEAD"
            sources = scan_sources(source_files_git(args.repo, rev))

            def read(path: str) -> str | None:
                return show(args.repo, rev, path)

        errors = check(read, sources)
    except (OSError, ValueError) as exc:
        print(f"check-registry-invariants: unreadable input: {exc}", file=sys.stderr)
        return 2

    if errors:
        for error in errors:
            print(f"FAIL {error}")
        return 1
    if not args.quiet:
        origin = args.root or (args.rev or "HEAD")
        print(
            f"registry invariants at {origin}: {len(sources)} actions consistent across EXPECTED, "
            "the api count, the parity samples and the actions dump"
        )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
