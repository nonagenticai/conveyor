#!/usr/bin/env bash
# #2285 — the design pack's database-derived data half, transported without a hand push:
# the sanctioned installer, its refusals, the no-input carry, and the --data-only producer.
#
# Hermetic throughout: a throwaway sandbox repository with a bare local origin, no network, no
# live database, no real ref push. Every scenario the issue's contract names:
#
# @verify=SNAPDATA.1 — a valid bundle installs exactly its files (hash-checked); the ref commit a
#                      tree build produces carries the installed bytes; actions.json
#                      stays the branch's own.
# @verify=SNAPDATA.2 — a mismatched hash, an unlisted file and a listed-but-missing file are each
#                      refused by name, and a refused install changes nothing.
# @verify=SNAPDATA.3 — with no PACK_DATA_REF the materialisation is one build-design-pack.sh call
#                      (the previous half carried unchanged); the workflow's dispatch input is
#                      gated on workflow_dispatch, and the lease/push site is the baseline's.
# @verify=SNAPDATA.4 — publish-data.sh --data-only runs with no homepage, verifies the bundle
#                      manifest, writes the bundle, and prints the push step; that step pushes the
#                      staging ref and prints the dispatch (#4737).
# @verify=SNAPDATA.5 — the no-input case controls PACK_DATA_REF itself: the suite passes with the
#                      publisher's ambient PACK_DATA_REF set (the dispatch step's environment).
# @verify=SNAPDATA.6 — a push or schedule publish installs refs/heads/design-pack-data by
#                      default; a dispatch keeps its explicit data_ref input (empty carries the
#                      previous live ref's data half). The expression is evaluated for push,
#                      schedule, empty dispatch and explicit dispatch, with a mutation control
#                      for the old carry-forward expression.
# @verify=SNAPDATA.7 — a bundle that the publication check stopped is kept, is refused again without
#                      a verdict on main, and goes on with --resume after one; checked in full again.
# @verify=DOCS.1 — publish-data.sh --data-only stages the generated docs/ pages beside data/ in
#                  the same bundle commit, homepage-free; both halves come from one snapshot.
# @verify=DOCS.2 — the installer installs docs/design/docs/** from the same ref as data/**, and a
#                  ref that carries no docs half is refused by name, changing nothing. A live-pack
#                  bundle's unlisted source-rendered docs pages are ignored (not installed); an
#                  unlisted database-derived output-*.html page is still refused by name.
# @verify=DPPIN.6 — a full-pack pin tag installs its manifest-listed data and docs pages and
#                   ignores extra source-derived docs pages; an unlisted data file still refuses.
# @verify=DOCS.3 — the four live closure reviews contribute no row and no item once the writer's
#                  pages are on the served pack. Its executable evidence is the recorded live
#                  record-worker snapshot in #2308 (this harness cannot read the live database):
#                  the #2306 parser yields 0 reviews/0 items, the base parser `['None.']`/exit 1.
set -euo pipefail

root="$(git rev-parse --show-toplevel)"
cd "$root"

# Hermetic against a caller's pin environment (gate-affected check 1b exports
# PACK_DATA_PIN=1 for design-pack.sh --build): each scenario sets what it tests.
unset PACK_DATA_PIN PACK_DATA_REF PACK_BASE_SHA

export GIT_AUTHOR_NAME="design-pack-data test"
export GIT_AUTHOR_EMAIL="design-pack-data@example.invalid"
export GIT_COMMITTER_NAME="design-pack-data test"
export GIT_COMMITTER_EMAIL="design-pack-data@example.invalid"

tmp="$(mktemp -d "${TMPDIR:-/tmp}/design-pack-data-test.XXXXXX")"
cleanup() { rm -rf "$tmp"; }
trap cleanup EXIT
mkdir -p "$tmp/no-hooks"

fail() {
  echo "FAIL: $*" >&2
  exit 1
}

# manifest.py — write a design-snapshot/v1 manifest over a data directory, the exact shape
# docs/design/scripts/check-data.cjs and repin-manifest.py read (path, sha256, bytes, records).
cat >"$tmp/manifest.py" <<'PY'
import hashlib
import json
import sys
from pathlib import Path

data = Path(sys.argv[1])
header = json.loads(sys.argv[2]) if len(sys.argv) > 2 else {"tenant": "nonagentic"}
files = []
for path in sorted(data.rglob("*")):
    if path.is_dir() or path.name == "manifest.json":
        continue
    raw = path.read_bytes()
    files.append(
        {
            "path": path.relative_to(data).as_posix(),
            "sha256": hashlib.sha256(raw).hexdigest(),
            "bytes": len(raw),
            "records": 0,
        }
    )
manifest = {"schema": "design-snapshot/v1", "files": files}
manifest.update(header)
(data / "manifest.json").write_text(
    json.dumps(manifest, indent=2, sort_keys=True, ensure_ascii=False) + "\n", encoding="utf-8"
)
PY

make_repo() {
  git init -q "$1"
  git -C "$1" config user.name "design-pack-data test"
  git -C "$1" config user.email "design-pack-data@example.invalid"
  git -C "$1" config commit.gpgsign false
}

commit_all() {
  git -C "$1" add -A
  git -C "$1" -c core.hooksPath="$tmp/no-hooks" commit -q -m "$2"
}

# carried_sandbox DIR ORIGIN — the branch tree after fetch-design-pack.sh: the tracked inputs
# plus an older database-derived half (with its manifest, naming a docs-half page as `../docs/…`).
carried_sandbox() {
  make_repo "$1"
  git -C "$1" remote add origin "$2"
  mkdir -p "$1/docs/design/data" "$1/docs/design/docs"
  printf 'branch actions\n' >"$1/docs/design/data/actions.json"
  printf 'older half\n' >"$1/docs/design/data/old.json"
  printf 'older page\n' >"$1/docs/design/docs/output-old.html"
  python3 -I "$tmp/manifest.py" "$1/docs/design/data"
  python3 -I - "$1/docs/design/data" "$1/docs/design/docs/output-old.html" <<'PY'
import hashlib
import json
import sys
from pathlib import Path

data, page = Path(sys.argv[1]), Path(sys.argv[2])
manifest = json.loads((data / "manifest.json").read_text(encoding="utf-8"))
raw = page.read_bytes()
manifest["files"].append(
    {
        "path": "../docs/output-old.html",
        "sha256": hashlib.sha256(raw).hexdigest(),
        "bytes": len(raw),
        "records": 0,
    }
)
(data / "manifest.json").write_text(
    json.dumps(manifest, indent=2, sort_keys=True) + "\n", encoding="utf-8"
)
PY
  commit_all "$1" "sandbox: the carried half"
}

# bundle_dir DIR — what publish-data.sh --data-only writes: the snapshot outputs plus copies of
# the tracked inputs, and a manifest over exactly those bytes.
bundle_dir() {
  mkdir -p "$1/docs/design/data" "$1/docs/design/docs"
  printf 'fresh snapshot\n' >"$1/docs/design/data/snapshot.json"
  printf 'fresh msp\n' >"$1/docs/design/data/msp.json"
  printf 'bundle actions\n' >"$1/docs/design/data/actions.json"
  printf '<html>fresh page</html>\n' >"$1/docs/design/docs/output-fresh.html"
  python3 -I "$tmp/manifest.py" "$1/docs/design/data" \
    '{"tenant": "nonagentic", "generated_at": "2026-12-11T00:00:00Z"}'
  python3 -I - "$1/docs/design/data" "$1/docs/design/docs/output-fresh.html" <<'PY'
import hashlib
import json
import sys
from pathlib import Path

data, page = Path(sys.argv[1]), Path(sys.argv[2])
manifest = json.loads((data / "manifest.json").read_text(encoding="utf-8"))
raw = page.read_bytes()
manifest["files"].append(
    {
        "path": "../docs/output-fresh.html",
        "sha256": hashlib.sha256(raw).hexdigest(),
        "bytes": len(raw),
        "records": 0,
    }
)
(data / "manifest.json").write_text(
    json.dumps(manifest, indent=2, sort_keys=True) + "\n", encoding="utf-8"
)
PY
}

# push_bundle WORKDIR ORIGIN REF — commit the bundle's data directory and push it as REF.
push_bundle() {
  commit_all "$1" "bundle: $3"
  git -C "$1" remote add origin "$2"
  git -C "$1" -c core.hooksPath="$tmp/no-hooks" push -q origin "HEAD:$3"
}

installer=scripts/ci/install-design-pack-data.sh

# ── SNAPDATA.1 — a valid bundle installs exactly its files ────────────────────────────────────
origin="$tmp/origin.git"
git init -q --bare "$origin"
work="$tmp/bundle-work"
make_repo "$work"
bundle_dir "$work"
# An older bundle still carries the retired standalone issue registry and names it in its
# manifest: the installer ignores it and drops its manifest entry.
data_dir="$work/docs/design/data"
printf 'retired registry\n' >"$data_dir/issues.json"
python3 -I - "$data_dir" <<'PY'
import hashlib
import json
import sys
from pathlib import Path

data = Path(sys.argv[1])
raw = (data / "issues.json").read_bytes()
manifest = json.loads((data / "manifest.json").read_text(encoding="utf-8"))
manifest["files"].append(
    {
        "path": "issues.json",
        "sha256": hashlib.sha256(raw).hexdigest(),
        "bytes": len(raw),
        "records": 0,
    }
)
(data / "manifest.json").write_text(
    json.dumps(manifest, indent=2, sort_keys=True) + "\n", encoding="utf-8"
)
PY
# A published live-pack bundle also carries source-rendered docs pages (not in the output-page
# manifest): the installer accepts them and does not install them.
printf '<html>rendered source doc</html>\n' >"$work/docs/design/docs/KNOWLEDGE-MEMORY.html"
printf '{"ok":true}\n' >"$work/docs/design/docs/control.json"
printf 'window.__documents=[];\n' >"$work/docs/design/docs/documents.js"
mkdir -p "$work/docs/design/docs/evidence/t19f/gov"
printf '<html>rendered source evidence</html>\n' >"$work/docs/design/docs/evidence/t19f/gov/output-evidence.html"
push_bundle "$work" "$origin" refs/heads/design-pack-data

sandbox="$tmp/sandbox"
carried_sandbox "$sandbox" "$origin"
if ! (cd "$sandbox" && bash "$root/$installer" refs/heads/design-pack-data) >"$tmp/install.out" 2>&1; then
  cat "$tmp/install.out" >&2
  fail "SNAPDATA.1: the installer refused a valid bundle"
fi
cmp -s "$work/docs/design/data/snapshot.json" "$sandbox/docs/design/data/snapshot.json" ||
  fail "SNAPDATA.1: snapshot.json was not installed from the bundle"
cmp -s "$work/docs/design/data/msp.json" "$sandbox/docs/design/data/msp.json" ||
  fail "SNAPDATA.1: msp.json was not installed from the bundle"
[ "$(cat "$sandbox/docs/design/data/actions.json")" = "branch actions" ] ||
  fail "SNAPDATA.1: actions.json was replaced instead of kept"
sandbox_data="$sandbox/docs/design/data"
[ ! -e "$sandbox_data/issues.json" ] ||
  fail "SNAPDATA.1: a retired registry from an older bundle was installed"
[ "$(cat "$sandbox/docs/design/data/old.json")" = "older half" ] ||
  fail "SNAPDATA.1: a carried file was touched"
cmp -s "$work/docs/design/docs/output-fresh.html" "$sandbox/docs/design/docs/output-fresh.html" ||
  fail "SNAPDATA.1: the docs half was not installed from the bundle"
[ ! -e "$sandbox/docs/design/docs/output-old.html" ] ||
  fail "SNAPDATA.1: a retired database-derived page survived the install"
for extra in KNOWLEDGE-MEMORY.html control.json documents.js evidence/t19f/gov/output-evidence.html; do
  [ ! -e "$sandbox/docs/design/docs/$extra" ] ||
    fail "SNAPDATA.1: an unlisted rendered docs page ($extra) was installed from a live-pack bundle"
done
python3 -I - "$sandbox/docs/design/data/manifest.json" <<'PY'
import json
import sys

manifest = json.loads(open(sys.argv[1], encoding="utf-8").read())
paths = {entry["path"] for entry in manifest["files"]}
assert manifest["schema"] == "design-snapshot/v1", manifest["schema"]
assert manifest.get("tenant") == "nonagentic", manifest.get("tenant")
for path in (
    "snapshot.json",
    "msp.json",
    "actions.json",
    "old.json",
    "../docs/output-fresh.html",
):
    assert path in paths, f"the installed manifest lost {path}"
assert "../docs/output-old.html" not in paths, "the stale page kept its manifest entry"
assert "issues.json" not in paths, "the retired registry kept its manifest entry"
PY
# The ref commit the publisher builds is made from this tree: it must carry the installed bytes.
git -C "$sandbox" add -f -A docs/design/data docs/design/docs
tree="$(git -C "$sandbox" write-tree)"
commit="$(git -C "$sandbox" commit-tree "$tree" -m "sandbox: the built ref")"
git -C "$sandbox" cat-file -p "$commit:docs/design/data/snapshot.json" |
  cmp -s - "$work/docs/design/data/snapshot.json" ||
  fail "SNAPDATA.1: the built ref commit does not carry the installed data"
git -C "$sandbox" cat-file -p "$commit:docs/design/docs/output-fresh.html" |
  cmp -s - "$work/docs/design/docs/output-fresh.html" ||
  fail "SNAPDATA.1: the built ref commit does not carry the installed docs page"
echo "design_pack_data: a valid bundle installs exactly its files and the ref commit carries them (SNAPDATA.1)"

# ── SNAPDATA.2 — a bundle that disagrees with its manifest is refused by name, changing nothing ─
refuse_case() { # NAME ORIGIN REF EXPECTED_FRAGMENT
  local name="$1" origin="$2" ref="$3" fragment="$4" dir="$tmp/refuse-$1" rc=0 out
  carried_sandbox "$dir" "$origin"
  out="$(cd "$dir" && bash "$root/$installer" "$ref" 2>&1)" || rc=$?
  [ "$rc" -ne 0 ] || fail "SNAPDATA.2: $name was accepted"
  printf '%s\n' "$out" | grep -q "$fragment" ||
    fail "SNAPDATA.2: the $name refusal did not name $fragment"
  [ "$(cat "$dir/docs/design/data/old.json")" = "older half" ] ||
    fail "SNAPDATA.2: the $name refusal changed the tree"
}

# A hash that does not match the manifest entry.
origin_bad="$tmp/origin-bad.git"
git init -q --bare "$origin_bad"
work_bad="$tmp/bundle-bad"
make_repo "$work_bad"
bundle_dir "$work_bad"
printf 'tampered after the manifest\n' >"$work_bad/docs/design/data/msp.json"
push_bundle "$work_bad" "$origin_bad" refs/heads/design-pack-data-mismatch
refuse_case mismatch "$origin_bad" refs/heads/design-pack-data-mismatch msp.json
[ ! -e "$tmp/refuse-mismatch/docs/design/data/msp.json" ] ||
  fail "SNAPDATA.2: a mismatched file was installed"

# A file the manifest does not list.
origin_unlisted="$tmp/origin-unlisted.git"
git init -q --bare "$origin_unlisted"
work_unlisted="$tmp/bundle-unlisted"
make_repo "$work_unlisted"
bundle_dir "$work_unlisted"
printf 'not listed\n' >"$work_unlisted/docs/design/data/extra.json"
push_bundle "$work_unlisted" "$origin_unlisted" refs/heads/design-pack-data-unlisted
refuse_case unlisted "$origin_unlisted" refs/heads/design-pack-data-unlisted extra.json
[ ! -e "$tmp/refuse-unlisted/docs/design/data/extra.json" ] ||
  fail "SNAPDATA.2: an unlisted file was installed"

# A database-derived output page the manifest does not list is still refused by name.
origin_output_unlisted="$tmp/origin-output-unlisted.git"
git init -q --bare "$origin_output_unlisted"
work_output_unlisted="$tmp/bundle-output-unlisted"
make_repo "$work_output_unlisted"
bundle_dir "$work_output_unlisted"
printf '<html>not indexed</html>\n' >"$work_output_unlisted/docs/design/docs/output-extra.html"
push_bundle "$work_output_unlisted" "$origin_output_unlisted" refs/heads/design-pack-data-output-unlisted
refuse_case output-unlisted "$origin_output_unlisted" refs/heads/design-pack-data-output-unlisted output-extra.html
[ ! -e "$tmp/refuse-output-unlisted/docs/design/docs/output-extra.html" ] ||
  fail "SNAPDATA.2: an unlisted output page was installed"

# A file the manifest lists that is absent from the bundle.
origin_missing="$tmp/origin-missing.git"
git init -q --bare "$origin_missing"
work_missing="$tmp/bundle-missing"
make_repo "$work_missing"
bundle_dir "$work_missing"
rm "$work_missing/docs/design/data/msp.json"
push_bundle "$work_missing" "$origin_missing" refs/heads/design-pack-data-missing
refuse_case missing "$origin_missing" refs/heads/design-pack-data-missing msp.json
[ ! -e "$tmp/refuse-missing/docs/design/data/msp.json" ] ||
  fail "SNAPDATA.2: a missing file was installed"

# A ref that carries no docs/design/docs half at all: always refused, never a mixed pack.
origin_nodocs="$tmp/origin-nodocs.git"
git init -q --bare "$origin_nodocs"
work_nodocs="$tmp/bundle-nodocs"
make_repo "$work_nodocs"
bundle_dir "$work_nodocs"
rm -rf "$work_nodocs/docs/design/docs"
push_bundle "$work_nodocs" "$origin_nodocs" refs/heads/design-pack-data-nodocs
refuse_case nodocs "$origin_nodocs" refs/heads/design-pack-data-nodocs "docs/design/docs"

# A docs page that disagrees with its manifest entry.
origin_docsbad="$tmp/origin-docsbad.git"
git init -q --bare "$origin_docsbad"
work_docsbad="$tmp/bundle-docsbad"
make_repo "$work_docsbad"
bundle_dir "$work_docsbad"
printf 'tampered page\n' >"$work_docsbad/docs/design/docs/output-fresh.html"
push_bundle "$work_docsbad" "$origin_docsbad" refs/heads/design-pack-data-docsbad
refuse_case docsbad "$origin_docsbad" refs/heads/design-pack-data-docsbad output-fresh.html

echo "design_pack_data: a mismatched, unlisted, missing or docs-less bundle is refused by name (SNAPDATA.2, DOCS.2)"

# ── DPPIN.6 — a full-pack pin tag installs its manifest-listed files and ignores extra docs ───
origin_full="$tmp/origin-full.git"
git init -q --bare "$origin_full"
work_full="$tmp/bundle-full"
make_repo "$work_full"
bundle_dir "$work_full"
printf '<html>source-derived spec</html>\n' >"$work_full/docs/design/docs/SPEC.html"
push_bundle "$work_full" "$origin_full" refs/heads/design-pack-data-full
sandbox_full="$tmp/sandbox-full"
carried_sandbox "$sandbox_full" "$origin_full"
if ! (cd "$sandbox_full" && bash "$root/$installer" refs/heads/design-pack-data-full) >"$tmp/install-full.out" 2>&1; then
  cat "$tmp/install-full.out" >&2
  fail "DPPIN.6: the installer refused a full-pack bundle"
fi
cmp -s "$work_full/docs/design/data/snapshot.json" "$sandbox_full/docs/design/data/snapshot.json" ||
  fail "DPPIN.6: snapshot.json was not installed from the full-pack bundle"
cmp -s "$work_full/docs/design/docs/output-fresh.html" "$sandbox_full/docs/design/docs/output-fresh.html" ||
  fail "DPPIN.6: the listed docs page was not installed from the full-pack bundle"
[ ! -e "$sandbox_full/docs/design/docs/SPEC.html" ] ||
  fail "DPPIN.6: an unlisted source-derived docs page was installed"
echo "design_pack_data: a full-pack pin tag installs listed files and ignores extra source docs (DPPIN.6)"

# ── SNAPDATA.3 — no input: one build call, the previous half carried; the lease is the baseline's ─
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
wire_log="$tmp/wire.log"
run_wire() {
  : >"$wire_log"
  (cd "$wire" && WIRE_LOG="$wire_log" DESIGN_PACK_LIB_ONLY=1 \
    DESIGN_PACK_SH="$root/scripts/ci/design-pack.sh" bash -c 'source "$DESIGN_PACK_SH"; build_pack')
}
# The case controls its environment: the publisher step exports PACK_DATA_REF for the whole
# dispatch, so a bare call would inherit it and never observe the no-input path (SNAPDATA.5).
PACK_DATA_REF= run_wire
printf '%s\n' "build-design-pack" >"$tmp/wire.expected"
cmp -s "$tmp/wire.expected" "$wire_log" ||
  { cat "$wire_log" >&2; fail "SNAPDATA.3: the no-input materialisation is not the baseline build"; }

PACK_DATA_REF=refs/heads/design-pack-data run_wire
printf '%s\n' \
  "fetch-design-pack" \
  "install-design-pack-data refs/heads/design-pack-data" \
  "build-design-pack --no-fetch" >"$tmp/wire.expected"
cmp -s "$tmp/wire.expected" "$wire_log" ||
  { cat "$wire_log" >&2; fail "SNAPDATA.3: PACK_DATA_REF is not installed between the fetch and the build"; }

# The workflow side: the input is a dispatch's, the push/schedule default names the current
# bundle (#2964), and the lease/push site is the baseline's.
wf=.github/workflows/publish-pack.yml
grep -qF 'data_ref:' "$wf" || fail "SNAPDATA.3: the workflow carries no data_ref input"
grep -qF -- '--force-with-lease="refs/heads/design-pack-live:${current}"' "$wf" ||
  fail "SNAPDATA.3: the lease push site changed"
grep -qF 'git ls-remote origin refs/heads/design-pack-live' "$wf" ||
  fail "SNAPDATA.3: the lease read changed"
# SNAPDATA.6 — the 2026-12-17 live failure: push run 49984360776 carried the previous live
# ref's outputs.js from ee2a069 (1,624,592 bytes) against main's 2,203-row claims ledger and
# failed test_every_published_output_has_a_ledger_row; data_ref dispatch 49987423233 installed
# refs/heads/design-pack-data and passed. A push/schedule run must install the current
# design-pack-data bundle; a dispatch keeps its explicit input (empty still carries the
# previous half).
python3 -I - "$wf" <<'PY' || fail "SNAPDATA.6: the publisher push/schedule PACK_DATA_REF does not select the current bundle"
import re
import sys
from pathlib import Path

workflow = Path(sys.argv[1]).read_text(encoding="utf-8")
match = re.search(r"^\s*PACK_DATA_REF:\s*\$\{\{(.*)\}\}\s*$", workflow, re.M)
assert match, "SNAPDATA.6: the workflow carries no PACK_DATA_REF expression"
expr = match.group(1).strip()
TOKEN = re.compile(r"\s*(&&|\|\||==|!=|\(|\)|'[^']*'|[A-Za-z_][A-Za-z0-9_.-]*)")


def evaluate(expression: str, event: str, data_ref: str) -> object:
    tokens: list[str] = []
    pos = 0
    while pos < len(expression):
        token = TOKEN.match(expression, pos)
        assert token, f"SNAPDATA.6: unsupported token near {expression[pos:]!r}"
        tokens.append(token.group(1))
        pos = token.end()

    def truthy(value: object) -> bool:
        return value not in (False, None, "", 0)

    class Parser:
        def __init__(self) -> None:
            self.index = 0
            self.ctx = {"github.event_name": event, "inputs.data_ref": data_ref}

        def peek(self) -> str | None:
            return tokens[self.index] if self.index < len(tokens) else None

        def take(self) -> str:
            token = self.peek()
            assert token is not None, "SNAPDATA.6: unexpected end of expression"
            self.index += 1
            return token

        def parse(self) -> object:
            value = self.or_expr()
            assert self.peek() is None, f"SNAPDATA.6: trailing token {self.peek()!r}"
            return value

        def or_expr(self) -> object:
            left = self.and_expr()
            while self.peek() == "||":
                self.take()
                right = self.and_expr()
                left = left if truthy(left) else right
            return left

        def and_expr(self) -> object:
            left = self.compare()
            while self.peek() == "&&":
                self.take()
                right = self.compare()
                left = right if truthy(left) else left
            return left

        def compare(self) -> object:
            left = self.primary()
            if self.peek() in ("==", "!="):
                operator = self.take()
                right = self.primary()
                return (left == right) if operator == "==" else (left != right)
            return left

        def primary(self) -> object:
            token = self.take()
            if token == "(":
                value = self.or_expr()
                assert self.take() == ")", "SNAPDATA.6: missing closing parenthesis"
                return value
            if token.startswith("'") and token.endswith("'"):
                return token[1:-1]
            return self.ctx.get(token)

    return Parser().parse()


for event, data_ref, want in (
    ("push", "", "refs/heads/design-pack-data"),
    ("schedule", "", "refs/heads/design-pack-data"),
    ("workflow_dispatch", "", ""),
    ("workflow_dispatch", "refs/heads/design-pack-data", "refs/heads/design-pack-data"),
    ("workflow_dispatch", "other/ref", "other/ref"),
):
    got = evaluate(expr, event, data_ref)
    assert got == want, f"SNAPDATA.6: {event} data_ref={data_ref!r} gave {got!r}, want {want!r}"
# Mutation control: the pre-fix dispatch-only expression left push/schedule empty.
old = "github.event_name == 'workflow_dispatch' && inputs.data_ref || ''"
assert evaluate(old, "push", "") == "", "SNAPDATA.6: the mutation control did not reproduce the stale carry"
assert evaluate(old, "push", "") != evaluate(expr, "push", "")
PY
echo "design_pack_data: no input carries the previous half; the lease and push site are the baseline's (SNAPDATA.3)"

# ── SNAPDATA.4 — the producer runs without a homepage and names the operator commands ──────────
pub="$tmp/pub"
make_repo "$pub"
mkdir -p "$pub/docs/design/scripts" "$pub/docs/design/data" "$pub/scripts/ci" "$pub/docs/evidence"
cp "$root/docs/design/scripts/publish-data.sh" "$root/docs/design/scripts/push-pack-data.sh" \
  "$pub/docs/design/scripts/"
cp "$root/scripts/ci/check-pack-publication.py" "$root/scripts/ci/public_text.py" \
  "$root/scripts/ci/public-text-patterns.json" "$pub/scripts/ci/"
cp "$root/scripts/ci/check-public-cards.py" "$root/scripts/ci/check-public-approval-meta.py" \
  "$root/scripts/ci/check-public-replaced.py" "$root/scripts/ci/public_pack.py" \
  "$root/scripts/ci/public_replaced.py" "$pub/scripts/ci/"
mkdir -p "$pub/crates/store/src"
cp "$root/crates/store/src/public_card_types.txt" "$root/crates/store/src/public_reviewed_cards.txt" \
  "$root/crates/store/src/public_approval_meta.txt" "$root/crates/store/src/public_replaced.txt" \
  "$pub/crates/store/src/"
printf '# none\n' >"$pub/crates/store/src/public_reviewed_cards.txt"
printf 'tracked actions\n' >"$pub/docs/design/data/actions.json"
# A stub producer: test_rework_register.py proves the derivation; this scenario proves that the
# publish calls it with the fresh rows and pages and ships what it wrote.
mkdir -p "$pub/scripts"
cp "$root/scripts/rework_register.py" "$pub/scripts/rework_register.py"
cat >"$pub/scripts/derive_rework_register.py" <<'PY'
import json
import os
import sys
from pathlib import Path

sys.path.insert(0, str(Path(__file__).resolve().parent))
from rework_register import SCHEMA, content_digest, snapshot_identity

args = dict(zip(sys.argv[1::2], sys.argv[2::2]))
assert (Path(args["--snapshot"]) / "msp.json").is_file(), "the producer ran before the snapshot"
assert (Path(args["--outputs-dir"]) / "output-fixture.html").is_file(), "the pages are not passed"
register = {
    "schema": SCHEMA, **snapshot_identity(Path(args["--snapshot"])), "packages": [],
    "summary": {"packages": 0}, "audit": {"ran": True, "found": 0},
    "covers": {"projects": ["FIXTURE"]}, "derivation": {"inputs": "fresh", "note": os.environ.get("STUB_REGISTER_NOTE", "")},
}
register["derivation"]["content"] = content_digest(register)
Path(args["--out"]).write_text(json.dumps(register) + "\n")
PY
commit_all "$pub" "publish fixture"
git init -q --bare "$tmp/pub-origin.git"
git -C "$pub" remote add origin "$tmp/pub-origin.git"
git -C "$pub" -c core.hooksPath="$tmp/no-hooks" push -q origin "HEAD:refs/heads/main"
git -C "$pub" update-ref refs/remotes/origin/main HEAD

# A stub conveyor: the snapshot writes fixture data and the manifest-only pass rehashes them.
cat >"$tmp/conveyor-stub" <<'SH'
#!/usr/bin/env bash
set -euo pipefail
[ "${1:-}" = snapshot ] || { echo "stub conveyor: unsupported command: $*" >&2; exit 1; }
shift
manifest_only=0
out=""
outputs=""
while [ "$#" -gt 0 ]; do
  case "$1" in
    --manifest-only) manifest_only=1; shift ;;
    --out) out="$2"; shift 2 ;;
    --outputs-dir) outputs="$2"; shift 2 ;;
    --issues|--tenant|--git-sha|--database-url|--generated-at) shift 2 ;;
    *) echo "stub conveyor: unknown argument: $1" >&2; exit 2 ;;
  esac
done
[ -n "$out" ] || { echo "stub conveyor: no --out" >&2; exit 1; }
if [ "$manifest_only" = 0 ]; then
  printf '{"schema":"design-snapshot/v1","record":"fresh"}\n' >"$out/snapshot.json"
  printf '{"card_text_rule":"card-text/v1","card_types":[],"cards":[],"runs":[],"run_steps":[],"approvals":[],"approval_decisions":[],"people":[]}\n' >"$out/work.json"
  printf '{"incidents":[]}\n' >"$out/ops.json"
  printf '{"msp":"fresh","wbs_nodes":[],"demo_credits":[],"tranche_reviews":[]}\n' >"$out/msp.json"
  printf '{"projects":[{"key":"FIXTURE"}]}\n' >"$out/programme.json"
  printf '{"artifacts":[],"contracts":[],"board":[],"board_decisions":[]}\n' >"$out/architecture.json"
  printf '{"processes":[],"process_steps":[],"procedures":[],"prompts":[],"prompt_sections":[]}\n' >"$out/config.json"
  printf '{"documents":[],"governed_assets":[],"generated_at":"2026-12-11T00:00:00Z"}\n' >"$out/artefacts.json"
  printf '{"projects":[],"unassigned":[]}\n' >"$out/register.json"
  python3 -I - "$out" <<'PY'
import json
import sys
from pathlib import Path

out = Path(sys.argv[1])
sections = {
    name: json.loads((out / f"{name}.json").read_text(encoding="utf-8"))
    for name in ("work", "ops", "msp", "programme", "architecture", "config", "artefacts", "register")
}
(out / "snapshot.js").write_text(
    "window.CONVEYOR_SNAPSHOT = " + json.dumps(sections) + ";\n", encoding="utf-8"
)
PY
  if [ -n "$outputs" ]; then
    mkdir -p "$outputs"
    printf '<html>fixture page</html>\n' >"$outputs/output-fixture.html"
    printf 'window.CONVEYOR_OUTPUTS = {"outputs": []};\n' >"$outputs/outputs.js"
  fi
fi
exec python3 -I - "$out" "$outputs" "$manifest_only" <<'PY'
import hashlib
import json
import sys
from pathlib import Path

data = Path(sys.argv[1])
docs = Path(sys.argv[2]) if sys.argv[2] else None
manifest_only = sys.argv[3] == "1"


def entry(path: str, raw: bytes) -> dict:
    return {
        "path": path,
        "sha256": hashlib.sha256(raw).hexdigest(),
        "bytes": len(raw),
        "records": 0,
    }


files = []
if manifest_only:
    # The real --manifest-only rehashes the tree: every data file now present (the tracked inputs
    # were copied in after the snapshot) plus the docs pages the manifest already names, resolved
    # relative to --out. It must not drop the docs half.
    for path in sorted(data.rglob("*")):
        if path.is_dir() or path.name == "manifest.json":
            continue
        files.append(entry(path.relative_to(data).as_posix(), path.read_bytes()))
    old = json.loads((data / "manifest.json").read_text(encoding="utf-8"))
    for row in old["files"]:
        if ".." in row["path"]:
            files.append(entry(row["path"], (data / row["path"]).resolve().read_bytes()))
else:
    for path in sorted(data.rglob("*")):
        if path.is_dir() or path.name == "manifest.json":
            continue
        files.append(entry(path.relative_to(data).as_posix(), path.read_bytes()))
    if docs is not None and docs.is_dir():
        for path in sorted(docs.rglob("*")):
            if path.is_file():
                files.append(
                    entry("../docs/" + path.relative_to(docs).as_posix(), path.read_bytes())
                )
manifest = {
    "schema": "design-snapshot/v1",
    "tenant": "nonagentic",
    "generated_at": "2026-12-11T00:00:00Z",
    "publication_rule": {"id": "card-origin", "version": 1},
    "git_sha": "0123456789abcdef0123456789abcdef01234567",
    "files": files,
}
(data / "manifest.json").write_text(
    json.dumps(manifest, indent=2, sort_keys=True) + "\n", encoding="utf-8"
)
PY
SH
chmod +x "$tmp/conveyor-stub"

# The published pack and the accepted reference that the new bundle is compared with (#4737).
live="$tmp/pub-live"
mkdir -p "$live/docs/design/data" "$live/docs/design/docs"
"$tmp/conveyor-stub" snapshot --out "$live/docs/design/data" --outputs-dir "$live/docs/design/docs"
# It has a register with six packages that the fresh one has not any more.
python3 -I - "$live/docs/design/data/rework.json" <<'PY'
import json
import sys

packages = [{"key": f"rule:{n}", "title": f"Package {n}"} for n in range(6)]
open(sys.argv[1], "w", encoding="utf-8").write(
    json.dumps({"schema": "conveyor-rework/v1", "packages": packages}) + "\n"
)
PY
"$tmp/conveyor-stub" snapshot --manifest-only --out "$live/docs/design/data"
git -C "$live" init -q
commit_all "$live" "live"
live_commit="$(git -C "$live" rev-parse HEAD)"
live_tag="refs/tags/design-pack-data-at/$live_commit"
git -C "$live" -c core.hooksPath="$tmp/no-hooks" push -q "$tmp/pub-origin.git" \
  "HEAD:refs/heads/design-pack-live" "HEAD:$live_tag"
printf '{"commit":"%s","manifest_sha256":"%s","ref":"%s"}\n' "$live_commit" \
  "$(python3 -I -c 'import hashlib,sys;print(hashlib.sha256(open(sys.argv[1],"rb").read()).hexdigest())' \
    "$live/docs/design/data/manifest.json")" "$live_tag" \
  >"$pub/docs/evidence/pack-publication-reference.json"
commit_all "$pub" "the accepted reference"
git -C "$pub" -c core.hooksPath="$tmp/no-hooks" push -q origin "HEAD:refs/heads/main"
git -C "$pub" update-ref refs/remotes/origin/main HEAD
printf '# salt: %s\nQuillon Verbeke\n' "$(printf '5a%.0s' $(seq 32))" >"$tmp/pub-names"
export PUBLIC_PACK_NAMES_FILE="$tmp/pub-names"

# The check reads the register: a private name that is only there stops both modes before a write.
mkdir -p "$tmp/a-homepage/design"
for mode in --data-only ""; do
  rc=0
  named_out="$(cd "$pub" && STUB_REGISTER_NOTE="Quillon Verbeke" CONVEYOR_BIN="$tmp/conveyor-stub" \
    HOMEPAGE="$tmp/a-homepage" BUNDLE_DIR="$tmp/named-bundle" \
    bash "$pub/docs/design/scripts/publish-data.sh" ${mode:+"$mode"} 2>&1)" || rc=$?
  { [ "$rc" -ne 0 ] && printf '%s\n' "$named_out" | grep -q 'hit(s): private name'; } ||
    { printf '%s\n' "$named_out" >&2; fail "SNAPDATA.4: ${mode:-the full mode} did not scan the register"; }
  [ ! -e "$tmp/named-bundle" ] || fail "SNAPDATA.4: a stopped publish wrote a bundle"
done

# Six packages left, so the check stops. The bundle stays, a verdict on main names it, and the
# publish goes on with exactly that bundle; a resumed bundle is checked in full.
rc=0
stop_out="$(cd "$pub" && CONVEYOR_BIN="$tmp/conveyor-stub" HOMEPAGE="$tmp/no-homepage" \
  BUNDLE_DIR="$tmp/pub-bundle" bash "$pub/docs/design/scripts/publish-data.sh" --data-only 2>&1)" || rc=$?
{ [ "$rc" -eq 1 ] && printf '%s\n' "$stop_out" | grep -q '^STOP the loss reaches'; } ||
  { printf '%s\n' "$stop_out" >&2; fail "SNAPDATA.7: the loss of six packages did not stop the publish"; }
[ ! -e "$tmp/pub-bundle" ] || fail "SNAPDATA.7: a stopped publish wrote its bundle"
stopped_bundle="$(printf '%s\n' "$stop_out" | sed -nE 's/^publish-data: when a verdict .* --resume (.*)$/\1/p')"
[ -f "$stopped_bundle/data/manifest.json" ] || fail "SNAPDATA.7: the stopped bundle was not kept"
resume_bundle() {
  (cd "$pub" && CONVEYOR_BIN=/usr/bin/false HOMEPAGE="$tmp/no-homepage" BUNDLE_DIR="$tmp/pub-bundle" \
    bash "$pub/docs/design/scripts/publish-data.sh" --resume "$stopped_bundle" 2>&1)
}
resume_bundle >/dev/null && fail "SNAPDATA.7: a resumed bundle passed without a verdict"
python3 -I - "$stopped_bundle" "$pub/docs/evidence/pack-publication-verdicts.json" <<'PY'
import collections
import hashlib
import json
import sys
from pathlib import Path

bundle = Path(sys.argv[1])
lost = {"published": collections.Counter(), "reference": collections.Counter()}
for line in (bundle.parent / "private-report.txt").read_text(encoding="utf-8").splitlines():
    what, *rest = line.split(" | ")
    if what == "lost":
        lost[rest[0]][rest[1]] += 1
assert lost["published"]["rework.json.packages[].title"] == 6, lost
manifest = hashlib.sha256((bundle / "data/manifest.json").read_bytes()).hexdigest()
verdict = {"manifest_sha256": manifest, "date": "2027-01-02", "reader_role": "fixture",
           "independence": "fixture", "lost": lost}
Path(sys.argv[2]).write_text(json.dumps({"verdicts": [verdict]}) + "\n", encoding="utf-8")
PY
commit_all "$pub" "the verdict"
git -C "$pub" -c core.hooksPath="$tmp/no-hooks" push -q origin "HEAD:refs/heads/main"
git -C "$pub" update-ref refs/remotes/origin/main HEAD
rc=0
pub_out="$(resume_bundle)" || rc=$?
echo "design_pack_data: a stopped bundle is kept, and goes on after a verdict on main (SNAPDATA.7)"
[ "$rc" -eq 0 ] || { printf '%s\n' "$pub_out" >&2; fail "SNAPDATA.4: --data-only exited $rc"; }
printf '%s\n' "$pub_out" | grep -qi 'no homepage' &&
  fail "SNAPDATA.4: --data-only asked for a homepage"
built_commit="$(printf '%s\n' "$pub_out" |
  sed -nE 's#^.*/docs/design/scripts/push-pack-data\.sh ([0-9a-f]{40})$#\1#p')"
[ -n "$built_commit" ] || fail "SNAPDATA.4: the push step was not printed"
push_out="$(cd "$pub" && bash docs/design/scripts/push-pack-data.sh "$built_commit" 2>&1)" && {
  printf '%s\n' "$push_out" >&2
  fail "SNAPDATA.4: the push step did not wait for a person to read the newly replaced rows"
} || true
# One verdict names one manifest, so it must be for the first check and for the push.
checked_manifest() { printf '%s\n' "$1" | sed -nE 's/^pack-publication: manifest_sha256 ([0-9a-f]{64})$/\1/p' | head -1; }
[ -n "$(checked_manifest "$pub_out")" ] && [ "$(checked_manifest "$pub_out")" = "$(checked_manifest "$push_out")" ] ||
  fail "SNAPDATA.4: the publish and the push checked two manifests"
newly="$(printf '%s\n' "$push_out" | sed -nE 's/^  (Newly-Replaced: .*)$/\1/p' | head -1)"
[ -n "$newly" ] || { printf '%s\n' "$push_out" >&2; fail "SNAPDATA.4: no Newly-Replaced line was printed"; }
push_out="$(cd "$pub" && bash docs/design/scripts/push-pack-data.sh "$built_commit" "$newly" 2>&1)" ||
  { printf '%s\n' "$push_out" >&2; fail "SNAPDATA.4: the push step refused the bundle"; }
printf '%s\n' "$push_out" |
  grep -qF 'gh workflow run publish-pack.yml -R nonagenticai/conveyor --ref main -f data_ref=refs/heads/design-pack-data' ||
  fail "SNAPDATA.4: the dispatch command carrying the bundle ref was not printed"
bundle_commit="$(git -C "$tmp/pub-origin.git" rev-parse --verify --quiet refs/heads/design-pack-data)" ||
  fail "SNAPDATA.4: the staging ref was not pushed"
printf '%s\n' "$push_out" | grep -qF "\"bundle_commit\": \"$bundle_commit\"" ||
  fail "SNAPDATA.4: the pin does not name the pushed commit"
git -C "$pub" cat-file -e "$bundle_commit:docs/design/data/snapshot.json" ||
  fail "SNAPDATA.4: the pushed bundle commit does not carry snapshot.json"
git -C "$pub" cat-file -p "$bundle_commit:docs/design/data/snapshot.json" |
  cmp -s - "$tmp/pub-bundle/docs/design/data/snapshot.json" ||
  fail "SNAPDATA.4: the pushed bundle commit does not carry the generated bytes"
git -C "$pub" cat-file -e "$bundle_commit:docs/design/docs/output-fixture.html" ||
  fail "DOCS.1: the pushed bundle commit does not carry the generated docs page"
git -C "$pub" cat-file -p "$bundle_commit:docs/design/docs/output-fixture.html" |
  cmp -s - "$tmp/pub-bundle/docs/design/docs/output-fixture.html" ||
  fail "DOCS.1: the pushed bundle commit does not carry the generated page bytes"
[ ! -e "$pub/docs/design/data/snapshot.json" ] ||
  fail "SNAPDATA.4: --data-only wrote the checkout's data dir instead of a bundle"
python3 -I - "$tmp/pub-bundle/docs/design/data/manifest.json" <<'PY'
import hashlib
import json
import sys
from pathlib import Path

manifest = json.loads(open(sys.argv[1], encoding="utf-8").read())
paths = {entry["path"] for entry in manifest["files"]}
for path in (
    "snapshot.json",
    "msp.json",
    "actions.json",
    "rework.json",
    "../docs/output-fixture.html",
):
    assert path in paths, f"the bundle manifest does not name {path}"
data = Path(sys.argv[1]).parent
for entry in manifest["files"]:
    raw = (data / entry["path"]).read_bytes()
    assert hashlib.sha256(raw).hexdigest() == entry["sha256"], entry["path"]
register = json.loads((data / "rework.json").read_text(encoding="utf-8"))
assert register["derivation"]["inputs"] == "fresh", "the bundle ships another register"
PY
echo "design_pack_data: --data-only runs without a homepage; the push step pushes the bundle and prints the dispatch (SNAPDATA.4)"
echo "design_pack_data: --data-only stages data and docs from one snapshot, homepage-free (DOCS.1)"

# The register's own fixtures run here, so that CI runs them wherever it runs this harness.
python3 -I "$root/scripts/ci/tests/test_rework_register.py"

echo "design_pack_data: all scenarios passed"
