#!/usr/bin/env bash
# tranche_reopen_surface.sh — conveyor#3728 scenario TRANCHE.REOPEN.7.
#
# @verify=TRANCHE.REOPEN.7 — the reopen action is on the served surface:
#   * `crates/actions/src/spine/mod.rs` registers `tranches.reopen`;
#   * `crates/actions/tests/registry.rs` lists it in the canonical declared set;
#   * `seed/role-agents.json` and `seed/organisation.json` grant it (write) to the role that
#     grants `tranches.resume`;
#   * `crates/actions/tests/parity_http_mcp.rs` carries its HTTP/MCP parity sample;
#   * `docs/design/data/actions.json` declares it;
#   * `served-spec.lock.json` carries `POST /api/actions/tranches.reopen/invocations`.
#
# Offline: reads committed files only; no network, database, clock or cargo compile.
# Presence-only: this harness checks that the mirrors carry the action. The HTTP/MCP parity
# sample and the served-spec lock check actually execute in CI (checks-fast/checks-shard), so
# a reading of this file must not treat it as running those suites.
# Usage: bash scripts/ci/tests/tranche_reopen_surface.sh
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"

python3 -I - <<'PY'
import json
import pathlib
import sys

fail = 0


def check(ok, message):
    global fail
    if ok:
        print(f"ok: {message}")
    else:
        fail += 1
        print(f"FAIL: {message}")


root = pathlib.Path(".")
action = "tranches.reopen"

spine = (root / "crates/actions/src/spine/mod.rs").read_text(encoding="utf-8")
check(f'name = "{action}"' in spine, f"{action} is registered in crates/actions/src/spine/mod.rs")

registry = (root / "crates/actions/tests/registry.rs").read_text(encoding="utf-8")
check(f'"{action}",' in registry, f"{action} is in the canonical registry list (crates/actions/tests/registry.rs)")

parity = (root / "crates/actions/tests/parity_http_mcp.rs").read_text(encoding="utf-8")
check(f'plain("{action}"' in parity, f"{action} has an HTTP/MCP parity sample (crates/actions/tests/parity_http_mcp.rs)")

roles = json.loads((root / "seed/role-agents.json").read_text(encoding="utf-8"))
agents = roles.get("agents", [])
resume_roles = {agent.get("key") for agent in agents if "tranches.resume" in (agent.get("allowed_actions") or [])}
reopen_roles = {agent.get("key") for agent in agents if action in (agent.get("allowed_actions") or [])}
check(bool(reopen_roles), f"seed/role-agents.json grants {action}")
check(
    bool(reopen_roles & resume_roles),
    f"the role granting tranches.resume ({sorted(resume_roles)}) grants {action} ({sorted(reopen_roles)})",
)

organisation = json.loads((root / "seed/organisation.json").read_text(encoding="utf-8"))
grants = {}
for job in organisation.get("jobs", []):
    ops = (job.get("definition") or {}).get("grants") or []
    grants[job.get("key")] = {g.get("op"): g.get("max_side_effect") for g in ops if isinstance(g, dict)}
org_resume = {key for key, ops in grants.items() if "tranches.resume" in ops}
org_reopen = {key for key, ops in grants.items() if ops.get(action) == "write"}
check(bool(org_reopen), f"seed/organisation.json grants {action} with write effect")
check(
    bool(org_reopen & org_resume),
    f"the job granting tranches.resume ({sorted(org_resume)}) grants {action} ({sorted(org_reopen)})",
)

dump = json.loads((root / "docs/design/data/actions.json").read_text(encoding="utf-8"))
check(action in dump.get("actions", []), f"docs/design/data/actions.json declares {action}")

lock_path = root / "served-spec.lock.json"
check(lock_path.is_file(), "served-spec.lock.json is present")
if lock_path.is_file():
    lock = json.loads(lock_path.read_text(encoding="utf-8")).get("operations", {})
    key = f"POST /api/actions/{action}/invocations"
    check(key in lock, f"served-spec.lock.json carries {key}")
    if key in lock:
        check(bool(lock[key]), f"served-spec.lock.json carries a hash for {key}")

if fail:
    print(f"FAIL: TRANCHE.REOPEN.7 — {fail} served-surface check(s) failed")
else:
    print("ok: TRANCHE.REOPEN.7 — the reopen action is registered, granted, parity-sampled and locked")

sys.exit(1 if fail else 0)
PY
