#!/usr/bin/env bash
# repository_scope.sh — conveyor#3180 (T6/T18/T7): repository/issue/CI reads are tenant-scoped
# and the runtime configuration contract is documented.
#
#   # REPOSP1.1 — issue registry resolves each tenant's registered repository, caches per
#   #                  repository, and reads with the repository's sealed credential.
#   # REPOSP1.2 — a tenant with no registered repository gets the named
#   #                  issue-registry-unconfigured refusal, never the conveyor repository's issues.
#   # REPOSP2.1 — ops.git_ci_status reads the tenant repository binding with its sealed
#   #                  credential alias and records repo + credential_alias in the result.
#   # REPOSP2.2 — an unbound tenant refuses ci-unconfigured and sends no request to
#   #                  nonagenticai/conveyor.
#   # @verify=REPOSP3.1 — every variable read by crates/api/src/config.rs (and delegated auth
#   #                  config) is documented with purpose, default and required; missing or
#   #                  undocumented rows fail.
#   # @verify=REPOSP3.2 — the dev compose stack names only contracted variables, renders with its
#   #                  documented dev defaults, needs no live production secret, and documents the
#   #                  GitHub/coding/licence endpoints as disabled or stubbed.
#
# The Rust behaviour is proved by the integration targets
#   crates/api/tests/issues.rs          (verify tags REPOSP1.1, REPOSP1.2)
#   crates/actions/tests/repository_scope.rs (verify tags REPOSP2.1, REPOSP2.2)
# which run against Postgres in CI's checks-shard. This harness runs without a compile or a
# database: it binds each scenario to those executed targets and checks the committed source,
# documentation and compose contract they depend on.
#
# Run: bash scripts/ci/tests/repository_scope.sh [REPOSP1.1|REPOSP1.2|REPOSP2.1|REPOSP2.2|REPOSP3.1|REPOSP3.2]
set -euo pipefail

repo="$(cd "$(dirname "${BASH_SOURCE[0]}")/../../.." && pwd)"
cd "$repo"

only="${1:-}"
case "$only" in
  ""|REPOSP1.1|REPOSP1.2|REPOSP2.1|REPOSP2.2|REPOSP3.1|REPOSP3.2) ;;
  *) echo "repository_scope: unknown scenario $only" >&2; exit 2 ;;
esac

python3 -I - "$repo" "$only" <<'PY'
import pathlib
import re
import sys

root = pathlib.Path(sys.argv[1])
only = sys.argv[2] if len(sys.argv) > 2 else ""
failures: list[str] = []
oks: list[str] = []


def runs(identifier: str) -> bool:
    return not only or only == identifier


def read(relative: str) -> str:
    return (root / relative).read_text(encoding="utf-8")


def need(condition: bool, message: str) -> None:
    if not condition:
        failures.append(message)


def mask_rust_comments(text: str) -> str:
    """Blank Rust line and block comments (string literals respected), preserving newlines."""
    out = list(text)
    i, n = 0, len(text)
    in_string = False
    while i < n:
        ch = text[i]
        if in_string:
            if ch == "\\" and i + 1 < n:
                i += 2
                continue
            if ch == '"':
                in_string = False
            i += 1
            continue
        if ch == '"':
            in_string = True
            i += 1
            continue
        if ch == "/" and i + 1 < n and text[i + 1] == "/":
            end = text.find("\n", i)
            end = n if end < 0 else end
            for k in range(i, end):
                if out[k] != "\n":
                    out[k] = " "
            i = end
            continue
        if ch == "/" and i + 1 < n and text[i + 1] == "*":
            end = text.find("*/", i + 2)
            end = n if end < 0 else end + 2
            for k in range(i, end):
                if out[k] != "\n":
                    out[k] = " "
            i = end
            continue
        i += 1
    return "".join(out)


def tagged_block(source: str, identifier: str) -> str:
    """The text around the `@verify=<id>` tag up to the end of its test function."""
    match = re.search(r"@verify=" + re.escape(identifier) + r"\b", source)
    if not match:
        return ""
    start = match.start()
    # Include a bounded window after the tag (the tagged test function).
    window = source[start : start + 9000]
    return window


issues_src = read("crates/api/src/issues.rs")
issues_code = mask_rust_comments(issues_src)
issues_tests = read("crates/api/tests/issues.rs")
ci_src = read("crates/ops/src/ci.rs")
ci_code = mask_rust_comments(ci_src)
reads_src = read("crates/actions/src/ops/reads.rs")
reads_code = mask_rust_comments(reads_src)
ops_mod = read("crates/actions/src/ops/mod.rs")
repo_tests = read("crates/actions/tests/repository_scope.rs")

# ── REPOSP1.1 ────────────────────────────────────────────────────────────────────────────────
if runs("REPOSP1.1"):
    before = len(failures)
    need(
        '"nonagenticai"' not in issues_code
        and "/repos/nonagenticai" not in issues_code
        and "/repos/conveyor" not in issues_code,
        "REPOSP1.1: issues.rs still carries a hardcoded repository literal",
    )
    need(
        "const OWNER" not in issues_code and "const REPO" not in issues_code,
        "REPOSP1.1: issues.rs still declares OWNER/REPO constants",
    )
    need(
        "resolve_repository_binding_tx" in issues_code,
        "REPOSP1.1: issues.rs does not resolve the repository from the tenant binding helper",
    )
    need(
        "open_repository_credential_tx" in issues_code
        and "credential_token" in issues_code,
        "REPOSP1.1: issues.rs does not open the repository's sealed credential",
    )
    need(
        "github_read_token" not in issues_code,
        "REPOSP1.1: issues.rs still reads the platform GITHUB_READ_TOKEN setting",
    )
    need(
        "HashMap<ScopeKey, Cached>" in issues_code
        and "HashMap<ScopeKey, QueueCached>" in issues_code,
        "REPOSP1.1: the issue cache is not keyed per repository",
    )
    need(
        "struct ScopeKey" in issues_code
        and "repository_id: Uuid" in issues_code
        and "slug: String" in issues_code,
        "REPOSP1.1: ScopeKey does not carry the tenant's repository identity",
    )
    block = tagged_block(issues_tests, "REPOSP1.1")
    need(bool(block), "REPOSP1.1: no Rust test carries verify tag REPOSP1.1 in crates/api/tests/issues.rs")
    for needle in (
        "two_tenants_read_their_own_repository_issues",
        "register_repository",
        "tenant-a",
        "tenant-b",
        "acme/alpha",
        "acme/beta",
        "github:acme/alpha",
        "github:acme/beta",
        "hits_for(",
        "Bearer token-a",
        "Bearer token-b",
    ):
        need(needle in block, f"REPOSP1.1: the executed test does not assert {needle!r}")
    if len(failures) == before:
        oks.append("REPOSP1.1")

# ── REPOSP1.2 ────────────────────────────────────────────────────────────────────────────────
if runs("REPOSP1.2"):
    before = len(failures)
    need(
        "issue-registry-unconfigured" in issues_src,
        "REPOSP1.2: issues.rs does not name the issue-registry-unconfigured refusal",
    )
    need(
        "NoRepository" in issues_code and "SERVICE_UNAVAILABLE" in issues_code,
        "REPOSP1.2: the unregistered-repository refusal is not a 503 named error",
    )
    need(
        "issue_registry::load" in issues_code and "file_cached" not in issues_code,
        "REPOSP1.2: the public route reads the stored copy, not a committed-file fallback",
    )
    block = tagged_block(issues_tests, "REPOSP1.2")
    need(bool(block), "REPOSP1.2: no Rust test carries verify tag REPOSP1.2 in crates/api/tests/issues.rs")
    for needle in (
        "tenant_without_registered_repository_is_refused",
        "issue-registry-unconfigured",
        "no registered repository",
        "total_hits()",
        "no GitHub request",
    ):
        need(needle in block, f"REPOSP1.2: the executed test does not assert {needle!r}")
    if len(failures) == before:
        oks.append("REPOSP1.2")

# ── REPOSP2.1 ────────────────────────────────────────────────────────────────────────────────
if runs("REPOSP2.1"):
    before = len(failures)
    need(
        "DEFAULT_REPO" not in ci_src
        and "nonagenticai/conveyor" not in ci_code
        and "CONVEYOR_CI_TOKEN" not in ci_src
        and "CONVEYOR_CI_REPO" not in ci_src,
        "REPOSP2.1: ops/src/ci.rs still carries the platform repository or platform token",
    )
    need(
        "pub credential_alias: String" in ci_code and "pub repo: String" in ci_code,
        "REPOSP2.1: CiConfig/CiRuns do not carry the bound repository and credential alias",
    )
    need(
        "resolve_repository_binding_tx" in reads_code
        and "open_repository_credential_tx" in reads_code
        and "credential_token" in reads_code,
        "REPOSP2.1: ops.git_ci_status does not resolve the tenant repository binding and sealed credential",
    )
    need(
        "pub credential_alias: String" in ops_mod,
        "REPOSP2.1: CiOut does not record credential_alias",
    )
    need(
        "CONVEYOR_CI_TOKEN" not in reads_src and "CONVEYOR_CI_TOKEN" not in ops_mod,
        "REPOSP2.1: ops.git_ci_status still references the platform CI token",
    )
    block = tagged_block(repo_tests, "REPOSP2.1")
    need(bool(block), "REPOSP2.1: no Rust test carries verify tag REPOSP2.1 in crates/actions/tests/repository_scope.rs")
    for needle in (
        "ci_status_reads_the_bound_repository_with_its_sealed_credential",
        "register_bound_repository",
        "acme/ci",
        "github.ci",
        "credential_alias",
        "Bearer bound-ci-token",
        "/repos/acme/ci/actions/runs",
    ):
        need(needle in block, f"REPOSP2.1: the executed test does not assert {needle!r}")
    if len(failures) == before:
        oks.append("REPOSP2.1")

# ── REPOSP2.2 ────────────────────────────────────────────────────────────────────────────────
if runs("REPOSP2.2"):
    before = len(failures)
    need(
        "DEFAULT_REPO" not in ci_src and "nonagenticai/conveyor" not in ci_code,
        "REPOSP2.2: ops/src/ci.rs still defaults to nonagenticai/conveyor",
    )
    need(
        "ci-unconfigured" in reads_src or "ci-unconfigured" in ops_mod,
        "REPOSP2.2: the named ci-unconfigured refusal is absent",
    )
    block = tagged_block(repo_tests, "REPOSP2.2")
    need(bool(block), "REPOSP2.2: no Rust test carries verify tag REPOSP2.2 in crates/actions/tests/repository_scope.rs")
    for needle in (
        "ci_status_without_a_binding_refuses_without_defaulting",
        "ci-unconfigured",
        "no usable CI repository binding",
        "stub.hits.load(Ordering::SeqCst)",
        "0,",
    ):
        need(needle in block, f"REPOSP2.2: the executed test does not assert {needle!r}")
    if len(failures) == before:
        oks.append("REPOSP2.2")

# ── REPOSP3.1 ────────────────────────────────────────────────────────────────────────────────
def config_variable_names() -> set[str]:
    def non_test(text: str) -> str:
        marker = text.find("#[cfg(test)]")
        return text[:marker] if marker >= 0 else text

    names: set[str] = set()
    for path in ("crates/api/src/config.rs", "crates/auth/src/config.rs"):
        names |= set(re.findall(r'get\("([A-Z][A-Z0-9_]+)"\)', non_test(read(path))))
    # Runtime variables read outside the Config struct (worker bus and sealed-credential store).
    names |= {
        "REDIS_URL",
        "CONVEYOR_SECRET_KEK",
        "CONVEYOR_EXTERNAL_CODING_URL",
        "CONVEYOR_EXTERNAL_TTS_URL",
        "CONVEYOR_EXTERNAL_ASR_URL",
    }
    return names


def parse_contract(text: str) -> tuple[dict[str, tuple[str, str, str]], list[str]]:
    errors: list[str] = []
    start = text.find("## Runtime configuration")
    if start < 0:
        return {}, ["README.md has no '## Runtime configuration' section"]
    end = text.find("### Development compose stack", start)
    section = text[start:end if end >= 0 else len(text)]
    lines = section.splitlines()
    header = None
    rows: dict[str, tuple[str, str, str]] = {}
    for line in lines:
        if line.strip().startswith("| Variable |"):
            header = [cell.strip() for cell in line.strip().strip("|").split("|")]
            continue
        if header is None or not line.strip().startswith("|"):
            continue
        cells = [cell.strip() for cell in line.strip().strip("|").split("|")]
        if len(cells) != 4:
            continue
        if cells[0].startswith("---"):
            continue
        m = re.fullmatch(r"`([A-Z][A-Z0-9_]+)`", cells[0])
        if not m:
            errors.append(f"README configuration row has a malformed variable cell: {cells[0]!r}")
            continue
        name = m.group(1)
        purpose, default, required = cells[1], cells[2], cells[3]
        if not purpose or not default or not required:
            errors.append(f"README configuration row {name} is missing purpose, default or required")
        if required not in {"yes", "no"}:
            errors.append(f"README configuration row {name} has required={required!r}, expected yes/no")
        if name in rows:
            errors.append(f"README configuration lists {name} twice")
        rows[name] = (purpose, default, required)
    if header is None:
        errors.append("README configuration section has no '| Variable | Purpose | Default | Required |' table")
    return rows, errors


def check_contract(text: str) -> list[str]:
    rows, errors = parse_contract(text)
    code_vars = config_variable_names()
    missing = sorted(code_vars - set(rows))
    extra = sorted(set(rows) - code_vars)
    for name in missing:
        errors.append(f"runtime variable {name} is read by the code but undocumented in README.md")
    for name in extra:
        errors.append(f"README.md documents {name}, which no runtime configuration source reads")
    return errors


if runs("REPOSP3.1"):
    before = len(failures)
    readme = read("README.md")
    errors = check_contract(readme)
    for error in errors:
        failures.append(f"REPOSP3.1: {error}")
    # Negative fixtures: a missing row and an undocumented variable both fail the same check.
    lines = readme.splitlines()
    dropped = []
    removed = False
    for line in lines:
        if not removed and line.startswith("| `CONVEYOR_SECRET_KEK` |"):
            removed = True
            continue
        dropped.append(line)
    need(
        any("CONVEYOR_SECRET_KEK" in error for error in check_contract("\n".join(dropped))),
        "REPOSP3.1: the check accepted a document missing a declared variable",
    )
    extra_line = "\n".join(lines).replace(
        "|---|---|---|---|\n",
        "|---|---|---|---|\n| `CONVEYOR_UNDOCUMENTED_TEST` | fake | — | no |\n",
        1,
    )
    need(
        any("CONVEYOR_UNDOCUMENTED_TEST" in error for error in check_contract(extra_line)),
        "REPOSP3.1: the check accepted a documented variable absent from the code",
    )
    if len(failures) == before:
        oks.append("REPOSP3.1")

# ── REPOSP3.2 ────────────────────────────────────────────────────────────────────────────────
def compose_service_envs(text: str) -> dict[str, dict[str, str]]:
    """Parse the app/worker service environment maps from compose.yaml without PyYAML."""
    services: dict[str, dict[str, str]] = {}
    current_service = None
    in_environment = False
    env_indent = None
    for raw in text.splitlines():
        without_comment = raw.split("#", 1)[0].rstrip()
        if not without_comment.strip():
            continue
        indent = len(without_comment) - len(without_comment.lstrip(" "))
        stripped = without_comment.strip()
        if indent == 2 and stripped.endswith(":") and not stripped.startswith("-"):
            current_service = stripped[:-1].strip()
            in_environment = False
            env_indent = None
            continue
        if current_service not in {"app", "worker"}:
            continue
        if stripped == "environment:":
            in_environment = True
            env_indent = indent
            services.setdefault(current_service, {})
            continue
        if in_environment:
            if indent <= env_indent:
                in_environment = False
                continue
            if ":" in stripped:
                key, _, value = stripped.partition(":")
                services[current_service][key.strip()] = value.strip().strip('"').strip("'")
    return services


if runs("REPOSP3.2"):
    before = len(failures)
    readme = read("README.md")
    rows, contract_errors = parse_contract(readme)
    for error in contract_errors:
        failures.append(f"REPOSP3.2: {error}")
    compose = read("compose.yaml")
    rendered = compose
    for m in re.finditer(r"\$\{([A-Za-z0-9_]+)(:-([^}]*))?\}", compose):
        if m.group(2) is None:
            failures.append(
                f"REPOSP3.2: compose substitution ${{{m.group(1)}}} has no documented dev default"
            )
        else:
            rendered = rendered.replace(m.group(0), m.group(3))
    need("${" not in rendered, "REPOSP3.2: the rendered compose stack still has unresolved variables")
    envs = compose_service_envs(rendered)
    for service in ("app", "worker"):
        need(service in envs and bool(envs[service]), f"REPOSP3.2: compose has no {service} environment")
        for key, value in envs.get(service, {}).items():
            need(
                key in rows,
                f"REPOSP3.2: compose {service} sets {key}, which is not named in the runtime configuration contract",
            )
            need(value != "", f"REPOSP3.2: compose {service} renders {key} empty")
        for forbidden in ("GITHUB_READ_TOKEN", "CONVEYOR_CI_TOKEN", "LICENCES_BASE_URL"):
            need(
                forbidden not in envs.get(service, {}),
                f"REPOSP3.2: compose {service} must not require the live production variable {forbidden}",
            )
        for key, value in envs.get(service, {}).items():
            if any(marker in value for marker in ("ghp_", "github_pat_", "sk-", "-----BEGIN")):
                failures.append(f"REPOSP3.2: compose {service} carries a live-secret-shaped value in {key}")
    dev = readme.find("### Development compose stack")
    need(dev >= 0, "REPOSP3.2: README has no '### Development compose stack' section")
    dev_text = readme[dev:].lower() if dev >= 0 else ""
    for needle in ("github", "coding", "licence", "disabled", "stub"):
        need(needle in dev_text, f"REPOSP3.2: dev compose documentation does not name {needle!r}")
    # Negative fixture: an undeclared service variable must fail the same contract check.
    fixture = rendered.replace(
        "      APP_KEY: conveyor\n",
        "      APP_KEY: conveyor\n      CONVEYOR_UNDECLARED_DEV: x\n",
        1,
    )
    fixture_envs = compose_service_envs(fixture)
    undeclared = sorted(
        {
            key
            for service in ("app", "worker")
            for key in fixture_envs.get(service, {})
            if key not in rows
        }
    )
    need(
        undeclared == ["CONVEYOR_UNDECLARED_DEV"],
        "REPOSP3.2: the compose check did not refuse an undeclared service variable",
    )
    if len(failures) == before:
        oks.append("REPOSP3.2")

for identifier in oks:
    print(f"ok: {identifier}")
if failures:
    for failure in failures:
        print(f"FAIL: {failure}", file=sys.stderr)
    sys.exit(1)
if not only:
    print(f"repository_scope: all {len(oks)} scenarios passed")
PY
