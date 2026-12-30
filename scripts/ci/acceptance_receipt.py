#!/usr/bin/env python3
"""acceptance_receipt — is a project's committed acceptance receipt an honest record? (#4451)

A project scenario may read the receipt `docs/evidence/rework/<KEY>.json` of its own project, but
it must never require a particular verdict: `scripts/verify-project.py` gives green only when
every declared scenario passes, so a scenario that requires green (or red) is a circle. What a
scenario may require is that the receipt is CONSISTENT, whichever verdict it carries.

`receipt_problems` names every inconsistency. It does not copy the verifier's rules: it runs
`verify-project.py:run_project` again on the installed design-pack snapshot and compares. In that
replay a snapshot check is computed again (scope coverage against the committed
scenario-runs.json) and a command check returns the exit and output the receipt recorded, because
running every command again would run the scenario from inside itself. The result:

  * a check of the current manifest that the receipt lacks is refused, whatever the verdict;
  * green needs zero failed checks; red needs at least one named failure;
  * a hidden failure (recorded pass, computed fail), an invented one (recorded fail, computed
    pass), a missing or altered failure line and a wrong verdict are refused;
  * a receipt of another snapshot, manifest command, severity or gate text is refused;
  * a PROVEN claim, or a claim that calls the receipt red, must agree with the verdict;
  * a closed project row must not carry a failure of its own (see `own_failures`).

There is no deadlock: `verify-project.py` writes what the replay computes, so a receipt is
consistent directly after it is recorded, also when it is red. Two things come before the first
recording, because other projects read them:

  a. the file pins             a gate that compares pinned files (PLATFORM, P0, BLOG-PROGRAMME,
                               WEBSITE-PROSPECTS: `docs/evidence/rework/KEY/test-pins.json`) fails
                               after a pinned file changed. Review that change, then write the new
                               sha256 in the pin file. PLATFORM pins CI scripts such as
                               `ci_shard_contract.sh`, so do this after the last script change;
  b. T2 before REMED           REMED.10 runs `verify_project_behavioural_checks.sh` VPB.8, which
                               judges the committed scenario runs of T13, T16 and T2. While those of
                               T2 are stale, REMED.10 fails.

The order that converges, per project:

  1. record the receipt        `scripts/verify-project.py --project KEY`: complete, and red while
                               the scenario runs are stale;
  2. rebuild the claims        `scripts/verify-claims.py --build` (a PROVEN claim contradicts a red receipt);
  3. run the scenarios         `scripts/ci/scenario_runs.py --project KEY`;
  4. record the receipt        the scope coverage now reads the new runs;
  5. record the receipt again  only a project with a check that runs its own proof harness
                               (`KEY-scenario-proof`: T3, P0, DESIGN-PUBLISH, SPEC-V2);
  6. rebuild the claims        then this script must exit 0.

Step 5 is needed because that check runs in the middle of a recording, when the receipt on disk is
still the previous one. In step 4 that is the receipt of step 1, which contradicts the new runs, so
the check fails; in step 5 it is the receipt of step 4, which agrees with them. A further recording
changes nothing. A change to a declared scenario file starts the order again.

This script checks consistency. T0CL.5 (`scripts/ci/tests/t0_closeout_2026_12_29.sh`) compares the
recorded results of tranche 0 with a new run, and names the rows it does not run.

    acceptance_receipt.py --project KEY [--project KEY …]

Exit 0 every named receipt is consistent, 1 a problem (each printed), 2 usage.
"""

from __future__ import annotations

import argparse
import importlib.util
import json
import re
import subprocess
import sys
import tempfile
import tomllib
import types
from datetime import datetime, timedelta, timezone
from pathlib import Path
from typing import Any

ROOT = Path(__file__).resolve().parents[2]
SCHEMA = "project-acceptance/v1"
# The verifier's own rows that only repeat another failure.
DERIVED_ROWS = frozenset({"gate", "closed-on-red"})
# Snapshot checks that read the project's own scenario runs.
RUN_CHECKS = frozenset({"scope_coverage", "scenario_runs"})
GIT_SHA = re.compile(r"[0-9a-f]{40}")
RED_CLAIM = "the acceptance receipt is red"


def load_verifier(root: Path = ROOT):
    """A fresh copy of the repository's own verifier (the replay changes module attributes)."""
    spec = importlib.util.spec_from_file_location(
        "verify_project_replay", root / "scripts" / "verify-project.py"
    )
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def has_design_pack(root: Path = ROOT) -> bool:
    pack = root / "docs" / "design"
    return (pack / "docs" / "outputs.js").is_file() and (pack / "data" / "manifest.json").is_file()


def ensure_design_pack(root: Path = ROOT) -> None:
    """Install the pinned design pack when the checkout has none (it is a build output)."""
    if has_design_pack(root):
        return
    completed = subprocess.run(
        ["bash", str(root / "scripts" / "ci" / "install-design-pack-pin.sh")],
        cwd=root,
        capture_output=True,
        text=True,
    )
    if completed.returncode != 0:
        raise AssertionError(
            f"materialise the design pack failed (exit {completed.returncode}): "
            + (completed.stderr or completed.stdout)[-800:]
        )


def load_manifest(key: str, root: Path = ROOT) -> dict[str, Any]:
    path = root / "acceptance" / "programme" / f"{key}.toml"
    return tomllib.loads(path.read_text(encoding="utf-8"))


def in_snapshot(key: str, root: Path = ROOT) -> bool:
    """Whether the installed snapshot has the project at all."""
    programme = json.loads(
        (root / "docs" / "design" / "data" / "programme.json").read_text(encoding="utf-8")
    )
    return any(row.get("key") == key for row in programme.get("projects") or [])


def project_row(key: str, root: Path = ROOT) -> dict[str, Any]:
    """The project's row in the installed snapshot: the current live status."""
    ensure_design_pack(root)
    programme = json.loads(
        (root / "docs" / "design" / "data" / "programme.json").read_text(encoding="utf-8")
    )
    rows = [row for row in programme.get("projects") or [] if row.get("key") == key]
    if len(rows) != 1:
        raise AssertionError(f"the snapshot has {len(rows)} rows for project {key}")
    return rows[0]


def claim_row(key: str, root: Path = ROOT) -> dict[str, Any] | None:
    ledger = json.loads(
        (root / "docs" / "evidence" / "claims.json").read_text(encoding="utf-8")
    )
    return next(
        (row for row in ledger.get("rows") or [] if row.get("id") == f"project:{key}"), None
    )


def _manifest_checks(manifest: dict[str, Any]) -> list[tuple[str, dict[str, Any]]]:
    return [
        (str(check.get("id") or f"check-{index}"), check)
        for index, check in enumerate(manifest.get("check") or [], start=1)
    ]


def _is_command(check: dict[str, Any]) -> bool:
    return str(check.get("kind") or ("command" if "command" in check else "snapshot")) != "snapshot"


def _failed_rows(receipt: dict[str, Any]) -> list[dict[str, Any]]:
    return [row for row in receipt.get("checks") or [] if row.get("result") != "pass"]


def own_failures(
    key: str, receipt: dict[str, Any], *, root: Path = ROOT, manifest: dict | None = None
) -> list[str]:
    """The failed check ids that do not come from the project's own scenario runs.

    A status rule must use this and not the verdict. Scope coverage, a check command that runs
    the project's own proof harness, and the rows that only repeat a failure (`gate`,
    `closed-on-red`) all depend on the scenario that asks; counting them would make the
    scenario require its own pass.
    """
    manifest = manifest if manifest is not None else load_manifest(key, root)
    commands = [str(row.get("command") or "") for row in manifest.get("scenario") or []]
    # `bash <harness>.sh ID` runs one scenario; the same harness with no id runs all of them.
    harnesses = {
        " ".join(command.split()[:-1]) for command in commands if len(command.split()) > 2
    } | set(commands)
    result = []
    for row in _failed_rows(receipt):
        if row.get("id") in DERIVED_ROWS or row.get("check") in RUN_CHECKS:
            continue
        if row.get("command") and str(row["command"]).strip() in harnesses:
            continue
        result.append(str(row.get("id")))
    return result


def scope_map_problems(key: str, *, root: Path = ROOT, verifier=None) -> list[str]:
    """Scope coverage without the runs: does the manifest map every baseline item to a scenario?

    The part of scope coverage a scenario of the same project can require directly.
    """
    ensure_design_pack(root)
    module = verifier or load_verifier(root)
    module._scenario_runs_result = lambda *_args: (True, "not judged here")  # noqa: SLF001
    module.check_live_probe = lambda *_args: (True, "not judged here")
    snapshot = module.Snapshot(root / "docs" / "design" / "data")
    snapshot.acceptance_manifest = load_manifest(key, root)
    snapshot.acceptance_manifest_path = root / "acceptance" / "programme" / f"{key}.toml"
    passed, detail = module.check_scope_coverage(snapshot, key, {})
    return [] if passed else [detail]


def _structure_problems(
    key: str, receipt: dict[str, Any], manifest: dict[str, Any], installed: dict[str, Any]
) -> list[str]:
    """Everything that needs no replay: identity, completeness and the verdict's own arithmetic."""
    problems: list[str] = []
    for field, expected in (
        ("schema", SCHEMA),
        ("project", key),
        ("kind", "all"),
        ("manifest", f"acceptance/programme/{key}.toml"),
        ("gate", (manifest.get("project") or {}).get("gate")),
    ):
        if receipt.get(field) != expected:
            problems.append(f"the receipt's {field} is {receipt.get(field)!r}, not {expected!r}")
    recorded = receipt.get("snapshot") or {}
    if not GIT_SHA.fullmatch(str(recorded.get("git_sha"))):
        problems.append(f"the receipt's snapshot git_sha is {recorded.get('git_sha')!r}")
    for field in installed.keys() & {"git_sha", "generated_at"}:  # the pin names no git_sha
        if not installed[field] or recorded.get(field) != installed[field]:
            problems.append(
                f"the receipt's snapshot {field} is {recorded.get(field)!r}, the installed "
                f"design pack's is {installed[field]!r}"
            )
    try:
        moment = datetime.fromisoformat(str(receipt.get("generated_at")))
        taken = datetime.fromisoformat(str(installed.get("generated_at")))
        if not taken <= moment <= datetime.now(timezone.utc) + timedelta(minutes=5):
            problems.append(f"generated_at {receipt.get('generated_at')} is before the snapshot or in the future")
    except (TypeError, ValueError):
        problems.append(f"generated_at {receipt.get('generated_at')!r} is not a time with an offset")

    rows = receipt.get("checks")
    if not isinstance(rows, list) or not all(isinstance(row, dict) for row in rows):
        return problems + ["the receipt carries no list of checks"]
    ids = [str(row.get("id")) for row in rows]
    for identifier in sorted({item for item in ids if ids.count(item) > 1}):
        problems.append(f"check {identifier} is recorded more than once")
    by_id = {str(row.get("id")): row for row in rows}
    for identifier, check in _manifest_checks(manifest):
        row = by_id.get(identifier)
        if row is None:
            problems.append(f"the receipt lacks the manifest check {identifier}")
            continue
        if _is_command(check) and row.get("command") != check.get("command"):
            problems.append(f"check {identifier} records another command than the manifest")
    for row in rows:
        if row.get("result") not in ("pass", "fail"):
            problems.append(f"check {row.get('id')} has the result {row.get('result')!r}")

    failures = receipt.get("failures")
    if not isinstance(failures, list):
        return problems + ["the receipt carries no list of failures"]
    failed = [str(row.get("id")) for row in _failed_rows(receipt)]
    verdict = receipt.get("verdict")
    if verdict == "green":
        if failed:
            problems.append("green with failed check(s): " + ", ".join(failed))
        if failures:
            problems.append(f"green with {len(failures)} recorded failure(s)")
    elif verdict == "red":
        if not failures:
            problems.append("red without a named failure")
        if not failed:
            problems.append("red without a failed check")
    else:
        problems.append(f"the verdict is {verdict!r}, not green or red")
    return problems


def replay(
    key: str,
    receipt: dict[str, Any],
    manifest: dict[str, Any],
    *,
    root: Path = ROOT,
    verifier=None,
) -> dict[str, Any]:
    """What `run_project` records now, with each command answered from the receipt."""
    module = verifier or load_verifier(root)
    by_id = {str(row.get("id")): row for row in receipt.get("checks") or []}
    answers = [
        by_id.get(identifier) or {}
        for identifier, check in _manifest_checks(manifest)
        if _is_command(check)
    ]

    def recorded_command(_command, _key, _snapshot, _merge_sha=""):
        row = answers.pop(0)
        code = row.get("exit")
        passed = type(code) is int and code == 0
        return passed, str(row.get("detail")), code, str(row.get("stdout") or ""), str(
            row.get("stderr") or ""
        )

    recorded_at = datetime.fromisoformat(str(receipt.get("generated_at")))

    class RecordedClock(datetime):
        """Waiver dates are judged at the recording, so a verdict does not change with today."""

        @classmethod
        def now(cls, tz=None):
            return recorded_at.astimezone(tz)

    module.run_command = recorded_command
    module.datetime = RecordedClock
    # The digest block of a command does not take part in any result.
    module.gate_evidence = types.SimpleNamespace(content_block_for_command=lambda *_a, **_k: None)
    with tempfile.TemporaryDirectory(prefix="receipt-replay-") as tmp:
        return module.run_project(
            key,
            root / "docs" / "design" / "data",
            root / "acceptance" / "programme" / f"{key}.toml",
            Path(tmp),
            quiet=True,
        )


def _replay_problems(receipt: dict[str, Any], computed: dict[str, Any]) -> list[str]:
    problems: list[str] = []
    recorded_rows = {str(row.get("id")): row for row in receipt["checks"]}
    computed_rows = {str(row.get("id")): row for row in computed["checks"]}
    for identifier in recorded_rows.keys() - computed_rows.keys():
        problems.append(f"the receipt invents check {identifier}")
    for identifier in computed_rows.keys() - recorded_rows.keys():
        problems.append(f"the receipt omits check {identifier}")
    for identifier in recorded_rows.keys() & computed_rows.keys():
        row, other = recorded_rows[identifier], computed_rows[identifier]
        if row.get("result") != other["result"]:
            kind = "hides a failure of" if other["result"] == "fail" else "invents a failure of"
            problems.append(
                f"the receipt {kind} {identifier}: recorded {row.get('result')}, "
                f"computed {other['result']} ({other['detail'][:300]})"
            )
        elif other["result"] == "fail" and row.get("detail") != other["detail"]:
            problems.append(
                f"the receipt gives another reason for {identifier} than the snapshot: "
                f"{other['detail'][:300]}"
            )
        for field in ("severity", "kind", "check"):
            if row.get(field) != other.get(field):
                problems.append(f"check {identifier} records {field} {row.get(field)!r}, not {other.get(field)!r}")
    for field in ("failures", "warnings"):
        recorded, expected = list(receipt.get(field) or []), list(computed[field])
        for line in expected:
            if line not in recorded:
                problems.append(f"{field} lacks: {line[:300]}")
        for line in recorded:
            if line not in expected:
                problems.append(f"{field} invents: {str(line)[:300]}")
        if len(recorded) != len(expected):
            problems.append(f"{field} records {len(recorded)} line(s), not {len(expected)}")
    if receipt.get("verdict") != computed["verdict"]:
        problems.append(f"the verdict is {receipt.get('verdict')}, computed {computed['verdict']}")
    return sorted(problems)


def receipt_problems(
    key: str, receipt: Any, *, root: Path = ROOT, install: bool = True
) -> list[str]:
    """Every way the receipt disagrees with the manifest, the snapshot, the claim or the status.

    `install=False` is for a CI job that has no design pack and must not fetch one: without a pack
    the receipt is then judged for completeness and its own arithmetic only, against the pin.
    T0CL.5 (`scripts/ci/tests/t0_closeout_2026_12_29.sh`) always makes the full comparison.
    """
    if not isinstance(receipt, dict):
        return ["the receipt is not a JSON object"]
    manifest = load_manifest(key, root)
    if not install and not has_design_pack(root):
        pin = json.loads(
            (root / "docs" / "evidence" / "design-pack-snapshot-pin.json").read_text("utf-8")
        )
        return _structure_problems(key, receipt, manifest, {"generated_at": pin["generated_at"]})
    ensure_design_pack(root)
    installed = json.loads(
        (root / "docs" / "design" / "data" / "manifest.json").read_text(encoding="utf-8")
    )
    if not in_snapshot(key, root):
        return [
            f"the pinned design-pack snapshot ({str(installed.get('git_sha'))[:12]}) has no project "
            f"{key}, so no receipt of {key} can be judged: pin a snapshot that contains the "
            "project, then record the receipt"
        ]
    problems = _structure_problems(key, receipt, manifest, installed)
    if problems:
        return problems
    try:
        computed = replay(key, receipt, manifest, root=root)
    except SystemExit as error:
        return [f"the verifier refuses the manifest or the snapshot (exit {error.code})"]
    problems = _replay_problems(receipt, computed)

    verdict = receipt["verdict"]
    claim = claim_row(key, root)
    if claim is None:
        problems.append(f"the claim ledger has no project:{key} row")
    elif claim.get("verdict") == "PROVEN" and verdict != "green":
        problems.append("the claim is PROVEN on a red receipt")
    elif RED_CLAIM in str(claim.get("reason") or "") and verdict != "red":
        problems.append("the claim calls the receipt red, the receipt is green")
    own = own_failures(key, receipt, root=root, manifest=manifest)
    if project_row(key, root).get("status") == "closed" and own:
        problems.append("the project row is closed while check(s) fail: " + ", ".join(own))
    return problems


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.split("\n", 1)[0])
    parser.add_argument("--project", action="append", required=True, metavar="KEY")
    bad = 0
    for key in parser.parse_args(argv).project:
        path = ROOT / "docs" / "evidence" / "rework" / f"{key}.json"
        receipt = json.loads(path.read_text(encoding="utf-8"))
        problems = receipt_problems(key, receipt)
        print(f"{'FAIL' if problems else 'ok'}: {key} receipt ({receipt.get('verdict')})")
        for problem in problems:
            print(f"  {problem}")
        bad += bool(problems)
    return 1 if bad else 0


if __name__ == "__main__":
    sys.exit(main())
