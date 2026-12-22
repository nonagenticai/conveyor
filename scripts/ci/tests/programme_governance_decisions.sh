#!/usr/bin/env bash
# programme_governance_decisions.sh — issue #3398 governance decisions harness.
#
#   bash scripts/ci/tests/programme_governance_decisions.sh GOVDEC.1
#   bash scripts/ci/tests/programme_governance_decisions.sh GOVDEC.2
#   bash scripts/ci/tests/programme_governance_decisions.sh all
#
# GOVDEC.1 is the static record check: every owner decision (T15 continue, T16/T17 authorised,
# reopen closed tranches with active projects, extension tranches for T18/T20 scope, snapshot
# refresh after recording) names its owner and exact live-app operator act/live-app act; fixture
# mutations remove a decision, an owner and an act and must fail in the other direction.
#
# GOVDEC.2 reads the current design-pack snapshot (docs/design/data/msp.json when present, else
# docs/plans/PROGRAMME-PROGRESS.md) and reports `pending-live` for every decision the snapshot
# does not observe, exiting 3 (never attesting a live state it did not observe). Once the owner
# performs D1-D5 and the snapshot refreshes, the same check observes all five and exits 0; the
# harness accepts either honest verdict (3 while pending, 0 only with all five observed) so it
# does not turn red on the day the owner completes the decisions. The pending-live contract
# itself stays pinned by the fixture snapshots: all-met exits 0, one unmet decision exits 3
# naming it, and an unreadable snapshot exits 2 without attesting anything.
#
# ci-public.yml runs GOVDEC.1 (the static decision-record gate). GOVDEC.2 is not wired there:
# its live snapshot legitimately exits 3 while decisions are pending, so a gate job requiring
# exit 0 would be red on honest status, and one accepting exit 3 would only assert readability.
#
# @verify=GOVDEC.1
# @verify=GOVDEC.2
set -uo pipefail
ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
cd "$ROOT" || exit 1

only="${1:-all}"
case "$only" in
  all|GOVDEC.1|GOVDEC.2) ;;
  *) echo "usage: bash scripts/ci/tests/programme_governance_decisions.sh [GOVDEC.1|GOVDEC.2]" >&2; exit 2 ;;
esac
wants() { [ "$only" = "all" ] || [ "$only" = "$1" ]; }

RECORD="${GOVDEC_RECORD:-docs/plans/programme-governance-decisions-2026-12-22.md}"
TMP="$(mktemp -d "${TMPDIR:-/tmp}/programme-governance.XXXXXX")"
trap 'rm -rf "$TMP"' EXIT

cat > "$TMP/govdec.py" <<'PY'
import json
import pathlib
import re
import sys

ROOT = pathlib.Path(sys.argv[1]).resolve()
MODE = sys.argv[2]
TARGET = sys.argv[3]
sys.path.insert(0, str(ROOT / "scripts" / "ci"))
import board  # noqa: E402

REQUIRED = {
    "D1": {
        "tokens": ["tranches.review", "continue", "tranche 15", "documents.publish", "approvals.decide"],
        "label": "T15 continue",
    },
    "D2": {
        "tokens": ["tranches.review", "tranches.authorise", "tranche 16", "tranche 17", "authorised"],
        "label": "T16/T17 authorisation",
    },
    "D3": {
        "tokens": ["reopen", "closed tranche", "active project", "projects.programme_meta", "tranche_not_reviewable"],
        "label": "reopen closed tranches with active projects",
    },
    "D4": {
        "tokens": ["extension tranche", "T18", "T20", "tranches.create", "projects.programme_meta"],
        "label": "extension tranches for T18/T20 scope",
    },
    "D5": {
        "tokens": ["refresh", "snapshot", "#3350", "publish-data.sh", "design-pack-publish.yml"],
        "label": "refresh design-pack snapshot after recording",
    },
}


def sections_of_record(text):
    matches = list(re.finditer(r"(?m)^###\s+(D[1-5])\b[^\n]*$", text))
    sections = {}
    for index, match in enumerate(matches):
        end = matches[index + 1].start() if index + 1 < len(matches) else len(text)
        sections[match.group(1)] = text[match.start():end]
    return sections


def check_record_text(text):
    problems = []
    if "#3398" not in text:
        problems.append("the record does not name issue #3398")
    sections = sections_of_record(text)
    for decision, spec in REQUIRED.items():
        block = sections.get(decision)
        if block is None:
            problems.append(f"missing decision section {decision} ({spec['label']})")
            continue
        lowered = block.lower()
        if not re.search(r"(?im)^\s*-?\s*\**owner\**\s*:\s*\S+", block):
            problems.append(f"{decision} has no non-empty Owner line")
        if "live-app operator act" not in lowered:
            problems.append(f"{decision} has no Live-app operator act line")
        for token in spec["tokens"]:
            if token.lower() not in lowered:
                problems.append(f"{decision} is missing {token!r}")
    return problems


def static_check():
    path = pathlib.Path(TARGET)
    try:
        text = path.read_text(encoding="utf-8")
    except OSError as error:
        print(f"static: cannot read record {path}: {error}", file=sys.stderr)
        return 2
    problems = check_record_text(text)
    if problems:
        for problem in problems:
            print(f"FAIL: {problem}", file=sys.stderr)
        return 1
    print(f"ok: record {path} names D1-D5 owner and live-app operator acts")
    return 0


def find_tranche(tranches, number):
    for row in tranches:
        if not isinstance(row, dict):
            continue
        try:
            if int(row.get("number")) == number:
                return row
        except (TypeError, ValueError):
            continue
    return None


def snapshot_verdict(snapshot):
    tranches = snapshot.get("tranches") or []
    reviews = snapshot.get("tranche_reviews") or []
    recon = snapshot.get("tranche_reconciliation") or []
    recon_by_number = {}
    for row in recon:
        if isinstance(row, dict) and row.get("number") is not None:
            try:
                recon_by_number[int(row["number"])] = row
            except (TypeError, ValueError):
                pass

    observed = {}
    reasons = {}

    # D1 — T15 review = continue.
    row15 = find_tranche(tranches, 15)
    if row15 is None:
        reasons["D1"] = "T15 is absent from the snapshot"
    else:
        flags = {str(flag).lower() for flag in (row15.get("flags") or [])}
        recon15 = recon_by_number.get(15) or {}
        flags |= {str(flag).lower() for flag in (recon15.get("flags") or [])}
        if "review_missing" in flags:
            reasons["D1"] = "T15 still carries the review_missing flag"
        else:
            has_continue = False
            for review in reviews:
                if not isinstance(review, dict):
                    continue
                same = review.get("tranche_id") is not None and row15.get("id") is not None and str(review.get("tranche_id")) == str(row15.get("id"))
                if not same:
                    try:
                        same = int(review.get("tranche_number")) == 15
                    except (TypeError, ValueError):
                        same = False
                if same and str(review.get("decision") or "").lower() == "continue":
                    has_continue = True
            review_obj = recon15.get("review")
            if isinstance(review_obj, dict) and str(review_obj.get("decision") or "").lower() == "continue":
                has_continue = True
            if has_continue:
                observed["D1"] = "T15 has a recorded continue review"
            else:
                reasons["D1"] = "T15 has no recorded continue review"

    # D2 — T16 and T17 authorised.
    missing_states = []
    for number in (16, 17):
        row = find_tranche(tranches, number)
        state = str((row or {}).get("state") or "").lower()
        if state not in ("authorised", "closed"):
            missing_states.append(f"T{number} is {state or 'absent'}")
    if missing_states:
        reasons["D2"] = "; ".join(missing_states)
    else:
        observed["D2"] = "T16 and T17 are authorised/closed"

    # D3 — no closed tranche carrying active projects.
    closed_active = []
    for number in sorted(set(recon_by_number) | {
        int(row["number"]) for row in tranches
        if isinstance(row, dict) and row.get("number") is not None
    }):
        recon_row = recon_by_number.get(number) or {}
        tranche_row = find_tranche(tranches, number) or {}
        declared = str(recon_row.get("declared_state") or tranche_row.get("state") or "").lower()
        projects = recon_row.get("projects") if isinstance(recon_row.get("projects"), dict) else {}
        try:
            active = int(projects.get("active") or 0)
        except (TypeError, ValueError):
            active = 0
        if declared == "closed" and active > 0:
            closed_active.append(f"T{number} ({active} active)")
    if closed_active:
        reasons["D3"] = "closed tranche(s) still carry active projects: " + ", ".join(closed_active)
    else:
        observed["D3"] = "no closed tranche carries an active project in the snapshot"

    # D4 — extension tranches for T18/T20 extended scope.
    extension_numbers = []
    for row in tranches:
        if not isinstance(row, dict):
            continue
        try:
            number = int(row.get("number"))
        except (TypeError, ValueError):
            continue
        if number > 17:
            extension_numbers.append(number)
    if extension_numbers:
        observed["D4"] = "extension tranche(s) beyond 17 exist: " + ", ".join(
            f"T{number}" for number in sorted(extension_numbers)
        )
    else:
        reasons["D4"] = "no extension tranche (number > 17) exists for the T18/T20 extended scope"

    # D5 — snapshot refreshed after recording (dated on/after 2026-12-22).
    generated = snapshot.get("generated_at")
    date_text = str(generated or "")[:10]
    if re.fullmatch(r"\d{4}-\d{2}-\d{2}", date_text) and date_text >= "2026-12-22":
        observed["D5"] = f"snapshot generated_at {generated} is on/after 2026-12-22"
    elif not generated:
        reasons["D5"] = "snapshot has no generated_at stamp"
    else:
        reasons["D5"] = f"snapshot generated_at {generated} predates the 2026-12-22 recording"

    return observed, reasons


def snapshot_check():
    path = pathlib.Path(TARGET)
    if not path.is_file():
        print(f"no snapshot observed: {path} is absent (nothing attested)", file=sys.stderr)
        return 2
    try:
        snapshot = board.load_snapshot_file(path)
    except (OSError, ValueError, json.JSONDecodeError) as error:
        print(f"no snapshot observed: {path} unreadable: {error}", file=sys.stderr)
        return 2
    print(f"snapshot: {path} (source={snapshot.get('source')}, generated_at={snapshot.get('generated_at')})")
    observed, reasons = snapshot_verdict(snapshot)
    for decision in ("D1", "D2", "D3", "D4", "D5"):
        if decision in observed:
            print(f"observed: {decision} — {observed[decision]}")
        else:
            print(f"pending-live: {decision} — {reasons.get(decision, 'not observed')}")
    if reasons:
        print(f"pending-live: {len(reasons)} of 5 decisions not observed in the snapshot")
        return 3
    print("observed: all 5 decisions are present in the snapshot")
    return 0


if MODE == "static":
    sys.exit(static_check())
if MODE == "snapshot":
    sys.exit(snapshot_check())
print(f"unknown mode {MODE}", file=sys.stderr)
sys.exit(2)
PY

ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
fail=0

# @verify=GOVDEC.1
if wants GOVDEC.1; then
  if [ ! -f "$RECORD" ]; then
    bad "GOVDEC.1 the decision record is missing: $RECORD"
  elif out=$(python3 -I "$TMP/govdec.py" "$ROOT" static "$RECORD" 2>&1); then
    # Mutation fixtures: the static check must fail in the other direction.
    mut_fail=0
    mut_detail=""
    python3 -I - "$RECORD" "$TMP" <<'PY' || mut_fail=1
import pathlib, sys
record = pathlib.Path(sys.argv[1]).read_text(encoding="utf-8")
tmp = pathlib.Path(sys.argv[2])
mutations = {
    "no-d3": record.split("### D3 ")[0] + "### D3 " + record.split("### D4 ")[1],
    "no-owner": record.replace("- Owner: owner (2026-12-22)\n- Decision: tranches 16 and 17 are **authorised**.",
                               "- Decision: tranches 16 and 17 are **authorised**."),
    "no-act": record.replace("tranches.review", "recorded-review"),
    "no-refresh": record.replace("design-pack-publish.yml", "workflow"),
    "no-issue": record.replace("#3398", "#0000"),
}
for name, text in mutations.items():
    if text == record:
        print(f"mutation {name} did not change the record")
        sys.exit(1)
    (tmp / f"record-{name}.md").write_text(text, encoding="utf-8")
PY
    if [ "$mut_fail" -eq 0 ]; then
      for name in no-d3 no-owner no-act no-refresh no-issue; do
        if python3 -I "$TMP/govdec.py" "$ROOT" static "$TMP/record-$name.md" >/dev/null 2>&1; then
          bad "GOVDEC.1 fixture mutation $name was accepted (the static check is one-directional)"
          mut_fail=1
        fi
      done
    fi
    if [ "$mut_fail" -eq 0 ]; then
      ok "GOVDEC.1 the decision record names D1-D5 with owner and exact live-app operator acts; all five fixture mutations fail"
    fi
  else
    bad "GOVDEC.1 $out"
  fi
fi

# @verify=GOVDEC.2
if wants GOVDEC.2; then
  snap="${GOVDEC_SNAPSHOT:-}"
  if [ -z "$snap" ]; then
    if [ -f docs/design/data/msp.json ]; then
      snap="docs/design/data/msp.json"
    else
      snap="docs/plans/PROGRAMME-PROGRESS.md"
    fi
  fi
  rc=0
  out=$(python3 -I "$TMP/govdec.py" "$ROOT" snapshot "$snap" 2>&1) || rc=$?
  current_ok=0
  current_state=""
  if [ "$rc" -eq 0 ] \
    && printf '%s\n' "$out" | grep -q '^observed: all 5 decisions are present in the snapshot' \
    && ! printf '%s\n' "$out" | grep -q '^pending-live:'; then
    current_ok=1
    current_state="observes all five decisions and exits 0"
  elif [ "$rc" -eq 3 ] && printf '%s\n' "$out" | grep -q '^pending-live: D[1-5]'; then
    current_ok=1
    current_state="reports pending-live and exits 3"
  fi
  if [ "$current_ok" -eq 1 ]; then
    snap_ok=1
    detail=""
    # Fixture A: every decision observed in a refreshed msp.json-shaped snapshot -> exit 0.
    cat > "$TMP/all-met.json" <<'JSON'
{
  "generated_at": "2026-12-22T12:00:00Z",
  "tranches": [
    {"number": 0, "state": "authorised"},
    {"number": 14, "state": "authorised"},
    {"number": 15, "state": "closed", "id": "t15"},
    {"number": 16, "state": "authorised", "id": "t16"},
    {"number": 17, "state": "authorised", "id": "t17"},
    {"number": 18, "state": "planned", "name": "Tranche 18 — T18/T20 extended scope"}
  ],
  "tranche_reviews": [
    {"tranche_id": "t15", "tranche_number": 15, "decision": "continue"}
  ],
  "tranche_reconciliation": [
    {"number": 14, "declared_state": "authorised",
     "projects": {"closed": 1, "active": 5, "draft": 0, "paused": 0, "archived": 0, "total": 6}},
    {"number": 15, "declared_state": "closed",
     "projects": {"closed": 0, "active": 0, "draft": 0, "paused": 0, "archived": 0, "total": 0}}
  ]
}
JSON
    rc2=0
    out2=$(python3 -I "$TMP/govdec.py" "$ROOT" snapshot "$TMP/all-met.json" 2>&1) || rc2=$?
    if [ "$rc2" -ne 0 ] || printf '%s\n' "$out2" | grep -q '^pending-live:'; then
      snap_ok=0; detail="all-met fixture exited $rc2: $out2"
    fi
    # Fixture B: one unmet decision (T15 review still missing) -> exit 3 naming D1 only.
    python3 -I - "$TMP/all-met.json" "$TMP/missing-d1.json" <<'PY' || snap_ok=0
import json, pathlib, sys
data = json.loads(pathlib.Path(sys.argv[1]).read_text(encoding="utf-8"))
data["tranche_reviews"] = []
for row in data["tranches"]:
    if row.get("number") == 15:
        row["flags"] = ["review_missing"]
pathlib.Path(sys.argv[2]).write_text(json.dumps(data), encoding="utf-8")
PY
    rc3=0
    out3=$(python3 -I "$TMP/govdec.py" "$ROOT" snapshot "$TMP/missing-d1.json" 2>&1) || rc3=$?
    if [ "$rc3" -ne 3 ] || ! printf '%s\n' "$out3" | grep -q '^pending-live: D1' \
       || printf '%s\n' "$out3" | grep -q '^pending-live: D2'; then
      snap_ok=0; detail="missing-d1 fixture exited $rc3: $out3"
    fi
    # Fixture C: the tracked PROGRAMME-PROGRESS.md format, refreshed and all met -> exit 0.
    cat > "$TMP/all-met-progress.md" <<'MD'
# Programme progress — the live record at 2026-12-22

generated **2026-12-22T12:00:00Z**

## 3. Tranches

| Tranche | State | authorised_at | review_at | Projects (reconciliation) | Snapshot projects | Review decision(s) | Flags |
|---|---|---|---|---|---|---|---|
| 14 | `authorised` | 2026-12-15T10:53:46+00:00 | — | closed 1, active 5, draft 0, paused 0, archived 0, total 6 | M0 | — | none |
| 15 | `closed` | 2026-12-15T10:53:46+00:00 | 2026-12-22T11:00:00+00:00 | closed 0, active 0, draft 0, paused 0, archived 0, total 0 | ASSET | continue (2026-12-22) | none |
| 16 | `authorised` | 2026-12-22T11:00:00+00:00 | — | closed 0, active 1, draft 0, paused 0, archived 0, total 1 | M7 | — | none |
| 17 | `authorised` | 2026-12-22T11:00:00+00:00 | — | closed 0, active 5, draft 0, paused 0, archived 0, total 5 | ARCH-BIZ | — | none |
| 18 | `planned` | — | — | closed 0, active 0, draft 0, paused 0, archived 0, total 0 | T18, T20 | — | none |
MD
    rc4=0
    out4=$(python3 -I "$TMP/govdec.py" "$ROOT" snapshot "$TMP/all-met-progress.md" 2>&1) || rc4=$?
    if [ "$rc4" -ne 0 ] || printf '%s\n' "$out4" | grep -q '^pending-live:'; then
      snap_ok=0; detail="progress-format all-met fixture exited $rc4: $out4"
    fi
    # Fixture D: unreadable/absent snapshot -> exit 2, no observed/pending attestation.
    rc5=0
    out5=$(python3 -I "$TMP/govdec.py" "$ROOT" snapshot "$TMP/absent-snapshot.json" 2>&1) || rc5=$?
    if [ "$rc5" -ne 2 ] || printf '%s\n' "$out5" | grep -q '^observed:'; then
      snap_ok=0; detail="absent snapshot exited $rc5: $out5"
    fi
    if [ "$snap_ok" -eq 1 ]; then
      ok "GOVDEC.2 the current snapshot ($snap) $current_state; all-met fixtures exit 0, one-unmet exits 3 naming D1, an absent snapshot exits 2 without attesting"
    else
      bad "GOVDEC.2 $detail"
    fi
  else
    bad "GOVDEC.2 current snapshot ($snap) expected exit 3 with pending-live or exit 0 with all five decisions observed, got $rc: $out"
  fi
fi

exit "$fail"
