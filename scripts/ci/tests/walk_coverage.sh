#!/usr/bin/env bash
# Fixture matrix for scripts/build-walk-coverage.py, plus its command-line contract.
# No server, database, network or clock: the census is the frozen comparator.
#
# The two instrument scenarios of conveyor#1457 bind here (the acceptance commands are the
# instrument's own --check and --gate=P6 runs):
#   @verify=walk-parity.4 — every app-only action carries a disposition
#   @verify=walk-parity.5 — the committed exemptions and census carry the new affordances
#   @verify=WMEM.2.1 — the walk covers the three memory writes itself, without an exemption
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

# 5. The publish guard (require-walk-verified.py): a record is publishable only when every route
#    and action is verified from executed evidence (job-backed run id + passed result) or has an
#    approved exclusion, the executed-evidence counts and run ids are present, and the baseline
#    sha matches the run. The owner decision 2026-12-17 replaced the spec-file/source-seam proxy.
if out=$(python3 scripts/ci/require-walk-verified.py --self-test 2>&1); then
  case "$out" in
    *"0 failing"*) ok "require-walk-verified self-test exits 0" ;;
    *) bad "require-walk-verified self-test reported failures: $out" ;;
  esac
else
  bad "require-walk-verified self-test exited non-zero: $out"
fi

guard=$(mktemp -d)
trap 'rm -rf "$guard"' EXIT
sha=0123456789abcdef0123456789abcdef01234567
scenario='apps/walk/features/x.feature::/x opens'
cat > "$guard/walk-evidence.json" <<JSON
{"schema": 1, "complete": true, "mode": "job", "baseline": {"git_sha": "$sha"},
 "target": {"origin": "https://walk.example", "identity": "deployed Keycloak login"},
 "features": [{"feature": "apps/walk/features/x.feature", "job_id": "job-1", "status": "succeeded"}],
 "scenarios": [{"scenario": "$scenario", "run_id": "job-1", "result": "passed", "report": "r.json"}]}
JSON
mk_record() { # path, status, routes_verified, routes_excluded, actions_verified, actions_excluded
  python3 - "$1" "$2" "$3" "$4" "$5" "$6" "$sha" "$scenario" <<'PY2'
import json, sys
path, status, rv, re_, av, ae, sha, scenario = sys.argv[1:]
rv, re_, av, ae = int(rv), int(re_), int(av), int(ae)
route_status = "verified" if rv else ("excluded" if re_ else status)
action_status = "verified" if av else ("excluded" if ae else status)
record = {
    "summary": {
        "routes_total": rv + re_ if rv + re_ else 1,
        "routes_absent": 0,
        "routes_registered": 0 if status == "verified" else 1,
        "routes_verified": rv,
        "routes_excluded": re_,
        "routes_verified_or_excluded": rv + re_,
        "actions_total": av + ae if av + ae else 1,
        "actions_ungrounded": 0,
        "actions_registered": 0 if status == "verified" else 1,
        "actions_verified": av,
        "actions_excluded": ae,
        "actions_verified_or_excluded": av + ae,
    },
    "evidence": {
        "record": "walk-evidence.json", "mode": "job", "complete": True, "baseline_sha": sha,
        "counts": {"scenarios_total": 1, "scenarios_passed": 1 if (rv or av) else 0,
                   "scenarios_failed": 0, "scenarios_unavailable": 0},
        "run_ids": {scenario: "job-1"} if rv or av else {},
    },
    "routes": [{"walk": "/x", "pattern": "/x", "status": route_status,
                "run_id": "job-1" if route_status == "verified" else None,
                "result": "passed" if route_status == "verified" else None}],
    "actions": [{"name": "x.read", "status": action_status,
                 "run_id": "job-1" if action_status == "verified" else None,
                 "result": "passed" if action_status == "verified" else None}],
}
if status != "verified":
    # proxy/zero shapes carry no executed-evidence block
    record["evidence"] = None
json.dump(record, open(path, "w"))
PY2
}
mk_record "$guard/zero.json" registered 0 0 0 0
mk_record "$guard/full.json" verified 1 0 1 0
mk_record "$guard/excluded.json" excluded 0 1 0 1
# zero/proxy record is refused and names the missing executed evidence
if out=$(python3 scripts/ci/require-walk-verified.py "$guard/zero.json" --evidence "$guard/walk-evidence.json" --expected-sha "$sha" 2>&1); then
  bad "the guard accepted the proxy/zero record"
else
  case "$out" in
    *"missing executed-evidence record block"*) ok "the guard refuses the proxy/zero record naming the missing executed evidence" ;;
    *) bad "the guard refused the proxy/zero record but lacked the reason: $out" ;;
  esac
fi
# a full executed record with matching evidence and baseline sha passes
if out=$(python3 scripts/ci/require-walk-verified.py "$guard/full.json" --evidence "$guard/walk-evidence.json" --expected-sha "$sha" 2>&1); then
  case "$out" in
    *"verified-or-excluded from executed evidence"*"baseline $sha"*) ok "the guard accepts the executed record with matching baseline sha" ;;
    *) bad "the guard accepted but did not report counts/run ids/baseline: $out" ;;
  esac
else
  bad "the guard refused the executed record: $out"
fi
# a wrong run sha is refused naming both shas
wrong=1111111111111111111111111111111111111111
if out=$(python3 scripts/ci/require-walk-verified.py "$guard/full.json" --evidence "$guard/walk-evidence.json" --expected-sha "$wrong" 2>&1); then
  bad "the guard accepted a mismatched baseline sha"
else
  case "$out" in
    *"baseline sha mismatch"*"$sha"*"$wrong"*) ok "the guard refuses a mismatched baseline sha naming both" ;;
    *) bad "the guard refused the mismatched sha without naming both: $out" ;;
  esac
fi
# a missing executed-evidence file is named
if out=$(python3 scripts/ci/require-walk-verified.py "$guard/full.json" --evidence "$guard/nope.json" --expected-sha "$sha" 2>&1); then
  bad "the guard accepted a missing executed-evidence file"
else
  case "$out" in
    *"missing executed-evidence record at"*) ok "the guard refuses a missing executed-evidence file by name" ;;
    *) bad "the guard refused a missing evidence file without naming it: $out" ;;
  esac
fi

# WMEM.2.1 (#4776): the walk covers the three memory writes itself. None has an exemption, each is
# granted once to the scenario that opens the Memory screen, and both checks pass that way.
if out=$(python3 -I - 2>&1 <<'PY'
import json

names = {"memory.remember", "memory.record_expire", "memory.digest_rebuild"}
screen = "apps/walk/features/knowledge.feature::/knowledge/memory mounts its destination"
with open("docs/evidence/walk-exemptions.json", encoding="utf-8") as record:
    exempt = names & {row["surface"] for row in json.load(record)["exemptions"]}
if exempt:
    raise SystemExit(f"still exempt: {sorted(exempt)}")
with open("docs/evidence/walk-action-map.json", encoding="utf-8") as record:
    grants = json.load(record)["grants"]
granted = sorted((name, row["scenario"]) for row in grants for name in row["actions"] if name in names)
if granted != sorted((name, screen) for name in names):
    raise SystemExit(f"grants: {granted}")
PY
); then
  ok "WMEM.2.1 the three memory writes have no exemption and one grant each"
else
  bad "the three memory writes: $out"
fi
if out=$($B --check 2>&1); then
  ok "the coverage check passes without the three memory exemptions"
else
  bad "the coverage check without the three memory exemptions: $out"
fi
if out=$(python3 -I scripts/ci/walk-grounding-check.py --actions --served served-spec.lock.json 2>&1); then
  ok "the action grounding check passes without the three memory exemptions"
else
  bad "the action grounding check without the three memory exemptions: $out"
fi

exit "$fail"
