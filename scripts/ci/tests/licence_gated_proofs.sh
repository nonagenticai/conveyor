#!/usr/bin/env bash
# @verify=REL.4 — S21's slice verdict has one reproducing command, and the v1-p66-1 lane-refusal clause's
# delivery-card marker is evidenced: the marker is the `cards.assign` / card.job_binding_id
# binding (docs/evidence/v1-conformance-findings.json, migrations/0040_organisation.sql:203).
#
# The real tree is checked first. Every check is root-parameterised, and the failure paths are
# then proved on throwaway fixtures with the SAME functions:
#   - an S21 plan with no `## Gate` section is refused;
#   - a v1-p66-1 row with no resolved_by is refused;
#   - a resolved row whose named test is absent from the tree is refused.
#
# REL.3's two licence-gated live legs are deployment-gated. A recorded receipt is validated when
# present; when absent the prerequisite is stated and the leg is NEVER counted as a pass.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

fail=0
ok()  { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

GATE_CMD='bash scripts/ci/gate-affected.sh'
CONTRACT_CMD='python3 scripts/ci/pr_contract.py'
REL3_RECEIPT="${REL3_RECEIPT:-docs/evidence/REL.3-licence-gated.json}"

SB="$(mktemp -d "${TMPDIR:-/tmp}/licence-gated-proofs.XXXXXX")"
trap 'rm -rf "$SB"' EXIT

# ── the one finding parser: resolution, named tests, mechanism ────────────────────────────
cat > "$SB/finding_v1_p66_1.py" <<'PY'
import json, pathlib, sys

path, root = sys.argv[1], pathlib.Path(sys.argv[2])
doc = json.load(open(path, encoding="utf-8"))
rows = doc.get("findings", doc) if isinstance(doc, dict) else doc
row = next((r for r in rows if r.get("id") == "v1-p66-1"), None)
if row is None:
    print("refused: v1-p66-1 is absent from the findings register")
    sys.exit(1)
resolved = row.get("resolved_by")
if not isinstance(resolved, dict):
    print("refused: v1-p66-1 is unresolved (no resolved_by row)")
    sys.exit(1)
missing = [k for k in ("commit", "test", "evidence") if not str(resolved.get(k) or "").strip()]
if missing:
    print("refused: v1-p66-1's resolved_by is missing " + ", ".join(missing))
    sys.exit(1)
problems = []
refs = [ref.strip() for ref in str(resolved["test"]).split(";") if ref.strip()]
if not refs:
    problems.append("resolved_by.test names no test")
for ref in refs:
    if "::" not in ref:
        problems.append(f"unreadable test reference: {ref}")
        continue
    rel, name = ref.split("::", 1)
    candidate = root / rel
    if not candidate.is_file():
        problems.append(f"named test file missing: {rel}")
    elif f"fn {name}(" not in candidate.read_text(encoding="utf-8"):
        problems.append(f"named test not found: {ref}")
if problems:
    print("refused: v1-p66-1's resolved_by names evidence that does not exist: " + "; ".join(problems))
    sys.exit(1)
print("ok: v1-p66-1 is resolved and every named test exists")
PY

# ── the REL.3 receipt parser: both legs, request, provider response and token tenant ──────
cat > "$SB/rel3_receipt.py" <<'PY'
import json, sys

path = sys.argv[1]
doc = json.load(open(path, encoding="utf-8"))
legs = {leg.get("leg"): leg for leg in doc.get("legs", []) if isinstance(leg, dict)}
problems = []
for name in ("model", "router-laya"):
    leg = legs.get(name)
    if leg is None:
        problems.append(f"missing leg {name}")
        continue
    for field in ("request", "response", "token_tenant"):
        if not str(leg.get(field) or "").strip():
            problems.append(f"leg {name} has no {field}")
if problems:
    print("refused: REL.3 receipt is not a recorded run: " + "; ".join(problems))
    sys.exit(1)
print("ok: REL.3 recorded receipt accepted (model and router-plus-laya legs)")
PY

# ── checks (root-parameterised so the fixtures run this same logic) ───────────────────────
check_s21_gate() {
  local plan="$1"
  [ -f "$plan" ] || { echo "refused: S21 plan not found at $plan" >&2; return 1; }
  grep -qx '## Gate' "$plan" \
    || { echo "refused: $plan has no '## Gate' section" >&2; return 1; }
  local section
  section="$(awk '/^## Gate$/{on=1; next} on && /^## /{exit} on' "$plan")"
  grep -qF "$GATE_CMD" <<<"$section" \
    || { echo "refused: the '## Gate' section does not name '$GATE_CMD'" >&2; return 1; }
  grep -qF "$CONTRACT_CMD" <<<"$section" \
    || { echo "refused: the '## Gate' section does not name '$CONTRACT_CMD'" >&2; return 1; }
  echo "ok: S21's '## Gate' names one reproducing command"
}

check_v1_p66_1() {
  local findings="$1" root="${2:-.}" report
  [ -f "$findings" ] \
    || { echo "refused: findings register not found at $findings" >&2; return 1; }
  if ! report="$(python3 -I "$SB/finding_v1_p66_1.py" "$findings" "$root" 2>&1)"; then
    echo "$report" >&2
    return 1
  fi
  echo "$report"
  local migration="$root/migrations/0040_organisation.sql"
  local assign="$root/crates/actions/src/board/assign.rs"
  grep -qE 'ADD COLUMN job_binding_id uuid' "$migration" \
    || { echo "refused: $migration no longer carries card.job_binding_id" >&2; return 1; }
  grep -qF 'name = "cards.assign"' "$assign" \
    || { echo "refused: $assign no longer registers cards.assign" >&2; return 1; }
  grep -qF 'job_binding_id' "$assign" \
    || { echo "refused: $assign does not write the card's job_binding_id" >&2; return 1; }
  echo "ok: the delivery-card marker is the cards.assign / job_binding_id binding"
}

check_rel3() {
  local receipt="$1"
  if [ ! -f "$receipt" ]; then
    echo "PREREQUISITE (deployment-gated, NOT verified): REL.3 has no recorded receipt at $receipt."
    echo "  Run both licence-gated legs on the owner-approved scratch-tenant chain (#2084) and record"
    echo "  {legs:[{leg:'model',request,response,token_tenant},{leg:'router-laya',request,response,token_tenant}]}."
    echo "  Until then this leg is reported, never passed."
    return 0
  fi
  python3 -I "$SB/rel3_receipt.py" "$receipt" \
    || { echo "refused: $receipt is not a valid REL.3 recorded receipt" >&2; return 1; }
}

# ── the real tree ─────────────────────────────────────────────────────────────────────────
echo "== real tree =="
check_s21_gate docs/plans/slices/S21-message-construction.md || fail=1
check_v1_p66_1 docs/evidence/v1-conformance-findings.json . || fail=1
check_rel3 "$REL3_RECEIPT" || fail=1

# ── failure-path fixtures ─────────────────────────────────────────────────────────────────
echo "== failure fixtures =="

new_fixture() {
  local dir="$SB/fixtures/$1"
  mkdir -p "$dir/docs/plans/slices" "$dir/docs/evidence" "$dir/migrations" \
    "$dir/crates/actions/src/board" "$dir/crates/actions/tests"
  cp docs/plans/slices/S21-message-construction.md "$dir/docs/plans/slices/"
  cp docs/evidence/v1-conformance-findings.json "$dir/docs/evidence/"
  cp migrations/0040_organisation.sql "$dir/migrations/"
  cp crates/actions/src/board/assign.rs "$dir/crates/actions/src/board/"
  cp crates/actions/tests/card_handoff.rs "$dir/crates/actions/tests/"
  echo "$dir"
}

strip_gate() {
  python3 -I - "$1/docs/plans/slices/S21-message-construction.md" <<'PY'
import pathlib, sys
path = pathlib.Path(sys.argv[1])
text = path.read_text(encoding="utf-8")
head, sep, _ = text.partition("\n## Gate\n")
path.write_text((head + "\n") if sep else text, encoding="utf-8")
PY
}

unresolve_finding() {
  python3 -I - "$1/docs/evidence/v1-conformance-findings.json" <<'PY'
import json, sys
path = sys.argv[1]
doc = json.load(open(path, encoding="utf-8"))
for row in doc["findings"]:
    if row.get("id") == "v1-p66-1":
        row["resolved_by"] = None
json.dump(doc, open(path, "w", encoding="utf-8"))
PY
}

drop_named_test() {
  python3 -I - "$1/crates/actions/tests/card_handoff.rs" <<'PY'
import pathlib, sys
path = pathlib.Path(sys.argv[1])
text = path.read_text(encoding="utf-8")
needle = "async fn a_handoff_without_acceptance_is_refused("
path.write_text(text.replace(needle, "async fn removed_" + needle[len("async fn "):]), encoding="utf-8")
PY
}

fixture="$(new_fixture no-gate)"
strip_gate "$fixture"
if out="$(check_s21_gate "$fixture/docs/plans/slices/S21-message-construction.md" 2>&1)"; then
  bad "fixture: a plan with no '## Gate' section passed"
else
  grep -q "no '## Gate' section" <<<"$out" \
    && ok "fixture: a plan with no '## Gate' section is refused" \
    || bad "fixture: the refusal does not name the missing '## Gate' section: $out"
fi

fixture="$(new_fixture unresolved)"
unresolve_finding "$fixture"
if out="$(check_v1_p66_1 "$fixture/docs/evidence/v1-conformance-findings.json" "$fixture" 2>&1)"; then
  bad "fixture: an unresolved v1-p66-1 row passed"
else
  grep -q 'v1-p66-1' <<<"$out" \
    && ok "fixture: an unresolved v1-p66-1 row is refused and named" \
    || bad "fixture: the refusal does not name v1-p66-1: $out"
fi

fixture="$(new_fixture missing-test)"
drop_named_test "$fixture"
if out="$(check_v1_p66_1 "$fixture/docs/evidence/v1-conformance-findings.json" "$fixture" 2>&1)"; then
  bad "fixture: a resolved row whose named test is absent passed"
else
  grep -q 'a_handoff_without_acceptance_is_refused' <<<"$out" \
    && ok "fixture: a missing named test is refused and named" \
    || bad "fixture: the refusal does not name the missing test: $out"
fi

# ── verdict ──────────────────────────────────────────────────────────────────────────────
if [ "$fail" -ne 0 ]; then
  echo "licence_gated_proofs: FAILED"
  exit 1
fi
echo "licence_gated_proofs: PASS"
