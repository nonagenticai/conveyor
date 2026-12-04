#!/usr/bin/env python3
"""Record a per-project decision record as ``meta.decision_record`` on every project.

The conformance instrument's ``project_decision_record`` rule accepts one of two records per
project: an approved ``kind='adr'`` governed asset whose key is ``adr-NNNN``/``spec-dNN`` and whose
``project_id`` names the project, or a non-empty ``meta.decision_record`` determination.  The
register's own checker makes the first path unusable here — ``check_adrs`` reports
``adr_orphan_row`` for any ``adr-NNNN`` row with no ``docs/decisions/NNNN-*.md`` source — so a
per-project decision is recorded as a determination on the project itself, never as a synthetic
ADR row.

Every determination is composed from the live record, and only from it:

* the project's own facts (status, ``meta.close_reason``, ``meta.reopen_reason``,
  ``meta.viability``, tranche and track);
* its live architecture contracts (id, kind, title, approval);
* its Phase-G compliance reviews (id, outcome, level);
* the closure-review / evidence document the pack already publishes for it.

Where the record names no competing option, the determination says so in ``alternatives_note``
rather than inventing one; a project with no evidence carries an empty ``evidence`` list and the
summary says the record is absent.  ``projects.update`` merges meta, so the write carries only
``decision_record`` and never rewrites the keys the seed owns.

Modes: ``--check`` (default) reads the live record and prints the plan, writing nothing;
``--self-test`` drives the whole plan against an in-memory client and proves idempotency and the
refusals; ``--apply`` writes through the deployed pod's admin CLI with ``--if-match`` and receipts
every call under ``docs/evidence/asset-authoring/programme/<timestamp>/``.
"""

from __future__ import annotations

import argparse
import hashlib
import json
import os
import re
import shlex
import subprocess
import sys
import tempfile
from dataclasses import dataclass
from datetime import datetime, timezone
from pathlib import Path
from typing import Any

REPO_ROOT = Path(__file__).resolve().parent.parent
DETERMINATION_SCHEMA = "project-decision-record/1"
SOURCE = (
    "composed from the live record by scripts/seed-project-decisions.py (issue #1468): the "
    "project row, its architecture contracts, its Phase-G compliance reviews and its published "
    "closure output"
)


# The two GEMBA-WALK narrative rows are this unit's per-project decision record (#1468's division
# map).  They cannot become `adr-NNNN` rows (the register checker reports `adr_orphan_row` for a
# row with no `docs/decisions` source), so their project's determination cites them and the rows
# are archived: a terminal row is history, exempt from the register and from the audit's key rule.
NARRATIVE_ROWS = (
    {"project_key": "GEMBA-WALK", "key": "correction_the_demo_credit_p1_was_resolved_before_the_gemba_walk",
     "id": "01a2328c-6706-71c3-a9d9-bf765184c4db"},
    {"project_key": "GEMBA-WALK", "key": "reopen_gemba_walk_the_pending_closure_review_and_the_owner_s_dir",
     "id": "01a2328a-2a42-7458-b60b-276d2ccd5d9a"},
)


class SeedError(RuntimeError):
    """A refusal: the live state is not what the unit authorises."""


# ── transport ───────────────────────────────────────────────────────────────────────────────


class PodTransport:
    """The deployed pod's admin CLI over ssh — the operator transport, no HTTP scopes."""

    def __init__(self, host: str, ssh_key: str, namespace: str, deployment: str, tenant: str,
                 kubeconfig: str) -> None:
        self.host = host
        self.ssh_key = os.path.expanduser(ssh_key)
        self.namespace = namespace
        self.deployment = deployment
        self.tenant = tenant
        self.kubeconfig = kubeconfig

    def invoke(self, name: str, payload: dict[str, Any], if_match: int | None = None) -> Any:
        remote = (
            f"sudo KUBECONFIG={shlex.quote(self.kubeconfig)} kubectl -n {shlex.quote(self.namespace)} "
            f"exec -i deploy/{shlex.quote(self.deployment)} -- conveyor admin action invoke "
            f"--tenant {shlex.quote(self.tenant)} --name {shlex.quote(name)} --input /dev/stdin"
        )
        if if_match is not None:
            remote += f" --if-match {int(if_match)}"
        command = ["ssh", "-i", self.ssh_key, "-o", "IdentitiesOnly=yes", self.host, remote]
        proc = subprocess.run(
            command, input=json.dumps(payload), capture_output=True, text=True, timeout=120
        )
        if proc.returncode != 0:
            raise SeedError(f"{name} failed ({proc.returncode}): {proc.stderr.strip()[-400:]}")
        try:
            return json.loads(proc.stdout)
        except json.JSONDecodeError as error:
            raise SeedError(f"{name} returned non-JSON ({error}): {proc.stdout[:300]!r}")


class FakeClient:
    """The self-test's in-memory tenant: projects with versions, assets and an If-Match check."""

    def __init__(self) -> None:
        self.projects: dict[str, dict[str, Any]] = {}
        self.assets: dict[str, dict[str, Any]] = {}
        self.calls: list[tuple[str, dict[str, Any], int | None]] = []
        self.writes = 0

    def add(self, **project: Any) -> None:
        project.setdefault("meta", {})
        project.setdefault("version", 1)
        self.projects[project["id"]] = project

    def add_asset(self, **row: Any) -> None:
        row.setdefault("kind", "adr")
        row.setdefault("status", "approved")
        self.assets[row["id"]] = row

    def invoke(self, name: str, payload: dict[str, Any], if_match: int | None = None) -> Any:
        self.calls.append((name, payload, if_match))
        if name == "projects.get":
            project = self.projects.get(payload["id"])
            if project is None:
                raise SeedError(f"no project {payload['id']}")
            return {"project": dict(project), "boards": []}
        if name == "governed_assets.get":
            row = self.assets.get(payload["id"])
            if row is None:
                raise SeedError(f"no asset {payload['id']}")
            return dict(row)
        if name == "decisions.transition":
            row = self.assets.get(payload["id"])
            if row is None:
                raise SeedError(f"no asset {payload['id']}")
            if payload.get("to") != "archived":
                raise SeedError("the fake client only archives")
            row["status"] = "archived"
            return dict(row)
        if name == "projects.update":
            project = self.projects.get(payload["id"])
            if project is None:
                raise SeedError(f"no project {payload['id']}")
            if if_match != project["version"]:
                raise SeedError(f"412 If-Match {if_match} != {project['version']}")
            for key, value in (payload.get("meta") or {}).items():
                if key in {"tranche", "track", "expected_outputs", "closure_outputs"}:
                    raise SeedError(f"meta_key_protected: {key}")
                project["meta"][key] = value
            project["version"] += 1
            self.writes += 1
            return {"project": dict(project), "boards": []}
        raise SeedError(f"the fake client does not implement {name}")


# ── pack reads ──────────────────────────────────────────────────────────────────────────────


def read_json(path: Path) -> Any:
    try:
        return json.loads(path.read_text(encoding="utf-8"))
    except FileNotFoundError:
        raise SeedError(f"{path} is missing — fetch the live pack first (scripts/ci/fetch-design-pack.sh)")
    except json.JSONDecodeError as error:
        raise SeedError(f"{path} is not JSON: {error}")


def read_outputs_js(path: Path) -> list[dict[str, Any]]:
    try:
        text = path.read_text(encoding="utf-8")
    except FileNotFoundError:
        raise SeedError(f"{path} is missing — fetch the live pack first")
    match = re.search(r"window\.CONVEYOR_OUTPUTS\s*=\s*(\{.*\});\s*$", text, re.S)
    if not match:
        raise SeedError(f"{path} has no CONVEYOR_OUTPUTS assignment")
    document = json.loads(match.group(1))
    return list(document.get("outputs") or [])


def load_pack(root: Path) -> dict[str, Any]:
    data = root / "docs" / "design" / "data"
    architecture = read_json(data / "architecture.json")
    outputs = read_outputs_js(root / "docs" / "design" / "docs" / "outputs.js")
    return {
        "projects": read_json(data / "programme.json").get("projects") or [],
        "contracts": architecture.get("contracts") or [],
        "reviews": architecture.get("compliance_reviews") or [],
        "outputs": outputs,
    }


# ── the determination ───────────────────────────────────────────────────────────────────────


def _contract_evidence(contracts: list[dict[str, Any]]) -> list[dict[str, Any]]:
    return [
        {
            "kind": "contract",
            "id": row.get("id"),
            "contract_kind": row.get("kind"),
            "title": row.get("title"),
            "status": row.get("status"),
            "approved_at": row.get("approved_at"),
        }
        for row in contracts
    ]


def _review_evidence(reviews: list[dict[str, Any]]) -> list[dict[str, Any]]:
    return [
        {
            "kind": "compliance_review",
            "id": row.get("id"),
            "outcome": row.get("outcome"),
            "level": row.get("level"),
            "reviewed_at": row.get("reviewed_at"),
        }
        for row in reviews
    ]


def compose_determination(
    project: dict[str, Any],
    contracts: list[dict[str, Any]],
    reviews: list[dict[str, Any]],
    outputs: list[dict[str, Any]],
) -> dict[str, Any]:
    """The per-project determination, from recorded facts only."""
    meta = project.get("meta") or {}
    key = str(project.get("key") or "")
    name = str(project.get("name") or "")
    status = str(project.get("status") or "")
    live_contracts = [row for row in contracts if row.get("status") == "live"]
    cited = (live_contracts or contracts)[:4]
    contract_ids = ", ".join(f"`{row.get('id')}`" for row in cited) or "none"
    review_ids = ", ".join(f"`{row.get('id')}` ({row.get('outcome') or row.get('level') or 'recorded'})"
                           for row in reviews[:4]) or "none"

    if status == "closed":
        reason = str(meta.get("close_reason") or "").strip()
        summary = (
            f"{key} ({name}) is closed. "
            + (f"The recorded close reason: {reason}" if reason else
               "The closure decision is recorded by the project's gates and closure review.")
            + f" The delivery was contracted in {contract_ids}; Phase-G review(s): {review_ids}."
        )
    elif status == "active":
        summary = (
            f"{key} ({name}) is active. The delivery decision is the live contract(s) {contract_ids}; "
            f"the Phase-G review(s) record {review_ids}. No closure decision has been taken."
        )
    elif status == "archived":
        summary = (
            f"{key} ({name}) is archived. The record carries no live delivery; "
            f"contracts on the record: {contract_ids}; reviews: {review_ids}."
        )
    else:
        summary = (
            f"{key} ({name}) is {status or 'in an unrecorded state'}. The record's contracts: "
            f"{contract_ids}; reviews: {review_ids}."
        )

    alternatives: list[str] = []
    if meta.get("reopen_reason"):
        alternatives.append(f"reopen — {meta['reopen_reason']}")
    if meta.get("viability") and str(meta["viability"]).lower() not in {"viable", "yes", "true"}:
        alternatives.append(f"viability verdict — {meta['viability']}")
    determination: dict[str, Any] = {
        "schema": DETERMINATION_SCHEMA,
        "summary": summary,
        "alternatives": alternatives,
        "evidence": _contract_evidence(cited) + _review_evidence(reviews[:4]),
        "source": SOURCE,
    }
    for row in NARRATIVE_ROWS:
        if row["project_key"] == key:
            determination["evidence"].append(
                {
                    "kind": "governed_asset",
                    "id": row["id"],
                    "key": row["key"],
                    "status": "archived",
                    "why": "the project's narrative decision row, archived by this unit",
                }
            )
    closure_docs = [
        row for row in outputs
        if row.get("project_key") == key
        and row.get("category") in {"closure-review", "evidence"}
    ][:2]
    if closure_docs:
        determination["evidence"].append(
            {
                "kind": "document",
                "id": closure_docs[0].get("id"),
                "category": closure_docs[0].get("category"),
                "title": closure_docs[0].get("title"),
            }
        )
    if not alternatives:
        determination["alternatives_note"] = (
            "the record names no recorded competing option for this project; the decision is the "
            "delivered scope and its gates"
        )
    if not determination["evidence"]:
        determination["evidence_note"] = (
            "the live record carries no contract or review for this project; the determination "
            "records that absence rather than inventing evidence"
        )
    for fact, field in (("close_reason", "close_reason"), ("reopen_reason", "reopen_reason"),
                        ("viability", "viability")):
        if meta.get(fact):
            determination[field] = meta[fact]
    return determination


# ── plan and apply ──────────────────────────────────────────────────────────────────────────


@dataclass
class Step:
    action: str  # write | unchanged | archive | unchanged-archive
    project: dict[str, Any]
    current: dict[str, Any]
    determination: dict[str, Any]
    row: dict[str, Any] | None = None


def build_plan(client: Any, pack: dict[str, Any]) -> list[Step]:
    projects = pack["projects"]
    if not projects:
        raise SeedError("the pack carries no projects")
    contracts_by_project: dict[str, list[dict[str, Any]]] = {}
    for row in pack["contracts"]:
        contracts_by_project.setdefault(str(row.get("project_id")), []).append(row)
    reviews_by_project: dict[str, list[dict[str, Any]]] = {}
    for row in pack["reviews"]:
        reviews_by_project.setdefault(str(row.get("project_id")), []).append(row)
    outputs_by_key: dict[str, list[dict[str, Any]]] = {}
    for row in pack["outputs"]:
        outputs_by_key.setdefault(str(row.get("project_key")), []).append(row)

    steps: list[Step] = []
    for project in projects:
        listed = client.invoke("projects.get", {"id": project["id"]})
        current = listed.get("project") or {}
        if str(current.get("id")) != str(project["id"]):
            raise SeedError(f"projects.get returned the wrong project for {project['id']}")
        determination = compose_determination(
            current,
            contracts_by_project.get(str(project["id"]), []),
            reviews_by_project.get(str(project["id"]), []),
            outputs_by_key.get(str(project.get("key")), []),
        )
        existing = (current.get("meta") or {}).get("decision_record")
        action = "unchanged" if existing == determination else "write"
        steps.append(Step(action, current, current, determination))

    for row in NARRATIVE_ROWS:
        live = client.invoke("governed_assets.get", {"id": row["id"]})
        if live.get("kind") != "adr":
            raise SeedError(f"the narrative row {row['key']!r} is kind {live.get('kind')!r}, not adr")
        status = live.get("status")
        if status == "archived":
            steps.append(Step("unchanged-archive", {}, live, {}, row=live))
        elif status == "approved":
            steps.append(Step("archive", {}, live, {}, row=live))
        else:
            raise SeedError(
                f"the narrative row {row['key']!r} is {status!r}; only an approved or archived row "
                "is re-homed"
            )
    return steps


class Receipts:
    def __init__(self, directory: Path) -> None:
        self.directory = directory
        self.directory.mkdir(parents=True, exist_ok=True)
        self.journal = directory.parent / "journal.jsonl"
        self.sequence = 0

    def record(self, action: str, key: str, payload: dict[str, Any], result: Any,
               if_match: int | None) -> None:
        self.sequence += 1
        evidence = self.directory / f"{self.sequence:02d}-{action}-{key}.txt"
        evidence.write_text(
            f"# {action} — {key}\n\n"
            f"at: {datetime.now(timezone.utc).isoformat()}\n"
            f"if-match: {if_match}\n\n"
            "## input\n\n```json\n"
            + json.dumps(payload, indent=1, sort_keys=True)
            + "\n```\n\n## result\n\n```json\n"
            + json.dumps(result, indent=1, sort_keys=True)
            + "\n```\n",
            encoding="utf-8",
        )
        try:
            evidence_ref = str(evidence.relative_to(REPO_ROOT))
        except ValueError:
            evidence_ref = str(evidence)
        with self.journal.open("a", encoding="utf-8") as handle:
            handle.write(
                json.dumps(
                    {
                        "at": datetime.now(timezone.utc).isoformat(),
                        "action": action,
                        "key": key,
                        "if_match": if_match,
                        "input_sha256": hashlib.sha256(
                            json.dumps(payload, sort_keys=True).encode()
                        ).hexdigest(),
                        "evidence": evidence_ref,
                    },
                    sort_keys=True,
                )
                + "\n"
            )


def apply_plan(client: Any, steps: list[Step], receipts: Receipts) -> dict[str, int]:
    counts = {"written": 0, "archived": 0, "unchanged": 0}
    for step in steps:
        if step.action == "unchanged":
            counts["unchanged"] += 1
            continue
        if step.action == "unchanged-archive":
            counts["unchanged"] += 1
            continue
        if step.action == "archive":
            row = step.row or {}
            payload = {"id": row["id"], "to": "archived"}
            result = client.invoke("decisions.transition", payload)
            receipts.record("decisions.transition", str(row.get("key") or row["id"]), payload,
                            result, None)
            counts["archived"] += 1
            continue
        project = step.current
        payload = {"id": project["id"], "meta": {"decision_record": step.determination}}
        version = int(project.get("version") or 0)
        result = client.invoke("projects.update", payload, if_match=version)
        receipts.record("projects.update", str(project.get("key") or project["id"]), payload,
                        result, version)
        counts["written"] += 1
    return counts


# ── self-test ───────────────────────────────────────────────────────────────────────────────


def self_test() -> int:
    pack = {
        "projects": [
            {"id": "p-closed", "key": "S01", "name": "Closed project", "status": "closed",
             "meta": {"close_reason": "delivered and reviewed", "tranche": "1"}},
            {"id": "p-active", "key": "S18", "name": "Active project", "status": "active",
             "meta": {"reopen_reason": "the closure review found the manifest red"}},
            {"id": "p-bare", "key": "T99", "name": "Bare project", "status": "closed", "meta": {}},
            {"id": "p-gemba", "key": "GEMBA-WALK", "name": "The Gemba Walk", "status": "active",
             "meta": {}},
        ],
        "contracts": [
            {"id": "c-1", "project_id": "p-closed", "kind": "delivery_contract", "status": "live",
             "title": "Delivery contract — S01", "approved_at": "2026-11-01"},
            {"id": "c-2", "project_id": "p-active", "kind": "request_for_architecture",
             "status": "live", "title": "Request for Architecture Work — S18",
             "approved_at": "2026-11-02"},
        ],
        "reviews": [
            {"id": "r-1", "project_id": "p-closed", "outcome": "compliant", "level": "compliant",
             "reviewed_at": "2026-11-03"},
        ],
        "outputs": [
            {"id": "d-1", "project_key": "S01", "category": "closure-review",
             "title": "Closure review — S01"},
        ],
    }
    client = FakeClient()
    for project in pack["projects"]:
        client.add(id=project["id"], key=project["key"], name=project["name"],
                   status=project["status"], meta=dict(project["meta"]), version=3)
    for row in NARRATIVE_ROWS:
        client.add_asset(id=row["id"], key=row["key"], project_id="p-gemba")

    steps = build_plan(client, pack)
    assert [step.action for step in steps] == ["write", "write", "write", "write", "archive",
                                               "archive"], steps
    closed = steps[0].determination
    assert "S01 (Closed project) is closed" in closed["summary"], closed["summary"]
    assert "delivered and reviewed" in closed["summary"], closed["summary"]
    assert closed["evidence"][0]["id"] == "c-1", closed["evidence"]
    assert closed["evidence"][-1]["id"] == "d-1", closed["evidence"]
    assert closed["alternatives"] == [] and "alternatives_note" in closed, closed
    active = steps[1].determination
    assert active["alternatives"] == ["reopen — the closure review found the manifest red"], active
    bare = steps[2].determination
    assert bare["evidence"] == [] and "evidence_note" in bare, bare
    gemba = steps[3].determination
    gemba_ids = [row["id"] for row in gemba["evidence"] if row["kind"] == "governed_asset"]
    assert gemba_ids == [row["id"] for row in NARRATIVE_ROWS], gemba_ids

    with tempfile.TemporaryDirectory() as directory:
        receipts = Receipts(Path(directory) / "run1")
        first = apply_plan(client, steps, receipts)
        assert first == {"written": 4, "archived": 2, "unchanged": 0}, first
        assert client.projects["p-closed"]["meta"]["decision_record"] == closed
        assert client.projects["p-closed"]["version"] == 4, "the write bumps the version"
        assert all(client.assets[row["id"]]["status"] == "archived" for row in NARRATIVE_ROWS)
        assert len(list((Path(directory) / "run1").glob("*.txt"))) == 6
        assert (Path(directory) / "journal.jsonl").exists()

        steps = build_plan(client, pack)
        assert [step.action for step in steps] == ["unchanged"] * 4 + ["unchanged-archive"] * 2, steps
        second = apply_plan(client, steps, Receipts(Path(directory) / "run2"))
        assert second == {"written": 0, "archived": 0, "unchanged": 6}, second
        assert client.writes == 4, "the second run writes nothing"

    # A stale If-Match is refused by the engine contract (the fake enforces it).
    client = FakeClient()
    client.add(id="p", key="X", name="X", status="active", meta={}, version=2)
    try:
        client.invoke("projects.update", {"id": "p", "meta": {"decision_record": {}}}, if_match=1)
    except SeedError as error:
        assert "412" in str(error), error
    else:
        raise AssertionError("a stale If-Match was accepted")

    # A protected programme meta key is refused (the fake mirrors the engine's list).
    try:
        client.invoke("projects.update", {"id": "p", "meta": {"tranche": "9"}}, if_match=2)
    except SeedError as error:
        assert "meta_key_protected" in str(error), error
    else:
        raise AssertionError("a protected meta key was accepted")

    print("self-test: 11 checks pass (4 determinations from real facts, the closure document cited, "
          "the recorded reopening quoted, the bare project honest, the GEMBA-WALK rows cited, "
          "4 writes + 2 archives then 6 no-ops, receipts, stale If-Match and protected meta refused)")
    return 0


# ── main ────────────────────────────────────────────────────────────────────────────────────


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    mode = parser.add_mutually_exclusive_group()
    mode.add_argument("--check", action="store_true", help="read the live record and print the plan (default)")
    mode.add_argument("--self-test", action="store_true", help="run the offline fixture tests")
    mode.add_argument("--apply", action="store_true", help="write meta.decision_record on every project")
    parser.add_argument("--root", type=Path, default=REPO_ROOT)
    parser.add_argument(
        "--ssh-host", default=os.environ.get("CONVEYOR_SSH_HOST"),
        help="the ssh host that runs kubectl (env CONVEYOR_SSH_HOST)",
    )
    parser.add_argument(
        "--ssh-key", default=os.environ.get("CONVEYOR_SSH_KEY"),
        help="the ssh identity (env CONVEYOR_SSH_KEY)",
    )
    parser.add_argument("--namespace", default="conveyor")
    parser.add_argument("--deployment", default="conveyor")
    parser.add_argument("--tenant", default="nonagentic")
    parser.add_argument("--kubeconfig", default="/etc/rancher/k3s/k3s.yaml")
    parser.add_argument("--evidence-dir", type=Path, default=Path("docs/evidence/asset-authoring/programme"))
    parser.add_argument("--timestamp", default=None)
    args = parser.parse_args(argv)

    if args.self_test:
        return self_test()
    if not args.ssh_host or not args.ssh_key:
        parser.error("--ssh-host and --ssh-key (or CONVEYOR_SSH_HOST and CONVEYOR_SSH_KEY) are required")

    transport = PodTransport(args.ssh_host, args.ssh_key, args.namespace, args.deployment,
                             args.tenant, args.kubeconfig)
    pack = load_pack(args.root)
    try:
        steps = build_plan(transport, pack)
    except SeedError as error:
        print(f"REFUSED: {error}", file=sys.stderr)
        return 2

    writes = sum(1 for step in steps if step.action == "write")
    archives = sum(1 for step in steps if step.action == "archive")
    print(f"plan: {writes} write, {archives} archive, {len(steps) - writes - archives} unchanged")
    for step in steps:
        if step.action == "write":
            print(f"  write  {step.current.get('key'):14} {step.determination['summary'][:110]}")
        elif step.action == "archive":
            print(f"  archive {(step.row or {}).get('key')}")
    if not args.apply:
        return 0
    if writes == 0 and archives == 0:
        print("apply: nothing to write")
        return 0

    stamp = args.timestamp or datetime.now(timezone.utc).strftime("%Y%m%dT%H%M%SZ")
    receipts = Receipts(args.root / args.evidence_dir / stamp)
    try:
        counts = apply_plan(transport, steps, receipts)
    except SeedError as error:
        print(f"STOPPED: {error}", file=sys.stderr)
        return 3
    print(f"apply: written={counts['written']} archived={counts['archived']} "
          f"unchanged={counts['unchanged']} evidence={args.evidence_dir / stamp}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
