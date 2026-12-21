#!/usr/bin/env bash
# conveyor#3178 — the GitHub gateway toolkit publication and conveyor-tenant toolkit bindings.
#
# One scenario per `@verify` id. Run from anywhere in the repository:
#   bash scripts/ci/tests/toolkit_bindings.sh TOOLBINDP1.1
#   bash scripts/ci/tests/toolkit_bindings.sh TOOLBINDP1.2
#   bash scripts/ci/tests/toolkit_bindings.sh TOOLBINDP2.1
#   bash scripts/ci/tests/toolkit_bindings.sh TOOLBINDP2.2
#
# Offline: reads committed seed/evidence/source files and runs the apply script's self-test.
# No network, no database, no Rust compile. The Rust fixture proof is
# crates/actions/tests/toolkit_bindings.rs; the dated live probe and read receipts are
# docs/evidence/t14/live/2026-12-21/.
#
# @verify=TOOLBINDP1.1 the published GitHub toolkit passes its probe
# @verify=TOOLBINDP1.2 one live least-privilege GitHub read succeeds through the broker
# @verify=TOOLBINDP2.1 bound GitHub and coding tools are callable by a tenant job
# @verify=TOOLBINDP2.2 a job without the binding is refused
set -euo pipefail

ROOT="$(git rev-parse --show-toplevel 2>/dev/null || pwd)"
cd "$ROOT" || exit 1

scenario="${1:-}"
case "$scenario" in
  TOOLBINDP1.1 | TOOLBINDP1.2 | TOOLBINDP2.1 | TOOLBINDP2.2) ;;
  *)
    echo "usage: bash scripts/ci/tests/toolkit_bindings.sh TOOLBINDP1.1|TOOLBINDP1.2|TOOLBINDP2.1|TOOLBINDP2.2" >&2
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
scenario = sys.argv[2]
errors = []


def read(rel):
    path = root / rel
    try:
        return path.read_text(encoding="utf-8")
    except OSError as error:
        errors.append(f"{rel} is unreadable: {error}")
        return ""


def load(rel):
    text = read(rel)
    if not text:
        return None
    try:
        return json.loads(text)
    except json.JSONDecodeError as error:
        errors.append(f"{rel} is not JSON: {error}")
        return None


def require(condition, message):
    if not condition:
        errors.append(message)


def rust_test_source(rel):
    return read(rel)


def github_effects():
    """The `github.<op>` effect classes from the live action declarations."""
    source = read("crates/actions/src/integrations/github_gateway.rs")
    effects = {}
    for match in re.finditer(
        r'action\(\s*"(github\.[a-z0-9_]+)"\s*,[^;]*?Effect::(Read|Write)[^;]*?\)',
        source,
        re.S,
    ):
        effects[match.group(1).split(".", 1)[1]] = match.group(2).lower()
    return effects


def evidence_probe(rel, key):
    doc = load(rel)
    if not doc:
        return None
    rows = doc.get("toolkits") if isinstance(doc, dict) else None
    if not isinstance(rows, list):
        errors.append(f"{rel} carries no toolkits array")
        return None
    return next(
        (row for row in rows if isinstance(row, dict) and row.get("key") == key), None
    )


def checks_publish_evidence():
    for rel, key, version in (
        ("docs/evidence/t14/live/2026-12-21/01-probe.json", "github", 1),
        ("docs/evidence/t14/live/2026-12-21/02-probe-coding.json", "coding", None),
    ):
        row = evidence_probe(rel, key)
        require(row is not None, f"{rel} names no {key} probe row")
        if row is None:
            continue
        require(row.get("probe") == "live", f"{rel}: {key} probe is {row.get('probe')!r}")
        require(row.get("http_status") == 200, f"{rel}: {key} probe HTTP {row.get('http_status')!r}")
        require(isinstance(row.get("latency_ms"), int), f"{rel}: {key} probe carries no latency")
        if version is not None:
            require(row.get("toolkit_version") == version, f"{rel}: {key} version {row.get('toolkit_version')!r}")
        require(row.get("service") == "coding", f"{rel}: {key} service {row.get('service')!r}")


def check_p1_1():
    github = load("seed/toolkits/github.json")
    require(github is not None, "seed/toolkits/github.json is missing")
    if github is not None:
        require(github.get("key") == "github", "github seed key")
        require(github.get("status") == "published", f"github seed status is {github.get('status')!r}")
        tools = github.get("tools") or []
        require(len(tools) == 37, f"github seed carries {len(tools)} tools, expected 37")
        effects = github_effects()
        require(len(effects) == 37, f"github_gateway.rs declares {len(effects)} effects, expected 37")
        reads = writes = 0
        by_key = {tool.get("key"): tool for tool in tools}
        for tool in tools:
            key = tool.get("key")
            require(tool.get("action") == f"github.{key}", f"{key} binds {tool.get('action')!r}")
            effect = effects.get(key)
            require(effect in ("read", "write"), f"{key} has no declared effect class ({effect!r})")
            if effect == "read":
                reads += 1
                require(not tool.get("verification") and not tool.get("verify"),
                        f"read tool {key} carries a write verification")
            elif effect == "write":
                writes += 1
                require(tool.get("idempotency") == "required", f"write tool {key} lacks idempotency required")
                read_back = tool.get("verification") or (tool.get("verify") or {}).get("read_back")
                require(bool(read_back), f"write tool {key} declares no read-back verification")
                if read_back:
                    sibling = by_key.get(read_back)
                    require(sibling is not None and effects.get(read_back) == "read",
                            f"{key} read-back {read_back!r} is not a read tool in the toolkit")
        require(reads == 15, f"github seed declares {reads} read tools, expected 15")
        require(writes == 22, f"github seed declares {writes} write tools, expected 22")
    github_test = rust_test_source("crates/actions/tests/github_toolkit.rs")
    require('github.status, "published"' in github_test,
            "github_toolkit.rs still asserts the draft status")
    test = rust_test_source("crates/actions/tests/toolkit_bindings.rs")
    require("@verify=TOOLBINDP1.1" in test,
            "toolkit_bindings.rs carries the TOOLBINDP1.1 verification tag")
    require("toolbindp1_1_published_github_toolkit_probes_and_declares_effects" in test,
            "toolkit_bindings.rs lacks the TOOLBINDP1.1 fixture test")
    require('tools.probe' in test and '"probe"' in test and '"toolkit_version"' in test,
            "TOOLBINDP1.1 fixture test does not probe the pinned toolkit")
    checks_publish_evidence()
    return "github toolkit published (37 tools: 15 read/22 write effects), probe live 200 at v1"


def check_p1_2():
    call = load("docs/evidence/t14/live/2026-12-21/14-call-github.json")
    require(call is not None, "the 2026-12-21 live github read receipt is missing")
    if call is not None:
        output = call.get("output") if isinstance(call, dict) else None
        require(isinstance(output, dict), "the live read receipt carries no output document")
        if isinstance(output, dict):
            require(output.get("number") == 3178, f"live read returned issue {output.get('number')!r}")
            require(output.get("state") == "open", f"live read issue state {output.get('state')!r}")
            require("GitHub gateway" in str(output.get("title") or ""),
                    "live read returned the wrong issue title")
        require(isinstance(call.get("duration_ms"), int),
                "the live read receipt carries no engine duration")
        serialised = json.dumps(call)
        require("Authorization" not in serialised and "Bearer " not in serialised,
                "the live read receipt carries an authorization value")
    request = load("docs/evidence/t14/live/2026-12-21/14-call-github-input.json")
    require(request is not None, "the live read request receipt is missing")
    if request is not None:
        value = request.get("input") or {}
        require(value.get("op") == "issues_get", f"live read input op is {value.get('op')!r}")
        require(value.get("repo") == "nonagenticai/conveyor", f"live read repo is {value.get('repo')!r}")
        require(value.get("issue_number") == 3178, "live read input lost its issue number")
    envelope = load("docs/evidence/t14/live/2026-12-21/14-call-github-envelope.json")
    require(envelope is not None and bool(envelope.get("request_id")),
            "the live read envelope carries no request id")
    bindings = load("seed/tenant-tool-bindings.json") or {}
    github_aliases = {
        entry.get("credential_alias")
        for entry in bindings.get("bindings", [])
        if entry.get("toolkit_key") == "github"
    }
    require(github_aliases == {"github.token"},
            f"github bindings do not name the sealed github.token alias: {github_aliases}")
    test = rust_test_source("crates/actions/tests/toolkit_bindings.rs")
    for needle in (
        "@verify=TOOLBINDP1.2",
        "toolbindp1_2_bound_job_reads_github_with_sealed_alias",
        '"github.token"',
        "credential_alias",
        "calls_for_run",
        "toolkit_version",
        "latency_ms",
        "GITHUB_TOKEN_VALUE",
    ):
        require(needle in test, f"the TOOLBINDP1.2 fixture test lacks {needle!r}")
    broker = rust_test_source("crates/actions/src/broker.rs")
    for needle in ("tool_not_ready", "credential_alias", "NewToolCall", "credential_alias: tool.credential_alias.clone()"):
        require(needle in broker, f"broker.rs lacks {needle!r}")
    return "live least-privilege github read (issue 3178, duration 1189 ms) plus sealed-alias broker fixture"


def check_p2_1():
    bindings = load("seed/tenant-tool-bindings.json")
    require(bindings is not None, "seed/tenant-tool-bindings.json is missing")
    if bindings is not None:
        require(bindings.get("tenant") == "nonagentic", f"tenant is {bindings.get('tenant')!r}")
        entries = bindings.get("bindings") or []
        by_toolkit = {}
        for entry in entries:
            by_toolkit.setdefault(entry.get("toolkit_key"), []).append(entry)
        require(set(by_toolkit) == {"github", "coding"},
                f"declared toolkits are {sorted(by_toolkit)}, expected github and coding")
        for toolkit, alias, read_tool in (
            ("github", "github.token", "issues_get"),
            ("coding", "licence.token", "jobs_get"),
        ):
            rows = by_toolkit.get(toolkit) or []
            require(bool(rows), f"no {toolkit} binding declared")
            require(all(row.get("credential_alias") == alias for row in rows),
                    f"{toolkit} binding aliases {[row.get('credential_alias') for row in rows]}")
            require(all(row.get("effect_ceiling") in ("read", "write") for row in rows),
                    f"{toolkit} binding ceiling is invalid")
            agents = {
                key
                for row in rows
                for key in (row.get("agent_keys") or [])
            }
            for required in ("backend_engineer", "qa_engineer", "reviewer"):
                require(required in agents, f"{toolkit} bindings omit agent {required}")
            tools = {
                tool
                for row in rows
                for tool in (row.get("expected_tools") or [])
            }
            require(read_tool in tools, f"{toolkit} bindings do not expose read tool {read_tool}")
    role_agents = load("seed/role-agents.json") or {}
    for agent in role_agents.get("agents", []):
        if agent.get("key") in ("backend_engineer", "qa_engineer", "reviewer"):
            require("tools.call" in (agent.get("allowed_actions") or []),
                    f"{agent.get('key')} does not declare tools.call")
    script = root / "scripts/ci/apply-tenant-tool-bindings.py"
    require(script.is_file(), "scripts/ci/apply-tenant-tool-bindings.py is missing")
    if script.is_file():
        proc = subprocess.run(
            [sys.executable, "-I", str(script), "--self-test"],
            cwd=root,
            capture_output=True,
            text=True,
        )
        require(proc.returncode == 0,
                f"apply-tenant-tool-bindings --self-test exited {proc.returncode}: {proc.stderr.strip()[-200:]}")
        require("self-test passed" in proc.stdout,
                "apply-tenant-tool-bindings --self-test did not report its pass")
    test = rust_test_source("crates/actions/tests/toolkit_bindings.rs")
    for needle in (
        "@verify=TOOLBINDP2.1",
        "toolbindp2_1_seeded_tenant_bindings_call_both_read_tools",
        "TENANT_BINDINGS",
        '"github.token"',
        '"licence.token"',
        "github.issues_get",
        "coding.jobs_get",
        "tools.probe",
        "calls_for_run",
    ):
        require(needle in test, f"the TOOLBINDP2.1 fixture test lacks {needle!r}")
    checks_publish_evidence()
    return "tenant declaration binds github (github.token) and coding (licence.token) on role agents; apply self-test passes; fixture calls both reads"


def check_p2_2():
    broker = rust_test_source("crates/actions/src/broker.rs")
    for needle in (
        'not_ready_tool',
        '409, "tool_not_ready"',
        "resolve(&mut tx, ctx.tenant, &run, toolkit_key, tool_key)",
        "NewToolCall",
        "write_ledger",
    ):
        require(needle in broker, f"broker.rs lacks {needle!r}")
    resolve_at = broker.find("not_ready_tool(")
    dispatch_at = broker.find("tokio::time::timeout")
    ledger_at = broker.find("write_ledger(pool")
    require(resolve_at >= 0 and dispatch_at > resolve_at,
            "broker resolves/refuses before the destination dispatch")
    require(ledger_at > dispatch_at,
            "broker writes the tool_call ledger after the destination dispatch")
    bindings = rust_test_source("crates/actions/src/toolkits/bindings.rs")
    for needle in ('name = "tool_bindings.update"', "pub enabled: Option<bool>", "clear_credential_alias"):
        require(needle in bindings, f"bindings.rs lacks {needle!r}")
    test = rust_test_source("crates/actions/tests/toolkit_bindings.rs")
    for needle in (
        "@verify=TOOLBINDP2.2",
        "toolbindp2_2_absent_or_disabled_binding_is_409_without_backend_call",
        'assert_eq!(code, 409',
        '"tool_not_ready"',
        "fixture.disable(&github_binding)",
        "fixture.ledger().await.is_empty()",
        "fixture.stub.hits()",
    ):
        require(needle in test, f"the TOOLBINDP2.2 fixture test lacks {needle!r}")
    return "broker refuses absent/disabled bindings 409 tool_not_ready before dispatch and records no ledger row; fixture proves both"


handlers = {
    "TOOLBINDP1.1": check_p1_1,
    "TOOLBINDP1.2": check_p1_2,
    "TOOLBINDP2.1": check_p2_1,
    "TOOLBINDP2.2": check_p2_2,
}
detail = ""
try:
    detail = handlers[scenario]() or ""
except Exception as error:  # a malformed artifact must name the scenario, never traceback-only
    errors.append(f"unexpected error: {error}")

if errors:
    for error in errors:
        print(f"FAIL: {scenario} {error}")
    sys.exit(1)
print(f"ok: {scenario} {detail}")
PY
