#!/usr/bin/env bash
# check-record-freshness.sh — the served standards record's age and provenance (#1022 P3).
#
# The record is fresh when it was generated within the declared interval and its `git_sha` is an
# ancestor-or-self of the base it claims. Anything else is named and exits 1 — a stale record is
# never silently current.
#
# Usage:
#   scripts/ci/check-record-freshness.sh --url https://conveyor.nonagentic.ai/design/data/standards.json --base origin/main
#   scripts/ci/check-record-freshness.sh --file docs/design/data/standards.json
#   scripts/ci/check-record-freshness.sh --self-test
set -euo pipefail

max_age=30
url=""
file=""
base=""
self_test=0
while [ $# -gt 0 ]; do
  case "$1" in
    --url) url="$2"; shift 2 ;;
    --file) file="$2"; shift 2 ;;
    --base) base="$2"; shift 2 ;;
    --max-age-minutes) max_age="$2"; shift 2 ;;
    --self-test) self_test=1; shift ;;
    -h|--help) sed -n '2,12p' "$0"; exit 0 ;;
    *) echo "check-record-freshness: unknown argument $1" >&2; exit 2 ;;
  esac
done

inspect() {
  # $1 = the record file. The record's own timestamp and sha are the evidence; nothing is assumed.
  python3 -I - "$1" "$max_age" "$base" <<'PY'
import json
import subprocess
import sys
from datetime import datetime, timezone

path, max_age, base = sys.argv[1], int(sys.argv[2]), sys.argv[3]
try:
    document = json.load(open(path, encoding="utf-8"))
except (OSError, ValueError) as error:
    print(f"check-record-freshness: unreadable record: {error}", file=sys.stderr)
    sys.exit(2)
raw = document.get("generated_at")
try:
    at = datetime.fromisoformat(str(raw).replace("Z", "+00:00"))
except ValueError:
    print(f"check-record-freshness: no parseable generated_at ({raw!r})", file=sys.stderr)
    sys.exit(2)
if at.tzinfo is None:
    at = at.replace(tzinfo=timezone.utc)
age = max(0, int((datetime.now(timezone.utc) - at).total_seconds()))
sha = str(document.get("git_sha") or "")
print(
    f"check-record-freshness: generated_at {at.isoformat()} age {age // 60}m{age % 60}s "
    f"git_sha {sha[:12] or 'absent'}"
)
if base and sha:
    ancestor = (
        subprocess.run(
            ["git", "merge-base", "--is-ancestor", sha, base],
            capture_output=True,
        ).returncode
        == 0
    )
    if not ancestor:
        print(
            f"check-record-freshness: git_sha {sha[:12]} is not an ancestor-or-self of {base}",
            file=sys.stderr,
        )
        sys.exit(1)
if age > max_age * 60:
    print(
        f"check-record-freshness: the record is {age // 60} minutes old; "
        f"the published interval is {max_age} minutes",
        file=sys.stderr,
    )
    sys.exit(1)
sys.exit(0)
PY
}

if [ "$self_test" = 1 ]; then
  tmp="$(mktemp -d)"
  trap 'rm -rf "$tmp"' EXIT
  now="$(python3 -c 'from datetime import datetime,timezone; print(datetime.now(timezone.utc).isoformat())')"
  old="$(python3 -c 'from datetime import datetime,timezone,timedelta; print((datetime.now(timezone.utc)-timedelta(hours=2)).isoformat())')"
  printf '{"generated_at": "%s", "git_sha": ""}\n' "$now" > "$tmp/fresh.json"
  printf '{"generated_at": "%s", "git_sha": ""}\n' "$old" > "$tmp/stale.json"
  printf '{"artefacts": []}\n' > "$tmp/unstamped.json"
  "$0" --file "$tmp/fresh.json" > /dev/null || { echo "self-test: a fresh record failed" >&2; exit 1; }
  if "$0" --file "$tmp/stale.json" > /dev/null 2> "$tmp/stale.log"; then
    echo "self-test: a two-hour-old record passed" >&2
    exit 1
  fi
  grep -q 'minutes old' "$tmp/stale.log" || { echo "self-test: the stale refusal named no age" >&2; cat "$tmp/stale.log" >&2; exit 1; }
  if "$0" --file "$tmp/unstamped.json" > /dev/null 2>&1; then
    echo "self-test: an unstamped record passed" >&2
    exit 1
  fi
  # The ancestry rule is the one that catches a squash-orphaned stamp. Prove both directions:
  # the checked-out commit passes, an unrelated commit fails and names the rule.
  head="$(git rev-parse HEAD 2>/dev/null || true)"
  if [ -n "$head" ]; then
    empty_tree="$(printf '' | git mktree)"
    orphan="$(
      GIT_AUTHOR_NAME="freshness self-test" GIT_AUTHOR_EMAIL="freshness@example.invalid" \
      GIT_COMMITTER_NAME="freshness self-test" GIT_COMMITTER_EMAIL="freshness@example.invalid" \
      git commit-tree "$empty_tree" -m "freshness self-test orphan"
    )"
    printf '{"generated_at": "%s", "git_sha": "%s"}\n' "$now" "$head" > "$tmp/ancestor.json"
    printf '{"generated_at": "%s", "git_sha": "%s"}\n' "$now" "$orphan" > "$tmp/orphan.json"
    "$0" --file "$tmp/ancestor.json" --base "$head" > /dev/null || {
      echo "self-test: the checked-out commit failed the ancestry rule" >&2
      exit 1
    }
    if "$0" --file "$tmp/orphan.json" --base "$head" > /dev/null 2> "$tmp/orphan.log"; then
      echo "self-test: an unrelated git_sha passed the ancestry rule" >&2
      exit 1
    fi
    grep -q 'not an ancestor-or-self' "$tmp/orphan.log" || {
      echo "self-test: the ancestry refusal did not name the rule" >&2
      cat "$tmp/orphan.log" >&2
      exit 1
    }
  fi
  echo "check-record-freshness: self-test ok"
  exit 0
fi

if [ -n "$url" ]; then
  tmp="$(mktemp)"
  trap 'rm -f "$tmp"' EXIT
  curl -fsS --max-time 15 "$url" -o "$tmp" || {
    echo "check-record-freshness: $url did not answer" >&2
    exit 2
  }
  inspect "$tmp"
  exit $?
fi

if [ -n "$file" ]; then
  inspect "$file"
  exit $?
fi

echo "check-record-freshness: name --url, --file or --self-test" >&2
exit 2
