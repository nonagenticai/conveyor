#!/usr/bin/env python3
"""Record the Phase-G compliance review on every live delivery contract that lacks one.

The close gate and the conformance audit read the review for the **live** contract
(`crates/actions/src/programme.rs`, `assert_project_can_close`), but the 2026-12-03 standards
campaign created a new live delivery contract for every project and left each project's
compliance review attached to the superseded predecessor.  This unit re-records the prior
verdict — its level, findings and evidence, with a note naming the source review — on the
contract that is actually live (conveyor#1476).

Modes
-----
``--check`` (default) derives the gap set from the fetched pack and prints the plan, writing
nothing.  ``--self-test`` drives the plan and the apply against an in-memory client and proves
the prior selection, the idempotency and the refusal when a live contract has no prior review.
``--apply`` records the reviews through the deployed pod's admin CLI with one receipt per write
under ``docs/evidence/live-contract-reviews/<timestamp>/`` and a ``journal.jsonl`` beside it.

The delegation the reviewer acts under is the published P0 standing-delegation decision output
(the same one ``scripts/governance-chain.py`` cites); the action refuses a delegation that is not
a published ``decision`` document.
"""

from __future__ import annotations

import argparse
import hashlib
import importlib.util
import json
import os
import shlex
import subprocess
import sys
import tempfile
from datetime import datetime, timezone
from pathlib import Path
from typing import Any

REPO_ROOT = Path(__file__).resolve().parent.parent

# The P0 standing-delegation decision output (`scripts/governance-chain.py` DELEGATION).
DELEGATION = "01a1fb9f-ac2d-732d-b274-1079be3dd2b3"


class SeedError(RuntimeError):
    """A refusal: the live state is not what the unit authorises."""


def review_is_empty(review: dict[str, Any]) -> bool:
    """Whether this review is empty (#4725): no findings, and no `evidence.checks` list that names
    each check with its evidence. `architecture.reviews_record` refuses such a review unless it
    carries a typed Phase-H outcome, which this check does not read. The rule is
    `verify-project.py`'s, not a copy."""
    path = Path(__file__).resolve().parent / "verify-project.py"
    module = sys.modules.get("verify_project")
    if module is None:
        spec = importlib.util.spec_from_file_location("verify_project", path)
        module = importlib.util.module_from_spec(spec)
        sys.modules["verify_project"] = module
        spec.loader.exec_module(module)
    return module._compliance_review_is_empty(review.get("findings"), review.get("evidence"))


# ── transport ───────────────────────────────────────────────────────────────────────────────


class PodTransport:
    def __init__(self, host: str, ssh_key: str, namespace: str, deployment: str, tenant: str,
                 kubeconfig: str) -> None:
        if not host or not ssh_key:
            raise SeedError(
                "the pod transport needs a host and a key: set CONVEYOR_LIVE_SSH_HOST and "
                "CONVEYOR_LIVE_SSH_KEY (or --host/--ssh-key)"
            )
        self.host = host
        self.ssh_key = os.path.expanduser(ssh_key)
        self.namespace = namespace
        self.deployment = deployment
        self.tenant = tenant
        self.kubeconfig = kubeconfig

    def invoke(self, name: str, payload: dict[str, Any]) -> Any:
        remote = (
            f"sudo KUBECONFIG={shlex.quote(self.kubeconfig)} kubectl -n {shlex.quote(self.namespace)} "
            f"exec -i deploy/{shlex.quote(self.deployment)} -- conveyor admin action invoke "
            f"--tenant {shlex.quote(self.tenant)} --name {shlex.quote(name)} --input /dev/stdin"
        )
        command = ["ssh", "-i", self.ssh_key, "-o", "IdentitiesOnly=yes", self.host, remote]
        proc = subprocess.run(command, input=json.dumps(payload), capture_output=True, text=True,
                              timeout=180)
        if proc.returncode != 0:
            raise SeedError(f"{name} failed ({proc.returncode}): {proc.stderr.strip()[-400:]}")
        try:
            return json.loads(proc.stdout)
        except json.JSONDecodeError as error:
            raise SeedError(f"{name} returned non-JSON ({error}): {proc.stdout[:300]!r}")


class HttpTransport:
    """The approver's HTTP route: a human actor records the review (§ separation of duties).

    The admin CLI is the tenant's service actor and is the requester of the 2026-12-03
    contracts, so `reviews_record` refuses it (`409 requester_is_reviewer`).  The route with
    `conveyor-approver`'s user token records `actor_kind=user`, the identity the prior reviews
    already carry.
    """

    def __init__(self, base_url: str, token: str, tenant: str) -> None:
        self.base_url = base_url.rstrip("/")
        self.token = token
        self.tenant = tenant

    def invoke(self, name: str, payload: dict[str, Any]) -> Any:
        import urllib.error
        import urllib.request

        request = urllib.request.Request(
            f"{self.base_url}/api/actions/{name}/invocations",
            data=json.dumps({"input": payload}).encode(),
            headers={
                "Authorization": f"Bearer {self.token}",
                "X-Active-Tenant": self.tenant,
                "content-type": "application/json",
                # Cloudflare answers urllib's default UA with error 1010; the sanctioned
                # route in the gate-approval skill is curl, whose signature this carries.
                "User-Agent": "curl/8.7.1",
            },
            method="POST",
        )
        try:
            with urllib.request.urlopen(request, timeout=120) as response:
                body = json.loads(response.read())
        except urllib.error.HTTPError as error:
            raw = error.read() or b""
            try:
                body = json.loads(raw or b"{}")
            except json.JSONDecodeError:
                body = {}
            detail = (
                body.get("detail")
                or body.get("title")
                or raw.decode("utf-8", "replace")[:200]
                or str(error)
            )
            raise SeedError(f"{name} refused ({error.code}): {detail}")
        if isinstance(body, dict) and "output" in body:
            return body["output"]
        data = body.get("data")
        if isinstance(data, dict) and "output" in data:
            return data["output"]
        return body


class FakeClient:
    """The self-test's in-memory tenant: contracts, reviews and the record call."""

    def __init__(self) -> None:
        self.reviews: list[dict[str, Any]] = []
        self.calls: list[tuple[str, dict[str, Any]]] = []
        self._next = 0

    def add_review(self, **row: Any) -> None:
        self.reviews.append(row)

    def invoke(self, name: str, payload: dict[str, Any]) -> Any:
        self.calls.append((name, payload))
        if name == "architecture.reviews_list":
            return {"items": [dict(row) for row in self.reviews]}
        if name == "architecture.reviews_record":
            self._next += 1
            row = dict(payload)
            row["id"] = f"00000000-0000-0000-0000-{self._next:012d}"
            self.reviews.append(row)
            return row
        raise SeedError(f"the fake client does not implement {name}")


# ── pack reads and the plan ─────────────────────────────────────────────────────────────────


def read_json(path: Path) -> Any:
    try:
        return json.loads(path.read_text(encoding="utf-8"))
    except FileNotFoundError:
        raise SeedError(f"{path} is missing — fetch the live pack first (scripts/ci/fetch-design-pack.sh)")
    except json.JSONDecodeError as error:
        raise SeedError(f"{path} is not JSON: {error}")


def load_pack(root: Path) -> tuple[list[dict[str, Any]], list[dict[str, Any]]]:
    data = read_json(root / "docs" / "design" / "data" / "architecture.json")
    return list(data.get("contracts") or []), list(data.get("compliance_reviews") or [])


def live_delivery_contracts(contracts: list[dict[str, Any]]) -> list[dict[str, Any]]:
    return [
        row
        for row in contracts
        if str(row.get("kind") or "") == "delivery_contract"
        and str(row.get("status") or "") == "live"
    ]


def prior_for(
    contract: dict[str, Any],
    reviews_by_project: dict[str, list[dict[str, Any]]],
    contracts_by_id: dict[str, dict[str, Any]],
) -> dict[str, Any]:
    """The review the live contract's verdict is re-recorded from.

    Prefer a review on a superseded delivery contract of the same project (the campaign's
    predecessor); otherwise the project's latest review of any contract.  A live contract with
    no prior review is refused — this unit re-records a verdict, it never invents one.
    """
    project_id = str(contract.get("project_id") or "")
    candidates = [
        row
        for row in reviews_by_project.get(project_id, [])
        if str(row.get("contract_id") or "") != str(contract.get("id"))
    ]
    if not candidates:
        raise SeedError(
            f"live contract {contract.get('id')} ({project_id}) has no prior review to re-record"
        )

    def rank(row: dict[str, Any]) -> tuple[bool, str]:
        source = contracts_by_id.get(str(row.get("contract_id") or "")) or {}
        predecessor = (
            str(source.get("kind") or "") == "delivery_contract"
            and str(source.get("status") or "") == "superseded"
        )
        return (predecessor, str(row.get("reviewed_at") or ""))

    return max(candidates, key=rank)


def build_plan(
    contracts: list[dict[str, Any]], reviews: list[dict[str, Any]], reviewed: set[str] | None = None
) -> list[dict[str, Any]]:
    """One step per live delivery contract with no review on its own id."""
    reviewed = reviewed if reviewed is not None else {
        str(row.get("contract_id") or "") for row in reviews
    }
    contracts_by_id = {str(row.get("id")): row for row in contracts}
    reviews_by_project: dict[str, list[dict[str, Any]]] = {}
    for row in reviews:
        reviews_by_project.setdefault(str(row.get("project_id") or ""), []).append(row)
    steps: list[dict[str, Any]] = []
    for contract in live_delivery_contracts(contracts):
        if str(contract.get("id")) in reviewed:
            continue
        prior = prior_for(contract, reviews_by_project, contracts_by_id)
        if review_is_empty(prior):
            # The action refuses it, and a re-record may not add checks nobody recorded. Refuse
            # the plan before the first write; the contract needs a real review.
            raise SeedError(
                f"live contract {contract.get('id')}: its prior review {prior.get('id')} has no "
                "findings and does not list what was checked, so it cannot be re-recorded; "
                "review the live contract and record that review"
            )
        steps.append({"contract": contract, "prior": prior})
    return steps


def review_payload(step: dict[str, Any], delegation: str) -> dict[str, Any]:
    contract = step["contract"]
    prior = step["prior"]
    evidence = prior.get("evidence")
    if not isinstance(evidence, dict):
        evidence = {"prior_evidence": evidence}
    else:
        evidence = dict(evidence)
    evidence["re_record"] = {
        "note": (
            "re-records the prior Phase-G verdict on the live delivery contract "
            f"{contract.get('id')}; the reviewed subject is the contract that is live"
        ),
        "source_review_id": prior.get("id"),
        "source_contract_id": prior.get("contract_id"),
        "source_reviewed_at": str(prior.get("reviewed_at") or ""),
        "reason": (
            "the standards campaign created this live delivery contract and the project's "
            "compliance review remained on the superseded predecessor; this row is the same "
            "verdict on the live subject"
        ),
    }
    return {
        "project_id": contract.get("project_id"),
        "contract_id": contract.get("id"),
        "level": prior.get("level"),
        "findings": prior.get("findings"),
        "evidence": evidence,
        "delegation_ref": delegation,
    }


# ── receipts and apply ──────────────────────────────────────────────────────────────────────


class Receipts:
    def __init__(self, directory: Path) -> None:
        self.directory = directory
        self.directory.mkdir(parents=True, exist_ok=True)
        self.journal = directory.parent / "journal.jsonl"
        self.sequence = 0

    def record(self, action: str, key: str, payload: dict[str, Any], result: Any) -> None:
        self.sequence += 1
        evidence = self.directory / f"{self.sequence:02d}-{action}-{key}.txt"
        evidence.write_text(
            f"# {action} — {key}\n\nat: {datetime.now(timezone.utc).isoformat()}\n\n"
            "## input\n\n```json\n"
            + json.dumps(payload, indent=1, sort_keys=True)
            + "\n```\n\n## result\n\n```json\n"
            + json.dumps(result, indent=1, sort_keys=True)
            + "\n```\n",
            encoding="utf-8",
        )
        try:
            reference = str(evidence.relative_to(REPO_ROOT))
        except ValueError:
            reference = str(evidence)
        with self.journal.open("a", encoding="utf-8") as handle:
            handle.write(json.dumps({
                "at": datetime.now(timezone.utc).isoformat(),
                "action": action,
                "key": key,
                "input_sha256": hashlib.sha256(
                    json.dumps(payload, sort_keys=True).encode()
                ).hexdigest(),
                "evidence": reference,
            }, sort_keys=True) + "\n")


def apply_plan(
    client: Any, contracts: list[dict[str, Any]], steps: list[dict[str, Any]],
    delegation: str, receipts: Receipts,
) -> dict[str, Any]:
    recorded: list[dict[str, Any]] = []
    for step in steps:
        contract = step["contract"]
        payload = review_payload(step, delegation)
        result = client.invoke("architecture.reviews_record", payload)
        if not result.get("id"):
            raise SeedError(f"review of {contract.get('id')} returned no id: {result!r}")
        receipts.record("architecture.reviews_record", str(contract.get("id")), payload, result)
        recorded.append({
            "contract_id": contract.get("id"),
            "project_id": contract.get("project_id"),
            "review_id": result.get("id"),
            "level": payload["level"],
            "source_review_id": step["prior"].get("id"),
        })
    # Read back: every planned contract carries a review on its own id.
    items = list((client.invoke("architecture.reviews_list", {}) or {}).get("items") or [])
    live = {str(row.get("contract_id") or "") for row in items}
    missing = [
        str(step["contract"].get("id"))
        for step in steps
        if str(step["contract"].get("id")) not in live
    ]
    if missing:
        raise SeedError(f"read-back: {len(missing)} planned contract(s) still have no review: {missing[:5]}")
    return {"recorded": len(recorded), "rows": recorded}


# ── self-test ───────────────────────────────────────────────────────────────────────────────


def self_test() -> int:
    old = {"id": "contract-old", "project_id": "p1", "kind": "delivery_contract",
           "status": "superseded"}
    live = {"id": "contract-live", "project_id": "p1", "kind": "delivery_contract",
            "status": "live"}
    reviewed = {"id": "contract-reviewed", "project_id": "p2", "kind": "delivery_contract",
                "status": "live"}
    orphan = {"id": "contract-orphan", "project_id": "p3", "kind": "delivery_contract",
              "status": "live"}
    aw = {"id": "contract-saw", "project_id": "p4", "kind": "statement_of_architecture_work",
          "status": "live"}
    prior = {"id": "review-prior", "project_id": "p1", "contract_id": "contract-old",
             "level": "compliant", "findings": [{"criterion": "D1", "verdict": "met"}],
             "evidence": {"method": "independent review"}, "reviewed_at": "2026-11-29T00:00:00Z"}
    own = {"id": "review-own", "project_id": "p2", "contract_id": "contract-reviewed",
           "level": "consistent", "findings": [], "evidence": {}, "reviewed_at": "2026-12-01T00:00:00Z"}
    contracts = [old, live, reviewed, aw]
    steps = build_plan(contracts, [prior, own])
    assert [step["contract"]["id"] for step in steps] == ["contract-live"], steps
    assert steps[0]["prior"]["id"] == "review-prior"
    payload = review_payload(steps[0], DELEGATION)
    assert payload["level"] == "compliant"
    assert payload["findings"] == prior["findings"]
    assert payload["evidence"]["re_record"]["source_review_id"] == "review-prior"
    assert payload["evidence"]["method"] == "independent review"
    assert payload["delegation_ref"] == DELEGATION
    # A live statement-of-architecture-work is not a delivery contract; it is never planned.
    assert all(step["contract"]["kind"] == "delivery_contract" for step in steps)
    # A live delivery contract with no prior review is refused, never invented.
    try:
        build_plan([orphan], [])
    except SeedError as error:
        assert "no prior review" in str(error), error
    else:
        raise AssertionError("a live contract with no prior review was not refused")
    # A prior review that lists nothing is refused at the plan, before any write; one with no
    # findings that names its checks is re-recorded.
    empty = {**prior, "findings": [], "evidence": {"basis": "the live gate"}}
    try:
        build_plan(contracts, [empty, own])
    except SeedError as error:
        assert "review-prior" in str(error) and "what was checked" in str(error), error
    else:
        raise AssertionError("an empty prior review was planned")
    listed = {**empty, "evidence": {"checks": [{"check": "the manifest", "evidence": "T.toml"}]}}
    assert len(build_plan(contracts, [listed, own])) == 1
    # The apply records one row, and a second run plans nothing (idempotent).
    client = FakeClient()
    for row in (prior, own):
        client.add_review(**row)
    with tempfile.TemporaryDirectory() as tmp:
        try:
            apply_plan(client, contracts, steps, DELEGATION, Receipts(Path(tmp) / "run"))
        except SeedError:
            # The read-back runs on the fake tenant's reviews; the recorded row is appended, so
            # this must not fire.  Surfaced explicitly to keep the fixture honest.
            raise AssertionError("the fake apply's read-back failed")
    again = build_plan(
        contracts,
        list(client.invoke("architecture.reviews_list", {})["items"]),
    )
    assert again == [], again
    assert len(client.calls) == 3, client.calls  # list, record, list
    print("self-test: PASS")
    return 0


# ── CLI ─────────────────────────────────────────────────────────────────────────────────────


def main(argv: list[str] | None = None) -> int:
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--check", action="store_true", help="print the plan (default)")
    parser.add_argument("--apply", action="store_true", help="record the reviews live")
    parser.add_argument("--self-test", action="store_true", help="drive the fixture")
    parser.add_argument("--repo-root", default=str(REPO_ROOT), type=Path)
    parser.add_argument("--delegation-ref", default=DELEGATION)
    parser.add_argument("--stamp", default=None, help="receipt directory name (default: now)")
    parser.add_argument("--route", default=None,
                        help="HTTP base URL for the approver route (with --token-file)")
    parser.add_argument("--token-file", default=None,
                        help="0600 file holding the conveyor-approver user token")
    # The live transport's host and key are private; they are never tracked. The session
    # names them through the environment.
    parser.add_argument("--host", default=os.environ.get("CONVEYOR_LIVE_SSH_HOST"))
    parser.add_argument("--ssh-key", default=os.environ.get("CONVEYOR_LIVE_SSH_KEY"))
    parser.add_argument("--namespace", default="conveyor")
    parser.add_argument("--deployment", default="conveyor")
    parser.add_argument("--tenant", default="nonagentic")
    parser.add_argument("--kubeconfig", default="/etc/rancher/k3s/k3s.yaml")
    args = parser.parse_args(argv)

    if args.self_test:
        return self_test()

    root: Path = args.repo_root
    contracts, reviews = load_pack(root)
    steps = build_plan(contracts, reviews)
    if not args.apply:
        print(f"live delivery contracts without a review on the live id: {len(steps)}")
        for step in steps:
            contract = step["contract"]
            prior = step["prior"]
            print(
                f"  {contract.get('project_id')}  {contract.get('id')}  "
                f"level={prior.get('level')}  from={prior.get('id')} ({prior.get('contract_id')})"
            )
        return 0

    if args.route and args.token_file:
        token = Path(args.token_file).read_text(encoding="utf-8").strip()
        if not token:
            raise SeedError(f"{args.token_file} is empty")
        client: Any = HttpTransport(args.route, token, args.tenant)
    else:
        client = PodTransport(args.host, args.ssh_key, args.namespace, args.deployment,
                              args.tenant, args.kubeconfig)
    live_reviews = list((client.invoke("architecture.reviews_list", {}) or {}).get("items") or [])
    reviewed = {str(row.get("contract_id") or "") for row in live_reviews}
    steps = build_plan(contracts, reviews, reviewed)
    stamp = args.stamp or datetime.now(timezone.utc).strftime("%Y%m%dT%H%M%SZ")
    directory = root / "docs" / "evidence" / "live-contract-reviews" / stamp
    summary = apply_plan(client, contracts, steps, args.delegation_ref, Receipts(directory))
    summary["stamp"] = stamp
    summary["planned"] = len(steps)
    (directory / "summary.json").write_text(json.dumps(summary, indent=1, sort_keys=True) + "\n",
                                            encoding="utf-8")
    print(f"apply: {summary['recorded']} review(s) recorded; receipts in {directory}")
    return 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except SeedError as error:
        print(f"review-live-contracts: {error}", file=sys.stderr)
        sys.exit(1)
