#!/usr/bin/env python3
"""Ensure every tranche and every project has its ADR 0044 branch.

    main  <-  tranche/<n>-<slug>  <-  project/<KEY>  <-  wp/<project-key>-<wp8>-<slug>

The programme record is the authority for which tranches exist and which tranche a project
belongs to (`docs/plans/hierarchical-branch-merge-ci.md` §2, ADR 0044). This tool reads the
rendered snapshot (`docs/design/data`: `msp.json` + `programme.json`) and the A3 remediation
plan (`docs/plans/architecture/a3-remediation-plan.json`) as a union, so a tranche or project
present in either record gets its branch, and compares the desired branch set with the remote
heads.

With `--apply` it pushes the missing branches: a tranche branch from main, a project branch
from its tranche branch. A project with no tranche in either record is reported as a
`project_no_tranche` gap and gets no branch — the model has no base to cut it from.

CLI:
    ensure_branch_hierarchy.py --check [--refs FILE] [--json]
    ensure_branch_hierarchy.py [--dry-run] [--json]
    ensure_branch_hierarchy.py --apply [--remote origin] [--base-ref refs/heads/main] [--json]

`--refs FILE` reads a `git ls-remote --heads` listing (``<sha>\\trefs/heads/<name>``) instead of
calling git, so the harness runs offline. `--record` overrides the snapshot directory and
`--plan` the A3 plan path.

Exit codes: 0 all present / applied; 1 branches missing (--check) or a push failed; 2 unreadable
input or usage error.
"""

from __future__ import annotations

import argparse
import json
import re
import subprocess
import sys
from pathlib import Path
from typing import Any

SCHEMA = "branch-hierarchy-ensure/v1"
DEFAULT_SNAPSHOT = Path("docs/design/data")
DEFAULT_PLAN = Path("docs/plans/architecture/a3-remediation-plan.json")


def slugify(name: str) -> str:
    """A lowercase `[a-z0-9-]` slug for a tranche name (`Tranche 2` -> `tranche-2`)."""
    slug = re.sub(r"[^a-z0-9]+", "-", (name or "").lower()).strip("-")
    return slug or "tranche"


def _read_json(path: Path) -> Any:
    return json.loads(path.read_text(encoding="utf-8"))


def load_record(snapshot: Path, plan: Path) -> dict[str, Any]:
    """The union of the snapshot and the A3 plan: tranches by number, projects by key.

    Returns {"tranches": {n: name}, "projects": {key: tranche-or-None}}. A snapshot directory
    without `msp.json`/`programme.json` contributes nothing; a missing plan contributes nothing;
    both missing is an unreadable input (ValueError).
    """
    tranches: dict[int, str] = {}
    projects: dict[str, int | None] = {}
    sources = 0
    msp_path, programme_path = snapshot / "msp.json", snapshot / "programme.json"
    if msp_path.is_file() or programme_path.is_file():
        sources += 1
        if msp_path.is_file():
            msp = _read_json(msp_path)
            for row in msp.get("tranches") or []:
                number = row.get("number")
                if number is None:
                    continue
                tranches[int(number)] = str(row.get("name") or f"Tranche {number}")
        if programme_path.is_file():
            programme = _read_json(programme_path)
            for row in programme.get("projects") or []:
                key = row.get("key")
                if not key:
                    continue
                tranche = (row.get("meta") or {}).get("tranche")
                projects[str(key)] = int(tranche) if tranche is not None else None
    if plan.is_file():
        sources += 1
        doc = _read_json(plan)
        for row in doc.get("tranches") or []:
            number = row.get("number")
            if number is None:
                continue
            tranches[int(number)] = str(row.get("name") or f"Tranche {number}")
        for row in doc.get("projects") or []:
            key = row.get("key")
            if not key:
                continue
            tranche = row.get("tranche")
            if tranche is None:
                projects.setdefault(str(key), None)
            else:
                projects[str(key)] = int(tranche)
    if sources == 0:
        raise ValueError(
            f"no record found: neither {snapshot}/msp.json, {snapshot}/programme.json nor {plan}"
        )
    return {"tranches": tranches, "projects": projects}


def tranche_ref(number: int, name: str) -> str:
    return f"tranche/{number}-{slugify(name)}"


def desired_branches(record: dict[str, Any], base_ref: str = "main") -> dict[str, Any]:
    """The branch set the record requires: {branches: [...], gaps: [...]}."""
    tranches: dict[int, str] = record["tranches"]
    branches: list[dict[str, Any]] = []
    refs_by_number: dict[int, str] = {}
    for number in sorted(tranches):
        ref = tranche_ref(number, tranches[number])
        refs_by_number[number] = ref
        branches.append(
            {
                "ref": ref,
                "kind": "tranche",
                "number": number,
                "base_ref": base_ref,
            }
        )
    gaps: list[dict[str, Any]] = []
    for key in sorted(record["projects"]):
        tranche = record["projects"][key]
        if tranche is None or tranche not in refs_by_number:
            gaps.append(
                {
                    "code": "project_no_tranche",
                    "project": key,
                    "message": f"project {key} has no tranche in the record; no project branch",
                }
            )
            continue
        branches.append(
            {
                "ref": f"project/{key}",
                "kind": "project",
                "project": key,
                "tranche": tranche,
                "base_ref": refs_by_number[tranche],
            }
        )
    return {"branches": branches, "gaps": gaps}


def parse_refs(text: str) -> dict[str, str]:
    """`git ls-remote --heads` output -> {branch name: sha} (the `refs/heads/` prefix stripped)."""
    refs: dict[str, str] = {}
    for line in text.splitlines():
        parts = line.split()
        if len(parts) == 2 and parts[1].startswith("refs/heads/"):
            refs[parts[1][len("refs/heads/") :]] = parts[0]
    return refs


_TOKEN_URL_RE = re.compile(r"https://[^@\s]*@github\.com")


def _scrub(text: str) -> str:
    """Never echo a credential URL in an error message."""
    return _TOKEN_URL_RE.sub("https://github.com", text or "")


def list_refs(remote: str, refs_file: Path | None) -> dict[str, str]:
    if refs_file is not None:
        return parse_refs(refs_file.read_text(encoding="utf-8"))
    proc = subprocess.run(
        ["git", "ls-remote", "--heads", remote], capture_output=True, text=True, check=False
    )
    if proc.returncode != 0:
        raise ValueError(f"git ls-remote --heads failed: {_scrub(proc.stderr.strip())}")
    return parse_refs(proc.stdout)


def plan_missing(
    desired: list[dict[str, Any]], refs: dict[str, str]
) -> list[dict[str, Any]]:
    """The desired branches absent from the remote refs (their base ref's sha included)."""
    missing: list[dict[str, Any]] = []
    for entry in desired:
        if entry["ref"] in refs:
            continue
        base = entry["base_ref"]
        missing.append({**entry, "base_sha": refs.get(base)})
    return missing


def apply_missing(
    missing: list[dict[str, Any]], refs: dict[str, str], remote: str
) -> tuple[list[str], list[str]]:
    """Push the missing branches in order (tranche before project). Returns (applied, failed)."""
    applied: list[str] = []
    failed: list[str] = []
    ordered = sorted(missing, key=lambda e: 0 if e["kind"] == "tranche" else 1)
    for entry in ordered:
        base = entry["base_ref"]
        sha = entry.get("base_sha") or refs.get(base)
        if not sha:
            failed.append(f"{entry['ref']}: base {base} has no remote sha")
            continue
        proc = subprocess.run(
            ["git", "push", remote, f"{sha}:refs/heads/{entry['ref']}"],
            capture_output=True,
            text=True,
            check=False,
        )
        if proc.returncode == 0:
            applied.append(entry["ref"])
            refs[entry["ref"]] = sha
        else:
            failed.append(f"{entry['ref']}: {_scrub((proc.stderr or proc.stdout).strip())[-200:]}")
    return applied, failed


def _print(payload: dict[str, Any], as_json: bool) -> None:
    if as_json:
        print(json.dumps(payload, indent=1, sort_keys=True))
        return
    for entry in payload["branches"]:
        print(f"desired {entry['ref']} <- {entry['base_ref']}")
    for ref in payload["missing"]:
        print(f"missing {ref}")
    for ref in payload["applied"]:
        print(f"created {ref}")
    for gap in payload["gaps"]:
        print(f"gap {gap['code']}: {gap['message']}")
    print(
        f"branch-hierarchy: {len(payload['branches'])} desired, "
        f"{len(payload['missing'])} missing, {len(payload['applied'])} created, "
        f"{len(payload['gaps'])} gap(s)"
    )


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--record", metavar="DIR", default=str(DEFAULT_SNAPSHOT))
    parser.add_argument("--plan", metavar="PATH", default=str(DEFAULT_PLAN))
    parser.add_argument("--remote", default="origin")
    parser.add_argument("--base-ref", default="main", help="branch name (default main)")
    parser.add_argument("--refs", metavar="FILE", help="ls-remote listing instead of git")
    parser.add_argument("--check", action="store_true", help="exit 1 when a branch is missing")
    parser.add_argument("--apply", action="store_true", help="push the missing branches")
    parser.add_argument("--json", action="store_true")
    args = parser.parse_args(argv)
    if args.check and args.apply:
        print("ensure_branch_hierarchy: --check and --apply are exclusive", file=sys.stderr)
        return 2
    try:
        record = load_record(Path(args.record), Path(args.plan))
        refs = list_refs(args.remote, Path(args.refs) if args.refs else None)
    except (OSError, ValueError, json.JSONDecodeError) as error:
        print(f"ensure_branch_hierarchy: {error}", file=sys.stderr)
        return 2
    desired = desired_branches(record, args.base_ref)
    missing = plan_missing(desired["branches"], refs)
    applied: list[str] = []
    failed: list[str] = []
    if args.apply and missing:
        applied, failed = apply_missing(missing, refs, args.remote)
    payload = {
        "schema": SCHEMA,
        "branches": desired["branches"],
        "missing": [entry["ref"] for entry in missing],
        "applied": applied,
        "failed": failed,
        "gaps": desired["gaps"],
    }
    _print(payload, args.json)
    if failed:
        for line in failed:
            print(f"ensure_branch_hierarchy: push failed: {line}", file=sys.stderr)
        return 1
    if args.apply:
        return 0
    if args.check:
        return 1 if missing else 0
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
