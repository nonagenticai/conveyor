#!/usr/bin/env bash
# conveyor — prepared architecture maturity re-assessment evidence pack (MATR.1).
#
# One scenario per `@verify` id. Run from anywhere in the repository:
#   bash scripts/ci/tests/arch_maturity_reassessment.sh MATR.1
# Reads committed source and docs only: no network, no clock, no database, no cargo compile.
#
# Exit codes: 0 pass, 1 check failed, 2 usage / unsupported scenario.
#
# @verify=MATR.1 the prepared maturity re-assessment evidence pack exists, names all nine
#                 MATURITY_DIMENSIONS keys (cross-checked against crates/domain/src/architecture.rs),
#                 states prepared / Board-pending with no approval claimed, carries the recorded
#                 2026-11-19 baseline values and a proposed integer score 0-5 per dimension, cites
#                 the recorded baseline receipt and maturity model, and the current-state
#                 `to measure` register closes items 3/9/10 with measured facts (with negative
#                 fixtures proving a dropped dimension or an approval claim fails the check).
set -euo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
cd "$ROOT"

scenario="${1:-}"
fail=0

run_check() {
  local tag="$1"
  if ! python3 -I - "$tag" <<'PY'
import importlib.util
import json
import re
import sys
import tempfile
from collections import Counter
from pathlib import Path

sys.dont_write_bytecode = True

tag = sys.argv[1]
ROOT = Path.cwd()
ERRORS = []

DOC_REL = "docs/evidence/architecture-preliminary/maturity-reassessment-2026-12-22.md"
CURRENT_REL = "docs/plans/architecture/current-state.md"
DOMAIN_REL = "crates/domain/src/architecture.rs"
RECEIPT_REL = "docs/evidence/t9-live/architecture-reads-20261210T194140Z.json"
MODEL_REL = "docs/plans/architecture/preliminary/architecture-maturity-model.md"
DATA_ENTITIES_REL = "docs/design/architecture/data-entities.json"
DATA_ARCH_REL = "docs/design/architecture/data-architecture.md"
V2_COVERAGE_REL = "docs/evidence/v2-coverage.json"
ADM_JSON_REL = "docs/conveyor-strategy-architecture-2026-12-19/05-model/ADM-PHASE-ARTEFACTS.json"
ADM_DOC_REL = "docs/conveyor-strategy-architecture-2026-12-19/05-model/ADM-PHASES.md"
EXPECTED_LIVE_PENDING = {
    "ADM-B-GAP-02", "ADM-C-GAP-07", "ADM-F-GAP-03", "ADM-F-GAP-04",
    "ADM-G-GAP-05", "ADM-G-GAP-06", "ADM-G-GAP-07", "ADM-H-GAP-01", "ADM-H-GAP-02",
    "ADM-P-GAP-06",
}


def error(message):
    ERRORS.append(f"{tag} {message}")


def read(rel):
    try:
        return (ROOT / rel).read_text(encoding="utf-8")
    except OSError as exc:
        error(f"{rel} is unreadable: {exc}")
        return ""


def read_json(rel):
    text = read(rel)
    if not text:
        return {}
    try:
        return json.loads(text)
    except json.JSONDecodeError as exc:
        error(f"{rel} is not valid JSON: {exc}")
        return {}


def domain_dimensions():
    text = read(DOMAIN_REL)
    match = re.search(r"MATURITY_DIMENSIONS\s*:\s*\[&str;\s*(\d+)\]\s*=\s*\[(.*?)\];", text, re.S)
    if not match:
        error("crates/domain/src/architecture.rs MATURITY_DIMENSIONS block not found")
        return []
    dims = re.findall(r'"([a-z_]+)"', match.group(2))
    if int(match.group(1)) != len(dims) or len(dims) != 9:
        error(f"MATURITY_DIMENSIONS declares {match.group(1)} / {len(dims)} keys, expected 9")
    return dims


def recorded_baseline():
    receipt = read_json(RECEIPT_REL)
    groups = []
    for call in receipt.get("actions", []):
        if call.get("action") == "architecture.maturity_list":
            groups = call.get("output", {}).get("items", [])
            break
    if not groups:
        error(f"{RECEIPT_REL} has no architecture.maturity_list assessment group")
        return {}, "", []
    scores = {}
    ids = []
    stage = ""
    for group in groups:
        ids.append(group.get("assessment_id", ""))
        stage = group.get("stage", stage)
        for dim in group.get("dimensions", []):
            key, score = dim.get("key"), dim.get("score")
            if key in scores and scores[key] != score:
                error(f"receipt maturity groups disagree on {key}: {scores[key]} vs {score}")
            scores[key] = score
    if "baseline 2026-11-19" not in stage:
        error(f"receipt baseline stage does not carry baseline 2026-11-19: {stage!r}")
    return scores, stage, ids


def table_rows(section, cells_expected):
    rows = []
    for line in section.splitlines():
        stripped = line.strip()
        if not stripped.startswith("|") or not stripped.endswith("|"):
            continue
        cells = [c.strip() for c in stripped[1:-1].split("|")]
        if len(cells) != cells_expected:
            continue
        match = re.fullmatch(r"`([a-z_][a-z0-9_]*)`", cells[0])
        if not match:
            continue
        rows.append((match.group(1), cells))
    return rows


def validate_doc(text, dims, baseline, stage, ids):
    """Validate one maturity re-assessment document; returns a list of error strings."""
    errors = []
    if not text.startswith("---\n"):
        return ["evidence doc does not start with YAML frontmatter"]
    fm_match = re.match(r"^---\n(.*?)\n---\n", text, re.S)
    if not fm_match:
        return ["evidence doc frontmatter is not closed"]
    front = fm_match.group(1)

    required_front = (
        (r"(?m)^document:\s*evidence/architecture-preliminary/maturity-reassessment-2026-12-22\s*$",
         "frontmatter document id"),
        (r"(?m)^status:\s*prepared\s*$", "frontmatter status: prepared"),
        (r"(?m)^reviewer:\s*Board\s*$", "frontmatter reviewer: Board"),
        (r"(?m)^category:\s*evidence\s*$", "frontmatter category: evidence"),
        (r"(?m)^related_project:\s*T9\s*$", "frontmatter related_project: T9"),
        (r"(?m)^rationale:.*\bprepared\b.*\bBoard-pending\b", "frontmatter rationale prepared / Board-pending"),
    )
    for pattern, label in required_front:
        if not re.search(pattern, front):
            errors.append(f"missing {label}")

    # An approval claim is refused wherever it appears.
    approval_claims = (
        r"(?im)^\s*status:\s*(approved|adopted|proven|recorded)\b",
        r"(?im)^\s*(approval|approved_by|adopted_by|signed_by)\s*:",
        r"(?i)\b(approved|adopted|signed)\s+by\s+the\s+(architecture\s+)?board\b",
        r"(?i)\bboard\s+(has\s+)?(approved|adopted)\b",
    )
    for pattern in approval_claims:
        if re.search(pattern, text):
            errors.append(f"document claims an approval/adoption ({pattern})")

    for phrase in (
        "PREPARED PROPOSAL — BOARD-PENDING",
        "no owner/Board row",
        "no `architecture_maturity` row",
        "no adoption",
        "no live call",
        "live-pending",
        "architecture.maturity_assess",
        "the assessor proposes and never signs",
        "What this does not claim",
        "Sources",
    ):
        if phrase not in text:
            errors.append(f"document lacks the required status/scope phrase {phrase!r}")

    for needle in (
        RECEIPT_REL,
        MODEL_REL,
        "2026-11-19",
        stage,
        "ART.16",
    ):
        if needle and needle not in text:
            errors.append(f"document lacks required citation {needle!r}")
    for assessment_id in ids:
        if assessment_id and assessment_id not in text:
            errors.append(f"document does not name the recorded assessment id {assessment_id!r}")

    # Table 1 (section 1): key | dimension | baseline | proposed | basis.
    if "## 1." not in text or "## 2." not in text:
        errors.append("document lacks section 1 / section 2 headings")
        return errors
    section1 = text.split("## 1.", 1)[1].split("## 2.", 1)[0]
    rows = table_rows(section1, 5)
    seen = {}
    for key, cells in rows:
        if not re.fullmatch(r"\d+", cells[2]) or not re.fullmatch(r"\d+", cells[3]):
            errors.append(f"dimension {key} baseline/proposed score is not an integer: {cells[2]!r}/{cells[3]!r}")
            continue
        base, proposed = int(cells[2]), int(cells[3])
        if key in seen:
            errors.append(f"dimension {key} appears more than once in the proposed table")
        seen[key] = (base, proposed)
        if not (0 <= proposed <= 5):
            errors.append(f"dimension {key} proposed score {proposed} is outside 0-5")
        if key not in baseline:
            errors.append(f"dimension {key} is not in the recorded baseline receipt")
        elif base != baseline[key]:
            errors.append(f"dimension {key} baseline {base} != recorded baseline receipt {baseline[key]}")
        if not cells[4].strip():
            errors.append(f"dimension {key} has no one-line basis")
    if set(seen) != set(dims):
        missing = sorted(set(dims) - set(seen))
        extra = sorted(set(seen) - set(dims))
        errors.append(f"proposed table dimension set mismatch: missing={missing} extra={extra}")

    # Table 2 (section 2): side-by-side baseline receipt table must agree with table 1.
    if "## 3." in text:
        section2 = text.split("## 2.", 1)[1].split("## 3.", 1)[0]
        side = {}
        for key, cells in table_rows(section2, 3):
            if not re.fullmatch(r"\d+", cells[1]) or not re.fullmatch(r"\d+", cells[2]):
                errors.append(f"side-by-side {key} score is not an integer")
                continue
            side[key] = (int(cells[1]), int(cells[2]))
        if set(side) != set(dims):
            errors.append(f"side-by-side table dimension set mismatch: {sorted(set(side))}")
        for key in dims:
            if key in side and key in seen and side[key] != seen[key]:
                errors.append(f"side-by-side {key} {side[key]} != table 1 {seen[key]}")
            if key in side and key in baseline and side[key][0] != baseline[key]:
                errors.append(f"side-by-side {key} baseline {side[key][0]} != receipt {baseline[key]}")

    # A per-dimension evidence section exists for every key.
    for key in dims:
        if not re.search(rf"(?m)^### \d+\.\d+ `{re.escape(key)}`", text):
            errors.append(f"missing per-dimension evidence section for {key}")

    return errors


def validate_gap_register(payload, adm_doc, maturity_text):
    """Pin the ADM gap register totals and the 10 live-pending ids against the JSON and docs."""
    errors = []
    if not isinstance(payload, dict) or not payload:
        return ["ADM-PHASE-ARTEFACTS.json payload is missing or empty"]
    phases = ("phase_d", "phase_e", "phase_h", "phase_a", "phase_b", "phase_f", "phase_g",
              "phase_preliminary", "phase_c")
    gaps = []
    for phase in phases:
        block = payload.get(phase) or {}
        for gap in block.get("gaps") or []:
            if isinstance(gap, dict):
                gaps.append(gap)
    ids = [str(g.get("id", "")) for g in gaps]
    if len(gaps) != 53 or len(set(ids)) != 53:
        errors.append(f"ADM gap register holds {len(gaps)} rows ({len(set(ids))} unique), expected 53 unique rows")
    closed = set()
    live = set()
    for gap in gaps:
        gid = str(gap.get("id", ""))
        text = str(gap.get("text", ""))
        if ("closed 2026-12-22" in text or "closed-locally 2026-12-23" in text
                or "closed 2026-12-25" in text or "closed 2026-12-29" in text):
            closed.add(gid)
        elif "live-pending" in text.lower():
            live.add(gid)
        else:
            errors.append(f"ADM gap {gid} is neither closed 2026-12-22/2026-12-23/2026-12-25/2026-12-29 nor live-pending")
    if len(closed) != 43:
        errors.append(f"ADM gap register closed count is {len(closed)}, expected 43")
    if len(live) != 10:
        errors.append(f"ADM gap register live-pending count is {len(live)}, expected 10")
    if live != EXPECTED_LIVE_PENDING:
        errors.append(
            f"ADM gap live-pending ids differ: missing={sorted(EXPECTED_LIVE_PENDING - live)} "
            f"extra={sorted(live - EXPECTED_LIVE_PENDING)}"
        )
    for gid in sorted(EXPECTED_LIVE_PENDING):
        if gid not in adm_doc:
            errors.append(f"ADM-PHASES.md does not name live-pending gap {gid}")
        if gid not in maturity_text:
            errors.append(f"maturity-reassessment-2026-12-22.md does not name live-pending gap {gid}")
    for needle in ("Gap register (53 rows)", "Closure state (53 rows)", "43 closed",
                   "10 open — live-pending"):
        if needle not in adm_doc:
            errors.append(f"ADM-PHASES.md lacks the gap-register statement {needle!r}")
    # The maturity reassessment document is dated 2026-12-22 and keeps that snapshot's own
    # gap-register statement (33 closed / 20 live-pending); it is not rewritten by the session-30
    # live-act refresh.
    for needle in ("53-row ADM gap register", "33 rows closed", "20 rows live-pending",
                   "20 ADM gap rows"):
        if needle not in maturity_text:
            errors.append(f"maturity-reassessment-2026-12-22.md lacks the gap-register statement {needle!r}")
    for stale in ("24-row ADM gap register", "17 rows closed", "7 rows live-pending",
                  "seven ADM gap rows", "24 gap rows (17 closed / 7 live-pending)",
                  "49-row ADM gap register", "30 rows closed", "19 rows live-pending",
                  "19 ADM gap rows"):
        if stale in maturity_text:
            errors.append(f"maturity-reassessment-2026-12-22.md still carries stale gap claim {stale!r}")
    return errors


doc_text = read(DOC_REL)
dims = domain_dimensions()
baseline, stage, ids = recorded_baseline()

if doc_text:
    for message in validate_doc(doc_text, dims, baseline, stage, ids):
        error(message)

    adm_payload = read_json(ADM_JSON_REL)
    adm_doc = read(ADM_DOC_REL)
    for message in validate_gap_register(adm_payload, adm_doc, doc_text):
        error(message)

    # Negative fixture: a tampered gap register must fail validation.
    tampered_gap = json.loads(json.dumps(adm_payload)) if adm_payload else {}
    if tampered_gap:
        for phase in ("phase_d", "phase_e", "phase_h", "phase_a", "phase_f", "phase_g",
                      "phase_preliminary", "phase_c"):
            for gap in (tampered_gap.get(phase) or {}).get("gaps") or []:
                if isinstance(gap, dict) and gap.get("id") == "ADM-P-GAP-06":
                    gap["text"] = str(gap.get("text", "")).replace("live-pending", "closed 2026-12-22")
        if not validate_gap_register(tampered_gap, adm_doc, doc_text):
            error("negative fixture (tampered ADM gap register) unexpectedly passed validation")

    # Negative fixtures: a tampered temp copy must fail validation.
    with tempfile.TemporaryDirectory(prefix="matr-fixture-") as tmp:
        tmp_path = Path(tmp)

        # Fixture 1: drop a dimension key row from the proposed table.
        drop_key = "investment_strategy"
        tampered = "\n".join(
            line for line in doc_text.splitlines()
            if not re.match(rf"^\|\s*`{re.escape(drop_key)}`\s*\|", line.strip())
        )
        if tampered == doc_text:
            error("negative fixture could not locate the dimension row to drop")
        else:
            drop_file = tmp_path / "dropped-dimension.md"
            drop_file.write_text(tampered, encoding="utf-8")
            failures = validate_doc(drop_file.read_text(encoding="utf-8"), dims, baseline, stage, ids)
            if not failures:
                error("negative fixture (dropped dimension key) unexpectedly passed validation")

        # Fixture 2: claim a Board approval.
        claimed = doc_text.replace("status: prepared", "status: approved", 1)
        claimed += "\nApproved by the Board on 2026-12-22.\n"
        claim_file = tmp_path / "claimed-approval.md"
        claim_file.write_text(claimed, encoding="utf-8")
        failures = validate_doc(claim_file.read_text(encoding="utf-8"), dims, baseline, stage, ids)
        if not failures:
            error("negative fixture (approval claim) unexpectedly passed validation")

# Current-state `to measure` register: items 3, 9, 10 closed with measured facts; 1, 2, 4, 5, 6, 7 kept.
current = read(CURRENT_REL)
if current:
    marker = "### `to measure` register"
    if marker not in current:
        error(f"{CURRENT_REL} lacks the `to measure` register heading")
    else:
        register = current.split(marker, 1)[1]
        matches = list(re.finditer(r"(?m)^(\d+)\. ", register))
        items = {}
        for index, match in enumerate(matches):
            end = matches[index + 1].start() if index + 1 < len(matches) else len(register)
            items[int(match.group(1))] = register[match.end():end].strip()
        for number in range(1, 11):
            if number not in items:
                error(f"current-state register item {number} is missing")
        for number in (1, 2, 4, 5, 6, 7):
            if number in items and "~~" in items[number]:
                error(f"current-state register item {number} needs a live probe and must stay open, not struck through")

        item3 = items.get(3, "")
        for needle in (
            "derives 420 tables from the migrations",
            DATA_ENTITIES_REL,
            "420 tables in 13 bounded contexts; 5271 columns; 28 core entities",
            "remains to measure",
        ):
            if needle not in item3:
                error(f"current-state item 3 lacks {needle!r}")
        catalogue = read_json(DATA_ENTITIES_REL)
        entities = catalogue.get("entities", []) if isinstance(catalogue, dict) else []
        contexts = catalogue.get("contexts", {}) if isinstance(catalogue, dict) else {}
        columns = sum(len(e.get("columns") or []) for e in entities if isinstance(e, dict))
        core = sum(1 for e in entities if isinstance(e, dict) and e.get("core"))
        if len(entities) != 420 or len(contexts) != 13 or columns != 5271 or core != 28:
            error(
                f"{DATA_ENTITIES_REL} measures {len(entities)} tables / {len(contexts)} contexts / "
                f"{columns} columns / {core} core entities, expected 420 / 13 / 5271 / 28"
            )
        arch_doc = read(DATA_ARCH_REL)
        if "420 tables in 13 bounded contexts; 5271 columns; 28 core entities." not in arch_doc:
            error(f"{DATA_ARCH_REL} does not carry the generated 420/13/5271/28 line")

        item9 = items.get(9, "")
        for needle in (
            "2026-11-19",
            MODEL_REL,
            RECEIPT_REL,
            "maturity-reassessment-2026-12-22.md",
            "Board-pending",
            "architecture.maturity_assess",
        ):
            if needle not in item9:
                error(f"current-state item 9 lacks {needle!r}")

        item10 = items.get(10, "")
        for needle in (
            "`live` 22",
            "`legacy` 7",
            "`proposed` 5",
            "`unproven` 0",
            "docs/design/v2.js",
            "scripts/build-coverage.py",
            "docs/design/data/coverage.json",
            V2_COVERAGE_REL,
            "18 SPEC_V2 §10.5 destinations `exists`",
        ):
            if needle not in item10:
                error(f"current-state item 10 lacks {needle!r}")

        # Cross-check the static 34-screen classification from committed v2.js + build-coverage.py.
        try:
            spec = importlib.util.spec_from_file_location("coverage_builder", ROOT / "scripts" / "build-coverage.py")
            module = importlib.util.module_from_spec(spec)
            spec.loader.exec_module(module)
            rows, _ = module.screens(ROOT, proofs={}, apply_proofs=False)
            counts = Counter(row.get("status") for row in rows)
            expected = Counter({"live": 22, "legacy": 7, "proposed": 5})
            if counts != expected or len(rows) != 34:
                error(f"committed v2.js screens measure {dict(counts)} over {len(rows)} rows, expected {dict(expected)} over 34")
        except Exception as exc:  # noqa: BLE001 - report the fixture/import failure on the check
            error(f"could not measure committed screen classification: {exc}")

        v2 = read_json(V2_COVERAGE_REL)
        if v2:
            rows = v2.get("rows", [])
            destinations = [r for r in rows if isinstance(r, dict) and r.get("kind") == "destination"]
            if len(destinations) != 18 or any(r.get("verdict") != "exists" for r in destinations):
                error(f"{V2_COVERAGE_REL} destination rows are not 18 exists (got {len(destinations)})")
            ext = [r.get("id") for r in rows if isinstance(r, dict) and r.get("verdict") == "extend"]
            if ext:
                error(f"{V2_COVERAGE_REL} extend rows {ext} != [] (all 84 rows exist after #3266's ops.k8s_* and ops.git_* actions)")
            counts = v2.get("counts", {})
            if counts.get("exists") != 84 or counts.get("extend", 0) != 0 or counts.get("new", 0) != 0:
                error(f"{V2_COVERAGE_REL} counts {counts} != exists 84 / extend 0 / new 0")

if ERRORS:
    for line in ERRORS:
        print(f"FAIL: {line}", file=sys.stderr)
    sys.exit(1)
print(f"ok: {tag} prepared maturity re-assessment pack, nine dimensions, baseline receipt, Board-pending status and current-state register items 3/9/10 verified; negative fixtures fail closed")
PY
  then
    fail=1
  fi
}

case "$scenario" in
  MATR.1) run_check MATR.1 ;;
  *)
    echo "usage: bash scripts/ci/tests/arch_maturity_reassessment.sh MATR.1" >&2
    exit 2
    ;;
esac

if [ "$fail" -ne 0 ]; then
  echo "arch_maturity_reassessment: FAIL" >&2
  exit 1
fi
