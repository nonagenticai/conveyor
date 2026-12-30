"""Approvals a script records under the owner's published delegation.

The operator CLI runs every act as a service, whoever `--actor-id` names, so an approval made
here is never a person's. It must name the published decision document it acts under, and the
stored decision must then read `rule` with that reference. A person approves in the product.
"""

from __future__ import annotations

import uuid
from typing import Any, Callable

# `approvals.list` has no id filter and answers newest first; the scan is bounded.
SCAN_PAGES = 4
SCAN_LIMIT = 200


def require_delegation(reference: str | None) -> str:
    """The delegation's document id, or a `ValueError` that says what to pass."""
    if not reference:
        raise ValueError(
            "name --delegation-ref, the published decision document this run approves under: a "
            "script's approval is not a person's"
        )
    try:
        return str(uuid.UUID(reference))
    except ValueError as error:
        raise ValueError(f"--delegation-ref must be a document id: {error}") from error


def rule_decision_problem(
    list_approvals: Callable[[dict], dict], approval_id: Any, approver: str, reference: str
) -> str | None:
    """Why the approval is not stored as `approver`'s rule decision under `reference`."""
    payload: dict[str, Any] = {"limit": SCAN_LIMIT}
    for _ in range(SCAN_PAGES):
        page = list_approvals(payload) or {}
        for row in page.get("items") or []:
            if str(row.get("id")) != str(approval_id):
                continue
            decisions = row.get("decisions") or []
            if any(
                decision.get("decision") == "approve"
                and decision.get("decided_by_kind") == "rule"
                and str(decision.get("approver_id")) == approver
                and (decision.get("via") or {}).get("delegation_ref") == reference
                for decision in decisions
            ):
                return None
            stored = ", ".join(
                f"{d.get('decision')} by {d.get('approver_id')} as {d.get('decided_by_kind')!r}"
                for d in decisions
            )
            return (
                f"approval {approval_id} is not stored as a rule decision by {approver} under "
                f"{reference}; it holds: {stored or 'no decision'}"
            )
        if not page.get("next_cursor"):
            break
        payload = {"limit": SCAN_LIMIT, "cursor": page["next_cursor"]}
    return f"approval {approval_id} was not found, so its decision could not be checked"
