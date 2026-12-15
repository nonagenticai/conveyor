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
import concurrent.futures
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
import threading
import time

ROOT = pathlib.Path(__file__).resolve().parents[1]
LEDGER = ROOT / "docs" / "evidence" / "claims.json"
RECORDER = ROOT / "scripts" / "programme-record.py"
DEFAULT_TENANT = "nonagentic"
DEFAULT_LIMIT = 25
GATE = "documents.publish"
SCHEMA = "reauthor-receipt/v2"
LEGACY_SCHEMA = "reauthor-receipt/v1"
REAUTHOR_SCHEMAS = (SCHEMA, LEGACY_SCHEMA)
WORKLIST_SCHEMA = "reauthor-worklist/v1"
STANDARD_PATH = ROOT / "seed" / "output-standard.json"
OWNERS_PATH = ROOT / "scripts" / "reauthor-owners.json"
# The self-test's label for the batch's principal. A live run's requester is the pod CLI's
# service actor, recorded server-side on the approval and read back in `requested_by`.
SERVICE = "service-actor"
# The roles and identities that may never own a re-authored output (#2414).
NEVER_ROLES = frozenset({"kata_executor", "viewer"})
APPROVER_NAME = "conveyor-approver"
# Content-based fixture markers: a body or title that declares itself an e2e fixture or the
# e2e preview output is skipped, never re-badged. A test *author* alone is not a fixture —
# test-authored substantive outputs are re-authored under a real owner.
FIXTURE_MARKERS = (
    "the output body the preview renders",
    "e2e outputs",
    "e2e fixture",
    "conveyor-e2e fixture",
)
LEGACY_TEST_PROJECT_KEYS = frozenset(
    {
        "AAA-UI-PROOF-285-2026-11-19T07-3-2",
        "AAA-UI-PROOF-285-2026-11-19T07-4",
    }
)
BENCHMARK_KEY = re.compile(r"^benchmark-[0-9a-fA-F-]{36}$")


class Refusal(Exception):
    """The run refused: a row that cannot be re-authored, or a transport it must surface."""


class TransportError(Exception):
    """The engine (or the transport) refused one call; the message is the server's own."""

    def __init__(self, status: int, code: str, detail: str):
        super().__init__(f"{status} {code}: {detail}")
        self.status = status
        self.code = code
        self.detail = detail


def _load_module(name: str, path: pathlib.Path):
    """Import a hyphen-named script by path without leaving a __pycache__ behind."""
    spec = importlib.util.spec_from_file_location(name, path)
    if spec is None or spec.loader is None:
        raise Refusal(f"cannot import {path}")
    module = importlib.util.module_from_spec(spec)
    previous = sys.dont_write_bytecode
    sys.dont_write_bytecode = True
    try:
        spec.loader.exec_module(module)
    finally:
        sys.dont_write_bytecode = previous
    return module


def _verify_claims():
    """`scripts/verify-claims.py`, loaded by path: the one register of governance categories.
    The file name carries a hyphen, so it is imported by spec."""
    return _load_module("verify_claims", ROOT / "scripts" / "verify-claims.py")


_RULES_CACHE: dict | None = None


def rules() -> dict:
    """The output standard and the two checkers whose rules the classifier reuses (#2414).

    `check-output-standard.py` supplies the publisher's heading rule (`headings`/`heading_key`);
    `rework-content-check.py` supplies `check_authored`, `SUBSTANCE_MIN` and `BOILERPLATE`;
    `verify-claims.py` supplies `SKELETON`. One vocabulary, not a second copy.
    """
    global _RULES_CACHE
    if _RULES_CACHE is not None:
        return _RULES_CACHE
    try:
        standard = json.loads(STANDARD_PATH.read_text(encoding="utf-8"))
    except OSError as error:
        raise Refusal(f"{STANDARD_PATH}: {error}") from error
    except json.JSONDecodeError as error:
        raise Refusal(f"{STANDARD_PATH}: not JSON ({error})") from error
    templates = standard.get("templates")
    if not isinstance(templates, dict):
        raise Refusal(f"{STANDARD_PATH}: templates is not an object")
    checker = _load_module(
        "check_output_standard", ROOT / "scripts" / "check-output-standard.py"
    )
    rework = _load_module(
        "rework_content_check", ROOT / "scripts" / "rework-content-check.py"
    )
    verify_claims = _verify_claims()
    _RULES_CACHE = {
        "standard": standard,
        "templates": templates,
        "categories": tuple(standard.get("categories") or []),
        "SKELETON": str(getattr(verify_claims, "SKELETON", "")),
        "TEST_IDENTITY_AUTHORS": set(
            getattr(verify_claims, "TEST_IDENTITY_AUTHORS", {"conveyor-e2e", "FR Test"})
        ),
        "headings": checker.headings,
        "heading_key": checker.heading_key,
        "check_authored": rework.check_authored,
        "SUBSTANCE_MIN": rework.SUBSTANCE_MIN,
        "BOILERPLATE": rework.BOILERPLATE,
    }
    return _RULES_CACHE


def load_owner_seed(path: pathlib.Path | None = None) -> dict:
    """`scripts/reauthor-owners.json`: the programme owner, per-category overrides and default.

    An absent file is the recorded default (the programme owner the tenant exposes), never a
    fabricated member: resolution still validates against `members.list`.
    """
    target = path or OWNERS_PATH
    if not target.exists():
        return {
            "schema": "reauthor-owners/v1",
            "programme_owner_id": None,
            "default_owner_id": None,
            "categories": {},
            "never_owners": [],
        }
    try:
        seed = json.loads(target.read_text(encoding="utf-8"))
    except json.JSONDecodeError as error:
        raise Refusal(f"{target}: not JSON ({error})") from error
    if not isinstance(seed, dict):
        raise Refusal(f"{target}: the owner seed is an object")
    return seed


def sha256_text(text: str) -> str:
    return hashlib.sha256(text.encode("utf-8")).hexdigest()


def load_ledger(path: pathlib.Path) -> dict:
    try:
        return json.loads(path.read_text(encoding="utf-8"))
    except OSError as error:
        raise Refusal(f"{path}: {error}") from error
    except json.JSONDecodeError as error:
        raise Refusal(f"{path}: not JSON ({error})") from error


def population(
    ledger: dict, categories=None, all_verdicts: bool = False
) -> list[dict]:
    """Every output row across all categories (never `output-category`), in stable order.

    By default only the non-PROVEN rows are the re-authoring population; `all_verdicts` is
    the read-only view of the whole published output record. `categories` restricts the view
    for the legacy callers and the self-test.
    """
    rows = [
        row
        for row in ledger.get("rows", [])
        if isinstance(row, dict)
        and row.get("kind") == "output"
        and row.get("subject")
        and (categories is None or row.get("category") in categories)
        and (all_verdicts or row.get("verdict") != "PROVEN")
    ]
    return sorted(rows, key=lambda row: str(row.get("id")))


# --------------------------------------------------------------------------- classification


def project_is_test(project: dict | None) -> bool:
    """The generator's own test-project predicate: `meta.test_row` or a known e2e key."""
    if not isinstance(project, dict):
        return False
    meta = project.get("meta")
    if isinstance(meta, dict) and meta.get("test_row") is True:
        return True
    key = str(project.get("key") or "")
    if key in LEGACY_TEST_PROJECT_KEYS:
        return True
    return bool(BENCHMARK_KEY.match(key))


def fixture_marker(document: dict) -> str | None:
    """A content-based fixture marker in the document, or None for a real output."""
    fields = [
        str(document.get("title") or ""),
        str(document.get("body") or ""),
        str(document.get("unit") or ""),
    ]
    meta = document.get("meta")
    if isinstance(meta, dict):
        fields.append(json.dumps(meta, sort_keys=True))
    haystack = "\n".join(fields).lower()
    for marker in FIXTURE_MARKERS:
        if marker.lower() in haystack:
            return marker
    return None


def _member_index(members) -> dict[str, dict]:
    index: dict[str, dict] = {}
    items = members.get("items") if isinstance(members, dict) else members
    if not isinstance(items, list):
        return index
    for item in items:
        if not isinstance(item, dict):
            continue
        user_id = item.get("user_id") or item.get("id")
        if user_id:
            index[str(user_id)] = item
    return index


def _member_by_name(members, name: str) -> dict | None:
    items = members.get("items") if isinstance(members, dict) else members
    if not isinstance(items, list):
        return None
    for item in items:
        if isinstance(item, dict) and item.get("display_name") == name:
            return item
    return None


def valid_owner(member: dict | None, seed: dict, rules_dict: dict) -> tuple[bool, str]:
    """A member may own a re-authored output unless it is a test identity, the approver,
    a kata_executor/viewer, or named in the seed's never-owners list."""
    if not isinstance(member, dict):
        return False, "not a member"
    name = str(member.get("display_name") or member.get("name") or "")
    role = str(member.get("role") or "").lower()
    member_id = str(member.get("user_id") or member.get("id") or "")
    never = {str(value) for value in (seed.get("never_owners") or [])}
    if name in rules_dict["TEST_IDENTITY_AUTHORS"]:
        return False, f"test identity {name!r}"
    if name == APPROVER_NAME:
        return False, "the designated approver"
    if role in NEVER_ROLES:
        return False, f"role {role!r}"
    if member_id in never or name in never:
        return False, "named in scripts/reauthor-owners.json never_owners"
    return True, "valid"


def _seed_candidate(seed: dict, category: str) -> tuple[str | None, str]:
    categories = seed.get("categories")
    if isinstance(categories, dict):
        entry = categories.get(category)
        if isinstance(entry, str):
            return entry, "seed_category"
        if isinstance(entry, dict):
            value = entry.get("member_id") or entry.get("name")
            if value:
                return str(value), "seed_category"
    return None, ""


def resolve_owner(
    document: dict,
    project: dict | None,
    members,
    seed: dict,
    rules_dict: dict,
    programme_owner_id: str | None = None,
) -> dict:
    """project owner → programme owner → seed map → recorded default, validated."""
    index = _member_index(members)
    category = str(document.get("category") or "")
    candidates: list[tuple[str | None, str]] = []
    if isinstance(project, dict) and project.get("owner_user_id"):
        candidates.append((str(project["owner_user_id"]), "project_owner"))
    if programme_owner_id:
        candidates.append((str(programme_owner_id), "programme_owner"))
    if seed.get("programme_owner_id"):
        candidates.append((str(seed["programme_owner_id"]), "seed_programme_owner"))
    seed_cat, source = _seed_candidate(seed, category)
    if seed_cat:
        candidates.append((seed_cat, source))
    if seed.get("default_owner_id"):
        candidates.append((str(seed["default_owner_id"]), "recorded_default"))
    notes: list[str] = []
    for candidate, source in candidates:
        member = index.get(candidate) or _member_by_name(members, candidate)
        ok, why = valid_owner(member, seed, rules_dict)
        if ok:
            return {
                "owner_member_id": str(member.get("user_id") or member.get("id")),
                "owner_name": str(member.get("display_name") or member.get("name") or ""),
                "owner_source": source,
                "owner_notes": notes,
            }
        notes.append(f"{source}={candidate}: {why}")
    return {
        "owner_member_id": None,
        "owner_name": None,
        "owner_source": "unresolved",
        "owner_notes": notes,
    }


def classify_row(
    row: dict,
    document: dict | None,
    rules_dict: dict | None = None,
    project: dict | None = None,
    members=None,
    seed: dict | None = None,
    programme_owner_id: str | None = None,
) -> dict:
    """Classify one output row BEFORE any write into readyauthor / needs-authoring / skip /
    blocked (pure: dicts in, dict out).

    `readyauthor`: required headings present, no skeleton, each required section authored
    (≥ SUBSTANCE_MIN) and no template boilerplate. `needs-authoring`: skeleton, missing
    heading, thin or stub → worklist item. `skip`: a content fixture or the test project —
    stays FALSE, replaced only by a governed successor, never re-badged. `blocked`: no live
    document, unknown category, project-scoped with no project, or no valid owner.
    """
    rules_dict = rules_dict or rules()
    seed = seed if seed is not None else load_owner_seed()
    source_id = str(row.get("subject") or "")
    category = str(
        (document or {}).get("category") or row.get("category") or "uncategorised"
    )
    base = {
        "claim_id": row.get("id"),
        "source_id": source_id,
        "title": (document or {}).get("title") or row.get("title") or "",
        "category": category,
        "project_id": (document or {}).get("project_id"),
        "unit": (document or {}).get("unit"),
        "live_author": (document or {}).get("created_by_name"),
        "required_headings": [],
        "missing_headings": [],
        "body_sha256": None,
        "authoring_artefact": None,
    }
    if document is None:
        return {**base, "bucket": "blocked", "reason": "no live document"}
    if document.get("id") != source_id:
        return {
            **base,
            "bucket": "blocked",
            "reason": f"live document answered as {document.get('id')!r}",
        }
    if document.get("status") != "active":
        return {
            **base,
            "bucket": "blocked",
            "reason": f"document status is {document.get('status')!r}",
        }
    if not document.get("published_at"):
        return {**base, "bucket": "blocked", "reason": "document is not published"}
    body = document.get("body")
    has_text = isinstance(body, str) and bool(body.strip())
    template = rules_dict["templates"].get(category)
    if template is None:
        return {
            **base,
            "bucket": "blocked",
            "reason": f"unknown category {category!r}",
        }
    required = list(template.get("required") or [])
    base["required_headings"] = required
    project_scoped = (
        template.get("level") == "project"
        or template.get("subject_kind") == "project"
    )
    if project_scoped and not document.get("project_id"):
        return {
            **base,
            "bucket": "blocked",
            "reason": "project-scoped output has no project",
        }
    owner = resolve_owner(
        document, project, members or [], seed, rules_dict, programme_owner_id
    )
    base["owner_member_id"] = owner["owner_member_id"]
    base["owner_name"] = owner["owner_name"]
    base["owner_source"] = owner["owner_source"]
    if not owner["owner_member_id"]:
        return {
            **base,
            "bucket": "blocked",
            "reason": "no valid owner: " + "; ".join(owner["owner_notes"]),
        }
    marker = fixture_marker(document)
    if marker:
        return {
            **base,
            "bucket": "skip",
            "reason": f"content fixture marker: {marker!r}",
        }
    if project_is_test(project):
        return {
            **base,
            "bucket": "skip",
            "reason": "the output belongs to a test project",
        }
    if not has_text:
        content_type = str(document.get("content_type") or (document.get("meta") or {}).get("content_type") or "")
        if (
            body is None
            and content_type
            and not content_type.lower().startswith("text/")
            and document.get("content_hash")
            and document.get("size_bytes")
        ):
            base["body_sha256"] = str(document["content_hash"])
            return {
                **base,
                "bucket": "byteauthor",
                "reason": "byte-backed output",
            }
        return {**base, "bucket": "blocked", "reason": "not a text output (no body)"}
    base["body_sha256"] = sha256_text(body)
    present = rules_dict["headings"](body)
    missing = [
        heading
        for heading in required
        if rules_dict["heading_key"](heading) not in present
    ]
    base["missing_headings"] = missing
    if rules_dict["SKELETON"] and rules_dict["SKELETON"] in body:
        return {**base, "bucket": "needs-authoring", "reason": "skeleton"}
    if missing:
        return {
            **base,
            "bucket": "needs-authoring",
            "reason": "missing-heading",
        }
    problems: list[str] = []
    rules_dict["check_authored"](body, required, "output", problems)
    if problems:
        reason = (
            "thin"
            if any("not authored prose" in problem for problem in problems)
            else "boilerplate"
        )
        return {
            **base,
            "bucket": "needs-authoring",
            "reason": reason,
            "problems": problems,
        }
    return {**base, "bucket": "readyauthor", "reason": "ok"}


def conformity_problems(body: str, category: str, rules_dict: dict | None = None) -> list[str]:
    """Why `body` may not be gated for `category`; empty when it conforms."""
    rules_dict = rules_dict or rules()
    problems: list[str] = []
    if not isinstance(body, str) or not body.strip():
        return ["not a text output (no body)"]
    template = rules_dict["templates"].get(category)
    if template is None:
        return [f"unknown category {category!r}"]
    if rules_dict["SKELETON"] and rules_dict["SKELETON"] in body:
        problems.append("carries the template skeleton sentence")
    required = list(template.get("required") or [])
    present = rules_dict["headings"](body)
    missing = [
        heading
        for heading in required
        if rules_dict["heading_key"](heading) not in present
    ]
    if missing:
        problems.append("missing required sections: " + ", ".join(missing))
    else:
        rules_dict["check_authored"](body, required, "body", problems)
    return problems


# --------------------------------------------------------------------------- the plan


def plan_row(
    row: dict,
    document: dict,
    categories=None,
    recover: dict | None = None,
    expected_sha: str | None = None,
    rules_dict: dict | None = None,
) -> dict:
    """One ledger row + its live document -> the governed plan (pure: dicts in, dict out).

    The compose input carries the SAME body. A byte-backed, empty, unpublished or
    out-of-category row is refused rather than composed as a blank or altered version —
    unless `recover` maps the source to an authored body recovered from the repository
    (owner decision 2026-12-11: the hollow legacy rows are recovered, never invented).
    A named mapping entry also supplies the authored body for a row that still carries a
    pre-template body: the authored body preserves the original text verbatim under its
    category's required headings (#2156, the programme-site evidence body). The mapping's
    hash is enforced either way, and the provenance rides on `meta.reauthor_of.recovered`.

    A body that does not conform to its category (skeleton, missing required heading, thin
    section, template stub) is refused — never gated. A stale classification (the live body
    changed since the worklist was written) is refused before any write (#2414).
    """
    rules_dict = rules_dict or rules()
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
    if category not in rules_dict["templates"]:
        raise Refusal(f"{source_id}: unknown category {category!r}")
    if categories is not None and category not in categories:
        raise Refusal(f"{source_id}: category {category!r} is not a re-authorable category")
    template = rules_dict["templates"].get(category) or {}
    project_scoped = (
        template.get("level") == "project" or template.get("subject_kind") == "project"
    )
    if project_scoped and not document.get("project_id"):
        raise Refusal(f"{source_id}: project-scoped output has no project")
    body = document.get("body")
    if not isinstance(body, str) or not body.strip():
        raise Refusal(
            f"{source_id}: not a text output (no body); a blank version is not a re-author"
        )
    if expected_sha and sha256_text(body) != expected_sha:
        raise Refusal(
            f"{source_id}: stale classification: the live body changed "
            f"({sha256_text(body)[:12]} != {expected_sha[:12]})"
        )
    entry = (recover or {}).get(source_id)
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
        problems = conformity_problems(body, category, rules_dict)
        if problems:
            raise Refusal(
                f"{source_id}: the authored body does not conform: "
                + "; ".join(problems)
            )
        recovered = {
            "body_file": str(body_path),
            "sha256": digest_of_body,
            "source": str(entry.get("source") or ""),
            "rationale": str(entry.get("rationale") or ""),
        }
    else:
        problems = conformity_problems(body, category, rules_dict)
        if problems:
            raise Refusal(
                f"{source_id}: not ready to gate: " + "; ".join(problems)
            )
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
    """The recorder's own rule: a read ends in `list`/`get`, plus `documents.download`."""
    if action == "documents.download":
        return True
    return action.rsplit(".", 1)[-1].endswith(("list", "get"))


def readback(action: str, payload: dict):
    """The read-back `programme-record` proves each write with: (action, input, id field).

    `documents.compose` returns None: the recorder's own map reads it back through
    `documents.get` by the id in the write output. The other writes need their rule here —
    `request_publish` reads the same row back, and `approvals.request` matches the new gate in
    `approvals.list`, because a request is only proven by the row it made.
    """
    if action in ("documents.compose", "documents.create"):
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
        self._evidence_lock = threading.Lock()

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
        actor_id: str | None = None,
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
        chosen_actor = actor_id if actor_id is not None else self.actor_id
        if chosen_actor:
            args += ["--actor-id", chosen_actor]
        return args, self.environment()

    def invoke(
        self,
        action: str,
        payload: dict,
        *,
        actor: str | None = None,
        if_match: int | str | None = None,
        approval_id: str | None = None,
        actor_id: str | None = None,
    ):
        """Run one action through the recorder. `actor` is a label, never sent: the pod CLI
        itself is the service principal, and the composing member is named on the transport or
        per call (`--actor-id`, validated against `membership` server-side), not per call."""
        self._refuse_control(action)
        if approval_id is not None:
            raise Refusal("this batch opens gates; it never invokes an action against one")
        with payload_file(payload) as input_arg:
            args, env = self.plan(
                action, payload, if_match=if_match, input_arg=input_arg, actor_id=actor_id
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
        transient = (
            "mux_client_request_session",
            "Session open refused by peer",
            "Connection closed by",
            "Connection reset by",
            "kex_exchange_identification",
            "Connection refused",
            "Operation timed out",
            "pool timed out while waiting for an open connection",
        )
        for attempt in range(4):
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
            text = (completed.stderr or "") + (completed.stdout or "")
            if completed.returncode == 0 or not any(marker in text for marker in transient):
                return completed.returncode, completed.stdout, completed.stderr
            # The ssh session never started, so no action ran: a bounded retry is safe.
            if attempt < 3:
                time.sleep(0.4 * (attempt + 1))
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
            with self._evidence_lock:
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
    if receipt.get("schema") not in REAUTHOR_SCHEMAS:
        raise Refusal(
            f"{path}: not a reauthor receipt (schema {receipt.get('schema')!r})"
        )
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
    """Point each output row at its re-authored successor: subject AND claim id.

    The claim id is `output:<subject>` (the ledger's own enumeration rule, enforced by
    `missing_published_outputs`), so moving the subject to the new published version moves
    the id with it; `reauth` records the original source and receipt. A row whose target id
    already belongs to another row refuses (two rows for one document). An output with no
    successor keeps its subject and is returned, never silently half-done.
    """
    rows = ledger.get("rows", [])
    id_owner = {
        row.get("id"): row for row in rows if isinstance(row, dict) and row.get("id")
    }
    rewritten = 0
    uncovered: list[str] = []
    for row in rows:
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
        current = str(row.get("id") or "")
        if current.startswith("output:"):
            target = f"output:{entry['document_id']}"
            owner = id_owner.get(target)
            if owner is not None and owner is not row:
                raise Refusal(
                    f"{source}: successor {entry['document_id']} already owns row {target}"
                )
            if target != current:
                id_owner.pop(current, None)
                row["id"] = target
                id_owner[target] = row
        rewritten += 1
    return rewritten, uncovered


def _parallel_map(fn, items, workers: int = 1):
    items = list(items)
    if workers <= 1 or len(items) < 2:
        return [fn(item) for item in items]
    results = [None] * len(items)
    with concurrent.futures.ThreadPoolExecutor(max_workers=workers) as pool:
        futures = {pool.submit(fn, item): index for index, item in enumerate(items)}
        for future in concurrent.futures.as_completed(futures):
            results[futures[future]] = future.result()
    return results


def load_members(transport) -> list[dict]:
    """The tenant's members through `members.list`; the owner validator's source."""
    result = transport.invoke("members.list", {})
    items = result.get("items") if isinstance(result, dict) else result
    return [item for item in (items or []) if isinstance(item, dict)]


def load_programme_owner(transport) -> str | None:
    """The programme owner's member id from `programmes.list`, or None when unset."""
    try:
        result = transport.invoke("programmes.list", {})
    except TransportError:
        return None
    items = result.get("items") if isinstance(result, dict) else result
    for item in items or []:
        if isinstance(item, dict) and item.get("owner_user_id"):
            return str(item["owner_user_id"])
    return None


def load_projects(transport, project_ids, workers: int = 1) -> dict[str, dict | None]:
    """`projects.get` for each distinct project id; an unreadable project is None."""
    ids = sorted({str(pid) for pid in project_ids if pid})

    def one(project_id: str):
        try:
            result = transport.invoke("projects.get", {"id": project_id})
        except (TransportError, Refusal):
            return project_id, None
        if isinstance(result, dict):
            project = result.get("project")
            if project is None and result.get("id"):
                project = result
            if isinstance(project, dict):
                return project_id, project
        return project_id, None

    return dict(_parallel_map(one, ids, workers))


def fetch_documents(transport, source_ids, workers: int = 1):
    """`documents.get` for each source id: (docs by id, errors by id)."""
    ids = list(dict.fromkeys(str(sid) for sid in source_ids if sid))

    def one(source_id: str):
        try:
            return source_id, transport.invoke("documents.get", {"id": source_id}), None
        except TransportError as error:
            return source_id, None, str(error)
        except Refusal as error:
            return source_id, None, str(error)

    docs: dict[str, dict] = {}
    errors: dict[str, str] = {}
    for source_id, document, error in _parallel_map(one, ids, workers):
        if document is not None:
            docs[source_id] = document
        elif error is not None:
            errors[source_id] = error
    return docs, errors


def classify_population(
    rows: list[dict],
    transport,
    *,
    workers: int = 1,
    seed: dict | None = None,
    rules_dict: dict | None = None,
    members: list[dict] | None = None,
    projects: dict[str, dict | None] | None = None,
    programme_owner_id: str | None = None,
    docs: dict[str, dict] | None = None,
    doc_errors: dict[str, str] | None = None,
) -> dict[str, dict]:
    """Classify every row from its live document before any write; returns source_id -> row.

    Reads `members.list`, `projects.get` and `programmes.list` through the same transport so
    owner resolution is validated against the live membership, never inferred from the seed.
    """
    rules_dict = rules_dict or rules()
    seed = seed if seed is not None else load_owner_seed()
    if docs is None:
        docs, doc_errors = fetch_documents(
            transport, [row.get("subject") for row in rows], workers
        )
    doc_errors = doc_errors or {}
    if members is None:
        members = load_members(transport)
    if projects is None:
        projects = load_projects(
            transport,
            [doc.get("project_id") for doc in docs.values() if doc.get("project_id")],
            workers,
        )
    if programme_owner_id is None:
        programme_owner_id = load_programme_owner(transport)
    classification: dict[str, dict] = {}
    for row in rows:
        source_id = str(row.get("subject") or "")
        document = docs.get(source_id)
        if document is None and source_id in doc_errors:
            result = classify_row(row, None, rules_dict, seed=seed)
            result["reason"] = f"documents.get failed: {doc_errors[source_id]}"
        else:
            project = None
            if document and document.get("project_id"):
                project = projects.get(str(document["project_id"]))
            result = classify_row(
                row,
                document,
                rules_dict,
                project=project,
                members=members,
                seed=seed,
                programme_owner_id=programme_owner_id,
            )
        classification[source_id] = result
    return classification


def write_worklist(
    directory: pathlib.Path,
    rows: list[dict],
    classification: dict[str, dict],
    docs: dict[str, dict],
    reference: str,
) -> dict:
    """Write the classification worklist: worklist.json, current bodies, recover template and
    the per-bucket id files. Classification is complete before any write exists."""
    directory.mkdir(parents=True, exist_ok=True)
    bodies_dir = directory / "bodies"
    bodies_dir.mkdir(parents=True, exist_ok=True)
    recover_dir = directory / "recover"
    recover_dir.mkdir(parents=True, exist_ok=True)
    for source_id, document in docs.items():
        body = document.get("body")
        if isinstance(body, str):
            (bodies_dir / f"{source_id}.md").write_text(body, encoding="utf-8")
    ordered = []
    buckets: dict[str, int] = {
        "readyauthor": 0,
        "needs-authoring": 0,
        "skip": 0,
        "blocked": 0,
    }
    per_bucket: dict[str, list[str]] = {name: [] for name in buckets}
    recover_template: dict[str, dict] = {}
    for row in rows:
        source_id = str(row.get("subject") or "")
        entry = dict(classification.get(source_id) or {})
        bucket = entry.get("bucket") or "blocked"
        entry["authoring_artefact"] = f"{reference}/ids-{bucket}.txt"
        ordered.append(entry)
        buckets[bucket] = buckets.get(bucket, 0) + 1
        per_bucket.setdefault(bucket, []).append(source_id)
        if bucket == "needs-authoring":
            recover_template[source_id] = {
                "body_file": str(recover_dir / f"{source_id}.md"),
                "sha256": None,
                "category": entry.get("category"),
                "required_headings": entry.get("required_headings") or [],
                "source": f"worklist:{reference}",
                "rationale": (
                    "author the missing sections from the live document under the category's "
                    "required headings, then seal and validate before the batch may gate it"
                ),
            }
    worklist = {
        "schema": WORKLIST_SCHEMA,
        "generated_at": dt.datetime.now(dt.timezone.utc).replace(microsecond=0).isoformat(),
        "population": len(rows),
        "buckets": buckets,
        "rows": ordered,
    }
    (directory / "worklist.json").write_text(
        json.dumps(worklist, indent=2, sort_keys=True) + "\n", encoding="utf-8"
    )
    for bucket, ids in per_bucket.items():
        (directory / f"ids-{bucket}.txt").write_text(
            "\n".join(ids) + ("\n" if ids else ""), encoding="utf-8"
        )
    (directory / "recover.template.json").write_text(
        json.dumps(recover_template, indent=2, sort_keys=True) + "\n", encoding="utf-8"
    )
    return worklist


def seal_recover(path: pathlib.Path, out: pathlib.Path | None = None) -> dict:
    """Fill every recovery entry's sha256 from its body file; refuse a missing body."""
    try:
        mapping = json.loads(path.read_text(encoding="utf-8"))
    except OSError as error:
        raise Refusal(f"{path}: {error}") from error
    except json.JSONDecodeError as error:
        raise Refusal(f"{path}: not JSON ({error})") from error
    if not isinstance(mapping, dict):
        raise Refusal(f"{path}: the recovery mapping is an object of source id -> entry")
    for source_id, entry in mapping.items():
        if not isinstance(entry, dict) or not entry.get("body_file"):
            raise Refusal(f"{path}: entry {source_id} carries no body_file")
        body_path = pathlib.Path(entry["body_file"])
        if not body_path.is_file():
            raise Refusal(f"{source_id}: the recovery body {body_path} does not exist")
        entry["sha256"] = sha256_text(body_path.read_text(encoding="utf-8"))
    target = out or path
    target.write_text(
        json.dumps(mapping, indent=2, sort_keys=True) + "\n", encoding="utf-8"
    )
    return mapping


def validate_recover(
    path: pathlib.Path,
    *,
    categories: dict[str, str] | None = None,
    rules_dict: dict | None = None,
) -> tuple[list[dict], list[str]]:
    """Check every authored body conforms BEFORE any batch may gate it (fresh validator)."""
    rules_dict = rules_dict or rules()
    try:
        mapping = json.loads(path.read_text(encoding="utf-8"))
    except OSError as error:
        raise Refusal(f"{path}: {error}") from error
    except json.JSONDecodeError as error:
        raise Refusal(f"{path}: not JSON ({error})") from error
    if not isinstance(mapping, dict):
        raise Refusal(f"{path}: the recovery mapping is an object of source id -> entry")
    items: list[dict] = []
    problems: list[str] = []
    for source_id, entry in mapping.items():
        if not isinstance(entry, dict) or not entry.get("body_file"):
            problems.append(f"{source_id}: carries no body_file")
            continue
        body_path = pathlib.Path(entry["body_file"])
        if not body_path.is_file():
            problems.append(f"{source_id}: the body file {body_path} does not exist")
            continue
        body = body_path.read_text(encoding="utf-8")
        digest = sha256_text(body)
        expected = entry.get("sha256")
        if expected and digest != expected:
            problems.append(
                f"{source_id}: the body hashes {digest}, the mapping says {expected}"
            )
        category = (categories or {}).get(source_id) or entry.get("category")
        if not category:
            problems.append(f"{source_id}: no category to validate against")
            continue
        issues = conformity_problems(body, category, rules_dict)
        for issue in issues:
            problems.append(f"{source_id}: {issue}")
        items.append(
            {"source_id": source_id, "category": category, "sha256": digest, "ok": not issues}
        )
    return items, problems


def stamp_remediation(
    ledger: dict, issue: str
) -> tuple[int, int, int, int]:
    """Name the remediation unit on every non-PROVEN output and output-category row.

    A PROVEN output row is closed: a remediation left on it from an earlier probe is cleared
    (`remediation_issue: null`). Output-category rows carry the remediation unit while the
    category still has non-PROVEN rows; the coordinator's invariant keeps `#N` on them.
    Returns (stamped, cleared, non_proven, remaining).
    """
    target = issue if str(issue).startswith("#") else f"#{issue}"
    stamped = 0
    cleared = 0
    non_proven = 0
    for row in ledger.get("rows", []):
        if not isinstance(row, dict):
            continue
        if row.get("kind") not in ("output", "output-category"):
            continue
        if row.get("verdict") == "PROVEN":
            if row.get("remediation_issue") is not None:
                if row.get("kind") == "output":
                    row["remediation_issue"] = None
                    cleared += 1
                elif row.get("remediation_issue") != target:
                    row["remediation_issue"] = target
                    stamped += 1
            continue
        non_proven += 1
        if row.get("remediation_issue") != target:
            row["remediation_issue"] = target
            stamped += 1
    return stamped, cleared, non_proven, sum(
        1
        for row in ledger.get("rows", [])
        if isinstance(row, dict)
        and row.get("kind") in ("output", "output-category")
        and row.get("verdict") != "PROVEN"
        and row.get("remediation_issue") != target
    )


def run_batch(
    transport,
    rows: list[dict],
    *,
    categories=None,
    limit: int = DEFAULT_LIMIT,
    dry_run: bool = False,
    resume=(),
    actor: str | None = None,
    recover: dict | None = None,
    progress=None,
    classification: dict[str, dict] | None = None,
    rules_dict: dict | None = None,
    checkpoint=None,
    worklist_ref: str | None = None,
    actor_id: str | None = None,
    workers: int = 1,
) -> dict:
    """compose -> request publish -> open the gate, per row. Never decide, never publish.

    Every selected row is classified before the first write: readyauthor is composed from
    its live body, needs-authoring is gated only when a conforming recovered body is named,
    skip and blocked are recorded and never written. A stale classification refuses the row.
    `workers` runs independent rows concurrently; each row still composes, requests and gates
    in order, and checkpoints are serialised under one lock.
    """
    say = progress or (lambda _event: None)
    save = checkpoint or (lambda _receipt: None)
    rules_dict = rules_dict or rules()
    classification = classification or {}
    lock = threading.RLock()
    abort = threading.Event()
    workers = max(1, int(workers or 1))
    receipt = {
        "schema": SCHEMA,
        "generated_at": dt.datetime.now(dt.timezone.utc).replace(microsecond=0).isoformat(),
        "gate": GATE,
        "dry_run": dry_run,
        "limit": limit,
        "population": len(rows),
        "buckets": {
            "readyauthor": 0,
            "needs-authoring": 0,
            "byteauthor": 0,
            "skip": 0,
            "blocked": 0,
        },
        "items": [],
        "skipped": [],
        "failed": [],
    }
    selected: list[dict] = []
    for row in rows:
        if limit and len(selected) >= limit:
            break
        source_id = str(row.get("subject") or "")
        if source_id in resume:
            receipt["skipped"].append(
                {"source_id": source_id, "reason": "composed in the resume receipt"}
            )
            continue
        selected.append(row)

    def emit(message: str) -> None:
        with lock:
            say(message)

    def save_locked() -> None:
        with lock:
            save(receipt)

    def call(action: str, payload: dict, *, actor_label=None, if_match=None, owner_actor=None):
        chosen = owner_actor or actor_id
        if isinstance(transport, RecorderTransport):
            return transport.invoke(
                action,
                payload,
                actor=actor_label,
                if_match=if_match,
                actor_id=chosen,
            )
        # The in-memory fixtures keep their per-call actor attribute; live runs use the
        # per-call actor_id above, so concurrent rows never race on a shared attribute.
        if hasattr(transport, "actor_id"):
            transport.actor_id = chosen
        return transport.invoke(action, payload, actor=actor_label, if_match=if_match)

    def record_failure(source_id: str, reason: str, bucket: str, abort_status=None) -> None:
        with lock:
            receipt["failed"].append(
                {"source_id": source_id, "reason": reason, "bucket": bucket}
            )
            if abort_status in (0, 401, 403):
                receipt["aborted"] = reason
                abort.set()
            save_locked()

    def process_row(row: dict) -> None:
        source_id = str(row.get("subject") or "")
        try:
            document = call("documents.get", {"id": source_id})
            cls = classification.get(source_id)
            if cls is None:
                raise Refusal(
                    f"{source_id}: no classification; run --classify --worklist DIR first "
                    "(every row is classified before any write)"
                )
            bucket = cls.get("bucket") or "blocked"
            with lock:
                receipt["buckets"][bucket] = receipt["buckets"].get(bucket, 0) + 1
            item = {
                "source_id": source_id,
                "claim_id": row.get("id"),
                "title": cls.get("title") or document.get("title") or row.get("title"),
                "category": cls.get("category")
                or document.get("category")
                or row.get("category"),
                "bucket": bucket,
                "required_headings": cls.get("required_headings") or [],
                "authoring_artefact": cls.get("authoring_artefact"),
                "owner_member_id": cls.get("owner_member_id"),
                "body_sha256": cls.get("body_sha256"),
                "decision": None,
                "published_version": None,
            }
            if bucket in ("skip", "blocked"):
                item["state"] = bucket
                item["reason"] = cls.get("reason")
                with lock:
                    receipt["items"].append(item)
                    save_locked()
                emit(f"{bucket} {source_id}: {item['reason']}")
                return
            if bucket == "needs-authoring" and not (
                recover and source_id in recover
            ):
                item["state"] = "worklist: needs-authoring"
                item["reason"] = cls.get("reason")
                item["missing_headings"] = cls.get("missing_headings") or []
                if not item.get("authoring_artefact") and worklist_ref:
                    item["authoring_artefact"] = f"{worklist_ref}/ids-needs-authoring.txt"
                with lock:
                    receipt["items"].append(item)
                    save_locked()
                emit(f"worklist {source_id}: {item['reason']}")
                return
            if bucket == "byteauthor":
                download = call("documents.download", {"id": source_id})
                content_hash = str(download.get("content_hash") or "")
                if content_hash != str(cls.get("body_sha256") or ""):
                    raise Refusal(
                        f"{source_id}: stale classification: the live bytes changed"
                    )
                content_type = str(
                    download.get("content_type")
                    or document.get("content_type")
                    or (document.get("meta") or {}).get("content_type")
                    or ""
                )
                meta = dict(document.get("meta") or {})
                meta["reauthor_of"] = {
                    "claim_id": row.get("id"),
                    "document_id": source_id,
                    "category": item["category"],
                    "sha256": content_hash,
                    "content_type": content_type,
                }
                create_input = {
                    "title": item["title"],
                    "content_type": content_type,
                    "content_base64": download.get("content_base64"),
                    "category": item["category"],
                    "meta": meta,
                }
                if document.get("project_id"):
                    create_input["project_id"] = document["project_id"]
                if document.get("unit"):
                    create_input["unit"] = document["unit"]
                item["body_sha256"] = content_hash
                plan = {
                    "source_id": source_id,
                    "claim_id": row.get("id"),
                    "title": item["title"],
                    "category": item["category"],
                    "body_sha256": content_hash,
                    "compose": create_input,
                }
                if dry_run:
                    item["state"] = "planned"
                    with lock:
                        receipt["items"].append(item)
                        save_locked()
                    emit(
                        f"plan {source_id}: byte-backed {item['category']} "
                        f"{item['title']!r} sha256 {content_hash[:12]}"
                    )
                    return
                composed = call(
                    "documents.create",
                    create_input,
                    owner_actor=item.get("owner_member_id") or actor_id,
                )
                item["document_id"] = composed.get("id")
                item["version"] = composed.get("version")
                item["state"] = "composed (byte-backed)"
            else:
                plan = plan_row(
                    row,
                    document,
                    categories,
                    recover=recover,
                    expected_sha=cls.get("body_sha256"),
                    rules_dict=rules_dict,
                )
                item["body_sha256"] = plan["body_sha256"]
                recovered = plan.get("recovered")
                if recovered is not None:
                    item["recovered"] = recovered
                    item["authoring_artefact"] = recovered.get("source") or item.get(
                        "authoring_artefact"
                    )
                if dry_run:
                    item["state"] = "planned"
                    with lock:
                        receipt["items"].append(item)
                        save_locked()
                    emit(
                        f"plan {source_id}: {plan['category']} {plan['title']!r} "
                        f"sha256 {plan['body_sha256'][:12]}"
                    )
                    return
                composed = call(
                    "documents.compose",
                    plan["compose"],
                    owner_actor=item.get("owner_member_id") or actor_id,
                )
                item["document_id"] = composed.get("id")
                item["version"] = composed.get("version")
                item["state"] = "composed"
            with lock:
                receipt["items"].append(item)
                save_locked()
            requested = call(
                "documents.request_publish",
                request_publish_input(composed),
                if_match=composed.get("version"),
            )
            if requested.get("published_at") is not None:
                raise Refusal(
                    f"{source_id}: request_publish returned a published row; the review "
                    "step must not publish"
                )
            item["request_version"] = requested.get("version")
            item["publish_requested_at"] = requested.get("publish_requested_at")
            item["published_at"] = requested.get("published_at")
            item["state"] = "publish requested"
            save_locked()
            gate = call(
                "approvals.request",
                approval_request_input(plan, composed),
                actor_label=actor,
            )
            item["approval_id"] = gate.get("id")
            item["requested_by"] = gate.get("requested_by")
            item["state"] = "in review: approval pending"
            emit(
                f"review {source_id} -> {item['document_id']} v{item['version']}; "
                f"gate {item['approval_id']} pending"
            )
            save_locked()
        except TransportError as error:
            record_failure(
                source_id, str(error), "failed", abort_status=error.status
            )
            emit(f"FAIL {source_id}: {error}")
        except Refusal as error:
            record_failure(source_id, str(error), "refused")
            emit(f"REFUSE {source_id}: {error}")

    if workers <= 1:
        for row in selected:
            if abort.is_set():
                break
            process_row(row)
        return receipt

    import concurrent.futures

    with concurrent.futures.ThreadPoolExecutor(max_workers=workers) as pool:
        pending: dict = {}
        index = 0
        while index < len(selected) and len(pending) < workers and not abort.is_set():
            future = pool.submit(process_row, selected[index])
            pending[future] = selected[index]
            index += 1
        while pending:
            done, _ = concurrent.futures.wait(
                pending, return_when=concurrent.futures.FIRST_COMPLETED
            )
            for future in done:
                pending.pop(future, None)
                exception = future.exception()
                if exception is not None:
                    raise exception
                if abort.is_set():
                    continue
                while (
                    index < len(selected)
                    and len(pending) < workers
                    and not abort.is_set()
                ):
                    replacement = pool.submit(process_row, selected[index])
                    pending[replacement] = selected[index]
                    index += 1
    return receipt

def write_receipt(receipt: dict, path: pathlib.Path) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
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


def _prose(seed: str) -> str:
    return (
        f"{seed} This statement records what the programme measured, what the record holds "
        f"and what the owning role must still do, so the output stands on its own evidence "
        f"and names its gaps rather than asserting a delivery."
    )


def _body(headings: list[str], seed: str = "Body") -> str:
    return "\n\n".join(f"## {name}\n\n{_prose(f'{seed}: {name}.')}" for name in headings)


def _self_test_rows() -> list[dict]:
    return [
        {
            "id": "output:doc-1",
            "kind": "output",
            "category": "closure-review",
            "subject": "doc-1",
            "title": "Closure review one",
            "verdict": "UNPROVEN",
        },
        {
            "id": "output:doc-2",
            "kind": "output",
            "category": "decision",
            "subject": "doc-2",
            "title": "Decision two",
            "verdict": "UNPROVEN",
        },
    ]


def _self_test_documents() -> dict:
    return {
        "doc-1": {
            "id": "doc-1",
            "title": "Closure review one",
            "category": "closure-review",
            "body": "# Closure review one\n\n" + _body(
                ["Outcome vs acceptance", "Evidence", "Open items", "Decision"]
            ),
            "status": "active",
            "published_at": "2026-12-09T10:00:00+00:00",
            "project_id": "project-1",
            "unit": "tranche-0",
            "created_by_name": "FR Test",
        },
        "doc-2": {
            "id": "doc-2",
            "title": "Decision two",
            "category": "decision",
            "body": "# Decision two\n\n" + _body(
                ["Context", "Decision", "Consequences", "Evidence"]
            ),
            "status": "active",
            "published_at": "2026-12-09T10:00:00+00:00",
            "project_id": "project-1",
            "unit": None,
            "created_by_name": "conveyor-e2e",
        },
    }


def _self_test_members() -> list[dict]:
    return [
        {"user_id": "m-owner", "display_name": "Owner Person", "role": "admin"},
        {"user_id": "m-test", "display_name": "FR Test", "role": "admin"},
        {"user_id": "m-approver", "display_name": "conveyor-approver", "role": "admin"},
        {"user_id": "m-session", "display_name": "conveyor session", "role": "kata_executor"},
    ]


def _self_test_seed() -> dict:
    return {
        "schema": "reauthor-owners/v1",
        "programme_owner_id": "m-owner",
        "default_owner_id": "m-owner",
        "categories": {},
        "never_owners": [],
    }


def _self_test_projects() -> dict:
    return {
        "project-1": {"id": "project-1", "key": "P1", "meta": {}, "owner_user_id": None},
        "project-test": {
            "id": "project-test",
            "key": "E2E",
            "meta": {"test_row": True},
            "owner_user_id": None,
        },
    }


def _classify_fixture(rows, docs, projects=None):
    rules_dict = rules()
    members = _self_test_members()
    seed = _self_test_seed()
    projects = _self_test_projects() if projects is None else projects
    result = {}
    for row in rows:
        source_id = str(row.get("subject") or "")
        document = docs.get(source_id)
        project = None
        if document and document.get("project_id"):
            project = projects.get(str(document["project_id"]))
        result[source_id] = classify_row(
            row,
            document,
            rules_dict,
            project=project,
            members=members,
            seed=seed,
        )
    return result


def self_test() -> int:
    """Fixtures only: no network, no files (one temp dir), no estate."""
    cases = 0
    categories = None
    rows = _self_test_rows()
    documents = _self_test_documents()
    classification = _classify_fixture(rows, documents)
    assert all(item["bucket"] == "readyauthor" for item in classification.values()), classification
    assert all(
        item["owner_member_id"] == "m-owner" and item["owner_source"].startswith("seed")
        for item in classification.values()
    ), classification

    # @verify=GATE.3 — a batch re-versions each body as a new version in review, with the
    # same body, and publishes nothing until the approver decides.
    transport = FakeTransport(documents)
    receipt = run_batch(
        transport,
        rows,
        categories=categories,
        limit=0,
        actor=SERVICE,
        classification=classification,
    )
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
        assert item["bucket"] == "readyauthor" and item["owner_member_id"] == "m-owner", item
        assert item["required_headings"], item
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

    # Classification: every bucket is exercised on fixtures before any write.
    template = rules()
    members = _self_test_members()
    seed = _self_test_seed()
    projects = _self_test_projects()

    def cls_for(document, category, row_category=None, project_id=None, project=None):
        row = {
            "id": "output:x",
            "kind": "output",
            "category": row_category or category,
            "subject": document.get("id") if document else "x",
            "verdict": "UNPROVEN",
        }
        return classify_row(
            row,
            document,
            template,
            project=project,
            members=members,
            seed=seed,
        )

    base_doc = {
        "id": "doc-1",
        "title": "Closure review one",
        "category": "closure-review",
        "body": "# Closure review one\n\n" + _body(
            ["Outcome vs acceptance", "Evidence", "Open items", "Decision"]
        ),
        "status": "active",
        "published_at": "2026-12-09T10:00:00+00:00",
        "project_id": "project-1",
    }
    assert cls_for(base_doc, "closure-review")["bucket"] == "readyauthor"
    skeleton_doc = dict(base_doc, body=base_doc["body"] + "\n\n" + rules()["SKELETON"])
    assert cls_for(skeleton_doc, "closure-review")["bucket"] == "needs-authoring"
    assert cls_for(skeleton_doc, "closure-review")["reason"] == "skeleton"
    missing_doc = dict(base_doc, body="# Closure review one\n\n## Evidence\n\n" + _prose("Only one."))
    missing_cls = cls_for(missing_doc, "closure-review")
    assert missing_cls["bucket"] == "needs-authoring"
    assert missing_cls["reason"] == "missing-heading"
    assert len(missing_cls["missing_headings"]) == 3, missing_cls
    thin_doc = dict(
        base_doc,
        body="# Closure review one\n\n"
        + "\n\n".join(
            f"## {name}\n\nshort" for name in ["Outcome vs acceptance", "Evidence", "Open items", "Decision"]
        ),
    )
    assert cls_for(thin_doc, "closure-review")["bucket"] == "needs-authoring"
    assert cls_for(thin_doc, "closure-review")["reason"] == "thin"
    fixture_doc = dict(
        base_doc,
        title="e2e outputs document",
        body="# e2e outputs\n\nThe output body the preview renders.\n",
    )
    assert cls_for(fixture_doc, "closure-review")["bucket"] == "skip"
    test_project = projects["project-test"]
    test_project_doc = dict(base_doc, project_id="project-test")
    assert cls_for(test_project_doc, "closure-review", project=test_project)["bucket"] == "skip"
    unknown_doc = dict(base_doc, category="not-a-category")
    assert cls_for(unknown_doc, "not-a-category")["bucket"] == "blocked"
    no_project_doc = dict(base_doc, project_id=None)
    assert cls_for(no_project_doc, "closure-review")["bucket"] == "blocked"
    no_owner = dict(seed, programme_owner_id="m-test", default_owner_id="m-test")
    blocked_owner = classify_row(
        {
            "id": "output:x",
            "kind": "output",
            "category": "closure-review",
            "subject": "doc-1",
            "verdict": "UNPROVEN",
        },
        base_doc,
        template,
        project={"id": "project-1", "owner_user_id": "m-approver", "meta": {}},
        members=members,
        seed=no_owner,
    )
    assert blocked_owner["bucket"] == "blocked", blocked_owner
    assert "no valid owner" in blocked_owner["reason"], blocked_owner
    # A test identity as project owner is refused; resolution falls back to the programme owner.
    test_owner = classify_row(
        {
            "id": "output:x",
            "kind": "output",
            "category": "closure-review",
            "subject": "doc-1",
            "verdict": "UNPROVEN",
        },
        base_doc,
        template,
        project={"id": "project-1", "owner_user_id": "m-test", "meta": {}},
        members=members,
        seed=seed,
    )
    assert test_owner["owner_member_id"] == "m-owner", test_owner
    # A team/app executor role is never an owner.
    session_seed = dict(seed, programme_owner_id="m-session", default_owner_id="m-session")
    session_owner = classify_row(
        {
            "id": "output:x",
            "kind": "output",
            "category": "decision",
            "subject": "doc-2",
            "verdict": "UNPROVEN",
        },
        documents["doc-2"],
        template,
        project=None,
        members=members,
        seed=session_seed,
    )
    assert session_owner["bucket"] == "blocked", session_owner
    cases += 1
    print(
        "reauthor-outputs: self-test BUCKETS — readyauthor, needs-authoring, skip and blocked "
        "classify before any write; owner resolution refuses test, approver and executor ... ok"
    )

    # A body-less row is blocked, never composed as a blank version.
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
        "verdict": "UNPROVEN",
    }
    blank_cls = _classify_fixture([blank_row], blank.documents)
    assert blank_cls["doc-x"]["bucket"] == "blocked", blank_cls
    assert "text output" in blank_cls["doc-x"]["reason"], blank_cls
    blank_receipt = run_batch(
        blank, [blank_row], limit=0, classification=blank_cls
    )
    assert len(blank_receipt["items"]) == 1 and blank_receipt["items"][0]["state"] == "blocked", blank_receipt
    assert blank_receipt["failed"] == [], blank_receipt["failed"]
    assert [call["action"] for call in blank.calls] == ["documents.get"], blank.calls

    # A skeleton or missing heading is never gated; a recovered conforming body is.
    import tempfile

    with tempfile.TemporaryDirectory() as tmp:
        body_path = pathlib.Path(tmp) / "doc-x.md"
        recovered_body = _body(["Claim", "Evidence", "Verification", "Links", "Gap"], "Recovered")
        body_path.write_text(recovered_body, encoding="utf-8")
        mapping = {
            "doc-x": {
                "body_file": str(body_path),
                "sha256": sha256_text(recovered_body),
                "source": "docs/evidence/rework/tranche-0/rework-content-P0.json#closure",
                "rationale": "a hollow legacy row recovered, never invented",
            }
        }
        hollow_body = "# Gap\n"
        hollow = {
            "doc-x": {
                "id": "doc-x",
                "title": "Recovered output",
                "category": "evidence",
                "body": hollow_body,
                "status": "active",
                "published_at": "2026-12-09T10:00:00+00:00",
            }
        }
        hollow_cls = _classify_fixture([blank_row], hollow)
        assert hollow_cls["doc-x"]["bucket"] == "needs-authoring", hollow_cls
        quiet = FakeTransport(hollow)
        recovered = run_batch(
            quiet, [blank_row], limit=0, recover=mapping, classification=hollow_cls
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
        # A needs-authoring row without a recovery body is routed to the worklist, never gated.
        worklist_run = FakeTransport(hollow)
        routed = run_batch(
            worklist_run,
            [blank_row],
            limit=0,
            classification=hollow_cls,
            worklist_ref="worklist",
        )
        assert routed["items"][0]["state"] == "worklist: needs-authoring", routed["items"]
        assert [call["action"] for call in worklist_run.calls] == ["documents.get"]
        # A recovered body that still carries the skeleton or misses a heading is refused.
        skeleton_path = pathlib.Path(tmp) / "skeleton.md"
        skeleton_body = _body(["Claim", "Evidence", "Verification", "Links", "Gap"]) + "\n" + rules()["SKELETON"]
        skeleton_path.write_text(skeleton_body, encoding="utf-8")
        skeleton_map = {
            "doc-x": dict(mapping["doc-x"], body_file=str(skeleton_path), sha256=sha256_text(skeleton_body))
        }
        skeleton_run = FakeTransport(hollow)
        skeleton_receipt = run_batch(
            skeleton_run, [blank_row], limit=0, recover=skeleton_map, classification=hollow_cls
        )
        assert skeleton_receipt["items"] == [], skeleton_receipt["items"]
        assert "skeleton" in skeleton_receipt["failed"][0]["reason"], skeleton_receipt["failed"]
        assert [call["action"] for call in skeleton_run.calls] == ["documents.get"]
        missing_path = pathlib.Path(tmp) / "missing.md"
        missing_body = "# Gap\n\n## Claim\n\n" + _prose("Claim only.")
        missing_path.write_text(missing_body, encoding="utf-8")
        missing_map = {
            "doc-x": dict(mapping["doc-x"], body_file=str(missing_path), sha256=sha256_text(missing_body))
        }
        missing_run = FakeTransport(hollow)
        missing_receipt = run_batch(
            missing_run, [blank_row], limit=0, recover=missing_map, classification=hollow_cls
        )
        assert missing_receipt["items"] == [], missing_receipt["items"]
        assert "missing" in missing_receipt["failed"][0]["reason"], missing_receipt["failed"]
        assert [call["action"] for call in missing_run.calls] == ["documents.get"]
        # A tampered hash refuses before any write.
        bad = {"doc-x": dict(mapping["doc-x"], sha256="0" * 64)}
        tampered = run_batch(
            FakeTransport(hollow), [blank_row], limit=0, recover=bad, classification=hollow_cls
        )
        assert tampered["items"] == [], tampered["items"]
        assert "the mapping says" in tampered["failed"][0]["reason"], tampered["failed"]
        # A pre-template body is recovered from the mapping with the same provenance.
        pre_template = {
            "doc-x": dict(
                hollow["doc-x"],
                body="# Live\n\nAn old body with no template headings.\n",
            )
        }
        pre_cls = _classify_fixture([blank_row], pre_template)
        assert pre_cls["doc-x"]["bucket"] == "needs-authoring", pre_cls
        restructured = run_batch(
            FakeTransport(pre_template),
            [blank_row],
            limit=0,
            recover=mapping,
            classification=pre_cls,
        )
        assert restructured["failed"] == [], restructured["failed"]
        assert restructured["items"][0]["body_sha256"] == sha256_text(recovered_body)
        # A stale classification refuses before any write.
        stale_cls = dict(hollow_cls)
        stale_cls["doc-x"] = dict(hollow_cls["doc-x"], body_sha256="0" * 64)
        stale_run = FakeTransport(hollow)
        stale = run_batch(
            stale_run, [blank_row], limit=0, recover=mapping, classification=stale_cls
        )
        assert stale["items"] == [], stale["items"]
        assert "stale classification" in stale["failed"][0]["reason"], stale["failed"]
        assert [call["action"] for call in stale_run.calls] == ["documents.get"]
        # The worklist writer, the seal and the fresh validator.
        worklist_dir = pathlib.Path(tmp) / "worklist"
        worklist = write_worklist(
            worklist_dir, [blank_row], hollow_cls, hollow, "docs/evidence/reauthor/test"
        )
        assert worklist["buckets"]["needs-authoring"] == 1, worklist
        assert (worklist_dir / "worklist.json").is_file()
        assert (worklist_dir / "bodies" / "doc-x.md").is_file()
        assert (worklist_dir / "ids-needs-authoring.txt").read_text().strip() == "doc-x"
        template_path = worklist_dir / "recover.template.json"
        template_map = json.loads(template_path.read_text())
        (pathlib.Path(template_map["doc-x"]["body_file"])).write_text(
            recovered_body, encoding="utf-8"
        )
        sealed = seal_recover(template_path, worklist_dir / "recover.json")
        assert sealed["doc-x"]["sha256"] == sha256_text(recovered_body), sealed
        validated, problems = validate_recover(worklist_dir / "recover.json")
        assert problems == [], problems
        assert validated[0]["ok"] is True, validated
        (pathlib.Path(template_map["doc-x"]["body_file"])).write_text(
            missing_body, encoding="utf-8"
        )
        seal_recover(template_path, worklist_dir / "bad.json")
        _, bad_problems = validate_recover(worklist_dir / "bad.json")
        assert bad_problems, "a missing-heading authored body was validated"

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
        {"schema": LEGACY_SCHEMA, "items": [{"source_id": "doc-1", "document_id": "new-1"}]},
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
    assert rekeyed["id"] == "output:new-1" and rekeyed["subject"] == "new-1", rekeyed
    assert rekeyed["reauth"]["source_document_id"] == "doc-1", rekeyed
    assert ledger["rows"][2]["subject"] == "x", "a non-output row moved"
    again, again_uncovered = rekey_rows(ledger, mapping)
    assert (again, again_uncovered) == (1, ["doc-3"]), (again, again_uncovered)
    assert ledger["rows"][0]["subject"] == "new-1", ledger["rows"][0]

    # --dry-run invokes no write; --limit bounds one tranche; --resume skips composed rows.
    dry = FakeTransport(documents)
    planned = run_batch(
        dry, rows, categories=categories, limit=0, dry_run=True, classification=classification
    )
    assert len(planned["items"]) == len(rows), planned["items"]
    assert {call["action"] for call in dry.calls} == {"documents.get"}, dry.calls
    assert all("document_id" not in item for item in planned["items"])
    bounded = run_batch(
        FakeTransport(documents), rows, limit=1, classification=classification
    )
    assert len(bounded["items"]) == 1, bounded["items"]
    resumed = run_batch(
        FakeTransport(documents),
        rows,
        limit=0,
        resume={"doc-1"},
        classification=classification,
    )
    assert resumed["skipped"][0]["source_id"] == "doc-1", resumed["skipped"]
    assert [item["source_id"] for item in resumed["items"]] == ["doc-2"], resumed["items"]
    # skip and blocked rows are never written.
    skip_run = FakeTransport({"doc-1": dict(documents["doc-1"], title="e2e outputs", body="The output body the preview renders.")})
    skip_cls = _classify_fixture(
        [rows[0]], {"doc-1": skip_run.documents["doc-1"]}
    )
    assert skip_cls["doc-1"]["bucket"] == "skip", skip_cls
    skip_receipt = run_batch(
        skip_run, [rows[0]], limit=0, classification=skip_cls
    )
    assert skip_receipt["items"][0]["state"] == "skip", skip_receipt["items"]
    assert [call["action"] for call in skip_run.calls] == ["documents.get"]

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
    decided = transport.invoke(
        "approvals.decide",
        {"approval_id": gate_id, "decision": "approve"},
        actor="conveyor-approver",
    )
    assert decided["status"] == "approved", decided
    assert transport.documents[receipt["items"][0]["document_id"]]["published_at"] is None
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


def _load_worklist(path: pathlib.Path) -> dict[str, dict]:
    directory = path if path.is_dir() else path.parent
    target = directory / "worklist.json"
    try:
        worklist = json.loads(target.read_text(encoding="utf-8"))
    except OSError as error:
        raise Refusal(f"{target}: {error}") from error
    except json.JSONDecodeError as error:
        raise Refusal(f"{target}: not JSON ({error})") from error
    if worklist.get("schema") != WORKLIST_SCHEMA:
        raise Refusal(f"{target}: not a {WORKLIST_SCHEMA} worklist")
    return {
        str(entry.get("source_id")): entry
        for entry in worklist.get("rows", [])
        if isinstance(entry, dict) and entry.get("source_id")
    }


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
        "--all-verdicts",
        action="store_true",
        help="include PROVEN rows in the view (read-only: --dry-run or --classify only)",
    )
    parser.add_argument(
        "--classify",
        action="store_true",
        help="classify every population row before any write; needs --worklist DIR",
    )
    parser.add_argument(
        "--worklist",
        type=pathlib.Path,
        metavar="DIR",
        help="the classification worklist directory: written with --classify, read for "
        "stale-classification checks and buckets on a batch run",
    )
    parser.add_argument(
        "--seal-recover",
        type=pathlib.Path,
        metavar="FILE",
        help="fill each recovery entry's sha256 from its body_file (exits after sealing)",
    )
    parser.add_argument(
        "--validate-recover",
        type=pathlib.Path,
        metavar="FILE",
        help="validate every recovered body's conformity before any batch may gate it",
    )
    parser.add_argument(
        "--stamp-remediation",
        action="store_true",
        help="name --issue on every non-PROVEN output and output-category row (via write_ledger)",
    )
    parser.add_argument(
        "--issue",
        help="with --stamp-remediation: the remediation issue number or #N",
    )
    parser.add_argument(
        "--workers",
        type=int,
        default=1,
        help="concurrent live reads for classification and batch rows (default 1)",
    )
    parser.add_argument(
        "--programme-owner-id",
        help="override the programme owner id resolved from programmes.list",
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
        "--actor-id). Per row, the resolved owner member id overrides this default",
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
        help="point the ledger's output rows at their re-authored successors "
        "(repeatable; exits after writing the ledger)",
    )
    parser.add_argument(
        "--allow-uncovered",
        action="store_true",
        help="with --rekey: a bounded tranche names only its own rows; write the ledger "
        "and report the uncovered count without failing on the rows a later tranche owns",
    )
    args = parser.parse_args(argv)

    if args.self_test:
        return self_test()

    if args.limit < 0:
        raise Refusal("--limit must be 0 (all) or a positive count")
    if args.workers < 1:
        raise Refusal("--workers must be at least 1")
    verify_claims = _verify_claims()

    if args.rekey:
        receipts = [load_receipt(path) for path in args.rekey]
        mapping = rekey_map(receipts, args.rekey)
        ledger = load_ledger(args.ledger)
        rewritten, uncovered = rekey_rows(ledger, mapping)
        verify_claims.write_ledger(ledger, path=args.ledger)
        print(
            f"reauthor-outputs: rekey wrote {rewritten} output row(s) to their successors; "
            f"{len(uncovered)} without a successor"
        )
        if args.allow_uncovered:
            print(
                f"reauthor-outputs: {len(uncovered)} output row(s) await a later receipt",
                file=sys.stderr,
            )
        else:
            for source in uncovered:
                print(f"reauthor-outputs: uncovered {source}", file=sys.stderr)
        return 1 if uncovered and not args.allow_uncovered else 0

    if args.seal_recover:
        sealed = seal_recover(args.seal_recover)
        print(
            f"reauthor-outputs: sealed {len(sealed)} recovery entr(ies) -> {args.seal_recover}"
        )
        return 0

    if args.validate_recover:
        ledger_rows = load_ledger(args.ledger).get("rows", [])
        categories = {
            str(row.get("subject")): str(row.get("category"))
            for row in ledger_rows
            if isinstance(row, dict) and row.get("kind") == "output"
        }
        items, problems = validate_recover(args.validate_recover, categories=categories)
        for item in items:
            state = "ok" if item["ok"] else "FAIL"
            print(
                f"reauthor-outputs: validate {item['source_id']} ({item['category']}) "
                f"sha256 {item['sha256'][:12]} {state}"
            )
        if problems:
            for problem in problems:
                print(f"reauthor-outputs: REFUSE {problem}", file=sys.stderr)
            return 1
        print(f"reauthor-outputs: validated {len(items)} authored bod(ies); all conform")
        return 0

    if args.stamp_remediation:
        if not args.issue:
            raise Refusal("--stamp-remediation needs --issue N")
        ledger = load_ledger(args.ledger)
        stamped, cleared, non_proven, remaining = stamp_remediation(ledger, args.issue)
        verify_claims.write_ledger(ledger, path=args.ledger)
        print(
            f"reauthor-outputs: stamped {stamped} non-PROVEN output/category row(s) -> "
            f"#{str(args.issue).lstrip('#')}; cleared {cleared} PROVEN output row(s); "
            f"{non_proven} non-PROVEN rows, {remaining} left"
        )
        return 0

    if args.classify or args.worklist:
        if not args.worklist:
            raise Refusal("--classify needs --worklist DIR")
    if args.all_verdicts and not (args.dry_run or args.classify):
        raise Refusal("--all-verdicts is read-only: use it with --dry-run or --classify")
    ledger = load_ledger(args.ledger)
    rows = population(ledger, None, all_verdicts=args.all_verdicts)
    if not rows:
        raise Refusal(f"{args.ledger} carries no output rows")
    recover = load_recover(args.recover) if args.recover else None
    if args.only_file:
        only = load_only(args.only_file)
        rows = [row for row in rows if str(row.get("subject") or "") in only]
        if not rows:
            raise Refusal(f"{args.only_file}: no population row carries a listed source id")
    transport = RecorderTransport(tenant=args.tenant, actor_id=args.actor_id)

    if args.classify:
        docs, doc_errors = fetch_documents(
            transport, [row.get("subject") for row in rows], args.workers
        )
        classification = classify_population(
            rows,
            transport,
            workers=args.workers,
            docs=docs,
            doc_errors=doc_errors,
            programme_owner_id=args.programme_owner_id,
        )
        reference = args.worklist.as_posix()
        worklist = write_worklist(
            args.worklist, rows, classification, docs, reference
        )
        print(
            "reauthor-outputs: classified {n} output(s) into {b}".format(
                n=worklist["population"], b=json.dumps(worklist["buckets"], sort_keys=True)
            ),
            file=sys.stderr,
        )
        json.dump(worklist, sys.stdout, indent=2, sort_keys=True)
        print()
        return 0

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
    transport = RecorderTransport(
        tenant=args.tenant, evidence=evidence, actor_id=args.actor_id
    )
    resume = load_resume(args.resume) if args.resume else set()
    # The classification covers every selected population row BEFORE any write.
    if args.worklist:
        classification = _load_worklist(args.worklist)
    else:
        classification = {}
    candidates: list[dict] = []
    for row in rows:
        source_id = str(row.get("subject") or "")
        if source_id in resume:
            continue
        if args.limit and len(candidates) >= args.limit:
            break
        if source_id not in classification:
            candidates.append(row)
    if candidates:
        docs, doc_errors = fetch_documents(
            transport, [row.get("subject") for row in candidates], args.workers
        )
        fresh = classify_population(
            candidates,
            transport,
            workers=args.workers,
            docs=docs,
            doc_errors=doc_errors,
            programme_owner_id=args.programme_owner_id,
        )
        classification.update(fresh)
    print(
        f"reauthor-outputs: {len(rows)} output rows; "
        f"limit {args.limit or 'all'}; {len(resume)} in the resume receipt",
        file=sys.stderr,
    )

    checkpoint = (
        (lambda current: write_receipt(current, args.receipt)) if args.receipt else None
    )
    receipt = run_batch(
        transport,
        rows,
        categories=None,
        limit=args.limit,
        dry_run=args.dry_run,
        resume=resume,
        recover=recover,
        progress=lambda event: print(f"reauthor-outputs: {event}", file=sys.stderr),
        classification=classification,
        checkpoint=checkpoint,
        worklist_ref=args.worklist.as_posix() if args.worklist else None,
        actor_id=args.actor_id,
        workers=args.workers,
    )
    receipt["tenant"] = args.tenant
    if args.actor_id:
        receipt["actor_id"] = str(args.actor_id)
    if args.recover:
        receipt["recover"] = str(args.recover)
    if args.worklist:
        receipt["worklist"] = str(args.worklist)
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
