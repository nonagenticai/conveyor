#!/usr/bin/env bash
# The document renderer must not delete what the live publish installed.
#
# `build-docs.py` replaces `docs/design/docs` wholesale. The live publish (`publish-data.sh` §3e)
# and the pack publish (`publish-standards.sh`) install `outputs.js`, `output-*.html` and
# `standards/` there. Measured twice: #515/#516 restored the T16 pages by hand, and #723 left the
# null placeholder over the published index — which moved the conformance audit's gap register and
# redded main's design-pack (run 45577495051).
#
# Proven here, without pandoc (a stub renders the fragment):
#   1. a published index, page and standards tree survive a regeneration byte-identically, while
#      the document pages and index are still written;
#   2. a clean checkout with no index still gets the null placeholder, and check-outputs parses it.
#
# @verify=GATEFIX.11.1 parallel render output is byte-identical to serial and failures keep deterministic source order
#
# Run: bash scripts/ci/tests/build_docs_preserve.sh [GATEFIX.11.1]
set -euo pipefail

for arg in "$@"; do
  case "$arg" in
    GATEFIX.11.1) ;;
    *) echo "build_docs_preserve: unknown argument: $arg" >&2; exit 2 ;;
  esac
done

repo="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
tmp="$(mktemp -d)"
trap 'rm -rf "$tmp"' EXIT

plant() { # $1 = root
  local root="$1"
  mkdir -p "$root/docs/design/scripts" "$root/docs/design/docs" "$root/docs/plans" "$root/bin" \
    "$root/scripts"
  cp "$repo/docs/design/scripts/build-docs.py" "$root/docs/design/scripts/build-docs.py"
  cp "$repo/docs/design/scripts/doc-template.html" "$root/docs/design/scripts/doc-template.html"
  # build-docs.py imports the shared redaction rules from scripts/private_refs.py.
  cp "$repo/scripts/private_refs.py" "$root/scripts/private_refs.py"
  printf '# Fixture plan\n\nA source document.\n' > "$root/docs/plans/00-INDEX.md"
  printf '# Fixture document\n\nAnother source.\n' > "$root/docs/sample.md"
  cat > "$root/bin/pandoc" <<'SH'
#!/usr/bin/env bash
# The write path needs a renderer; this test is about preservation, so echo the source fragment.
for last; do :; done
cat "$last"
SH
  chmod +x "$root/bin/pandoc"
  git -C "$root" init -q
  git -C "$root" -c user.email=t@example.invalid -c user.name=t add -A
  git -C "$root" -c user.email=t@example.invalid -c user.name=t commit -qm fixture
}

run_build() { (cd "$1" && PATH="$1/bin:$PATH" python3 docs/design/scripts/build-docs.py) ; }

# --- 1. the publish's entries survive a regeneration -----------------------------------------
mkdir -p "$tmp/one/docs/design/docs/standards"
plant "$tmp/one"
printf 'window.CONVEYOR_OUTPUTS = {"schema":"design-outputs/v1","outputs":[{"path":"docs/output-01.html"}]};\n' \
  > "$tmp/one/docs/design/docs/outputs.js"
printf '<html>published output page</html>\n' > "$tmp/one/docs/design/docs/output-01.html"
printf '<html>standards index</html>\n' > "$tmp/one/docs/design/docs/standards/index.html"
cp "$tmp/one/docs/design/docs/outputs.js" "$tmp/expected-outputs.js"
cp "$tmp/one/docs/design/docs/output-01.html" "$tmp/expected-output-01.html"
cp "$tmp/one/docs/design/docs/standards/index.html" "$tmp/expected-standards-index.html"
git -C "$tmp/one" -c user.email=t@example.invalid -c user.name=t add -A
git -C "$tmp/one" -c user.email=t@example.invalid -c user.name=t commit -qm publish
run_build "$tmp/one" >/dev/null
cmp "$tmp/expected-outputs.js" "$tmp/one/docs/design/docs/outputs.js"
cmp "$tmp/expected-output-01.html" "$tmp/one/docs/design/docs/output-01.html"
cmp "$tmp/expected-standards-index.html" "$tmp/one/docs/design/docs/standards/index.html"
test -f "$tmp/one/docs/design/docs/plans/00-INDEX.html"
test -f "$tmp/one/docs/design/docs/documents.json"
echo "build_docs_preserve: the published index, page and standards tree survived; documents rendered"

# --- 2. a clean checkout still gets the parseable placeholder --------------------------------
plant "$tmp/two"
run_build "$tmp/two" >/dev/null
grep -qF 'window.CONVEYOR_OUTPUTS = null;' "$tmp/two/docs/design/docs/outputs.js"
cp "$repo/docs/design/scripts/check-outputs.cjs" "$tmp/two/docs/design/scripts/check-outputs.cjs"
(cd "$tmp/two" && node docs/design/scripts/check-outputs.cjs)
echo "build_docs_preserve: a clean checkout gets the null placeholder and check-outputs parses it"

# --- 3. parallel render is byte-identical to serial (out-of-order completion) ----------------
plant "$tmp/base"
cat > "$tmp/base/bin/pandoc" <<'SH'
#!/usr/bin/env bash
for last; do :; done
case "$last" in
  */a-slow.md)
    sleep 0.3
    printf '<h1>a-slow</h1>\n<p><a href="b-fast.md">b</a> <img src="../evidence/pic.txt"></p>\n' ;;
  */?-fast.md)
    printf '<h1>%s</h1>\n<p><a href="a-slow.md">a</a> <img src="../evidence/pic.txt"></p>\n' "$(basename "$last")" ;;
  *)
    printf '<h1>%s</h1>\n' "$(basename "$last")" ;;
esac
SH
chmod +x "$tmp/base/bin/pandoc"
mkdir -p "$tmp/base/docs/evidence"
printf 'pixel-bytes\n' > "$tmp/base/docs/evidence/pic.txt"
printf '# A slow\n\nSee [B](b-fast.md).\n\n<img src="../evidence/pic.txt">\n' > "$tmp/base/docs/plans/a-slow.md"
for name in b-fast c-fast d-fast e-fast f-fast; do
  printf '# %s\n\nSee [A](a-slow.md).\n\n<img src="../evidence/pic.txt">\n' "$name" > "$tmp/base/docs/plans/$name.md"
done
git -C "$tmp/base" -c user.email=t@example.invalid -c user.name=t add -A
git -C "$tmp/base" -c user.email=t@example.invalid -c user.name=t commit -qm docs
cp -R "$tmp/base" "$tmp/serial"
cp -R "$tmp/base" "$tmp/parallel"
(cd "$tmp/serial" && PATH="$tmp/serial/bin:$PATH" BUILD_DOCS_JOBS=1 python3 docs/design/scripts/build-docs.py >/dev/null)
(cd "$tmp/parallel" && PATH="$tmp/parallel/bin:$PATH" BUILD_DOCS_JOBS=4 python3 docs/design/scripts/build-docs.py >/dev/null)
diff -r "$tmp/serial/docs/design/docs" "$tmp/parallel/docs/design/docs"
echo "build_docs_preserve: parallel render is byte-identical to serial"

# --- 4. first error in source order is deterministic when completions race -------------------
plant "$tmp/errbase"
cat > "$tmp/errbase/bin/pandoc" <<'SH'
#!/usr/bin/env bash
for last; do :; done
case "$last" in
  */b-fail.md) sleep 0.3; exit 3 ;;
  */c-fail.md) exit 4 ;;
esac
cat "$last"
SH
chmod +x "$tmp/errbase/bin/pandoc"
printf '# A\n' > "$tmp/errbase/docs/plans/a-ok.md"
printf '# B\n' > "$tmp/errbase/docs/plans/b-fail.md"
printf '# C\n' > "$tmp/errbase/docs/plans/c-fail.md"
git -C "$tmp/errbase" -c user.email=t@example.invalid -c user.name=t add -A
git -C "$tmp/errbase" -c user.email=t@example.invalid -c user.name=t commit -qm docs
set +e
err="$(cd "$tmp/errbase" && PATH="$tmp/errbase/bin:$PATH" BUILD_DOCS_JOBS=4 python3 docs/design/scripts/build-docs.py 2>&1 >/dev/null)"
status=$?
set -e
if [ "$status" -eq 0 ]; then echo "build_docs_preserve: expected pandoc failure" >&2; exit 1; fi
case "$err" in *docs/plans/b-fail.md*) ;; *) echo "build_docs_preserve: b-fail error was not raised: $err" >&2; exit 1 ;; esac
case "$err" in *docs/plans/c-fail.md*) echo "build_docs_preserve: later c-fail error raised before b-fail" >&2; exit 1 ;; esac
echo "build_docs_preserve: pandoc failure is reported for the first failing source"

# --- 5. unresolved-link errors are ordered like the serial render ----------------------------
plant "$tmp/linkbase"
cat > "$tmp/linkbase/bin/pandoc" <<'SH'
#!/usr/bin/env bash
for last; do :; done
case "$last" in
  */a-link.md) sleep 0.2 ;;
esac
printf '<p><a href="missing-%s.md">m</a></p>\n' "$(basename "$last" .md)"
SH
chmod +x "$tmp/linkbase/bin/pandoc"
printf '# A\n' > "$tmp/linkbase/docs/plans/a-link.md"
printf '# M\n' > "$tmp/linkbase/docs/plans/m-link.md"
printf '# Z\n' > "$tmp/linkbase/docs/plans/z-link.md"
git -C "$tmp/linkbase" -c user.email=t@example.invalid -c user.name=t add -A
git -C "$tmp/linkbase" -c user.email=t@example.invalid -c user.name=t commit -qm docs
set +e
(cd "$tmp/linkbase" && PATH="$tmp/linkbase/bin:$PATH" BUILD_DOCS_JOBS=1 python3 docs/design/scripts/build-docs.py >/dev/null) 2> "$tmp/link-serial.err"
serial_status=$?
(cd "$tmp/linkbase" && PATH="$tmp/linkbase/bin:$PATH" BUILD_DOCS_JOBS=4 python3 docs/design/scripts/build-docs.py >/dev/null) 2> "$tmp/link-parallel.err"
parallel_status=$?
set -e
if [ "$serial_status" -eq 0 ] || [ "$parallel_status" -eq 0 ]; then
  echo "build_docs_preserve: expected unresolved-link failures" >&2; exit 1
fi
cmp "$tmp/link-serial.err" "$tmp/link-parallel.err"
grep 'plans/.*-link.html' "$tmp/link-parallel.err" > "$tmp/link-lines"
head -1 "$tmp/link-lines" | grep -q 'plans/a-link.html:'
tail -1 "$tmp/link-lines" | grep -q 'plans/z-link.html:'
echo "build_docs_preserve: unresolved-link errors match serial order"
echo "ok: GATEFIX.11.1 parallel render output is byte-identical to serial and failures are reported in deterministic source order"
