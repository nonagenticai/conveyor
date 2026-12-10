#!/usr/bin/env bash
# @verify=ADR.1 — the three accepted ADRs and the two design reviews they cite are on main,
# byte-identical to the copies authored in #2113 and #2124. The pinned shas are the authored
# bytes; a change here means the source file changed after the ADR was accepted.
set -euo pipefail

root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"

digest() {
  if command -v sha256sum >/dev/null 2>&1; then
    sha256sum "$1" | cut -d' ' -f1
  else
    shasum -a 256 "$1" | cut -d' ' -f1
  fi
}

expected() {
  cat <<'EOF'
docs/decisions/0029-package-a-truth-surfaces.md 77f2e82291e105c02e405133711ee606f11ca01416994cc0eeeff2fcb9335993
docs/decisions/0030-package-b-governance-contracts.md 413a3ab61d5787aef736dcd73f0fc133c8a205a18fa80e879f794bcbd4a7a638
docs/decisions/0031-package-a-bcm-and-homepage-gate.md 7e0a3326228fc9860c395c4897967b5236e05df9e6bd164e9178e167e7188989
docs/reviews/2026-12-10-package-a-design-review.md 429827a70a6334dd0f30ae29c06226cdbeb69523751f3ed38290abd4dd3093a2
docs/reviews/2026-12-10-package-b-design-review.md be436d8338d4fed5c5a886bdf5e59338c2d56f79f0f2c39622b2dec661863165
EOF
}

check_tree() {
  local tree="$1" failures=0 path want got
  while read -r path want; do
    [ -n "$path" ] || continue
    if [ ! -f "$tree/$path" ]; then
      echo "FAIL: missing $path" >&2
      failures=1
      continue
    fi
    got="$(digest "$tree/$path")"
    if [ "$got" != "$want" ]; then
      echo "FAIL: $path sha $got != $want" >&2
      failures=1
    fi
  done < <(expected)
  return "$failures"
}

if [ "${1:-}" = "--self-test" ]; then
  tmp="$(mktemp -d "${TMPDIR:-/tmp}/adr-landing.XXXXXX")"
  trap 'rm -rf "$tmp"' EXIT
  mkdir -p "$tmp/docs/decisions" "$tmp/docs/reviews"
  expected | while read -r path _; do
    [ -n "$path" ] || continue
    mkdir -p "$tmp/$(dirname "$path")"
    cp "$root/$path" "$tmp/$path"
  done
  if ! check_tree "$tmp"; then
    echo "self-test: the pinned tree did not pass" >&2
    exit 1
  fi
  printf 'tampered\n' >> "$tmp/docs/decisions/0029-package-a-truth-surfaces.md"
  if check_tree "$tmp"; then
    echo "self-test: a tampered file was accepted" >&2
    exit 1
  fi
  echo "adr_landing: self-test ok (pinned shas pass; a tampered file is refused)"
  exit 0
fi

if ! check_tree "$root"; then
  exit 1
fi
echo "adr_landing: the three ADRs and their two reviews are on main, byte-identical to the authored copies"
