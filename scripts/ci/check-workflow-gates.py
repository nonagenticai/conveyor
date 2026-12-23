#!/usr/bin/env python3
"""check-workflow-gates.py — static check for the workflow gate inventory (#3251).

Every workflow file under `.github/workflows/` must have one entry in
`scripts/ci/workflow_gates.json` with:
  - class: `required-gate`, `pr-path-non-required` or `non-pr-event`
  - a one-line reason
  - required_contexts: the required status-check contexts the workflow produces
    (non-empty for `required-gate`, empty/absent for the other classes)

For every `required-gate` entry the named contexts are confirmed to be actual job keys
in that workflow file. For a workflow carrying an `aggregator` entry (ci-public.yml's
`checks` job), every aggregator `needs` entry must be a real job key, and every required
context that is not listed in `standalone_contexts` must appear in the aggregator
`needs` list.

Offline only: this script reads local files, makes no network or GitHub call, and writes
nothing. `--print-required <context>` prints the owner's required-check configuration
command on stdout and exits 0 without calling `gh`.

Usage:
  python3 scripts/ci/check-workflow-gates.py --check [--root DIR]
  python3 scripts/ci/check-workflow-gates.py --print-required <context> [--root DIR]

Exit codes: 0 pass, 1 gap or unknown context, 2 usage.
"""

from __future__ import annotations

import argparse
import json
import re
import sys
from pathlib import Path

REPO_ROOT = Path(__file__).resolve().parents[2]
VALID_CLASSES = ("required-gate", "pr-path-non-required", "non-pr-event")
JOB_KEY_RE = re.compile(r"^  ([A-Za-z_][A-Za-z0-9_-]*):\s*(?:#.*)?$")
JOBS_LINE_RE = re.compile(r"^jobs:\s*(?:#.*)?$")


class Failure(Exception):
    """Inventory or workflow gap; the message is the user-facing failure line."""


def strip_comment(text: str) -> str:
    """Strip an unquoted trailing YAML comment."""
    quote = None
    for index, char in enumerate(text):
        if quote:
            if char == quote:
                quote = None
        elif char in ("'", '"'):
            quote = char
        elif char == "#" and (index == 0 or text[index - 1].isspace()):
            return text[:index].rstrip()
    return text.rstrip()


def parse_jobs(text: str) -> dict[str, list[str]]:
    """Return {job_key: job block lines} from a workflow's `jobs:` mapping."""
    jobs: dict[str, list[str]] = {}
    in_jobs = False
    current: str | None = None
    for line in text.splitlines():
        if not in_jobs:
            if JOBS_LINE_RE.match(line):
                in_jobs = True
            continue
        if line and not line[0].isspace() and not line.lstrip().startswith("#"):
            break  # next top-level mapping key ends `jobs:`
        match = JOB_KEY_RE.match(line)
        if match:
            current = match.group(1)
            jobs[current] = []
            continue
        if current is not None:
            jobs[current].append(line)
    return jobs


def parse_needs(block: list[str]) -> list[str] | None:
    """Return the `needs:` list of one job block, or None when the job has no needs."""
    for index, line in enumerate(block):
        match = re.match(r"^\s+needs:\s*(.*)$", line)
        if not match:
            continue
        rest = strip_comment(match.group(1)).strip()
        if rest.startswith("["):
            end = rest.find("]")
            inner = rest[1:end] if end != -1 else rest[1:]
            return [item.strip().strip("'\"") for item in inner.split(",") if item.strip()]
        if rest and rest not in ("|", ">", "|-", ">-", "|+", ">+"):
            return [rest.strip("'\"")]
        needs: list[str] = []
        for follow in block[index + 1 :]:
            item = re.match(r"^\s*-\s*(.+?)\s*$", follow)
            if not item:
                if follow.strip() and not follow.lstrip().startswith("#"):
                    break
                continue
            needs.append(strip_comment(item.group(1)).strip().strip("'\""))
        return needs
    return None


def load_inventory(path: Path) -> dict:
    if not path.is_file():
        raise Failure(f"inventory file is missing: {path}")
    try:
        doc = json.loads(path.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as exc:
        raise Failure(f"inventory file is not valid JSON: {path}: {exc}") from exc
    if not isinstance(doc, dict) or not isinstance(doc.get("workflows"), dict):
        raise Failure("inventory must be a JSON object with a `workflows` mapping")
    return doc["workflows"]


def check_entry(name: str, entry: object) -> list[str]:
    """Validate one inventory entry's shape; append problems to a list."""
    errors: list[str] = []
    if not isinstance(entry, dict):
        return [f"{name}: inventory entry must be an object"]
    cls = entry.get("class")
    if cls not in VALID_CLASSES:
        errors.append(
            f"{name}: invalid class {cls!r} (expected one of {', '.join(VALID_CLASSES)})"
        )
    reason = entry.get("reason")
    if not isinstance(reason, str) or not reason.strip():
        errors.append(f"{name}: missing one-line reason")
    elif "\n" in reason.strip() or "\r" in reason:
        errors.append(f"{name}: reason must be a single line")
    contexts = entry.get("required_contexts")
    if contexts is None:
        contexts = []
    if not isinstance(contexts, list) or any(not isinstance(c, str) or not c.strip() for c in contexts):
        errors.append(f"{name}: required_contexts must be a list of non-empty strings")
        contexts = []
    if cls == "required-gate" and not contexts:
        errors.append(f"{name}: required-gate entry must name at least one required context")
    if cls in ("pr-path-non-required", "non-pr-event") and contexts:
        errors.append(f"{name}: class {cls} must not declare required contexts")
    duplicate = sorted({c for c in contexts if contexts.count(c) > 1})
    if duplicate:
        errors.append(f"{name}: duplicate required contexts: {', '.join(duplicate)}")
    return errors


def check_tree(root: Path, inventory_path: Path, workflows_dir: Path) -> tuple[list[str], int, dict]:
    """Validate inventory against the workflow tree; return (errors, required_count, inventory)."""
    errors: list[str] = []
    try:
        inventory = load_inventory(inventory_path)
    except Failure as exc:
        return [str(exc)], 0, {}

    actual = sorted(
        path.name
        for path in workflows_dir.iterdir()
        if path.is_file() and path.suffix in (".yml", ".yaml")
    ) if workflows_dir.is_dir() else []
    if not actual and not workflows_dir.is_dir():
        errors.append(f"workflow directory is missing: {workflows_dir}")

    for name in actual:
        if name not in inventory:
            errors.append(f"unclassified workflow file: .github/workflows/{name} has no inventory entry")
    for name in sorted(inventory):
        if name not in actual:
            errors.append(f"inventory entry names a missing workflow file: {name}")

    required_count = 0
    for name in sorted(inventory):
        entry = inventory[name]
        entry_errors = check_entry(name, entry)
        errors.extend(entry_errors)
        if not isinstance(entry, dict):
            continue
        if entry.get("class") != "required-gate":
            continue
        contexts = entry.get("required_contexts")
        if not isinstance(contexts, list) or any(not isinstance(c, str) for c in contexts):
            continue
        if name not in actual:
            continue
        workflow_path = workflows_dir / name
        try:
            text = workflow_path.read_text(encoding="utf-8")
        except OSError as exc:
            errors.append(f"{name}: cannot read workflow file: {exc}")
            continue
        jobs = parse_jobs(text)
        if not jobs:
            errors.append(f"{name}: workflow declares no job keys under `jobs:`")
            continue
        for context in contexts:
            required_count += 1
            if context not in jobs:
                errors.append(
                    f"{name}: required context '{context}' is not a job key in {name}"
                )

        aggregator = entry.get("aggregator")
        if name == "ci-public.yml" and not isinstance(aggregator, dict):
            errors.append(f"{name}: required-gate entry must declare the `checks` aggregator")
        if isinstance(aggregator, dict):
            job_name = aggregator.get("job")
            if not isinstance(job_name, str) or job_name not in jobs:
                errors.append(f"{name}: aggregator job '{job_name}' is not a job key in {name}")
                continue
            needs = parse_needs(jobs[job_name])
            if needs is None:
                errors.append(f"{name}: aggregator job '{job_name}' declares no `needs:` list")
                continue
            for need in needs:
                if need not in jobs:
                    errors.append(
                        f"{name}: aggregator job '{job_name}' needs unknown job '{need}'"
                    )
            standalone = aggregator.get("standalone_contexts", [])
            if not isinstance(standalone, list):
                errors.append(f"{name}: aggregator standalone_contexts must be a list")
                standalone = []
            for context in contexts:
                if context in standalone:
                    continue
                if context not in needs:
                    errors.append(
                        f"{name}: required context '{context}' is absent from the "
                        f"'{job_name}' aggregator needs list"
                    )
    return errors, required_count, inventory


def print_required(inventory: dict, context: str, repo: str) -> str:
    """Render the owner's required-check configuration command; no network call."""
    ordered: list[str] = []
    for name in sorted(inventory):
        entry = inventory[name]
        if not isinstance(entry, dict) or entry.get("class") != "required-gate":
            continue
        contexts = entry.get("required_contexts")
        if not isinstance(contexts, list):
            continue
        for item in contexts:
            if isinstance(item, str) and item not in ordered:
                ordered.append(item)
    if context not in ordered:
        raise Failure(
            f"context '{context}' is not a declared required context in the inventory "
            f"(declared: {', '.join(ordered) if ordered else 'none'})"
        )
    parts = [
        "gh api --method PATCH",
        f"repos/{repo}/branches/main/protection/required_status_checks",
        "-H 'Accept: application/vnd.github+json'",
        "-f 'strict=true'",
    ]
    parts.extend(f"-f 'contexts[]={item}'" for item in ordered)
    return " ".join(parts)


def main(argv: list[str]) -> int:
    parser = argparse.ArgumentParser(
        description="Check the workflow gate inventory against .github/workflows/."
    )
    parser.add_argument("--check", action="store_true", help="validate inventory against workflows")
    parser.add_argument("--root", type=Path, default=REPO_ROOT, help="repository or fixture root")
    parser.add_argument("--inventory", type=Path, default=None, help="inventory JSON path")
    parser.add_argument(
        "--workflows-dir", type=Path, default=None, help="workflow directory path"
    )
    parser.add_argument(
        "--print-required",
        metavar="CONTEXT",
        default=None,
        help="print the required-check configuration command for CONTEXT and exit (no network)",
    )
    parser.add_argument(
        "--repo", default="nonagenticai/conveyor", help="GitHub repository slug for the printed command"
    )
    args = parser.parse_args(argv)

    root = args.root.resolve()
    inventory_path = args.inventory or (root / "scripts" / "ci" / "workflow_gates.json")
    workflows_dir = args.workflows_dir or (root / ".github" / "workflows")

    errors, required_count, inventory = check_tree(root, inventory_path, workflows_dir)
    if errors:
        for error in errors:
            print(f"FAIL: {error}")
        return 1

    if args.print_required is not None:
        try:
            print(print_required(inventory, args.print_required, args.repo))
        except Failure as exc:
            print(f"FAIL: {exc}")
            return 1
        return 0

    workflow_count = len(inventory)
    gating = sum(
        1
        for entry in inventory.values()
        if isinstance(entry, dict) and entry.get("class") == "required-gate"
    )
    print(
        f"ok: {workflow_count} workflow files classified; "
        f"{required_count} required contexts verified across {gating} gating workflows"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
