#!/usr/bin/env python3
"""Scenario tests for the standing-project tranche-exit rule (conveyor#4597).

Run through the harness:
    bash scripts/ci/tests/standing_projects.sh STAND.1
    bash scripts/ci/tests/standing_projects.sh all

The passing fixture holds the seven real PLATFORM packages, the committed declaration and the
committed plan. Every rule has a negative control that changes one fact and must refuse the exit.
Offline: committed files and a temporary directory only.
"""

from __future__ import annotations

import contextlib
import copy
import importlib.util
import io
import json
import os
import re
import subprocess
import sys
import tempfile
import uuid
from pathlib import Path
from typing import Any, Callable
from unittest import mock

ROOT = Path(__file__).resolve().parents[3]
sys.path.insert(0, str(ROOT / "scripts"))
import standing_projects as standing  # noqa: E402
import tranche_exit_gate as gate  # noqa: E402

RECORD = ROOT / "docs/plans/architecture/owner-decisions-2026-12-30.md"
HEAD = "1" * 40
OLD = "0" * 40
PLATFORM = "01a1d039-0d39-79ce-84b6-1173b94bc67f"
OTHER = "01a1d039-0000-7000-8000-000000000001"
EVIDENCE = "scripts/tranche_exit_gate.py"
BASELINE_PACKAGES = {
    "01a1fdd8-cdf3-7108-aac5-0cec790e988d": "CI and runners available",
    "01a1fdd8-ce5c-70c8-87be-2dd12bf61cb0": "Registry and ingress available",
    "01a1fdd8-cedd-74c2-bad5-a22aa9918c87": "Postgres primary, backups and restore",
    "01a1fdd8-cf24-737d-a364-b0bdc88eac00": "Shared workflows and archetypes",
}
PLAN_PACKAGES = {
    "01a2c1ac-273a-743d-a31d-c204ab939466": "PLATFORM — architecture contract and scope baseline",
    "01a2c1ac-10e8-726c-874d-21c3597cdf63": (
        "PLATFORM — One service = one database = one database user (CON-07)"
    ),
    "01a2c1ac-3cef-70dd-beac-8a5bebc6c836": "PLATFORM — No local Rust compilation (CON-08)",
}
PACKAGES = {**BASELINE_PACKAGES, **PLAN_PACKAGES}
FIRST = next(iter(BASELINE_PACKAGES))

Docs = dict[str, Any]
Change = Callable[[Docs], None]


def package(package_id: str, title: str, project_id: str = PLATFORM) -> Docs:
    return {
        "id": package_id,
        "kind": "work_package",
        "project_id": project_id,
        "title": title,
        "status": "accepted",
        "card_id": f"card-{package_id}",
        "evidence": [EVIDENCE],
    }


def fixture() -> Docs:
    """A snapshot where PLATFORM meets every standing condition, and OTHER is an open project."""
    nodes = [package(node_id, title) for node_id, title in PACKAGES.items()]
    # Each run has a UUID, a pinned spec version and an executor's step, as #4543's rule needs.
    cards, runs, steps = [], [], []
    for node in nodes:
        card = node["card_id"]
        run_id, step_id = (str(uuid.uuid5(uuid.NAMESPACE_URL, f"{kind}/{card}")) for kind in ("run", "step"))
        cards.append(
            {
                "id": card,
                "spec": {
                    "version": 1,
                    "scenarios": [{"key": "S1", "verify": "S1"}],
                    "dod": [
                        {
                            "scenario": "S1",
                            "verified": True,
                            "evidence": [
                                {"scenario": "S1", "run_id": run_id, "path": EVIDENCE}
                            ],
                        }
                    ],
                },
            }
        )
        runs.append(
            {
                "id": run_id,
                "card_id": card,
                "status": "succeeded",
                "scenario_keys": ["S1"],
                "work_package_spec_version": 1,
            }
        )
        steps.append(
            {
                "id": step_id,
                "run_id": run_id,
                "status": "succeeded",
                "scenario_keys": ["S1"],
                "action": "verify.command",
            }
        )
    return {
        "manifest": {"git_sha": HEAD, "generated_at": "2026-12-30T00:00:00Z"},
        "programme": {
            "projects": [
                {"id": PLATFORM, "key": "PLATFORM", "status": "active", "meta": {"tranche": 0}},
                {"id": OTHER, "key": "OTHER", "status": "active", "meta": {"tranche": 0}},
            ]
        },
        "msp": {
            "wbs_nodes": nodes,
            "project_baselines": [
                {
                    "project_id": PLATFORM,
                    "kind": "scope",
                    "approved_by": "approver",
                    "taken_by": "taker",
                    "created_at": "2026-11-21",
                    "snapshot": {
                        "frozen": True,
                        "wbs": [
                            {"id": node_id, "kind": "work_package", "title": title}
                            for node_id, title in BASELINE_PACKAGES.items()
                        ],
                    },
                }
            ],
            "register_items": [
                {"project_id": PLATFORM, "kind": kind, "status": "open"}
                for kind in standing.REGISTER_KINDS
            ],
            "benefit_profiles": [
                {
                    "id": "b1",
                    "project_id": PLATFORM,
                    "reference": "B-PLATFORM",
                    "baseline": {
                        "value": 0,
                        "unit": "packages",
                        "method": "count accepted rows",
                        "measured_at": "2026-12-01",
                        "evidence": {"reading": "0 packages"},
                    },
                }
            ],
            "benefit_transitions": [
                {
                    "id": "t1",
                    "benefit_id": "b1",
                    "baseline_measured_at": "2026-12-01",
                    "enacted_at": "2026-12-10",
                    "post_measured_at": "2026-12-20",
                    "post_value": 3,
                    "evidence": {"reading": "3 packages"},
                }
            ],
        },
        "work": {"cards": cards, "runs": runs, "run_steps": steps},
        "architecture": {},
        "artefacts": {},
        "receipts": {"PLATFORM": (HEAD, "green"), "OTHER": (HEAD, "green")},
        "register": {"packages": []},
    }


def judge(change: Change | None = None, ongoing: list[Docs] | None = None) -> Docs:
    """Judge tranche 0 over the fixture after one change, through the real gate."""
    docs = fixture()
    if change is not None:
        change(docs)
    declared = copy.deepcopy(standing.load_declaration())
    if ongoing is not None:
        declared["PLATFORM"]["ongoing_packages"] = ongoing
    with tempfile.TemporaryDirectory(prefix="standing-") as work:
        snapshot, evidence = Path(work) / "data", Path(work) / "evidence"
        snapshot.mkdir()
        evidence.mkdir()
        (Path(work) / "docs").mkdir()
        (Path(work) / "docs" / "outputs.js").write_text(
            'window.CONVEYOR_OUTPUTS = {"outputs": []};\n', encoding="utf-8"
        )
        for name in ("manifest", "programme", "msp", "work", "architecture", "artefacts"):
            (snapshot / f"{name}.json").write_text(json.dumps(docs[name]), encoding="utf-8")
        for key, (sha, verdict) in docs["receipts"].items():
            receipt = {
                "verdict": verdict,
                "snapshot": {"git_sha": sha},
                "checks": [{"id": key, "result": "pass"}],
            }
            (evidence / f"{key}.json").write_text(json.dumps(receipt), encoding="utf-8")
        # The rework register is derived from a full design pack; the real P0 check reads this one.
        with (
            mock.patch.object(standing._verifier(), "_REWORK_CACHE", docs["register"]),
            mock.patch.object(standing, "load_declaration", lambda: declared),
        ):
            return gate.judge_snapshot(snapshot, evidence, 0)


def member(report: Docs, key: str = "PLATFORM") -> Docs:
    return next(row for row in report["members"] if row["key"] == key)


def expect(condition: Any, message: str, gaps: list[str]) -> None:
    if not condition:
        gaps.append(message)


def refused(label: str, needle: str, gaps: list[str], change: Change | None = None, **kw: Any) -> None:
    report = judge(change, **kw)
    row = member(report)
    expect(not report["ready"], f"{label}: the exit was not refused", gaps)
    expect(row["state"] != "green", f"{label}: PLATFORM is green", gaps)
    expect(needle in row["reason"], f"{label}: the reason lacks {needle!r}: {row['reason']}", gaps)


def passes(label: str, gaps: list[str], change: Change | None = None, **kw: Any) -> Docs:
    report = judge(change, **kw)
    expect(report["ready"], f"{label}: refused: {report['blocking']}", gaps)
    return report


def node(docs: Docs, node_id: str = FIRST) -> Docs:
    return next(row for row in docs["msp"]["wbs_nodes"] if row["id"] == node_id)


def ongoing(*ids: str) -> list[Docs]:
    return [{"id": i, "title": PACKAGES[i], "reason": "service work"} for i in ids]


def scenario_1() -> list[str]:
    """Only PLATFORM is declared; a malformed declaration refuses the exit."""
    gaps: list[str] = []
    expect(set(standing.load_declaration()) == {"PLATFORM"}, "the declared set changed", gaps)
    good = json.loads(standing.DECLARATION.read_text(encoding="utf-8"))

    def row(document: Docs) -> Docs:
        return document["projects"][0]

    def put(field: str, value: Any) -> Change:
        return lambda document: row(document).__setitem__(field, value)

    def decide(field: str, value: Any) -> Change:
        return lambda document: row(document)["decision"].__setitem__(field, value)

    entry = {"id": FIRST, "title": "T", "reason": "R"}
    changes: dict[str, Change] = {
        "wrong schema": lambda d: d.__setitem__("schema", "standing-projects/v2"),
        "unknown top field": lambda d: d.__setitem__("extra", 1),
        "projects not a list": lambda d: d.__setitem__("projects", {}),
        "unknown project field": put("closed", False),
        "missing field": lambda d: row(d).pop("ongoing_packages"),
        "bad project id": put("project_id", "PLATFORM"),
        "tranche as text": put("tranche", "0"),
        "tranche as boolean": put("tranche", False),
        "another project on this decision": put("key", "REMED"),
        "declared twice": lambda d: d["projects"].append(copy.deepcopy(row(d))),
        "unknown decision": decide("id", "NOT-RECORDED"),
        "no decider": decide("decided_by", ""),
        "date differs from the record": decide("date", "2026-12-29"),
        "record elsewhere": decide("record", "docs/plans/03-DELIVERY.md"),
        "record escapes the tree": decide("record", "../owner-decisions-2026-12-30.md"),
        "record without the row": lambda d: row(d)["decision"].update(
            date="2026-12-29", record="docs/plans/architecture/owner-decisions-2026-12-29.md"
        ),
        "ongoing not a list": put("ongoing_packages", None),
        "ongoing without a reason": put("ongoing_packages", [{**entry, "reason": " "}]),
        "ongoing listed twice": put("ongoing_packages", [entry, entry]),
    }
    twice = json.dumps(good).replace('"schema":', f'"schema": "{standing.SCHEMA}", "schema":', 1)
    texts = {"not JSON": "{", "field given twice": twice}
    for label, change in changes.items():
        document = copy.deepcopy(good)
        change(document)
        texts[label] = json.dumps(document)
    load = standing.load_declaration
    with tempfile.TemporaryDirectory(prefix="standing-decl-") as work:
        path = Path(work) / "declaration.json"
        for label, text in {"control": json.dumps(good), **texts, "missing file": ""}.items():
            path.unlink(missing_ok=True)
            if label != "missing file":
                path.write_text(text, encoding="utf-8")
            with mock.patch.object(standing, "load_declaration", lambda: load(path)):
                # An unrelated tranche with a green member: a doubtful declaration refuses it too.
                report = gate.judge_snapshot_docs(
                    {"git_sha": HEAD, "generated_at": "x"},
                    {"projects": [{"key": "A", "meta": {"tranche": 4}}]},
                    receipts_dir(Path(work), "A"),
                    4,
                )
            if label == "control":
                expect(report["ready"], f"control refused: {report['blocking']}", gaps)
            else:
                named = any("declaration is refused" in line for line in report["blocking"])
                expect(not report["ready"] and named, f"{label}: not refused", gaps)
        # The cited row must open with the exact ruling for this project, once.
        root, row_start = Path(work) / "tree", "| `PLATFORM-STANDING` | "
        record = root / row(good)["decision"]["record"]
        record.parent.mkdir(parents=True)
        ruling = f"{row_start}`PLATFORM` is a standing project: it stays. |"
        records = {
            "exact": ruling,
            "no such word": f"{row_start}`PLATFORM` closes with tranche 0. |",
            "denied": f"{row_start}`PLATFORM` is not a standing project: it closes. |",
            "outstanding": f"{row_start}`PLATFORM` is an outstanding project: it stays. |",
            "committee": f"{row_start}`PLATFORM` is a standing committee: it stays. |",
            "another project": f"{row_start}`REMED` is a standing project: not `PLATFORM`. |",
            "two rows": f"{ruling}\n{row_start}`PLATFORM` is closed. |",
        }
        for label, text in records.items():
            record.write_text(text + "\n", encoding="utf-8")
            try:
                load(root=root)
                accepted = True
            except standing.DeclarationError:
                accepted = False
            expect(accepted is (label == "exact"), f"record {label}: accepted is {accepted}", gaps)
    return gaps


def receipts_dir(work: Path, key: str) -> Path:
    evidence = work / "evidence"
    evidence.mkdir(exist_ok=True)
    (evidence / f"{key}.json").write_text(
        json.dumps(
            {"verdict": "green", "snapshot": {"git_sha": HEAD}, "checks": [{"result": "pass"}]}
        ),
        encoding="utf-8",
    )
    return evidence


def scenario_2() -> list[str]:
    """A manifest, a live meta field or an environment variable declares nothing."""
    gaps: list[str] = []

    def claim(docs: Docs) -> None:
        docs["programme"]["projects"][1]["meta"].update(
            standing=True, measured_status="standing", viability="rework"
        )

    names = ("STANDING", "STANDING_PROJECTS", "CONVEYOR_STANDING_PROJECTS")
    with mock.patch.dict(os.environ, {name: "OTHER" for name in names}):
        claimed = member(judge(claim), "OTHER")
    expect("standing" not in claimed, "live meta or the environment made OTHER standing", gaps)
    expect(claimed == member(judge(), "OTHER"), "the claim changed OTHER's verdict", gaps)
    for path in ("scripts/standing_projects.py", "scripts/tranche_exit_gate.py"):
        source = (ROOT / path).read_text(encoding="utf-8")
        for token in ("os.environ", "getenv", "tomllib", "acceptance/programme"):
            expect(token not in source, f"{path} reads {token}", gaps)
    return gaps


def scenario_3() -> list[str]:
    """Every delivered package is accepted with verified evidence; nothing passes vacuously."""
    gaps: list[str] = []
    row = member(passes("all seven accepted", gaps))
    expect(set(row["standing"]["delivered"]) == set(PACKAGES), "delivered is not the seven", gaps)

    def reopen(docs: Docs) -> None:
        node(docs)["status"] = "open"

    refused("an open unlisted package", "neither accepted nor declared ongoing", gaps, reopen)
    listed = passes("the same package listed as ongoing", gaps, reopen, ongoing=ongoing(FIRST))
    expect(member(listed)["standing"]["ongoing"] == [FIRST], "ongoing is not reported", gaps)
    expect(PACKAGES[FIRST] in member(listed)["reason"], "the ongoing package is not named", gaps)

    refused("no evidence", "no evidence path", gaps, lambda d: node(d).update(evidence=[]))
    refused(
        "evidence not in the tree", "is not a path in the tree", gaps,
        lambda d: node(d).update(evidence=["the restore drill's receipt"]),
    )
    refused("no scenario run", "scenario 'S1'", gaps, lambda d: d["work"].update(runs=[]))
    refused(
        "an unverified DoD row", "is not verified", gaps,
        lambda d: d["work"]["cards"][0]["spec"]["dod"][0].update(verified=False),
    )

    def all_open(docs: Docs) -> None:
        for row in docs["msp"]["wbs_nodes"]:
            row["status"] = "open"

    refused("all seven ongoing", "no delivered work package", gaps, all_open, ongoing=ongoing(*PACKAGES))
    refused(
        "no packages at all", "no delivered work package", gaps,
        lambda d: d["msp"].update(wbs_nodes=[]),
    )
    refused("an accepted package listed as ongoing", "not open", gaps, ongoing=ongoing(FIRST))
    unknown = [{"id": OTHER, "title": "T", "reason": "R"}]
    refused("an unknown ongoing package", "has no live row", gaps, ongoing=unknown)
    wrong = [{**ongoing(FIRST)[0], "title": "Another title"}]
    refused("an ongoing package with another title", "another live title", gaps, reopen, ongoing=wrong)

    def drop(node_id: str) -> Change:
        return lambda d: d["msp"]["wbs_nodes"].remove(node(d, node_id))

    refused("a baseline package without a live row", "scope baseline package", gaps, drop(FIRST))
    refused("a plan package without a live row", "matches 0 live rows", gaps, drop(next(iter(PLAN_PACKAGES))))
    refused(
        "an extra open live package", "neither accepted nor declared ongoing", gaps,
        lambda d: d["msp"]["wbs_nodes"].append({**package(OTHER, "New work"), "status": "open"}),
    )
    refused(
        "no approved scope baseline", "no approved, frozen scope baseline", gaps,
        lambda d: d["msp"]["project_baselines"][0].update(approved_by=None),
    )
    refused(
        "a self-approved scope baseline", "no approved, frozen scope baseline", gaps,
        lambda d: d["msp"]["project_baselines"][0].update(approved_by="taker"),
    )

    def baseline(docs: Docs) -> Docs:
        return docs["msp"]["project_baselines"][0]

    unusable: dict[str, Change] = {
        "a schedule baseline": lambda d: baseline(d).update(kind="schedule"),
        "an unfrozen baseline": lambda d: baseline(d)["snapshot"].update(frozen=False),
        "another project's baseline": lambda d: baseline(d).update(project_id=OTHER),
    }
    for label, change in unusable.items():
        refused(label, "no approved, frozen scope baseline", gaps, change)

    def second(created_at: str, wbs: list[Docs]) -> Change:
        def change(docs: Docs) -> None:
            extra = copy.deepcopy(baseline(docs))
            extra.update(created_at=created_at)
            extra["snapshot"]["wbs"] = wbs
            docs["msp"]["project_baselines"].append(extra)
        return change

    gone = [{"id": OTHER, "kind": "work_package", "title": "Gone"}]
    for label, created_at in {"older": "2026-11-01", "newer": "2026-12-01"}.items():
        change = second(created_at, gone)
        refused(f"a package only in the {label} baseline", "Gone", gaps, change)

    def emptied(docs: Docs) -> None:
        second("2026-12-01", [])(docs)
        drop(FIRST)(docs)

    refused("a newer empty baseline", "names no work package", gaps, second("2026-12-01", []))
    refused("an empty baseline and a deleted package", PACKAGES[FIRST], gaps, emptied)
    refused(
        "a package moved to another project", "scope baseline package", gaps,
        lambda d: node(d).update(project_id=OTHER),
    )
    foreign = {**package("01a1d039-0000-7000-8000-000000000002", "Theirs", OTHER), "status": "open"}
    passes("another project's open package", gaps, lambda d: d["msp"]["wbs_nodes"].append(foreign))
    refused(
        "an id on two rows, the open one first", "is on 2 live rows", gaps,
        lambda d: d["msp"]["wbs_nodes"].insert(0, {**node(d), "status": "open"}),
    )
    for value in (".", "scripts"):
        refused(
            f"evidence {value!r}", "is a directory", gaps,
            lambda d, value=value: node(d).update(evidence=[value]),
        )
    docs = fixture()
    found = standing.classify_packages(
        standing.load_declaration()["PLATFORM"], docs["msp"], {"projects": [], "wbs_nodes": []}
    )[2]
    expect(found == ["the plan has no row for the project"], f"a plan without it: {found}", gaps)
    return gaps


def evaluator_order_gate(tranche: int) -> Docs:
    """G8 of the real nine-gate evaluator for OTHER, green, in a tranche without PLATFORM."""
    docs = fixture()
    docs["programme"]["projects"].pop(0)
    docs["programme"]["projects"][0]["meta"]["tranche"] = tranche
    docs["msp"]["tranches"] = [{"id": "t", "number": tranche, "state": "authorised"}]
    with tempfile.TemporaryDirectory(prefix="standing-g8-") as work:
        base = Path(work)
        for name in ("data", "manifests", "tree", "out", "bin"):
            (base / name).mkdir()
        for name in ("manifest", "programme", "msp", "work", "architecture", "artefacts"):
            (base / "data" / f"{name}.json").write_text(json.dumps(docs[name]), encoding="utf-8")
        evidence = receipts_dir(base, "OTHER")
        offline = base / "bin" / "gh"
        offline.write_text("#!/bin/sh\nexit 1\n", encoding="utf-8")
        offline.chmod(0o755)
        options = {
            "--project": "OTHER", "--snapshot": base / "data", "--evidence-dir": evidence,
            "--manifest-dir": base / "manifests", "--claims-ledger": base / "none.json",
            "--baseline": base / "none.json", "--tree-root": base / "tree",
            "--closure-seed": base / "none.json", "--closure-outputs": base / "none",
            "--closure-registry": "", "--closure-owners": base / "none.json", "--out": base / "out",
        }
        run = subprocess.run(
            [
                sys.executable, str(ROOT / "scripts/ci/nine_gate_evaluator.py"), "--json",
                *(str(part) for option in options.items() for part in option),
            ],
            cwd=ROOT, capture_output=True, text=True, timeout=300, check=True,
            env={**os.environ, "PATH": f"{base / 'bin'}{os.pathsep}{os.environ['PATH']}"},
        )
    return json.loads(run.stdout)["projects"]["OTHER"]["gates"]["G8"]


def scenario_4() -> list[str]:
    """The receipt, open-P0, register, benefit and identity conditions still bind."""
    gaps: list[str] = []
    passes("control", gaps)

    def receipt(sha: str, verdict: str) -> Change:
        return lambda d: d["receipts"].update(PLATFORM=(sha, verdict))

    refused("a red receipt", "receipt red", gaps, receipt(HEAD, "red"))
    refused("a stale receipt", "receipt stale", gaps, receipt(OLD, "green"))
    refused("no receipt", "receipt missing", gaps, lambda d: d["receipts"].pop("PLATFORM"))
    p0 = {"key": "K", "severity": "P0", "status": "open", "owner_project": "PLATFORM"}
    refused("an open P0", "open P0", gaps, lambda d: d["register"].update(packages=[p0]))
    refused("no register derivation", "open P0", gaps, lambda d: d["register"].clear())
    for kind in standing.REGISTER_KINDS:
        def archive(docs: Docs, kind: str = kind) -> None:
            for row in docs["msp"]["register_items"]:
                if row["kind"] == kind:
                    row["status"] = "archived"
        refused(f"no live {kind} row", f"kind {kind}", gaps, archive)
    refused("no benefit profile", "benefit:", gaps, lambda d: d["msp"].update(benefit_profiles=[]))
    refused("no transition", "benefit:", gaps, lambda d: d["msp"].update(benefit_transitions=[]))
    refused(
        "another project id", "id differs", gaps,
        lambda d: d["programme"]["projects"][0].update(id=OTHER),
    )
    refused(
        "a live row that is not active", "not active", gaps,
        lambda d: d["programme"]["projects"][0].update(status="closed"),
    )
    refused("unreadable work", "could not run", gaps, lambda d: d.update(work=[1]))

    def move(docs: Docs) -> None:
        docs["programme"]["projects"][0]["meta"]["tranche"] = 1

    moved = judge(move)
    named = any("names another tranche" in line for line in moved["blocking"])
    expect(not moved["ready"] and named, "moving PLATFORM to another tranche was accepted", gaps)

    # The rule runs on the row with the declared key, so losing that row must refuse, not skip.
    def rename(docs: Docs) -> None:
        docs["programme"]["projects"][0]["key"] = "PLATFORM2"
        docs["receipts"]["PLATFORM2"] = (HEAD, "green")
        node(docs)["status"] = "open"

    def rename_and_move(docs: Docs) -> None:
        rename(docs)
        docs["programme"]["projects"][0]["meta"]["tranche"] = 1

    def replace(docs: Docs) -> None:
        rename(docs)
        docs["programme"]["projects"][0]["id"] = "01a1d039-0000-7000-8000-000000000003"

    lost: dict[str, tuple[Change, str]] = {
        "no PLATFORM row": (lambda d: d["programme"]["projects"].pop(0), "0 live rows match"),
        "a changed key": (rename, "do not both match"),
        "a changed key in another tranche": (rename_and_move, "do not both match"),
        "a changed key and id": (replace, "0 live rows match"),
        "a changed id": (
            lambda d: d["programme"]["projects"][0].update(id=OTHER), "do not both match",
        ),
        "two PLATFORM rows": (
            lambda d: d["programme"]["projects"].append(dict(d["programme"]["projects"][0])),
            "2 live rows match",
        ),
    }
    for label, (change, needle) in lost.items():
        report = judge(change)
        named = any(needle in line for line in report["blocking"])
        expect(not report["ready"] and named, f"{label}: {report['blocking']}", gaps)

    # A declared project in a tranche it is not declared for is refused there too.
    projects = [{"id": PLATFORM, "key": "PLATFORM2", "status": "active", "meta": {"tranche": 4}}]
    with tempfile.TemporaryDirectory(prefix="standing-lost-") as work:
        manifest = {"git_sha": HEAD, "generated_at": "x"}
        elsewhere = gate.judge_snapshot_docs(
            manifest, {"projects": projects}, receipts_dir(Path(work), "PLATFORM2"), 4
        )
        blind = gate.judge_snapshot_docs(
            manifest, fixture()["programme"], receipts_dir(Path(work), "PLATFORM"), 0
        )
    named = any("names another tranche" in line for line in elsewhere["blocking"])
    expect(not elsewhere["ready"] and named, "PLATFORM was accepted in tranche 4", gaps)
    row = member(blind)
    expect(
        row["state"] == "red" and "no snapshot directory" in row["reason"],
        f"no snapshot directory: {row['state']} {row['reason']}", gaps,
    )

    # The nine-gate harness judges tranche 4, so its tranche 0 case without PLATFORM is kept here.
    order = evaluator_order_gate(0)
    expect(
        order["verdict"] == "FAIL" and "PLATFORM is declared standing" in order["detail"],
        f"the evaluator accepted a tranche 0 without PLATFORM: {order}", gaps,
    )
    order = evaluator_order_gate(4)
    expect(order["verdict"] == "PASS", f"control: tranche 4 without PLATFORM: {order}", gaps)

    # Tranche 0 is a number, not a missing one: the review and authorise acts must reach the gate.
    with tempfile.TemporaryDirectory(prefix="standing-number-") as work:
        for number, expected in ((0, 0), (None, "has no number")):
            msp = {
                "tranches": [{"id": "t", "number": number}],
                "tranche_reviews": [{"id": "r", "tranche_id": "t"}],
            }
            (Path(work) / "msp.json").write_text(json.dumps(msp), encoding="utf-8")
            for target in ({"tranche_id": "t"}, {"review_id": "r"}):
                try:
                    resolved: Any = gate.resolve_tranche_number(Path(work), **target)
                except ValueError as error:
                    resolved = "has no number" if "has no number" in str(error) else str(error)
                expect(resolved == expected, f"number {number} by {target}: {resolved!r}", gaps)
    return gaps


def scenario_5() -> list[str]:
    """A project that is not declared keeps the ordinary verdict and gets no relief."""
    gaps: list[str] = []
    projects = fixture()["programme"]["projects"][1:]
    cases = {
        "green": (HEAD, "green"),
        "red": (HEAD, "red"),
        "stale": (OLD, "green"),
        "missing": None,
    }
    for state, receipt in cases.items():
        def change(docs: Docs, receipt: Any = receipt) -> None:
            docs["receipts"].pop("OTHER")
            if receipt is not None:
                docs["receipts"]["OTHER"] = receipt

        report = judge(change)
        row = member(report, "OTHER")
        read = None
        if receipt is not None:
            read = {
                "verdict": receipt[1],
                "snapshot": {"git_sha": receipt[0]},
                "checks": [{"result": "pass"}],
            }
        ordinary = gate.judge_members(projects, HEAD, lambda _key: read)["members"][0]
        expect(row["state"] == state, f"{state}: OTHER is {row['state']}", gaps)
        expect("standing" not in row, f"{state}: OTHER is judged as standing", gaps)
        for field in ("status", "state", "receipt_sha", "verdict"):
            expect(row.get(field) == ordinary.get(field), f"{state}: {field} differs", gaps)
        # The gate has never read project status: an open project blocks through its receipt.
        expect(report["ready"] is (state == "green"), f"{state}: ready is {report['ready']}", gaps)
        expect(member(report)["state"] == "green", f"{state}: PLATFORM changed", gaps)
    return gaps


def scenario_6() -> list[str]:
    """The printed report says "standing, not closed" and never claims closed or done."""
    gaps: list[str] = []
    spec = importlib.util.spec_from_file_location("cte", ROOT / "scripts/check-tranche-exit.py")
    cli = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(cli)

    def closed(docs: Docs) -> None:
        docs["programme"]["projects"][0]["status"] = "closed"

    def reopened(docs: Docs) -> None:
        node(docs)["status"] = "open"

    for label, change in {"ready": None, "open package": reopened, "closed row": closed}.items():
        out = io.StringIO()
        with contextlib.redirect_stdout(out):
            cli.print_report(judge(change))
        lines = [line for line in out.getvalue().splitlines() if "PLATFORM" in line]
        expect(len(lines) == 2, f"{label}: {len(lines)} PLATFORM lines, expected 2", gaps)
        label_text = standing.MISMATCH_LABEL if label == "closed row" else standing.LABEL
        for line in lines:
            expect(label_text in line, f"{label}: the line lacks the label: {line}", gaps)
            if label == "closed row":
                expect(standing.LABEL not in line, f"a closed row is called open: {line}", gaps)
            rest = line.replace(standing.LABEL, "")
            expect(not re.search(r"\b(closed|done)\b", rest, re.I), f"{label}: {line}", gaps)
    return gaps


def scenario_7() -> list[str]:
    """The ruling, the delivered rule, the seven packages and the options are recorded."""
    gaps: list[str] = []
    text = RECORD.read_text(encoding="utf-8")
    for needle in (
        "document: architecture/owner-decisions-2026-12-30",
        "owner: programme-owner (decided 2026-12-30)",
        "does not close with tranche 0",
        "No `owner`, `approved_by` or `SRO` row",
        "tranche_driver.rs",
        "all seven packages must be accepted before tranche 0 can end",
        'answered\n"All seven (Recommended)"',
        "| `A` (in force) |",
        "| `B` |",
        "| `C` |",
    ):
        expect(needle in text, f"the record lacks {needle!r}", gaps)
    for node_id, title in PACKAGES.items():
        expect(f"| `{node_id}` | {title} |" in text, f"the record lacks {title}", gaps)
    # The seven are the declaration's own reading of the committed plan plus the baseline.
    plan = json.loads(standing.PLAN.read_text(encoding="utf-8"))
    planned = {row["title"] for row in standing._plan_packages(plan, "PLATFORM") or []}
    expect(planned == set(PLAN_PACKAGES.values()), f"the plan packages changed: {planned}", gaps)
    declared = standing.load_declaration()["PLATFORM"]
    expect(declared["ongoing_packages"] == [], "option A is recorded but not in force", gaps)
    wiring = (ROOT / "scripts/ci/tests/ci_wiring.sh").read_text(encoding="utf-8")
    expect("bash scripts/ci/tests/standing_projects.sh ||" in wiring, "CI does not run this", gaps)
    return gaps


SCENARIOS: dict[str, Callable[[], list[str]]] = {
    "STAND.1": scenario_1,
    "STAND.2": scenario_2,
    "STAND.3": scenario_3,
    "STAND.4": scenario_4,
    "STAND.5": scenario_5,
    "STAND.6": scenario_6,
    "STAND.7": scenario_7,
}


def main(argv: list[str]) -> int:
    only = argv[1] if len(argv) > 1 else "all"
    if only != "all" and only not in SCENARIOS:
        print(f"usage: test_standing_projects.py [all|{'|'.join(SCENARIOS)}]", file=sys.stderr)
        return 2
    failed = False
    for name, scenario in SCENARIOS.items():
        if only not in ("all", name):
            continue
        gaps = scenario()
        failed = failed or bool(gaps)
        print(f"{'FAIL' if gaps else 'ok'}: {name} {scenario.__doc__}")
        for gap in gaps:
            print(f"  - {gap}")
    return 1 if failed else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
