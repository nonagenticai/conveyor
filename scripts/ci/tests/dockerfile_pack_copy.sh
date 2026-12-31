#!/usr/bin/env bash
# The Dockerfile's design-pack copy loops, run against a temporary tree (conveyor#4600).
#
#   @verify=DVIEW.13 — the image carries control.json and every output page the pack holds
#
# The loops once tested and copied "$$f". `$$` is the shell's process id, so nothing matched, the
# build stayed green, and the record worker, which reads the pages from the image, cited none.
# The mutation control puts that spelling back and must fail.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

# copied <dockerfile> <case>: run the file's pack-copy lines on a fixture; print what they copied.
copied() {
  local tree="$tmp/$2" script
  mkdir -p "$tree/docs/design/docs/standards" "$tree/out/site/design/docs"
  touch "$tree/docs/design/docs/"{control.json,outputs.js,output-a.html,output-b.html} \
    "$tree/docs/design/docs/standards/std.html"
  # The comment lines go first: only then is the last line the one whose backslash must go.
  script="$(sed -n '/if \[ -d docs\/design\/docs\/standards \]/,/# The Gemba Walk/p' "$1" |
    sed -e '/^ *#/d' -e "s#/out/site#$tree/out/site#g" |
    sed -e '1s/^ *&& //' -e '$s/ *\\$//')"
  [ -n "$script" ] || { echo "the pack-copy lines were not found in $1" >&2; return 1; }
  (cd "$tree" && "$shell" -ec "$script") || return 1
  (cd "$tree/out/site/design/docs" && find . -type f | LC_ALL=C sort | tr '\n' ' ')
}

# The image builds with dash; `sh` is another shell on some hosts.
shell="$(command -v dash || command -v sh)"
want="./control.json ./output-a.html ./output-b.html ./standards/std.html "
got="$(copied Dockerfile fixed)"
if [ "$got" != "$want" ]; then
  echo "FAIL: DVIEW.13 the image would carry: ${got:-nothing}; expected: $want"
  exit 1
fi

sed 's/"\$f"/"$$f"/g' Dockerfile >"$tmp/Dockerfile.broken"
if cmp -s Dockerfile "$tmp/Dockerfile.broken" ||
  [ "$(copied "$tmp/Dockerfile.broken" broken)" = "$want" ]; then
  echo "FAIL: DVIEW.13 the mutation control accepted a loop that copies nothing"
  exit 1
fi
echo "ok: DVIEW.13 the image carries control.json, the output pages and the standards pages"
