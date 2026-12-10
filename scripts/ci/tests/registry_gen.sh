#!/usr/bin/env bash
# #1473 — the four registry mirrors are generated from the one registry source.
#
# @verify=registry-gen.1 — a mirror naming an action absent from the registry source is refused,
#   and the refusal names the mirror and the action.
# @verify=registry-gen.2 — the write mode reproduces every committed mirror byte-for-byte and a
#   second write changes nothing.
# @verify=registry-gen.3 — a new registration (an attribute action and a manual external
#   submission) reaches every mirror with no hand edit, and the check then passes.
# @verify=count-derived.2 — the mirror counts are read from the written tree, so one new action
#   regenerates length, internal/external, the API count and the dump with no literal bump.
#
# The scratch trees come from `git archive HEAD`; nothing in the working tree is written.
# Run: bash scripts/ci/tests/registry_gen.sh [drift-refusal|write-equality|one-registration]
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

script=scripts/check-registry-invariants.py
tmp="$(mktemp -d "${TMPDIR:-/tmp}/registry-gen.XXXXXX")"
trap 'rm -rf "$tmp"' EXIT

pass=0
fail=0
chk() {
  if [ "$2" = "$3" ]; then
    pass=$((pass + 1))
    echo "ok: $1"
  else
    fail=$((fail + 1))
    echo "FAIL: $1 (want='$3' got='$2')"
  fi
}

files=(
  crates/actions/tests/registry.rs
  crates/api/src/lib.rs
  crates/actions/tests/parity_http_mcp.rs
  docs/design/data/actions.json
)

make_tree() {
  local dir="$1"
  mkdir -p "$dir"
  git archive HEAD -- crates/actions/src "${files[@]}" | tar -x -C "$dir"
}

check_rc() {
  if python3 -I "$script" --root "$1" --check > "$tmp/check.out" 2>&1; then echo 0; else echo $?; fi
}

write_rc() {
  if python3 -I "$script" --root "$1" --write > "$tmp/write.out" 2>&1; then echo 0; else echo $?; fi
}

# The written mirrors' own numbers: length, internal, external, the API count, the dump count,
# and whether all four agree. The fixture pins no count, so a new action at any total passes.
registry_state() {
  python3 -I - "$1" <<'PY'
import json
import pathlib
import re
import sys

root = pathlib.Path(sys.argv[1])
registry = (root / "crates/actions/tests/registry.rs").read_text()
length = int(re.search(r"const EXPECTED: \[&str; (\d+)\]", registry).group(1))
internal, external = map(
    int, re.search(r"assert_eq!\(\(internal, external\), \((\d+), (\d+)\)", registry).groups()
)
api = int(
    re.search(
        r"assert_eq!\(\s*registry\.len\(\),\s*(\d+)",
        (root / "crates/api/src/lib.rs").read_text(),
    ).group(1)
)
dump = len(json.loads((root / "docs/design/data/actions.json").read_text())["actions"])
agrees = internal + external == length == api == dump
print(length, internal, external, api, dump, "consistent" if agrees else "INCONSISTENT")
PY
}

# ── registry-gen.1: a mirror naming an action the source does not register is refused ─────────
drift_refusal() {
  local tree="$tmp/drift"
  make_tree "$tree"
  chk "a clean scratch tree checks clean" "$(check_rc "$tree")" "0"

  api_before=$(python3 -I -c 'import re,sys; print(re.findall(r"assert_eq!\(\s*registry\.len\(\),\s*(\d+)", open(sys.argv[1]).read())[0])' "$tree/crates/api/src/lib.rs")
  chk "the API count is readable before the drift" "$([ -n "$api_before" ] && echo yes || echo no)" "yes"

  python3 -I - "$tree" <<'PY'
import json
import pathlib
import re
import sys

root = pathlib.Path(sys.argv[1])

p = root / "crates/actions/tests/registry.rs"
text = p.read_text()
assert '    "me.get",\n' in text
p.write_text(text.replace('    "me.get",\n', "", 1))

p = root / "crates/api/src/lib.rs"
text = p.read_text()
text, changed = re.subn(
    r"(assert_eq!\(\s*registry\.len\(\),\s*)(\d+)",
    lambda m: m.group(1) + str(int(m.group(2)) - 1),
    text,
    count=1,
)
assert changed == 1
p.write_text(text)

p = root / "crates/actions/tests/parity_http_mcp.rs"
text = p.read_text()
assert 'plain("tenants.get"' in text
p.write_text(text.replace('plain("tenants.get"', '// plain("tenants.get"', 1))

p = root / "docs/design/data/actions.json"
doc = json.loads(p.read_text())
doc["actions"].remove("actions.list")
p.write_text(json.dumps(doc, indent=2) + "\n")
PY

  cp -R "$tree" "$tmp/drift-before"
  chk "a drifted scratch tree is refused" "$(check_rc "$tree")" "1"
  chk "EXPECTED names the missing action" \
    "$(grep -c 'EXPECTED is missing action "me.get"' "$tmp/check.out")" "1"
  chk "the API count names its stale literal" \
    "$(grep -c "registry.len() literal is $((api_before - 1))" "$tmp/check.out")" "1"
  chk "the parity check names the missing sample" \
    "$(grep -c 'missing sample for action "tenants.get"' "$tmp/check.out")" "1"
  chk "the dump check names the missing action" \
    "$(grep -c 'actions.json: missing action "actions.list"' "$tmp/check.out")" "1"
  if diff -r "$tree" "$tmp/drift-before" > /dev/null 2>&1; then unchanged=clean; else unchanged=dirty; fi
  chk "the check wrote nothing" "$unchanged" "clean"
}

# ── registry-gen.2: the write mode reproduces the committed mirrors, idempotently ─────────────
write_equality() {
  local tree="$tmp/write"
  local f
  make_tree "$tree"
  chk "the write exits 0" "$(write_rc "$tree")" "0"
  for f in "${files[@]}"; do
    if cmp -s "$tree/$f" "$f"; then same=equal; else same=different; fi
    chk "the write reproduces $f" "$same" "equal"
  done

  mkdir -p "$tmp/write-first"
  for f in "${files[@]}"; do cp "$tree/$f" "$tmp/write-first/$(basename "$f")"; done
  chk "a second write exits 0" "$(write_rc "$tree")" "0"
  for f in "${files[@]}"; do
    if cmp -s "$tree/$f" "$tmp/write-first/$(basename "$f")"; then same=same; else same=changed; fi
    chk "a second write is idempotent for $f" "$same" "same"
  done
  chk "the written tree checks clean" "$(check_rc "$tree")" "0"
}

# ── registry-gen.3: one registration reaches every mirror without a hand edit ─────────────────
one_registration() {
  local tree="$tmp/one"
  make_tree "$tree"
  cat > "$tree/crates/actions/src/generated_probe.rs" <<'RS'
#[crate::action(name = "fixtures.generated_probe", version = 1, kind = "internal")]
async fn fixtures_generated_probe() {}
RS

  chk "a new attribute action is refused before the write" "$(check_rc "$tree")" "1"
  chk "the refusal names it in EXPECTED" \
    "$(grep -c 'registry.rs: EXPECTED is missing action "fixtures.generated_probe"' "$tmp/check.out")" "1"
  chk "the refusal names it in the parity samples" \
    "$(grep -c 'parity_http_mcp.rs: missing sample for action "fixtures.generated_probe"' "$tmp/check.out")" "1"
  chk "the refusal names it in the dump" \
    "$(grep -c 'actions.json: missing action "fixtures.generated_probe"' "$tmp/check.out")" "1"

  read -r base_n base_i base_e base_api base_dump base_ok <<<"$(registry_state "$tree")"

  chk "the attribute write exits 0" "$(write_rc "$tree")" "0"
  read -r attr_n attr_i attr_e attr_api attr_dump attr_ok <<<"$(registry_state "$tree")"
  chk "the written mirrors agree with one another" "$attr_ok" "consistent"
  # @verify=registry-gen-labels-truthful
  chk "one internal action moves the length and the internal count by one" \
    "$([ "$attr_n" -eq $((base_n + 1)) ] && [ "$attr_i" -eq $((base_i + 1)) ] && [ "$attr_e" -eq "$base_e" ] && echo moved || echo stale)" \
    "moved"
  chk "the new action reaches EXPECTED" \
    "$(grep -c '"fixtures.generated_probe"' "$tree/crates/actions/tests/registry.rs")" "1"
  chk "the parity file carries the generated sample" \
    "$(grep -c 'plain("fixtures.generated_probe"' "$tree/crates/actions/tests/parity_http_mcp.rs")" "1"
  chk "the new action reaches the dump" \
    "$(grep -c '"fixtures.generated_probe"' "$tree/docs/design/data/actions.json")" "1"
  chk "the attribute-written tree checks clean" "$(check_rc "$tree")" "0"

  cat >> "$tree/crates/actions/src/generated_probe.rs" <<'RS'

const GENERATED_EXTERNAL: &str = "fixtures.generated_external";
fn generated_external() -> ActionSpec {
    ActionSpec {
        name: Cow::Borrowed(GENERATED_EXTERNAL),
        version: 1,
        kind: ActionKind::External,
    }
}
inventory::submit! { ActionRegistration::new(generated_external) }
RS

  chk "a manual registration is refused before the write" "$(check_rc "$tree")" "1"
  chk "the manual write exits 0" "$(write_rc "$tree")" "0"
  read -r man_n man_i man_e man_api man_dump man_ok <<<"$(registry_state "$tree")"
  chk "the manual write keeps the mirrors in agreement" "$man_ok" "consistent"
  chk "one external action moves the length and the external count by one" \
    "$([ "$man_n" -eq $((attr_n + 1)) ] && [ "$man_e" -eq $((attr_e + 1)) ] && [ "$man_i" -eq "$attr_i" ] && echo moved || echo stale)" \
    "moved"
  chk "the manual action reaches EXPECTED" \
    "$(grep -c '"fixtures.generated_external"' "$tree/crates/actions/tests/registry.rs")" "1"
  chk "the manual action reaches the dump" \
    "$(grep -c '"fixtures.generated_external"' "$tree/docs/design/data/actions.json")" "1"
  chk "the manual-written tree checks clean" "$(check_rc "$tree")" "0"
}

case "${1:-all}" in
  all)
    drift_refusal
    write_equality
    one_registration
    ;;
  drift-refusal) drift_refusal ;;
  write-equality) write_equality ;;
  one-registration) one_registration ;;
  *)
    echo "usage: registry_gen.sh [drift-refusal|write-equality|one-registration]" >&2
    exit 2
    ;;
esac

echo "registry_gen: passed=$pass failed=$fail"
[ "$fail" -eq 0 ]
