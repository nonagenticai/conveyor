#!/usr/bin/env python3
"""Derive `scripts/claims/write-bindings.json` from the test tree.

The binding map is not hand-authored. For every measured proof-class (write, publish, destructive, spend, send) action this
script finds the test functions that execution-reference it — a `#[test]` / `#[tokio::test]` whose
body (or the helpers it calls) passes the action name to an invocation, or opens an
`/api/actions/<name>/invocations` path.

The checked-in map is reproduced, not invented: each binding is re-resolved against the test tree
(and the run receipts stay stable), each residual is kept with its reason, each live-probe claim
is kept with its scratch-tenant receipt, and a measured action with none of the three is refused.
When a target stops resolving the error lists the tests that now execution-reference the action,
so the choice stays a reviewed decision rather than a broad parity/registry sweep silently binding
an action it never asserts.

    python3 -I scripts/claims/generate-write-bindings.py            # write the map
    python3 -I scripts/claims/generate-write-bindings.py --check    # the map must already match
"""

from __future__ import annotations

import argparse
import importlib.util
import json
import pathlib
import re
import sys

ROOT = pathlib.Path(__file__).resolve().parents[2]
BINDINGS = ROOT / "scripts" / "claims" / "write-bindings.json"
LEDGER = ROOT / "docs" / "evidence" / "claims.json"
WRITE_CLASSES = ("write", "publish", "destructive", "spend", "send")
# #2496: a residual is an owned gap — it names who resolves it and when it is reviewed. A
# write-class residual's owner is the role that lands the execution; a destructive or spend
# residual's owner is the programme owner who authorises it. The review date is the standing
# interval (the owner's 2026-12-10 direction: a residual is reviewed, never left open silently).
RESIDUAL_OWNER = {
    "write": "solution-architect",
    "destructive": "programme owner",
    "spend": "programme owner",
}
RESIDUAL_REVIEW_AT = "2027-01-12"


def verify_claims():
    spec = importlib.util.spec_from_file_location("verify_claims", ROOT / "scripts" / "verify-claims.py")
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def action_effects(ledger: dict) -> dict[str, str]:
    measured: dict[str, str] = {}
    for row in ledger.get("rows", []):
        if row.get("kind") != "action":
            continue
        detail = (row.get("evidence") or {}).get("detail")
        effect = detail.get("effect") if isinstance(detail, dict) else None
        if effect in WRITE_CLASSES:
            measured[row.get("subject", "")] = effect
    return measured


def test_files(root: pathlib.Path) -> list[pathlib.Path]:
    files: list[pathlib.Path] = []
    for base in (root / "crates", root / "apps"):
        if not base.is_dir():
            continue
        for path in sorted(base.rglob("*.rs")):
            if "tests" in path.relative_to(root).parts:
                files.append(path)
    return files


def candidates(vc, root: pathlib.Path, actions: set[str]) -> dict[str, list[tuple[pathlib.Path, str]]]:
    """action -> the tests that execution-reference it."""
    found: dict[str, list[tuple[pathlib.Path, str]]] = {action: [] for action in actions}
    invocation = re.compile(r"/api/actions/([A-Za-z0-9_.-]+)/invocations")
    for path in test_files(root):
        for name, variants in vc._rust_parse(path)["fns"].items():
            if not any(is_test for is_test, _ in variants):
                continue
            literals = vc._rust_reachable_literals(root, path, name)
            referenced = set(literals)
            referenced.update(invocation.findall("\n".join(literals)))
            for action in referenced & actions:
                found[action].append((path, name))
    return found


def generate(root: pathlib.Path) -> dict:
    vc = verify_claims()
    ledger = json.loads((root / "docs" / "evidence" / "claims.json").read_text(encoding="utf-8"))
    existing = json.loads((root / "scripts" / "claims" / "write-bindings.json").read_text(encoding="utf-8"))
    measured = action_effects(ledger)
    old_bindings = existing.get("bindings", {}) if isinstance(existing.get("bindings"), dict) else {}
    old_residuals = existing.get("residuals", {}) if isinstance(existing.get("residuals"), dict) else {}
    old_live_probes = (
        existing.get("live_probes", {}) if isinstance(existing.get("live_probes"), dict) else {}
    )
    actions = set(measured) | set(old_bindings) | set(old_residuals) | set(old_live_probes)
    bindings: dict[str, dict] = {}
    residuals: dict[str, dict] = {}
    live_probes: dict[str, dict] = {}
    problems: list[tuple[str, str]] = []
    for action in sorted(actions):
        if action in old_residuals:
            prior = old_residuals[action]
            cls = measured.get(action) or prior["class"]
            owner = prior.get("owner") or RESIDUAL_OWNER.get(cls, "programme owner")
            residuals[action] = {
                "class": cls,
                "reason": prior["reason"],
                "owner": owner,
                "review_at": prior.get("review_at") or RESIDUAL_REVIEW_AT,
            }
            continue
        probe = old_live_probes.get(action)
        if probe is not None:
            # A live probe is proved by its receipt, not by a test target; the checker reads it.
            live_probes[action] = {
                "receipt": probe.get("receipt"),
                "class": measured.get(action) or probe.get("class"),
            }
            continue
        entry = old_bindings.get(action)
        if entry is None:
            problems.append(
                (
                    action,
                    f"{action}: measured {measured.get(action)} has a binding neither in the map nor "
                    "a residual; a parity sweep is not an execution of this action",
                )
            )
            continue
        resolves, detail = vc.resolve_target(root, entry.get("target", ""), action)
        if not resolves:
            problems.append(
                (
                    action,
                    f"{action}: binding {entry.get('target')!r} does not resolve: {detail}",
                )
            )
            continue
        bindings[action] = {"class": measured.get(action) or entry["class"], "target": entry["target"]}
    if problems:
        # Only a drifting map pays for the full test-tree scan; the hints are the reviewed choice.
        found = candidates(vc, root, {action for action, _ in problems})
        lines = [
            f"{message}; execution-referencing tests: "
            + ", ".join(
                f"{path.relative_to(root)}::{name}" for path, name in sorted(found.get(action, []))[:3]
            )
            for action, message in problems
        ]
        raise SystemExit("generate-write-bindings:\n  " + "\n  ".join(lines))
    return {
        "schema": 1,
        "bindings": bindings,
        "residuals": residuals,
        "live_probes": live_probes,
    }


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--check", action="store_true", help="fail if the checked-in map differs")
    parser.add_argument("--out", type=pathlib.Path, default=BINDINGS)
    args = parser.parse_args()
    generated = generate(ROOT)
    if args.check:
        current = json.loads(args.out.read_text(encoding="utf-8"))
        if current != generated:
            print(
                "generate-write-bindings: the checked-in map differs from the test tree; "
                f"run python3 -I {pathlib.Path(__file__).relative_to(ROOT)}",
                file=sys.stderr,
            )
            return 1
        print(
            f"generate-write-bindings: {len(generated['bindings'])} bindings and "
            f"{len(generated['residuals'])} residuals reproduce from the test tree"
        )
        return 0
    args.out.write_text(json.dumps(generated, indent=2) + "\n", encoding="utf-8")
    print(
        f"generate-write-bindings: {len(generated['bindings'])} bindings and "
        f"{len(generated['residuals'])} residuals -> {args.out}"
    )
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
