#!/usr/bin/env python3
"""Re-author the published governance outputs through the governed path (#2083 P2).

The public library serves 258 governance outputs (closure reviews, compliance reviews,
tranche reviews, statements of architecture work, decisions and evidence), and none names
the approval it was published under. The owner decision of 2026-12-10 is that they are
re-authored through the governed path — a new version with the same body, request publish,
a person decides, publish — never edited in place.

This script is the batch:

  * it enumerates the governance rows in `docs/evidence/claims.json` using the same
    `GOVERNANCE` category set `scripts/verify-claims.py` probes;
  * for each row it reads the live document (`documents.get`), composes a NEW version with
    the SAME body (`documents.compose`; `meta.reauthor_of` names the source row), requests
    the publish (`documents.request_publish` at the new row's version) and opens the gate
    (`approvals.request` for `documents.publish` with `meta.target = document/<new id>`, the
    exact target P1's `approved_for_target_tx` lookup requires);
  * it STOPS at the approval gate. It never calls `approvals.decide` and never calls
    `documents.publish`: the approver decides, and the publish runs after this batch. The
    live transport refuses both actions locally, so a live run cannot approve or publish its
    own request even by mistake.

Receipt: every item's source id, new document id, row version, publish-request time and
approval id is printed as JSON on stdout and optionally written with `--receipt PATH`. Run
the population in bounded tranches (`--limit`, default 25; `0` means all) and continue with
`--resume PATH`: a source already composed in that receipt is skipped, because
`documents.compose` is not idempotent.

Gate shape (measured against P1 of #2083 in this branch): `documents.publish` reads the
latest approved `documents.publish` gate whose `meta.target` is exactly `document/<id>`. Its
input carries no `approval_id`, and the action declares no `approval_target`, so the request
names the literal target rather than the `action` + `input` computed-target shape.

The live actions and their scopes: `documents.get` (documents:read), `documents.compose` and
`documents.request_publish` (documents:write), `approvals.request` (approvals:write).

Transport: the `scripts/verify-claims.py` convention — `POST /api/actions/<name>/invocations`
with `{"input": …}`, a bearer read from `--token-file`, and `X-Active-Tenant` when the
principal holds several memberships. `If-Match` carries the row version where the action
requires a precondition.

Usage:
    python3 -I scripts/reauthor-outputs.py --self-test
    python3 -I scripts/reauthor-outputs.py --dry-run --limit 5 --token-file /tmp/t.token
    python3 -I scripts/reauthor-outputs.py --limit 25 --token-file /tmp/t.token \\
        --receipt /tmp/reauthor-receipt.json
    python3 -I scripts/reauthor-outputs.py --limit 25 --token-file /tmp/t.token \\
        --resume /tmp/reauthor-receipt.json --receipt /tmp/reauthor-receipt-2.json

Exit: 0 the batch ran with no failed item; 1 items failed (the receipt names them); 2 the
transport aborted the batch (no bearer, 401/403, unreachable).
"""

from __future__ import annotations

import argparse
import copy
import datetime as dt
import hashlib
import importlib.util
import json
import pathlib
import sys
import urllib.error
import urllib.request

ROOT = pathlib.Path(__file__).resolve().parents[1]
LEDGER = ROOT / "docs" / "evidence" / "claims.json"
DEFAULT_BASE = "https://conveyor.nonagentic.ai"
DEFAULT_TENANT = "nonagentic"
DEFAULT_LIMIT = 25
GATE = "documents.publish"
SCHEMA = "reauthor-receipt/v1"
# The self-test's label for the batch's principal. A live run's requester is the bearer's
# principal, recorded server-side on the approval and read back in `requested_by`.
SERVICE = "service-actor"


class Refusal(Exception):
    """The run refused: a row that cannot be re-authored, or a transport it must surface."""


class TransportError(Exception):
    """The engine (or the network) refused one call; the message is the server's own."""

    def __init__(self, status: int, code: str, detail: str):
        super().__init__(f"{status} {code}: {detail}")
        self.status = status
        self.code = code
        self.detail = detail


def _verify_claims():
    """`scripts/verify-claims.py`, loaded by path: the one register of governance categories
    and the one bearer reader. The file name carries a hyphen, so it is imported by spec."""
    path = ROOT / "scripts" / "verify-claims.py"
    spec = importlib.util.spec_from_file_location("verify_claims", path)
    if spec is None or spec.loader is None:
        raise Refusal(f"cannot import {path}")
    module = importlib.util.module_from_spec(spec)
    # --self-test never reaches this loader; a rehearsal must not leave a __pycache__ behind.
    previous = sys.dont_write_bytecode
    sys.dont_write_bytecode = True
    try:
        spec.loader.exec_module(module)
    finally:
        sys.dont_write_bytecode = previous
    return module


def sha256_text(text: str) -> str:
    return hashlib.sha256(text.encode("utf-8")).hexdigest()


def load_ledger(path: pathlib.Path) -> dict:
    try:
        return json.loads(path.read_text(encoding="utf-8"))
    except OSError as error:
        raise Refusal(f"{path}: {error}") from error
    except json.JSONDecodeError as error:
        raise Refusal(f"{path}: not JSON ({error})") from error


def population(ledger: dict, categories) -> list[dict]:
    """The ledger's published governance output rows, in a stable order."""
    rows = [
        row
        for row in ledger.get("rows", [])
        if isinstance(row, dict)
        and row.get("kind") == "output"
        and row.get("category") in categories
        and row.get("subject")
    ]
    return sorted(rows, key=lambda row: str(row.get("id")))


# --------------------------------------------------------------------------- the plan


def plan_row(row: dict, document: dict, categories) -> dict:
    """One ledger row + its live document -> the governed plan (pure: dicts in, dict out).

    The compose input carries the SAME body. A byte-backed, empty, unpublished or
    out-of-category row is refused rather than composed as a blank or altered version.
    """
    if row.get("kind") != "output":
        raise Refusal(f"{row.get('id')}: not an output row")
    source_id = str(row.get("subject") or "")
    if document.get("id") != source_id:
        raise Refusal(f"{source_id}: the live document answered as {document.get('id')!r}")
    if document.get("status") != "active":
        raise Refusal(f"{source_id}: status {document.get('status')!r}, not active")
    if not document.get("published_at"):
        raise Refusal(f"{source_id}: the source is not published; nothing to re-author")
    category = document.get("category") or row.get("category")
    if category not in categories:
        raise Refusal(f"{source_id}: category {category!r} is not a governance category")
    body = document.get("body")
    if not isinstance(body, str) or not body.strip():
        raise Refusal(
            f"{source_id}: not a text output (no body); a blank version is not a re-author"
        )
    title = str(document.get("title") or row.get("title") or "").strip()
    if not title:
        raise Refusal(f"{source_id}: no title")
    digest = sha256_text(body)
    compose = {
        "title": title,
        "body": body,
        "category": category,
        "meta": {
            "reauthor_of": {
                "claim_id": row.get("id"),
                "document_id": source_id,
                "category": category,
                "sha256": digest,
            }
        },
    }
    if document.get("project_id"):
        compose["project_id"] = document["project_id"]
    if document.get("unit"):
        compose["unit"] = document["unit"]
    return {
        "source_id": source_id,
        "claim_id": row.get("id"),
        "title": title,
        "category": category,
        "body_sha256": digest,
        "compose": compose,
    }


def request_publish_input(composed: dict) -> dict:
    """The author's request on the NEW row; the version is the If-Match the driver sends."""
    if not composed.get("id"):
        raise Refusal("documents.compose returned no id")
    return {"id": composed["id"]}


def approval_request_input(plan: dict, composed: dict) -> dict:
    """The gate that will authorise publishing the new version.

    The target is the literal `document/<id>`: `documents.publish` looks up the latest
    approved gate with exactly that `meta.target` (P1's `approved_for_target_tx`) and its
    input carries no approval id, so `action` + `input` (the computed-target shape) does not
    apply here — a request naming `documents.publish` as an actionable gate is refused.
    """
    document_id = composed.get("id")
    if not document_id:
        raise Refusal("documents.compose returned no id; the gate has no target")
    return {
        "gate": GATE,
        "kind": "gate",
        "target": f"document/{document_id}",
        "proposed_input": {"id": document_id, "publish": True},
        "description": (
            f"Re-author the {plan['category']} output {plan['source_id']} as a new version "
            f"with the same body (sha256 {plan['body_sha256'][:12]}), then publish "
            f"{document_id} under this gate."
        ),
    }


# --------------------------------------------------------------------------- the transport


class HttpTransport:
    """`POST /api/actions/<name>/invocations`, the `verify-claims` convention.

    `actor` is a test-double label, never sent: a live principal is the bearer's, and the
    engine derives the requester from it. `approvals.decide` and `documents.publish` are
    refused here, before any request is built — the batch has no path that signs or
    publishes its own work.
    """

    def __init__(self, base: str, token: str, tenant: str | None = None, timeout: int = 60):
        self.base = base.rstrip("/")
        self.token = token
        self.tenant = tenant
        self.timeout = timeout

    def invoke(
        self,
        action: str,
        payload: dict,
        *,
        actor: str | None = None,
        if_match: int | str | None = None,
        approval_id: str | None = None,
    ):
        if action == "approvals.decide":
            raise Refusal(
                "approvals.decide is not part of this batch: the approver decides, never "
                "the requester"
            )
        if action == "documents.publish":
            raise Refusal(
                "documents.publish is not part of this batch: it runs only after the "
                "approver's decision"
            )
        body: dict = {"input": payload}
        if approval_id:
            body["approval_id"] = approval_id
        request = urllib.request.Request(
            f"{self.base}/api/actions/{action}/invocations",
            data=json.dumps(body).encode(),
            method="POST",
        )
        request.add_header("Authorization", f"Bearer {self.token}")
        request.add_header("User-Agent", "conveyor-reauthor-outputs/1")
        request.add_header("Content-Type", "application/json")
        if self.tenant:
            request.add_header("X-Active-Tenant", self.tenant)
        if if_match is not None:
            request.add_header("If-Match", str(if_match))
        try:
            with urllib.request.urlopen(request, timeout=self.timeout) as response:
                status, raw = response.status, response.read()
        except urllib.error.HTTPError as error:
            status, raw = error.code, error.read()
        except urllib.error.URLError as error:
            raise TransportError(0, "transport", str(error.reason)) from error
        try:
            document = json.loads(raw) if raw else {}
        except json.JSONDecodeError as error:
            raise TransportError(
                status, "non_json", raw.decode("utf-8", "replace")[:200]
            ) from error
        if status >= 300:
            code = document.get("type") if isinstance(document, dict) else None
            detail = document.get("detail") if isinstance(document, dict) else None
            raise TransportError(status, str(code or "refused"), str(detail or "no detail"))
        return unwrap(document)


def unwrap(body):
    """The invocation envelope `{output, request_id, duration_ms}` (or a bare document)."""
    if isinstance(body, dict):
        for key in ("output", "data"):
            if key in body:
                return body[key]
    return body


def load_resume(path: pathlib.Path) -> set[str]:
    """The source ids a prior receipt composed; a dry-run receipt resumes nothing."""
    try:
        receipt = json.loads(path.read_text(encoding="utf-8"))
    except OSError as error:
        raise Refusal(f"{path}: {error}") from error
    except json.JSONDecodeError as error:
        raise Refusal(f"{path}: not JSON ({error})") from error
    if receipt.get("schema") != SCHEMA:
        raise Refusal(f"{path}: not a {SCHEMA} receipt")
    return {
        str(item["source_id"])
        for item in receipt.get("items", [])
        if isinstance(item, dict) and item.get("source_id") and item.get("document_id")
    }


# --------------------------------------------------------------------------- the batch


def run_batch(
    transport,
    rows: list[dict],
    *,
    categories,
    limit: int = DEFAULT_LIMIT,
    dry_run: bool = False,
    resume=(),
    actor: str | None = None,
    progress=None,
) -> dict:
    """compose -> request publish -> open the gate, per row. Never decide, never publish."""
    say = progress or (lambda _event: None)
    receipt = {
        "schema": SCHEMA,
        "generated_at": dt.datetime.now(dt.timezone.utc).replace(microsecond=0).isoformat(),
        "gate": GATE,
        "dry_run": dry_run,
        "limit": limit,
        "population": len(rows),
        "items": [],
        "skipped": [],
        "failed": [],
    }
    attempted = 0
    for row in rows:
        if limit and attempted >= limit:
            break
        source_id = str(row.get("subject") or "")
        if source_id in resume:
            receipt["skipped"].append(
                {"source_id": source_id, "reason": "composed in the resume receipt"}
            )
            continue
        attempted += 1
        try:
            document = transport.invoke("documents.get", {"id": source_id})
            plan = plan_row(row, document, categories)
            if dry_run:
                receipt["items"].append(
                    {
                        "source_id": plan["source_id"],
                        "claim_id": plan["claim_id"],
                        "title": plan["title"],
                        "category": plan["category"],
                        "body_sha256": plan["body_sha256"],
                        "state": "planned",
                    }
                )
                say(
                    f"plan {source_id}: {plan['category']} {plan['title']!r} "
                    f"sha256 {plan['body_sha256'][:12]}"
                )
                continue
            composed = transport.invoke("documents.compose", plan["compose"])
            requested = transport.invoke(
                "documents.request_publish",
                request_publish_input(composed),
                if_match=composed.get("version"),
            )
            if requested.get("published_at") is not None:
                raise Refusal(
                    f"{source_id}: request_publish returned a published row; the review "
                    "step must not publish"
                )
            gate = transport.invoke(
                "approvals.request", approval_request_input(plan, composed), actor=actor
            )
            item = {
                "source_id": plan["source_id"],
                "claim_id": plan["claim_id"],
                "title": plan["title"],
                "category": plan["category"],
                "body_sha256": plan["body_sha256"],
                "document_id": composed.get("id"),
                "version": composed.get("version"),
                "request_version": requested.get("version"),
                "publish_requested_at": requested.get("publish_requested_at"),
                "published_at": requested.get("published_at"),
                "approval_id": gate.get("id"),
                "requested_by": gate.get("requested_by"),
                "state": "in review: approval pending",
            }
            receipt["items"].append(item)
            say(
                f"review {source_id} -> {item['document_id']} v{item['version']}; "
                f"gate {item['approval_id']} pending"
            )
        except TransportError as error:
            receipt["failed"].append({"source_id": source_id, "reason": str(error)})
            say(f"FAIL {source_id}: {error}")
            # No bearer, no grant and no route fail every following row identically: stop and
            # leave the receipt as the evidence rather than repeating the same refusal.
            if error.status in (0, 401, 403):
                receipt["aborted"] = str(error)
                break
        except Refusal as error:
            receipt["failed"].append({"source_id": source_id, "reason": str(error)})
            say(f"REFUSE {source_id}: {error}")
    return receipt


def write_receipt(receipt: dict, path: pathlib.Path) -> None:
    path.write_text(json.dumps(receipt, indent=2, sort_keys=True) + "\n", encoding="utf-8")


# --------------------------------------------------------------------------- self-test fixtures


class FakeTransport:
    """The engine's answers, recorded: the self-test's proof of the batch's call order.

    It implements the two server rules this flow depends on: `approvals.request` computes
    the gate's target from the named action's input, and `approvals.decide` refuses the
    requester (SPEC_V2 §5.4, the store's `record_decision_tx`). `documents.publish` is
    never expected and fails loudly.
    """

    def __init__(self, documents: dict):
        self.documents = copy.deepcopy(documents)
        self.calls: list[dict] = []
        self.requesters: dict[str, str | None] = {}
        self._next = 0

    def invoke(
        self,
        action: str,
        payload: dict,
        *,
        actor: str | None = None,
        if_match=None,
        approval_id: str | None = None,
    ):
        self.calls.append(
            {
                "action": action,
                "input": copy.deepcopy(payload),
                "actor": actor,
                "if_match": if_match,
            }
        )
        if action == "documents.get":
            document = self.documents.get(payload.get("id"))
            if document is None:
                raise TransportError(404, "not_found", "such document")
            return copy.deepcopy(document)
        if action == "documents.compose":
            self._next += 1
            document = {
                "id": f"new-{self._next}",
                "version": 1,
                "title": payload["title"],
                "body": payload["body"],
                "category": payload.get("category"),
                "content_hash": sha256_text(payload["body"]),
                "publishable": False,
                "published_at": None,
                "publish_requested_at": None,
            }
            self.documents[document["id"]] = document
            return copy.deepcopy(document)
        if action == "documents.request_publish":
            document = self.documents[payload["id"]]
            if if_match != document["version"]:
                raise TransportError(412, "precondition", "If-Match does not match")
            document["version"] += 1
            document["publish_requested_at"] = "2026-12-10T00:00:00+00:00"
            return copy.deepcopy(document)
        if action == "approvals.request":
            if payload.get("gate") != GATE or payload.get("kind") != "gate":
                raise TransportError(
                    422, "invalid_value", "the request is not a documents.publish gate"
                )
            target = payload.get("target")
            proposed = payload.get("proposed_input") or {}
            if target != f"document/{proposed.get('id')}":
                raise TransportError(
                    422, "invalid_value", "the target is not document/<proposed id>"
                )
            gate_id = f"approval-{len(self.requesters) + 1}"
            self.requesters[gate_id] = actor
            return {
                "id": gate_id,
                "gate": payload["gate"],
                "status": "pending",
                "target": target,
                "requested_by": actor,
                "version": 1,
            }
        if action == "approvals.decide":
            if actor == self.requesters.get(payload.get("approval_id")):
                raise TransportError(
                    409, "conflict", "the requester cannot decide their own gate"
                )
            return {"id": payload.get("approval_id"), "status": "approved"}
        if action == "documents.publish":
            raise AssertionError("the batch published a document; only the decision may")
        raise AssertionError(f"unexpected action {action}")


def _self_test_rows() -> list[dict]:
    return [
        {
            "id": "output:doc-1",
            "kind": "output",
            "category": "closure-review",
            "subject": "doc-1",
            "title": "Closure review one",
            "evidence": {"detail": {"status": 200, "gate": None}},
        },
        {
            "id": "output:doc-2",
            "kind": "output",
            "category": "decision",
            "subject": "doc-2",
            "title": "Decision two",
            "evidence": {"detail": {"status": 200, "gate": None}},
        },
    ]


def _self_test_documents() -> dict:
    return {
        "doc-1": {
            "id": "doc-1",
            "title": "Closure review one",
            "category": "closure-review",
            "body": "# Closure review\n\nThe unit closed against its definition of done.\n",
            "status": "active",
            "published_at": "2026-12-09T10:00:00+00:00",
            "project_id": None,
            "unit": "tranche-0",
        },
        "doc-2": {
            "id": "doc-2",
            "title": "Decision two",
            "category": "decision",
            "body": "# Decision\n\nAdopt the governed re-authoring.\n",
            "status": "active",
            "published_at": "2026-12-09T10:00:00+00:00",
            "project_id": "project-1",
            "unit": None,
        },
    }


def self_test() -> int:
    """Fixtures only: no network, no files, no estate."""
    cases = 0
    categories = (
        "closure-review",
        "compliance-review",
        "tranche-review",
        "statement-of-architecture-work",
        "decision",
        "evidence",
    )
    rows = _self_test_rows()
    documents = _self_test_documents()

    # @verify=GATE.3 — a batch re-versions each body as a new version in review, with the
    # same body, and publishes nothing until the approver decides.
    transport = FakeTransport(documents)
    receipt = run_batch(transport, rows, categories=categories, limit=0, actor=SERVICE)
    assert receipt["failed"] == [], receipt["failed"]
    assert len(receipt["items"]) == len(rows), receipt["items"]
    by_source = {item["source_id"]: item for item in receipt["items"]}
    new_ids = set()
    for row in rows:
        item = by_source[row["subject"]]
        source = documents[row["subject"]]
        assert item["document_id"] != row["subject"], "an edit, not a new version"
        new_ids.add(item["document_id"])
        composed = transport.documents[item["document_id"]]
        assert composed["body"] == source["body"], "the body changed"
        assert item["body_sha256"] == sha256_text(source["body"]), item["body_sha256"]
        assert composed["published_at"] is None and not composed["publishable"]
        assert isinstance(item["publish_requested_at"], str), "not in review"
        assert item["version"] == 1 and item["request_version"] == 2, item
        assert item["approval_id"] in transport.requesters, item
    writes = [
        call["action"] for call in transport.calls if call["action"] != "documents.get"
    ]
    assert writes == [
        "documents.compose",
        "documents.request_publish",
        "approvals.request",
    ] * len(rows), writes
    assert "documents.publish" not in writes
    assert "approvals.decide" not in writes
    for call in transport.calls:
        if call["action"] != "approvals.request":
            continue
        assert call["input"]["gate"] == GATE, call["input"]
        assert call["input"]["kind"] == "gate", call["input"]
        source = call["input"]["proposed_input"]
        assert source["publish"] is True and source["id"] in new_ids, source
        assert call["input"]["target"] == f"document/{source['id']}", call["input"]
    # A byte-backed row is refused, never composed as a blank version.
    blank = FakeTransport(
        {
            "doc-x": {
                "id": "doc-x",
                "title": "Binary",
                "category": "evidence",
                "body": None,
                "status": "active",
                "published_at": "2026-12-09T10:00:00+00:00",
            }
        }
    )
    blank_row = {
        "id": "output:doc-x",
        "kind": "output",
        "category": "evidence",
        "subject": "doc-x",
    }
    blank_receipt = run_batch(blank, [blank_row], categories=categories, limit=0)
    assert blank_receipt["items"] == [], blank_receipt["items"]
    assert "text output" in blank_receipt["failed"][0]["reason"], blank_receipt["failed"]
    assert [call["action"] for call in blank.calls] == ["documents.get"], blank.calls
    # --dry-run invokes no write; --limit bounds one tranche.
    dry = FakeTransport(documents)
    planned = run_batch(dry, rows, categories=categories, limit=0, dry_run=True)
    assert len(planned["items"]) == len(rows), planned["items"]
    assert {call["action"] for call in dry.calls} == {"documents.get"}, dry.calls
    assert all("document_id" not in item for item in planned["items"])
    bounded = run_batch(FakeTransport(documents), rows, categories=categories, limit=1)
    assert len(bounded["items"]) == 1, bounded["items"]
    cases += 1
    print(
        "reauthor-outputs: self-test GATE.3 — a batch re-versions each body as a new "
        "version in review and publishes nothing ... ok"
    )

    # @verify=GATE.4 — a batch whose requests were opened by the service actor cannot be
    # decided by that same actor: the engine refuses requester == decider and the script
    # surfaces the refusal.
    gate_id = receipt["items"][0]["approval_id"]
    assert transport.requesters[gate_id] == SERVICE, transport.requesters[gate_id]
    try:
        transport.invoke(
            "approvals.decide",
            {"approval_id": gate_id, "decision": "approve"},
            actor=SERVICE,
        )
    except TransportError as error:
        assert error.status == 409, error
        assert "requester cannot decide" in error.detail, error.detail
        surfaced = str(error)
    else:
        raise AssertionError("the requester's own decision was accepted")
    assert "requester cannot decide" in surfaced, surfaced
    # A different principal can decide; the decision alone still publishes nothing.
    decided = transport.invoke(
        "approvals.decide",
        {"approval_id": gate_id, "decision": "approve"},
        actor="conveyor-approver",
    )
    assert decided["status"] == "approved", decided
    assert transport.documents[receipt["items"][0]["document_id"]]["published_at"] is None
    # The live transport cannot send either control action, whatever the caller passes.
    live = HttpTransport("http://127.0.0.1:1", "self-test")
    for action in ("approvals.decide", "documents.publish"):
        try:
            live.invoke(action, {})
        except Refusal as error:
            assert action in str(error), error
        else:
            raise AssertionError(f"{action} was sent by the live transport")
    cases += 1
    print(
        "reauthor-outputs: self-test GATE.4 — the requester cannot decide its own gate ... ok"
    )

    print(f"reauthor-outputs: self-test OK — {cases} cases, no network, no files")
    return 0


# --------------------------------------------------------------------------- CLI


def main(argv=None) -> int:
    parser = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    parser.add_argument("--self-test", action="store_true", help="run the fixture cases")
    parser.add_argument(
        "--ledger", type=pathlib.Path, default=LEDGER, help="the claims ledger"
    )
    parser.add_argument(
        "--token-file",
        type=pathlib.Path,
        help="the machine bearer (`conveyor auth token --out`)",
    )
    parser.add_argument("--base-url", default=DEFAULT_BASE, help="the deployed API")
    parser.add_argument("--tenant", default=DEFAULT_TENANT, help="X-Active-Tenant")
    parser.add_argument(
        "--limit",
        type=int,
        default=DEFAULT_LIMIT,
        help=f"documents to compose (default {DEFAULT_LIMIT}); 0 = the whole population",
    )
    parser.add_argument(
        "--dry-run",
        action="store_true",
        help="read each document and print the plan; invoke no write",
    )
    parser.add_argument("--receipt", type=pathlib.Path, help="write the JSON receipt here")
    parser.add_argument(
        "--resume",
        type=pathlib.Path,
        help="a prior receipt; sources it composed are skipped",
    )
    args = parser.parse_args(argv)

    if args.self_test:
        return self_test()

    if args.limit < 0:
        raise Refusal("--limit must be 0 (all) or a positive count")
    verify_claims = _verify_claims()
    categories = tuple(verify_claims.GOVERNANCE)
    rows = population(load_ledger(args.ledger), categories)
    if not rows:
        raise Refusal(f"{args.ledger} carries no governance output rows")
    if args.token_file is None or not args.token_file.exists():
        raise Refusal(
            "--token-file with a machine bearer is required: the batch reads each document"
        )
    resume = load_resume(args.resume) if args.resume else set()
    print(
        f"reauthor-outputs: {len(rows)} governance outputs; "
        f"limit {args.limit or 'all'}; {len(resume)} in the resume receipt",
        file=sys.stderr,
    )
    transport = HttpTransport(
        args.base_url, verify_claims.bearer(args.token_file), args.tenant
    )
    receipt = run_batch(
        transport,
        rows,
        categories=categories,
        limit=args.limit,
        dry_run=args.dry_run,
        resume=resume,
        progress=lambda event: print(f"reauthor-outputs: {event}", file=sys.stderr),
    )
    receipt["base_url"] = args.base_url
    receipt["tenant"] = args.tenant
    if args.receipt:
        write_receipt(receipt, args.receipt)
    json.dump(receipt, sys.stdout, indent=2, sort_keys=True)
    print()
    if receipt.get("aborted"):
        return 2
    return 1 if receipt["failed"] else 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except Refusal as error:
        print(f"reauthor-outputs: {error}", file=sys.stderr)
        sys.exit(1)
