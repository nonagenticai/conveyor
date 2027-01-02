#!/usr/bin/env python3
"""PreToolUse hook: refuse a NEW `issue/<n>-*` branch on a unit that is not ready (#2472), and
a NEW `wp/<project-key>-<wp8>-<slug>` branch whose work-package claim is not ready (ADR 0043).

WHY. The Definition of Ready was checked on every issue open/edit and the run stayed green:
`issue-dor.yml` maps exit 1 (gaps) to `exit 0`, so the verdict was a label and a comment and
nothing refused the claim. Measured 2026-12-13: of 69 open unit issues, 33 were already claimed
and the claim gate that names the gaps (`board.py --claim-check`) had been consulted by nobody —
the readiness rule lived in a skill sentence. This hook puts the verdict where every session
passes: the moment a lane is made (`git checkout -b`, `git switch -c`, `git worktree add -b`),
exactly as `block-over-cap-lane.py` puts the WIP cap there.

THE INSTRUMENT IS THE ONE THE GATES USE. For a unit lane, `board.py --contract N --json` prints
the same `unit-contract/v1` record the PR gate reads. For a work-package lane (ADR 0043, from
2026-12-27), `scripts/ci/work_package_claim.py --ref <lane> --json` resolves the branch to its
open work-package anchor (`work-package` + `wp:<uuid>`) and applies the sequencing gate — the
same instrument the server-side `board.py --branch-claim` reads.

ADR 0044 (hierarchical branch/merge CI, 2026-12-27) adds roll-up branches: creating
`project/<KEY>` or `tranche/<n>-<slug>` is a roll-up action, not a unit claim. It is admitted
when the programme record says the project/tranche is active (no order gap) or the branch
already exists, and refused with the record gap otherwise (`work_package_lineage` supplies the
record reader and the sequencing state). `ROLLUP_RECORD_JSON` (a record
object) and `ROLLUP_RECORD_PATH` (a record file/dir) are the documented test/emergency pins.

DENIED in this repo: a branch-creating command naming `issue/<n>-*` when the contract verdict is
`ready:false`, or a `wp/<project-key>-<wp8>-<slug>` branch when the work-package verdict is
`ready:false`, with every gap and the one command that repairs the derivable part.
ALLOWED: `ready:true`, any other branch name, another repository, a not-yet-created issue (a
`git worktree add` naming a branch whose issue does not exist yet is `gh`'s 404 — the server-side
PR gate is the authority), any unreadable verdict (fail open: a wrong deny blocks every session),
and any command carrying `DOR_OVERRIDE="<reason>"`, logged to `~/.claude/dor-overrides.log`.

The parser is the cap hook's, imported rather than copied: one lexer for both branch-creation
guards, so a wrapper that hides a lane from one cannot hide it from the other.

Tested by `.claude/hooks/tests/test-guards.py`. `DOR_VERDICT_JSON` pins the verdict for tests
and emergencies, so no case touches GitHub — but the pin is no longer silent: every branch
creation that decides on a pinned verdict writes one line to the same audit trail
`DOR_OVERRIDE` uses (`~/.claude/dor-overrides.log`, or `DOR_OVERRIDE_LOG`), tagged
`"source": "DOR_VERDICT_JSON"`. An exported pin therefore leaves a record instead of quietly
replacing the instrument for the rest of the session. A pin over `DOR_PIN_MAX_BYTES` is not a
verdict at all: it is discarded before any subprocess runs (it would otherwise fail every child
with E2BIG) and the discard is audited the same way. A fail-open is never invisible either — an
unreadable verdict admits the claim with a printed reason and one `"source": "DOR_UNREADABLE"`
audit line, exactly like the other admitted bypasses.
"""

from __future__ import annotations

import importlib.util
import json
import os
import re
import subprocess
import sys
import time
from pathlib import Path
from typing import NoReturn

HOOK_DIR = Path(__file__).resolve().parent
REPO_ROOT = HOOK_DIR.parents[1]
REPO = "nonagenticai/conveyor"
BRANCH_PREFIX = "issue/"
ISSUE_REF_RE = re.compile(r"^issue/(\d+)(?:-|$)")
# A work-package branch (ADR 0043): `wp/<project-key>-<wp8>-<slug>`, wp8 = last 8 hex of the
# WBS work_package node UUID (`short_id` there). Mirrors `scripts/ci/work_package_lineage.py:WP_BRANCH_RE`.
WP_REF_RE = re.compile(
    r"^wp/(?P<project>[A-Za-z0-9][A-Za-z0-9._-]*)-(?P<wp8>[0-9a-f]{8})-(?P<slug>[a-z0-9][a-z0-9-]*)$"
)
# The documented test/emergency pin for the work-package verdict: a `work-package-claim/v1`
# JSON object with a boolean `ready` (`WP_CLAIM_JSON`), mirroring `DOR_VERDICT_JSON`.
WP_CLAIM_PIN_ENV = "WP_CLAIM_JSON"
# ADR 0044 roll-up branches: a project or tranche branch is a roll-up action, not a unit claim.
PROJECT_REF_RE = re.compile(r"^project/(?P<key>[A-Za-z0-9][A-Za-z0-9._-]*)$")
TRANCHE_REF_RE = re.compile(r"^tranche/(?P<number>\d+)-[a-z0-9][a-z0-9-]*$")
# Documented test/emergency pins for the roll-up record (never set by the hook itself).
ROLLUP_RECORD_JSON = "ROLLUP_RECORD_JSON"
ROLLUP_RECORD_PATH = "ROLLUP_RECORD_PATH"
_BRANCH_MODEL = None

# A `DOR_VERDICT_JSON` pin larger than this is not a verdict. A `unit-contract/v1` record is
# schema/issue/ready/gaps/at — a few hundred bytes at most — while a pin this large makes every
# subprocess the hook spawns fail with E2BIG (macOS ARG_MAX ~1 MiB; a 2 MB pin was measured to
# raise `OSError: [Errno 7] Argument list too long`), so even repo resolution would die and
# report a wrong fail-open reason. The bound is checked before the first subprocess; see
# `decide()`.
DOR_PIN_MAX_BYTES = 64 * 1024

# Set by `decide()` (top-level call only) when an oversized pin is discarded, so the verdict
# decision can audit the discard exactly once. Reset on every top-level entry.
_discarded_pin_bytes: int | None = None


def _load_cap_parser():
    """The cap hook's lexer and branch detector, imported as a module (one parser, not two)."""
    spec = importlib.util.spec_from_file_location(
        "conveyor_cap_lane", HOOK_DIR / "block-over-cap-lane.py"
    )
    if spec is None or spec.loader is None:  # pragma: no cover — a broken install
        raise ImportError("block-over-cap-lane.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


cap = _load_cap_parser()


def allow() -> NoReturn:
    sys.exit(0)


def deny(reason: str) -> NoReturn:
    print(
        json.dumps(
            {
                "hookSpecificOutput": {
                    "hookEventName": "PreToolUse",
                    "permissionDecision": "deny",
                    "permissionDecisionReason": reason,
                }
            }
        )
    )
    sys.exit(0)


def prefix_value(tokens: list[str], variable: str) -> str | None:
    """The non-blank `<variable>="<value>"` prefix on this simple command, or None."""
    for tok in tokens:
        name, sep, value = tok.partition("=")
        if sep and name.isidentifier():
            if name == variable:
                return value.strip() or None
            continue
        if tok in cap.WRAPPERS:
            continue
        break
    return None


_LINEAGE = None
COMPLETE_TRANCHE_STATES = frozenset({"closed", "complete", "completed", "done"})


def _load_lineage():
    """`scripts/ci/work_package_lineage.py` loaded as a module, or None when unavailable."""
    global _LINEAGE
    if _LINEAGE is not None:
        return _LINEAGE
    path = REPO_ROOT / "scripts" / "ci" / "work_package_lineage.py"
    if not path.is_file():
        return None
    try:
        spec = importlib.util.spec_from_file_location("conveyor_wp_lineage", path)
        if spec is None or spec.loader is None:
            return None
        module = importlib.util.module_from_spec(spec)
        # Register before exec: on Python 3.14 a `@dataclass` with
        # `from __future__ import annotations` looks the module up in sys.modules, and an
        # unregistered module makes dataclasses raise (measured in CI on 3.14.10).
        sys.modules[spec.name] = module
        try:
            spec.loader.exec_module(module)
        except Exception:
            sys.modules.pop(spec.name, None)
            raise
    except Exception:  # noqa: BLE001 — a broken import fails open, never blocks
        return None
    _LINEAGE = module
    return module


def _read_raw_record(source: str):
    """The raw programme document (keeping the project-level `dependencies` object)."""
    path = Path(source).expanduser()
    if path.is_dir():
        msp = json.loads((path / "msp.json").read_text(encoding="utf-8"))
        data = {"msp": msp}
        programme_path = path / "programme.json"
        if programme_path.is_file():
            data["programme"] = json.loads(programme_path.read_text(encoding="utf-8"))
        return data
    return json.loads(path.read_text(encoding="utf-8"))


def _load_rollup_record(lineage):
    """(raw, normalised, source) for the programme record, or (None, None, source)."""
    pinned = os.environ.get(ROLLUP_RECORD_JSON, "").strip()
    if pinned:
        try:
            raw = json.loads(pinned)
            if not isinstance(raw, dict):
                return None, None, ROLLUP_RECORD_JSON
            return raw, lineage.normalize_record(raw), ROLLUP_RECORD_JSON
        except (json.JSONDecodeError, ValueError):
            return None, None, ROLLUP_RECORD_JSON
    path = os.environ.get(ROLLUP_RECORD_PATH, "").strip()
    candidates = [path] if path else [
        str(REPO_ROOT / "docs" / "plans" / "architecture" / "a3-remediation-plan.json"),
        str(REPO_ROOT / "docs" / "design" / "data"),
    ]
    for source in candidates:
        try:
            norm = lineage.load_record_source(source)
            raw = _read_raw_record(source)
            return raw, norm, source
        except Exception:  # noqa: BLE001 — try the next source
            continue
    return None, None, ", ".join(candidates)


def _branch_exists(repo: str, lane: str) -> bool:
    """Whether `lane` exists locally or as `origin/<lane>` (a long-living roll-up branch)."""
    for ref in (f"refs/heads/{lane}", f"refs/remotes/origin/{lane}"):
        try:
            out = subprocess.run(
                ["git", "-C", repo, "show-ref", "--verify", "--quiet", ref],
                capture_output=True, text=True, timeout=5, check=False,
            )
        except (OSError, subprocess.SubprocessError):
            return False
        if out.returncode == 0:
            return True
    return False


def _project_by_key(norm: dict, key: str):
    for project in norm.get("projects") or []:
        if str(project.get("key")) == str(key):
            return project
    return None


def _tranche_row(norm: dict, number: int, lineage):
    for row in norm.get("tranches") or []:
        if lineage._int_value(row.get("number")) == number:
            return row
    return None


def _project_needs(raw, norm: dict) -> dict[str, list[str]]:
    """Project-level `needs` edges (dependent -> prerequisites) from dependencies and meta."""
    edges: dict[str, list[str]] = {}

    def add(dependent, prerequisite):
        if dependent is None or prerequisite is None:
            return
        source = str(dependent)
        target = str(prerequisite)
        if not source or not target or source == target:
            return
        bucket = edges.setdefault(source, [])
        if target not in bucket:
            bucket.append(target)

    deps = raw.get("dependencies") if isinstance(raw, dict) else None
    if deps is None and isinstance(raw, dict) and isinstance(raw.get("msp"), dict):
        deps = raw["msp"].get("dependencies")
    if isinstance(deps, dict):
        for edge in deps.get("edges") or []:
            if not isinstance(edge, dict):
                continue
            kind = str(edge.get("kind") or "needs").strip().lower()
            if kind == "needs":
                add(edge.get("from") or edge.get("source"), edge.get("to") or edge.get("target"))
    for project in norm.get("projects") or []:
        key = project.get("key")
        if key is None:
            continue
        meta = project.get("meta") if isinstance(project.get("meta"), dict) else {}
        for container in (project, meta):
            for field in ("needs", "depends_on"):
                items = container.get(field)
                if not isinstance(items, list):
                    continue
                for item in items:
                    if isinstance(item, str):
                        add(key, item)
                    elif isinstance(item, dict):
                        kind = str(item.get("kind") or "needs").strip().lower()
                        if kind == "needs":
                            add(key, item.get("project") or item.get("to") or item.get("id"))
    return edges


def _project_rollup_gaps(norm: dict, key: str, lineage) -> list[tuple[str, str]]:
    """Why a project is not complete (every scoped work package accepted)."""
    project = _project_by_key(norm, key)
    if project is None:
        return [("unknown_project", f"project {key} is not in the programme record")]
    nodes = [
        node
        for node in norm.get("wbs_nodes") or []
        if isinstance(node, dict)
        and node.get("kind") == "work_package"
        and str(node.get("project_id")) == str(project.get("id"))
    ]
    baseline = lineage.accepted_scope_baseline(norm, project.get("id"))
    scoped = lineage.baseline_wbs_ids(baseline) if baseline else set()
    if scoped:
        nodes = [node for node in nodes if str(node.get("id")) in scoped]
    if not nodes:
        return [
            (
                "project_no_work_packages",
                f"project {key} has no WBS work_package node in its scope; "
                "completeness cannot be proven",
            )
        ]
    accepted = {
        str(node.get("id"))
        for node in norm.get("wbs_nodes") or []
        if isinstance(node, dict)
        and node.get("kind") == "work_package"
        and str(node.get("status") or "").strip().lower() == "accepted"
    }
    gaps: list[tuple[str, str]] = []
    for node in nodes:
        node_id = str(node.get("id"))
        if node_id not in accepted:
            gaps.append(
                (
                    "project_incomplete",
                    f"work package {node_id} ({node.get('title') or 'untitled'}) is "
                    f"{node.get('status') or 'open'}, not accepted",
                )
            )
    return gaps


def _project_order_gaps(raw, norm: dict, key: str, lineage) -> list[tuple[str, str]]:
    """Why a project is not admitted for execution now (active tranche + project needs)."""
    project = _project_by_key(norm, key)
    if project is None:
        return [("unknown_project", f"project {key} is not in the programme record")]
    gaps: list[tuple[str, str]] = []
    state = lineage.sequencing_state(norm)
    if state["in_force"]:
        live = state.get("work_tranches") or []
        number = lineage.project_tranche_number(norm, project)
        if number not in live:
            listed = ", ".join(str(item) for item in live)
            gaps.append(
                (
                    "sequencing_tranche",
                    f"project {key} is in tranche {number}, not a work-authorised "
                    f"(non-retired) tranche ({listed})",
                )
            )
    for prerequisite in _project_needs(raw, norm).get(str(key), []):
        if _project_by_key(norm, prerequisite) is None:
            gaps.append(
                (
                    "project_dependency_missing",
                    f"project {key} needs project {prerequisite} which is not in the "
                    "programme record",
                )
            )
            continue
        if _project_rollup_gaps(norm, prerequisite, lineage):
            gaps.append(
                (
                    "project_dependency_open",
                    f"project {key} needs project {prerequisite} which is not complete",
                )
            )
    return gaps


def _tranche_order_gaps(norm: dict, number: int, lineage) -> list[tuple[str, str]]:
    """Why a tranche is not admitted for execution now (active tranche + dependencies)."""
    row = _tranche_row(norm, number, lineage)
    if row is None:
        return [("unknown_tranche", f"tranche {number} is not in the programme record")]
    gaps: list[tuple[str, str]] = []
    state = lineage.sequencing_state(norm)
    live = state.get("work_tranches") or []
    if state["in_force"] and number not in live:
        listed = ", ".join(str(item) for item in live)
        gaps.append(
            (
                "tranche_not_active",
                f"tranche {number} is not a work-authorised (non-retired) tranche ({listed})",
            )
        )
    deps = row.get("depends_on_tranches")
    if not isinstance(deps, list):
        deps = row.get("depends_on")
    for value in deps or []:
        dep = lineage._int_value(value)
        if dep is None:
            continue
        dep_row = _tranche_row(norm, dep, lineage)
        if dep_row is None:
            gaps.append(
                (
                    "tranche_dependency_missing",
                    f"tranche {number} depends on tranche {dep} which is not in the record",
                )
            )
            continue
        dep_state = str(dep_row.get("state") or "").strip().lower()
        if dep_state in COMPLETE_TRANCHE_STATES:
            continue
        gaps.append(
            (
                "tranche_dependency_open",
                f"tranche {number} depends on tranche {dep} which is {dep_state or 'unknown'}, "
                "not complete",
            )
        )
    return gaps


def rollup_admit(lane: str, repo: str) -> tuple[bool, str]:
    """(allowed, reason) for creating a project/tranche roll-up branch (ADR 0044)."""
    if _branch_exists(repo, lane):
        return True, f"`{lane}` already exists — roll-up branch allowed"
    lineage = _load_lineage()
    if lineage is None:
        return True, f"`{lane}`: work_package_lineage.py unavailable — allowed (fail open)"
    raw, norm, source = _load_rollup_record(lineage)
    if norm is None:
        return True, f"`{lane}`: programme record unreadable ({source}) — allowed (fail open)"
    project = PROJECT_REF_RE.match(lane)
    tranche = TRANCHE_REF_RE.match(lane)
    if project is not None:
        gaps = _project_order_gaps(raw, norm, project.group("key"), lineage)
        kind = "project"
    elif tranche is not None:
        gaps = _tranche_order_gaps(norm, int(tranche.group("number")), lineage)
        kind = "tranche"
    else:
        return True, f"`{lane}`: not a roll-up branch — allowed"
    if not gaps:
        return True, f"`{lane}`: the programme record admits the {kind} roll-up — allowed"
    codes = ", ".join(code for code, _ in gaps)
    messages = "; ".join(message for _, message in gaps)
    return False, (
        f"REFUSED: `{lane}` is a roll-up branch the programme record does not admit "
        f"({codes}).\n"
        f"Gaps: {messages}\n"
        "A `project/<KEY>` or `tranche/<n>-<slug>` branch is created only when the record "
        "says the project or tranche is active (no order gap) or the branch already exists.\n"
        "Every refusal and its sanctioned route: skill `conveyor-refusals`."
    )


def verdict(number: int) -> tuple[dict | None, bool]:
    """The `unit-contract/v1` record and whether the environment supplied it.

    `DOR_VERDICT_JSON` is the documented test/emergency path; otherwise `board.py --contract N
    --json` is the single source the merge gate also reads. A 404 (the issue does not exist) is
    `ready` as far as this hook can see: the claim protocol needs the issue first, and refusing
    here would invent a rule the PR gate does not have.

    The second element is True when the record was PINNED by the environment instead of read
    from `board.py`. That is the caller's cue to write an audit line: an exported pin replaces
    the verdict for every later branch creation in the session, so — exactly as `DOR_OVERRIDE`
    is — the bypass has to remain visible after the fact. It is reported even when the pinned
    JSON does not parse, because a malformed pin is still a bypass of the real instrument.

    A pin that parses to something other than a JSON object counts as malformed too, and is
    reported the same way. The `board.py` branch below has always filtered on `isinstance`; the
    pinned branch did not, so `DOR_VERDICT_JSON='[1,2,3]'` handed a list straight through to
    `log_override`, whose `(record or {}).get("gaps", [])` raised `AttributeError` (a non-empty
    list is truthy, so `record or {}` returns it unchanged) *before* the audit line was written.
    The exception was then swallowed by `main()`'s fail-open catch: the DoR gate was bypassed
    with no message and no record — the opposite of this module's promise that an exported pin
    "leaves a record instead of quietly replacing the instrument".
    """
    pinned = os.environ.get("DOR_VERDICT_JSON", "").strip()
    if pinned:
        try:
            parsed = json.loads(pinned)
        except json.JSONDecodeError:
            return None, True
        # A pin is a verdict only if it is an object with a boolean `ready`: the instrument
        # emits `ready: not gaps`, a JSON boolean. A pin whose `ready` is a string, number or
        # absent is a malformed verdict — reported unreadable (the caller fails open visibly),
        # never admitted as "is ready" on a type confusion.
        if not isinstance(parsed, dict) or not isinstance(parsed.get("ready"), bool):
            return None, True
        return parsed, True
    script = REPO_ROOT / "scripts" / "ci" / "board.py"
    try:
        out = subprocess.run(
            [sys.executable or "python3", str(script), "--repo", REPO, "--contract",
             str(number), "--json"],
            capture_output=True, text=True, timeout=20, cwd=REPO_ROOT, check=False,
        )
    except (OSError, subprocess.SubprocessError):
        # The tuple contract, not a bare None: a bare None made `decide()`'s
        # `record, pinned = verdict(...)` raise TypeError, which `main()` swallowed into a
        # silent allow — the fail-open became invisible.
        return None, False
    if out.returncode not in (0, 1):
        return None, False  # same tuple contract on the broken-instrument path
    try:
        record = json.loads(out.stdout.strip().splitlines()[-1] if out.stdout.strip() else "")
    except (json.JSONDecodeError, IndexError):
        return None, False
    if not isinstance(record, dict) or not isinstance(record.get("ready"), bool):
        return None, False  # a record whose `ready` is not a boolean is unreadable
    return record, False


def wp_verdict(lane: str, wp_id: str | None = None) -> tuple[dict | None, bool]:
    """The work-package claim record and whether the environment pinned it.

    `wp_id` is the full id from a `WP_ID=<uuid>` prefix. It says which work package is meant when
    several share the branch `wp8`; the instrument refuses such a branch without it.

    `WP_CLAIM_JSON` is the documented test/emergency pin (a `work-package-claim/v1` object with
    a boolean `ready`); otherwise `scripts/ci/work_package_claim.py --ref <lane> --json` is the
    one instrument the server-side board workflow also reads. Unreadable -> (None, False), and
    the caller fails open, exactly as `verdict()` does for a unit claim.
    """
    pinned = os.environ.get(WP_CLAIM_PIN_ENV, "").strip()
    if pinned:
        try:
            parsed = json.loads(pinned)
        except json.JSONDecodeError:
            return None, True
        if not isinstance(parsed, dict) or not isinstance(parsed.get("ready"), bool):
            return None, True
        return parsed, True
    script = REPO_ROOT / "scripts" / "ci" / "work_package_claim.py"
    try:
        out = subprocess.run(
            [sys.executable or "python3", str(script), "--repo", REPO, "--ref", lane, "--json",
             *([f"--wp={wp_id}"] if wp_id else [])],
            capture_output=True, text=True, timeout=20, cwd=REPO_ROOT, check=False,
        )
    except (OSError, subprocess.SubprocessError):
        return None, False
    if out.returncode not in (0, 1):
        return None, False
    try:
        record = json.loads(out.stdout.strip().splitlines()[-1] if out.stdout.strip() else "")
    except (json.JSONDecodeError, IndexError):
        return None, False
    if not isinstance(record, dict) or not isinstance(record.get("ready"), bool):
        return None, False
    return record, False


def wp_deny_reason(lane: str, record: dict) -> str:
    gaps = record.get("gaps")
    if not isinstance(gaps, list):
        gaps = [gaps] if gaps else []
    gaps = gaps or ["the work-package claim is not ready"]
    lines = [
        f"REFUSED: `{lane}` is not a ready work-package claim "
        "(`scripts/ci/work_package_claim.py` refuses it).",
        "",
        "Gaps:",
        *[f"  - {gap}" for gap in gaps],
        "",
        "A work-package branch is `wp/<project-key>-<wp8>-<slug>`, where `wp8` is the last 8",
        "characters of the package id, and resolves to its open",
        "work-package anchor issue (`work-package` + `wp:<uuid>` labels) and, when the",
        "sequencing gate is in force, the authorised active tranche's accepted scope baseline.",
        "When several work packages share the wp8, say which one is meant:",
        f"  WP_ID=<uuid> git switch -c {lane}",
        "",
        "A deliberate exception carries an audited reason:",
        f'  DOR_OVERRIDE="why this work-package lane starts" '
        f"git worktree add -b {lane} .worktrees/wp origin/main",
        "",
        "Every refusal and its sanctioned route: skill `conveyor-refusals`.",
    ]
    return "\n".join(lines)


def log_override(
    lane: str, number: int | None, record: dict | None, reason: str, source: str = "DOR_OVERRIDE"
) -> None:
    """One JSON line per admitted bypass, never able to fail the command.

    One writer for both bypasses on purpose: `source` says which instrument was bypassed, so an
    auditor can tell a reasoned `DOR_OVERRIDE` from a verdict the environment supplied. The log
    path and the line shape are the same for both.

    "Never able to fail" is now true rather than intended. Two things carry it: the record is
    read through `isinstance` instead of `record or {}`, so a record that is not an object still
    yields a line (with `gaps: []`) instead of raising before the write; and the catch is broad,
    because the failure this function must not have is a bypass reaching the developer with no
    audit trail behind it. A shape that reaches here unrecognised is still logged — an incomplete
    line is evidence, a missing one is not.
    """
    path = os.environ.get("DOR_OVERRIDE_LOG") or os.path.expanduser("~/.claude/dor-overrides.log")
    try:
        Path(path).parent.mkdir(parents=True, exist_ok=True)
        with open(path, "a", encoding="utf-8") as handle:
            handle.write(
                json.dumps(
                    {
                        "at": time.strftime("%Y-%m-%dT%H:%M:%SZ", time.gmtime()),
                        "lane": lane,
                        "issue": number,
                        "source": source,
                        "gaps": record.get("gaps", []) if isinstance(record, dict) else [],
                        "reason": reason,
                    }
                )
                + "\n"
            )
    except Exception:  # the audit line must never decide the command's outcome
        pass


def deny_reason(lane: str, number: int, record: dict) -> str:
    # `ready: false` IS the refusal; `gaps` only decorates it. A verdict carrying a non-list
    # `gaps` (5, true, a bare string, …) must still deny — but the decoration must not raise
    # `TypeError: 'int' object is not iterable`, which `main()` would swallow into an allow: a
    # not-ready pin admitting the claim through a crash. Render what the verdict carried, or
    # fall back to the generic line.
    gaps = record.get("gaps")
    if not isinstance(gaps, list):
        gaps = [gaps] if gaps else []
    gaps = gaps or ["the content contract is incomplete"]
    lines = [
        f"REFUSED: `{lane}` claims conveyor#{number}, which is not ready "
        "(`board.py --contract` refuses it).",
        "",
        "Gaps:",
        *[f"  - {gap}" for gap in gaps],
        "",
        "Repair the derivable part:",
        f"  python3 scripts/ci/ready_repair.py --repo {REPO} --issue {number}",
        "then edit the issue body until `python3 scripts/ci/board.py --repo "
        f"{REPO} --contract {number}` exits 0.",
        "",
        "A deliberate exception carries an audited reason:",
        f'  DOR_OVERRIDE="why this lane starts on an unready brief" '
        f"git worktree add -b {lane} .worktrees/issue-{number} origin/main",
        "",
        "Every refusal and its sanctioned route: skill `conveyor-refusals`.",
    ]
    return "\n".join(lines)


def decide(command: str, cwd: str, _depth: int = 0) -> tuple[bool, str]:
    """(allow, reason). An empty reason means no lane creation was seen (silent)."""
    global _discarded_pin_bytes
    # An oversized `DOR_VERDICT_JSON` is discarded before any subprocess runs. Past the bound it
    # makes every child process fail with E2BIG, so repo resolution — the first subprocess —
    # would die and report the wrong fail-open reason ("cannot resolve this hook's repo").
    # Popping it here keeps board.py the authority; the discard is audited at the verdict below.
    # Top-level only: a recursive `bash -c` / `eval` call must not reset the flag its caller is
    # about to audit, and a top-level entry with no oversized pin clears any stale flag.
    if _depth == 0:
        pin = os.environ.get("DOR_VERDICT_JSON")
        if pin is not None and len(pin.encode("utf-8")) > DOR_PIN_MAX_BYTES:
            del os.environ["DOR_VERDICT_JSON"]
            _discarded_pin_bytes = len(pin.encode("utf-8"))
        else:
            _discarded_pin_bytes = None
    try:
        parts = cap.split_simple(cap.strip_heredocs(command))
    except ValueError:
        return True, "unparseable command — allowed (fail open)"

    this_repo = cap._repo_common_root(str(HOOK_DIR))
    if this_repo is None:
        return True, "cannot resolve this hook's repo — allowed (fail open)"

    current = cwd
    for part in parts:
        tokens = cap.tokens_of(part)
        if tokens is None:
            return True, "unparseable simple command — allowed (fail open)"
        reason = prefix_value(tokens, "DOR_OVERRIDE")
        wp_id = prefix_value(tokens, "WP_ID")
        tokens = cap.strip_wrappers(tokens)
        if not tokens:
            continue
        if tokens[0] in ("cd", "pushd"):
            if len(tokens) < 2 or tokens[1] == "-" or "$" in tokens[1]:
                current = None
            else:
                nxt = os.path.expanduser(tokens[1])
                current = nxt if os.path.isabs(nxt) else os.path.join(current or cwd, nxt)
                if not os.path.isdir(current):
                    current = None
            continue
        if tokens[0] in ("bash", "sh", "zsh") and _depth < 2:
            index = cap._shell_command_flag(tokens)
            if index is not None and index + 1 < len(tokens):
                ok, why = decide(tokens[index + 1], current or cwd, _depth + 1)
                if not ok:
                    return ok, why
            continue
        if tokens[0] == "eval" and _depth < 2:
            ok, why = decide(" ".join(tokens[1:]), current or cwd, _depth + 1)
            if not ok:
                return ok, why
            continue
        lane, base = cap._new_branch(tokens)
        if lane is None:
            continue
        if (
            WP_REF_RE.match(lane)
            or PROJECT_REF_RE.match(lane)
            or TRANCHE_REF_RE.match(lane)
        ):
            # Work-package lane (ADR 0043) or a roll-up lane (ADR 0044): the work-package claim
            # instrument or the roll-up record decides. A wp/ branch resolves to its open anchor
            # issue (`work-package` + `wp:<uuid>`) and applies the sequencing gate when a unique
            # authorised tranche is in force; a project/<KEY> or tranche/<n>-<slug> branch is a
            # roll-up action admitted by the programme record or an existing branch.
            if base is not None:
                target = os.path.expanduser(base)
                if not os.path.isabs(target):
                    target = os.path.join(current or cwd, target)
            else:
                target = current
            repo = cap._resolve_repo(target)
            if repo is None:
                return True, f"`{lane}`: repository cannot be resolved — allowed (fail open)"
            if os.path.realpath(repo) != os.path.realpath(this_repo):
                continue  # another repository: out of scope, silently
            if WP_REF_RE.match(lane):
                wp_record, wp_pinned = wp_verdict(lane, wp_id)
                if wp_pinned:
                    log_override(
                        lane,
                        None,
                        wp_record,
                        "WP_CLAIM_JSON pinned the verdict; work_package_claim.py was not consulted",
                        source="WP_CLAIM_JSON",
                    )
                if wp_record is None:
                    if not wp_pinned:
                        log_override(
                            lane,
                            None,
                            None,
                            "work-package readiness verdict unreadable — allowed (fail open)",
                            source="WP_UNREADABLE",
                        )
                    return True, (
                        f"`{lane}`: work-package readiness verdict unreadable — allowed (fail open)"
                    )
                if wp_record.get("ready") is not False:
                    return True, f"`{lane}`: work-package claim is ready — allowed"
                if reason is not None:
                    log_override(lane, None, wp_record, reason)
                    return True, (
                        f'`{lane}`: work-package not ready; DOR_OVERRIDE "{reason}" recorded'
                    )
                return False, wp_deny_reason(lane, wp_record)
            ok, why = rollup_admit(lane, repo)
            if not ok:
                return False, why
            return True, why
        if not lane.startswith(BRANCH_PREFIX):
            continue
        match = ISSUE_REF_RE.match(lane)
        if match is None:
            continue  # not a unit lane; the naming rule is `block-unissued-pr.py`'s
        if base is not None:
            target = os.path.expanduser(base)
            if not os.path.isabs(target):
                target = os.path.join(current or cwd, target)
        else:
            target = current
        repo = cap._resolve_repo(target)
        if repo is None:
            return True, f"`{lane}`: repository cannot be resolved — allowed (fail open)"
        if os.path.realpath(repo) != os.path.realpath(this_repo):
            continue  # another repository: out of scope, silently
        number = int(match.group(1))
        record, pinned = verdict(number)
        if pinned:
            # An exported DOR_VERDICT_JSON replaces board.py's verdict for every later branch
            # creation in the session. Keeping it allowed is deliberate — refusing would break
            # the documented test/emergency path the module docstring promises — but it is no
            # longer silent: it lands in the same audit trail a DOR_OVERRIDE writes to, with a
            # `source` that says which instrument was bypassed. A pin that does not parse is
            # logged too, because it fails open exactly like an unreadable verdict.
            log_override(
                lane,
                number,
                record,
                "DOR_VERDICT_JSON pinned the verdict; board.py --contract was not consulted",
                source="DOR_VERDICT_JSON",
            )
        if _discarded_pin_bytes is not None:
            # The oversized pin was discarded at the top of this call; record that board.py,
            # not the pin, decided. Consumed once so a later lane in the same command is not
            # re-audited against a pin that no longer exists.
            log_override(
                lane,
                number,
                record,
                f"DOR_VERDICT_JSON of {_discarded_pin_bytes} bytes exceeded the "
                f"{DOR_PIN_MAX_BYTES}-byte bound and was discarded; "
                "board.py --contract was consulted instead",
                source="DOR_VERDICT_JSON",
            )
            _discarded_pin_bytes = None
        if record is None:
            if not pinned:
                # A fail-open must never be invisible: an unreadable verdict admits the claim,
                # so it leaves a record like every other admitted bypass. (When pinned, the
                # DOR_VERDICT_JSON line above already records the bypass.)
                log_override(
                    lane,
                    number,
                    None,
                    "readiness verdict unreadable — allowed (fail open)",
                    source="DOR_UNREADABLE",
                )
            return True, f"`{lane}`: readiness verdict unreadable — allowed (fail open)"
        if record.get("ready") is not False:
            return True, f"`{lane}`: #{number} is ready — allowed"
        if reason is not None:
            log_override(lane, number, record, reason)
            return True, f'`{lane}`: #{number} not ready; DOR_OVERRIDE "{reason}" recorded'
        return False, deny_reason(lane, number, record)
    return True, ""


def main() -> None:
    try:
        payload = json.load(sys.stdin)
    except (json.JSONDecodeError, ValueError):
        allow()
    if not isinstance(payload, dict) or payload.get("tool_name") != "Bash":
        allow()
    command = (payload.get("tool_input") or {}).get("command") or ""
    if not isinstance(command, str):
        allow()
    cwd = payload.get("cwd") or os.getcwd()
    try:
        ok, reason = decide(command, cwd)
    except Exception as exc:  # noqa: BLE001 — a guard never blocks on its own defect
        # The guard still fails open, but never invisibly: a silent allow is the one outcome
        # this module exists to eliminate. Print the reason so a defect here is visible.
        print(
            f"block-unready-claim: internal error in the guard "
            f"({exc.__class__.__name__}: {exc}) — allowed (fail open)",
            file=sys.stderr,
        )
        allow()
    if reason:
        print(f"block-unready-claim: {reason}", file=sys.stderr)
    if ok:
        allow()
    deny(reason)


if __name__ == "__main__":
    main()
