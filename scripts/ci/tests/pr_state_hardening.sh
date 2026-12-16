#!/usr/bin/env bash
# @verify=CISCRIPT.1 a hung gh/git call is a GhError and the CLI exits 2 (instrument failure)
# @verify=CISCRIPT.2 a non-404 classic-protection read failure blocks; 404 stays an empty set
#
# Offline fixture matrix for the fail-closed hardening of scripts/ci/pr_state.py. A fake `gh`
# serves recorded JSON; the existing scripts/ci/tests/pr_state.sh matrix is read-only and still
# runs unchanged in CI.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

tmp="$(mktemp -d "${TMPDIR:-/tmp}/pr-state-hardening.XXXXXX")"
trap 'rm -rf "$tmp"' EXIT
fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1" >&2; fail=1; }

# ── CISCRIPT.1: a timeout or failed host tool becomes GhError and exit 2 ─────────────────────
if PYTHONPATH=scripts/ci python3 - <<'PY'
import pr_state

try:
    pr_state.run(["sleep", "2"], timeout=0.1)
except pr_state.GhError:
    pass
except Exception as exc:  # noqa: BLE001 - the point is the exact exception class
    raise SystemExit(f"expected GhError, got {type(exc).__name__}: {exc}")
else:
    raise SystemExit("expected a timeout to raise GhError")

original = pr_state.run


def timeout(*_args, **_kwargs):
    raise pr_state.GhError("simulated gh timeout")


pr_state.run = timeout
try:
    code = pr_state.main(["42", "--repo", "nonagenticai/conveyor"])
finally:
    pr_state.run = original
if code != 2:
    raise SystemExit(f"expected main to return 2 on GhError, got {code}")
PY
then
  ok "CISCRIPT.1 a hung host tool raises GhError and the CLI maps it to exit 2"
else
  bad "CISCRIPT.1 a hung host tool was not mapped to a GhError/exit 2"
fi

# ── CISCRIPT.2: classic protection 500 blocks; 404 is an empty required-context set ─────────
mkdir -p "$tmp/bin" "$tmp/fx"
cat > "$tmp/bin/gh" <<'FAKE'
#!/usr/bin/env bash
args="$*"
case "$args" in
  "pr view "*) cat "$FIXTURE_DIR/pr_view.json" ;;
  "api graphql "*) cat "$FIXTURE_DIR/graphql.json" ;;
  "api repos/"*"/branches/"*"/protection")
    mode="$(cat "$FIXTURE_DIR/protection_mode" 2>/dev/null || echo ok)"
    case "$mode" in
      ok) cat "$FIXTURE_DIR/protection.json" ;;
      404) echo "gh: Branch not protected (HTTP 404)" >&2; exit 1 ;;
      500) echo "gh: Internal Server Error (HTTP 500)" >&2; exit 1 ;;
      *) echo "fake gh: unknown protection_mode $mode" >&2; exit 99 ;;
    esac ;;
  "api repos/"*"/rulesets/"*) cat "$FIXTURE_DIR/ruleset.json" ;;
  "api repos/"*"/rulesets") cat "$FIXTURE_DIR/rulesets.json" ;;
  "api repos/"*"/commits/"*"/check-runs"*) cat "$FIXTURE_DIR/check_runs.json" ;;
  "api repos/"*"/compare/"*) cat "$FIXTURE_DIR/compare.json" ;;
  *) echo "fake gh: unsupported call: $args" >&2; exit 99 ;;
esac
FAKE
chmod +x "$tmp/bin/gh"

cat > "$tmp/fx/pr_view.json" <<'EOF'
{"number":42,"state":"OPEN","mergeStateStatus":"BLOCKED","mergeable":"MERGEABLE","headRefOid":"aaa111","headRefName":"issue/42-x","baseRefName":"main","url":"https://github.com/nonagenticai/conveyor/pull/42","title":"fixture PR","autoMergeRequest":null}
EOF
cat > "$tmp/fx/graphql.json" <<'EOF'
{"data":{"repository":{"pullRequest":{"id":"PR_x","mergeQueueEntry":null}}}}
EOF
cat > "$tmp/fx/rulesets.json" <<'EOF'
[{"id":9001,"name":"main","target":"branch"}]
EOF
cat > "$tmp/fx/ruleset.json" <<'EOF'
{"id":9001,"name":"main","rules":[{"type":"merge_queue","parameters":{}}]}
EOF
cat > "$tmp/fx/protection.json" <<'EOF'
{"required_status_checks":{"contexts":["checks"],"checks":[{"context":"checks"}]}}
EOF
cat > "$tmp/fx/compare.json" <<'EOF'
{"status":"identical","ahead_by":0,"behind_by":0}
EOF
cat > "$tmp/fx/check_runs.json" <<'EOF'
{"total_count":1,"check_runs":[{"id":1,"name":"checks","status":"completed","conclusion":"success","html_url":""}]}
EOF

export PATH="$tmp/bin:$PATH"

# 500: the required-context list could not be read; the verdict must not read ready.
echo 500 > "$tmp/fx/protection_mode"
out="$(FIXTURE_DIR="$tmp/fx" python3 scripts/ci/pr_state.py 42 --repo nonagenticai/conveyor --json)"
if OUT="$out" python3 - <<'PY'
import json, os
r = json.loads(os.environ["OUT"])
assert r["classic_protection"]["read_failed"] is True, r["classic_protection"]
assert r["verdict"] == "blocked", r["verdict"]
assert any("classic branch protection" in b and "could not be read" in b for b in r["blockers"]), r["blockers"]
assert r["required_contexts"] == [], r["required_contexts"]
PY
then
  ok "CISCRIPT.2 a 500 classic-protection read failure blocks the verdict"
else
  bad "CISCRIPT.2 a 500 classic-protection read failure did not block the verdict"
fi
if FIXTURE_DIR="$tmp/fx" python3 scripts/ci/pr_state.py 42 --repo nonagenticai/conveyor --gate >/dev/null 2>&1; then
  bad "CISCRIPT.2 --gate exited 0 on a classic-protection read failure"
else
  ok "CISCRIPT.2 --gate exits 1 on a classic-protection read failure"
fi

# 404: the branch carries no classic protection; the empty set is not a blocker.
echo 404 > "$tmp/fx/protection_mode"
out="$(FIXTURE_DIR="$tmp/fx" python3 scripts/ci/pr_state.py 42 --repo nonagenticai/conveyor --json)"
if OUT="$out" python3 - <<'PY'
import json, os
r = json.loads(os.environ["OUT"])
assert r["classic_protection"]["read_failed"] is False, r["classic_protection"]
assert r["required_contexts"] == [], r["required_contexts"]
assert r["verdict"] == "ready", r["verdict"]
assert not any("classic branch protection" in b for b in r["blockers"]), r["blockers"]
PY
then
  ok "CISCRIPT.2 a 404 classic-protection response stays an empty context set"
else
  bad "CISCRIPT.2 a 404 classic-protection response did not stay an empty set"
fi

if [ "$fail" -ne 0 ]; then
  echo "pr_state hardening matrix FAILED" >&2
  exit 1
fi
echo "pr_state hardening matrix passed"
