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
# @verify=DPPIN.7 — a snapshot-refresh pin (docs/evidence/design-pack-snapshot-pin.json) resolves
#                   and installs its named immutable bundle commit, ahead of the base tag; a
#                   malformed pin or a manifest sha mismatch is refused naming the pin file; an
#                   unreachable pin commit warns and falls back to the base tag.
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

# ── DPPIN.7 — snapshot-refresh pin resolves and installs its exact bundle commit ───────────────
pin_co="$tmp/pin-checkout"
git clone -q "$tmp/origin.git" "$pin_co"
git -C "$pin_co" config core.hooksPath "$tmp/no-hooks"
git -C "$pin_co" config user.name "design-pack-pin test"
git -C "$pin_co" config user.email "design-pack-pin@example.invalid"
mkdir -p "$pin_co/scripts/ci"
cp "$root/scripts/ci/resolve-design-pack-data.sh" \
  "$root/scripts/ci/install-design-pack-pin.sh" \
  "$root/scripts/ci/install-design-pack-data.sh" \
  "$pin_co/scripts/ci/"
chmod +x "$pin_co/scripts/ci/"*.sh

# A refreshed bundle C2, different from the base tag's bundle b1, pushed to the staging ref after
# the clone so the pin checkout must fetch it from origin by its bundle_ref.
refresh_bundle="$(make_bundle "$sand" refresh)"
[ "$refresh_bundle" != "$b1" ] || fail "DPPIN.7: the refresh bundle matches the base tag bundle"
git -C "$sand" -c core.hooksPath="$tmp/no-hooks" push -q origin \
  "+$refresh_bundle:refs/heads/design-pack-data"
manifest_sha="$(git -C "$sand" show "$refresh_bundle:docs/design/data/manifest.json" |
  python3 -I -c 'import hashlib, sys; print(hashlib.sha256(sys.stdin.buffer.read()).hexdigest())')"

write_pin_file() { # COMMIT MANIFEST_SHA SCHEMA
  mkdir -p "$pin_co/docs/evidence"
  cat >"$pin_co/docs/evidence/design-pack-snapshot-pin.json" <<JSON
{
  "schema": "$3",
  "bundle_commit": "$1",
  "bundle_manifest_sha256": "$2",
  "bundle_ref": "refs/heads/design-pack-data",
  "generated_at": "2026-12-23T00:00:00Z",
  "outputs": 1,
  "issue": "#3590"
}
JSON
}

write_pin_file "$refresh_bundle" "$manifest_sha" "design-pack-snapshot-pin/v1"
commit_all "$pin_co" "add design-pack snapshot pin"

rc=0
got="$(cd "$pin_co" && bash scripts/ci/resolve-design-pack-data.sh --base "$c1" 2>"$tmp/pin-resolve.err")" || rc=$?
[ "$rc" -eq 0 ] || { cat "$tmp/pin-resolve.err" >&2; fail "DPPIN.7: resolver exited $rc for a valid refresh pin"; }
[ "$got" = "$refresh_bundle" ] ||
  fail "DPPIN.7: resolver returned $got, want the pin commit $refresh_bundle (not the base tag bundle $b1)"

(cd "$pin_co" && PACK_BASE_SHA="$c1" bash scripts/ci/install-design-pack-pin.sh) \
  >"$tmp/pin7-install.out" 2>&1 ||
  { cat "$tmp/pin7-install.out" >&2; fail "DPPIN.7: the pin installer failed for a refresh pin"; }
grep -qxF 'bundle refresh' "$pin_co/docs/design/data/msp.json" ||
  fail "DPPIN.7: the refresh pin's bundle was not installed"
grep -qxF '<html>refresh</html>' "$pin_co/docs/design/docs/output-refresh.html" ||
  fail "DPPIN.7: the refresh pin's docs page was not installed"
[ ! -e "$pin_co/docs/design/docs/output-one.html" ] ||
  fail "DPPIN.7: the base tag's bundle was installed instead of the refresh pin's bundle"
grep -qxF 'branch actions' "$pin_co/docs/design/data/actions.json" ||
  fail "DPPIN.7: the branch's tracked actions.json was overwritten"

# A malformed pin (bad schema) is refused naming the pin file, never silently falling back.
write_pin_file "$refresh_bundle" "$manifest_sha" "design-pack-snapshot-pin/v2"
rc=0
out="$(cd "$pin_co" && bash scripts/ci/resolve-design-pack-data.sh --base "$c1" 2>&1)" || rc=$?
[ "$rc" -ne 0 ] || fail "DPPIN.7: a malformed pin schema was accepted"
printf '%s\n' "$out" | grep -q 'design-pack-snapshot-pin.json' ||
  fail "DPPIN.7: the malformed pin refusal did not name the pin file"

# A pin missing a required field is refused naming the pin file.
printf '{"schema":"design-pack-snapshot-pin/v1","bundle_commit":"%s"}\n' "$refresh_bundle" \
  >"$pin_co/docs/evidence/design-pack-snapshot-pin.json"
rc=0
out="$(cd "$pin_co" && bash scripts/ci/resolve-design-pack-data.sh --base "$c1" 2>&1)" || rc=$?
[ "$rc" -ne 0 ] || fail "DPPIN.7: a pin missing bundle_manifest_sha256 was accepted"
printf '%s\n' "$out" | grep -q 'design-pack-snapshot-pin.json' ||
  fail "DPPIN.7: the missing-field refusal did not name the pin file"

# A manifest sha mismatch is refused naming the pin file.
write_pin_file "$refresh_bundle" \
  "0000000000000000000000000000000000000000000000000000000000000000" \
  "design-pack-snapshot-pin/v1"
rc=0
out="$(cd "$pin_co" && bash scripts/ci/resolve-design-pack-data.sh --base "$c1" 2>&1)" || rc=$?
[ "$rc" -ne 0 ] || fail "DPPIN.7: a manifest sha mismatch was accepted"
printf '%s\n' "$out" | grep -q 'design-pack-snapshot-pin.json' ||
  fail "DPPIN.7: the manifest sha mismatch refusal did not name the pin file"

# A pin naming an unreachable commit warns (naming the pin file and the commit) and falls back to
# the base tag resolution.
unreachable="deadbeefdeadbeefdeadbeefdeadbeefdeadbeef"
write_pin_file "$unreachable" \
  "0000000000000000000000000000000000000000000000000000000000000000" \
  "design-pack-snapshot-pin/v1"
rc=0
got="$(cd "$pin_co" && bash scripts/ci/resolve-design-pack-data.sh --base "$c1" 2>"$tmp/pin-unreachable.err")" || rc=$?
[ "$rc" -eq 0 ] || { cat "$tmp/pin-unreachable.err" >&2; fail "DPPIN.7: unreachable pin fallback exited $rc"; }
[ "$got" = "$b1" ] ||
  fail "DPPIN.7: an unreachable pin did not fall back to the base tag bundle $b1 (got $got)"
grep -q 'design-pack-snapshot-pin.json' "$tmp/pin-unreachable.err" ||
  fail "DPPIN.7: the unreachable-pin warning did not name the pin file"
grep -q "$unreachable" "$tmp/pin-unreachable.err" ||
  fail "DPPIN.7: the unreachable-pin warning did not name the unreachable commit"

echo "ok: DPPIN.7 a snapshot-refresh pin resolves and installs its exact bundle commit, refuses malformed or mismatched pins, and falls back on an unreachable commit"

echo "design_pack_pin: all scenarios passed"
