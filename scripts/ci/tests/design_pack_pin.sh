#!/usr/bin/env bash
# #3463 — PR gates validate against a design-pack data snapshot pinned to the PR base
# (refs/tags/design-pack-data-at/<main-sha>), never the shared mutable staging branch
# refs/heads/design-pack-data; the main-only publisher tags what it published.
#
# Hermetic throughout: a throwaway sandbox repository with a bare local origin, no network.
#
# @verify=DPPIN.1 — the resolver returns the snapshot tagged at the PR base; the pin installer
#                   installs that bundle; a later publish's tag does not change what an older
#                   base resolves to.
# @verify=DPPIN.2 — a base with no tag at the exact commit resolves to the nearest first-parent
#                   ancestor tag.
# @verify=DPPIN.3 — with no tag at or below the base the pin installer installs the staging
#                   bundle refs/heads/design-pack-data as bootstrap and exits 0; no PR workflow
#                   input names the staging branch.
# @verify=DPPIN.4 — the publisher pushes refs/tags/design-pack-data-at/<GITHUB_SHA> only after a
#                   successful leased push to design-pack-live, with the conformance fence before it.
# @verify=DPPIN.5 — the --data-only output names the staging ref as publisher input only and the
#                   pin tag contract; every PR design-pack job runs pin mode.
# @verify=DPPIN.7 — a tracked pin file docs/evidence/design-pack/pin.json naming a valid bundle
#                   commit reachable from the staging tip resolves to that commit, even when a
#                   base tag exists, and the pin installer installs it.
# @verify=DPPIN.8 — a pin naming a commit not reachable from the staging tip, or an absent commit
#                   object, warns and falls through to the base-tag walk (override semantics).
# @verify=DPPIN.9 — a malformed pin file (bad JSON, schema, sha, branch name, unknown key) fails
#                   closed with exit 1.
# @verify=DPPIN.10 — with no pin file the base-tag resolution is unchanged (exact tag, nearest
#                    first-parent ancestor tag, exit 3 with no tag).
# @verify=DPPIN.11 — pin mode still refuses a branch ref in install-design-pack-data.sh.
# @verify=DPPIN.12 — reachability tries every resolved staging candidate: a pin contained by
#                    refs/heads/design-pack-data (local head) while the remote-tracking ref does
#                    not contain it is accepted, and a pin contained by neither fails closed.
set -euo pipefail

root="$(git rev-parse --show-toplevel)"
cd "$root"

# Hermetic against a caller's pin environment (gate-affected check 1b exports
# PACK_DATA_PIN=1 for design-pack.sh --data): each scenario sets what it tests.
unset PACK_DATA_PIN PACK_DATA_REF PACK_BASE_SHA

export GIT_AUTHOR_NAME="design-pack-pin test"
export GIT_AUTHOR_EMAIL="design-pack-pin@example.invalid"
export GIT_COMMITTER_NAME="design-pack-pin test"
export GIT_COMMITTER_EMAIL="design-pack-pin@example.invalid"

tmp="$(mktemp -d "${TMPDIR:-/tmp}/design-pack-pin-test.XXXXXX")"
cleanup() { rm -rf "$tmp"; }
trap cleanup EXIT
mkdir -p "$tmp/no-hooks"

fail() {
  echo "FAIL: $*" >&2
  exit 1
}

make_repo() {
  git init -q "$1"
  git -C "$1" config user.name "design-pack-pin test"
  git -C "$1" config user.email "design-pack-pin@example.invalid"
  git -C "$1" config commit.gpgsign false
  git -C "$1" config core.hooksPath "$tmp/no-hooks"
}

commit_all() {
  git -C "$1" add -A
  git -C "$1" -c core.hooksPath="$tmp/no-hooks" commit -q -m "$2"
}

# make_manifest DIR — write a design-snapshot/v1 manifest over DIR/docs/design/data plus the
# pages in DIR/docs/design/docs named as ../docs/<file>.
make_manifest() {
  python3 -I - "$1" <<'PY'
import hashlib
import json
import sys
from pathlib import Path

root = Path(sys.argv[1])
data = root / "docs/design/data"
docs = root / "docs/design/docs"
files = []
for directory, prefix in ((data, ""), (docs, "../docs/")):
    if not directory.is_dir():
        continue
    for path in sorted(directory.rglob("*")):
        if path.is_dir() or (prefix == "" and path.name == "manifest.json"):
            continue
        raw = path.read_bytes()
        files.append(
            {
                "path": prefix + path.relative_to(directory).as_posix(),
                "sha256": hashlib.sha256(raw).hexdigest(),
                "bytes": len(raw),
                "records": 0,
            }
        )
manifest = {
    "schema": "design-snapshot/v1",
    "tenant": "nonagentic",
    "generated_at": "2026-12-23T00:00:00Z",
    "files": files,
}
(data / "manifest.json").write_text(
    json.dumps(manifest, indent=2, sort_keys=True) + "\n", encoding="utf-8"
)
PY
}

# make_bundle REPO LABEL — commit a valid data+docs bundle on a temp index and print its commit.
make_bundle() {
  local repo="$1" label="$2" src index tree commit
  src="$tmp/bundle-src-$label"
  mkdir -p "$src/docs/design/data" "$src/docs/design/docs"
  printf 'bundle %s\n' "$label" >"$src/docs/design/data/msp.json"
  printf 'actions %s\n' "$label" >"$src/docs/design/data/actions.json"
  printf 'issues %s\n' "$label" >"$src/docs/design/data/issues.json"
  printf '<html>%s</html>\n' "$label" >"$src/docs/design/docs/output-$label.html"
  make_manifest "$src"
  index="$tmp/index-$label"
  rm -f "$index"
  (
    cd "$src"
    find docs/design/data docs/design/docs -type f -print | sort | while IFS= read -r path; do
      blob="$(git -C "$repo" hash-object -w -- "$src/$path")"
      printf '100644 %s\t%s\n' "$blob" "$path"
    done
  ) >"$tmp/index-lines-$label"
  GIT_INDEX_FILE="$index" git -C "$repo" update-index --index-info <"$tmp/index-lines-$label"
  tree="$(GIT_INDEX_FILE="$index" git -C "$repo" write-tree)"
  rm -f "$index"
  commit="$(git -C "$repo" commit-tree "$tree" -m "design-pack-data: bundle $label")"
  printf '%s\n' "$commit"
}

# ── sandbox origin: c0(root) → c1 → c2 → c3 → c4 ──────────────────────────────────────────────
sand="$tmp/sand"
make_repo "$sand"
git init -q --bare "$tmp/origin.git"
git -C "$sand" remote add origin "$tmp/origin.git"
printf 'root\n' >"$sand/README"
commit_all "$sand" "c0 root"
c0="$(git -C "$sand" rev-parse HEAD)"

mkdir -p "$sand/docs/design/data"
printf 'branch actions\n' >"$sand/docs/design/data/actions.json"
printf 'branch issues\n' >"$sand/docs/design/data/issues.json"
commit_all "$sand" "c1 tracked inputs"
c1="$(git -C "$sand" rev-parse HEAD)"

b1="$(make_bundle "$sand" one)"
git -C "$sand" update-ref "refs/tags/design-pack-data-at/$c1" "$b1"

printf 'two\n' >"$sand/docs/notes.txt"
commit_all "$sand" "c2 no tag"
c2="$(git -C "$sand" rev-parse HEAD)"

printf 'three\n' >"$sand/docs/notes.txt"
commit_all "$sand" "c3 tagged"
c3="$(git -C "$sand" rev-parse HEAD)"
b3="$(make_bundle "$sand" three)"
git -C "$sand" update-ref "refs/tags/design-pack-data-at/$c3" "$b3"

printf 'four\n' >"$sand/docs/notes.txt"
commit_all "$sand" "c4 later"
c4="$(git -C "$sand" rev-parse HEAD)"
b4="$(make_bundle "$sand" four)"
git -C "$sand" update-ref "refs/tags/design-pack-data-at/$c4" "$b4"

git -C "$sand" -c core.hooksPath="$tmp/no-hooks" push -q origin HEAD:refs/heads/main
git -C "$sand" -c core.hooksPath="$tmp/no-hooks" push -q origin --tags
# The staging bundle ref the bootstrap fallback installs when no pin tag exists (#3463/#3471).
bstage="$(make_bundle "$sand" staging)"
git -C "$sand" -c core.hooksPath="$tmp/no-hooks" push -q origin "$bstage:refs/heads/design-pack-data"
git -C "$tmp/origin.git" symbolic-ref HEAD refs/heads/main

# ── DPPIN.1 / DPPIN.2 — resolver determinism and nearest-ancestor resolution ───────────────────
checkout="$tmp/checkout"
git clone -q "$tmp/origin.git" "$checkout"
git -C "$checkout" config core.hooksPath "$tmp/no-hooks"
git -C "$checkout" config user.name "design-pack-pin test"
git -C "$checkout" config user.email "design-pack-pin@example.invalid"
mkdir -p "$checkout/scripts/ci"
cp "$root/scripts/ci/resolve-design-pack-data.sh" \
  "$root/scripts/ci/install-design-pack-pin.sh" \
  "$root/scripts/ci/install-design-pack-data.sh" \
  "$checkout/scripts/ci/"
chmod +x "$checkout/scripts/ci/"*.sh

resolve() { (cd "$checkout" && bash scripts/ci/resolve-design-pack-data.sh "$@"); }

got="$(resolve --base "$c1")" || fail "DPPIN.1: resolver exited nonzero for a tagged base"
[ "$got" = "$b1" ] || fail "DPPIN.1: base c1 resolved to $got, want bundle $b1"

got="$(resolve --base "$c4")" || fail "DPPIN.1: resolver exited nonzero for the later tagged base"
[ "$got" = "$b4" ] || fail "DPPIN.1: base c4 resolved to $got, want bundle $b4"
got="$(resolve --base "$c1")" || fail "DPPIN.1: older base stopped resolving after a later publish"
[ "$got" = "$b1" ] || fail "DPPIN.1: a later tag changed what the older base c1 resolves to ($got)"

got="$(resolve --base "$c2")" || fail "DPPIN.2: untagged base with an ancestor tag did not resolve"
[ "$got" = "$b1" ] || fail "DPPIN.2: base c2 resolved to $got, want the ancestor tag's bundle $b1"

# DPPIN.1 install half: the pin installer installs the resolved bundle onto the base tree.
git -C "$checkout" checkout -q "$c1"
(cd "$checkout" && PACK_BASE_SHA="$c1" bash scripts/ci/install-design-pack-pin.sh) >"$tmp/pin-install.out" 2>&1 ||
  { cat "$tmp/pin-install.out" >&2; fail "DPPIN.1: the pin installer failed"; }
grep -qxF 'bundle one' "$checkout/docs/design/data/msp.json" ||
  fail "DPPIN.1: the pinned bundle's msp.json was not installed"
grep -qxF 'branch actions' "$checkout/docs/design/data/actions.json" ||
  fail "DPPIN.1: the branch's tracked actions.json was overwritten"
grep -qxF '<html>one</html>' "$checkout/docs/design/docs/output-one.html" ||
  fail "DPPIN.1: the pinned bundle's docs page was not installed"

# The pin mode refuses a branch ref outright.
rc=0
(cd "$checkout" && PACK_DATA_PIN=1 bash scripts/ci/install-design-pack-data.sh refs/heads/design-pack-data) \
  >"$tmp/pin-refuse.out" 2>&1 || rc=$?
[ "$rc" -ne 0 ] || fail "DPPIN.1: pin mode accepted a branch ref"
grep -q 'branch ref' "$tmp/pin-refuse.out" || fail "DPPIN.1: branch-ref refusal was not named"

echo "ok: DPPIN.1 the resolver pins the base tag and a later publish never changes what an older base resolves to"
echo "ok: DPPIN.2 an untagged base resolves to its nearest first-parent ancestor tag"

# ── DPPIN.3 — no tag at or below the base: install the staging bundle as bootstrap; no staging input in PR CI ─
rc=0
got="$(resolve --base "$c0")" >"$tmp/no-tag.out" 2>&1 || rc=$?
[ "$rc" -eq 3 ] || fail "DPPIN.3: untagged root base exit $rc, want 3"
[ -z "$got" ] || fail "DPPIN.3: no-tag resolve printed a SHA"
git -C "$checkout" checkout -q "$c0"
(cd "$checkout" && PACK_BASE_SHA="$c0" bash scripts/ci/install-design-pack-pin.sh) >"$tmp/fallback.out" 2>&1 ||
  { cat "$tmp/fallback.out" >&2; fail "DPPIN.3: fallback pin install exited nonzero"; }
grep -q 'no design-pack-data-at tag' "$tmp/fallback.out" ||
  fail "DPPIN.3: the fallback was not named on stderr"
grep -qxF 'bundle staging' "$checkout/docs/design/data/msp.json" ||
  fail "DPPIN.3: the staging bootstrap bundle was not installed"

wf=.github/workflows/ci-public.yml
[ "$(grep -v '^[[:space:]]*#' "$wf" | grep -cF 'refs/heads/design-pack-data' || true)" = "0" ] ||
  fail "DPPIN.3: a non-comment ci-public line still names refs/heads/design-pack-data"
[ "$(grep -cF 'PACK_DATA_REF' "$wf" || true)" = "0" ] ||
  fail "DPPIN.3: ci-public still carries PACK_DATA_REF"
[ "$(grep -cF 'install-design-pack-data.sh refs/heads/design-pack-data' "$wf" || true)" = "0" ] ||
  fail "DPPIN.3: ci-public still installs the staging branch"

# The pin wiring inside design-pack.sh: PIN mode fetches, resolves, installs the resolved SHA,
# then builds with --no-fetch.
wire="$tmp/wire"
make_repo "$wire"
mkdir -p "$wire/scripts/ci"
for stub in fetch-design-pack:fetch-design-pack install-design-pack-data:install-design-pack-data \
  build-design-pack:build-design-pack; do
  name="${stub%%:*}" label="${stub##*:}"
  cat >"$wire/scripts/ci/$name.sh" <<SH
#!/usr/bin/env bash
printf '$label%s\n' "\${*:+ \$*}" >>"\${WIRE_LOG:?}"
SH
  chmod +x "$wire/scripts/ci/$name.sh"
done
cat >"$wire/scripts/ci/resolve-design-pack-data.sh" <<'SH'
#!/usr/bin/env bash
printf 'resolve-design-pack-data%s\n' "${*:+ $*}" >>"${WIRE_LOG:?}"
echo "1111111111111111111111111111111111111111"
SH
chmod +x "$wire/scripts/ci/resolve-design-pack-data.sh"
wire_log="$tmp/wire.log"
: >"$wire_log"
(cd "$wire" && WIRE_LOG="$wire_log" DESIGN_PACK_LIB_ONLY=1 PACK_DATA_PIN=1 PACK_DATA_REF= \
  DESIGN_PACK_SH="$root/scripts/ci/design-pack.sh" bash -c 'source "$DESIGN_PACK_SH"; build_pack') >/dev/null ||
  fail "DPPIN.3: PIN-mode build_pack exited nonzero"
printf '%s\n' \
  "fetch-design-pack" \
  "resolve-design-pack-data" \
  "install-design-pack-data 1111111111111111111111111111111111111111" \
  "build-design-pack --no-fetch" >"$tmp/wire.expected"
cmp -s "$tmp/wire.expected" "$wire_log" ||
  { cat "$wire_log" >&2; fail "DPPIN.3: PIN mode did not resolve and install the pinned SHA before the no-fetch build"; }

echo "ok: DPPIN.3 no tag installs the staging bundle refs/heads/design-pack-data as bootstrap and PR CI reads no staging ref"

# ── DPPIN.4 — publisher tag push precedence and the fence ──────────────────────────────────────
pub_wf=.github/workflows/design-pack-publish.yml
python3 -I - "$pub_wf" <<'PY' || fail "DPPIN.4: the publisher tag push is missing or precedes the leased live push"
import re
import sys
from pathlib import Path

text = Path(sys.argv[1]).read_text(encoding="utf-8")
lease = text.find('if git push \\\n              --force-with-lease="refs/heads/design-pack-live:${current}"')
assert lease != -1, "DPPIN.4: the leased live push block is missing"
pin = text.find('pin_ref="refs/tags/design-pack-data-at/${GITHUB_SHA}"')
assert pin != -1, "DPPIN.4: the publisher does not set pin_ref to refs/tags/design-pack-data-at/${GITHUB_SHA}"
assert pin > lease, "DPPIN.4: the pin tag is set before the leased live push"
tag_push = text.find('git push "$remote" "$commit:$pin_ref"')
assert tag_push != -1, "DPPIN.4: the publisher does not push the pin tag"
assert tag_push > pin, "DPPIN.4: the pin tag push is not after pin_ref is set"
assert text.count('"$commit:$pin_ref"') == 1, "DPPIN.4: the pin tag ref appears outside the single push site"
assert not re.search(r"--force([^-]|$)", text), "DPPIN.4: the workflow carries a bare --force push (#1446)"
# The tag push lives inside the same `then` block as the successful lease push, before its exit 0.
then_block = text[lease:tag_push]
assert "then" in then_block and "exit 0" not in then_block, (
    "DPPIN.4: the pin tag push is not inside the successful lease-push branch"
)
assert text.count("design-pack-data-at/") >= 1
# The conformance fence runs before the pack commit is built and pushed.
fence = text.find("bash scripts/ci/conformance-gate.sh")
build = text.find('commit=$(bash scripts/ci/build-design-pack-ref.sh')
assert fence != -1, "DPPIN.4: the publish conformance fence is missing"
assert fence < build, "DPPIN.4: the conformance fence runs after the publish commit is built"
# A failed generation never reaches a push: the tag push text lies after the data build call.
data = text.find("bash scripts/ci/design-pack.sh --data")
assert data != -1 and data < fence < build < tag_push
PY
echo "ok: DPPIN.4 the publisher fences then tags what it published"

# ── DPPIN.5 — operator output and PR job pin mode ──────────────────────────────────────────────
grep -qF 'PUBLISHER INPUT ONLY' docs/design/scripts/publish-data.sh ||
  fail "DPPIN.5: publish-data.sh does not name the staging ref as publisher input only"
grep -qF 'immutable refs/tags/design-pack-data-at/<main-sha> tag' docs/design/scripts/publish-data.sh ||
  fail "DPPIN.5: publish-data.sh does not name the pin tag contract"
[ "$(grep -cF 'PACK_DATA_PIN: "1"' "$wf" || true)" = "2" ] ||
  fail "DPPIN.5: design-precheck and design-pack-build are not both in pin mode"
[ "$(grep -cF 'install-design-pack-pin.sh' "$wf" || true)" -ge 2 ] ||
  fail "DPPIN.5: the policy materialisation and conformance fallback do not call install-design-pack-pin.sh"
echo "ok: DPPIN.5 operator output names the pin and all PR design-pack jobs run pin mode"

# ── DPPIN.7..11 — tracked pin file docs/evidence/design-pack/pin.json ──────────────────────────
# A register-advancing PR may pin an immutable bundle newer than any tag at its base. The pin
# must name a commit carried by refs/heads/design-pack-data (reachable from or equal to its tip).
bpin="$(make_bundle "$sand" pin)"
stip="$(git -C "$sand" commit-tree "$(git -C "$sand" rev-parse "${bpin}^{tree}")" -p "$bpin" \
  -m "design-pack-data: staging tip carrying the pinned bundle")"
boff="$(make_bundle "$sand" unreachable)"
git -C "$sand" -c core.hooksPath="$tmp/no-hooks" push -q origin "+$stip:refs/heads/design-pack-data"
git -C "$sand" -c core.hooksPath="$tmp/no-hooks" push -q origin "+$boff:refs/heads/design-pack-unreachable"

pincheckout="$tmp/pin-checkout"
git clone -q "$tmp/origin.git" "$pincheckout"
git -C "$pincheckout" config core.hooksPath "$tmp/no-hooks"
git -C "$pincheckout" config user.name "design-pack-pin test"
git -C "$pincheckout" config user.email "design-pack-pin@example.invalid"
mkdir -p "$pincheckout/scripts/ci"
cp "$root/scripts/ci/resolve-design-pack-data.sh" \
  "$root/scripts/ci/install-design-pack-pin.sh" \
  "$root/scripts/ci/install-design-pack-data.sh" \
  "$pincheckout/scripts/ci/"
chmod +x "$pincheckout/scripts/ci/"*.sh

pinresolve() { (cd "$pincheckout" && bash scripts/ci/resolve-design-pack-data.sh "$@"); }
pin_path="$pincheckout/docs/evidence/design-pack/pin.json"
set_pin() {
  mkdir -p "$(dirname "$pin_path")"
  printf '%s\n' "$1" >"$pin_path"
}
valid_pin() {
  printf '{"schema":"design-pack-pin/v1","bundle":"%s","reason":"DPPIN test pin"}' "$1"
}

# DPPIN.7 — valid pin + reachable commit wins over a base tag; installer installs it.
set_pin "$(valid_pin "$bpin")"
got="$(pinresolve --offline --base "$c1" 2>"$tmp/pin-valid.err")" ||
  { cat "$tmp/pin-valid.err" >&2; fail "DPPIN.7: resolver exited nonzero for a valid reachable pin"; }
[ "$got" = "$bpin" ] || fail "DPPIN.7: pinned base c1 resolved to $got, want $bpin"
got="$(pinresolve --base "$c1" 2>"$tmp/pin-valid-online.err")" ||
  { cat "$tmp/pin-valid-online.err" >&2; fail "DPPIN.7: online resolver exited nonzero for a valid reachable pin"; }
[ "$got" = "$bpin" ] || fail "DPPIN.7: online pinned base c1 resolved to $got, want $bpin"
got="$(pinresolve --offline --base "$c4" 2>>"$tmp/pin-valid.err")" ||
  { cat "$tmp/pin-valid.err" >&2; fail "DPPIN.7: resolver exited nonzero for the later tagged base"; }
[ "$got" = "$bpin" ] || fail "DPPIN.7: pinned base c4 resolved to $got, want $bpin (upstream tag must not win)"

git -C "$pincheckout" checkout -q "$c1"
(cd "$pincheckout" && PACK_BASE_SHA="$c1" bash scripts/ci/install-design-pack-pin.sh) \
  >"$tmp/pin-install.out" 2>&1 ||
  { cat "$tmp/pin-install.out" >&2; fail "DPPIN.7: the pin installer failed for a valid pin"; }
grep -qxF 'bundle pin' "$pincheckout/docs/design/data/msp.json" ||
  fail "DPPIN.7: the pinned bundle's msp.json was not installed"
grep -qxF 'branch actions' "$pincheckout/docs/design/data/actions.json" ||
  fail "DPPIN.7: the branch's tracked actions.json was overwritten"
grep -qxF '<html>pin</html>' "$pincheckout/docs/design/docs/output-pin.html" ||
  fail "DPPIN.7: the pinned bundle's docs page was not installed"

# DPPIN.8 — pin commit not reachable from the staging tip, and an absent object: the pin is an
# override that warns and falls through to the base-tag walk (never a silent arbitrary sha).
set_pin "$(valid_pin "$boff")"
rc=0
got="$(pinresolve --offline --base "$c1" 2>"$tmp/pin-unreachable.err")" || rc=$?
[ "$rc" -eq 0 ] || fail "DPPIN.8: unreachable pin exit $rc, want 0 (base-tag fallback)"
[ "$got" = "$b1" ] || fail "DPPIN.8: unreachable pin resolved to $got, want base tag bundle $b1"
grep -q 'not reachable' "$tmp/pin-unreachable.err" ||
  { cat "$tmp/pin-unreachable.err" >&2; fail "DPPIN.8: unreachable pin did not name reachability"; }
rc=0
got="$(pinresolve --base "$c1" 2>"$tmp/pin-unreachable-online.err")" || rc=$?
[ "$rc" -eq 0 ] || fail "DPPIN.8: online unreachable pin exit $rc, want 0"
[ "$got" = "$b1" ] || fail "DPPIN.8: online unreachable pin resolved to $got, want base tag bundle $b1"

set_pin "$(valid_pin "0123456789abcdef0123456789abcdef01234567")"
rc=0
got="$(pinresolve --offline --base "$c1" 2>"$tmp/pin-absent.err")" || rc=$?
[ "$rc" -eq 0 ] || fail "DPPIN.8: absent pin commit exit $rc, want 0 (base-tag fallback)"
[ "$got" = "$b1" ] || fail "DPPIN.8: absent pin commit resolved to $got, want base tag bundle $b1"
grep -q 'not reachable' "$tmp/pin-absent.err" ||
  { cat "$tmp/pin-absent.err" >&2; fail "DPPIN.8: absent pin commit did not name the fallback"; }
# An untagged base with an unreachable pin still reaches the bootstrap exit 3.
rc=0
got="$(pinresolve --offline --base "$c0" 2>"$tmp/pin-unreachable-root.err")" || rc=$?
[ "$rc" -eq 3 ] || fail "DPPIN.8: untagged base with an unreachable pin exit $rc, want 3"
[ -z "$got" ] || fail "DPPIN.8: untagged base with an unreachable pin printed a SHA ($got)"

# DPPIN.9 — malformed pin files fail closed (exit 1, no stdout, no tag fallback).
bad_pins=(
  '{not json'
  '[]'
  "{\"schema\":\"design-pack-pin/v2\",\"bundle\":\"$bpin\",\"reason\":\"bad schema\"}"
  "{\"schema\":\"design-pack-pin/v1\",\"bundle\":\"${bpin:0:12}\",\"reason\":\"short sha\"}"
  "{\"schema\":\"design-pack-pin/v1\",\"bundle\":\"${bpin^^}\",\"reason\":\"uppercase sha\"}"
  '{"schema":"design-pack-pin/v1","bundle":"refs/heads/design-pack-data","reason":"branch ref"}'
  "{\"schema\":\"design-pack-pin/v1\",\"bundle\":\"$bpin\",\"reason\":\"extra\",\"extra\":true}"
  "{\"schema\":\"design-pack-pin/v1\",\"bundle\":\"$bpin\"}"
)
for bad in "${bad_pins[@]}"; do
  set_pin "$bad"
  rc=0
  got="$(pinresolve --offline --base "$c1" 2>"$tmp/pin-malformed.err")" || rc=$?
  [ "$rc" -eq 1 ] || fail "DPPIN.9: malformed pin exit $rc, want 1 for: $bad"
  [ -z "$got" ] || fail "DPPIN.9: malformed pin printed a SHA ($got) for: $bad"
  [ -s "$tmp/pin-malformed.err" ] || fail "DPPIN.9: malformed pin printed no error for: $bad"
done

# DPPIN.10 — absent pin file: base-tag resolution unchanged.
rm -f "$pin_path"
got="$(pinresolve --offline --base "$c1" 2>"$tmp/pin-absent-file.err")" ||
  { cat "$tmp/pin-absent-file.err" >&2; fail "DPPIN.10: resolver exited nonzero for an absent pin file"; }
[ "$got" = "$b1" ] || fail "DPPIN.10: base c1 resolved to $got, want tag bundle $b1"
got="$(pinresolve --offline --base "$c2" 2>>"$tmp/pin-absent-file.err")" ||
  { cat "$tmp/pin-absent-file.err" >&2; fail "DPPIN.10: resolver exited nonzero for an untagged base"; }
[ "$got" = "$b1" ] || fail "DPPIN.10: base c2 resolved to $got, want ancestor tag bundle $b1"
rc=0
got="$(pinresolve --offline --base "$c0" 2>"$tmp/pin-absent-tag.err")" || rc=$?
[ "$rc" -eq 3 ] || fail "DPPIN.10: untagged root base exit $rc, want 3"
[ -z "$got" ] || fail "DPPIN.10: untagged root base printed a SHA"

# DPPIN.11 — pin mode still refuses a branch ref in the installer.
rc=0
(cd "$pincheckout" && PACK_DATA_PIN=1 bash scripts/ci/install-design-pack-data.sh refs/heads/design-pack-data) \
  >"$tmp/pin-mode-refuse.out" 2>&1 || rc=$?
[ "$rc" -ne 0 ] || fail "DPPIN.11: pin mode accepted a branch ref"
grep -q 'branch ref' "$tmp/pin-mode-refuse.out" ||
  { cat "$tmp/pin-mode-refuse.out" >&2; fail "DPPIN.11: branch-ref refusal was not named"; }

echo "ok: DPPIN.7 a valid pin file resolves and installs its reachable pinned bundle over any base tag"
echo "ok: DPPIN.8 an unreachable or absent pinned commit warns and falls through to the base-tag walk"
echo "ok: DPPIN.9 malformed pin files fail closed"
echo "ok: DPPIN.10 an absent pin file keeps base-tag resolution unchanged"
echo "ok: DPPIN.11 pin mode refuses a branch ref in the installer"

# ── DPPIN.12 — reachability tries every resolved staging candidate ─────────────────────────────
# Local refs/heads/design-pack-data carries the pin while refs/remotes/origin/design-pack-data
# does not: the pin is accepted (a developer mirrored the operator's push with update-ref).
git -C "$pincheckout" update-ref refs/heads/design-pack-data "$boff"
set_pin "$(valid_pin "$boff")"
got="$(pinresolve --offline --base "$c1" 2>"$tmp/pin-local-head.err")" ||
  { cat "$tmp/pin-local-head.err" >&2; fail "DPPIN.12: local refs/heads staging containing the pin was refused"; }
[ "$got" = "$boff" ] || fail "DPPIN.12: offline local staging candidate resolved to $got, want $boff"
got="$(pinresolve --base "$c1" 2>"$tmp/pin-local-head-online.err")" ||
  { cat "$tmp/pin-local-head-online.err" >&2; fail "DPPIN.12: online resolver refused a pin reachable only from local refs/heads staging"; }
[ "$got" = "$boff" ] || fail "DPPIN.12: online local staging candidate resolved to $got, want $boff"

# Neither candidate contains a fresh bundle: warn naming what was tried and fall through to
# the base-tag walk.
bnone="$(make_bundle "$pincheckout" none)"
set_pin "$(valid_pin "$bnone")"
rc=0
got="$(pinresolve --offline --base "$c1" 2>"$tmp/pin-none.err")" || rc=$?
[ "$rc" -eq 0 ] || fail "DPPIN.12: neither-candidate pin exit $rc, want 0 (base-tag fallback)"
[ "$got" = "$b1" ] || fail "DPPIN.12: neither-candidate pin resolved to $got, want base tag bundle $b1"
grep -q 'not reachable from any staging candidate' "$tmp/pin-none.err" ||
  { cat "$tmp/pin-none.err" >&2; fail "DPPIN.12: neither-candidate warning did not name the candidates"; }
grep -q 'refs/remotes/origin/design-pack-data' "$tmp/pin-none.err" ||
  fail "DPPIN.12: neither-candidate warning did not name the remote-tracking candidate"
grep -q 'refs/heads/design-pack-data' "$tmp/pin-none.err" ||
  fail "DPPIN.12: neither-candidate warning did not name the local head candidate"

echo "ok: DPPIN.12 reachability tries every resolved staging candidate (local head accepted, neither warns and uses the base tag)"

echo "design_pack_pin: all scenarios passed"
