#!/usr/bin/env python3
"""Static check: every workflow job name under `.github/workflows/` is unique.

WHY THIS FILE EXISTS
--------------------
GitHub Actions check runs and required status checks are keyed by a job's display name
(`jobs.<id>.name`, or the job id when `name:` is absent), not by workflow file. When two
workflow files define a job with the same name — `classify` in three workflows, `walk-gate`
in both `walk.yml` and `gate-evidence.yml`, `publish` in four workflows — a required-check
entry, a re-run or a log lookup is ambiguous (audit finding #3262).

The check also refuses stale references to a job that was renamed to break a collision. A
renamed job's old name may still appear legitimately as a *different* job (the required
context `walk-gate` stays in `walk.yml`), so stale-reference detection is workflow-scoped:
within the owning workflow a renamed job must no longer be defined or referenced by `needs`;
in scripts and docs a job-definition-shaped reference tied to that workflow is stale.

Usage:
    check-workflow-job-names.py                      # check the repository tree
    check-workflow-job-names.py --root DIR           # check a fixture tree
    check-workflow-job-names.py --workflows-dir DIR  # override the workflows directory
    check-workflow-job-names.py --no-stale           # uniqueness only

Exit codes:
    0  every job name is defined in exactly one workflow file and no stale reference remains
    1  duplicate job name(s) and/or stale reference(s) found (each named on stderr)
    2  usage error or unreadable workflow directory
"""

from __future__ import annotations

import argparse
import re
import sys
from dataclasses import dataclass
from pathlib import Path

# Jobs renamed to break a collision (issue #3262). The required contexts `classify`
# (ci-public.yml), `walk-gate` (walk.yml) and `web-gate` (web.yml) keep their names.
# #3281 already folded walk.yml's and web.yml's `classify` jobs into `walk-gate` / `web-gate`,
# so the live collisions renamed here are gate-evidence's `walk-gate` and the four `publish`
# jobs (the walk's `publish` is the one kept, so only the other three move; it lives in
# walk-live.yml since 2026-12-28, beside the live corpus whose pass it publishes).
RENAMES = (
    ("gate-evidence.yml", "walk-gate", "gate-evidence-walk"),
    ("design-pack-publish.yml", "publish", "design-pack-publish"),
    ("publish-record.yml", "publish", "publish-record"),
    ("release.yml", "publish", "release-publish"),
)

# Historical snapshots and recorded logs keep the names they recorded; they are not
# configuration a maintainer reads to find a live job.
SKIP_DIRS = {
    ".git",
    "node_modules",
    "target",
    "__pycache__",
    "logs",
    "units",
    "data",
}
TEXT_SUFFIXES = {".sh", ".py", ".md", ".yml", ".yaml", ".txt", ".toml"}

JOB_KEY_RE = re.compile(r"^  ([A-Za-z0-9_-]+):\s*(?:#.*)?$")
JOB_TOP_RE = re.compile(r"^  ([A-Za-z0-9_-]+):\s*$")
JOB_NAME_RE = re.compile(r"^    name:\s*(.+?)\s*(?:#.*)?$")
TOP_KEY_RE = re.compile(r"^[A-Za-z0-9_.-]+:")
COMMENT_OR_BLANK_RE = re.compile(r"^\s*(?:#.*)?$")


@dataclass(frozen=True)
class Job:
    workflow: str  # basename, e.g. walk.yml
    job_id: str
    name: str  # effective display name
    line: int


def parse_workflow(path: Path) -> list[Job]:
    """Return the jobs declared by a workflow file (indentation-based subset of YAML)."""
    lines = path.read_text(encoding="utf-8").splitlines()
    jobs: list[Job] = []
    in_jobs = False
    job_id: str | None = None
    job_line = 0
    job_name: str | None = None

    def flush() -> None:
        nonlocal job_id, job_name
        if job_id is not None:
            name = job_name if job_name else job_id
            jobs.append(Job(path.name, job_id, name, job_line))
        job_id = None
        job_name = None

    for lineno, line in enumerate(lines, 1):
        if in_jobs and TOP_KEY_RE.match(line):
            flush()
            in_jobs = False
            continue
        if not in_jobs:
            if line.rstrip() == "jobs:":
                in_jobs = True
            continue
        if COMMENT_OR_BLANK_RE.match(line):
            continue
        m = JOB_KEY_RE.match(line)
        if m:
            flush()
            job_id = m.group(1)
            job_line = lineno
            continue
        if job_id is not None:
            nm = JOB_NAME_RE.match(line)
            if nm:
                raw = nm.group(1).strip()
                if len(raw) >= 2 and raw[0] == raw[-1] and raw[0] in ("'", '"'):
                    raw = raw[1:-1]
                # A dynamic name (`${{ matrix.x }}`) is not a static check-run name; the job
                # id remains the comparable identity.
                job_name = raw if "${{" not in raw else None
    flush()
    return jobs


def read_jobs(workflows_dir: Path) -> tuple[list[Job], list[str]]:
    files = sorted(workflows_dir.glob("*.yml")) + sorted(workflows_dir.glob("*.yaml"))
    jobs: list[Job] = []
    errors: list[str] = []
    for path in files:
        try:
            jobs.extend(parse_workflow(path))
        except OSError as exc:
            errors.append(f"cannot read {path}: {exc}")
    return jobs, errors


def check_unique(jobs: list[Job]) -> list[str]:
    problems: list[str] = []
    by_name: dict[str, list[Job]] = {}
    by_id: dict[str, list[Job]] = {}
    for job in jobs:
        by_name.setdefault(job.name, []).append(job)
        by_id.setdefault(job.job_id, []).append(job)
    for name in sorted(by_name):
        hits = by_name[name]
        workflows = {j.workflow for j in hits}
        if len(workflows) > 1:
            where = ", ".join(f"{j.workflow}:{j.line} (job id {j.job_id})" for j in hits)
            problems.append(f"duplicate job name '{name}' is defined across workflows: {where}")
    for job_id in sorted(by_id):
        hits = by_id[job_id]
        workflows = {j.workflow for j in hits}
        if len(workflows) > 1 and len({j.name for j in hits}) > 1:
            # Same job id, different display names: still two workflows claiming one id.
            where = ", ".join(f"{j.workflow}:{j.line}" for j in hits)
            problems.append(f"duplicate job id '{job_id}' is defined across workflows: {where}")
    return problems


NEEDS_INLINE_RE = re.compile(r"\bneeds:\s*\[([^\]]*)\]")
NEEDS_SINGLE_RE = re.compile(r"\bneeds:\s*([A-Za-z0-9_-]+)\s*(?:#.*)?$")
JOB_REF_PATTERNS = (
    re.compile(r"\bjob_block\([^)]*[\"'](?P<name>[A-Za-z0-9_-]+)[\"']"),
    re.compile(r"\bneeds\.(?P<name>[A-Za-z0-9_-]+)"),
    re.compile(r"\bneeds\[[\"'](?P<name>[A-Za-z0-9_-]+)[\"']\]"),
)
JOB_DEF_LITERAL = re.compile(r"\^\s{2}(?P<name>[A-Za-z0-9_-]+):")


def workflow_needs_old(text: str, old: str) -> list[str]:
    """References to `old` as a job within its own workflow file."""
    refs: list[str] = []
    for lineno, line in enumerate(text.splitlines(), 1):
        for m in NEEDS_INLINE_RE.finditer(line):
            items = [item.strip().strip("'\"") for item in m.group(1).split(",")]
            if old in items:
                refs.append(f"line {lineno}: needs references '{old}'")
        m = NEEDS_SINGLE_RE.search(line)
        if m and m.group(1) == old:
            refs.append(f"line {lineno}: needs references '{old}'")
        for pattern in JOB_REF_PATTERNS[1:]:
            m = pattern.search(line)
            if m and m.group("name") == old:
                refs.append(f"line {lineno}: {m.group(0)}")
    return refs


def stale_in_workflow(workflows_dir: Path, wf: str, old: str, new: str) -> list[str]:
    path = workflows_dir / wf
    if not path.exists():
        return []
    problems: list[str] = []
    jobs = parse_workflow(path)
    ids = {j.job_id for j in jobs}
    names = {j.name for j in jobs}
    if new not in ids and new not in names:
        problems.append(f"{wf}: renamed job '{new}' is not defined")
    if old in ids:
        problems.append(f"{wf}: old colliding job '{old}' is still defined (renamed to '{new}')")
    for ref in workflow_needs_old(path.read_text(encoding="utf-8"), old):
        problems.append(f"{wf}: stale reference to renamed job '{old}' -> '{new}': {ref}")
    return problems


def iter_scan_files(root: Path):
    for sub in (".github/workflows", "scripts", "docs"):
        base = root / sub
        if not base.is_dir():
            continue
        for path in sorted(base.rglob("*")):
            if not path.is_file():
                continue
            if path.suffix not in TEXT_SUFFIXES:
                continue
            rel = path.relative_to(root)
            if any(part in SKIP_DIRS for part in rel.parts):
                continue
            # Generated evidence captures and recorded logs are historical, not references.
            if rel.parts[:2] == ("docs", "evidence") and "units" in rel.parts:
                continue
            if rel.parts[:3] == ("docs", "design", "data"):
                continue
            try:
                if path.stat().st_size > 2_000_000:
                    continue
                text = path.read_text(encoding="utf-8")
            except (OSError, UnicodeDecodeError):
                continue
            yield rel, text


# The checker and its harness legitimately hold the old names (they build fixture text).
SELF_FILES = {
    "scripts/ci/check-workflow-job-names.py",
    "scripts/ci/tests/workflow_job_names.sh",
}


def stale_references(root: Path, workflows_dir: Path) -> list[str]:
    problems: list[str] = []
    for wf, old, new in RENAMES:
        problems.extend(stale_in_workflow(workflows_dir, wf, old, new))

    # Scripts and docs only; workflow files are covered structurally above plus uniqueness.
    # A stale reference must be job-shaped and tied to the owning workflow: generic prose
    # ("the publish job") or a script filename containing `walk-gate` is not a job reference.
    for rel, text in iter_scan_files(root):
        rel_s = str(rel)
        if rel_s in SELF_FILES or rel.parts[:2] == (".github", "workflows"):
            continue
        for wf, old, new in RENAMES:
            # The workflow filename (or the workflow's own `name:` stem) ties the mention to it.
            stem = wf.removesuffix(".yml")
            mentions_wf = wf in text or f"workflows/{stem}" in text
            if old == "walk-gate":
                # Not a generic word: require the workflow and job on the same line.
                old_token = re.compile(r"(?<![A-Za-z0-9_-])walk-gate(?![A-Za-z0-9_-])")
                for lineno, line in enumerate(text.splitlines(), 1):
                    if old_token.search(line) and re.search(r"gate-evidence(?:\.yml|\b)", line):
                        problems.append(
                            f"{rel_s}:{lineno}: stale reference to renamed job '{old}' in "
                            f"{wf} (now '{new}')"
                        )
                continue
            if not mentions_wf:
                continue
            old_token = re.compile(rf"(?<![A-Za-z0-9_-]){re.escape(old)}(?![A-Za-z0-9_-])")
            for lineno, line in enumerate(text.splitlines(), 1):
                stale = False
                m = JOB_DEF_LITERAL.search(line)
                if m and m.group("name") == old:
                    stale = True
                for pattern in JOB_REF_PATTERNS:
                    m = pattern.search(line)
                    if m and m.group("name") == old:
                        stale = True
                if re.search(r"\bneeds:\s*\[", line) and old_token.search(line):
                    stale = True
                if stale:
                    problems.append(
                        f"{rel_s}:{lineno}: stale reference to renamed job '{old}' in {wf} "
                        f"(now '{new}')"
                    )
    return problems


def main(argv: list[str]) -> int:
    default_root = Path(__file__).resolve().parents[2]
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--root", type=Path, default=default_root)
    parser.add_argument("--workflows-dir", type=Path, default=None)
    parser.add_argument("--no-stale", action="store_true")
    args = parser.parse_args(argv)

    root = args.root.resolve()
    workflows_dir = (args.workflows_dir or (root / ".github" / "workflows")).resolve()
    if not workflows_dir.is_dir():
        print(f"ERROR: workflow directory not found: {workflows_dir}", file=sys.stderr)
        return 2
    jobs, errors = read_jobs(workflows_dir)
    if errors:
        for error in errors:
            print(f"ERROR: {error}", file=sys.stderr)
        return 2
    if not jobs:
        print(f"ERROR: no jobs found under {workflows_dir}", file=sys.stderr)
        return 2

    problems = check_unique(jobs)
    if not args.no_stale:
        problems.extend(stale_references(root, workflows_dir))

    if problems:
        for problem in problems:
            print(f"FAIL: {problem}", file=sys.stderr)
        return 1

    for job in sorted(jobs, key=lambda j: (j.name, j.workflow)):
        print(f"{job.name}\t{job.workflow}")
    print(
        f"ok: {len(jobs)} job names across "
        f"{len({j.workflow for j in jobs})} workflow files, each defined exactly once"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
