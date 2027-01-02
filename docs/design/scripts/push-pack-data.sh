#!/usr/bin/env bash
# push-pack-data.sh — check a public data bundle and push exactly what was checked (#4737).
#
# refs/heads/design-pack-data is public, so a pushed bundle is a published bundle. This is the one
# step that pushes it. It
#   1. writes into the bundle's manifest which list of names and which search patterns are used;
#   2. runs scripts/ci/check-pack-publication.py against the last published pack and the accepted
#      reference, and stops when it stops;
#   3. reads the same content back with check-public-cards.py, check-public-approval-meta.py and
#      check-public-replaced.py (#4720), and stops when one of them fails;
#   4. stops until somebody has read how many rows are newly replaced, per kind: a row that was set
#      to replaced by mistake loses its text, and only these numbers show it. That person gives the
#      printed line back as the second argument. The line names the bundle, so it is good for this
#      bundle only;
#   5. pushes that content as one commit on top of the branch, never with force, with the result of
#      the check and that line in the commit message (numbers only);
#   6. prints the snapshot-refresh pin and the dispatch of the publisher.
#
# The private names are in PUBLIC_PACK_NAMES_FILE, default
# ~/.config/nonagentic/public-pack-private-names.txt. Row ids, pages and exact matches go to a
# private report in a temporary directory, never to the output.
#
# After a stop: a loss is corrected or accepted by a verdict in
# docs/evidence/pack-publication-verdicts.json; a hit is corrected at its source or, when somebody
# read it and it is no private data, listed in scripts/ci/pack-publication-harmless.txt. Both go
# through a pull request.
#
# Usage: docs/design/scripts/push-pack-data.sh <bundle commit> ['Newly-Replaced: ...']
set -euo pipefail

[ "$#" -eq 1 ] || [ "$#" -eq 2 ] || {
  echo "usage: push-pack-data.sh <bundle commit> ['Newly-Replaced: ...']" >&2
  exit 2
}
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
cd "$root"
check="$root/scripts/ci/check-pack-publication.py"
names="${PUBLIC_PACK_NAMES_FILE:-$HOME/.config/nonagentic/public-pack-private-names.txt}"
branch=refs/heads/design-pack-data
manifest=docs/design/data/manifest.json

bundle="$(git rev-parse --verify --quiet "$1^{commit}")" || {
  echo "push-pack-data: $1 is no commit of this clone" >&2
  exit 1
}
if [ -n "$(git ls-tree -r --name-only "$bundle" | grep -vE '^docs/design/(data|docs)/' || true)" ]; then
  echo "push-pack-data: the bundle has files outside docs/design/data and docs/design/docs" >&2
  exit 1
fi

tmp="$(mktemp -d "${TMPDIR:-/tmp}/push-pack-data.XXXXXX")"
report="$tmp/private-report.txt"
trap 'rm -rf "$tmp/work"' EXIT
mkdir "$tmp/work"

git show "$bundle:$manifest" >"$tmp/work/manifest.json"
python3 -I "$check" --stamp "$tmp/work/manifest.json" --names "$names" || {
  echo "push-pack-data: nothing was pushed; the names cannot be checked without the list" >&2
  exit 1
}
export GIT_AUTHOR_NAME="design pack data producer" GIT_AUTHOR_EMAIL="record-publisher@nonagentic.ai"
export GIT_COMMITTER_NAME="$GIT_AUTHOR_NAME" GIT_COMMITTER_EMAIL="$GIT_AUTHOR_EMAIL"
blob="$(git hash-object -w -- "$tmp/work/manifest.json")"
GIT_INDEX_FILE="$tmp/work/index" git read-tree "$bundle"
GIT_INDEX_FILE="$tmp/work/index" git update-index --cacheinfo "100644,$blob,$manifest"
tree="$(GIT_INDEX_FILE="$tmp/work/index" git write-tree)"
checked="$(git commit-tree "$tree" -m "design-pack-data: not checked")"

if ! python3 -I "$check" --new "$checked" --names "$names" \
  --private-report "$report" --record "$tmp/work/record"; then
  echo "push-pack-data: nothing was pushed. Private report, not for sharing: $report" >&2
  exit 1
fi

mkdir "$tmp/work/pack"
git archive -o "$tmp/work/pack.tar" "$checked" docs/design/data docs/design/docs
tar -xf "$tmp/work/pack.tar" -C "$tmp/work/pack"
for part in cards approval-meta replaced; do
  python3 -I "$root/scripts/ci/check-public-$part.py" --pack "$tmp/work/pack/docs/design/data" || {
    echo "push-pack-data: nothing was pushed; the bundle does not follow the rule ($part)" >&2
    exit 1
  }
done

newly="$(grep '^Newly-Replaced: ' "$tmp/work/record")"
if [ "${2:-}" != "$newly" ]; then
  cat >&2 <<EOF
push-pack-data: nothing was pushed. Read how many rows are newly replaced, per kind:
  $newly
Each of them loses its text in public. When the numbers are right, the person who read them runs:
  docs/design/scripts/push-pack-data.sh $1 '$newly'
EOF
  exit 1
fi

{
  echo "design-pack-data: checked bundle ${STAMP:-$(date -u +%Y%m%dT%H%M%SZ)}"
  echo
  cat "$tmp/work/record"
} >"$tmp/work/message"
parent=()
if [ -n "$(git ls-remote origin "$branch")" ]; then
  git fetch -q --no-tags origin "$branch"
  parent=(-p FETCH_HEAD)
fi
commit="$(git commit-tree "$tree" ${parent[@]+"${parent[@]}"} -F "$tmp/work/message")"
git push origin "$commit:$branch"

echo "push-pack-data: pushed $commit. Private report, not for sharing: $report"
echo "push-pack-data: dispatch the one leased writer with the bundle:"
echo "  gh workflow run publish-pack.yml -R nonagenticai/conveyor --ref main -f data_ref=$branch"
echo "push-pack-data: commit this snapshot-refresh pin at docs/evidence/design-pack-snapshot-pin.json in the refresh PR (set CONVEYOR_PIN_ISSUE=#<n> to record the issue):"
python3 -I - "$tmp/work/manifest.json" "$commit" "$branch" \
  "$(git ls-tree --name-only "$tree" docs/design/docs/ | grep -cE '/output-[^/]*\.html$' || true)" <<'PY'
import hashlib
import json
import os
import sys

raw = open(sys.argv[1], "rb").read()
pin = {
    "schema": "design-pack-snapshot-pin/v1",
    "bundle_commit": sys.argv[2],
    "bundle_manifest_sha256": hashlib.sha256(raw).hexdigest(),
    "bundle_ref": sys.argv[3],
    "generated_at": json.loads(raw).get("generated_at", ""),
    "outputs": int(sys.argv[4]),
}
issue = os.environ.get("CONVEYOR_PIN_ISSUE", "").strip()
if issue:
    pin["issue"] = issue
print(json.dumps(pin, indent=2, ensure_ascii=False))
PY
