#!/usr/bin/env bash
# conveyor#3153 — architecture governance follow-up harness (P-BA-06, WP-1).
#
# One scenario per `@verify` id. Run from anywhere in the repository:
#   bash scripts/ci/tests/governance_followup.sh            # all three scenarios
#   bash scripts/ci/tests/governance_followup.sh GOVP.1
#   bash scripts/ci/tests/governance_followup.sh GOVP.2
#   bash scripts/ci/tests/governance_followup.sh GOVP.3
# Reads committed source, docs and tests only: no network, no clock, no database.
# Exit codes: 0 pass, 1 check failed, 2 usage / unsupported scenario.
#
# @verify=GOVP.1 the Design Board charter is live (governance_body active v2
#                 01a2c1cb-3132-7949-aac4-8533df2058cc, opened via architecture.board_open and
#                 convened by architecture.board_decide under approval
#                 01a2c1cb-4350-773f-b223-89b50c097eff, delegation
#                 01a2757d-d272-74c5-ba5e-0c063c799f5b) with its live board_open input, the
#                 schema/store/action path and a source test; the four governance procedures
#                 PR-ARCH-11..14 are published (published 2026-12-26, procedures.get status
#                 published v1 lock_version 2, ids asserted) with steps, gates, outputs, failure
#                 branches and unique Gherkin @verify tags, catalogue and totals consistent and
#                 action names resolving; the publication evidence records the live read-back
#                 (2026-12-29) and the four published ids; the governance_integration GOV phrases
#                 and the baseline live read-back remain.
# @verify=GOVP.2 END_TYPES holds 21 unique ends including architecture_contract with its end_table
#                 arm and updated unit test (arch_trace_ends.sh consistent); contract approval
#                 writes the contract-to-contract trace link and a source test asserts the
#                 delivery_contract -> statement_of_intent edge reads back through trace_links.list;
#                 assert_phase_g_tx requires a live statement_of_intent with a rule variant, error
#                 code architecture_soi_missing and pm design-gate arm plus a refusal test; T9
#                 §4.3 names Phase G and SPEC_V2 aligns; the live profile read-back has
#                 contract_kinds.g == statement_of_intent and CONTRACT_KINDS stays four; baseline
#                 §5/§7 record the change as live-pending; the prepared live-proof evidence is
#                 pending with no invented live receipt (still pending on 2026-12-29).
# @verify=GOVP.3 migration 0280 creates the tenant-scoped architecture_review_calendar table
#                 (additive, stage CHECK plan|do|check|act, RLS ENABLE+FORCE+tenant policy),
#                 registered in the migration ledger and catalogued in data-entities; the
#                 waiver lifecycle records/advances the calendar row (waive -> do, renew ->
#                 check, close -> act) and governance.dashboard commitments read it in tenant;
#                 the waiver cycle test exercises all three actions and asserts stages and
#                 read-back; bound test names match write-bindings.json and the claims rows are
#                 consistent (UNPROVEN bound to an existing test prints live-pending; PROVEN
#                 requires a write-run receipt); the waiver live evidence records the executed
#                 2026-12-29 cycle (review 01a2c1cb-8cbe-7880-bc06-7a7a6025ac60, waiver
#                 01a2c1cb-9f0e-74bb-8364-75ab8fa9caad closed v3, calendar
#                 01a2c1cb-9f46-7610-80d2-ddb4c49a081a completed v4, dashboard waivers total 1
#                 closed 1) and the baseline §4/§7 records the stored calendar and the live
#                 cycle honestly.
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

# 2. The charter doc records the live Design Board row (active v2, 2026-12-29) and its
#    residual sitting gap honestly, and is complete.
if charter:
    low = charter.lower()
    fm = frontmatter(charter)
    if fm.get("status") != "active":
        errors.append(
            f"design-board-charter.md frontmatter status is {fm.get('status')!r}, expected 'active'"
        )
    for phrase in (
        "live read-back 2026-12-29",
        "01a2c1cb-3132-7949-aac4-8533df2058cc",
        "01a2c1cb-4350-773f-b223-89b50c097eff",
        "01a2757d-d272-74c5-ba5e-0c063c799f5b",
        "01a1e8a7-8b23-76a9-9114-aafb95f7a545",
        "status `active`",
        "version 2",
        "meeting_type",
        "not set by the adopted §2 hand-off",
    ):
        if phrase not in low:
            errors.append(f"design-board-charter.md is missing the live state phrase {phrase!r}")
    for stale in ("not an active row", "no live act is claimed", "no live design board"):
        if stale in low:
            errors.append(f"design-board-charter.md still claims the stale pending state: {stale!r}")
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

# 3. The procedures document: four governance procedures published (2026-12-26), catalogue/totals,
#    unique tags, actions.
if procedures:
    low = procedures.lower()
    if "publishes itself" not in low:
        errors.append("architecture-and-pm-procedures.md lost the 'publishes itself' required phrase")
    for proc_id in (
        "01a2b152-adcf-7900-b821-e2dde0eebdb2",
        "01a2b152-c2a0-7566-892d-aa4fb630e690",
        "01a2b152-d687-7a9e-b332-edcddda0795c",
        "01a2b152-eab0-7ba8-843e-ba4e7f17a2ca",
        "01a2b152-84a1-7759-917e-26ec5586cc5a",
        "01a2b152-9999-719e-8a9a-492a60d45341",
    ):
        if proc_id not in procedures:
            errors.append(f"architecture-and-pm-procedures.md does not record published procedure id {proc_id}")
    for phrase in ("2026-12-26", "published", "lock_version 2"):
        if phrase not in low:
            errors.append(f"architecture-and-pm-procedures.md does not record the live state phrase {phrase!r}")
    for stale in (
        "none is published",
        "no procedure row is published by this lane",
        "are drafted, not published",
    ):
        if stale in low:
            errors.append(f"architecture-and-pm-procedures.md still claims the stale pending state: {stale!r}")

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

# 4. The publication evidence records the live state (published 2026-12-26; read back 2026-12-29)
#    and the governed route.
if publication:
    low = publication.lower()
    fm = frontmatter(publication)
    if fm.get("status") != "published":
        errors.append(
            f"procedures-publication-prepared.md frontmatter status is {fm.get('status')!r}, expected 'published'"
        )
    for needle in (
        "authoring.intake",
        "authoring.draft",
        "authoring.review",
        "authoring.publish",
        "procedures.publish",
        "procedures.review_source",
        "human review gate",
        "2026-12-26",
        "published",
        "lock_version 2",
        "live read-back 2026-12-29",
        "PR-ARCH-11",
        "PR-ARCH-12",
        "PR-ARCH-13",
        "PR-ARCH-14",
        "01a2b152-adcf-7900-b821-e2dde0eebdb2",
        "01a2b152-c2a0-7566-892d-aa4fb630e690",
        "01a2b152-d687-7a9e-b332-edcddda0795c",
        "01a2b152-eab0-7ba8-843e-ba4e7f17a2ca",
    ):
        if needle not in publication and needle.lower() not in low:
            errors.append(f"procedures-publication-prepared.md is missing {needle!r}")
    for stale in ("status: pending", "nothing is published by this evidence", "no procedure row exists"):
        if stale in low:
            errors.append(f"procedures-publication-prepared.md still claims the stale pending state: {stale!r}")
    for proc in ("PR-ARCH-11", "PR-ARCH-12", "PR-ARCH-13", "PR-ARCH-14"):
        if proc not in publication:
            errors.append(f"procedures-publication-prepared.md does not name {proc}")
        if not re.search(rf"^\s*\|\s*{proc}\b.*\|\s*published\s*\|", publication, re.M):
            errors.append(f"procedures-publication-prepared.md completion row for {proc} is not published")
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
            errors.append(f"governance-baseline.md does not record the live evidence {needle!r}")
    for needle in (
        "01a2c1cb-3132-7949-aac4-8533df2058cc",
        "status `active`",
        "01a2c1cb-8cbe-7880-bc06-7a7a6025ac60",
        "01a2c1cb-9f0e-74bb-8364-75ab8fa9caad",
        "01a2c1cb-9f46-7610-80d2-ddb4c49a081a",
        "live read-back 2026-12-29",
    ):
        if needle.lower() not in low:
            errors.append(f"governance-baseline.md does not record the live state {needle!r}")
    for stale in ("no live design board", "governance procedures not published"):
        if stale in low:
            errors.append(f"governance-baseline.md still claims the stale pending state: {stale!r}")

if errors:
    for error in errors:
        print("FAIL:", error)
    sys.exit(1)
print(
    "ok: GOVP.1 Design Board live active v2 (2026-12-29), procedures PR-ARCH-11..14 published "
    "2026-12-26 with consistent catalogue/totals and resolving actions, publication live "
    "read-back recorded, GOV phrases intact"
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
LINEAGE = Path("crates/store/src/lineage.rs")
STORE = Path("crates/store/src/architecture.rs")
ACTIONS_ARCH = Path("crates/actions/src/architecture.rs")
PM = Path("crates/actions/src/pm/mod.rs")
DOMAIN = Path("crates/domain/src/architecture.rs")
TRACE_HARNESS = Path("scripts/ci/tests/arch_trace_ends.sh")
TRACE_TEST = Path("crates/actions/tests/trace_link_ends.rs")
CHAIN_TEST = Path("crates/actions/tests/architecture_contract_vocabulary.rs")
DATA_LINEAGE_TEST = Path("crates/actions/tests/data_lineage.rs")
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
lineage = read(LINEAGE)
store = read(STORE)
actions_arch = read(ACTIONS_ARCH)
pm = read(PM)
domain = read(DOMAIN)
trace_harness = read(TRACE_HARNESS)
trace_test = read(TRACE_TEST)
chain_test = read(CHAIN_TEST)
data_lineage_test = read(DATA_LINEAGE_TEST)
gate_action_test = read(GATE_ACTION_TEST)
gate_store_test = read(GATE_STORE_TEST)
t9 = read(T9)
spec = read(SPEC)
baseline = read(BASELINE)
evidence = read(EVIDENCE)

# 1. END_TYPES holds 21 unique ends including architecture_contract, with its end_table arm and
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
    require(declared == 21, f"END_TYPES declares [&str; 21], got {declared}")
    require(len(end_types) == 21, f"END_TYPES lists 21 values, got {len(end_types)}")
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
    "fn end_types_and_end_table_admit_the_twenty_one_ends()" in trace,
    "the store unit test for END_TYPES/end_table is updated to the twenty-one ends",
)
require(
    "END_TYPES holds 21 ends" in trace,
    "the store unit test asserts END_TYPES holds 21 ends",
)
require(
    "fn end_types_admit_the_twenty_one_ends_with_their_tables()" in trace_test,
    "the CU2.2 integration test is updated to the twenty-one ends",
)

# 2. arch_trace_ends.sh stays consistent with the 21-end list.
for needle, message in (
    ("declared_len == 21", "arch_trace_ends.sh checks END_TYPES declares 21"),
    ("len(end_types) == 21", "arch_trace_ends.sh checks END_TYPES lists 21"),
    (
        '"architecture_contract": "architecture_contract"',
        "arch_trace_ends.sh expects the architecture_contract end table",
    ),
    (
        "fn end_types_and_end_table_admit_the_twenty_one_ends()",
        "arch_trace_ends.sh checks the updated store unit test",
    ),
    (
        "async fn end_types_admit_the_twenty_one_ends_with_their_tables()",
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
        "evaluate_design_gate_g(" in phase_g,
        "assert_phase_g_tx evaluates the shared Phase-G design gate rule",
    )
shared_gate_g = block(store, "pub(crate) fn evaluate_design_gate_g(")
if not shared_gate_g:
    errors.append("crates/store/src/architecture.rs has no shared evaluate_design_gate_g")
else:
    require(
        'c.kind == "statement_of_intent" && c.status == "live"' in shared_gate_g,
        "the shared Phase-G gate requires a live statement_of_intent contract for the project",
    )
    require(
        "StatementOfIntentMissing" in shared_gate_g,
        "the shared Phase-G gate refuses with StatementOfIntentMissing",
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

# 4b. Finding 1: the SoI refusal wins in Phase-G advance_phase_tx before the profile's
#     contract_kinds required-kind check, including on the live profile mapping g -> SoI.
advance_phase = block(store, "pub async fn advance_phase_tx(")
if not advance_phase:
    errors.append("crates/store/src/architecture.rs has no advance_phase_tx")
else:
    require(
        "satisfied_phase_gate_tx(" in advance_phase
        and "evaluate_phase_gate(" in block(store, "async fn satisfied_phase_gate_tx("),
        "advance_phase_tx runs the shared phase gate rule",
    )
shared_phase = block(store, "pub(crate) fn evaluate_phase_gate(")
if not shared_phase:
    errors.append("crates/store/src/architecture.rs has no shared evaluate_phase_gate")
else:
    phase_g_at = shared_phase.find("evaluate_design_gate_g(")
    required_kind_at = shared_phase.find("contract_kinds.get(phase)")
    require(
        phase_g_at >= 0,
        "the shared phase gate runs the Phase-G statement-of-intent gate",
    )
    require(
        required_kind_at >= 0,
        "the shared phase gate retains the profile contract_kinds required-kind check",
    )
    require(
        phase_g_at >= 0
        and required_kind_at >= 0
        and phase_g_at < required_kind_at,
        "the shared phase gate runs the Phase-G design gate BEFORE the profile contract_kinds "
        "check so a missing/unlive statement_of_intent refuses architecture_soi_missing, never "
        "architecture_contract_not_live",
    )
require(
    "phase_g_profile_soi_missing_refuses_as_statement_of_intent_missing" in gate_store_test
    and '"g": "statement_of_intent"' in gate_store_test
    and "ArchitectureRule::StatementOfIntentMissing" in gate_store_test,
    "the store gate test exercises contract_kinds.g = statement_of_intent for the missing-SoI refusal",
)
require(
    '"g": "statement_of_intent"' in gate_action_test
    and "architecture_soi_missing" in gate_action_test,
    "the action Phase-G test exercises the live profile's contract_kinds.g = statement_of_intent "
    "mapping for the missing-SoI refusal",
)

# 4c. Finding 2: lineage resolves the architecture_contract trace end (node loader plus both
#     trace-end maps) so a contract -> contract edge walk reports no false gap.
resolve_node = block(lineage, "async fn resolve_node(")
require(
    bool(resolve_node)
    and '"architecture_contract" =>' in resolve_node
    and "FROM architecture_contract" in resolve_node,
    "crates/store/src/lineage.rs resolve_node loads the architecture_contract row node",
)
resolve_trace_end = block(lineage, "async fn resolve_trace_end(")
require(
    '"architecture_contract" => "architecture_contract"' in resolve_trace_end,
    "lineage resolve_trace_end maps architecture_contract -> architecture_contract",
)
load_trace = block(lineage, "async fn load_trace_links(")
require(
    '"architecture_contract" => "architecture_contract"' in load_trace,
    "lineage load_trace_links maps architecture_contract -> architecture_contract",
)
require(
    "async fn data_lin_trace_link_architecture_contract_end_resolves()"
    in data_lineage_test
    and '"trace_link_target_missing"' in data_lineage_test
    and '"architecture_contract"' in data_lineage_test
    and "trace_link:traces" in data_lineage_test,
    "the data lineage test walks the architecture_contract -> architecture_contract edge with "
    "no trace_link_target_missing gap",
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
    "ok: GOVP.2 contract chain trace link (21 ends, architecture_contract), Phase-G "
    "statement_of_intent gate (architecture_soi_missing) and Phase-G alignment recorded; "
    "live proof pending with no invented receipt"
)
PY
  then fail=1; fi
}

check_govp3() {
  if ! python3 -I - <<'PY'
import json
import re
import sys
from pathlib import Path

MIGRATION = Path("migrations/0280_waiver_review_calendar.sql")
LEDGER = Path("crates/store/src/migrate.rs")
DATA = Path("docs/design/architecture/data-entities.json")
DATA_DOC = Path("docs/design/architecture/data-architecture.md")
STORE = Path("crates/store/src/architecture.rs")
ACTIONS = Path("crates/actions/src/architecture.rs")
ACTIONS_JSON = Path("docs/design/data/actions.json")
COMPLIANCE = Path("crates/actions/src/compliance.rs")
TEST = Path("crates/actions/tests/governance_waiver.rs")
API_TEST = Path("crates/api/tests/architecture_compliance.rs")
BINDINGS = Path("scripts/claims/write-bindings.json")
CLAIMS = Path("docs/evidence/claims.json")
EVIDENCE = Path("docs/evidence/governance-baseline/waiver-pdca-live-proof-prepared.md")
BASELINE = Path("docs/plans/architecture/preliminary/governance-baseline.md")

errors = []


def read(path):
    if not path.is_file():
        errors.append(f"missing file: {path}")
        return ""
    return path.read_text(encoding="utf-8")


def require(condition, message):
    if not condition:
        errors.append(message)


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


def test_defined(path, name):
    text = read(path)
    return bool(
        re.search(rf"(?m)^\s*async\s+fn\s+{re.escape(name)}\s*\(", text)
        or re.search(rf"(?m)^\s*fn\s+{re.escape(name)}\s*\(", text)
    )


migration = read(MIGRATION)
ledger = read(LEDGER)
data_text = read(DATA)
data_doc = read(DATA_DOC)
store = read(STORE)
actions = read(ACTIONS)
actions_json_text = read(ACTIONS_JSON)
compliance = read(COMPLIANCE)
test = read(TEST)
bindings_text = read(BINDINGS)
claims_text = read(CLAIMS)
evidence = read(EVIDENCE)
baseline = read(BASELINE)

# 1. Migration 0280 exists, is additive, creates the calendar table with the stage CHECK and
#    tenant RLS (ENABLE + FORCE + tenant policy).
if migration:
    low_migration = migration.lower()
    require(
        "CREATE TABLE architecture_review_calendar" in migration,
        "migrations/0280_waiver_review_calendar.sql does not create architecture_review_calendar",
    )
    for column in (
        "waiver_id",
        "next_review_at",
        "pdca_stage",
        "cadence",
        "owner_user_id",
        "reviewer_user_id",
        "status",
        "version",
        "created_at",
        "updated_at",
    ):
        require(
            column in migration,
            f"architecture_review_calendar is missing column {column}",
        )
    require(
        re.search(
            r"pdca_stage\s+text\s+NOT\s+NULL[^;]*?CHECK\s*\(\s*pdca_stage\s+IN\s*\(\s*"
            r"'plan'\s*,\s*'do'\s*,\s*'check'\s*,\s*'act'\s*\)\s*\)",
            migration,
            re.S,
        )
        is not None,
        "architecture_review_calendar pdca_stage CHECK must admit plan|do|check|act",
    )
    for needle in (
        "REFERENCES architecture_waiver (id)",
        "REFERENCES tenant (id)",
        "ALTER TABLE architecture_review_calendar ENABLE ROW LEVEL SECURITY",
        "ALTER TABLE architecture_review_calendar FORCE ROW LEVEL SECURITY",
        "CREATE POLICY tenant_isolation ON architecture_review_calendar FOR ALL",
        "USING (tenant_id = app_current_tenant())",
        "WITH CHECK (tenant_id = app_current_tenant())",
    ):
        require(needle in migration, f"migration 0280 is missing {needle!r}")
    for forbidden in (
        "drop table",
        "drop column",
        "rename column",
        "rename to",
        "truncate",
        "alter table architecture_waiver",
        "alter table architecture_compliance_review",
    ):
        require(
            forbidden not in low_migration,
            f"migration 0280 is not additive: it contains {forbidden!r}",
        )

# 2. The migration ledger entry matches the filename (sqlx description).
stem = MIGRATION.stem
if stem.startswith("0280_"):
    description = stem[len("0280_") :].replace("_", " ")
    require(
        f'(280, "{description}".to_owned())' in ledger,
        f"crates/store/src/migrate.rs ledger lacks (280, {description!r}) for {MIGRATION.name}",
    )
else:
    errors.append(f"migration 0280 file name is {MIGRATION.name!r}, expected 0280_*.sql")

# 3. The data-architecture catalogue catalogues the table and its columns.
if data_text:
    try:
        catalogue = json.loads(data_text)
    except json.JSONDecodeError as error:
        errors.append(f"docs/design/architecture/data-entities.json is invalid JSON: {error}")
        catalogue = None
    if isinstance(catalogue, dict):
        entries = [
            entry
            for entry in catalogue.get("entities", [])
            if isinstance(entry, dict) and entry.get("table") == "architecture_review_calendar"
        ]
        if not entries:
            errors.append(
                "docs/design/architecture/data-entities.json does not catalogue "
                "architecture_review_calendar"
            )
        else:
            entry = entries[0]
            require(
                entry.get("created_in") == MIGRATION.name,
                f"catalogue created_in is {entry.get('created_in')!r}, expected {MIGRATION.name!r}",
            )
            require(
                entry.get("tenancy") == "force",
                f"catalogue tenancy is {entry.get('tenancy')!r}, expected 'force'",
            )
            require(
                entry.get("context") == "architecture",
                f"catalogue context is {entry.get('context')!r}, expected 'architecture'",
            )
            require(
                bool(str(entry.get("definition", "")).strip()),
                "catalogue architecture_review_calendar has no definition",
            )
            columns = {
                column.get("name")
                for column in entry.get("columns", [])
                if isinstance(column, dict)
            }
            for column in (
                "id",
                "tenant_id",
                "waiver_id",
                "next_review_at",
                "pdca_stage",
                "cadence",
                "owner_user_id",
                "reviewer_user_id",
                "status",
                "version",
                "created_at",
                "updated_at",
            ):
                require(
                    column in columns,
                    f"catalogue architecture_review_calendar omits column {column}",
                )
            terms = {
                item.get("term")
                for item in catalogue.get("glossary", [])
                if isinstance(item, dict)
            }
            require(
                entry.get("glossary_term") in terms,
                "catalogue architecture_review_calendar glossary_term is not in the glossary",
            )
        require(
            "`architecture_review_calendar`" in data_doc,
            "docs/design/architecture/data-architecture.md does not list "
            "architecture_review_calendar",
        )

# 4. Store and action wiring: waive -> do, renew -> check, close -> act; tenant-scoped read;
#    governance.dashboard commitments carry the calendar; no new action name.
for fn, stage in (
    ("pub async fn waive_tx(", '"do"'),
    ("pub async fn renew_waiver_tx(", '"check"'),
    ("pub async fn close_waiver_tx(", '"act"'),
):
    body = block(store, fn)
    if not body:
        errors.append(f"crates/store/src/architecture.rs has no {fn}")
        continue
    require(
        "upsert_review_calendar_tx(" in body,
        f"{fn} does not record/advance the review calendar",
    )
    require(
        stage in body,
        f"{fn} does not map its waiver transition to PDCA stage {stage}",
    )
# Finding 5: the grant records `plan` (scheduled) and advances to `do` (active), so the stored
# lifecycle exercises plan -> do -> check -> act.
waive_body = block(store, "pub async fn waive_tx(")
plan_at = waive_body.find('"plan"')
do_at = waive_body.find('"do"')
require(
    plan_at >= 0 and do_at >= 0 and plan_at < do_at,
    "waive_tx records PDCA stage plan (scheduled) before advancing to do (active)",
)
require(
    "scheduled" in waive_body and '"active"' in waive_body,
    "waive_tx stores the plan row scheduled and the do row active",
)
reviews_waive_body = block(actions, "async fn architecture_reviews_waive(")
require(
    '"pdca_stage": "plan"' in reviews_waive_body
    and '"pdca_stage": "do"' in reviews_waive_body
    and "architecture_waiver.planned" in reviews_waive_body,
    "architecture.reviews_waive emits lifecycle events carrying plan then do",
)
upsert = block(store, "async fn upsert_review_calendar_tx(")
require(
    bool(upsert) and "architecture_review_calendar" in upsert and "pdca_stage" in upsert,
    "crates/store/src/architecture.rs has no upsert_review_calendar_tx calendar writer",
)
read_fn = block(store, "pub async fn list_review_calendar_tx(")
require(
    bool(read_fn),
    "crates/store/src/architecture.rs has no list_review_calendar_tx tenant-scoped read",
)
require(
    "WHERE c.tenant_id = $1" in read_fn,
    "list_review_calendar_tx is not tenant-scoped (missing tenant_id filter)",
)
require(
    "architecture_review_calendar" in read_fn,
    "list_review_calendar_tx does not read architecture_review_calendar",
)

for fn, target, stage in (
    ("async fn architecture_reviews_waive(", "store::architecture::waive_tx(", '"do"'),
    ("async fn architecture_waivers_renew(", "store::architecture::renew_waiver_tx(", '"check"'),
    ("async fn architecture_waivers_close(", "store::architecture::close_waiver_tx(", '"act"'),
):
    body = block(actions, fn)
    if not body:
        errors.append(f"crates/actions/src/architecture.rs has no {fn}")
        continue
    require(target in body, f"{fn} does not call {target}")
    require(
        f'"pdca_stage": {stage}' in body,
        f"{fn} does not emit the PDCA stage {stage} on its lifecycle event",
    )
for name in re.findall(r'name\s*=\s*"([^"]+)"', actions):
    require(
        "calendar" not in name.lower(),
        f"a new action name was added for the calendar: {name}",
    )
if actions_json_text:
    try:
        registry = json.loads(actions_json_text)
    except json.JSONDecodeError as error:
        errors.append(f"docs/design/data/actions.json is invalid JSON: {error}")
    else:
        names = registry.get("actions", registry.get("items", [])) if isinstance(
            registry, dict
        ) else registry
        for name in names:
            text_name = name.get("name") if isinstance(name, dict) else str(name)
            require(
                "calendar" not in (text_name or "").lower(),
                f"docs/design/data/actions.json added a calendar action: {text_name}",
            )
dashboard = block(compliance, "async fn governance_dashboard(")
if not dashboard:
    errors.append("crates/actions/src/compliance.rs has no governance_dashboard handler")
else:
    require(
        "store::architecture::list_review_calendar_tx(" in dashboard,
        "governance_dashboard does not read the stored review calendar",
    )
    require(
        'subject_kind: "review_calendar"' in dashboard,
        "governance_dashboard commitments do not carry the review calendar subject_kind",
    )
    require(
        '"waiver_reassessment"' in dashboard,
        "governance_dashboard commitments do not carry waiver_reassessment entries",
    )
    require(
        "record.pdca_stage" in dashboard,
        "governance_dashboard commitments do not expose the PDCA stage",
    )
    require(
        '"completed" => "completed".to_owned()' in dashboard,
        "governance_dashboard serves completed review-calendar rows with status completed",
    )
    require(
        '!matches!(record.status.as_str(), "scheduled" | "active")' not in dashboard,
        "governance_dashboard no longer drops completed review-calendar rows",
    )

# 5. The waiver-cycle test exercises all three actions and asserts calendar stages and read-back.
if test:
    for needle in (
        "architecture.reviews_waive",
        "architecture.waivers_renew",
        "architecture.waivers_close",
        "list_review_calendar_tx",
        "governance.dashboard",
        "review_calendar",
        "pdca_stage",
        '"do"',
        '"check"',
        '"act"',
        '"plan"',
        "payload->>'pdca_stage'",
        'vec!["plan", "do", "check", "act"]',
        "the completed review calendar is readable in the tenant",
        'completed["status"], "completed"',
        "fn waiver_renew_and_close_lifecycle_with_evidence()",
        "fn waiver_owner_who_requested_the_contract_can_close_it()",
    ):
        require(needle in test, f"crates/actions/tests/governance_waiver.rs does not exercise {needle!r}")
require(
    "leaves the commitments calendar" not in test,
    "the waiver test no longer asserts that the completed calendar row leaves the served read",
)
require(
    test_defined(API_TEST, "one_level_and_a_dated_waiver"),
    "crates/api/tests/architecture_compliance.rs lost one_level_and_a_dated_waiver",
)

# 6. The bound test names still match scripts/claims/write-bindings.json and exist.
expected_bindings = {
    "architecture.reviews_waive": (
        "crates/api/tests/architecture_compliance.rs::one_level_and_a_dated_waiver"
    ),
    "architecture.waivers_renew": (
        "crates/actions/tests/governance_waiver.rs::waiver_renew_and_close_lifecycle_with_evidence"
    ),
    "architecture.waivers_close": (
        "crates/actions/tests/governance_waiver.rs::waiver_owner_who_requested_the_contract_can_close_it"
    ),
}
bindings = {}
if bindings_text:
    try:
        binding_doc = json.loads(bindings_text)
        bindings = binding_doc.get("bindings", {})
    except json.JSONDecodeError as error:
        errors.append(f"scripts/claims/write-bindings.json is invalid JSON: {error}")
    for action, target in expected_bindings.items():
        bound = bindings.get(action, {}).get("target") if isinstance(bindings, dict) else None
        require(
            bound == target,
            f"write-bindings.json target for {action} is {bound!r}, expected {target!r}",
        )
        if bound:
            file_part, _, fn_part = bound.partition("::")
            path = Path(file_part)
            if not path.is_file():
                errors.append(f"binding target file for {action} is missing: {file_part}")
            else:
                require(
                    test_defined(path, fn_part),
                    f"binding target test {fn_part} is missing from {file_part}",
                )

# 7. Claims rows consistent: UNPROVEN bound to an existing test prints live-pending; PROVEN
#    requires a recorded write-run receipt bound to the existing test.
pending_notes = []
if claims_text:
    try:
        claims = json.loads(claims_text)
        rows = {row.get("id"): row for row in claims.get("rows", []) if isinstance(row, dict)}
    except json.JSONDecodeError as error:
        errors.append(f"docs/evidence/claims.json is invalid JSON: {error}")
        rows = {}
    for action, target in expected_bindings.items():
        row = rows.get(f"action:{action}")
        if row is None:
            errors.append(f"docs/evidence/claims.json has no row for action:{action}")
            continue
        verdict = row.get("verdict")
        bound = bindings.get(action, {}).get("target", "") if isinstance(bindings, dict) else ""
        file_part, _, fn_part = bound.partition("::")
        test_exists = bool(file_part) and Path(file_part).is_file() and test_defined(Path(file_part), fn_part)
        if verdict == "UNPROVEN":
            if test_exists:
                pending_notes.append(
                    f"live-pending: {action} UNPROVEN, bound to {bound} (test exists)"
                )
            else:
                errors.append(
                    f"{action} is UNPROVEN with no existing bound test ({bound!r})"
                )
        elif verdict == "PROVEN":
            proof = row.get("evidence", {})
            detail = proof.get("detail", {}) if isinstance(proof, dict) else {}
            require(
                isinstance(proof, dict) and proof.get("probe_id") == "write-run",
                f"{action} is PROVEN without a write-run probe receipt",
            )
            for field in ("run_id", "revision", "sha256", "test"):
                value = proof.get(field) if isinstance(proof, dict) else None
                if not value and isinstance(detail, dict):
                    value = detail.get(field)
                require(
                    bool(str(value or "").strip()),
                    f"{action} is PROVEN without receipt field {field}",
                )
            proof_test = None
            if isinstance(proof, dict):
                proof_test = proof.get("test") or detail.get("test")
            require(
                proof_test == fn_part and test_exists,
                f"{action} is PROVEN against {proof_test!r}, which is not the bound existing test {fn_part!r}",
            )
            proof_target = None
            if isinstance(proof, dict):
                proof_target = proof.get("target") or detail.get("target")
            if proof_target is not None:
                require(
                    proof_target == bound,
                    f"{action} PROVEN receipt target {proof_target!r} differs from binding {bound!r}",
                )
        else:
            errors.append(f"{action} has unrecognised verdict {verdict!r}")

# 8. The waiver live evidence records the executed 2026-12-29 cycle and invents no receipt.
if evidence:
    low = evidence.lower()
    fm = frontmatter(evidence)
    require(
        fm.get("status") == "executed",
        f"waiver-pdca-live-proof-prepared.md frontmatter status is {fm.get('status')!r}, expected 'executed'",
    )
    for phrase in (
        "live read-back 2026-12-29",
        "closed",
        "completed",
        "01a2c1cb-8cbe-7880-bc06-7a7a6025ac60",
        "01a2c1cb-9f0e-74bb-8364-75ab8fa9caad",
        "01a2c1cb-9f46-7610-80d2-ddb4c49a081a",
        "01a26100-44bd-70f7-bd43-3d1701600ed8",
        "01a260f9-567f-7bf9-a803-d62df315f434",
        "01a1cf1e-09dd-7580-99cc-de395f3e86cc",
        "2026-12-29T12:34:45Z",
    ):
        require(
            phrase.lower() in low,
            f"waiver-pdca-live-proof-prepared.md is missing the live state phrase {phrase!r}",
        )
    for needle in (
        "architecture.reviews_waive",
        "architecture.waivers_renew",
        "architecture.waivers_close",
        "architecture.reviews_record",
        "governance.dashboard",
        "architecture_review_calendar",
        "waiver_reassessment",
        "review_calendar",
        "pdca_stage",
        "closure_evidence",
        "plan",
        "do",
        "check",
        "act",
        "accepting asset owner",
        "requester",
        "reviewer",
        "Board",
        "PROVEN",
        "completed row stays readable",
        "owner distinct from the reviewer",
        "waiving actor is not the requester",
    ):
        require(
            needle in evidence or needle.lower() in low,
            f"waiver-pdca-live-proof-prepared.md is missing {needle!r}",
        )
    for stale in (
        "status: pending",
        "no live receipt is claimed",
        "no live waiver receipt exists",
        "the completion table below stays pending",
        "live-pending",
        "UNPROVEN",
    ):
        require(
            stale not in low,
            f"waiver-pdca-live-proof-prepared.md still claims the stale pending state: {stale!r}",
        )

# 9. The baseline §4/§7 record the stored calendar and the live waiver cycle honestly.
if "## 4. Waiver, risk acceptance and the PDCA cycle" not in baseline or "## 7. Open gaps" not in baseline:
    errors.append("governance-baseline.md has no §4/§7 sections")
else:
    sec4 = baseline.split("## 4. Waiver, risk acceptance and the PDCA cycle", 1)[1].split(
        "## 5.", 1
    )[0]
    sec7 = baseline.split("## 7. Open gaps", 1)[1]
    for needle in (
        "architecture_review_calendar",
        "0280_waiver_review_calendar.sql",
        "next_review_at",
        "pdca_stage",
        "plan | do | check | act",
        "architecture.reviews_waive",
        "architecture.waivers_renew",
        "architecture.waivers_close",
        "list_review_calendar_tx",
        "governance.dashboard",
        "waiver_reassessment",
        "review_calendar",
        "waiver-pdca-live-proof-prepared.md",
        "live read-back 2026-12-29",
        "01a2c1cb-8cbe-7880-bc06-7a7a6025ac60",
        "01a2c1cb-9f0e-74bb-8364-75ab8fa9caad",
        "01a2c1cb-9f46-7610-80d2-ddb4c49a081a",
        "closed v3",
        "`completed`, version 4",
    ):
        require(needle.lower() in sec4.lower(), f"governance-baseline §4 does not record {needle!r}")
    require(
        "waiver-pdca-live-proof-prepared.md" in sec7
        and "01a2c1cb-9f0e-74bb-8364-75ab8fa9caad" in sec7
        and "live read-back 2026-12-29" in sec7.lower(),
        "governance-baseline §7 does not record the live waiver cycle and its read-back",
    )
    require(
        "architecture_review_calendar" in sec7 and "0280" in sec7,
        "governance-baseline §7 does not record the stored review calendar",
    )
    require(
        "not stored" not in sec7,
        "governance-baseline §7 still says the review calendar is not stored",
    )
    require(
        "now a stored row" in sec4.lower() or "review calendar is stored" in baseline.lower(),
        "governance-baseline §4 does not record the review calendar as stored",
    )
    require(
        "stored lifecycle exercises `plan` → `do` → `check`" in sec4,
        "governance-baseline §4 does not record the stored lifecycle exercising plan -> do -> check -> act",
    )
    require(
        "completed row stays readable" in sec4,
        "governance-baseline §4 does not record that a completed calendar row stays readable",
    )
    require(
        "requester_is_waiver_owner" in sec4 and "accepting owner is distinct from the reviewer" in sec4,
        "governance-baseline §4 records the requester/reviewer waiver-owner rule accurately",
    )

if errors:
    for error in errors:
        print("FAIL:", error)
    sys.exit(1)
for note in pending_notes:
    print(note)
print(
    "ok: GOVP.3 waiver/PDCA review calendar (migration 0280, ledger, catalogue, RLS) wired "
    "through waive/renew/close and governance.dashboard commitments, exercised by tests, "
    "claims consistent, live waiver cycle executed 2026-12-29 recorded"
)
PY
  then fail=1; fi
}

case "$scenario" in
  GOVP.1) check_govp1 ;;
  GOVP.2) check_govp2 ;;
  GOVP.3) check_govp3 ;;
  "") check_govp1; check_govp2; check_govp3 ;;
  *)
    echo "usage: bash scripts/ci/tests/governance_followup.sh [GOVP.1|GOVP.2|GOVP.3]" >&2
    exit 2
    ;;
esac

if [ "$fail" -ne 0 ]; then
  echo "governance_followup: FAIL" >&2
  exit 1
fi
