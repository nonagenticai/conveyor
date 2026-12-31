#!/usr/bin/env python3
"""decider_kind.py — who really took a stored approval decision (conveyor#4616).

`decided_by_kind` on a stored decision is a label. A check that needs a person reads the account
behind the decision as well: a decision is a person's only when it is stored as `human` AND the
account that took it is registered as `human`. A decision an agent's or a service's account took
counts only under a standing delegation, whatever its label says. The answer is therefore the
same before and after a stored label is corrected.

An account's kind comes from the record (`people` in the published `work.json`, or the same rows
committed beside a receipt) and from the accounts the migrations register as an agent's
(`migrations/*_register_agent_account.sql`). The registration wins: a snapshot published before
the migration ran still says `human`. An account neither source names has no known kind and is
never a person.

Library use:
    from decider_kind import account_kinds, decided_by_person, decided_under_delegation

    kinds = account_kinds(root, work["people"])
    decided_by_person(decision, kinds)          # a person decided
    decided_under_delegation(decision)          # a rule decided, under a named delegation
"""

from __future__ import annotations

import pathlib
import re
from collections.abc import Iterable, Mapping

ROOT = pathlib.Path(__file__).resolve().parents[2]
REGISTRATIONS = "*_register_agent_account.sql"
UUID = re.compile(r"[0-9a-f]{8}(?:-[0-9a-f]{4}){3}-[0-9a-f]{12}", re.IGNORECASE)


def registered_agents(root: pathlib.Path = ROOT) -> set[str]:
    """The accounts a migration registers as an agent's; empty when no such migration is in the tree.

    The agent-account conversion migration belongs to its own unit; until it lands the tree
    carries no registration file and the record's `people` kinds are the only source.
    """
    files = sorted((root / "migrations").glob(REGISTRATIONS))
    accounts: set[str] = set()
    for path in files:
        sql = re.sub(r"--[^\n]*", "", path.read_text(encoding="utf-8"))
        accounts.update(match.lower() for match in UUID.findall(sql))
    if files and not accounts:
        raise ValueError(f"migrations/{REGISTRATIONS} names no account")
    return accounts


def account_kinds(
    root: pathlib.Path = ROOT, people: Iterable[Mapping] | None = None
) -> dict[str, str]:
    """Account id -> `human`, `agent` or `service`, from the record and the registrations."""
    kinds: dict[str, str] = {}
    for person in people or []:
        if isinstance(person, Mapping) and person.get("id") and person.get("kind"):
            kinds[str(person["id"]).lower()] = str(person["kind"]).lower()
    kinds.update(dict.fromkeys(registered_agents(root), "agent"))
    return kinds


def approver_of(decision: Mapping) -> str:
    """The account id a decision row names, whichever read-back it comes from."""
    for key in ("approver_id", "approver_user_id", "decided_by_id", "decided_by"):
        value = str(decision.get(key) or "").strip().lower()
        if UUID.fullmatch(value):
            return value
    return ""


def label_of(decision: Mapping) -> str:
    return str(decision.get("decided_by_kind") or decision.get("decided_actor_kind") or "").lower()


def delegation_of(decision: Mapping) -> str:
    """The delegation a decision names, or an empty string."""
    via = decision.get("via")
    value = via.get("delegation_ref") if isinstance(via, Mapping) else None
    value = str(value or decision.get("delegation_ref") or "").strip()
    return value if UUID.fullmatch(value) else ""


def decided_by_person(decision: object, kinds: Mapping[str, str]) -> bool:
    """A person decided: stored as `human`, and the account is a person's."""
    return (
        isinstance(decision, Mapping)
        and label_of(decision) == "human"
        and kinds.get(approver_of(decision)) == "human"
    )


def decided_under_delegation(decision: object, published: Iterable[str] | None = None) -> bool:
    """A decision taken under a named delegation; with `published`, one the record publishes."""
    if not isinstance(decision, Mapping):
        return False
    delegation = delegation_of(decision)
    if not delegation or not approver_of(decision):
        return False
    return published is None or delegation in {str(item) for item in published}


def decider_problem(
    decision: object,
    kinds: Mapping[str, str],
    *,
    person_only: bool,
    published: Iterable[str] | None = None,
) -> str | None:
    """Why a decision does not count, or None. `person_only` is a project or tranche closure."""
    if not isinstance(decision, Mapping):
        return "the decision is not recorded"
    if decided_by_person(decision, kinds):
        return None
    if not person_only and decided_under_delegation(decision, published):
        return None
    kind = kinds.get(approver_of(decision), "unknown")
    label = label_of(decision) or "nothing"
    needed = "a person" if person_only else "a person, or an agent under a standing delegation"
    return f"the decision is stored as {label} and its account is {kind}; this needs {needed}"
