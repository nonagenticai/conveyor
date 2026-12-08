#!/usr/bin/env bash
# ci_timing.sh — the acceptance fixture for #1754 (the #17 P4 queue instrument).
#
#   bash scripts/ci/tests/ci_timing.sh
#
# The step `record the run's time and queue wait` used to parse the first job start with
# `jq -s` (no `-r`): the timestamp kept its JSON quotes, `date -d` failed and every run wrote
# "unreadable". The parse now lives in scripts/ci/ci_timing.py — the same code CI runs — and
# this fixture executes it against the shapes the Actions API really returns.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

tmp=$(mktemp -d "${TMPDIR:-/tmp}/ci-timing.XXXXXX")
trap 'rm -rf "$tmp"' EXIT

helper="scripts/ci/ci_timing.py"
created="2026-12-06T15:16:40Z"

ok() { echo "ok: $1"; }
die() { echo "FAIL: $1" >&2; exit 1; }

# ── ci-timing-raw ─────────────────────────────────────────────────────────────────────────────
# @verify=ci-timing-raw
# Two pages, exactly as `gh api --paginate` concatenates them; the earliest non-null start is
# on the first page. Created 15:16:40Z, first job 15:16:41Z → 1 s.
cat >"$tmp/pages.json" <<'EOF'
{"jobs": [{"started_at": "2026-12-06T15:16:41Z"}, {"started_at": null}]}
{"jobs": [{"started_at": "2026-12-06T15:16:45Z"}]}
EOF
raw_out=$(python3 -I "$helper" --created-at "$created" --jobs-json "$tmp/pages.json")
[ "$raw_out" = "queue_wait_s=1" ] || die "raw: expected queue_wait_s=1, got '$raw_out'"
python3 -I "$helper" --created-at "$created" --jobs-json "$tmp/pages.json" \
  --event pull_request --run-url https://example.invalid/run --summary "$tmp/summary.md" \
  --now "2026-12-06T15:18:00Z" >/dev/null
grep -q '| 1 s |' "$tmp/summary.md" || die "raw: the summary does not carry '| 1 s |'"
grep -q '| 80 s (at 2026-12-06T15:18:00Z) |' "$tmp/summary.md" \
  || die "raw: the wall time is not 80 s at --now"
ok "ci-timing-raw: a two-page jobs answer gives the true wait and the summary carries it"

# ── ci-timing-quoted ─────────────────────────────────────────────────────────────────────────
# @verify=ci-timing-quoted
# The old step handed the shell a quote-wrapped value; its faithful JSON form is a
# double-encoded string. Null, absent and empty values are the same class: unmeasured, never
# a number.
cat >"$tmp/quoted.json" <<'EOF'
{"jobs": [{"started_at": "\"2026-12-06T15:16:41Z\""}]}
EOF
quoted_out=$(python3 -I "$helper" --created-at "$created" --jobs-json "$tmp/quoted.json")
[ "$quoted_out" = "queue_wait_s=unmeasured" ] || die "quoted: expected unmeasured, got '$quoted_out'"
python3 -I "$helper" --created-at "$created" --jobs-json "$tmp/quoted.json" \
  --summary "$tmp/quoted.md" >/dev/null
if grep -qE 'queue_wait_s=[0-9]' <<<"$quoted_out"; then die "quoted: a number was written"; fi
grep -q 'unmeasured' "$tmp/quoted.md" || die "quoted: the summary does not say unmeasured"

for body in '{"jobs": [{"started_at": null}]}' '{"jobs": [{}]}' '{"jobs": []}'; do
  printf '%s\n' "$body" >"$tmp/absent.json"
  out=$(python3 -I "$helper" --created-at "$created" --jobs-json "$tmp/absent.json")
  [ "$out" = "queue_wait_s=unmeasured" ] || die "absent: expected unmeasured for $body, got '$out'"
done

out=$(python3 -I "$helper" --created-at "" --jobs-json "$tmp/pages.json")
[ "$out" = "queue_wait_s=unmeasured" ] || die "empty created_at: expected unmeasured, got '$out'"
out=$(python3 -I "$helper" --created-at "not-a-date" --jobs-json "$tmp/pages.json")
[ "$out" = "queue_wait_s=unmeasured" ] || die "bad created_at: expected unmeasured, got '$out'"
ok "ci-timing-quoted: a quoted, null, absent or unreadable timestamp writes no number"

# A fractional start is still the same second.
cat >"$tmp/fractional.json" <<'EOF'
{"jobs": [{"started_at": "2026-12-06T15:16:41.500Z"}]}
EOF
out=$(python3 -I "$helper" --created-at "$created" --jobs-json "$tmp/fractional.json")
[ "$out" = "queue_wait_s=1" ] || die "fractional: expected queue_wait_s=1, got '$out'"
ok "fractional seconds parse"

# ── ci-timing-wired ──────────────────────────────────────────────────────────────────────────
# @verify=ci-timing-wired
# The fixture is in the one design-pack list, and the workflow step runs the helper with
# `always()` and no GNU-only `date -d`.
grep -q 'ci_timing.sh' scripts/ci/design-pack.sh || die "design-pack.sh does not list this fixture"
python3 -I - <<'PY'
import re
from pathlib import Path

lines = Path(".github/workflows/ci-public.yml").read_text(encoding="utf-8").splitlines()
start = next((i for i, line in enumerate(lines)
              if "- name: record the run's time and queue wait" in line), -1)
if start < 0:
    raise SystemExit("FAIL: the timing step is missing")
block = []
for line in lines[start + 1:]:
    # The step ends at the next step (`- name:`) or the next job (`  job-name:`).
    if line.lstrip().startswith("- name:") or re.match(r"^  [A-Za-z0-9_-]+:\s*$", line):
        break
    block.append(line)
step = "\n".join(block)
if "ci_timing.py" not in step:
    raise SystemExit("FAIL: the timing step does not invoke scripts/ci/ci_timing.py")
if "always()" not in step:
    raise SystemExit("FAIL: the timing step is not gated on always()")
if "date -d" in step:
    raise SystemExit("FAIL: the timing step still uses GNU-only date -d")
PY
ok "ci-timing-wired: the fixture is in the design-pack list and the step runs the helper"
