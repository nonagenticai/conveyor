#!/usr/bin/env bash
# #3332 — offline guards for the measured CI-waste fixes (1,460 runs; 2026-12-23 profile):
#   1. preflight.yml is lint/compile only (no test_after_lint / test_command / service images);
#   2. the checks-build/checks-shard/checks-doc runner-disk reclaim skips when free space is
#      above threshold or paths are absent, removes independent paths in parallel, never walks
#      the tree twice (`du`) and never deletes the cargo cache;
#   3. superseded pull_request runs are guarded: web/walk/ci-public concurrency keeps the
#      merge_group/push-main protections, walk-gate and proof carry the head-freshness skip;
#   4. walk.yml narrows crates/actions/** to crates/actions/src/** (test-only edits no longer
#      pay the 50-minute Playwright suite) while keeping the manifest/Dockerfile build triggers;
#   5. proof.yml keeps its required Cargo.toml/Cargo.lock triggers and one pinned rust-cache;
#   6. issue-registry.yml drops label churn and wires the 30-minute burst throttle;
#   7. the automated issue-registry refresh PR is exempt from the four closure carrier checks;
#   8. the ci nextest profile inherits default and checks-shard runs the runtime-balanced shard plan.
#
# @verify=GATEFIX.12.1 preflight.yml is lint/compile only (no test_after_lint, test_command or service images)
# @verify=GATEFIX.12.2 runner-disk reclaim skips when free space is high or paths are absent, runs paths in parallel, never walks with du and never deletes the cargo cache
# @verify=GATEFIX.12.3 superseded pull_request runs are guarded: head-freshness skip and concurrency keeping the main/merge_group protections
# @verify=GATEFIX.12.4 walk/proof filters, issue-registry throttle and registry-PR exemption, and the runtime-balanced shard plan
#
# Reads workflows/scripts; no network, no compile, seconds.
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

for arg in "$@"; do
  case "$arg" in
    GATEFIX.12.1|GATEFIX.12.2|GATEFIX.12.3|GATEFIX.12.4) ;;
    *) echo "ci_waste_guards: unknown argument: $arg" >&2; exit 2 ;;
  esac
done

fail=0

# ── helper behaviour: head-freshness is fail-open and detects a moved PR head ────────────────
tmp="$(mktemp -d "${TMPDIR:-/tmp}/ci-waste-guards.XXXXXX")"
trap 'rm -rf "$tmp"' EXIT
fakebin="$tmp/bin"
mkdir -p "$fakebin"
cat >"$fakebin/gh" <<'SH'
#!/usr/bin/env bash
# Fake pulls API: print the sha in FAKE_GH_SHA; fail when FAKE_GH_FAIL is set.
if [ -n "${FAKE_GH_FAIL:-}" ]; then exit 1; fi
printf '%s\n' "${FAKE_GH_SHA:-}"
SH
chmod +x "$fakebin/gh"

run_fresh() { # env assignments...
  env -u HEAD_SHA PATH="$fakebin:$PATH" REPO=nonagenticai/conveyor PR_NUMBER=1 HEAD_SHA=aaaa "$@" \
    bash scripts/ci/head-freshness.sh
}

head_ok=1
if [ "$(run_fresh FAKE_GH_SHA=aaaa)" != "fresh" ]; then
  echo "FAIL: head-freshness did not report fresh for the current sha"; head_ok=0; fail=1
fi
if [ "$(run_fresh FAKE_GH_SHA=bbbb)" != "superseded" ]; then
  echo "FAIL: head-freshness did not report superseded for a moved head"; head_ok=0; fail=1
fi
if [ "$(run_fresh FAKE_GH_FAIL=1)" != "fresh" ]; then
  echo "FAIL: head-freshness is not fail-open on API failure"; head_ok=0; fail=1
fi
if [ "$(env -u PR_NUMBER -u HEAD_SHA -u REPO PATH="$fakebin:$PATH" bash scripts/ci/head-freshness.sh)" != "fresh" ]; then
  echo "FAIL: head-freshness is not fail-open on missing inputs"; head_ok=0; fail=1
fi
if [ "$head_ok" -eq 1 ]; then
  echo "ok: head-freshness detects a superseded PR head and fails open on lookup errors"
fi

# ── helper behaviour: registry-pr-exempt matches only automation/issue-registry-* ───────────
exempt_ok=1
if GITHUB_HEAD_REF=automation/issue-registry-20261223T141426Z \
  bash scripts/ci/registry-pr-exempt.sh; then :; else
  echo "FAIL: registry-pr-exempt did not match automation/issue-registry-*"; exempt_ok=0; fail=1
fi
for ref in issue/3332-local-gate-scripts automation/other-20261223 lane/x; do
  if GITHUB_HEAD_REF="$ref" bash scripts/ci/registry-pr-exempt.sh; then
    echo "FAIL: registry-pr-exempt matched non-registry ref $ref"; exempt_ok=0; fail=1
  fi
done
if env -u GITHUB_HEAD_REF -u PR_HEAD_REF bash scripts/ci/registry-pr-exempt.sh; then
  echo "FAIL: registry-pr-exempt matched with no head ref"; exempt_ok=0; fail=1
fi
for script in closure_reviews.sh closure_item_owner.sh t17_gate.sh; do
  out=""
  if out="$(GITHUB_HEAD_REF=automation/issue-registry-20261223T134907Z bash "scripts/ci/tests/$script" 2>&1)"; then
    if printf '%s\n' "$out" | grep -q 'exempt automation/issue-registry'; then :; else
      echo "FAIL: $script exemption was silent"; exempt_ok=0; fail=1
    fi
  else
    echo "FAIL: $script did not exempt the registry refresh PR"
    printf '%s\n' "$out"
    exempt_ok=0; fail=1
  fi
done
if [ "$exempt_ok" -eq 1 ]; then
  echo "ok: registry-pr-exempt matches only automation/issue-registry-* and exempts the four closure checks"
fi

# ── workflow/config guards, grouped by GATEFIX scenario ─────────────────────────────────────
status_file="$tmp/groups.status"
py_rc=0
python3 -I - "$status_file" <<'PY' || py_rc=$?
import re
import sys
import tomllib
from pathlib import Path

status_path = sys.argv[1]
problems: list[tuple[str, str]] = []
GROUPS = ("GATEFIX.12.1", "GATEFIX.12.2", "GATEFIX.12.3", "GATEFIX.12.4")


def check(group: str, condition: bool, message: str) -> None:
    if not condition:
        problems.append((group, message))


def read(path: str) -> str:
    return Path(path).read_text(encoding="utf-8")


def active(text: str) -> str:
    return "\n".join(line for line in text.splitlines() if not line.lstrip().startswith("#"))


def job_block(text: str, name: str, group: str) -> str:
    lines = text.splitlines()
    start = next((i for i, line in enumerate(lines) if line.rstrip() == f"  {name}:"), None)
    if start is None:
        problems.append((group, f"missing job {name}"))
        return ""
    end = next(
        (
            i
            for i in range(start + 1, len(lines))
            if re.match(r"^  \S", lines[i]) and not lines[i].startswith("    ")
        ),
        len(lines),
    )
    return "\n".join(lines[start:end])


def step_block(job: str, needle: str, group: str) -> str:
    lines = job.splitlines()
    start = next((i for i, line in enumerate(lines) if line.strip().startswith("- name:") and needle in line), None)
    if start is None:
        problems.append((group, f"missing step containing {needle!r}"))
        return ""
    end = len(lines)
    for i in range(start + 1, len(lines)):
        if re.match(r"^      -( name| uses):", lines[i]):
            end = i
            break
    return "\n".join(lines[start:end])


preflight = read(".github/workflows/preflight.yml")
G1 = "GATEFIX.12.1"
check(G1, "nonagenticai/ci-workflows/.github/workflows/rust-preflight.yml@8a486b5a65243882d96d9f84772597016b87f927" in preflight,
      "preflight.yml lost the pinned rust-preflight SHA")
check(G1, "cache_shared_key: checks" in preflight, "preflight.yml lost cache_shared_key: checks")
check(G1, re.search(r"(?m)^      timeout_minutes: 75$", preflight) is not None,
      "preflight.yml lost the 75-minute lint/compile budget")
check(G1, re.search(r"(?m)^\s+test_after_lint:\s*true\s*$", active(preflight)) is None,
      "preflight.yml still enables test_after_lint (duplicates the ci shards; #3332)")
check(G1, "test_command:" not in active(preflight), "preflight.yml still passes test_command")
check(G1, "needs_redis:" not in active(preflight), "preflight.yml still starts Redis for tests")
check(G1, "postgres_image:" not in active(preflight), "preflight.yml still passes a test postgres image")

ci = read(".github/workflows/ci-public.yml")
G2 = "GATEFIX.12.2"
for job_name in ("checks-build", "checks-shard", "checks-doc"):
    block = job_block(ci, job_name, G2)
    reclaim = step_block(block, "reclaim the runner disk", G2)
    check(G2, "free_kb=$(df -Pk /" in reclaim and "min_free_kb=" in reclaim,
          f"{job_name} reclaim lacks the free-space threshold skip")
    check(G2, "compgen -G" in reclaim and "already absent" in reclaim,
          f"{job_name} reclaim does not skip absent paths")
    check(G2, 'sudo rm -rf -- "$path" &' in reclaim and 'wait "$pid"' in reclaim,
          f"{job_name} reclaim is not parallel (background rm + wait)")
    check(G2, "docker image prune -af" in reclaim and "&" in reclaim,
          f"{job_name} reclaim does not run docker prune in parallel")
    check(G2, reclaim.count("df -h /") >= 2, f"{job_name} reclaim lost df -h / before/after")
    check(G2, "du " not in active(reclaim), f"{job_name} reclaim walks a tree with du")
    check(G2, re.search(r"rm\s+-rf[^\n]*cargo|\.cargo|CARGO_HOME", active(reclaim)) is None,
          f"{job_name} reclaim touches the cargo cache")
shard_reclaim = step_block(job_block(ci, "checks-shard", G2), "reclaim the runner disk", G2)
check(G2, "/opt/google" not in active(shard_reclaim).split("paths=(", 1)[1].split(")", 1)[0],
      "checks-shard reclaim would delete the preinstalled Chrome the media tests need")
doc_reclaim = step_block(job_block(ci, "checks-doc", G2), "reclaim the runner disk", G2)
check(G2, "/opt/google" in doc_reclaim, "checks-doc reclaim lost its /opt/google cleanup")

# ── 3. supersession guards ───────────────────────────────────────────────────────────────────
G3 = "GATEFIX.12.3"
walk = read(".github/workflows/walk.yml")
proof = read(".github/workflows/proof.yml")
check(G3, "group: walk-${{ github.ref }}" in walk, "walk concurrency group changed")
check(G3, "cancel-in-progress: ${{ github.ref != 'refs/heads/main' && github.event_name != 'merge_group' }}" in walk,
      "walk concurrency lost its main/merge_group no-cancel guard")
check(G3, "id: freshness" in walk and "if: ${{ github.event_name == 'pull_request' }}" in walk,
      "walk.yml lacks the pull_request head-freshness step")
check(G3, "SUPERSEDED: ${{ steps.freshness.outputs.superseded }}" in walk,
      "walk classify step does not consume the freshness output")
check(G3, "is superseded" in walk and "walk=false for this old commit" in walk,
      "walk freshness guard does not short-circuit the suite")
check(G3, "github.event_name == 'pull_request'" in proof,
      "proof concurrency does not restrict cancellation to pull_request (and non-main push)")
check(G3, "github.ref != 'refs/heads/main'" in proof,
      "proof concurrency lacks the push-main no-cancel guard")
check(G3, "  freshness:\n" in proof and "if: ${{ github.event_name == 'pull_request' }}" in job_block(proof, "freshness", G3),
      "proof.yml lacks the pull_request freshness job")
check(G3, "needs: [freshness]" in job_block(proof, "proof", G3)
      and "needs.freshness.outputs.superseded != 'true'" in job_block(proof, "proof", G3),
      "proof job does not depend on the freshness guard")
check(G3, re.search(r"(?m)^\s*cancel-in-progress:\s*true\s*$", active(proof)) is None,
      "proof.yml uses unconditional cancel-in-progress")
check(G3, "head-freshness.sh" in walk and "head-freshness.sh" in proof,
      "freshness workflows do not call scripts/ci/head-freshness.sh")

# ── 4. walk path scope ───────────────────────────────────────────────────────────────────────
G4 = "GATEFIX.12.4"
check(G4, '- "crates/actions/**"' not in walk, "walk push filter still matches all of crates/actions/**")
check(G4, '- "crates/actions/src/**"' in walk, "walk push filter lost crates/actions/src/**")
check(G4, "crates/actions/src/" in walk and "|crates/actions/|" not in walk,
      "walk classify still matches all of crates/actions/")
for path in ("apps/walk/**", "crates/walk-world/**", "apps/web/src/app.rs", "scripts/walk-local.sh"):
    check(G4, f'- "{path}"' in walk, f"walk push filter lost {path}")
check(G4, "Cargo\\.toml$" in walk and "Cargo\\.lock$" in walk and "Dockerfile$" in walk,
      "walk classify lost the manifest/Dockerfile build triggers (PRE.4 / #1675)")

# ── 5. proof triggers/cache ──────────────────────────────────────────────────────────────────
proof_active = active(proof)
check(G4, proof_active.count("Swatinem/rust-cache@d1527c8f67ef9af357290475d4af4b0fab8f12e0") == 1,
      "proof.yml must carry exactly one pinned rust-cache step")
check(G4, "Cargo.toml', 'Cargo.lock'" in proof,
      "proof.yml lost Cargo.toml/Cargo.lock triggers although its cargo builds depend on them")

# ── 6. issue-registry debounce ───────────────────────────────────────────────────────────────
issue_registry = read(".github/workflows/issue-registry.yml")
types = re.search(r"(?m)^    types:\s*\[([^\]]*)\]", issue_registry)
check(G4, types is not None, "issue-registry.yml has no issues.types filter")
if types:
    names = [name.strip() for name in types.group(1).split(",")]
    # #3332 drops label churn; #3344 adds `edited` (body edits change registry rows) — state +
    # edit only, never labeled/unlabeled.
    check(G4, names == ["opened", "edited", "closed", "reopened"],
          f"issue-registry.yml issues.types is {names}, want state+edit [opened, edited, closed, reopened]")
check(G4, "id: throttle" in issue_registry and "registry-throttle.sh" in issue_registry
      and "1800" in issue_registry,
      "issue-registry.yml does not wire the 30-minute registry-throttle burst guard")
check(G4, issue_registry.count("steps.throttle.outputs.decision != 'skip'") >= 2,
      "issue-registry refresh steps are not gated on the throttle decision")
check(G4, "pull-requests: read" in job_block(issue_registry, "refresh", G4),
      "issue-registry refresh lacks pull-requests: read for the throttle lookup")
check(G4, "cancel-in-progress: false" in issue_registry, "issue-registry concurrency must not cancel mid-run")
# @verify=ciflow.refresh.3 — the hard-age supersede input stays wired and the token scope is untouched
check(G4, "$created_epoch" in issue_registry and "7200" in issue_registry
      and "gh pr close" in issue_registry,
      "issue-registry.yml lost the hard-age throttle input or the stale-red refresh PR supersede")

# ── 7. registry PR exemption ─────────────────────────────────────────────────────────────────
for script in (
    "scripts/ci/tests/closure_reviews.sh",
    "scripts/ci/tests/closure_item_owner.sh",
    "scripts/ci/tests/t17_gate.sh",
    "scripts/ci/tests/standing_gates.sh",
):
    check(G4, "registry-pr-exempt.sh" in read(script), f"{script} does not call registry-pr-exempt.sh")
check(G4, "GH_TOKEN: ${{ github.token }}" in ci and "MERGE_GROUP_HEAD_REF: ${{ github.event.merge_group.head_ref }}" in ci,
      "design-data step does not export the merge_group head ref/token for the exemption lookup")

# ── 8. ci nextest profile and runtime-balanced shard plan ────────────────────────────────────
config = tomllib.loads(read(".config/nextest.toml"))
ci_profile = (config.get("profile") or {}).get("ci") or {}
check(G4, ci_profile.get("inherits") == "default", "nextest ci profile no longer inherits default")
shard_job = active(job_block(ci, "checks-shard", G4))
check(G4, "name: shard-plan" in shard_job and "scripts/ci/shard_plan.py --plan" in shard_job
      and '-E "$filter_expr"' in shard_job,
      "checks-shard no longer runs the runtime-balanced shard plan (#3374)")
check(G4, "--profile ci" in shard_job, "checks-shard no longer runs the ci profile")

statuses = {group: "ok" for group in GROUPS}
for group, message in problems:
    statuses[group] = "fail"
    print(f"FAIL: {message}")
with open(status_path, "w", encoding="utf-8") as handle:
    for group in GROUPS:
        handle.write(f"{group}={statuses[group]}\n")
if problems:
    raise SystemExit(1)
PY

group_ok() { [ -f "$status_file" ] && [ "$(sed -n "s/^$1=//p" "$status_file" 2>/dev/null | head -1)" = "ok" ]; }
g12_1=0; if group_ok GATEFIX.12.1; then g12_1=1; fi
g12_2=0; if group_ok GATEFIX.12.2; then g12_2=1; fi
g12_3=0; if group_ok GATEFIX.12.3; then g12_3=1; fi
g12_4=0; if group_ok GATEFIX.12.4; then g12_4=1; fi

if [ "$py_rc" -ne 0 ]; then fail=1; fi
if [ "$g12_1" -eq 1 ]; then
  echo "ok: GATEFIX.12.1 preflight.yml is lint/compile only (no test_after_lint, test_command or service images)"
else fail=1; fi
if [ "$g12_2" -eq 1 ]; then
  echo "ok: GATEFIX.12.2 runner-disk reclaim skips on high free space and absent paths, removes paths in parallel, never walks with du and never deletes the cargo cache"
else fail=1; fi
if [ "$g12_3" -eq 1 ] && [ "$head_ok" -eq 1 ]; then
  echo "ok: GATEFIX.12.3 superseded pull_request runs are guarded: head-freshness skips a moved head and concurrency keeps the main/merge_group protections"
else fail=1; fi
if [ "$g12_4" -eq 1 ] && [ "$exempt_ok" -eq 1 ]; then
  echo "ok: GATEFIX.12.4 walk/proof filters, issue-registry throttle and registry-PR exemption, and the runtime-balanced shard plan"
  echo "ok: ciflow.refresh.3 issue-registry hard-age supersede wiring and the scoped token guards are intact"
else fail=1; fi

if [ "$fail" -ne 0 ]; then
  echo "ci_waste_guards: FAILED" >&2
  exit 1
fi
echo "ci_waste_guards: ok"
