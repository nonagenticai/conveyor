#!/usr/bin/env bash
# workflow_job_names.sh — every workflow job name is unique and renamed jobs leave no stale refs
# (conveyor#3262).
#
#   @verify=JOBNAME.1 the workflow tree has no duplicate job name across workflows and the check
#                      lists every job name as defined in exactly one workflow file
#   @verify=JOBNAME.2 a renamed job has no stale reference left in workflows, scripts or docs
#   @verify=JOBNAME.3 two workflows defining the same job name fail the check naming both files
#                      and the duplicated job name
#
# Usage: bash scripts/ci/tests/workflow_job_names.sh JOBNAME.1|JOBNAME.2|JOBNAME.3|all
#
# Offline: fixture workflow trees live under a temp directory removed on exit.
set -euo pipefail

ID="${1:-all}"
case "$ID" in
  JOBNAME.1|JOBNAME.2|JOBNAME.3|all) ;;
  *) echo "usage: $0 JOBNAME.1|JOBNAME.2|JOBNAME.3|all" >&2; exit 2 ;;
esac
want() { [ "$ID" = "all" ] || [ "$ID" = "$1" ]; }

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || true)"
if [ -z "$ROOT" ]; then
  ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
fi
cd "$ROOT" || exit 1

CHECK=scripts/ci/check-workflow-job-names.py
tmp="$(mktemp -d "${TMPDIR:-/tmp}/workflow-job-names.XXXXXX")"
trap 'rm -rf "$tmp"' EXIT

fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

# ── JOBNAME.1: the repository workflow tree has unique job names ─────────────────────────────
if want JOBNAME.1; then
  rc=0
  out="$(python3 -I "$CHECK" 2>&1)" || rc=$?
  why=""
  if [ "$rc" -ne 0 ]; then
    why="check exited $rc: $(printf '%s' "$out" | tail -n 3 | tr '\n' ' ')"
  else
    listed="$(printf '%s\n' "$out" | awk -F '\t' 'NF==2 && $1 != "" && $2 ~ /\.ya?ml$/' || true)"
    # Every job name is listed once, with the workflow file that defines it.
    dups="$(printf '%s\n' "$listed" | cut -f1 | sort | uniq -d || true)"
    if [ -z "$listed" ]; then
      why="check listed no job names"
    elif [ -n "$dups" ]; then
      why="a job name is listed more than once: $(printf '%s' "$dups" | tr '\n' ' ')"
    else
      for pair in \
        "classify	ci-public.yml" \
        "walk-gate	walk.yml" \
        "web-gate	web.yml" \
        "gate-evidence-walk	gate-evidence.yml" \
        "design-pack-publish	design-pack-publish.yml" \
        "publish-record	publish-record.yml" \
        "release-publish	release.yml" \
        "publish	walk-live.yml"; do
        if ! printf '%s\n' "$listed" | grep -Fxq -- "$pair"; then
          why="missing job listing: $pair"
          break
        fi
      done
      if [ -z "$why" ]; then
        # Every workflow file that defines jobs appears in the listing.
        for wf in .github/workflows/*.yml; do
          base="${wf##*/}"
          if grep -qE '^  [A-Za-z0-9_-]+:[[:space:]]*$' "$wf" \
             && ! printf '%s\n' "$listed" | cut -f2 | grep -Fxq -- "$base"; then
            why="workflow $base is missing from the job listing"
            break
          fi
        done
      fi
    fi
  fi
  if [ -z "$why" ]; then
    ok "JOBNAME.1 every workflow job name is defined in exactly one workflow file and all names are listed"
  else
    bad "JOBNAME.1 $why"
  fi
fi

# ── JOBNAME.2: no stale reference to a renamed job remains ───────────────────────────────────
if want JOBNAME.2; then
  rc=0
  out="$(python3 -I "$CHECK" 2>&1)" || rc=$?
  why=""
  if [ "$rc" -ne 0 ]; then
    why="repository check exited $rc: $(printf '%s' "$out" | tail -n 3 | tr '\n' ' ')"
  else
    # Negative control: a fixture tree holding a stale script and a stale doc must be refused.
    fx="$tmp/stale"
    mkdir -p "$fx/.github/workflows" "$fx/scripts/ci" "$fx/docs"
    cat > "$fx/.github/workflows/gate-evidence.yml" <<'YML'
name: gate-evidence
on: workflow_dispatch
jobs:
  gate-evidence-walk:
    runs-on: ubuntu-latest
YML
    cat > "$fx/.github/workflows/design-pack-publish.yml" <<'YML'
name: design-pack-publish
on: workflow_dispatch
jobs:
  design-pack-publish:
    runs-on: ubuntu-latest
YML
    cat > "$fx/.github/workflows/publish-record.yml" <<'YML'
name: publish-record
on: workflow_dispatch
jobs:
  publish-record:
    runs-on: ubuntu-latest
YML
    cat > "$fx/.github/workflows/release.yml" <<'YML'
name: release
on: workflow_dispatch
jobs:
  release-publish:
    name: release-publish
    runs-on: ubuntu-latest
YML
    cat > "$fx/scripts/ci/stale.sh" <<'SH'
wf=.github/workflows/release.yml
publish="$(sed -n '/^  publish:$/,$p' "$wf")"
SH
    cat > "$fx/docs/stale.md" <<'MD'
The `.github/workflows/gate-evidence.yml` `walk-gate` job was renamed.
MD
    rc2=0
    out2="$(python3 -I "$CHECK" --root "$fx" 2>&1)" || rc2=$?
    case "$rc2:$out2" in
      "0:"*) why="stale-reference fixture was not refused" ;;
      *stale.sh*release.yml*) ;;
      *) why="stale script reference not named: $(printf '%s' "$out2" | head -n 3 | tr '\n' ' ')" ;;
    esac
    if [ -z "$why" ]; then
      case "$out2" in
        *stale.md*gate-evidence.yml*) ;;
        *) why="stale doc reference not named: $(printf '%s' "$out2" | head -n 5 | tr '\n' ' ')" ;;
      esac
    fi
    # Positive control: the same fixture without the stale files passes.
    if [ -z "$why" ]; then
      rm -rf "$fx/scripts" "$fx/docs"
      rc3=0
      out3="$(python3 -I "$CHECK" --root "$fx" 2>&1)" || rc3=$?
      [ "$rc3" -eq 0 ] || why="clean fixture exited $rc3: $(printf '%s' "$out3" | tail -n 2 | tr '\n' ' ')"
    fi
  fi
  if [ -z "$why" ]; then
    ok "JOBNAME.2 no stale reference to a renamed job remains in workflows, scripts or docs (scanner refuses a stale fixture)"
  else
    bad "JOBNAME.2 $why"
  fi
fi

# ── JOBNAME.3: a duplicate job name across workflows fails the check ─────────────────────────
if want JOBNAME.3; then
  fx="$tmp/duplicate"
  mkdir -p "$fx/.github/workflows"
  cat > "$fx/.github/workflows/alpha.yml" <<'YML'
name: alpha
on: workflow_dispatch
jobs:
  shared-gate:
    runs-on: ubuntu-latest
YML
  cat > "$fx/.github/workflows/beta.yml" <<'YML'
name: beta
on: workflow_dispatch
jobs:
  shared-gate:
    runs-on: ubuntu-latest
YML
  rc=0
  out="$(python3 -I "$CHECK" --root "$fx" --no-stale 2>&1)" || rc=$?
  why=""
  if [ "$rc" -eq 0 ]; then
    why="duplicate fixture exited 0"
  else
    case "$out" in
      *shared-gate*) ;;
      *) why="duplicate job name 'shared-gate' not named: $(printf '%s' "$out" | tr '\n' ' ')" ;;
    esac
    if [ -z "$why" ]; then
      case "$out" in
        *alpha.yml*) ;;
        *) why="first workflow file alpha.yml not named" ;;
      esac
    fi
    if [ -z "$why" ]; then
      case "$out" in
        *beta.yml*) ;;
        *) why="second workflow file beta.yml not named" ;;
      esac
    fi
  fi
  # Display-name collision: two different job ids with the same static `name:` must also fail.
  if [ -z "$why" ]; then
    fx2="$tmp/display"
    mkdir -p "$fx2/.github/workflows"
    cat > "$fx2/.github/workflows/one.yml" <<'YML'
name: one
on: workflow_dispatch
jobs:
  build-one:
    name: shared-display
    runs-on: ubuntu-latest
YML
    cat > "$fx2/.github/workflows/two.yml" <<'YML'
name: two
on: workflow_dispatch
jobs:
  build-two:
    name: shared-display
    runs-on: ubuntu-latest
YML
    rc4=0
    out4="$(python3 -I "$CHECK" --root "$fx2" --no-stale 2>&1)" || rc4=$?
    if [ "$rc4" -eq 0 ]; then
      why="display-name collision fixture exited 0"
    else
      case "$out4" in
        *shared-display*) ;;
        *) why="display-name collision not named: $(printf '%s' "$out4" | tr '\n' ' ')" ;;
      esac
    fi
  fi
  # Positive control: distinct names pass.
  if [ -z "$why" ]; then
    sed -i.bak 's/  shared-gate:/  beta-gate:/' "$fx/.github/workflows/beta.yml"
    rc5=0
    out5="$(python3 -I "$CHECK" --root "$fx" --no-stale 2>&1)" || rc5=$?
    [ "$rc5" -eq 0 ] || why="distinct-name fixture exited $rc5: $(printf '%s' "$out5" | tail -n 2 | tr '\n' ' ')"
  fi
  if [ -z "$why" ]; then
    ok "JOBNAME.3 a duplicate job name across two workflow files exits non-zero naming both files and the duplicated name"
  else
    bad "JOBNAME.3 $why"
  fi
fi

exit "$fail"
