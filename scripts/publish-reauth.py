#!/usr/bin/env python3
"""Publish the approved re-authored outputs — the governed last step of #2156.

`scripts/reauthor-outputs.py` composes each governance body as a new version and opens its
`documents.publish` gate; the designated approver decides every gate through the human-actor
route; this driver performs the publish. It never decides and never composes: the engine
itself refuses a publish whose gate is missing, stale or the requester's own
(`approval_required` / `requester cannot decide` 409) — the driver only carries the recorded
decision through, and every write is read back by the recorder.

A document already public is skipped, so a re-run after an interruption resumes: the publish
is a transition, and the public window is its own evidence.

The transport is `scripts/programme-record.py` (ssh + `conveyor admin action invoke`) — the
same operator path as the batch, with `--actor-id` naming the publishing member.

Usage:

    python3 -I scripts/publish-reauth.py --self-test
    python3 -I scripts/publish-reauth.py --receipt /tmp/reauth-actor-cumulative.json \\
        --out /tmp/reauth-publish.json --actor-id <member id>
    python3 -I scripts/publish-reauth.py --receipt /tmp/a.json --receipt /tmp/b.json \\
        --out /tmp/reauth-publish.json --actor-id <member id>   # redo + recovery windows

Environment: CONVEYOR_SSH_KEY, CONVEYOR_HOST (required), TENANT (default nonagentic).
"""

from __future__ import annotations

import argparse
import importlib.util
import json
import pathlib
import sys

ROOT = pathlib.Path(__file__).resolve().parents[1]
REAUTHOR_SCHEMA = "reauthor-receipt/v1"
SCHEMA = "reauth-publish-receipt/v1"


def _reauthor():
    """`scripts/reauthor-outputs.py` loaded by path: its transport is the operator path.

    The file name carries a hyphen, so it is imported by spec (the batch's own pattern).
    """
    path = ROOT / "scripts" / "reauthor-outputs.py"
    spec = importlib.util.spec_from_file_location("reauthor_outputs", path)
    if spec is None or spec.loader is None:
        raise SystemExit(f"publish-reauth: cannot import {path}")
    module = importlib.util.module_from_spec(spec)
    sys.dont_write_bytecode = True
    spec.loader.exec_module(module)
    return module


def load_receipts(paths: list[pathlib.Path]) -> list[dict]:
    """The run receipts, validated; a repeated document keeps its FIRST occurrence."""
    items: list[dict] = []
    seen: set[str] = set()
    for path in paths:
        try:
            receipt = json.loads(path.read_text(encoding="utf-8"))
        except json.JSONDecodeError as error:
            raise SystemExit(f"publish-reauth: {path}: not JSON ({error})")
        if receipt.get("schema") != REAUTHOR_SCHEMA:
            raise SystemExit(f"publish-reauth: {path}: not a {REAUTHOR_SCHEMA} receipt")
        for item in receipt.get("items", []):
            if not isinstance(item, dict) or not item.get("document_id"):
                continue
            document_id = str(item["document_id"])
            if document_id in seen:
                continue
            seen.add(document_id)
            items.append(item)
    return items


def publish_batch(transport, items: list[dict], *, dry_run: bool = False, limit: int = 0, progress=None) -> dict:
    """Publish each unpublished item under its recorded gate; skip what is already public."""
    receipt = {
        "schema": SCHEMA,
        "dry_run": dry_run,
        "population": len(items),
        "items": [],
        "skipped": [],
        "failed": [],
    }
    attempted = 0
    for item in items:
        if limit and attempted >= limit:
            break
        source_id = str(item.get("source_id") or "")
        document_id = str(item.get("document_id") or "")
        attempted += 1
        try:
            document = transport.invoke("documents.get", {"id": document_id})
            if document.get("published_at"):
                receipt["skipped"].append(
                    {
                        "source_id": source_id,
                        "document_id": document_id,
                        "reason": "already published",
                    }
                )
                continue
            if dry_run:
                receipt["items"].append(
                    {
                        "source_id": source_id,
                        "document_id": document_id,
                        "version": document.get("version"),
                        "state": "planned",
                    }
                )
                say = progress or (lambda event: None)
                say(f"plan {document_id}: publish at v{document.get('version')}")
                continue
            published = transport.invoke(
                "documents.publish",
                {"id": document_id, "publish": True},
                if_match=document.get("version"),
            )
            gate = (published.get("meta") or {}).get("gate")
            receipt["items"].append(
                {
                    "source_id": source_id,
                    "document_id": document_id,
                    "approval_id": item.get("approval_id"),
                    "gate": gate,
                    "version": published.get("version"),
                    "published_at": published.get("published_at"),
                    "state": "published",
                }
            )
            say = progress or (lambda event: None)
            say(f"published {document_id} under gate {gate}")
        except Exception as error:  # the transport's typed refusal carries status + detail
            status = getattr(error, "status", None)
            receipt["failed"].append(
                {
                    "source_id": source_id,
                    "document_id": document_id,
                    "reason": str(error),
                }
            )
            say = progress or (lambda event: None)
            say(f"FAIL {document_id}: {error}")
            # An unreachable pod or a dead bearer fails every following row identically.
            if status in (0, 401, 403):
                receipt["aborted"] = str(error)
                break
    return receipt


def self_test() -> int:
    """Fixtures only: no network, no files, no estate."""
    reauthor = _reauthor()

    class FakePublish:
        def __init__(self):
            self.documents = {
                "new-1": {"id": "new-1", "version": 3, "published_at": None},
                "new-2": {"id": "new-2", "version": 1, "published_at": "2026-12-11T00:00:00Z"},
                "new-3": {"id": "new-3", "version": 2, "published_at": None},
            }
            self.calls: list[dict] = []

        def invoke(self, action, payload, *, if_match=None, **kwargs):
            self.calls.append({"action": action, "input": payload, "if_match": if_match})
            if action == "documents.get":
                return dict(self.documents[payload["id"]])
            if action == "documents.publish":
                if payload["id"] == "new-3":
                    raise reauthor.TransportError(
                        409, "approval_required", "documents.publish: no completed approving decision"
                    )
                document = self.documents[payload["id"]]
                assert if_match == document["version"], (if_match, document)
                document["published_at"] = "2026-12-11T00:00:01Z"
                document["version"] += 1
                return {
                    **document,
                    "meta": {"gate": "gate-1"},
                }
            raise AssertionError(f"unexpected action {action}")

    items = [
        {"source_id": "doc-1", "document_id": "new-1", "approval_id": "gate-1"},
        {"source_id": "doc-2", "document_id": "new-2", "approval_id": "gate-2"},
        {"source_id": "doc-3", "document_id": "new-3", "approval_id": "gate-3"},
    ]
    fake = FakePublish()
    receipt = publish_batch(fake, items)
    assert receipt["schema"] == SCHEMA
    assert len(receipt["items"]) == 1, receipt["items"]
    assert receipt["items"][0]["gate"] == "gate-1", receipt["items"]
    assert receipt["skipped"][0]["document_id"] == "new-2", receipt["skipped"]
    assert receipt["failed"] and "no completed approving decision" in receipt["failed"][0]["reason"], receipt["failed"]
    publishes = [call for call in fake.calls if call["action"] == "documents.publish"]
    assert [call["input"]["id"] for call in publishes] == ["new-1", "new-3"], publishes
    assert all(call["input"]["publish"] is True for call in publishes), publishes
    assert all(call["action"] != "approvals.decide" for call in fake.calls), "the driver decided"
    # A dry run plans and publishes nothing.
    dry = FakePublish()
    planned = publish_batch(dry, items, dry_run=True)
    assert [call["action"] for call in dry.calls] == ["documents.get"] * 3, dry.calls
    assert len(planned["items"]) == 2 and planned["skipped"][0]["document_id"] == "new-2", planned
    print(
        "publish-reauth: self-test — publishes an unpublished row under its recorded gate, "
        "skips a public row, surfaces a gate refusal, and never decides ... ok"
    )
    return 0


def main(argv=None) -> int:
    parser = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    parser.add_argument("--self-test", action="store_true", help="run the fixture case")
    parser.add_argument(
        "--receipt",
        type=pathlib.Path,
        action="append",
        metavar="RECEIPT",
        help="a reauthor-outputs run receipt (repeatable; redo + recovery windows)",
    )
    parser.add_argument("--out", type=pathlib.Path, help="write the publish receipt here")
    parser.add_argument("--limit", type=int, default=0, help="documents to publish (0 = all)")
    parser.add_argument("--dry-run", action="store_true", help="read and plan; publish nothing")
    parser.add_argument(
        "--actor-id",
        help="the tenant MEMBER the pod CLI records as the publisher (forwarded as --actor-id)",
    )
    args = parser.parse_args(argv)

    if args.self_test:
        return self_test()
    if args.limit < 0:
        raise SystemExit("publish-reauth: --limit must be 0 (all) or a positive count")
    if not args.receipt:
        raise SystemExit("publish-reauth: --receipt is required")
    items = load_receipts(args.receipt)
    if not items:
        raise SystemExit("publish-reauth: the receipts carry no document ids")
    evidence = None
    if not args.dry_run:
        if args.out is None:
            raise SystemExit("publish-reauth: --out PATH is required for a live run")
        evidence = args.out.with_name(args.out.name + ".evidence.md")
        evidence.parent.mkdir(parents=True, exist_ok=True)
        if not evidence.exists():
            evidence.write_text(
                "# Publish reauth — the approved re-authored outputs (#2156)\n\n",
                encoding="utf-8",
            )
    reauthor = _reauthor()

    class PublishTransport(reauthor.RecorderTransport):
        """The operator path, with `documents.publish` allowed and `approvals.decide` not."""

        @staticmethod
        def _refuse_control(action):
            if action == "documents.publish":
                return
            reauthor.RecorderTransport._refuse_control(action)

    tenant = "nonagentic"
    transport = PublishTransport(tenant=tenant, evidence=evidence, actor_id=args.actor_id)
    print(
        f"publish-reauth: {len(items)} re-authored document(s); limit {args.limit or 'all'}",
        file=sys.stderr,
    )
    receipt = publish_batch(
        transport,
        items,
        dry_run=args.dry_run,
        limit=args.limit,
        progress=lambda event: print(f"publish-reauth: {event}", file=sys.stderr),
    )
    receipt["tenant"] = tenant
    if args.actor_id:
        receipt["actor_id"] = str(args.actor_id)
    if args.out:
        args.out.write_text(json.dumps(receipt, indent=2, sort_keys=True) + "\n", encoding="utf-8")
    print(
        f"publish-reauth: {len(receipt['items'])} published, {len(receipt['skipped'])} skipped, "
        f"{len(receipt['failed'])} failed"
    )
    if receipt.get("aborted"):
        return 2
    return 1 if receipt["failed"] else 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except SystemExit:
        raise
    except Exception as error:  # a refusal and a typed transport failure read the same
        print(f"publish-reauth: {error}", file=sys.stderr)
        sys.exit(1)
