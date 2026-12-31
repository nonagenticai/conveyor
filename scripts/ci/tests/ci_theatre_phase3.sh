#!/usr/bin/env bash
# ci_theatre_phase3.sh — conveyor#4578 Phase 3 CI-theatre cut harness.
#
# One scenario per `@verify` id. Run from anywhere in the repository:
#   bash scripts/ci/tests/ci_theatre_phase3.sh cut3.1
#   bash scripts/ci/tests/ci_theatre_phase3.sh all
#
# Offline, read-only except for the temporary coverage mutation fixture it restores:
# inspects the committed workflow, script, docs and source files and runs the kept gates.
# Delivery-contract @verify binding (pr_contract reads these literal ids):
# @verify=cut3.1
# @verify=cut3.2
# @verify=cut3.3
# @verify=cut3.4
set -uo pipefail

cd "$(git rev-parse --show-toplevel)" || exit 2

want="${1:-all}"
case "$want" in
  all|cut3.1|cut3.2|cut3.3|cut3.4) ;;
  *)
    echo "usage: bash scripts/ci/tests/ci_theatre_phase3.sh [cut3.1..cut3.4|all]" >&2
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

checks_block="$(job_block checks)"

# ── cut3.1 — verify-key is gone from ci-public, its harnesses are archived, its Rust tests run ──
if [ "$want" = all ] || [ "$want" = cut3.1 ]; then
  f=0
  if grep -qE '^  verify-key:$' .github/workflows/ci-public.yml; then
    echo "FAIL: ci-public.yml still defines the verify-key job" >&2; f=1
  fi
  if grep -qE 'verify-key|VERIFY_KEY' .github/workflows/ci-public.yml; then
    echo "FAIL: ci-public.yml still names verify-key" >&2; f=1
  fi
  if grep -q -E 'verify-key|VERIFY_KEY' <<<"$checks_block"; then
    echo "FAIL: the checks aggregate still needs or reads verify-key" >&2; f=1
  fi
  checks_fast="$(job_block checks-fast)"
  for pattern in 'pandoc for the gap harnesses' 'ffmpeg for the gap harnesses' 'design pack for the verify-key' 'install-tool.sh pandoc'; do
    if grep -qF -- "$pattern" <<<"$checks_fast"; then
      echo "FAIL: checks-fast still carries the removed verify-key prerequisite: $pattern" >&2; f=1
    fi
  done
  if grep -qE '^\s+run: bash scripts/ci/install-tool\.sh pandoc$' <<<"$checks_fast" \
     || grep -qE 'apt-get install[^\n]*ffmpeg' <<<"$checks_fast"; then
    echo "FAIL: checks-fast still installs pandoc or ffmpeg for the gap harnesses" >&2; f=1
  fi
  if [ ! -f scripts/ci/tests/keybind_gap_ci.sh ]; then
    echo "FAIL: the kept keybind_gap_ci.sh harness is missing" >&2; f=1
  fi
  if ! grep -qF 'scripts/ci/tests/keybind_gap_ci.sh' .github/workflows/web.yml; then
    echo "FAIL: web.yml no longer calls keybind_gap_ci.sh" >&2; f=1
  fi
  for h in c2-signup coding-toolkit connections content-estate governance-claims media \
           produce-decks provisioning-lsr spec-evidence superseded-fixes; do
    live="scripts/ci/tests/keybind_gap_${h}.sh"
    arch="archive/ci-theatre/scripts/ci/tests/keybind_gap_${h}.sh"
    if [ -e "$live" ]; then
      echo "FAIL: archived keybind harness still live: $live" >&2; f=1
    fi
    if [ ! -f "$arch" ]; then
      echo "FAIL: archive counterpart missing: $arch" >&2; f=1
    fi
  done
  for rs in crates/actions/tests/keybind_gap_*.rs; do
    [ -f "$rs" ] || { echo "FAIL: Rust keybind_gap test missing" >&2; f=1; }
  done
  if [ ! -f apps/media/tests/keybind_gap_media.rs ] || [ ! -f apps/media/src/browser/record/keybind_gap_media.rs ]; then
    echo "FAIL: the apps/media keybind gap tests are missing" >&2; f=1
  fi
  shard="$(job_block checks-shard)"
  if ! grep -qE '^ *"\$RUNNER_TEMP/cargo-nextest" nextest run ' <<<"$shard"; then
    echo "FAIL: checks-shard no longer runs nextest (the Rust keybind tests would not run)" >&2; f=1
  fi
  if ! out="$(python3 -I scripts/ci/check_ci_manifest.py --check 2>&1)"; then
    echo "FAIL: check_ci_manifest.py --check failed:" >&2
    printf '%s\n' "$out" >&2
    f=1
  fi
  if [ "$f" -eq 0 ]; then
    ok cut3.1 "verify-key is out of ci-public/checks/checks-fast; its gap harnesses are archived; web.yml and the Rust keybind tests remain"
  else
    bad cut3.1 "verify-key removal, archive or manifest check is wrong"
  fi
fi

# ── cut3.2 — design jobs out of checks, design predicate gone, core invariants run offline ─────
if [ "$want" = all ] || [ "$want" = cut3.2 ]; then
  f=0
  for job in design-precheck design-pack-build design-data design-pack; do
    if grep -qE "^  ${job}:\$" .github/workflows/ci-public.yml; then
      echo "FAIL: ci-public.yml still defines $job" >&2; f=1
    fi
    if grep -qE "(^|, )${job}(,|\])" <<<"$(grep -m1 '^    needs:' <<<"$checks_block")"; then
      echo "FAIL: the checks aggregate still needs $job" >&2; f=1
    fi
    if grep -qF -- "needs.${job}" <<<"$checks_block"; then
      echo "FAIL: the checks aggregate still reads needs.$job" >&2; f=1
    fi
  done
  if grep -qE 'design_needed|design-precheck' .github/workflows/ci-public.yml; then
    echo "FAIL: ci-public.yml still carries design_needed/design-precheck" >&2; f=1
  fi
  if grep -qE 'needs: \[[^]]*(design-precheck|design-pack)' .github/workflows/ci-public.yml; then
    echo "FAIL: a ci-public.yml job still needs a removed design job" >&2; f=1
  fi
  if grep -qE '^DESIGN_PREFIXES|kind == "design"|"design", "lean"|choices=\("design"' scripts/ci/classify_paths.py; then
    echo "FAIL: classify_paths.py still carries the design predicate" >&2; f=1
  fi
  if ! python3 -I scripts/ci/classify_paths.py --self-test >/dev/null 2>&1; then
    echo "FAIL: classify_paths.py --self-test failed" >&2; f=1
  fi
  if grep -qE 'name = "(design-pack|design-precheck|verify-key)"|design-pack' acceptance/native.toml; then
    echo "FAIL: acceptance/native.toml still carries a removed context row" >&2; f=1
  fi
  if grep -qF 'changed_paths_needed("design"' scripts/acceptance.py \
     || grep -qE 'design_row|"design-pack"' scripts/acceptance.py; then
    echo "FAIL: scripts/acceptance.py still carries the design context path" >&2; f=1
  fi
  core_list="$(bash scripts/ci/design-pack.sh --list --core 2>/dev/null || true)"
  for needle in 'check-coverage.cjs' 'generate-standards.py' 'check-registry-invariants.py'; do
    if ! grep -qF -- "$needle" <<<"$core_list"; then
      echo "FAIL: design-pack.sh --list --core lacks $needle" >&2; f=1
    fi
  done
  if ! grep -qE '^CORE=\(' scripts/ci/design-pack.sh; then
    echo "FAIL: design-pack.sh exposes no CORE list" >&2; f=1
  fi
  if ! grep -qE '^build_pack\(\) \{' scripts/ci/design-pack.sh; then
    echo "FAIL: design-pack.sh lost build_pack()" >&2; f=1
  fi
  if grep -qE '^DATA=\(|^PRECHECK=\(' scripts/ci/design-pack.sh; then
    echo "FAIL: design-pack.sh still carries the removed DATA/PRECHECK list" >&2; f=1
  fi
  if ! bash scripts/ci/design-pack.sh --self-test >/dev/null 2>&1; then
    echo "FAIL: design-pack.sh --self-test failed" >&2; f=1
  fi
  # A clean --core run exits 0; a mutated coverage fixture fails it. The coverage validator
  # derives docs/design/data/coverage.json from the tracked sources when absent (gitignored
  # build output); restore the file exactly as found.
  cov=docs/design/data/coverage.json
  cov_js=docs/design/data/coverage.js
  cov_bak="$(mktemp "${TMPDIR:-/tmp}/phase3-coverage.XXXXXX")"
  cov_js_bak="$(mktemp "${TMPDIR:-/tmp}/phase3-coverage-js.XXXXXX")"
  had_cov=0; had_js=0
  [ -f "$cov" ] && { had_cov=1; cp "$cov" "$cov_bak"; }
  [ -f "$cov_js" ] && { had_js=1; cp "$cov_js" "$cov_js_bak"; }
  restore_cov() {
    if [ "$had_cov" = 1 ]; then cp "$cov_bak" "$cov"; else rm -f "$cov"; fi
    if [ "$had_js" = 1 ]; then cp "$cov_js_bak" "$cov_js"; else rm -f "$cov_js"; fi
    rm -f "$cov_bak" "$cov_js_bak"
  }
  trap restore_cov EXIT
  if bash scripts/ci/design-pack.sh --core >/dev/null 2>&1; then
    if [ -f "$cov" ]; then
      python3 -I - "$cov" <<'PY' || f=1
import json, sys
path = sys.argv[1]
doc = json.load(open(path, encoding="utf-8"))
if not isinstance(doc.get("projects"), list) or not doc["projects"]:
    raise SystemExit("coverage.json has no projects to mutate")
doc["projects"][0]["status"] = "NOT-A-STATUS"
json.dump(doc, open(path, "w", encoding="utf-8"), indent=2, sort_keys=True)
PY
      if bash scripts/ci/design-pack.sh --core >/dev/null 2>&1; then
        echo "FAIL: a mutated coverage fixture did not fail design-pack.sh --core" >&2; f=1
      fi
    else
      echo "FAIL: design-pack.sh --core produced no coverage.json to mutate" >&2; f=1
    fi
  else
    echo "FAIL: a clean design-pack.sh --core run exited non-zero" >&2; f=1
  fi
  restore_cov
  trap - EXIT
  if [ "$f" -eq 0 ]; then
    ok cut3.2 "the four design jobs are out of checks; the design predicate is gone; design-pack.sh --core runs the core invariants and refuses a mutated coverage fixture"
  else
    bad cut3.2 "design-pack cut or core invariant run is wrong"
  fi
fi

# ── cut3.3 — the gate-laden publisher is archived; publish-record needs no live pack ref ────────
if [ "$want" = all ] || [ "$want" = cut3.3 ]; then
  f=0
  if [ -e .github/workflows/design-pack-publish.yml ]; then
    echo "FAIL: design-pack-publish.yml is still live" >&2; f=1
  fi
  if [ ! -f archive/ci-theatre/.github/workflows/design-pack-publish.yml ]; then
    echo "FAIL: archive counterpart missing for design-pack-publish.yml" >&2; f=1
  fi
  # The pack ref is public and served by the production pods: every scan of the pack must run in
  # the publish step, after the last file is written and before the commit that is pushed.
  if ! python3 -I - <<'PY'
text = open(".github/workflows/publish-pack.yml", encoding="utf-8").read()
order = [
    "scripts/ci/control_snapshot.py --out",
    "cp docs/design/data/rework.json docs/evidence/rework-register.json",
    "node docs/design/scripts/check-data.cjs",
    "node docs/design/scripts/check-docs.cjs",
    "node docs/design/scripts/check-outputs.cjs",
    "commit=$(bash scripts/ci/build-design-pack-ref.sh",
    "if git push",
]
code = "\n".join(l for l in text.splitlines() if not l.lstrip().startswith("#"))
at = [code.find(item) for item in order]
raise SystemExit(0 if -1 not in at and at == sorted(at) else 1)
PY
  then
    echo "FAIL: publish-pack.yml does not scan the pack between its last write and the push" >&2; f=1
  fi
  if [ ! -f archive/ci-theatre/scripts/ci/tests/design_pack_publish_guard.sh ]; then
    echo "FAIL: archive counterpart missing for design_pack_publish_guard.sh" >&2; f=1
  fi
  if [ -e scripts/ci/tests/design_pack_publish_guard.sh ]; then
    echo "FAIL: design_pack_publish_guard.sh is still live" >&2; f=1
  fi
  if ! grep -q '^## Phase 3' archive/ci-theatre/README.md; then
    echo "FAIL: archive/ci-theatre/README.md has no Phase 3 section" >&2; f=1
  fi
  if grep -qF 'design-pack-publish.yml' archive/ci-theatre/README.md; then :; else
    echo "FAIL: the Phase 3 archive README section does not record design-pack-publish.yml" >&2; f=1
  fi
  pr=.github/workflows/publish-record.yml
  if grep -qF 'design-pack-live' "$pr" || grep -qF 'fetch-design-pack.sh' "$pr"; then
    echo "FAIL: publish-record.yml still fetches design-pack-live" >&2; f=1
  fi
  if ! grep -qF 'record-live' "$pr" || ! grep -qF 'publish-record.py' "$pr"; then
    echo "FAIL: publish-record.yml no longer publishes record-live with publish-record.py" >&2; f=1
  fi
  if ! grep -qF 'install-design-pack-data.sh' "$pr" || ! grep -qF 'docs/design/data' "$pr"; then
    echo "FAIL: publish-record.yml does not materialise the checked-out docs/design/data tree" >&2; f=1
  fi
  register=docs/evidence/record-inputs/conformance-gap-register.json
  if ! git ls-files --error-unmatch "$register" >/dev/null 2>&1 || ! grep -qF "cp $register" "$pr"; then
    echo "FAIL: publish-record.yml does not install the tracked gap register; the record would be incomplete" >&2; f=1
  fi
  # The production pods sync the pack ref, so one minimal writer stays: main only, never a PR or
  # queue check, no required context, no data list; build and core invariants before a leased push.
  pp=.github/workflows/publish-pack.yml
  if [ ! -f "$pp" ]; then
    echo "FAIL: $pp is missing; nothing writes the pack ref the production pods sync" >&2; f=1
  elif ! python3 -I - "$pp" <<'PY'
import json, re, sys
text = open(sys.argv[1], encoding="utf-8").read()
code = "\n".join(line for line in text.splitlines() if not line.lstrip().startswith("#"))
errors = []
for trigger in ("pull_request", "merge_group"):
    if re.search(rf"^  {trigger}", code, re.M):
        errors.append(f"it triggers on {trigger}")
if "github.ref == 'refs/heads/main'" not in code:
    errors.append("it is not main-only")
order = ["design-pack.sh --build", "design-pack.sh --core", "build-design-pack-ref.sh",
         '--force-with-lease="refs/heads/design-pack-live:${current}"', '"$commit:$pin_ref"']
at = [code.rfind(needle) for needle in order]
if -1 in at or at != sorted(at):
    errors.append(f"build, core, commit, leased push and pin are not in order: {at}")
if "--data " in code or "--data\n" in code:
    errors.append("it runs a removed data list")
gates = json.load(open("scripts/ci/workflow_gates.json", encoding="utf-8"))["workflows"]
if gates.get("publish-pack.yml", {}).get("required_contexts") != []:
    errors.append("workflow_gates.json does not record it as non-required")
for error in errors:
    print(f"FAIL: publish-pack.yml: {error}", file=sys.stderr)
sys.exit(1 if errors else 0)
PY
  then
    f=1
  fi
  for path in scripts/publish-record.py scripts/generate-standards.py \
              docs/design/scripts/publish-standards.sh scripts/build-record-ref.sh; do
    if [ ! -f "$path" ]; then
      echo "FAIL: kept publish script is missing: $path" >&2; f=1
    fi
  done
  # No live workflow, script or test names the archived workflow (historical evidence and
  # planning records excluded); the archive README and this harness are the only exceptions.
  hits="$(git grep -l -F -- 'design-pack-publish.yml' -- .github scripts docs/design .claude acceptance ':!scripts/claims/logs' ':!scripts/ci/tests/ci_theatre_phase3.sh' ':!archive' 2>/dev/null || true)"
  if [ -n "$hits" ]; then
    echo "FAIL: live files still name design-pack-publish.yml: $hits" >&2; f=1
  fi
  if [ "$f" -eq 0 ]; then
    ok cut3.3 "design-pack-publish.yml and its guard are archived; publish-record.yml publishes record-live without design-pack-live; publish-pack.yml is the non-required pack writer"
  else
    bad cut3.3 "publisher archive or publish-record rewrite is wrong"
  fi
fi

# ── archive integrity and cut3.4 — required contexts are the kept eight; docs/tests match; kept gates pass ───────────
if [ "$want" = all ] || [ "$want" = cut3.4 ]; then
  f=0
  kept='checks, checks-fast, no-private-refs, secret-scan, image, service-image, web-gate and walk-gate'
  if ! grep -qF -- "$kept" .github/workflows/ci-public.yml; then
    echo "FAIL: ci-public.yml does not state the kept eight required contexts" >&2; f=1
  fi
  if ! grep -qF -- "$kept" docs/plans/03-DELIVERY.md; then
    echo "FAIL: docs/plans/03-DELIVERY.md does not state the kept eight required contexts" >&2; f=1
  fi
  if grep -qE 'requires (\S+ )?design-pack|design-pack, checks-fast|design-pack, checks|verify-key|design-precheck' docs/plans/03-DELIVERY.md; then
    echo "FAIL: docs/plans/03-DELIVERY.md still names a removed context in its required set" >&2; f=1
  fi
  if grep -qE 'name = "(design-pack|design-precheck|verify-key)"|design-pack|design-precheck|verify-key' acceptance/native.toml; then
    echo "FAIL: acceptance/native.toml names a removed context" >&2; f=1
  fi
  if python3 -I - <<'PY'
import json
gates = json.load(open("scripts/ci/workflow_gates.json", encoding="utf-8"))["workflows"]
want = {"checks", "checks-fast", "no-private-refs", "secret-scan", "image", "service-image", "web-gate", "walk-gate"}
got = set()
for entry in gates.values():
    got.update(entry.get("required_contexts") or [])
raise SystemExit(0 if got == want and "design-pack-publish.yml" not in gates else 1)
PY
  then :; else
    echo "FAIL: workflow_gates.json required contexts are not the kept eight or it still lists a deleted workflow" >&2; f=1
  fi
  if ! python3 -I scripts/ci/check-workflow-gates.py --check >/dev/null 2>&1; then
    echo "FAIL: check-workflow-gates.py --check failed" >&2; f=1
  fi
  if [ -f scripts/ci/check-workflow-job-names.py ] \
     && ! python3 -I scripts/ci/check-workflow-job-names.py --no-stale >/dev/null 2>&1; then
    echo "FAIL: check-workflow-job-names.py failed" >&2; f=1
  fi
  for needle in 'check-registry-invariants.py' 'scripts/ci/tests/registry_gen.sh' \
                'actionlint' 'zizmor' 'check-migration-ledger.py' 'id: dco'; do
    if ! grep -qF -- "$needle" <<<"$(job_block policy)"; then
      echo "FAIL: policy lacks kept gate $needle" >&2; f=1
    fi
  done
  # A moved file has no live twin, and the product and deploy checks the data list carried run.
  twins="$(git ls-files archive/ci-theatre | sed 's#^archive/ci-theatre/##' | grep -vx 'README.md' \
    | while IFS= read -r path; do [ ! -e "$path" ] || printf '%s ' "$path"; done)"
  if [ -n "$twins" ]; then
    echo "FAIL: archived files still live: $twins" >&2; f=1
  fi
  fast="$(job_block checks-fast)"
  for needle in media_images image_cache_auth golden_bytes record_ref design_pack_data design_pack_pin \
                acceptance_contexts acceptance_pages acceptance_probes gate_affected_scope gate_1a_end \
                no_second_vector_store verify_project_behavioural_checks; do
    if ! grep -qE "bash scripts/ci/tests/${needle}\.sh\$" <<<"$fast"; then
      echo "FAIL: checks-fast does not run the kept check ${needle}.sh" >&2; f=1
    fi
  done
  for needle in check_acceptance_targets.py test_gate_evidence.py; do
    if ! grep -qF -- "$needle" <<<"$fast"; then
      echo "FAIL: checks-fast does not run the kept check $needle" >&2; f=1
    fi
  done
  if ! bash scripts/ci/tests/ci_theatre_phase4.sh all >/dev/null 2>&1; then
    echo "FAIL: ci_theatre_phase4.sh all failed" >&2; f=1
  fi
  if ! python3 -I scripts/ci/check_ci_manifest.py --check >/dev/null 2>&1; then
    echo "FAIL: check_ci_manifest.py --check failed" >&2; f=1
  fi
  if ! bash scripts/ci/tests/ci_shard_contract.sh >/dev/null 2>&1; then
    echo "FAIL: ci_shard_contract.sh failed" >&2; f=1
  fi
  if [ "$f" -eq 0 ]; then
    ok cut3.4 "the required contexts are the kept eight; docs, native.toml and workflow_gates match; the kept gates pass"
  else
    bad cut3.4 "required-context prose, inventory or a kept gate is wrong"
  fi
fi

if [ "$want" = all ]; then
  echo "ci_theatre_phase3: $pass passed, $fail failed"
fi
[ "$fail" -eq 0 ]
