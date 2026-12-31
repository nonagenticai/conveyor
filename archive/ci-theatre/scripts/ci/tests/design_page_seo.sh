#!/usr/bin/env bash
# #1763 — the two public design pages carry canonical, share cards and JSON-LD, and the gate that
# says so is wired into the design-pack command list. The mutations prove each check can fail by
# naming the page, so a green run is not a vacuous one.
#
# @verify=design-canonical
# @verify=design-social
# @verify=design-jsonld
# @verify=design-gates
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1"; fail=1; }

tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT

CHECK="docs/design/scripts/check-seo.cjs"

# @verify=design-canonical
if node "$CHECK" canonical >"$tmp/canonical.out" 2>&1; then
  ok "design-canonical: both pages carry one self-consistent canonical"
else
  bad "design-canonical: $(tail -2 "$tmp/canonical.out" | tr '\n' ' ')"
fi

# @verify=design-social
if node "$CHECK" social >"$tmp/social.out" 2>&1; then
  ok "design-social: the OG/Twitter set and a committed 1200x630 PNG on both pages"
else
  bad "design-social: $(tail -2 "$tmp/social.out" | tr '\n' ' ')"
fi

# @verify=design-jsonld
if node "$CHECK" jsonld >"$tmp/jsonld.out" 2>&1; then
  ok "design-jsonld: one parseable graph per page, WebPage url and breadcrumb trail correct"
else
  bad "design-jsonld: $(tail -2 "$tmp/jsonld.out" | tr '\n' ' ')"
fi

# The mutation tree carries the two pages, the cover and nothing else the checker reads.
mut="$tmp/design"
mkdir -p "$mut/assets"
cp docs/design/studio.html docs/design/game.html "$mut/"
cp docs/design/assets/og-cover.png "$mut/assets/"

# @verify=design-gates
if grep -qF "node $CHECK" <(bash scripts/ci/design-pack.sh --list --data); then
  ok "design-gates: the design-pack command list runs check-seo"
else
  bad "design-gates: check-seo is not in the design-pack command list"
fi

# @verify=seo-mutation-scoped
expect_failure() {
  local label="$1" page="$2" mode="$3"
  local out="$tmp/mutation.out"
  if node "$CHECK" "$mode" --root "$mut" >"$out" 2>&1; then
    bad "design-gates: the $label mutation passed the $mode check"
  elif grep -qF "$page" "$out"; then
    ok "design-gates: the $label mutation fails the $mode check and names $page"
  else
    bad "design-gates: the $label mutation failed $mode without naming $page"
  fi
}

expect_pass() {
  local label="$1" mode="$2"
  local out="$tmp/mutation.out"
  if node "$CHECK" "$mode" --root "$mut" >"$out" 2>&1; then
    ok "design-gates: $mode is untouched by the $label mutation"
  else
    bad "design-gates: the $label mutation also broke $mode: $(tail -2 "$out" | tr '\n' ' ')"
  fi
}

# @verify=seo-canonical-isolated

# A page without a canonical fails by name — only the canonical link is removed, in place, so the
# card and the graph stay intact and the mutation is judged by the canonical mode alone (#1798).
perl -0pi -e 's{<link rel="canonical" href="[^"]+"\s*/?>}{}' "$mut/game.html"
expect_failure "missing canonical" "game.html" canonical
expect_pass "missing canonical" social
expect_pass "missing canonical" jsonld
cp docs/design/game.html "$mut/"

# A page without og:image fails by name.
perl -0pi -e 's{<meta property="og:image" content="[^"]*"\s*/?>}{}' "$mut/studio.html"
expect_failure "missing og:image" "studio.html" social
cp docs/design/studio.html "$mut/"

# A page without its JSON-LD block fails by name.
perl -0pi -e 's{<script type="application/ld\+json">.*?</script>}{}s' "$mut/studio.html"
expect_failure "missing JSON-LD" "studio.html" jsonld
cp docs/design/studio.html "$mut/"

# The gate must fail when a check family is deleted (#1798): a scratch copy without checkCanonical
# exits non-zero in canonical mode over the pristine pages, so no green run can survive the loss.
# @verify=seo-zero-checks
cp "$CHECK" "$tmp/check-seo-deleted.cjs"
perl -0pi -e 's{^  canonical: checkCanonical,\n}{}m' "$tmp/check-seo-deleted.cjs"
if node "$tmp/check-seo-deleted.cjs" canonical --root "$mut" >"$tmp/deleted.out" 2>&1; then
  bad "design-gates: deleting checkCanonical still passes the canonical mode"
elif grep -qF "zero checks" "$tmp/deleted.out"; then
  ok "design-gates: deleting checkCanonical fails the canonical mode by name"
else
  bad "design-gates: deleting checkCanonical failed without naming the zero-check run"
fi

# With the pages restored the checker is green again, so the mutations were the only difference.
if node "$CHECK" all --root "$mut" >"$tmp/restored.out" 2>&1; then
  ok "design-gates: the restored tree passes"
else
  bad "design-gates: the restored tree fails: $(tail -2 "$tmp/restored.out" | tr '\n' ' ')"
fi

if [ "$fail" -eq 0 ]; then
  echo "design_page_seo: all checks passed"
else
  echo "design_page_seo: FAILED" >&2
fi
exit "$fail"
