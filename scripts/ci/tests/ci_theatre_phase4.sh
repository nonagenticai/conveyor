#!/usr/bin/env bash
# ci_theatre_phase4.sh — conveyor#4369 Phase 4 CI-theatre cut harness.
#
# One scenario per `@verify` id. Run from anywhere in the repository:
#   bash scripts/ci/tests/ci_theatre_phase4.sh cicut4.1
#   bash scripts/ci/tests/ci_theatre_phase4.sh all
#
# Offline, read-only: inspects the committed workflow, script and source files.
# Delivery-contract @verify binding (pr_contract reads these literal ids):
# @verify=cicut4.1
# @verify=cicut4.2
# @verify=cicut4.3
# @verify=cicut4.4
# @verify=cicut4.5
# @verify=cicut4.6
# @verify=cicut4.7
set -uo pipefail

cd "$(git rev-parse --show-toplevel)" || exit 2

want="${1:-all}"
case "$want" in
  all|cicut4.1|cicut4.2|cicut4.3|cicut4.4|cicut4.5|cicut4.6|cicut4.7) ;;
  *)
    echo "usage: bash scripts/ci/tests/ci_theatre_phase4.sh [cicut4.1..cicut4.7|all]" >&2
    exit 2
    ;;
esac

pass=0
fail=0
ok() { pass=$((pass + 1)); printf 'ok: %s %s\n' "$1" "$2"; }
bad() { fail=$((fail + 1)); printf 'FAIL: %s %s\n' "$1" "$2" >&2; }

job_block() { # <job> [workflow]
  awk -v job="$1" '
    $0 ~ "^  " job ":$" {f=1; next}
    f && /^  [A-Za-z0-9_-]+:$/ {exit}
    f {print}
  ' "${2:-.github/workflows/ci-public.yml}"
}

policy="$(job_block policy)"
checks_fast="$(job_block checks-fast)"
checks_lint="$(job_block checks-lint)"

archived_scripts=(
  scripts/audit-programme-conformance.py
  scripts/check-data-governance.py
  scripts/check-data-quality.py
  scripts/check-evidence-ratchet.py
  scripts/check-registers.py
  scripts/ci/conformance_gate.py
  scripts/ci/conformance-gate.sh
  scripts/fetch-issues.sh
)
archived_workflows=(
  assurance-catchup.yml
  board.yml
  delivery.yml
  issue-dor.yml
  issue-integrity.yml
  issue-registry.yml
  pmo-review.yml
  project-board.yml
  queue-alarm.yml
  record-agreement.yml
)
archived_test_harnesses=(
  assurance_catchup.sh
  conformance_audit.sh
  conformance_baseline_acceptance.sh
  conformance_baseline_reaudit_1795.sh
  conformance_instrument.sh
  d100_live_register.sh
  data_governance_quality.sh
  data_governance.sh
  data_metadata_management.sh
  evidence_ratchet_base.sh
  fetch_issues_transform.sh
  gate_remote_cache.sh
  gate_remote_env.sh
  gate_remote_full.sh
  gate_remote_pack.sh
  gate_remote_pool.sh
  gate_remote.sh
  issue_dor_dispatch.sh
  issue_registry_fresh.sh
  issue_registry_trigger.sh
  publish_audit.sh
  queue_alarm_test.sh
  queue_sweep.sh
  sequencing_conformance.sh
  register_review.sh
  rework_dod.sh
  seed_status_drift.sh
  test_output_class_determination.py
)
archived_gate_remote=(
  scripts/ci/gate-remote.sh
  scripts/ci/gate-remote-full.sh
  scripts/ci/gate-remote-runner.sh
  scripts/ci/gate-remote-full-runner.sh
  scripts/ci/gate-remote-prune.sh
  scripts/ci/tests/gate_remote.sh
  scripts/ci/tests/gate_remote_cache.sh
  scripts/ci/tests/gate_remote_env.sh
  scripts/ci/tests/gate_remote_full.sh
  scripts/ci/tests/gate_remote_pack.sh
  scripts/ci/tests/gate_remote_pool.sh
)
archived_data=(
  docs/design/data/issues.json
)
archived_all=()
for path in "${archived_scripts[@]}" "${archived_gate_remote[@]}" "${archived_data[@]}"; do archived_all+=("$path"); done
for name in "${archived_workflows[@]}"; do archived_all+=(".github/workflows/$name"); done
for name in "${archived_test_harnesses[@]}"; do archived_all+=("scripts/ci/tests/$name"); done
kept_live=(
  scripts/check-data-architecture.py
  scripts/ci/standards_coverage.py
  scripts/ci/nine_gate_evaluator.py
  scripts/ci/tests/nine_gate_evaluator.sh
  scripts/ci/tests/standards_coverage.sh
)

# ── cicut4.1 — programme-theatre policy/checks-fast steps and scripts are archived ──────────
if [ "$want" = all ] || [ "$want" = cicut4.1 ]; then
  f=0
  for id in design_pack evidence_ratchet gov_registers conformance_gate; do
    if grep -qE "^        id: ${id}$" <<<"$policy"; then
      echo "FAIL: policy still carries archived step id $id" >&2; f=1
    fi
    if grep -qF -- "--step ${id}=" <<<"$policy"; then
      echo "FAIL: policy ci_report still names $id" >&2; f=1
    fi
  done
  if ! grep -qE '^        id: gov_dataarch$' <<<"$policy"; then
    echo "FAIL: policy lost the kept gov_dataarch step" >&2; f=1
  fi
  if [ ! -f scripts/check-data-architecture.py ]; then
    echo "FAIL: kept product-embedded data-architecture guard is absent" >&2; f=1
  fi
  for path in "${archived_scripts[@]}" docs/evidence/conformance-baseline-blocker.json; do
    if [ -e "$path" ]; then
      echo "FAIL: archived path still live: $path" >&2; f=1
    fi
    if [ "$path" != docs/evidence/conformance-baseline-blocker.json ] && [ ! -f "archive/ci-theatre/$path" ]; then
      echo "FAIL: archive counterpart missing: archive/ci-theatre/$path" >&2; f=1
    fi
  done
  for path in "${archived_all[@]}"; do
    if [ -e "$path" ]; then
      echo "FAIL: archived file still lives at $path" >&2; f=1
    fi
    if [ ! -f "archive/ci-theatre/$path" ]; then
      echo "FAIL: archive move missing for $path" >&2; f=1
    fi
  done
  if [ ! -f archive/ci-theatre/README.md ]; then
    echo "FAIL: archive/ci-theatre/README.md is missing" >&2; f=1
  fi
  for name in "${archived_scripts[@]}" "${archived_test_harnesses[@]}"; do
    base="$(basename "$name")"
    if git grep -n -F -- "$base" -- .github/workflows scripts/ci/design-pack.sh >/dev/null 2>&1; then
      echo "FAIL: workflow/design-pack still names archived file $base" >&2; f=1
    fi
    if git grep -n -F -- "$base" -- scripts/ci/tests crates apps ':!scripts/ci/tests/ci_theatre_phase4.sh' ':!scripts/ci/tests/ci_theatre_phase1.sh' ':!scripts/ci/tests/studio_removal.sh' ':!scripts/ci/tests/ci_theatre_phase3.sh' >/dev/null 2>&1; then
      echo "FAIL: kept test or Rust source still names archived file $base" >&2; f=1
    fi
  done
  if git grep -n -F -- 'archive/ci-theatre' -- .github scripts crates apps ':!scripts/ci/tests/ci_theatre_phase4.sh' ':!scripts/ci/tests/ci_theatre_phase1.sh' ':!scripts/ci/tests/studio_removal.sh' ':!scripts/ci/tests/ci_theatre_phase3.sh' >/dev/null 2>&1; then
    echo "FAIL: a kept workflow/script/source reads or names archive/ci-theatre" >&2; f=1
  fi
  for needle in \
    'check-registry-invariants.py' \
    'scripts/ci/tests/registry_gen.sh' \
    'actionlint' \
    'zizmor' \
    'check-migration-ledger.py' \
    'id: dco' \
    'scripts/ci/tests/ci_theatre_phase4.sh'; do
    if ! grep -qF -- "$needle" <<<"$policy"; then
      echo "FAIL: policy no longer carries $needle" >&2; f=1
    fi
  done
  if [ "$f" -eq 0 ]; then
    ok cicut4.1 "policy/checks-fast carry no removed theatre step; kept data-architecture guard stays; archived scripts are live-absent with archive counterparts"
  else
    bad cicut4.1 "theatre step, archive move or deleted gate reference is wrong"
  fi
fi

# ── cicut4.2 — ten process workflows archived cleanly ───────────────────────────────────────
if [ "$want" = all ] || [ "$want" = cicut4.2 ]; then
  f=0
  for name in "${archived_workflows[@]}"; do
    if [ -e ".github/workflows/$name" ]; then
      echo "FAIL: archived workflow still live: $name" >&2; f=1
    fi
    if [ ! -f "archive/ci-theatre/.github/workflows/$name" ]; then
      echo "FAIL: archive counterpart missing for $name" >&2; f=1
    fi
    if grep -RIn -E "uses:[^#]*${name}|workflows:[^#]*${name}|^[[:space:]]*-[[:space:]]*['\"]?${name}['\"]?[[:space:]]*$" \
        .github/workflows >/dev/null 2>&1; then
      echo "FAIL: a workflow still calls or lists $name" >&2; f=1
    fi
    if git grep -n -F -- "$name" -- scripts/ci/tests crates apps ':!scripts/ci/tests/ci_theatre_phase4.sh' >/dev/null 2>&1; then
      echo "FAIL: a kept test or app still references $name" >&2; f=1
    fi
    if python3 -I - "$name" <<'PY'
import json, sys
wf = json.load(open("scripts/ci/workflow_gates.json"))["workflows"]
sys.exit(1 if sys.argv[1] in wf else 0)
PY
    then :; else
      echo "FAIL: workflow_gates.json still names $name" >&2; f=1
    fi
  done
  if ! python3 -I - <<'PY'
import json, pathlib, sys

inv = json.load(open("scripts/ci/workflow_gates.json", encoding="utf-8"))["workflows"]
live = sorted(p.name for p in pathlib.Path(".github/workflows").iterdir() if p.suffix in (".yml", ".yaml"))
errors = []
for name in live:
    if name not in inv:
        errors.append(f"{name} has no workflow_gates.json entry")
for name in inv:
    if name not in live:
        errors.append(f"workflow_gates.json names missing workflow {name}")
for name, entry in inv.items():
    if not isinstance(entry, dict) or "class" not in entry or "reason" not in entry:
        errors.append(f"{name} inventory entry is malformed")
if errors:
    print("; ".join(errors[:5]), file=sys.stderr)
    sys.exit(1)
PY
  then
    echo "FAIL: workflow_gates.json no longer matches the live workflows" >&2; f=1
  fi
  if [ ! -f .github/workflows/acceptance.yml ]; then
    echo "FAIL: acceptance.yml is missing" >&2; f=1
  fi
  if [ "$f" -eq 0 ]; then
    ok cicut4.2 "the ten process workflows are live-absent, archived with counterparts, with no dangling caller or reference"
  else
    bad cicut4.2 "a deleted process workflow still has a reference"
  fi
fi

# ── cicut4.3 — issues.json, fetch-issues and committed-file readers removed ──────────────────
if [ "$want" = all ] || [ "$want" = cicut4.3 ]; then
  f=0
  for path in docs/design/data/issues.json scripts/fetch-issues.sh scripts/ci/tests/fetch_issues_transform.sh; do
    if [ -e "$path" ]; then
      echo "FAIL: archived registry path still present: $path" >&2; f=1
    fi
    if [ ! -f "archive/ci-theatre/$path" ]; then
      echo "FAIL: archive counterpart missing: archive/ci-theatre/$path" >&2; f=1
    fi
  done
  if grep -qF 'docs/design/data/issues.json' .gitignore 2>/dev/null; then
    echo "FAIL: .gitignore still names docs/design/data/issues.json" >&2; f=1
  fi
  if grep -RIn -F 'docs/design/data/issues.json' crates apps >/dev/null 2>&1; then
    echo "FAIL: crates/ or apps/ still reads docs/design/data/issues.json" >&2; f=1
  fi
  if grep -qF 'default_value = "docs/design/data/issues.json"' apps/server/src/main.rs; then
    echo "FAIL: snapshot CLI still defaults to the committed issues.json" >&2; f=1
  fi
  if grep -qF 'publish once with the manual path' apps/server/src/publish.rs; then
    echo "FAIL: publish still refuses a pack without data/issues.json" >&2; f=1
  fi
  if ! grep -qF 'issue registry absent; publishing no issue links' crates/pack/src/snapshot.rs; then
    echo "FAIL: snapshot no longer tolerates an absent issue registry" >&2; f=1
  fi
  if ! grep -qF 'pub async fn issues(' crates/api/src/issues.rs \
     || ! grep -qF 'fetch_github' crates/api/src/issues.rs; then
    echo "FAIL: the live /api/issues GitHub reader is missing" >&2; f=1
  fi
  if [ "$f" -eq 0 ]; then
    ok cicut4.3 "issues.json, fetch-issues.sh and their readers are removed; live GitHub reader stays"
  else
    bad cicut4.3 "the committed issue registry or a reader is still present"
  fi
fi

# ── cicut4.4 — no issue-registry age clock on the PR path ────────────────────────────────────
if [ "$want" = all ] || [ "$want" = cicut4.4 ]; then
  f=0
  if grep -qE 'issue_registry_(fresh|trigger)' <<<"$checks_fast$policy"; then
    echo "FAIL: checks-fast/policy still runs an issue-registry clock check" >&2; f=1
  fi
  if grep -qF 'issue-registry.yml' <<<"$checks_fast$policy"; then
    echo "FAIL: checks-fast/policy still names issue-registry.yml" >&2; f=1
  fi
  for path in scripts/ci/tests/issue_registry_fresh.sh scripts/ci/tests/issue_registry_trigger.sh; do
    if [ -e "$path" ]; then
      echo "FAIL: archived clock harness still present: $path" >&2; f=1
    fi
    if [ ! -f "archive/ci-theatre/$path" ]; then
      echo "FAIL: archive counterpart missing: archive/ci-theatre/$path" >&2; f=1
    fi
  done
  if grep -qE 'STUD\.2|issue-registry' scripts/ci/tests/studio_derived_data_checks.sh; then
    echo "FAIL: studio_derived_data_checks.sh still asserts the issue-registry workflow" >&2; f=1
  fi
  if [ "$f" -eq 0 ]; then
    ok cicut4.4 "checks-fast carries no issue-registry freshness or trigger step"
  else
    bad cicut4.4 "the issue-registry age clock check is still present"
  fi
fi

# ── cicut4.5 — preflight is manual workflow_dispatch only (no branch push trigger) ──────────
if [ "$want" = all ] || [ "$want" = cicut4.5 ]; then
  f=0
  on_block="$(awk '
    /^on:/ {inside=1; next}
    inside && /^[^[:space:]#]/ {inside=0}
    inside {print}
  ' .github/workflows/preflight.yml)"
  if grep -qE '^  push:' <<<"$on_block"; then
    echo "FAIL: preflight.yml still has a push trigger under on:" >&2; f=1
  fi
  for pat in 'issue/**' 'lane/**' 'slice/**' 'wp/**'; do
    if grep -qF -- "$pat" <<<"$on_block"; then
      echo "FAIL: preflight.yml still triggers on branch push pattern $pat" >&2; f=1
    fi
  done
  if ! grep -qE '^  workflow_dispatch:' <<<"$on_block"; then
    echo "FAIL: preflight workflow_dispatch trigger is missing" >&2; f=1
  fi
  if [ "$f" -eq 0 ]; then
    ok cicut4.5 "preflight.yml is manual workflow_dispatch only with no branch push trigger"
  else
    bad cicut4.5 "preflight.yml still triggers on branch pushes"
  fi
fi

# ── cicut4.6 — gate-remote wrappers and references are gone ─────────────────────────────────
if [ "$want" = all ] || [ "$want" = cicut4.6 ]; then
  f=0
  for path in \
    scripts/ci/gate-remote.sh scripts/ci/gate-remote-full.sh \
    scripts/ci/gate-remote-runner.sh scripts/ci/gate-remote-full-runner.sh \
    scripts/ci/gate-remote-prune.sh \
    scripts/ci/tests/gate_remote.sh scripts/ci/tests/gate_remote_cache.sh \
    scripts/ci/tests/gate_remote_env.sh scripts/ci/tests/gate_remote_full.sh \
    scripts/ci/tests/gate_remote_pack.sh scripts/ci/tests/gate_remote_pool.sh; do
    if [ -e "$path" ]; then
      echo "FAIL: archived gate-remote file still present: $path" >&2; f=1
    fi
    if [ ! -f "archive/ci-theatre/$path" ]; then
      echo "FAIL: archive counterpart missing: archive/ci-theatre/$path" >&2; f=1
    fi
  done
  for needle in gate-remote GATE_FULL_REMOTE GATE_AFFECTED_REMOTE check-evidence-ratchet; do
    if grep -qF -- "$needle" scripts/ci/gate.sh scripts/ci/gate-affected.sh; then
      echo "FAIL: gate.sh/gate-affected.sh still carries $needle" >&2; f=1
    fi
  done
  for file in scripts/ci/design-pack.sh scripts/ci/issue_contract.py \
              docs/plans/03-DELIVERY.md .claude/skills/issue-verify/SKILL.md; do
    if grep -qF 'gate-remote' "$file"; then
      echo "FAIL: $file still names gate-remote" >&2; f=1
    fi
  done
  if git grep -n -F -- 'gate-remote' -- .github scripts crates apps ':!scripts/ci/tests/ci_theatre_phase4.sh' ':!scripts/claims' >/dev/null 2>&1; then
    echo "FAIL: a file under .github/scripts/crates/apps still references gate-remote" >&2; f=1
  fi
  if [ "$f" -eq 0 ]; then
    ok cicut4.6 "gate-remote wrappers, routes and references are gone"
  else
    bad cicut4.6 "a gate-remote wrapper, route or reference remains"
  fi
fi

# ── cicut4.7 — every kept product, contract and migration gate is still wired ───────────────
if [ "$want" = all ] || [ "$want" = cicut4.7 ]; then
  f=0
  for needle in \
    'check-registry-invariants.py' 'scripts/ci/tests/registry_gen.sh' \
    'check-migration-ledger.py' 'actionlint' 'zizmor' 'id: dco'; do
    if ! grep -qF -- "$needle" <<<"$policy"; then
      echo "FAIL: policy lacks kept gate $needle" >&2; f=1
    fi
  done
  for needle in \
    'scripts/ci/tests/pr_contract.sh' 'scripts/ci/tests/issue_dor.sh' \
    'scripts/ci/tests/migration_reservation.sh'; do
    if ! grep -qF -- "$needle" <<<"$checks_fast"; then
      echo "FAIL: checks-fast lacks kept gate $needle" >&2; f=1
    fi
  done
  # #4584: the compiling gates moved to checks-lint, which the required `checks` reads.
  for needle in 'scripts/ci/served-spec-lock.sh' 'cargo clippy --all-targets --locked -- -D warnings'; do
    if ! grep -qF -- "$needle" <<<"$checks_lint"; then
      echo "FAIL: checks-lint lacks kept gate $needle" >&2; f=1
    fi
  done
  if ! grep -qF -- '--check' <<<"$(grep -F 'served-spec-lock.sh' <<<"$checks_lint")"; then
    echo "FAIL: checks-lint served-spec-lock step lacks --check" >&2; f=1
  fi
  for job in checks checks-fast checks-lint policy secret-scan no-private-refs pr-contract image service-image; do
    if ! grep -qx "  ${job}:" .github/workflows/ci-public.yml; then
      echo "FAIL: ci-public.yml no longer defines job $job" >&2; f=1
    fi
  done
  if ! grep -qx '  walk-gate:' .github/workflows/walk.yml; then
    echo "FAIL: walk.yml no longer defines walk-gate" >&2; f=1
  fi
  if ! grep -qx '  web-gate:' .github/workflows/web.yml; then
    echo "FAIL: web.yml no longer defines web-gate" >&2; f=1
  fi
  for needle in 'migration_collisions' 'edited_migrations' 'REFUSED check 3:'; do
    if ! grep -qF -- "$needle" scripts/ci/gate-affected.sh; then
      echo "FAIL: gate-affected.sh lost the migration check ($needle)" >&2; f=1
    fi
  done
  if [ "$f" -eq 0 ]; then
    ok cicut4.7 "every kept product, contract and migration gate is still wired"
  else
    bad cicut4.7 "a kept gate is missing"
  fi
fi

if [ "$want" = all ]; then
  echo "ci_theatre_phase4: $pass passed, $fail failed"
fi
[ "$fail" -eq 0 ]
