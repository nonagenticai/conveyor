#!/usr/bin/env bash
# studio_verification.sh — the scenario-attest harness route for unit #2557's design-pack checks.
#
# The design-pack scenario checks run in the required `design-pack` CI job, which installs
# playwright and builds the pack; the `scenario-attest` job is a stripped 15-minute runner with
# neither, so the check scripts cannot execute there. This harness is the route that job can
# execute: for one scenario id at the checked-out head it proves the scenario is bound to a
# checker the required design-pack job executes — exactly one surface checker (or the data-list
# claims test) carries the comment-line `@verify=<id>` tag at this head, that checker is
# registered in `scripts/ci/design-pack.sh`, and it parses. The executed result is the
# `design-pack` required context of the same CI run.
#
# Usage: bash scripts/ci/tests/studio_verification.sh <ID>
set -euo pipefail

id="${1:-}"
if [ -z "$id" ]; then
  echo "usage: studio_verification.sh <ID>" >&2
  exit 2
fi

root="$(cd "$(dirname "$0")/../../.." && pwd)"
cd "$root"

# A tag binds on a comment line only, and the id is matched as a whole token so STUDIOF.1 never
# matches STUDIOF.10.
matches=()
while IFS= read -r f; do
  [ -n "$f" ] && matches+=("$f")
done < <(
  grep -lE "^[[:space:]]*(//|/\*|\*).*@verify=${id}([^A-Za-z0-9._:/-]|\$)" docs/design/scripts/check-*.cjs 2>/dev/null || true
  grep -lE "^[[:space:]]*#.*@verify=${id}([^A-Za-z0-9._:/-]|\$)" scripts/ci/tests/test_verify_claims.py 2>/dev/null || true
)

if [ "${#matches[@]}" -eq 0 ]; then
  echo "FAIL: $id no design-pack checker carries the @verify=$id comment tag at this head"
  exit 1
fi
if [ "${#matches[@]}" -gt 1 ]; then
  echo "FAIL: $id the tag @verify=$id appears in more than one checker: ${matches[*]}"
  exit 1
fi

file="${matches[0]}"
case "$file" in
  docs/design/scripts/check-*.cjs)
    base="$(basename "$file")"
    if ! grep -qF "\"node docs/design/scripts/${base}\"" scripts/ci/design-pack.sh; then
      echo "FAIL: $id $file is not registered in scripts/ci/design-pack.sh SURFACES"
      exit 1
    fi
    if ! node --check "$file"; then
      echo "FAIL: $id $file does not parse at this head"
      exit 1
    fi
    echo "ok: $id $file is a registered design-pack surface checker and parses at this head"
    ;;
  scripts/ci/tests/test_verify_claims.py)
    if ! grep -qF '"python3 -I scripts/ci/tests/test_verify_claims.py"' scripts/ci/design-pack.sh; then
      echo "FAIL: $id $file is not registered in scripts/ci/design-pack.sh DATA"
      exit 1
    fi
    if ! python3 -I -c 'import ast,sys; ast.parse(open(sys.argv[1], encoding="utf-8").read())' "$file"; then
      echo "FAIL: $id $file does not parse at this head"
      exit 1
    fi
    echo "ok: $id $file is a registered design-pack data-list test and parses at this head"
    ;;
  *)
    echo "FAIL: $id $file is neither a design-pack surface checker nor the data-list claims test"
    exit 1
    ;;
esac
