#!/usr/bin/env python3
"""scenario_attest — does every DoD row have an executed result at the PR head? (#2472)

The Definition of Done's evidence was prose: `pr_contract.py` accepted any backticked span as a
"command", `pass`/`green` as a "result" and any commit on the PR as a SHA. Nothing ran. This
instrument closes that: each scenario's `@verify` id must resolve to an **executed** result at the
head SHA, and an id whose test is absent, skipped or failed is refused with
`unit_scenario_unverified`.

It is an attester, not a scenario engine (07-BDD-DELIVERY's non-goal stands): the tests are the
repo's own — nextest's JUnit for `path::test` targets, a bounded run of a declared
`scripts/ci/tests/*.sh` harness for a shell target, and pre-produced `unit-verification/v1`
records for the `lean` and `live` kinds that other jobs already emit.

    scenario_attest.py --issue-body PATH --pr-body PATH --head-sha SHA \
        --junit target/nextest/ci/junit-1.xml --junit … [--run-harness]
    scenario_attest.py --self-test

Exit 0 every scenario attested, 1 one or more unverified (each named), 2 unreadable input.
"""

from __future__ import annotations

import argparse
import json
import os
import re
import subprocess
import sys
import tempfile
import time
import xml.etree.ElementTree as ET
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
import harness_kinds  # noqa: E402 — what kind of evidence a harness carries
import issue_contract as contract  # noqa: E402
import ready_repair  # noqa: E402 — the id → `Verify:` binding, parsed once

SCHEMA = "unit-verification/v1"
REPO_ROOT = Path(__file__).resolve().parents[2]
# The jobs allowed to produce a `unit-verification/v1` record: the attestation itself, the Lean
# model job, the web suite, the acceptance harness and the release receipt.
PRODUCERS = frozenset({"scenario-attest", "lean-model", "web", "acceptance", "release"})
ID_LINE_RE = re.compile(r"^\s*(?:ok|FAIL):\s*(?P<id>[A-Za-z0-9._:/-]+)")


def junit_cases(paths: list[Path]) -> dict[str, list[dict]]:
    """Every `<testcase>` by name: whether it was skipped and whether it failed."""
    cases: dict[str, list[dict]] = {}
    for path in paths:
        root = ET.parse(path).getroot()
        for case in root.iter("testcase"):
            name = case.get("name") or ""
            cases.setdefault(name, []).append(
                {
                    "classname": case.get("classname") or "",
                    "skipped": case.find("skipped") is not None,
                    "failed": case.find("failure") is not None or case.find("error") is not None,
                }
            )
    return cases


def _matches(node: str, target: str) -> bool:
    """A `Verify:` target names a test by suffix (`binary::test`) or by its bare name."""
    return node == target or node.endswith(f"::{target}") or node.split("::")[-1] == target


def attest_test(name: str, cases: dict[str, list[dict]]) -> tuple[bool, str]:
    """(passed, detail) for one `path::test` target against the JUnit corpus."""
    found = [case for node, hits in cases.items() if _matches(node, name) for case in hits]
    if not found:
        return False, "absent from the JUnit results (the test did not run)"
    if any(case["failed"] for case in found):
        return False, "failed in this run"
    if any(case["skipped"] for case in found):
        return False, "skipped in this run (a skipped scenario proves nothing)"
    return True, "passed"


def _spec_matches(classname: str, spec_path: str) -> bool:
    """Whether a JUnit case's classname names the spec file a `path::target` command cites.

    Playwright emits the spec file in `classname` (relative to the config root or testDir); a
    tag inside a different spec must never prove the scenario (#2539). With no cited path the
    check is vacuous; with a path, an empty classname is not evidence of the spec.
    """
    if not spec_path:
        return True
    if not classname:
        return False
    got = classname.replace("\\", "/").strip().lstrip("./")
    want = spec_path.replace("\\", "/").strip().strip("`").lstrip("./")
    if not got or not want:
        return False
    return got == want or want.endswith("/" + got) or got.endswith("/" + want)


def _web_matches(case_name: str, target: str, classname: str = "", spec_path: str = "") -> bool:
    """Whether one Playwright JUnit case proves the `path::target` web scenario.

    Playwright titles carry the `@verify` tag (`@verify=GEMBA-TOUCH.1 ...`) and the JUnit
    classname names the spec file. The target is bound as a whole token in that spec, so a
    case from another spec or a `GEMBA-TOUCH.10` title cannot attest `GEMBA-TOUCH.1`.
    """
    if not case_name or not _spec_matches(classname, spec_path):
        return False
    if target.startswith("@verify"):
        marker = target
    else:
        marker = f"@verify={target}"
    if re.search(rf"(?<![A-Za-z0-9._:/-]){re.escape(marker)}(?![A-Za-z0-9._:/-])", case_name):
        return True
    return _matches(case_name, target)

def attest_web(
    command: str,
    head_sha: str,
    web_cases: dict[str, list[dict]],
    web_head_sha: str,
    cases: dict[str, list[dict]] | None = None,
) -> tuple[bool, bool, str]:
    """(passed, deferred, detail) for one `test:web` target (conveyor#2539, #2819).

    A `test:web` scenario is proven by the Playwright JUnit at the same head: the web job's
    artifact (`--web-junit`, conveyor#2539) or a Playwright JUnit carried in the regular corpus
    (the walk-game touch job, #2819). When no web JUnit for this head exists at all, the row is
    `deferred` with the missing run named — never a pass; `attest` refuses that deferral unless
    the issue declares an `acceptance-blocked-by` gate.
    """
    command = command.strip().strip("`")
    spec_path, sep, target = command.partition("::")
    if not sep:
        spec_path, target = "", command

    def matches(corpus: dict[str, list[dict]]) -> list[dict]:
        return [
            case
            for node, hits in corpus.items()
            for case in hits
            if _web_matches(node, target, case.get("classname", ""), spec_path)
        ]

    web_ready = bool(web_cases) and bool(web_head_sha) and web_head_sha == head_sha
    found = matches(web_cases) if web_ready else []
    if not found and cases:
        found = matches(cases)
    if not found:
        if not web_ready:
            reason = (
                f"the web run's JUnit at {web_head_sha} is not the head {head_sha}"
                if web_cases and web_head_sha and web_head_sha != head_sha
                else f"the missing web run at {head_sha or 'no head sha'}: the Playwright "
                "JUnit is absent (no web JUnit was supplied)"
            )
            return False, True, f"deferred to the web job — {reason}"
        where = f" for `{spec_path}`" if spec_path else ""
        return (
            False,
            False,
            f"absent from the web JUnit at {head_sha}{where} (the Playwright test did not run)",
        )
    if any(case["failed"] for case in found):
        return False, False, "failed in the web run at this head"
    if any(case["skipped"] for case in found):
        return False, False, "skipped in the web run at this head (a skipped scenario proves nothing)"
    return True, False, f"passed in the web run's JUnit at {head_sha}"

def _harness_id_matches(line_id: str, verify_id: str) -> bool:
    """A harness row names `verify_id` exactly, or as one of its lettered sub-cases.

    The DORGATE fixtures split a scenario across cases (`ok: DORGATE.1a`, `ok: DORGATE.1b`), so
    the bare id in the issue body binds to every lettered sub-case it printed. The suffix must be
    letters, so the one-digit `DORGATE.1` never absorbs the two-digit `DORGATE.10`.
    """
    if line_id == verify_id:
        return True
    if line_id.startswith(verify_id):
        suffix = line_id[len(verify_id):]
        return bool(suffix) and suffix.isalpha()
    return False


def _exec_env(extra: dict[str, str] | None = None) -> dict[str, str]:
    """A minimal environment for an executed acceptance (#2512).

    The job holds `contents: read` and no secret; this removes even the job token and the runner's
    ambient config from the child, so a declared command cannot reach an API on the job's identity.
    Rust toolchain home paths are kept (or defaulted to the parent HOME's `.rustup`/`.cargo` when
    present): harnesses such as ci_shard_contract.sh and ci_wiring.sh call `cargo metadata` in
    throwaway workspaces, and a temp HOME would hide the installed toolchain from rustup.
    `extra` carries the one input a declared harness may need from the attester itself: the paths
    of the web JUnit files already downloaded for this head (`CONVEYOR_WEB_JUNIT`).
    """
    home = tempfile.mkdtemp(prefix="attest-home-")
    env = {
        "PATH": os.environ.get("PATH", "/usr/bin:/bin"),
        "HOME": home,
        "TMPDIR": home,
        "LANG": "C.UTF-8",
        "LC_ALL": "C.UTF-8",
    }
    if extra:
        env.update(extra)
    parent_home = os.environ.get("HOME") or str(Path.home())
    for key, default in (
        ("RUSTUP_HOME", os.path.join(parent_home, ".rustup")),
        ("CARGO_HOME", os.path.join(parent_home, ".cargo")),
    ):
        value = os.environ.get(key) or (default if os.path.isdir(default) else "")
        if value:
            env[key] = value
    if os.environ.get("RUSTUP_TOOLCHAIN"):
        env["RUSTUP_TOOLCHAIN"] = os.environ["RUSTUP_TOOLCHAIN"]
    return env


# A Verify command is parsed into an argv list and never handed to a shell: every token must be
# a plain path/flag token with no quotes, substitutions, redirection, globbing or shell operators.
SAFE_TOKEN_RE = re.compile(r"^[A-Za-z0-9._/:@+=,%-]+$")
SAFE_COMMAND_RE = re.compile(r"^[A-Za-z0-9._/:@+=,%-]+(?: [A-Za-z0-9._/:@+=,%-]+)*$")
HARNESS_CMD_PATH_RE = re.compile(r"^scripts/ci/tests/(?P<file>[A-Za-z0-9_.-]+\.sh)$")
SCRIPT_TARGET_PATH_RE = re.compile(r"^(?:scripts|docs/design/scripts)/[A-Za-z0-9._/-]+$")


def _safe_tokens(command: str) -> tuple[list[str] | None, str]:
    """Split a Verify command into strict argv tokens, or refuse it fail-closed."""
    cmd = (command or "").strip().strip("`").strip()
    if not cmd:
        return None, "the Verify command is empty"
    if not SAFE_COMMAND_RE.fullmatch(cmd):
        return None, (
            "the Verify command contains shell metacharacters, quotes, unusual whitespace or "
            "tokens outside the safe allowlist"
        )
    tokens = cmd.split(" ")
    if any(not SAFE_TOKEN_RE.fullmatch(token) for token in tokens):
        return None, "the Verify command contains a token outside the safe allowlist"
    return tokens, ""


def _parse_harness(
    command: str, root: Path | None = None
) -> tuple[list[str] | None, Path | None, str, str]:
    """(argv, harness path, harness name, error) for a strict `bash scripts/ci/tests/x.sh [f]`."""
    tokens, error = _safe_tokens(command)
    if tokens is None:
        return None, None, "", error
    if len(tokens) not in (2, 3) or tokens[0] != "bash":
        return None, None, "", (
            "malformed harness command: expected `bash scripts/ci/tests/<file>.sh [filter]`"
        )
    match = HARNESS_CMD_PATH_RE.fullmatch(tokens[1])
    if not match:
        return None, None, "", (
            "malformed harness path: expected `scripts/ci/tests/<file>.sh`"
        )
    name = match.group("file")
    if len(tokens) == 3 and not SAFE_TOKEN_RE.fullmatch(tokens[2]):
        return None, None, name, f"the harness filter `{tokens[2]}` is not a safe token"
    base = ((root or REPO_ROOT) / "scripts" / "ci" / "tests").resolve()
    path = (base / name).resolve()
    if path.parent != base:
        return None, None, name, "the harness path escapes scripts/ci/tests"
    return tokens, path, name, ""


def _parse_script(
    command: str, root: Path | None = None
) -> tuple[list[str] | None, Path | None, str, str]:
    """(argv, script path, relative path, error) for a strict repository script command."""
    tokens, error = _safe_tokens(command)
    if tokens is None:
        return None, None, "", error
    head = tokens[0]
    if head in ("python", "python3"):
        index = 2 if len(tokens) > 1 and tokens[1] == "-I" else 1
    elif head in ("node", "bash"):
        index = 1
    elif head.startswith("./") or head.startswith("scripts/"):
        index = 0
    else:
        return None, None, "", (
            "the script route names no repository script: expected `python3 -I scripts/...`, "
            "`node docs/design/scripts/...`, `bash scripts/...` or `./scripts/...`"
        )
    if index >= len(tokens):
        return None, None, "", "the script route names no repository script path"
    raw = tokens[index]
    rel = raw[2:] if raw.startswith("./") else raw
    if not SCRIPT_TARGET_PATH_RE.fullmatch(rel):
        return None, None, "", f"the script path `{raw}` is not a repository script path"
    if any(part in ("", ".", "..") for part in rel.split("/")):
        return None, None, "", f"the script path `{raw}` is not a clean repository path"
    if head in ("python", "python3"):
        if not (rel.startswith("scripts/") or rel.startswith("docs/design/scripts/")):
            return None, None, "", f"the script path `{raw}` is not a repository script path"
    elif head == "node":
        if not rel.startswith("docs/design/scripts/"):
            return None, None, "", f"the script path `{raw}` is not a documentation script path"
    else:
        if not rel.startswith("scripts/"):
            return None, None, "", f"the script path `{raw}` is not under scripts/"
    root_dir = (root or REPO_ROOT).resolve()
    path = (root_dir / rel).resolve()
    try:
        path.relative_to(root_dir)
    except ValueError:
        return None, None, "", f"the script path `{raw}` escapes the repository root"
    return tokens, path, rel, ""


def run_command(
    argv: list[str], timeout: int, extra_env: dict[str, str] | None = None
) -> tuple[int, str, str]:
    """Run one validated argv bounded from the repository root; never through a shell.

    (exit code, stdout, the last stderr line). The timeout is a failure, never a pass: an
    acceptance that did not finish proves nothing.
    """
    if not isinstance(argv, (list, tuple)) or not argv or any(
        not isinstance(token, str) or not SAFE_TOKEN_RE.fullmatch(token) for token in argv
    ):
        return 127, "", "refused: the command is not a safe argv list"
    try:
        proc = subprocess.run(
            list(argv),
            cwd=REPO_ROOT,
            capture_output=True,
            text=True,
            timeout=timeout,
            check=False,
            env=_exec_env(extra_env),
        )
    except subprocess.TimeoutExpired:
        return 124, "", f"timed out after {timeout}s"
    except (OSError, subprocess.SubprocessError) as error:
        return 127, "", f"could not run: {error}"
    stderr = [line for line in (proc.stderr or "").splitlines() if line.strip()]
    return proc.returncode, proc.stdout or "", stderr[-1] if stderr else ""


def run_harness(
    command: str,
    ids: list[str],
    timeout: int,
    root: Path | None = None,
    extra_env: dict[str, str] | None = None,
) -> dict[str, tuple[bool, str]]:
    """Run one declared `scripts/ci/tests/*.sh` harness and read its `ok: <id>` lines.

    Bounded on purpose: CI already runs these scripts; this is the same execution, with the ids
    it printed harvested instead of re-typed into the PR body. A scenario printed as lettered
    sub-cases passes only when every sub-case it printed passed **and the script exited 0**: a
    harness that prints `ok:` and then fails (`fail=1; exit 1`) has not proved its scenarios.
    A malformed command is refused without execution.
    """
    out: dict[str, tuple[bool, str]] = {}
    argv, _path, _name, parse_error = _parse_harness(command, root)
    if argv is None:
        for verify_id in ids:
            out[verify_id] = (False, f"refused malformed harness command: {parse_error}")
        return out
    code, stdout, note = run_command(argv, timeout, extra_env)
    rows: list[tuple[str, bool, str]] = []
    for line in stdout.splitlines():
        match = ID_LINE_RE.match(line)
        if match:
            rows.append((match.group("id"), line.lstrip().startswith("ok:"), line.strip()))
    for verify_id in ids:
        hits = [(good, text) for line_id, good, text in rows if _harness_id_matches(line_id, verify_id)]
        if hits:
            failing = next((text for good, text in hits if not good), None)
            if failing:
                out[verify_id] = (False, failing)
            elif code != 0:
                out[verify_id] = (
                    False,
                    f"the harness exited {code} after naming it" + (f": {note}" if note else ""),
                )
            else:
                out[verify_id] = (True, hits[0][1])
        else:
            out[verify_id] = (
                False,
                f"the harness exited {code} without naming it" + (f": {note}" if note else ""),
            )
    return out


def run_script(
    command: str, timeout: int, root: Path | None = None, extra_env: dict[str, str] | None = None
) -> tuple[bool, str]:
    """Execute one repository script; the exit code is the proof."""
    argv, _path, _rel, parse_error = _parse_script(command, root)
    if argv is None:
        return False, f"refused malformed Verify command: {parse_error}"
    code, _stdout, note = run_command(argv, timeout, extra_env)
    if code == 0:
        return True, "passed (exit 0)"
    return False, f"the script exited {code}" + (f": {note}" if note else "")


def _harness_path(command: str, root: Path | None = None) -> tuple[Path | None, str]:
    """The harness file a strict `bash scripts/ci/tests/x.sh [filter]` command names."""
    _argv, path, name, _error = _parse_harness(command, root)
    return path, name


def _harness_kind(command: str, root: Path | None = None) -> tuple[dict, str]:
    """(classification, harness text) for the harness the command names."""
    path, name = _harness_path(command, root)
    if path is None or not path.is_file():
        return (
            {
                "harness": name,
                "name": name,
                "kind": "source-seam",
                "source": "derived",
                "reason": "harness file is absent; no executed evidence can be derived",
                "signals": {},
            },
            "",
        )
    try:
        text = path.read_text(encoding="utf-8", errors="replace")
    except OSError:
        text = ""
    return harness_kinds.classify_path(path, root or REPO_ROOT), text


WEB_SPEC_CASE_RE = re.compile(r"\.spec\.(?:ts|tsx|js|jsx)(?:::?\b|$)")


def _script_kind(command: str, root: Path | None = None) -> tuple[dict, str]:
    """(classification, script text) for the repository script a `script` route names.

    The `script` route's proof is the target's exit code, so a UI/live/produced scenario is
    refused unless the target is a real executed test runner/module — a helper script that greps
    source, reads receipts or drives fixtures cannot attest a UI/live scenario by exiting 0.
    """
    argv, path, rel, parse_error = _parse_script(command, root)
    if argv is None or path is None:
        return (
            {
                "harness": rel,
                "name": Path(rel).name if rel else "",
                "kind": "source-seam",
                "source": "derived",
                "reason": parse_error or "the script route names no repository script path",
                "signals": {},
            },
            "",
        )
    if not path.is_file():
        return (
            {
                "harness": rel,
                "name": Path(rel).name,
                "kind": "source-seam",
                "source": "derived",
                "reason": "script file is absent; no executed evidence can be derived",
                "signals": {},
            },
            "",
        )
    try:
        text = path.read_text(encoding="utf-8", errors="replace")
    except OSError:
        text = ""
    return harness_kinds.classify_path(path, root or REPO_ROOT), text


def _web_shaped_case(node: str, case: dict) -> bool:
    """Whether a JUnit case belongs to a Playwright/web spec, never a Rust nextest target."""
    classname = str(case.get("classname") or "").replace("\\", "/")
    if re.search(r"(?:^|/)e2e/|\.spec\.(?:ts|tsx|js|jsx)$", classname):
        return True
    return bool(WEB_SPEC_CASE_RE.search(node))


def _web_tag_proof(
    verify_id: str,
    head_sha: str,
    web_cases: dict[str, list[dict]],
    web_head_sha: str,
    cases: dict[str, list[dict]],
) -> tuple[bool, str]:
    """(passed, detail) for a refused UI row: only an executed web JUnit case at the head counts.

    The web corpus must be at the head, or a Playwright JUnit carried in the regular corpus must
    be web-spec shaped. A Rust nextest case tagged with the id is never a UI result (#3408).
    """
    notes: list[str] = []
    web_ready = bool(web_cases) and bool(web_head_sha) and web_head_sha == head_sha
    if web_ready:
        passed, detail = _junit_tag_proof(verify_id, web_cases, "web JUnit")
        if passed:
            return True, detail
        notes.append(detail)
    else:
        if web_cases and web_head_sha and web_head_sha != head_sha:
            notes.append(
                f"the web run's JUnit at {web_head_sha} is not the head {head_sha}"
            )
        else:
            notes.append(
                f"the missing web run at {head_sha or 'no head sha'}: no web JUnit at the head"
            )
    if cases:
        web_only: dict[str, list[dict]] = {}
        for node, hits in cases.items():
            kept = [case for case in hits if _web_shaped_case(node, case)]
            if kept:
                web_only[node] = kept
        if web_only:
            passed, detail = _junit_tag_proof(verify_id, web_only, "web JUnit")
            if passed:
                return True, detail
            notes.append(detail)
    return False, "; ".join(notes)


def _junit_tag_proof(verify_id: str, cases: dict[str, list[dict]], label: str) -> tuple[bool, str]:
    """Whether an executed JUnit case at the head carries the scenario's `@verify` tag."""
    marker = f"@verify={verify_id}"
    token = re.compile(
        rf"(?<![A-Za-z0-9._:/-]){re.escape(marker)}(?![A-Za-z0-9._:/-])"
    )
    found: list[dict] = []
    for node, hits in cases.items():
        for case in hits:
            if token.search(node) or token.search(str(case.get("classname") or "")):
                found.append(case)
    if not found:
        return False, f"no executed {label} case carries `{marker}`"
    if any(case["failed"] for case in found):
        return False, f"the {label} case carrying `{marker}` failed"
    if any(case["skipped"] for case in found):
        return False, f"the {label} case carrying `{marker}` was skipped"
    return True, f"proven by the executed {label} case carrying `{marker}` at the head"


def _cargo_package(command: str) -> str:
    """The `-p`/`--package` value a cargo test command names, or '' when it names none."""
    match = re.search(
        r"(?:^|\s)(?:-p|--package)(?:\s+|=)([A-Za-z0-9_.-]+)", command
    )
    return match.group(1) if match else ""


def _classname_package(classname: str) -> str:
    """The package part of a nextest JUnit classname (`<pkg>::<target>` or lib `<pkg>`)."""
    return classname.split("::", 1)[0].replace("-", "_")


def attest_cargo(command: str, cases: dict[str, list[dict]]) -> tuple[bool, str]:
    """Resolve `cargo [guard.py] test … --test <target> [filter]` against the JUnit corpus.

    The command names a test target; the shard already ran it, so the proof is the JUnit node —
    present, not skipped, not failed — never a second compile. Nextest writes the binary id as
    `<package>::<target>` in the JUnit classname (`conveyor-actions::integration` for the merged
    #1893 target) and the test path in the node (`<module>::<test>`); a `-p`/`--package` in the
    command scopes the match to that package so a same-named node in another crate's merged
    `integration` binary cannot attest it.
    """
    target = re.search(r"--test[\s=]+(?P<target>[A-Za-z0-9_.-]+)", command)
    if not target:
        return False, "the command names no `--test <target>`; cite `path::test` instead"
    name = target.group("target")
    package = _cargo_package(command)
    tail = command.split(name, 1)[1].split() if name in command else []
    filters = [token for token in tail if not token.startswith("-") and token not in {"--", "and"}]
    found: list[dict] = []
    for node, hits in cases.items():
        for case in hits:
            classname = str(case.get("classname", ""))
            if package and _classname_package(classname) != package.replace("-", "_"):
                continue
            where = f"{classname}::{node}"
            if name not in where:
                continue
            # Cargo's positional filter is a substring, not an exact node name.
            if filters and not any(token in node for token in filters):
                continue
            found.append(case)
    if not found:
        return False, f"no `{name}` node in the JUnit results (the test did not run)"
    if any(case["failed"] for case in found):
        return False, "failed in this run"
    if any(case["skipped"] for case in found):
        return False, "skipped in this run (a skipped scenario proves nothing)"
    return True, "passed"


def produced_results(
    paths: list[Path], head_sha: str
) -> tuple[dict[str, dict], list[str]]:
    """Pre-produced `unit-verification/v1` rows, by id, with the refusals named.

    A produced record proves something only when it was produced **at this head** by an
    allow-listed job: a hand-written row (no `head_sha`, another commit, or no `producer`) is not
    evidence (#2512). Details go in the row, so the refusal is readable at the merge gate.
    """
    rows: dict[str, dict] = {}
    notes: list[str] = []
    for path in paths:
        try:
            record = json.loads(path.read_text(encoding="utf-8"))
        except (OSError, json.JSONDecodeError):
            notes.append(f"{path.name}: unreadable")
            continue
        if not isinstance(record, dict) or record.get("schema") != SCHEMA:
            notes.append(f"{path.name}: not a `{SCHEMA}` record")
            continue
        produced_at = str(record.get("head_sha") or "")
        producer = str(record.get("producer") or "")
        for row in record.get("scenarios", []):
            if not isinstance(row, dict) or not row.get("id"):
                continue
            rows[str(row["id"])] = {
                **row,
                "_head_sha": produced_at,
                "_producer": producer,
                "_source": path.name,
            }
    return rows, notes


def _junit_refusal_for(verify_id: str, cases: dict[str, list[dict]]) -> str:
    """A failed/skipped JUnit case carrying the scenario's `@verify` tag, or '' when none."""
    marker = f"@verify={verify_id}"
    token = re.compile(
        rf"(?<![A-Za-z0-9._:/-]){re.escape(marker)}(?![A-Za-z0-9._:/-])"
    )
    found: list[dict] = []
    for node, hits in cases.items():
        for case in hits:
            if token.search(node) or token.search(str(case.get("classname") or "")):
                found.append(case)
    if any(case["failed"] for case in found):
        return "failed in the JUnit results"
    if any(case["skipped"] for case in found):
        return "skipped in the JUnit results"
    return ""


def _route_produces_records(
    route: str, command: str, verify_id: str, repo_root: Path | None
) -> bool:
    """Whether this route may be proved by a produced `unit-verification/v1` record.

    The `produced` route always may; a `harness`/`script` route only for a live/produced
    scenario, and only with a well-formed command. JUnit-backed test routes never may, so a
    produced row cannot overrule a skipped, failed or absent test outcome.
    """
    if route == "produced":
        return True
    if route not in ("harness", "script"):
        return False
    if route == "harness":
        argv, _path, _name, parse_error = _parse_harness(command, repo_root)
        _info, source_text = _harness_kind(command, repo_root)
    else:
        argv, _path, _rel, parse_error = _parse_script(command, repo_root)
        _info, source_text = _script_kind(command, repo_root)
    if argv is None or parse_error:
        return False
    scenario = harness_kinds.scenario_kind(
        verify_id,
        command,
        route,
        repo_root or REPO_ROOT,
        context_text=harness_kinds.header_text(source_text),
    )
    return scenario in ("live", "produced")


def declares_acceptance_blocked(issue_body: str) -> str | None:
    """The `acceptance-blocked-by` issue number the Dependencies table names, or None.

    A live outcome is proven after the merge, by the acceptance gate; only a unit that declares
    that gate may carry a `produced` scenario or a deferred `test:web` scenario as `deferred` at
    the PR (#2512, #2539).
    """
    blocker = contract.acceptance_blocker(issue_body)
    return str(blocker) if blocker is not None else None


def attest(
    issue_body: str,
    pr_body: str,
    head_sha: str,
    junit: list[Path],
    results: list[Path],
    run_exec: bool = False,
    timeout: int = 300,
    web_junit: list[Path] | None = None,
    web_head_sha: str = "",
    producer: str = "scenario-attest",
    repo_root: Path | None = None,
) -> dict:
    """The `unit-verification/v1` record: one row per scenario id the issue declares.

    The route comes from the one classifier (`issue_contract.verify_route`), so a scenario the DoR
    admitted is exactly a scenario this can prove. `test:rust` and `test:web` read JUnit;
    `harness` and `script` execute when `run_exec`; `produced` needs a record from this head
    produced by an allow-listed job, and is `deferred` (not passed) only when the issue declares
    `acceptance-blocked-by`. The record names its own `producer` (conveyor#2539).
    """
    ids = contract.scenario_verify_ids(issue_body)
    commands = contract.scenario_verify_commands(issue_body)
    cases = junit_cases(junit) if junit else {}
    web_cases = junit_cases(web_junit) if web_junit else {}
    produced, produced_notes = produced_results(results, head_sha)
    acceptance_blocker = declares_acceptance_blocked(issue_body)
    # A declared harness that proves a scenario from the web run's JUnit (a `suite-stays-green`
    # check) needs the artifact scenario-attest already downloaded for this head: the child env
    # is minimal, so name those files explicitly as CONVEYOR_WEB_JUNIT.
    web_env: dict[str, str] | None = None
    if web_junit:
        files = [str(path) for path in web_junit if Path(path).is_file()]
        if files:
            web_env = {"CONVEYOR_WEB_JUNIT": os.pathsep.join(files)}
    # A scenario with no row in the PR's own DoD table has nowhere to carry its evidence; the row
    # is the contract, the attestation is what fills it.
    pr_dod_ids = {row["scenario"] for row in contract._dod_detail(pr_body)} if pr_body else None
    rows: list[dict] = []
    for verify_id in ids:
        command = commands.get(verify_id, "")
        route, route_detail = contract.verify_route(command)
        row = {
            "id": verify_id, "command": command, "route": route, "kind": route,
            "passed": False, "deferred": False, "detail": "",
        }
        if pr_dod_ids is not None and verify_id not in pr_dod_ids:
            row["detail"] = "the PR body has no DoD row naming this id"
            rows.append(row)
            continue
        if verify_id in produced:
            source = produced[verify_id]
            row_kind = str(source.get("kind") or "produced")
            if source.get("_head_sha") != head_sha:
                row["kind"] = row_kind
                row["detail"] = (
                    f"produced at {source.get('_head_sha') or 'no commit'}, not at the head "
                    f"{head_sha} ({source.get('_source')})"
                )
                row["evidence"] = row["detail"]
                rows.append(row)
                continue
            if source.get("_producer") not in PRODUCERS:
                row["kind"] = row_kind
                row["detail"] = (
                    f"producer `{source.get('_producer') or 'none'}` is not allow-listed "
                    f"(one of {', '.join(sorted(PRODUCERS))})"
                )
                row["evidence"] = row["detail"]
                rows.append(row)
                continue
            raw_passed = source.get("passed")
            raw_skipped = source.get("skipped", False)
            if not isinstance(raw_passed, bool):
                row["kind"] = row_kind
                row["detail"] = (
                    f"produced row passed is {raw_passed!r}, not a JSON boolean"
                )
                row["evidence"] = row["detail"]
                rows.append(row)
                continue
            if raw_skipped is not False and raw_skipped is not None:
                row["kind"] = row_kind
                row["detail"] = (
                    "produced row is skipped, not a passing result"
                    if raw_skipped is True
                    else f"produced row skipped is {raw_skipped!r}, not boolean false"
                )
                row["evidence"] = row["detail"]
                rows.append(row)
                continue
            if _route_produces_records(route, command, verify_id, repo_root):
                row["kind"] = row_kind
                if not raw_passed:
                    row["detail"] = str(source.get("detail") or "produced row did not pass")
                    row["evidence"] = row["detail"]
                    rows.append(row)
                    continue
                conflict = _junit_refusal_for(verify_id, cases)
                if conflict:
                    row["detail"] = (
                        f"produced row conflicts with the JUnit results for `{verify_id}`: "
                        f"{conflict}"
                    )
                    row["evidence"] = row["detail"]
                    rows.append(row)
                    continue
                row["passed"] = True
                row["detail"] = str(
                    source.get("detail") or "a produced unit-verification row"
                )
                row["evidence"] = row["detail"]
                rows.append(row)
                continue
            # A valid produced row never overrules a JUnit/cargo test outcome or a non-live
            # route: fall through to that route's own proof.
        if route == "produced":
            row["kind"] = "produced"
            if acceptance_blocker:
                row["deferred"] = True
                row["detail"] = (
                    f"deferred to the acceptance gate (acceptance-blocked-by #{acceptance_blocker})"
                )
            else:
                detail = "; ".join(produced_notes) if produced_notes else "no record was supplied"
                row["detail"] = f"no produced record at the head ({detail})"
        elif route == "test:rust":
            if command.split(" ")[0].count("::"):
                name = command.split("::", 1)[1]
                passed, detail = attest_test(name, cases)
            else:
                passed, detail = attest_cargo(command, cases)
            row.update(passed=passed, detail=detail)
        elif route == "test:web":
            row["kind"] = "test:web"
            passed, deferred, detail = attest_web(
                command, head_sha, web_cases, web_head_sha or head_sha, cases
            )
            if deferred and not acceptance_blocker:
                # A deferral is only meaningful when a named gate will close it (#2539); with no
                # gate the row is an ordinary refusal, never a silent wait.
                deferred = False
                detail = (
                    f"{detail}; the issue declares no `acceptance-blocked-by` gate to close the "
                    "deferral"
                )
            row.update(passed=passed, deferred=deferred, detail=detail)
        elif route in ("harness", "script"):
            if route == "harness":
                parsed_argv, _harness_file, _harness_name, parse_error = _parse_harness(
                    command, repo_root
                )
                info, source_text = _harness_kind(command, repo_root)
            else:
                parsed_argv, _script_file, _script_rel, parse_error = _parse_script(
                    command, repo_root
                )
                info, source_text = _script_kind(command, repo_root)
            if parsed_argv is None or parse_error:
                row["detail"] = (
                    "malformed Verify command refused without execution: "
                    f"{parse_error or 'unsafe command shape'}"
                )
                row["evidence"] = row["detail"]
                rows.append(row)
                continue
            kind = info["kind"]
            scenario = harness_kinds.scenario_kind(
                verify_id,
                command,
                route,
                repo_root or REPO_ROOT,
                context_text=harness_kinds.header_text(source_text),
            )
            row["harness_kind"] = kind
            row["scenario_kind"] = scenario
            refusal = None
            if info.get("source") == "error":
                refusal = f"the harness-kinds registry is invalid: {info['reason']}"
            elif route == "script":
                if scenario in harness_kinds.REFUSED_SCENARIO_KINDS and kind != "executed":
                    label = info.get("name") or "the named script"
                    refusal = (
                        f"the script `{label}` is `{kind}`, not an executed test runner, and "
                        f"cannot alone prove the `{scenario}` scenario `{verify_id}`; an executed "
                        "run or an attested record at the head is required"
                    )
            else:
                refusal = harness_kinds.refusal_reason(kind, verify_id, scenario)
            if refusal:
                # A UI scenario may still be proven by an executed web JUnit case at this head; a
                # live or produced one by an allow-listed produced record (handled above).
                executed_detail = "no executed run or attested record was supplied"
                if scenario == "ui":
                    passed, detail = _web_tag_proof(
                        verify_id, head_sha, web_cases, web_head_sha, cases
                    )
                    if passed:
                        row.update(passed=True, detail=detail)
                        rows.append(row)
                        continue
                    executed_detail = detail
                row["detail"] = f"{refusal}; {executed_detail}"
                rows.append(row)
                continue
            if route == "harness":
                if run_exec:
                    verdict = run_harness(command, [verify_id], timeout, repo_root, extra_env=web_env).get(verify_id)
                    row.update(
                        passed=bool(verdict and verdict[0]),
                        detail=verdict[1] if verdict else "the harness named nothing",
                    )
                else:
                    row["detail"] = (
                        f"run with --run-exec to execute the `{route}` route (harness kind: {kind})"
                    )
            elif run_exec:
                passed, detail = run_script(command, timeout, repo_root, extra_env=web_env)
                row.update(passed=passed, detail=detail)
            else:
                row["detail"] = (
                    f"run with --run-exec to execute the `{route}` route (script kind: {kind})"
                )
        else:
            row["detail"] = route_detail
        row["evidence"] = row["detail"] or ("passed" if row["passed"] else "not proven")
        rows.append(row)
    passed = sum(1 for row in rows if row["passed"])
    deferred = sum(1 for row in rows if row["deferred"])
    return {
        "schema": SCHEMA,
        "producer": producer,
        "head_sha": head_sha,
        "scenarios": rows,
        "passed": passed,
        "deferred": deferred,
        "total": len(rows),
        "pr_body_has_dod": bool(contract.section_lines(pr_body, "Definition of done")),
    }


def log_line(text: object) -> str:
    """One printable line: data in it cannot start a workflow command or hide in the log.

    GitHub reads `::command::` at the start of a line and the older `##[command]` anywhere in it.
    """
    line = "".join(char if char.isprintable() else " " for char in str(text))
    return " ".join(line.split()).replace("##[", "## [")


def _claims(body: str) -> dict[str, list]:
    """{verify id: what its scenarios say}, so two texts under one id can be told apart."""
    claims: dict[str, list] = {}
    for scenario in contract._scenario_detail(body):
        said = [scenario["name"], *(scenario[step] for step in ("given", "when", "then"))]
        claims.setdefault(scenario["key"], []).append(" ".join(json.dumps(said).split()))
    return claims


def attest_issues(issue_bodies: list[str], *args, anchors: tuple[int, ...] = (), **kwargs) -> dict:
    """One record over every issue the PR closes (#4598), not only the first.

    The PR's DoD table has one row per id. So an id that two issues bind to different commands, or
    to different scenarios, proves neither: nobody could tell which of the two ran. The same
    scenario with the same command is one row, and its least favourable verdict stands.

    Each issue is also counted by itself. One without scenarios is a gap when another is proven,
    except the positions in `anchors`: a work-package anchor carries its scenarios in its tasks.
    """
    records = [attest(body, *args, **kwargs) for body in issue_bodies]
    counts = [
        {
            "issue": index + 1,
            "passed": record["passed"],
            "deferred": record["deferred"],
            "total": record["total"],
            "missing": len(records) > 1 and not record["total"] and index not in anchors,
        }
        for index, record in enumerate(records)
    ]
    merged: dict[str, dict] = {}
    claimed: dict[str, list] = {}
    for body, record in zip(issue_bodies, records):
        claims = _claims(body)
        for row in record["scenarios"]:
            claim = claims.get(row["id"], [])
            known = merged.get(row["id"])
            if known is None:
                merged[row["id"]], claimed[row["id"]] = row, claim
                continue
            differ = "commands" if known["command"] != row["command"] else ""
            differ = differ or ("scenarios" if claimed[row["id"]] != claim else "")
            if differ:
                detail = f"two of the closed issues bind this id to different {differ}"
                merged[row["id"]] = {
                    **known, "passed": False, "deferred": False, "detail": detail,
                    "evidence": detail,
                }
            elif (row["passed"], row["deferred"]) < (known["passed"], known["deferred"]):
                merged[row["id"]] = row
    rows = list(merged.values())
    return {
        **records[0],
        "scenarios": rows,
        "passed": sum(1 for row in rows if row["passed"]),
        "deferred": sum(1 for row in rows if row["deferred"]),
        "total": len(rows),
        "issues": counts,
    }


def gaps_of(record: dict) -> list[str]:
    """Every scenario the record refuses, in the merge gate's own words.

    A `deferred` scenario is not a pass and not a refusal: its proof is the acceptance gate the
    issue names, after the merge.
    """
    return [
        f"`unit_scenario_unverified`: {row['id']} — {row['detail']}"
        for row in record["scenarios"]
        if not row["passed"] and not row.get("deferred")
    ] + [
        f"`unit_scenario_unverified`: closed issue {issue['issue']} declares no scenario, so this PR "
        "proves nothing for it"
        for issue in record.get("issues", [])
        if issue["missing"]
    ]


def self_test() -> int:
    failures = total = 0

    def check(name: str, condition: bool, detail: str = "") -> None:
        nonlocal failures, total
        total += 1
        if condition:
            print(f"ok: {name}")
        else:
            failures += 1
            print(f"FAIL: {name}{': ' + detail if detail else ''}")

    issue = "\n".join(
        [
            "## Parts and acceptance criteria",
            "### P1 — one",
            "@verify=SA.1",
            "Scenario: passed",
            "  Given a passing test",
            "  When attested",
            "  Then it passes",
            "Verify: `crates/x/tests/a.rs::test_passes`",
            "@verify=SA.2",
            "Scenario: skipped",
            "  Given a skipped test",
            "  When attested",
            "  Then it is refused",
            "Verify: `crates/x/tests/a.rs::test_skipped`",
            "@verify=SA.3",
            "Scenario: absent",
            "  Given an absent test",
            "  When attested",
            "  Then it is refused",
            "Verify: `crates/x/tests/a.rs::test_absent`",
        ]
    )
    temp = Path(__import__("tempfile").mkdtemp(prefix="attest-")) / "junit.xml"
    temp.write_text(
        "<testsuites><testsuite name=\"x\">"
        "<testcase classname=\"x::a\" name=\"test_passes\"/>"
        "<testcase classname=\"x::a\" name=\"test_skipped\"><skipped/></testcase>"
        "<testcase classname=\"x::a\" name=\"test_failed\"><failure/></testcase>"
        "</testsuite></testsuites>",
        encoding="utf-8",
    )
    record = attest(issue, "", "abc1234", [temp], [])
    check("a passed node is attested", record["scenarios"][0]["passed"])
    check("a skipped node is refused", not record["scenarios"][1]["passed"], record["scenarios"][1]["detail"])
    check("an absent node is refused", not record["scenarios"][2]["passed"], record["scenarios"][2]["detail"])
    check("the record schema is stable", record["schema"] == SCHEMA)
    check("gaps name unit_scenario_unverified", all("unit_scenario_unverified" in gap for gap in gaps_of(record)))
    produced_issue = "\n".join(
        [
            "## Parts and acceptance criteria",
            "### P1 — live",
            "@verify=SA.4",
            "Scenario: a live outcome",
            "  Given a live receipt",
            "  When attested",
            "  Then a produced record at the head attests it",
            "Verify: `live: service_endpoint.test`",
        ]
    )
    produced = Path(__import__("tempfile").mkdtemp(prefix="attest-")) / "result.json"
    produced.write_text(
        json.dumps(
            {
                "schema": SCHEMA,
                "head_sha": "abc1234",
                "producer": "lean-model",
                "scenarios": [{"id": "SA.4", "kind": "live", "passed": True}],
            }
        ),
        encoding="utf-8",
    )
    record = attest(produced_issue, "", "abc1234", [], [produced])
    check(
        "a produced result at the head attests its live id",
        record["scenarios"][0]["passed"],
        repr(record["scenarios"][0]),
    )
    overlap_issue = "\n".join(
        [
            "## Parts and acceptance criteria",
            "### P1 — overlap",
            "@verify=OV.1",
            "Scenario: skipped",
            "  Given a skipped test",
            "  When attested",
            "  Then it is refused",
            "Verify: `crates/x/tests/a.rs::test_skipped`",
            "@verify=OV.2",
            "Scenario: failed",
            "  Given a failed test",
            "  When attested",
            "  Then it is refused",
            "Verify: `crates/x/tests/a.rs::test_failed`",
        ]
    )
    overlap = Path(__import__("tempfile").mkdtemp(prefix="attest-")) / "overlap.json"
    overlap.write_text(
        json.dumps(
            {
                "schema": SCHEMA,
                "head_sha": "abc1234",
                "producer": "lean-model",
                "scenarios": [
                    {"id": "OV.1", "kind": "lean", "passed": True},
                    {"id": "OV.2", "kind": "lean", "passed": True},
                ],
            }
        ),
        encoding="utf-8",
    )
    record = attest(overlap_issue, "", "abc1234", [temp], [overlap])
    check(
        "a produced row cannot overrule a skipped JUnit test",
        not record["scenarios"][0]["passed"] and "skipped" in record["scenarios"][0]["detail"],
        repr(record["scenarios"][0]),
    )
    check(
        "a produced row cannot overrule a failed JUnit test",
        not record["scenarios"][1]["passed"] and "failed" in record["scenarios"][1]["detail"],
        repr(record["scenarios"][1]),
    )
    not_bool = Path(__import__("tempfile").mkdtemp(prefix="attest-")) / "not-bool.json"
    not_bool.write_text(
        json.dumps(
            {
                "schema": SCHEMA,
                "head_sha": "abc1234",
                "producer": "acceptance",
                "scenarios": [
                    {"id": "SA.4", "kind": "live", "passed": "false"},
                    {"id": "SA.5", "kind": "live", "passed": "true"},
                ],
            }
        ),
        encoding="utf-8",
    )
    record = attest(produced_issue, "", "abc1234", [], [not_bool])
    check(
        "a produced row with string passed (false or true) is refused",
        not record["scenarios"][0]["passed"]
        and "not a JSON boolean" in record["scenarios"][0]["detail"],
        repr(record["scenarios"][0]),
    )
    # Injection fixtures: malformed Verify commands are refused fail-closed and never executed.
    inject_root = Path(tempfile.mkdtemp(prefix="attest-inject-"))
    (inject_root / "scripts/ci/tests").mkdir(parents=True)
    (inject_root / "scripts/ci").mkdir(parents=True, exist_ok=True)
    marker = inject_root / "executed-marker"
    harness_script = inject_root / "scripts/ci/tests/verify_key_bindings.sh"
    harness_script.write_text(
        "#!/usr/bin/env bash\n"
        f"printf 'executed\\n' > '{marker}'\n"
        "echo 'ok: SC.1'\n",
        encoding="utf-8",
    )
    script_file = inject_root / "scripts/ci/inject_probe.py"
    script_file.write_text(
        "#!/usr/bin/env python3\n"
        f"open({str(marker)!r}, 'w').write('executed')\n"
        "print('ok: SC.2')\n",
        encoding="utf-8",
    )
    inject_filter = "x;printf${IFS}$'ok:\\x20SC.1\\n';exit${IFS}0"
    inject_path = "scripts/ci/inject_probe.py;printf${IFS}$'ok:\\x20SC.2\\n';exit${IFS}0"
    inject_issue = "\n".join(
        [
            "## Parts and acceptance criteria",
            "### P1 — injection",
            "@verify=SC.1",
            "Scenario: filtered harness",
            "  Given a harness",
            "  When attested",
            "  Then the malformed filter is refused",
            f"Verify: `bash scripts/ci/tests/verify_key_bindings.sh {inject_filter}`",
            "@verify=SC.2",
            "Scenario: script path",
            "  Given a script",
            "  When attested",
            "  Then the malformed path is refused",
            f"Verify: `python3 {inject_path}`",
        ]
    )
    record = attest(
        inject_issue, "", "abc1234", [], [], run_exec=True, repo_root=inject_root
    )
    check(
        "a metacharacter harness filter is refused without execution",
        not record["scenarios"][0]["passed"]
        and "refused without execution" in record["scenarios"][0]["detail"],
        repr(record["scenarios"][0]),
    )
    check(
        "a metacharacter script path is refused without execution",
        not record["scenarios"][1]["passed"]
        and "refused without execution" in record["scenarios"][1]["detail"],
        repr(record["scenarios"][1]),
    )
    check(
        "the injection fixtures never executed a command",
        not marker.exists(),
        f"marker exists: {marker}",
    )
    stale = Path(__import__("tempfile").mkdtemp(prefix="attest-")) / "stale.json"
    stale.write_text(
        json.dumps(
            {
                "schema": SCHEMA,
                "head_sha": "deadbee",
                "producer": "lean-model",
                "scenarios": [{"id": "SA.3", "kind": "lean", "passed": True}],
            }
        ),
        encoding="utf-8",
    )
    record = attest(issue, "", "abc1234", [temp], [stale])
    check(
        "a produced result at another commit is refused",
        not record["scenarios"][2]["passed"] and "not at the head" in record["scenarios"][2]["detail"],
        repr(record["scenarios"][2]),
    )
    unowned = Path(__import__("tempfile").mkdtemp(prefix="attest-")) / "unowned.json"
    unowned.write_text(
        json.dumps(
            {
                "schema": SCHEMA,
                "head_sha": "abc1234",
                "scenarios": [{"id": "SA.3", "kind": "lean", "passed": True}],
            }
        ),
        encoding="utf-8",
    )
    record = attest(issue, "", "abc1234", [temp], [unowned])
    check(
        "a produced result with no producer is refused",
        not record["scenarios"][2]["passed"] and "not allow-listed" in record["scenarios"][2]["detail"],
        repr(record["scenarios"][2]),
    )
    check("a repository script routes as script", contract.verify_route("python3 -I scripts/ci/x.py")[0] == "script")
    check("inline code is refused with its repair", contract.verify_route("python3 -c 'print(1)'")[0] == "refused")
    check("a lettered sub-case binds to its bare id", _harness_id_matches("DORGATE.1a", "DORGATE.1"))
    check(
        "the one-digit id does not absorb the two-digit id",
        not _harness_id_matches("DORGATE.10", "DORGATE.1"),
    )
    # #2539: a test:web deferral needs a declared gate, and a tag in another spec cannot prove it.
    web_issue = "\n".join(
        [
            "## Parts and acceptance criteria",
            "### P1 — one",
            "@verify=SW.1",
            "Scenario: a web outcome",
            "  Given a screen",
            "  When the web run attests",
            "  Then it is proven",
            "Verify: `apps/web/e2e/a.spec.ts::@verify=SW.1`",
        ]
    )
    web_issue_gated = web_issue + (
        "\n## Dependencies\n| Relation | Issue | Why | State |\n|---|---|---|---|\n"
        "| acceptance-blocked-by | #77 | the closing gate | open |\n"
    )
    web_dir = Path(__import__("tempfile").mkdtemp(prefix="attest-web-"))
    good_web = web_dir / "good.xml"
    good_web.write_text(
        "<testsuites><testsuite name=\"a.spec.ts\">"
        "<testcase classname=\"e2e/a.spec.ts\" name=\"@verify=SW.1 the screen proves itself\"/>"
        "</testsuite></testsuites>",
        encoding="utf-8",
    )
    other_web = web_dir / "other.xml"
    other_web.write_text(
        "<testsuites><testsuite name=\"b.spec.ts\">"
        "<testcase classname=\"b.spec.ts\" name=\"@verify=SW.1 the screen proves itself\"/>"
        "</testsuite></testsuites>",
        encoding="utf-8",
    )
    web_ok = attest(web_issue, "", "abc1234", [], [], web_junit=[good_web], web_head_sha="abc1234")
    check("a web JUnit in the cited spec proves test:web", web_ok["scenarios"][0]["passed"], repr(web_ok["scenarios"][0]))
    web_spec = attest(web_issue, "", "abc1234", [], [], web_junit=[other_web], web_head_sha="abc1234")
    check(
        "a tag in another web spec does not prove the scenario",
        not web_spec["scenarios"][0]["passed"] and "absent" in web_spec["scenarios"][0]["detail"],
        repr(web_spec["scenarios"][0]),
    )
    web_nogate = attest(web_issue, "", "abc1234", [], [])
    check(
        "an absent web run with no acceptance gate is refused, not deferred",
        not web_nogate["scenarios"][0]["passed"]
        and not web_nogate["scenarios"][0]["deferred"]
        and any("acceptance-blocked-by" in gap for gap in gaps_of(web_nogate)),
        repr(web_nogate["scenarios"][0]),
    )
    web_gated = attest(web_issue_gated, "", "abc1234", [], [])
    check(
        "an absent web run with a declared acceptance gate defers",
        not web_gated["scenarios"][0]["passed"]
        and web_gated["scenarios"][0]["deferred"]
        and gaps_of(web_gated) == [],
        repr(web_gated["scenarios"][0]),
    )

    # #2819: a Playwright JUnit carried in the regular corpus attests a `test:web` scenario.
    main_web_issue = "\n".join(
        [
            "## Parts and acceptance criteria",
            "### P1 — touch",
            "@verify=SA.WEB.1",
            "Scenario: touch tap",
            "  Given a touch viewport",
            "  When the test runs",
            "  Then it attests",
            "Verify: `crates/walk-game/e2e/touch.spec.ts::SA.WEB.1`",
        ]
    )
    main_web_genuine = Path(__import__("tempfile").mkdtemp(prefix="attest-web-")) / "junit-web.xml"
    main_web_genuine.write_text(
        "<testsuites><testsuite name=\"touch.spec.ts\">"
        "<testcase classname=\"touch.spec.ts\" "
        "name=\"narrow touch play › @verify=SA.WEB.1 tap opens the map\"/>"
        "</testsuite></testsuites>",
        encoding="utf-8",
    )
    main_web_record = attest(main_web_issue, "", "abc1234", [main_web_genuine], [])
    check(
        "a tagged Playwright JUnit case attests test:web",
        main_web_record["scenarios"][0]["passed"],
        repr(main_web_record["scenarios"][0]),
    )
    main_web_other = Path(__import__("tempfile").mkdtemp(prefix="attest-web-")) / "junit-other.xml"
    main_web_other.write_text(
        "<testsuites><testsuite name=\"other.spec.ts\">"
        "<testcase classname=\"other.spec.ts\" name=\"@verify=SA.WEB.1 another spec\"/>"
        "</testsuite></testsuites>",
        encoding="utf-8",
    )
    main_web_record = attest(main_web_issue, "", "abc1234", [main_web_other], [])
    check(
        "a web case from another spec is refused",
        not main_web_record["scenarios"][0]["passed"],
        repr(main_web_record["scenarios"][0]),
    )
    main_web_failed = Path(__import__("tempfile").mkdtemp(prefix="attest-web-")) / "junit-failed.xml"
    main_web_failed.write_text(
        "<testsuites><testsuite name=\"touch.spec.ts\">"
        "<testcase classname=\"touch.spec.ts\" name=\"@verify=SA.WEB.1 tap\"><failure/></testcase>"
        "</testsuite></testsuites>",
        encoding="utf-8",
    )
    main_web_record = attest(main_web_issue, "", "abc1234", [main_web_failed], [])
    check(
        "a failed web case is refused",
        not main_web_record["scenarios"][0]["passed"],
        repr(main_web_record["scenarios"][0]),
    )

    # #1893: nextest's merged integration target writes classname `<package>::integration` and
    # the node `<module>::<test>`; the package named by `-p` must scope the match.
    merged_dir = Path(__import__("tempfile").mkdtemp(prefix="attest-merged-"))
    merged_junit = merged_dir / "junit.xml"
    merged_junit.write_text(
        "<testsuites><testsuite name=\"conveyor-actions::integration\">"
        "<testcase classname=\"conveyor-actions::integration\" "
        "name=\"positions::the_chain_and_the_chart_read_the_same_graph\"/>"
        "</testsuite></testsuites>",
        encoding="utf-8",
    )
    merged_cases = junit_cases([merged_junit])
    check(
        "a merged integration classname matches the package and node",
        attest_cargo(
            "cargo test -p conveyor-actions --test integration "
            "positions::the_chain_and_the_chart_read_the_same_graph",
            merged_cases,
        )[0],
    )
    check(
        "a same-named node in another package's integration binary is refused",
        not attest_cargo(
            "cargo test -p conveyor-store --test integration "
            "positions::the_chain_and_the_chart_read_the_same_graph",
            merged_cases,
        )[0],
    )
    # Evidence honesty: a source-seam or receipt-read harness cannot alone prove a UI or
    # live/produced scenario; an executed web JUnit case at the head still can.
    kind_root = Path(tempfile.mkdtemp(prefix="attest-kinds-"))
    (kind_root / "scripts/ci/tests").mkdir(parents=True)
    (kind_root / "apps/web/e2e").mkdir(parents=True)
    (kind_root / "apps/web/e2e/x.spec.ts").write_text("// @verify=UI.9\n", encoding="utf-8")
    (kind_root / "scripts/ci/tests/seam.sh").write_text(
        "#!/usr/bin/env bash\n# @verify=UI.9\ngrep -qF needle apps/web/src/x.rs\necho 'ok: UI.9'\n",
        encoding="utf-8",
    )
    (kind_root / "scripts/ci/tests/receipt.sh").write_text(
        "#!/usr/bin/env bash\n# @verify=REL.9\nneed_grep docs/evidence/r.md 'REL.9'\necho 'ok: REL.9'\n",
        encoding="utf-8",
    )
    ui_issue = "\n".join(
        [
            "## Parts and acceptance criteria",
            "### P1 — one",
            "@verify=UI.9",
            "Scenario: a UI outcome",
            "  Given a screen",
            "  When attested",
            "  Then it is proven",
            "Verify: `bash scripts/ci/tests/seam.sh UI.9`",
        ]
    )
    seam_record = attest(ui_issue, "", "abc1234", [], [], repo_root=kind_root)
    check(
        "a source-seam harness cannot prove a UI scenario",
        not seam_record["scenarios"][0]["passed"]
        and seam_record["scenarios"][0].get("harness_kind") == "source-seam"
        and "cannot alone prove" in seam_record["scenarios"][0]["detail"],
        repr(seam_record["scenarios"][0]),
    )
    ui_junit = kind_root / "junit-ui.xml"
    ui_junit.write_text(
        "<testsuites><testsuite name=\"x.spec.ts\">"
        "<testcase classname=\"e2e/x.spec.ts\" name=\"@verify=UI.9 the screen proves itself\"/>"
        "</testsuite></testsuites>",
        encoding="utf-8",
    )
    seam_record = attest(
        ui_issue, "", "abc1234", [ui_junit], [], web_junit=[ui_junit],
        web_head_sha="abc1234", repo_root=kind_root,
    )
    check(
        "an executed web JUnit case still proves the UI scenario",
        seam_record["scenarios"][0]["passed"]
        and "executed web JUnit" in seam_record["scenarios"][0]["detail"],
        repr(seam_record["scenarios"][0]),
    )
    live_issue = "\n".join(
        [
            "## Parts and acceptance criteria",
            "### P1 — one",
            "@verify=REL.9",
            "Scenario: a live outcome",
            "  Given a receipt",
            "  When attested",
            "  Then it is refused without an executed run",
            "Verify: `bash scripts/ci/tests/receipt.sh REL.9`",
        ]
    )
    receipt_record = attest(live_issue, "", "abc1234", [], [], repo_root=kind_root)
    check(
        "a receipt-read harness cannot prove a live scenario",
        not receipt_record["scenarios"][0]["passed"]
        and receipt_record["scenarios"][0].get("harness_kind") == "receipt-read"
        and receipt_record["scenarios"][0].get("scenario_kind") == "live"
        and "cannot alone prove" in receipt_record["scenarios"][0]["detail"],
        repr(receipt_record["scenarios"][0]),
    )
    # #3408: the `script` route is classified too; a helper script's exit 0 cannot prove a
    # UI/live/produced scenario, and a Rust nextest case tagged with the id is not a web result.
    (kind_root / "scripts/ci").mkdir(parents=True, exist_ok=True)
    (kind_root / "scripts/ci/helper_probe.py").write_text(
        "#!/usr/bin/env python3\nimport sys\nsys.exit(0)\n", encoding="utf-8"
    )
    script_ui_issue = "\n".join(
        [
            "## Parts and acceptance criteria",
            "### P1 — one",
            "@verify=UI.99",
            "Scenario: a UI outcome by script",
            "  Given a helper script",
            "  When attested",
            "  Then it is refused",
            "Verify: `python3 scripts/ci/helper_probe.py --self-test`",
        ]
    )
    script_record = attest(script_ui_issue, "", "abc1234", [], [], run_exec=True, repo_root=kind_root)
    check(
        "a script-route helper cannot prove a UI scenario",
        not script_record["scenarios"][0]["passed"]
        and script_record["scenarios"][0].get("harness_kind") == "source-seam"
        and script_record["scenarios"][0].get("scenario_kind") == "ui"
        and "cannot alone prove" in script_record["scenarios"][0]["detail"],
        repr(script_record["scenarios"][0]),
    )
    script_live_issue = "\n".join(
        [
            "## Parts and acceptance criteria",
            "### P1 — one",
            "@verify=REL.99",
            "Scenario: a live outcome by script",
            "  Given a helper script",
            "  When attested",
            "  Then it is refused",
            "Verify: `python3 scripts/ci/helper_probe.py --id REL.99`",
        ]
    )
    script_live_record = attest(script_live_issue, "", "abc1234", [], [], run_exec=True, repo_root=kind_root)
    check(
        "a script-route helper cannot prove a live scenario",
        not script_live_record["scenarios"][0]["passed"]
        and script_live_record["scenarios"][0].get("scenario_kind") == "live"
        and "cannot alone prove" in script_live_record["scenarios"][0]["detail"],
        repr(script_live_record["scenarios"][0]),
    )
    rust_ui_junit = kind_root / "junit-rust-ui.xml"
    rust_ui_junit.write_text(
        "<testsuites><testsuite name=\"conveyor-actions::integration\">"
        "<testcase classname=\"conveyor-actions::integration\" name=\"@verify=UI.9 rust test\"/>"
        "</testsuite></testsuites>",
        encoding="utf-8",
    )
    rust_ui_record = attest(
        ui_issue, "", "abc1234", [rust_ui_junit], [], repo_root=kind_root
    )
    check(
        "a non-web Rust JUnit case does not prove a refused UI scenario",
        not rust_ui_record["scenarios"][0]["passed"]
        and "cannot alone prove" in rust_ui_record["scenarios"][0]["detail"],
        repr(rust_ui_record["scenarios"][0]),
    )
    base_env = _exec_env()
    check(
        "exec env is minimal by default (no token, WORK or web junit path)",
        "GITHUB_TOKEN" not in base_env
        and "WORK" not in base_env
        and "CONVEYOR_WEB_JUNIT" not in base_env,
    )
    with_web = _exec_env({"CONVEYOR_WEB_JUNIT": "/tmp/junit.xml"})
    check(
        "exec env carries the attested web JUnit path when given, nothing else",
        with_web.get("CONVEYOR_WEB_JUNIT") == "/tmp/junit.xml"
        and "GITHUB_TOKEN" not in with_web,
    )
    print(f"{total - failures} passing, {failures} failing")
    return 1 if failures else 0


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument(
        "--issue-body", action="append", default=[], metavar="PATH",
        help="the body of an issue the PR closes; repeat it for every closed issue",
    )
    parser.add_argument(
        "--anchor", action="append", type=int, default=[], metavar="N",
        help="the Nth --issue-body is a work-package anchor, which may declare no scenario itself",
    )
    parser.add_argument("--pr-body", metavar="PATH", help="the PR body (a DoD table is reported on)")
    parser.add_argument("--head-sha", default="")
    parser.add_argument("--junit", action="append", default=[], metavar="PATH")
    parser.add_argument("--result", action="append", default=[], metavar="PATH")
    parser.add_argument(
        "--web-junit", action="append", default=[], metavar="PATH",
        help="the web job's Playwright JUnit for `test:web` scenarios",
    )
    parser.add_argument(
        "--web-head-sha", default="",
        help="the head sha the web JUnit was produced at (defaults to --head-sha)",
    )
    parser.add_argument(
        "--out", metavar="PATH",
        help="write the computed unit-verification/v1 record to PATH (the pipeline's own output)",
    )
    parser.add_argument(
        "--run-exec",
        action="store_true",
        help="execute the harness and script routes bounded (the proof, not a report)",
    )
    # Kept because the shipped workflow job passes it; it is the same execution the `harness`
    # route needs. `--run-exec` is the name the standard uses from #2512 on.
    parser.add_argument("--run-harness", action="store_true", help=argparse.SUPPRESS)
    parser.add_argument("--timeout", type=int, default=300)
    parser.add_argument("--json", action="store_true")
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args()
    if args.self_test:
        return self_test()
    if not args.issue_body:
        print("scenario_attest: --issue-body PATH is required", file=sys.stderr)
        return 2
    try:
        issue_bodies = [Path(path).read_text(encoding="utf-8") for path in args.issue_body]
        pr_body = Path(args.pr_body).read_text(encoding="utf-8") if args.pr_body else ""
    except OSError as error:
        print(f"scenario_attest: {error}", file=sys.stderr)
        return 2
    record = attest_issues(
        issue_bodies,
        pr_body,
        args.head_sha,
        [Path(path) for path in args.junit],
        [Path(path) for path in args.result],
        run_exec=args.run_exec or args.run_harness,
        timeout=args.timeout,
        web_junit=[Path(path) for path in args.web_junit],
        web_head_sha=args.web_head_sha or args.head_sha,
        anchors=tuple(number - 1 for number in args.anchor),
    )
    if args.out:
        Path(args.out).parent.mkdir(parents=True, exist_ok=True)
        Path(args.out).write_text(json.dumps(record, indent=2) + "\n", encoding="utf-8")
    gaps = gaps_of(record)
    if args.json:
        print(json.dumps({**record, "gaps": gaps}))
    else:
        for row in record["scenarios"]:
            mark = "ok" if row["passed"] else ("wait" if row.get("deferred") else "FAIL")
            print(log_line(f"{mark}: {row['id']} [{row['kind']}] {row['detail']}"))
        for issue in record["issues"]:
            unproven = issue["passed"] + issue["deferred"] < issue["total"]
            mark = "FAIL" if issue["missing"] or unproven else "wait" if issue["deferred"] else "ok"
            mark = mark if issue["total"] or issue["missing"] else "note"
            print(f"{mark}: closed issue {issue['issue']}: {issue['passed']} of {issue['total']} scenarios proven")
        print(
            f"attested {record['passed']}/{record['total']} at {record['head_sha'] or 'no head sha'}"
            f" ({record['deferred']} deferred)"
        )
    return 1 if gaps else 0


if __name__ == "__main__":
    sys.exit(main())
