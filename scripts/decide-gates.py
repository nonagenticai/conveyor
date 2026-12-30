#!/usr/bin/env python3
"""Decide publish gates as an AI agent, through the designated approver account.

`scripts/reauthor-outputs.py` composes each output as a new version and opens its
`documents.publish` gate as the service actor. This driver reads each gate through
`approvals.list`, checks it, then POSTs `approvals.decide` with the `conveyor-approver` user
token (#2414, conveyor-gate-approval).

Who decides: an AI agent. The account is a user account, so without a `delegation_ref` the
server records `decided_by_kind=human`. That would be false, so every live decision needs
`--delegation-ref` (a published decision document; the server then records `rule`), the note
says an AI agent decided, and a decision the server records as anything but `rule` is reported
as `misrecorded` with a non-zero exit. A person decides in the product, not with this tool.

What it can decide: `documents.publish` on one `document/<id>` target, nothing else. Gates
about money, deletion, project or tranche state, external publishing or outside contacts are
refused by name, by kind and by target shape. There is no flag to widen that list.

Closures (`closure`, `projects.close`, `tranches.review` and the like) are the owner's own
decisions. They are refused first, with or without a delegation, and nothing overrides that.

It also reads the document and refuses category `decision`, or a document it cannot read. The
server accepts a published decision document as a delegation, so approving one here would let an
agent write its own mandate.

What it cannot detect: whether the same agent run also requested the gate. The record stores
accounts, not runs. The tool refuses a gate requested by the approver account and a gate with
no recorded requester; a run that opens a gate under another account and then decides it here
passes both checks. Keeping requester and decider apart is the caller's duty. Nor can it see a
document whose category is changed to `decision` after the check.

The token is minted at run time from the two SOPS-managed `conveyor-secrets` fields
(`CONVEYOR_APPROVER_PASSWORD`, `CONVEYOR_AGENT_APPROVER_CLIENT_SECRET`) through Keycloak's
`conveyor-agent-approver` client. The secret reads go through the cluster and are decoded in
memory: this script never prints, returns or writes a credential.

Usage:
    python3 -I scripts/decide-gates.py --self-test
    python3 -I scripts/decide-gates.py --approval-id ID --gate documents.publish \\
        --target document/ID --note NOTE --delegation-ref REF --tenant kata \\
        --out /tmp/decision.json
    python3 -I scripts/decide-gates.py --receipt /tmp/reauth.json --dry-run
    python3 -I scripts/decide-gates.py --receipt /tmp/reauth.json --delegation-ref REF \\
        --out /tmp/decisions.json
    python3 -I scripts/decide-gates.py --receipt /tmp/reauth.json --delegation-ref REF \\
        --only-file /tmp/ids.txt --resume /tmp/decisions.json --out /tmp/decisions-2.json

The one-shot mode (`--approval-id`) needs every option shown and writes a `decision/v1`
receipt; it refuses the batch-only `--dry-run`, `--resume` and `--limit`. The receipt mode
writes `decisions/v1`; its tenant defaults to `nonagentic`. The tenant is sent as
`X-Active-Tenant`. `--resume` skips every approval id the prior receipt already recorded. It
refuses the receipt of a batch that stopped or was interrupted during a post, until
`--checked-gate` names the gate it stopped at (`posting` in the receipt).

Receipt states: `approved` (or `decided` for a reject) only when the gate itself reads so;
`pending` when the decision is recorded but the gate still waits for others; `unknown` when
the answer was lost and the read-back does not show the decision; `needs_human` when the
server accepts only a person; `misrecorded`; `refused`. A batch posts one decision at a time and
stops after a `misrecorded` or `unknown` one (`aborted` in the receipt). The tool posts once per
gate and never retries without the delegation: that would record this agent as the human the gate
asks for.
Only `approved` and `decided` exit 0.

Environment for the live transport: CONVEYOR_SSH_KEY, CONVEYOR_HOST (the operator path to
the cluster). Never prints or writes a credential.
"""

from __future__ import annotations

import argparse
import base64
import datetime as dt
import http.client
import json
import os
import pathlib
import re
import subprocess
import sys
import threading
import time
import urllib.error
import urllib.parse
import urllib.request

ROOT = pathlib.Path(__file__).resolve().parents[1]
SCHEMA = "decisions/v1"
DECISION_SCHEMA = "decision/v1"
DEFAULT_BASE_URL = "https://conveyor.nonagentic.ai"
DEFAULT_AUTH_URL = (
    "https://auth.nonagentic.ai/realms/conveyor/protocol/openid-connect/token"
)
DEFAULT_TENANT = "nonagentic"
APPROVER_USERNAME = "conveyor-approver"
APPROVER_USER_ID = "01a1e8a7-8b23-76a9-9114-aafb95f7a545"
APPROVER_CLIENT_ID = "conveyor-agent-approver"
SECRET_NAME = "conveyor-secrets"
SECRET_NAMESPACE = "conveyor"
USER_AGENT = "conveyor-decide-gates/1.0"
NOTE = (
    "Owner direction 2026-11-30: build gates are decided through the designated "
    "conveyor-approver account. Re-authoring output gate opened by #2414."
)
PW_FIELD = "CONVEYOR_APPROVER_PASSWORD"
SECRET_FIELD = "CONVEYOR_AGENT_APPROVER_CLIENT_SECRET"
# The only gates this tool can decide: gate name -> the target shape it must carry. The
# requester chooses a gate's name, so its kind and target are checked too.
DECIDABLE_GATES = {"documents.publish": re.compile(r"document/[0-9A-Za-z-]+")}
# Closures are never decided here, whatever is delegated: the owner decides every one personally.
# `tranches.review` is the gate that closes a tranche.
OWNER_ONLY_GATES = (
    "closure",
    "projects.close",
    "development_projects.close",
    "tranches.review",
    "tranches.retire",
)
OWNER_ONLY_TARGET = re.compile(r"(project|tranche)/[^/]+/(close|review|retire)")
OWNER_ONLY = (
    "the owner decides every closure personally; this tool never does, with or without a "
    "delegation, and has no override"
)
DECIDABLE_KINDS = ("gate", "publication", "document", "document.publish")
AGENT_NOTE = "Decided by an AI agent through the conveyor-approver account."
DECIDED_BY = "an AI agent, through the conveyor-approver account"
NO_DELEGATION = (
    "--delegation-ref is required: without it the server records this agent's decision as human"
)
# The request may have been applied although no usable answer came back.
AMBIGUOUS_STATUSES = (0, 408, 500, 502, 503, 504, 520, 521, 522, 523, 524)
# The server's refusals that mean "only a person may decide this".
HUMAN_ONLY_CODES = (
    "human_only_gate",
    "executor_gate_requires_human",
    "card_done_human_required",
    "human_decision_required",
)
# A published document of this category is a delegation to the server. Approving one here would let
# an agent write its own mandate.
MANDATE_CATEGORY = "decision"
REAUTHOR_SCHEMAS = ("reauthor-receipt/v1", "reauthor-receipt/v2")


class Refusal(Exception):
    """The driver refused: a gate that cannot be decided, or a transport that failed."""


def iso_now() -> str:
    return dt.datetime.now(dt.timezone.utc).replace(microsecond=0).isoformat()


def load_json(path: pathlib.Path, label: str) -> dict:
    try:
        return json.loads(path.read_text(encoding="utf-8"))
    except OSError as error:
        raise Refusal(f"{path}: {error}") from error
    except json.JSONDecodeError as error:
        raise Refusal(f"{path}: not JSON ({error})") from error


def load_entries(receipt_paths: list[pathlib.Path], only_file: pathlib.Path | None = None):
    """Every (approval_id, source_id, document_id) a set of reauthor receipts names."""
    entries: list[dict] = []
    seen: set[str] = set()
    for path in receipt_paths:
        receipt = load_json(path, "receipt")
        if receipt.get("schema") not in REAUTHOR_SCHEMAS:
            raise Refusal(
                f"{path}: not a reauthor receipt (schema {receipt.get('schema')!r})"
            )
        for item in receipt.get("items", []):
            if not isinstance(item, dict) or not item.get("approval_id"):
                continue
            approval_id = str(item["approval_id"])
            if approval_id in seen:
                continue
            seen.add(approval_id)
            entries.append(
                {
                    "approval_id": approval_id,
                    "source_id": item.get("source_id"),
                    "document_id": item.get("document_id"),
                    "target": (
                        f"document/{item.get('document_id')}"
                        if item.get("document_id")
                        else None
                    ),
                }
            )
    if only_file is not None:
        try:
            text = only_file.read_text(encoding="utf-8").strip()
        except OSError as error:
            raise Refusal(f"{only_file}: {error}") from error
        if text.startswith("["):
            values = json.loads(text)
        else:
            values = [line.strip() for line in text.splitlines() if line.strip()]
        wanted = {str(value) for value in values}
        by_key: dict[str, dict] = {}
        for entry in entries:
            for key in (
                entry.get("approval_id"),
                entry.get("source_id"),
                entry.get("document_id"),
            ):
                if key:
                    by_key[str(key)] = entry
        selected: list[dict] = []
        picked: set[str] = set()
        for value in wanted:
            entry = by_key.get(value)
            if entry is None:
                raise Refusal(
                    f"{only_file}: {value!r} names no approval id or source in the receipts"
                )
            if entry["approval_id"] not in picked:
                picked.add(entry["approval_id"])
                selected.append(entry)
        entries = selected
    return entries


def load_resume(path: pathlib.Path | None, checked_gate: str | None = None) -> set[str]:
    """The ids a prior receipt decided. A receipt that stopped on a gate needs that gate named."""
    if path is None:
        return set()
    receipt = load_json(path, "decisions receipt")
    if receipt.get("schema") != SCHEMA:
        raise Refusal(f"{path}: not a {SCHEMA} receipt")
    if receipt.get("aborted") or receipt.get("posting"):
        gate = str(receipt.get("posting") or "")
        if not gate or checked_gate != gate:
            raise Refusal(
                f"{path}: the batch stopped at gate {gate or '(not recorded)'}: "
                f"{receipt.get('aborted') or 'interrupted during the post'}. Read that gate in the "
                "product first, then resume with --checked-gate and its id"
            )
    elif checked_gate:
        raise Refusal(f"{path}: this batch did not stop on a gate; drop --checked-gate")
    return {
        str(item["approval_id"])
        for item in receipt.get("items", [])
        if isinstance(item, dict) and item.get("approval_id")
    }


def _http(
    method: str,
    url: str,
    *,
    token: str | None = None,
    body: dict | None = None,
    form: dict | None = None,
    tenant: str | None = None,
    timeout: int = 30,
):
    data = None
    headers = {"User-Agent": USER_AGENT, "Accept": "application/json"}
    if form is not None:
        data = urllib.parse.urlencode(form).encode()
        headers["Content-Type"] = "application/x-www-form-urlencoded"
    elif body is not None:
        data = json.dumps(body).encode()
        headers["Content-Type"] = "application/json"
    if token:
        headers["Authorization"] = f"Bearer {token}"
    if tenant:
        headers["X-Active-Tenant"] = tenant
    request = urllib.request.Request(url, data=data, method=method, headers=headers)
    try:
        try:
            with urllib.request.urlopen(request, timeout=timeout) as response:
                status, payload = response.status, response.read()
        except urllib.error.HTTPError as error:
            status, payload = error.code, error.read()
    except (http.client.HTTPException, OSError) as error:
        # No complete answer (dropped, cut off, timed out). The request may have been applied.
        return 0, {"detail": f"transport: {type(error).__name__}: {error}"}
    try:
        parsed = json.loads(payload) if payload else {}
    except ValueError:
        parsed = None
    if not isinstance(parsed, dict):
        parsed = {"detail": payload.decode("utf-8", "replace")[:500]}
    return status, parsed


def unwrap(document: dict) -> dict:
    """The route wraps the action value under `output`; fixtures may carry it bare."""
    if isinstance(document, dict):
        output = document.get("output")
        if isinstance(output, dict):
            return output
        data = document.get("data")
        if isinstance(data, dict):
            return data
    return document if isinstance(document, dict) else {}


def cluster_secret_reader(
    ssh_key: str, ssh_host: str, namespace: str = SECRET_NAMESPACE, secret: str = SECRET_NAME
):
    """Read one `conveyor-secrets` field through the operator path; never echoes it."""

    def read(field: str) -> str:
        if not ssh_key or not ssh_host:
            raise Refusal("CONVEYOR_SSH_KEY and CONVEYOR_HOST are required to mint the token")
        command = (
            f"sudo KUBECONFIG=/etc/rancher/k3s/k3s.yaml kubectl -n {namespace} "
            f"get secret {secret} -o jsonpath='{{.data.{field}}}'"
        )
        env = dict(os.environ)
        env.setdefault(
            "FLEET_AUTHZ_BYPASS_REASON",
            "gate approval: mint the conveyor-approver token",
        )
        proc = subprocess.run(
            ["ssh", "-i", ssh_key, "-o", "ConnectTimeout=15", ssh_host, command],
            capture_output=True,
            text=True,
            env=env,
        )
        if proc.returncode != 0:
            raise Refusal(
                f"cannot read {field} from {secret}: kubectl exited {proc.returncode}"
            )
        value = proc.stdout.strip()
        if not value:
            raise Refusal(f"{field} is empty in {secret}")
        try:
            decoded = base64.b64decode(value).decode("utf-8")
        except (ValueError, UnicodeDecodeError) as error:
            raise Refusal(f"{field} is not base64 text") from error
        if not decoded:
            raise Refusal(f"{field} decoded empty")
        return decoded

    return read


def mint_user_token(
    secret_reader,
    *,
    auth_url: str = DEFAULT_AUTH_URL,
    client_id: str = APPROVER_CLIENT_ID,
    username: str = APPROVER_USERNAME,
    http=_http,
) -> tuple[str, float]:
    """Mint the approver's user token from the secret reader; secrets never leave memory."""
    pw_value = secret_reader(PW_FIELD)
    client_secret = secret_reader(SECRET_FIELD)
    status, body = http(
        "POST",
        auth_url,
        form={
            "grant_type": "password",
            "client_id": client_id,
            "username": username,
            "password": pw_value,
            "client_secret": client_secret,
        },
    )
    if status != 200 or not body.get("access_token"):
        raise Refusal(f"the approver token mint answered {status}")
    return str(body["access_token"]), float(body.get("expires_in") or 300)


class LiveClient:
    """The approver's user-token client: mint from SOPS secrets, list gates, decide."""

    def __init__(
        self,
        *,
        base_url: str,
        tenant: str,
        auth_url: str,
        client_id: str,
        username: str,
        secret_reader,
        http=_http,
    ):
        self.base_url = base_url.rstrip("/")
        self.tenant = tenant
        self.auth_url = auth_url
        self.client_id = client_id
        self.username = username
        self.secret_reader = secret_reader
        self.http = http
        self._token: str | None = None
        self._token_expires_at = 0.0
        self._token_lock = threading.Lock()

    def token(self) -> str:
        with self._token_lock:
            if self._token and time.monotonic() < self._token_expires_at - 30:
                return self._token
            token, expires_in = mint_user_token(
                self.secret_reader,
                auth_url=self.auth_url,
                client_id=self.client_id,
                username=self.username,
                http=self.http,
            )
            self._token = token
            self._token_expires_at = time.monotonic() + expires_in
            return self._token

    def invalidate_token(self) -> None:
        with self._token_lock:
            self._token = None
            self._token_expires_at = 0.0

    def list_approvals(self) -> dict[str, dict]:
        gates: dict[str, dict] = {}
        cursor: str | None = None
        for _ in range(50):
            payload: dict = {"limit": 200}
            if cursor:
                payload["cursor"] = cursor
            status, body = self._post(
                "/api/actions/approvals.list/invocations", {"input": payload}
            )
            if status != 200:
                raise Refusal(f"approvals.list answered {status}: {body.get('detail', '')}")
            data = unwrap(body)
            items = data.get("items")
            if not isinstance(items, list):
                raise Refusal("approvals.list carried no items list")
            for item in items:
                if isinstance(item, dict) and item.get("id"):
                    gates[str(item["id"])] = item
            cursor = data.get("next_cursor")
            if not cursor:
                return gates
        raise Refusal("approvals.list did not finish within 50 pages")

    def document(self, document_id: str) -> dict:
        status, body = self._post(
            "/api/actions/documents.get/invocations", {"input": {"id": document_id}}
        )
        if status != 200:
            raise Refusal(f"documents.get answered {status}: {body.get('detail', '')}")
        return unwrap(body)

    def _post(self, path: str, payload: dict):
        """POST with the approver token; a 401 re-mints once (the token lives 300 s)."""
        status, body = 0, {}
        for attempt in range(2):
            token = self.token()
            status, body = self.http(
                "POST",
                f"{self.base_url}{path}",
                token=token,
                body=payload,
                tenant=self.tenant,
            )
            if status != 401 or attempt:
                break
            self.invalidate_token()
        return status, body

    def decide(
        self,
        approval_id: str,
        decision: str,
        note: str,
        delegation_ref: str | None = None,
    ):
        if not str(delegation_ref or "").strip():
            raise Refusal(NO_DELEGATION)
        payload: dict = {
            "approval_id": approval_id,
            "decision": decision,
            "note": note,
            "delegation_ref": delegation_ref,
        }
        status, body = self._post(
            "/api/actions/approvals.decide/invocations",
            {"input": payload},
        )
        return status, unwrap(body)


def check_gate(entry: dict, gate: dict | None) -> tuple[str, str]:
    """Why a gate may or may not be decided here: 'decidable' or 'skip'/'refuse' + reason."""
    if not isinstance(gate, dict):
        return "refuse", "the approval id resolves to no gate in approvals.list"
    if gate.get("gate") in OWNER_ONLY_GATES or OWNER_ONLY_TARGET.fullmatch(
        str(gate.get("target") or "")
    ):
        return "refuse", OWNER_ONLY
    status = str(gate.get("status") or "")
    if status in ("approved", "rejected", "cancelled", "expired"):
        return "skip", f"already {status}"
    if status != "pending":
        return "refuse", f"status {status!r} is not pending"
    requested_by = str(
        gate.get("requested_by") or gate.get("requested_by_id") or ""
    )
    requested_label = str(gate.get("requested_by_label") or "")
    if requested_by == APPROVER_USER_ID or requested_label == APPROVER_USERNAME:
        return "refuse", "requester == approver: the approver may not decide its own gate"
    if not requested_by:
        return "refuse", "no recorded requester: independence cannot be checked"
    gate_name = str(gate.get("gate") or "")
    shape = DECIDABLE_GATES.get(gate_name)
    if shape is None:
        return "refuse", f"gate {gate_name!r} is not one of {sorted(DECIDABLE_GATES)}"
    if entry.get("gate") and entry["gate"] != gate_name:
        return "refuse", f"gate {gate_name!r} is not {entry['gate']!r}"
    kind = str(gate.get("kind") or "")
    if kind not in DECIDABLE_KINDS:
        return "refuse", f"gate kind {kind!r} is not a publish kind"
    target = str(gate.get("target") or "")
    if not shape.fullmatch(target):
        return "refuse", f"target {target!r} is not a single document"
    if entry.get("target") and target != entry["target"]:
        return "refuse", f"target {target!r} is not {entry['target']!r}"
    decisions = gate.get("decisions")
    if isinstance(decisions, list) and any(
        isinstance(item, dict) and item.get("decision") == "approve" for item in decisions
    ):
        return "skip", "an approving decision is already recorded"
    return "decidable", ""


def check_document(client, gate: dict) -> str:
    """Why the document behind a publish gate may not be decided here, or an empty string."""
    document_id = str(gate["target"]).partition("/")[2]
    try:
        document = client.document(document_id)
    except Refusal as error:
        return f"the document cannot be read, so its category is unknown: {error}"
    if str(document.get("id") or "") != document_id:
        return "the document cannot be read, so its category is unknown: another id came back"
    category = str(document.get("category") or "").strip().lower()
    if not category:
        return "the document has no category, so it cannot be ruled out as a decision"
    if category == MANDATE_CATEGORY:
        return (
            "the document is a decision: once published it can serve as a delegation, and an "
            "agent may not approve its own mandate"
        )
    return ""


def agent_note(note: str) -> str:
    """The note as posted: it always says who decided."""
    return f"{AGENT_NOTE} {str(note).strip()}"


def settle(
    client,
    approval_id: str,
    status: int,
    body: dict,
    *,
    decision: str,
    note: str,
) -> dict:
    """What one approvals.decide call did. HTTP 200 alone never means approved."""

    def own(record: dict) -> dict:
        for item in record.get("decisions") or []:
            if (
                isinstance(item, dict)
                and str(item.get("approver_id") or "") == APPROVER_USER_ID
                and item.get("decision") == decision
                and str(item.get("note") or "").strip() == note.strip()
            ):
                return item
        return {}

    if status != 200 and status not in AMBIGUOUS_STATUSES:
        human_only = any(code in json.dumps(body) for code in HUMAN_ONLY_CODES)
        return {
            "state": "needs_human" if human_only else "refused",
            "reason": f"approvals.decide answered {status}: "
            f"{json.dumps(body, sort_keys=True)[:400]}",
        }
    record = body if status == 200 else {}
    kind = record.get("decided_by_kind") or own(record).get("decided_by_kind")
    outcome: dict = {}
    if not kind or not record.get("status"):
        try:
            record = client.list_approvals().get(approval_id) or {}
        except Refusal as error:
            return {
                "state": "unknown",
                "reason": f"approvals.decide answered {status}; the read-back failed: {error}",
            }
        mine = own(record)
        outcome["readback_status"] = record.get("status")
        if not mine:
            return {
                **outcome,
                "state": "unknown",
                "reason": f"approvals.decide answered {status}; the read-back does not show "
                "this decision. It may still land: read the gate again before any retry",
            }
        kind = mine.get("decided_by_kind")
    outcome["status"] = record.get("status")
    outcome["recorded_as"] = kind
    wanted = "approved" if decision == "approve" else "rejected"
    if kind != "rule":
        outcome["state"] = "misrecorded"
        outcome["reason"] = f"the server recorded this agent's decision as {kind!r}, not 'rule'"
    elif record.get("status") != wanted:
        outcome["state"] = "pending"
        outcome["reason"] = f"the decision is recorded but the gate reads {record.get('status')!r}"
    else:
        outcome["state"] = "approved" if decision == "approve" else "decided"
    return outcome


def decide_batch(
    client,
    entries: list[dict],
    *,
    decision: str = "approve",
    note: str = NOTE,
    delegation_ref: str | None = None,
    dry_run: bool = False,
    limit: int = 0,
    resume=(),
    progress=None,
    checkpoint=None,
    workers: int = 1,
) -> dict:
    """Read every gate via approvals.list and decide each decidable one.

    Decisions are posted one at a time, whatever `workers` is: each answer is checked before the
    next post. A decision recorded as anything but `rule`, or one whose outcome is unknown, stops
    the batch; the gates left over are listed as skipped.
    """
    say = progress or (lambda _event: None)
    save = checkpoint or (lambda _receipt: None)
    if not dry_run and not str(delegation_ref or "").strip():
        raise Refusal(NO_DELEGATION)
    note = agent_note(note)
    lock = threading.RLock()
    post_lock = threading.Lock()
    receipt = {
        "schema": SCHEMA,
        "generated_at": iso_now(),
        "dry_run": dry_run,
        "decision": decision,
        "decided_by": DECIDED_BY,
        "delegation_ref": delegation_ref,
        "population": len(entries),
        "items": [],
        "skipped": [],
        "failed": [],
        "aborted": None,
        # The gate being posted. It stays set when the outcome is wrong or unknown.
        "posting": None,
    }
    gates: dict[str, dict] | None = None
    gates_lock = threading.Lock()
    selected: list[dict] = []
    for entry in entries:
        approval_id = str(entry.get("approval_id") or "")
        if not approval_id:
            continue
        if limit and len(selected) >= limit:
            break
        if approval_id in resume:
            receipt["skipped"].append(
                {"approval_id": approval_id, "reason": "already in the resume receipt"}
            )
            continue
        selected.append(entry)

    def get_gates() -> dict[str, dict]:
        nonlocal gates
        with gates_lock:
            if gates is None:
                gates = client.list_approvals()
            return gates

    def save_locked() -> None:
        with lock:
            save(receipt)

    def stopped(approval_id: str) -> bool:
        if not receipt["aborted"]:
            return False
        with lock:
            receipt["skipped"].append(
                {"approval_id": approval_id, "reason": f"not posted: {receipt['aborted']}"}
            )
            save_locked()
        return True

    def process_entry(entry: dict) -> None:
        approval_id = str(entry.get("approval_id") or "")
        if stopped(approval_id):
            return
        item = {
            "approval_id": approval_id,
            "source_id": entry.get("source_id"),
            "document_id": entry.get("document_id"),
            "target": entry.get("target"),
            "decision": None,
            "state": "planned",
            "approver": APPROVER_USERNAME,
        }
        try:
            gate = get_gates().get(approval_id)
            verdict, reason = check_gate(entry, gate)
            if verdict == "decidable":
                reason = check_document(client, gate)
                verdict = "refuse" if reason else verdict
            if verdict == "skip":
                with lock:
                    receipt["skipped"].append(
                        {"approval_id": approval_id, "reason": reason}
                    )
                    save_locked()
                say(f"skip {approval_id}: {reason}")
                return
            if verdict == "refuse":
                item["state"] = "refused"
                item["reason"] = reason
                with lock:
                    receipt["failed"].append(
                        {"approval_id": approval_id, "reason": reason}
                    )
                    save_locked()
                say(f"REFUSE {approval_id}: {reason}")
                return
            item["target"] = gate.get("target") or item["target"]
            item["requested_by"] = gate.get("requested_by")
            if dry_run:
                item["state"] = "planned"
                with lock:
                    receipt["items"].append(item)
                    save_locked()
                say(f"plan decide {approval_id} ({item['target']})")
                return
            with post_lock:
                if stopped(approval_id):
                    return
                with lock:
                    # Written before the POST, so an interruption cannot hide a decision.
                    receipt["posting"] = approval_id
                    save_locked()
                try:
                    status, body = client.decide(
                        approval_id, decision, note, delegation_ref=delegation_ref
                    )
                    item["decided_at"] = iso_now()
                    item["http_status"] = status
                    item.update(
                        settle(client, approval_id, status, body, decision=decision, note=note)
                    )
                except Refusal:
                    receipt["posting"] = None
                    raise
                except BaseException as error:
                    receipt["aborted"] = f"{approval_id} crashed: {type(error).__name__}"
                    raise
                if item["state"] in ("misrecorded", "unknown"):
                    receipt["aborted"] = f"the batch stopped, {approval_id} is {item['state']}"
                else:
                    receipt["posting"] = None
            if item["state"] in ("approved", "decided"):
                item["decision"] = decision
                item["approver"] = body.get("decided_by_label") or APPROVER_USERNAME
                with lock:
                    receipt["items"].append(item)
                    save_locked()
                say(f"decided {approval_id}: {item['state']}")
            else:
                with lock:
                    receipt["failed"].append(
                        {
                            "approval_id": approval_id,
                            "state": item["state"],
                            "reason": item["reason"],
                        }
                    )
                    save_locked()
                say(f"FAIL {approval_id}: {item['state']}: {item['reason']}")
        except Refusal as error:
            item["state"] = "refused"
            item["reason"] = str(error)
            with lock:
                receipt["failed"].append(
                    {"approval_id": approval_id, "reason": str(error)}
                )
                save_locked()
            say(f"FAIL {approval_id}: {error}")

    if workers <= 1:
        for entry in selected:
            process_entry(entry)
        return receipt

    import concurrent.futures

    with concurrent.futures.ThreadPoolExecutor(max_workers=workers) as pool:
        futures = [pool.submit(process_entry, entry) for entry in selected]
        for future in concurrent.futures.as_completed(futures):
            exception = future.exception()
            if exception is not None:
                raise exception
    return receipt


def decide_one(
    client,
    approval_id: str,
    *,
    gate: str,
    target: str,
    note: str,
    delegation_ref: str,
    decision: str = "approve",
    checkpoint=None,
) -> dict:
    """The `--approval-id` mode: read one gate, check it as the batch mode does, decide it.

    The receipt is `decision/v1` and never carries a credential. `decided_by` says who decided;
    `recorded_as` is the kind the server stored (#4581).
    """
    approval_id = str(approval_id or "").strip()
    if not approval_id:
        raise Refusal("--approval-id is required")
    if gate in OWNER_ONLY_GATES:
        raise Refusal(OWNER_ONLY)
    if gate not in DECIDABLE_GATES:
        raise Refusal(f"--gate must be one of {sorted(DECIDABLE_GATES)}, not {gate!r}")
    if not str(target or "").strip():
        raise Refusal("--target is required with --approval-id")
    if not str(note or "").strip():
        raise Refusal("--note is required with --approval-id")
    if not str(delegation_ref or "").strip():
        raise Refusal(NO_DELEGATION)
    if decision not in ("approve", "reject"):
        raise Refusal(f"--decision must be approve or reject, not {decision!r}")
    note = agent_note(note)
    receipt = {
        "schema": DECISION_SCHEMA,
        "generated_at": iso_now(),
        "tenant": getattr(client, "tenant", None),
        "approval_id": approval_id,
        "gate": gate,
        "target": target,
        "decision": decision,
        "decided_by": DECIDED_BY,
        "note": note,
        "delegation_ref": delegation_ref,
        "http_status": None,
        "state": "refused",
        "approver": APPROVER_USERNAME,
    }
    live = client.list_approvals().get(approval_id)
    verdict, reason = check_gate(
        {"approval_id": approval_id, "gate": gate, "target": target},
        live,
    )
    if verdict == "decidable":
        reason = check_document(client, live)
        verdict = "refuse" if reason else verdict
    if verdict != "decidable":
        receipt["reason"] = f"not posted: {reason}"
        return receipt
    receipt["requested_by"] = live.get("requested_by")
    if checkpoint:
        # Written before the POST, so a crash cannot leave a decision without a receipt.
        checkpoint({**receipt, "state": "unknown", "reason": "posting"})
    status, body = client.decide(approval_id, decision, note, delegation_ref=delegation_ref)
    receipt["http_status"] = status
    receipt.update(
        settle(client, approval_id, status, body, decision=decision, note=note)
    )
    return receipt


def _no_credential_in_receipt(receipt: dict) -> None:
    text = json.dumps(receipt, sort_keys=True)
    for word in (
        "access_token",
        "client_secret",
        "refresh_token",
        "CONVEYOR_APPROVER_PASSWORD",
        "CONVEYOR_AGENT_APPROVER_CLIENT_SECRET",
    ):
        if word in text:
            raise AssertionError(f"the receipt carries credential material: {word}")


def self_test() -> int:
    """Fixtures only: no network, no files, no estate; no credential is present."""
    entries = [
        {
            "approval_id": "gate-1",
            "source_id": "doc-1",
            "document_id": "new-1",
            "target": "document/new-1",
        },
        {
            "approval_id": "gate-self",
            "source_id": "doc-2",
            "document_id": "new-2",
            "target": "document/new-2",
        },
        {
            "approval_id": "gate-done",
            "source_id": "doc-3",
            "document_id": "new-3",
            "target": "document/new-3",
        },
        {
            "approval_id": "gate-wrong",
            "source_id": "doc-4",
            "document_id": "new-4",
            "target": "document/new-4",
        },
    ]

    class FakeClient:
        def __init__(self):
            self.gates = {
                "gate-1": {
                    "id": "gate-1",
                    "gate": "documents.publish",
                    "kind": "gate",
                    "status": "pending",
                    "requested_by": "service-actor",
                    "requested_by_label": "service actor",
                    "target": "document/new-1",
                },
                "gate-self": {
                    "id": "gate-self",
                    "gate": "documents.publish",
                    "kind": "gate",
                    "status": "pending",
                    "requested_by": APPROVER_USER_ID,
                    "requested_by_label": APPROVER_USERNAME,
                    "target": "document/new-2",
                },
                "gate-done": {
                    "id": "gate-done",
                    "gate": "documents.publish",
                    "kind": "gate",
                    "status": "approved",
                    "requested_by": "service-actor",
                    "target": "document/new-3",
                },
                "gate-wrong": {
                    "id": "gate-wrong",
                    "gate": "documents.publish",
                    "kind": "gate",
                    "status": "pending",
                    "requested_by": "service-actor",
                    "target": "document/other",
                },
            }
            self.calls: list[dict] = []

        def list_approvals(self):
            return dict(self.gates)

        def document(self, document_id):
            return {"id": document_id, "category": "evidence"}

        def decide(self, approval_id, decision, note, delegation_ref=None):
            self.calls.append(
                {"approval_id": approval_id, "decision": decision, "note": note}
            )
            if approval_id == "gate-fail":
                return 409, {"detail": "approval conflict"}
            return 200, {
                "id": approval_id,
                "status": "approved",
                "decided_by_label": APPROVER_USERNAME,
                "decided_by_kind": "rule" if delegation_ref else "human",
            }

    client = FakeClient()
    receipt = decide_batch(
        client,
        entries,
        delegation_ref="doc-1",
    )
    _no_credential_in_receipt(receipt)
    assert receipt["schema"] == SCHEMA, receipt
    assert [item["approval_id"] for item in receipt["items"]] == ["gate-1"], receipt["items"]
    assert receipt["items"][0]["state"] == "approved", receipt["items"]
    assert receipt["items"][0]["approver"] == APPROVER_USERNAME
    assert {item["approval_id"] for item in receipt["skipped"]} == {"gate-done"}, receipt["skipped"]
    refused = {item["approval_id"]: item["reason"] for item in receipt["failed"]}
    assert "requester == approver" in refused["gate-self"], refused
    assert "is not" in refused["gate-wrong"], refused
    assert [call["approval_id"] for call in client.calls] == ["gate-1"], client.calls
    # dry-run lists gates and posts no decision.
    dry_client = FakeClient()
    planned = decide_batch(
        dry_client,
        entries,
        dry_run=True,
    )
    assert dry_client.calls == [], dry_client.calls
    assert [item["approval_id"] for item in planned["items"]] == ["gate-1"], planned["items"]
    assert planned["items"][0]["state"] == "planned"
    # resume skips every approval id already recorded.
    resumed_client = FakeClient()
    resumed = decide_batch(
        resumed_client,
        entries,
        delegation_ref="doc-1",
        resume={"gate-1", "gate-self", "gate-done", "gate-wrong"},
    )
    assert resumed_client.calls == [], resumed_client.calls
    assert len(resumed["skipped"]) == 4, resumed["skipped"]
    # --limit bounds the decisions posted.
    limited_client = FakeClient()
    limited = decide_batch(
        limited_client,
        entries,
        delegation_ref="doc-1",
        limit=1,
    )
    assert len(limited_client.calls) == 1 and len(limited["items"]) == 1, limited
    # The check refuses the approver as its own requester before any POST.
    assert check_gate(
        entries[1],
        FakeClient().gates["gate-self"],
    )[0] == "refuse"
    # The mint uses a fake HTTP and secret reader; no credential leaves the function.
    token_calls = []

    def fake_http(method, url, *, token=None, body=None, form=None, tenant=None, timeout=30):
        token_calls.append(
            {
                "url": url,
                "form": dict(form or {}),
                "tenant": tenant,
                "body": body,
                "token": token,
            }
        )
        if form is not None:
            return 200, {"access_token": "fixture-token", "expires_in": 300}
        return 200, {
            "output": {
                "id": "gate-1",
                "status": "approved",
                "decided_by_label": APPROVER_USERNAME,
                "decided_by_kind": "rule",
            }
        }

    live = LiveClient(
        base_url="https://example.invalid",
        tenant=DEFAULT_TENANT,
        auth_url="https://example.invalid/token",
        client_id=APPROVER_CLIENT_ID,
        username=APPROVER_USERNAME,
        secret_reader=lambda field: "fixture-secret-" + field,
        http=fake_http,
    )
    assert live.token() == "fixture-token"
    assert token_calls[0]["form"]["username"] == APPROVER_USERNAME
    assert token_calls[0]["form"]["client_id"] == APPROVER_CLIENT_ID
    # The tenant rides every decision request and delegation_ref rides the input.
    status, body = live.decide("gate-1", "approve", "publish", delegation_ref="doc-1")
    assert status == 200 and body["status"] == "approved", (status, body)
    decide_calls = [c for c in token_calls if c["url"].endswith("/approvals.decide/invocations")]
    assert decide_calls and decide_calls[-1]["tenant"] == DEFAULT_TENANT, decide_calls
    assert decide_calls[-1]["body"]["input"]["delegation_ref"] == "doc-1", decide_calls
    assert decide_calls[-1]["token"] == "fixture-token", decide_calls
    # Without a delegation_ref nothing is posted: the server would record `human`.
    posted = len(token_calls)
    try:
        live.decide("gate-1", "approve", "publish")
        raise AssertionError("a decision without a delegation_ref was posted")
    except Refusal:
        assert len(token_calls) == posted, token_calls
    # The one-shot mode reads and checks the gate before it posts.
    single_client = FakeClient()
    single = decide_one(
        single_client,
        "gate-1",
        gate="documents.publish",
        target="document/new-1",
        note="publish",
        delegation_ref="doc-1",
    )
    _no_credential_in_receipt(single)
    assert single["schema"] == DECISION_SCHEMA and single["state"] == "approved", single
    assert single["recorded_as"] == "rule" and "AI agent" in single["decided_by"], single
    refused_client = FakeClient()
    own_gate = decide_one(
        refused_client,
        "gate-self",
        gate="documents.publish",
        target="document/new-2",
        note="publish",
        delegation_ref="doc-1",
    )
    assert own_gate["state"] == "refused" and refused_client.calls == [], own_gate
    print(
        "decide-gates: self-test — reads each gate, refuses requester==approver, decides as "
        "the designated approver, skips decided/resumed gates, never posts on dry-run or "
        "without a delegation_ref, checks the gate in one-shot mode ... ok"
    )
    return 0


def main(argv=None) -> int:
    parser = argparse.ArgumentParser(
        description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter
    )
    parser.add_argument("--self-test", action="store_true")
    parser.add_argument(
        "--receipt",
        type=pathlib.Path,
        action="append",
        metavar="RECEIPT",
        help="a reauthor-outputs run receipt carrying approval ids (repeatable)",
    )
    parser.add_argument(
        "--only-file",
        type=pathlib.Path,
        help="a file of approval ids, source ids or document ids (one per line or JSON array)",
    )
    parser.add_argument("--dry-run", action="store_true", help="batch mode: list gates; decide nothing")
    parser.add_argument("--limit", type=int, default=0, help="gates to decide (0 = all)")
    parser.add_argument(
        "--resume", type=pathlib.Path, help="a prior decisions/v1 receipt; skip its ids"
    )
    parser.add_argument(
        "--checked-gate",
        metavar="ID",
        help="with --resume of a stopped batch: the gate it stopped at, after you have read it",
    )
    parser.add_argument(
        "--workers",
        type=int,
        default=1,
        help="concurrent document checks (default 1); decisions are always posted one at a time",
    )
    parser.add_argument(
        "--approval-id",
        help="one-shot mode: decide this single approval id",
    )
    parser.add_argument(
        "--gate", help="one-shot mode: the gate name expected, one of " + ", ".join(DECIDABLE_GATES)
    )
    parser.add_argument("--target", help="one-shot mode: the gate target expected (document/ID)")
    parser.add_argument(
        "--delegation-ref",
        default=None,
        help="published decision document that delegates this; required for every live decision",
    )
    parser.add_argument(
        "--out",
        type=pathlib.Path,
        help="write the decisions/v1 (or decision/v1) receipt here",
    )
    parser.add_argument(
        "--tenant", help=f"required in one-shot mode; batch default {DEFAULT_TENANT}"
    )
    parser.add_argument("--base-url", default=DEFAULT_BASE_URL)
    parser.add_argument("--auth-url", default=DEFAULT_AUTH_URL)
    parser.add_argument("--client-id", default=APPROVER_CLIENT_ID)
    parser.add_argument("--decision", choices=("approve", "reject"), default="approve")
    parser.add_argument(
        "--note",
        default=None,
        help="decision note (required with --approval-id; batch mode defaults to the standard note)",
    )
    parser.add_argument("--ssh-key", default=os.environ.get("CONVEYOR_SSH_KEY", ""))
    parser.add_argument("--ssh-host", default=os.environ.get("CONVEYOR_HOST", ""))
    parser.add_argument("--namespace", default=SECRET_NAMESPACE)
    parser.add_argument("--secret", default=SECRET_NAME)
    args = parser.parse_args(argv)

    if args.self_test:
        return self_test()
    if args.limit < 0:
        raise Refusal("--limit must be 0 (all) or a positive count")
    if args.workers < 1:
        raise Refusal("--workers must be at least 1")
    if args.approval_id and (args.receipt or args.only_file):
        raise Refusal("use --approval-id alone or --receipt/--only-file, not both")
    single = bool(args.approval_id)
    if single:
        for flag in ("tenant", "gate", "target", "note", "out"):
            if not getattr(args, flag):
                raise Refusal(f"--{flag} is required with --approval-id")
        # The one-shot mode always posts, so a batch-only flag must never be silently ignored.
        if args.dry_run or args.resume or args.limit or args.checked_gate:
            raise Refusal(
                "--dry-run, --resume, --checked-gate and --limit apply to the receipt batch mode only"
            )
        entries = []
    else:
        if not args.receipt and not args.only_file:
            raise Refusal("--receipt or --only-file is required (or --approval-id for one gate)")
        if not args.dry_run and args.out is None:
            raise Refusal("--out PATH is required for a live decision run")
        if args.only_file and not args.receipt:
            text = args.only_file.read_text(encoding="utf-8").strip()
            if text.startswith("["):
                values = json.loads(text)
            else:
                values = [line.strip() for line in text.splitlines() if line.strip()]
            entries = [
                {
                    "approval_id": str(value),
                    "source_id": None,
                    "document_id": None,
                    "target": None,
                }
                for value in values
                if value
            ]
        else:
            entries = load_entries(args.receipt or [], args.only_file)
        if not entries:
            raise Refusal("the receipts name no approval ids")
    if not args.dry_run and not str(args.delegation_ref or "").strip():
        raise Refusal(NO_DELEGATION)
    if args.checked_gate and not args.resume:
        raise Refusal("--checked-gate needs --resume")
    resume = load_resume(args.resume, args.checked_gate)
    args.tenant = args.tenant or DEFAULT_TENANT
    reader = cluster_secret_reader(
        args.ssh_key, args.ssh_host, namespace=args.namespace, secret=args.secret
    )
    client = LiveClient(
        base_url=args.base_url,
        tenant=args.tenant,
        auth_url=args.auth_url,
        client_id=args.client_id,
        username=APPROVER_USERNAME,
        secret_reader=reader,
    )

    def checkpoint(current: dict) -> None:
        if args.out:
            args.out.parent.mkdir(parents=True, exist_ok=True)
            args.out.write_text(
                json.dumps(current, indent=2, sort_keys=True) + "\n", encoding="utf-8"
            )

    if single:
        receipt = decide_one(
            client,
            args.approval_id,
            gate=args.gate,
            target=args.target,
            decision=args.decision,
            note=args.note,
            delegation_ref=args.delegation_ref,
            checkpoint=checkpoint,
        )
        checkpoint(receipt)
        json.dump(receipt, sys.stdout, indent=2, sort_keys=True)
        print()
        print(
            f"decide-gates: {receipt['approval_id']} {receipt['state']} "
            f"(HTTP {receipt['http_status']}, tenant {receipt['tenant']})"
        )
        return 0 if receipt["state"] in ("approved", "decided") else 1

    receipt = decide_batch(
        client,
        entries,
        decision=args.decision,
        note=args.note or NOTE,
        delegation_ref=args.delegation_ref,
        dry_run=args.dry_run,
        limit=args.limit,
        resume=resume,
        progress=lambda event: print(f"decide-gates: {event}", file=sys.stderr),
        checkpoint=checkpoint,
        workers=args.workers,
    )
    receipt["tenant"] = args.tenant
    if args.out:
        checkpoint(receipt)
    json.dump(receipt, sys.stdout, indent=2, sort_keys=True)
    print()
    print(
        f"decide-gates: {len(receipt['items'])} decided, {len(receipt['skipped'])} skipped, "
        f"{len(receipt['failed'])} failed"
    )
    return 1 if receipt["failed"] else 0


if __name__ == "__main__":
    try:
        sys.exit(main())
    except Refusal as error:
        print(f"decide-gates: {error}", file=sys.stderr)
        sys.exit(1)
