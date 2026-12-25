#!/usr/bin/env python3
"""Local static retirement parity guard for merqi-site (Wave E.6 / U7).

This guard is offline and local-only. It reads the committed parity checklist
(`docs/plans/merqi/wave-e/u7-retirement-parity.json`), validates that the
retirement state is honestly `live-pending`, and evaluates retirement proposals
supplied as JSON. It never writes a file, never contacts a network service and
never performs a live retirement act.

Usage:
  python3 scripts/check-merqi-site-retirement.py --check
  python3 scripts/check-merqi-site-retirement.py --propose proposal.json
  python3 scripts/check-merqi-site-retirement.py --check --parity path.json --root repo

Exit codes: 0 accepted / safe live-pending state, 1 refused or invalid, 2 usage.
"""

from __future__ import annotations

import argparse
import json
import os
import re
import sys
from pathlib import Path

REQUIRED_LOCALES = ("ar", "de", "en", "es", "fr", "he", "nl", "pl")
ARCHIVED_HELPERS = ("merqi-edge", "chat-bridge-merqi")
OLD_APPS = ("sales", "marketing", "growth", "twenty")
REQUIRED_MARKERS = ("plan", "route", "locale")
EXPECTED_DOCUMENT = "merqi/wave-e/u7-merqi-site-retirement"
SCHEMA = "merqi-u7-retirement-parity/v1"
LIVE_PENDING = "live-pending"
REVISION_RE = re.compile(r"^(?:sha256:)?[0-9a-f]{12,64}$")
OBSERVED_RE = re.compile(r"^\d{4}-\d{2}-\d{2}")
PLACEHOLDER_TOKENS = ("live-pending", "pending", "todo", "tbd", "placeholder")
MANIFEST_SUFFIXES = (".yaml", ".yml", ".json", ".toml", ".jsonnet", ".tf")
MANIFEST_NAMES = ("Dockerfile", "kustomization")
SCAN_TOKENS = ("merqi-edge", "chat-bridge-merqi", "merqi-site")
SKIP_DIRS = {".git", "target", "docs", ".worktrees", "node_modules"}


def _placeholder(value):
    if not isinstance(value, str):
        return True
    low = value.strip().lower()
    if not low or low in ("none", "null"):
        return True
    return any(token in low for token in PLACEHOLDER_TOKENS)


def scan_manifest_references(root):
    """Refuse deployment/config references to merqi-site or archived helpers."""
    problems = []
    if not root.is_dir():
        return [f"repository root {root} is not a directory"]
    for dirpath, dirnames, filenames in os.walk(root):
        dirnames[:] = sorted(d for d in dirnames if d not in SKIP_DIRS)
        for name in sorted(filenames):
            path = Path(dirpath) / name
            suffix = path.suffix.lower()
            if suffix not in MANIFEST_SUFFIXES and not any(
                name.startswith(prefix) for prefix in MANIFEST_NAMES
            ):
                continue
            try:
                text = path.read_text(encoding="utf-8", errors="ignore")
            except OSError:
                continue
            rel = path.relative_to(root).as_posix()
            for token in SCAN_TOKENS:
                if token not in text:
                    continue
                if token == "merqi-site":
                    problems.append(
                        f"deployment/config reference to merqi-site found in {rel} "
                        "(no deployment, DNS, tunnel or traffic change from this repository)"
                    )
                else:
                    problems.append(
                        f"live deployment/config reference to archived helper '{token}' "
                        f"found in {rel}"
                    )
    return problems


def _validate_parity_locales(locales, problems):
    if not isinstance(locales, list):
        problems.append(
            "locales must list all eight locales ar, de, en, es, fr, he, nl, pl "
            "(fewer than all eight locales)"
        )
        return
    codes = []
    for index, entry in enumerate(locales):
        if not isinstance(entry, dict):
            problems.append(f"locales[{index}] is not an object")
            continue
        code = entry.get("code")
        if not isinstance(code, str):
            problems.append(f"locales[{index}] has no string code")
            continue
        if code not in REQUIRED_LOCALES:
            problems.append(f"unknown locale {code!r} in parity checklist")
        if code in codes:
            problems.append(f"duplicate locale {code!r} in parity checklist")
        if code not in codes:
            codes.append(code)
        if not isinstance(entry.get("re_authored"), bool):
            problems.append(f"locale {code!r} re_authored must be a boolean")
        status = entry.get("status")
        if status != LIVE_PENDING:
            problems.append(
                f"locale {code!r} status must be {LIVE_PENDING!r} (got {status!r}); "
                "no live locale state claimed"
            )
    missing = [code for code in REQUIRED_LOCALES if code not in codes]
    if len(locales) != len(REQUIRED_LOCALES) or missing:
        problems.append(
            "locales must name exactly all eight locales ar, de, en, es, fr, he, nl, pl "
            f"(fewer than all eight locales; missing: {', '.join(missing) or 'none'})"
        )


def _validate_parity_replacement(replacement, problems):
    if not isinstance(replacement, dict):
        problems.append("replacement_path is missing")
        return
    site_verify = replacement.get("site_verify")
    if not isinstance(site_verify, dict):
        problems.append("replacement_path.site_verify is missing")
    else:
        if site_verify.get("status") != LIVE_PENDING:
            problems.append(
                "replacement site.verify status must be 'live-pending' at this local stage "
                "(no fabricated live evidence)"
            )
        if site_verify.get("evidence") not in (None, "", LIVE_PENDING):
            problems.append(
                "replacement site.verify evidence must be null/live-pending "
                "(no fabricated live evidence)"
            )
        markers = site_verify.get("markers")
        if not isinstance(markers, list) or not set(REQUIRED_MARKERS) <= set(markers):
            problems.append("replacement site.verify markers must name plan, route and locale")
    receipt = replacement.get("release_receipt")
    if not isinstance(receipt, dict):
        problems.append("replacement_path.release_receipt is missing")
    else:
        if receipt.get("status") != LIVE_PENDING:
            problems.append(
                "release receipt status must be 'live-pending' at this local stage "
                "(no fabricated live evidence)"
            )
        if receipt.get("deployed_revision") not in (None, "", LIVE_PENDING):
            problems.append(
                "release receipt deployed_revision must be null/live-pending "
                "(no fabricated live evidence)"
            )
        if receipt.get("evidence") not in (None, "", LIVE_PENDING):
            problems.append(
                "release receipt evidence must be null/live-pending (no fabricated live evidence)"
            )


def _validate_parity_helpers(helpers, problems):
    if not isinstance(helpers, list):
        problems.append("archived_helpers must list merqi-edge and chat-bridge-merqi")
        return
    by_name = {}
    for entry in helpers:
        if isinstance(entry, dict) and isinstance(entry.get("name"), str):
            by_name[entry["name"]] = entry
    for name in ARCHIVED_HELPERS:
        entry = by_name.get(name)
        if entry is None:
            problems.append(f"archived helper '{name}' is missing from the parity checklist")
            continue
        if entry.get("archived") is not True:
            problems.append(f"archived helper '{name}' is not archived")
        if entry.get("live_reference") != LIVE_PENDING:
            problems.append(
                f"archived helper '{name}' live_reference must be {LIVE_PENDING!r} "
                f"(got {entry.get('live_reference')!r})"
            )


def _validate_parity_old_apps(old_apps, problems):
    if not isinstance(old_apps, list):
        problems.append("old_apps must list sales, marketing, growth and twenty")
        return
    by_name = {}
    for entry in old_apps:
        if isinstance(entry, dict) and isinstance(entry.get("name"), str):
            by_name[entry["name"]] = entry
    for name in OLD_APPS:
        entry = by_name.get(name)
        if entry is None:
            problems.append(f"old application '{name}' is missing from the parity checklist")
            continue
        if entry.get("untouched") is not True:
            problems.append(f"old application '{name}' was touched (D4 requires untouched)")
        if not isinstance(entry.get("posture"), str) or not entry["posture"].strip():
            problems.append(f"old application '{name}' posture is missing")


def _validate_parity_act(act, problems):
    if not isinstance(act, dict):
        problems.append("live_retirement_act is missing")
        return
    if act.get("performed") is not False:
        problems.append(
            "live retirement act must not be performed: performed must be false "
            "(no live retirement act this session)"
        )
    if act.get("status") != LIVE_PENDING:
        problems.append(
            f"live retirement act status must be {LIVE_PENDING!r} "
            f"(got {act.get('status')!r}); no live retirement act this session"
        )
    changes = act.get("changes")
    if not isinstance(changes, list) or changes:
        problems.append(
            "live retirement act changes must be empty: no deployment, DNS, tunnel or traffic "
            "change from this repository"
        )


def validate_parity(data, root):
    problems = []
    if not isinstance(data, dict):
        return ["parity checklist is not a JSON object"]
    if data.get("schema") != SCHEMA:
        problems.append(f"parity schema must be {SCHEMA!r} (got {data.get('schema')!r})")
    if data.get("document") != EXPECTED_DOCUMENT:
        problems.append(
            f"parity document must be {EXPECTED_DOCUMENT!r} (got {data.get('document')!r})"
        )
    if data.get("live_status") != LIVE_PENDING:
        problems.append(
            f"parity live_status must be {LIVE_PENDING!r} "
            f"(got {data.get('live_status')!r}); no live state claimed"
        )
    if data.get("retire_site") != "merqi-site":
        problems.append(
            f"parity retire_site must be 'merqi-site' (got {data.get('retire_site')!r})"
        )
    if list(data.get("required_locales") or []) != list(REQUIRED_LOCALES):
        problems.append(
            "parity required_locales must be exactly ar, de, en, es, fr, he, nl, pl"
        )
    _validate_parity_locales(data.get("locales"), problems)
    _validate_parity_replacement(data.get("replacement_path"), problems)
    _validate_parity_helpers(data.get("archived_helpers"), problems)
    _validate_parity_old_apps(data.get("old_apps"), problems)
    _validate_parity_act(data.get("live_retirement_act"), problems)
    problems.extend(scan_manifest_references(root))
    return problems


def evaluate_proposal(proposal, root=None):
    errors = []
    if not isinstance(proposal, dict):
        return ["retirement proposal is not a JSON object"]
    if proposal.get("retire") is not True:
        errors.append("retirement proposal must set retire=true")

    # WVE.6.1 — all eight locales ar, de, en, es, fr, he, nl, pl re-authored.
    raw_locales = proposal.get("locales_re_authored")
    re_authored = []
    if not isinstance(raw_locales, list):
        errors.append(
            "retirement refused: fewer than all eight locales re-authored "
            "(locales_re_authored is missing)"
        )
    else:
        for item in raw_locales:
            code = item.get("code") if isinstance(item, dict) else item
            if not isinstance(code, str):
                errors.append(f"invalid locale entry {item!r}")
                continue
            if code not in REQUIRED_LOCALES:
                errors.append(f"unknown locale {code!r} in retirement proposal")
                continue
            if code in re_authored:
                errors.append(f"duplicate locale {code!r} in retirement proposal")
                continue
            re_authored.append(code)
        missing = [code for code in REQUIRED_LOCALES if code not in re_authored]
        if missing or len(re_authored) != len(REQUIRED_LOCALES):
            errors.append(
                "retirement refused: fewer than all eight locales re-authored "
                f"({len(re_authored)}/8; missing: {', '.join(missing) or 'none'})"
            )

    # WVE.6.2 — replacement path live verify and release receipt before retirement.
    site_verify = proposal.get("site_verify")
    probe_revision = None
    if not isinstance(site_verify, dict):
        errors.append("site.verify live verify evidence is missing or fabricated")
    else:
        if site_verify.get("status") != "green":
            errors.append(
                f"site.verify is not green (got {site_verify.get('status')!r}); retirement refused"
            )
        markers = site_verify.get("markers")
        if not isinstance(markers, list) or not set(REQUIRED_MARKERS) <= set(markers):
            errors.append("site.verify markers missing plan, route or locale")
        evidence = site_verify.get("evidence")
        if not isinstance(evidence, dict):
            errors.append("site.verify live verify evidence is missing or fabricated")
        else:
            if evidence.get("kind") != "live-probe" or evidence.get("result") != "green":
                errors.append(
                    "site.verify live verify evidence is missing or fabricated "
                    "(requires a live-probe with result green)"
                )
            observed_at = evidence.get("observed_at")
            if not isinstance(observed_at, str) or not OBSERVED_RE.match(observed_at):
                errors.append(
                    "site.verify live verify evidence is missing or fabricated "
                    "(observed_at)"
                )
            revision = evidence.get("revision")
            if not isinstance(revision, str) or not REVISION_RE.match(revision):
                errors.append(
                    "site.verify live verify evidence is missing or fabricated (revision)"
                )
            else:
                probe_revision = revision

    receipt = proposal.get("release_receipt")
    receipt_revision = None
    if not isinstance(receipt, dict):
        errors.append("release receipt does not name deployed revision (missing)")
    else:
        if receipt.get("status") != "recorded":
            errors.append(
                "release receipt does not name deployed revision "
                f"(status {receipt.get('status')!r} is not 'recorded')"
            )
        deployed = receipt.get("deployed_revision")
        if not isinstance(deployed, str) or not REVISION_RE.match(deployed):
            errors.append(
                f"release receipt does not name deployed revision (got {deployed!r})"
            )
        else:
            receipt_revision = deployed
        if _placeholder(receipt.get("evidence")):
            errors.append("release receipt evidence is missing or fabricated")
    if (
        probe_revision is not None
        and receipt_revision is not None
        and probe_revision != receipt_revision
    ):
        errors.append(
            "site.verify revision mismatch with release receipt deployed revision "
            f"({probe_revision!r} != {receipt_revision!r})"
        )

    # WVE.6.3 — archived helpers stay archived with no live reference; old apps untouched.
    helpers = proposal.get("archived_helpers")
    if not isinstance(helpers, list):
        errors.append("archived_helpers missing from retirement proposal")
    else:
        by_name = {
            entry.get("name"): entry
            for entry in helpers
            if isinstance(entry, dict) and isinstance(entry.get("name"), str)
        }
        for name in ARCHIVED_HELPERS:
            entry = by_name.get(name)
            if entry is None:
                errors.append(f"archived helper '{name}' is missing from the proposal")
                continue
            if entry.get("archived") is not True:
                errors.append(f"archived helper '{name}' is not archived")
            live_references = entry.get("live_references")
            if isinstance(live_references, bool) or live_references != 0:
                errors.append(
                    f"live reference to archived helper '{name}' remains "
                    f"(live_references={live_references!r})"
                )

    old_apps = proposal.get("old_apps")
    if not isinstance(old_apps, list):
        errors.append("old_apps missing from retirement proposal")
    else:
        by_name = {
            entry.get("name"): entry
            for entry in old_apps
            if isinstance(entry, dict) and isinstance(entry.get("name"), str)
        }
        for name in OLD_APPS:
            entry = by_name.get(name)
            if entry is None:
                errors.append(f"old application '{name}' is missing from the proposal")
                continue
            if entry.get("touched") is not False:
                errors.append(f"old application '{name}' was touched (D4 requires untouched)")

    # WVE.6.4 — this local guard performs no live retirement act.
    act = proposal.get("live_retirement_act")
    if not isinstance(act, dict):
        errors.append("live_retirement_act missing; no live retirement act may be claimed")
    else:
        if act.get("performed") is not False:
            errors.append(
                "no live retirement act may be performed or claimed from this local guard"
            )
        status = act.get("status")
        if status not in (None, LIVE_PENDING):
            errors.append(
                f"live retirement act status must be {LIVE_PENDING!r} (got {status!r}); "
                "no live retirement act may be performed or claimed"
            )
    live_status = proposal.get("live_status")
    if live_status not in (None, LIVE_PENDING):
        errors.append(
            f"proposal live_status must remain {LIVE_PENDING!r} (got {live_status!r})"
        )
    if root is not None:
        errors.extend(scan_manifest_references(root))
    return errors


def _load_json(path, label):
    try:
        return json.loads(Path(path).read_text(encoding="utf-8"))
    except OSError as error:
        print(f"FAIL: {label} is unreadable: {error}")
        return None
    except json.JSONDecodeError as error:
        print(f"FAIL: {label} is not valid JSON: {error}")
        return None


def main(argv=None):
    parser = argparse.ArgumentParser(description=__doc__.splitlines()[0])
    parser.add_argument("--root", default=str(Path(__file__).resolve().parent.parent))
    parser.add_argument("--parity", default=None)
    parser.add_argument("--check", action="store_true")
    parser.add_argument("--propose", metavar="PROPOSAL_JSON", default=None)
    args = parser.parse_args(argv)
    if args.propose and args.check:
        parser.error("choose --check or --propose, not both")
    root = Path(args.root).resolve()
    parity_path = (
        Path(args.parity).resolve()
        if args.parity
        else root / "docs/plans/merqi/wave-e/u7-retirement-parity.json"
    )

    if args.propose:
        proposal = _load_json(args.propose, "retirement proposal")
        if proposal is None:
            return 1
        errors = evaluate_proposal(proposal, root=root)
        if errors:
            for error in errors:
                print(f"FAIL: {error}")
            print("FAIL: U7 retirement proposal refused")
            return 1
        revision = proposal["release_receipt"]["deployed_revision"]
        print(
            "ok: U7 retirement proposal accepted locally: all eight locales re-authored; "
            f"replacement site.verify green on plan/route/locale markers with live-probe "
            f"evidence; release receipt names deployed revision {revision}; archived helpers "
            "archived with no live reference; old apps sales, marketing, growth, twenty "
            "untouched (D4); no live retirement act performed"
        )
        return 0

    parity = _load_json(parity_path, "parity checklist")
    if parity is None:
        return 1
    problems = validate_parity(parity, root)
    if problems:
        for problem in problems:
            print(f"FAIL: {problem}")
        print("FAIL: U7 retirement parity checklist refused")
        return 1
    re_authored = [
        entry["code"]
        for entry in parity["locales"]
        if isinstance(entry, dict) and entry.get("re_authored") is True
    ]
    missing = [code for code in REQUIRED_LOCALES if code not in re_authored]
    if missing:
        refusal = (
            "retirement refused: fewer than all eight locales re-authored "
            f"({len(re_authored)}/8; missing: {', '.join(missing)})"
        )
    else:
        refusal = (
            "retirement refused: all eight locales re-authored but replacement-path live "
            "verify and release receipt remain live-pending"
        )
    print(
        f"ok: U7 retire-parity live-pending; {refusal}; replacement site.verify and release "
        "receipt live-pending; archived helpers merqi-edge, chat-bridge-merqi archived with "
        "no live reference; old apps sales, marketing, growth, twenty untouched (D4); no live "
        "retirement act; no deployment, DNS, tunnel or traffic change from this repository"
    )
    return 0


if __name__ == "__main__":
    sys.exit(main())
