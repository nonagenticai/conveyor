#!/usr/bin/env python3
"""Dedicated closed-unit scenario tests for #1924 (walk coverage instrument), gap unit #3422.

#1924 was closed with its scenarios carried by the open GEMBA-WALK chunk #1923; the strict
owner ruling of 2026-12-22 forbids adding its keys to an existing successor test, so these are
dedicated new checks over the current instrument (scripts/build-walk-coverage.py,
scripts/ci/require-walk-verified.py and .github/workflows/walk.yml):

  @verify=P3.1.1 — the coverage instrument reads the whole population: every route is verified
                   by the run's report (strict P6 and --require-verified), every action is
                   schema-rendered, and every exclusion carries a signer, a reason and an
                   unexpired date; verified-or-excluded counts equal the populations.
  @verify=P3.2.1 — the published record carries the counts and the baseline sha from the suite's
                   report, and the publish guard refuses a report-less/zero record before the
                   walk-live ref update.

Offline: synthetic fixture workspaces and subprocess runs of require-walk-verified.py only; no
network, no browser, no database, no clock dependence.

Usage: python3 -I scripts/ci/tests/test_keybind_gap_walk.py [P3.1.1|P3.2.1]
"""
from __future__ import annotations

import argparse
import datetime as dt
import importlib.util
import json
import pathlib
import subprocess
import sys
import tempfile

ROOT = pathlib.Path(__file__).resolve().parents[3]


def load_module(path: pathlib.Path, name: str):
    spec = importlib.util.spec_from_file_location(name, path)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    return module


def fixture_census() -> dict:
    return {
        "baseline": {"date": "2026-01-01", "git_sha": "a" * 40},
        "counts": {"routes": 2, "actions": 2, "attrs": 2, "manual": 0},
        "routes": [
            {
                "pattern": "/x",
                "walk": "/x",
                "view": "X",
                "room": "portfolio",
                "owner": "G0",
                "spec": "e2e/x/x.spec.ts",
                "status": "absent",
            },
            {
                "pattern": "/y",
                "walk": "/y",
                "view": "Y",
                "room": "portfolio",
                "owner": "G0",
                "spec": "e2e/y/y.spec.ts",
                "status": "absent",
            },
        ],
        "actions": [
            {
                "name": "a.one",
                "source": "attr",
                "kind": "internal",
                "effect": "read",
                "confirm": "none",
                "tenancy": "tenant",
                "idempotent": True,
                "timeout_ms": 1,
                "scopes": ["x:read"],
                "metadata_complete": True,
                "status": "present",
            },
            {
                "name": "a.two",
                "source": "attr",
                "kind": "internal",
                "effect": "read",
                "confirm": "none",
                "tenancy": "tenant",
                "idempotent": True,
                "timeout_ms": 1,
                "scopes": ["x:read"],
                "metadata_complete": True,
                "status": "present",
            },
        ],
    }


def fixture_registry() -> dict:
    return {
        "/x": {
            "walk": "/x",
            "app": "/x",
            "room": "portfolio",
            "spec": "e2e/x/x.spec.ts",
            "file": "src/router/routes/core.js",
        },
        "/y": {
            "walk": "/y",
            "app": "/y",
            "room": "portfolio",
            "spec": "e2e/y/y.spec.ts",
            "file": "src/router/routes/core.js",
        },
    }


def synthetic_walk(bwc, tmp: pathlib.Path) -> None:
    """Point the instrument at a fixture walk tree and fixture live sources."""
    walk = tmp / "walk"
    for spec in ("e2e/x/x.spec.ts", "e2e/y/y.spec.ts"):
        path = walk / spec
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text("// fixture spec\n", encoding="utf-8")
    bwc.WALK = walk
    bwc.SPEC_DIR = walk / "e2e"
    bwc.parse_routes = lambda _text: {"/x": {}, "/y": {}}
    bwc.parse_attrs = lambda _files: [{"name": "a.one"}, {"name": "a.two"}]
    bwc.parse_manual = lambda _files: []
    bwc.web_action_names = lambda _census: set()
    bwc.walk_action_names = lambda: set()


def check_p311(bwc, wgc) -> None:
    # The instrument's own rule matrix (the five failure modes) is green.
    rc = bwc.self_test()
    assert rc == 0, f"build-walk-coverage.py --self-test returned {rc}"

    saved = (bwc.WALK, bwc.SPEC_DIR, bwc.parse_routes, bwc.parse_attrs, bwc.parse_manual,
             bwc.web_action_names, bwc.walk_action_names)
    try:
        with tempfile.TemporaryDirectory() as raw:
            synthetic_walk(bwc, pathlib.Path(raw))
            all_caps = {"manifest": True, "sheet": True, "form": True}
            passed = {"e2e/x/x.spec.ts", "e2e/y/y.spec.ts"}

            coverage = bwc.build_coverage(
                fixture_census(), fixture_registry(), [], passed=passed, modules=all_caps
            )
            summary = coverage["summary"]
            assert summary["routes_total"] == 2, summary
            assert summary["routes_verified"] == 2, summary
            assert summary["actions_total"] == 2, summary
            assert summary["actions_schema_rendered"] == 2, summary
            assert coverage["gaps"] == [], f"unexpected gaps: {coverage['gaps']}"
            assert bwc.strict_gaps(coverage) == [], bwc.strict_gaps(coverage)
            assert bwc.unverified_gaps(coverage) == [], bwc.unverified_gaps(coverage)

            # A registered route whose spec did not pass this run fails the verified requirement
            # and the P6 gate: the denominator is the whole population, not a proxy.
            partial = bwc.build_coverage(
                fixture_census(),
                fixture_registry(),
                [],
                passed={"e2e/x/x.spec.ts"},
                modules=all_caps,
            )
            assert partial["summary"]["routes_verified"] == 1, partial["summary"]
            assert partial["summary"]["routes_registered"] == 1, partial["summary"]
            strict = bwc.strict_gaps(partial)
            assert any("/y" in gap and "at P6" in gap for gap in strict), strict
            assert any("/y" in gap for gap in bwc.unverified_gaps(partial))

            # A non-schema-rendered action fails the P6 gate; the counts still equal the
            # population.
            no_sheet = {"manifest": True, "sheet": False, "form": False}
            actions_gap = bwc.build_coverage(
                fixture_census(), fixture_registry(), [], passed=passed, modules=no_sheet
            )
            assert actions_gap["summary"]["actions_total"] == 2, actions_gap["summary"]
            strict_actions = bwc.strict_gaps(actions_gap)
            assert any("a.one" in gap and "schema-rendered" in gap for gap in strict_actions), (
                strict_actions
            )

            # Every exclusion carries its signer (approver), reason, disposition and a future
            # expiry; approved exclusions + covered surfaces equal the whole action population.
            served = wgc.served_population(
                {
                    "operations": {
                        "POST /api/actions/a.one/invocations": "sha",
                        "POST /api/actions/a.two/invocations": "sha",
                    }
                }
            )
            census_names = wgc.census_population(fixture_census())
            assert served == ["a.one", "a.two"], served
            assert served == census_names, census_names

            today = dt.date(2026, 12, 22)
            findings: list[str] = []
            approved = wgc.approved_exclusions(
                [
                    {
                        "surface": "a.two",
                        "signer": "walk client owner",
                        "reason": "lands in the next chunk",
                        "disposition": "plan",
                        "expires": "2027-01-01",
                    }
                ],
                set(served),
                today,
                findings,
            )
            assert findings == [], findings
            assert approved == {"a.two"}, approved
            covered = {"a.one"} | approved
            assert covered == set(served), covered

            unsigned: list[str] = []
            approved_unsigned = wgc.approved_exclusions(
                [
                    {
                        "surface": "a.two",
                        "signer": "",
                        "reason": "",
                        "disposition": "plan",
                        "expires": "2027-01-01",
                    }
                ],
                set(served),
                today,
                unsigned,
            )
            assert approved_unsigned == set(), approved_unsigned
            assert any("no signer" in finding for finding in unsigned), unsigned
            assert any("no reason" in finding for finding in unsigned), unsigned

            expired: list[str] = []
            approved_expired = wgc.approved_exclusions(
                [
                    {
                        "surface": "a.two",
                        "signer": "walk client owner",
                        "reason": "stale",
                        "disposition": "plan",
                        "expires": "2000-01-01",
                    }
                ],
                set(served),
                today,
                expired,
            )
            assert approved_expired == set(), approved_expired
            assert any("expired on 2000-01-01" in finding for finding in expired), expired
    finally:
        (
            bwc.WALK,
            bwc.SPEC_DIR,
            bwc.parse_routes,
            bwc.parse_attrs,
            bwc.parse_manual,
            bwc.web_action_names,
            bwc.walk_action_names,
        ) = saved
    print("ok: P3.1.1 the coverage instrument reads the whole population and every exclusion is signed")


def run_guard(record: dict) -> tuple[int, str, str]:
    with tempfile.TemporaryDirectory() as raw:
        path = pathlib.Path(raw) / "walk-coverage.json"
        path.write_text(json.dumps(record), encoding="utf-8")
        result = subprocess.run(
            [
                sys.executable,
                "-I",
                str(ROOT / "scripts/ci/require-walk-verified.py"),
                str(path),
            ],
            capture_output=True,
            text=True,
            check=False,
        )
        return result.returncode, result.stdout, result.stderr


def check_p321(bwc) -> None:
    # The publish guard refuses the report-less/zero record and accepts a fully verified one.
    zero = {"summary": {"routes_total": 65, "routes_absent": 0, "routes_verified": 0}}
    rc, _out, err = run_guard(zero)
    assert rc == 1, f"a zero-verified record was accepted (rc={rc}): {err}"
    assert "refusing to publish" in err, err

    full = {"summary": {"routes_total": 65, "routes_absent": 0, "routes_verified": 65}}
    rc, out, err = run_guard(full)
    assert rc == 0, f"a fully verified record was refused (rc={rc}): {err}"
    assert "65/65 routes verified" in out, out

    partial = {"summary": {"routes_total": 65, "routes_absent": 0, "routes_verified": 64}}
    rc, _out, err = run_guard(partial)
    assert rc == 1, f"a partially verified record was accepted (rc={rc}): {err}"

    absent = {"summary": {"routes_total": 65, "routes_absent": 5, "routes_verified": 60}}
    rc, _out, err = run_guard(absent)
    assert rc == 0, f"a record with absent rows was refused (rc={rc}): {err}"

    # The record the instrument writes carries the counts, the baseline sha and the report-based
    # verification method.
    saved = (bwc.WALK, bwc.SPEC_DIR, bwc.parse_routes, bwc.parse_attrs, bwc.parse_manual,
             bwc.web_action_names, bwc.walk_action_names)
    try:
        with tempfile.TemporaryDirectory() as raw:
            synthetic_walk(bwc, pathlib.Path(raw))
            record = bwc.build_coverage(
                fixture_census(),
                fixture_registry(),
                [],
                passed={"e2e/x/x.spec.ts", "e2e/y/y.spec.ts"},
                modules={"manifest": True, "sheet": True, "form": True},
            )
    finally:
        (
            bwc.WALK,
            bwc.SPEC_DIR,
            bwc.parse_routes,
            bwc.parse_attrs,
            bwc.parse_manual,
            bwc.web_action_names,
            bwc.walk_action_names,
        ) = saved
    assert record["summary"]["routes_total"] == 2, record["summary"]
    assert record["summary"]["routes_verified"] == 2, record["summary"]
    assert record["summary"]["actions_total"] == 2, record["summary"]
    baseline_sha = record["baseline"]["git_sha"]
    assert len(baseline_sha) == 40 and all(c in "0123456789abcdef" for c in baseline_sha), (
        baseline_sha
    )
    assert "report" in record["method"]["verification"], record["method"]
    assert record["gaps"] == [], record["gaps"]

    # The workflow writes the record from the suite's report, runs the guard, and only then
    # updates the walk-live ref atomically.
    workflow = (ROOT / ".github/workflows/walk.yml").read_text(encoding="utf-8")
    for needle in (
        "build-walk-coverage.py --check --require-verified --gate=P6",
        "--report test-results/walk-report.json",
        "build-walk-coverage.py --write",
        "python3 scripts/ci/require-walk-verified.py docs/evidence/walk-coverage.json",
        "bash scripts/build-walk-ref.sh docs/evidence/walk-coverage.json",
        "refs/heads/walk-live",
        "name: walk-coverage",
    ):
        assert needle in workflow, f"walk.yml lost the publish path step: {needle}"
    guard_at = workflow.index("require-walk-verified.py")
    push_at = workflow.index("$commit:refs/heads/walk-live")
    assert guard_at < push_at, "walk.yml pushes walk-live before the publish guard runs"
    print("ok: P3.2.1 the report carries the counts and baseline sha; the guard refuses a zero record")


def main() -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("key", nargs="?", default="", help="P3.1.1 or P3.2.1")
    args = parser.parse_args()
    bwc = load_module(ROOT / "scripts/build-walk-coverage.py", "keybind_gap_bwc")
    wgc = load_module(ROOT / "scripts/ci/walk-grounding-check.py", "keybind_gap_wgc")
    try:
        if not args.key or args.key == "P3.1.1":
            check_p311(bwc, wgc)
        if not args.key or args.key == "P3.2.1":
            check_p321(bwc)
    except AssertionError as error:
        print(f"FAIL: {args.key or 'walk'} {error}", file=sys.stderr)
        return 1
    except SystemExit as error:
        print(f"FAIL: {args.key or 'walk'} exited: {error}", file=sys.stderr)
        return 1
    if args.key and args.key not in ("P3.1.1", "P3.2.1"):
        print(f"test_keybind_gap_walk: unknown key: {args.key}", file=sys.stderr)
        return 2
    return 0


if __name__ == "__main__":
    sys.exit(main())
