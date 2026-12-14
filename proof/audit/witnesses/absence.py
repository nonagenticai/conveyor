#!/usr/bin/env python3
"""Reproducible absence checks for the UNIMPLEMENTED scenarios (#2581).

Usage: python3 proof/audit/witnesses/absence.py svc-31.1

Each check asserts, from the shipped tree at the lane head, that the scenario's Then/And
clause has no implementation: the action family is absent from
`docs/design/data/actions.json` and the action source, and/or the named Verification test or
handler field/branch is absent. Exit 0 with an `ABSENT <verify>:` line when the absence
reproduces; exit 1 when the named thing now exists (so the verdict must be re-audited).
"""

from __future__ import annotations

import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[3]
ACTIONS = json.loads((ROOT / "docs" / "design" / "data" / "actions.json").read_text(encoding="utf-8"))["actions"]
SRC_DIRS = ("crates/actions/src", "crates/store/src", "crates/api/src", "crates/domain/src")
PUBLISH = ROOT / "crates" / "actions" / "src" / "publish.rs"
PUBLISH_TEST = ROOT / "crates" / "api" / "tests" / "publish_action.rs"
ARCH_ACTION = ROOT / "crates" / "actions" / "src" / "architecture.rs"
ARCH_STORE = ROOT / "crates" / "store" / "src" / "architecture.rs"
ARCH_TEST = ROOT / "crates" / "actions" / "tests" / "architecture_contracts.rs"


def source_files() -> list[Path]:
    found: list[Path] = []
    for directory in SRC_DIRS:
        found.extend(sorted((ROOT / directory).rglob("*.rs")))
    return found


def action_literals(prefixes: tuple[str, ...]) -> list[str]:
    hits: list[str] = []
    # Match a concrete action name (`lead.capture`), not a capability glob pattern such as
    # `"sales.*"` / `"campaign.*"` in crates/store/src/provisioning.rs.
    pattern = re.compile(r'"(?:' + "|".join(re.escape(p) for p in prefixes) + r')[A-Za-z0-9_]')
    for path in source_files():
        for line_no, line in enumerate(path.read_text(encoding="utf-8", errors="ignore").splitlines(), 1):
            if pattern.search(line):
                hits.append(f"{path.relative_to(ROOT)}:{line_no}: {line.strip()[:120]}")
    return hits


def family_absent(verify: str, prefixes: tuple[str, ...], test_file: str, clause: str) -> tuple[int, list[str]]:
    problems: list[str] = []
    present_actions = [name for name in ACTIONS if any(name.startswith(p) for p in prefixes)]
    if present_actions:
        problems.append(f"actions present in actions.json: {present_actions}")
    literals = action_literals(prefixes)
    if literals:
        problems.append("action literals in source: " + "; ".join(literals[:5]))
    test_path = ROOT / test_file
    if test_path.exists():
        problems.append(f"verification test exists: {test_file}")
    if problems:
        print(f"PRESENT/STALE {verify}: " + " | ".join(problems))
        return 1, problems
    print(
        f"ABSENT {verify}: no action in {prefixes} exists in docs/design/data/actions.json or "
        f"crates source; {test_file} does not exist ({clause})"
    )
    return 0, []


def block(text: str, marker: str, delimiter: str) -> str:
    start = text.index(marker)
    end = text.index(delimiter, start)
    return text[start:end]


def publish_checks(verify: str) -> tuple[int, list[str]]:
    publish = PUBLISH.read_text(encoding="utf-8")
    test = PUBLISH_TEST.read_text(encoding="utf-8")
    problems: list[str] = []

    # publish.start/publish.status are the #70 design-pack repository publish, not AS-40's
    # page-spec/harness publication: no page spec, review gate, served revision or versions.
    start_in = block(publish, "pub struct PublishStartIn {", "\n}")
    start_out = block(publish, "pub struct PublishStartOut {", "\n}")
    status_out = block(publish, "pub struct PublishStatusOut {", "\n}")
    if "repository_id" not in start_in or "page_spec" in start_in:
        problems.append("PublishStartIn changed")
    if not all(field in start_out for field in ("job_id", "state", "already_running")):
        problems.append("PublishStartOut changed")
    if re.search(r"served|revision|version", status_out, re.IGNORECASE):
        problems.append("PublishStatusOut now names a served revision/version")
    if re.search(r"page_spec|content_review|harness", publish, re.IGNORECASE):
        problems.append("publish.rs mentions page-spec/review/harness publication")

    if verify == "svc-40.1":
        clause = "no page-spec input, review gate or served-revision output exists"
        extra = re.search(r"page_spec|served_revision|publish_version", publish, re.IGNORECASE)
    elif verify == "svc-40.2":
        clause = "no review-approval check or 409 refusal for an unreviewed page spec exists"
        extra = re.search(r'"review"|review_approved|409', publish)
    elif verify == "svc-40.3":
        clause = "the named harness-failure test does not exist and no harness is implemented"
        extra = (
            re.search(r"a_harness_failure_is_reported_not_half_published", test) is not None
            or re.search(r"harness", publish, re.IGNORECASE) is not None
        )
    elif verify == "svc-40.4":
        clause = "no prior-version store or retrieval exists; status reads the latest job only"
        extra = (
            re.search(r"prior_version|previous_version|published_versions|retrieve_version", publish, re.IGNORECASE)
            is not None
        )
    else:
        raise KeyError(verify)
    if extra:
        problems.append("criterion-specific implementation found")

    if problems:
        print(f"PRESENT/STALE {verify}: " + " | ".join(problems))
        return 1, problems
    if verify == "svc-40.3":
        note = "the named harness-failure test is absent"
    else:
        note = (
            "the named Verification file crates/api/tests/publish_action.rs exists but tests "
            "design-pack repository publishing only"
        )
    print(
        f"ABSENT {verify}: publish.start/publish.status implement design-pack repository "
        f"publishing only ({clause}); {note}"
    )
    return 0, []


def contract_metadata_check(verify: str) -> tuple[int, list[str]]:
    action = ARCH_ACTION.read_text(encoding="utf-8")
    store = ARCH_STORE.read_text(encoding="utf-8")
    test = ARCH_TEST.read_text(encoding="utf-8")
    struct = block(action, "pub struct ContractRequestIn {", "\n}")
    tx = block(store, "pub async fn request_contract_tx(", "\n}\n")
    problems: list[str] = []
    for field in ("purpose", "scope", "review_date", "review_at"):
        if field in struct:
            problems.append(f"ContractRequestIn now has `{field}`")
    for token in ("purpose", "scope", "review_date", "review_at", "422"):
        if token in tx:
            problems.append(f"request_contract_tx mentions `{token}`")
    if "contracts_request" in test:
        problems.append("architecture_contracts.rs now invokes contracts_request")
    if problems:
        print(f"PRESENT/STALE {verify}: " + " | ".join(problems))
        return 1, problems
    print(
        f"ABSENT {verify}: ContractRequestIn has no purpose/scope/review_date fields and "
        "request_contract_tx has no metadata validation or 422 refusal; "
        "architecture_contracts.rs never invokes contracts_request"
    )
    return 0, []


def lead_consent_absent(verify: str) -> tuple[int, list[str]]:
    lead = (ROOT / "crates" / "actions" / "src" / "lead.rs").read_text(encoding="utf-8")
    problems: list[str] = []
    if re.search(r"\bconsent\b", lead, re.IGNORECASE):
        problems.append("lead.rs now mentions consent")
    outbound = [name for name in ACTIONS if name.startswith("lead.") and name != "lead.capture"]
    if outbound:
        problems.append(f"other lead.* actions present: {outbound}")
    test_file = "crates/actions/tests/campaign_lead.rs"
    if (ROOT / test_file).exists():
        problems.append(f"verification test exists: {test_file}")
    if problems:
        print(f"PRESENT/STALE {verify}: " + " | ".join(problems))
        return 1, problems
    print(
        f"ABSENT {verify}: lead.capture has no consent model or outbound-step refusal; "
        f"{test_file} does not exist"
    )
    return 0, []


CHECKS = {
    "svc-06.3": lambda v: contract_metadata_check(v),
    "svc-31.1": lambda v: family_absent(
        v, ("campaign.",), "crates/actions/tests/campaign_lead.rs",
        "no campaign.* action to write the campaign row or campaign_lead.rs test",
    ),
    "svc-31.3": lambda v: family_absent(
        v, ("campaign.",), "crates/actions/tests/campaign_lead.rs",
        "no campaign.* action or campaign contract lookup/missing-contract error",
    ),
    "svc-31.4": lambda v: lead_consent_absent(v),
    "svc-33.1": lambda v: family_absent(
        v, ("sales.",), "crates/actions/tests/sales_lead_order.rs",
        "no sales.* advance action or sales_lead_order.rs test",
    ),
    "svc-33.2": lambda v: family_absent(
        v, ("sales.",), "crates/actions/tests/sales_lead_order.rs",
        "no sales qualification refusal",
    ),
    "svc-33.3": lambda v: family_absent(
        v, ("sales.",), "crates/actions/tests/sales_lead_order.rs",
        "no sales approval action carrying the self-approval refusal",
    ),
    "svc-33.4": lambda v: family_absent(
        v, ("sales.",), "crates/actions/tests/sales_lead_order.rs",
        "no sales procedure missing-procedure error",
    ),
    "svc-40.1": lambda v: publish_checks(v),
    "svc-40.2": lambda v: publish_checks(v),
    "svc-40.3": lambda v: publish_checks(v),
    "svc-40.4": lambda v: publish_checks(v),
}


def main(argv: list[str]) -> int:
    if len(argv) != 2 or argv[1] not in CHECKS:
        print("usage: absence.py <" + "|".join(sorted(CHECKS)) + ">", file=sys.stderr)
        return 2
    verify = argv[1]
    status, _ = CHECKS[verify](verify)
    return status


if __name__ == "__main__":
    sys.exit(main(sys.argv))
