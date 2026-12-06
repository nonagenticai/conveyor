#!/usr/bin/env bash
# The pre-merge validation contract (#1675). Four failure modes, six scenarios:
#
#   @verify=PRE.1  an edit starts a run that reads the live PR body and prints its digest
#   @verify=PRE.2  the pack job proves the publish commit and the fetch pins one SHA
#   @verify=PRE.3  DESIGN_PACK_REPORT_ALL=1 reports every failing gate; the default is fail-fast
#   @verify=PRE.4  the walk trigger is main's: manifest/dependency changes still run the suite
#   @verify=PRE.5  design-pack-publish has a push paths filter
#   @verify=PRE.6  publish-data.sh names the publisher dispatch, never a direct push
#
# Cheap by design: it reads the workflows and scripts, and executes only run_list from
# design-pack.sh. It runs in the design-pack --data list.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

fail=0
ok() { echo "ok: $1"; }
bad() { echo "FAIL: $1" >&2; fail=1; }
chk_eq() { if [ "$2" = "$3" ]; then ok "$1"; else bad "$1 (want '$2', got '$3')"; fi; }
chk_has() { if grep -qF -- "$2" "$3"; then ok "$1"; else bad "$1 (absent: '$2' in $3)"; fi; }
chk_absent() { if grep -q -- "$2" "$3"; then bad "$1 (present: '$2' in $3)"; else ok "$1"; fi; }

ci=.github/workflows/ci-public.yml
walk=.github/workflows/walk.yml
publisher=.github/workflows/design-pack-publish.yml
publish_data=docs/design/scripts/publish-data.sh
fetch_pack=scripts/ci/fetch-design-pack.sh

# ── PRE.1 — a body edit is judged on the live body ───────────────────────────────────────────
types_line=$(sed -n '/^  pull_request:/,/^  merge_group:/p' "$ci" | grep -c 'edited' || true)
chk_eq "PRE.1 pull_request types include edited" "1" "$types_line"
chk_has "PRE.1 pr-contract reads the live body" 'gh api "repos/${REPO}/pulls/${PR_NUMBER}" --jq .body' "$ci"
chk_has "PRE.1 the job prints the body digest" 'pr-contract: live body ${body_sha}' "$ci"
chk_absent "PRE.1 the event payload is not the body source" 'github.event.pull_request.body' "$ci"

# ── PRE.2 — the pack job proves the publish commit; the fetch pins one SHA ────────────────────
chk_has "PRE.2 the pack job runs the ref builder" 'build-design-pack-ref.sh' "$ci"
chk_has "PRE.2 the ref builder's SHA is printed" 'publish would commit' "$ci"
chk_has "PRE.2 the dry run writes the control snapshot" 'control_snapshot.py --out docs/design/docs/control.json' "$ci"
chk_has "PRE.2 the dry run says it pushed nothing" 'nothing pushed' "$ci"
chk_has "PRE.2 the dry run carries a git identity" 'GIT_AUTHOR_NAME: design pack publisher' "$ci"
chk_has "PRE.2 fetch resolves the ref to a commit" 'ref_sha="$(git rev-parse "$ref^{commit}")"' "$fetch_pack"
chk_has "PRE.2 the archive reads the pinned SHA" 'candidates=("$ref_sha")' "$fetch_pack"
chk_has "PRE.2 the fetch log names the full SHA" 'pack from $source ($(git rev-parse "$source^{commit}"))' "$fetch_pack"

# ── PRE.3 — report all, then exit 1; the default stays fail-fast ──────────────────────────────
run_fn="$(mktemp "${TMPDIR:-/tmp}/run-list.XXXXXX")"
trap 'rm -f "$run_fn"' EXIT
sed -n -e '/^timed() {$/,/^}$/p' -e '/^run_list() {$/,/^}$/p' scripts/ci/design-pack.sh > "$run_fn"
if [ ! -s "$run_fn" ]; then
  bad "PRE.3 run_list could not be extracted from design-pack.sh"
else
  set +e
  # The design-pack CI job exports DESIGN_PACK_REPORT_ALL=1 (#1675), so the "default" run
  # must clear it explicitly and prove fail-fast with the variable genuinely unset.
  out_fast=$(env -u DESIGN_PACK_REPORT_ALL bash -c 'source "$1"; run_list test "false one" "false two"' _ "$run_fn" 2>&1); rc_fast=$?
  out_all=$(DESIGN_PACK_REPORT_ALL=1 bash -c 'source "$1"; run_list test "false one" "false two"' _ "$run_fn" 2>&1); rc_all=$?
  set -e
  chk_eq "PRE.3 the default exits 1" "1" "$rc_fast"
  chk_eq "PRE.3 the default stops at the first failure" "1" "$(printf '%s\n' "$out_fast" | grep -cE '^==> [^[]' || true)"
  chk_eq "PRE.3 report-all exits 1" "1" "$rc_all"
  chk_eq "PRE.3 report-all runs both failures" "2" "$(printf '%s\n' "$out_all" | grep -cE '^==> [^[]' || true)"
  if printf '%s\n' "$out_all" | grep -qF -- '— false one' && printf '%s\n' "$out_all" | grep -qF -- '— false two'; then
    ok "PRE.3 report-all names both failures"
  else
    bad "PRE.3 report-all did not name both failures"
  fi
fi

# ── PRE.4 — the walk trigger is main's; proposal D's narrowing was reverted ──────────────────
chk_has "PRE.4 walk classifies Cargo.toml" 'Cargo\.toml$' "$walk"
chk_has "PRE.4 walk classifies Cargo.lock" 'Cargo\.lock$' "$walk"
chk_has "PRE.4 walk classifies Dockerfile" 'Dockerfile$' "$walk"
chk_has "PRE.4 walk sources still classify" 'apps/walk/' "$walk"
chk_has "PRE.4 walk-world sources still classify" 'crates/walk-world/' "$walk"

# ── PRE.5 — the publisher has a push path filter covering the scripts it executes ─────────────
chk_has "PRE.5 the publisher push carries paths" '    paths:' "$publisher"
for path in 'docs/design/**' 'docs/decisions/**' 'docs/evidence/**' \
  'scripts/ci/*design-pack*.sh' 'scripts/ci/*design-pack*.py' 'scripts/ci/control_snapshot.py' \
  'scripts/ci/board.py' 'scripts/ci/check-*.py' 'scripts/ci/tests/*.sh'; do
  chk_has "PRE.5 the publisher filter carries $path" "$path" "$publisher"
done
chk_has "PRE.5 the manual dispatch is kept" 'workflow_dispatch:' "$publisher"
chk_has "PRE.5 the one writer still leases" '--force-with-lease' "$publisher"

# ── PRE.6 — publish-data.sh names the dispatch, never a direct push ───────────────────────────
chk_absent "PRE.6 no direct ref push is printed" 'git push --force' "$publish_data"
chk_absent "PRE.6 the working-tree ref build is gone" 'build-design-pack-ref.sh' "$publish_data"
chk_absent "PRE.6 the lease read is gone" 'lease_base' "$publish_data"
chk_has "PRE.6 the sanctioned dispatch is printed" 'gh workflow run design-pack-publish.yml -R nonagenticai/conveyor --ref main' "$publish_data"

if [ "$fail" -ne 0 ]; then
  echo "pre_merge_validation: FAILED" >&2
  exit 1
fi
echo "pre_merge_validation: OK (PRE.1-PRE.6)"
