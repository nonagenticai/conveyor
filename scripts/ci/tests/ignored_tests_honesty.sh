#!/usr/bin/env bash
# ignored_tests_honesty.sh — the ignored-test gate is honest in both directions.
#
# @verify=IGNOREDTESTS.1 the current tree is reported: 36 occurrences in 13 files, 29 real
#   #[ignore] attributes (declared with owners; proof_bridge_witnesses.rs and search_eval.rs made
#   explicit) and 7 doc-comment prose mentions, with no unreferenced ignore. The three T13 wire
#   tests (#3133) run un-ignored against a real S3 endpoint, so the corpus is 3 attributes and
#   5 occurrences smaller than main.
# @verify=IGNOREDTESTS.2 a new unreferenced ignore fails the gate; an ignore carrying a linked
#   issue reference passes; and an ignore declared by marker in the registry passes.
#
# Static and offline: reads the repository's Rust sources and a temp fixture tree, compiles nothing.
set -uo pipefail

ROOT="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
cd "$ROOT" || exit 1

want="${1:-all}"
case "$want" in
  all|IGNOREDTESTS.1|IGNOREDTESTS.2) ;;
  *)
    echo "usage: ignored_tests_honesty.sh [IGNOREDTESTS.1|IGNOREDTESTS.2]" >&2
    exit 2
    ;;
esac

fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }
runs() { [ "$want" = "all" ] || [ "$want" = "$1" ]; }

TMP="$(mktemp -d "${TMPDIR:-/tmp}/ignored-tests-honesty.XXXXXX")"
trap 'rm -rf "$TMP"' EXIT

write_fixture() { # file body
  mkdir -p "$(dirname "$1")"
  cat > "$1"
}

if runs IGNOREDTESTS.1; then
  out="$(python3 -I scripts/ci/check-ignored-tests.py 2>&1)"
  rc=$?
  if [ "$rc" -ne 0 ]; then
    bad "IGNOREDTESTS.1 check-ignored-tests.py exited $rc: $(printf '%s' "$out" | tail -3)"
  elif ! printf '%s' "$out" | grep -q '36 occurrence(s) in 13 file(s)'; then
    bad "IGNOREDTESTS.1 the current corpus is not reported as 36 occurrences in 13 files"
  elif ! printf '%s' "$out" | grep -qF '29 #[ignore] attribute(s)'; then
    bad "IGNOREDTESTS.1 the current corpus does not report 29 real #[ignore] attributes"
  elif ! printf '%s' "$out" | grep -q '7 prose mention(s)'; then
    bad "IGNOREDTESTS.1 the current corpus does not report 7 prose mentions"
  elif ! printf '%s' "$out" | grep -q 'explicit ignores'; then
    bad "IGNOREDTESTS.1 the explicit-ignore section is absent"
  elif ! printf '%s' "$out" | grep -q 'proof_bridge_witnesses.rs \[actions\] 12 attribute(s)'; then
    bad "IGNOREDTESTS.1 proof_bridge_witnesses.rs is not explicit with 12 attributes"
  elif ! printf '%s' "$out" | grep -q 'search_eval.rs \[api\] 1 attribute(s)'; then
    bad "IGNOREDTESTS.1 search_eval.rs is not explicit with 1 attribute"
  elif ! printf '%s' "$out" | grep -q 'proof_bridge_witnesses.rs \[actions\] attributes=12'; then
    bad "IGNOREDTESTS.1 proof_bridge_witnesses.rs owner/attributes not reported"
  elif printf '%s' "$out" | grep -q 'FAIL:'; then
    bad "IGNOREDTESTS.1 check-ignored-tests.py reported a failure on the current tree"
  else
    ok "IGNOREDTESTS.1 the 36 occurrences in 13 files are reported with owners; the 29 declared attributes (including explicit proof_bridge_witnesses.rs 12 and search_eval.rs 1) pass and 7 prose mentions are separated"
  fi
fi

if runs IGNOREDTESTS.2; then
  mkdir -p "$TMP/repo/crates/x/tests"
  cat > "$TMP/repo/crates/x/tests/a.rs" <<'RS'
#[test]
#[ignore = "needs a live service"]
fn unreferenced_ignore() {}

#[test]
#[ignore = "tracked by #1234 until the service lands"]
fn referenced_ignore() {}

// A doc comment mentioning #[ignore] is prose, never a test attribute.
RS
  out="$(python3 -I scripts/ci/check-ignored-tests.py --root "$TMP/repo" --no-registry 2>&1)"
  rc=$?
  if [ "$rc" -ne 1 ] \
     || ! printf '%s' "$out" | grep -q 'FAIL: crates/x/tests/a.rs:2 unreferenced_ignore'; \
     then
    bad "IGNOREDTESTS.2 the unreferenced fixture ignore did not fail (rc=$rc): $out"
  elif printf '%s' "$out" | grep -q 'FAIL: crates/x/tests/a.rs:6'; then
    bad "IGNOREDTESTS.2 the referenced fixture ignore was refused: $out"
  else
    # Remove the unreferenced test: the referenced one alone passes.
    cat > "$TMP/repo/crates/x/tests/a.rs" <<'RS'
#[test]
#[ignore = "tracked by #1234 until the service lands"]
fn referenced_ignore() {}

// A doc comment mentioning #[ignore] is prose, never a test attribute.
RS
    out_ok="$(python3 -I scripts/ci/check-ignored-tests.py --root "$TMP/repo" --no-registry 2>&1)"
    rc_ok=$?
    if [ "$rc_ok" -ne 0 ] \
       || ! printf '%s' "$out_ok" | grep -q '1 referenced, 0 unreferenced' \
       || ! printf '%s' "$out_ok" | grep -qF '1 #[ignore] attribute(s)'; then
      bad "IGNOREDTESTS.2 the referenced-only fixture did not pass (rc=$rc_ok): $out_ok"
    else
      # An unreferenced ignore declared by marker in a registry passes.
      cat > "$TMP/repo/crates/x/tests/a.rs" <<'RS'
#[test]
#[ignore = "needs a live service"]
fn unreferenced_ignore() {}
RS
      cat > "$TMP/registry.json" <<'JSON'
{
  "schema": "ignored-tests-registry/v1",
  "owners": {"crates/x": "x"},
  "declared": [
    {
      "file": "crates/x/tests/a.rs",
      "owner": "x",
      "marker": "ignored-tests:x-fixture",
      "explicit": false,
      "disposition": "declared fixture",
      "tests": ["unreferenced_ignore"]
    }
  ]
}
JSON
      out_decl="$(python3 -I scripts/ci/check-ignored-tests.py --root "$TMP/repo" --registry "$TMP/registry.json" 2>&1)"
      rc_decl=$?
      if [ "$rc_decl" -ne 0 ] \
         || ! printf '%s' "$out_decl" | grep -q 'unreferenced_ignore: declared' \
         || ! printf '%s' "$out_decl" | grep -q 'marker=ignored-tests:x-fixture'; then
        bad "IGNOREDTESTS.2 the declared-marker fixture did not pass (rc=$rc_decl): $out_decl"
      else
        mkdir -p "$TMP/repo2/crates/x/tests"
        cat > "$TMP/repo2/crates/x/tests/a.rs" <<'RS'
#[test]
#[ignore = "ignored-tests: not-declared"]
fn inline_marker_only() {}
RS
        out_inline="$(python3 -I scripts/ci/check-ignored-tests.py --root "$TMP/repo2" --no-registry 2>&1)"
        rc_inline=$?
        cat > "$TMP/repo2/crates/x/tests/a.rs" <<'RS'
// #1234 unrelated note
#[test]
#[ignore = "needs live service"]
fn adjacent_only() {}
RS
        out_adjacent="$(python3 -I scripts/ci/check-ignored-tests.py --root "$TMP/repo2" --no-registry 2>&1)"
        rc_adjacent=$?
        cat > "$TMP/repo2/crates/x/tests/a.rs" <<'RS'
#[test]
#[ ignore = "spaced"]
fn spaced_ignore() {}

#[test]
#[cfg_attr(feature = "x", ignore)]
fn cfg_attr_ignore() {}

/*
#[ignore]
*/
fn block_comment_only() {}
RS
        out_shapes="$(python3 -I scripts/ci/check-ignored-tests.py --root "$TMP/repo2" --no-registry 2>&1)"
        rc_shapes=$?
        if [ "$rc_inline" -ne 1 ] \
           || ! printf '%s' "$out_inline" | grep -q 'FAIL: crates/x/tests/a.rs:2 inline_marker_only'; then
          bad "IGNOREDTESTS.2 an inline ignored-tests: token bypassed the registry (rc=$rc_inline): $out_inline"
        elif [ "$rc_adjacent" -ne 1 ] \
             || ! printf '%s' "$out_adjacent" | grep -q 'FAIL: crates/x/tests/a.rs:3 adjacent_only'; then
          bad "IGNOREDTESTS.2 an adjacent unrelated #1234 comment satisfied the reference (rc=$rc_adjacent): $out_adjacent"
        elif [ "$rc_shapes" -ne 1 ] \
             || ! printf '%s' "$out_shapes" | grep -qF '2 #[ignore] attribute(s)' \
             || ! printf '%s' "$out_shapes" | grep -q '1 prose mention(s)' \
             || ! printf '%s' "$out_shapes" | grep -q 'FAIL: crates/x/tests/a.rs:2 spaced_ignore' \
             || ! printf '%s' "$out_shapes" | grep -q 'FAIL: crates/x/tests/a.rs:6 cfg_attr_ignore' \
             || printf '%s' "$out_shapes" | grep -q 'block_comment_only'; then
          bad "IGNOREDTESTS.2 spaced/cfg_attr ignores or block-comment prose were mis-scanned (rc=$rc_shapes): $out_shapes"
        else
          ok "IGNOREDTESTS.2 an unreferenced ignore fails, a #issue-referenced ignore passes, a registry-declared marker passes, an inline token or adjacent unrelated #1234 does not, and spaced/cfg_attr ignores are detected while block comments stay prose"
        fi
      fi
    fi
  fi
fi

exit "$fail"
