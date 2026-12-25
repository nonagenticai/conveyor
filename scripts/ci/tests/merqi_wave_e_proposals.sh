#!/usr/bin/env bash
# Wave E.3 (WP-M1) — sales proposals, pricing bases and contracts local build-out
# (owner lifted ruling 26 on 2026-12-22, local only).
#
# Run from anywhere in the repository:
#   bash scripts/ci/tests/merqi_wave_e_proposals.sh WVE.3.1
#   bash scripts/ci/tests/merqi_wave_e_proposals.sh WVE.3.2
#   bash scripts/ci/tests/merqi_wave_e_proposals.sh WVE.3.3
#   bash scripts/ci/tests/merqi_wave_e_proposals.sh WVE.3    # runs every WVE.3.* scenario
#   bash scripts/ci/tests/merqi_wave_e_proposals.sh          # runs every scenario
#
# Reads committed source and docs only: no network, no clock, no database, no cargo compile.
# Each scenario prints one `ok: WVE.3.<n> ...` / `FAIL: WVE.3.<n> ...` line and exits non-zero
# on failure; unknown scenario exits 2.
#
# @verify=WVE.3.1 a sales proposal cites only person-approved strategy claims: proposal.create
#                 enforces the strategy.claim_use contract (gate strategy.claim.approve, target
#                 strategy_claim/<id>) and refuses an unapproved claim 409 claim_unapproved with
#                 no row written; the proposal is stored as a versioned governed document
#                 (document + revision); migration 0253 creates sales_proposal,
#                 sales_proposal_claim and sales_proposal_line with RLS; tests cover WVE.3.1.
# @verify=WVE.3.2 pricing is recorded from an approved pricing-basis governed document and
#                 version: pricing.basis_create accepts only an active, published governed
#                 document carrying a person-approved documents.publish gate and pins its
#                 document id + version; proposal lines reference the basis and its governed
#                 document version; an unapproved or stale basis is refused
#                 pricing_basis_unapproved; pricing.* exists locally (owner ruling 2026-12-22);
#                 tests cover WVE.3.2.
# @verify=WVE.3.3 a contract step is a governed document behind a person approval:
#                 contract.create stores the governed document and revision; contract.submit
#                 opens a contract.approve gate for contract/<id> through the approval store;
#                 approvals.decide refuses the requester and machine decisions; no electronic
#                 signature is claimed (e_signature_claimed pinned false); proposal.submit and
#                 contract.send honour approvals.*; proposal.send/contract.send go through
#                 email.send and refuse a suppressed address 422 recipient_suppressed before any
#                 send row; cross-tenant reads answer 404 and RLS hides rows; tests cover
#                 WVE.3.3.
#
# Exit codes: 0 pass, 1 check failed, 2 usage / unsupported scenario.
set -euo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
cd "$ROOT"

scenario="${1:-}"

run_check() {
  local tag="$1"
  if ! python3 -I - "$ROOT" "$tag" <<'PY'
import copy
import json
import re
import sys
from pathlib import Path

ROOT = Path(sys.argv[1])
TAG = sys.argv[2]

DOC_REL = "docs/plans/merqi/wave-e/proposals-pricing-contracts.md"
MIG_REL = "migrations/0253_proposals_pricing_contracts.sql"
STORE_REL = "crates/store/src/proposals.rs"
ACTIONS_REL = "crates/actions/src/proposals.rs"
TESTS_REL = "crates/actions/tests/proposals_pricing_contracts.rs"
M3_DOC_REL = "docs/plans/merqi/M3/acceptance/proposal-contract.md"
M3_ARCH_REL = "docs/plans/merqi/M3/architecture-design.md"
ACTIONS_JSON = "docs/design/data/actions.json"
HARNESS_REL = "scripts/ci/tests/merqi_wave_e_proposals.sh"

TABLES = [
    "pricing_basis",
    "sales_proposal",
    "sales_proposal_claim",
    "sales_proposal_line",
    "sales_contract",
]

ACTIONS = [
    "pricing.basis_create",
    "pricing.basis_get",
    "pricing.basis_list",
    "proposal.create",
    "proposal.get",
    "proposal.list",
    "proposal.submit",
    "proposal.send",
    "contract.create",
    "contract.get",
    "contract.list",
    "contract.submit",
    "contract.send",
]

SCENARIO_IDS = ["WVE.3.1", "WVE.3.2", "WVE.3.3"]

FORBIDDEN_LIVE = [
    (re.compile(r"(?i)live[_ ]?(?:status|run|acceptance)\s*[:=]\s*(?:done|complete|completed|passed|green|achieved)\b"),
     "live status claimed done"),
    (re.compile(r"(?i)\bclaimed\s*[:=]\s*true\b"), "live claimed true"),
    (re.compile(r"(?i)\bwave e\b[^.\n]{0,40}\b(?:is|was)\s+(?:done|complete|completed)\b"),
     "wave E claimed done"),
    (re.compile(r"(?i)\bno live-pending\b"), "live-pending dropped"),
    (re.compile(r"(?i)\bstatus\s*[:=]\s*`?(?:done|complete|completed|shipped|delivered)\b"),
     "status claimed done"),
]

ACTION_RE = re.compile(r"^[a-z][a-z0-9_]*\.[a-z][a-z0-9_]*$")

def fail_and_exit(messages):
    for message in messages:
        print(f"FAIL: {TAG} {message}")
    raise SystemExit(1)

def read_file(rel, errors):
    try:
        return (ROOT / rel).read_text(encoding="utf-8")
    except OSError as exc:
        errors.append(f"{rel} is unreadable: {exc}")
        return ""

def load_actions_json(errors):
    raw = read_file(ACTIONS_JSON, errors)
    if not raw:
        return set()
    try:
        data = json.loads(raw)
    except json.JSONDecodeError as exc:
        errors.append(f"{ACTIONS_JSON} is not valid JSON: {exc}")
        return set()
    entries = data.get("actions") if isinstance(data, dict) else data
    names = set()
    for entry in entries if isinstance(entries, list) else []:
        name = entry.get("name") if isinstance(entry, dict) else entry
        if isinstance(name, str):
            names.add(name)
    if not names:
        errors.append(f"{ACTIONS_JSON} names no actions")
    return names

def split_sections(text):
    sections = {}
    current = None
    buf = []
    for line in text.splitlines():
        if line.startswith("## "):
            if current is not None:
                sections[current] = "\n".join(buf)
            current = line.strip()
            buf = []
        elif current is not None:
            buf.append(line)
    if current is not None:
        sections[current] = "\n".join(buf)
    return sections

def frontmatter(text):
    if not text.startswith("---\n"):
        return None
    end = text.find("\n---\n", 4)
    if end < 0:
        return None
    fm = {}
    for line in text[4:end].splitlines():
        if not line.strip() or line.lstrip().startswith("#") or ":" not in line:
            continue
        key, value = line.split(":", 1)
        fm[key.strip()] = value.strip()
    return fm

def check_gherkin(rel, section, problems, require_ids):
    blocks = re.findall(r"```gherkin\s*\n(.*?)```", section, re.S)
    if not blocks:
        problems.append(f"{rel}: no gherkin block in '## Acceptance criteria'")
        return
    seen = []
    for block in blocks:
        lines = block.splitlines()
        for idx, line in enumerate(lines):
            m = re.match(r"^\s*Scenario(?:\s+Outline)?:\s*(.+?)\s*$", line)
            if not m:
                continue
            name = m.group(1)
            prev = ""
            for back in range(idx - 1, -1, -1):
                if lines[back].strip():
                    prev = lines[back].strip()
                    break
            tag_m = re.match(r"^@verify=(WVE\.3\.[0-9]+)$", prev)
            if not tag_m:
                problems.append(f"{rel}: Scenario {name!r} has no @verify=WVE.3.<n> tag")
                continue
            tag = tag_m.group(1)
            seen.append(tag)
            body_lines = []
            for nxt in range(idx + 1, len(lines)):
                if re.match(r"^\s*(?:@verify=|Scenario(?:\s+Outline)?:)", lines[nxt]):
                    break
                body_lines.append(lines[nxt])
            body = "\n".join(body_lines)
            for keyword in ("Given", "When", "Then"):
                if not re.search(rf"(?im)^\s*{keyword}\b", body):
                    problems.append(f"{rel}: Scenario {name!r} is missing a {keyword} step")
    for needed in require_ids:
        if needed not in seen:
            problems.append(f"{rel}: missing @verify scenario {needed}")
    if len(seen) != len(set(seen)):
        problems.append(f"{rel}: duplicate @verify ids")

def doc_problems(text, actions=None):
    rel = DOC_REL
    problems = []
    if not text or not text.strip():
        return [f"{rel}: missing or empty"]
    fm = frontmatter(text)
    if fm is None:
        problems.append(f"{rel}: missing frontmatter")
    else:
        expected = {
            "document": "merqi/wave-e/proposals-pricing-contracts",
            "status": "draft",
            "owner": "solution-architect",
            "reviewer": "SRO",
            "review_date": "2027-01-15",
            "live_status": "live-pending",
        }
        for key, value in expected.items():
            if fm.get(key) != value:
                problems.append(f"{rel}: frontmatter {key} must be {value!r} (got {fm.get(key)!r})")
    sections = split_sections(text)
    required = [
        "## Ruling 26 status",
        "## What exists at HEAD",
        "## What is absent or designed",
        "## Local definition",
        "## Acceptance criteria",
        "## Dependencies and blockers",
        "## Live-pending",
        "## Non-claims",
        "## Local implementation status",
        "## Delivery item (BDD)",
    ]
    for heading in required:
        if heading not in sections or not sections[heading].strip():
            problems.append(f"{rel}: missing or empty section {heading!r}")
    ruling = " ".join(sections.get("## Ruling 26 status", "").lower().split())
    for token in ("2026-12-22", "ruling 26", "local", "no live writes", "live-pending"):
        if token not in ruling:
            problems.append(f"{rel}: '## Ruling 26 status' missing {token!r}")
    check_gherkin(rel, sections.get("## Acceptance criteria", ""), problems, SCENARIO_IDS)
    acceptance = sections.get("## Acceptance criteria", "")
    if "scripts/ci/tests/merqi_wave_e_definitions.sh" not in acceptance:
        problems.append(f"{rel}: acceptance block does not name the Wave E definitions harness")
    if "scripts/ci/tests/merqi_wave_e_proposals.sh" not in acceptance:
        problems.append(f"{rel}: acceptance block does not name the proposals harness")
    if "no pricing.*" in text.lower():
        problems.append(f"{rel}: still claims no pricing.* action exists; WVE.3.2 must record pricing.* locally")
    deps = " ".join(sections.get("## Dependencies and blockers", "").lower().split())
    for token in ("M3", "M2", "M8", "documents.", "approvals.", "ruling 26", "#3164"):
        if token.lower() not in deps:
            problems.append(f"{rel}: '## Dependencies and blockers' missing {token!r}")
    live = " ".join(sections.get("## Live-pending", "").lower().split())
    if "live-pending" not in live:
        problems.append(f"{rel}: '## Live-pending' does not state live-pending")
    if "no live state claimed" not in live:
        problems.append(f"{rel}: '## Live-pending' does not state no live state claimed")
    nonclaims = sections.get("## Non-claims", "")
    bullets = [ln for ln in nonclaims.splitlines() if ln.strip().startswith("- ")]
    if len(bullets) < 2:
        problems.append(f"{rel}: '## Non-claims' needs at least two explicit non-claims")
    if not re.search(r"(?i)\b(?:not|no)\b", nonclaims):
        problems.append(f"{rel}: '## Non-claims' must state a negative non-claim")
    impl = sections.get("## Local implementation status", "")
    for token in (
        MIG_REL,
        STORE_REL,
        ACTIONS_REL,
        TESTS_REL,
        HARNESS_REL,
        "0253",
        "pending",
        "pricing.basis_create",
        "proposal.create",
        "contract.submit",
        "e_signature_claimed",
        "email_suppression",
    ):
        if token not in impl:
            problems.append(f"{rel}: '## Local implementation status' missing {token!r}")
    delivery = sections.get("## Delivery item (BDD)", "")
    for token in ("As a ", "INVEST", "Definition of Done", "WVE.3.1", "WVE.3.3"):
        if token not in delivery:
            problems.append(f"{rel}: '## Delivery item (BDD)' missing {token!r}")
    exists = sections.get("## What exists at HEAD", "")
    if actions is not None:
        for raw in re.findall(r"`([^`\n]+)`", exists):
            token = raw.strip().rstrip(".,;:)")
            if token.startswith(("docs/", "crates/", "apps/", "migrations/", "scripts/", "seed/", "acceptance/")):
                base = token.split("::", 1)[0]
                base = re.sub(r":\d+(?:-\d+)?$", "", base)
                if base and not (ROOT / base).exists():
                    problems.append(f"{rel}: cited path does not exist: {base}")
            elif ACTION_RE.match(token) and token not in actions:
                problems.append(f"{rel}: action token {token!r} is not in {ACTIONS_JSON} (invented shipped capability)")
    for pattern, label in FORBIDDEN_LIVE:
        if pattern.search(text):
            problems.append(f"{rel}: forbidden live claim ({label})")
    return problems

def m3_problems(texts):
    problems = []
    doc = texts.get(M3_DOC_REL, "")
    if not doc.strip():
        problems.append(f"{M3_DOC_REL}: missing or empty")
    else:
        for token in ("0253", "crates/actions/src/proposals.rs", "crates/store/src/proposals.rs", "live-pending", "2026-12-22"):
            if token not in doc:
                problems.append(f"{M3_DOC_REL}: missing local build-out token {token!r}")
        if "There is no `proposal.*` or `contract.*` action" in doc:
            problems.append(f"{M3_DOC_REL}: still claims no proposal.*/contract.* action exists")
        for pattern, label in FORBIDDEN_LIVE:
            if pattern.search(doc):
                problems.append(f"{M3_DOC_REL}: forbidden live claim ({label})")
    arch = texts.get(M3_ARCH_REL, "")
    if not arch.strip():
        problems.append(f"{M3_ARCH_REL}: missing or empty")
    else:
        for token in ("0253", "live-pending"):
            if token not in arch:
                problems.append(f"{M3_ARCH_REL}: missing local build-out token {token!r}")
        for pattern, label in FORBIDDEN_LIVE:
            if pattern.search(arch):
                problems.append(f"{M3_ARCH_REL}: forbidden live claim ({label})")
    return problems

def migration_problems(text):
    rel = MIG_REL
    problems = []
    if not text or not text.strip():
        return [f"{rel}: missing or empty"]
    for table in TABLES:
        if not re.search(rf"CREATE TABLE\s+{re.escape(table)}\s*\(", text):
            problems.append(f"{rel}: missing CREATE TABLE {table}")
        if f"ALTER TABLE {table} ENABLE ROW LEVEL SECURITY;" not in text:
            problems.append(f"{rel}: {table} lacks ENABLE ROW LEVEL SECURITY")
        if f"ALTER TABLE {table} FORCE ROW LEVEL SECURITY;" not in text:
            problems.append(f"{rel}: {table} lacks FORCE ROW LEVEL SECURITY")
        if f"CREATE POLICY tenant_isolation ON {table} FOR ALL" not in text:
            problems.append(f"{rel}: {table} lacks the tenant_isolation policy")
    for needle in (
        "UNIQUE (tenant_id, document_id, document_version)",
        "CHECK (e_signature_claimed = false)",
        "status <> 'approved'",
        "CHECK (line_total_cents = quantity::bigint * unit_amount_cents)",
        "REFERENCES strategy_claim (id)",
        "REFERENCES pricing_basis (tenant_id, id)",
        "REFERENCES sales_proposal (tenant_id, id)",
        "REFERENCES opportunity (tenant_id, id)",
        "REFERENCES tenant (id) ON DELETE CASCADE",
        "approval_id      uuid",
        "e_signature_claimed boolean NOT NULL DEFAULT false",
    ):
        if needle not in text:
            problems.append(f"{rel}: missing {needle!r}")
    if len(re.findall(r"FOREIGN KEY", text)) < 20:
        problems.append(f"{rel}: too few FOREIGN KEY constraints")
    if re.search(r"(?i)\bDROP\s+TABLE\b", text):
        problems.append(f"{rel}: forward-only migration must not DROP TABLE")
    if re.search(r"(?im)^\s*(GRANT|REVOKE)\b", text):
        problems.append(f"{rel}: migration must not GRANT/REVOKE (grants-runtime.sql does)")
    return problems

def store_problems(text):
    rel = STORE_REL
    problems = []
    if not text or not text.strip():
        return [f"{rel}: missing or empty"]
    for needle in (
        '#![forbid(unsafe_code)]',
        "pub async fn insert_pricing_basis_tx",
        "pub async fn get_pricing_basis_tx",
        "pub async fn list_pricing_bases_tx",
        "pub async fn insert_proposal_tx",
        "pub async fn get_proposal_tx",
        "pub async fn list_proposals_tx",
        "pub async fn insert_proposal_claim_tx",
        "pub async fn insert_proposal_line_tx",
        "pub async fn update_proposal_submitted_tx",
        "pub async fn mark_proposal_sent_tx",
        "pub async fn insert_contract_tx",
        "pub async fn get_contract_tx",
        "pub async fn list_contracts_tx",
        "pub async fn update_contract_submitted_tx",
        "pub async fn mark_contract_sent_tx",
        "pricing_basis",
        "sales_proposal",
        "sales_contract",
    ):
        if needle not in text:
            problems.append(f"{rel}: missing {needle!r}")
    if text.count("tenant.as_uuid()") < 15:
        problems.append(f"{rel}: queries do not bind tenant.as_uuid() throughout")
    return problems

def action_problems(text):
    rel = ACTIONS_REL
    problems = []
    if not text or not text.strip():
        return [f"{rel}: missing or empty"]
    for action in ACTIONS:
        if f'name = "{action}"' not in text:
            problems.append(f"{rel}: missing action declaration {action}")
    decls = re.findall(r"#\[crate::action\((.*?)\)\]", text, re.S)
    if len(decls) != len(ACTIONS):
        problems.append(f"{rel}: expected {len(ACTIONS)} action declarations, found {len(decls)}")
    for block in decls:
        if 'kind = "internal"' not in block:
            problems.append(f"{rel}: an action declaration is not kind internal")
        if 'tenancy = "tenant"' not in block:
            problems.append(f"{rel}: an action declaration is not tenancy tenant")
    for needle in (
        "create_document_tx",
        "write_document_revision_tx",
        "emit_document_event",
        "insert_approval_tx",
        "get_approval_tx",
        "approved_for_target_tx",
        "strategy.claim.approve",
        "strategy_claim/",
        "claim_unapproved",
        "pricing_basis_unapproved",
        "proposal.approve",
        "contract.approve",
        "proposal_not_approved",
        "contract_not_approved",
        "e_signature_claimed",
        "email.send",
        "email_suppression",
        "recipient_suppressed",
        "document/",
        "proposal/",
        "contract/",
    ):
        if needle not in text:
            problems.append(f"{rel}: missing {needle!r}")
    if "studio.proposal_decide" in text:
        problems.append(f"{rel}: must not reuse studio.proposal_decide")
    if "Router::new" in text or ".route(" in text:
        problems.append(f"{rel}: the action module must not add a route")
    return problems

def test_problems(text):
    rel = TESTS_REL
    problems = []
    if not text or not text.strip():
        return [f"{rel}: missing or empty"]
    for sid in SCENARIO_IDS:
        if f"@verify={sid}" not in text:
            problems.append(f"{rel}: missing @verify={sid}")
    for prefix in ("wve_3_1_", "wve_3_2_", "wve_3_3_"):
        if f"fn {prefix}" not in text:
            problems.append(f"{rel}: missing test fn for {prefix}")
    for needle in (
        "Runtime pending preflight",
        "running.invoke",
        "strategy.claim_use",
        "strategy.claim.approve",
        "claim_unapproved",
        "pricing_basis_unapproved",
        "pricing_basis_version_mismatch",
        "e_signature_claimed",
        "recipient_suppressed",
        "email_suppression",
        "human_only_gate",
        "contract_not_approved",
        "cross_tenant",
    ):
        if needle not in text:
            problems.append(f"{rel}: missing {needle!r}")
    return problems

def loaded():
    errors = []
    actions = load_actions_json(errors)
    texts = {
        DOC_REL: read_file(DOC_REL, errors),
        MIG_REL: read_file(MIG_REL, errors),
        STORE_REL: read_file(STORE_REL, errors),
        ACTIONS_REL: read_file(ACTIONS_REL, errors),
        TESTS_REL: read_file(TESTS_REL, errors),
        M3_DOC_REL: read_file(M3_DOC_REL, errors),
        M3_ARCH_REL: read_file(M3_ARCH_REL, errors),
    }
    return errors, actions, texts

def scenario_problems(tag, texts, actions):
    problems = []
    doc = texts[DOC_REL]
    mig = texts[MIG_REL]
    store = texts[STORE_REL]
    act = texts[ACTIONS_REL]
    tests = texts[TESTS_REL]
    if tag not in SCENARIO_IDS:
        fail_and_exit([f"unknown scenario {tag}"])
    problems += doc_problems(doc, actions)
    problems += m3_problems(texts)
    problems += migration_problems(mig)
    problems += store_problems(store)
    problems += action_problems(act)
    problems += test_problems(tests)
    if tag == "WVE.3.1":
        if "proposal.create" not in act:
            problems.append(f"{ACTIONS_REL}: missing proposal.create")
        if "strategy.claim_use" not in tests:
            problems.append(f"{TESTS_REL}: missing the strategy.claim_use assertion")
    elif tag == "WVE.3.2":
        if "pricing.basis_create" not in act:
            problems.append(f"{ACTIONS_REL}: missing pricing.basis_create")
        if "pricing_basis_version_mismatch" not in act:
            problems.append(f"{ACTIONS_REL}: missing the basis version refusal")
        if "pricing.*" not in doc:
            problems.append(f"{DOC_REL}: WVE.3.2 does not record the local pricing.* family")
    elif tag == "WVE.3.3":
        if "contract.submit" not in act or "contract.approve" not in act:
            problems.append(f"{ACTIONS_REL}: missing contract.submit/contract.approve")
        if "recipient_suppressed" not in act:
            problems.append(f"{ACTIONS_REL}: missing the suppression refusal")
    return problems

def negative_fixtures(texts, actions):
    """Mutated defects must be refused with the intended reason."""
    fixtures = [
        (
            "live_status done",
            lambda t: t.__setitem__(DOC_REL, t[DOC_REL].replace("live_status: live-pending", "live_status: done", 1)),
            "live_status must be",
        ),
        (
            "forged claimed true",
            lambda t: t.__setitem__(DOC_REL, t[DOC_REL] + "\n\nclaimed: true\n"),
            "forbidden live claim",
        ),
        (
            "dropped WVE.3.1 scenario",
            lambda t: t.__setitem__(DOC_REL, t[DOC_REL].replace("@verify=WVE.3.1\n", "", 1)),
            "WVE.3.1",
        ),
        (
            "dropped WVE.3.2 scenario",
            lambda t: t.__setitem__(DOC_REL, t[DOC_REL].replace("@verify=WVE.3.2\n", "", 1)),
            "WVE.3.2",
        ),
        (
            "dropped WVE.3.3 scenario",
            lambda t: t.__setitem__(DOC_REL, t[DOC_REL].replace("@verify=WVE.3.3\n", "", 1)),
            "WVE.3.3",
        ),
        (
            "dropped RLS policy",
            lambda t: t.__setitem__(MIG_REL, t[MIG_REL].replace("CREATE POLICY tenant_isolation ON sales_contract FOR ALL", "CREATE POLICY tenant_isolation ON other_table FOR ALL", 1)),
            "sales_contract",
        ),
        (
            "dropped action declaration",
            lambda t: t.__setitem__(ACTIONS_REL, t[ACTIONS_REL].replace('name = "contract.submit"', 'name = "contract.unknown"', 1)),
            "contract.submit",
        ),
        (
            "removed claim approval check",
            lambda t: t.__setitem__(ACTIONS_REL, t[ACTIONS_REL].replace("claim_unapproved", "claim_not_checked")),
            "claim_unapproved",
        ),
        (
            "removed basis refusal",
            lambda t: t.__setitem__(ACTIONS_REL, t[ACTIONS_REL].replace("pricing_basis_unapproved", "basis_ok")),
            "pricing_basis_unapproved",
        ),
        (
            "removed suppression check",
            lambda t: t.__setitem__(ACTIONS_REL, t[ACTIONS_REL].replace("email_suppression", "email_suppressed_absent")),
            "email_suppression",
        ),
        (
            "removed approval gate insert",
            lambda t: t.__setitem__(ACTIONS_REL, t[ACTIONS_REL].replace("insert_approval_tx", "insert_no_approval")),
            "insert_approval_tx",
        ),
        (
            "removed e-signature pin",
            lambda t: t.__setitem__(MIG_REL, t[MIG_REL].replace("CHECK (e_signature_claimed = false)", "CHECK (e_signature_claimed = true)", 1)),
            "e_signature_claimed = false",
        ),
        (
            "invented shipped action token",
            lambda t: t.__setitem__(DOC_REL, t[DOC_REL].replace("## What is absent or designed", "- Invented capability: `pricing.invented`.\n\n## What is absent or designed", 1)),
            "not in docs/design/data/actions.json",
        ),
    ]
    accepted = []
    wrong = []
    refused = 0
    base = "\n".join(scenario_problems(TAG, texts, actions)).lower()
    for name, mutate, expect in fixtures:
        mutated = copy.deepcopy(texts)
        mutate(mutated)
        problems = scenario_problems(TAG, mutated, actions)
        joined = "\n".join(problems)
        if not problems:
            accepted.append(name)
            continue
        if expect.lower() not in joined.lower():
            wrong.append(f"{name} (expected {expect!r}, got: {joined[:300]})")
            continue
        if joined.lower() == base:
            wrong.append(f"{name} (no new problem)")
            continue
        refused += 1
    errors = []
    if accepted:
        errors.append(f"negative fixtures accepted: {', '.join(accepted)}")
    if wrong:
        errors.append(f"negative fixtures failed for the wrong reason: {'; '.join(wrong)}")
    return errors, refused

errors, actions, texts = loaded()
base = errors + scenario_problems(TAG, texts, actions)
if base:
    fail_and_exit(base)

fixture_errors, refused = negative_fixtures(texts, actions)
if fixture_errors:
    fail_and_exit(fixture_errors)

print(
    f"ok: {TAG} local proposals/pricing/contracts checks passed "
    f"(migration 0253, store, actions, tests, doc live-pending); "
    f"{refused} negative fixtures refused"
)
PY
  then
    echo "merqi_wave_e_proposals: FAIL" >&2
    exit 1
  fi
}

case "$scenario" in
  WVE.3.1 | WVE.3.2 | WVE.3.3)
    run_check "$scenario"
    ;;
  WVE.3)
    for tag in WVE.3.1 WVE.3.2 WVE.3.3; do
      run_check "$tag"
    done
    ;;
  "")
    for tag in WVE.3.1 WVE.3.2 WVE.3.3; do
      run_check "$tag"
    done
    ;;
  *)
    echo "usage: bash scripts/ci/tests/merqi_wave_e_proposals.sh WVE.3.1|WVE.3.2|WVE.3.3|WVE.3" >&2
    exit 2
    ;;
esac
