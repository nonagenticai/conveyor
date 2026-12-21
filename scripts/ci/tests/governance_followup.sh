#!/usr/bin/env bash
# conveyor#3153 — architecture governance follow-up harness (P-BA-06, WP-1).
#
# One scenario per `@verify` id. Run from anywhere in the repository:
#   bash scripts/ci/tests/governance_followup.sh GOVP.1
#   bash scripts/ci/tests/governance_followup.sh GOVP.2
#   bash scripts/ci/tests/governance_followup.sh GOVP.3   (not implemented in this slice)
# Reads committed source, docs and tests only: no network, no clock, no database.
# Exit codes: 0 pass, 1 check failed, 2 usage / unsupported scenario.
#
# @verify=GOVP.1 the Design Board charter is prepared (live-pending, not an active row) with the
#                 architecture.board_open input, the schema/store/action path and a source test;
#                 the four governance procedures PR-ARCH-11..14 are drafted with steps, gates,
#                 outputs, failure branches and unique Gherkin @verify tags, catalogue and totals
#                 consistent and action names resolving; the publication evidence names the
#                 governed route and stays pending; the governance_integration GOV phrases remain.
# @verify=GOVP.2 END_TYPES holds 19 unique ends including architecture_contract with its end_table
#                 arm and updated unit test (arch_trace_ends.sh consistent); contract approval
#                 writes the contract-to-contract trace link and a source test asserts the
#                 delivery_contract -> statement_of_intent edge reads back through trace_links.list;
#                 assert_phase_g_tx requires a live statement_of_intent with a rule variant, error
#                 code architecture_soi_missing and pm design-gate arm plus a refusal test; T9
#                 §4.3 names Phase G and SPEC_V2 aligns; the live profile read-back has
#                 contract_kinds.g == statement_of_intent and CONTRACT_KINDS stays four; baseline
#                 §5/§7 record the change as live-pending; the prepared live-proof evidence is
#                 pending with no invented live receipt.
# @verify=GOVP.3 reserved for the waiver/PDCA review calendar and live waiver slice.
set -euo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
cd "$ROOT"

scenario="${1:-}"
fail=0

check_govp1() {
  if ! python3 -I - <<'PY'
import json
import re
import sys
from pathlib import Path

MIGRATION = Path("migrations/0054_architecture.sql")
STORE = Path("crates/store/src/architecture.rs")
ACTIONS = Path("crates/actions/src/architecture.rs")
REGISTRY = Path("docs/design/data/actions.json")
CHARTER = Path("docs/plans/architecture/preliminary/design-board-charter.md")
BASELINE = Path("docs/plans/architecture/preliminary/governance-baseline.md")
PROCEDURES = Path("docs/plans/procedures/architecture-and-pm-procedures.md")
PUBLICATION = Path("docs/evidence/governance-baseline/procedures-publication-prepared.md")
TEST = Path("crates/store/tests/architecture_board.rs")

errors = []


def read(path):
    if not path.is_file():
        errors.append(f"missing file: {path}")
        return ""
    return path.read_text(encoding="utf-8")


def frontmatter(text):
    if not text.startswith("---\n"):
        return {}
    end = text.find("\n---", 4)
    if end < 0:
        return {}
    fields = {}
    for line in text[4:end].splitlines():
        key, sep, value = line.partition(":")
        if sep and not line.startswith((" ", "\t")):
            fields[key.strip()] = value.strip()
    return fields


def block(text, marker):
    """The brace-balanced block starting at marker's first `{`."""
    i = text.find(marker)
    if i < 0:
        return ""
    j = text.find("{", i)
    if j < 0:
        return ""
    depth = 0
    k = j
    while k < len(text):
        c = text[k]
        if c == '"':
            k += 1
            while k < len(text):
                if text[k] == "\\":
                    k += 2
                    continue
                if text[k] == '"':
                    break
                k += 1
        elif c == "/" and k + 1 < len(text) and text[k + 1] == "/":
            while k < len(text) and text[k] != "\n":
                k += 1
            continue
        elif c == "{":
            depth += 1
        elif c == "}":
            depth -= 1
            if depth == 0:
                return text[j : k + 1]
        k += 1
    return text[j:]


migration = read(MIGRATION)
store = read(STORE)
actions = read(ACTIONS)
registry_text = read(REGISTRY)
charter = read(CHARTER)
baseline = read(BASELINE)
procedures = read(PROCEDURES)
publication = read(PUBLICATION)
test = read(TEST)

names = set()
registry_version = None
if registry_text:
    try:
        registry = json.loads(registry_text)
        names = set(registry["actions"])
        registry_version = registry.get("version")
    except (json.JSONDecodeError, KeyError, TypeError) as error:
        errors.append(f"docs/design/data/actions.json unreadable: {error}")

# 1. The schema, store and action path admit a Design Board.
if migration:
    if "CREATE TABLE governance_body" not in migration:
        errors.append("governance_body table missing from migrations/0054_architecture.sql")
    if "'design_board'" not in migration:
        errors.append("governance_body kind 'design_board' missing from the schema CHECK")
if store:
    open_body = block(store, "pub async fn open_body_tx(")
    if not open_body:
        errors.append("crates/store/src/architecture.rs has no open_body_tx")
    elif '"design_board"' not in open_body:
        errors.append("open_body_tx does not admit kind design_board")
    if "pub async fn list_bodies_tx(" not in store:
        errors.append("crates/store/src/architecture.rs has no list_bodies_tx")
    for fn in ("decide_board_tx", "update_body_tx", "BodyActivationRequiresBoardDecision"):
        if fn not in store:
            errors.append(f"crates/store/src/architecture.rs lacks {fn}")
if actions:
    for action in ("architecture.board_open", "architecture.board_list"):
        if action not in actions:
            errors.append(f"{action} missing from crates/actions/src/architecture.rs")
for action in ("architecture.board_open", "architecture.board_list"):
    if action not in names:
        errors.append(f"{action} missing from docs/design/data/actions.json")

# 1b. The source test proves the design_board draft/read/refusal path.
if test:
    for needle in (
        "a_design_board_opens_as_draft_and_needs_its_own_approved_decision",
        "architecture.board_open",
        "architecture.board_list",
        "design_board",
        "conveyor-design-board",
        "open_body_tx",
        "list_bodies_tx",
        "decide_board_tx",
        "update_body_tx",
        "BodyActivationRequiresBoardDecision",
        'status, "draft"',
        "commissioning_authority",
        "decision_limits",
        "members",
        "charter",
    ):
        if needle not in test:
            errors.append(f"crates/store/tests/architecture_board.rs does not exercise {needle!r}")

# 2. The prepared charter doc is honest (prepared/live-pending, not live) and complete.
if charter:
    low = charter.lower()
    fm = frontmatter(charter)
    if fm.get("status") != "prepared":
        errors.append(
            f"design-board-charter.md frontmatter status is {fm.get('status')!r}, expected 'prepared'"
        )
    for phrase in ("live-pending", "not an active row", "no live", "not invoked"):
        if phrase not in low:
            errors.append(f"design-board-charter.md is missing the honest status phrase {phrase!r}")
    for claim in ("has been recorded", "has been published", "was published", "is now active"):
        if claim in low:
            errors.append(f"design-board-charter.md claims a live act: {claim!r}")
    if '"status": "active"' in charter or re.search(r'(?im)^\s*status:\s*(active|adopted|live)\b', charter):
        errors.append("design-board-charter.md claims an active/adopted/live status")
    for needle in (
        "conveyor-design-board",
        "architecture.board_open",
        "design_board",
        "governance-baseline.md",
        "§2",
        "hand-off",
        "approved change",
        "solution architecture",
        "before implementation",
        "request_for_architecture",
        "lean canvas",
        "delivery_contract",
        "position",
        "owner-supplied",
        "commissioning authority",
        "decision limits",
    ):
        if needle not in low:
            errors.append(f"design-board-charter.md is missing required content {needle!r}")
    if "named person" not in low and "not named persons" not in low:
        errors.append("design-board-charter.md does not state members are not named persons")
    blocks = re.findall(r"```json\s*\n(.*?)\n```", charter, re.S)
    if not blocks:
        errors.append("design-board-charter.md has no ```json architecture.board_open input block")
    else:
        try:
            payload = json.loads(blocks[0])
        except json.JSONDecodeError as error:
            errors.append(f"design-board-charter.md board_open JSON is invalid: {error}")
            payload = None
        if isinstance(payload, dict):
            if payload.get("kind") != "design_board":
                errors.append("design-board-charter.md board_open input kind is not 'design_board'")
            if payload.get("key") != "conveyor-design-board":
                errors.append("design-board-charter.md board_open input key is not 'conveyor-design-board'")
            if not str(payload.get("name", "")).strip():
                errors.append("design-board-charter.md board_open input name is blank")
            if not str(payload.get("charter", "")).strip():
                errors.append("design-board-charter.md board_open input charter is blank")
            if not str(payload.get("commissioning_authority", "")).strip():
                errors.append("design-board-charter.md board_open input commissioning_authority is blank")
            if not isinstance(payload.get("decision_limits"), dict) or not payload["decision_limits"]:
                errors.append("design-board-charter.md board_open input decision_limits is not an object")
            members = payload.get("members")
            if not isinstance(members, list) or not members:
                errors.append("design-board-charter.md board_open input members is not a non-empty array")
            else:
                for member in members:
                    if not isinstance(member, dict):
                        errors.append("design-board-charter.md member entry is not an object")
                        continue
                    if not str(member.get("seat", "")).strip() or not str(member.get("position", "")).strip():
                        errors.append("design-board-charter.md member entry lacks seat/position")
                    if member.get("person") not in (None, ""):
                        errors.append(
                            "design-board-charter.md names a person in members; members are positions/seats"
                        )
        elif payload is not None:
            errors.append("design-board-charter.md board_open JSON is not an object")

# 3. The procedures document: four governance procedures, catalogue/totals, unique tags, actions.
if procedures:
    low = procedures.lower()
    if "publishes itself" not in low:
        errors.append("architecture-and-pm-procedures.md lost the 'publishes itself' required phrase")
    if "not published" not in low and "none is published" not in low:
        errors.append("architecture-and-pm-procedures.md no longer states its drafts are not published")

    sections = re.split(r"^### (PR-ARCH-\d+) — ", procedures, flags=re.M)
    section_bodies = {}
    for i in range(1, len(sections), 2):
        section_bodies[sections[i]] = sections[i + 1]
    for proc in ("PR-ARCH-11", "PR-ARCH-12", "PR-ARCH-13", "PR-ARCH-14"):
        body = section_bodies.get(proc)
        if body is None:
            errors.append(f"procedure {proc} section is missing from architecture-and-pm-procedures.md")
            continue
        for heading in (
            "**Steps.**",
            "**Gates and approvals.**",
            "**Outputs and evidence.**",
            "**Failure branches.**",
        ):
            if heading not in body:
                errors.append(f"{proc} is missing {heading}")
        steps_block = ""
        if "**Steps.**" in body:
            steps_block = body.split("**Steps.**", 1)[1].split("**Gates and approvals.**", 1)[0]
        step_lines = re.findall(r"^(\d+)\. ", steps_block, re.M)
        if len(step_lines) < 3:
            errors.append(f"{proc} has {len(step_lines)} numbered steps, expected at least 3")
        elif [int(n) for n in step_lines] != list(range(1, len(step_lines) + 1)):
            errors.append(f"{proc} step numbering is not sequential from 1")
        tags = re.findall(r"@verify=(proc-PR-ARCH-\d+-\d+)", body)
        if not tags:
            errors.append(f"{proc} carries no @verify=proc-PR-ARCH-XX-n tag")
        for tag in tags:
            if not tag.startswith(f"proc-{proc}-"):
                errors.append(f"{proc} carries a tag for another procedure: {tag}")
        if "Feature:" not in body:
            errors.append(f"{proc} has no Gherkin Feature:")
        if "Scenario:" not in body:
            errors.append(f"{proc} has no Gherkin Scenario:")

    all_tags = re.findall(r"@verify=(proc-PR-ARCH-\d+-\d+)", procedures)
    if len(all_tags) != len(set(all_tags)):
        dupes = sorted({t for t in all_tags if all_tags.count(t) > 1})
        errors.append(f"duplicate @verify tags in architecture-and-pm-procedures.md: {dupes}")
    for proc in ("PR-ARCH-11", "PR-ARCH-12", "PR-ARCH-13", "PR-ARCH-14"):
        if not any(t.startswith(f"proc-{proc}-") for t in all_tags):
            errors.append(f"no unique @verify tag for {proc}")

    catalogue = {}
    for match in re.finditer(r"^\|\s*\*\*(PR-ARCH-\d+)\*\*\s*\|(.*)$", procedures, re.M):
        parts = [p.strip() for p in match.group(2).split("|")]
        if len(parts) < 7:
            errors.append(f"catalogue row {match.group(1)} has too few columns")
            continue
        try:
            steps = int(parts[4])
        except ValueError:
            errors.append(f"catalogue row {match.group(1)} has a non-numeric step count {parts[4]!r}")
            continue
        catalogue[match.group(1)] = steps
    if set(catalogue) != set(section_bodies):
        errors.append(
            "procedure catalogue ids differ from procedure sections: "
            f"catalogue={sorted(catalogue)} sections={sorted(section_bodies)}"
        )
    for proc in ("PR-ARCH-11", "PR-ARCH-12", "PR-ARCH-13", "PR-ARCH-14"):
        if proc not in catalogue:
            errors.append(f"{proc} has no catalogue row")
    total = re.search(
        r"Total:\s*(\d+)\s+procedures,\s*(\d+)\s+steps,\s*(\d+)\s+scenarios", procedures
    )
    if not total:
        errors.append("architecture-and-pm-procedures.md has no 'Total: N procedures, N steps, N scenarios' line")
    else:
        declared = tuple(int(x) for x in total.groups())
        computed = (len(catalogue), sum(catalogue.values()), len(all_tags))
        if declared != computed:
            errors.append(
                f"procedures totals {declared} disagree with the catalogue/tags {computed}"
            )
    for proc, steps in catalogue.items():
        body = section_bodies.get(proc, "")
        if "**Steps.**" in body:
            block_text = body.split("**Steps.**", 1)[1].split("**Gates and approvals.**", 1)[0]
            actual = len(re.findall(r"^\d+\. ", block_text, re.M))
            if actual != steps:
                errors.append(
                    f"{proc} catalogue claims {steps} steps but the section has {actual}"
                )

    # Every backticked action name resolves in actions.json, unless its line is marked to create.
    for line in procedures.splitlines():
        for token in re.findall(r"`([a-z][a-z0-9_]*(?:\.[a-z][a-z0-9_]+)+)`", line):
            if token in names:
                continue
            if "to create" in line.lower():
                continue
            errors.append(f"action name {token!r} does not resolve in actions.json")
    decl = re.search(r"\((\d+) actions, version (\d+)\)", procedures)
    if decl and names:
        if int(decl.group(1)) != len(names):
            errors.append(
                f"procedures document declares {decl.group(1)} actions but actions.json has {len(names)}"
            )
        if registry_version is not None and int(decl.group(2)) != int(registry_version):
            errors.append(
                f"procedures document declares actions version {decl.group(2)} but actions.json version is {registry_version}"
            )

# 4. The prepared publication evidence names the governed route and stays pending.
if publication:
    low = publication.lower()
    fm = frontmatter(publication)
    if fm.get("status") != "pending":
        errors.append(
            f"procedures-publication-prepared.md frontmatter status is {fm.get('status')!r}, expected 'pending'"
        )
    for needle in (
        "authoring.intake",
        "authoring.draft",
        "authoring.review",
        "authoring.publish",
        "procedures.publish",
        "procedures.review_source",
        "human review gate",
        "pending",
        "PR-ARCH-11",
        "PR-ARCH-12",
        "PR-ARCH-13",
        "PR-ARCH-14",
    ):
        if needle not in publication and needle.lower() not in low:
            errors.append(f"procedures-publication-prepared.md is missing {needle!r}")
    if "no procedure row" not in low and "nothing is published" not in low:
        errors.append("procedures-publication-prepared.md does not state that nothing is published")
    for claim in ("has been published", "is now published", "was published", "status: published"):
        if claim in low:
            errors.append(f"procedures-publication-prepared.md claims a published state: {claim!r}")
    for proc in ("PR-ARCH-11", "PR-ARCH-12", "PR-ARCH-13", "PR-ARCH-14"):
        if proc not in publication:
            errors.append(f"procedures-publication-prepared.md does not name {proc}")
    for action in ("authoring.intake", "authoring.draft", "authoring.review", "authoring.publish",
                   "approvals.request", "approvals.decide", "procedures.validate",
                   "procedures.review_source", "procedures.publish", "procedures.get",
                   "procedures.list"):
        if action not in names:
            errors.append(f"publication route action {action} missing from actions.json")

# 5. The governance_integration GOV phrase requirements remain in the baseline document.
if baseline:
    low = baseline.lower()
    for phrase in ("design board", "hand-off", "conveyor-architecture-board", "architecture_board"):
        if phrase not in low and phrase not in baseline:
            errors.append(f"governance-baseline.md lost GOV phrase {phrase!r}")
    for field in ("membership", "triggers", "decision limits", "commissioning authority", "quorum"):
        if field not in low:
            errors.append(f"governance-baseline.md lost charter field {field!r}")
    for step in ("Plan", "Do", "Check", "Act"):
        if not re.search(rf"\*\*{step}\*\*", baseline):
            errors.append(f"governance-baseline.md lost PDCA step {step}")
    for category in ("Irrelevant", "Consistent", "Compliant", "Conformant", "Fully Conformant", "Non-conformant"):
        if category not in baseline:
            errors.append(f"governance-baseline.md lost compliance category {category!r}")
    for kind in ("statement_of_architecture_work", "delivery_contract", "statement_of_intent", "request_for_architecture"):
        if f"`{kind}`" not in baseline:
            errors.append(f"governance-baseline.md lost contract kind `{kind}`")
    if "governance & compliance capability" not in low:
        errors.append("governance-baseline.md lost the governance & compliance capability phrase")
    for needle in ("design-board-charter.md", "procedures-publication-prepared.md", "PR-ARCH-11"):
        if needle not in baseline:
            errors.append(f"governance-baseline.md does not record the prepared evidence {needle!r}")
    if "row is active" in low:
        errors.append("governance-baseline.md claims a live Design Board row")

if errors:
    for error in errors:
        print("FAIL:", error)
    sys.exit(1)
print(
    "ok: GOVP.1 Design Board charter prepared (live-pending), procedures PR-ARCH-11..14 drafted "
    "with consistent catalogue/totals and resolving actions, publication prepared and pending, "
    "GOV phrases intact"
)
PY
  then fail=1; fi
}

check_govp2() {
  if ! python3 -I - <<'PY'
import json
import re
import sys
from pathlib import Path

TRACE = Path("crates/store/src/trace_link.rs")
STORE = Path("crates/store/src/architecture.rs")
ACTIONS_ARCH = Path("crates/actions/src/architecture.rs")
PM = Path("crates/actions/src/pm/mod.rs")
DOMAIN = Path("crates/domain/src/architecture.rs")
TRACE_HARNESS = Path("scripts/ci/tests/arch_trace_ends.sh")
TRACE_TEST = Path("crates/actions/tests/trace_link_ends.rs")
CHAIN_TEST = Path("crates/actions/tests/architecture_contract_vocabulary.rs")
GATE_ACTION_TEST = Path("crates/actions/tests/togaf_phase_g.rs")
GATE_STORE_TEST = Path("crates/store/tests/architecture_gates.rs")
T9 = Path("docs/plans/T9-architecture-capability.md")
SPEC = Path("docs/SPEC_V2.md")
BASELINE = Path("docs/plans/architecture/preliminary/governance-baseline.md")
PROFILE = Path("docs/evidence/t9-live/architecture-reads-20261210T194140Z.json")
EVIDENCE = Path("docs/evidence/governance-baseline/soi-gate-live-proof-prepared.md")

errors = []


def read(path):
    if not path.is_file():
        errors.append(f"missing file: {path}")
        return ""
    return path.read_text(encoding="utf-8")


def block(text, marker):
    """The brace-balanced block starting at marker's first `{`."""
    i = text.find(marker)
    if i < 0:
        return ""
    j = text.find("{", i)
    if j < 0:
        return ""
    depth = 0
    k = j
    while k < len(text):
        c = text[k]
        if c == '"':
            k += 1
            while k < len(text):
                if text[k] == "\\":
                    k += 2
                    continue
                if text[k] == '"':
                    break
                k += 1
        elif c == "/" and k + 1 < len(text) and text[k + 1] == "/":
            while k < len(text) and text[k] != "\n":
                k += 1
            continue
        elif c == "{":
            depth += 1
        elif c == "}":
            depth -= 1
            if depth == 0:
                return text[j : k + 1]
        k += 1
    return text[j:]


def frontmatter(text):
    if not text.startswith("---\n"):
        return {}
    end = text.find("\n---", 4)
    if end < 0:
        return {}
    fields = {}
    for line in text[4:end].splitlines():
        key, sep, value = line.partition(":")
        if sep and not line.startswith((" ", "\t")):
            fields[key.strip()] = value.strip()
    return fields


def require(condition, message):
    if not condition:
        errors.append(message)


trace = read(TRACE)
store = read(STORE)
actions_arch = read(ACTIONS_ARCH)
pm = read(PM)
domain = read(DOMAIN)
trace_harness = read(TRACE_HARNESS)
trace_test = read(TRACE_TEST)
chain_test = read(CHAIN_TEST)
gate_action_test = read(GATE_ACTION_TEST)
gate_store_test = read(GATE_STORE_TEST)
t9 = read(T9)
spec = read(SPEC)
baseline = read(BASELINE)
evidence = read(EVIDENCE)

# 1. END_TYPES holds 19 unique ends including architecture_contract, with its end_table arm and
#    the updated store unit test.
end_match = re.search(
    r"pub\s+const\s+END_TYPES:\s*\[&str;\s*(\d+)\]\s*=\s*\[(.*?)\];",
    trace,
    re.S,
)
if not end_match:
    errors.append("crates/store/src/trace_link.rs has no END_TYPES const array")
else:
    declared = int(end_match.group(1))
    end_types = re.findall(r'"([^"]+)"', end_match.group(2))
    require(declared == 19, f"END_TYPES declares [&str; 19], got {declared}")
    require(len(end_types) == 19, f"END_TYPES lists 19 values, got {len(end_types)}")
    require(len(set(end_types)) == len(end_types), "END_TYPES has no duplicates")
    require(
        "architecture_contract" in end_types,
        "END_TYPES includes architecture_contract",
    )
table_match = re.search(
    r"fn\s+end_table\(end_type:\s*&str\)\s*->\s*Option<&'static\s+str>\s*\{(.*?)\n\}",
    trace,
    re.S,
)
if not table_match:
    errors.append("crates/store/src/trace_link.rs has no end_table function")
else:
    arms = dict(re.findall(r'"([^"]+)"\s*=>\s*Some\("([^"]+)"\)', table_match.group(1)))
    require(
        arms.get("architecture_contract") == "architecture_contract",
        "end_table maps architecture_contract -> architecture_contract",
    )
require(
    "fn end_types_and_end_table_admit_the_nineteen_ends()" in trace,
    "the store unit test for END_TYPES/end_table is updated to the nineteen ends",
)
require(
    "END_TYPES holds 19 ends" in trace,
    "the store unit test asserts END_TYPES holds 19 ends",
)
require(
    "fn end_types_admit_the_nineteen_ends_with_their_tables()" in trace_test,
    "the CU2.2 integration test is updated to the nineteen ends",
)

# 2. arch_trace_ends.sh stays consistent with the 19-end list.
for needle, message in (
    ("declared_len == 19", "arch_trace_ends.sh checks END_TYPES declares 19"),
    ("len(end_types) == 19", "arch_trace_ends.sh checks END_TYPES lists 19"),
    (
        '"architecture_contract": "architecture_contract"',
        "arch_trace_ends.sh expects the architecture_contract end table",
    ),
    (
        "fn end_types_and_end_table_admit_the_nineteen_ends()",
        "arch_trace_ends.sh checks the updated store unit test",
    ),
    (
        "async fn end_types_admit_the_nineteen_ends_with_their_tables()",
        "arch_trace_ends.sh checks the updated CU2.2 integration test",
    ),
):
    require(needle in trace_harness, message)

# 3. Contract approval writes the contract-to-contract trace link; a source test asserts it.
require(
    "fn contract_predecessor_kind(" in store,
    "crates/store/src/architecture.rs has the four-kind chain predecessor map",
)
for needle in (
    '"statement_of_architecture_work" => Some("request_for_architecture")',
    '"delivery_contract" => Some("statement_of_architecture_work")',
    '"statement_of_intent" => Some("delivery_contract")',
):
    require(needle in store, f"the contract chain predecessor map names {needle!r}")
approve = block(store, "pub async fn approve_contract_tx(")
if not approve:
    errors.append("crates/store/src/architecture.rs has no approve_contract_tx")
else:
    require(
        "contract_predecessor_kind(&record.kind)" in approve,
        "approve_contract_tx derives the chain predecessor from the approved kind",
    )
    require(
        "insert_trace_link_if_absent_tx(" in approve,
        "approve_contract_tx writes the contract-to-contract edge with the if-absent writer",
    )
    require(
        'from_type: "architecture_contract"' in approve
        and 'to_type: "architecture_contract"' in approve,
        "approve_contract_tx links architecture_contract ends",
    )
    require(
        'kind: "derives"' in approve,
        "approve_contract_tx writes the chain edge kind derives",
    )
    require(
        '"chain": "contract"' in approve,
        "approve_contract_tx records the chain metadata",
    )
require(
    "async fn approved_contracts_write_the_four_kind_chain_trace_links()" in chain_test,
    "the contract-chain trace-link integration test is present",
)
for needle in (
    "trace_links.list",
    '"from_type": "architecture_contract"',
    "delivery_contract",
    "statement_of_intent",
    "derives",
    "from_kind",
    "to_kind",
):
    require(
        needle in chain_test,
        f"the contract-chain trace-link test asserts {needle!r}",
    )

# 4. assert_phase_g_tx requires a live statement_of_intent, with its rule variant, action error
#    code, pm design-gate arm and refusal test.
phase_g = block(store, "pub async fn assert_phase_g_tx(")
if not phase_g:
    errors.append("crates/store/src/architecture.rs has no assert_phase_g_tx")
else:
    require(
        "kind = 'statement_of_intent' AND status = 'live'" in phase_g,
        "assert_phase_g_tx requires a live statement_of_intent contract for the project",
    )
    require(
        "ArchitectureRule::StatementOfIntentMissing" in phase_g,
        "assert_phase_g_tx refuses with StatementOfIntentMissing",
    )
rule_enum = block(store, "pub enum ArchitectureRule")
require(
    "StatementOfIntentMissing" in rule_enum,
    "ArchitectureRule carries the StatementOfIntentMissing variant",
)
require(
    "statement_of_intent" in rule_enum,
    "the StatementOfIntentMissing error names statement_of_intent",
)
require(
    'ActionError::new(409, "architecture_soi_missing", detail)' in actions_arch,
    "arch_error maps StatementOfIntentMissing to 409 architecture_soi_missing",
)
require(
    "ArchitectureRule::StatementOfIntentMissing" in actions_arch,
    "arch_error handles ArchitectureRule::StatementOfIntentMissing",
)
pm_gate = block(pm, "async fn pm_route_gate(")
require(
    "ArchitectureRule::StatementOfIntentMissing" in pm_gate
    and '"architecture_soi_missing"' in pm_gate,
    "pm.route_gate's design gate maps StatementOfIntentMissing to architecture_soi_missing",
)
require(
    "async fn the_design_gate_refuses_a_missing_or_unlive_statement_of_intent()"
    in gate_action_test
    and "architecture_soi_missing" in gate_action_test
    and "statement_of_intent" in gate_action_test,
    "the dedicated design-gate SoI refusal test is present in togaf_phase_g.rs",
)
require(
    "ArchitectureRule::StatementOfIntentMissing" in gate_store_test
    and "statement_of_intent" in gate_store_test,
    "the store gate test refuses StatementOfIntentMissing",
)

# 5. T9 §4.3 and SPEC_V2 align the Statement of Intent to Phase G.
if "### 4.3" not in t9 or "### 4.4" not in t9:
    errors.append("T9-architecture-capability.md has no §4.3/§4.4 sections")
else:
    sec43 = t9.split("### 4.3", 1)[1].split("### 4.4", 1)[0]
    require(
        "statement_of_intent" in sec43,
        "T9 §4.3 names statement_of_intent",
    )
    require(
        "Phase G" in sec43,
        "T9 §4.3 places the Statement of Intent at Phase G",
    )
    require(
        "at completion" not in sec43.lower(),
        "T9 §4.3 no longer places the Statement of Intent at completion",
    )
    require(
        "trace_link" in sec43,
        "T9 §4.3 documents the contract chain trace link",
    )
spec_low = spec.lower()
idx = spec_low.find("statement of intent")
if idx < 0:
    errors.append("SPEC_V2.md does not name the statement of intent")
else:
    window = spec_low[idx : idx + 420]
    require("phase g" in window, "SPEC_V2.md aligns the statement of intent to Phase G")
    require(
        "at completion" not in window,
        "SPEC_V2.md no longer places the statement of intent at completion",
    )

# 6. The live profile read-back maps g -> statement_of_intent and CONTRACT_KINDS stays four.
if not PROFILE.is_file():
    errors.append(f"missing file: {PROFILE}")
else:
    try:
        profile_data = json.loads(PROFILE.read_text(encoding="utf-8"))
    except (OSError, json.JSONDecodeError) as error:
        errors.append(f"the profile read-back JSON is unreadable: {error}")
    else:
        kinds_maps = []

        def walk(node):
            if isinstance(node, dict):
                if isinstance(node.get("contract_kinds"), dict):
                    kinds_maps.append(node["contract_kinds"])
                for value in node.values():
                    walk(value)
            elif isinstance(node, list):
                for value in node:
                    walk(value)

        walk(profile_data)
        require(
            len(kinds_maps) >= 2,
            "the profile read-back carries contract_kinds in the action and read_back",
        )
        for kinds in kinds_maps:
            require(
                kinds.get("g") == "statement_of_intent",
                f"the live profile maps g -> statement_of_intent: {kinds}",
            )
domain_match = re.search(
    r"pub\s+const\s+CONTRACT_KINDS:\s*\[&str;\s*(\d+)\]\s*=\s*\[(.*?)\];",
    domain,
    re.S,
)
if not domain_match:
    errors.append("crates/domain/src/architecture.rs has no CONTRACT_KINDS const")
else:
    declared = int(domain_match.group(1))
    kinds = re.findall(r'"([^"]+)"', domain_match.group(2))
    expected_kinds = {
        "statement_of_architecture_work",
        "delivery_contract",
        "statement_of_intent",
        "request_for_architecture",
    }
    require(declared == 4, f"CONTRACT_KINDS declares [&str; 4], got {declared}")
    require(len(kinds) == 4, f"CONTRACT_KINDS lists 4 values, got {len(kinds)}")
    require(
        set(kinds) == expected_kinds,
        "CONTRACT_KINDS keeps the four contract kinds",
    )

# 7. governance-baseline §5/§7 record the change honestly as live-pending.
if "## 5. The contract chain" not in baseline or "## 7. Open gaps" not in baseline:
    errors.append("governance-baseline.md has no §5/§7 sections")
else:
    sec5 = baseline.split("## 5. The contract chain", 1)[1].split("## 6.", 1)[0]
    sec7 = baseline.split("## 7. Open gaps", 1)[1]
    require(
        "trace_link" in sec5 and "architecture_soi_missing" in sec5,
        "governance-baseline §5 records the contract chain link and SoI gate",
    )
    require(
        "soi-gate-live-proof-prepared.md" in sec5
        and "live-pending" in sec5.lower(),
        "governance-baseline §5 records the prepared live proof as live-pending",
    )
    require(
        "soi-gate-live-proof-prepared.md" in sec7
        and "pending" in sec7.lower(),
        "governance-baseline §7 records the SoI live proof as pending",
    )
    require(
        "there is no contract-to-contract edge" not in baseline.lower(),
        "governance-baseline no longer records the contract-to-contract edge as absent",
    )
    require(
        "never checks a `statement_of_intent`" not in baseline,
        "governance-baseline no longer records the SoI gate as absent",
    )

# 8. The prepared live-proof evidence is pending and invents no live receipt.
if evidence:
    low = evidence.lower()
    fm = frontmatter(evidence)
    require(
        fm.get("status") == "pending",
        f"soi-gate-live-proof-prepared.md frontmatter status is {fm.get('status')!r}, expected 'pending'",
    )
    for phrase in ("live-pending", "no live receipt", "pending", "not executed"):
        require(
            phrase in low,
            f"soi-gate-live-proof-prepared.md is missing the honest status phrase {phrase!r}",
        )
    for needle in (
        "architecture_soi_missing",
        "statement_of_intent",
        "delivery_contract",
        "trace_link",
        "architecture_contract",
        "contract_kinds.g",
        "Phase G",
    ):
        require(
            needle in evidence,
            f"soi-gate-live-proof-prepared.md is missing {needle!r}",
        )
    for claim in (
        "has been recorded",
        "was recorded",
        "has been published",
        "is now live",
        "status: live",
        "row is active",
    ):
        require(
            claim not in low,
            f"soi-gate-live-proof-prepared.md claims a live state: {claim!r}",
        )

if errors:
    for error in errors:
        print("FAIL:", error)
    sys.exit(1)
print(
    "ok: GOVP.2 contract chain trace link (19 ends, architecture_contract), Phase-G "
    "statement_of_intent gate (architecture_soi_missing) and Phase-G alignment recorded; "
    "live proof pending with no invented receipt"
)
PY
  then fail=1; fi
}

case "$scenario" in
  GOVP.1) check_govp1 ;;
  GOVP.2) check_govp2 ;;
  GOVP.3)
    echo "$scenario: not implemented in this slice (governance_followup.sh implements GOVP.1 and GOVP.2)" >&2
    exit 2
    ;;
  *)
    echo "usage: bash scripts/ci/tests/governance_followup.sh GOVP.1|GOVP.2|GOVP.3" >&2
    exit 2
    ;;
esac

if [ "$fail" -ne 0 ]; then
  echo "governance_followup: FAIL" >&2
  exit 1
fi
