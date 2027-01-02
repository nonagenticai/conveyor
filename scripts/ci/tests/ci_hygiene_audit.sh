#!/usr/bin/env bash
# ci_hygiene_audit.sh — CI/tooling/data-hygiene fixes from the Leptos UI + data-architecture
# audits (conveyor#4347).
#
# @verify=cihyg.1 web.yml lints conveyor-web for wasm32 with clippy -D warnings after installing the wasm target
# @verify=cihyg.2 web.yml measures the gzip-9 wasm+js bundle against the documented 10 MiB ceiling
# @verify=cihyg.3 Cargo.toml pins leptos and leptos_router exactly to =0.9.0-rc2 and Cargo.lock resolves rc2
# @verify=cihyg.4 migrations/README.md records no stale reservation and the ledger/reservation harnesses pass
# @verify=cihyg.5 docs/plans/T18-real-v2-ui.md records the built measured state and the T18 checks pass
#
# Offline and non-compiling: reads committed files and runs the offline ledger/coverage checks.
# Usage:
#   bash scripts/ci/tests/ci_hygiene_audit.sh [cihyg.1|cihyg.2|cihyg.3|cihyg.4|cihyg.5|all]
set -uo pipefail

ROOT="$(cd "$(dirname "$0")/../../.." && pwd)"
cd "$ROOT" || exit 1

scenario="${1:-all}"
case "$scenario" in
  cihyg.1|cihyg.2|cihyg.3|cihyg.4|cihyg.5|all) ;;
  *)
    echo "usage: bash scripts/ci/tests/ci_hygiene_audit.sh [cihyg.1|cihyg.2|cihyg.3|cihyg.4|cihyg.5|all]" >&2
    exit 2
    ;;
esac

python3 -I - "$ROOT" "$scenario" <<'PY'
import json
import re
import subprocess
import sys
from pathlib import Path

root = Path(sys.argv[1])
want = sys.argv[2]
oks = []
fails = []


def ok(sid, msg):
    oks.append("ok: %s %s" % (sid, msg))


def fail(sid, msg):
    fails.append("FAIL: %s %s" % (sid, msg))


def read(rel):
    path = root / rel
    if not path.is_file():
        return None
    return path.read_text(encoding="utf-8")


def step_block(text, name):
    lines = text.splitlines()
    start = None
    for i, line in enumerate(lines):
        if line.strip() == "- name: " + name:
            start = i
            break
    if start is None:
        return None
    end = len(lines)
    for j in range(start + 1, len(lines)):
        if re.match(r"^\s{6}- name: ", lines[j]):
            end = j
            break
    return "\n".join(lines[start:end])


def run(argv):
    proc = subprocess.run(
        argv, cwd=str(root), capture_output=True, text=True, timeout=120, check=False
    )
    return proc.returncode, (proc.stdout or "") + (proc.stderr or "")


def cihyg_1():
    sid = "cihyg.1"
    web = read(".github/workflows/web.yml")
    if web is None:
        return fail(sid, "web.yml is missing")
    target = "rustup target add wasm32-unknown-unknown"
    clippy = (
        "cargo clippy --locked -p conveyor-web --lib --target wasm32-unknown-unknown "
        "--features csr -- -D warnings"
    )
    block = step_block(web, "clippy the wasm UI (wasm32)")
    problems = []
    if target not in web:
        problems.append("the wasm target install is missing")
    if clippy not in web:
        problems.append("the wasm32 clippy command is missing")
    if target in web and clippy in web and web.index(target) > web.index(clippy):
        problems.append("the wasm target install does not precede the clippy step")
    if block is None:
        problems.append("the clippy step is missing")
    else:
        if clippy not in block:
            problems.append("the clippy step does not run the wasm32 clippy command")
        if "steps.changed.outputs.ui == 'true'" not in block:
            problems.append("the clippy step is not gated on the classified ui output")
    if problems:
        return fail(sid, "; ".join(problems))
    return ok(sid, "web.yml installs the wasm target then lints conveyor-web for wasm32 with clippy -D warnings")


def cihyg_2():
    sid = "cihyg.2"
    web = read(".github/workflows/web.yml")
    if web is None:
        return fail(sid, "web.yml is missing")
    block = step_block(web, "the wasm bundle stays within the gzip-9 size budget")
    problems = []
    if block is None:
        return fail(sid, "the wasm size budget step is missing")
    for needle, label in (
        ("budget=10485760", "the 10 MiB ceiling"),
        ("gzip -9 -c", "the gzip -9 measurement"),
        ("'*.wasm'", "the wasm glob"),
        ("'*.js'", "the js glue glob"),
        ('if [ "$total" -gt "$budget" ]', "the ceiling check"),
        ("steps.changed.outputs.ui == 'true'", "the ui gate"),
    ):
        if needle not in block:
            problems.append(label + " is missing")
    build_idx = web.find("build and assemble the site root")
    size_idx = web.find("the wasm bundle stays within the gzip-9 size budget")
    if build_idx == -1 or size_idx == -1 or size_idx < build_idx:
        problems.append("the size budget step does not follow the site build")
    if problems:
        return fail(sid, "; ".join(problems))
    return ok(sid, "web.yml measures gzip-9 wasm+js after the build against the 10 MiB ceiling")


def cihyg_3():
    sid = "cihyg.3"
    cargo = read("Cargo.toml")
    lock = read("Cargo.lock")
    if cargo is None or lock is None:
        return fail(sid, "Cargo.toml or Cargo.lock is missing")
    problems = []
    if 'leptos = { version = "=0.9.0-rc2", features = ["csr"] }' not in cargo:
        problems.append("Cargo.toml does not pin leptos exactly to =0.9.0-rc2")
    if 'leptos_router = "=0.9.0-rc2"' not in cargo:
        problems.append("Cargo.toml does not pin leptos_router exactly to =0.9.0-rc2")
    if "0.9.0-rc1" in cargo:
        problems.append("Cargo.toml still names 0.9.0-rc1")
    versions = dict(re.findall(r'\[\[package\]\]\nname = "([^"]+)"\nversion = "([^"]+)"', lock))
    for name in ("leptos", "leptos_router", "leptos_router_macro"):
        if versions.get(name) != "0.9.0-rc2":
            problems.append(
                "Cargo.lock resolves %s to %s, expected 0.9.0-rc2" % (name, versions.get(name))
            )
    if problems:
        return fail(sid, "; ".join(problems))
    return ok(sid, "Cargo.toml exact =0.9.0-rc2 pins and Cargo.lock resolve leptos, leptos_router and leptos_router_macro rc2")


def cihyg_4():
    sid = "cihyg.4"
    readme = read("migrations/README.md")
    if readme is None:
        return fail(sid, "migrations/README.md is missing")
    problems = []
    # Derived from the tree, not pinned: a live lane's block above the merged-through migration is
    # a valid reservation; a row at or below it is a merged lane that was never released.
    files = sorted(p.name for p in (root / "migrations").glob("[0-9][0-9][0-9][0-9]_*.sql"))
    highest = files[-1] if files else ""
    merged = re.search(r"Merged through `((\d{4})_\w+\.sql)`", readme)
    merged_num = int(merged.group(2)) if merged else 0
    reserved_end = 0
    section = readme.split("### Reserved blocks", 1)
    if len(section) != 2:
        problems.append("the Reserved blocks section is missing")
    else:
        body = section[1].split("\n### ", 1)[0]
        rows = []
        for line in body.splitlines():
            s = line.strip()
            if not s.startswith("|"):
                continue
            cells = [c.strip() for c in s.strip("|").split("|")]
            if cells and cells[0].lower() in ("lane branch", "lane", "branch"):
                continue
            if all(re.match(r"^:?-+:?$", c.replace(" ", "")) for c in cells if c):
                continue
            block = re.fullmatch(r"`(\d{4})`\s*[-–—]\s*`(\d{4})`", cells[1]) if len(cells) > 1 else None
            if block is None or int(block.group(1)) <= merged_num:
                rows.append(s)
            else:
                reserved_end = max(reserved_end, int(block.group(2)))
        if rows:
            problems.append("the Reserved blocks table still lists merged lane rows: " + rows[0])
    if "pending renumber" in readme:
        problems.append("the stale pending-renumber table is still present")
    if merged is None or merged_num < 331:
        problems.append("the merged-through boundary is missing or below 0331")
    elif merged.group(1) not in files:
        problems.append("the merged-through migration %s is missing" % merged.group(1))
    if not highest or "latest migration is `%s`" % highest not in readme:
        problems.append("the latest migration is not stated as %s" % highest)
    next_free = "%04d" % (max(int(highest[:4]) if highest else 0, reserved_end) + 1)
    if "next free number is `%s`" % next_free not in readme:
        problems.append("the next free number is not stated as " + next_free)
    code, out = run(["python3", "-I", "scripts/check-migration-ledger.py", "--check"])
    if code != 0 or "%d migrations match the ledger" % len(files) not in out:
        problems.append("check-migration-ledger.py --check failed: " + out.strip()[-200:])
    code, out = run(["bash", "scripts/ci/tests/migration_reservation.sh"])
    if code != 0:
        problems.append("migration_reservation.sh exited %d: %s" % (code, out.strip()[-200:]))
    if problems:
        return fail(sid, "; ".join(problems))
    return ok(sid, "migrations/README.md lists no merged or pending stale rows and the ledger and reservation harnesses pass")


def cihyg_5():
    sid = "cihyg.5"
    doc = read("docs/plans/T18-real-v2-ui.md")
    if doc is None:
        return fail(sid, "docs/plans/T18-real-v2-ui.md is missing")
    problems = []
    if "Measured status `planned`" in doc:
        problems.append("the stale measured-status planned block remains")
    if "Measured status `built`" not in doc:
        problems.append("the built measured status is not recorded")
    if "84 rows" not in doc or "exists" not in doc:
        problems.append("the 84-row v2 coverage evidence is not recorded")
    if "t18_capability.py" not in doc:
        problems.append("the T18 capability check is not named")
    front = re.match(r"^---\n(.*?)\n---", doc, re.S)
    if not front or not re.search(r"(?m)^status:\s*built\s*$", front.group(1)):
        problems.append("the frontmatter status is not built")
    for name in (
        "portfolio",
        "programme",
        "organisation",
        "procedures",
        "authoring",
        "plan",
        "improve",
        "operations",
        "tools",
        "adm",
        "execution",
    ):
        if not (root / "apps" / "web" / "e2e" / (name + ".spec.ts")).is_file():
            problems.append("the %s destination spec is missing" % name)
    coverage = root / "docs" / "evidence" / "v2-coverage.json"
    try:
        data = json.loads(coverage.read_text(encoding="utf-8"))
        rows = data.get("rows") or []
        if len(rows) != 84 or any(r.get("verdict") != "exists" for r in rows):
            problems.append("v2-coverage.json is not 84 exists rows (%d rows)" % len(rows))
    except (OSError, ValueError) as exc:
        problems.append("v2-coverage.json is unreadable: %s" % exc)
    code, out = run(["python3", "scripts/build-v2-coverage.py", "--check"])
    if code != 0:
        problems.append("build-v2-coverage.py --check exited %d" % code)
    code, out = run(["python3", "scripts/ci/tests/t18_capability.py"])
    if code != 0:
        problems.append("t18_capability.py exited %d: %s" % (code, out.strip()[-200:]))
    if problems:
        return fail(sid, "; ".join(problems))
    return ok(sid, "T18 plan records the built measured state (84 exists rows, destination specs present) and the T18 checks pass")


scenarios = {
    "cihyg.1": cihyg_1,
    "cihyg.2": cihyg_2,
    "cihyg.3": cihyg_3,
    "cihyg.4": cihyg_4,
    "cihyg.5": cihyg_5,
}
for sid, fn in scenarios.items():
    if want in ("all", sid):
        fn()

for line in oks:
    print(line)
for line in fails:
    print(line)
sys.exit(1 if fails else 0)
PY
