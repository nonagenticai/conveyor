#!/usr/bin/env bash
# Fixture matrix for scripts/build-walk-coverage.py, plus its command-line contract.
# No server, database, network or clock: the census is the frozen comparator.
#
# The two instrument scenarios of conveyor#1457 bind here (the acceptance commands are the
# instrument's own --check and --gate=P6 runs):
#   @verify=walk-parity.4 — every app-only action carries a disposition
#   @verify=walk-parity.5 — the committed exemptions and census carry the new affordances
#   @verify=count-derived.1 — the census is compared to a fresh --freeze, not a pinned count
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

B="python3 scripts/build-walk-coverage.py"
fail=0

ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

# 1. The rule matrix. The four failure modes (a claim without a registry row, an action claim
#    without the action sheet, a claimed spec that is missing, an expired exemption) live here;
#    a regression is a FAIL line and a non-zero exit.
if out=$($B --self-test 2>&1); then
  ok "self-test exits 0"
else
  bad "self-test exited non-zero"
  printf '%s\n' "$out"
fi
case "$out" in
  *"0 failing"*) ok "self-test reports 0 failing" ;;
  *) bad "self-test reported failures" ;;
esac
case "$out" in
  *FAIL:*) bad "self-test printed a FAIL line" ;;
  *) ok "self-test printed no FAIL line" ;;
esac

# 2. Determinism: two runs, byte-identical. A difference means the instrument depends on
#    wall time or iteration order.
if a=$($B --print 2>&1) && b=$($B --print 2>&1) && [ "$a" = "$b" ]; then
  ok "output is deterministic"
else
  bad "output is not deterministic"
fi

# 3. The committed census is exactly what --freeze derives from the sources, and the report
#    accounts for every route and action. No count is pinned: a new action passes as soon as the
#    census and the code agree, whatever the total. The baseline block (today's date and the
#    freeze ref) and the provenance block (source-tree fingerprints) are re-baseline metadata,
#    not derived census data; the committed copies are pinned and every other byte — counts,
#    routes, actions and their metadata — must match a fresh freeze.
census=docs/evidence/walk-census.json
fresh=$(mktemp -d "${TMPDIR:-/tmp}/walk-census.XXXXXX")
git archive HEAD -- \
  apps/web/src/app.rs \
  apps/walk/e2e \
  apps/walk/src \
  crates/actions/src \
  crates/proof-core/src \
  docs/design/data/actions.json \
  docs/evidence/walk-exemptions.json \
  scripts/build-v2-coverage.py \
  scripts/build-walk-coverage.py \
  | tar -x -C "$fresh"
if python3 -I "$fresh/scripts/build-walk-coverage.py" --freeze --baseline "$(git rev-parse HEAD)" >/dev/null 2>&1 \
  && python3 -I - "$fresh/docs/evidence/walk-census.json" "$census" <<'PY'
import json
import sys

fresh_path, committed_path = sys.argv[1], sys.argv[2]
fresh = json.loads(open(fresh_path, encoding="utf-8").read())
committed_text = open(committed_path, encoding="utf-8").read()
committed = json.loads(committed_text)
# The two re-baseline blocks: today's date and the freeze ref, and the source-tree
# fingerprints. Everything the generator derives (counts, routes, actions and their metadata)
# must be byte-identical.
for key in ("baseline", "provenance"):
    fresh[key] = committed[key]
assert json.dumps(fresh, indent=2, sort_keys=False) + "\n" == committed_text
PY
then
  ok "the committed census is the generator's fresh output"
else
  bad "the committed census is not the generator's fresh output"
fi
rm -rf "$fresh"

if printf '%s' "$a" | python3 -c '
import json, sys
d = json.load(sys.stdin)
c = d["counts"]
assert c["actions"] == c["attrs"] + c["manual"], c
assert len(d["routes"]) == c["routes"], (len(d["routes"]), c)
assert len(d["actions"]) == c["actions"], (len(d["actions"]), c)
assert sum(1 for a in d["actions"] if a["source"] == "manual") == c["manual"], c
assert sum(1 for a in d["actions"] if a["source"] == "attr") == c["attrs"], c
drift = d["drift"]
assert not any(drift[k] for k in ("missing_routes", "extra_routes", "missing_actions", "extra_actions")), drift
'; then
  ok "the report accounts for every route and action; the census matches the live sources"
else
  bad "the report does not account for the census, or the census drifted from the sources"
fi

# 4. The committed record passes claims integrity. At W0 every row is absent by design;
#    --gate=P6 is the strict completeness gate and is exercised by the self-test.
if $B --check >/dev/null 2>&1; then
  ok "--check exits 0 (claims integrity)"
else
  bad "--check exited non-zero"
fi

# 5. The publish guard: a record is publishable only when every route registered in the router
#    (total minus absent) is verified. `routes_registered` in the record counts unverified
#    routes, so 0/59 must be refused even though routes_registered is 59.
guard=$(mktemp -d)
trap 'rm -rf "$guard"' EXIT
mk() {
  python3 - "$guard/$1" "$2" "$3" "$4" <<'PY'
import json, sys
path, total, absent, verified = sys.argv[1], int(sys.argv[2]), int(sys.argv[3]), int(sys.argv[4])
json.dump(
    {
        "summary": {
            "routes_total": total,
            "routes_absent": absent,
            "routes_verified": verified,
            "routes_registered": total - absent - verified,
        }
    },
    open(path, "w"),
)
PY
}
mk zero.json 59 0 0
mk full.json 59 0 59
mk absent.json 59 2 57
if python3 scripts/ci/require-walk-verified.py "$guard/zero.json" >/dev/null 2>&1; then
  bad "the guard accepted the report-less record (0/59)"
else
  ok "the guard refuses the report-less record"
fi
if python3 scripts/ci/require-walk-verified.py "$guard/full.json" >/dev/null 2>&1; then
  ok "the guard accepts a 59/59 record"
else
  bad "the guard refused the verified record"
fi
if python3 scripts/ci/require-walk-verified.py "$guard/absent.json" >/dev/null 2>&1; then
  ok "the guard accepts 57/57 with 2 absent routes"
else
  bad "the guard refused a complete record with absent routes"
fi

exit "$fail"
