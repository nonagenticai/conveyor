#!/usr/bin/env bash
# @verify=ADR.1 — the three accepted ADRs and the two design reviews they cite are on main,
# byte-identical to the pinned bytes. The pins were the authored #2113/#2124 copies; ADR 0030
# was amended by the owner decision of 2026-12-15 (#2293) to record the measured V1 external
# set, so its pin names the amended bytes. Decision 5 must name that measured set.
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
docs/decisions/0029-package-a-truth-surfaces.md eabdbbf89c3c2b5ad966e66c75c7081d96169bc2dd70c6764ce481fe1358f3a0
docs/decisions/0030-package-b-governance-contracts.md 56edd4de73b0b0c88a74e80e84445e3ba6333a819422736ca7186dde57a61627
docs/decisions/0031-package-a-bcm-and-homepage-gate.md 7e0a3326228fc9860c395c4897967b5236e05df9e6bd164e9178e167e7188989
docs/decisions/0032-budget-binding.md 702ab33e37a0d3f096ab7b6c5239b26cf1b2c895dcd92ac40f99edeebb1fdc60
docs/decisions/0033-seed-catalogue-decisions.md 1359a8d587d3ad0cfb7a1a40a402c0bda22a73b7d8c5537159296d97c3a546d2
docs/reviews/2026-12-10-package-a-design-review.md 429827a70a6334dd0f30ae29c06226cdbeb69523751f3ed38290abd4dd3093a2
docs/reviews/2026-12-10-package-b-design-review.md be436d8338d4fed5c5a886bdf5e59338c2d56f79f0f2c39622b2dec661863165
EOF
}

# ADR 0030 decision 5 names the measured V1 external set (#2293): eight product actions and four
# test doubles, with the internal, retired, External and fixture members named. The text wraps,
# so compare against its whitespace-flattened form.
check_measured_set() {
  local tree="$1" adr flat failures=0
  adr="$tree/docs/decisions/0030-package-b-governance-contracts.md"
  [ -f "$adr" ] || { echo "FAIL: missing docs/decisions/0030-package-b-governance-contracts.md" >&2; return 1; }
  flat="$(tr '\n' ' ' < "$adr" | tr -s ' ')"
  if printf '%s' "$flat" | grep -q 'the twelve V1 external actions'; then
    echo "FAIL: ADR 0030 decision 5 still claims the twelve V1 external actions" >&2
    failures=1
  fi
  local needle
  while IFS= read -r needle; do
    if ! printf '%s' "$flat" | grep -Fq "$needle"; then
      echo "FAIL: ADR 0030 decision 5 does not name: $needle" >&2
      failures=1
    fi
  done <<'EOF'
eight product actions and four test doubles
`workers.list`, `providers.list`, `artifacts.list` and `billing.summary` are internal since #450
`graphs.list` is retired
`coding_jobs.create|get` and `retrieval.query` are the External destinations
`fixtures.echo|slow|fail|timeout` are test doubles
EOF
  return "$failures"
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
  if ! check_measured_set "$tmp"; then
    echo "self-test: the measured V1 external set is not named" >&2
    exit 1
  fi
  printf 'tampered\n' >> "$tmp/docs/decisions/0029-package-a-truth-surfaces.md"
  if check_tree "$tmp"; then
    echo "self-test: a tampered file was accepted" >&2
    exit 1
  fi
  echo "adr_landing: self-test ok (pinned shas and the measured set pass; a tampered file is refused)"
  exit 0
fi

if ! check_tree "$root"; then
  exit 1
fi
if ! check_measured_set "$root"; then
  exit 1
fi
echo "ok: ADR.1 ADR 0030 decision 5 names the measured V1 external set; the five ADRs and their two reviews match the pinned copies"
echo "adr_landing: the five ADRs and their two reviews are on main, byte-identical to the pinned copies (ADR 0030 as amended 2026-12-15)"
