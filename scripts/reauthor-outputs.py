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
approval id is printed as JSON on stdout and written with `--receipt PATH` (required for a
live run, because the recorder needs an evidence file and the approval ids must be kept). Run
the population in bounded tranches (`--limit`, default 25; `0` means all) and continue with
`--resume PATH`: a source already composed in that receipt is skipped, because
`documents.compose` is not idempotent.

Gate shape (measured against P1 of #2083 in this branch): `documents.publish` reads the
latest approved `documents.publish` gate whose `meta.target` is exactly `document/<id>`. Its
input carries no `approval_id`, and the action declares no `approval_target`, so the request
names the literal target rather than the `action` + `input` computed-target shape.

The live actions and their scopes: `documents.get` (documents:read), `documents.compose` and
`documents.request_publish` (documents:write), `approvals.request` (approvals:write). The
batch runs as the deployed engine's service actor (`kata_executor` holds all four scopes);
the machine HTTP bearer did not — the deployed channel answers 403 for those writes, which is
why this script does not carry one.

Transport: `scripts/programme-record.py`, the operator path
`scripts/conformance-record-publish.py` already uses — `ssh` (CONVEYOR_SSH_KEY,
CONVEYOR_HOST) + `kubectl exec` into the pod, running `conveyor admin action invoke --tenant
<TENANT> --name <action> --input /dev/stdin` as the tenant's service actor. The tenant reaches
the pod CLI as the recorder's `TENANT` environment (default `nonagentic`). The payload goes in
through the recorder's documented `--input @FILE` form: a statement-of-architecture-work is
~640 KB and macOS `ARG_MAX` is 1 MiB, so an inline argument would fail on the largest body.
Every write's `--evidence` file is `<receipt>.evidence.md`, created before the batch; each
recorded write appends its output there. Every write is read back (`documents.compose` by the
id in its output, `documents.request_publish` through `documents.get`, `approvals.request` by
matching the new gate in `approvals.list`), and a non-zero recorder exit is surfaced with the
engine's own status and detail.

Usage:
    python3 -I scripts/reauthor-outputs.py --self-test
    python3 -I scripts/reauthor-outputs.py --dry-run --limit 5
    python3 -I scripts/reauthor-outputs.py --limit 25 --receipt /tmp/reauthor-receipt.json
    python3 -I scripts/reauthor-outputs.py --limit 25 \\
        --resume /tmp/reauthor-receipt.json --receipt /tmp/reauthor-receipt-2.json

Exit: 0 the batch ran with no failed item; 1 items failed (the receipt names them); 2 the
transport aborted the batch (the recorder could not reach the pod, or the engine answered
401/403).
"""

from __future__ import annotations

import argparse
import contextlib
import copy
import datetime as dt
import hashlib
import importlib.util
import json
import os
import pathlib
import re
import subprocess
import sys
import tempfile

ROOT = pathlib.Path(__file__).resolve().parents[1]
LEDGER = ROOT / "docs" / "evidence" / "claims.json"
RECORDER = ROOT / "scripts" / "programme-record.py"
DEFAULT_TENANT = "nonagentic"
DEFAULT_LIMIT = 25
GATE = "documents.publish"
SCHEMA = "reauthor-receipt/v1"
# The self-test's label for the batch's principal. A live run's requester is the pod CLI's
# service actor, recorded server-side on the approval and read back in `requested_by`.
SERVICE = "service-actor"


class Refusal(Exception):
    """The run refused: a row that cannot be re-authored, or a transport it must surface."""


class TransportError(Exception):
    """The engine (or the transport) refused one call; the message is the server's own."""

    def __init__(self, status: int, code: str, detail: str):
        super().__init__(f"{status} {code}: {detail}")
        self.status = status
        self.code = code
        self.detail = detail


def _verify_claims():
    """`scripts/verify-claims.py`, loaded by path: the one register of governance categories.
    The file name carries a hyphen, so it is imported by spec."""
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


def plan_row(row: dict, document: dict, categories, recover: dict | None = None) -> dict:
    """One ledger row + its live document -> the governed plan (pure: dicts in, dict out).

    The compose input carries the SAME body. A byte-backed, empty, unpublished or
    out-of-category row is refused rather than composed as a blank or altered version —
    unless `recover` maps the source to an authored body recovered from the repository
    (owner decision 2026-12-11: the hollow legacy rows are recovered, never invented).
    A named mapping entry also supplies the authored body for a row that still carries a
    pre-template body: the authored body preserves the original text verbatim under its
    category's required headings (#2156, the programme-site evidence body). The mapping's
    hash is enforced either way, and the provenance rides on `meta.reauthor_of.recovered`.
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
    entry = (recover or {}).get(source_id)
    if entry is None and (not isinstance(body, str) or not body.strip()):
        raise Refusal(
            f"{source_id}: not a text output (no body); a blank version is not a re-author"
        )
    recovered = None
    if entry is not None:
        body_path = pathlib.Path(entry["body_file"])
        if not body_path.is_file():
            raise Refusal(f"{source_id}: the recovery body {body_path} does not exist")
        body = body_path.read_text(encoding="utf-8")
        digest_of_body = sha256_text(body)
        expected = entry.get("sha256")
        if expected and digest_of_body != expected:
            raise Refusal(
                f"{source_id}: the recovery body hashes {digest_of_body}, "
                f"the mapping says {expected}"
            )
        recovered = {
            "body_file": str(body_path),
            "sha256": digest_of_body,
            "source": str(entry.get("source") or ""),
            "rationale": str(entry.get("rationale") or ""),
        }
    title = str(document.get("title") or row.get("title") or "").strip()
    if not title:
        raise Refusal(f"{source_id}: no title")
    digest = sha256_text(body)
    reauthor_of = {
        "claim_id": row.get("id"),
        "document_id": source_id,
        "category": category,
        "sha256": digest,
    }
    if recovered is not None:
        reauthor_of["recovered"] = recovered
    compose = {
        "title": title,
        "body": body,
        "category": category,
        "meta": {"reauthor_of": reauthor_of},
    }
    if document.get("project_id"):
        compose["project_id"] = document["project_id"]
    if document.get("unit"):
        compose["unit"] = document["unit"]
    plan = {
        "source_id": source_id,
        "claim_id": row.get("id"),
        "title": title,
        "category": category,
        "body_sha256": digest,
        "compose": compose,
    }
    if recovered is not None:
        plan["recovered"] = recovered
    return plan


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

EVIDENCE_HEADER = (
    "# Re-author governance outputs — the governed batch\n\n"
    "Every write this run made through `scripts/programme-record.py` (the deployed engine's "
    "operator path: ssh + `conveyor admin action invoke`, as the tenant's service actor) and "
    "the row each write read back.\n"
)


def parse_sections(text: str) -> dict:
    """`== write: <action> ==` / `== read-back: <action> ==` sections and their JSON.

    `scripts/programme-record.py` prints `print_result`'s header line, then one pretty JSON
    value; this is `conformance-record-publish.py`'s parser, copied so both scripts read the
    recorder identically. A section's JSON that does not parse is the caller's to surface, not
    to guess around.
    """
    parts: dict = {}
    current: str | None = None
    buffer: list[str] = []
    for line in text.splitlines():
        if line.startswith("== ") and line.endswith(" =="):
            if current is not None and "\n".join(buffer).strip():
                parts[current] = json.loads("\n".join(buffer))
            current = line[3:-3]
            buffer = []
        else:
            buffer.append(line)
    if current is not None and "\n".join(buffer).strip():
        parts[current] = json.loads("\n".join(buffer))
    return parts


def is_read(action: str) -> bool:
    """The recorder's own rule: a read ends in `list`/`get`; everything else is a write."""
    return action.rsplit(".", 1)[-1].endswith(("list", "get"))


def readback(action: str, payload: dict):
    """The read-back `programme-record` proves each write with: (action, input, id field).

    `documents.compose` returns None: the recorder's own map reads it back through
    `documents.get` by the id in the write output. The other writes need their rule here —
    `request_publish` reads the same row back, and `approvals.request` matches the new gate in
    `approvals.list`, because a request is only proven by the row it made.
    """
    if action == "documents.compose":
        return None
    if action == "documents.request_publish":
        return ("documents.get", {"id": payload["id"]}, None)
    if action == "approvals.request":
        return ("approvals.list", {}, "id")
    if action == "documents.publish":
        # Unreachable from this batch (`_refuse_control` forbids publish); the rule exists
        # for `scripts/publish-reauth.py`, the approved-gate driver that publishes the
        # re-authored successors and must read each row back.
        return ("documents.get", {"id": payload["id"]}, None)
    raise Refusal(f"{action}: the batch has no read-back rule for this write")


@contextlib.contextmanager
def payload_file(payload: dict):
    """`--input @FILE`, programme-record's documented form.

    Inline JSON is the conformance script's pattern, but a statement-of-architecture-work is
    ~640 KB and macOS `ARG_MAX` is 1 MiB: the largest bodies would fail at exec, before any
    action ran. The file is removed as soon as the recorder has read it.
    """
    handle = tempfile.NamedTemporaryFile(
        mode="w", encoding="utf-8", suffix=".json", prefix="reauthor-outputs-", delete=False
    )
    try:
        json.dump(payload, handle)
        handle.close()
        yield f"@{handle.name}"
    finally:
        handle.close()
        pathlib.Path(handle.name).unlink(missing_ok=True)


class RecorderTransport:
    """`scripts/programme-record.py`, the deployed engine's operator path.

    The pod CLI runs the same engine as the HTTP route, as the tenant's service actor
    (`kata_executor`), so the documents:*/approvals:* scopes the machine bearer lacked are the
    actor's own. The tenant reaches the pod CLI as the recorder's `TENANT` environment. Every
    write carries the run's evidence file and is read back by the recorder. `approvals.decide`
    and `documents.publish` are refused here, before any command or file is built — the batch
    has no path that signs or publishes its own work.
    """

    def __init__(
        self,
        tenant: str = DEFAULT_TENANT,
        evidence: pathlib.Path | None = None,
        actor_id: str | None = None,
    ):
        self.tenant = tenant
        self.evidence = evidence
        # `--actor-id` names the tenant member the pod CLI records as the composing actor
        # (#2156): without it the CLI acts as the tenant's FIRST active member, which in the
        # live tenant is a test identity — a governance output authored by a test identity
        # fails the output probe. The member is validated server-side against `membership`.
        self.actor_id = actor_id

    def environment(self) -> dict:
        """The recorder's environment; `TENANT` is the tenant the pod CLI acts for."""
        env = dict(os.environ)
        env["TENANT"] = self.tenant
        return env

    @staticmethod
    def _refuse_control(action: str) -> None:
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

    def plan(
        self,
        action: str,
        payload: dict,
        *,
        if_match: int | str | None = None,
        input_arg: str | None = None,
    ) -> tuple[list[str], dict]:
        """The recorder command and environment (pure: the self-test's proof, never run)."""
        self._refuse_control(action)
        args = [
            sys.executable,
            str(RECORDER),
            "--action",
            action,
            "--input",
            json.dumps(payload) if input_arg is None else input_arg,
        ]
        if not is_read(action):
            if self.evidence is None:
                raise Refusal(f"{action}: a live write needs an evidence path (--receipt)")
            args += ["--evidence", str(self.evidence)]
            rule = readback(action, payload)
            if rule is not None:
                read_action, read_input, read_id = rule
                args += ["--read-action", read_action, "--read-input", json.dumps(read_input)]
                if read_id:
                    args += ["--read-id-from-output", read_id]
            if if_match is not None:
                args += ["--if-match", str(if_match)]
        if self.actor_id:
            args += ["--actor-id", self.actor_id]
        return args, self.environment()

    def invoke(
        self,
        action: str,
        payload: dict,
        *,
        actor: str | None = None,
        if_match: int | str | None = None,
        approval_id: str | None = None,
    ):
        """Run one action through the recorder. `actor` is a label, never sent: the pod CLI
        itself is the service principal, and the composing member is named once on the
        transport (`--actor-id`, validated against `membership` server-side), not per call."""
        self._refuse_control(action)
        if approval_id is not None:
            raise Refusal("this batch opens gates; it never invokes an action against one")
        with payload_file(payload) as input_arg:
            args, env = self.plan(
                action, payload, if_match=if_match, input_arg=input_arg
            )
            return self._read(action, args, env) if is_read(action) else self._write(
                action, args, env
            )

    def _read(self, action: str, args: list[str], env: dict):
        code, out, err = self._run(args, env)
        if code != 0:
            raise self._failure(action, code, out, err)
        try:
            sections = parse_sections(out)
        except json.JSONDecodeError as error:
            raise TransportError(0, "non_json", f"{action}: {error}") from error
        value = sections.get(f"read: {action}")
        if value is None:
            value = next(iter(sections.values()), None)
        if value is None:
            raise TransportError(0, "non_json", f"{action}: the recorder printed no JSON")
        return value

    def _write(self, action: str, args: list[str], env: dict):
        code, out, err = self._run(args, env)
        self._append_evidence(out or err)
        if code != 0:
            raise self._failure(action, code, out, err)
        try:
            sections = parse_sections(out)
        except json.JSONDecodeError as error:
            raise TransportError(0, "non_json", f"{action}: {error}") from error
        value = sections.get(f"write: {action}")
        if value is None:
            raise TransportError(0, "non_json", f"{action}: the recorder printed no write JSON")
        return value

    @staticmethod
    def _run(args: list[str], env: dict) -> tuple[int, str, str]:
        try:
            completed = subprocess.run(
                args,
                capture_output=True,
                text=True,
                encoding="utf-8",
                errors="replace",
                env=env,
            )
        except OSError as error:
            raise TransportError(0, "transport", f"cannot run {RECORDER}: {error}") from error
        return completed.returncode, completed.stdout, completed.stderr

    @staticmethod
    def _failure(action: str, code: int, out: str, err: str) -> TransportError:
        """The engine's own status and detail when the recorder surfaced a refusal."""
        text = err or out or ""
        refused = re.search(r"refused \((\d{3})\):\s*(.*)", text)
        if refused:
            return TransportError(int(refused.group(1)), "refused", refused.group(2).strip())
        detail = text.strip()[-600:] or f"the recorder exited {code} with no output"
        return TransportError(0, "transport", f"{action}: {detail}")

    def _append_evidence(self, text: str) -> None:
        if self.evidence is None:
            return
        try:
            with self.evidence.open("a", encoding="utf-8") as handle:
                handle.write("\n```\n" + (text or "").rstrip() + "\n```\n")
        except OSError as error:
            raise TransportError(
                0, "transport", f"cannot append {self.evidence}: {error}"
            ) from error


def load_receipt(path: pathlib.Path) -> dict:
    """One validated run receipt (the schema gate every resume/rekey read shares)."""
    try:
        receipt = json.loads(path.read_text(encoding="utf-8"))
    except OSError as error:
        raise Refusal(f"{path}: {error}") from error
    except json.JSONDecodeError as error:
        raise Refusal(f"{path}: not JSON ({error})") from error
    if receipt.get("schema") != SCHEMA:
        raise Refusal(f"{path}: not a {SCHEMA} receipt")
    return receipt


def load_resume(path: pathlib.Path) -> set[str]:
    """The source ids a prior receipt composed; a dry-run receipt resumes nothing."""
    receipt = load_receipt(path)
    return {
        str(item["source_id"])
        for item in receipt.get("items", [])
        if isinstance(item, dict) and item.get("source_id") and item.get("document_id")
    }


# --------------------------------------------------------------------------- the batch


def load_recover(path: pathlib.Path) -> dict:
    """The recovery mapping: source document id -> {body_file, sha256, source, rationale}."""
    try:
        payload = json.loads(path.read_text(encoding="utf-8"))
    except json.JSONDecodeError as error:
        raise Refusal(f"{path}: not JSON ({error})") from error
    if not isinstance(payload, dict):
        raise Refusal(f"{path}: the recovery mapping is an object of source id -> entry")
    for key, entry in payload.items():
        if not isinstance(entry, dict) or not entry.get("body_file"):
            raise Refusal(f"{path}: entry {key} carries no body_file")
    return payload


def load_only(path: pathlib.Path) -> set[str]:
    """A file listing the source document ids this run restricts itself to.

    One id per line, or a JSON array. Used to run the recovery window over exactly the
    rows a mapping names, never the whole population.
    """
    text = path.read_text(encoding="utf-8").strip()
    if not text:
        raise Refusal(f"{path}: the only-file is empty")
    if text.startswith("["):
        try:
            values = json.loads(text)
        except json.JSONDecodeError as error:
            raise Refusal(f"{path}: not JSON ({error})") from error
    else:
        values = [line.strip() for line in text.splitlines() if line.strip()]
    return {str(value) for value in values}


def rekey_map(receipts: list[dict], paths: list[pathlib.Path]) -> dict:
    """source document id -> {document_id, receipt} built from the run receipts.

    A source named twice with two different successors refuses: two receipts disagreeing
    about what superseded an output is corruption, not a merge. The LAST receipt wins only
    when it names the SAME successor (a resumed window repeating an item).
    """
    mapping: dict[str, dict] = {}
    for receipt, path in zip(receipts, paths):
        for item in receipt.get("items", []):
            if not isinstance(item, dict):
                continue
            source = item.get("source_id")
            document = item.get("document_id")
            if not source or not document:
                continue
            entry = {"document_id": str(document), "receipt": path.name}
            prior = mapping.get(str(source))
            if prior and prior["document_id"] != entry["document_id"]:
                raise Refusal(
                    f"{source}: {prior['receipt']} says it became {prior['document_id']}, "
                    f"{path.name} says {entry['document_id']}"
                )
            mapping[str(source)] = entry
    return mapping


def rekey_rows(ledger: dict, mapping: dict) -> tuple[int, list[str]]:
    """Point each governance output row's subject at its re-authored successor.

    The row id (the claim) is stable; only the subject — what the claim is asserted
    about — moves to the new published version, and `reauth` records the original. An
    output with no successor keeps its subject and is returned, so a run that misses a
    row is reported, never silently half-done. Returns (rewritten, uncovered).
    """
    rewritten = 0
    uncovered: list[str] = []
    for row in ledger.get("rows", []):
        if row.get("kind") != "output":
            continue
        # A re-run reads the ORIGINAL source from `reauth` when the row already moved, so
        # the same command is idempotent and reports the rows it covers, never uncovered.
        prior = row.get("reauth") or {}
        source = str(prior.get("source_document_id") or row.get("subject") or "")
        entry = mapping.get(source)
        if entry is None:
            uncovered.append(source)
            continue
        row["subject"] = entry["document_id"]
        row["reauth"] = {"source_document_id": source, "receipt": entry["receipt"]}
        rewritten += 1
    return rewritten, uncovered


def run_batch(
    transport,
    rows: list[dict],
    *,
    categories,
    limit: int = DEFAULT_LIMIT,
    dry_run: bool = False,
    resume=(),
    actor: str | None = None,
    recover: dict | None = None,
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
            plan = plan_row(row, document, categories, recover=recover)
            if dry_run:
                receipt["items"].append(
                    {
                        "source_id": plan["source_id"],
                        "claim_id": plan["claim_id"],
                        "title": plan["title"],
                        "category": plan["category"],
                        "body_sha256": plan["body_sha256"],
                        "recovered": plan.get("recovered"),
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
                "recovered": plan.get("recovered"),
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
            # An unreachable pod, no grant and no route fail every following row identically:
            # stop and leave the receipt as the evidence rather than repeating the refusal.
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
    # A hollow row IS re-authored when `--recover` names its authored body: the compose
    # carries the recovered bytes, the provenance rides on `meta.reauthor_of.recovered`,
    # and a hash that does not match the mapping refuses before any write (#2156, the six
    # hollow legacy rows, owner decision 2026-12-11).
    import tempfile

    with tempfile.TemporaryDirectory() as tmp:
        body_path = pathlib.Path(tmp) / "doc-x.md"
        recovered_body = "# Gap\n\nThe authored body recovered from the P0 rework pack.\n"
        body_path.write_text(recovered_body, encoding="utf-8")
        mapping = {
            "doc-x": {
                "body_file": str(body_path),
                "sha256": sha256_text(recovered_body),
                "source": "docs/evidence/rework/tranche-0/rework-content-P0.json#closure",
                "rationale": "a hollow legacy row recovered, never invented",
            }
        }
        hollow = {
            "doc-x": {
                "id": "doc-x",
                "title": "Binary",
                "category": "evidence",
                "body": None,
                "status": "active",
                "published_at": "2026-12-09T10:00:00+00:00",
            }
        }
        quiet = FakeTransport(hollow)
        recovered = run_batch(
            quiet, [blank_row], categories=categories, limit=0, recover=mapping
        )
        assert recovered["failed"] == [], recovered["failed"]
        item = recovered["items"][0]
        assert item["recovered"]["sha256"] == sha256_text(recovered_body), item
        assert item["body_sha256"] == sha256_text(recovered_body), item
        compose_call = next(
            call for call in quiet.calls if call["action"] == "documents.compose"
        )
        provenance = compose_call["input"]["meta"]["reauthor_of"]["recovered"]
        assert provenance["source"].startswith("docs/evidence/"), provenance
        assert quiet.documents[item["document_id"]]["body"] == recovered_body
        bad = {"doc-x": dict(mapping["doc-x"], sha256="0" * 64)}
        tampered = run_batch(
            FakeTransport(hollow), [blank_row], categories=categories, limit=0, recover=bad
        )
        assert tampered["items"] == [], tampered["items"]
        assert "the mapping says" in tampered["failed"][0]["reason"], tampered["failed"]
        # A pre-template row (non-empty body) named by the mapping is composed from the
        # authored body too, with the same provenance: the authored body is the original
        # restructured under its category's headings, never a blank (#2156).
        pre_template = {
            "doc-x": dict(
                hollow["doc-x"],
                body="# Live\n\nAn old body with no template headings.\n",
            )
        }
        restructured = run_batch(
            FakeTransport(pre_template),
            [blank_row],
            categories=categories,
            limit=0,
            recover=mapping,
        )
        assert restructured["failed"] == [], restructured["failed"]
        assert restructured["items"][0]["body_sha256"] == sha256_text(recovered_body)
    # --rekey points each output claim at its successor: the row id (the claim) is stable,
    # the subject moves, the original is recorded, and an uncovered row is reported (#2156).
    receipts = [
        {"schema": SCHEMA, "items": [{"source_id": "doc-1", "document_id": "new-1"}]},
        {"schema": SCHEMA, "items": [{"source_id": "doc-2", "document_id": "new-2"}]},
    ]
    mapping = rekey_map(receipts, [pathlib.Path("a.json"), pathlib.Path("b.json")])
    assert mapping["doc-1"]["document_id"] == "new-1", mapping
    same = [
        receipts[0],
        {"schema": SCHEMA, "items": [{"source_id": "doc-1", "document_id": "new-1"}]},
    ]
    assert rekey_map(same, [pathlib.Path("a.json"), pathlib.Path("c.json")])[
        "doc-1"
    ]["document_id"] == "new-1"
    try:
        rekey_map(
            [
                receipts[0],
                {"schema": SCHEMA, "items": [{"source_id": "doc-1", "document_id": "new-9"}]},
            ],
            [pathlib.Path("a.json"), pathlib.Path("d.json")],
        )
    except Refusal as error:
        assert "doc-1" in str(error), error
    else:
        raise AssertionError("two receipts disagreeing about a successor were accepted")
    ledger = {
        "rows": [
            {"id": "output:doc-1", "kind": "output", "subject": "doc-1"},
            {"id": "output:doc-3", "kind": "output", "subject": "doc-3"},
            {"id": "action:x", "kind": "action", "subject": "x"},
        ]
    }
    rewritten, uncovered = rekey_rows(ledger, mapping)
    assert rewritten == 1, rewritten
    assert uncovered == ["doc-3"], uncovered
    rekeyed = ledger["rows"][0]
    assert rekeyed["id"] == "output:doc-1" and rekeyed["subject"] == "new-1", rekeyed
    assert rekeyed["reauth"]["source_document_id"] == "doc-1", rekeyed
    assert ledger["rows"][2]["subject"] == "x", "a non-output row moved"
    # The same command re-run is idempotent: the source is read from `reauth`, the subject
    # does not move again, and the row is still covered (never reported uncovered).
    again, again_uncovered = rekey_rows(ledger, mapping)
    assert (again, again_uncovered) == (1, ["doc-3"]), (again, again_uncovered)
    assert ledger["rows"][0]["subject"] == "new-1", ledger["rows"][0]
    # --dry-run invokes no write; --limit bounds one tranche.
    dry = FakeTransport(documents)
    planned = run_batch(dry, rows, categories=categories, limit=0, dry_run=True)
    assert len(planned["items"]) == len(rows), planned["items"]
    assert {call["action"] for call in dry.calls} == {"documents.get"}, dry.calls
    assert all("document_id" not in item for item in planned["items"])
    bounded = run_batch(FakeTransport(documents), rows, categories=categories, limit=1)
    assert len(bounded["items"]) == 1, bounded["items"]
    # The live transport is the deployed engine's operator path (programme-record.py), not an
    # HTTP bearer: the batch runs as the pod CLI's service actor and the tenant is TENANT.
    live = RecorderTransport(
        tenant=DEFAULT_TENANT, evidence=pathlib.Path("unused-evidence.md")
    )
    get_args, get_env = live.plan("documents.get", {"id": "doc-1"})
    assert str(RECORDER) in get_args, get_args
    assert "documents.get" in get_args, get_args
    assert get_env["TENANT"] == DEFAULT_TENANT, get_env.get("TENANT")
    assert "--evidence" not in get_args, "a read carried an evidence path"
    compose_args, _ = live.plan("documents.compose", {"title": "t", "body": "b"})
    assert "--evidence" in compose_args, compose_args
    assert "--read-action" not in compose_args, "compose reads back by the id in its output"
    request_args, _ = live.plan(
        "documents.request_publish", {"id": "new-1"}, if_match=1
    )
    assert "--if-match" in request_args, request_args
    assert request_args[request_args.index("--if-match") + 1] == "1", request_args
    assert "documents.get" in request_args, request_args
    gate_args, _ = live.plan(
        "approvals.request",
        {"gate": GATE, "kind": "gate", "target": "document/new-1"},
    )
    assert "approvals.list" in gate_args, gate_args
    assert "--read-id-from-output" in gate_args, gate_args
    # `--actor-id` names the composing member on EVERY call (write and read-back), so a
    # governance output is authored by the person, never the tenant's first member (#2156).
    named = RecorderTransport(
        tenant=DEFAULT_TENANT,
        evidence=pathlib.Path("unused-evidence.md"),
        actor_id="01a1efd4-c3e5-7b74-b32b-1b15683a8c4e",
    )
    named_compose, _ = named.plan("documents.compose", {"title": "t", "body": "b"})
    assert "--actor-id" in named_compose, named_compose
    assert named_compose[named_compose.index("--actor-id") + 1] == (
        "01a1efd4-c3e5-7b74-b32b-1b15683a8c4e"
    ), named_compose
    assert "--actor-id" not in compose_args, "the unnamed transport sent an actor"
    cases += 1
    print(
        "reauthor-outputs: self-test GATE.3 — a batch re-versions each body as a new "
        "version in review, publishes nothing, and runs as the pod CLI's service actor ... ok"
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
    # The live transport cannot send either control action, whatever the caller passes: the
    # refusal happens before a command or a payload file is built.
    live = RecorderTransport(tenant=DEFAULT_TENANT)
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
        "--tenant", default=DEFAULT_TENANT, help="the tenant passed to the pod CLI (TENANT)"
    )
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
    parser.add_argument(
        "--receipt",
        type=pathlib.Path,
        help="write the JSON receipt here (required for a live run; its evidence sits beside it)",
    )
    parser.add_argument(
        "--resume",
        type=pathlib.Path,
        help="a prior receipt; sources it composed are skipped",
    )
    parser.add_argument(
        "--actor-id",
        help="the tenant MEMBER the pod CLI records as the composing actor (forwarded as "
        "--actor-id). Without it the CLI acts as the tenant's first active member — a test "
        "identity in the live tenant, which fails the output probe (#2156)",
    )
    parser.add_argument(
        "--recover",
        type=pathlib.Path,
        help="a JSON mapping source document id -> {body_file, sha256, source}: an authored "
        "body recovered from the repository for a row that carries none or a pre-template "
        "body (never invented)",
    )
    parser.add_argument(
        "--only-file",
        type=pathlib.Path,
        help="a file of source document ids (one per line or a JSON array); the run processes "
        "only the population rows it names",
    )
    parser.add_argument(
        "--rekey",
        type=pathlib.Path,
        action="append",
        metavar="RECEIPT",
        help="point the ledger's governance output rows at their re-authored successors "
        "(repeatable; exits after writing the ledger)",
    )
    args = parser.parse_args(argv)

    if args.self_test:
        return self_test()

    if args.limit < 0:
        raise Refusal("--limit must be 0 (all) or a positive count")
    if args.rekey:
        receipts = [load_receipt(path) for path in args.rekey]
        mapping = rekey_map(receipts, args.rekey)
        ledger = load_ledger(args.ledger)
        rewritten, uncovered = rekey_rows(ledger, mapping)
        _verify_claims().write_ledger(ledger, path=args.ledger)
        print(
            f"reauthor-outputs: rekey wrote {rewritten} output row(s) to their successors; "
            f"{len(uncovered)} without a successor"
        )
        for source in uncovered:
            print(f"reauthor-outputs: uncovered {source}", file=sys.stderr)
        return 1 if uncovered else 0
    verify_claims = _verify_claims()
    categories = tuple(verify_claims.GOVERNANCE)
    rows = population(load_ledger(args.ledger), categories)
    if not rows:
        raise Refusal(f"{args.ledger} carries no governance output rows")
    recover = load_recover(args.recover) if args.recover else None
    if args.only_file:
        only = load_only(args.only_file)
        rows = [row for row in rows if str(row.get("subject") or "") in only]
        if not rows:
            raise Refusal(f"{args.only_file}: no population row carries a listed source id")
    evidence = None
    if not args.dry_run:
        if args.receipt is None:
            raise Refusal(
                "--receipt PATH is required for a live run: the recorder needs an evidence "
                "path and the approval ids must be kept"
            )
        evidence = args.receipt.with_name(args.receipt.name + ".evidence.md")
        evidence.parent.mkdir(parents=True, exist_ok=True)
        if not evidence.exists():
            evidence.write_text(EVIDENCE_HEADER, encoding="utf-8")
    resume = load_resume(args.resume) if args.resume else set()
    print(
        f"reauthor-outputs: {len(rows)} governance outputs; "
        f"limit {args.limit or 'all'}; {len(resume)} in the resume receipt",
        file=sys.stderr,
    )
    transport = RecorderTransport(
        tenant=args.tenant, evidence=evidence, actor_id=args.actor_id
    )
    receipt = run_batch(
        transport,
        rows,
        categories=categories,
        limit=args.limit,
        dry_run=args.dry_run,
        resume=resume,
        recover=recover,
        progress=lambda event: print(f"reauthor-outputs: {event}", file=sys.stderr),
    )
    receipt["tenant"] = args.tenant
    if args.actor_id:
        receipt["actor_id"] = str(args.actor_id)
    if args.recover:
        receipt["recover"] = str(args.recover)
    if evidence is not None:
        receipt["evidence"] = str(evidence)
    if args.receipt:
        write_receipt(receipt, args.receipt)
    json.dump(receipt, sys.stdout, indent=2, sort_keys=True)
    print()
    if args.receipt:
        approvals = [
            str(item["approval_id"])
            for item in receipt["items"]
            if item.get("approval_id")
        ]
        print(
            f"reauthor-outputs: receipt {args.receipt}; approvals: "
            + (", ".join(approvals) if approvals else "none"),
            file=sys.stderr,
        )
    if receipt.get("aborted"):
        return 2
    return 1 if receipt["failed"] else 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except Refusal as error:
        print(f"reauthor-outputs: {error}", file=sys.stderr)
        sys.exit(1)
