#!/usr/bin/env bash
# closure_s07_artefact_standard.sh — the two S07 closure P1 findings are carried by OPEN S07 unit
# #3068 and their acceptance checks are green (#3068).
#
#   bash scripts/ci/tests/closure_s07_artefact_standard.sh [all|CLOWN.S07.1|CLOWN.S07.2]
#
# The S07 closure review (output-01a26618-8fa0-707f-8e28-8001bdcb7a01) records two P1 items:
#
#   Artefact standard (P1): the seven A-D artefacts are supplied by this pack;
#   `S07-artefact-standard` must be re-run after publication.
#
#   Lessons (P1): the tranche retro holds no S07 lesson; the unrecorded gate is the candidate
#   lesson.
#
# Both are carried in `docs/evidence/closure-open-items.json` by OPEN S07 unit #3068 (not the
# former CLOSED carrier #2094). This harness checks what is statically provable and measures the
# two acceptance checks honestly: it prints `ok: <id>` ONLY when the scenario's Then holds, and
# a `blocked: <id>` / `FAIL: <id>` line naming the exact blocker otherwise. It exits non-zero
# while any selected scenario is blocked.
#
# @verify=CLOWN.S07.1 — the ledger record `Artefact standard (P1)` is recorded in
#   docs/evidence/closure-open-items.json under carrier issue:3068, which resolves OPEN with the
#   S07 unit label in docs/design/data/issues.json / docs/evidence/closure-open-owners.json
#   (not former CLOSED carrier #2094); the seven Phase A-D artefacts are supplied by the S07
#   pack (docs/evidence/rework/tranche-4/rework-content-S07.json + snapshot artefact instances);
#   and the finding's acceptance check `S07-artefact-standard` passes in verify-project.py.
# @verify=CLOWN.S07.2 — the ledger record `Lessons (P1)` is recorded in
#   docs/evidence/closure-open-items.json under carrier issue:3068, which resolves OPEN with the
#   S07 unit label in docs/design/data/issues.json / docs/evidence/closure-open-owners.json
#   (not former CLOSED carrier #2094); and the finding's acceptance check passes — the tranche-4
#   retro records an S07 lesson with evidence (the unrecorded gate is the candidate lesson).
set -uo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
cd "$root"

want="${1:-all}"
case "$want" in
  all|CLOWN.S07.1|CLOWN.S07.2) ;;
  *)
    echo "usage: bash scripts/ci/tests/closure_s07_artefact_standard.sh [all|CLOWN.S07.1|CLOWN.S07.2]" >&2
    exit 2
    ;;
esac

ledger="docs/evidence/closure-open-items.json"
registry="docs/design/data/issues.json"
owners="docs/evidence/closure-open-owners.json"

fail=0
ok() { echo "ok: $1"; }
blocked() {
  echo "blocked: $1"
  echo "FAIL: $1" >&2
  fail=1
}
bad() { echo "FAIL: $1" >&2; fail=1; }

append_reason() { # current add
  if [ -n "$1" ]; then
    printf '%s; %s' "$1" "$2"
  else
    printf '%s' "$2"
  fi
}

tmp="$(mktemp -d "${TMPDIR:-/tmp}/closure-s07-3078.XXXXXX")"
trap 'rm -rf "$tmp"' EXIT

# Shared static proof: the S07 closure-review item (exact text) is in the carrier ledger under an
# OPEN S07 unit, resolved against the offline registry first and the owners supplement second.
# Prints a one-line evidence summary on success; prints the exact problem(s) and exits 1 on fail.
ledger_check() { # needle
  python3 -I - "$ledger" "$registry" "$owners" "$1" <<'PY'
import json
import sys

ledger_path, registry_path, owners_path, needle = sys.argv[1:5]
try:
    ledger = json.load(open(ledger_path, encoding="utf-8"))
    registry = json.load(open(registry_path, encoding="utf-8"))
    owners = json.load(open(owners_path, encoding="utf-8"))
except Exception as error:  # noqa: BLE001 - report the unreadable input as the blocker
    print(f"cannot read ledger/registry/owners: {error}")
    raise SystemExit(1)

reviews = [
    row
    for row in ledger.get("reviews", [])
    if row.get("review") == "output-01a26618-8fa0-707f-8e28-8001bdcb7a01"
    or "S07" in str(row.get("title") or "")
]
problems = []
if not reviews:
    problems.append("no S07 closure-review row in the carrier ledger")
else:
    matches = [
        item
        for row in reviews
        for item in (row.get("items") or [])
        if item.get("text") == needle
    ]
    if len(matches) != 1:
        problems.append(
            f"exact item text appears {len(matches)} time(s), expected 1: {needle[:60]!r}"
        )
    for item in matches:
        carrier = item.get("carrier")
        if carrier != "issue:3068":
            problems.append(f"item carrier is {carrier!r}, not issue:3068")
        if "3068" not in str(item.get("evidence") or ""):
            problems.append(f"item evidence does not name #3068: {item.get('evidence')!r}")
    for row in reviews:
        for item in row.get("items") or []:
            if item.get("carrier") == "issue:2094":
                problems.append("an S07 item is still carried by former CLOSED issue:2094")

registry_rows = {}
for row in registry.get("issues", []):
    try:
        registry_rows[int(row.get("number"))] = row
    except (TypeError, ValueError):
        continue
owners_rows = {}
for row in owners.get("issues", []):
    try:
        owners_rows[int(row.get("number"))] = row
    except (TypeError, ValueError):
        continue

def label_names(row):
    names = set()
    for label in row.get("labels") or []:
        if isinstance(label, str):
            names.add(label)
        elif isinstance(label, dict) and label.get("name"):
            names.add(str(label["name"]))
    return names

def state(row):
    return str(row.get("state") or "").strip().upper()

row = registry_rows.get(3068) or owners_rows.get(3068)
if row is None:
    problems.append("#3068 is absent from both the registry and the owners supplement")
else:
    if state(row) != "OPEN":
        problems.append(f"#3068 resolves {state(row) or 'unknown'}, not OPEN")
    labels = label_names(row)
    if "unit" not in labels:
        problems.append("#3068 is not labelled 'unit'")
    if "S07" not in labels:
        problems.append("#3068 is not labelled 'S07'")
    if "S07" not in str(row.get("title") or ""):
        problems.append(f"#3068 title names no S07 unit: {row.get('title')!r}")
for source_name, rows in (("registry", registry_rows), ("owners supplement", owners_rows)):
    found = rows.get(3068)
    if found is not None and state(found) != "OPEN":
        problems.append(f"#3068 is {state(found)} in the {source_name}, not OPEN")

former = registry_rows.get(2094) or owners_rows.get(2094)
former_state = state(former) if former is not None else "absent"
if former is not None and state(former) == "OPEN":
    problems.append("former carrier #2094 is OPEN; expected CLOSED")

if problems:
    print("; ".join(problems[:8]))
    raise SystemExit(1)
print(
    "item text present; carrier issue:3068 OPEN (labels unit,S07; "
    f"title {row.get('title')!r}); former carrier #2094 {former_state}"
)
PY
}

# Static proof that the seven mandatory Phase A-D artefacts are supplied by the S07 pack.
seven_artefacts_check() {
  python3 -I - <<'PY'
import json

expected = [
    ("a", "psa", "matrix", "Stakeholder Map \u2014 S07 Requirements and search (Phase A)"),
    ("a", "psa", "catalog", "Driver/Goal/Objective Catalog \u2014 S07 Requirements and search (Phase A)"),
    ("a", "psa", "catalog", "Requirements Catalog \u2014 S07 Requirements and search (Phase A)"),
    ("a", "psa", "diagram", "Solution Concept Diagram \u2014 S07 Requirements and search (Phase A)"),
    ("b", "hld", "diagram", "Business Capability Map \u2014 S07 Requirements and search (Phase B)"),
    ("c", "hld", "catalog", "Data Entity/Data Component Catalog \u2014 S07 Requirements and search (Phase C)"),
    ("d", "hld", "catalog", "Technology Standards Catalog \u2014 S07 Requirements and search (Phase D)"),
]
problems = []
try:
    pack = json.load(open("docs/evidence/rework/tranche-4/rework-content-S07.json", encoding="utf-8"))
    snapshot = json.load(open("docs/design/data/artefacts.json", encoding="utf-8"))
    architecture = json.load(open("docs/design/data/architecture.json", encoding="utf-8"))
    manifest = json.load(open("docs/architecture/s07/manifest.json", encoding="utf-8"))
except Exception as error:  # noqa: BLE001
    print(f"cannot read the S07 pack/snapshot: {error}")
    raise SystemExit(1)

arts = pack.get("artifacts") or []
if len(arts) != 7:
    problems.append(f"rework-content-S07.json carries {len(arts)} artefacts, expected 7")
for phase, plateau, kind, title in expected:
    if not any(
        a.get("title") == title
        and a.get("phase_code") == phase
        and a.get("plateau") == plateau
        and a.get("artifact_kind") == kind
        for a in arts
    ):
        problems.append(f"pack artefact absent or mismatched: {phase}/{plateau}/{kind} {title!r}")

project_id = "01a1d039-0d2c-7322-b2f9-4dd041153894"
instances = [
    doc.get("title")
    for doc in snapshot.get("documents", [])
    if doc.get("project_id") == project_id
    and doc.get("category") == "architecture-artifact-instance"
]
for _, _, _, title in expected:
    if title not in instances:
        problems.append(f"snapshot carries no architecture-artifact-instance for {title!r}")

approved = [
    row
    for row in architecture.get("artifacts", [])
    if row.get("project_id") == project_id
    and str(row.get("status") or "").strip().lower() == "approved"
]
if len(approved) < 7:
    problems.append(f"snapshot architecture.json carries {len(approved)} approved S07 artefacts, expected >= 7")
if manifest.get("project_key") != "S07" or manifest.get("schema") != "model-artefacts/v1":
    problems.append("docs/architecture/s07/manifest.json is not a model-artefacts/v1 S07 manifest")
if problems:
    print("; ".join(problems[:8]))
    raise SystemExit(1)
print(
    f"7 A-D artefacts supplied (pack=7, snapshot instances={len(instances)}, "
    f"approved architecture rows={len(approved)})"
)
PY
}

# Run the S07 snapshot manifest once (kind snapshot; command checks do not run in this mode).
# This is the acceptance check named in the artefact-standard item (`S07-artefact-standard`) and
# the analogous `S07-lessons` check. Writes S07.json under the evidence dir.
vp_artefact_result=""
vp_artefact_detail=""
vp_lessons_result=""
vp_lessons_detail=""
vp_rc=""
run_verify_project() {
  local rc=0
  mkdir -p "$tmp/vp"
  python3 -I scripts/verify-project.py --project S07 --kind snapshot \
    --evidence-dir "$tmp/vp" >"$tmp/vp.out" 2>&1 || rc=$?
  vp_rc="$rc"
  if [ ! -s "$tmp/vp/S07.json" ]; then
    vp_artefact_result="error"
    vp_artefact_detail="verify-project.py exited $rc without writing S07.json: $(tail -3 "$tmp/vp.out" | tr '\n' ' ')"
    vp_lessons_result="error"
    vp_lessons_detail="$vp_artefact_detail"
    return
  fi
  python3 -I - "$tmp/vp/S07.json" >"$tmp/vp.parsed" <<'PY'
import json
import sys

data = json.load(open(sys.argv[1], encoding="utf-8"))
checks = {row.get("id"): row for row in data.get("checks", [])}
for check_id in ("S07-artefact-standard", "S07-lessons"):
    row = checks.get(check_id) or {}
    result = row.get("result") or "absent"
    detail = str(row.get("detail") or "").replace("\n", " ")
    print(f"{check_id}\t{result}\t{detail}")
PY
  vp_artefact_result="$(awk -F '\t' '$1=="S07-artefact-standard"{print $2}' "$tmp/vp.parsed")"
  vp_artefact_detail="$(awk -F '\t' '$1=="S07-artefact-standard"{print $3}' "$tmp/vp.parsed")"
  vp_lessons_result="$(awk -F '\t' '$1=="S07-lessons"{print $2}' "$tmp/vp.parsed")"
  vp_lessons_detail="$(awk -F '\t' '$1=="S07-lessons"{print $3}' "$tmp/vp.parsed")"
}

# Exact systemic blocker detail for a failing S07-artefact-standard: the open package and the
# missing section from generate-standards' own findings output, plus how many subjects share it.
standards_blocker_detail() {
  local findings="$tmp/standards-findings.json"
  local rc=0
  python3 -I scripts/generate-standards.py --snapshot docs/design/data \
    --outputs-dir docs/design/docs --findings-out "$findings" >/dev/null 2>"$tmp/gen.err" || rc=$?
  if [ "$rc" -ne 0 ] || [ ! -s "$findings" ]; then
    printf 'generate-standards.py --findings-out exited %s: %s' "$rc" \
      "$(tail -2 "$tmp/gen.err" | tr '\n' ' ')"
    return
  fi
  python3 -I - "$findings" <<'PY'
import json
import sys

data = json.load(open(sys.argv[1], encoding="utf-8"))
findings = data.get("findings", [])
s07 = [
    f for f in findings
    if f.get("id") == "std-togaf-compliance-review-s07"
    or f.get("package_key") == "std-togaf-compliance-review-s07:S07"
]
waivers = [
    f for f in findings
    if (f.get("area") == "compliance-review" or f.get("category") == "compliance-review")
    and "Waivers" in (f.get("missing") or [])
]
parts = []
for f in s07[:1]:
    parts.append(
        f"generate-standards finding id={f.get('id')} package_key={f.get('package_key')} "
        f"missing={f.get('missing')} severity={f.get('severity')} problem={f.get('problem')!r} "
        f"acceptance={f.get('acceptance')!r}"
    )
if not parts:
    parts.append("generate-standards findings carry no std-togaf-compliance-review-s07 entry")
parts.append(
    f"{len(waivers)} compliance-review finding(s) are partial on the same missing Waivers rule"
)
print("; ".join(parts))
PY
}

# ---------------------------------------------------------------------------------------------
# CLOWN.S07.1 — artefact standard (P1)
# ---------------------------------------------------------------------------------------------
scenario_s071() {
  local reasons="" out detail rc
  local needle='Artefact standard (P1): the seven A–D artefacts are supplied by this pack; `S07-artefact-standard` must be re-run after publication.'

  if out="$(ledger_check "$needle" 2>&1)"; then
    echo "evidence: CLOWN.S07.1 ledger: $out"
  else
    reasons="$(append_reason "$reasons" "ledger: $out")"
  fi

  rc=0
  out="$(python3 -I scripts/closure-open-items.py --check 2>&1)" || rc=$?
  if [ "$rc" -ne 0 ]; then
    reasons="$(append_reason "$reasons" "closure-open-items.py --check exited $rc: $out")"
  else
    echo "evidence: CLOWN.S07.1 closure-open-items.py --check exit 0: $out"
  fi

  if out="$(seven_artefacts_check 2>&1)"; then
    echo "evidence: CLOWN.S07.1 seven artefacts: $out"
  else
    reasons="$(append_reason "$reasons" "seven A-D artefacts: $out")"
  fi

  if [ "$vp_artefact_result" = "pass" ]; then
    echo "evidence: CLOWN.S07.1 S07-artefact-standard pass: $vp_artefact_detail"
  else
    detail="$(standards_blocker_detail)"
    reasons="$(append_reason "$reasons" \
      "finding acceptance check S07-artefact-standard is red (python3 -I scripts/verify-project.py --project S07 --kind snapshot --evidence-dir <tmp> exit $vp_rc): $vp_artefact_result — $vp_artefact_detail; blocker: $detail; root cause is the shared scripts/generate-standards.py explicit-absence/Waivers handling (systemic, needs owner decision/shared generator fix, not a docs-only change)")"
  fi

  # Supporting witness: the S07 manifest's other command gate check is also red in this tree.
  local g_rc=0 g_out
  g_out="$(python3 -I scripts/check-s07-requirements-gate.py --self-test 2>&1)" || g_rc=$?
  if [ "$g_rc" -ne 0 ]; then
    echo "note: CLOWN.S07.1 S07-requirements-gate separate witness: python3 -I scripts/check-s07-requirements-gate.py --self-test exit $g_rc: $g_out"
  else
    echo "note: CLOWN.S07.1 S07-requirements-gate separate witness: exit 0"
  fi

  s071_reasons="$reasons"
  [ -z "$reasons" ]
}

# ---------------------------------------------------------------------------------------------
# CLOWN.S07.2 — lessons (P1)
# ---------------------------------------------------------------------------------------------
scenario_s072() {
  local reasons="" out rc
  local needle='Lessons (P1): the tranche retro holds no S07 lesson; the unrecorded gate is the candidate lesson.'

  if out="$(ledger_check "$needle" 2>&1)"; then
    echo "evidence: CLOWN.S07.2 ledger: $out"
  else
    reasons="$(append_reason "$reasons" "ledger: $out")"
  fi

  rc=0
  out="$(python3 -I scripts/closure-open-items.py --check 2>&1)" || rc=$?
  if [ "$rc" -ne 0 ]; then
    reasons="$(append_reason "$reasons" "closure-open-items.py --check exited $rc: $out")"
  else
    echo "evidence: CLOWN.S07.2 closure-open-items.py --check exit 0: $out"
  fi

  if out="$(python3 -I - <<'PY' 2>&1
import json
import re
import sys

msp = json.load(open("docs/design/data/msp.json", encoding="utf-8"))
cadences = msp.get("cadences") or []
tranche4 = next(
    (row for row in (msp.get("tranches") or []) if str(row.get("number")) == "4"),
    None,
)
tranche4_id = str(tranche4.get("id")) if tranche4 else ""
retros = []
for cadence in cadences:
    if cadence.get("kind") != "retro":
        continue
    meta = cadence.get("meta") if isinstance(cadence.get("meta"), dict) else {}
    if (
        (tranche4_id and str(cadence.get("tranche_id") or meta.get("tranche_id") or "") == tranche4_id)
        or str(cadence.get("tranche_number") or meta.get("tranche_number") or "") == "4"
        or str(cadence.get("period") or meta.get("period") or "") in {"tranche-4", "4"}
    ):
        retros.append(cadence)
retro_ids = {str(c.get("id")) for c in retros if c.get("id")}
lessons = msp.get("lessons") or []
retro_lessons = [l for l in lessons if str(l.get("cadence_id")) in retro_ids]

s07_re = re.compile(r"\bS07\b|unrecorded\s+gate|search_eval|S07-requirements-gate", re.IGNORECASE)
def is_s07_lesson(lesson):
    if s07_re.search(str(lesson.get("statement") or "")):
        return True
    meta = lesson.get("meta") if isinstance(lesson.get("meta"), dict) else {}
    if str(meta.get("project_key") or "") == "S07":
        return True
    return bool(s07_re.search(json.dumps(meta, ensure_ascii=False)))

s07_retro = [l for l in retro_lessons if is_s07_lesson(l)]
s07_any = [l for l in lessons if is_s07_lesson(l)]
recorded = [
    l for l in s07_retro
    if str(l.get("statement") or "").strip()
    and isinstance(l.get("evidence"), list)
    and l.get("evidence")
]
retro_ids_text = ",".join(sorted(retro_ids)) or "none"
retro_summary = "; ".join(
    f"{l.get('id')} ({str(l.get('statement') or '')[:80]!r})" for l in retro_lessons
) or "none"
if recorded:
    print(
        f"tranche-4 retro cadence {retro_ids_text} records {len(recorded)} S07 lesson(s) with evidence: "
        + ", ".join(str(l.get("id")) for l in recorded)
    )
    raise SystemExit(0)
print(
    "S07 lesson absent from docs/design/data/msp.json snapshot: "
    f"tranche-4 retro cadence {retro_ids_text} holds {len(retro_lessons)} lesson(s) [{retro_summary}], "
    f"none is an S07 lesson; {len(s07_any)} of {len(lessons)} snapshot lesson(s) mention S07 or the "
    "unrecorded gate; recording requires the live DB (retro/lesson record) and a snapshot refresh "
    "(scripts/ci/fetch-design-pack.sh), which the committed snapshot cannot do"
)
raise SystemExit(1)
PY
)"; then
    echo "evidence: CLOWN.S07.2 lessons: $out"
  else
    reasons="$(append_reason "$reasons" "$out")"
  fi

  if [ "$vp_lessons_result" = "pass" ]; then
    echo "evidence: CLOWN.S07.2 S07-lessons manifest check pass: $vp_lessons_detail"
  elif [ "$vp_lessons_result" = "fail" ]; then
    reasons="$(append_reason "$reasons" "S07-lessons manifest check failed: $vp_lessons_detail")"
  fi

  s072_reasons="$reasons"
  [ -z "$reasons" ]
}

# Run the shared snapshot manifest once when either scenario is selected.
run_verify_project
s071_reasons=""
s072_reasons=""

if [ "$want" = "all" ] || [ "$want" = "CLOWN.S07.1" ]; then
  if scenario_s071; then
    ok "CLOWN.S07.1 closure-review item artefact-standard carried by OPEN S07 unit #3068, seven A-D artefacts supplied, and S07-artefact-standard passes"
  else
    blocked "CLOWN.S07.1 $s071_reasons"
  fi
fi
if [ "$want" = "all" ] || [ "$want" = "CLOWN.S07.2" ]; then
  if scenario_s072; then
    ok "CLOWN.S07.2 closure-review item lessons carried by OPEN S07 unit #3068 and the tranche-4 retro records an S07 lesson with evidence"
  else
    blocked "CLOWN.S07.2 $s072_reasons"
  fi
fi

exit "$fail"
