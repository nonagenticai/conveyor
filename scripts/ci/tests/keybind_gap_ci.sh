#!/usr/bin/env bash
# keybind_gap_ci.sh — gap unit #3415: bind the unbound closed-unit @verify keys of the CI
# shards, merge queue, budgets and design-pack build-state area (#1907 #1947 #1978 #1993 #2044
# #2193 #2546 #2570 #2635 #2805 #3281) to dedicated offline checks.
#
# Strict owner ruling 2026-12-22: no legacy tagging of successor keys on existing tests; each
# check here is a dedicated new check for the closed unit's scenarios (or the successor
# contract that replaced a retired mechanism, named in the verdict description).
#
# Offline and deterministic: no network, no gh (a stub is used for the forced catch-up), no
# database, no Rust compile, no Playwright. Every verdict line carries its id literally so
# `python3 scripts/ci/verify_id_audit.py scripts/ci/tests/keybind_gap_ci.sh` classes every
# declared id emitted.
#
# The one exception is #1993 `suite-stays-green`: its scenario is the full Playwright suite's
# CI outcome, so it runs only when asked (`KBR.CI.1993` / `suite-stays-green`, optional JUnit
# report path) against the real JUnit report the `web` workflow writes — the post-suite step
# in .github/workflows/web.yml runs this block. It is omitted from the no-argument offline
# run (no report exists in checks-fast) and never reports ok without a report on disk.
#
# @verify=KBR.CI.1907
# @verify=shard-disk.1
# @verify=KBR.CI.1947
# @verify=gate-reclaim.1
# @verify=KBR.CI.1978
# @verify=B3.1
# @verify=KBR.CI.1993
# @verify=suite-stays-green
# @verify=KBR.CI.2044
# @verify=packlint.1
# @verify=KBR.CI.2193
# @verify=PANDOC.1
# @verify=KBR.CI.2546
# @verify=CI-SHARD-SPLIT.1
# @verify=CI-SHARD-SPLIT.2
# @verify=CI-SHARD-SPLIT.3
# @verify=KBR.CI.2570
# @verify=BUILDSTATE.4-coverage-reads-index
# @verify=BUILDSTATE.4-no-pinned-total
# @verify=KBR.CI.2635
# @verify=CI-COST.1
# @verify=KBR.CI.2805
# @verify=ci-flow.affected-shards.3
# @verify=ci-flow.affected-shards.4
# @verify=KBR.CI.3281
# @verify=CI-LATENCY.4
#
# Usage: bash scripts/ci/tests/keybind_gap_ci.sh [<id>] [<junit.xml>]
#        (no argument checks every offline scenario; KBR.CI.1993/suite-stays-green reads the
#         JUnit report at <junit.xml>, default apps/web/test-results/junit.xml)
set -uo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
cd "$ROOT" || exit 2

only="${1:-}"
case "$only" in
  ""|KBR.CI.1907|shard-disk.1|KBR.CI.1947|gate-reclaim.1|KBR.CI.1978|B3.1|KBR.CI.1993|suite-stays-green|KBR.CI.2044|packlint.1|KBR.CI.2193|PANDOC.1|KBR.CI.2546|CI-SHARD-SPLIT.1|CI-SHARD-SPLIT.2|CI-SHARD-SPLIT.3|KBR.CI.2570|BUILDSTATE.4-coverage-reads-index|BUILDSTATE.4-no-pinned-total|KBR.CI.2635|CI-COST.1|KBR.CI.2805|ci-flow.affected-shards.3|ci-flow.affected-shards.4|KBR.CI.3281|CI-LATENCY.4) ;;
  *) echo "keybind_gap_ci: unknown id: $only" >&2; exit 2 ;;
esac

fail=0
ok() { printf 'ok: %s %s\n' "$1" "$2"; }
bad() { printf 'FAIL: %s %s\n' "$1" "$2"; fail=1; }

# ── #1907 — checks-shard disk account before the suite and on failure (shard-disk.1) ─────────
if [ -z "$only" ] || [ "$only" = "KBR.CI.1907" ] || [ "$only" = "shard-disk.1" ]; then
  p=0
  if ! python3 -I - "$ROOT" <<'PY'
import os
import re
import subprocess
import sys
import tempfile
from pathlib import Path

root = Path(sys.argv[1])
lines = (root / ".github/workflows/ci-public.yml").read_text(encoding="utf-8").splitlines()


def job_block(lines, name):
    start = next((i for i, line in enumerate(lines) if line.rstrip() == f"  {name}:"), None)
    if start is None:
        raise SystemExit(f"FAIL: no job {name}")
    end = next(
        (i for i in range(start + 1, len(lines)) if re.match(r"^  \S", lines[i])),
        len(lines),
    )
    return lines[start:end]


block = job_block(lines, "checks-shard")
i = next((i for i, line in enumerate(block) if line.strip().startswith("DISK_ACCOUNT:")), None)
if i is None:
    raise SystemExit("FAIL: checks-shard has no DISK_ACCOUNT env")
base = len(block[i]) - len(block[i].lstrip())
body = []
j = i + 1
while j < len(block):
    line = block[j]
    if line.strip() and (len(line) - len(line.lstrip())) <= base:
        break
    body.append(line)
    j += 1
nonempty = [line for line in body if line.strip()]
indent = min(len(line) - len(line.lstrip()) for line in nonempty)
account = "\n".join(line[indent:] for line in body)

required = (
    "df -h / /tmp",
    "docker system df",
    "/var/lib/postgresql/data/pg_wal",
    "pg_database_size(datname)",
    'du -x -h -d 1 "$GITHUB_WORKSPACE"',
    "sort -rh | head -10",
    "8388608",
    "::warning",
    "exit 0",
)
missing = [needle for needle in required if needle not in account]
if missing:
    raise SystemExit(f"FAIL: DISK_ACCOUNT lacks probes: {missing}")


def step_start(fragment):
    return next(
        idx
        for idx, line in enumerate(block)
        if line.startswith("      - name:") and fragment in line
    )


before = step_start("disk account (before the suite)")
nextest = step_start("nextest run")
failure = step_start("disk account (on failure)")
if not before < nextest < failure:
    raise SystemExit("FAIL: the disk account steps do not bracket the suite")
before_slice = "\n".join(block[before : before + 8])
fail_slice = "\n".join(block[failure : failure + 10])
for label, text in (("before", before_slice), ("failure", fail_slice)):
    if 'bash -c "$DISK_ACCOUNT" || true' not in text:
        raise SystemExit(f"FAIL: the {label} account step does not invoke DISK_ACCOUNT best-effort")
    if not re.search(r"^\s*exit 0\s*$", text, re.M):
        raise SystemExit(f"FAIL: the {label} account step does not exit 0")
if "if: failure()" not in fail_slice:
    raise SystemExit("FAIL: the failure account step lacks if: failure()")

# Execute the workflow's own DISK_ACCOUNT block with stubbed probes: low disk warns and exits
# 0; a failing probe set still exits 0 and does not warn when the disk is roomy.
with tempfile.TemporaryDirectory() as raw:
    tmp = Path(raw)
    binp = tmp / "bin"
    binp.mkdir()
    (binp / "docker").write_text(
        "#!/usr/bin/env bash\n"
        'if [ "${DOCKER_FAIL:-0}" = "1" ]; then exit 1; fi\n'
        'case "$*" in\n'
        '  "system df") echo "TYPE TOTAL ACTIVE SIZE"; echo "Images 3 1 12GB";;\n'
        '  *pg_wal*) echo "20M /var/lib/postgresql/data"; echo "40M /var/lib/postgresql/data/pg_wal";;\n'
        '  *pg_database_size*) echo "5|128 MB";;\n'
        '  *) echo "docker-stub $*";;\n'
        "esac\n",
        encoding="utf-8",
    )
    (binp / "df").write_text(
        "#!/usr/bin/env bash\n"
        'if [ "${1:-}" = "-Pk" ]; then\n'
        "  printf 'Filesystem 1024-blocks Used Available Capacity Mounted on\\n"
        "/dev/root 100000000 90000000 %s 90%% /\\n' \"${DF_FREE_KB:-4194304}\"\n"
        "else\n"
        '  echo "Filesystem Size Used Avail Use% Mounted on"\n'
        '  echo "/dev/root 100G 80G 20G 80% /"\n'
        '  echo "tmpfs 1G 0 1G 0% /tmp"\n'
        "fi\n",
        encoding="utf-8",
    )
    (binp / "du").write_text('#!/usr/bin/env bash\necho "2.0G\\t/tmp/workspace"\n', encoding="utf-8")
    for path in binp.iterdir():
        os.chmod(path, 0o755)
    workspace = tmp / "ws"
    (workspace / "target").mkdir(parents=True)
    base_env = {
        "PATH": f"{binp}:/usr/bin:/bin:/usr/sbin:/sbin",
        "HOME": str(tmp),
        "GITHUB_WORKSPACE": str(workspace),
    }
    low_env = dict(base_env, PHASE="before the suite", DF_FREE_KB="4194304")
    low = subprocess.run(["bash", "-c", account], env=low_env, capture_output=True, text=True)
    if low.returncode != 0:
        raise SystemExit(f"FAIL: the low-disk account exited {low.returncode}: {low.stderr}")
    for needle in (
        "=== disk account: before the suite",
        "--- docker system df",
        "--- ci-pg PGDATA and WAL",
        "--- database count and total size",
        "--- largest directories under the workspace",
        "5|128 MB",
        "::warning title=Low runner disk",
        "threshold 8 GB",
    ):
        if needle not in low.stdout:
            raise SystemExit(f"FAIL: the account output lacks {needle!r}")
    high_env = dict(base_env, PHASE="on failure", DF_FREE_KB="20971520", DOCKER_FAIL="1")
    high = subprocess.run(["bash", "-c", account], env=high_env, capture_output=True, text=True)
    if high.returncode != 0:
        raise SystemExit(f"FAIL: the failing-probe account exited {high.returncode}: {high.stderr}")
    if "=== disk account: on failure" not in high.stdout:
        raise SystemExit("FAIL: the failure-phase account did not name its phase")
    if "::warning" in high.stdout:
        raise SystemExit("FAIL: the account warned on a roomy 20 GB disk")
print("ok: the disk account ran before the suite and on failure with stubbed probes")
PY
  then
    p=1
  fi
  if [ "$p" -eq 0 ]; then
    ok "shard-disk.1" "checks-shard runs the DISK_ACCOUNT probes before the suite and on failure (executed with stub probes: low disk warns, probes best-effort, exit 0)"
    ok "KBR.CI.1907" "closed-unit #1907 scenario shard-disk.1 is bound"
  else
    bad "shard-disk.1" "the checks-shard disk account check failed"
    bad "KBR.CI.1907" "closed-unit #1907 scenario shard-disk.1 failed"
  fi
fi

# ── #1947 — merge-group gate reclaims the runner disk before Postgres/compile (gate-reclaim.1)
if [ -z "$only" ] || [ "$only" = "KBR.CI.1947" ] || [ "$only" = "gate-reclaim.1" ]; then
  p=0
  if ! python3 -I - "$ROOT" <<'PY'
import re
import sys
from pathlib import Path

root = Path(sys.argv[1])
lines = (root / ".github/workflows/ci-public.yml").read_text(encoding="utf-8").splitlines()


def job_block(lines, name):
    start = next((i for i, line in enumerate(lines) if line.rstrip() == f"  {name}:"), None)
    if start is None:
        raise SystemExit(f"FAIL: no job {name}")
    end = next(
        (i for i in range(start + 1, len(lines)) if re.match(r"^  \S", lines[i])),
        len(lines),
    )
    return lines[start:end]


def steps(block):
    out = []
    current = None
    for line in block:
        if re.match(r"^      - ", line):
            current = [line]
            out.append(current)
        elif current is not None:
            current.append(line)
    return out


def active(lines_):
    return "\n".join(line for line in lines_ if not line.lstrip().startswith("#"))


merge = job_block(lines, "checks-merge")
merge_active = active(merge)
needs = next((line for line in merge if line.strip().startswith("needs:")), "")
for needed in ("checks-build", "checks-shard", "checks-doc"):
    if needed not in needs:
        raise SystemExit(f"FAIL: checks-merge does not need {needed}")
if "github.event_name == 'merge_group'" not in merge_active:
    raise SystemExit("FAIL: checks-merge is not the merge_group aggregate")
for forbidden in ("docker run", "gate-affected"):
    if forbidden in merge_active:
        raise SystemExit(f"FAIL: checks-merge is no longer a thin aggregate ({forbidden})")
if re.search(r"\bcargo\s+(build|test|nextest|clippy|archive|run)\b", merge_active):
    raise SystemExit("FAIL: checks-merge runs a compiling cargo command")
for required in ("checks-build finished", "checks-shard finished", "checks-doc finished"):
    if required not in merge_active:
        raise SystemExit(f"FAIL: checks-merge does not gate on {required}")

for job in ("checks-build", "checks-shard", "checks-doc"):
    block = job_block(lines, job)
    st = steps(block)
    reclaim_index = None
    reclaim_text = ""
    for idx, step in enumerate(st):
        text = active(step)
        if "name: reclaim the runner disk" in text:
            reclaim_index = idx
            reclaim_text = text
            break
    if reclaim_index is None:
        raise SystemExit(f"FAIL: {job} carries no reclaim step")
    dangerous = []
    for idx, step in enumerate(st):
        if idx == reclaim_index:
            continue
        text = active(step)
        if (
            "docker run" in text
            or re.search(r"\bcargo\s+(build|test|nextest|clippy|archive|run)\b", text)
            or "gate-affected" in text
        ):
            dangerous.append(idx)
    if not dangerous or reclaim_index >= min(dangerous):
        raise SystemExit(f"FAIL: {job} reclaim step {reclaim_index} is not before {dangerous}")
    for needle in (
        "sudo rm -rf",
        "/opt/hostedtoolcache",
        "/usr/share/dotnet",
        "/opt/ghc",
        "/usr/local/lib/android",
        "docker image prune -af",
    ):
        if needle not in reclaim_text:
            raise SystemExit(f"FAIL: {job} reclaim step does not remove {needle}")
print("ok: every merge_group gate job reclaims the runner disk before Postgres/compile")
PY
  then
    p=1
  fi
  if [ "$p" -eq 0 ]; then
    ok "gate-reclaim.1" "the merge_group gate jobs (checks-build, checks-shard, checks-doc behind checks-merge) reclaim the unused toolchains and prune Docker images before Postgres/compile; checks-merge is the thin aggregate"
    ok "KBR.CI.1947" "closed-unit #1947 scenario gate-reclaim.1 is bound"
  else
    bad "gate-reclaim.1" "the merge-group reclaim check failed"
    bad "KBR.CI.1947" "closed-unit #1947 scenario gate-reclaim.1 failed"
  fi
fi

# ── #1978 — a forced catch-up dispatches both daily workflows (B3.1) ─────────────────────────
if [ -z "$only" ] || [ "$only" = "KBR.CI.1978" ] || [ "$only" = "B3.1" ]; then
  p=0
  if ! python3 -I - "$ROOT" <<'PY'
import os
import subprocess
import sys
import tempfile
from pathlib import Path

root = Path(sys.argv[1])
yml = (root / ".github/workflows/assurance-catchup.yml").read_text(encoding="utf-8")
lines = yml.splitlines()

for needle in (
    'cron: "45 * * * *"',
    "force:",
    "stale_after_hours:",
    "actions: write",
    "contents: read",
    "FORCE: ${{ inputs.force || 'false' }}",
):
    if needle not in yml:
        raise SystemExit(f"FAIL: assurance-catchup.yml lacks {needle!r}")

idx = next((i for i, line in enumerate(lines) if "name: dispatch the stale daily workflows" in line), None)
if idx is None:
    raise SystemExit("FAIL: no dispatch step in assurance-catchup.yml")
run_idx = next(j for j in range(idx + 1, min(idx + 20, len(lines))) if lines[j].strip() == "run: |")
base = len(lines[run_idx]) - len(lines[run_idx].lstrip())
body = []
k = run_idx + 1
while k < len(lines):
    line = lines[k]
    if line.strip() and (len(line) - len(line.lstrip())) <= base:
        break
    body.append(line)
    k += 1
indent = min(len(line) - len(line.lstrip()) for line in body if line.strip())
script = "\n".join(line[indent:] for line in body)

with tempfile.TemporaryDirectory() as raw:
    tmp = Path(raw)
    binp = tmp / "bin"
    binp.mkdir()
    gh = binp / "gh"
    gh.write_text(
        "#!/usr/bin/env bash\nset -euo pipefail\n"
        'printf "%s\\n" "$*" >> "$GH_LOG"\n'
        'case "$*" in\n'
        '  "run list"*) echo "[]";;\n'
        '  "workflow run"*) :;;\n'
        '  *) echo "gh stub: unexpected call: $*" >&2; exit 9;;\n'
        "esac\n",
        encoding="utf-8",
    )
    os.chmod(gh, 0o755)
    log = tmp / "gh.log"
    log.write_text("", encoding="utf-8")
    env = dict(os.environ)
    env.update(
        {
            "PATH": f"{binp}:{os.environ.get('PATH', '/usr/bin:/bin')}",
            "HOME": str(tmp),
            "GH_LOG": str(log),
            "GH_TOKEN": "test-token",
            "FORCE": "true",
            "STALE_AFTER_HOURS": "26",
        }
    )
    result = subprocess.run(["bash", "-c", script], cwd=str(root), env=env, capture_output=True, text=True)
    if result.returncode != 0:
        raise SystemExit(f"FAIL: forced catch-up exited {result.returncode}: {result.stderr}")
    logged = log.read_text(encoding="utf-8").splitlines()
    if "workflow run acceptance.yml -f skip_commands=true" not in logged:
        raise SystemExit(f"FAIL: forced catch-up did not dispatch acceptance.yml: {logged}")
    if "workflow run pmo-review.yml" not in logged:
        raise SystemExit(f"FAIL: forced catch-up did not dispatch pmo-review.yml: {logged}")
    if result.stdout.count("forced by the operator -> dispatch") != 2:
        raise SystemExit(f"FAIL: forced decisions not named twice: {result.stdout}")
print("ok: the workflow FORCE path dispatched both daily workflows through a gh stub")
PY
  then
    p=1
  fi
  if [ "$p" -eq 0 ]; then
    ok "B3.1" "the assurance-catchup workflow's force path dispatches acceptance.yml (-f skip_commands=true) and pmo-review.yml together (executed offline through a gh stub; the live forced-dispatch runs are recorded on #1978)"
    ok "KBR.CI.1978" "closed-unit #1978 scenario B3.1 is bound"
  else
    bad "B3.1" "the forced catch-up dispatch check failed"
    bad "KBR.CI.1978" "closed-unit #1978 scenario B3.1 failed"
  fi
fi

# ── #2044 — conveyor-pack has no unused conveyor-actions dependency (packlint.1) ─────────────
if [ -z "$only" ] || [ "$only" = "KBR.CI.2044" ] || [ "$only" = "packlint.1" ]; then
  p=0
  if ! python3 -I - "$ROOT" <<'PY'
import json
import re
import subprocess
import sys
import tomllib
from pathlib import Path

root = Path(sys.argv[1])
manifest = tomllib.loads((root / "crates/pack/Cargo.toml").read_text(encoding="utf-8"))
if manifest.get("package", {}).get("name") != "conveyor-pack":
    raise SystemExit("FAIL: crates/pack/Cargo.toml is not the conveyor-pack manifest")
for section in ("dependencies", "dev-dependencies", "build-dependencies"):
    deps = manifest.get(section) or {}
    if "conveyor-actions" in deps or "conveyor_actions" in deps:
        raise SystemExit(f"FAIL: crates/pack {section} still declares conveyor-actions")
uses = []
for path in sorted((root / "crates/pack").rglob("*.rs")):
    if re.search(r"\bconveyor_actions\b", path.read_text(encoding="utf-8", errors="ignore")):
        uses.append(str(path.relative_to(root)))
if uses:
    raise SystemExit(f"FAIL: crates/pack still references conveyor_actions: {uses}")

metadata = subprocess.run(
    ["cargo", "metadata", "--no-deps", "--format-version", "1"],
    cwd=str(root),
    capture_output=True,
    text=True,
)
if metadata.returncode != 0:
    raise SystemExit(f"FAIL: cargo metadata failed: {metadata.stderr[:300]}")
data = json.loads(metadata.stdout)
package = next((p for p in data.get("packages", []) if p.get("name") == "conveyor-pack"), None)
if package is None:
    raise SystemExit("FAIL: cargo metadata has no conveyor-pack package")
dep_names = {dep.get("name") for dep in package.get("dependencies", [])}
if "conveyor-actions" in dep_names or "conveyor_actions" in dep_names:
    raise SystemExit("FAIL: resolved conveyor-pack metadata still depends on conveyor-actions")

gate = (root / "scripts/ci/gate-affected.sh").read_text(encoding="utf-8")
if "run_guarded clippy" not in gate or "--all-targets --locked -- -D warnings" not in gate:
    raise SystemExit("FAIL: gate-affected.sh check 1 lost its clippy --all-targets --locked -- -D warnings lint")
print("ok: conveyor-pack declares no unused conveyor-actions dependency and the gate lint is wired")
PY
  then
    p=1
  fi
  if [ "$p" -eq 0 ]; then
    ok "packlint.1" "conveyor-pack's manifest and resolved cargo metadata carry no unused conveyor-actions dependency and the gate's clippy --all-targets --locked -- -D warnings check is present (static manifest/metadata; clippy itself is the CI gate)"
    ok "KBR.CI.2044" "closed-unit #2044 scenario packlint.1 is bound"
  else
    bad "packlint.1" "the conveyor-pack unused-dependency check failed"
    bad "KBR.CI.2044" "closed-unit #2044 scenario packlint.1 failed"
  fi
fi

# ── #2193 — the image job installs pandoc from the pinned release (PANDOC.1) ─────────────────
if [ -z "$only" ] || [ "$only" = "KBR.CI.2193" ] || [ "$only" = "PANDOC.1" ]; then
  p=0
  if ! python3 -I - "$ROOT" <<'PY'
import re
import subprocess
import sys
from pathlib import Path

root = Path(sys.argv[1])
lines = (root / ".github/workflows/ci-public.yml").read_text(encoding="utf-8").splitlines()


def job_block(lines, name):
    start = next((i for i, line in enumerate(lines) if line.rstrip() == f"  {name}:"), None)
    if start is None:
        raise SystemExit(f"FAIL: no job {name}")
    end = next(
        (i for i in range(start + 1, len(lines)) if re.match(r"^  \S", lines[i])),
        len(lines),
    )
    return lines[start:end]


def steps(block):
    out = []
    current = None
    for line in block:
        if re.match(r"^      - ", line):
            current = [line]
            out.append(current)
        elif current is not None:
            current.append(line)
    return out


block = job_block(lines, "image")
active = "\n".join(line for line in block if not line.lstrip().startswith("#"))
if "bash scripts/ci/install-tool.sh pandoc" not in active:
    raise SystemExit("FAIL: the image job does not install pandoc through install-tool.sh")
if "push to ghcr.io (main only)" not in active:
    raise SystemExit("FAIL: the image job does not publish :latest from main")
st = steps(block)
active_steps = []
for step in st:
    active_steps.append("\n".join(line for line in step if not line.lstrip().startswith("#")))
pandoc_idx = next(
    (i for i, text in enumerate(active_steps) if "install-tool.sh pandoc" in text), None
)
design_idx = next(
    (i for i, text in enumerate(active_steps) if "build-design-pack.sh" in text), None
)
if pandoc_idx is None or design_idx is None:
    raise SystemExit("FAIL: the image job lacks the pandoc install or the design pack build")
if pandoc_idx == design_idx:
    step_text = active_steps[pandoc_idx]
    if step_text.index("install-tool.sh pandoc") > step_text.index("build-design-pack.sh"):
        raise SystemExit("FAIL: pandoc is installed after the design pack build in the image job")
elif not pandoc_idx < design_idx:
    raise SystemExit("FAIL: pandoc is not installed before the design pack build in the image job")

installer_path = root / "scripts/ci/install-tool.sh"
installer = installer_path.read_text(encoding="utf-8")
for needle in (
    "PANDOC_VERSION=3.14",
    "github.com/jgm/pandoc/releases/download/${PANDOC_VERSION}",
    "c5f4720cdefb3f7bdc5d07202ef579feef0d1370773c873804dd8fdaa8c4f1b8",
    "c692f3d78a415741bbbac4cdbbbe26fa7edca1f43d2301b982fbf4009cc8cf7f",
    "891708579061e7b1c1a6ce0df30ebb3cb2b6d0ca045ed3c8554ab830c1e0c270",
    "58d6593884fec9d4424b641b92503c316d9c36decb2891ff8d73ae74dd3b6304",
):
    if needle not in installer:
        raise SystemExit(f"FAIL: install-tool.sh lacks the pinned pandoc fact {needle!r}")
if "apt-get" in installer:
    raise SystemExit("FAIL: install-tool.sh still invokes apt-get")
syntax = subprocess.run(["bash", "-n", str(installer_path)], capture_output=True, text=True)
if syntax.returncode != 0:
    raise SystemExit(f"FAIL: install-tool.sh syntax: {syntax.stderr}")
print("ok: the image job installs the pinned sha256-verified pandoc before building the pack")
PY
  then
    p=1
  fi
  if [ "$p" -eq 0 ]; then
    ok "PANDOC.1" "the image job installs pandoc through scripts/ci/install-tool.sh before the design-pack build; the installer pins PANDOC_VERSION=3.14 with sha256-verified release assets and no apt-get (static workflow/installer check)"
    ok "KBR.CI.2193" "closed-unit #2193 scenario PANDOC.1 is bound"
  else
    bad "PANDOC.1" "the pinned pandoc installer check failed"
    bad "KBR.CI.2193" "closed-unit #2193 scenario PANDOC.1 failed"
  fi
fi

# ── #2546 / #2635 / #2805 / #3281 — shard contract successor (compile-once archive, 8 shards)
# The package-partitioned splitter and runtime-balanced four shards of these closed issues were
# retired by #1893 (PR #3268; keys shard8.1/shard8.2). The dedicated checks below exercise the
# successor contract and the leftover shard_packages.py selection behaviour directly.
run_archive_check() {
  python3 -I - "$ROOT" "$1" <<'PY'
import importlib.util
import json
import pathlib
import re
import subprocess
import sys

root = pathlib.Path(sys.argv[1])
mode = sys.argv[2]
workflow_path = root / ".github/workflows/ci-public.yml"
workflow = workflow_path.read_text(encoding="utf-8")
lines = workflow.splitlines()


def job_block(lines_, name):
    start = next((i for i, line in enumerate(lines_) if line.rstrip() == f"  {name}:"), None)
    if start is None:
        raise SystemExit(f"FAIL: no job {name}")
    end = next(
        (i for i in range(start + 1, len(lines_)) if re.match(r"^  \S", lines_[i])),
        len(lines_),
    )
    return lines_[start:end]


def active(lines_):
    return "\n".join(line for line in lines_ if not line.lstrip().startswith("#"))


def steps(block):
    out = []
    current = None
    for line in block:
        if re.match(r"^      - ", line):
            current = [line]
            out.append(current)
        elif current is not None:
            current.append(line)
    return out


def shard_matrices(text):
    return [
        json.loads(match)
        for match in re.findall(r"shard_matrix=(\{[^']*\})", text)
    ]


def contract_gaps(text):
    gaps = []
    lines_ = text.splitlines()
    try:
        classify = job_block(lines_, "classify")
        build = job_block(lines_, "checks-build")
        shard = job_block(lines_, "checks-shard")
        doc = job_block(lines_, "checks-doc")
        plan = job_block(lines_, "shard-plan")
    except SystemExit as error:
        return [str(error)]
    classify_active = active(classify)
    build_active = active(build)
    shard_active = active(shard)
    doc_active = active(doc)
    plan_active = active(plan)
    # One compile: checks-build archives the workspace once and uploads it once, 1-day retention.
    if "nextest archive --locked --profile ci" not in build_active:
        gaps.append("checks-build does not run cargo nextest archive --locked --profile ci")
    if "--archive-file nextest-archive.tar.zst" not in build_active:
        gaps.append("checks-build does not write nextest-archive.tar.zst")
    archive_upload = [s for s in steps(build) if "name: nextest-archive" in active(s)]
    if not archive_upload:
        gaps.append("checks-build does not upload the nextest-archive artifact")
    else:
        upload_text = active(archive_upload[0])
        if "retention-days: 1" not in upload_text:
            gaps.append("the nextest-archive upload does not pin retention-days: 1")
        if "path: nextest-archive.tar.zst" not in upload_text:
            gaps.append("the nextest-archive upload does not point at nextest-archive.tar.zst")
    # Eight shards consume the one archive, count-partitioned 1..8, with no compile and no
    # package selection.
    if "actions/download-artifact@" not in shard_active or "name: nextest-archive" not in shard_active:
        gaps.append("checks-shard does not download the nextest-archive artifact")
    if "--archive-file" not in shard_active:
        gaps.append("checks-shard does not run nextest against the archive")
    if '--partition "count:${SHARD}/8"' not in shard_active:
        gaps.append("checks-shard does not partition --partition count:N/8")
    if "--no-tests=fail" not in shard_active:
        gaps.append("checks-shard does not fail a shard that selects no test (--no-tests=fail)")
    if "count:${SHARD}/4" in shard_active or "count:N/4" in shard_active:
        gaps.append("checks-shard still pins the retired four-way partition")
    if "shard_packages" in text:
        gaps.append("the workflow still invokes the retired package-partitioned splitter")
    if (
        "--packages" in shard_active
        or re.search(r"\bnextest\b[^\n]*\s-p\s+[a-z]", shard_active)
        or re.search(r"^\s*-p\s+[a-z]", shard_active, re.M)
    ):
        gaps.append("checks-shard still passes package selection arguments")
    if re.search(r"\bcargo\s+(build|test|nextest|clippy|archive|run)\b", shard_active):
        gaps.append("checks-shard still runs a compiling cargo command")
    if "--doc" in shard_active or "doctest" in shard_active.lower():
        gaps.append("checks-shard still carries a doctest step")
    if "cargo test --doc --locked" not in doc_active:
        gaps.append("checks-doc does not run cargo test --doc --locked")
    if "docker run -d --rm --name ci-doc-pg" not in doc_active:
        gaps.append("checks-doc does not start its own Postgres")
    # The plan: classify emits shard_plan=full, shard_of=8, matrix 1..8 in both branches.
    if "shard_plan=full" not in classify_active:
        gaps.append("classify does not emit shard_plan=full")
    if "shard_of=8" not in classify_active:
        gaps.append("classify does not emit shard_of=8")
    matrices = shard_matrices(classify_active)
    if not matrices:
        gaps.append("classify emits no shard_matrix")
    for matrix in matrices:
        shard_list = matrix.get("shard") if isinstance(matrix, dict) else None
        if shard_list != [1, 2, 3, 4, 5, 6, 7, 8]:
            gaps.append(f"classify shard_matrix is {matrix!r}, not 1..8")
    if "matrix: ${{ fromJSON(needs.classify.outputs.shard_matrix) }}" not in shard_active:
        gaps.append("checks-shard matrix is not from classify's shard_matrix")
    if 'if [ "${SHARD_OF}" != "8" ]' not in plan_active:
        gaps.append("shard-plan does not require shard_of=8")
    return gaps


def assignment_report():
    spec = importlib.util.spec_from_file_location(
        "keybind_gap_shard_packages", root / "scripts/ci/shard_packages.py"
    )
    module = importlib.util.module_from_spec(spec)
    sys.modules[spec.name] = module
    spec.loader.exec_module(module)
    packages = {package.name: package for package in module.workspace_packages(root)}
    completed = subprocess.run(
        [sys.executable, "scripts/ci/shard_packages.py", "--json", "--of", "4"],
        cwd=str(root),
        capture_output=True,
        text=True,
    )
    if completed.returncode != 0:
        raise SystemExit(f"FAIL: shard_packages.py --json failed: {completed.stderr[:300]}")
    assignment = json.loads(completed.stdout)
    return module, packages, assignment


def assignment_gaps(assignment, packages):
    gaps = []
    selected = assignment.get("selected_packages") or []
    selected_set = set(selected)
    seen_targets = {}
    seen_whole = set()
    weights = []
    for group in assignment.get("groups") or []:
        shard = group.get("shard")
        weights.append(group.get("weight", 0))
        whole = group.get("packages") or []
        slices = group.get("slices") or []
        if not whole and not slices:
            gaps.append(f"shard {shard} is empty")
            continue
        for name in whole:
            if name not in selected_set:
                gaps.append(f"shard {shard} assigns unselected package {name}")
            if name in seen_whole:
                gaps.append(f"package {name} appears in two shards")
            seen_whole.add(name)
            package = packages.get(name)
            if package is None:
                gaps.append(f"shard {shard} assigns unknown package {name}")
                continue
            targets = [(name, "lib")] if package.has_lib else []
            targets.extend((name, test) for test in package.tests)
            for target in targets:
                if target in seen_targets:
                    gaps.append(f"target {target} is assigned twice")
                seen_targets[target] = shard
        for slice_ in slices:
            name = slice_.get("package")
            if name not in selected_set:
                gaps.append(f"shard {shard} assigns unselected slice {name}")
            package = packages.get(name)
            if package is None:
                gaps.append(f"shard {shard} assigns unknown slice {name}")
                continue
            if slice_.get("lib"):
                target = (name, "lib")
                if target in seen_targets:
                    gaps.append(f"target {target} is assigned twice")
                seen_targets[target] = shard
            for test in slice_.get("tests") or []:
                target = (name, test)
                if target in seen_targets:
                    gaps.append(f"target {target} is assigned twice")
                seen_targets[target] = shard
    expected = set()
    for name, package in packages.items():
        if name not in selected_set:
            continue
        if package.has_lib:
            expected.add((name, "lib"))
        expected.update((name, test) for test in package.tests)
    missing = sorted(expected - set(seen_targets))
    extra = sorted(set(seen_targets) - expected)
    if missing:
        gaps.append(f"targets dropped from the union: {missing[:5]}")
    if extra:
        gaps.append(f"unexpected targets assigned: {extra[:5]}")
    if weights and min(weights) > 0 and max(weights) / min(weights) > 1.5:
        gaps.append(f"shard weights exceed the 1.5x bound: {weights}")
    return gaps


def run_plan(packages_arg):
    completed = subprocess.run(
        [sys.executable, "scripts/ci/shard_packages.py", "--plan", "--packages", packages_arg],
        cwd=str(root),
        capture_output=True,
        text=True,
    )
    if completed.returncode != 0:
        raise SystemExit(f"FAIL: shard_packages.py --plan failed: {completed.stderr[:300]}")
    return json.loads(completed.stdout)


if mode in ("split1", "split2", "split3", "cost1", "affected3", "affected4", "latency4"):
    gaps = contract_gaps(workflow)
    if gaps:
        raise SystemExit("FAIL: " + "; ".join(gaps))

if mode in ("split1", "split3"):
    mutants = {
        "a shard dropped from the matrix": workflow.replace(
            "[1,2,3,4,5,6,7,8]", "[1,2,3,4,5,6,7]"
        ),
        "a shard duplicated in the matrix": workflow.replace(
            "[1,2,3,4,5,6,7,8]", "[1,2,3,4,5,6,7,8,8]"
        ),
        "the matrix emptied": workflow.replace("[1,2,3,4,5,6,7,8]", "[]"),
    }
    if mode == "split3":
        mutants.update(
            {
                "the archive build removed": workflow.replace(
                    "nextest archive --locked", "nextest list"
                ),
                "the archive upload renamed": workflow.replace(
                    "          name: nextest-archive\n          path: nextest-archive.tar.zst",
                    "          name: other-archive\n          path: other-archive.tar.zst",
                ),
                "the archive download renamed": workflow.replace(
                    "          name: nextest-archive\n          path: ${{ runner.temp }}",
                    "          name: other-archive\n          path: ${{ runner.temp }}",
                ),
                "the archive retention widened": workflow.replace(
                    "retention-days: 1", "retention-days: 7"
                ),
                "the eight-way partition reverted": workflow.replace(
                    '--partition "count:${SHARD}/8"', '--partition "count:${SHARD}/4"'
                ),
                "a shard compile restored": workflow.replace(
                    '"$RUNNER_TEMP/cargo-nextest" nextest run --profile ci',
                    '"$RUNNER_TEMP/cargo-nextest" nextest run --profile ci --locked && cargo build --locked',
                ),
                "a shard doctest restored": workflow.replace(
                    "      - name: upload this shard's JUnit results",
                    "      - name: cargo test --doc\n        run: cargo test --doc --locked\n\n"
                    "      - name: upload this shard's JUnit results",
                    1,
                ),
                "the package splitter restored": workflow.replace(
                    '          rc=0\n          "$RUNNER_TEMP/cargo-nextest" nextest run',
                    "          rc=0\n          python3 scripts/ci/shard_packages.py --shard 1 --of 4\n"
                    '          "$RUNNER_TEMP/cargo-nextest" nextest run',
                ),
                "package selection restored": workflow.replace(
                    '          rc=0\n          "$RUNNER_TEMP/cargo-nextest" nextest run',
                    "          rc=0\n          export SHARD_PACKAGES='--packages conveyor-domain'\n"
                    '          "$RUNNER_TEMP/cargo-nextest" nextest run',
                ),
            }
        )
    for name, mutant in mutants.items():
        if mutant == workflow:
            raise SystemExit(f"FAIL: mutation anchor missing: {name}")
        if not contract_gaps(mutant):
            raise SystemExit(f"FAIL: mutation control was not refused: {name}")
        if mode == "split3" and name.startswith("a shard") and "--partition" not in mutant:
            raise SystemExit(f"FAIL: unexpected mutant: {name}")
    print("ok: the archive contract and every mutation control hold")

if mode in ("split2",):
    print("ok: checks-shard consumes the one archive with count:N/8 and never compiles or selects packages")

if mode in ("cost1",):
    if "github.event_name != 'push'" not in active(job_block(lines, "checks-shard")):
        raise SystemExit("FAIL: checks-shard still runs on push main")
    print("ok: the eight count-partitioned shards cover the suite and push main skips them")

if mode in ("affected3",):
    plan = run_plan('["conveyor-domain"]')
    if plan.get("mode") != "affected" or plan.get("of", 99) >= 4:
        raise SystemExit(f"FAIL: a small affected selection did not use fewer than four legs: {plan}")
    if plan.get("packages") != ["conveyor-domain"]:
        raise SystemExit(f"FAIL: affected plan selected wrong packages: {plan}")
    completed = subprocess.run(
        [
            sys.executable,
            "scripts/ci/shard_packages.py",
            "--shard",
            "1",
            "--of",
            str(plan["of"]),
            "--packages",
            '["conveyor-domain"]',
        ],
        cwd=str(root),
        capture_output=True,
        text=True,
    )
    if completed.returncode != 0 or "conveyor-domain" not in completed.stdout:
        raise SystemExit(f"FAIL: the affected shard output lacks conveyor-domain: {completed.stderr}")
    empty = subprocess.run(
        [
            sys.executable,
            "scripts/ci/shard_packages.py",
            "--shard",
            "3",
            "--of",
            "4",
            "--packages",
            '["conveyor-domain"]',
        ],
        cwd=str(root),
        capture_output=True,
        text=True,
    )
    if empty.returncode == 0:
        raise SystemExit("FAIL: a shard assigned no target was accepted")
    print("ok: the affected selection uses fewer legs, covers its targets and refuses an empty shard")

if mode in ("affected4", "latency4"):
    module, packages, assignment = assignment_report()
    gaps = assignment_gaps(assignment, packages)
    if gaps:
        raise SystemExit("FAIL: " + "; ".join(gaps))
    mutants = {}
    dropped = json.loads(json.dumps(assignment))
    for group in dropped["groups"]:
        for slice_ in group["slices"]:
            if slice_["tests"]:
                slice_["tests"] = slice_["tests"][1:]
                if not slice_["tests"]:
                    slice_["lib"] = True
                break
        else:
            continue
        break
    mutants["a target dropped from the union"] = dropped
    duplicated = json.loads(json.dumps(assignment))
    first_package = next(
        group["packages"][0] for group in duplicated["groups"] if group["packages"]
    )
    other = next(group for group in duplicated["groups"] if group is not duplicated["groups"][0])
    other["packages"].append(first_package)
    mutants["a package duplicated across shards"] = duplicated
    unselected = json.loads(json.dumps(assignment))
    unselected["groups"][0]["packages"].append("conveyor-unselected")
    mutants["an unselected package assigned"] = unselected
    for name, mutant in mutants.items():
        if not assignment_gaps(mutant, packages):
            raise SystemExit(f"FAIL: assignment mutation control was not refused: {name}")
    if mode == "latency4":
        plan = run_plan('["conveyor-domain"]')
        if plan.get("mode") != "affected" or plan.get("of", 99) >= 4:
            raise SystemExit(f"FAIL: affected selection did not use its smallest safe leg count: {plan}")
    print("ok: the assignment covers every selected target disjointly and refuses its mutants")

if mode == "latency4":
    print("ok: shard weights are within 1.5x and the affected selection stays minimal")
PY
}

if [ -z "$only" ] || [ "$only" = "KBR.CI.2546" ] || [ "$only" = "CI-SHARD-SPLIT.1" ]; then
  if run_archive_check split1 >/dev/null 2>&1; then
    ok "CI-SHARD-SPLIT.1" "the workflow's shard plan preserves every shard leg (1..8 disjoint, non-empty, union all), from classify's shard_matrix (successor of the retired package splitter)"
    ok "KBR.CI.2546" "closed-unit #2546 scenario CI-SHARD-SPLIT.1 is bound"
  else
    out=$(run_archive_check split1 2>&1 || true)
    bad "CI-SHARD-SPLIT.1" "shard plan mutation/coverage check failed: $out"
    bad "KBR.CI.2546" "closed-unit #2546 scenario CI-SHARD-SPLIT.1 failed"
  fi
fi
if [ -z "$only" ] || [ "$only" = "CI-SHARD-SPLIT.2" ]; then
  if run_archive_check split2 >/dev/null 2>&1; then
    ok "CI-SHARD-SPLIT.2" "checks-shard consumes the single compiled archive with --partition count:N/8 and selects no packages (successor of the package-partitioned shard build)"
  else
    out=$(run_archive_check split2 2>&1 || true)
    bad "CI-SHARD-SPLIT.2" "the shard archive consumption check failed: $out"
  fi
fi
if [ -z "$only" ] || [ "$only" = "CI-SHARD-SPLIT.3" ]; then
  if run_archive_check split3 >/dev/null 2>&1; then
    ok "CI-SHARD-SPLIT.3" "the shard contract is pinned offline: every mutation (dropped/duplicated/empty matrix, archive build/download/retention, partition revert, compile, doctest, package splitter) is refused"
  else
    out=$(run_archive_check split3 2>&1 || true)
    bad "CI-SHARD-SPLIT.3" "a shard contract mutation was not refused: $out"
  fi
fi
if [ -z "$only" ] || [ "$only" = "KBR.CI.2635" ] || [ "$only" = "CI-COST.1" ]; then
  if run_archive_check cost1 >/dev/null 2>&1; then
    ok "CI-COST.1" "the eight count-partitioned shard legs cover the whole suite disjointly and push main runs no duplicate suite (successor of the four-shard package split)"
    ok "KBR.CI.2635" "closed-unit #2635 scenario CI-COST.1 is bound"
  else
    out=$(run_archive_check cost1 2>&1 || true)
    bad "CI-COST.1" "the shard cost/coverage check failed: $out"
    bad "KBR.CI.2635" "closed-unit #2635 scenario CI-COST.1 failed"
  fi
fi
if [ -z "$only" ] || [ "$only" = "KBR.CI.2805" ] || [ "$only" = "ci-flow.affected-shards.3" ]; then
  if run_archive_check affected3 >/dev/null 2>&1; then
    ok "ci-flow.affected-shards.3" "a small affected selection in shard_packages.py uses fewer than four legs, covers its targets and refuses an empty shard; the workflow's successor plan is the full eight-leg archive contract"
    ok "KBR.CI.2805" "closed-unit #2805 scenario ci-flow.affected-shards.3 is bound"
  else
    out=$(run_archive_check affected3 2>&1 || true)
    bad "ci-flow.affected-shards.3" "the affected selection check failed: $out"
    bad "KBR.CI.2805" "closed-unit #2805 scenario ci-flow.affected-shards.3 failed"
  fi
fi
if [ -z "$only" ] || [ "$only" = "ci-flow.affected-shards.4" ]; then
  if run_archive_check affected4 >/dev/null 2>&1; then
    ok "ci-flow.affected-shards.4" "the full selection covers every workspace target disjointly within 1.5x and the assignment refuses dropped/duplicated/unselected mutants, with the full eight-leg workflow plan"
  else
    out=$(run_archive_check affected4 2>&1 || true)
    bad "ci-flow.affected-shards.4" "the full selection mutation check failed: $out"
  fi
fi
if [ -z "$only" ] || [ "$only" = "KBR.CI.3281" ] || [ "$only" = "CI-LATENCY.4" ]; then
  if run_archive_check latency4 >/dev/null 2>&1; then
    ok "CI-LATENCY.4" "the shard assignment balances measured-runtime weights within 1.5x, covers every workspace target disjointly, uses the smallest safe leg count for an affected selection, and the successor workflow partitions the suite count:N/8 across eight archive shards"
    ok "KBR.CI.3281" "closed-unit #3281 scenario CI-LATENCY.4 is bound"
  else
    out=$(run_archive_check latency4 2>&1 || true)
    bad "CI-LATENCY.4" "the runtime-balanced shard check failed: $out"
    bad "KBR.CI.3281" "closed-unit #3281 scenario CI-LATENCY.4 failed"
  fi
fi

# ── #2570 — BUILDSTATE.4 manifest coverage reads the index, nothing is pinned to 2,180 ───────
if [ -z "$only" ] || [ "$only" = "KBR.CI.2570" ] || [ "$only" = "BUILDSTATE.4-coverage-reads-index" ] || [ "$only" = "BUILDSTATE.4-no-pinned-total" ]; then
  node_ok=0
  if node docs/design/scripts/check-delivery.cjs >/dev/null 2>&1; then
    node_ok=1
  fi
  p_index=1
  p_total=1
  if [ "$node_ok" -eq 1 ]; then
    node scripts/ci/tests/keybind_gap_buildstate.cjs BUILDSTATE.4-coverage-reads-index >/dev/null 2>&1 && p_index=0
    node scripts/ci/tests/keybind_gap_buildstate.cjs BUILDSTATE.4-no-pinned-total >/dev/null 2>&1 && p_total=0
  fi
  if [ "$p_index" -eq 0 ]; then
    ok "BUILDSTATE.4-coverage-reads-index" "manifestCoverage and stateOfBuild render 'lists 2,131 of N' with N read from the supplied index (2,248 and 4,000 both tracked), never the dead-link claim (executed node test with check-delivery.cjs green)"
  else
    bad "BUILDSTATE.4-coverage-reads-index" "the manifest-coverage index check failed"
  fi
  if [ "$p_total" -eq 0 ]; then
    ok "BUILDSTATE.4-no-pinned-total" "no snapshot total is pinned: the rendered total follows the index, the exact listed/total fraction is asserted from the coverage object, and check-v2.cjs carries no '2,180' literal (executed node test)"
  else
    bad "BUILDSTATE.4-no-pinned-total" "the no-pinned-total check failed"
  fi
  if [ "$p_index" -eq 0 ] && [ "$p_total" -eq 0 ]; then
    ok "KBR.CI.2570" "closed-unit #2570 scenarios are bound"
  else
    bad "KBR.CI.2570" "closed-unit #2570 scenarios failed"
  fi
fi

# ── #1993 — the full web suite stays green (suite-stays-green) ──────────────────────────────
# Scenario: given the changed workflow and spec, when the full suite runs in CI, then it
# reports 0 failures. The executed evidence is the JUnit XML the `web` workflow writes from
# `npx playwright test --reporter=list,junit` (the unfiltered suite). web.yml runs this block
# as a post-suite step with that report; locally run a full web suite first. Never ok
# without a real report.
if [ "$only" = "KBR.CI.1993" ] || [ "$only" = "suite-stays-green" ]; then
  report="${2:-}"
  # No path given: the local full-suite report, the web-junit files scenario-attest downloaded
  # for this head (CONVEYOR_WEB_JUNIT, colon-separated), or the same under $WORK / $RUNNER_TEMP.
  # Never a synthetic report.
  if [ -z "$report" ] && [ -n "${CONVEYOR_WEB_JUNIT:-}" ]; then
    found=$(printf '%s\n' "$CONVEYOR_WEB_JUNIT" | tr ':' '\n' | while IFS= read -r candidate; do
      [ -f "$candidate" ] && { printf '%s\n' "$candidate"; break; }
    done)
    [ -n "$found" ] && report="$found"
  fi
  if [ -z "$report" ]; then
    if [ -f apps/web/test-results/junit.xml ]; then
      report=apps/web/test-results/junit.xml
    else
      for dir in "${WORK:-}/web-junit" "${RUNNER_TEMP:-}/web-junit"; do
        [ -d "$dir" ] || continue
        found=$(find "$dir" -maxdepth 3 -name '*.xml' -type f 2>/dev/null | sort | head -1)
        if [ -n "$found" ]; then
          report="$found"
          break
        fi
      done
    fi
  fi
  wiring=0
  if grep -qF 'npx playwright test --reporter=list,junit' .github/workflows/web.yml 2>/dev/null; then
    wiring=1
  fi
  if [ -z "$report" ] || [ ! -f "$report" ]; then
    bad "suite-stays-green" "no JUnit report at ${report:-apps/web/test-results/junit.xml or \$WORK/web-junit} — the full web suite has not run (web.yml runs this check after the suite)"
    bad "KBR.CI.1993" "closed-unit #1993 scenario suite-stays-green has no executed suite report"
  else
    summary=$(python3 -I - "$report" <<'PY' 2>&1
import sys
import xml.etree.ElementTree as ET

path = sys.argv[1]
try:
    root = ET.parse(path).getroot()
except Exception as exc:  # noqa: BLE001 - surface any XML read error as the verdict
    raise SystemExit(f"unreadable JUnit XML: {exc}")
if root.tag == "testsuite":
    suites = [root]
elif root.tag == "testsuites":
    suites = root.findall("testsuite")
else:
    suites = root.findall(".//testsuite")
if not suites:
    raise SystemExit(f"no testsuite element in {path}")
tests = sum(int(s.get("tests", "0") or 0) for s in suites)
failures = sum(int(s.get("failures", "0") or 0) for s in suites)
errors = sum(int(s.get("errors", "0") or 0) for s in suites)
skipped = sum(int(s.get("skipped", "0") or 0) for s in suites)
# The unfiltered suite spans every spec file (113 testsuites / 613 tests on 2026-12-22); a
# filtered one-spec or all-skipped report must not prove "the full suite stays green".
if len(suites) < 50:
    raise SystemExit(
        f"only {len(suites)} testsuite(s) in {path}: this is not the full e2e suite report"
    )
if tests - skipped <= 0:
    raise SystemExit(f"no executed tests ({tests} tests, {skipped} skipped) in {path}")
if failures or errors:
    raise SystemExit(f"{tests} tests, {failures} failures, {errors} errors in {path}")
print(f"{len(suites)} suites, {tests} tests, {skipped} skipped, 0 failures, 0 errors")
PY
)
    py_rc=$?
    if [ "$py_rc" -eq 0 ] && [ "$wiring" -eq 1 ]; then
      ok "suite-stays-green" "the full Playwright suite report ($report) shows $summary; web.yml runs the unfiltered npx playwright test --reporter=list,junit"
      ok "KBR.CI.1993" "closed-unit #1993 scenario suite-stays-green is bound to the executed post-suite JUnit check"
    else
      if [ "$py_rc" -ne 0 ]; then
        bad "suite-stays-green" "the full suite JUnit report at $report is not green: $summary"
      fi
      if [ "$wiring" -ne 1 ]; then
        bad "suite-stays-green" "web.yml does not run the unfiltered full Playwright suite with the JUnit reporter"
      fi
      bad "KBR.CI.1993" "closed-unit #1993 scenario suite-stays-green failed"
    fi
  fi
fi

if [ "$fail" -ne 0 ]; then
  exit 1
fi
exit 0
