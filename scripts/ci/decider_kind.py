#!/usr/bin/env python3
"""decider_kind.py — who really took a stored approval decision (conveyor#4616).

`decided_by_kind` on a stored decision is a label. A check that needs a person reads the account
behind the decision as well: a decision is a person's only when it is stored as `human` AND the
account that took it is registered as `human`. A decision an agent's or a service's account took
counts only under a standing delegation, whatever its label says. The answer is therefore the
same before and after a stored label is corrected.

An account's kind comes from the record (`people` in the published `work.json`, or the same rows
committed beside a receipt), from the checked-in agent-operated registration
(`seed/agent_operated_accounts.json`: accounts used by AI agents or automated tests) and from any
account a migration registers as an agent's (`migrations/*_register_agent_account.sql`, read when
the migrations directory is present). The registrations are the authority: a registered
agent-operated account is `agent` whatever the record says, and with an empty registration list a
record's `human` row does not establish a person (the row may be stale), so it is treated as
`unknown`; agent and service rows stay themselves and an account neither source names is
`unknown`. An unknown account is never a person. A missing or malformed registration file fails
closed: `registered_agents` raises and callers refuse.

Library use:
    from decider_kind import account_kinds, decided_by_person, decided_under_delegation

    kinds = account_kinds(root, work["people"])
    decided_by_person(decision, kinds)          # a person decided
    decided_under_delegation(decision)          # a rule decided, under a named delegation
"""

from __future__ import annotations

import json
import pathlib
import re
from collections.abc import Iterable, Mapping

ROOT = pathlib.Path(__file__).resolve().parents[2]
AGENT_OPERATED_FILE = pathlib.Path("seed") / "agent_operated_accounts.json"
AGENT_OPERATED_SCHEMA = "agent-operated-accounts/v1"
REGISTRATIONS = "*_register_agent_account.sql"
REGISTRATION_SUFFIX = "_register_agent_account.sql"
UUID = re.compile(r"[0-9a-f]{8}(?:-[0-9a-f]{4}){3}-[0-9a-f]{12}", re.IGNORECASE)


def registered_agents(root: pathlib.Path = ROOT) -> set[str]:
    """The accounts registered as operated by AI agents or automated tests.

    The registration file (`seed/agent_operated_accounts.json`) is required and is the primary
    source: a missing, unreadable or malformed file, or one naming no account, raises. Any
    `migrations/*_register_agent_account.sql` files present are added (an unreadable file or one
    naming no account raises). Callers must refuse on an error, never continue as if the list
    were empty.
    """
    path = root / AGENT_OPERATED_FILE
    try:
        text = path.read_text(encoding="utf-8")
    except OSError as exc:
        raise ValueError(f"agent-operated accounts registration is missing or unreadable: {path}: {exc}") from exc
    try:
        document = json.loads(text)
    except ValueError as exc:
        raise ValueError(f"agent-operated accounts registration is malformed: {path}: {exc}") from exc
    if not isinstance(document, Mapping) or document.get("schema") != AGENT_OPERATED_SCHEMA:
        raise ValueError(f"agent-operated accounts registration has no {AGENT_OPERATED_SCHEMA!r} schema: {path}")
    rows = document.get("accounts")
    if not isinstance(rows, list) or not rows:
        raise ValueError(f"agent-operated accounts registration names no account: {path}")
    accounts: set[str] = set()
    for row in rows:
        if not isinstance(row, Mapping):
            raise ValueError(f"agent-operated accounts registration row is not an object: {row!r}")
        account = str(row.get("id") or "").strip().lower()
        if not UUID.fullmatch(account):
            raise ValueError(f"agent-operated accounts registration id {row.get('id')!r} is not a uuid")
        if not str(row.get("display_name") or "").strip():
            raise ValueError(f"agent-operated accounts registration account {account} has no display_name")
        if not str(row.get("why") or "").strip():
            raise ValueError(f"agent-operated accounts registration account {account} has no why")
        if account in accounts:
            raise ValueError(f"agent-operated accounts registration lists account {account} twice")
        accounts.add(account)
    migrations = root / "migrations"
    if migrations.exists():
        if not migrations.is_dir():
            raise ValueError(f"migrations path is not a directory under {root}")
        try:
            candidates = list(migrations.iterdir())
        except OSError as exc:
            raise ValueError(f"migrations directory is unreadable under {root}: {exc}") from exc
        files = sorted(
            candidate for candidate in candidates if candidate.name.endswith(REGISTRATION_SUFFIX)
        )
        migration_accounts: set[str] = set()
        for candidate in files:
            try:
                sql_text = candidate.read_text(encoding="utf-8")
            except OSError as exc:
                raise ValueError(f"cannot read migrations/{candidate.name}: {exc}") from exc
            sql = re.sub(r"--[^\n]*", "", sql_text)
            migration_accounts.update(match.lower() for match in UUID.findall(sql))
        if files and not migration_accounts:
            raise ValueError(f"migrations/{REGISTRATIONS} names no account")
        accounts.update(migration_accounts)
    return accounts


def account_kinds(
    root: pathlib.Path = ROOT, people: Iterable[Mapping] | None = None
) -> dict[str, str]:
    """Account id -> `human`, `agent`, `service` or `unknown`, from the record and registrations.

    With an empty registration list a record's `human` row does not establish a person: it is
    `unknown` (agent and service rows stay themselves, absent rows stay unknown).
    """
    registrations = registered_agents(root)
    kinds: dict[str, str] = {}
    for person in people or []:
        if isinstance(person, Mapping) and person.get("id") and person.get("kind"):
            kind = str(person["kind"]).lower()
            if kind == "human" and not registrations:
                kind = "unknown"
            kinds[str(person["id"]).lower()] = kind
    kinds.update(dict.fromkeys(registrations, "agent"))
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
