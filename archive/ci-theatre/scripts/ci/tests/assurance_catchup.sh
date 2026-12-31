#!/usr/bin/env bash
# Fixture for scripts/ci/assurance-catchup.py (#1978).
#
#   @verify=B1.1  a stale acceptance is dispatched with skip_commands=true, its decision named
#   @verify=B1.2  a fresh acceptance suppresses and only the stale pmo-review dispatches
#   @verify=B1.3  no run dispatches, an in-flight run suppresses, --force dispatches both
#   @verify=B2.1  the workflow is hourly at :45, dispatchable, and holds only actions:write
#
# A fake `gh` on PATH serves the run lists and records every call: no network, no database.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

TMP="$(mktemp -d "${TMPDIR:-/tmp}/assurance-catchup.XXXXXX")"
trap 'rm -rf "$TMP"' EXIT
mkdir -p "$TMP/bin" "$TMP/runs"

# A `gh` stub: `run list --workflow <wf>` serves $RUNS_DIR/<wf>.json (absent -> []), and
# `workflow run` is a no-op the log records. Any other call fails the run.
cat > "$TMP/bin/gh" <<'EOF'
#!/usr/bin/env bash
set -euo pipefail
printf '%s\n' "$*" >> "$GH_LOG"
args=("$@")
case "${args[0]:-} ${args[1]:-}" in
  "run list")
    wf=""
    for ((i = 0; i < ${#args[@]}; i++)); do
      if [ "${args[$i]}" = "--workflow" ]; then wf="${args[$((i + 1))]}"; fi
    done
    if [ -n "$wf" ] && [ -s "$RUNS_DIR/$wf.json" ]; then cat "$RUNS_DIR/$wf.json"; else echo '[]'; fi
    ;;
  "workflow run")
    :
    ;;
  *)
    echo "gh stub: unexpected call: ${args[*]}" >&2
    exit 9
    ;;
esac
EOF
chmod +x "$TMP/bin/gh"

export PATH="$TMP/bin:$PATH"
export GH_LOG="$TMP/gh.log" RUNS_DIR="$TMP/runs"

NOW=2026-12-09T12:00:00Z
SCRIPT=scripts/ci/assurance-catchup.py

runs() { # runs <workflow> <createdAt> <status>
  printf '[{"createdAt": "%s", "status": "%s"}]\n' "$2" "$3" > "$RUNS_DIR/$1.json"
}
no_runs() { rm -f "$RUNS_DIR/$1.json"; }
reset() { : > "$GH_LOG"; }
count() { grep -c "$1" "$GH_LOG" 2>/dev/null || true; }
named() { grep -q "$1" <<<"$2"; }

# B1.1 — acceptance 27 h stale, pmo-review 2 h fresh: only acceptance dispatches, with the
# schedule's cheap arguments, and both decisions are named.
runs acceptance.yml 2026-12-08T09:00:00Z completed
runs pmo-review.yml 2026-12-09T10:00:00Z completed
reset
out=$(python3 -I "$SCRIPT" --now "$NOW")
if [ "$(count '^workflow run acceptance\.yml -f skip_commands=true$')" = "1" ]; then
  ok "B1.1 the stale acceptance is dispatched with skip_commands=true"
else
  bad "B1.1 acceptance was not dispatched with skip_commands=true: $(tr '\n' ';' < "$GH_LOG")"
fi
if [ "$(count '^workflow run pmo-review')" = "0" ]; then
  ok "B1.1 the fresh pmo-review is not dispatched"
else
  bad "B1.1 pmo-review was dispatched: $(tr '\n' ';' < "$GH_LOG")"
fi
if named 'acceptance\.yml: newest run started 27\.0 h ago .* -> dispatch' "$out"; then
  ok "B1.1 the acceptance decision is named"
else
  bad "B1.1 the acceptance decision is not named: $out"
fi
if named 'pmo-review\.yml: newest run started 2\.0 h ago .* -> suppressed' "$out"; then
  ok "B1.1 the pmo-review decision is named"
else
  bad "B1.1 the pmo-review decision is not named: $out"
fi

# B1.2 — acceptance 2 h fresh, pmo-review 30 h stale: only pmo-review dispatches, with no extra
# arguments.
runs acceptance.yml 2026-12-09T10:00:00Z completed
runs pmo-review.yml 2026-12-08T06:00:00Z completed
reset
out=$(python3 -I "$SCRIPT" --now "$NOW")
if [ "$(count '^workflow run pmo-review\.yml$')" = "1" ]; then
  ok "B1.2 the stale pmo-review is dispatched"
else
  bad "B1.2 pmo-review was not dispatched: $(tr '\n' ';' < "$GH_LOG")"
fi
if [ "$(count '^workflow run acceptance\.yml')" = "0" ]; then
  ok "B1.2 the fresh acceptance is not dispatched"
else
  bad "B1.2 acceptance was dispatched: $(tr '\n' ';' < "$GH_LOG")"
fi

# B1.3a — a workflow with no run dispatches (the default's first fire).
no_runs acceptance.yml
runs pmo-review.yml 2026-12-09T10:00:00Z completed
reset
out=$(python3 -I "$SCRIPT" --now "$NOW")
if [ "$(count '^workflow run acceptance\.yml -f skip_commands=true$')" = "1" ]; then
  ok "B1.3 a workflow with no run is dispatched"
else
  bad "B1.3 the no-run workflow was not dispatched: $(tr '\n' ';' < "$GH_LOG")"
fi
if named 'acceptance\.yml: no run recorded -> dispatch' "$out"; then
  ok "B1.3 the no-run decision is named"
else
  bad "B1.3 the no-run decision is not named: $out"
fi

# B1.3b — an in-flight run suppresses its workflow while the other stays fresh.
runs acceptance.yml 2026-12-09T10:00:00Z completed
runs pmo-review.yml 2026-12-09T11:00:00Z in_progress
reset
out=$(python3 -I "$SCRIPT" --now "$NOW")
if [ "$(count '^workflow run')" = "0" ]; then
  ok "B1.3 an in-flight run suppresses the dispatch"
else
  bad "B1.3 a dispatch ran beside an in-flight run: $(tr '\n' ';' < "$GH_LOG")"
fi
if named 'pmo-review\.yml: newest run started 1\.0 h ago and is in_progress .* -> suppressed' "$out"; then
  ok "B1.3 the in-flight decision is named"
else
  bad "B1.3 the in-flight decision is not named: $out"
fi

# B1.3c — the operator's force dispatches both even when both are fresh.
runs acceptance.yml 2026-12-09T10:00:00Z completed
runs pmo-review.yml 2026-12-09T10:00:00Z completed
reset
out=$(python3 -I "$SCRIPT" --now "$NOW" --force)
if [ "$(count '^workflow run acceptance\.yml -f skip_commands=true$')" = "1" ] \
  && [ "$(count '^workflow run pmo-review\.yml$')" = "1" ]; then
  ok "B1.3 --force dispatches both"
else
  bad "B1.3 --force did not dispatch both: $(tr '\n' ';' < "$GH_LOG")"
fi
if named 'acceptance\.yml: forced by the operator -> dispatch' "$out" \
  && named 'pmo-review\.yml: forced by the operator -> dispatch' "$out"; then
  ok "B1.3 the forced decisions are named"
else
  bad "B1.3 the forced decisions are not named: $out"
fi

# B2.1 — the workflow's shape: hourly at :45, dispatchable with the two inputs, and the only
# write is actions:write.
WF=.github/workflows/assurance-catchup.yml
if [ -f "$WF" ] \
  && grep -q 'cron: "45 \* \* \* \*"' "$WF" \
  && grep -q "workflow_dispatch:" "$WF" \
  && grep -q "force:" "$WF" \
  && grep -q "stale_after_hours:" "$WF"; then
  ok "B2.1 the workflow is hourly at :45 and dispatchable with force and stale_after_hours"
else
  bad "B2.1 the workflow lacks its schedule or dispatch inputs"
fi
if grep -q "actions: write" "$WF" && grep -q "contents: read" "$WF" && ! grep -q "contents: write" "$WF"; then
  ok "B2.1 the catch-up writes actions only; no job writes contents"
else
  bad "B2.1 the workflow's permissions are not actions:write + contents:read"
fi
if grep -q "python3 -I scripts/ci/assurance-catchup.py" "$WF"; then
  ok "B2.1 the workflow runs the catch-up"
else
  bad "B2.1 the workflow does not run the catch-up"
fi

echo
if [ "$fail" = 0 ]; then echo "assurance_catchup: all checks passed"; else echo "assurance_catchup: FAILED"; fi
exit "$fail"
