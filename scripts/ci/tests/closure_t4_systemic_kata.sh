#!/usr/bin/env bash
# closure_t4_systemic_kata.sh — the T4 systemic/kata P1 findings are delivered and carried by
# the OPEN T4 unit #3066 (v1-p6-2, v1-p6-4, v1-p6-5).
#
#   bash scripts/ci/tests/closure_t4_systemic_kata.sh
#   bash scripts/ci/tests/closure_t4_systemic_kata.sh CLOWN.T4.1
#   bash scripts/ci/tests/closure_t4_systemic_kata.sh CLOWN.T4.2
#   bash scripts/ci/tests/closure_t4_systemic_kata.sh CLOWN.T4.3
#
# #3066: the three T4 systemic and kata P1 findings were delivered on this branch. On the
# 2026-12-30 live record the T4 closure review is superseded (output-01a2c243-772a-72eb-b0f1-
# 89dcf0337bc2) and leaves no open item: each finding is recorded as discharged on current
# evidence (commit fa0ba44ac and its test). The OPEN T4 unit #3066 still owns the delivered work.
# Each scenario checks the ledger has no open item naming its finding and that the superseding
# closure-review page records the discharge, or (if an open item is present) requires it to be
# carried by OPEN + `unit` + `T4` #3066 rather than former CLOSED carrier #2091; a CLOSED-carrier
# temp fixture is refused; and the delivered Rust tests and source paths are witnessed statically
# (the compile/test verdict is preflight; this harness is offline and runs no cargo).
#
# @verify=CLOWN.T4.1 — v1-p6-2: the T4 superseding review records v1-p6-2 discharged (or the
#                      ledger item is carried by OPEN T4 unit #3066), the T4 coach gate
#                      self-test maps and asserts its clauses, and the systemic-class kata
#                      delivery tests (one measured kata, no pinned instrument escalates,
#                      transient opens none, held-out measurement, adoption not self-approved)
#                      plus the coach/kata source witnesses exist.
# @verify=CLOWN.T4.2 — v1-p6-4: the T4 superseding review records v1-p6-4 discharged (or the
#                      ledger item is carried by OPEN T4 unit #3066), and the distinct-signature
#                      tests (card-level count never suppresses, live-run skip preserves distinct
#                      signatures, repeat escalates instead of a second card) plus the
#                      coach/board-pull source witnesses exist.
# @verify=CLOWN.T4.3 — v1-p6-5: the T4 superseding review records v1-p6-5 discharged (or the
#                      ledger item is carried by OPEN T4 unit #3066), and the flow-input
#                      interruption tests (gate timeout, stale lease, every failing terminal
#                      state, flow cause/signature, move events) plus the
#                      coach/invoke/board-pull/store-migrate source witnesses exist.
set -uo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
cd "$root"

ledger="docs/evidence/closure-open-items.json"
registry=""
owners="docs/evidence/closure-open-owners.json"
unit_issue=3066
former_carrier=2091

want="${1:-all}"
case "$want" in
  all|CLOWN.T4.1|CLOWN.T4.2|CLOWN.T4.3) ;;
  *)
    echo "usage: bash scripts/ci/tests/closure_t4_systemic_kata.sh [CLOWN.T4.1|CLOWN.T4.2|CLOWN.T4.3]" >&2
    exit 2
    ;;
esac

fail=0
cur_fail=0
bad() {
  echo "FAIL: $1" >&2
  fail=1
  cur_fail=1
}

# carrier_witness TOKEN LEDGER_PATH — exits 0 iff every ledger item naming TOKEN is carried by
# issue:3066 and #3066 resolves OPEN with `unit` and `T4` labels; prints the refusal reason.
carrier_witness() {
  python3 -I - "$1" "$2" "$registry" "$owners" "$unit_issue" <<'PY'
import json
import os
import re
import sys

token = sys.argv[1]
ledger_path = sys.argv[2]
registry_path = sys.argv[3]
owners_path = sys.argv[4]
issue = int(sys.argv[5])

ledger = json.load(open(ledger_path, encoding="utf-8"))
registry = json.load(open(registry_path, encoding="utf-8")) if os.path.exists(registry_path) else {"issues": []}
owners = json.load(open(owners_path, encoding="utf-8"))
rows = {row["number"]: row for row in registry.get("issues", [])}
owner_rows = {row["number"]: row for row in owners.get("issues", [])}

def labels_of(row):
    names = set()
    for label in row.get("labels", []) or []:
        if isinstance(label, str):
            names.add(label)
        elif isinstance(label, dict) and label.get("name"):
            names.add(label["name"])
    return names

pattern = re.compile(r"(?<![A-Za-z0-9_-])" + re.escape(token) + r"(?![A-Za-z0-9_-])")
problems = []
found = 0
for row in ledger.get("reviews", []):
    for item in row.get("items", []):
        text = item.get("text") or ""
        if not pattern.search(text):
            continue
        found += 1
        carrier = item.get("carrier")
        if carrier != f"issue:{issue}":
            problems.append(
                f"{row.get('review')} :: {token} carrier is {carrier!r}, not issue:{issue}"
            )
        if "(P1)" not in text:
            problems.append(
                f"{row.get('review')} :: {token} item is not a P1 text: {text[:60]!r}"
            )
superseding = []
if found == 0:
    # The 2026-12-30 live record supersedes the T4 closure review and lists the discharged
    # findings on its closure-review page rather than as open items.
    import glob
    token_re = re.compile(
        r"(?<![A-Za-z0-9_-])" + re.escape(token) + r"(?![A-Za-z0-9_-])"
    )
    for path in sorted(glob.glob("docs/design/docs/output-*.html")):
        page = open(path, encoding="utf-8").read()
        if 'data-provenance-kind="closure-review"' not in page:
            continue
        title = re.search(r"<h1[^>]*>(.*?)</h1>", page, re.S)
        if title is None or "T4 Kanban coach (superseding" not in title.group(1):
            continue
        if token_re.search(page):
            superseding.append(path)
    if not superseding:
        problems.append(
            f"neither the ledger nor a T4 superseding closure-review page records {token}"
        )
    else:
        page = open(superseding[0], encoding="utf-8").read()
        if not re.search(r"resolved at[^<]*<code>fa0ba44ac", page):
            problems.append(
                f"{superseding[0]} does not record {token} resolved at fa0ba44ac"
            )
        if "docs/evidence/v1-conformance-findings.json" not in page:
            problems.append(
                f"{superseding[0]} does not cite docs/evidence/v1-conformance-findings.json"
            )

row = rows.get(issue)
source = "registry"
if row is None:
    row = owner_rows.get(issue)
    source = "owners supplement"
if row is None:
    problems.append(f"#{issue} is absent from the registry and owners supplement")
else:
    state = str(row.get("state") or "").strip().upper()
    if state != "OPEN":
        problems.append(f"#{issue} is {row.get('state')!r} in the {source}, not OPEN")
    labels = labels_of(row)
    if "unit" not in labels:
        problems.append(f"#{issue} is not a unit issue (labels: {sorted(labels)})")
    if "T4" not in labels:
        problems.append(f"#{issue} does not carry the T4 label (labels: {sorted(labels)})")

if problems:
    print("; ".join(problems[:10]))
    raise SystemExit(1)
if found:
    print(f"the {token} item(s) ({found}) are carried by OPEN T4 unit #{issue}")
else:
    print(f"{token} is discharged in the T4 superseding review ({superseding[0]}) with OPEN unit #{issue}")
PY
}

# verify_carrier ID TOKEN — positive ledger/ownership check plus a negative temp fixture whose
# carrier is re-pointed at the former CLOSED carrier, which must be refused.
verify_carrier() {
  local id="$1" token="$2" tmp out rc
  if ! out="$(carrier_witness "$token" "$ledger" 2>&1)"; then
    bad "$id ledger ownership check failed: $out"
    return 1
  fi
  tmp="$(mktemp -d "${TMPDIR:-/tmp}/closure-t4-kata.XXXXXX")" || {
    bad "$id could not create a temporary directory for the negative fixture"
    return 1
  }
  if ! python3 -I - "$ledger" "$tmp/closed.json" "$token" "$former_carrier" <<'PY'
import json
import re
import sys

ledger = json.load(open(sys.argv[1], encoding="utf-8"))
token = sys.argv[3]
former = int(sys.argv[4])
pattern = re.compile(r"(?<![A-Za-z0-9_-])" + re.escape(token) + r"(?![A-Za-z0-9_-])")
mutated = False
for row in ledger.get("reviews", []):
    for item in row.get("items", []):
        if pattern.search(item.get("text") or ""):
            item["carrier"] = f"issue:{former}"
            mutated = True
if not mutated:
    # The superseding review leaves no open item to mutate: inject the finding as an open
    # ledger item carried by the former closed carrier; the witness must refuse it.
    row = ledger["reviews"][0]
    row.setdefault("items", []).append(
        {"text": f"{token} (P1) — fixture item carried by closed #{former}", "carrier": f"issue:{former}"}
    )
with open(sys.argv[2], "w", encoding="utf-8") as handle:
    json.dump(ledger, handle)
PY
  then
    rm -rf "$tmp"
    bad "$id could not build the CLOSED-carrier negative fixture"
    return 1
  fi
  rc=0
  out="$(carrier_witness "$token" "$tmp/closed.json" 2>&1)" || rc=$?
  rm -rf "$tmp"
  if [ "$rc" -eq 0 ]; then
    bad "$id the negative fixture carried by CLOSED #$former_carrier was accepted"
    return 1
  fi
  return 0
}

# test_witness FILE FN [TOKEN...] — static witness that the Rust test FN exists in FILE with a
# test attribute (not ignored), at least one assertion, and every required TOKEN in its body.
test_witness() {
  python3 -I - "$@" <<'PY'
import re
import sys

path = sys.argv[1]
name = sys.argv[2]
required = sys.argv[3:]
try:
    source = open(path, encoding="utf-8").read()
except OSError as exc:
    print(f"{path}: {exc}")
    raise SystemExit(1)
if not source.strip():
    print(f"{path} is missing or empty")
    raise SystemExit(1)
pattern = re.compile(
    r"(?m)^\s*(?:pub\s+)?(?:async\s+)?fn\s+" + re.escape(name) + r"\s*\("
)
match = pattern.search(source)
if match is None:
    print(f"test fn {name} is absent from {path}")
    raise SystemExit(1)

brace = source.find("{", match.end())
if brace < 0:
    print(f"test fn {name} in {path} has no body brace")
    raise SystemExit(1)

# Match the body braces while skipping strings, raw strings and comments.
depth = 0
i = brace
length = len(source)
end = None
while i < length:
    ch = source[i]
    if ch == '"':
        i += 1
        while i < length:
            if source[i] == "\\":
                i += 2
                continue
            if source[i] == '"':
                i += 1
                break
            i += 1
        continue
    if ch == "r":
        raw = re.match(r'r(#*)"', source[i:])
        if raw:
            marker = '"' + raw.group(1)
            close = source.find(marker, i + raw.end())
            i = length if close < 0 else close + len(marker)
            continue
    if ch == "/" and i + 1 < length and source[i + 1] == "/":
        newline = source.find("\n", i)
        i = length if newline < 0 else newline + 1
        continue
    if ch == "/" and i + 1 < length and source[i + 1] == "*":
        nesting = 1
        j = i + 2
        while j < length and nesting:
            if source.startswith("/*", j):
                nesting += 1
                j += 2
            elif source.startswith("*/", j):
                nesting -= 1
                j += 2
            else:
                j += 1
        i = j
        continue
    if ch == "{":
        depth += 1
    elif ch == "}":
        depth -= 1
        if depth == 0:
            end = i + 1
            break
    i += 1
if end is None:
    print(f"test fn {name} in {path} has an unbalanced body")
    raise SystemExit(1)
body = source[brace:end]

lines = source.splitlines()
first_line = source[: match.start()].count("\n")
attrs = []
line_index = first_line - 1
while line_index >= 0:
    stripped = lines[line_index].strip()
    if stripped.startswith("#[") or stripped.startswith("//"):
        attrs.append(stripped)
        line_index -= 1
        continue
    break
attr_text = "\n".join(reversed(attrs))

problems = []
if not re.search(r"#\[\s*(?:[A-Za-z_][A-Za-z0-9_]*::)*test\b", attr_text):
    problems.append("no test attribute directly attached")
if re.search(r"#\[\s*ignore\b", attr_text):
    problems.append("marked #[ignore]")
if not re.search(r"(?<![A-Za-z0-9_])(?:debug_)?assert(?:_eq|_ne|_matches)?\s*!", body):
    problems.append("contains no assertion")
for token in required:
    if token not in body:
        problems.append(f"body no longer carries {token!r}")
if problems:
    print("; ".join(problems[:10]))
    raise SystemExit(1)
PY
}

check_test() { # ID FILE FN TOKEN...
  local id="$1" file="$2" fn="$3" out
  shift 3
  if ! out="$(test_witness "$file" "$fn" "$@" 2>&1)"; then
    bad "$id witness $file::$fn failed: $out"
  fi
}

check_source() { # ID FILE TOKEN...
  local id="$1" file="$2" token
  shift 2
  if [ ! -s "$file" ]; then
    bad "$id witness source $file is missing or empty"
    return
  fi
  for token in "$@"; do
    if ! grep -qF -- "$token" "$file"; then
      bad "$id $file no longer carries '$token'"
    fi
  done
}

clown_t4_1() {
  local id="CLOWN.T4.1" rc=0 out
  cur_fail=0
  verify_carrier "$id" "v1-p6-2" || true

  rc=0
  out="$(python3 -I scripts/check-t4-coach-gate.py --self-test 2>&1)" || rc=$?
  if [ "$rc" -ne 0 ]; then
    bad "$id check-t4-coach-gate.py --self-test exited $rc: $out"
  fi

  check_test "$id" "crates/actions/tests/coach.rs" \
    "a_systemic_class_opens_one_measured_kata" \
    "kata_id" "instrument_version" "eval@1" "FROM kata"
  check_test "$id" "crates/actions/tests/coach.rs" \
    "a_systemic_class_without_a_pinned_instrument_escalates" \
    "kata_id" "kata_escalation" "coach.kata"
  check_test "$id" "crates/actions/tests/coach.rs" \
    "a_transient_class_opens_no_kata" \
    "kata_id" "FROM kata"
  check_test "$id" "crates/actions/tests/kata_measure.rs" \
    "a_procedure_change_is_measured_on_the_held_out_split" \
    "kata.measure" "held_out_cases" "\"split\"" "\"test\""
  check_test "$id" "crates/actions/tests/kata_adopt.rs" \
    "the_kata_cannot_approve_its_own_adoption" \
    "kata.adopt" "kata_self_approval" "approval_required"

  check_source "$id" "crates/actions/src/coach.rs" \
    "crate::kata::coach_open" "KATA_ESCALATION_GATE" "\"kata_id\"" "\"kata_escalation\""
  check_source "$id" "crates/actions/src/kata.rs" \
    "held_out_scores_tx" "kata_self_approval" "\"kata.measure\""

  if [ "$cur_fail" -eq 0 ]; then
    echo "ok: CLOWN.T4.1 v1-p6-2 is discharged in the T4 superseding review (OPEN unit #3066) and the measured-kata/held-out/adoption witnesses exist"
  fi
}

clown_t4_2() {
  local id="CLOWN.T4.2"
  cur_fail=0
  verify_carrier "$id" "v1-p6-4" || true

  check_test "$id" "crates/api/tests/computed_set.rs" \
    "a_distinct_signature_is_never_suppressed_by_a_card_level_count" \
    "coach_skipped" "distinct signature" "FROM coach_interruption"
  check_test "$id" "crates/actions/tests/coach_queue.rs" \
    "distinct_signatures_survive_live_run_skip" \
    "wip_breach" "stale_lease" "\"running\"" "FROM coach_interruption"
  check_test "$id" "crates/actions/tests/coach.rs" \
    "a_repeat_signature_escalates_instead_of_a_second_card" \
    "coach_skipped" "\"escalated\"" "remedy_count"

  check_source "$id" "crates/actions/src/coach.rs" \
    "There is deliberately no per-card breadth cap" \
    "A distinct signature is always admitted (v1-p6-4)" \
    "escalate_open_tx" "uq_coach_interruption_open"
  check_source "$id" "crates/actions/src/board/pull.rs" \
    "no per-card breadth cap and no live-run skip" "coach_skipped" "\"coach.interrupt\""

  if [ "$cur_fail" -eq 0 ]; then
    echo "ok: CLOWN.T4.2 v1-p6-4 is discharged in the T4 superseding review (OPEN unit #3066) and the distinct-signature/no-suppression witnesses exist"
  fi
}

clown_t4_3() {
  local id="CLOWN.T4.3"
  cur_fail=0
  verify_carrier "$id" "v1-p6-5" || true

  check_test "$id" "apps/server/tests/approval_expire.rs" \
    "a_card_scoped_gate_timeout_opens_one_interruption" \
    "\"gate_timeout\"" "failed_run_id" "FROM coach_interruption"
  check_test "$id" "apps/server/tests/lease_sweep.rs" \
    "a_stale_lease_opens_one_interruption" \
    "\"stale_lease\"" "FROM coach_interruption" "cannot be swept twice"
  check_test "$id" "crates/actions/tests/coach_queue.rs" \
    "every_failing_terminal_state_produces_an_interruption" \
    "\"failed\"" "\"timeout\"" "\"cancelled\"" "FROM coach_interruption"
  check_test "$id" "crates/actions/tests/coach.rs" \
    "a_flow_input_opens_an_interruption_without_a_run" \
    "wip_breach" "failed_run_id" "FROM coach_interruption"
  check_test "$id" "crates/actions/tests/coach.rs" \
    "a_flow_input_must_name_its_cause_and_signature" \
    "coach.no_cause" "coach.no_signature"
  check_test "$id" "crates/actions/tests/coach.rs" \
    "a_flow_interruption_routes_to_a_remedy_it_can_apply" \
    "board_event" "coach.interrupt"
  check_test "$id" "crates/actions/tests/coach.rs" \
    "a_move_into_a_blocked_lane_opens_one_board_event_interruption" \
    "board_event" "cards.move"
  check_test "$id" "crates/actions/tests/coach.rs" \
    "a_move_past_the_wip_limit_opens_one_breach_interruption" \
    "wip_breach" "cards.move" "wip_limit"
  check_test "$id" "crates/actions/tests/coach.rs" \
    "a_move_remedy_returns_the_card_to_the_active_lane" \
    "cards.move" "\"move\""
  check_test "$id" "crates/actions/tests/coach.rs" \
    "a_public_move_cannot_hide_itself_from_the_coach" \
    "internal_coach" "engine_only_input"

  check_source "$id" "crates/actions/src/coach.rs" \
    "FLOW_TRIGGER_KINDS" "open_flow_interruption" \
    "\"wip_breach\"" "\"stale_lease\"" "\"gate_timeout\"" "\"board_event\""
  check_source "$id" "crates/actions/src/invoke.rs" \
    "internal_coach" "engine_only_input"
  check_source "$id" "crates/actions/src/board/pull.rs" \
    "\"internal_coach\": true" "\"coach.interrupt\""
  check_source "$id" "apps/server/src/worker.rs" \
    "open_flow_interruption" "\"stale_lease\"" "\"gate_timeout\""
  check_source "$id" "crates/store/src/migrate.rs" \
    "0091_coach_interruption_trigger.sql" "(91, \"coach interruption trigger\""

  if [ "$cur_fail" -eq 0 ]; then
    echo "ok: CLOWN.T4.3 v1-p6-5 is discharged in the T4 superseding review (OPEN unit #3066) and the flow-input interruption witnesses exist"
  fi
}

[ "$want" = "all" ] || [ "$want" = "CLOWN.T4.1" ] && clown_t4_1
[ "$want" = "all" ] || [ "$want" = "CLOWN.T4.2" ] && clown_t4_2
[ "$want" = "all" ] || [ "$want" = "CLOWN.T4.3" ] && clown_t4_3

exit "$fail"
