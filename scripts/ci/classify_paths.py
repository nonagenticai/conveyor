#!/usr/bin/env python3
"""Which changed paths require the heavy conditional jobs.

`design-pack`, `lean-model` and (on a pull request) `service-image` cost runner minutes and run
on every event today. This predicate is the one place that decides whether their inputs changed;
`classify` in `.github/workflows/ci-public.yml` calls it and the three jobs gate on its answer.

Fail-safe: an absent, empty, unreadable or unparseable diff prints `true`. A gate that cannot see
the diff has not seen that the paths are untouched, so it must run (the same rule as
`image_needed`).

The input is the changed-path list git emits: `git diff --name-only` (one path per line, C-style
quoted when it contains unusual bytes) or `git diff --name-status` rows (`M<TAB>path`,
`R100<TAB>old<TAB>new`, `C075<TAB>old<TAB>new`). Quoted paths are decoded before matching, both
sides of a rename/copy are classified, and any line that cannot be parsed safely fails the whole
input safe to `true` instead of being treated as an unrelated path.
"""

from __future__ import annotations

import argparse
import contextlib
import functools
import io
import json
import re
import sys
import tempfile
from pathlib import Path

# @verify=ci-policy.gate.1 — the fail-safe and batch cases below are the tagged test.
# The data/claims half of the design pack: docs/design (data + docs + claims sources),
# docs/decisions and seed, plus the claims documents the data checks read.
DESIGN_PREFIXES = ("docs/design/", "docs/decisions/", "seed/", "docs/evidence/claims")
DESIGN_FILES = (
    "docs/evidence/claims.json",
    "scripts/ci/board.py",
    "scripts/ci/control_snapshot.py",
    ".github/workflows/ci-public.yml",
    "scripts/ci/classify_paths.py",
)
# #3565: the paths the design-data gate evidence hashes are design inputs. A change to any
# `test_files` / `source_files` entry of a rework gate evidence JSON must run design-data in
# PR CI, or the PR passes PR CI and is ejected from the merge queue by the design-data gate.
EVIDENCE_DIR = Path(__file__).resolve().parents[2] / "docs" / "evidence" / "rework"
EVIDENCE_FILES = (
    "T16-sop-gate.json",
    "T2-gate.json",
    "T4-coach-gate.json",
    "GEMBA-WALK-gate.json",
)


@functools.lru_cache(maxsize=1)
def _evidence_design_paths() -> frozenset[str]:
    """Every repo-relative path bound by the committed design-data gate evidence.

    A missing or unreadable evidence file contributes nothing (the existing prefix and file
    rules still apply); the bound set is read at run time so an evidence refresh never drifts.
    """
    bound: set[str] = set()
    for name in EVIDENCE_FILES:
        try:
            data = json.loads((EVIDENCE_DIR / name).read_text(encoding="utf-8"))
        except (OSError, ValueError):
            continue
        if not isinstance(data, dict):
            continue
        for key in ("test_files", "source_files"):
            files = data.get(key)
            if isinstance(files, dict):
                bound.update(path for path in files if isinstance(path, str))
            elif isinstance(files, list):
                bound.update(path for path in files if isinstance(path, str))
    return frozenset(bound)
# The rendered-surface half: docs/design docs, scripts, assets and root surface sources; the
# data directory alone does not trigger a browser surface re-render. The gate's own definition is
# included so editing the surfaces job re-runs it.
SURFACES_PREFIXES = ("docs/design/docs/", "docs/design/scripts/", "docs/design/assets/")
SURFACES_FILES = (
    ".github/workflows/ci-public.yml",
    "scripts/ci/classify_paths.py",
    "scripts/ci/design-pack.sh",
)
LEAN_PREFIXES = ("docs/spec/lean/", "scripts/lean/")
LEAN_FILES = ("scripts/ci/tests/lean_model_workflow.sh",)
# #2803: the inputs of the `docker/Dockerfile.service` build of conveyor-platform/conveyor-health,
# plus the gate's own definition (the workflow and this classifier) so a gate edit re-runs it.
SERVICE_IMAGE_PREFIXES = (".cargo/", "crates/platform/")
SERVICE_IMAGE_FILES = (
    "docker/Dockerfile.service",
    ".dockerignore",
    "Cargo.toml",
    "Cargo.lock",
    "rust-toolchain.toml",
    ".github/workflows/ci-public.yml",
    "scripts/ci/classify_paths.py",
)

# Name-status rows: A/C/D/M/R/T/U/X/B with an optional similarity score for R/C.
_STATUS_RE = re.compile(r"^([ACDMRTUXB])(\d*)$")
_SPACE_STATUS_RE = re.compile(r"^([ACDMRTUXB])(\d*)[ ]+(.*)$")

# Single-path status codes; R/C carry an old path and a new path.
_RENAME_CODES = frozenset({"R", "C"})

# Raw diff metadata that is not a changed-path line. Seeing any of it means the caller fed a
# patch instead of a path list, so the classifier has not seen the changed paths and fails safe.
_DIFF_METADATA_PREFIXES = (
    "diff --git ",
    "diff --cc ",
    "diff --combined ",
    "index ",
    "old mode ",
    "new mode ",
    "deleted file mode ",
    "new file mode ",
    "copy from ",
    "copy to ",
    "rename from ",
    "rename to ",
    "similarity index ",
    "dissimilarity index ",
    "@@ ",
    "@@@",
    "--- ",
    "+++ ",
    "Binary files ",
    "GIT binary patch",
    "Submodule ",
    "\\ No newline at end of file",
)
_RAW_DIFF_RE = re.compile(r"^:[0-7]{6} [0-7]{6} ")

_GIT_SIMPLE_ESCAPES = {
    "a": 0x07,
    "b": 0x08,
    "f": 0x0C,
    "n": 0x0A,
    "r": 0x0D,
    "t": 0x09,
    "v": 0x0B,
    "\\": 0x5C,
    '"': 0x22,
}


class UnreadableDiff(ValueError):
    """The changed-path input cannot be classified safely; the caller fails safe."""


def needed(kind: str, paths: list[str]) -> bool:
    """True when any path in ``paths`` is an input of the heavy job ``kind``."""
    if not paths:
        # Fail-safe: no readable diff means the gate has not seen the paths are untouched.
        return True
    if kind == "design":
        bound = _evidence_design_paths()
        for path in paths:
            if path.startswith(DESIGN_PREFIXES) or path in DESIGN_FILES or path in bound:
                return True
            if path.startswith("scripts/ci/") and "design-pack" in path and path.endswith((".sh", ".py")):
                return True
        return False
    if kind == "surfaces":
        for path in paths:
            if path.startswith(SURFACES_PREFIXES) or path in SURFACES_FILES:
                return True
            # Every other file under docs/design (root JS/CSS/HTML, architecture, images) is a
            # surface source; docs/design/data is consumed by the data checks, not re-rendered.
            if path.startswith("docs/design/") and not path.startswith("docs/design/data/"):
                return True
        return False
    if kind == "lean":
        return any(path.startswith(LEAN_PREFIXES) or path in LEAN_FILES for path in paths)
    if kind == "service-image":
        return any(
            path.startswith(SERVICE_IMAGE_PREFIXES) or path in SERVICE_IMAGE_FILES for path in paths
        )
    raise ValueError(f"unknown kind: {kind}")


def _unquote_git_path(token: str) -> str:
    """Decode a git C-style quoted path token, or raise UnreadableDiff when malformed."""
    if len(token) < 2 or not token.startswith('"') or not token.endswith('"'):
        raise UnreadableDiff(f"unterminated quoted path: {token!r}")
    raw = bytearray()
    index = 1
    end = len(token) - 1
    while index < end:
        char = token[index]
        if char == '"':
            raise UnreadableDiff(f"unescaped quote inside quoted path: {token!r}")
        if char != "\\":
            raw.extend(char.encode("utf-8"))
            index += 1
            continue
        index += 1
        if index >= end:
            raise UnreadableDiff(f"trailing backslash in quoted path: {token!r}")
        escape = token[index]
        if escape in _GIT_SIMPLE_ESCAPES:
            raw.append(_GIT_SIMPLE_ESCAPES[escape])
            index += 1
            continue
        if escape not in "01234567":
            raise UnreadableDiff(f"unknown escape \\{escape} in quoted path: {token!r}")
        if index + 3 > end:
            raise UnreadableDiff(f"short octal escape in quoted path: {token!r}")
        digits = token[index : index + 3]
        if any(digit not in "01234567" for digit in digits):
            raise UnreadableDiff(f"malformed octal escape in quoted path: {token!r}")
        value = int(digits, 8)
        if value > 0xFF:
            raise UnreadableDiff(f"octal escape out of range in quoted path: {token!r}")
        raw.append(value)
        index += 3
    try:
        return bytes(raw).decode("utf-8")
    except UnicodeDecodeError as error:
        raise UnreadableDiff(f"quoted path is not valid UTF-8: {token!r}") from error


def _plain_path(token: str) -> str:
    """Validate an unquoted path token, or raise UnreadableDiff when malformed."""
    if not token:
        raise UnreadableDiff("empty path token")
    if '"' in token:
        raise UnreadableDiff(f"unexpected quote in path token: {token!r}")
    if "\x00" in token or any(ord(char) < 0x20 or ord(char) == 0x7F for char in token):
        raise UnreadableDiff(f"control character in path token: {token!r}")
    return token


def _path_token(token: str) -> str:
    if token.startswith('"'):
        return _unquote_git_path(token)
    return _plain_path(token)


def _split_quoted_tokens(text: str) -> list[str]:
    """Split a whitespace-separated line into tokens, keeping quoted tokens intact."""
    tokens: list[str] = []
    index = 0
    length = len(text)
    while index < length:
        while index < length and text[index] in " \t":
            index += 1
        if index >= length:
            break
        if text[index] == '"':
            start = index
            index += 1
            escaped = False
            while index < length:
                char = text[index]
                if escaped:
                    escaped = False
                elif char == "\\":
                    escaped = True
                elif char == '"':
                    index += 1
                    break
                index += 1
            else:
                raise UnreadableDiff(f"unterminated quoted token in: {text!r}")
            tokens.append(text[start:index])
        else:
            start = index
            while index < length and text[index] not in " \t":
                index += 1
            tokens.append(text[start:index])
    return tokens


def _split_arrow(text: str) -> tuple[str, str] | None:
    """Split ``old -> new`` at the first unquoted arrow, or None when there is none."""
    index = 0
    length = len(text)
    in_quote = False
    escaped = False
    while index < length:
        char = text[index]
        if escaped:
            escaped = False
            index += 1
            continue
        if in_quote:
            if char == "\\":
                escaped = True
            elif char == '"':
                in_quote = False
            index += 1
            continue
        if char == '"':
            in_quote = True
            index += 1
            continue
        if text.startswith(" -> ", index):
            return text[:index], text[index + 4 :]
        index += 1
    return None


def _status_paths(code: str, rest: str, line: str) -> list[str]:
    if code in _RENAME_CODES:
        tokens = _split_quoted_tokens(rest)
        if len(tokens) != 2:
            raise UnreadableDiff(f"rename/copy line needs old and new path: {line!r}")
        return [_path_token(tokens[0]), _path_token(tokens[1])]
    arrow = _split_arrow(rest)
    if arrow is not None and not rest.startswith('"'):
        old, new = arrow
        if old and new:
            return [_path_token(old.strip()), _path_token(new.strip())]
        raise UnreadableDiff(f"malformed path list line: {line!r}")
    return [_path_token(rest.strip())]


def _parse_line(line: str) -> list[str]:
    if "\x00" in line:
        raise UnreadableDiff("NUL byte in changed-path input")
    if line.startswith(_DIFF_METADATA_PREFIXES) or _RAW_DIFF_RE.match(line):
        raise UnreadableDiff(f"raw diff output is not a changed-path list: {line[:60]!r}")
    if "\t" in line:
        fields = line.split("\t")
        match = _STATUS_RE.match(fields[0])
        if not match:
            raise UnreadableDiff(f"malformed name-status line: {line!r}")
        code = match.group(1)
        if code in _RENAME_CODES:
            if len(fields) != 3:
                raise UnreadableDiff(f"rename/copy line needs old and new path: {line!r}")
            return [_path_token(fields[1]), _path_token(fields[2])]
        if len(fields) != 2:
            raise UnreadableDiff(f"name-status line needs exactly one path: {line!r}")
        return [_path_token(fields[1])]
    status = _SPACE_STATUS_RE.match(line)
    if status:
        return _status_paths(status.group(1), status.group(3), line)
    arrow = _split_arrow(line)
    if arrow is not None and not line.startswith('"'):
        old, new = arrow
        if old and new:
            return [_path_token(old.strip()), _path_token(new.strip())]
        raise UnreadableDiff(f"malformed path list line: {line!r}")
    return [_path_token(line)]


def parse_changed_paths(text: str) -> list[str]:
    """Decode a changed-path list; raise UnreadableDiff when any line cannot be parsed safely."""
    paths: list[str] = []
    for raw_line in text.split("\n"):
        line = raw_line[:-1] if raw_line.endswith("\r") else raw_line
        if line == "":
            continue
        if line.strip() == "":
            continue
        paths.extend(_parse_line(line))
    return paths


def read_paths(source: str | None) -> list[str]:
    if source is None:
        # Decode the raw bytes strictly: Python's text stdin may use surrogateescape, which
        # would let invalid UTF-8 masquerade as a non-matching path and skip the heavy job.
        buffer = getattr(sys.stdin, "buffer", None)
        if buffer is not None:
            text = buffer.read().decode("utf-8")
        else:
            text = sys.stdin.read()
    else:
        text = Path(source).read_text(encoding="utf-8")
    return parse_changed_paths(text)


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description="which changed paths need a heavy CI job")
    parser.add_argument("kind", nargs="?", choices=("design", "surfaces", "lean", "service-image"))
    parser.add_argument("--diff", default=None, help="changed-path list (default: stdin)")
    parser.add_argument("--self-test", action="store_true", help="run the fixture cases")
    args = parser.parse_args(argv)
    if args.self_test:
        return self_test()
    if args.kind is None:
        parser.error("kind is required unless --self-test is given")
    try:
        paths = read_paths(args.diff)
    except (OSError, UnicodeError, UnreadableDiff):
        # Fail-safe: an unreadable or unparseable diff must keep the heavy job, never skip it.
        print("true")
        return 0
    print("true" if needed(args.kind, paths) else "false")
    return 0


def _cases() -> list[tuple[str, list[str], bool]]:
    return [
        ("design", ["docs/design/data/standards.json"], True),
        ("design", ["docs/design/architecture/a.mmd"], True),
        ("design", ["scripts/ci/design-pack.sh"], True),
        ("design", ["scripts/ci/board.py"], True),
        ("design", ["seed/programme.json"], True),
        ("design", ["docs/evidence/claims.json"], True),
        ("design", ["docs/evidence/claims/claims-feed.json"], True),
        ("design", ["src/main.rs"], False),
        ("design", ["docs/plans/readme.md"], False),
        ("design", [], True),
        # P3 surfaces gate: docs/design docs and surface sources select surfaces; data-only,
        # decisions, seed and claims changes do not.
        ("surfaces", ["docs/design/docs/index.html"], True),
        ("surfaces", ["docs/design/scripts/check-v2.cjs"], True),
        ("surfaces", ["docs/design/v2.js"], True),
        ("surfaces", ["docs/design/assets/conveyor.svg"], True),
        ("surfaces", [".github/workflows/ci-public.yml"], True),
        ("surfaces", ["docs/design/data/standards.json"], False),
        ("surfaces", ["docs/design/data/actions.json"], False),
        ("surfaces", ["docs/decisions/0001-adr.md"], False),
        ("surfaces", ["seed/programme.json"], False),
        ("surfaces", ["docs/evidence/claims.json"], False),
        ("surfaces", ["src/main.rs"], False),
        ("surfaces", [], True),
        ("lean", ["docs/spec/lean/DeliveryModel.lean"], True),
        ("lean", ["scripts/lean/check-model.sh"], True),
        ("lean", ["scripts/ci/tests/lean_model_workflow.sh"], True),
        ("lean", ["src/main.rs"], False),
        ("lean", [], True),
        # #2803: Dockerfile.service inputs and the gate's own definition select service-image.
        ("service-image", ["docker/Dockerfile.service"], True),
        ("service-image", [".dockerignore"], True),
        ("service-image", ["Cargo.toml"], True),
        ("service-image", ["Cargo.lock"], True),
        ("service-image", ["rust-toolchain.toml"], True),
        ("service-image", [".cargo/config.toml"], True),
        ("service-image", ["crates/platform/Cargo.toml"], True),
        ("service-image", ["crates/platform/src/lib.rs"], True),
        # Global gate paths: editing the workflow or the classifier re-runs the gate.
        ("service-image", [".github/workflows/ci-public.yml"], True),
        ("service-image", ["scripts/ci/classify_paths.py"], True),
        ("service-image", ["apps/server/src/lib.rs"], False),
        ("service-image", ["crates/domain/src/lib.rs"], False),
        ("service-image", ["docs/plans/03-DELIVERY.md"], False),
        ("service-image", ["apps/server/src/lib.rs", "Cargo.lock"], True),
        ("service-image", [], True),
    ]


def _parse_cases() -> list[tuple[str, list[str]]]:
    return [
        ('"docs/design/caf\\303\\251.md"\n', ["docs/design/café.md"]),
        ('"docs/spec/lean/Mod\\303\\250le.lean"\n', ["docs/spec/lean/Modèle.lean"]),
        ('"docs/design/quoted\\"name.md"\n', ['docs/design/quoted"name.md']),
        ('"docs/design/back\\\\slash.md"\n', ["docs/design/back\\slash.md"]),
        ("docs/design/with space.md\n", ["docs/design/with space.md"]),
        ("docs/design/trailing space \n", ["docs/design/trailing space "]),
        ("M\tdocs/design/modified.md\n", ["docs/design/modified.md"]),
        ("D\tdocs/design/deleted.md\n", ["docs/design/deleted.md"]),
        ("A\tdocs/plans/added.md\n", ["docs/plans/added.md"]),
        (
            'R100\t"docs/design/caf\\303\\251.md"\tdocs/design/renamed.md\n',
            ["docs/design/café.md", "docs/design/renamed.md"],
        ),
        ("C075\tdocs/design/old.md\tsrc/new.md\n", ["docs/design/old.md", "src/new.md"]),
        ("R100 docs/design/old.md src/new.md\n", ["docs/design/old.md", "src/new.md"]),
        ("docs/design/old.md -> docs/design/new.md\n", ["docs/design/old.md", "docs/design/new.md"]),
        ("", []),
        ("\n\n  \n", []),
    ]


def _unreadable_cases() -> list[str]:
    return [
        '"docs/design/unterminated.md\n',
        '"docs/design/closed.md" trailing\n',
        '"docs/design/bad-escape\\q.md"\n',
        '"docs/design/short-octal\\30.md"\n',
        "docs/design/\x00nul.md\n",
        "diff --git a/src/x b/src/x\n+++ b/src/x\n",
        "+++ b/docs/design/x.md\n",
        "@@ -1 +1 @@\n",
        "index abc..def 100644\n",
        ":100644 100644 abc def M\tdocs/design/x.md\n",
        "R100\tonly-old.md\n",
        "R100\tdocs/design/a.md\tsrc/a.md\textra\n",
        "docs/design/raw\x07bell.md\n",
    ]


def self_test() -> int:
    failures: list[str] = []
    for kind, paths, want in _cases():
        got = needed(kind, paths)
        if got != want:
            failures.append(f"{kind} {paths!r}: got {got}, want {want}")
    # #3565: every path the design-data gate evidence binds is a design input; an unrelated
    # Rust file stays out of the classifier even though no prefix rule covers it.
    bound = _evidence_design_paths()
    if bound:
        for path in sorted(bound):
            if not needed("design", [path]):
                failures.append(
                    f"design evidence-bound path {path!r}: not classified as design input"
                )
        if needed("design", ["crates/media/src/lib.rs"]):
            failures.append("design crates/media/src/lib.rs: classified as design input")
    for text, want in _parse_cases():
        try:
            got = parse_changed_paths(text)
        except UnreadableDiff as error:
            failures.append(f"parse {text!r}: unexpectedly unreadable: {error}")
            continue
        if got != want:
            failures.append(f"parse {text!r}: got {got!r}, want {want!r}")
    for text in _unreadable_cases():
        try:
            got = parse_changed_paths(text)
        except UnreadableDiff:
            continue
        failures.append(f"parse {text!r}: should be unreadable, got {got!r}")
    # Mutation control: an inverted predicate must fail this test. If this stays green when
    # `needed` is flipped, the fixtures are not actually exercising it.
    original = globals()["needed"]
    globals()["needed"] = lambda kind, paths: not original(kind, paths)
    try:
        flipped = [c for c in _cases() if needed(c[0], c[1]) != c[2]]
    finally:
        globals()["needed"] = original
    if not flipped:
        failures.append("mutation control: the inverted predicate did not fail any case")
    # #2803 mutation control: an inverted service-image predicate specifically must fail its own
    # fixtures; the positive and negative cases are the proof that branch is exercised.
    original_svc = globals()["needed"]
    globals()["needed"] = lambda kind, paths: (
        not original_svc(kind, paths) if kind == "service-image" else original_svc(kind, paths)
    )
    try:
        svc_flipped = [
            c for c in _cases() if c[0] == "service-image" and needed(c[0], c[1]) != c[2]
        ]
    finally:
        globals()["needed"] = original_svc
    if not svc_flipped:
        failures.append("mutation control: the inverted service-image predicate did not fail any case")
    # #2803: an empty diff and an unreadable --diff through main must print true and exit 0
    # (fail-closed); the empty changed-path list is the same answer through `needed`.
    with tempfile.TemporaryDirectory() as tmp:
        empty = Path(tmp) / "empty-changed-paths.txt"
        empty.write_text("", encoding="utf-8")
        output = io.StringIO()
        with contextlib.redirect_stdout(output):
            rc_empty = main(["service-image", "--diff", str(empty)])
        if rc_empty != 0 or output.getvalue().strip() != "true":
            failures.append(
                f"service-image empty --diff: got rc={rc_empty} out={output.getvalue().strip()!r}, want rc=0 out='true'"
            )
        missing = Path(tmp) / "missing-changed-paths.txt"
        output = io.StringIO()
        with contextlib.redirect_stdout(output):
            rc = main(["service-image", "--diff", str(missing)])
        if rc != 0 or output.getvalue().strip() != "true":
            failures.append(
                f"service-image unreadable --diff: got rc={rc} out={output.getvalue().strip()!r}, want rc=0 out='true'"
            )
    # Mutation control: a parser that skips git unquoting must fail the quoted-path cases. If it
    # does not, the fixtures never exercised quoted paths through the real parser path.
    original_unquote = globals()["_unquote_git_path"]
    globals()["_unquote_git_path"] = lambda token: token
    try:
        unquote_mutants = []
        for text, want in _parse_cases():
            try:
                got = parse_changed_paths(text)
            except UnreadableDiff:
                unquote_mutants.append(text)
                continue
            if got != want:
                unquote_mutants.append(text)
    finally:
        globals()["_unquote_git_path"] = original_unquote
    if not unquote_mutants:
        failures.append("mutation control: disabling git unquoting did not fail any parse case")
    if failures:
        for failure in failures:
            print(f"classify_paths: {failure}", file=sys.stderr)
        return 1
    print("classify_paths: self-test ok")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
