#!/usr/bin/env bash
# WP-PRARCH — architecture procedure acceptance tests (PR-ARCH-01..PR-ARCH-14).
#
# Run from anywhere in the repository:
#   bash scripts/ci/tests/arch_procedure_acceptance.sh PRARCH.1
#   bash scripts/ci/tests/arch_procedure_acceptance.sh PRARCH.2
#   bash scripts/ci/tests/arch_procedure_acceptance.sh PRARCH.3
#   bash scripts/ci/tests/arch_procedure_acceptance.sh        # runs all three scenarios
#
# Reads committed source and docs only: no network, no clock, no database, no cargo compile.
# Each scenario prints one `ok: PRARCH.<n> ...` / `FAIL: PRARCH.<n> ...` line and exits non-zero
# on failure; unknown scenario exits 2. Negative fixtures mutate the real file contents in
# memory only and require each tampered test/doc fixture to be refused for the intended reason.
#
# @verify=PRARCH.1 every procedure PR-ARCH-01..14 has its Verify-named test file and a non-empty
#                  real #[tokio::test] function for every name listed on its Verify line, with
#                  at least one asserted invocation; negative fixtures (missing function, empty
#                  test body) are refused.
# @verify=PRARCH.2 each new test references only action names present in
#                  docs/design/data/actions.json (closed action set); statically checkable direct
#                  json inputs use real fields from the served request structs; negative
#                  fixtures (fake action name, missing function, empty test body, fake field)
#                  are refused.
# @verify=PRARCH.3 the evidence note is honest (locally authored source, preflight pending,
#                  live-pending; no approval/owner row), maps every PR-ARCH-01..14 to its test
#                  file and functions, and the procedure doc carries its 14 Verify lines naming
#                  the real tests crates/actions/tests/pr-arch-NN.rs::<fn> (not the source-draft
#                  "to create" placeholder); negative fixtures (dropped honesty phrase, upgraded
#                  live claim, dropped mapping, tampered Verify line, reverted source-draft
#                  Verify line) are refused.
#
# Exit codes: 0 pass, 1 check failed, 2 usage / unsupported scenario.
set -euo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
cd "$ROOT"

scenario="${1:-}"
if [[ -z "$scenario" ]]; then
  bash "$0" PRARCH.1
  bash "$0" PRARCH.2
  bash "$0" PRARCH.3
  exit $?
fi

case "$scenario" in
  PRARCH.1|PRARCH.2|PRARCH.3) ;;
  *)
    echo "FAIL: $scenario unknown scenario"
    exit 2
    ;;
esac

python3 -I - "$scenario" <<'PY'
import json
import re
import sys
from pathlib import Path

ROOT = Path.cwd()
TAG = sys.argv[1]

PROC = "docs/plans/procedures/architecture-and-pm-procedures.md"
ACTIONS = "docs/design/data/actions.json"
NOTE = "docs/evidence/architecture-buildout/pr-arch-acceptance/README.md"
SRC_DIR = ROOT / "crates/actions/src"

EXPECTED_PAIRS = {
    "01": [
        "request_and_baseline",
        "capability_and_resources",
        "validate_and_publish",
        "approval_records_the_approver",
    ],
    "02": [
        "capability_and_register",
        "gaps_measured_and_classified",
        "gap_maps_or_escalates",
        "board_decides_and_approves",
    ],
    "03": ["scope_and_evidence", "domains_and_gaps", "validate_approve_publish"],
    "04": [
        "load_gaps_and_target",
        "write_target_and_links",
        "layering_and_contract",
        "approval_records_the_approver",
    ],
    "05": [
        "declared_set_and_exit",
        "measured_and_tranche_diff",
        "state_table_artefact",
        "review_and_record",
    ],
    "06": [
        "three_state_records",
        "plateaus_and_exit_evidence",
        "ratify_and_baseline",
        "link_and_publish",
    ],
    "07": [
        "service_rows",
        "one_family_per_service",
        "spec_and_readiness",
        "contract_and_approval",
    ],
    "08": [
        "assemble_and_render",
        "publish_behind_gate",
        "fresh_verify_and_proof",
        "close_on_readback",
    ],
    "09": [
        "concern_prioritised",
        "solutions_and_tradeoffs",
        "decision_with_evidence",
        "board_gate",
    ],
    "10": [
        "enabler_beside_user_features",
        "measurable_nfr",
        "trace_to_artefact",
        "refusals",
    ],
    "11": [
        "contract_and_artefacts",
        "one_level_distinct_reviewer",
        "waiver_owner_and_dates",
        "phase_g_gate_checks",
    ],
    "12": [
        "plan_response_and_date",
        "record_waiver_fields_and_owner",
        "check_reassessment_and_risk",
        "owner_renew_or_close",
    ],
    "13": [
        "phase_profile_and_contract",
        "mandatory_artefacts_approved",
        "phase_g_and_h_conditions",
        "advance_or_refuse",
    ],
    "14": [
        "open_draft_with_charter",
        "draft_cannot_govern",
        "convene_and_sit",
        "delegated_decision_and_edit_refusal",
    ],
}

PROCEDURES = [f"{n:02d}" for n in range(1, 15)]
ORDER = {"preliminary": 0, "a": 1, "b": 2, "c": 3, "d": 4, "e": 5, "f": 6, "g": 7, "h": 8}


def fail(tag, message):
    print(f"FAIL: {tag} {message}")
    raise SystemExit(1)


def read_text(rel, errors):
    try:
        return (ROOT / rel).read_text(encoding="utf-8")
    except OSError as exc:
        errors.append(f"{rel} is unreadable: {exc}")
        return ""


def parse_doc_verify(doc_text):
    """Extract {nn: [fn names]} from the Verify lines of the procedure document."""
    mapping = {}
    for nn in PROCEDURES:
        marker = f"### PR-ARCH-{nn} —"
        start = doc_text.find(marker)
        if start == -1:
            raise ValueError(f"procedure heading PR-ARCH-{nn} is missing")
        rest = doc_text[start + len(marker):]
        next_heading = rest.find("\n### PR-ARCH-")
        if next_heading != -1:
            rest = rest[:next_heading]
        else:
            next_section = rest.find("\n## ")
            if next_section != -1:
                rest = rest[:next_section]
        lines = rest.splitlines()
        verify_idx = next((i for i, line in enumerate(lines) if "`Verify:" in line), None)
        if verify_idx is None:
            raise ValueError(f"PR-ARCH-{nn} has no Verify line")
        block = []
        for line in lines[verify_idx:]:
            if not line.strip():
                break
            block.append(line)
        text_block = " ".join(block)
        names = []
        for match in re.finditer(
            r"(?:tests/pr-arch-(\d+)\.rs::|\.\.\.::)([a-z0-9_]+)", text_block
        ):
            file_nn, name = match.group(1), match.group(2)
            if file_nn is not None and file_nn != nn:
                raise ValueError(
                    f"PR-ARCH-{nn} Verify names the wrong file tests/pr-arch-{file_nn}.rs"
                )
            names.append(name)
        if not names:
            raise ValueError(f"PR-ARCH-{nn} Verify line lists no test names")
        mapping[nn] = names
    return mapping


def find_tokio_tests(text):
    """Return {fn_name: body} for every #[tokio::test...] async fn in a Rust file."""
    tests = {}
    lines = text.splitlines()
    for idx, line in enumerate(lines):
        if "#[tokio::test" not in line:
            continue
        cursor = idx + 1
        sig = None
        while cursor < len(lines):
            candidate = lines[cursor].strip()
            if candidate.startswith("async fn "):
                sig = candidate
                break
            if candidate == "" or candidate.startswith("//"):
                cursor += 1
                continue
            break
        if sig is None:
            continue
        match = re.match(r"async fn\s+([A-Za-z0-9_]+)\s*\(", sig)
        if not match:
            continue
        name = match.group(1)
        start_offset = sum(len(l) + 1 for l in lines[:cursor])
        brace = text.find("{", start_offset)
        if brace == -1:
            continue
        depth = 0
        in_str = False
        esc = False
        end = brace
        i = brace
        while i < len(text):
            ch = text[i]
            if in_str:
                if esc:
                    esc = False
                elif ch == "\\":
                    esc = True
                elif ch == '"':
                    in_str = False
            else:
                if ch == '"':
                    in_str = True
                elif ch == "{":
                    depth += 1
                elif ch == "}":
                    depth -= 1
                    if depth == 0:
                        end = i + 1
                        break
            i += 1
        tests[name] = text[brace + 1 : end - 1]
    return tests


ASSERT_RE = re.compile(r"\bassert(?:_eq|_ne|_matches)?!\s*\(")
INVOKE_RE = re.compile(
    r"(\.invoke\(|\binvoke\(|arch::(?:call|ok|created|call_as|created_as|tailor|tailor_adopted|"
    r"advance|live_contract|approve_contract|approve_artifact|artifact|artifact_extra|project|"
    r"open_board|raw_project)\s*\()"
)
PLACEHOLDER_RE = re.compile(r"\b(?:todo|unimplemented)!\s*\(")


def check_test_file(nn, names, file_text):
    errors = []
    tests = find_tokio_tests(file_text)
    for name in names:
        if name not in tests:
            errors.append(
                f"pr-arch-{nn}.rs is missing #[tokio::test] async fn {name}"
            )
            continue
        body = tests[name]
        if not body.strip():
            errors.append(f"pr-arch-{nn}.rs::{name} has an empty body")
            continue
        if PLACEHOLDER_RE.search(body):
            errors.append(f"pr-arch-{nn}.rs::{name} is a placeholder, not a test")
        if not ASSERT_RE.search(body):
            errors.append(f"pr-arch-{nn}.rs::{name} carries no assertion")
        if not INVOKE_RE.search(body):
            errors.append(f"pr-arch-{nn}.rs::{name} makes no asserted action invocation")
    return errors


def scenario_one():
    errors = []
    doc = read_text(PROC, errors)
    if errors:
        fail("PRARCH.1", errors[0])
    try:
        doc_map = parse_doc_verify(doc)
    except ValueError as exc:
        fail("PRARCH.1", f"procedure Verify parse: {exc}")
    if doc_map != EXPECTED_PAIRS:
        fail(
            "PRARCH.1",
            "procedure Verify names differ from the accepted PR-ARCH mapping: "
            f"doc={doc_map}",
        )
    first_file_text = ""
    for nn in PROCEDURES:
        rel = f"crates/actions/tests/pr-arch-{nn}.rs"
        text = read_text(rel, errors)
        if not text:
            continue
        if not first_file_text:
            first_file_text = text
        errors.extend(check_test_file(nn, doc_map[nn], text))
    if errors:
        fail("PRARCH.1", errors[0] + f" ({len(errors)} errors)")

    # Negative fixtures: a missing function and an empty test body must be refused.
    missing_fn = first_file_text.replace(
        "async fn request_and_baseline()", "async fn renamed_request()", 1
    )
    missing_errors = check_test_file("01", doc_map["01"], missing_fn)
    if not any("is missing #[tokio::test] async fn" in e for e in missing_errors):
        fail(
            "PRARCH.1",
            f"negative fixture: a missing Verify-named function was not refused for that reason: {missing_errors[:2]}",
        )
    empty_body = re.sub(
        r"(#\[tokio::test[^\n]*\]\s*\nasync fn request_and_baseline\(\)\s*\{)(.*?)(\n\})",
        r"\1\3",
        first_file_text,
        count=1,
        flags=re.S,
    )
    empty_errors = check_test_file("01", doc_map["01"], empty_body)
    if empty_body == first_file_text or not any("has an empty body" in e for e in empty_errors):
        fail(
            "PRARCH.1",
            f"negative fixture: an empty test body was not refused for that reason: {empty_errors[:2]}",
        )

    print(
        "ok: PRARCH.1 all 14 PR-ARCH procedures have Verify-named real tokio tests with "
        "asserted invocations; missing-fn and empty-body fixtures refused"
    )


# ── PRARCH.2 ─────────────────────────────────────────────────────────────────────────────

ACTION_LITERAL_RE = re.compile(r'"((?:[^"\\]|\\.)*)"')
DOTTED_RE = re.compile(r"^[a-z][a-z0-9_]*(\.[a-z][a-z0-9_]*)+$")
ACTION_NAME_RE = re.compile(r'name\s*=\s*"([^"]+)"')


def parse_action_schema():
    """Return {action: (input_type or None)} and {struct: set(fields)} from actions source."""
    action_to_type = {}
    struct_fields = {}
    files = sorted(SRC_DIR.rglob("*.rs"))
    for path in files:
        try:
            text = path.read_text(encoding="utf-8")
        except OSError:
            continue
        for match in re.finditer(r"pub struct\s+(\w+)\s*\{(.*?)\n\}", text, re.S):
            name, body = match.group(1), match.group(2)
            fields = set()
            for field in re.finditer(r"\bpub\s+([a-z_][a-z0-9_]*)\s*:", body):
                fields.add(field.group(1))
            struct_fields.setdefault(name, set()).update(fields)
        for attr in re.finditer(r"#\[crate::action\((.*?)\)\]", text, re.S):
            block = attr.group(1)
            name_match = ACTION_NAME_RE.search(block)
            if not name_match:
                continue
            action_name = name_match.group(1)
            tail = text[attr.end():]
            fn_match = re.search(r"async\s+fn\s+\w+\s*\((.*?)\)\s*->", tail, re.S)
            if not fn_match:
                continue
            params = " ".join(fn_match.group(1).split())
            input_match = re.search(r"\binput\s*:\s*([A-Za-z_][A-Za-z0-9_:]*)", params)
            input_type = None
            if input_match:
                input_type = input_match.group(1).split("::")[-1]
            action_to_type[action_name] = input_type
    return action_to_type, struct_fields


def extract_json_keys(text, start):
    """Parse the top-level keys of the json! object starting at/after `start`."""
    idx = text.find("json!", start)
    if idx == -1 or idx - start > 160:
        return None
    if ";" in text[start:idx] or ".await" in text[start:idx]:
        return None
    brace = text.find("{", idx)
    if brace == -1 or brace - idx > 12:
        return None
    keys = []
    depth = 0
    paren = 0
    bracket = 0
    i = brace
    while i < len(text):
        ch = text[i]
        if ch == '"':
            j = i + 1
            esc = False
            while j < len(text):
                if esc:
                    esc = False
                elif text[j] == "\\":
                    esc = True
                elif text[j] == '"':
                    break
                j += 1
            if j >= len(text):
                return None
            literal = text[i + 1 : j]
            k = j + 1
            while k < len(text) and text[k] in " \t\n\r":
                k += 1
            if depth == 1 and paren == 0 and bracket == 0 and k < len(text) and text[k] == ":":
                keys.append(literal)
            i = j + 1
            continue
        if ch == "{":
            depth += 1
        elif ch == "}":
            depth -= 1
            if depth == 0:
                return keys
        elif ch == "(":
            paren += 1
        elif ch == ")":
            paren -= 1
        elif ch == "[":
            bracket += 1
        elif ch == "]":
            bracket -= 1
        i += 1
    return None

def check_closed_actions_and_fields(files_text, actions, action_to_type, struct_fields):
    errors = []
    for rel, text in files_text.items():
        action_literals = []
        for match in ACTION_LITERAL_RE.finditer(text):
            literal = match.group(1)
            if DOTTED_RE.match(literal):
                if literal not in actions:
                    errors.append(
                        f"{rel}: {literal!r} is not in docs/design/data/actions.json (closed action set)"
                    )
                else:
                    action_literals.append((literal, match.start(), match.end()))
        if not any(lit in actions for lit, _, _ in action_literals):
            errors.append(f"{rel}: references no served action name")
        # Static field check for direct json! inputs following an action literal in a call.
        for literal, _start, end in action_literals:
            keys = extract_json_keys(text, end)
            if keys is None:
                continue
            input_type = action_to_type.get(literal)
            if not input_type or input_type not in struct_fields:
                continue
            allowed = set(struct_fields[input_type]) | {"limit", "cursor"}
            unknown = [key for key in keys if key not in allowed]
            if unknown:
                errors.append(
                    f"{rel}: {literal} input names field(s) {unknown} not in {input_type}"
                )
    return errors


def scenario_two():
    errors = []
    actions_doc = read_text(ACTIONS, errors)
    if errors:
        fail("PRARCH.2", errors[0])
    try:
        actions = set(json.loads(actions_doc)["actions"])
    except (KeyError, TypeError, ValueError) as exc:
        fail("PRARCH.2", f"actions.json is unreadable: {exc}")
    action_to_type, struct_fields = parse_action_schema()
    files_text = {}
    for nn in PROCEDURES:
        rel = f"crates/actions/tests/pr-arch-{nn}.rs"
        text = read_text(rel, errors)
        if text:
            files_text[rel] = text
    if errors:
        fail("PRARCH.2", errors[0])
    errors.extend(check_closed_actions_and_fields(files_text, actions, action_to_type, struct_fields))
    if errors:
        fail("PRARCH.2", errors[0] + f" ({len(errors)} errors)")

    # Negative fixtures: fake action name, fake field name, missing fn and empty body.
    fake_action = {
        rel: text.replace('"cards.create"', '"prarch.fake_action"', 1)
        for rel, text in list(files_text.items())[:1]
    }
    fake_action_errors = check_closed_actions_and_fields(
        fake_action, actions, action_to_type, struct_fields
    )
    if not any("prarch.fake_action" in e and "closed action set" in e for e in fake_action_errors):
        fail(
            "PRARCH.2",
            f"negative fixture: a fake action name was not refused for that reason: {fake_action_errors[:2]}",
        )

    # Pick a direct json call with a known input struct for a fake-field fixture.
    fake_field_errors = []
    for rel, text in files_text.items():
        modified = text.replace('"project_id": project', '"prarch_fake_field": project', 1)
        if modified != text:
            fake_field_errors = check_closed_actions_and_fields(
                {rel: modified}, actions, action_to_type, struct_fields
            )
            if fake_field_errors:
                break
    if not any("prarch_fake_field" in e and "input names field(s)" in e for e in fake_field_errors):
        fail(
            "PRARCH.2",
            f"negative fixture: a fake input field name was not refused for that reason: {fake_field_errors[:2]}",
        )

    doc = read_text(PROC, errors)
    doc_map = EXPECTED_PAIRS
    first_rel, first_text = next(iter(files_text.items()))
    nn = first_rel.split("pr-arch-")[1].split(".")[0]
    missing_errors = check_test_file(nn, doc_map[nn], first_text.replace("async fn request_and_baseline()", "async fn renamed_request()", 1) if nn == "01" else first_text.replace("async fn capability_and_register()", "async fn renamed_request()", 1))
    if not any("is missing #[tokio::test] async fn" in e for e in missing_errors):
        fail(
            "PRARCH.2",
            f"negative fixture: a missing function was not refused for that reason: {missing_errors[:2]}",
        )
    empty_body = re.sub(
        r"(#\[tokio::test[^\n]*\]\s*\nasync fn [a-z0-9_]+\(\)\s*\{)(.*?)(\n\})",
        r"\1\3",
        first_text,
        count=1,
        flags=re.S,
    )
    empty_errors = check_test_file(nn, doc_map[nn], empty_body)
    if empty_body == first_text or not any("has an empty body" in e for e in empty_errors):
        fail(
            "PRARCH.2",
            f"negative fixture: an empty test body was not refused for that reason: {empty_errors[:2]}",
        )

    print(
        "ok: PRARCH.2 every PR-ARCH test references only actions in actions.json with real "
        "struct fields where statically checkable; fake-action, fake-field, missing-fn and "
        "empty-body fixtures refused"
    )


def scenario_three():
    errors = []
    note = read_text(NOTE, errors)
    doc = read_text(PROC, errors)
    if errors:
        fail("PRARCH.3", errors[0])
    try:
        doc_map = parse_doc_verify(doc)
    except ValueError as exc:
        fail("PRARCH.3", f"procedure Verify parse: {exc}")

    def check_note(text, doc_text, doc_names):
        errs = []
        lower = text.lower()
        for phrase in ["locally authored source", "preflight pending", "live-pending"]:
            if phrase not in lower:
                errs.append(f"note is missing the honesty phrase {phrase!r}")
        if "architecture-and-pm-procedures.md" not in text:
            errs.append("note does not name the procedure document")
        if "no approval row" not in lower or "no owner row" not in lower:
            errs.append("note does not state that no approval/owner row is written")
        for forbidden in [
            "live-verified",
            "preflight passed",
            "ci green",
            "approved_by recorded",
            "owner row written",
        ]:
            if forbidden in lower:
                errs.append(f"note makes an unearned claim: {forbidden!r}")
        if "docs/evidence/architecture-buildout/pr-arch-acceptance" not in text:
            errs.append("note does not cite its evidence directory")
        for nn in PROCEDURES:
            rel = f"crates/actions/tests/pr-arch-{nn}.rs"
            if rel not in text:
                errs.append(f"note does not map PR-ARCH-{nn} to {rel}")
            for name in doc_names.get(nn, []):
                if name not in text:
                    errs.append(f"note does not name PR-ARCH-{nn} function {name}")
        # Procedure doc integrity: all headings, draft status, version 2, and the 14 Verify
        # lines name the real tests under crates/actions/tests/pr-arch-NN.rs (the source-draft
        # "to create" placeholder is gone).
        if "status: draft" not in doc_text or "version: 2" not in doc_text:
            errs.append("procedure document status/version header changed")
        if "`Verify: to create at" in doc_text:
            errs.append("procedure document still carries a source-draft `Verify: to create at` line")
        for nn in PROCEDURES:
            if f"### PR-ARCH-{nn} —" not in doc_text:
                errs.append(f"procedure document is missing heading PR-ARCH-{nn}")
            marker = f"crates/actions/tests/pr-arch-{nn}.rs::"
            if marker not in doc_text:
                errs.append(
                    f"procedure document PR-ARCH-{nn} Verify line does not name the real test path {marker}"
                )
        if doc_names != EXPECTED_PAIRS:
            errs.append("procedure document Verify names differ from the accepted PR-ARCH mapping")
        return errs

    errors = check_note(note, doc, doc_map)
    if errors:
        fail("PRARCH.3", errors[0] + f" ({len(errors)} errors)")

    # Negative fixtures: each must be refused for the intended reason.
    mutations = [
        (
            "dropped honesty phrase",
            note.replace("preflight pending", "compile not yet checked"),
            doc,
            "honesty phrase 'preflight pending'",
        ),
        (
            "upgraded live claim",
            note.replace("live-pending", "live-verified"),
            doc,
            "unearned claim: 'live-verified'",
        ),
        (
            "dropped procedure mapping",
            note.replace("crates/actions/tests/pr-arch-01.rs", "crates/actions/tests/elsewhere.rs"),
            doc,
            "note does not map PR-ARCH-01 to crates/actions/tests/pr-arch-01.rs",
        ),
        (
            "tampered Verify line",
            note,
            doc.replace(
                "`Verify: crates/actions/tests/pr-arch-01.rs::request_and_baseline`",
                "`Verify: crates/actions/tests/pr-arch-99.rs::request_and_baseline`",
            ),
            "Verify line does not name the real test path crates/actions/tests/pr-arch-01.rs::",
        ),
        (
            "reverted source-draft Verify line",
            note,
            doc.replace(
                "`Verify: crates/actions/tests/pr-arch-01.rs::request_and_baseline`",
                "`Verify: to create at tests/pr-arch-01.rs::request_and_baseline`",
            ),
            "still carries a source-draft `Verify: to create at` line",
        ),
    ]
    for label, mutated_note, mutated_doc, needle in mutations:
        fixture_errors = check_note(mutated_note, mutated_doc, doc_map)
        if not any(needle in e for e in fixture_errors):
            fail(
                "PRARCH.3",
                f"negative fixture: {label} was not refused for {needle!r}: {fixture_errors[:2]}",
            )

    print(
        "ok: PRARCH.3 evidence note is honest (locally authored source, preflight pending, "
        "live-pending), maps all 14 procedures and functions, and the procedure doc carries "
        "its 14 real test-path Verify lines; all negative fixtures refused"
    )


try:
    if TAG == "PRARCH.1":
        scenario_one()
    elif TAG == "PRARCH.2":
        scenario_two()
    else:
        scenario_three()
except SystemExit:
    raise
except Exception as exc:  # noqa: BLE001 — harness must fail closed with a readable line
    print(f"FAIL: {TAG} unexpected harness error: {exc!r}")
    raise SystemExit(1)
PY
