#!/usr/bin/env python3
"""Dedicated closed-unit scenario tests for #1924 (walk coverage instrument), gap unit #3422.

#1924 was closed with its scenarios carried by the open GEMBA-WALK chunk #1923; the strict
owner ruling of 2026-12-22 forbids adding its keys to an existing successor test, so these are
dedicated new checks over the current instrument (scripts/build-walk-coverage.py,
scripts/ci/require-walk-verified.py and .github/workflows/walk.yml):

  @verify=P3.1.1 — the coverage instrument reads the whole population: every route and action is
                   verified only by job-backed executed scenario evidence, an approved exclusion
                   (signer, reason, disposition, unexpired expiry) marks a surface excluded, a
                   zero/unexecuted record or a passing spec file never verifies, an absent census
                   route is accepted, and verified-or-excluded counts equal the populations.
  @verify=P3.2.1 — the published record carries the counts and the baseline sha from executed
                   evidence, the publish guard refuses zero/unverified/partial records and accepts
                   fully verified/absent records, and walk.yml downloads the executed evidence,
                   runs the guard before the atomic walk-live ref update.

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


SCENARIO_X = "apps/walk/features/x.feature::/x mounts its destination"
SCENARIO_Y = "apps/walk/features/y.feature::/y mounts its destination"
ROUTE_GROUNDING = {"/x": SCENARIO_X, "/y": SCENARIO_Y}
ACTION_GROUNDING = {"a.one": [SCENARIO_X], "a.two": [SCENARIO_Y]}
ALL_CAPS = {"manifest": True, "sheet": True, "form": True}
BASELINE_SHA = "c" * 40


def synthetic_walk(bwc, tmp: pathlib.Path) -> None:
    """Point the instrument at a fixture walk tree and fixture live sources.

    Patching APP and ACTIONS_SRC to temp fixtures makes the drift scan compare the
    fixture census with the fixture registry/actions, not the repository tree.
    """
    walk = tmp / "walk"
    for spec in ("e2e/x/x.spec.ts", "e2e/y/y.spec.ts"):
        path = walk / spec
        path.parent.mkdir(parents=True, exist_ok=True)
        path.write_text("// fixture spec\n", encoding="utf-8")
    app = tmp / "app.rs"
    app.write_text("// fixture app\n", encoding="utf-8")
    actions = tmp / "actions"
    actions.mkdir(parents=True, exist_ok=True)
    (actions / "fixture.rs").write_text("// fixture action\n", encoding="utf-8")
    bwc.WALK = walk
    bwc.SPEC_DIR = walk / "e2e"
    bwc.APP = app
    bwc.ACTIONS_SRC = actions
    bwc.parse_routes = lambda _text: {"/x": {}, "/y": {}}
    bwc.parse_attrs = lambda _files: [{"name": "a.one"}, {"name": "a.two"}]
    bwc.parse_manual = lambda _files: []
    bwc.web_action_names = lambda _census: set()
    bwc.walk_action_names = lambda: set()


def exercise_evidence(rows: list[dict], *, mode: str = "job", baseline_sha: str = BASELINE_SHA) -> dict:
    """A walk-evidence.json document and the shape build_coverage reads."""
    document = {
        "schema": 1,
        "mode": mode,
        "baseline": {"git_sha": baseline_sha},
        "target": {"origin": "https://walk.example", "identity": "deployed Keycloak login"},
        "features": [
            {"feature": "apps/walk/features/x.feature", "job_id": "job-x", "status": "succeeded"}
        ],
        "scenarios": rows,
    }
    return {
        "path": "walk-evidence.json",
        "mode": mode,
        "baseline_sha": baseline_sha,
        "target": document["target"],
        "rows": {
            bwc_key(row["scenario"]): row
            for row in rows
            if isinstance(row, dict) and isinstance(row.get("scenario"), str) and "::" in row["scenario"]
        },
        "raw": document,
    }


def bwc_key(key: str) -> str:
    """Canonical scenario key, matching build-walk-coverage.canonical_scenario_key."""
    if "::" not in key:
        return key.replace("\\", "/")
    feature, name = key.split("::", 1)
    feature = feature.replace("\\", "/")
    while feature.startswith("./"):
        feature = feature[2:]
    marker = "apps/walk/features/"
    if marker in feature:
        feature = marker + feature.split(marker, 1)[1]
    elif feature.startswith("features/"):
        feature = "apps/walk/" + feature
    elif "/" not in feature and feature.endswith(".feature"):
        feature = marker + feature
    return f"{feature}::{name}"


def passed_row(scenario: str, run_id: str) -> dict:
    return {
        "scenario": scenario,
        "run_id": run_id,
        "result": "passed",
        "report": f"artefacts/{run_id}/report.json",
    }


def check_p311(bwc, wgc) -> None:
    # The instrument's own rule matrix (the failure modes, proxy refusals, exclusions and
    # executed-evidence verification) is green.
    rc = bwc.self_test()
    assert rc == 0, f"build-walk-coverage.py --self-test returned {rc}"

    saved = (
        bwc.WALK, bwc.SPEC_DIR, bwc.APP, bwc.ACTIONS_SRC, bwc.parse_routes,
        bwc.parse_attrs, bwc.parse_manual, bwc.web_action_names, bwc.walk_action_names,
    )
    try:
        with tempfile.TemporaryDirectory() as raw:
            tmp = pathlib.Path(raw)
            synthetic_walk(bwc, tmp)
            census = fixture_census()
            registry = fixture_registry()
            passed_specs = {"e2e/x/x.spec.ts", "e2e/y/y.spec.ts"}
            full_evidence = exercise_evidence(
                [
                    passed_row(SCENARIO_X, "job-x"),
                    passed_row(SCENARIO_Y, "job-y"),
                ]
            )

            # Executed job-backed evidence verifies both routes and both actions; the
            # verified-or-excluded counts equal the whole census population.
            full = bwc.build_coverage(
                census,
                registry,
                [],
                passed=passed_specs,
                modules=ALL_CAPS,
                evidence=full_evidence,
                route_grounding=ROUTE_GROUNDING,
                action_grounding=ACTION_GROUNDING,
            )
            summary = full["summary"]
            assert summary["routes_total"] == 2, summary
            assert summary["routes_absent"] == 0, summary
            assert summary["routes_registered"] == 0, summary
            assert summary["routes_verified"] == 2, summary
            assert summary["routes_excluded"] == 0, summary
            assert summary["routes_verified_or_excluded"] == 2, summary
            assert summary["actions_total"] == 2, summary
            assert summary["actions_ungrounded"] == 0, summary
            assert summary["actions_registered"] == 0, summary
            assert summary["actions_verified"] == 2, summary
            assert summary["actions_excluded"] == 0, summary
            assert summary["actions_verified_or_excluded"] == 2, summary
            assert "actions_schema_rendered" not in summary, summary
            assert full["gaps"] == [], full["gaps"]
            assert bwc.strict_gaps(full) == [], bwc.strict_gaps(full)
            assert bwc.unverified_gaps(full) == [], bwc.unverified_gaps(full)
            assert bwc.evidence_gaps(full) == [], bwc.evidence_gaps(full)
            assert {row["walk"]: row["status"] for row in full["routes"]} == {
                "/x": "verified",
                "/y": "verified",
            }
            assert {row["name"]: row["status"] for row in full["actions"]} == {
                "a.one": "verified",
                "a.two": "verified",
            }
            assert all(row["run_id"] in {"job-x", "job-y"} and row["result"] == "passed"
                       for row in full["routes"] + full["actions"])
            assert full["evidence"]["baseline_sha"] == BASELINE_SHA, full["evidence"]
            assert full["baseline"]["git_sha"] == BASELINE_SHA, full["baseline"]

            # A passing Playwright spec file is no longer verification: without executed
            # evidence every grounded row stays registered and both gates refuse by name.
            proxy = bwc.build_coverage(
                census,
                registry,
                [],
                passed=passed_specs,
                modules=ALL_CAPS,
                evidence=None,
                route_grounding=ROUTE_GROUNDING,
                action_grounding=ACTION_GROUNDING,
            )
            assert proxy["summary"]["routes_verified"] == 0, proxy["summary"]
            assert proxy["summary"]["routes_registered"] == 2, proxy["summary"]
            assert proxy["summary"]["routes_verified_or_excluded"] == 0, proxy["summary"]
            assert proxy["summary"]["actions_verified"] == 0, proxy["summary"]
            assert proxy["summary"]["actions_registered"] == 2, proxy["summary"]
            assert "actions_schema_rendered" not in proxy["summary"], proxy["summary"]
            assert all(row["status"] == "registered" and row["proxy_only"] is True
                       for row in proxy["routes"] + proxy["actions"])
            proxy_unverified = bwc.unverified_gaps(proxy)
            assert any("route /x" in gap and "missing executed evidence" in gap
                       for gap in proxy_unverified), proxy_unverified
            assert any("action a.one" in gap and "missing executed evidence" in gap
                       for gap in proxy_unverified), proxy_unverified
            proxy_strict = bwc.strict_gaps(proxy)
            assert any("route /x" in gap and "missing executed evidence" in gap
                       for gap in proxy_strict), proxy_strict
            assert any("action a.one" in gap and "missing executed evidence" in gap
                       for gap in proxy_strict), proxy_strict

            # A local-mode record, a failed run and a passed row without a run id never
            # verify either.
            local_evidence = exercise_evidence(
                [passed_row(SCENARIO_X, "local-x"), passed_row(SCENARIO_Y, "local-y")],
                mode="local",
            )
            local = bwc.build_coverage(
                census, registry, [], modules=ALL_CAPS, evidence=local_evidence,
                route_grounding=ROUTE_GROUNDING, action_grounding=ACTION_GROUNDING,
            )
            assert local["summary"]["routes_verified"] == 0, local["summary"]
            assert local["summary"]["actions_verified"] == 0, local["summary"]
            assert any("not a job-backed" in gap for gap in bwc.unverified_gaps(local)), (
                bwc.unverified_gaps(local)
            )
            assert any("mode 'local'" in gap for gap in bwc.evidence_gaps(local)), (
                bwc.evidence_gaps(local)
            )

            failed_evidence = exercise_evidence(
                [
                    {**passed_row(SCENARIO_X, "job-x"), "result": "failed"},
                    {**passed_row(SCENARIO_Y, "job-y"), "result": "failed"},
                ]
            )
            failed = bwc.build_coverage(
                census, registry, [], modules=ALL_CAPS, evidence=failed_evidence,
                route_grounding=ROUTE_GROUNDING, action_grounding=ACTION_GROUNDING,
            )
            assert failed["summary"]["routes_verified"] == 0, failed["summary"]
            assert failed["summary"]["actions_verified"] == 0, failed["summary"]
            assert any("route /x" in gap and "failed" in gap
                       for gap in bwc.unverified_gaps(failed)), bwc.unverified_gaps(failed)

            partial_evidence = exercise_evidence([passed_row(SCENARIO_X, "job-x")])
            partial = bwc.build_coverage(
                census, registry, [], modules=ALL_CAPS, evidence=partial_evidence,
                route_grounding=ROUTE_GROUNDING, action_grounding=ACTION_GROUNDING,
            )
            assert partial["summary"]["routes_verified"] == 1, partial["summary"]
            assert partial["summary"]["routes_registered"] == 1, partial["summary"]
            assert partial["summary"]["actions_verified"] == 1, partial["summary"]
            assert partial["summary"]["actions_registered"] == 1, partial["summary"]
            partial_unverified = bwc.unverified_gaps(partial)
            assert any("route /y" in gap for gap in partial_unverified), partial_unverified
            assert any("action a.two" in gap for gap in partial_unverified), partial_unverified

            # An absent census route (no walk registry row yet) is accepted by
            # --require-verified / --check; the strict P6 gate still names it.
            absent = bwc.build_coverage(
                census,
                {"/x": registry["/x"]},
                [],
                passed=passed_specs,
                modules=ALL_CAPS,
                evidence=exercise_evidence(
                    [passed_row(SCENARIO_X, "job-x"), passed_row(SCENARIO_Y, "job-y")]
                ),
                route_grounding=ROUTE_GROUNDING,
                action_grounding=ACTION_GROUNDING,
            )
            assert absent["summary"]["routes_total"] == 2, absent["summary"]
            assert absent["summary"]["routes_absent"] == 1, absent["summary"]
            assert absent["summary"]["routes_verified"] == 1, absent["summary"]
            assert absent["summary"]["routes_verified_or_excluded"] == 1, absent["summary"]
            assert bwc.unverified_gaps(absent) == [], bwc.unverified_gaps(absent)
            assert bwc.strict_gaps(absent) == [
                "route /y: absent at P6; missing executed evidence"
            ], bwc.strict_gaps(absent)

            # An approved exclusion (signed, unexpired, disposition plan|exempt) covers the
            # surface without executed evidence; verified + excluded equals the population.
            exemptions = [
                {
                    "surface": "/y",
                    "signer": "walk client owner",
                    "reason": "lands in the next chunk",
                    "disposition": "plan",
                    "expires": "2999-01-01",
                },
                {
                    "surface": "a.two",
                    "signer": "walk client owner",
                    "reason": "deliberate web-only use",
                    "disposition": "exempt",
                    "expires": "2999-01-01",
                },
            ]
            mixed = bwc.build_coverage(
                census,
                registry,
                exemptions,
                modules=ALL_CAPS,
                evidence=partial_evidence,
                route_grounding=ROUTE_GROUNDING,
                action_grounding=ACTION_GROUNDING,
            )
            mixed_summary = mixed["summary"]
            assert mixed_summary["routes_verified"] == 1, mixed_summary
            assert mixed_summary["routes_excluded"] == 1, mixed_summary
            assert mixed_summary["routes_verified_or_excluded"] == 2, mixed_summary
            assert mixed_summary["actions_verified"] == 1, mixed_summary
            assert mixed_summary["actions_excluded"] == 1, mixed_summary
            assert mixed_summary["actions_verified_or_excluded"] == 2, mixed_summary
            assert {row["walk"]: row["status"] for row in mixed["routes"]} == {
                "/x": "verified",
                "/y": "excluded",
            }
            assert {row["name"]: row["status"] for row in mixed["actions"]} == {
                "a.one": "verified",
                "a.two": "excluded",
            }
            assert mixed["gaps"] == [], mixed["gaps"]
            assert bwc.strict_gaps(mixed) == [], bwc.strict_gaps(mixed)
            assert bwc.unverified_gaps(mixed) == [], bwc.unverified_gaps(mixed)

            # An unsigned or expired exclusion is refused and does not cover the surface.
            refused = bwc.build_coverage(
                census,
                registry,
                [
                    {
                        "surface": "/y",
                        "signer": "",
                        "reason": "r",
                        "disposition": "plan",
                        "expires": "2999-01-01",
                    },
                    {
                        "surface": "a.two",
                        "signer": "walk client owner",
                        "reason": "stale",
                        "disposition": "plan",
                        "expires": "2000-01-01",
                    },
                ],
                modules=ALL_CAPS,
                evidence=partial_evidence,
                route_grounding=ROUTE_GROUNDING,
                action_grounding=ACTION_GROUNDING,
            )
            assert refused["summary"]["routes_excluded"] == 0, refused["summary"]
            assert refused["summary"]["actions_excluded"] == 0, refused["summary"]
            assert {row["walk"]: row["status"] for row in refused["routes"]}["/y"] == "registered"
            assert {row["name"]: row["status"] for row in refused["actions"]}["a.two"] == "registered"
            assert any("no signer" in gap for gap in refused["gaps"]), refused["gaps"]
            assert any("expired 2000-01-01" in gap for gap in refused["gaps"]), refused["gaps"]
            refused_unverified = bwc.unverified_gaps(refused)
            assert any("route /y" in gap for gap in refused_unverified), refused_unverified
            assert any("action a.two" in gap for gap in refused_unverified), refused_unverified

            # The population helpers join the served spec and the frozen census exactly;
            # the grounding check independently requires signer, reason and unexpired expiry.
            served = wgc.served_population(
                {
                    "operations": {
                        "POST /api/actions/a.one/invocations": "sha",
                        "POST /api/actions/a.two/invocations": "sha",
                    }
                }
            )
            census_names = wgc.census_population(census)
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
            bwc.WALK, bwc.SPEC_DIR, bwc.APP, bwc.ACTIONS_SRC, bwc.parse_routes,
            bwc.parse_attrs, bwc.parse_manual, bwc.web_action_names, bwc.walk_action_names,
        ) = saved
    print("ok: P3.1.1 the coverage instrument reads the whole population and every exclusion is signed")


def run_guard(record: dict, evidence_doc: dict | None = None, expected_sha: str | None = None) -> tuple[int, str, str]:
    with tempfile.TemporaryDirectory() as raw:
        tmp = pathlib.Path(raw)
        path = tmp / "walk-coverage.json"
        path.write_text(json.dumps(record), encoding="utf-8")
        command = [
            sys.executable,
            "-I",
            str(ROOT / "scripts/ci/require-walk-verified.py"),
            str(path),
        ]
        if evidence_doc is not None:
            evidence_path = tmp / "walk-evidence.json"
            evidence_path.write_text(json.dumps(evidence_doc), encoding="utf-8")
            command += ["--evidence", str(evidence_path)]
        if expected_sha is not None:
            command += ["--expected-sha", expected_sha]
        result = subprocess.run(command, capture_output=True, text=True, check=False)
        return result.returncode, result.stdout, result.stderr


def check_p321(bwc) -> None:
    saved = (
        bwc.WALK, bwc.SPEC_DIR, bwc.APP, bwc.ACTIONS_SRC, bwc.parse_routes,
        bwc.parse_attrs, bwc.parse_manual, bwc.web_action_names, bwc.walk_action_names,
    )
    try:
        with tempfile.TemporaryDirectory() as raw:
            tmp = pathlib.Path(raw)
            synthetic_walk(bwc, tmp)
            census = fixture_census()
            registry = fixture_registry()
            passed_specs = {"e2e/x/x.spec.ts", "e2e/y/y.spec.ts"}
            full_evidence = exercise_evidence(
                [
                    passed_row(SCENARIO_X, "job-x"),
                    passed_row(SCENARIO_Y, "job-y"),
                ]
            )
            full = bwc.build_coverage(
                census,
                registry,
                [],
                passed=passed_specs,
                modules=ALL_CAPS,
                evidence=full_evidence,
                route_grounding=ROUTE_GROUNDING,
                action_grounding=ACTION_GROUNDING,
            )
            partial_evidence = exercise_evidence([passed_row(SCENARIO_X, "job-x")])
            partial = bwc.build_coverage(
                census,
                registry,
                [],
                modules=ALL_CAPS,
                evidence=partial_evidence,
                route_grounding=ROUTE_GROUNDING,
                action_grounding=ACTION_GROUNDING,
            )
            proxy = bwc.build_coverage(
                census,
                registry,
                [],
                passed=passed_specs,
                modules=ALL_CAPS,
                evidence=None,
                route_grounding=ROUTE_GROUNDING,
                action_grounding=ACTION_GROUNDING,
            )
            absent = bwc.build_coverage(
                census,
                {"/x": registry["/x"]},
                [],
                passed=passed_specs,
                modules=ALL_CAPS,
                evidence=full_evidence,
                route_grounding=ROUTE_GROUNDING,
                action_grounding=ACTION_GROUNDING,
            )
            exemptions = [
                {
                    "surface": "/y",
                    "signer": "walk client owner",
                    "reason": "lands in the next chunk",
                    "disposition": "plan",
                    "expires": "2999-01-01",
                },
                {
                    "surface": "a.two",
                    "signer": "walk client owner",
                    "reason": "deferred",
                    "disposition": "exempt",
                    "expires": "2999-01-01",
                },
            ]
            excluded = bwc.build_coverage(
                census,
                registry,
                exemptions,
                modules=ALL_CAPS,
                evidence=partial_evidence,
                route_grounding=ROUTE_GROUNDING,
                action_grounding=ACTION_GROUNDING,
            )
    finally:
        (
            bwc.WALK, bwc.SPEC_DIR, bwc.APP, bwc.ACTIONS_SRC, bwc.parse_routes,
            bwc.parse_attrs, bwc.parse_manual, bwc.web_action_names, bwc.walk_action_names,
        ) = saved

    # The record built from executed evidence carries the real counts, run ids and the
    # baseline sha from the executed-evidence record (not the census baseline).
    summary = full["summary"]
    assert summary["routes_total"] == 2, summary
    assert summary["routes_absent"] == 0, summary
    assert summary["routes_verified"] == 2, summary
    assert summary["routes_excluded"] == 0, summary
    assert summary["routes_verified_or_excluded"] == 2, summary
    assert summary["actions_total"] == 2, summary
    assert summary["actions_verified"] == 2, summary
    assert summary["actions_excluded"] == 0, summary
    assert summary["actions_verified_or_excluded"] == 2, summary
    assert full["baseline"]["git_sha"] == BASELINE_SHA, full["baseline"]
    assert full["baseline"]["census_git_sha"] == fixture_census()["baseline"]["git_sha"], (
        full["baseline"]
    )
    evidence = full["evidence"]
    assert evidence["baseline_sha"] == BASELINE_SHA, evidence
    assert evidence["counts"]["scenarios_total"] == 2, evidence["counts"]
    assert evidence["counts"]["scenarios_passed"] == 2, evidence["counts"]
    assert evidence["counts"]["scenarios_failed"] == 0, evidence["counts"]
    assert evidence["counts"]["scenarios_unavailable"] == 0, evidence["counts"]
    assert evidence["run_ids"] == {SCENARIO_X: "job-x", SCENARIO_Y: "job-y"}, evidence["run_ids"]
    for row in full["routes"] + full["actions"]:
        assert row["status"] == "verified", row
        assert row["run_id"] in evidence["run_ids"].values(), row
        assert row["result"] == "passed", row
    assert full["gaps"] == [], full["gaps"]

    # The publish guard accepts the fully verified record with the matching executed
    # evidence and expected sha, and names the counts, baseline and run ids it proved.
    rc, out, err = run_guard(full, full_evidence["raw"], BASELINE_SHA)
    assert rc == 0, f"a fully verified record was refused (rc={rc}): {err}"
    assert "2 routes and 2 actions verified-or-excluded from executed evidence" in out, out
    assert f"baseline {BASELINE_SHA}" in out, out
    assert "2 run ids" in out, out

    # A different expected sha is refused naming both shas.
    other_sha = "d" * 40
    rc, _out, err = run_guard(full, full_evidence["raw"], other_sha)
    assert rc == 1, f"a mismatched baseline sha was accepted (rc={rc}): {err}"
    assert "baseline sha mismatch" in err and BASELINE_SHA in err and other_sha in err, err

    # A zero/unverified record (no executed evidence, proxy rows only) is refused.
    rc, _out, err = run_guard(proxy, None, BASELINE_SHA)
    assert rc == 1, f"a zero-verified record was accepted (rc={rc}): {err}"
    assert "missing executed-evidence record block" in err, err
    assert "0 routes verified or excluded" in err and "refusing a zero record" in err, err
    assert "0 actions verified or excluded" in err, err
    assert "status 'registered' is not verified or excluded" in err, err

    # A partial record (one of two routes/actions executed) is refused naming the
    # unverified counts and rows.
    rc, _out, err = run_guard(partial, partial_evidence["raw"], BASELINE_SHA)
    assert rc == 1, f"a partially verified record was accepted (rc={rc}): {err}"
    assert "routes verified+excluded 1 != registered 2" in err, err
    assert "actions verified+excluded 1 != total 2" in err, err
    assert "route /y: status 'registered' is not verified or excluded" in err, err
    assert "action a.two: status 'registered' is not verified or excluded" in err, err

    # An absent census route is not a publication gap: verified-or-excluded equals the
    # registered population (total minus absent) and the guard accepts the record.
    assert absent["summary"]["routes_total"] == 2, absent["summary"]
    assert absent["summary"]["routes_absent"] == 1, absent["summary"]
    assert absent["summary"]["routes_verified"] == 1, absent["summary"]
    assert absent["summary"]["routes_verified_or_excluded"] == 1, absent["summary"]
    rc, out, err = run_guard(absent, full_evidence["raw"], BASELINE_SHA)
    assert rc == 0, f"a record with an absent census route was refused (rc={rc}): {err}"
    assert "1 routes and 2 actions verified-or-excluded from executed evidence" in out, out

    # Approved exclusions count as covered without a run id; the guard accepts verified +
    # excluded rows.
    assert excluded["summary"]["routes_verified"] == 1, excluded["summary"]
    assert excluded["summary"]["routes_excluded"] == 1, excluded["summary"]
    assert excluded["summary"]["routes_verified_or_excluded"] == 2, excluded["summary"]
    assert excluded["summary"]["actions_verified"] == 1, excluded["summary"]
    assert excluded["summary"]["actions_excluded"] == 1, excluded["summary"]
    assert excluded["summary"]["actions_verified_or_excluded"] == 2, excluded["summary"]
    rc, out, err = run_guard(excluded, partial_evidence["raw"], BASELINE_SHA)
    assert rc == 0, f"a record with approved exclusions was refused (rc={rc}): {err}"
    assert "2 routes and 2 actions verified-or-excluded from executed evidence" in out, out

    # The workflow downloads the executed evidence and coverage, runs the instrument on
    # that evidence, and runs the publish guard before the atomic walk-live ref update.
    workflow = (ROOT / ".github/workflows/walk.yml").read_text(encoding="utf-8")
    for needle in (
        "build-walk-coverage.py --check --require-verified --gate=P6",
        "--report test-results/walk-report.json",
        "build-walk-coverage.py --write",
        "name: walk-coverage",
        "name: walk-evidence",
    ):
        assert needle in workflow, f"walk.yml lost the publish path step: {needle}"
    assert workflow.count("--evidence ../../docs/evidence/walk-evidence/walk-evidence.json") >= 2, (
        "walk.yml must feed the executed-evidence record to both the P6 gate and the write"
    )
    publish_start = workflow.index("\n  publish:\n")
    publish = workflow[publish_start:]
    for needle in (
        "require-walk-verified.py docs/evidence/walk-coverage.json",
        "--evidence docs/evidence/walk-evidence/walk-evidence.json",
        '--expected-sha "$GITHUB_SHA"',
        "build-walk-ref.sh docs/evidence/walk-coverage.json",
        "$commit:refs/heads/walk-live",
        "refs/heads/walk-live",
        "name: walk-coverage",
        "name: walk-evidence",
    ):
        assert needle in publish, f"walk.yml publish job lost: {needle}"
    guard_at = publish.index("require-walk-verified.py docs/evidence/walk-coverage.json")
    push_at = publish.index("$commit:refs/heads/walk-live")
    assert guard_at < push_at, "walk.yml pushes walk-live before the publish guard runs"
    print("ok: P3.2.1 the executed record carries the counts and baseline sha; the guard refuses a zero record")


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
