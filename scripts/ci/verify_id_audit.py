#!/usr/bin/env python3
"""verify_id_audit — which declared `@verify` ids can a harness's verdict lines actually carry?

The scenario attester (scripts/ci/scenario_attest.py) proves a PR's DoD rows by running the
harness named in each row's `Verify:` command and reading its `ok: <id>` / `FAIL: <id>` lines
(`ID_LINE_RE`). A harness whose fixture passes but whose verdict line carries no id is invisible
to that reader: the scenario reports `unit_scenario_unverified` and the PR reds on a fixture that
was in fact passing — measured on PR #3321 (PROGVAL.6, fixed by ca90a33e03 on
issue/3320-to-fill-programme). This audit is the static, offline companion: given harness(es), it
lists every `@verify` id the harness declares for which no attester-readable verdict line can be
proven, classing each by the evidence found.

Classes (per declared id, in evidence precedence order):

  emitted              a verdict line the harness can emit carries the id (exact, or a lettered
                       sub-case exactly as `_harness_id_matches` binds it).
  missing-id           the declaration's own fixture emits verdict lines whose id position carries
                       no id — the PROGVAL.6 shape. The fixture can pass and still red the PR.
  unresolved-variable  the id occurs in code (an assignment, a for-list, an argument of a helper
                       whose verdict format is not attester-readable), so an emission path may
                       exist but the static pass cannot prove it.
  unresolved-site      no readable emission carries the id, no code occurrence found, but verdict
                       sites attributed to the declaration (or the file) hold ids the static pass
                       could not resolve (variables, parameters, command substitution, loops).
  format-unreadable    the file's verdict channel exists but its format is not readable by
                       `ID_LINE_RE` at all (e.g. `ok - ID:`, `ok ID:`, `PASS ID`): no declared id
                       can ever be read, whatever the fixtures emit.
  exit-code-witness    the file has no verdict-line channel at all; its proof is exit 0 and its
                       `@verify` tokens document which checks it witness (some headers name the
                       runner that carries the verdict lines instead).

Deterministic and offline: pure static parse, no subprocess, no network, sorted output. It proves
that a verdict line exists in the source; it does not prove the harness passes at runtime (the
attester's `--run-exec` run is that proof). Its static resolution is deliberately narrow: ids
emitted through variables, parameters, loops or nested harnesses are reported `unresolved-*` or
`format-unreadable`, never guessed as missing.

    verify_id_audit.py                          # the repo's scripts/ci/tests/*.sh
    verify_id_audit.py --json PATH...           # machine-readable, explicit harnesses
    verify_id_audit.py --fail-on missing-id     # exit 1 when any id is classed so (forward-only)

Exit 0 every declared id emitted or reported (the default is report-only), 1 when `--fail-on`
names classes that occur, 2 unreadable input or usage.
"""

from __future__ import annotations

import argparse
import json
import re
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
# The attester's own binder: the audit must not drift from the gate it predicts.
from scenario_attest import _harness_id_matches  # noqa: E402
import harness_kinds  # noqa: E402 — what kind of evidence each harness carries

REPO_ROOT = Path(__file__).resolve().parents[2]

CLASSES = (
    "emitted",
    "missing-id",
    "unresolved-variable",
    "unresolved-site",
    "format-unreadable",
    "exit-code-witness",
)

VERIFY_RE = re.compile(r"@verify\s*[=:]\s*([A-Za-z0-9._:/-]+)")
ID_TOKEN_RE = re.compile(r"[A-Za-z0-9._:/-]+")
# A verdict line the attester can read: echo/printf whose format string starts `ok:` / `FAIL:`.
READABLE_ECHO_RE = re.compile(r"""(?:echo|printf)\s+(?P<q>['"])(?P<fmt>ok:|FAIL:)""")
# A verdict-shaped line the attester cannot read: `ok - X`, `ok X`, `PASS X`, `FAIL - X` …
UNREADABLE_ECHO_RE = re.compile(
    r"""(?:echo|printf)\s+(?P<q>['"])(?P<fmt>(?:ok|FAIL|PASS)(?:\s+-)?(?:\s*%[sd]|\s))""",
)
FUNC_ONE_LINE_RE = re.compile(
    r"^\s*(?:function\s+)?([A-Za-z_][A-Za-z0-9_]*)\s*\(\s*\)\s*\{(?P<rest>.*)$"
)
ASSIGN_RE = re.compile(
    r"""^\s*(?:local\s+|export\s+|declare\s+)?([A-Za-z_][A-Za-z0-9_]*)=(?:"([^"]*)"|'([^']*)'|([^\s;]*))\s*$"""
)
FOR_RE = re.compile(r"^\s*for\s+([A-Za-z_][A-Za-z0-9_]*)\s+in\s+(.+?)(?:\s*;?\s*do)\s*$")
CALL_POSITION_RE_CACHE: dict[str, re.Pattern] = {}

ATTRIBUTION_WINDOW = 80  # lines: a verdict site belongs to its nearest preceding declaration


def _call_pattern(name: str, tail: str = r"\s+") -> re.Pattern:
    """A command-position call of `name`: line start, after ; & | ( { or a case-pattern `)`,
    or after a branch keyword.

    Built by concatenation, not an f-string: the position class contains `{`, which an f-string
    would read as a replacement field.
    """
    return re.compile(
        r"(?:^|(?<![A-Za-z0-9_-])[;&|({)]\s*|\b(?:then|else|elif|do)\s+)\s*"
        + re.escape(name)
        + tail
    )


def _heredoc_states(lines: list[str]) -> list[bool]:
    """For each line, whether it is heredoc body — fixture data, never a declaration or a call."""
    states: list[bool] = []
    stack: list[tuple[str, bool]] = []  # (delimiter, strip-tabs)
    for line in lines:
        if stack:
            delim, strip_tabs = stack[-1]
            candidate = line.lstrip("\t") if strip_tabs else line
            if candidate.rstrip("\r\n") == delim:
                stack.pop()
            states.append(True)
            continue
        states.append(False)
        for m in re.finditer(r"(<<-?)\s*(['\"]?)([A-Za-z_][A-Za-z0-9_]*)\2", line):
            stack.append((m.group(3), m.group(1) == "<<-"))
    return states


def _function_bodies(lines: list[str], in_heredoc: list[bool]) -> dict[str, tuple[int, int]]:
    """name -> (first_line, last_line), 0-based inclusive, for `name() { ... }` definitions."""
    bodies: dict[str, tuple[int, int]] = {}
    i = 0
    while i < len(lines):
        if in_heredoc[i]:
            i += 1
            continue
        m = FUNC_ONE_LINE_RE.match(lines[i])
        if not m:
            i += 1
            continue
        name, rest = m.group(1), m.group(2)
        if "}" in rest:
            bodies[name] = (i, i)  # one-line body: ok() { echo "ok: $1"; }
        else:
            # The `{` on the definition line opens the body: depth starts at 1.
            depth = 1 + rest.count("{") - rest.count("}")
            j = i + 1
            while j < len(lines) and depth > 0 and not in_heredoc[j]:
                depth += lines[j].count("{") - lines[j].count("}")
                j += 1
            bodies[name] = (i, min(j, len(lines) - 1))
        i = bodies[name][1] + 1
    return bodies


def _reads_directly(body_lines: list[str]) -> tuple[bool, bool]:
    """(readable echo?, unreadable echo?) inside a function body."""
    joined = "\n".join(body_lines)
    return bool(READABLE_ECHO_RE.search(joined)), bool(UNREADABLE_ECHO_RE.search(joined))


def _channels(bodies: dict[str, tuple[int, int]], lines: list[str]) -> dict[str, str]:
    """name -> readable | unreadable | wrapper, transitively through called helpers."""
    direct: dict[str, tuple[bool, bool]] = {}
    for name, (start, end) in bodies.items():
        direct[name] = _reads_directly(lines[start : end + 1])
    channel: dict[str, str] = {}

    def called_helpers(name: str) -> set[str]:
        start, end = bodies[name]
        found = set()
        for j in range(start, end + 1):
            for other in bodies:
                if other == name:
                    continue
                if _call_pattern(other).search(lines[j]):
                    found.add(other)
        return found

    # Iterate to a fixed point: a helper is readable when it echoes readably or every helper it
    # calls is readable; unreadable when it echoes unreadably or calls anything not readable.
    for name in bodies:
        rd, ud = direct[name]
        if rd:
            channel[name] = "readable"
        elif ud:
            channel[name] = "unreadable"
        else:
            channel[name] = "wrapper"
    for _ in range(len(bodies) + 1):
        changed = False
        for name in bodies:
            if direct[name][0] or direct[name][1]:
                continue
            called = called_helpers(name)
            known = [c for c in called if c in channel]
            if not known:
                continue
            verdict = "readable" if all(channel[c] == "readable" for c in known) else "unreadable"
            if channel[name] != verdict:
                channel[name] = verdict
                changed = True
        if not changed:
            break
    return channel


def _is_pure_param(text: str) -> bool:
    """True for a bare positional/special parameter (`$1`, `$@`, `$*`, `$#`) — a helper template.

    `ok() { echo "ok: $1"; }` is the helper's shape, not an emission: the id arrives at the call
    site, which is scanned separately. A scenario function echoing `FAIL: MAT.1 …` directly is an
    emission and must be recorded.
    """
    return bool(re.match(r"^\$(\{?)([0-9@*#])(\}?)$", text.strip()))


def _id_position_of_echo(line: str, match: re.Match) -> str | None:
    """The text landing right after `ok: ` / `FAIL: ` in one direct echo/printf line.

    The match consumed the opening quote and the `ok:`/`FAIL:` prefix; the format string runs to
    the matching close quote in the remainder. With a `%s`/`%d` slot the id position is the first
    argument that fills it; otherwise the format string itself carries it (`echo "ok: $1"`).
    """
    rest = line[match.end() :]
    quote = match.group("q")
    close = rest.find(quote)
    fmt_text = rest[:close] if close != -1 else rest
    tail = rest[close + 1 :] if close != -1 else ""
    if "%s" in fmt_text or "%d" in fmt_text:
        arg = re.match(r"""\s*(?:(['"])(.*?)\1|(\S+))""", tail)
        if not arg:
            return None
        return arg.group(2) if arg.group(1) else arg.group(3)
    return fmt_text


def audit_file(path: Path, registry: dict | None = None) -> dict:
    registry = registry or harness_kinds.load_registry()
    kind_info = harness_kinds.classify_path(path, REPO_ROOT, registry=registry)
    text = path.read_text(encoding="utf-8", errors="replace")
    lines = text.splitlines()
    in_heredoc = _heredoc_states(lines)
    bodies = _function_bodies(lines, in_heredoc)
    channel = _channels(bodies, lines)

    verdict_body_lines = set()
    for name, chan in channel.items():
        if chan != "wrapper":
            verdict_body_lines.update(range(bodies[name][0], bodies[name][1] + 1))

    # --- variable environment (literal assignments and for-lists only) ---
    var_values: dict[str, set[str]] = {}
    var_unresolved: set[str] = set()
    for idx, line in enumerate(lines):
        if in_heredoc[idx]:
            continue
        m = ASSIGN_RE.match(line)
        if m:
            name = m.group(1)
            value = m.group(2) if m.group(2) is not None else (
                m.group(3) if m.group(3) is not None else (m.group(4) or "")
            )
            if "$(" in value or re.match(r"^\$", value.strip()):
                var_unresolved.add(name)
                var_values.setdefault(name, set())
            else:
                var_values.setdefault(name, set()).add(value)
                var_unresolved.discard(name)
        f = FOR_RE.match(line)
        if f:
            name = f.group(1)
            items = f.group(2).split()
            if any(it.startswith("$") or "$(" in it for it in items):
                var_unresolved.add(name)
            else:
                var_values.setdefault(name, set()).update(items)

    readable_helpers = {n for n, c in channel.items() if c == "readable"}
    unreadable_helpers = {n for n, c in channel.items() if c == "unreadable"}

    emitted_ids: dict[str, list[int]] = {}
    idless_sites: list[int] = []
    unresolved_sites: list[int] = []
    unreadable_sites: list[int] = []
    all_sites: list[tuple[int, str | None, bool]] = []  # (line, token or None, unresolved)

    def note_site(token: str | None, unresolved: bool, line_no: int) -> None:
        all_sites.append((line_no, token, unresolved))
        if token:
            emitted_ids.setdefault(token, []).append(line_no)
        elif unresolved:
            unresolved_sites.append(line_no)
        else:
            idless_sites.append(line_no)

    def expand_id(text: str) -> tuple[str | None, bool]:
        """(id token or None, unresolved) for the text landing at the id position.

        The leading token decides, exactly as ID_LINE_RE reads the harvested line: a literal
        leading word is the id even when the rest of the string interpolates variables
        (`ok "a row exited $rc: $out"` harvests `a`, matching nothing — and that is the finding).
        Only a leading `$VAR` / `$(` needs the variable environment, and only when it cannot be
        resolved to a single literal is the site unresolved.
        """
        t = text.strip()
        if t.startswith("$"):
            m = re.match(r"\$\{?([A-Za-z_][A-Za-z0-9_]*)\}?", t)
            if not m:
                return None, True  # `$(` command substitution or a malformed reference
            name = m.group(1)
            if name in {"@", "*", "#"} or name.isdigit():
                return None, True
            values = var_values.get(name)
            if name in var_unresolved or not values or len(values) != 1:
                return None, True
            return expand_id(next(iter(values)))
        leading = ID_TOKEN_RE.match(t)
        if leading:
            if t[leading.end() :].startswith("$"):
                # The token is truncated by a variable reference: the harvested id depends on the
                # variable's value (`ok "RUP-SHORTCUT.$n"` can emit any of them), so the static
                # pass cannot claim the token — or the absence of one.
                return None, True
            return leading.group(0), False
        return None, False

    for idx, line in enumerate(lines):
        if in_heredoc[idx]:
            continue
        rm = READABLE_ECHO_RE.search(line)
        um = UNREADABLE_ECHO_RE.search(line)
        if rm and (not um or rm.start() <= um.start()):
            id_text = _id_position_of_echo(line, rm)
            if id_text is None:
                continue
            if idx in verdict_body_lines and _is_pure_param(id_text):
                continue  # the helper's own template: the id arrives at its call site
            token, unresolved = expand_id(id_text)
            note_site(token, unresolved, idx + 1)
        elif um:
            if idx in verdict_body_lines:
                continue
            unreadable_sites.append(idx + 1)

    for helper in sorted(readable_helpers | unreadable_helpers):
        if helper not in CALL_POSITION_RE_CACHE:
            CALL_POSITION_RE_CACHE[helper] = _call_pattern(helper, r"\s+(.*)$")
        pattern = CALL_POSITION_RE_CACHE[helper]
        for idx, line in enumerate(lines):
            if in_heredoc[idx] or idx in verdict_body_lines:
                continue
            m = pattern.search(line)
            if not m:
                continue
            arg_text = m.group(1)
            first_arg = re.match(r"""(['"])(.*?)\1|(\S+)""", arg_text.strip())
            if not first_arg:
                continue
            raw = first_arg.group(2) if first_arg.group(1) else first_arg.group(3)
            if raw.startswith((";;", ";", "|", "&", ">", "<", ")", "fi", "done", "esac")):
                continue  # an argument-less dispatch or a control terminator, not an emission
            if helper in unreadable_helpers:
                unreadable_sites.append(idx + 1)
                continue
            token, unresolved = expand_id(raw)
            note_site(token, unresolved, idx + 1)

    # --- declarations: comment lines only, heredoc-aware ---
    declarations: dict[str, int] = {}
    decl_style: dict[str, str] = {}  # standalone (one id per comment line) vs inline (a header block)
    for idx, line in enumerate(lines):
        if in_heredoc[idx] or not line.lstrip().startswith("#"):
            continue
        found = list(VERIFY_RE.finditer(line))
        for m in found:
            declarations.setdefault(m.group(1), idx + 1)
            decl_style[m.group(1)] = "inline" if len(found) > 1 else "standalone"

    # --- code occurrences (evidence for unresolved-variable) ---
    code_lines = [
        (idx + 1, line)
        for idx, line in enumerate(lines)
        if not in_heredoc[idx] and not line.lstrip().startswith("#")
    ]

    def code_occurrences(vid: str) -> list[int]:
        pat = re.compile(rf"(?<![A-Za-z0-9._:/-]){re.escape(vid)}(?![A-Za-z0-9._:/-])")
        return [lineno for lineno, line in code_lines if pat.search(line)]

    # --- attribute verdict sites to their nearest preceding declaration block ---
    # Stacked declarations (a header block, or consecutive ids witnessing one fixture) share the
    # sites below them: each site belongs to every declaration in the block of its nearest
    # preceding declaration line.
    attributed: dict[str, list[tuple[int, str | None, bool]]] = {vid: [] for vid in declarations}
    decl_lines_sorted = sorted(declarations.values())
    line_to_vids: dict[int, list[str]] = {}
    for vid, dline in declarations.items():
        line_to_vids.setdefault(dline, []).append(vid)
    blocks: list[list[int]] = []
    for d in decl_lines_sorted:
        if blocks and d - blocks[-1][-1] <= 3:
            blocks[-1].append(d)
        else:
            blocks.append([d])
    line_to_block = {d: b for b in blocks for d in b}
    for line_no, token, unresolved in all_sites:
        preceding = [d for d in decl_lines_sorted if d <= line_no]
        if not preceding:
            continue
        nearest = max(preceding)
        if line_no - nearest > ATTRIBUTION_WINDOW:
            continue
        for d in line_to_block[nearest]:
            for vid in line_to_vids[d]:
                attributed[vid].append((line_no, token, unresolved))

    # --- classify ---
    has_readable_channel = bool(readable_helpers) or bool(emitted_ids) or bool(idless_sites)
    has_unreadable_channel = bool(unreadable_sites) or bool(unreadable_helpers)
    rows = []
    for vid in sorted(declarations, key=lambda v: (declarations[v], v)):
        decl_line = declarations[vid]
        hits = sorted(
            line_no
            for eid, line_nos in emitted_ids.items()
            if _harness_id_matches(eid, vid)
            for line_no in line_nos
        )
        if hits:
            rows.append({
                "id": vid, "class": "emitted", "declared_line": decl_line,
                "evidence": f"verdict line(s) {hits[:3]}",
            })
            continue
        if not has_readable_channel:
            if has_unreadable_channel:
                rows.append({
                    "id": vid, "class": "format-unreadable", "declared_line": decl_line,
                    "evidence": "the file's verdict format is not readable by ID_LINE_RE "
                    f"(unreadable site(s): {sorted(unreadable_sites)[:3]})",
                })
            else:
                rows.append({
                    "id": vid, "class": "exit-code-witness", "declared_line": decl_line,
                    "evidence": "the file emits no verdict lines; its proof is its exit code",
                })
            continue
        # A readable channel exists.
        own = attributed.get(vid, [])
        occurrences = code_occurrences(vid)
        if occurrences:
            rows.append({
                "id": vid, "class": "unresolved-variable", "declared_line": decl_line,
                "evidence": f"the id occurs in code at line(s) {occurrences[:3]} but no readable "
                "verdict line carries it",
            })
        elif own and any(unresolved for _, _, unresolved in own):
            rows.append({
                "id": vid, "class": "unresolved-site", "declared_line": decl_line,
                "evidence": f"the verdict site(s) under this declaration ({[s for s, _, _ in own][:3]}) "
                "could not be resolved statically; the id may flow through them",
            })
        elif own:
            tokens = sorted({token for _, token, _ in own if token})
            rows.append({
                "id": vid, "class": "missing-id", "declared_line": decl_line,
                "evidence": f"the verdict site(s) under this declaration ({[s for s, _, _ in own][:3]}) "
                f"harvest {' '.join(repr(t) for t in tokens[:3]) or 'no id token'} — the line's first "
                "word is description text, not the id; the fixture can pass and still red the PR",
            })
        elif unresolved_sites:
            rows.append({
                "id": vid, "class": "unresolved-site", "declared_line": decl_line,
                "evidence": f"the file holds unresolved verdict site(s) {unresolved_sites[:3]}; "
                "the id may flow through them",
            })
        else:
            style_note = (
                "a header-block binding with no fixture in this file"
                if decl_style.get(vid) == "inline"
                else "no verdict site found under this declaration"
            )
            rows.append({
                "id": vid, "class": "missing-id", "declared_line": decl_line,
                "evidence": f"{style_note}; every readable verdict site in the file resolved and "
                "none carries the id",
            })

    harness_ui = bool(
        harness_kinds.UI_CONTEXT_RE.search(harness_kinds.header_text(text))
    )
    for row in rows:
        row["scenario_kind"] = harness_kinds.scenario_kind(
            row["id"], root=REPO_ROOT, registry=registry, harness_ui=harness_ui
        )
        row["refused_kind"] = (
            kind_info["kind"] in harness_kinds.REFUSED_KINDS
            and row["scenario_kind"] in harness_kinds.REFUSED_SCENARIO_KINDS
        )
    return {
        "file": str(path),
        "declared": len(declarations),
        "rows": rows,
        "harness_kind": kind_info["kind"],
        "harness_ui": harness_ui,
        "harness_kind_source": kind_info["source"],
        "harness_kind_reason": kind_info["reason"],
        "emitted_ids": sorted(emitted_ids),
        "channels": {n: channel[n] for n in sorted(channel)},
        "idless_sites": idless_sites,
        "unresolved_sites": unresolved_sites,
        "unreadable_sites": unreadable_sites,
    }


SCENARIO_ID_RE = re.compile(
    r"^(?:[A-Z][A-Z0-9_.:-]*\d[A-Z0-9_.:-]*|[a-z0-9]+(?:-[a-z0-9]+)+)$"
)


def _looks_like_scenario_id(value: str) -> bool:
    """Whether an emitted id is id-shaped (not a stray word or a source path)."""
    return bool(SCENARIO_ID_RE.match(value))


def _backlog_of(results: list[dict], registry: dict) -> dict:
    """The honest backlog: every id a source-seam/receipt-read harness carries, and whether the
    id is one of the UI/live/produced classes such a harness may not prove alone."""
    files: list[dict] = []
    counts = {k: 0 for k in harness_kinds.KINDS}
    for res in results:
        kind = res.get("harness_kind", "source-seam")
        counts[kind] = counts.get(kind, 0) + 1
        if kind not in harness_kinds.REFUSED_KINDS:
            continue
        declared_ids = {row["id"] for row in res["rows"]}
        ids: set[str] = set(declared_ids)
        ids.update(
            vid
            for vid in (res.get("emitted_ids") or [])
            if _looks_like_scenario_id(vid)
        )
        if not ids:
            continue
        rows = []
        for vid in sorted(ids):
            scen = harness_kinds.scenario_kind(
                vid, root=REPO_ROOT, registry=registry, harness_ui=bool(res.get("harness_ui"))
            )
            rows.append(
                {
                    "id": vid,
                    "scenario_kind": scen,
                    "refused": scen in harness_kinds.REFUSED_SCENARIO_KINDS,
                }
            )
        files.append({"file": res["file"], "harness_kind": kind, "ids": rows})
    refused_ids = sum(1 for f in files for r in f["ids"] if r["refused"])
    return {
        "harness_counts": counts,
        "files": files,
        "id_count": sum(len(f["ids"]) for f in files),
        "refused_id_count": refused_ids,
    }


def audit(paths: list[Path]) -> dict:
    files: list[Path] = []
    for path in paths:
        if path.is_dir():
            files.extend(sorted(p for p in path.glob("*.sh")))
        elif path.is_file():
            files.append(path)
        else:
            print(f"verify_id_audit: {path} does not exist", file=sys.stderr)
            return {"error": f"{path} does not exist"}
    registry = harness_kinds.load_registry()
    if registry.get("errors"):
        message = "harness-kinds registry is invalid: " + "; ".join(registry["errors"])
        print(f"verify_id_audit: {message}", file=sys.stderr)
        return {"error": message}
    results = [
        audit_file(p, registry) for p in sorted(set(files), key=lambda p: str(p))
    ]
    totals = {c: 0 for c in CLASSES}
    for res in results:
        for row in res["rows"]:
            totals[row["class"]] += 1
    return {
        "files": results,
        "totals": totals,
        "file_count": len(results),
        "declared_total": sum(r["declared"] for r in results),
        "backlog": _backlog_of(results, registry),
    }


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("paths", nargs="*", metavar="PATH",
                        help="harness files or directories (default: scripts/ci/tests)")
    parser.add_argument("--json", action="store_true")
    parser.add_argument("--fail-on", default="", metavar="CLASSES",
                        help="comma-separated classes that exit 1 (default: none — report-only)")
    parser.add_argument("--quiet", action="store_true", help="files with findings and totals only")
    parser.add_argument(
        "--backlog",
        action="store_true",
        help="print the honest backlog: ids carried by source-seam/receipt-read harnesses",
    )
    args = parser.parse_args()

    paths = [Path(p) for p in args.paths] if args.paths else [REPO_ROOT / "scripts" / "ci" / "tests"]
    try:
        record = audit(paths)
    except OSError as error:
        print(f"verify_id_audit: {error}", file=sys.stderr)
        return 2
    if "error" in record:
        return 2

    if args.json:
        print(json.dumps(record, indent=2))
    else:
        for res in record["files"]:
            bad = [r for r in res["rows"] if r["class"] != "emitted"]
            if args.quiet and not bad:
                continue
            counts: dict[str, int] = {}
            for row in res["rows"]:
                counts[row["class"]] = counts.get(row["class"], 0) + 1
            summary = ", ".join(f"{counts[c]} {c}" for c in CLASSES if counts.get(c))
            print(f"{res['file']}: {res['declared']} declared ({summary or 'none declared'})")
            for row in bad:
                print(f"  L{row['declared_line']}: {row['class']} {row['id']} — {row['evidence']}")
        t = record["totals"]
        print(
            f"totals: {record['file_count']} files, {record['declared_total']} declared ids — "
            + ", ".join(f"{t[c]} {c}" for c in CLASSES)
        )
        backlog = record["backlog"]
        print(
            "harness kinds: "
            + ", ".join(f"{k} {backlog['harness_counts'].get(k, 0)}" for k in harness_kinds.KINDS)
            + f"; backlog: {backlog['id_count']} id(s) on source-seam/receipt-read harnesses, "
            f"{backlog['refused_id_count']} refused for ui/live/produced"
        )
        if args.backlog:
            for entry in backlog["files"]:
                ids = ", ".join(
                    f"{row['id']}({row['scenario_kind']}{', refused' if row['refused'] else ''})"
                    for row in entry["ids"]
                )
                print(f"  {entry['harness_kind']:11} {entry['file']}: {ids}")

    fail_classes = {c.strip() for c in args.fail_on.split(",") if c.strip()}
    unknown = fail_classes - set(CLASSES)
    if unknown:
        print(f"verify_id_audit: unknown class(es) {sorted(unknown)}", file=sys.stderr)
        return 2
    if fail_classes and any(record["totals"][c] for c in fail_classes):
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
