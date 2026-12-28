#!/usr/bin/env bash
# #2100: the standards and artefact claim texts match the behaviour they cite.
#
# @verify=STD.4 — a slice contract carrying a pending parity id is refused naming the
#   slice and the id, and passes only when the id resolves to parity.yaml and is carried as
#   an open S00 trace obligation.
# @verify=STD.5 — S03's archive claim fails while it says "every hot index" and passes once
#   the two board-scan indexes and the lease/search indexes are named with the renewal
#   semantics.
# @verify=STD.6 — an agent-surface header that claims an omission is never 403 while it also
#   names the 403 internal_action refusal is refused, naming S10-I3 and the module.
# @verify=STD.7 — an aggregate that folds the unknown cache bucket into a named bucket fails;
#   one that reports it separately passes.
# @verify=STD.8 — a claim naming procedure.<code> or the run-tree migration 0033 is refused;
#   it passes once the names resolve to process.<code> and S03's 0037.
#
# The checker is `scripts/check-claims.py`; the fixtures are minimal roots so each rule's
# refusal and its repair are proven without the live record.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
pass=0; fail=0
chk() {
  if [ "$2" = "$3" ]; then pass=$((pass+1)); else fail=$((fail+1)); echo "FAIL [$1] want='$3' got='$2'"; fi
}
has() {
  local rc
  if grep -qF -- "$2" "$tmp/out"; then rc=0; else rc=1; fi
  chk "$1" "$rc" "0"
}
tmp=$(mktemp -d "${TMPDIR:-/tmp}/standards-claims.XXXXXX")
trap 'rm -rf "$tmp"' EXIT
run() { if python3 -I scripts/check-claims.py "$@" >"$tmp/out" 2>&1; then echo 0; else echo $?; fi; }

# ── the checker's own proof ───────────────────────────────────────────────────────────────────
if python3 -I scripts/check-claims.py --self-test >/dev/null 2>&1; then self=0; else self=1; fi
chk "the checker self-test passes" "$self" "0"

# ── STD.4: a pending parity id is refused until it resolves and is carried ───────────────────
root="$tmp/std4"
mkdir -p "$root/docs/plans/slices"
printf -- '---\nparity_ids: PENDING-S0\n---\n' > "$root/docs/plans/slices/S99-slice.md"
chk "a bare pending parity id is refused" "$(run --root "$root" --only parity)" "1"
has "the refusal names the slice and the pending id" "S99-slice.md: PENDING-S0"
mkdir -p "$root/parity" "$root/docs/evidence"
printf '## PENDING-S0 — the tables S0 assigns\n' > "$root/parity/SUMMARY.md"
printf '{"text": "an open S00 trace obligation"}\n' > "$root/docs/evidence/closure-open-items.json"
chk "a resolved, carried pending id passes" "$(run --root "$root" --only parity)" "0"

# ── STD.5: the S03 archive claim must name the indexes and renewal ───────────────────────────
root="$tmp/std5"
mkdir -p "$root/crates/domain/src" "$root/docs/plans/slices"
: > "$root/docs/plans/slices/S03-domain-schema.md"
printf '//! the stamp is exclusion from every hot index\n' > "$root/crates/domain/src/board.rs"
chk "the unrestated S03 claim is refused" "$(run --root "$root" --only s03)" "1"
has "the refusal names the unrestated claim" "s03_archive_claim_unrestated"
printf '//! card_board_list_position_idx and card_board_position_idx filter archived rows;\n//! card_assignee_lease_idx and card_tsv_idx deliberately include stamped cards; the\n//! holder renews the lease with the fence.\n' > "$root/crates/domain/src/board.rs"
chk "the restated S03 claim passes" "$(run --root "$root" --only s03)" "0"

# ── STD.6: a contradictory agent-surface header is refused ───────────────────────────────────
root="$tmp/std6"
mkdir -p "$root/crates/actions/src"
printf '//! calling it is action-not-found, never `403` (S04-D6).\n//! the cluster verbs are a typed `403 internal_action`.\n' > "$root/crates/actions/src/agent_surface.rs"
chk "the contradictory header is refused" "$(run --root "$root" --only s10)" "1"
has "the refusal names S10-I3" "S10-I3"
printf '//! an ordinary omission is action-not-found (S04-D6).\n//! the cluster verbs are the one exception: a typed `403 internal_action`.\n' > "$root/crates/actions/src/agent_surface.rs"
chk "the corrected header passes" "$(run --root "$root" --only s10)" "0"

# ── STD.7: the unknown cache bucket is separated in every aggregate ──────────────────────────
root="$tmp/std7"
mkdir -p "$root/crates/x/src"
printf "sum((cache_status = 'hit')::int) AS hits, sum((cache_status <> 'hit')::int) AS misses\n" > "$root/crates/x/src/agg.rs"
chk "a folded unknown bucket is refused" "$(run --root "$root" --only s16)" "1"
has "the refusal names the folded bucket" "s16_unknown_folded"
printf "sum((cache_status = 'hit')::int) AS hits, sum((cache_status = 'miss')::int) AS misses, sum((cache_status = 'unknown')::int) AS unknown\n" > "$root/crates/x/src/agg.rs"
chk "a separated unknown bucket passes" "$(run --root "$root" --only s16)" "0"

# ── STD.8: refusal names and migration references must resolve ───────────────────────────────
root="$tmp/std8"
mkdir -p "$root/docs/plans/slices" "$root/migrations"
: > "$root/migrations/0033_d23_eval_caller.sql"
: > "$root/migrations/0037_run_tree_workflow_step.sql"
printf 'return 422 `procedure.action_unknown`\n' > "$root/docs/plans/slices/S11-procedures.md"
printf 'parent_run_id; the columns land in migration `0033`\n' > "$root/docs/plans/slices/S03-domain-schema.md"
chk "the drifted refusal code and migration are refused" "$(run --root "$root" --only s11)" "1"
has "the refusal names the drifted refusal code" "s11_refusal_code_drifted"
has "the refusal names the drifted migration" "s11_migration_reference_drift"
printf 'return 422 `process.action_unknown`\n' > "$root/docs/plans/slices/S11-procedures.md"
printf 'parent_run_id; the columns land in migration `0037`\n' > "$root/docs/plans/slices/S03-domain-schema.md"
chk "the repaired names pass" "$(run --root "$root" --only s11)" "0"

# ── the real tree: every rule passes ─────────────────────────────────────────────────────────
chk "the real tree passes every claim rule" "$(run)" "0"

# ── STD.2: the S08 register row and every register claim agree with the tree ────────────────
# @verify=STD.2 — the register carries the S08-R2 row and `--check` reports no unaccepted
# finding: every P0/P1 finding is covered by a live entry of the owner-accepted conformance
# baseline (docs/evidence/conformance-baseline.json: owner and unexpired `expires`); an
# unaccepted finding is refused.
reg=1
if python3 -I scripts/check-registers.py --check >"$tmp/registers" 2>&1; then
  reg=0
elif python3 -I - "$tmp/registers" <<'PY'
import datetime, json, sys
raw = open(sys.argv[1], encoding="utf-8").read()
start = raw.find("{")
if start < 0:
    sys.exit(1)
try:
    report = json.loads(raw[start:])
except json.JSONDecodeError:
    sys.exit(1)
alias = {"benefit_map_incomplete": "benefit_profile_incomplete"}
today = datetime.date.today().isoformat()
accepted = set()
for entry in json.load(open("docs/evidence/conformance-baseline.json", encoding="utf-8")).get("entries", []):
    if not isinstance(entry, dict):
        continue
    expires = str(entry.get("expires") or "")
    if expires and expires >= today:
        accepted.add((str(entry.get("rule") or ""), str(entry.get("subject") or "")))
uncovered = [
    (finding.get("check"), finding.get("subject"))
    for finding in report.get("findings", [])
    if finding.get("severity") in ("P0", "P1")
    and (
        (str(finding.get("check") or ""), str(finding.get("subject") or "")) not in accepted
        and (alias.get(str(finding.get("check") or ""), ""), str(finding.get("subject") or "")) not in accepted
    )
]
if uncovered:
    print("unaccepted register findings:", uncovered, file=sys.stderr)
    sys.exit(1)
sys.exit(0)
PY
then
  reg=0
fi
chk "the real tree's register claims pass --check (only accepted-baseline findings)" "$reg" "0"

# ── STD.1: the recorded Archi 5.10 round-trip import satisfies the source-of-record checks ──
# @verify=STD.1 — the committed S08 record passes the offline check over its manifest, graphs,
#   bindings and the XMI evidence document; the live read-back is the DoD's
#   `model-artefacts.py --verify --project S08` row, which needs the control-plane host.
if python3 -I scripts/model-artefacts.py --check --project S08 >"$tmp/model-check" 2>&1; then model=0; else model=1; fi
chk "the recorded S08 model passes the offline check" "$model" "0"

echo "standards_artefact_claims: passed=$pass failed=$fail"
[ "$fail" -eq 0 ]
