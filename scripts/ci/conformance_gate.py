#!/usr/bin/env python3
"""The strict programme-conformance gate (conveyor#3002 REM.4).

The gate wraps `scripts/audit-programme-conformance.py --strict --fail-on P0,P1` with the
acceptance rules the audit's own output does not enforce on its own:

  * an unaccepted baseline (a report/proposal with no acceptance header, or with a missing
    snapshot pin) is named and refused — it is never waived;
  * a baseline accepted for another snapshot (different provenance or output set) is named as a
    mismatch and is not silently applied to the measured snapshot;
  * the baseline's recorded `manifest_sha256` is provenance, matched against the committed
    design-pack snapshot pin's `bundle_manifest_sha256` when that pin exists — never against a
    pull-request tree's re-pinned manifest (`publish-standards.sh` re-hashes the manifest);
  * under an accepted baseline for the measured snapshot, any new or worsened P0/P1 gap fails;
  * the only allowed non-strict state is a recorded blocker (`docs/evidence/
    conformance-baseline-blocker.json`) whose exact gap set covers every measured P0/P1 gap and
    whose recorded baseline acceptance matches the baseline on disk. A new gap fails even then.
    The blocker is a shrink-only record of an owner-acceptance blocker, never a waiver.

The audit is read-only and offline. The gate writes no tracked file: it copies the baseline to a
temporary path (so the audit's closed-entry prune cannot rewrite the committed ledger) and writes
the gap report into a temporary directory.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import re
import shutil
import subprocess
import sys
import tempfile
from pathlib import Path
from typing import Any

ROOT = Path(__file__).resolve().parents[2]
DEFAULT_SNAPSHOT = ROOT / "docs" / "design" / "data"
DEFAULT_BASELINE = ROOT / "docs" / "evidence" / "conformance-baseline.json"
DEFAULT_BLOCKER = ROOT / "docs" / "evidence" / "conformance-baseline-blocker.json"
DEFAULT_PIN = ROOT / "docs" / "evidence" / "design-pack-snapshot-pin.json"
DEFAULT_AUDIT = ROOT / "scripts" / "audit-programme-conformance.py"
SEVERITY_ORDER = {"P0": 0, "P1": 1, "P2": 2, "P3": 3}
HEADER_FIELDS = (
    "version",
    "accepted_at",
    "accepted_by",
    "approver",
    "acceptance_ref",
    "delegation_ref",
)
SNAPSHOT_FIELDS = ("git_sha", "generated_at", "manifest_sha256", "outputs")


def read_json(path: Path) -> Any:
    return json.loads(path.read_text(encoding="utf-8"))


def outputs_count(snapshot: Path) -> int | None:
    path = snapshot.parent / "docs" / "outputs.js"
    if not path.is_file():
        return None
    text = path.read_text(encoding="utf-8")
    if re.search(r"window\.CONVEYOR_OUTPUTS\s*=\s*null\s*;", text):
        return 0
    match = re.search(r"window\.CONVEYOR_OUTPUTS\s*=\s*(\{.*\});\s*$", text, re.S)
    if not match:
        return None
    try:
        payload = json.loads(match.group(1))
    except json.JSONDecodeError:
        return None
    rows = payload.get("outputs")
    return len(rows) if isinstance(rows, list) else None


def measured_snapshot(snapshot: Path) -> dict[str, Any] | None:
    manifest_path = snapshot / "manifest.json"
    if not manifest_path.is_file():
        return None
    try:
        manifest = read_json(manifest_path)
    except (OSError, json.JSONDecodeError):
        return None
    if not isinstance(manifest, dict):
        return None
    return {
        "git_sha": manifest.get("git_sha"),
        "generated_at": manifest.get("generated_at"),
        "manifest_sha256": hashlib.sha256(manifest_path.read_bytes()).hexdigest(),
        "outputs": outputs_count(snapshot),
    }


def display(path: Path, base: Path = ROOT) -> str:
    try:
        return str(path.resolve().relative_to(base.resolve()))
    except ValueError:
        return str(path)


def acceptance_problems(baseline: Any) -> list[str]:
    if not isinstance(baseline, dict):
        return ["baseline is not a JSON object"]
    problems: list[str] = []
    if baseline.get("status") == "proposed":
        problems.append("baseline status is 'proposed' (a proposal, not an accepted record)")
    for field in HEADER_FIELDS:
        if not baseline.get(field):
            problems.append(f"header is missing {field}")
    snapshot = baseline.get("snapshot")
    if not isinstance(snapshot, dict):
        problems.append("snapshot pin is missing")
    else:
        for field in SNAPSHOT_FIELDS:
            if not snapshot.get(field):
                problems.append(f"snapshot is missing {field}")
    if not isinstance(baseline.get("entries"), list):
        problems.append("entries is not a list")
    return problems


def pin_problems(baseline: dict[str, Any], pin: Any) -> list[str]:
    """Whether the baseline's manifest sha256 is the base-pinned bundle's manifest sha256.

    `manifest_sha256` is provenance, not snapshot identity: a pull-request tree's policy job
    re-pins its manifest (`publish-standards.sh`), so the measured manifest bytes differ from
    the accepted bundle's. The committed snapshot pin (`docs/evidence/
    design-pack-snapshot-pin.json`) records the bundle's manifest sha256, so the accepted
    baseline's field is checked against that pin whenever the pin is present.
    """
    if not isinstance(pin, dict):
        return ["snapshot pin is not a JSON object"]
    problems: list[str] = []
    schema = pin.get("schema")
    if schema != "design-pack-snapshot-pin/v1":
        problems.append(
            f"snapshot pin schema is {schema!r}, expected 'design-pack-snapshot-pin/v1'"
        )
    expected = pin.get("bundle_manifest_sha256")
    baseline_sha = (baseline.get("snapshot") or {}).get("manifest_sha256")
    if not expected:
        problems.append("snapshot pin is missing bundle_manifest_sha256")
    elif baseline_sha != expected:
        problems.append(
            f"snapshot.manifest_sha256 {baseline_sha!r} does not match the design-pack snapshot "
            f"pin bundle_manifest_sha256 {expected!r}"
        )
    return problems


def snapshot_mismatches(baseline: dict[str, Any], measured: dict[str, Any]) -> list[str]:
    """Whether the accepted baseline describes the snapshot the gate just measured.

    The snapshot identity is its immutable content provenance: `git_sha`, `generated_at` and
    the output count. `manifest_sha256` is recorded with the acceptance (the header requires it)
    but is NOT the identity: the policy job runs `publish-standards.sh` over the installed
    bundle, whose `repin-manifest` re-hashes the tree's own data/docs index, so the manifest
    bytes legitimately differ for every pull-request tree (measured 2026-12-25 on sibling PRs
    #3732/#3738/#3741: three different manifest hashes for the same snapshot e4cf308a@…).
    Comparing it refused every accepted baseline on the next PR. Its provenance is checked
    against the committed snapshot pin (`pin_problems`), not against the measured manifest. A
    different snapshot release still mismatches on `git_sha`/`generated_at`/`outputs` and needs
    its own acceptance.
    """
    base = baseline.get("snapshot") or {}
    reasons: list[str] = []
    if base.get("git_sha") != measured.get("git_sha"):
        reasons.append(
            f"git_sha: baseline accepted {base.get('git_sha')!r}, measured {measured.get('git_sha')!r}"
        )
    if base.get("generated_at") != measured.get("generated_at"):
        reasons.append(
            "generated_at: baseline accepted "
            f"{base.get('generated_at')!r}, measured {measured.get('generated_at')!r}"
        )
    if measured.get("outputs") is not None and base.get("outputs") != measured.get("outputs"):
        reasons.append(
            f"outputs: baseline accepted {base.get('outputs')!r}, measured {measured.get('outputs')!r}"
        )
    return reasons


def gap_key(entry: Any) -> tuple[str, str] | None:
    if not isinstance(entry, dict):
        return None
    rule = entry.get("rule")
    subject = entry.get("subject")
    if rule is None or subject is None or not str(rule).strip() or not str(subject).strip():
        return None
    return str(rule), str(subject)


def gap_label(rule: str, subject: str, severity: str | None = None) -> str:
    return f"{rule} {subject}" + (f" ({severity})" if severity else "")


def blocker_problems(blocker: Any, baseline: dict[str, Any]) -> list[str]:
    if not isinstance(blocker, dict):
        return ["blocker is not a JSON object"]
    problems: list[str] = []
    if blocker.get("version") != 1:
        problems.append("version must be 1")
    if blocker.get("status") != "blocked":
        problems.append("status must be 'blocked'")
    for field in ("issue", "reason", "required_action"):
        if not str(blocker.get(field) or "").strip():
            problems.append(f"missing {field}")
    recorded = blocker.get("baseline_snapshot")
    base = baseline.get("snapshot") or {}
    if not isinstance(recorded, dict):
        problems.append("missing baseline_snapshot")
    else:
        for field in SNAPSHOT_FIELDS:
            if recorded.get(field) != base.get(field):
                problems.append(
                    f"baseline_snapshot.{field} is {recorded.get(field)!r}, "
                    f"but the baseline on disk carries {base.get(field)!r}"
                )
    gaps = blocker.get("gaps")
    if not isinstance(gaps, list):
        problems.append("gaps is not a list")
    else:
        seen: dict[tuple[str, str], Any] = {}
        for entry in gaps:
            key = gap_key(entry)
            if key is None:
                problems.append("a gap entry has no rule/subject")
                continue
            severity = entry.get("severity")
            if severity not in SEVERITY_ORDER:
                problems.append(f"gap {key[0]} {key[1]} has no valid severity ({severity!r})")
            if key in seen:
                problems.append(f"gap {key[0]} {key[1]} is listed twice")
            seen[key] = severity
    return problems


def parse_failures(output: str) -> list[str]:
    return [
        line.strip()
        for line in output.splitlines()
        if line.strip().startswith("FAIL ")
    ]


def new_gap_failures(
    severe: list[dict[str, Any]],
    baseline: dict[str, Any],
    blocker: dict[str, Any] | None = None,
) -> list[str]:
    """Gaps not accepted by the baseline (and, for a recorded blocker, the blocker)."""
    accepted: dict[tuple[str, str], str | None] = {}
    for entry in baseline.get("entries", []):
        key = gap_key(entry)
        if key is not None:
            accepted[key] = entry.get("severity")
    if blocker is not None:
        for entry in blocker.get("gaps", []):
            key = gap_key(entry)
            if key is not None:
                accepted[key] = entry.get("severity")
    failures: list[str] = []
    for gap in severe:
        key = (str(gap.get("rule")), str(gap.get("subject")))
        severity = str(gap.get("severity"))
        recorded = accepted.get(key)
        if recorded is None:
            failures.append(f"new {severity}: {gap_label(key[0], key[1])}")
            continue
        if SEVERITY_ORDER[severity] < SEVERITY_ORDER.get(str(recorded), 9):
            failures.append(
                f"worsened to {severity}: {gap_label(key[0], key[1])} (recorded {recorded})"
            )
    return failures


def evaluate(
    *,
    snapshot: Path,
    baseline_path: Path,
    blocker_path: Path,
    fail_on: set[str],
    audit_path: Path,
    pin_path: Path | None = DEFAULT_PIN,
    out: Any = None,
    err: Any = None,
) -> int:
    out = sys.stdout if out is None else out
    err = sys.stderr if err is None else err

    def ok(message: str) -> int:
        print(f"ok: conformance gate: {message}", file=out)
        return 0

    def fail(message: str) -> int:
        print(f"FAIL: conformance gate: {message}", file=out)
        return 1

    snapshot = snapshot.resolve()
    baseline_path = baseline_path.resolve()
    blocker_path = blocker_path.resolve()
    audit_path = audit_path.resolve()
    base_label = display(baseline_path)
    blocker_label = display(blocker_path)

    if not snapshot.is_dir():
        return fail(f"no snapshot directory at {snapshot}")
    if not baseline_path.is_file():
        return fail(f"unaccepted baseline: {base_label} is absent; the strict gate refuses")
    try:
        baseline = read_json(baseline_path)
    except (OSError, json.JSONDecodeError) as error:
        return fail(f"unaccepted baseline {base_label}: does not parse: {error}")

    problems = acceptance_problems(baseline)
    if problems:
        return fail(
            f"unaccepted baseline {base_label}: {'; '.join(problems)} — "
            "named and refused, never waived"
        )

    if pin_path is not None:
        pin_path = pin_path.resolve()
        if pin_path.is_file():
            try:
                pin = read_json(pin_path)
            except (OSError, json.JSONDecodeError) as error:
                return fail(
                    f"unaccepted baseline {base_label}: snapshot pin "
                    f"{display(pin_path)} does not parse: {error} — named and refused, never waived"
                )
            pin_issues = pin_problems(baseline, pin)
            if pin_issues:
                return fail(
                    f"unaccepted baseline {base_label}: {'; '.join(pin_issues)} — "
                    "named and refused, never waived"
                )

    measured = measured_snapshot(snapshot)
    if measured is None:
        return fail(
            f"unaccepted baseline {base_label}: snapshot {display(snapshot)} carries no readable "
            "manifest.json (snapshot provenance cannot be verified), named and refused, never waived"
        )
    mismatches = snapshot_mismatches(baseline, measured)
    matched = not mismatches

    with tempfile.TemporaryDirectory(prefix="conformance-gate.") as tmp:
        tmp_path = Path(tmp)
        baseline_copy = tmp_path / "baseline.json"
        shutil.copyfile(baseline_path, baseline_copy)
        out_dir = tmp_path / "report"
        out_dir.mkdir()
        command = [
            sys.executable,
            "-I",
            str(audit_path),
            "--snapshot",
            str(snapshot),
            "--out",
            str(out_dir),
            "--strict",
            "--fail-on",
            ",".join(sorted(fail_on)),
            "--baseline",
            str(baseline_copy),
        ]
        try:
            proc = subprocess.run(
                command, capture_output=True, text=True, timeout=180, check=False
            )
        except (OSError, subprocess.TimeoutExpired) as error:
            return fail(f"could not run the strict audit: {error}")
        audit_output = (proc.stdout or "") + (proc.stderr or "")
        report_path = out_dir / "conformance-gap-register.json"
        report = None
        if report_path.is_file():
            try:
                report = read_json(report_path)
            except (OSError, json.JSONDecodeError):
                report = None

    failures = parse_failures(audit_output)
    hard = [
        line
        for line in failures
        if not (line.startswith("FAIL new ") or line.startswith("FAIL worsened to "))
    ]
    if hard:
        for line in failures:
            print(line, file=err)
        return fail(
            "strict audit refused the baseline: "
            + "; ".join(hard)
            + " — an unaccepted or expired baseline is named, never waived"
        )
    if proc.returncode != 0 and report is None:
        if audit_output.strip():
            print(audit_output.strip(), file=err)
        return fail(
            f"strict audit exited {proc.returncode} without a gap register; no pass is claimed"
        )
    gaps = report.get("gaps") if isinstance(report, dict) else None
    severe = [
        gap
        for gap in (gaps if isinstance(gaps, list) else [])
        if isinstance(gap, dict) and gap.get("severity") in fail_on
    ]
    gap_list = ", ".join(
        gap_label(str(gap.get("rule")), str(gap.get("subject")), str(gap.get("severity")))
        for gap in severe
    )

    if matched:
        if proc.returncode != 0:
            for line in failures:
                print(line, file=err)
            if not failures:
                print(audit_output.strip(), file=err)
            uncovered = new_gap_failures(severe, baseline)
            return fail(
                "new or worsened P0/P1 gap(s) outside the accepted baseline "
                f"{base_label} for snapshot {measured.get('git_sha')}: "
                f"{', '.join(uncovered) or gap_list or 'see audit output'}"
            )
        return ok(
            f"strict audit OK — {len(severe)} P0/P1 gap(s) accepted by {base_label} "
            f"(accepted_by={baseline.get('accepted_by')!r}, acceptance_ref="
            f"{baseline.get('acceptance_ref')!r}) for snapshot {measured.get('git_sha')}@{measured.get('generated_at')}"
            f" (manifest sha256 {measured.get('manifest_sha256')})"
        )

    mismatch_desc = "; ".join(mismatches)
    if not blocker_path.is_file():
        for line in failures:
            print(line, file=err)
        return fail(
            f"baseline snapshot mismatch (not accepted for the measured snapshot): {mismatch_desc}; "
            f"{len(severe)} P0/P1 gap(s) measured ({gap_list or 'none'}) and no recorded blocker at "
            f"{blocker_label} — named, not waived"
        )
    try:
        blocker = read_json(blocker_path)
    except (OSError, json.JSONDecodeError) as error:
        return fail(f"recorded blocker {blocker_label} does not parse: {error}")
    blocker_issues = blocker_problems(blocker, baseline)
    if blocker_issues:
        return fail(
            f"recorded blocker {blocker_label} is invalid: {'; '.join(blocker_issues)} — refused"
        )

    missing = new_gap_failures(severe, baseline, blocker)
    if missing:
        for line in failures:
            print(line, file=err)
        return fail(
            f"new or worsened P0/P1 gap(s) not in the accepted baseline or the recorded blocker "
            f"{blocker_label}: {', '.join(missing)}"
        )

    recorded = blocker.get("gaps") if isinstance(blocker.get("gaps"), list) else []
    return ok(
        "BLOCKED (not waived) — "
        f"baseline {base_label} (accepted_by={baseline.get('accepted_by')!r}, "
        f"acceptance_ref={baseline.get('acceptance_ref')!r}) was accepted for snapshot "
        f"{baseline.get('snapshot', {}).get('git_sha')}@{baseline.get('snapshot', {}).get('generated_at')} "
        f"but the measured snapshot is {measured.get('git_sha')}@{measured.get('generated_at')} "
        f"({mismatch_desc}); {len(severe)} measured P0/P1 gap(s) are recorded in {blocker_label} "
        f"({len(recorded)} entries) with owner acceptance pending: {blocker.get('required_action')}; "
        "any P0/P1 gap outside that record fails"
    )


FIXTURE_PROGRAMME = """{
  "programme": [{"id": "pg1", "name": "gate fixture", "status": "active"}],
  "projects": [
    {"id": "p1", "key": "T1", "programme_id": "pg1", "status": "closed",
     "created_at": "2026-11-20T00:00:00Z",
     "meta": {"track": "v2", "tranche": 1, "expected_outputs": [], "closure_outputs": [],
              "measured_status": "built", "adm_phase": "g", "plateau": "delivery"}}
  ]
}
"""
FIXTURE_MSP = """{
  "tranches": [{"id": "tr1", "number": 1, "state": "planned"}], "tranche_reviews": [],
  "benefit_profiles": [], "benefit_links": [], "benefit_transitions": [],
  "programme_baselines": []
}
"""
FIXTURE_ARCHITECTURE = """{
  "profiles": [], "standard": [], "artifacts": [], "links": [], "contracts": [],
  "compliance_reviews": [], "waivers": [], "board": []
}
"""
FIXTURE_OUTPUTS = """window.CONVEYOR_OUTPUTS = {"schema": "design-outputs/v1",
  "generated_at": "2026-11-20T00:00:00Z",
  "outputs": [{"project_key": "__gate_fixture__", "category": "__gate_fixture__"}]};
"""


def build_fixture(base: Path) -> tuple[Path, Path]:
    data = base / "design" / "data"
    docs = base / "design" / "docs"
    data.mkdir(parents=True)
    docs.mkdir(parents=True)
    (data / "programme.json").write_text(FIXTURE_PROGRAMME, encoding="utf-8")
    (data / "msp.json").write_text(FIXTURE_MSP, encoding="utf-8")
    (data / "artefacts.json").write_text(
        '{"governed_assets": [], "documents": []}\n', encoding="utf-8"
    )
    (data / "architecture.json").write_text(FIXTURE_ARCHITECTURE, encoding="utf-8")
    (data / "delivery.json").write_text(
        '{"schema": "design-snapshot/v1", "generated_at": "2026-11-20T00:00:00Z", "units": []}\n',
        encoding="utf-8",
    )
    (data / "coverage.json").write_text('{"projects": []}\n', encoding="utf-8")
    (data / "manifest.json").write_text(
        json.dumps(
            {
                "schema": "design-snapshot/v1",
                "git_sha": "fixture-sha",
                "generated_at": "2026-11-20T00:00:00Z",
                "tenant": "fixture",
            },
            indent=2,
        )
        + "\n",
        encoding="utf-8",
    )
    (docs / "outputs.js").write_text(FIXTURE_OUTPUTS, encoding="utf-8")
    return data, docs


def accepted_baseline(
    gaps: list[dict[str, Any]], manifest_path: Path, *, git_sha: str | None = None
) -> dict[str, Any]:
    manifest = read_json(manifest_path)
    entries = [
        {
            "rule": gap["rule"],
            "subject": gap["subject"],
            "severity": gap["severity"],
            "disposition": "rework",
            "owner": "fixture owner",
            "expires": "2099-01-01",
            "reason": "gate self-test fixture",
        }
        for gap in gaps
    ]
    return {
        "version": 1,
        "standard": "governance/conformance.json",
        "entries": entries,
        "accepted_at": "2026-12-17T00:00:00Z",
        "accepted_by": "gate self-test",
        "approver": "fixture owner",
        "acceptance_ref": "self-test",
        "delegation_ref": "self-test-delegation",
        "snapshot": {
            "git_sha": git_sha or manifest.get("git_sha"),
            "generated_at": manifest.get("generated_at"),
            "manifest_sha256": hashlib.sha256(manifest_path.read_bytes()).hexdigest(),
            "outputs": 1,
        },
    }


def self_test() -> int:
    import contextlib
    import io

    with tempfile.TemporaryDirectory(prefix="conformance-gate-selftest.") as tmp:
        root = Path(tmp)
        data, _docs = build_fixture(root)
        report_dir = root / "fixture-report"
        proc = subprocess.run(
            [
                sys.executable,
                "-I",
                str(DEFAULT_AUDIT),
                "--snapshot",
                str(data),
                "--out",
                str(report_dir),
                "--report",
            ],
            capture_output=True,
            text=True,
            check=False,
        )
        if proc.returncode != 0:
            print(f"FAIL: self-test fixture audit failed: {proc.stderr or proc.stdout}", file=sys.stderr)
            return 1
        report = read_json(report_dir / "conformance-gap-register.json")
        severe = [
            gap
            for gap in report.get("gaps", [])
            if gap.get("severity") in {"P0", "P1"}
        ]
        if not severe:
            print("FAIL: self-test fixture produced no P0/P1 gap to exercise", file=sys.stderr)
            return 1

        manifest_path = data / "manifest.json"
        no_blocker = root / "no-blocker.json"
        pin_path = root / "snapshot-pin.json"

        def write_pin(manifest_sha256: str) -> None:
            pin_path.write_text(
                json.dumps(
                    {
                        "schema": "design-pack-snapshot-pin/v1",
                        "bundle_manifest_sha256": manifest_sha256,
                    },
                    indent=2,
                )
                + "\n",
                encoding="utf-8",
            )

        write_pin(hashlib.sha256(manifest_path.read_bytes()).hexdigest())

        def run(
            baseline: dict[str, Any],
            blocker: Path = no_blocker,
            pin: Path = pin_path,
        ) -> tuple[int, str]:
            baseline_path = root / "baseline.json"
            baseline_path.write_text(json.dumps(baseline, indent=2) + "\n", encoding="utf-8")
            before = baseline_path.read_bytes()
            capture = io.StringIO()
            with contextlib.redirect_stdout(capture), contextlib.redirect_stderr(capture):
                rc = evaluate(
                    snapshot=data,
                    baseline_path=baseline_path,
                    blocker_path=blocker,
                    fail_on={"P0", "P1"},
                    audit_path=DEFAULT_AUDIT,
                    pin_path=pin,
                )
            if baseline_path.read_bytes() != before:
                raise AssertionError("the gate rewrote the baseline file")
            return rc, capture.getvalue()

        checks: list[tuple[str, bool, str]] = []

        def check(name: str, condition: bool, output: str = "") -> None:
            checks.append((name, condition, output))

        good = accepted_baseline(severe, manifest_path)
        rc, text = run(good)
        check(
            "accepted baseline matching the snapshot and the snapshot pin passes",
            rc == 0 and "ok: conformance gate: strict audit OK" in text,
            text,
        )

        write_pin("0" * 64)
        rc, text = run(good)
        check(
            "a baseline whose manifest_sha256 does not match the snapshot pin is refused",
            rc != 0
            and "FAIL: conformance gate: unaccepted baseline" in text
            and "snapshot pin" in text
            and "bundle_manifest_sha256" in text
            and "never waived" in text,
            text,
        )
        write_pin(hashlib.sha256(manifest_path.read_bytes()).hexdigest())

        rc, text = run(good, pin=root / "absent-pin.json")
        check(
            "an absent snapshot pin skips the provenance cross-check (the strict audit still runs)",
            rc == 0 and "ok: conformance gate: strict audit OK" in text,
            text,
        )

        missing_entry = accepted_baseline(severe[1:], manifest_path)
        rc, text = run(missing_entry)
        gone_rule = severe[0]["rule"]
        gone_subject = severe[0]["subject"]
        check(
            "a new P0/P1 gap fails naming the gap",
            rc != 0
            and "FAIL: conformance gate: new or worsened P0/P1" in text
            and gone_rule in text
            and gone_subject in text,
            text,
        )

        unaccepted = accepted_baseline(severe, manifest_path)
        for field in HEADER_FIELDS:
            unaccepted.pop(field, None)
        blocker = {
            "version": 1,
            "issue": "#3002",
            "status": "blocked",
            "reason": "self-test blocker",
            "required_action": "owner accepts the baseline",
            "baseline_snapshot": unaccepted["snapshot"],
            "gaps": [
                {"rule": gap["rule"], "subject": gap["subject"], "severity": gap["severity"]}
                for gap in severe
            ],
        }
        blocker_path = root / "blocker.json"
        blocker_path.write_text(json.dumps(blocker, indent=2) + "\n", encoding="utf-8")
        rc, text = run(unaccepted, blocker_path)
        check(
            "an unaccepted baseline is named and never waived by a blocker",
            rc != 0
            and "FAIL: conformance gate: unaccepted baseline" in text
            and "never waived" in text,
            text,
        )

        mismatched = accepted_baseline(severe, manifest_path, git_sha="older-sha")
        rc, text = run(mismatched)
        check(
            "a baseline accepted for another snapshot is named as a mismatch",
            rc != 0
            and "FAIL: conformance gate: baseline snapshot mismatch" in text
            and "older-sha" in text
            and "not waived" in text,
            text,
        )

        original_manifest = manifest_path.read_bytes()
        manifest_path.write_bytes(original_manifest + b"\n")
        rc, text = run(good)
        manifest_path.write_bytes(original_manifest)
        check(
            "a re-pinned manifest keeps the accepted baseline matched "
            "(identity is git_sha/generated_at/outputs)",
            rc == 0 and "ok: conformance gate: strict audit OK" in text,
            text,
        )

        other_release = accepted_baseline(severe, manifest_path)
        other_release["snapshot"]["generated_at"] = "2026-01-01T00:00:00Z"
        rc, text = run(other_release)
        check(
            "a baseline accepted for another snapshot release is named as a mismatch",
            rc != 0
            and "FAIL: conformance gate: baseline snapshot mismatch" in text
            and "generated_at" in text
            and "not waived" in text,
            text,
        )

        recorded = {
            "version": 1,
            "issue": "#3002",
            "status": "blocked",
            "reason": "self-test recorded blocker",
            "required_action": "owner accepts the baseline",
            "baseline_snapshot": mismatched["snapshot"],
            "gaps": [
                {"rule": gap["rule"], "subject": gap["subject"], "severity": gap["severity"]}
                for gap in severe
            ],
        }
        blocker_path.write_text(json.dumps(recorded, indent=2) + "\n", encoding="utf-8")
        rc, text = run(mismatched, blocker_path)
        check(
            "a recorded blocker covering the exact gap set passes naming the blocker",
            rc == 0
            and "ok: conformance gate: BLOCKED (not waived)" in text
            and "older-sha" in text
            and "blocker.json" in text,
            text,
        )

        empty = accepted_baseline([], manifest_path, git_sha="older-sha")
        short_blocker = dict(recorded)
        short_blocker["gaps"] = recorded["gaps"][1:]
        blocker_path.write_text(json.dumps(short_blocker, indent=2) + "\n", encoding="utf-8")
        rc, text = run(empty, blocker_path)
        check(
            "a new gap outside a recorded blocker still fails",
            rc != 0
            and "FAIL: conformance gate: new or worsened P0/P1" in text
            and gone_rule in text
            and gone_subject in text,
            text,
        )

        failed = [name for name, passed, _ in checks if not passed]
        if failed:
            for name, passed, output in checks:
                if not passed:
                    print(f"FAIL: self-test {name}", file=sys.stderr)
                    print(output, file=sys.stderr)
            return 1
        for name, _passed, _output in checks:
            print(f"ok: self-test {name}")
        print(f"conformance gate self-test: OK ({len(checks)} cases)")
        return 0


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--snapshot", type=Path, default=DEFAULT_SNAPSHOT)
    parser.add_argument("--baseline", type=Path, default=DEFAULT_BASELINE)
    parser.add_argument("--blocker", type=Path, default=DEFAULT_BLOCKER)
    parser.add_argument("--fail-on", default="P0,P1")
    parser.add_argument("--audit", type=Path, default=DEFAULT_AUDIT)
    parser.add_argument("--pin", type=Path, default=DEFAULT_PIN)
    parser.add_argument("--self-test", action="store_true")
    args = parser.parse_args(argv)
    if args.self_test:
        return self_test()
    fail_on = {item.strip() for item in args.fail_on.split(",") if item.strip()}
    unknown = fail_on - set(SEVERITY_ORDER)
    if unknown:
        parser.error("--fail-on has unknown severity: " + ", ".join(sorted(unknown)))
    return evaluate(
        snapshot=args.snapshot,
        baseline_path=args.baseline,
        blocker_path=args.blocker,
        fail_on=fail_on,
        audit_path=args.audit,
        pin_path=args.pin,
    )


if __name__ == "__main__":
    raise SystemExit(main())
