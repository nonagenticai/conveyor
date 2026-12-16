#!/usr/bin/env python3
"""Contract-derived absence probe for UNIMPLEMENTED scenarios (#2675).

Usage:
  python3 scripts/proof/absence.py <verify>
  python3 scripts/proof/absence.py --all

For a contract whose action family is absent from `docs/design/data/actions.json`, the probe
checks that no listed action exists, no literal for it appears in the shipped crate sources,
and the scenario's named verification test file does not exist. For a partially implemented
surface (`publish.start`/`publish.status` for AS-40 page publishing; `architecture.contracts_request`
for svc-06.3 metadata), the probe checks the contract's required fields/surface are absent from
the handler input/output structs and the store branch.

Exit 0 with `ABSENT <verify>:` when the absence reproduces; exit 1 with `PRESENT/STALE
<verify>:` when the missing capability now exists (so the classification must be re-audited).
"""

from __future__ import annotations

import json
import re
import sys
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]
CONTRACTS = ROOT / "proof/contracts/contracts.json"
ACTIONS = json.loads((ROOT / "docs/design/data/actions.json").read_text(encoding="utf-8"))["actions"]
SRC_DIRS = ("crates/actions/src", "crates/store/src", "crates/api/src", "crates/domain/src")
PUBLISH = ROOT / "crates/actions/src/publish.rs"
PUBLISH_TEST = ROOT / "crates/api/tests/publish_action.rs"
ARCH_ACTION = ROOT / "crates/actions/src/architecture.rs"
ARCH_STORE = ROOT / "crates/store/src/architecture.rs"
ARCH_TEST = ROOT / "crates/actions/tests/architecture_contracts.rs"


def load_contracts() -> dict[str, dict]:
    if not CONTRACTS.is_file():
        return {}
    document = json.loads(CONTRACTS.read_text(encoding="utf-8"))
    return {contract["verify"]: contract for contract in document.get("contracts", [])}


def contract_actions(contract: dict) -> list[str]:
    actions = contract.get("actions")
    if isinstance(actions, list) and actions:
        return [str(action) for action in actions]
    action = contract.get("action")
    return [str(action)] if action else []


def source_files() -> list[Path]:
    found: list[Path] = []
    for directory in SRC_DIRS:
        found.extend(sorted((ROOT / directory).rglob("*.rs")))
    return found


def action_literals(names: list[str]) -> list[str]:
    hits: list[str] = []
    if not names:
        return hits
    pattern = re.compile(r'"(?:' + "|".join(re.escape(name) for name in names) + r')"')
    for path in source_files():
        for line_no, line in enumerate(path.read_text(encoding="utf-8", errors="ignore").splitlines(), 1):
            if pattern.search(line):
                hits.append(f"{path.relative_to(ROOT)}:{line_no}: {line.strip()[:120]}")
    return hits


def named_test_file(contract: dict) -> str | None:
    verification = contract.get("verification", "")
    match = re.search(r"`?([A-Za-z0-9_./-]+/tests/[A-Za-z0-9_./-]+\.rs)", verification)
    return match.group(1) if match else None


def block(text: str, marker: str, delimiter: str) -> str:
    start = text.index(marker)
    end = text.index(delimiter, start)
    return text[start:end]


def check_absent_actions(verify: str, contract: dict) -> tuple[int, list[str]]:
    actions = contract_actions(contract)
    problems: list[str] = []
    present = sorted(name for name in ACTIONS if name in actions)
    if present:
        problems.append(f"actions present in actions.json: {present}")
    literals = action_literals(actions)
    if literals:
        problems.append("action literals in source: " + "; ".join(literals[:5]))
    test_file = named_test_file(contract)
    if test_file and (ROOT / test_file).exists():
        problems.append(f"verification test exists: {test_file}")
    if problems:
        print(f"PRESENT/STALE {verify}: " + " | ".join(problems))
        return 1, problems
    print(
        f"ABSENT {verify}: no action in {actions} exists in docs/design/data/actions.json or "
        f"crates source; verification test {test_file or '(none named)'} does not exist"
    )
    return 0, []


def publish_checks(verify: str, contract: dict) -> tuple[int, list[str]]:
    publish = PUBLISH.read_text(encoding="utf-8")
    test = PUBLISH_TEST.read_text(encoding="utf-8")
    problems: list[str] = []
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
            re.search(
                r"prior_version|previous_version|published_versions|retrieve_version",
                publish,
                re.IGNORECASE,
            )
            is not None
        )
    else:
        raise KeyError(verify)
    if extra:
        problems.append("criterion-specific implementation found")

    if problems:
        print(f"PRESENT/STALE {verify}: " + " | ".join(problems))
        return 1, problems
    print(
        f"ABSENT {verify}: publish.start/publish.status implement design-pack repository "
        f"publishing only ({clause})"
    )
    return 0, []


def contract_metadata_check(verify: str, contract: dict) -> tuple[int, list[str]]:
    action = ARCH_ACTION.read_text(encoding="utf-8")
    store = ARCH_STORE.read_text(encoding="utf-8")
    test = ARCH_TEST.read_text(encoding="utf-8")
    struct = block(action, "pub struct ContractRequestIn {", "\n}")
    tx = block(store, "pub async fn request_contract_tx(", "\n}\n")
    contract_text = json.dumps(contract)
    fields = [
        field for field in ("purpose", "scope", "review_date") if field in contract_text
    ]
    if not fields:
        fields = ["purpose", "scope", "review_date"]
    problems: list[str] = []
    for field in (*fields, "review_at"):
        if field in struct:
            problems.append(f"ContractRequestIn now has `{field}`")
    for token in (*fields, "review_at", "422"):
        if token in tx:
            problems.append(f"request_contract_tx mentions `{token}`")
    if "contracts_request" in test:
        problems.append("architecture_contracts.rs now invokes contracts_request")
    if problems:
        print(f"PRESENT/STALE {verify}: " + " | ".join(problems))
        return 1, problems
    print(
        f"ABSENT {verify}: ContractRequestIn has no {'/'.join(fields)} fields and "
        "request_contract_tx has no metadata validation or 422 refusal"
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

def check_one(verify: str, contract: dict | None) -> tuple[int, list[str]]:
    if verify == "svc-31.4":
        return lead_consent_absent(verify)
    if contract is None:
        print(f"PRESENT/STALE {verify}: no compiled contract to derive absence from")
        return 1, ["no contract"]
    actions = contract_actions(contract)
    if any(action.startswith("publish.") for action in actions):
        return publish_checks(verify, contract)
    if "architecture.contracts_request" in actions:
        return contract_metadata_check(verify, contract)
    return check_absent_actions(verify, contract)


def main(argv: list[str]) -> int:
    contracts = load_contracts()
    if len(argv) == 2 and argv[1] == "--all":
        evidence_path = ROOT / "proof/classification/evidence.json"
        evidence = json.loads(evidence_path.read_text(encoding="utf-8"))
        verifies = sorted(evidence.get("unimplemented", {}))
    elif len(argv) == 2:
        verifies = [argv[1]]
    else:
        print(__doc__, file=sys.stderr)
        return 2
    rc = 0
    for verify in verifies:
        code, _ = check_one(verify, contracts.get(verify))
        if code != 0:
            rc = 1
    return rc


if __name__ == "__main__":
    raise SystemExit(main(sys.argv))
