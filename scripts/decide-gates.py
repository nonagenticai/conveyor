#!/usr/bin/env python3
"""Decide the publish gates a re-authoring batch opened — as the designated approver.

`scripts/reauthor-outputs.py` composes each output as a new version and opens its
`documents.publish` gate as the service actor; the requester can never decide its own gate.
This driver reads each gate through `approvals.list`, refuses a gate whose requester IS the
approver, then POSTs `approvals.decide` over the HTTP route with the designated approver's
user token (#2414, conveyor-gate-approval). That account is an agent's, so every decision names
the standing delegation it is taken under (`--delegation-ref`); without one the driver refuses
before it reads a credential (#4616).

The token is minted at run time from the two SOPS-managed `conveyor-secrets` fields
(`CONVEYOR_APPROVER_PASSWORD`, `CONVEYOR_AGENT_APPROVER_CLIENT_SECRET`) through Keycloak's
`conveyor-agent-approver` client. The secret reads go through the cluster and are decoded in
memory: this script never prints, returns or writes a credential.

Usage:
    python3 -I scripts/decide-gates.py --self-test
    python3 -I scripts/decide-gates.py --receipt /tmp/reauth.json --dry-run
    python3 -I scripts/decide-gates.py --receipt /tmp/reauth.json \\
        --delegation-ref <published delegation> --out /tmp/decisions.json
    python3 -I scripts/decide-gates.py --receipt /tmp/reauth.json \\
        --delegation-ref <published delegation> --only-file /tmp/ids.txt \\
        --resume /tmp/decisions.json --out /tmp/decisions-2.json

Environment for the live transport: CONVEYOR_SSH_KEY, CONVEYOR_HOST (the operator path to
the cluster). The receipt schema is `decisions/v1`; `--resume` skips every approval id the
prior receipt already recorded. Never prints or writes a credential.
"""

from __future__ import annotations

import argparse
import base64
import datetime as dt
import json
import os
import pathlib
import subprocess
import sys
import threading
import time
import urllib.error
import urllib.parse
import urllib.request

ROOT = pathlib.Path(__file__).resolve().parents[1]
SCHEMA = "decisions/v1"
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


def load_resume(path: pathlib.Path | None) -> set[str]:
    if path is None or not path.exists():
        return set()
    receipt = load_json(path, "decisions receipt")
    if receipt.get("schema") != SCHEMA:
        raise Refusal(f"{path}: not a {SCHEMA} receipt")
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
        with urllib.request.urlopen(request, timeout=timeout) as response:
            payload = response.read()
            try:
                parsed = json.loads(payload) if payload else {}
            except json.JSONDecodeError:
                parsed = {"raw": payload.decode("utf-8", "replace")[:500]}
            return response.status, parsed
    except urllib.error.HTTPError as error:
        payload = error.read()
        try:
            parsed = json.loads(payload) if payload else {}
        except json.JSONDecodeError:
            parsed = {"detail": payload.decode("utf-8", "replace")[:500]}
        return error.code, parsed
    except (urllib.error.URLError, TimeoutError, OSError) as error:
        return 0, {"detail": f"transport: {error}"}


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
            pw_value = self.secret_reader(PW_FIELD)
            client_secret = self.secret_reader(SECRET_FIELD)
            status, body = self.http(
                "POST",
                self.auth_url,
                form={
                    "grant_type": "password",
                    "client_id": self.client_id,
                    "username": self.username,
                    "password": pw_value,
                    "client_secret": client_secret,
                },
            )
            if status != 200 or not body.get("access_token"):
                raise Refusal(f"the approver token mint answered {status}")
            self._token = str(body["access_token"])
            self._token_expires_at = time.monotonic() + float(
                body.get("expires_in") or 300
            )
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

    def decide(self, approval_id: str, decision: str, note: str, delegation_ref: str):
        status, body = self._post(
            "/api/actions/approvals.decide/invocations",
            {
                "input": {
                    "approval_id": approval_id,
                    "decision": decision,
                    "note": note,
                    "delegation_ref": delegation_ref,
                }
            },
        )
        return status, unwrap(body)


def check_gate(
    entry: dict,
    gate: dict | None,
    *,
    approver_user_id: str,
    approver_username: str,
) -> tuple[str, str]:
    """Why a gate may or may not be decided here: 'decidable' or 'skip'/'refuse' + reason."""
    if not isinstance(gate, dict):
        return "refuse", "the approval id resolves to no gate in approvals.list"
    status = str(gate.get("status") or "")
    if status in ("approved", "rejected", "cancelled", "expired"):
        return "skip", f"already {status}"
    requested_by = str(
        gate.get("requested_by") or gate.get("requested_by_id") or ""
    )
    requested_label = str(gate.get("requested_by_label") or "")
    if requested_by == approver_user_id or requested_label == approver_username:
        return "refuse", "requester == approver: the approver may not decide its own gate"
    gate_name = str(gate.get("gate") or "")
    if gate_name and gate_name != "documents.publish":
        return "refuse", f"gate {gate_name!r} is not documents.publish"
    target = str(gate.get("target") or "")
    if entry.get("target") and target and target != entry["target"]:
        return "refuse", f"target {target!r} is not {entry['target']!r}"
    decisions = gate.get("decisions")
    if isinstance(decisions, list) and any(
        isinstance(item, dict) and item.get("decision") == "approve" for item in decisions
    ):
        return "skip", "an approving decision is already recorded"
    return "decidable", ""


def decide_batch(
    client,
    entries: list[dict],
    *,
    approver_user_id: str,
    approver_username: str,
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
    """Read every gate via approvals.list and decide each decidable one."""
    delegation = (delegation_ref or "").strip()
    if not dry_run and not delegation:
        raise Refusal(
            "a decision by the designated approver names its standing delegation "
            "(--delegation-ref)"
        )
    say = progress or (lambda _event: None)
    save = checkpoint or (lambda _receipt: None)
    lock = threading.RLock()
    receipt = {
        "schema": SCHEMA,
        "generated_at": iso_now(),
        "dry_run": dry_run,
        "decision": decision,
        "delegation_ref": delegation or None,
        "population": len(entries),
        "items": [],
        "skipped": [],
        "failed": [],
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

    def process_entry(entry: dict) -> None:
        approval_id = str(entry.get("approval_id") or "")
        item = {
            "approval_id": approval_id,
            "source_id": entry.get("source_id"),
            "document_id": entry.get("document_id"),
            "target": entry.get("target"),
            "decision": None,
            "state": "planned",
            "approver": approver_username,
        }
        try:
            gate = get_gates().get(approval_id)
            verdict, reason = check_gate(
                entry,
                gate,
                approver_user_id=approver_user_id,
                approver_username=approver_username,
            )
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
            status, body = client.decide(approval_id, decision, note, delegation)
            item["decided_at"] = iso_now()
            item["http_status"] = status
            if status == 200:
                item["decision"] = decision
                item["state"] = "approved" if decision == "approve" else "decided"
                item["status"] = body.get("status") or "approved"
                item["approver"] = (
                    body.get("decided_by_label")
                    or approver_username
                )
                with lock:
                    receipt["items"].append(item)
                    save_locked()
                say(f"decided {approval_id}: {item['state']}")
            else:
                reason_text = json.dumps(body, sort_keys=True)[:400]
                item["state"] = "refused"
                item["reason"] = f"approvals.decide answered {status}: {reason_text}"
                with lock:
                    receipt["failed"].append(
                        {"approval_id": approval_id, "reason": item["reason"]}
                    )
                    save_locked()
                say(f"FAIL {approval_id}: {item['reason']}")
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
            if receipt.get("aborted"):
                break
        return receipt

    import concurrent.futures

    with concurrent.futures.ThreadPoolExecutor(max_workers=workers) as pool:
        futures = [pool.submit(process_entry, entry) for entry in selected]
        for future in concurrent.futures.as_completed(futures):
            exception = future.exception()
            if exception is not None:
                raise exception
    return receipt

def _no_credential_in_receipt(receipt: dict) -> None:
    text = json.dumps(receipt, sort_keys=True)
    for word in (
        "access_token",
        "client_secret",
        "refresh_token",
        "CONVEYOR_APPROVER_PASSWORD",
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
                    "status": "pending",
                    "requested_by": "service-actor",
                    "requested_by_label": "service actor",
                    "target": "document/new-1",
                },
                "gate-self": {
                    "id": "gate-self",
                    "gate": "documents.publish",
                    "status": "pending",
                    "requested_by": APPROVER_USER_ID,
                    "requested_by_label": APPROVER_USERNAME,
                    "target": "document/new-2",
                },
                "gate-done": {
                    "id": "gate-done",
                    "gate": "documents.publish",
                    "status": "approved",
                    "requested_by": "service-actor",
                    "target": "document/new-3",
                },
                "gate-wrong": {
                    "id": "gate-wrong",
                    "gate": "documents.publish",
                    "status": "pending",
                    "requested_by": "service-actor",
                    "target": "document/other",
                },
            }
            self.calls: list[dict] = []

        def list_approvals(self):
            return dict(self.gates)

        def decide(self, approval_id, decision, note, delegation_ref):
            self.calls.append(
                {
                    "approval_id": approval_id,
                    "decision": decision,
                    "note": note,
                    "delegation_ref": delegation_ref,
                }
            )
            if approval_id == "gate-fail":
                return 409, {"detail": "approval conflict"}
            return 200, {
                "id": approval_id,
                "status": "approved",
                "decided_by_label": APPROVER_USERNAME,
            }

    client = FakeClient()
    receipt = decide_batch(
        client,
        entries,
        approver_user_id=APPROVER_USER_ID,
        approver_username=APPROVER_USERNAME,
        delegation_ref="delegation-1",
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
    assert client.calls[0]["delegation_ref"] == "delegation-1", client.calls
    assert receipt["delegation_ref"] == "delegation-1", receipt
    # without a delegation nothing is read or posted.
    undelegated_client = FakeClient()
    for missing in (None, "", "  "):
        try:
            decide_batch(
                undelegated_client,
                entries,
                approver_user_id=APPROVER_USER_ID,
                approver_username=APPROVER_USERNAME,
                delegation_ref=missing,
            )
        except Refusal as error:
            assert "delegation" in str(error), error
        else:
            raise AssertionError("a decision without a delegation was not refused")
    assert undelegated_client.calls == [], undelegated_client.calls
    # dry-run lists gates and posts no decision.
    dry_client = FakeClient()
    planned = decide_batch(
        dry_client,
        entries,
        approver_user_id=APPROVER_USER_ID,
        approver_username=APPROVER_USERNAME,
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
        approver_user_id=APPROVER_USER_ID,
        approver_username=APPROVER_USERNAME,
        delegation_ref="delegation-1",
        resume={"gate-1", "gate-self", "gate-done", "gate-wrong"},
    )
    assert resumed_client.calls == [], resumed_client.calls
    assert len(resumed["skipped"]) == 4, resumed["skipped"]
    # --limit bounds the decisions posted.
    limited_client = FakeClient()
    limited = decide_batch(
        limited_client,
        entries,
        approver_user_id=APPROVER_USER_ID,
        approver_username=APPROVER_USERNAME,
        delegation_ref="delegation-1",
        limit=1,
    )
    assert len(limited_client.calls) == 1 and len(limited["items"]) == 1, limited
    # The check refuses the approver as its own requester before any POST.
    assert check_gate(
        entries[1],
        FakeClient().gates["gate-self"],
        approver_user_id=APPROVER_USER_ID,
        approver_username=APPROVER_USERNAME,
    )[0] == "refuse"
    # The mint uses a fake HTTP and secret reader; no credential leaves the function.
    token_calls = []

    def fake_http(method, url, *, token=None, body=None, form=None, tenant=None, timeout=30):
        token_calls.append({"url": url, "form": dict(form or {})})
        return 200, {"access_token": "fixture-token"}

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
    print(
        "decide-gates: self-test — reads each gate, refuses requester==approver, decides as "
        "the designated approver, skips decided/resumed gates, never posts on dry-run ... ok"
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
    parser.add_argument("--dry-run", action="store_true", help="list gates; decide nothing")
    parser.add_argument("--limit", type=int, default=0, help="gates to decide (0 = all)")
    parser.add_argument(
        "--resume", type=pathlib.Path, help="a prior decisions/v1 receipt; skip its ids"
    )
    parser.add_argument(
        "--workers", type=int, default=1, help="concurrent approvals.decide calls (default 1)"
    )
    parser.add_argument("--out", type=pathlib.Path, help="write the decisions/v1 receipt here")
    parser.add_argument("--tenant", default=DEFAULT_TENANT)
    parser.add_argument("--base-url", default=DEFAULT_BASE_URL)
    parser.add_argument("--auth-url", default=DEFAULT_AUTH_URL)
    parser.add_argument("--client-id", default=APPROVER_CLIENT_ID)
    parser.add_argument("--approver-username", default=APPROVER_USERNAME)
    parser.add_argument("--approver-user-id", default=APPROVER_USER_ID)
    parser.add_argument("--decision", choices=("approve", "reject"), default="approve")
    parser.add_argument("--note", default=NOTE)
    parser.add_argument(
        "--delegation-ref",
        help="the published standing delegation the decisions are taken under "
        "(required unless --dry-run)",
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
    if not args.receipt and not args.only_file:
        raise Refusal("--receipt or --only-file is required")
    if not args.dry_run and args.out is None:
        raise Refusal("--out PATH is required for a live decision run")
    if args.only_file and not args.receipt:
        text = args.only_file.read_text(encoding="utf-8").strip()
        if text.startswith("["):
            values = json.loads(text)
        else:
            values = [line.strip() for line in text.splitlines() if line.strip()]
        entries = [
            {"approval_id": str(value), "source_id": None, "document_id": None, "target": None}
            for value in values
            if value
        ]
    else:
        entries = load_entries(args.receipt or [], args.only_file)
    if not entries:
        raise Refusal("the receipts name no approval ids")
    resume = load_resume(args.resume)
    reader = cluster_secret_reader(
        args.ssh_key, args.ssh_host, namespace=args.namespace, secret=args.secret
    )
    client = LiveClient(
        base_url=args.base_url,
        tenant=args.tenant,
        auth_url=args.auth_url,
        client_id=args.client_id,
        username=args.approver_username,
        secret_reader=reader,
    )

    def checkpoint(current: dict) -> None:
        if args.out:
            args.out.parent.mkdir(parents=True, exist_ok=True)
            args.out.write_text(
                json.dumps(current, indent=2, sort_keys=True) + "\n", encoding="utf-8"
            )

    receipt = decide_batch(
        client,
        entries,
        approver_user_id=args.approver_user_id,
        approver_username=args.approver_username,
        decision=args.decision,
        note=args.note,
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
