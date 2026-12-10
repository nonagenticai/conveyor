#!/usr/bin/env python3
"""#2098 seed-catalogue checks — stdlib only.

PyYAML is deliberately NOT used: it is not installed in this environment and this
script must run with the system interpreter on a bare checkout.

Modes (exactly these, one required):
  --ledger v1-s13-1      the findings row's resolved_by names a commit, tests and evidence
  --map-decisions        S13 §10 Q1-Q3 carry a dated decision id, not a plan default
  --sandbox              the absent live sandbox proof is carried by a tracked decision
  --procedure-defaults   S11 §10 records the zero seed and §7 records the gate receipt
  --plan-drift           S11 §7 refusal codes and migration references match the tree
  --decisions            S11 §10 records the S15 arm and the Tranche 6 authorisation

Every mode exits 0 on the current tree, or non-zero naming the gap.  Set
SEED_CHECK_ROOT=<dir> to point the checks at a fixture instead of the repo root.
Set SEED_CHECK_SELFTEST=1 to make the mode build its own bad fixture, prove the
check refuses it, and exit 0 (the self-test used by the slice's harness).
"""

from __future__ import annotations

import argparse
import json
import os
import re
import subprocess
import sys
import tempfile
from pathlib import Path

MODE_NAMES = {
    "ledger": "ledger",
    "map": "map-decisions",
    "sandbox": "sandbox",
    "defaults": "procedure-defaults",
    "drift": "plan-drift",
    "decisions": "decisions",
}


class Gap(Exception):
    """A check refused the tree; the message names the gap."""


def repo_root() -> Path:
    override = os.environ.get("SEED_CHECK_ROOT")
    if override:
        return Path(override).resolve()
    return Path(__file__).resolve().parents[2]


def read(root: Path, rel: str) -> str:
    path = root / rel
    if not path.is_file():
        raise Gap(f"{rel} is missing under {root}")
    return path.read_text(encoding="utf-8", errors="replace")


def section(text: str, start: str, stop: str) -> str:
    match = re.search(start, text, re.MULTILINE)
    if not match:
        raise Gap(f"heading matching {start!r} is absent")
    rest = text[match.end():]
    end = re.search(stop, rest, re.MULTILINE)
    return rest[: end.start()] if end else rest


def find_id(obj, ident: str):
    if isinstance(obj, dict):
        if obj.get("id") == ident or obj.get("finding_id") == ident:
            return obj
        for value in obj.values():
            found = find_id(value, ident)
            if found:
                return found
    elif isinstance(obj, list):
        for value in obj:
            found = find_id(value, ident)
            if found:
                return found
    return None


def _load_json(root: Path, rel: str):
    try:
        return json.loads(read(root, rel))
    except json.JSONDecodeError as exc:
        raise Gap(f"{rel} is not valid JSON: {exc}") from exc


# ---------------------------------------------------------------- ledger


def check_ledger(root: Path, ident: str) -> None:
    if ident != "v1-s13-1":
        raise Gap(f"only the v1-s13-1 row is defined by this slice, not {ident!r}")
    data = _load_json(root, "docs/evidence/v1-conformance-findings.json")
    row = find_id(data, ident)
    if row is None:
        raise Gap(f"docs/evidence/v1-conformance-findings.json has no {ident} row")
    backed = row.get("resolved_by") or {}
    problems = []
    commit = str(backed.get("commit") or "").strip()
    if not re.fullmatch(r"[0-9a-f]{7,40}", commit):
        problems.append("resolved_by.commit")
    tests = str(backed.get("test") or "").strip()
    if "::" not in tests:
        problems.append("resolved_by.test (expected path::test)")
    evidence = str(backed.get("evidence") or "").strip()
    if not evidence:
        problems.append("resolved_by.evidence")
    if problems:
        raise Gap(f"{ident} resolved_by lacks " + ", ".join(problems))
    entries = [part.strip() for part in tests.split(",") if part.strip()]
    for entry in entries:
        rel, _, fn = entry.partition("::")
        if not fn:
            raise Gap(f"{ident} resolved_by.test entry {entry!r} is not path::test")
        source = root / rel
        if not source.is_file():
            raise Gap(f"{ident} names a test file that is absent: {rel}")
        if not re.search(r"fn\s+" + re.escape(fn) + r"\s*\(", source.read_text(encoding="utf-8", errors="replace")):
            raise Gap(f"{ident} names a test function that is absent: {rel}::{fn}")
    if not (root / evidence).is_file():
        tokens = re.findall(r"(?<![\w/])((?:docs|seed|crates|apps|migrations)/[A-Za-z0-9_./-]+)", evidence)
        tokens = [token.rstrip(".;,") for token in tokens]
        existing = [token for token in tokens if (root / token).is_file()]
        if not existing:
            raise Gap(f"{ident} resolved_by.evidence names no repository path that exists: {evidence[:160]!r}")
    print(
        f"{ident} backed: commit {commit[:10]}, {len(entries)} tests "
        f"({', '.join(e.partition('::')[2] for e in entries)}), evidence {evidence}"
    )


# ------------------------------------------------------------ map decisions


def check_map_decisions(root: Path) -> None:
    text = read(root, "docs/plans/slices/S13-n8n-engine.md")
    open_questions = section(text, r"^## 10\.", r"^## ")
    parts = re.split(r"(?m)^\d+\.\s", open_questions)
    questions = [part for part in parts[1:] if part.strip()]
    if len(questions) < 3:
        raise Gap("S13 §10 no longer carries the three map/laya open questions")
    topics = [
        ("map live-status source", r"live status"),
        ("laya request shape", r"[Ll]aya"),
        ("tenant map node", r"map node"),
    ]
    ids = []
    for index, (topic, pattern) in enumerate(topics, start=1):
        block = questions[index - 1]
        if not re.search(pattern, block):
            raise Gap(f"S13 §10 question {index} no longer asks about the {topic}")
        decision = re.search(r"Decision \(2026-12-10\) — (D-CAT-\d+)", block)
        if not decision:
            raise Gap(
                f"S13 §10 question {index} ({topic}) still carries a plan default: "
                "no 'Decision (2026-12-10) — D-CAT-N' line"
            )
        ids.append(decision.group(1))
    if len(set(ids)) != 3:
        raise Gap(f"S13 §10 must carry three distinct decision ids, found {ids}")
    print(f"map decisions recorded: {', '.join(ids)} ({', '.join(t for t, _ in topics)})")


# ---------------------------------------------------------------- sandbox


def check_sandbox(root: Path) -> None:
    adr = read(root, "docs/decisions/0033-seed-catalogue-decisions.md")
    if "SEED.9" not in adr or "v1-s17-1" not in adr:
        raise Gap(
            "the absent live sandbox proof carries no tracked issue or decision "
            "(SEED.9 and v1-s17-1 are absent from docs/decisions/0033-seed-catalogue-decisions.md)"
        )
    live = root / "apps/server/tests/sandbox_live.rs"
    if live.is_file():
        source = live.read_text(encoding="utf-8", errors="replace")
        if "#[ignore]" not in source:
            raise Gap(
                "apps/server/tests/sandbox_live.rs exists and is not #[ignore]-gated; "
                "the sandbox gap may now be met — re-decide it, do not carry it"
            )
        if "SANDBOX_LIVE_IMAGE" not in source:
            raise Gap("apps/server/tests/sandbox_live.rs does not name its live prerequisite SANDBOX_LIVE_IMAGE")
        state = "test exists but is deployment-gated #[ignore]; no live run is claimed"
    else:
        state = "no sandbox_live test at this baseline"
    evidence_dir = root / "docs/evidence/seed-workflows"
    if evidence_dir.is_dir():
        for receipt in evidence_dir.glob("sandbox-live*"):
            body = receipt.read_text(encoding="utf-8", errors="replace")
            if '"exit": 0' in body or '"exit":0' in body:
                raise Gap(f"a sandbox live receipt exists ({receipt.name}); the gap is met — re-decide it")
    print(f"sandbox gap carried: v1-s17-1 + ADR 0030 D-SEED-2 ({state})")


# --------------------------------------------------- procedure defaults


def check_procedure_defaults(root: Path) -> None:
    text = read(root, "docs/plans/slices/S11-procedures.md")
    open_questions = section(text, r"^## 10\.", r"^## ")
    zero = re.search(r"Decision \(2026-12-10\) — (D-PROC-1)\b.*", open_questions)
    if not zero or "zero" not in zero.group(0) or "2026-11-09" not in zero.group(0):
        raise Gap(
            "S11 §10 does not record the zero default procedure seed: "
            "expected 'Decision (2026-12-10) — D-PROC-1' naming zero and George 2026-11-09"
        )
    gate = section(text, r"^## 7\.", r"^## 8\.")
    decision = re.search(r"Decision \(2026-12-10\) — (D-PROC-2)\b", gate)
    if not decision:
        raise Gap("S11 §7 carries no 'Decision (2026-12-10) — D-PROC-2' line for the two-process gate")
    receipt = re.search(r"executed receipt:\s*(\S+)\s*\(exit\s+(\d+)\)", gate)
    if not receipt:
        raise Gap(
            "the S11 §7 two-process gate has no execution receipt "
            "(D-PROC-2; tracked by S11-R1 in docs/evidence/register-1483-apply.jsonl:36)"
        )
    path, code = receipt.group(1), receipt.group(2)
    if not (root / path).is_file():
        raise Gap(f"D-PROC-2 names an execution receipt that is absent: {path}")
    if code != "0":
        raise Gap(f"D-PROC-2's execution receipt {path} records exit {code}, not 0")
    print(f"procedure defaults: zero seed recorded (D-PROC-1); §7 gate executed, receipt {path} (exit 0)")


# ------------------------------------------------------------- plan drift


def check_plan_drift(root: Path) -> None:
    text = read(root, "docs/plans/slices/S11-procedures.md")
    gate = section(text, r"^## 7\.", r"^## 8\.")
    codes = sorted(set(re.findall(r"\bprocess\.[a-z][a-z0-9_]*", gate)))
    if not codes:
        raise Gap("S11 §7 names no process.* refusal codes")
    search_roots = [str(root / "crates"), str(root / "apps")]
    for code in codes:
        found = subprocess.run(
            ["grep", "-rq", "--include=*.rs", code, *search_roots],
            stdout=subprocess.DEVNULL,
            stderr=subprocess.DEVNULL,
        )
        if found.returncode != 0:
            raise Gap(f"S11 §7 refusal code {code} does not appear in the tree (crates/ or apps/)")
    migrations = sorted(set(re.findall(r"migrations/[0-9]{4}_[a-z0-9_]+\.sql", text)))
    for migration in migrations:
        if not (root / migration).is_file():
            raise Gap(f"the plan's migration reference {migration} is absent from the tree")
    print(f"plan drift: 0 ({len(codes)} refusal codes, {len(migrations)} migration references)")


# -------------------------------------------------------------- decisions


def check_decisions(root: Path) -> None:
    text = read(root, "docs/plans/slices/S11-procedures.md")
    open_questions = section(text, r"^## 10\.", r"^## ")
    items = re.split(r"(?m)^\d+\.\s", open_questions)[1:]
    required = [
        ("D-PROC-3", r"executor[- ]scoping", "the S15 executor-scoping arm"),
        ("D-PROC-4", r"[Tt]ranche 6", "Tranche 6's authorisation"),
    ]
    ids = []
    for ident, pattern, label in required:
        item = next((part for part in items if f"Decision (2026-12-10) — {ident}" in part), None)
        if item is None:
            raise Gap(f"S11 §10 does not record {label}: expected 'Decision (2026-12-10) — {ident}'")
        if not re.search(pattern, item):
            raise Gap(f"{ident} does not name {label}")
        ids.append(ident)
    print(f"decisions recorded: {', '.join(ids)} (S15 executor-scoping arm; Tranche 6 authorisation)")


CHECKS = {
    "ledger": check_ledger,
    "map": check_map_decisions,
    "sandbox": check_sandbox,
    "defaults": check_procedure_defaults,
    "drift": check_plan_drift,
    "decisions": check_decisions,
}

# ---------------------------------------------------------------- self-tests


def build_fixture(mode: str, root: Path) -> None:
    def write(rel: str, body: str) -> None:
        path = root / rel
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text(body, encoding="utf-8")

    if mode == "ledger":
        write(
            "docs/evidence/v1-conformance-findings.json",
            json.dumps(
                [
                    {
                        "id": "v1-s13-1",
                        "resolved_by": {
                            "commit": "abc1234",
                            "test": "crates/store/tests/process_seed.rs::the_workflows_catalogue_loads",
                            "evidence": "",
                        },
                    }
                ]
            ),
        )
    elif mode == "map":
        write(
            "docs/plans/slices/S13-n8n-engine.md",
            "# S13\n\n## 10. Open questions\n\n"
            "1. Does a map node carry the process's live status? **Default:** derive per card.\n"
            "2. Laya's request shape is not pinned; the first live call pins it.\n"
            "3. Does a tenant-authored process need its own map node? **Default:** both.\n",
        )
    elif mode == "sandbox":
        write("docs/decisions/0033-seed-catalogue-decisions.md", "# an unrelated ADR\n")
    elif mode == "defaults":
        write(
            "docs/plans/slices/S11-procedures.md",
            "# S11\n\n## 7. Gate\n\n## 8. Traps\n\n## 10. Open questions\n\n"
            "1. Rejected gate? **Default:** fail.\n",
        )
    elif mode == "drift":
        write(
            "docs/plans/slices/S11-procedures.md",
            "# S11\n\n## 7. Gate\n\n- unknown action returns 422 `process.bogus_code`.\n\n## 8. Traps\n",
        )
    elif mode == "decisions":
        write(
            "docs/plans/slices/S11-procedures.md",
            "# S11\n\n## 10. Open questions\n\n"
            "**Decision (2026-12-10) — D-PROC-1:** zero.\n",
        )
    else:  # pragma: no cover
        raise AssertionError(mode)


def self_test(mode: str) -> int:
    with tempfile.TemporaryDirectory(prefix=f"seed-check-{mode}-") as tmp:
        root = Path(tmp)
        build_fixture(mode, root)
        try:
            CHECKS[mode](root, "v1-s13-1") if mode == "ledger" else CHECKS[mode](root)
        except Gap as gap:
            print(f"self-test ok: --{MODE_NAMES[mode]} refused its fixture: {gap}")
            return 0
        print(f"self-test FAILED: --{MODE_NAMES[mode]} accepted a fixture naming no gap", file=sys.stderr)
        return 1


def main(argv=None) -> int:
    parser = argparse.ArgumentParser(description="#2098 seed, workflow and retention catalogue checks")
    group = parser.add_mutually_exclusive_group(required=True)
    group.add_argument("--ledger", metavar="ID", help="check one v1-conformance-findings row (v1-s13-1)")
    group.add_argument("--map-decisions", action="store_true", help="S13 §10 map/laya decisions")
    group.add_argument("--sandbox", action="store_true", help="the absent live sandbox proof is carried")
    group.add_argument("--procedure-defaults", action="store_true", help="S11 zero default and §7 gate")
    group.add_argument("--plan-drift", action="store_true", help="S11 §7 refusal codes and migrations")
    group.add_argument("--decisions", action="store_true", help="S11 S15 arm and Tranche 6 authorisation")
    args = parser.parse_args(argv)

    if args.ledger is not None:
        mode = "ledger"
    elif args.map_decisions:
        mode = "map"
    elif args.sandbox:
        mode = "sandbox"
    elif args.procedure_defaults:
        mode = "defaults"
    elif args.plan_drift:
        mode = "drift"
    else:
        mode = "decisions"

    if os.environ.get("SEED_CHECK_SELFTEST") == "1":
        return self_test(mode)

    root = repo_root()
    try:
        if mode == "ledger":
            check_ledger(root, args.ledger)
        else:
            CHECKS[mode](root)
    except Gap as gap:
        print(f"GAP: {gap}", file=sys.stderr)
        return 1
    return 0


if __name__ == "__main__":
    sys.exit(main())
