#!/usr/bin/env bash
# web_no_fixture.sh — no destination screen renders a static fixture. @verify=UI.6
#
# The rule is a rendered static body, not a comment about one:
#   * a `const`/`static` binding whose name ends in FIXTURE (a hard-coded row set);
#   * a `data-fixture=` attribute (a marker the DOM would carry);
#   * an `include_str!`/`include_bytes!` of a `fixtures/` file (a checked-in payload).
# Every screen under apps/web/src/screens is a destination route in app.rs. A hit is refused by
# file and line, naming the route screen.
#
# Run: bash scripts/ci/tests/web_no_fixture.sh                # every destination screen
#      bash scripts/ci/tests/web_no_fixture.sh <file> [...]   # named screens (the refusal proof)
set -euo pipefail
cd "$(git rev-parse --show-toplevel 2>/dev/null || echo .)"

if [ "$#" -gt 0 ]; then
  FILES=("$@")
else
  mapfile -t FILES < <(find apps/web/src/screens -type f -name '*.rs' | sort)
fi

problems=0
for file in "${FILES[@]}"; do
  if [ ! -f "$file" ]; then
    printf 'web_no_fixture: REFUSED — no such route screen: %s\n' "$file" >&2
    problems=$((problems + 1))
    continue
  fi
  hit="$(grep -nE '^[[:space:]]*(pub[[:space:]]+)?(const|static)[[:space:]]+[A-Z0-9_]*FIXTURE|data-fixture=|include_(str|bytes)![[:space:]]*\([[:space:]]*"[^"]*fixtures?/' "$file" || true)"
  if [ -n "$hit" ]; then
    printf 'web_no_fixture: REFUSED — %s renders a static fixture:\n%s\n' "$file" "$hit" >&2
    problems=$((problems + 1))
  fi
done

if [ "$problems" -ne 0 ]; then
  printf 'web_no_fixture: %d route screen(s) render a static fixture; a destination must read its live row.\n' \
    "$problems" >&2
  exit 1
fi
printf 'web_no_fixture: OK — %s destination screen(s) render no static fixture.\n' "${#FILES[@]}"
