#!/usr/bin/env bash
# #1451: the asset-authoring register is a build output, never a branch artefact.
#
# @verify=AUTHORING-P1.1 — a fresh generation from the tracked template and the record pack carries the
#   generated block, passes the coverage check, and the path is neither tracked nor un-ignored.
# @verify=AUTHORING-P1.2 — the untracked guard's self-test passes, a built copy that disagrees with a fresh
#   generation is refused, and a regeneration clears it.
#
# The full build (`scripts/ci/build-design-pack.sh`) is the gate's own proof; this test proves the
# seam it depends on without a 60 s rebuild, and it is listed in scripts/ci/design-pack.sh --data.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
pass=0; fail=0
chk() {
  if [ "$2" = "$3" ]; then pass=$((pass+1)); else fail=$((fail+1)); echo "FAIL [$1] want='$3' got='$2'"; fi
}

path=docs/plans/asset-authoring.md
template=scripts/templates/asset-authoring-register.md
guard=scripts/ci/check-record-asset-authoring-untracked.sh
tmp=$(mktemp -d "${TMPDIR:-/tmp}/asset-authoring-register.XXXXXX")
trap 'rm -rf "$tmp"' EXIT

# ── P1.1: a fresh generation is the register, and the path is a build output ───────────────────
cp "$template" "$tmp/register.md"
python3 -I scripts/model-artefacts.py --coverage --report --format md --out "$tmp/register.md" >/dev/null
chk "a fresh generation carries the generator marker" "$(grep -cF '<!-- register:generated -->' "$tmp/register.md")" "1"
chk "the generated table follows the marker" \
  "$(awk '/<!-- register:generated -->/{found=1; next} found && NF{print "yes"; exit}' "$tmp/register.md")" "yes"
if python3 -I scripts/model-artefacts.py --coverage --check --out "$tmp/register.md" >/dev/null 2>&1; then covered=0; else covered=$?; fi
chk "the coverage check passes on a fresh generation" "$covered" "0"
chk "the register path is not tracked" "$(git ls-files -- "$path")" ""
if git check-ignore -q -- "$path"; then ignored=0; else ignored=1; fi
chk "the register path is ignored" "$ignored" "0"

# ── P1.2: a tracked/stale copy is refused; a regeneration clears it ────────────────────────────
if bash "$guard" --self-test >/dev/null 2>&1; then self=0; else self=$?; fi
chk "the untracked guard self-test passes" "$self" "0"

cp "$template" "$path"
python3 -I scripts/model-artefacts.py --coverage --report --format md --out "$path" >/dev/null
printf '\nstale line\n' >> "$path"
if bash "$guard" >/dev/null 2>&1; then stale=0; else stale=1; fi
chk "a stale built copy is refused" "$stale" "1"

cp "$template" "$path"
python3 -I scripts/model-artefacts.py --coverage --report --format md --out "$path" >/dev/null
if bash "$guard" >/dev/null 2>&1; then restored=0; else restored=1; fi
chk "a regenerated copy passes" "$restored" "0"

# ── P1.3 / STD.3: the publish path re-checks depends_on ───────────────────────────────────────
# @verify=STD.3 — an asset whose `depends_on` names an asset that is not published is
#   refused at publish, not only at the draft attempt; the fixture proves the re-check and
#   the recorded order (draft check, then the publish re-check).
real=crates/store/src/authoring.rs
if python3 -I scripts/check-claims.py --publish-order "$real" >/dev/null 2>&1; then publish=0; else publish=1; fi
chk "the publish path re-checks an unpublished dependency" "$publish" "0"

bad="$tmp/publish_no_recheck.rs"
cat > "$bad" <<'RS'
fn ensure_dependencies_published() {}
pub async fn asset_publish_tx() { todo!() }
// DependencyUnpublished
RS
if python3 -I scripts/check-claims.py --publish-order "$bad" >/dev/null 2>&1; then no_recheck=0; else no_recheck=1; fi
chk "a publish without the re-check is refused" "$no_recheck" "1"

echo "asset_authoring_register: passed=$pass failed=$fail"
[ "$fail" -eq 0 ]
