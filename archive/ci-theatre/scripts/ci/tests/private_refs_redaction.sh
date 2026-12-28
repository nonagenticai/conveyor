#!/usr/bin/env bash
# conveyor#3778 — the public registry redaction rewrites every private host suffix (dot-internal)
# to `.example.com`, whatever its label shape (a concrete hostname or a `<placeholder>`), in the
# shared Python rule set and the Rust snapshot mirror; the registry transform publishes the
# rewrite; and the committed registry stays fresh and clean.
#
# One scenario per `@verify` id. Run from anywhere in the repository:
#   bash scripts/ci/tests/private_refs_redaction.sh regredact.1
#   bash scripts/ci/tests/private_refs_redaction.sh regredact.2
#   bash scripts/ci/tests/private_refs_redaction.sh regredact.3
#
# @verify=regredact.1 the shared redaction rule rewrites placeholder-labelled private hosts to
#                     .example.com (Python self-test over the shared Python/Rust fixture; the Rust
#                     mirror parity test runs in CI `checks`)
# @verify=regredact.2 scripts/fetch-issues.sh redacts a placeholder private host quoted in a unit
#                     body's readiness detail and emits no private host suffix
# @verify=regredact.3 docs/design/data/issues.json is fresh (within 24 h, REG.1b) and
#                     scripts/ci/no-private-refs.sh exits 0 on the tracked tree
set -uo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
cd "$root"

scenario="${1:-all}"
case "$scenario" in
  regredact.1 | regredact.2 | regredact.3 | all) ;;
  *)
    echo "usage: bash scripts/ci/tests/private_refs_redaction.sh regredact.1|regredact.2|regredact.3" >&2
    exit 2
    ;;
esac

fail=0
run() { if "$@"; then return 0; else fail=1; return 1; fi; }

check1() {
  echo "==> regredact.1 private_refs self-test over the shared Python/Rust fixture"
  if run python3 -I scripts/private_refs.py --self-test; then
    echo "ok: regredact.1 the shared fixture rewrites placeholder-labelled private hosts to .example.com"
  else
    echo "FAIL: regredact.1 private_refs.py --self-test failed"
  fi
}

check2() {
  echo "==> regredact.2 fetch-issues transform redacts a placeholder private host in readiness detail"
  if run bash scripts/ci/tests/fetch_issues_transform.sh; then
    echo "ok: regredact.2 the registry transform rewrites the placeholder host and emits no private suffix"
  else
    echo "FAIL: regredact.2 fetch_issues_transform.sh failed"
  fi
}

check3() {
  echo "==> regredact.3 committed registry freshness (REG.1b) and no-private-refs"
  local before="$fail"
  if run python3 -I - <<'PY'
import datetime
import json
import re
import sys

HOST_SUFFIX = re.compile(r"\.internal([^A-Za-z0-9_-]|$)")
doc = json.load(open("docs/design/data/issues.json", encoding="utf-8"))
raw = (doc.get("provenance") or {}).get("generated_at")
at = datetime.datetime.fromisoformat(str(raw).replace("Z", "+00:00"))
if at.tzinfo is None:
    at = at.replace(tzinfo=datetime.timezone.utc)
age = (datetime.datetime.now(datetime.timezone.utc) - at).total_seconds() / 3600
if age > 24:
    print(f"generated_at {at.isoformat()} is {age:.1f}h old (> 24h)", file=sys.stderr)
    sys.exit(1)
text = open("docs/design/data/issues.json", encoding="utf-8").read()
hits = HOST_SUFFIX.findall(text)
if hits:
    print(f"registry carries {len(hits)} private host suffix hit(s)", file=sys.stderr)
    sys.exit(1)
print(f"generated_at {at.isoformat()} is {age:.1f}h old (<= 24h); registry carries no private host suffix")
PY
  then :; else
    echo "FAIL: regredact.3 committed registry is stale or carries a private host suffix"
  fi
  if run bash scripts/ci/no-private-refs.sh; then :; else
    echo "FAIL: regredact.3 no-private-refs.sh refused the tracked tree"
  fi
  if [ "$fail" = "$before" ]; then
    echo "ok: regredact.3 the committed registry is fresh and no-private-refs exits 0"
  fi
}

case "$scenario" in
  regredact.1) check1 ;;
  regredact.2) check2 ;;
  regredact.3) check3 ;;
  all)
    check1
    check2
    check3
    ;;
esac
exit "$fail"
