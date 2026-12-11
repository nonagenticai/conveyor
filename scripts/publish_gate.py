"""The governed publish sequence shared by conveyor's publishing scripts (conveyor#2083 P1).

Creation is never publication. `documents.compose` writes a draft, always — a compose that
carries `publishable: true` is refused (409 `publish_requires_gate`) — and
`documents.update {publishable: true}` on a draft is the same publication transition. The one
path into the public window is:

    compose/update the draft
        -> documents.publish {id, publish: true}
        -> (409: no approving decision) find or open the `documents.publish` gate for
           `document/<id>` with approvals.request, print its id and the next step, stop
        -> a person decides; a later run's publish finds the approved gate by its target and
           writes the approval id into `meta.gate`

The handler's own lookup is the check, so the first publish attempt needs no prior read. The
gate must be opened AFTER the row's last content change: the handler accepts only a decision
created at or after the document's `updated_at`, so an approval older than the compose/update
is stale. These helpers NEVER call `approvals.decide`: a person decides.

Each script adapts its transport to [`Refused`] and supplies two re-entrant calls:
`list_approvals(payload) -> page` and `request_approval(payload) -> approval row`.
"""

from __future__ import annotations

import re
from datetime import datetime
from typing import Any, Callable

# The gate `documents.publish` reads before it flips the public bit. Its target is the literal
# `document/<id>`; the publish input itself carries no approval id.
GATE = "documents.publish"
# `approvals.list` filters by status and parent only — not by gate or target — so the pending
# set is scanned newest-first, bounded. More pages than this is a queue the operator must see,
# not something a script should page through unaided.
GATE_SCAN_PAGES = 4
GATE_SCAN_LIMIT = 200
# The engine's 409 detail for a publish with no approving decision; the refusal text is the
# Problem's detail, so this sentence identifies the gate refusal (the typed code does too when
# the transport prints it).
APPROVAL_MISSING = "has no completed approving decision"
GATE_MARKERS = ("publish_requires_gate", "approval_required", APPROVAL_MISSING)


class Refused(Exception):
    """One engine (or transport) refusal, with the status and detail the engine named."""

    def __init__(self, status: int, detail: str) -> None:
        super().__init__(f"{status}: {detail}")
        self.status = status
        self.detail = detail


def engine_refusal(text: str) -> tuple[int, str] | None:
    """The engine's own `(status, detail)` from a transport's refusal text, or None.

    The operator CLI renders a refusal as `<action> refused (<status>): <detail>` (the shape
    `programme-record.py` surfaces and the scripts print); the HTTP client renders
    `<action>: HTTP <status>: <problem body>`. Neither is a guess: an unparsed error stays an
    unparsed error and the caller re-raises it.
    """
    match = re.search(r"refused \((\d{3})\):\s*(.*)", text or "")
    if match is None:
        match = re.search(r"HTTP (\d{3}):\s*(.*)", text or "")
    if match is None:
        return None
    return int(match.group(1)), match.group(2).strip()


def is_gate_refusal(status: int, detail: str) -> bool:
    """Whether a refusal is the publish gate's 409, not some other conflict.

    The typed 409 is `publish_requires_gate`; `documents.publish` itself refuses with
    `approval_required` and the sentence "has no completed approving decision" (the CLI
    prints the detail, not always the type). A 409 that names no gate or decision is a
    different conflict (a stale version, a status change) and must fail the run.
    """
    if status != 409:
        return False
    text = (detail or "").lower()
    if any(marker.lower() in text for marker in GATE_MARKERS):
        return True
    # A detail-only transport: name both the gate and the decision it is missing.
    return "gate" in text and ("approv" in text or "decision" in text)


def target_for(document_id: str) -> str:
    """The literal target the publish handler looks up (`approved_for_target_tx`)."""
    return f"document/{document_id}"


def _timestamp(value: Any) -> datetime | None:
    if not value:
        return None
    try:
        return datetime.fromisoformat(str(value).replace("Z", "+00:00"))
    except ValueError:
        return None


def _not_stale(gate: dict, not_before: str | None) -> bool:
    """Whether `gate` was opened at or after `not_before` (the row's last content change).

    The publish handler accepts only a decision created at or after the document's
    `updated_at`; reusing a pending gate older than that would ask the approver to decide a
    question the handler will refuse. An unparseable timestamp is never treated as stale —
    a gate is hidden only on evidence.
    """
    if not not_before:
        return True
    created = _timestamp(gate.get("created_at"))
    bound = _timestamp(not_before)
    if created is None or bound is None:
        return True
    return created >= bound


def pending_publish_gate(
    document_id: str,
    *,
    list_approvals: Callable[[dict], dict],
    pages: int = GATE_SCAN_PAGES,
    limit: int = GATE_SCAN_LIMIT,
    not_before: str | None = None,
) -> dict | None:
    """The already-open `documents.publish` gate for this document, if there is one.

    `approvals.list` cannot filter by gate or target, so the pending set is scanned
    newest-first (a prior run's gate is the newest) within a bounded number of pages. A gate
    opened before the row's last content change (`not_before`) authorises nothing and is
    skipped.
    """
    target = target_for(document_id)
    cursor = None
    for _ in range(pages):
        payload: dict[str, Any] = {"status": "pending", "limit": limit}
        if cursor is not None:
            payload["cursor"] = cursor
        page = list_approvals(payload) or {}
        gate = next(
            (
                row
                for row in page.get("items") or []
                if row.get("gate") == GATE
                and row.get("target") == target
                and _not_stale(row, not_before)
            ),
            None,
        )
        if gate is not None:
            return gate
        cursor = page.get("next_cursor")
        if cursor is None:
            return None
    return None


def approval_request_payload(
    document_id: str, *, description: str, proposed_input: dict | None = None
) -> dict:
    """The `approvals.request` input that opens `document/<id>`'s publish gate.

    `proposed_input` is what the approver's screen shows; the handler finds the gate by the
    literal `target`, so no `action`/`input` pair is sent (a request naming
    `documents.publish` as an actionable gate is refused).
    """
    return {
        "gate": GATE,
        "kind": "gate",
        "target": target_for(document_id),
        "proposed_input": (
            {"id": document_id, "publish": True}
            if proposed_input is None
            else proposed_input
        ),
        "description": description,
    }


def request_publish_gate(
    document_id: str,
    *,
    list_approvals: Callable[[dict], dict],
    request_approval: Callable[[dict], dict],
    description: str,
    proposed_input: dict | None = None,
    not_before: str | None = None,
) -> str:
    """Open (or reuse) the gate that authorises publishing `document_id`; return its id.

    A concurrent run may have opened a usable target's gate first: the pending set is
    re-scanned on a 409 before the refusal is re-raised. The script never decides its own
    request.
    """
    existing = pending_publish_gate(
        document_id, list_approvals=list_approvals, not_before=not_before
    )
    if existing is not None:
        return str(existing["id"])
    payload = approval_request_payload(
        document_id, description=description, proposed_input=proposed_input
    )
    try:
        gate = request_approval(payload)
    except Refused as refused:
        if refused.status == 409:
            existing = pending_publish_gate(
                document_id, list_approvals=list_approvals, not_before=not_before
            )
            if existing is not None:
                return str(existing["id"])
        raise
    if not isinstance(gate, dict) or not gate.get("id"):
        raise RuntimeError(f"approvals.request returned no approval id: {gate!r}")
    return str(gate["id"])


def awaiting_message(key: str, category: str, approval_id: str) -> str:
    """The one operator line: what is open, who decides, and what to do next."""
    return (
        f"AWAIT {key} {category}: approval {approval_id} is open; the approver decides "
        f"{approval_id}; re-run after"
    )


def governed_publish(
    document_id: str,
    *,
    publish: Callable[[], Any],
    list_approvals: Callable[[dict], dict],
    request_approval: Callable[[dict], dict],
    key: str,
    category: str,
    description: str,
    proposed_input: dict | None = None,
    not_before: str | None = None,
    on_await: Callable[[str, str], None] | None = None,
) -> tuple[str, dict]:
    """Attempt `documents.publish`, or open its gate and stop for the approver.

    `publish()` raises [`Refused`] carrying the engine's status and detail. The attempt IS the
    approved-gate check: it succeeds only with a completed approving decision, and a 409 naming
    the missing decision means none exists. The gate is then requested and `"awaiting"` is
    returned with the approval id — the batch continues, and a later run publishes the row.
    Every other refusal is re-raised unchanged.
    """
    try:
        row = publish()
    except Refused as refused:
        if not is_gate_refusal(refused.status, refused.detail):
            raise
        approval_id = request_publish_gate(
            document_id,
            list_approvals=list_approvals,
            request_approval=request_approval,
            description=description,
            proposed_input=proposed_input,
            not_before=not_before,
        )
        message = awaiting_message(key, category, approval_id)
        if on_await is None:
            print(message)
        else:
            on_await(approval_id, message)
        return "awaiting", {"approval_id": approval_id}
    return "published", row if isinstance(row, dict) else {}
