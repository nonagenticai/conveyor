#!/usr/bin/env python3
"""Publish the approved re-authored outputs — the governed last step of #2156/#2414.

`scripts/reauthor-outputs.py` composes each output body as a new version and opens its
`documents.publish` gate; an AI agent decides each gate through the `conveyor-approver` account
under a published delegation, recorded as `rule` (`scripts/decide-gates.py`); this driver performs
the publish. It never decides and never composes: the engine itself refuses a publish whose gate
is missing, stale or the requester's own (`approval_required` / `requester cannot decide` 409) —
the driver only carries the recorded decision through, and every write is read back by the
recorder.

The driver's guards (#2414):
  * always re-reads the live version for `If-Match`; a 412 re-reads once and retries, and a
    second 412 is refused;
  * surfaces `409 approval_required` as its own state;
  * parses `409 output_incomplete` into the missing headings and routes that row back to the
    worklist — never waived, never hand-edited;
  * after a successor publishes, unpublishes the superseded source so the index serves one
    version.

A document already public is skipped, so a re-run after an interruption resumes: the publish
is a transition, and the public window is its own evidence.

The transport is `scripts/programme-record.py` (ssh + `conveyor admin action invoke`) — the
same operator path as the batch, with `--actor-id` naming the publishing member.

Usage:

    python3 -I scripts/publish-reauth.py --self-test
    python3 -I scripts/publish-reauth.py --receipt /tmp/reauth.json \\
        --out /tmp/reauth-publish.json --actor-id <member id>
    python3 -I scripts/publish-reauth.py --receipt /tmp/a.json --receipt /tmp/b.json \\
        --out /tmp/reauth-publish.json --actor-id <member id>   # redo + recovery windows

Environment: CONVEYOR_SSH_KEY, CONVEYOR_HOST (required), TENANT (default nonagentic).
"""

from __future__ import annotations

import argparse
import datetime as dt
import importlib.util
import json
import pathlib
import re
import sys
import threading

ROOT = pathlib.Path(__file__).resolve().parents[1]
REAUTHOR_SCHEMAS = ("reauthor-receipt/v1", "reauthor-receipt/v2")
SCHEMA = "reauth-publish-receipt/v2"
DEFAULT_TENANT = "nonagentic"


def iso_now() -> str:
    return dt.datetime.now(dt.timezone.utc).replace(microsecond=0).isoformat()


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
        if receipt.get("schema") not in REAUTHOR_SCHEMAS:
            raise SystemExit(
                f"publish-reauth: {path}: not a reauthor receipt "
                f"(schema {receipt.get('schema')!r})"
            )
        for item in receipt.get("items", []):
            if not isinstance(item, dict) or not item.get("document_id"):
                continue
            document_id = str(item["document_id"])
            if document_id in seen:
                continue
            seen.add(document_id)
            items.append(item)
    return items


def classify_publish_error(error) -> tuple[str, list[str]]:
    """Parse a publish refusal into (kind, missing_headings).

    `output_incomplete` carries the missing required sections; `approval_required` is the
    gate refusal; anything else is a plain failure. Nothing is waived.
    """
    text = " ".join(
        str(part)
        for part in (
            getattr(error, "status", ""),
            getattr(error, "code", ""),
            getattr(error, "detail", ""),
            error,
        )
        if part
    )
    if "output_incomplete" in text or "missing required sections" in text:
        headings: list[str] = []
        detail = str(getattr(error, "detail", "") or "")
        for source in (detail, str(error)):
            match = re.search(r"missing required sections:\s*([^\n\"{]+)", source)
            if not match:
                continue
            raw = re.split(r"\b(?:and the|refused|errors)\b", match.group(1))[0]
            headings = [
                part.strip(" .;,[]")
                for part in raw.split(",")
                if part.strip(" .;,[]")
            ]
            if headings:
                break
        if not headings:
            for match in re.finditer(
                r'missing required section:\s*([^"\n]+)', text
            ):
                heading = match.group(1).strip(" .;,")
                if heading and heading not in headings:
                    headings.append(heading)
        return "needs-authoring", headings
    if "approval_required" in text or "no completed approving decision" in text:
        return "approval_required", []
    return "failed", []


def _is_stale(error) -> bool:
    text = f"{getattr(error, 'status', '')} {error}"
    return (
        getattr(error, "status", None) == 412
        or "412" in text
        or "precondition" in text.lower()
        or "if-match" in text.lower()
    )


def route_to_worklist(
    worklist_dir: pathlib.Path, source_id: str, item: dict, missing_headings: list[str]
) -> None:
    """Route an `output_incomplete` row back into the worklist (never waived)."""
    if not source_id or worklist_dir is None:
        return
    worklist_dir.mkdir(parents=True, exist_ok=True)
    routed_path = worklist_dir / "routed-needs-authoring.json"
    routed: dict = {}
    if routed_path.exists():
        try:
            routed = json.loads(routed_path.read_text(encoding="utf-8"))
        except json.JSONDecodeError:
            routed = {}
    routed[source_id] = {
        "document_id": item.get("document_id"),
        "missing_headings": missing_headings,
        "reason": item.get("reason"),
        "routed_at": iso_now(),
    }
    routed_path.write_text(
        json.dumps(routed, indent=2, sort_keys=True) + "\n", encoding="utf-8"
    )
    ids_path = worklist_dir / "ids-needs-authoring.txt"
    existing: list[str] = []
    if ids_path.exists():
        existing = [
            line.strip() for line in ids_path.read_text(encoding="utf-8").splitlines()
            if line.strip()
        ]
    if source_id not in existing:
        existing.append(source_id)
        ids_path.write_text("\n".join(existing) + "\n", encoding="utf-8")


def _publish_with_retry(transport, document_id: str, progress=None):
    """Publish one document under its gate, re-reading the live version for If-Match.

    A stale precondition (412) re-reads once and retries; a second 412 is the caller's
    refusal. Returns the published document.
    """
    say = progress or (lambda _event: None)
    live = transport.invoke("documents.get", {"id": document_id})
    try:
        return transport.invoke(
            "documents.publish",
            {"id": document_id, "publish": True},
            if_match=live.get("version"),
        )
    except Exception as error:  # the transport's typed refusal carries status + detail
        if not _is_stale(error):
            raise
        say(f"412 retry {document_id}: re-reading the live version")
        fresh = transport.invoke("documents.get", {"id": document_id})
        return transport.invoke(
            "documents.publish",
            {"id": document_id, "publish": True},
            if_match=fresh.get("version"),
        )


def _unpublish_source(transport, source_id: str, document_id: str):
    """Take the superseded source out of the public window; free, no gate needed."""
    if not source_id or source_id == document_id:
        return None
    source = transport.invoke("documents.get", {"id": source_id})
    if not source.get("published_at") and not source.get("publishable"):
        return {"unpublished": False, "reason": "already unpublished"}
    unpub = transport.invoke(
        "documents.publish",
        {"id": source_id, "publish": False},
        if_match=source.get("version"),
    )
    return {
        "unpublished": True,
        "source_version": unpub.get("version"),
        "source_published_at": unpub.get("published_at"),
    }


def publish_batch(
    transport,
    items: list[dict],
    *,
    dry_run: bool = False,
    limit: int = 0,
    progress=None,
    checkpoint=None,
    worklist_dir: pathlib.Path | None = None,
    workers: int = 1,
):
    """Publish each unpublished item under its recorded gate; skip what is already public."""
    say = progress or (lambda _event: None)
    save = checkpoint or (lambda _receipt: None)
    lock = threading.RLock()
    receipt = {
        "schema": SCHEMA,
        "generated_at": iso_now(),
        "dry_run": dry_run,
        "population": len(items),
        "items": [],
        "skipped": [],
        "failed": [],
        "routed": [],
    }
    selected = items[:limit] if limit else list(items)

    def emit(message: str) -> None:
        with lock:
            say(message)

    def save_locked() -> None:
        with lock:
            save(receipt)

    def process_item(item: dict) -> None:
        source_id = str(item.get("source_id") or "")
        document_id = str(item.get("document_id") or "")
        base = {
            "source_id": source_id,
            "document_id": document_id,
            "approval_id": item.get("approval_id"),
            "owner_member_id": item.get("owner_member_id"),
            "authoring_artefact": item.get("authoring_artefact"),
            "decision": item.get("decision"),
        }
        try:
            document = transport.invoke("documents.get", {"id": document_id})
            if document.get("published_at"):
                with lock:
                    receipt["skipped"].append(
                        {
                            **base,
                            "reason": "already published",
                            "published_version": document.get("version"),
                            "state": "skipped",
                        }
                    )
                    save_locked()
                return
            if dry_run:
                planned = {
                    **base,
                    "version": document.get("version"),
                    "published_version": None,
                    "state": "planned",
                }
                with lock:
                    receipt["items"].append(planned)
                    save_locked()
                emit(f"plan {document_id}: publish at v{document.get('version')}")
                return
            try:
                published = _publish_with_retry(
                    transport, document_id, progress=progress
                )
            except Exception as error:
                kind, missing = classify_publish_error(error)
                entry = {
                    **base,
                    "state": kind,
                    "reason": str(error),
                    "missing_headings": missing,
                }
                with lock:
                    receipt["failed"].append(entry)
                    if kind == "needs-authoring":
                        receipt["routed"].append(
                            {
                                "source_id": source_id,
                                "document_id": document_id,
                                "missing_headings": missing,
                            }
                        )
                        route_to_worklist(worklist_dir, source_id, entry, missing)
                    save_locked()
                emit(f"FAIL {document_id} ({kind}): {error}")
                return
            gate = (published.get("meta") or {}).get("gate")
            published_version = published.get("version")
            result = {
                **base,
                "version": document.get("version"),
                "published_version": published_version,
                "gate": gate,
                "decision": item.get("decision") or ("approved" if gate else None),
                "published_at": published.get("published_at"),
                "state": "published",
            }
            with lock:
                receipt["items"].append(result)
                save_locked()
            emit(f"published {document_id} under gate {gate}")
            source_result = _unpublish_source(transport, source_id, document_id)
            if source_result is not None:
                result["source"] = source_result
                with lock:
                    save_locked()
                if source_result.get("unpublished"):
                    emit(f"unpublished superseded source {source_id}")
        except Exception as error:  # the transport's typed refusal carries status + detail
            status = getattr(error, "status", None)
            with lock:
                receipt["failed"].append(
                    {
                        **base,
                        "state": "failed",
                        "reason": str(error),
                    }
                )
                if status in (0, 401, 403):
                    receipt["aborted"] = str(error)
                save_locked()
            emit(f"FAIL {document_id}: {error}")

    if workers <= 1:
        for item in selected:
            process_item(item)
            if receipt.get("aborted"):
                break
        return receipt

    import concurrent.futures

    with concurrent.futures.ThreadPoolExecutor(max_workers=workers) as pool:
        futures = [pool.submit(process_item, item) for item in selected]
        for future in concurrent.futures.as_completed(futures):
            exception = future.exception()
            if exception is not None:
                raise exception
    return receipt

def self_test() -> int:
    """Fixtures only: no network, no files, no estate."""
    reauthor = _reauthor()

    class FakePublish:
        def __init__(self):
            self.documents = {
                "new-1": {
                    "id": "new-1",
                    "version": 3,
                    "published_at": None,
                    "meta": {},
                },
                "new-2": {
                    "id": "new-2",
                    "version": 1,
                    "published_at": "2026-12-11T00:00:00Z",
                    "meta": {},
                },
                "new-3": {
                    "id": "new-3",
                    "version": 2,
                    "published_at": None,
                    "meta": {},
                },
                "new-4": {
                    "id": "new-4",
                    "version": 2,
                    "published_at": None,
                    "meta": {},
                },
                "new-5": {
                    "id": "new-5",
                    "version": 1,
                    "published_at": None,
                    "meta": {},
                },
                "src-1": {
                    "id": "src-1",
                    "version": 7,
                    "published_at": "2026-11-20T00:00:00Z",
                    "publishable": True,
                },
                "src-2": {
                    "id": "src-2",
                    "version": 2,
                    "published_at": "2026-11-20T00:00:00Z",
                    "publishable": True,
                },
                "src-3": {
                    "id": "src-3",
                    "version": 2,
                    "published_at": "2026-11-20T00:00:00Z",
                    "publishable": True,
                },
                "src-4": {
                    "id": "src-4",
                    "version": 2,
                    "published_at": "2026-11-20T00:00:00Z",
                    "publishable": True,
                },
                "src-5": {
                    "id": "src-5",
                    "version": 4,
                    "published_at": "2026-11-20T00:00:00Z",
                    "publishable": True,
                },
            }
            self.calls: list[dict] = []
            self.stale_once = {"new-4": True}
            self.publish_attempts: dict[str, int] = {}

        def invoke(self, action, payload, *, if_match=None, **kwargs):
            self.calls.append({"action": action, "input": payload, "if_match": if_match})
            if action == "documents.get":
                document = self.documents.get(payload["id"])
                if document is None:
                    raise reauthor.TransportError(404, "not_found", "such document")
                return dict(document)
            if action == "documents.publish":
                document = self.documents[payload["id"]]
                if payload.get("publish") is False:
                    document["published_at"] = None
                    document["publishable"] = False
                    document["version"] += 1
                    return dict(document)
                self.publish_attempts[payload["id"]] = (
                    self.publish_attempts.get(payload["id"], 0) + 1
                )
                if payload["id"] == "new-3":
                    raise reauthor.TransportError(
                        409, "refused", "documents.publish: no completed approving decision"
                    )
                if payload["id"] == "new-4" and self.stale_once.pop(
                    "new-4", False
                ):
                    document["version"] += 1  # a concurrent edit moves the version
                    raise reauthor.TransportError(
                        412, "precondition", "If-Match does not match"
                    )
                if payload["id"] == "new-5":
                    raise reauthor.TransportError(
                        409,
                        "refused",
                        "refused (409): the output is missing required sections: "
                        "Context, Decision, Consequences, Evidence",
                    )
                if if_match != document["version"]:
                    raise reauthor.TransportError(
                        412, "precondition", "If-Match does not match"
                    )
                document["published_at"] = "2026-12-11T00:00:01Z"
                document["version"] += 1
                document["meta"] = {"gate": "gate-1"}
                return dict(document)
            raise AssertionError(f"unexpected action {action}")

    items = [
        {
            "source_id": "src-1",
            "document_id": "new-1",
            "approval_id": "gate-1",
            "owner_member_id": "m-owner",
            "decision": "approved",
        },
        {"source_id": "src-2", "document_id": "new-2", "approval_id": "gate-2"},
        {"source_id": "src-3", "document_id": "new-3", "approval_id": "gate-3"},
        {"source_id": "src-4", "document_id": "new-4", "approval_id": "gate-4"},
        {"source_id": "src-5", "document_id": "new-5", "approval_id": "gate-5"},
    ]
    fake = FakePublish()
    receipt = publish_batch(fake, items)
    assert receipt["schema"] == SCHEMA
    assert len(receipt["items"]) == 2, receipt["items"]
    published_new_1 = next(i for i in receipt["items"] if i["document_id"] == "new-1")
    assert published_new_1["state"] == "published", published_new_1
    assert published_new_1["gate"] == "gate-1", published_new_1
    assert published_new_1["published_version"] == 4, published_new_1
    assert published_new_1["source"]["unpublished"] is True, published_new_1
    assert fake.documents["src-1"]["published_at"] is None
    assert fake.documents["src-1"]["publishable"] is False
    # new-2 skipped; new-3 approval_required surfaced; new-4 412 retried once; new-5 routed.
    assert receipt["skipped"][0]["document_id"] == "new-2", receipt["skipped"]
    failed = {item["document_id"]: item for item in receipt["failed"]}
    assert failed["new-3"]["state"] == "approval_required", failed
    assert "no completed approving decision" in failed["new-3"]["reason"], failed
    assert fake.publish_attempts["new-4"] == 2, fake.publish_attempts
    assert any(item["document_id"] == "new-4" for item in receipt["items"]), receipt["items"]
    assert failed["new-5"]["state"] == "needs-authoring", failed
    assert failed["new-5"]["missing_headings"] == [
        "Context",
        "Decision",
        "Consequences",
        "Evidence",
    ], failed["new-5"]
    assert receipt["routed"][0]["document_id"] == "new-5", receipt["routed"]
    publishes = [call for call in fake.calls if call["action"] == "documents.publish"]
    assert any(
        call["input"] == {"id": "src-1", "publish": False} for call in publishes
    ), publishes
    assert all(call["action"] != "approvals.decide" for call in fake.calls), "the driver decided"
    # A second 412 still refuses after one retry.
    class AlwaysStale(FakePublish):
        def invoke(self, action, payload, *, if_match=None, **kwargs):
            if action == "documents.publish" and payload.get("publish"):
                raise reauthor.TransportError(412, "precondition", "If-Match does not match")
            return super().invoke(action, payload, if_match=if_match, **kwargs)

    stale = publish_batch(
        AlwaysStale(),
        [{"source_id": "src-4", "document_id": "new-4", "approval_id": "gate-4"}],
    )
    assert stale["items"] == [] and len(stale["failed"]) == 1, stale
    assert "If-Match" in stale["failed"][0]["reason"], stale
    # A dry run plans and publishes nothing.
    dry = FakePublish()
    planned = publish_batch(dry, items[:2], dry_run=True)
    assert [call["action"] for call in dry.calls] == ["documents.get"] * 2, dry.calls
    assert len(planned["items"]) == 1 and planned["skipped"][0]["document_id"] == "new-2", planned
    # Multiple reauthor receipt schemas load; v1 stays readable.
    legacy = {"schema": "reauthor-receipt/v1", "items": [{"source_id": "a", "document_id": "d"}]}
    import tempfile

    with tempfile.TemporaryDirectory() as tmp:
        path = pathlib.Path(tmp) / "r.json"
        path.write_text(json.dumps(legacy), encoding="utf-8")
        assert load_receipts([path])[0]["document_id"] == "d"
        worklist = pathlib.Path(tmp) / "worklist"
        worklist.mkdir()
        route_to_worklist(worklist, "src-5", failed["new-5"], failed["new-5"]["missing_headings"])
        routed = json.loads((worklist / "routed-needs-authoring.json").read_text())
        assert routed["src-5"]["missing_headings"][0] == "Context", routed
        assert (worklist / "ids-needs-authoring.txt").read_text().strip() == "src-5"
    print(
        "publish-reauth: self-test — publishes an unpublished row under its recorded gate, "
        "re-reads and retries a 412 once, surfaces approval_required, routes output_incomplete "
        "to the worklist, unpublishes the superseded source, skips a public row, and never "
        "decides ... ok"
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
    parser.add_argument("--tenant", default=DEFAULT_TENANT)
    parser.add_argument(
        "--worklist-dir",
        type=pathlib.Path,
        help="route a 409 output_incomplete row back into this worklist directory",
    )
    parser.add_argument(
        "--workers", type=int, default=1, help="concurrent publish rows (default 1)"
    )
    args = parser.parse_args(argv)

    if args.self_test:
        return self_test()
    if args.limit < 0:
        raise SystemExit("publish-reauth: --limit must be 0 (all) or a positive count")
    if args.workers < 1:
        raise SystemExit("publish-reauth: --workers must be at least 1")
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
                "# Publish reauth — the approved re-authored outputs (#2414)\n\n",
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

    tenant = args.tenant
    transport = PublishTransport(tenant=tenant, evidence=evidence, actor_id=args.actor_id)
    print(
        f"publish-reauth: {len(items)} re-authored document(s); limit {args.limit or 'all'}",
        file=sys.stderr,
    )

    def checkpoint(current: dict) -> None:
        if args.out:
            args.out.parent.mkdir(parents=True, exist_ok=True)
            args.out.write_text(
                json.dumps(current, indent=2, sort_keys=True) + "\n", encoding="utf-8"
            )

    receipt = publish_batch(
        transport,
        items,
        dry_run=args.dry_run,
        limit=args.limit,
        progress=lambda event: print(f"publish-reauth: {event}", file=sys.stderr),
        checkpoint=checkpoint,
        worklist_dir=args.worklist_dir,
        workers=args.workers,
    )
    receipt["tenant"] = tenant
    if args.actor_id:
        receipt["actor_id"] = str(args.actor_id)
    if args.worklist_dir:
        receipt["worklist_dir"] = str(args.worklist_dir)
    if args.out:
        checkpoint(receipt)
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
